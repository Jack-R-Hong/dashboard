mod components;
mod crypto;
mod hooks;
mod types;

#[cfg(feature = "server")]
mod server;
#[cfg(feature = "server")]
mod webpush;

use dioxus::prelude::*;

#[cfg(feature = "server")]
#[tokio::main]
async fn main() {
    use std::sync::Arc;
    use crate::server::api::AppState;
    use crate::server::db::Database;
    use crate::server::pairing::OtpStore;

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zeroclaw_dashboard=info".parse().unwrap()),
        )
        .init();

    let master_password =
        std::env::var("ZCD_MASTER_PASSWORD").unwrap_or_else(|_| "dev-password".into());

    let db = Database::open(&master_password).expect("Failed to open database");

    let otp_store = OtpStore::new();
    let otp_code = otp_store.generate();
    tracing::info!("OTP for pairing: {}", otp_code);

    let state = Arc::new(AppState {
        db,
        otp_store,
        start_time: std::time::Instant::now(),
    });

    let address = dioxus::cli_config::fullstack_address_or_localhost();

    use dioxus::server::DioxusRouterExt;

    let api_routes = axum::Router::new()
        .route("/api/webpush/pair", axum::routing::post(server::api::pair))
        .route(
            "/api/auth/refresh",
            axum::routing::post(server::api::refresh_token),
        )
        .route(
            "/api/webpush/subscribe",
            axum::routing::post(server::api::subscribe),
        )
        .route(
            "/api/webpush/unsubscribe",
            axum::routing::post(server::api::unsubscribe),
        )
        .route(
            "/api/webpush/keys",
            axum::routing::get(server::api::get_keys),
        )
        .route(
            "/api/webpush/keys/rotate",
            axum::routing::post(server::api::rotate_keys),
        )
        .route(
            "/api/webpush/test",
            axum::routing::post(server::api::test_notification),
        )
        .route("/api/health", axum::routing::get(server::api::health))
        .with_state(state);

    let router = axum::Router::new()
        .merge(api_routes)
        .serve_dioxus_application(
            dioxus::server::ServeConfig::new(),
            App,
        );

    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    tracing::info!("Server listening on {}", address);
    axum::serve(listener, router.into_make_service())
        .await
        .unwrap();
}

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        components::auth_gate::AuthGate {}
    }
}
