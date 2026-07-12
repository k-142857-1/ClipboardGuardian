use std::{fs, path::PathBuf};

use guardian_core::Rule;
use guardian_rules::validator::validate_rule;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const STORAGE_DIRECTORY: &str = "Clipboard Guardian";
const STORAGE_FILE: &str = "guardian-data.json";
const MAX_CUSTOM_RULES: usize = 256;

#[derive(Debug, Default, Deserialize, Serialize)]
struct StoredLocalData {
    agreement_version: Option<String>,
    custom_rules: Vec<Rule>,
}

#[derive(Debug, Serialize)]
pub struct LocalDataResponse {
    agreement_version: Option<String>,
    custom_rules: Vec<Rule>,
    storage_path: String,
}

#[tauri::command]
pub fn load_local_data(app: AppHandle) -> Result<LocalDataResponse, String> {
    let path = storage_path(&app)?;
    let data = read_data(&path)?;
    validate_custom_rules(&data.custom_rules)?;

    Ok(LocalDataResponse {
        agreement_version: data.agreement_version,
        custom_rules: data.custom_rules,
        storage_path: path.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
pub fn save_custom_rules(app: AppHandle, rules: Vec<Rule>) -> Result<(), String> {
    validate_custom_rules(&rules)?;
    let path = storage_path(&app)?;
    let mut data = read_data(&path)?;
    data.custom_rules = rules;
    write_data(&path, &data)
}

#[tauri::command]
pub fn set_agreement_version(app: AppHandle, version: Option<String>) -> Result<(), String> {
    if version.as_ref().is_some_and(|value| value.len() > 64) {
        return Err("协议版本号过长".to_string());
    }

    let path = storage_path(&app)?;
    let mut data = read_data(&path)?;
    data.agreement_version = version;
    write_data(&path, &data)
}

fn storage_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .download_dir()
        .map(|path| path.join(STORAGE_DIRECTORY).join(STORAGE_FILE))
        .map_err(|error| format!("无法获取用户下载目录：{error}"))
}

fn read_data(path: &PathBuf) -> Result<StoredLocalData, String> {
    if !path.exists() {
        return Ok(StoredLocalData::default());
    }

    let contents =
        fs::read_to_string(path).map_err(|error| format!("无法读取本地配置文件：{error}"))?;
    serde_json::from_str(&contents).map_err(|error| format!("本地配置文件格式无效：{error}"))
}

fn write_data(path: &PathBuf, data: &StoredLocalData) -> Result<(), String> {
    let parent = path.parent().ok_or_else(|| "本地配置路径无效".to_string())?;
    fs::create_dir_all(parent).map_err(|error| format!("无法创建本地配置目录：{error}"))?;

    let contents = serde_json::to_string_pretty(data)
        .map_err(|error| format!("无法序列化本地配置：{error}"))?;
    fs::write(path, contents).map_err(|error| format!("无法写入本地配置文件：{error}"))
}

fn validate_custom_rules(rules: &[Rule]) -> Result<(), String> {
    if rules.len() > MAX_CUSTOM_RULES {
        return Err(format!("自定义规则不能超过 {MAX_CUSTOM_RULES} 条"));
    }

    for rule in rules {
        if !rule.id.starts_with("custom.") {
            return Err("自定义规则 ID 必须以 custom. 开头".to_string());
        }
        if let Err(issues) = validate_rule(rule) {
            let message = issues.first().map(|issue| issue.message.as_str()).unwrap_or("规则无效");
            return Err(format!("自定义规则校验失败：{message}"));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use guardian_core::{ProtectionAction, RiskLevel, RuleConditions, RuleMatcher};

    #[test]
    fn rejects_non_custom_rule() {
        let rule = Rule {
            id: "builtin.fake".to_string(),
            name: "Fake".to_string(),
            description: None,
            enabled: true,
            priority: 1,
            matcher: RuleMatcher::Contains { value: "example".to_string() },
            conditions: RuleConditions::default(),
            action: ProtectionAction::Notify,
            risk_level: RiskLevel::Low,
        };

        assert!(validate_custom_rules(&[rule]).is_err());
    }
}
