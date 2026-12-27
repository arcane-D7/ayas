//! Route code generation step shared by `ayas dev` and `ayas build`.

use std::path::Path;

use anyhow::{Context, Result};

use crate::config::Config;

/// Regenerates `.ayas/gen/routes.rs` from the project's `app/` directory.
pub fn routes(root: &Path, config: &Config) -> Result<()> {
    ayas_build::write_routes(root, &config.app_dir)
        .map(|_| ())
        .context("failed to generate routes from the app directory")
}
