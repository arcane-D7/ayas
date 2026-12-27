//! Assertions for static and streamed blog smoke responses.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

pub(crate) fn verify_preview(status: u16, body: &str) -> Result<(), String> {
    if status != 200
        || !body.contains("<ayas-suspense data-ayas-hole=")
        || !body.contains("data-ayas-ppr=\"0\"")
        || !body.contains("Streamed hole")
        || !body.contains("<ayas-island")
    {
        return Err(format!("PPR preview check failed: {status}"));
    }
    Ok(())
}

pub(crate) fn verify_static_export(project: &Path) -> Result<()> {
    let index = fs::read_to_string(project.join(".ayas/static/index.html"))
        .context("missing .ayas/static/index.html")?;
    if !index.contains("Ayas Blog") {
        bail!("static index.html does not contain the blog title");
    }
    let about = fs::read_to_string(project.join(".ayas/static/about/index.html"))
        .context("missing .ayas/static/about/index.html")?;
    if !about.contains("About this blog") {
        bail!("static about/index.html does not contain the about body");
    }
    let preview = fs::read_to_string(project.join(".ayas/static/preview/index.html"))
        .context("missing .ayas/static/preview/index.html")?;
    if !preview.contains("<ayas-suspense")
        || !preview.contains("Loading preview...")
        || preview.contains("Streamed hole")
        || preview.contains("<ayas-island")
    {
        bail!("static preview is not a shell-only export");
    }
    for relative in [".ayas/public/islands.js", ".ayas/public/islands_bg.wasm"] {
        if !project.join(relative).exists() {
            bail!("missing island bundle file {relative}");
        }
    }
    Ok(())
}
