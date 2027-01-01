//! iOS platform services, currently host-testable and not yet UIKit-backed.

use ayas_platform::{Capabilities, Platform, PlatformError, SafeArea, ThemeMode};
use std::any::Any;

/// Cloneable service handle passed to Ayas applications.
#[derive(Debug, Clone)]
pub struct IosPlatform {
    safe_area: SafeArea,
    theme: ThemeMode,
}

impl Default for IosPlatform {
    fn default() -> Self {
        Self {
            safe_area: SafeArea::default(),
            theme: ThemeMode::Light,
        }
    }
}

impl IosPlatform {
    /// Creates a host-testable platform handle with the supplied environment values.
    pub fn new(safe_area: SafeArea, theme: ThemeMode) -> Self {
        Self { safe_area, theme }
    }
}

impl Platform for IosPlatform {
    fn name(&self) -> &'static str {
        "ios"
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            touch: false,
            ime: false,
            a11y: false,
            notifications: false,
            back_gesture: false,
            ..Capabilities::default()
        }
    }
    fn safe_area(&self) -> SafeArea {
        self.safe_area
    }
    fn theme(&self) -> ThemeMode {
        self.theme
    }
    fn clipboard_get(&self) -> Result<String, PlatformError> {
        Err(PlatformError::Unsupported("clipboard_get".into()))
    }
    fn clipboard_set(&self, _text: &str) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("clipboard_set".into()))
    }
    fn notify(&self, _title: &str, _body: &str) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("notify".into()))
    }
    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        if !crate::url::is_allowed_url(url) {
            return Err(PlatformError::Other("URL scheme is not allowed".into()));
        }
        Err(PlatformError::Unsupported("open_url".into()))
    }
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)> {
        None
    }
}
