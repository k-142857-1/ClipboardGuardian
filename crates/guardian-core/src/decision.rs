use crate::{MatchedRule, ProtectionAction, ProtectionDecision, RiskLevel};
use std::cmp::Ordering;

pub const ACTION_ORDER: &[(&str, u8)] = &[
    ("allow", 0),
    ("notify", 1),
    ("ask_user", 2),
    ("mask", 3),
    ("replace", 4),
    ("clear_after", 5),
    ("clear_immediately", 6),
];

pub fn action_severity(action: &ProtectionAction) -> u8 {
    match action {
        ProtectionAction::Allow => 0,
        ProtectionAction::Notify => 1,
        ProtectionAction::AskUser => 2,
        ProtectionAction::Mask { .. } => 3,
        ProtectionAction::Replace { .. } => 4,
        ProtectionAction::ClearAfter { .. } => 5,
        ProtectionAction::ClearImmediately => 6,
    }
}

pub fn resolve_matches(mut matches: Vec<MatchedRule>, safe_preview: String) -> ProtectionDecision {
    if matches.is_empty() {
        return ProtectionDecision::allow("未命中已启用规则");
    }

    matches.sort_by(compare_match);
    let selected = matches.last().expect("matches is not empty").clone();
    let risk_level = matches
        .iter()
        .map(|matched| matched.risk_level)
        .max()
        .unwrap_or(RiskLevel::None);

    ProtectionDecision {
        allowed: matches!(selected.action, ProtectionAction::Allow | ProtectionAction::Notify),
        risk_level,
        action: selected.action,
        matched_rules: matches,
        safe_preview: Some(safe_preview),
        reason: format!("命中规则 {}，已按动作严格程度和优先级选择建议动作。", selected.rule_id),
        evaluation_errors: Vec::new(),
    }
}

fn compare_match(left: &MatchedRule, right: &MatchedRule) -> Ordering {
    action_severity(&left.action)
        .cmp(&action_severity(&right.action))
        .then(left.priority.cmp(&right.priority))
        .then(left.risk_level.cmp(&right.risk_level))
        .then(left.rule_id.cmp(&right.rule_id))
}
