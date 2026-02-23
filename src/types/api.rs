use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PairRequest {
    pub otp: String,
    pub browser_e2e_public_key: String,
    pub device_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PairResponse {
    pub jwt: String,
    pub refresh_token: String,
    pub server_e2e_public_key: String,
    pub pairing_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshResponse {
    pub jwt: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubscribeRequest {
    pub endpoint: String,
    pub keys: super::subscription::PushSubscriptionKeys,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubscribeResponse {
    pub subscription_id: String,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UnsubscribeRequest {
    pub subscription_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyRotateRequest {
    pub new_browser_public_key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyRotateResponse {
    pub server_public_key: String,
    pub rotated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestResponse {
    pub sent: bool,
    pub delivered_at: String,
    pub latency_ms: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyInfoResponse {
    pub key_id: String,
    pub public_key: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub database: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<u64>,
}
