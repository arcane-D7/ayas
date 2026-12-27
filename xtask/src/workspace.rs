//! Cargo workspace introspection shared by the xtask gates.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Runs `cargo metadata --no-deps` and parses its JSON output.
pub fn metadata() -> Result<serde_json::Value> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .context("failed to run cargo metadata")?;
    if !output.status.success() {
        bail!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    serde_json::from_slice(&output.stdout).context("cargo metadata returned invalid JSON")
}

/// Workspace root directory as reported by cargo.
pub fn root() -> Result<PathBuf> {
    let meta = metadata()?;
    let root = meta["workspace_root"]
        .as_str()
        .context("cargo metadata has no workspace_root")?;
    Ok(PathBuf::from(root))
}

/// True when at least one workspace package has a library or proc-macro target.
pub fn has_library_target() -> Result<bool> {
    let meta = metadata()?;
    let has = meta["packages"]
        .as_array()
        .map(|packages| {
            packages.iter().any(|pkg| {
                pkg["targets"].as_array().is_some_and(|targets| {
                    targets.iter().any(|target| {
                        target["kind"].as_array().is_some_and(|kinds| {
                            kinds
                                .iter()
                                .any(|kind| matches!(kind.as_str(), Some("lib" | "proc-macro")))
                        })
                    })
                })
            })
        })
        .unwrap_or(false);
    Ok(has)
}
