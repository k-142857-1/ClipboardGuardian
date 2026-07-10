use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardianConfig {
    pub protection_enabled: bool,
    pub default_clear_seconds: u64,
    pub local_event_history_enabled: bool,
}

impl Default for GuardianConfig {
    fn default() -> Self {
        Self {
            protection_enabled: true,
            default_clear_seconds: 30,
            local_event_history_enabled: false,
        }
    }
}
