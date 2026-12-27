//! `check-size`: the 600-line limit for hand-written source files (charter section 2).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::check::Outcome;
use crate::walk::collect_files;

/// Hard line limit for a hand-written `.rs` or `.css` file.
pub const MAX_LINES: usize = 600;

/// Directories checked by the gate, relative to the workspace root.
const CHECKED_ROOTS: &[&str] = &["crates", "examples", "xtask/src"];

pub fn check_workspace(root: &Path) -> Result<Outcome> {
    let generated = generated_list(root);
    let mut files = Vec::new();
    for rel in CHECKED_ROOTS {
        let dir = root.join(rel);
        if dir.is_dir() {
            collect_files(&dir, &["rs", "css"], &mut files);
        }
    }
    files.sort();
    let violations = check_files(&files, root, &generated);
    if violations.is_empty() {
        Ok(Outcome::pass(vec![format!(
            "{} files checked, all within {MAX_LINES} lines",
            files.len()
        )]))
    } else {
        Ok(Outcome::fail(violations))
    }
}

/// Entries of `xtask/generated.txt` (one path per line, `#` comments allowed).
fn generated_list(root: &Path) -> Vec<String> {
    let path = root.join("xtask/generated.txt");
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(normalize)
        .collect()
}

/// Returns one `path: lines` violation per file above the limit.
pub fn check_files(files: &[PathBuf], root: &Path, generated: &[String]) -> Vec<String> {
    let mut violations = Vec::new();
    for file in files {
        let Ok(text) = fs::read_to_string(file) else {
            violations.push(format!("{}: unreadable", display_rel(file, root)));
            continue;
        };
        if is_generated(&text) {
            continue;
        }
        let rel = display_rel(file, root);
        if generated.iter().any(|entry| entry == &normalize(&rel)) {
            continue;
        }
        let lines = text.lines().count();
        if lines > MAX_LINES {
            violations.push(format!("{rel}: {lines}"));
        }
    }
    violations
}

fn is_generated(text: &str) -> bool {
    let first = text.lines().next().unwrap_or("").trim_start();
    first.starts_with("// @generated") || first.starts_with("/* @generated")
}

fn display_rel(file: &Path, root: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

fn normalize(text: &str) -> String {
    text.trim().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{TempDir, write};

    fn numbered_lines(count: usize) -> String {
        let mut text = String::new();
        for index in 0..count {
            text.push_str(&format!("// line {index}\n"));
        }
        text
    }

    #[test]
    fn accepts_a_file_at_the_limit() {
        let temp = TempDir::new("size-ok");
        let file = temp.path.join("crates/ayas-core/src/lib.rs");
        write(&file, &numbered_lines(MAX_LINES));
        let outcome = check_workspace(&temp.path).expect("check size");
        assert!(outcome.ok, "{:?}", outcome.lines);
    }

    #[test]
    fn rejects_a_file_above_the_limit() {
        let temp = TempDir::new("size-fail");
        let file = temp.path.join("crates/ayas-core/src/lib.rs");
        write(&file, &numbered_lines(MAX_LINES + 1));
        let outcome = check_workspace(&temp.path).expect("check size");
        assert!(!outcome.ok);
        assert!(outcome.lines[0].contains("crates/ayas-core/src/lib.rs: 601"));
    }

    #[test]
    fn skips_files_with_a_generated_header() {
        let temp = TempDir::new("size-generated");
        let file = temp.path.join("crates/ayas-elements/src/table.rs");
        let text = format!("// @generated - do not edit\n{}", numbered_lines(700));
        write(&file, &text);
        let outcome = check_workspace(&temp.path).expect("check size");
        assert!(outcome.ok, "{:?}", outcome.lines);
    }

    #[test]
    fn skips_files_listed_in_generated_txt() {
        let temp = TempDir::new("size-list");
        let file = temp.path.join("crates/ayas-elements/src/table.rs");
        write(&file, &numbered_lines(700));
        write(
            &temp.path.join("xtask/generated.txt"),
            "# schema tables\ncrates/ayas-elements/src/table.rs\n",
        );
        let outcome = check_workspace(&temp.path).expect("check size");
        assert!(outcome.ok, "{:?}", outcome.lines);
    }

    #[test]
    fn checks_css_files_too() {
        let temp = TempDir::new("size-css");
        write(
            &temp.path.join("crates/ayas-style/src/theme.css"),
            &numbered_lines(601),
        );
        let outcome = check_workspace(&temp.path).expect("check size");
        assert!(!outcome.ok);
        assert!(outcome.lines[0].contains("theme.css: 601"));
    }
}
