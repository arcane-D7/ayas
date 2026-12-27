//! Controller file discovery for generated route registration.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::BuildError;

/// One controller source file, relative to the application root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControllerFile {
    /// Path relative to the app directory, using `/` separators.
    pub relative: String,
}

/// Find Rust files containing an active `#[controller` attribute.
pub fn scan_controllers(app_root: &Path) -> Result<Vec<ControllerFile>, BuildError> {
    let mut files = Vec::new();
    collect_rs(app_root, &mut files);
    files.sort();
    let mut seen = BTreeSet::new();
    let mut controllers = Vec::new();
    for file in files {
        let Ok(source) = fs::read_to_string(&file) else {
            continue;
        };
        if !mask_comments_and_literals(&source).contains("#[controller") {
            continue;
        }
        let relative = file
            .strip_prefix(app_root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        if seen.insert(relative.clone()) {
            controllers.push(ControllerFile { relative });
        }
    }
    controllers.sort_by(|left, right| left.relative.cmp(&right.relative));
    Ok(controllers)
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            if matches!(name.to_str(), Some("target" | ".ayas" | ".git")) {
                continue;
            }
            collect_rs(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn mask_comments_and_literals(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut masked = bytes.to_vec();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"//") {
            while index < bytes.len() && bytes[index] != b'\n' {
                masked[index] = b' ';
                index += 1;
            }
        } else if bytes[index..].starts_with(b"/*") {
            index = mask_block(bytes, &mut masked, index);
        } else if bytes[index] == b'"' {
            index = mask_string(bytes, &mut masked, index);
        } else {
            index += 1;
        }
    }
    String::from_utf8(masked).unwrap_or_default()
}

fn mask_block(bytes: &[u8], masked: &mut [u8], mut index: usize) -> usize {
    let mut depth = 0usize;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"/*") {
            depth += 1;
            masked[index] = b' ';
            masked[index + 1] = b' ';
            index += 2;
        } else if bytes[index..].starts_with(b"*/") {
            depth -= 1;
            masked[index] = b' ';
            masked[index + 1] = b' ';
            index += 2;
            if depth == 0 {
                break;
            }
        } else {
            if bytes[index] != b'\n' {
                masked[index] = b' ';
            }
            index += 1;
        }
    }
    index
}

fn mask_string(bytes: &[u8], masked: &mut [u8], mut index: usize) -> usize {
    masked[index] = b' ';
    index += 1;
    while index < bytes.len() {
        let current = bytes[index];
        if current != b'\n' {
            masked[index] = b' ';
        }
        index += 1;
        if current == b'\\' && index < bytes.len() {
            masked[index] = b' ';
            index += 1;
        } else if current == b'"' {
            break;
        }
    }
    index
}
