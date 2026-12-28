//! CLI build cache smoke check.

use std::path::Path;
use std::process::Command;

/// Builds the hello project twice and verifies cache-hit report flags.
pub fn verify_cache(root: &Path, project: &Path) -> Result<String, String> {
    let ayas = root.join("target/debug/ayas");
    let target = root.join("target/cli-smoke-target");
    let island = project.join("app/_components/cache_probe.rs");
    std::fs::create_dir_all(island.parent().ok_or("invalid smoke project path")?)
        .map_err(|error| format!("failed to create smoke island directory: {error}"))?;
    std::fs::write(
        &island,
        r#"use ayas::prelude::*;
#[island]
pub fn cache_probe() -> Node { rsx! { <span>"cache"</span> } }
"#,
    )
    .map_err(|error| format!("failed to write smoke island: {error}"))?;
    let first = build_report(&ayas, project, &target)?;
    let second = build_report(&ayas, project, &target)?;
    let _ = first;
    if second
        .get("css_cache_hit")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
        || second
            .get("islands_cache_hit")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
    {
        return Err(format!(
            "second build did not report both cache hits: {second}"
        ));
    }
    Ok("cache: css hit + islands hit".to_owned())
}

fn build_report(ayas: &Path, project: &Path, target: &Path) -> Result<serde_json::Value, String> {
    let output = Command::new(ayas)
        .args(["build", "--report", "json"])
        .current_dir(project)
        .env("CARGO_TARGET_DIR", target)
        .output()
        .map_err(|error| format!("failed to run ayas build: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "ayas build failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .last()
        .unwrap_or("")
        .to_owned();
    serde_json::from_str(&line).map_err(|error| format!("invalid build JSON report: {error}"))
}
