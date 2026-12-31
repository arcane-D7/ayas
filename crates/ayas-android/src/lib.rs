#![deny(missing_docs)]

//! Android NativeActivity adapter spike for Ayas.

/// Density conversions that can be tested without an Android runtime.
pub mod metrics;

#[cfg(target_os = "android")]
mod host;
