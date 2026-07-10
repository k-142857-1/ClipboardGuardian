pub mod decision;
pub mod engine;
pub mod error;
pub mod model;
pub mod normalize;

pub use decision::{action_severity, resolve_matches, ACTION_ORDER};
pub use engine::{BuiltinMatcher, EngineConfig, RuleEngine};
pub use error::{GuardianError, RuleEvaluationError};
pub use model::{
    ClipboardItem, ContentType, MatchedRule, PlatformCapabilities, ProtectionAction,
    ProtectionDecision, RiskLevel, Rule, RuleConditions, RuleMatcher,
};
pub use normalize::normalize_text;
