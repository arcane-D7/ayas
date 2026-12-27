//! Assertions for the dev process lock file in CLI smoke projects.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

/// Validates the lock file and the port selected by the smoke scenario.
pub fn verify(project: &Path, expected_port: u16) -> Result<()> {
    let path = project.join(".ayas/dev/lock");
    let text =
        fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let lock: serde_json::Value =
        serde_json::from_str(&text).context("dev lock is not valid JSON")?;
    let port = lock
        .get("port")
        .and_then(serde_json::Value::as_u64)
        .context("dev lock has no numeric port")?;
    let hmr_port = lock
        .get("hmr_port")
        .and_then(serde_json::Value::as_u64)
        .context("dev lock has no numeric hmr_port")?;
    if hmr_port == 0 {
        bail!("dev lock hmr_port must be greater than zero");
    }
    let pid = lock
        .get("pid")
        .and_then(serde_json::Value::as_u64)
        .context("dev lock has no numeric pid")?;
    if port != u64::from(expected_port) {
        bail!("dev lock port {port} did not match requested port {expected_port}");
    }
    if pid == 0 {
        bail!("dev lock pid must be greater than zero");
    }
    Ok(())
}
