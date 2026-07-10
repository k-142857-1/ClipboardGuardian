use crate::{ClipboardAdapter, ClipboardError};
use guardian_core::{ClipboardItem, PlatformCapabilities};

pub struct LinuxClipboardAdapter;

impl ClipboardAdapter for LinuxClipboardAdapter {
    fn read(&self) -> Result<ClipboardItem, ClipboardError> {
        Err(ClipboardError::Unsupported("linux clipboard read"))
    }

    fn write(&self, _item: &ClipboardItem) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported("linux clipboard write"))
    }

    fn clear(&self) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported("linux clipboard clear"))
    }

    fn capabilities(&self) -> PlatformCapabilities {
        crate::current_platform_capabilities()
    }
}
