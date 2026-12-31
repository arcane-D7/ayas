//! CLI smoke checks for the `ayas doctor` disk report.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Runs `ayas doctor --json` against a generated project and validates its report.
pub fn verify_doctor(project: &Path, ayas_bin: &Path) -> Result<String, String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let cache = std::env::temp_dir().join(format!(
        "ayas-doctor-gate-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&cache).map_err(|error| error.to_string())?;
    let output = Command::new(ayas_bin)
        .arg("doctor")
        .arg("--json")
        .current_dir(project)
        .env_remove("CARGO_TARGET_DIR")
        .env("AYAS_CACHE_DIR", &cache)
        .output();
    let _ = fs::remove_dir_all(&cache);
    let output = output.map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "ayas doctor failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    let total = report["project_total_bytes"]
        .as_u64()
        .ok_or("doctor total is not an integer")?;
    let categories = report["categories"]
        .as_array()
        .ok_or("doctor categories is not an array")?;
    if total == 0 {
        return Err("doctor reported no project bytes".into());
    }
    if !categories.iter().any(|item| item["name"] == ".ayas/public") {
        return Err("doctor categories omitted .ayas/public".into());
    }
    if !report["over_budget"].is_boolean() {
        return Err("doctor over_budget is not a boolean".into());
    }
    Ok(format!(
        "doctor: {total} bytes in {} categories",
        categories.len()
    ))
}
