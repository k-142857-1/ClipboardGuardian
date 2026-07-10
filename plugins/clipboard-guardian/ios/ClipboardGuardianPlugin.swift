import Foundation

/// iOS adapter skeleton for Clipboard Guardian.
///
/// iOS clipboard and background execution limits are system privacy behavior,
/// not application errors. Phase 1 only models user-initiated paste/copy and
/// future Share Extension flows.
public final class ClipboardGuardianPlugin {
    public init() {}

    public func scanUserInitiatedText(_ text: String) -> ClipboardGuardianResult {
        ClipboardGuardianResult(
            handled: !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
            message: "Future iOS support should delegate to the Rust rule engine when invoked by the user."
        )
    }

    public func safeCopyPlaceholder(_ text: String) -> ClipboardGuardianResult {
        ClipboardGuardianResult(
            handled: !text.isEmpty,
            message: "Background clipboard monitoring is intentionally not claimed on iOS."
        )
    }
}

public struct ClipboardGuardianResult {
    public let handled: Bool
    public let message: String
}
