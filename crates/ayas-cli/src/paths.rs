//! Paths shared by the CLI commands.

use std::path::{Path, PathBuf};

/// Absolute path of the `ayas` facade crate used by new projects.
pub fn facade_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("AYAS_FACADE_PATH") {
        return PathBuf::from(explicit);
    }
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ayas");
    local.canonicalize().unwrap_or(local)
}

/// Path of the project binary for the debug or release profile.
pub fn app_binary(root: &Path, name: &str, release: bool) -> PathBuf {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                root.join(path)
            }
        }
        None => root.join("target"),
    };
    target
        .join(if release { "release" } else { "debug" })
        .join(name)
}
