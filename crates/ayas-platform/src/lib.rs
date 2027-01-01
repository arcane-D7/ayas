#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Platform capability contracts and an in-memory implementation for tests.

use std::any::Any;
use std::cell::RefCell;
use std::fmt;

/// Features reported by a platform implementation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capabilities {
    /// A pointer input device is available.
    pub pointer: bool,
    /// Touch input is available.
    pub touch: bool,
    /// Hover input is available.
    pub hover: bool,
    /// A virtual keyboard is available.
    pub virtual_keyboard: bool,
    /// Input method editing is available.
    pub ime: bool,
    /// Accessibility services are available.
    pub a11y: bool,
    /// A system back gesture is available.
    pub back_gesture: bool,
    /// System notifications are available.
    pub notifications: bool,
    /// A wheel input device is available.
    pub wheel: bool,
    /// Multiple simultaneous touch points are available.
    pub multi_touch: bool,
    /// Haptic feedback is available.
    pub haptics: bool,
    /// Runtime permissions can be queried or requested.
    pub permissions: bool,
    /// The host emits theme change events.
    pub theme_change_events: bool,
    /// The host emits lifecycle events.
    pub lifecycle: bool,
}

/// Insets from the usable content area, in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SafeArea {
    /// Top inset.
    pub top: f32,
    /// Right inset.
    pub right: f32,
    /// Bottom inset.
    pub bottom: f32,
    /// Left inset.
    pub left: f32,
}

/// Preferred system appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    /// Light appearance.
    Light,
    /// Dark appearance.
    Dark,
}

/// Permission state reported by a platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PermissionState {
    /// Access has been granted.
    Granted,
    /// Access has been denied.
    Denied,
    /// The platform has not determined the permission state.
    #[default]
    NotDetermined,
}

/// How a notification was presented by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyOutcome {
    /// A transient in-app or system toast was shown.
    Toast,
    /// A system notification was submitted.
    System,
}

/// A change in platform state delivered to a native application.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlatformChange {
    /// System appearance changed.
    Theme(ThemeMode),
    /// Safe-area insets changed.
    SafeArea(SafeArea),
    /// The on-screen keyboard height changed, in logical pixels.
    ImeHeight(f32),
}

/// A platform operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    /// The operation is not applicable on this platform or is forbidden at runtime.
    /// Permission denial is represented by [`PermissionState`], not this error.
    Unsupported(String),
    /// Another platform-specific error occurred.
    Other(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(message) => write!(formatter, "unsupported: {message}"),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for PlatformError {}

/// Host services used by renderers and native applications.
pub trait Platform {
    /// Stable platform name for diagnostics.
    fn name(&self) -> &'static str;
    /// Current feature flags.
    fn capabilities(&self) -> Capabilities;
    /// Current safe-area insets.
    fn safe_area(&self) -> SafeArea;
    /// Current system theme.
    fn theme(&self) -> ThemeMode;
    /// Read the clipboard text.
    fn clipboard_get(&self) -> Result<String, PlatformError>;
    /// Replace the clipboard text.
    fn clipboard_set(&self, text: &str) -> Result<(), PlatformError>;
    /// Show a system notification and report whether it was a toast or system notification.
    fn notify(&self, title: &str, body: &str) -> Result<NotifyOutcome, PlatformError>;
    /// Trigger haptic feedback for the requested duration in milliseconds.
    /// The default is appropriate only for platforms without haptic support.
    fn vibrate(&self, _ms: u32) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported("vibrate".into()))
    }
    /// Read permission state without prompting; denial is a state, not an error.
    fn has_permission(&self, _name: &str) -> PermissionState {
        PermissionState::NotDetermined
    }
    /// Request a named permission from the operating system.
    fn request_permission(&self, _name: &str) -> Result<PermissionState, PlatformError> {
        Err(PlatformError::Unsupported("request_permission".into()))
    }
    /// Read current system notification permission state.
    fn notification_permission(&self) -> PermissionState {
        PermissionState::NotDetermined
    }
    /// Request system notification permission.
    fn request_notification_permission(&self) -> Result<PermissionState, PlatformError> {
        Err(PlatformError::Unsupported(
            "request_notification_permission".into(),
        ))
    }
    /// Ask the host to open a URL.
    fn open_url(&self, url: &str) -> Result<(), PlatformError>;
    /// Optional host-specific handle for integrations that need an escape hatch.
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)>;
}

/// Recorded host calls exposed by [`MockPlatform`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MockCall {
    /// A notification request.
    Notify {
        /// Notification heading.
        title: String,
        /// Notification message.
        body: String,
    },
    /// A URL request.
    OpenUrl(String),
    /// A vibration request in milliseconds.
    Vibrate(u32),
    /// A permission request.
    RequestPermission(String),
    /// A notification permission request.
    RequestNotificationPermission,
}

/// In-memory platform implementation intended for tests.
pub struct MockPlatform {
    capabilities: RefCell<Capabilities>,
    safe_area: RefCell<SafeArea>,
    theme: RefCell<ThemeMode>,
    clipboard: RefCell<String>,
    calls: RefCell<Vec<MockCall>>,
    unsupported: RefCell<Vec<&'static str>>,
    permission_states: RefCell<std::collections::HashMap<String, PermissionState>>,
    notification_permission: RefCell<PermissionState>,
    notify_outcome: RefCell<NotifyOutcome>,
    raw_handle: Option<Box<dyn Any + Send + Sync>>,
}

impl Default for MockPlatform {
    fn default() -> Self {
        Self {
            capabilities: RefCell::new(Capabilities::default()),
            safe_area: RefCell::new(SafeArea::default()),
            theme: RefCell::new(ThemeMode::Light),
            clipboard: RefCell::new(String::new()),
            calls: RefCell::new(Vec::new()),
            unsupported: RefCell::new(Vec::new()),
            permission_states: RefCell::new(std::collections::HashMap::new()),
            notification_permission: RefCell::new(PermissionState::NotDetermined),
            notify_outcome: RefCell::new(NotifyOutcome::System),
            raw_handle: None,
        }
    }
}

impl MockPlatform {
    /// Create a mock with a test value available through [`Platform::raw_handle`].
    pub fn with_raw_handle<T: Any + Send + Sync>(value: T) -> Self {
        Self {
            raw_handle: Some(Box::new(value)),
            ..Self::default()
        }
    }

    /// Configure reported capabilities.
    pub fn set_capabilities(&self, value: Capabilities) {
        *self.capabilities.borrow_mut() = value;
    }
    /// Configure safe-area insets.
    pub fn set_safe_area(&self, value: SafeArea) {
        *self.safe_area.borrow_mut() = value;
    }
    /// Configure the system theme.
    pub fn set_theme(&self, value: ThemeMode) {
        *self.theme.borrow_mut() = value;
    }
    /// Configure the state returned for a named permission.
    pub fn set_permission_state(&self, name: &str, state: PermissionState) {
        self.permission_states
            .borrow_mut()
            .insert(name.to_owned(), state);
    }
    /// Configure the system notification permission state.
    pub fn set_notification_permission(&self, state: PermissionState) {
        *self.notification_permission.borrow_mut() = state;
    }
    /// Configure the outcome returned by notification requests.
    pub fn set_notify_outcome(&self, outcome: NotifyOutcome) {
        *self.notify_outcome.borrow_mut() = outcome;
    }
    /// Mark an operation unsupported. Names are `clipboard_get`, `clipboard_set`, `notify`, `vibrate`, `request_permission`, `request_notification_permission`, or `open_url`.
    pub fn set_unsupported(&self, operation: &'static str, unsupported: bool) {
        let mut list = self.unsupported.borrow_mut();
        if unsupported && !list.contains(&operation) {
            list.push(operation);
        }
        if !unsupported {
            list.retain(|item| *item != operation);
        }
    }
    /// Return recorded notification and URL calls.
    pub fn calls(&self) -> Vec<MockCall> {
        self.calls.borrow().clone()
    }

    fn ensure_supported(&self, operation: &'static str) -> Result<(), PlatformError> {
        if self.unsupported.borrow().contains(&operation) {
            Err(PlatformError::Unsupported(operation.to_owned()))
        } else {
            Ok(())
        }
    }
}

impl Platform for MockPlatform {
    fn name(&self) -> &'static str {
        "mock"
    }
    fn capabilities(&self) -> Capabilities {
        *self.capabilities.borrow()
    }
    fn safe_area(&self) -> SafeArea {
        *self.safe_area.borrow()
    }
    fn theme(&self) -> ThemeMode {
        *self.theme.borrow()
    }
    fn clipboard_get(&self) -> Result<String, PlatformError> {
        self.ensure_supported("clipboard_get")?;
        Ok(self.clipboard.borrow().clone())
    }
    fn clipboard_set(&self, text: &str) -> Result<(), PlatformError> {
        self.ensure_supported("clipboard_set")?;
        *self.clipboard.borrow_mut() = text.to_owned();
        Ok(())
    }
    fn notify(&self, title: &str, body: &str) -> Result<NotifyOutcome, PlatformError> {
        self.ensure_supported("notify")?;
        self.calls.borrow_mut().push(MockCall::Notify {
            title: title.to_owned(),
            body: body.to_owned(),
        });
        Ok(*self.notify_outcome.borrow())
    }
    fn vibrate(&self, ms: u32) -> Result<(), PlatformError> {
        self.ensure_supported("vibrate")?;
        self.calls.borrow_mut().push(MockCall::Vibrate(ms));
        Ok(())
    }
    fn has_permission(&self, name: &str) -> PermissionState {
        self.permission_states
            .borrow()
            .get(name)
            .copied()
            .unwrap_or_default()
    }
    fn request_permission(&self, name: &str) -> Result<PermissionState, PlatformError> {
        self.ensure_supported("request_permission")?;
        self.calls
            .borrow_mut()
            .push(MockCall::RequestPermission(name.to_owned()));
        Ok(self.has_permission(name))
    }
    fn notification_permission(&self) -> PermissionState {
        *self.notification_permission.borrow()
    }
    fn request_notification_permission(&self) -> Result<PermissionState, PlatformError> {
        self.ensure_supported("request_notification_permission")?;
        self.calls
            .borrow_mut()
            .push(MockCall::RequestNotificationPermission);
        Ok(self.notification_permission())
    }
    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        self.ensure_supported("open_url")?;
        self.calls
            .borrow_mut()
            .push(MockCall::OpenUrl(url.to_owned()));
        Ok(())
    }
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)> {
        self.raw_handle.as_deref()
    }
}

#[cfg(test)]
mod tests;
