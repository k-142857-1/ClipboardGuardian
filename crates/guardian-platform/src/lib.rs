pub mod capabilities;
pub mod linux;
pub mod macos;
pub mod traits;
pub mod windows;

pub use capabilities::current_platform_capabilities;
pub use traits::{
    ClipboardAdapter, ClipboardError, ClipboardListener, CurrentPlatformClipboardAdapter,
    MockClipboardAdapter,
};
