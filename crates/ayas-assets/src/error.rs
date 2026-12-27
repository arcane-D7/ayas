//! Asset errors.

/// Errors produced by the asset manifest.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// Filesystem failure while reading or writing assets.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
