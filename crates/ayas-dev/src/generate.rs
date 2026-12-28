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

/// Full dev prepare: routes, CSS, public assets and islands wasm (debug profile).
pub fn prepare(root: &Path, config: &Config) -> Result<()> {
    routes(root, config)?;
    crate::css::generate(root, config)?;
    crate::assets::prepare(root)?;
    let outcome = ayas_build::build_islands(
        root,
        &config.app_dir,
        &crate::paths::facade_path(),
        false,
        None,
    )
    .context("failed to build islands")?;
    if outcome.built {
        if outcome.cached {
            println!(
                "islands: {} component(s) restored from cache",
                outcome.islands
            );
        } else {
            println!("islands: {} component(s) compiled", outcome.islands);
        }
    }
    Ok(())
}
