use guardian_core::{Rule, RuleMatcher};
use regex::Regex;
use serde::{Deserialize, Serialize};

pub const MAX_REGEX_SCAN_LENGTH: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub field: String,
    pub message: String,
}

pub fn validate_rule(rule: &Rule) -> Result<(), Vec<ValidationIssue>> {
    let mut issues = Vec::new();

    if rule.id.trim().is_empty() {
        issues.push(issue("id", "规则 ID 不能为空"));
    }
    if rule.name.trim().is_empty() {
        issues.push(issue("name", "规则名称不能为空"));
    }

    match &rule.matcher {
        RuleMatcher::Exact { value } | RuleMatcher::Contains { value } if value.is_empty() => {
            issues.push(issue("matcher.value", "匹配文本不能为空"));
        }
        RuleMatcher::Regex { pattern } => {
            if pattern.is_empty() {
                issues.push(issue("matcher.pattern", "正则表达式不能为空"));
            } else if let Err(error) = Regex::new(pattern) {
                issues.push(issue("matcher.pattern", &format!("无效正则表达式：{error}")));
            }

            match rule.conditions.max_length {
                Some(max) if max <= MAX_REGEX_SCAN_LENGTH => {}
                Some(_) => issues.push(issue(
                    "conditions.max_length",
                    "正则规则的最大扫描长度不能超过 65536 字符",
                )),
                None => issues.push(issue(
                    "conditions.max_length",
                    "正则规则必须声明最大扫描长度，降低灾难性回溯和资源消耗风险",
                )),
            }
        }
        RuleMatcher::Builtin { name } if name.trim().is_empty() => {
            issues.push(issue("matcher.name", "内置匹配器名称不能为空"));
        }
        _ => {}
    }

    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

fn issue(field: &str, message: &str) -> ValidationIssue {
    ValidationIssue {
        field: field.to_string(),
        message: message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guardian_core::{ProtectionAction, RiskLevel, RuleConditions};

    #[test]
    fn invalid_regex_reports_issue() {
        let rule = Rule {
            id: "bad".to_string(),
            name: "Bad".to_string(),
            description: None,
            enabled: true,
            priority: 1,
            matcher: RuleMatcher::Regex {
                pattern: "(".to_string(),
            },
            conditions: RuleConditions {
                max_length: Some(128),
                ..RuleConditions::default()
            },
            action: ProtectionAction::Notify,
            risk_level: RiskLevel::Medium,
        };

        assert!(validate_rule(&rule).is_err());
    }
}
