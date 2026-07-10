use crate::decision::resolve_matches;
use crate::normalize::{normalize_text, safe_preview};
use crate::{
    ClipboardItem, ContentType, GuardianError, MatchedRule, ProtectionAction, ProtectionDecision,
    RiskLevel, Rule, RuleEvaluationError, RuleMatcher,
};
use regex::Regex;
use std::sync::Arc;

pub type BuiltinMatcher =
    dyn Fn(&str, &str) -> Result<bool, GuardianError> + Send + Sync + 'static;

#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub max_scan_bytes: usize,
    pub regex_max_chars: usize,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            max_scan_bytes: 65_536,
            regex_max_chars: 16_384,
        }
    }
}

pub struct RuleEngine {
    rules: Vec<Rule>,
    config: EngineConfig,
    builtin_matcher: Arc<BuiltinMatcher>,
}

impl RuleEngine {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self {
            rules,
            config: EngineConfig::default(),
            builtin_matcher: Arc::new(|name, _text| {
                Err(GuardianError::UnsupportedBuiltin {
                    name: name.to_string(),
                })
            }),
        }
    }

    pub fn with_config(mut self, config: EngineConfig) -> Self {
        self.config = config;
        self
    }

    pub fn with_builtin_matcher<F>(mut self, matcher: F) -> Self
    where
        F: Fn(&str, &str) -> Result<bool, GuardianError> + Send + Sync + 'static,
    {
        self.builtin_matcher = Arc::new(matcher);
        self
    }

    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    pub fn scan(&self, item: &ClipboardItem) -> ProtectionDecision {
        if item.content_type != ContentType::Text {
            return ProtectionDecision::allow("第一阶段只扫描文本剪贴板内容");
        }

        let Some(raw_text) = item.text.as_deref() else {
            return ProtectionDecision::allow("剪贴板文本为空");
        };

        if raw_text.trim().is_empty() {
            return ProtectionDecision::allow("剪贴板文本为空");
        }

        if raw_text.len() > self.config.max_scan_bytes {
            return ProtectionDecision {
                allowed: true,
                risk_level: RiskLevel::Low,
                action: ProtectionAction::Notify,
                matched_rules: Vec::new(),
                safe_preview: None,
                reason: "文本超过最大扫描长度，已跳过深度匹配以避免资源消耗。".to_string(),
                evaluation_errors: Vec::new(),
            };
        }

        let normalized = normalize_text(raw_text);
        let mut matches = Vec::new();
        let mut evaluation_errors = Vec::new();

        for rule in self.rules.iter().filter(|rule| rule.enabled) {
            if !self.conditions_allow(rule, &normalized, &item.content_type) {
                continue;
            }

            match self.rule_matches(rule, &normalized) {
                Ok(true) => matches.push(MatchedRule {
                    rule_id: rule.id.clone(),
                    rule_name: rule.name.clone(),
                    risk_level: rule.risk_level,
                    action: rule.action.clone(),
                    priority: rule.priority,
                }),
                Ok(false) => {}
                Err(error) => evaluation_errors.push(RuleEvaluationError {
                    rule_id: rule.id.clone(),
                    message: sanitize_error(error),
                }),
            }
        }

        let mut decision = resolve_matches(matches, safe_preview(&normalized));
        decision.evaluation_errors = evaluation_errors;
        decision
    }

    fn conditions_allow(&self, rule: &Rule, text: &str, content_type: &ContentType) -> bool {
        if !rule.conditions.content_types.iter().any(|kind| kind == content_type) {
            return false;
        }

        let char_len = text.chars().count();
        if let Some(min) = rule.conditions.min_length {
            if char_len < min {
                return false;
            }
        }
        if let Some(max) = rule.conditions.max_length {
            if char_len > max {
                return false;
            }
        }

        true
    }

    fn rule_matches(&self, rule: &Rule, text: &str) -> Result<bool, GuardianError> {
        match &rule.matcher {
            RuleMatcher::Exact { value } => {
                if rule.conditions.case_sensitive {
                    Ok(text == value)
                } else {
                    Ok(text.eq_ignore_ascii_case(value))
                }
            }
            RuleMatcher::Contains { value } => {
                if rule.conditions.case_sensitive {
                    Ok(text.contains(value))
                } else {
                    Ok(text.to_lowercase().contains(&value.to_lowercase()))
                }
            }
            RuleMatcher::Regex { pattern } => {
                if text.chars().count() > self.config.regex_max_chars {
                    return Ok(false);
                }

                let regex = Regex::new(pattern).map_err(|error| GuardianError::InvalidRegex {
                    rule_id: rule.id.clone(),
                    reason: error.to_string(),
                })?;
                Ok(regex.is_match(text))
            }
            RuleMatcher::Builtin { name } => (self.builtin_matcher)(name, text),
        }
    }
}

fn sanitize_error(error: GuardianError) -> String {
    match error {
        GuardianError::InvalidRegex { reason, .. } => format!("无效正则表达式：{reason}"),
        GuardianError::UnsupportedBuiltin { name } => format!("不支持的内置匹配器：{name}"),
        GuardianError::NonTextContent => "非文本内容".to_string(),
        GuardianError::TextTooLong { max } => format!("文本超过最大扫描长度：{max}"),
        GuardianError::RuleLoad(message) => message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RuleConditions, RuleMatcher};

    fn rule(id: &str, matcher: RuleMatcher, action: ProtectionAction) -> Rule {
        Rule {
            id: id.to_string(),
            name: id.to_string(),
            description: None,
            enabled: true,
            priority: 10,
            matcher,
            conditions: RuleConditions::default(),
            action,
            risk_level: RiskLevel::High,
        }
    }

    #[test]
    fn exact_match_detects_normalized_text() {
        let engine = RuleEngine::new(vec![rule(
            "exact",
            RuleMatcher::Exact {
                value: "secret token".to_string(),
            },
            ProtectionAction::Mask {
                preserve_start: 2,
                preserve_end: 2,
                replacement: "****".to_string(),
            },
        )]);

        let decision = engine.scan(&ClipboardItem::text("  secret\t token  "));
        assert_eq!(decision.matched_rules[0].rule_id, "exact");
    }

    #[test]
    fn contains_match_is_case_insensitive_by_default() {
        let engine = RuleEngine::new(vec![rule(
            "contains",
            RuleMatcher::Contains {
                value: "api_key".to_string(),
            },
            ProtectionAction::Notify,
        )]);

        let decision = engine.scan(&ClipboardItem::text("Demo API_KEY value"));
        assert_eq!(decision.matched_rules.len(), 1);
    }

    #[test]
    fn regex_match_detects_pattern() {
        let engine = RuleEngine::new(vec![rule(
            "regex",
            RuleMatcher::Regex {
                pattern: r"demo-[0-9]{4}".to_string(),
            },
            ProtectionAction::AskUser,
        )]);

        let decision = engine.scan(&ClipboardItem::text("value demo-1234"));
        assert_eq!(decision.action, ProtectionAction::AskUser);
    }

    #[test]
    fn invalid_regex_is_reported_without_panic() {
        let engine = RuleEngine::new(vec![rule(
            "bad-regex",
            RuleMatcher::Regex {
                pattern: "(".to_string(),
            },
            ProtectionAction::ClearImmediately,
        )]);

        let decision = engine.scan(&ClipboardItem::text("anything"));
        assert_eq!(decision.action, ProtectionAction::Allow);
        assert_eq!(decision.evaluation_errors.len(), 1);
    }

    #[test]
    fn stricter_action_wins_conflict() {
        let engine = RuleEngine::new(vec![
            rule(
                "notify",
                RuleMatcher::Contains {
                    value: "demo".to_string(),
                },
                ProtectionAction::Notify,
            ),
            rule(
                "clear",
                RuleMatcher::Contains {
                    value: "demo".to_string(),
                },
                ProtectionAction::ClearImmediately,
            ),
        ]);

        let decision = engine.scan(&ClipboardItem::text("demo"));
        assert_eq!(decision.action, ProtectionAction::ClearImmediately);
    }

    #[test]
    fn disabled_rule_does_not_trigger() {
        let mut disabled = rule(
            "disabled",
            RuleMatcher::Contains {
                value: "demo".to_string(),
            },
            ProtectionAction::ClearImmediately,
        );
        disabled.enabled = false;
        let engine = RuleEngine::new(vec![disabled]);

        let decision = engine.scan(&ClipboardItem::text("demo"));
        assert_eq!(decision.action, ProtectionAction::Allow);
    }

    #[test]
    fn empty_text_is_allowed() {
        let engine = RuleEngine::new(Vec::new());
        let decision = engine.scan(&ClipboardItem::text("   "));
        assert_eq!(decision.action, ProtectionAction::Allow);
    }

    #[test]
    fn overlong_text_returns_notify_without_preview() {
        let engine = RuleEngine::new(Vec::new()).with_config(EngineConfig {
            max_scan_bytes: 8,
            regex_max_chars: 8,
        });
        let decision = engine.scan(&ClipboardItem::text("this text is intentionally too long"));
        assert_eq!(decision.action, ProtectionAction::Notify);
        assert!(decision.allowed);
        assert!(decision.safe_preview.is_none());
    }

    #[test]
    fn json_rule_deserializes() {
        let json = r#"{
          "id": "demo-json",
          "name": "Demo JSON",
          "enabled": true,
          "priority": 5,
          "matcher": { "type": "contains", "value": "demo" },
          "conditions": { "content_types": ["text"], "case_sensitive": false, "max_length": 64 },
          "action": { "type": "notify" },
          "risk_level": "medium"
        }"#;

        let parsed: Rule = serde_json::from_str(json).expect("valid test rule");
        assert_eq!(parsed.id, "demo-json");
    }

    #[test]
    fn decision_preview_does_not_leak_full_sensitive_source() {
        let sensitive = "demo-secret-value-123456";
        let engine = RuleEngine::new(vec![rule(
            "secret",
            RuleMatcher::Contains {
                value: "secret".to_string(),
            },
            ProtectionAction::Mask {
                preserve_start: 2,
                preserve_end: 2,
                replacement: "****".to_string(),
            },
        )]);

        let decision = engine.scan(&ClipboardItem::text(sensitive));
        assert_ne!(decision.safe_preview.as_deref(), Some(sensitive));
        assert!(!format!("{decision:?}").contains(sensitive));
    }

    #[test]
    fn builtin_matcher_can_be_injected() {
        let engine = RuleEngine::new(vec![rule(
            "builtin",
            RuleMatcher::Builtin {
                name: "demo_builtin".to_string(),
            },
            ProtectionAction::Notify,
        )])
        .with_builtin_matcher(|name, text| Ok(name == "demo_builtin" && text.contains("demo")));

        let decision = engine.scan(&ClipboardItem::text("demo"));
        assert_eq!(decision.matched_rules.len(), 1);
    }
}
