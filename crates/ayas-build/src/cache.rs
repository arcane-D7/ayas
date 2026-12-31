//! Content-addressed build artifact storage. Stores enforce the configured quota
//! on every write (default 10 GiB, overridden by `AYAS_CACHE_QUOTA_MB`).

use std::fs::{self, File, FileTimes};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// Cache entry and byte totals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheStats {
    /// Number of stored blobs.
    pub entries: u64,
    /// Total size of stored blobs.
    pub bytes: u64,
}

/// Result of deleting old blobs to satisfy a quota.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PruneReport {
    /// Number of deleted blobs.
    pub removed: u64,
    /// Total bytes freed.
    pub freed_bytes: u64,
}

/// Resolves the shared cache directory.
pub fn cache_root() -> PathBuf {
    if let Some(path) = std::env::var_os("AYAS_CACHE_DIR")
        && !path.is_empty()
    {
        return PathBuf::from(path);
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join(".ayas/cache"))
        .unwrap_or_else(|| std::env::temp_dir().join("ayas-cache"))
}

/// Computes an unambiguous lowercase SHA-256 digest of byte parts.
pub fn hash_bytes(parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    format!("{:x}", hasher.finalize())
}

/// Returns the configured cache quota, defaulting to 10 GiB.
pub fn default_quota_bytes() -> u64 {
    std::env::var("AYAS_CACHE_QUOTA_MB")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(10240)
        .saturating_mul(1024 * 1024)
}

/// Loads and touches a blob in a specific cache root.
pub fn load_in(root: &Path, key: &str) -> Option<Vec<u8>> {
    let path = blob_path(root, key)?;
    let bytes = fs::read(&path).ok()?;
    if let Ok(file) = File::open(path) {
        let _ = file.set_times(FileTimes::new().set_modified(SystemTime::now()));
    }
    Some(bytes)
}

/// Atomically stores a blob in a specific cache root using the configured quota.
pub fn store_in(root: &Path, key: &str, data: &[u8]) -> io::Result<()> {
    store_with_quota_in(root, key, data, default_quota_bytes())
}

/// Stores a blob and prunes least-recently-used entries to `quota` bytes.
/// Blobs larger than the quota are skipped without creating a cache entry.
pub fn store_with_quota_in(root: &Path, key: &str, data: &[u8], quota: u64) -> io::Result<()> {
    if data.len() as u64 > quota {
        return Ok(());
    }
    store_blob_in(root, key, data)?;
    prune_in(root, quota)?;
    Ok(())
}

fn store_blob_in(root: &Path, key: &str, data: &[u8]) -> io::Result<()> {
    let path = blob_path(root, key).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "cache key must be non-empty hexadecimal",
        )
    })?;
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid cache root"))?;
    fs::create_dir_all(dir)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp = dir.join(format!(
        ".tmp-{}-{nanos}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&temp, data)?;
    fs::rename(&temp, path)
}

/// Returns blob counts and byte totals for a specific cache root.
pub fn stats_in(root: &Path) -> CacheStats {
    let mut stats = CacheStats {
        entries: 0,
        bytes: 0,
    };
    for path in blob_files(root) {
        if let Ok(metadata) = fs::metadata(path) {
            stats.entries += 1;
            stats.bytes = stats.bytes.saturating_add(metadata.len());
        }
    }
    stats
}

/// Removes least-recently-used blobs until the cache fits its quota.
pub fn prune_in(root: &Path, quota_bytes: u64) -> io::Result<PruneReport> {
    let mut files = Vec::new();
    for path in blob_files(root) {
        let metadata = fs::metadata(&path)?;
        files.push((
            metadata.modified().unwrap_or(UNIX_EPOCH),
            path,
            metadata.len(),
        ));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut bytes: u64 = files.iter().map(|(_, _, size)| *size).sum();
    let mut report = PruneReport {
        removed: 0,
        freed_bytes: 0,
    };
    for (_, path, size) in files {
        if bytes <= quota_bytes {
            break;
        }
        fs::remove_file(path)?;
        bytes = bytes.saturating_sub(size);
        report.removed += 1;
        report.freed_bytes = report.freed_bytes.saturating_add(size);
    }
    Ok(report)
}

/// Removes all cached blobs and returns bytes freed.
pub fn clear_in(root: &Path) -> io::Result<u64> {
    let stats = stats_in(root);
    let dir = root.join("cas");
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(stats.bytes)
}

/// Loads a blob from the configured cache.
pub fn load(key: &str) -> Option<Vec<u8>> {
    load_in(&cache_root(), key)
}
/// Stores a blob in the configured cache and enforces its configured quota.
pub fn store(key: &str, data: &[u8]) -> io::Result<()> {
    store_in(&cache_root(), key, data)
}
/// Reports the configured cache contents.
pub fn stats() -> CacheStats {
    stats_in(&cache_root())
}
/// Prunes the configured cache to its default quota.
pub fn prune() -> io::Result<PruneReport> {
    prune_in(&cache_root(), default_quota_bytes())
}
/// Clears the configured cache.
pub fn clear() -> io::Result<u64> {
    clear_in(&cache_root())
}

fn blob_path(root: &Path, key: &str) -> Option<PathBuf> {
    (!key.is_empty() && key.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| root.join("cas").join(key))
}

fn blob_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(root.join("cas")) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_file() {
            files.push(path);
        }
    }
    files
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    fn root() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "ayas-cas-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }
    #[test]
    fn roundtrip_stats_and_clear() {
        let root = root();
        store_in(&root, "a1", b"abc").unwrap();
        assert_eq!(load_in(&root, "a1"), Some(b"abc".to_vec()));
        assert_eq!(load_in(&root, "missing"), None);
        assert_eq!(
            stats_in(&root),
            CacheStats {
                entries: 1,
                bytes: 3
            }
        );
        assert_eq!(clear_in(&root).unwrap(), 3);
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn store_prunes_to_quota_and_skips_oversized_blobs() {
        let root = root();
        store_with_quota_in(&root, "a", b"aaaa", 3).unwrap();
        store_with_quota_in(&root, "b", b"bb", 3).unwrap();
        assert!(stats_in(&root).bytes <= 3);
        assert_eq!(load_in(&root, "b"), Some(b"bb".to_vec()));
        let oversized = root.join("oversized");
        store_with_quota_in(&oversized, "large", b"aaaa", 3).unwrap();
        assert_eq!(stats_in(&oversized).bytes, 0);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn store_returns_error_when_cas_path_is_not_a_directory() {
        let root = root();
        fs::write(root.join("cas"), "not a directory").unwrap();
        assert!(store_with_quota_in(&root, "a", b"x", 3).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn prunes_oldest_and_hashes_stably() {
        let root = root();
        for (key, data) in [("a", b"111".as_slice()), ("b", b"222"), ("c", b"333")] {
            store_in(&root, key, data).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let report = prune_in(&root, 3).unwrap();
        assert_eq!(report.removed, 2);
        assert_eq!(stats_in(&root).bytes, 3);
        assert_eq!(load_in(&root, "c"), Some(b"333".to_vec()));
        assert_eq!(hash_bytes(&[b"a", b"bc"]), hash_bytes(&[b"a", b"bc"]));
        assert_ne!(hash_bytes(&[b"a", b"bc"]), hash_bytes(&[b"ab", b"c"]));
        let _ = fs::remove_dir_all(root);
    }
}
