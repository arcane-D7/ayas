//! `ayas build`: compile CSS and run `cargo build` for the project.

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::config::Config;
use crate::{assets, css, generate, paths};

/// Machine-readable timings and output sizes from a project build.
#[derive(Debug, Clone, Serialize)]
pub struct BuildReport {
    /// Generated CSS file bytes.
    pub css_bytes: u64,
    /// Number of copied public assets.
    pub assets: u64,
    /// Whether a wasm island bundle was built.
    pub islands_built: bool,
    /// Number of discovered islands.
    pub islands_count: usize,
    /// Whether CSS was restored from cache.
    pub css_cache_hit: bool,
    /// Whether the islands bundle was restored from cache.
    pub islands_cache_hit: bool,
    /// Cargo build elapsed milliseconds.
    pub cargo_ms: u64,
    /// Whether static export succeeded.
    pub ssg_ok: bool,
    /// Total build elapsed milliseconds.
    pub total_ms: u64,
}

/// Compiles CSS and builds the project (optionally with `--release`).
pub fn run(root: &Path, release: bool, report: Option<&str>) -> Result<()> {
    let total_started = Instant::now();
    let config = Config::load(root)?;
    generate::routes(root, &config)?;
    let output = css::generate(root, &config)?;
    let assets_count = assets::prepare(root)?;
    let islands =
        ayas_build::build_islands(root, &config.app_dir, &paths::facade_path(), release, None)
            .context("failed to build islands")?;
    print_build_summary(&output, &islands, assets_count);
    let mut command = Command::new("cargo");
    command.arg("build").current_dir(root);
    if release {
        command.arg("--release");
    } else {
        command.env("CARGO_PROFILE_DEV_DEBUG", "0");
    }
    let cargo_started = Instant::now();
    let status = command.status().context("failed to run cargo build")?;
    let cargo_ms = cargo_started.elapsed().as_millis() as u64;
    if !status.success() {
        bail!("cargo build failed");
    }
    let binary = paths::app_binary(root, &config.name, release);
    if !binary.exists() {
        bail!("built binary {} was not found", binary.display());
    }
    let ssg_status = Command::new(&binary)
        .arg("--ssg=.ayas/static")
        .current_dir(root)
        .status()
        .context("failed to run the static export")?;
    if !ssg_status.success() {
        bail!("static export failed");
    }
    println!("built; run the binary from the project root (it reads .ayas/public)");
    let build_report = BuildReport {
        css_bytes: output.css.len() as u64,
        assets: assets_count as u64,
        islands_built: islands.built,
        islands_count: islands.islands,
        css_cache_hit: output.cache_hit,
        islands_cache_hit: islands.cached,
        cargo_ms,
        ssg_ok: ssg_status.success(),
        total_ms: total_started.elapsed().as_millis() as u64,
    };
    write_report(report, &build_report)?;
    Ok(())
}

fn print_build_summary(
    output: &css::CssOutput,
    islands: &ayas_build::IslandsOutcome,
    assets: usize,
) {
    let islands_note = if islands.built {
        let source = if islands.cached {
            " restored from cache"
        } else {
            ""
        };
        format!(", {} islands{source}", islands.islands)
    } else {
        String::new()
    };
    let css_note = if output.cache_hit {
        "css cache hit; "
    } else {
        ""
    };
    println!(
        "{css_note}compiled {} source files to .ayas/public/style.css ({} unknown classes, {assets} assets{islands_note})",
        output.scanned_files,
        output.unknown.len()
    );
}

fn write_report(report: Option<&str>, build_report: &BuildReport) -> Result<()> {
    let Some(format) = report else {
        return Ok(());
    };
    let json = serde_json::to_string(build_report)?;
    if format == "json" {
        println!("{json}");
    } else {
        std::fs::write(format, json).with_context(|| format!("failed to write report {format}"))?;
        println!("report written to {format}");
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    #[test]
    fn serializes_report_fields() {
        let report = BuildReport {
            css_bytes: 1,
            assets: 2,
            islands_built: true,
            islands_count: 3,
            css_cache_hit: false,
            islands_cache_hit: true,
            cargo_ms: 4,
            ssg_ok: true,
            total_ms: 5,
        };
        let value: serde_json::Value = serde_json::to_value(report).unwrap();
        for key in [
            "css_bytes",
            "assets",
            "islands_built",
            "islands_count",
            "css_cache_hit",
            "islands_cache_hit",
            "cargo_ms",
            "ssg_ok",
            "total_ms",
        ] {
            assert!(value.get(key).is_some());
        }
    }
}
