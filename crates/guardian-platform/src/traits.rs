use guardian_core::{ClipboardItem, PlatformCapabilities};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("clipboard content is empty")]
    Empty,
    #[error("clipboard capability is unsupported: {0}")]
    Unsupported(&'static str),
    #[error("clipboard operation failed without exposing clipboard content")]
    OperationFailed,
}

pub trait ClipboardAdapter {
    fn read(&self) -> Result<ClipboardItem, ClipboardError>;
    fn write(&self, item: &ClipboardItem) -> Result<(), ClipboardError>;
    fn clear(&self) -> Result<(), ClipboardError>;
    fn capabilities(&self) -> PlatformCapabilities;
}

/// Stable adapter type used by higher layers before a platform implementation
/// is selected. It delegates to the current desktop adapter and therefore keeps
/// unsupported operations explicit during phase 1.
#[derive(Debug, Default, Clone, Copy)]
pub struct CurrentPlatformClipboardAdapter;

impl ClipboardAdapter for CurrentPlatformClipboardAdapter {
    fn read(&self) -> Result<ClipboardItem, ClipboardError> {
        #[cfg(target_os = "windows")]
        {
            return crate::windows::WindowsClipboardAdapter.read();
        }
        #[cfg(target_os = "macos")]
        {
            return crate::macos::MacosClipboardAdapter.read();
        }
        #[cfg(target_os = "linux")]
        {
            return crate::linux::LinuxClipboardAdapter.read();
        }
        #[allow(unreachable_code)]
        Err(ClipboardError::Unsupported("current platform clipboard read"))
    }

    fn write(&self, item: &ClipboardItem) -> Result<(), ClipboardError> {
        #[cfg(target_os = "windows")]
        {
            return crate::windows::WindowsClipboardAdapter.write(item);
        }
        #[cfg(target_os = "macos")]
        {
            return crate::macos::MacosClipboardAdapter.write(item);
        }
        #[cfg(target_os = "linux")]
        {
            return crate::linux::LinuxClipboardAdapter.write(item);
        }
        #[allow(unreachable_code)]
        Err(ClipboardError::Unsupported("current platform clipboard write"))
    }

    fn clear(&self) -> Result<(), ClipboardError> {
        #[cfg(target_os = "windows")]
        {
            return crate::windows::WindowsClipboardAdapter.clear();
        }
        #[cfg(target_os = "macos")]
        {
            return crate::macos::MacosClipboardAdapter.clear();
        }
        #[cfg(target_os = "linux")]
        {
            return crate::linux::LinuxClipboardAdapter.clear();
        }
        #[allow(unreachable_code)]
        Err(ClipboardError::Unsupported("current platform clipboard clear"))
    }

    fn capabilities(&self) -> PlatformCapabilities {
        crate::current_platform_capabilities()
    }
}

pub trait ClipboardListener {
    fn is_supported(&self) -> bool;
    fn start(&self) -> Result<(), ClipboardError>;
    fn stop(&self) -> Result<(), ClipboardError>;
}

#[derive(Clone)]
pub struct MockClipboardAdapter {
    item: Arc<Mutex<Option<ClipboardItem>>>,
    capabilities: PlatformCapabilities,
}

impl MockClipboardAdapter {
    pub fn new() -> Self {
        Self {
            item: Arc::new(Mutex::new(None)),
            capabilities: PlatformCapabilities {
                platform: "mock".to_string(),
                can_read_text: true,
                can_write_text: true,
                can_clear: true,
                can_listen_background: false,
                can_notify: false,
                supports_sensitive_clipboard_flag: false,
                limitations: vec!["Mock 适配器仅用于测试，不连接系统剪贴板。".to_string()],
            },
        }
    }
}

impl Default for MockClipboardAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ClipboardAdapter for MockClipboardAdapter {
    fn read(&self) -> Result<ClipboardItem, ClipboardError> {
        self.item
            .lock()
            .map_err(|_| ClipboardError::OperationFailed)?
            .clone()
            .ok_or(ClipboardError::Empty)
    }

    fn write(&self, item: &ClipboardItem) -> Result<(), ClipboardError> {
        *self.item.lock().map_err(|_| ClipboardError::OperationFailed)? = Some(item.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), ClipboardError> {
        *self.item.lock().map_err(|_| ClipboardError::OperationFailed)? = None;
        Ok(())
    }

    fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_clipboard_adapter_round_trips_text_and_clears() {
        let adapter = MockClipboardAdapter::new();
        let item = ClipboardItem::text("local test only");

        adapter.write(&item).expect("write");
        assert_eq!(adapter.read().expect("read"), item);
        adapter.clear().expect("clear");
        assert!(matches!(adapter.read(), Err(ClipboardError::Empty)));
    }
}
