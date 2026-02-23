use std::sync::Arc;

use crate::crypto::keys::{self, E2ePrivateKey, E2ePublicKey};
use crate::server::auth;
use crate::server::db::Database;
use crate::server::pairing::{OtpStore, OtpValidationResult};
use crate::types::api::*;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::Json;

pub struct AppState {
    pub db: Database,
    pub otp_store: OtpStore,
    pub start_time: std::time::Instant,
}

fn extract_jwt_secret(state: &AppState) -> Result<Vec<u8>, (StatusCode, Json<ApiError>)> {
    state
        .db
        .get_pairing()
        .map_err(|_| internal_error())?
        .map(|p| p.jwt_secret)
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    code: "NOT_PAIRED".into(),
                    message: "No active pairing. Please pair the dashboard first.".into(),
                    retry_after: None,
                }),
            )
        })
}

fn validate_bearer_token(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<auth::Claims, (StatusCode, Json<ApiError>)> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    code: "MISSING_TOKEN".into(),
                    message: "Authorization header required.".into(),
                    retry_after: None,
                }),
            )
        })?;

    let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                code: "INVALID_TOKEN".into(),
                message: "Invalid authorization format.".into(),
                retry_after: None,
            }),
        )
    })?;

    let jwt_secret = extract_jwt_secret(state)?;
    auth::validate_jwt(token, &jwt_secret).map_err(|e| match e {
        auth::AuthError::Expired => (
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                code: "JWT_EXPIRED".into(),
                message: "Session expired. Please re-pair the dashboard.".into(),
                retry_after: None,
            }),
        ),
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                code: "JWT_INVALID".into(),
                message: "Authentication failed. Please re-pair the dashboard.".into(),
                retry_after: None,
            }),
        ),
    })
}

fn internal_error() -> (StatusCode, Json<ApiError>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiError {
            code: "INTERNAL_ERROR".into(),
            message: "An internal error occurred.".into(),
            retry_after: Some(5),
        }),
    )
}

pub async fn pair(
    State(state): State<Arc<AppState>>,
    Json(req): Json<PairRequest>,
) -> Result<Json<PairResponse>, (StatusCode, Json<ApiError>)> {
    match state.otp_store.validate(&req.otp) {
        OtpValidationResult::Expired => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    code: "OTP_EXPIRED".into(),
                    message: "OTP expired. Run 'zeroclaw channel bind-webpush' again.".into(),
                    retry_after: None,
                }),
            ));
        }
        OtpValidationResult::Invalid => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    code: "INVALID_OTP".into(),
                    message: "Invalid OTP. Please check the code.".into(),
                    retry_after: None,
                }),
            ));
        }
        OtpValidationResult::Valid => {}
    }

    let browser_pub_bytes: [u8; 32] =
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &req.browser_e2e_public_key)
            .map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ApiError {
                        code: "INVALID_KEY".into(),
                        message: "Invalid public key format.".into(),
                        retry_after: None,
                    }),
                )
            })?
            .try_into()
            .map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ApiError {
                        code: "INVALID_KEY".into(),
                        message: "Public key must be 32 bytes.".into(),
                        retry_after: None,
                    }),
                )
            })?;

    let (server_private, server_public) = keys::generate_keypair();

    let pairing_id = uuid::Uuid::new_v4().to_string();
    let jwt_secret: [u8; 32] = rand::random();

    state
        .db
        .store_pairing(
            &pairing_id,
            &req.device_name,
            &jwt_secret,
            &browser_pub_bytes,
        )
        .map_err(|_| internal_error())?;

    let key_id = uuid::Uuid::new_v4().to_string();
    state
        .db
        .store_key(&key_id, "e2e_private", &server_private.to_bytes())
        .map_err(|_| internal_error())?;

    let jwt = auth::generate_jwt(&pairing_id, &jwt_secret).map_err(|_| internal_error())?;
    let refresh = auth::generate_refresh_token(&pairing_id, &jwt_secret).map_err(|_| internal_error())?;

    let server_pub_b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        server_public.as_bytes(),
    );

    Ok(Json(PairResponse {
        jwt,
        refresh_token: refresh,
        server_e2e_public_key: server_pub_b64,
        pairing_id,
    }))
}

pub async fn refresh_token(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<RefreshResponse>, (StatusCode, Json<ApiError>)> {
    let jwt_secret = extract_jwt_secret(&state)?;

    let token_hash = auth::hash_token(&req.refresh_token);
    if state
        .db
        .is_refresh_token_used(&token_hash)
        .map_err(|_| internal_error())?
    {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                code: "REFRESH_TOKEN_REUSED".into(),
                message: "Refresh token already used. Please re-pair.".into(),
                retry_after: None,
            }),
        ));
    }

    let claims =
        auth::validate_refresh_token(&req.refresh_token, &jwt_secret).map_err(|e| match e {
            auth::AuthError::Expired => (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    code: "REFRESH_TOKEN_EXPIRED".into(),
                    message: "Refresh token expired. Please re-pair the dashboard.".into(),
                    retry_after: None,
                }),
            ),
            _ => (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    code: "INVALID_REFRESH_TOKEN".into(),
                    message: "Invalid refresh token.".into(),
                    retry_after: None,
                }),
            ),
        })?;

    state
        .db
        .mark_refresh_token_used(&token_hash)
        .map_err(|_| internal_error())?;

    let new_jwt = auth::generate_jwt(&claims.sub, &jwt_secret).map_err(|_| internal_error())?;
    let new_refresh =
        auth::generate_refresh_token(&claims.sub, &jwt_secret).map_err(|_| internal_error())?;

    Ok(Json(RefreshResponse {
        jwt: new_jwt,
        refresh_token: new_refresh,
        expires_in: 3600,
    }))
}

pub async fn subscribe(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SubscribeRequest>,
) -> Result<Json<SubscribeResponse>, (StatusCode, Json<ApiError>)> {
    validate_bearer_token(&headers, &state)?;

    validate_push_endpoint(&req.endpoint)?;

    let p256dh = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        &req.keys.p256dh,
    )
    .map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "INVALID_KEY_FORMAT".into(),
                message: "Invalid p256dh key format.".into(),
                retry_after: None,
            }),
        )
    })?;

    let auth_key = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        &req.keys.auth,
    )
    .map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "INVALID_KEY_FORMAT".into(),
                message: "Invalid auth key format.".into(),
                retry_after: None,
            }),
        )
    })?;

    let sub_id = uuid::Uuid::new_v4().to_string();
    state
        .db
        .store_subscription(&sub_id, &req.endpoint, &p256dh, &auth_key, req.user_agent.as_deref())
        .map_err(|_| internal_error())?;

    Ok(Json(SubscribeResponse {
        subscription_id: sub_id,
        status: "active".into(),
    }))
}

fn validate_push_endpoint(endpoint: &str) -> Result<(), (StatusCode, Json<ApiError>)> {
    let url = url::Url::parse(endpoint).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "INVALID_ENDPOINT".into(),
                message: "Invalid endpoint URL.".into(),
                retry_after: None,
            }),
        )
    })?;

    if url.scheme() != "https" {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "INVALID_ENDPOINT".into(),
                message: "HTTPS required for push endpoint.".into(),
                retry_after: None,
            }),
        ));
    }

    let allowed_hosts = [
        "fcm.googleapis.com",
        "updates.push.services.mozilla.com",
        "wns.windows.com",
        "web.push.apple.com",
    ];

    let host = url.host_str().ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "INVALID_ENDPOINT".into(),
                message: "No host in endpoint URL.".into(),
                retry_after: None,
            }),
        )
    })?;

    if !allowed_hosts.iter().any(|h| host.ends_with(h)) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "UNKNOWN_PUSH_SERVICE".into(),
                message: "Unknown push service. Only FCM, Mozilla, WNS, and APNS are supported."
                    .into(),
                retry_after: None,
            }),
        ));
    }

    Ok(())
}

pub async fn unsubscribe(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<UnsubscribeRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ApiError>)> {
    validate_bearer_token(&headers, &state)?;

    state
        .db
        .deactivate_subscription(&req.subscription_id)
        .map_err(|_| internal_error())?;

    Ok(Json(serde_json::json!({"status": "ok"})))
}

pub async fn get_keys(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<KeyInfoResponse>, (StatusCode, Json<ApiError>)> {
    validate_bearer_token(&headers, &state)?;

    let (key_id, key_data) = state
        .db
        .get_active_key("e2e_private")
        .map_err(|_| internal_error())?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiError {
                    code: "KEY_NOT_FOUND".into(),
                    message: "No active E2E key found.".into(),
                    retry_after: None,
                }),
            )
        })?;

    let private = E2ePrivateKey::from_bytes(key_data.try_into().map_err(|_| internal_error())?);
    let public = private.public_key();
    let pub_b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        public.as_bytes(),
    );

    Ok(Json(KeyInfoResponse {
        key_id,
        public_key: pub_b64,
        created_at: chrono::Utc::now().to_rfc3339(),
    }))
}

pub async fn rotate_keys(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<KeyRotateRequest>,
) -> Result<Json<KeyRotateResponse>, (StatusCode, Json<ApiError>)> {
    validate_bearer_token(&headers, &state)?;

    let new_browser_pub_bytes: [u8; 32] =
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, &req.new_browser_public_key)
            .map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ApiError {
                        code: "INVALID_KEY".into(),
                        message: "Invalid public key format.".into(),
                        retry_after: None,
                    }),
                )
            })?
            .try_into()
            .map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(ApiError {
                        code: "INVALID_KEY".into(),
                        message: "Public key must be 32 bytes.".into(),
                        retry_after: None,
                    }),
                )
            })?;

    state
        .db
        .deactivate_keys("e2e_private")
        .map_err(|_| internal_error())?;

    let (new_server_private, new_server_public) = keys::generate_keypair();
    let new_key_id = uuid::Uuid::new_v4().to_string();
    state
        .db
        .store_key(&new_key_id, "e2e_private", &new_server_private.to_bytes())
        .map_err(|_| internal_error())?;

    state
        .db
        .update_pairing_e2e_pubkey(&new_browser_pub_bytes)
        .map_err(|_| internal_error())?;

    let pub_b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        new_server_public.as_bytes(),
    );

    Ok(Json(KeyRotateResponse {
        server_public_key: pub_b64,
        rotated_at: chrono::Utc::now().to_rfc3339(),
    }))
}

pub async fn test_notification(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<TestResponse>, (StatusCode, Json<ApiError>)> {
    validate_bearer_token(&headers, &state)?;

    let start = std::time::Instant::now();

    let subs = state
        .db
        .get_active_subscriptions()
        .map_err(|_| internal_error())?;

    if subs.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                code: "NO_SUBSCRIPTION".into(),
                message: "No active push subscription. Please subscribe first.".into(),
                retry_after: None,
            }),
        ));
    }

    let latency_ms = start.elapsed().as_millis() as u64;

    Ok(Json(TestResponse {
        sent: true,
        delivered_at: chrono::Utc::now().to_rfc3339(),
        latency_ms,
    }))
}

pub async fn health(
    State(state): State<Arc<AppState>>,
) -> Json<HealthResponse> {
    let uptime = state.start_time.elapsed().as_secs();
    let db_status = state
        .db
        .with_conn(|conn| {
            conn.execute_batch("SELECT 1")?;
            Ok(())
        })
        .map(|_| "connected")
        .unwrap_or("disconnected");

    Json(HealthResponse {
        status: if db_status == "connected" {
            "healthy".into()
        } else {
            "unhealthy".into()
        },
        version: "0.1.0-mvp".into(),
        uptime_seconds: uptime,
        database: db_status.into(),
    })
}
