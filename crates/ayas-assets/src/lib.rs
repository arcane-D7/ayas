//! Asset manifest for Ayas: hashing, hashed URLs and public directory copy.

#![forbid(unsafe_code)]

mod error;
mod manifest;

pub use error::AssetError;
pub use manifest::{Asset, Manifest, content_type_for, copy_public, scan_public};
