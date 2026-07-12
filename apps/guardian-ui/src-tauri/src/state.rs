use guardian_core::{PlatformCapabilities, ProtectionDecision, Rule};
use guardian_platform::CurrentPlatformClipboardAdapter;
use guardian_service::ProtectionCoordinator;
use guardian_storage::GuardianConfig;

pub struct GuardianState {
    default_rules: Vec<Rule>,
    coordinator: ProtectionCoordinator<CurrentPlatformClipboardAdapter>,
    capabilities: PlatformCapabilities,
}

impl GuardianState {
    pub fn new() -> Self {
        let rules = guardian_rules::default_rules();
        Self {
            coordinator: ProtectionCoordinator::new(
                guardian_rules::engine_from_rules(rules.clone()),
                CurrentPlatformClipboardAdapter,
                GuardianConfig::default(),
            ),
            default_rules: rules,
            capabilities: guardian_platform::current_platform_capabilities(),
        }
    }

    pub fn scan_text(&self, text: &str, custom_rules: Vec<Rule>) -> ProtectionDecision {
        let custom_rules = self.accepted_custom_rules(custom_rules);
        if custom_rules.is_empty() {
            return self.coordinator.scan_text(text);
        }

        let mut rules = self.default_rules.clone();
        rules.extend(custom_rules);
        guardian_rules::engine_from_rules(rules).scan(&guardian_core::ClipboardItem::text(text))
    }

    pub fn default_rules(&self) -> Vec<Rule> {
        self.default_rules.clone()
    }

    pub fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }

    fn accepted_custom_rules(&self, rules: Vec<Rule>) -> Vec<Rule> {
        use std::collections::HashSet;

        let mut ids: HashSet<String> =
            self.default_rules.iter().map(|rule| rule.id.clone()).collect();
        rules
            .into_iter()
            .take(256)
            .filter(|rule| rule.id.starts_with("custom."))
            .filter(|rule| guardian_rules::validator::validate_rule(rule).is_ok())
            .filter(|rule| ids.insert(rule.id.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guardian_core::{ProtectionAction, RiskLevel, RuleConditions, RuleMatcher};

    fn custom_rule(id: &str) -> Rule {
        Rule {
            id: id.to_string(),
            name: "虚构测试规则".to_string(),
            description: None,
            enabled: true,
            priority: 200,
            matcher: RuleMatcher::Contains { value: "synthetic-secret".to_string() },
            conditions: RuleConditions::default(),
            action: ProtectionAction::ClearImmediately,
            risk_level: RiskLevel::High,
        }
    }

    #[test]
    fn valid_custom_rule_participates_in_scan() {
        let state = GuardianState::new();
        let decision =
            state.scan_text("synthetic-secret-value", vec![custom_rule("custom.synthetic-secret")]);

        assert!(decision
            .matched_rules
            .iter()
            .any(|rule| rule.rule_id == "custom.synthetic-secret"));
    }

    #[test]
    fn rule_without_custom_namespace_is_ignored() {
        let state = GuardianState::new();
        let decision =
            state.scan_text("synthetic-secret-value", vec![custom_rule("builtin.shadow")]);

        assert!(!decision.matched_rules.iter().any(|rule| rule.rule_id == "builtin.shadow"));
    }
}
