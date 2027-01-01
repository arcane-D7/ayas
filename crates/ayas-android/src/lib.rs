#![deny(missing_docs)]

//! Android NativeActivity adapter for Ayas.

/// Pure Android key and IME mapping helpers.
#[cfg(target_os = "android")]
mod ime;
/// Density conversions that can be tested without an Android runtime.
pub mod metrics;
/// Pure Android touch and click mapping helpers.
pub mod touch;

/// AccessKit Android adapter and action routing.
#[cfg(target_os = "android")]
mod a11y;

/// AccessKit action routing helpers.
#[cfg(target_os = "android")]
mod host_actions;

/// Java main-thread window inset queries.
#[cfg(target_os = "android")]
mod platform_insets;

/// Android native-window handle adapters.
#[cfg(target_os = "android")]
mod host_window;

/// Android platform service implementation.
#[cfg(target_os = "android")]
pub mod platform;
#[cfg(target_os = "android")]
pub use platform::AndroidPlatform;

#[cfg(target_os = "android")]
pub mod host;
#[cfg(target_os = "android")]
pub use host::{AndroidError, AndroidOptions, run, run_with_options};

/// Application hook for receiving Android platform services.
#[cfg(target_os = "android")]
pub trait AndroidPlatformApp: ayas_native::NativeApp {
    /// Receives the service handle once during host initialization.
    fn on_platform(&mut self, _platform: AndroidPlatform) {}
}

#[cfg(all(target_os = "android", feature = "smoke"))]
mod smoke;
