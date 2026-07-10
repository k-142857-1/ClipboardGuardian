use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    Text,
    Html,
    Image,
    FileList,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardItem {
    pub content_type: ContentType,
    pub text: Option<String>,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

impl ClipboardItem {
    pub fn text(value: impl Into<String>) -> Self {
        Self {
            content_type: ContentType::Text,
            text: Some(value.into()),
            metadata: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    None,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProtectionAction {
    Allow,
    Notify,
    AskUser,
    Mask {
        #[serde(default = "default_preserve_start")]
        preserve_start: usize,
        #[serde(default = "default_preserve_end")]
        preserve_end: usize,
        #[serde(default = "default_mask_replacement")]
        replacement: String,
    },
    Replace {
        replacement: String,
    },
    ClearAfter {
        seconds: u64,
    },
    ClearImmediately,
}

const fn default_preserve_start() -> usize {
    2
}

const fn default_preserve_end() -> usize {
    2
}

fn default_mask_replacement() -> String {
    "••••".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchedRule {
    pub rule_id: String,
    pub rule_name: String,
    pub risk_level: RiskLevel,
    pub action: ProtectionAction,
    pub priority: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectionDecision {
    pub allowed: bool,
    pub risk_level: RiskLevel,
    pub action: ProtectionAction,
    #[serde(default)]
    pub matched_rules: Vec<MatchedRule>,
    pub safe_preview: Option<String>,
    pub reason: String,
    #[serde(default)]
    pub evaluation_errors: Vec<crate::RuleEvaluationError>,
}

impl ProtectionDecision {
    pub fn allow(reason: impl Into<String>) -> Self {
        Self {
            allowed: true,
            risk_level: RiskLevel::None,
            action: ProtectionAction::Allow,
            matched_rules: Vec::new(),
            safe_preview: None,
            reason: reason.into(),
            evaluation_errors: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub enabled: bool,
    pub priority: i32,
    pub matcher: RuleMatcher,
    #[serde(default)]
    pub conditions: RuleConditions,
    pub action: ProtectionAction,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleMatcher {
    Exact { value: String },
    Contains { value: String },
    Regex { pattern: String },
    Builtin { name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleConditions {
    #[serde(default = "default_content_types")]
    pub content_types: Vec<ContentType>,
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    #[serde(default)]
    pub case_sensitive: bool,
}

impl Default for RuleConditions {
    fn default() -> Self {
        Self {
            content_types: default_content_types(),
            min_length: None,
            max_length: Some(65_536),
            case_sensitive: false,
        }
    }
}

fn default_content_types() -> Vec<ContentType> {
    vec![ContentType::Text]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    pub platform: String,
    pub can_read_text: bool,
    pub can_write_text: bool,
    pub can_clear: bool,
    pub can_listen_background: bool,
    pub can_notify: bool,
    pub supports_sensitive_clipboard_flag: bool,
    #[serde(default)]
    pub limitations: Vec<String>,
}

impl PlatformCapabilities {
    pub fn conservative(platform: impl Into<String>) -> Self {
        Self {
            platform: platform.into(),
            can_read_text: false,
            can_write_text: false,
            can_clear: false,
            can_listen_background: false,
            can_notify: false,
            supports_sensitive_clipboard_flag: false,
            limitations: vec!["当前平台适配仍处于占位阶段，未声明后台监听能力。".to_string()],
        }
    }
}
