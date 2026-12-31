//! Project disk usage reports for `ayas doctor`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Disk usage for one project directory category.
#[derive(Debug, Clone, Serialize)]
pub struct DirUsage {
    /// Category path relative to the project root.
    pub name: String,
    /// Total file bytes in the category.
    pub bytes: u64,
    /// Number of regular files in the category.
    pub files: u64,
}

/// Disk usage grouped by a Rust crate artifact name.
#[derive(Debug, Clone, Serialize)]
pub struct CrateUsage {
    /// Crate name extracted from artifact filenames.
    pub name: String,
    /// Total artifact bytes.
    pub bytes: u64,
    /// Number of artifacts.
    pub files: u64,
}

/// Disk usage, cache and budget summary for a project.
#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    /// Bytes under the project's `target` and `.ayas` directories.
    pub project_total_bytes: u64,
    /// Non-empty disk categories, sorted by descending size.
    pub categories: Vec<DirUsage>,
    /// Largest crate artifacts, limited to twenty.
    pub top_crates: Vec<CrateUsage>,
    /// Bytes under the configured cache directory.
    pub cache_bytes: u64,
    /// Regular file count under the cache directory.
    pub cache_entries: u64,
    /// Project budget in bytes.
    pub budget_bytes: u64,
    /// Project warning threshold in bytes.
    pub warn_bytes: u64,
    /// Whether project bytes exceed the budget.
    pub over_budget: bool,
    /// Whether project bytes exceed the warning threshold but not the budget.
    pub over_warn: bool,
    /// Actionable threshold warnings.
    pub warnings: Vec<String>,
}

/// Collects disk usage from local project paths, never `CARGO_TARGET_DIR`.
pub fn collect_report(
    root: &Path,
    cache_root: &Path,
    budget_mb: u64,
    warn_mb: u64,
) -> DoctorReport {
    let target = root.join("target");
    let ayas = root.join(".ayas");
    let mut categories = Vec::new();
    for (name, path, excluded) in category_paths(root, &target, &ayas) {
        let usage = scan_excluding(&path, &excluded);
        if usage.bytes > 0 {
            categories.push(DirUsage {
                name,
                bytes: usage.bytes,
                files: usage.files,
            });
        }
    }
    categories.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    let project_total_bytes = categories.iter().map(|item| item.bytes).sum();
    let mut crates = crate_usage(&target.join("debug/deps"));
    crates.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    crates.truncate(20);
    let cache = scan(cache_root);
    let budget_bytes = budget_mb.saturating_mul(1024 * 1024);
    let warn_bytes = warn_mb.saturating_mul(1024 * 1024);
    let over_budget = project_total_bytes > budget_bytes;
    let over_warn = !over_budget && project_total_bytes > warn_bytes;
    let warnings = if over_budget {
        vec![format!(
            "project dir exceeds the {budget_mb} MB budget; run ayas clean --all"
        )]
    } else if over_warn {
        vec![format!(
            "project dir is above the {warn_mb} MB warning threshold; run ayas doctor --why <crate>"
        )]
    } else {
        Vec::new()
    };
    DoctorReport {
        project_total_bytes,
        categories,
        top_crates: crates,
        cache_bytes: cache.bytes,
        cache_entries: cache.files,
        budget_bytes,
        warn_bytes,
        over_budget,
        over_warn,
        warnings,
    }
}

/// Renders a human-readable report with category percentages and largest crates.
pub fn render_human(report: &DoctorReport) -> String {
    let mut out = String::from("category  bytes  percent\n");
    for item in &report.categories {
        let percent = if report.project_total_bytes == 0 {
            0.0
        } else {
            item.bytes as f64 * 100.0 / report.project_total_bytes as f64
        };
        out.push_str(&format!(
            "{}  {}  {:.1}%\n",
            item.name,
            human(item.bytes),
            percent
        ));
    }
    out.push_str("top crates:\n");
    for item in &report.top_crates {
        out.push_str(&format!(
            "{}  {}  {} files\n",
            item.name,
            human(item.bytes),
            item.files
        ));
    }
    out.push_str(&format!(
        "cache: {} entries, {}\n",
        report.cache_entries,
        human(report.cache_bytes)
    ));
    out.push_str(&format!(
        "budget: {} (warn {})\n",
        human(report.budget_bytes),
        human(report.warn_bytes)
    ));
    for warning in &report.warnings {
        out.push_str(&format!("warning: {warning}\n"));
    }
    out
}

/// Lists target files whose names contain `crate_name`.
pub fn render_why(root: &Path, crate_name: &str) -> String {
    let mut paths = Vec::new();
    for sub in ["debug/deps", "debug/incremental", "debug/build"] {
        collect_matching(&root.join("target").join(sub), crate_name, &mut paths);
    }
    paths.sort();
    if paths.is_empty() {
        return format!("no files found for crate `{crate_name}`");
    }
    let mut total = 0;
    let mut out = String::new();
    for path in paths {
        if let Ok(meta) = fs::symlink_metadata(&path)
            && meta.file_type().is_file()
        {
            total += meta.len();
            let rel = path.strip_prefix(root).unwrap_or(&path);
            out.push_str(&format!("{}  {}\n", human(meta.len()), rel.display()));
        }
    }
    out.push_str(&format!("total: {}\n", human(total)));
    out
}

#[derive(Default)]
struct Usage {
    bytes: u64,
    files: u64,
}

fn scan(path: &Path) -> Usage {
    scan_excluding(path, &[])
}
fn scan_excluding(path: &Path, excluded: &[PathBuf]) -> Usage {
    let mut total = Usage::default();
    let Ok(meta) = fs::symlink_metadata(path) else {
        return total;
    };
    if meta.file_type().is_symlink() {
        return total;
    }
    if meta.is_file() {
        total.bytes = meta.len();
        total.files = 1;
        return total;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return total;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        if excluded
            .iter()
            .any(|base| child == *base || child.starts_with(base))
        {
            continue;
        }
        let usage = scan_excluding(&child, excluded);
        total.bytes += usage.bytes;
        total.files += usage.files;
    }
    total
}

fn category_paths(root: &Path, target: &Path, ayas: &Path) -> Vec<(String, PathBuf, Vec<PathBuf>)> {
    let debug = target.join("debug");
    let deps = debug.join("deps");
    let inc = debug.join("incremental");
    let build = debug.join("build");
    vec![
        ("target/debug/deps".into(), deps.clone(), vec![]),
        ("target/debug/incremental".into(), inc.clone(), vec![]),
        ("target/debug/build".into(), build.clone(), vec![]),
        ("target/debug".into(), debug.clone(), vec![deps, inc, build]),
        ("target/release".into(), target.join("release"), vec![]),
        (
            "target".into(),
            target.to_path_buf(),
            vec![debug, target.join("release")],
        ),
        (".ayas/gen".into(), ayas.join("gen"), vec![]),
        (".ayas/public".into(), ayas.join("public"), vec![]),
        (".ayas/static".into(), ayas.join("static"), vec![]),
        (
            ".ayas".into(),
            ayas.to_path_buf(),
            vec![ayas.join("gen"), ayas.join("public"), ayas.join("static")],
        ),
    ]
    .into_iter()
    .map(|(name, path, excluded)| {
        (
            name,
            path,
            excluded
                .into_iter()
                .map(|p| p.strip_prefix(root).map_or(p.clone(), |r| root.join(r)))
                .collect(),
        )
    })
    .collect()
}

fn crate_usage(path: &Path) -> Vec<CrateUsage> {
    let mut grouped = std::collections::BTreeMap::<String, (u64, u64)>::new();
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some((crate_name, ext)) = artifact_name(name) else {
            continue;
        };
        if !["rlib", "rmeta", "so", "dylib"].contains(&ext) {
            continue;
        }
        let item = grouped.entry(crate_name).or_default();
        item.0 += meta.len();
        item.1 += 1;
    }
    grouped
        .into_iter()
        .map(|(name, (bytes, files))| CrateUsage { name, bytes, files })
        .collect()
}

fn artifact_name(file: &str) -> Option<(String, &str)> {
    let (stem, ext) = file.rsplit_once('.')?;
    let stem = stem.strip_prefix("lib").unwrap_or(stem);
    let (name, hash) = stem.rsplit_once('-')?;
    if name.is_empty() || hash.is_empty() || !hash.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some((name.to_owned(), ext))
}

fn collect_matching(path: &Path, needle: &str, output: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        let Ok(meta) = fs::symlink_metadata(&child) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_matching(&child, needle, output);
        } else if child
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains(needle))
        {
            output.push(child);
        }
    }
}

fn human(bytes: u64) -> String {
    let (value, unit) = if bytes >= 1024_u64.pow(3) {
        (bytes as f64 / 1024_f64.powi(3), "GB")
    } else if bytes >= 1024_u64.pow(2) {
        (bytes as f64 / 1024_f64.powi(2), "MB")
    } else if bytes >= 1024 {
        (bytes as f64 / 1024.0, "KB")
    } else {
        (bytes as f64, "B")
    };
    format!("{value:.1} {unit}")
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    #[test]
    fn reports_categories_crates_json_and_why() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "ayas-doctor-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        for (path, size) in [
            ("target/debug/deps/libfoo-abc123.rlib", 4096),
            ("target/debug/deps/libbar-def456.rmeta", 2048),
            ("target/debug/incremental/x.bin", 1024),
            (".ayas/public/style.css", 512),
            (".ayas/gen/routes.rs", 100),
            ("cache/file", 300),
        ] {
            let full = root.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, vec![0; size]).unwrap();
        }
        let report = collect_report(&root, &root.join("cache"), 0, 0);
        assert_eq!(report.project_total_bytes, 7780);
        assert_eq!(report.top_crates[0].name, "foo");
        assert!(report.over_budget);
        assert!(report.warnings[0].contains("ayas clean --all"));
        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("project_total_bytes"));
        let human = render_human(&report);
        assert!(human.contains("target/debug/deps"));
        assert!(render_why(&root, "foo").contains("libfoo-abc123.rlib"));
        assert!(render_why(&root, "missing").contains("no files found"));
        let _ = fs::remove_dir_all(root);
    }
}
