//! Public asset copy step shared by `ayas dev` and `ayas build`.

use std::path::Path;

use anyhow::{Context, Result};

/// Copies `public/` into `.ayas/public/assets` (hashed names) and writes the manifest.
pub fn prepare(root: &Path) -> Result<usize> {
    let public = root.join("public");
    let out = root.join(".ayas/public");
    let manifest = ayas_assets::copy_public(&public, &out)
        .with_context(|| format!("failed to process {}", public.display()))?;
    Ok(manifest.assets().len())
}
