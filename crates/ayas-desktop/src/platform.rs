//! Desktop implementation of the platform capability contract.

use ayas_platform::{Capabilities, Platform, PlatformError, SafeArea, ThemeMode};
use std::any::Any;

/// Capability provider for the current desktop host.
#[derive(Debug, Default, Clone, Copy)]
pub struct DesktopPlatform;

impl Platform for DesktopPlatform {
    fn name(&self) -> &'static str {
        "desktop"
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            pointer: true,
            hover: true,
            ime: true,
            ..Capabilities::default()
        }
    }
    fn safe_area(&self) -> SafeArea {
        SafeArea::default()
    }
    fn theme(&self) -> ThemeMode {
        ThemeMode::Light
    }
    fn clipboard_get(&self) -> Result<String, PlatformError> {
        unsupported("clipboard")
    }
    fn clipboard_set(&self, _text: &str) -> Result<(), PlatformError> {
        unsupported("clipboard")
    }
    fn notify(&self, _title: &str, _body: &str) -> Result<(), PlatformError> {
        unsupported("notifications")
    }
    fn open_url(&self, _url: &str) -> Result<(), PlatformError> {
        unsupported("open_url")
    }
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)> {
        None
    }
}

fn unsupported<T>(operation: &str) -> Result<T, PlatformError> {
    Err(PlatformError::Unsupported(format!(
        "desktop {operation} integration is not configured"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_reports_supported_input_and_unsupported_services() {
        let platform = DesktopPlatform;
        let caps = platform.capabilities();
        assert!(caps.pointer && caps.hover && caps.ime);
        assert!(platform.clipboard_get().is_err());
        assert!(platform.raw_handle().is_none());
    }
}
