#![deny(missing_docs)]

//! Android NativeActivity adapter for Ayas.

/// Density conversions that can be tested without an Android runtime.
pub mod metrics;
/// Pure Android touch and click mapping helpers.
pub mod touch;

#[cfg(target_os = "android")]
pub mod host;
#[cfg(target_os = "android")]
pub use host::{AndroidError, AndroidOptions, run, run_with_options};

#[cfg(all(target_os = "android", feature = "smoke"))]
mod smoke;
