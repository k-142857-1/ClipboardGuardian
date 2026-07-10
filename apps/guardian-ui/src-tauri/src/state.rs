use guardian_core::{ClipboardItem, PlatformCapabilities, ProtectionDecision, Rule};

pub struct GuardianState {
    default_rules: Vec<Rule>,
    capabilities: PlatformCapabilities,
}

impl GuardianState {
    pub fn new() -> Self {
        Self {
            default_rules: guardian_rules::default_rules(),
            capabilities: guardian_platform::current_platform_capabilities(),
        }
    }

    pub fn scan_text(&self, text: &str) -> ProtectionDecision {
        guardian_rules::engine_from_rules(self.default_rules.clone()).scan(&ClipboardItem::text(text))
    }

    pub fn default_rules(&self) -> Vec<Rule> {
        self.default_rules.clone()
    }

    pub fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }
}
