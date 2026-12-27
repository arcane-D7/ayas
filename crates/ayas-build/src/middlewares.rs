//! Middleware file discovery for generated route registration.

use std::fs;
use std::path::Path;

use crate::error::BuildError;

/// One middleware source file and its URL prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareFile {
    /// Path relative to the app directory, using `/` separators.
    pub relative: String,
    /// URL prefix derived from the containing directory.
    pub prefix: String,
}

/// Finds `middleware.rs` files and derives their static URL prefixes.
pub fn scan_middlewares(app_root: &Path) -> Result<Vec<MiddlewareFile>, BuildError> {
    let mut files = Vec::new();
    collect_middleware_files(app_root, app_root, &mut files)?;
    files.sort_by(|left, right| left.relative.cmp(&right.relative));
    Ok(files)
}

fn collect_middleware_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<MiddlewareFile>,
) -> Result<(), BuildError> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name.starts_with('_') || matches!(name.as_str(), "target" | ".ayas" | ".git") {
                continue;
            }
            collect_middleware_files(root, &path, out)?;
        } else if name == "middleware.rs" {
            out.push(make_file(root, &path)?);
        }
    }
    Ok(())
}

fn make_file(root: &Path, path: &Path) -> Result<MiddlewareFile, BuildError> {
    let relative_path = path.strip_prefix(root).unwrap_or(path);
    let relative = slash_path(relative_path);
    let mut segments = Vec::new();
    for component in relative_path.parent().unwrap_or(Path::new("")).components() {
        let part = component.as_os_str().to_string_lossy();
        if part.starts_with('[') {
            return Err(BuildError::DynamicMiddleware(relative));
        }
        if !(part.starts_with('(') && part.ends_with(')')) {
            segments.push(part.into_owned());
        }
    }
    let prefix = if segments.is_empty() {
        "/".to_owned()
    } else {
        format!("/{}", segments.join("/"))
    };
    Ok(MiddlewareFile { relative, prefix })
}

fn slash_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
