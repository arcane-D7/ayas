#![deny(missing_docs)]

//! iOS adapter API and host-independent helpers for Ayas.

/// Pure iOS touch and keyboard mapping helpers.
pub mod input;
/// iOS platform service implementation.
pub mod platform;
/// Safe-area conversion helpers.
pub mod safe_area;
/// URL scheme validation helpers.
pub mod url;

pub use platform::IosPlatform;

/// iOS host configuration.
#[derive(Debug, Clone, Default)]
pub struct IosOptions {
    /// Theme tokens supplied to the application.
    pub theme: ayas_style::Theme,
}

/// Error returned by an iOS host entry point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IosError {
    /// The requested host operation is not implemented in this crate version.
    Unsupported(&'static str),
}

impl std::fmt::Display for IosError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(message) => write!(formatter, "unsupported: {message}"),
        }
    }
}

impl std::error::Error for IosError {}

/// Application hook for receiving iOS platform services.
pub trait IosPlatformApp: ayas_native::NativeApp {
    /// Receives the service handle during host initialization.
    fn on_platform(&mut self, _platform: IosPlatform) {}
}

/// Starts the iOS app with process arguments.
#[cfg(target_os = "ios")]
pub fn run_main<A: IosPlatformApp>(
    argc: i32,
    argv: *mut *mut std::ffi::c_char,
    app: A,
) -> Result<(), IosError> {
    ios::run_main(argc, argv, app)
}

/// Starts the iOS app with process arguments and explicit options.
#[cfg(target_os = "ios")]
pub fn run_main_with_options<A: IosPlatformApp>(
    argc: i32,
    argv: *mut *mut std::ffi::c_char,
    app: A,
    options: IosOptions,
) -> Result<(), IosError> {
    ios::run_main_with_options(argc, argv, app, options)
}

/// UIKit host implementation, available only on iOS targets.
#[cfg(target_os = "ios")]
mod ios;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_default_to_an_empty_theme() {
        assert!(IosOptions::default().theme.is_empty());
    }
}
