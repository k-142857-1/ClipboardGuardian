use guardian_core::{ClipboardItem, ProtectionAction, ProtectionDecision, Rule, RuleEngine};
use guardian_platform::{ClipboardAdapter, ClipboardError};
use guardian_storage::GuardianConfig;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionExecution {
    NoChange,
    NotificationRequired,
    UserConfirmationRequired,
    ClipboardUpdated,
    ClipboardCleared,
    ClearScheduled { seconds: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectionOutcome {
    pub decision: ProtectionDecision,
    pub execution: ActionExecution,
}

#[derive(Debug, Error)]
pub enum CoordinatorError {
    #[error(transparent)]
    Clipboard(#[from] ClipboardError),
    #[error("the selected action requires text clipboard content")]
    TextRequired,
}

/// Coordinates rule evaluation and immediate clipboard mutations without
/// coupling the pure rule engine to a concrete operating-system API.
pub struct ProtectionCoordinator<A> {
    engine: RuleEngine,
    adapter: A,
    config: GuardianConfig,
}

impl<A> ProtectionCoordinator<A>
where
    A: ClipboardAdapter,
{
    pub fn new(engine: RuleEngine, adapter: A, config: GuardianConfig) -> Self {
        Self { engine, adapter, config }
    }

    pub fn rules(&self) -> &[Rule] {
        self.engine.rules()
    }

    pub fn config(&self) -> &GuardianConfig {
        &self.config
    }

    pub fn scan_text(&self, text: &str) -> ProtectionDecision {
        self.evaluate(&ClipboardItem::text(text))
    }

    pub fn process_current(&self) -> Result<ProtectionOutcome, CoordinatorError> {
        let item = self.adapter.read()?;
        let decision = self.evaluate(&item);
        let execution = self.execute_immediate_action(&item, &decision)?;

        Ok(ProtectionOutcome { decision, execution })
    }

    fn evaluate(&self, item: &ClipboardItem) -> ProtectionDecision {
        if !self.config.protection_enabled {
            return ProtectionDecision::allow("保护已在设置中停用");
        }

        self.engine.scan(item)
    }

    fn execute_immediate_action(
        &self,
        item: &ClipboardItem,
        decision: &ProtectionDecision,
    ) -> Result<ActionExecution, CoordinatorError> {
        match &decision.action {
            ProtectionAction::Allow => Ok(ActionExecution::NoChange),
            ProtectionAction::Notify => Ok(ActionExecution::NotificationRequired),
            ProtectionAction::AskUser => Ok(ActionExecution::UserConfirmationRequired),
            ProtectionAction::Mask {
                preserve_start,
                preserve_end,
                replacement,
            } => {
                let source = item.text.as_deref().ok_or(CoordinatorError::TextRequired)?;
                let masked = mask_text(source, *preserve_start, *preserve_end, replacement);
                self.adapter.write(&ClipboardItem::text(masked))?;
                Ok(ActionExecution::ClipboardUpdated)
            }
            ProtectionAction::Replace { replacement } => {
                self.adapter.write(&ClipboardItem::text(replacement.clone()))?;
                Ok(ActionExecution::ClipboardUpdated)
            }
            ProtectionAction::ClearAfter { seconds } => {
                Ok(ActionExecution::ClearScheduled { seconds: *seconds })
            }
            ProtectionAction::ClearImmediately => {
                self.adapter.clear()?;
                Ok(ActionExecution::ClipboardCleared)
            }
        }
    }
}

fn mask_text(
    source: &str,
    preserve_start: usize,
    preserve_end: usize,
    replacement: &str,
) -> String {
    let chars: Vec<char> = source.chars().collect();
    if chars.len() <= preserve_start.saturating_add(preserve_end) {
        return replacement.to_string();
    }

    let start: String = chars.iter().take(preserve_start).collect();
    let end: String = chars.iter().skip(chars.len() - preserve_end).collect();
    format!("{start}{replacement}{end}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use guardian_core::{RiskLevel, RuleConditions, RuleMatcher};
    use guardian_platform::MockClipboardAdapter;

    fn rule(action: ProtectionAction) -> Rule {
        Rule {
            id: "test.secret".to_string(),
            name: "Synthetic secret".to_string(),
            description: None,
            enabled: true,
            priority: 100,
            matcher: RuleMatcher::Contains {
                value: "demo-secret".to_string(),
            },
            conditions: RuleConditions::default(),
            action,
            risk_level: RiskLevel::High,
        }
    }

    fn coordinator(
        adapter: MockClipboardAdapter,
        action: ProtectionAction,
    ) -> ProtectionCoordinator<MockClipboardAdapter> {
        ProtectionCoordinator::new(
            RuleEngine::new(vec![rule(action)]),
            adapter,
            GuardianConfig::default(),
        )
    }

    #[test]
    fn clear_immediately_removes_the_current_item() {
        let adapter = MockClipboardAdapter::new();
        adapter
            .write(&ClipboardItem::text("demo-secret-value"))
            .expect("seed mock clipboard");
        let service = coordinator(adapter.clone(), ProtectionAction::ClearImmediately);

        let outcome = service.process_current().expect("process clipboard");

        assert_eq!(outcome.execution, ActionExecution::ClipboardCleared);
        assert!(matches!(adapter.read(), Err(ClipboardError::Empty)));
    }

    #[test]
    fn mask_rewrites_without_returning_the_source() {
        let source = "demo-secret-value";
        let adapter = MockClipboardAdapter::new();
        adapter.write(&ClipboardItem::text(source)).expect("seed mock clipboard");
        let service = coordinator(
            adapter.clone(),
            ProtectionAction::Mask {
                preserve_start: 2,
                preserve_end: 2,
                replacement: "****".to_string(),
            },
        );

        let outcome = service.process_current().expect("process clipboard");
        let rewritten = adapter.read().expect("read rewritten clipboard");

        assert_eq!(outcome.execution, ActionExecution::ClipboardUpdated);
        assert_eq!(rewritten.text.as_deref(), Some("de****ue"));
        assert!(!format!("{outcome:?}").contains(source));
    }

    #[test]
    fn delayed_clear_is_a_plan_and_does_not_clear_early() {
        let adapter = MockClipboardAdapter::new();
        let item = ClipboardItem::text("demo-secret-value");
        adapter.write(&item).expect("seed mock clipboard");
        let service = coordinator(
            adapter.clone(),
            ProtectionAction::ClearAfter { seconds: 15 },
        );

        let outcome = service.process_current().expect("process clipboard");

        assert_eq!(outcome.execution, ActionExecution::ClearScheduled { seconds: 15 });
        assert_eq!(adapter.read().expect("clipboard remains"), item);
    }

    #[test]
    fn disabled_protection_never_mutates_the_clipboard() {
        let adapter = MockClipboardAdapter::new();
        let item = ClipboardItem::text("demo-secret-value");
        adapter.write(&item).expect("seed mock clipboard");
        let mut config = GuardianConfig::default();
        config.protection_enabled = false;
        let service = ProtectionCoordinator::new(
            RuleEngine::new(vec![rule(ProtectionAction::ClearImmediately)]),
            adapter.clone(),
            config,
        );

        let outcome = service.process_current().expect("process clipboard");

        assert_eq!(outcome.execution, ActionExecution::NoChange);
        assert_eq!(adapter.read().expect("clipboard remains"), item);
    }
}
