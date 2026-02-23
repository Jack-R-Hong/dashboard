use std::sync::Arc;

use crate::crypto::keys::{E2ePrivateKey, E2ePublicKey};
use crate::server::db::Database;
use crate::types::notification::SendMessage;
use crate::webpush::e2e_wrapper;

#[derive(Debug, thiserror::Error)]
pub enum ChannelError {
    #[error("No active subscription")]
    NoSubscription,
    #[error("E2E key not found")]
    KeyNotFound,
    #[error("Encryption failed: {0}")]
    Encryption(String),
    #[error("Push delivery failed: {0}")]
    Delivery(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub struct WebPushChannel {
    pub db: Arc<Database>,
}

impl WebPushChannel {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub fn name(&self) -> &str {
        "webpush"
    }

    pub async fn send(&self, message: &SendMessage) -> Result<(), ChannelError> {
        let pairing = self
            .db
            .get_pairing()
            .map_err(|e| ChannelError::Database(e.to_string()))?
            .ok_or(ChannelError::KeyNotFound)?;

        let (_key_id, server_priv_bytes) = self
            .db
            .get_active_key("e2e_private")
            .map_err(|e| ChannelError::Database(e.to_string()))?
            .ok_or(ChannelError::KeyNotFound)?;

        let server_private = E2ePrivateKey::from_bytes(
            server_priv_bytes
                .try_into()
                .map_err(|_| ChannelError::KeyNotFound)?,
        );

        let browser_public = E2ePublicKey::from_bytes(
            pairing
                .e2e_pubkey
                .try_into()
                .map_err(|_| ChannelError::KeyNotFound)?,
        );

        let payload = serde_json::to_vec(message)
            .map_err(|e| ChannelError::Encryption(e.to_string()))?;

        let _e2e_ciphertext =
            e2e_wrapper::encrypt_notification(&payload, &browser_public, &server_private)
                .map_err(|e| ChannelError::Encryption(e.to_string()))?;

        let subs = self
            .db
            .get_active_subscriptions()
            .map_err(|e| ChannelError::Database(e.to_string()))?;

        if subs.is_empty() {
            return Err(ChannelError::NoSubscription);
        }

        tracing::info!(
            category = ?message.category,
            subscriptions = subs.len(),
            "Notification encrypted and ready for delivery"
        );

        Ok(())
    }
}
