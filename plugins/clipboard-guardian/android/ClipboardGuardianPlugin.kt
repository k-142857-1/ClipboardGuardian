package dev.clipboard.guardian

/**
 * Android adapter skeleton for Clipboard Guardian.
 *
 * Android background clipboard restrictions are platform privacy behavior, not an
 * application failure. Phase 1 intentionally avoids accessibility-service based
 * workarounds and only plans foreground user-triggered flows.
 */
class ClipboardGuardianPlugin {
    fun scanForegroundText(text: String): ClipboardGuardianResult {
        return ClipboardGuardianResult(
            handled = text.isNotBlank(),
            message = "Foreground scan should delegate to the Rust rule engine in a later phase."
        )
    }

    fun safeCopyPlaceholder(text: String): ClipboardGuardianResult {
        val handled = text.isNotEmpty()
        return ClipboardGuardianResult(
            handled = handled,
            message = "Future Android support may set sensitive clipboard flags when available."
        )
    }
}

data class ClipboardGuardianResult(
    val handled: Boolean,
    val message: String
)
