pub mod builtin;
pub mod custom;
pub mod validator;

use guardian_core::{Rule, RuleEngine};

pub const DEFAULT_RULES_JSON: &str = include_str!("../rules/defaults.json");

pub fn default_rules() -> Vec<Rule> {
    serde_json::from_str(DEFAULT_RULES_JSON).expect("bundled default rules must be valid")
}

pub fn engine_from_rules(rules: Vec<Rule>) -> RuleEngine {
    RuleEngine::new(rules).with_builtin_matcher(builtin::matches_builtin)
}

pub fn default_engine() -> RuleEngine {
    engine_from_rules(default_rules())
}

#[cfg(test)]
mod tests {
    use super::*;
    use guardian_core::{ClipboardItem, ProtectionAction};

    #[test]
    fn default_rules_load() {
        let rules = default_rules();
        assert!(rules.len() >= 7);
    }

    #[test]
    fn jwt_format_is_recognized() {
        let decision = default_engine().scan(&ClipboardItem::text(
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJkZW1vIn0.signature_demo",
        ));
        assert!(decision.matched_rules.iter().any(|rule| rule.rule_id == "builtin.jwt"));
    }

    #[test]
    fn luhn_valid_candidate_matches_and_invalid_candidate_does_not() {
        let valid = "4111 1111 1111 1111";
        let invalid = "4111 1111 1111 1112";

        assert!(builtin::bank_card::contains_luhn_card(valid));
        assert!(!builtin::bank_card::contains_luhn_card(invalid));
    }

    #[test]
    fn default_engine_uses_strictest_matching_action() {
        let decision = default_engine().scan(&ClipboardItem::text(
            "postgres://demo_user:demo_pass@localhost:5432/demo_db",
        ));
        assert!(matches!(
            decision.action,
            ProtectionAction::ClearImmediately | ProtectionAction::ClearAfter { .. }
        ));
    }
}
