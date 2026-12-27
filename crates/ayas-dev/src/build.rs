//! `ayas build`: compile CSS and run `cargo build` for the project.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::config::Config;
use crate::{assets, css, generate, paths};

/// Compiles CSS and builds the project (optionally with `--release`).
pub fn run(root: &Path, release: bool) -> Result<()> {
    let config = Config::load(root)?;
    generate::routes(root, &config)?;
    let output = css::generate(root, &config)?;
    let assets_count = assets::prepare(root)?;
    let islands =
        ayas_build::build_islands(root, &config.app_dir, &paths::facade_path(), release, None)
            .context("failed to build islands")?;
    let islands_note = if islands.built {
        format!(", {} islands", islands.islands)
    } else {
        String::new()
    };
    println!(
        "compiled {} source files to .ayas/public/style.css ({} unknown classes, {assets_count} assets{islands_note})",
        output.scanned_files,
        output.unknown.len()
    );
    let mut command = Command::new("cargo");
    command.arg("build").current_dir(root);
    if release {
        command.arg("--release");
    } else {
        command.env("CARGO_PROFILE_DEV_DEBUG", "0");
    }
    let status = command.status().context("failed to run cargo build")?;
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
    Ok(())
}
