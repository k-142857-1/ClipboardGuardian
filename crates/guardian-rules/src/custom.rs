use crate::validator::{validate_rule, ValidationIssue};
use guardian_core::Rule;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleLoadReport {
    pub rules: Vec<Rule>,
    pub issues: Vec<ValidationIssue>,
}

#[derive(Debug, Error)]
pub enum CustomRuleError {
    #[error("custom rule json must be an array of rule objects")]
    ExpectedArray,
    #[error("custom rule json is invalid: {0}")]
    InvalidJson(String),
}

pub fn load_rules_from_json(input: &str) -> Result<RuleLoadReport, CustomRuleError> {
    let values: Vec<serde_json::Value> =
        serde_json::from_str(input).map_err(|error| CustomRuleError::InvalidJson(error.to_string()))?;

    let mut rules = Vec::new();
    let mut issues = Vec::new();

    for value in values {
        match serde_json::from_value::<Rule>(value) {
            Ok(rule) => match validate_rule(&rule) {
                Ok(()) => rules.push(rule),
                Err(mut rule_issues) => issues.append(&mut rule_issues),
            },
            Err(error) => issues.push(ValidationIssue {
                field: "rule".to_string(),
                message: error.to_string(),
            }),
        }
    }

    Ok(RuleLoadReport { rules, issues })
}
