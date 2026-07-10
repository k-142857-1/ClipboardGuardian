use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleEvaluationError {
    pub rule_id: String,
    pub message: String,
}

#[derive(Debug, Error)]
pub enum GuardianError {
    #[error("clipboard item is not text")]
    NonTextContent,
    #[error("text exceeds maximum scan length of {max} bytes")]
    TextTooLong { max: usize },
    #[error("invalid regex in rule {rule_id}: {reason}")]
    InvalidRegex { rule_id: String, reason: String },
    #[error("builtin matcher {name} is not supported")]
    UnsupportedBuiltin { name: String },
    #[error("rule loading failed: {0}")]
    RuleLoad(String),
}
