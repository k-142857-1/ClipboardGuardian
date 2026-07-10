use crate::{ClipboardAdapter, ClipboardError};
use guardian_core::{ClipboardItem, PlatformCapabilities};

pub struct WindowsClipboardAdapter;

impl ClipboardAdapter for WindowsClipboardAdapter {
    fn read(&self) -> Result<ClipboardItem, ClipboardError> {
        Err(ClipboardError::Unsupported("windows clipboard read"))
    }

    fn write(&self, _item: &ClipboardItem) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported("windows clipboard write"))
    }

    fn clear(&self) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported("windows clipboard clear"))
    }

    fn capabilities(&self) -> PlatformCapabilities {
        crate::current_platform_capabilities()
    }
}
