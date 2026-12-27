//! Paths shared by the CLI commands.

use std::path::PathBuf;

/// Absolute path of the `ayas` facade crate used by new projects.
pub fn facade_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("AYAS_FACADE_PATH") {
        return PathBuf::from(explicit);
    }
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ayas");
    local.canonicalize().unwrap_or(local)
}
