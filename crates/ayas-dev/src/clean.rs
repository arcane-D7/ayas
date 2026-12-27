//! Safe cleanup policies for project and cache files.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Bytes and regular files removed by a cleanup operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanReport {
    /// Total bytes freed.
    pub freed_bytes: u64,
    /// Number of removed regular files.
    pub removed_files: u64,
}

/// Parses an integer duration with a `d`, `h`, `m` or `s` suffix.
pub fn parse_duration(spec: &str) -> Result<Duration, String> {
    let Some(number) = spec.get(..spec.len().saturating_sub(1)) else {
        return Err(format!("invalid duration `{spec}`"));
    };
    let unit = spec.as_bytes().last().copied();
    if !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("invalid duration `{spec}`"));
    }
    let value = number
        .parse::<u64>()
        .map_err(|_| format!("invalid duration `{spec}`"))?;
    let seconds = match unit {
        Some(b'd') => value.checked_mul(86_400),
        Some(b'h') => value.checked_mul(3_600),
        Some(b'm') => value.checked_mul(60),
        Some(b's') => Some(value),
        _ => None,
    };
    seconds
        .map(Duration::from_secs)
        .ok_or_else(|| format!("invalid duration `{spec}`"))
}

/// Removes project output and optionally cache files according to the policy.
pub fn clean_project(
    root: &Path,
    all: bool,
    older_than: Option<Duration>,
    cache_root: Option<&Path>,
    cache: bool,
) -> Result<CleanReport, String> {
    if root == Path::new("/") || root.canonicalize().is_err() {
        return Err("unsafe project root".into());
    }
    let manifest = root.join("ayas.toml");
    let target = root.join("target");
    let ayas = root.join(".ayas");
    if !manifest.exists() && !target.exists() && !ayas.exists() {
        return Err("not an Ayas project: ayas.toml, target and .ayas are missing".into());
    }
    let mut report = CleanReport {
        freed_bytes: 0,
        removed_files: 0,
    };
    if all {
        remove_tree(&target, &mut report);
        remove_tree(&ayas, &mut report);
    } else if let Some(age) = older_than {
        let cutoff = SystemTime::now()
            .checked_sub(age)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        for path in [&target, &ayas] {
            remove_old(path, cutoff, &mut report);
        }
    }
    if cache && let Some(cache_dir) = cache_root {
        if let Some(age) = older_than {
            let cutoff = SystemTime::now()
                .checked_sub(age)
                .unwrap_or(SystemTime::UNIX_EPOCH);
            remove_old(cache_dir, cutoff, &mut report);
        } else {
            remove_tree(cache_dir, &mut report);
        }
    }
    Ok(report)
}

fn remove_tree(path: &Path, report: &mut CleanReport) {
    let mut files = Vec::new();
    collect_files(path, &mut files);
    for file in files {
        account_file(&file, report);
    }
    let _ = fs::remove_dir_all(path);
}

fn remove_old(path: &Path, cutoff: SystemTime, report: &mut CleanReport) {
    let mut files = Vec::new();
    collect_files(path, &mut files);
    for file in files {
        let old = fs::symlink_metadata(&file)
            .ok()
            .and_then(|meta| meta.modified().ok())
            .is_some_and(|modified| modified < cutoff);
        if old {
            account_file(&file, report);
            let _ = fs::remove_file(file);
        }
    }
    remove_empty_dirs(path);
}

fn collect_files(path: &Path, files: &mut Vec<PathBuf>) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.file_type().is_symlink() {
        return;
    }
    if meta.is_file() {
        files.push(path.to_path_buf());
        return;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        collect_files(&entry.path(), files);
    }
}

fn account_file(path: &Path, report: &mut CleanReport) {
    if let Ok(meta) = fs::symlink_metadata(path)
        && meta.file_type().is_file()
    {
        report.freed_bytes += meta.len();
        report.removed_files += 1;
    }
}

fn remove_empty_dirs(path: &Path) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        if child.is_dir() {
            remove_empty_dirs(&child);
        }
    }
    if fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none()) {
        let _ = fs::remove_dir(path);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    #[test]
    fn parses_duration_units_and_rejects_bad_values() {
        assert_eq!(parse_duration("7d").unwrap(), Duration::from_secs(604800));
        assert_eq!(parse_duration("24h").unwrap(), Duration::from_secs(86400));
        assert_eq!(parse_duration("30m").unwrap(), Duration::from_secs(1800));
        assert_eq!(parse_duration("45s").unwrap(), Duration::from_secs(45));
        assert_eq!(parse_duration("0s").unwrap(), Duration::ZERO);
        assert!(parse_duration("2x").is_err());
    }
    #[test]
    fn cleans_all_old_and_cache_files() {
        let root = std::env::temp_dir().join(format!("ayas-clean-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("ayas.toml"), "name = \"x\"").unwrap();
        fs::write(root.join("target/fresh"), "fresh").unwrap();
        let cache = root.join("cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("entry"), "cache").unwrap();
        let fresh =
            clean_project(&root, false, Some(Duration::from_secs(86_400)), None, false).unwrap();
        assert_eq!(fresh.removed_files, 0);
        assert!(root.join("target/fresh").exists());
        let expired = clean_project(&root, false, Some(Duration::ZERO), None, false).unwrap();
        assert_eq!(expired.removed_files, 1);
        let cached = clean_project(&root, false, None, Some(&cache), true).unwrap();
        assert_eq!(cached.removed_files, 1);
        assert!(!cache.join("entry").exists());
        let all = clean_project(&root, true, None, None, false).unwrap();
        assert_eq!(all.removed_files, 0);
        assert!(!root.join("target").exists());
        let _ = fs::remove_dir_all(root);
    }
}
