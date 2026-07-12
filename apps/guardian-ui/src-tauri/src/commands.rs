use crate::state::GuardianState;
use guardian_core::{PlatformCapabilities, ProtectionDecision, Rule};
use guardian_rules::validator::{validate_rule as validate_rule_model, ValidationIssue};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct RuleValidationResponse {
    pub valid: bool,
    pub issues: Vec<ValidationIssue>,
}

#[tauri::command]
pub fn scan_text(
    text: String,
    custom_rules: Option<Vec<Rule>>,
    state: State<GuardianState>,
) -> ProtectionDecision {
    state.scan_text(&text, custom_rules.unwrap_or_default())
}

#[tauri::command]
pub fn get_default_rules(state: State<GuardianState>) -> Vec<Rule> {
    state.default_rules()
}

#[tauri::command]
pub fn validate_rule(rule: Rule) -> RuleValidationResponse {
    match validate_rule_model(&rule) {
        Ok(()) => RuleValidationResponse { valid: true, issues: Vec::new() },
        Err(issues) => RuleValidationResponse { valid: false, issues },
    }
}

#[tauri::command]
pub fn get_platform_capabilities(state: State<GuardianState>) -> PlatformCapabilities {
    state.capabilities()
}
