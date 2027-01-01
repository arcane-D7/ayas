//! Desktop implementation of the platform capability contract.

use ayas_platform::{
    Capabilities, NotifyOutcome, PermissionState, Platform, PlatformError, SafeArea, ThemeMode,
};
use std::{
    any::Any,
    process::{Command, Stdio},
    sync::{Arc, RwLock},
};
use winit::window::Window;

/// Native handles exposed by a desktop platform.
#[derive(Debug, Clone)]
pub struct DesktopHandles {
    /// Shared native window.
    pub window: Arc<Window>,
}

/// Cloneable service handle for the current desktop host.
#[derive(Clone)]
pub struct DesktopPlatform {
    inner: Arc<Inner>,
}
struct Inner {
    handles: DesktopHandles,
    theme: RwLock<ThemeMode>,
}
impl std::fmt::Debug for DesktopPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopPlatform")
            .field("theme", &self.theme())
            .finish()
    }
}
impl DesktopPlatform {
    pub(crate) fn new(window: Arc<Window>, theme: ThemeMode) -> Self {
        Self {
            inner: Arc::new(Inner {
                handles: DesktopHandles { window },
                theme: RwLock::new(theme),
            }),
        }
    }
    pub(crate) fn set_theme(&self, theme: ThemeMode) {
        if let Ok(mut current) = self.inner.theme.write() {
            *current = theme;
        }
    }
    /// Copies text to the system clipboard using the native clipboard backend.
    pub fn clipboard_set(&self, text: &str) -> Result<(), PlatformError> {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.set_text(text.to_owned()))
            .map_err(platform_error)
    }
    /// Reads text from the system clipboard using the native clipboard backend.
    pub fn clipboard_get(&self) -> Result<String, PlatformError> {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| clipboard.get_text())
            .map_err(platform_error)
    }
}
fn platform_error(error: impl std::fmt::Display) -> PlatformError {
    PlatformError::Other(format!("desktop platform: {error}"))
}

/// Validates URL schemes accepted by the desktop opener.
pub fn validate_open_url(url: &str) -> Result<(), PlatformError> {
    if url.is_empty()
        || url.trim().is_empty()
        || url.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(PlatformError::Other("invalid URL".into()));
    }
    let (scheme, rest) = url
        .split_once(':')
        .ok_or_else(|| PlatformError::Other("URL must be absolute".into()))?;
    if rest.is_empty()
        || !matches!(
            scheme.to_ascii_lowercase().as_str(),
            "http" | "https" | "mailto"
        )
    {
        return Err(PlatformError::Other("unsupported URL scheme".into()));
    }
    Ok(())
}
fn spawn_detached(program: &str, args: &[&str]) -> Result<(), PlatformError> {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(platform_error)
}
impl Platform for DesktopPlatform {
    fn name(&self) -> &'static str {
        "desktop"
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            pointer: true,
            hover: true,
            ime: true,
            notifications: true,
            wheel: true,
            ..Capabilities::default()
        }
    }
    fn safe_area(&self) -> SafeArea {
        SafeArea::default()
    }
    fn theme(&self) -> ThemeMode {
        self.inner
            .theme
            .read()
            .map_or(ThemeMode::Light, |theme| *theme)
    }
    fn clipboard_get(&self) -> Result<String, PlatformError> {
        DesktopPlatform::clipboard_get(self)
    }
    fn clipboard_set(&self, text: &str) -> Result<(), PlatformError> {
        DesktopPlatform::clipboard_set(self, text)
    }
    fn notify(&self, title: &str, body: &str) -> Result<NotifyOutcome, PlatformError> {
        spawn_detached("notify-send", &[title, body])?;
        Ok(NotifyOutcome::System)
    }
    fn vibrate(&self, _ms: u32) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("vibrate".into()))
    }
    fn has_permission(&self, _name: &str) -> PermissionState {
        PermissionState::NotDetermined
    }
    fn request_permission(&self, _name: &str) -> Result<PermissionState, PlatformError> {
        Err(PlatformError::Unsupported("request_permission".into()))
    }
    fn notification_permission(&self) -> PermissionState {
        PermissionState::Granted
    }
    fn request_notification_permission(&self) -> Result<PermissionState, PlatformError> {
        Ok(PermissionState::Granted)
    }
    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        validate_open_url(url)?;
        spawn_detached("xdg-open", &[url])
    }
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)> {
        Some(&self.inner.handles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_handle_is_send_and_sync() {
        fn assert_traits<T: Send + Sync>() {}
        assert_traits::<DesktopPlatform>();
        assert_traits::<DesktopHandles>();
    }

    #[test]
    fn url_validation_accepts_only_safe_absolute_schemes() {
        for url in [
            "https://example.com",
            "http://localhost",
            "mailto:a@example.com",
        ] {
            assert!(validate_open_url(url).is_ok());
        }
        for url in [
            "",
            "   ",
            "/tmp/a",
            "file:///tmp/a",
            "javascript:alert(1)",
            "https://bad host",
        ] {
            assert!(validate_open_url(url).is_err(), "{url}");
        }
    }
}

#[cfg(all(test, feature = "platform-tests"))]
mod platform_test {
    #[test]
    fn clipboard_roundtrip_under_x11() {
        let result = arboard::Clipboard::new().and_then(|mut clipboard| {
            clipboard.set_text("ayas platform test")?;
            clipboard.get_text()
        });
        match result {
            Ok(value) => {
                assert_eq!(value, "ayas platform test");
                println!("platform: clipboard roundtrip ok");
            }
            Err(error) => panic!("platform: clipboard roundtrip failed: {error}"),
        }
    }
}
