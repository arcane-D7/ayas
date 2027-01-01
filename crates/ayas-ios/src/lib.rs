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

/// Starts the iOS application with default options.
#[cfg(target_os = "ios")]
pub fn run<A: IosPlatformApp>(_app: A) -> Result<(), IosError> {
    ios::run_with_options(_app, IosOptions::default())
}

/// Starts the iOS application with explicit options.
#[cfg(target_os = "ios")]
pub fn run_with_options<A: IosPlatformApp>(_app: A, _options: IosOptions) -> Result<(), IosError> {
    ios::run_with_options(_app, _options)
}

/// Placeholder for the UIKit host implemented in the next sprint step.
#[cfg(target_os = "ios")]
mod ios {
    use crate::{IosError, IosOptions, IosPlatformApp};

    pub(super) fn run_with_options<A: IosPlatformApp>(
        _app: A,
        _options: IosOptions,
    ) -> Result<(), IosError> {
        Err(IosError::Unsupported("host not implemented yet"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_default_to_an_empty_theme() {
        assert!(IosOptions::default().theme.is_empty());
    }
}
