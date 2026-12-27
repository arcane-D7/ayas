//! `ayas build`: compile CSS and run `cargo build` for the project.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::config::Config;
use crate::{assets, css, generate};

/// Compiles CSS and builds the project (optionally with `--release`).
pub fn run(root: &Path, release: bool) -> Result<()> {
    let config = Config::load(root)?;
    generate::routes(root, &config)?;
    let output = css::generate(root, &config)?;
    let assets_count = assets::prepare(root)?;
    println!(
        "compiled {} source files to .ayas/public/style.css ({} unknown classes, {assets_count} assets)",
        output.scanned_files,
        output.unknown.len()
    );
    let mut command = Command::new("cargo");
    command.arg("build").current_dir(root);
    if release {
        command.arg("--release");
    }
    let status = command.status().context("failed to run cargo build")?;
    if !status.success() {
        bail!("cargo build failed");
    }
    println!("built; run the binary from the project root (it reads .ayas/style.css)");
    Ok(())
}
