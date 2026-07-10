use guardian_core::{PlatformCapabilities, ProtectionDecision, Rule};
use guardian_platform::CurrentPlatformClipboardAdapter;
use guardian_service::ProtectionCoordinator;
use guardian_storage::GuardianConfig;

pub struct GuardianState {
    coordinator: ProtectionCoordinator<CurrentPlatformClipboardAdapter>,
    capabilities: PlatformCapabilities,
}

impl GuardianState {
    pub fn new() -> Self {
        let rules = guardian_rules::default_rules();
        Self {
            coordinator: ProtectionCoordinator::new(
                guardian_rules::engine_from_rules(rules),
                CurrentPlatformClipboardAdapter,
                GuardianConfig::default(),
            ),
            capabilities: guardian_platform::current_platform_capabilities(),
        }
    }

    pub fn scan_text(&self, text: &str) -> ProtectionDecision {
        self.coordinator.scan_text(text)
    }

    pub fn default_rules(&self) -> Vec<Rule> {
        self.coordinator.rules().to_vec()
    }

    pub fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }
}
