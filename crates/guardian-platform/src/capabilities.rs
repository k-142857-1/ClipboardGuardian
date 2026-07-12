use guardian_core::PlatformCapabilities;

pub fn current_platform_capabilities() -> PlatformCapabilities {
    #[cfg(target_os = "windows")]
    {
        return PlatformCapabilities {
            platform: "windows".to_string(),
            can_read_text: false,
            can_write_text: false,
            can_clear: false,
            can_listen_background: false,
            can_notify: false,
            supports_sensitive_clipboard_flag: false,
            limitations: vec!["Windows 真实剪贴板适配尚未实现，当前仅暴露能力模型。".to_string()],
        };
    }

    #[cfg(target_os = "macos")]
    {
        return PlatformCapabilities {
            platform: "macos".to_string(),
            can_read_text: false,
            can_write_text: false,
            can_clear: false,
            can_listen_background: false,
            can_notify: false,
            supports_sensitive_clipboard_flag: false,
            limitations: vec!["macOS 真实剪贴板适配尚未实现，当前仅暴露能力模型。".to_string()],
        };
    }

    #[cfg(target_os = "linux")]
    {
        return PlatformCapabilities {
            platform: "linux".to_string(),
            can_read_text: false,
            can_write_text: false,
            can_clear: false,
            can_listen_background: false,
            can_notify: false,
            supports_sensitive_clipboard_flag: false,
            limitations: vec![
                "Linux 真实剪贴板适配尚未实现。".to_string(),
                "Wayland 环境必须按系统隐私限制降级，不绕过后台访问限制。".to_string(),
            ],
        };
    }

    #[cfg(target_os = "android")]
    {
        return PlatformCapabilities {
            platform: "android".to_string(),
            can_read_text: false,
            can_write_text: false,
            can_clear: false,
            can_listen_background: false,
            can_notify: false,
            supports_sensitive_clipboard_flag: true,
            limitations: vec![
                "Android 后台剪贴板限制属于系统隐私机制，第一阶段仅规划前台能力。".to_string()
            ],
        };
    }

    #[cfg(any(target_os = "ios", target_os = "tvos", target_os = "visionos"))]
    {
        return PlatformCapabilities {
            platform: "ios".to_string(),
            can_read_text: false,
            can_write_text: false,
            can_clear: false,
            can_listen_background: false,
            can_notify: false,
            supports_sensitive_clipboard_flag: false,
            limitations: vec!["iOS 不提供通用后台剪贴板监听能力，必须由用户主动触发。".to_string()],
        };
    }

    #[allow(unreachable_code)]
    PlatformCapabilities::conservative("unknown")
}
