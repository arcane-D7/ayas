#![cfg_attr(target_os = "ios", allow(unsafe_code))]
//! iOS platform services with a host-testable fallback.

use ayas_platform::{
    Capabilities, NotifyOutcome, PermissionState, Platform, PlatformError, SafeArea, ThemeMode,
};
#[cfg(target_os = "ios")]
use objc2_foundation::MainThreadMarker;
use std::any::Any;

#[cfg(target_os = "ios")]
use objc2_ui_kit::UITraitEnvironment;

#[cfg(target_os = "ios")]
#[derive(Debug, Clone)]
struct PlatformHandles {
    view: usize,
}
#[cfg(target_os = "ios")]
// SAFETY: UIKit operations using this pointer are restricted to the main thread.
unsafe impl Send for PlatformHandles {}
#[cfg(target_os = "ios")]
// SAFETY: UIKit operations using this pointer are restricted to the main thread.
unsafe impl Sync for PlatformHandles {}

/// Cloneable service handle passed to Ayas applications. UIKit-backed handles are main-thread-only;
/// the raw view wrapper is `Send + Sync` solely to satisfy the platform escape-hatch trait.
#[derive(Debug, Clone)]
pub struct IosPlatform {
    safe_area: SafeArea,
    theme: ThemeMode,
    #[cfg(target_os = "ios")]
    handles: Option<PlatformHandles>,
}

impl Default for IosPlatform {
    fn default() -> Self {
        Self::new(SafeArea::default(), ThemeMode::Light)
    }
}
impl IosPlatform {
    /// Creates a host-testable platform handle with the supplied environment values.
    pub fn new(safe_area: SafeArea, theme: ThemeMode) -> Self {
        Self {
            safe_area,
            theme,
            #[cfg(target_os = "ios")]
            handles: None,
        }
    }
    /// Creates a UIKit-backed platform handle; its methods must be called on the main thread.
    #[cfg(target_os = "ios")]
    pub(crate) fn from_view(view_ptr: *mut objc2_ui_kit::UIView, safe_area: SafeArea) -> Self {
        if MainThreadMarker::new().is_none() {
            return Self::new(safe_area, ThemeMode::Light);
        }
        let Some(view) = (unsafe { view_ptr.as_ref() }) else {
            return Self::new(safe_area, ThemeMode::Light);
        };
        let style = unsafe { view.traitCollection().userInterfaceStyle() };
        let theme = if style == objc2_ui_kit::UIUserInterfaceStyle::Dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Self {
            safe_area,
            theme,
            handles: Some(PlatformHandles {
                view: view as *const objc2_ui_kit::UIView as usize,
            }),
        }
    }
    #[cfg(target_os = "ios")]
    pub(crate) fn update_safe_area(&mut self, safe_area: SafeArea) {
        self.safe_area = safe_area;
    }
    #[cfg(target_os = "ios")]
    fn view(&self) -> Option<&objc2_ui_kit::UIView> {
        MainThreadMarker::new()?;
        let pointer = self.handles.as_ref()?.view as *const objc2_ui_kit::UIView;
        // SAFETY: The UIKit view is retained by the application window while its platform handle is in use.
        unsafe { pointer.as_ref() }
    }
}

impl Platform for IosPlatform {
    fn name(&self) -> &'static str {
        "ios"
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            touch: true,
            ime: false,
            a11y: true,
            notifications: false,
            back_gesture: false,
            ..Capabilities::default()
        }
    }
    fn safe_area(&self) -> SafeArea {
        self.safe_area
    }
    fn theme(&self) -> ThemeMode {
        #[cfg(target_os = "ios")]
        if let Some(view) = self.view() {
            // SAFETY: UIKit trait collection is read on main thread by platform callers.
            let style = unsafe { view.traitCollection().userInterfaceStyle() };
            return if style == objc2_ui_kit::UIUserInterfaceStyle::Dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
        }
        self.theme
    }
    fn clipboard_get(&self) -> Result<String, PlatformError> {
        #[cfg(target_os = "ios")]
        if MainThreadMarker::new().is_some() {
            // SAFETY: UIPasteboard is accessed on the UIKit main thread.
            let board = unsafe { objc2_ui_kit::UIPasteboard::generalPasteboard() };
            return Ok(
                unsafe { board.string() }.map_or_else(String::new, |value| value.to_string())
            );
        }
        Err(PlatformError::Unsupported("clipboard_get".into()))
    }
    fn clipboard_set(&self, text: &str) -> Result<(), PlatformError> {
        #[cfg(target_os = "ios")]
        if MainThreadMarker::new().is_some() {
            let value = objc2_foundation::NSString::from_str(text);
            // SAFETY: UIPasteboard is accessed on the UIKit main thread.
            let board = unsafe { objc2_ui_kit::UIPasteboard::generalPasteboard() };
            unsafe {
                board.setString(Some(&value));
            }
            return Ok(());
        }
        let _ = text;
        Err(PlatformError::Unsupported("clipboard_set".into()))
    }
    fn notify(&self, _title: &str, _body: &str) -> Result<NotifyOutcome, PlatformError> {
        Err(PlatformError::Unsupported("notify".into()))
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
        PermissionState::NotDetermined
    }
    fn request_notification_permission(&self) -> Result<PermissionState, PlatformError> {
        Err(PlatformError::Unsupported(
            "request_notification_permission".into(),
        ))
    }
    #[allow(deprecated)]
    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        if !crate::url::is_allowed_url(url) {
            return Err(PlatformError::Other("URL scheme is not allowed".into()));
        }
        #[cfg(target_os = "ios")]
        if let Some(mtm) = MainThreadMarker::new() {
            let string = objc2_foundation::NSString::from_str(url);
            // SAFETY: URL parsing and UIApplication URL dispatch occur on UIKit's main thread.
            let Some(url) = (unsafe { objc2_foundation::NSURL::URLWithString(&string) }) else {
                return Err(PlatformError::Other("invalid URL".into()));
            };
            let app = objc2_ui_kit::UIApplication::sharedApplication(mtm);
            if unsafe { app.openURL(&url) } {
                return Ok(());
            }
            return Err(PlatformError::Other("UIApplication rejected URL".into()));
        }
        Err(PlatformError::Unsupported("open_url".into()))
    }
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)> {
        #[cfg(target_os = "ios")]
        {
            self.handles
                .as_ref()
                .map(|handles| handles as &(dyn Any + Send + Sync))
        }
        #[cfg(not(target_os = "ios"))]
        {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_wired_input_capabilities() {
        let capabilities = IosPlatform::default().capabilities();
        assert!(capabilities.touch);
        assert!(capabilities.a11y);
        assert!(!capabilities.ime);
        assert!(!capabilities.notifications);
        assert!(!capabilities.back_gesture);
        assert!(!capabilities.haptics);
        assert!(!capabilities.permissions);
        assert!(!capabilities.theme_change_events);
        assert!(!capabilities.lifecycle);
    }

    #[test]
    fn permission_queries_are_not_determined_and_requests_are_unsupported() {
        let platform = IosPlatform::default();
        assert_eq!(
            platform.has_permission("camera"),
            PermissionState::NotDetermined
        );
        assert_eq!(
            platform.notification_permission(),
            PermissionState::NotDetermined
        );
        assert!(matches!(
            platform.request_permission("camera"),
            Err(PlatformError::Unsupported(_))
        ));
        assert!(matches!(
            platform.request_notification_permission(),
            Err(PlatformError::Unsupported(_))
        ));
    }

    #[test]
    fn unsupported_platform_operations_report_unsupported() {
        let platform = IosPlatform::default();
        assert!(matches!(
            platform.vibrate(10),
            Err(PlatformError::Unsupported(_))
        ));
        assert!(matches!(
            platform.notify("title", "body"),
            Err(PlatformError::Unsupported(_))
        ));
    }
}
