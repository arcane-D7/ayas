//! Server function scanning: `#[server]` functions become `POST /__ayas/fn/<id>` routes.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::BuildError;
use crate::islands::scan_attribute_fns;

/// One server function found under the app directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerFn {
    /// Route id (lowercase function name).
    pub id: String,
    /// Rust function name.
    pub fn_name: String,
    /// Path relative to the app directory (`/` separators).
    pub relative: String,
}

/// Scans every `.rs` file under `app_root` for `#[server]` functions.
pub fn scan_server_fns(app_root: &Path) -> Result<Vec<ServerFn>, BuildError> {
    let mut files = Vec::new();
    collect_rs(app_root, &mut files);
    files.sort();
    let mut fns = Vec::new();
    let mut seen = BTreeSet::new();
    for file in files {
        let Ok(source) = fs::read_to_string(&file) else {
            continue;
        };
        for fn_name in scan_attribute_fns(&source, "server") {
            let id = fn_name.to_ascii_lowercase();
            if !seen.insert(id.clone()) {
                return Err(BuildError::DuplicateServerFn(id));
            }
            let relative = file
                .strip_prefix(app_root)
                .unwrap_or(&file)
                .to_string_lossy()
                .replace('\\', "/");
            fns.push(ServerFn {
                id,
                fn_name,
                relative,
            });
        }
    }
    Ok(fns)
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if matches!(name.as_ref(), "target" | ".ayas" | ".git") {
                continue;
            }
            collect_rs(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}
