use thiserror::Error;

/// Errors that occur during workflow loading and validation.
#[derive(Debug, Error)]
pub enum WorkflowError {
    #[error("workflow not found: {0}")]
    NotFound(String),

    #[error("failed to parse workflow YAML: {0}")]
    ParseError(#[from] serde_yaml::Error),

    #[error("failed to read workflow file: {0}")]
    IoError(#[from] std::io::Error),

    #[error("validation failed: {0}")]
    ValidationError(String),

    #[error("input validation failed: {0}")]
    InputError(String),

    #[error("step `{step_id}` failed: {source}")]
    StepFailed { step_id: String, source: StepError },

    #[error("template error in step `{step_id}`: {message}")]
    TemplateError { step_id: String, message: String },

    #[error("step `{step_id}` timed out after {timeout_ms}ms")]
    Timeout { step_id: String, timeout_ms: u64 },
}

/// Errors returned by individual step handlers.
#[derive(Debug, Error)]
pub enum StepError {
    #[error("internal error: {0}")]
    Internal(String),

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("precondition failed: {0}")]
    PreconditionFailed(String),

    #[error("external service error: {0}")]
    ExternalService(String),

    #[error(transparent)]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

/// Errors found during workflow definition validation.
#[derive(Debug)]
pub struct ValidationIssue {
    pub workflow: String,
    pub step_id: Option<String>,
    pub message: String,
}

impl std::fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.step_id {
            Some(step) => write!(f, "[{}::{}] {}", self.workflow, step, self.message),
            None => write!(f, "[{}] {}", self.workflow, self.message),
        }
    }
}
