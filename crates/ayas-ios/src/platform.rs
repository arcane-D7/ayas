#![cfg_attr(target_os = "ios", allow(unsafe_code))]

use ayas_platform::{
    Capabilities, NotifyOutcome, PermissionState, Platform, PlatformError, SafeArea, ThemeMode,
};
#[cfg(target_os = "ios")]
use objc2_foundation::MainThreadMarker;
use std::{
    any::Any,
    sync::{
        Arc,
        atomic::{AtomicI8, Ordering},
    },
};

#[cfg(target_os = "ios")]
use block2::RcBlock;
#[cfg(target_os = "ios")]
use std::sync::mpsc;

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

#[cfg(target_os = "ios")]
mod av_foundation {
    // SAFETY: AVFoundation is a required iOS system framework; this link declaration adds no symbols.
    #[link(name = "AVFoundation", kind = "framework")]
    unsafe extern "C" {}

    use super::*;

    pub(super) fn camera_or_microphone(name: &str) -> Option<PermissionState> {
        let media = match name {
            "camera" => "vide",
            "microphone" => "soun",
            _ => return None,
        };
        let media = objc2_foundation::NSString::from_str(media);
        let class = objc2::runtime::AnyClass::get("AVCaptureDevice")?;
        // SAFETY: The class exists when AVFoundation is linked, and this selector is part of AVCaptureDevice.
        let status: isize =
            unsafe { objc2::msg_send![class, authorizationStatusForMediaType: &*media] };
        Some(map_av_status(status))
    }

    pub(super) fn request_camera_or_microphone(name: &str) -> Option<PermissionState> {
        let media = match name {
            "camera" => "vide",
            "microphone" => "soun",
            _ => return None,
        };
        let media = objc2_foundation::NSString::from_str(media);
        let class = objc2::runtime::AnyClass::get("AVCaptureDevice")?;
        let (sender, receiver) = mpsc::channel();
        let handler: RcBlock<dyn Fn(objc2::runtime::Bool)> =
            RcBlock::new(move |granted: objc2::runtime::Bool| {
                let state = if granted.as_bool() {
                    PermissionState::Granted
                } else {
                    PermissionState::Denied
                };
                let _ = sender.send(state);
            });
        // SAFETY: AVFoundation is linked and exposes this selector; the copied block remains valid for the callback.
        unsafe {
            let _: () = objc2::msg_send![class, requestAccessForMediaType: &*media completionHandler: &*handler];
        }
        Some(
            receiver
                .recv_timeout(std::time::Duration::from_millis(3000))
                .unwrap_or_default(),
        )
    }
}

#[cfg(target_os = "ios")]
mod photos_permissions {
    use super::*;

    pub(super) fn status() -> PermissionState {
        use objc2_photos::{PHAccessLevel, PHPhotoLibrary};
        // SAFETY: Photos framework is linked by objc2-photos; status query is a class method.
        let status =
            unsafe { PHPhotoLibrary::authorizationStatusForAccessLevel(PHAccessLevel::ReadWrite) };
        map_photos_status(status.0 as i8)
    }

    pub(super) fn request() -> PermissionState {
        use objc2_photos::{PHAccessLevel, PHAuthorizationStatus, PHPhotoLibrary};
        let (sender, receiver) = mpsc::channel();
        let handler: RcBlock<dyn Fn(PHAuthorizationStatus)> =
            RcBlock::new(move |status: PHAuthorizationStatus| {
                let _ = sender.send(map_photos_status(status.0 as i8));
            });
        // SAFETY: Photos framework is linked; request API copies its completion block.
        unsafe {
            PHPhotoLibrary::requestAuthorizationForAccessLevel_handler(
                PHAccessLevel::ReadWrite,
                &handler,
            );
        }
        receiver
            .recv_timeout(std::time::Duration::from_millis(3000))
            .unwrap_or_default()
    }
}

/// Cloneable service handle passed to Ayas applications. UIKit-backed handles are main-thread-only;
/// the raw view wrapper is `Send + Sync` solely to satisfy the platform escape-hatch trait.
#[derive(Debug, Clone)]
pub struct IosPlatform {
    safe_area: SafeArea,
    theme: ThemeMode,
    notification_state: Arc<AtomicI8>,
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
            notification_state: Arc::new(AtomicI8::new(0)),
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
            notification_state: Arc::new(AtomicI8::new(0)),
            handles: Some(PlatformHandles {
                view: view as *const objc2_ui_kit::UIView as usize,
            }),
        }
    }
    #[cfg(target_os = "ios")]
    pub(crate) fn update_theme(&mut self, theme: ThemeMode) {
        self.theme = theme;
    }
    #[cfg(target_os = "ios")]
    pub(crate) fn update_safe_area(&mut self, safe_area: SafeArea) {
        self.safe_area = safe_area;
    }
    fn notification_state(&self) -> PermissionState {
        state_from_code(self.notification_state.load(Ordering::Acquire))
    }
    #[cfg(target_os = "ios")]
    fn has_view_handle(&self) -> bool {
        self.handles.is_some()
    }
    #[cfg(target_os = "ios")]
    fn refresh_notification_permission(&self) {
        use objc2_user_notifications::UNUserNotificationCenter;
        let cached = Arc::clone(&self.notification_state);
        let handler = RcBlock::new(
            move |settings: std::ptr::NonNull<objc2_user_notifications::UNNotificationSettings>| {
                // SAFETY: UserNotifications supplies a live settings object to this callback.
                let status = unsafe { settings.as_ref().authorizationStatus() };
                cached.store(notification_status_code(status.0 as i8), Ordering::Release);
            },
        );
        // SAFETY: The center API is available on iOS; completion is retained for the call.
        unsafe {
            let center = UNUserNotificationCenter::currentNotificationCenter();
            center.getNotificationSettingsWithCompletionHandler(&handler);
        }
    }
    #[cfg(target_os = "ios")]
    fn request_notification_permission_inner(&self) -> PermissionState {
        use objc2_user_notifications::{UNAuthorizationOptions, UNUserNotificationCenter};
        let (sender, receiver) = mpsc::channel();
        let cached = Arc::clone(&self.notification_state);
        let handler: RcBlock<dyn Fn(objc2::runtime::Bool, *mut objc2_foundation::NSError)> =
            RcBlock::new(
                move |granted: objc2::runtime::Bool, _error: *mut objc2_foundation::NSError| {
                    let state = if granted.as_bool() {
                        PermissionState::Granted
                    } else {
                        PermissionState::Denied
                    };
                    cached.store(if granted.as_bool() { 2 } else { 1 }, Ordering::Release);
                    let _ = sender.send(state);
                },
            );
        // SAFETY: UserNotifications owns the asynchronous authorization operation and block.
        unsafe {
            let center = UNUserNotificationCenter::currentNotificationCenter();
            center.requestAuthorizationWithOptions_completionHandler(
                UNAuthorizationOptions::UNAuthorizationOptionAlert
                    | UNAuthorizationOptions::UNAuthorizationOptionSound
                    | UNAuthorizationOptions::UNAuthorizationOptionBadge,
                &handler,
            );
        }
        receiver
            .recv_timeout(std::time::Duration::from_millis(3000))
            .unwrap_or_default()
    }
    #[cfg(target_os = "ios")]
    fn schedule_notification(&self, title: &str, body: &str) -> Result<(), PlatformError> {
        use objc2::{ClassType, msg_send_id, rc::Retained};
        use objc2_foundation::NSString;
        use objc2_user_notifications::{
            UNMutableNotificationContent, UNNotificationRequest, UNUserNotificationCenter,
        };
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        // SAFETY: NSObject's new initializer creates a valid mutable content instance.
        let content: Retained<UNMutableNotificationContent> =
            unsafe { msg_send_id![UNMutableNotificationContent::class(), new] };
        let title = NSString::from_str(title);
        let body = NSString::from_str(body);
        // SAFETY: Content is a fresh mutable notification object.
        unsafe {
            content.setTitle(&title);
            content.setBody(&body);
        }
        let identifier =
            NSString::from_str(&format!("ayas-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
        // SAFETY: Nil trigger means immediate local notification scheduling.
        let request: Retained<UNNotificationRequest> = unsafe {
            UNNotificationRequest::requestWithIdentifier_content_trigger(
                &identifier,
                &content,
                None,
            )
        };
        // SAFETY: The notification center accepts this valid request; no completion is needed.
        unsafe {
            UNUserNotificationCenter::currentNotificationCenter()
                .addNotificationRequest_withCompletionHandler(&request, None);
        }
        Ok(())
    }
    #[cfg(target_os = "ios")]
    fn view(&self) -> Option<&objc2_ui_kit::UIView> {
        MainThreadMarker::new()?;
        let pointer = self.handles.as_ref()?.view as *const objc2_ui_kit::UIView;
        // SAFETY: The UIKit view is retained by the application window while its platform handle is in use.
        unsafe { pointer.as_ref() }
    }
}

#[cfg(any(target_os = "ios", test))]
fn map_av_status(status: isize) -> PermissionState {
    match status {
        1 | 2 => PermissionState::Denied,
        3 => PermissionState::Granted,
        _ => PermissionState::NotDetermined,
    }
}

#[cfg(any(target_os = "ios", test))]
fn map_photos_status(status: i8) -> PermissionState {
    match status {
        1 | 2 => PermissionState::Denied,
        3 | 4 => PermissionState::Granted,
        _ => PermissionState::NotDetermined,
    }
}

fn state_from_code(code: i8) -> PermissionState {
    match code {
        1 => PermissionState::Denied,
        2 => PermissionState::Granted,
        _ => PermissionState::NotDetermined,
    }
}

#[cfg(any(target_os = "ios", test))]
fn notification_status_code(status: i8) -> i8 {
    match status {
        1 => 1,
        2..=4 => 2,
        _ => 0,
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
            notifications: true,
            haptics: true,
            permissions: true,
            back_gesture: true,
            theme_change_events: true,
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
    fn notify(&self, title: &str, body: &str) -> Result<NotifyOutcome, PlatformError> {
        #[cfg(target_os = "ios")]
        if self.has_view_handle() {
            if self.notification_state() != PermissionState::Granted {
                return Err(PlatformError::Unsupported(
                    "notifications not authorized".into(),
                ));
            }
            self.schedule_notification(title, body)?;
            return Ok(NotifyOutcome::System);
        }
        let _ = (title, body);
        Err(PlatformError::Unsupported("notify".into()))
    }
    fn vibrate(&self, _ms: u32) -> Result<(), PlatformError> {
        #[cfg(target_os = "ios")]
        if let Some(mtm) = MainThreadMarker::new().filter(|_| self.has_view_handle()) {
            use objc2_ui_kit::{UIImpactFeedbackGenerator, UIImpactFeedbackStyle};
            // SAFETY: MainThreadMarker authorizes UIKit allocation on this thread.
            let generator: objc2::rc::Retained<UIImpactFeedbackGenerator> = unsafe {
                objc2::msg_send_id![
                    mtm.alloc::<UIImpactFeedbackGenerator>(),
                    initWithStyle: UIImpactFeedbackStyle::Medium
                ]
            };
            // SAFETY: Generator is used on the main thread and is valid after initialization.
            unsafe {
                generator.prepare();
                generator.impactOccurred();
            }
            return Ok(());
        }
        Err(PlatformError::Unsupported("vibrate".into()))
    }
    fn has_permission(&self, name: &str) -> PermissionState {
        // iOS accepts exactly: camera, microphone, and photos.
        #[cfg(target_os = "ios")]
        {
            match name {
                "camera" | "microphone" => av_foundation::camera_or_microphone(name)
                    .unwrap_or(PermissionState::NotDetermined),
                "photos" => photos_permissions::status(),
                _ => PermissionState::NotDetermined,
            }
        }
        #[cfg(not(target_os = "ios"))]
        {
            let _ = name;
            PermissionState::NotDetermined
        }
    }
    fn request_permission(&self, name: &str) -> Result<PermissionState, PlatformError> {
        #[cfg(target_os = "ios")]
        {
            let state = match name {
                "camera" | "microphone" => av_foundation::request_camera_or_microphone(name),
                "photos" => Some(photos_permissions::request()),
                _ => None,
            };
            state.ok_or_else(|| PlatformError::Unsupported(format!("permission {name}")))
        }
        #[cfg(not(target_os = "ios"))]
        {
            Err(PlatformError::Unsupported(format!("permission {name}")))
        }
    }
    fn notification_permission(&self) -> PermissionState {
        #[cfg(target_os = "ios")]
        if self.has_view_handle() {
            self.refresh_notification_permission();
        }
        self.notification_state()
    }
    fn request_notification_permission(&self) -> Result<PermissionState, PlatformError> {
        #[cfg(target_os = "ios")]
        if self.has_view_handle() {
            return Ok(self.request_notification_permission_inner());
        }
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
        assert!(capabilities.notifications);
        assert!(capabilities.back_gesture);
        assert!(capabilities.haptics);
        assert!(capabilities.permissions);
        assert!(capabilities.theme_change_events);
        assert!(!capabilities.lifecycle);
    }

    #[test]
    fn maps_av_permission_statuses() {
        assert_eq!(map_av_status(0), PermissionState::NotDetermined);
        assert_eq!(map_av_status(1), PermissionState::Denied);
        assert_eq!(map_av_status(2), PermissionState::Denied);
        assert_eq!(map_av_status(3), PermissionState::Granted);
        assert_eq!(map_av_status(9), PermissionState::NotDetermined);
    }

    #[test]
    fn maps_photos_permission_statuses() {
        assert_eq!(map_photos_status(0), PermissionState::NotDetermined);
        assert_eq!(map_photos_status(1), PermissionState::Denied);
        assert_eq!(map_photos_status(2), PermissionState::Denied);
        assert_eq!(map_photos_status(3), PermissionState::Granted);
        assert_eq!(map_photos_status(4), PermissionState::Granted);
        assert_eq!(map_photos_status(9), PermissionState::NotDetermined);
    }

    #[test]
    fn unknown_and_host_permission_fallbacks() {
        let platform = IosPlatform::default();
        assert_eq!(
            platform.has_permission("unknown"),
            PermissionState::NotDetermined
        );
        assert!(matches!(
            platform.request_permission("unknown"),
            Err(PlatformError::Unsupported(message)) if message == "permission unknown"
        ));
        #[cfg(not(target_os = "ios"))]
        for name in ["camera", "microphone", "photos"] {
            assert_eq!(
                platform.has_permission(name),
                PermissionState::NotDetermined
            );
            assert!(matches!(
                platform.request_permission(name),
                Err(PlatformError::Unsupported(_))
            ));
        }
    }

    #[test]
    fn maps_notification_authorization_states() {
        assert_eq!(notification_status_code(0), 0);
        assert_eq!(notification_status_code(1), 1);
        assert_eq!(notification_status_code(2), 2);
        assert_eq!(notification_status_code(3), 2);
        assert_eq!(notification_status_code(4), 2);
        assert_eq!(state_from_code(2), PermissionState::Granted);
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
