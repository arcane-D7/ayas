//! Safe cleanup policies for project and cache files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Bytes and regular files removed by a cleanup operation, and its failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanReport {
    /// Total bytes freed by successful regular-file removals.
    pub freed_bytes: u64,
    /// Number of successfully removed regular files.
    pub removed_files: u64,
    /// Paths and errors for operations that could not be completed safely.
    pub failures: Vec<String>,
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

trait CleanOps {
    fn read_dir(&mut self, path: &Path) -> io::Result<Vec<PathBuf>>;
    fn remove_file(&mut self, path: &Path) -> io::Result<()>;
    fn remove_dir_all(&mut self, path: &Path) -> io::Result<()>;
    fn remove_dir(&mut self, path: &Path) -> io::Result<()>;
}

struct RealOps;

impl CleanOps for RealOps {
    fn read_dir(&mut self, path: &Path) -> io::Result<Vec<PathBuf>> {
        fs::read_dir(path)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect()
    }
    fn remove_file(&mut self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &Path) -> io::Result<()> {
        fs::remove_dir_all(path)
    }
    fn remove_dir(&mut self, path: &Path) -> io::Result<()> {
        fs::remove_dir(path)
    }
}

struct CleanOptions<'a> {
    root: &'a Path,
    all: bool,
    older_than: Option<Duration>,
    cache_root: Option<&'a Path>,
    cache: bool,
}

/// Removes project output and optionally cache files according to the policy.
pub fn clean_project(
    root: &Path,
    all: bool,
    older_than: Option<Duration>,
    cache_root: Option<&Path>,
    cache: bool,
) -> Result<CleanReport, String> {
    clean_project_with_ops(
        &mut RealOps,
        CleanOptions {
            root,
            all,
            older_than,
            cache_root,
            cache,
        },
    )
}

fn clean_project_with_ops(
    ops: &mut dyn CleanOps,
    options: CleanOptions<'_>,
) -> Result<CleanReport, String> {
    let CleanOptions {
        root,
        all,
        older_than,
        cache_root,
        cache,
    } = options;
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
        failures: Vec::new(),
    };
    for path in [&target, &ayas] {
        if (all || older_than.is_some())
            && fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
        {
            report
                .failures
                .push(format!("refusing to follow symlink {}", path.display()));
            continue;
        }
        if all {
            remove_tree(ops, path, &mut report);
        } else if let Some(age) = older_than {
            let cutoff = SystemTime::now()
                .checked_sub(age)
                .unwrap_or(SystemTime::UNIX_EPOCH);
            remove_old(ops, path, cutoff, &mut report);
        }
    }
    if cache && let Some(cache_dir) = cache_root {
        if let Some(age) = older_than {
            let cutoff = SystemTime::now()
                .checked_sub(age)
                .unwrap_or(SystemTime::UNIX_EPOCH);
            remove_old(ops, cache_dir, cutoff, &mut report);
        } else {
            remove_tree(ops, cache_dir, &mut report);
        }
    }
    Ok(report)
}

fn collect_files(
    ops: &mut dyn CleanOps,
    path: &Path,
    files: &mut Vec<PathBuf>,
    report: &mut CleanReport,
) {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(error) => {
            report.failures.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    if metadata.file_type().is_symlink() {
        return;
    }
    if metadata.is_file() {
        files.push(path.to_path_buf());
        return;
    }
    match ops.read_dir(path) {
        Ok(entries) => {
            for child in entries {
                collect_files(ops, &child, files, report);
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => report.failures.push(format!("{}: {error}", path.display())),
    }
}

fn remove_tree(ops: &mut dyn CleanOps, path: &Path, report: &mut CleanReport) {
    let mut files = Vec::new();
    collect_files(ops, path, &mut files, report);
    let failures_before_files = report.failures.len();
    for file in files {
        remove_one(ops, &file, report);
    }
    if report.failures.len() > failures_before_files {
        return;
    }
    match ops.remove_dir_all(path) {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(_) if !path.exists() => (),
        Err(error) => report.failures.push(format!("{}: {error}", path.display())),
    }
}

fn remove_one(ops: &mut dyn CleanOps, path: &Path, report: &mut CleanReport) {
    let size = fs::symlink_metadata(path)
        .ok()
        .filter(|meta| meta.file_type().is_file())
        .map_or(0, |meta| meta.len());
    match ops.remove_file(path) {
        Ok(()) => {
            report.freed_bytes = report.freed_bytes.saturating_add(size);
            report.removed_files += 1;
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => report.failures.push(format!("{}: {error}", path.display())),
    }
}

fn remove_old(ops: &mut dyn CleanOps, path: &Path, cutoff: SystemTime, report: &mut CleanReport) {
    let mut files = Vec::new();
    collect_files(ops, path, &mut files, report);
    for file in files {
        let old = fs::symlink_metadata(&file)
            .ok()
            .and_then(|meta| meta.modified().ok())
            .is_some_and(|modified| modified < cutoff);
        if old {
            remove_one(ops, &file, report);
        }
    }
    remove_empty_dirs(ops, path, report);
}

fn remove_empty_dirs(ops: &mut dyn CleanOps, path: &Path, report: &mut CleanReport) {
    let entries = match ops.read_dir(path) {
        Ok(entries) => entries,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return;
        }
        Err(error) => {
            report.failures.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    for child in entries {
        if fs::symlink_metadata(&child)
            .is_ok_and(|meta| meta.is_dir() && !meta.file_type().is_symlink())
        {
            remove_empty_dirs(ops, &child, report);
        }
    }
    match ops.remove_dir(path) {
        Ok(()) => (),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) => {}
        Err(error) => report.failures.push(format!("{}: {error}", path.display())),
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

    struct FailingOps {
        fail_file: bool,
        fail_tree: bool,
    }
    impl CleanOps for FailingOps {
        fn read_dir(&mut self, path: &Path) -> io::Result<Vec<PathBuf>> {
            RealOps.read_dir(path)
        }
        fn remove_file(&mut self, path: &Path) -> io::Result<()> {
            if self.fail_file {
                Err(io::Error::other("injected file failure"))
            } else {
                fs::remove_file(path)
            }
        }
        fn remove_dir_all(&mut self, path: &Path) -> io::Result<()> {
            if self.fail_tree {
                Err(io::Error::other("injected tree failure"))
            } else {
                fs::remove_dir_all(path)
            }
        }
        fn remove_dir(&mut self, path: &Path) -> io::Result<()> {
            fs::remove_dir(path)
        }
    }

    fn project(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "ayas-clean-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("ayas.toml"), "name = \"x\"").unwrap();
        path
    }

    #[test]
    fn reports_failed_file_removal_and_counts_only_successes() {
        let root = project("remove-file");
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("target").join("a"), "123").unwrap();
        fs::write(root.join("target").join("b"), "12").unwrap();
        struct OneFailure {
            failed: PathBuf,
        }
        impl CleanOps for OneFailure {
            fn read_dir(&mut self, p: &Path) -> io::Result<Vec<PathBuf>> {
                RealOps.read_dir(p)
            }
            fn remove_file(&mut self, p: &Path) -> io::Result<()> {
                if p == self.failed {
                    Err(io::Error::other("no"))
                } else {
                    fs::remove_file(p)
                }
            }
            fn remove_dir_all(&mut self, p: &Path) -> io::Result<()> {
                fs::remove_dir_all(p)
            }
            fn remove_dir(&mut self, p: &Path) -> io::Result<()> {
                fs::remove_dir(p)
            }
        }
        let failed = root.join("target").join("a");
        let mut ops = OneFailure {
            failed: failed.clone(),
        };
        let report = clean_project_with_ops(
            &mut ops,
            CleanOptions {
                root: &root,
                all: true,
                older_than: None,
                cache_root: None,
                cache: false,
            },
        )
        .unwrap();
        assert_eq!(report.freed_bytes, 2);
        assert_eq!(report.removed_files, 1);
        let needle = failed.display().to_string();
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains(&needle))
        );
        assert!(failed.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reports_failed_tree_removal() {
        let root = project("remove-tree");
        fs::create_dir_all(root.join("target")).unwrap();
        let mut ops = FailingOps {
            fail_file: false,
            fail_tree: true,
        };
        let report = clean_project_with_ops(
            &mut ops,
            CleanOptions {
                root: &root,
                all: true,
                older_than: None,
                cache_root: None,
                cache: false,
            },
        )
        .unwrap();
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("target"))
        );
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlinked_roots_and_skips_nested_symlinks() {
        use std::os::unix::fs::symlink;
        let root = project("symlink-root");
        let outside = project("outside");
        fs::create_dir_all(outside.join("target")).unwrap();
        fs::write(outside.join("target/keep"), "outside").unwrap();
        symlink(outside.join("target"), root.join("target")).unwrap();
        let report = clean_project(&root, true, None, None, false).unwrap();
        assert!(
            report
                .failures
                .iter()
                .any(|failure| failure.contains("refusing to follow symlink"))
        );
        assert!(outside.join("target/keep").exists());
        fs::remove_file(root.join("target")).unwrap();
        fs::create_dir_all(root.join("target")).unwrap();
        symlink(outside.join("target/keep"), root.join("target/link")).unwrap();
        clean_project(&root, true, None, None, false).unwrap();
        assert!(outside.join("target/keep").exists());
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(outside);
    }

    #[test]
    fn invalid_root_is_fatal() {
        assert!(
            clean_project(
                Path::new("/definitely/missing/ayas"),
                true,
                None,
                None,
                false
            )
            .is_err()
        );
    }
}
