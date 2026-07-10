use crate::{ClipboardAdapter, ClipboardError};
use guardian_core::{ClipboardItem, PlatformCapabilities};

pub struct MacosClipboardAdapter;

impl ClipboardAdapter for MacosClipboardAdapter {
    fn read(&self) -> Result<ClipboardItem, ClipboardError> {
        Err(ClipboardError::Unsupported("macos clipboard read"))
    }

    fn write(&self, _item: &ClipboardItem) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported("macos clipboard write"))
    }

    fn clear(&self) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported("macos clipboard clear"))
    }

    fn capabilities(&self) -> PlatformCapabilities {
        crate::current_platform_capabilities()
    }
}
