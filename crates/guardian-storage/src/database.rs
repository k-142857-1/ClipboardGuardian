use guardian_core::{ProtectionAction, RiskLevel};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub timestamp: String,
    pub rule_id: String,
    pub risk_level: RiskLevel,
    pub action: ProtectionAction,
}

#[derive(Debug, Default)]
pub struct InMemoryEventStore {
    events: Vec<HistoryEvent>,
}

impl InMemoryEventStore {
    pub fn push_metadata(&mut self, event: HistoryEvent) {
        self.events.push(event);
    }

    pub fn events(&self) -> &[HistoryEvent] {
        &self.events
    }
}
