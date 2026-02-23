use async_trait::async_trait;

use crate::error::StepError;

/// Implement this trait to register custom step actions.
/// The generic `S` is your application state (e.g. database pool, config).
#[async_trait]
pub trait StepHandler<S: Send + Sync>: Send + Sync {
    fn action_name(&self) -> &str;

    async fn execute(
        &self,
        inputs: serde_json::Value,
        state: &S,
    ) -> Result<serde_json::Value, StepError>;
}
