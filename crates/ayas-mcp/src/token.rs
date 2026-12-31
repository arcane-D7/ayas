//! Per-project bearer-token storage.

use std::fs;
use std::io;
#[cfg(unix)]
use std::io::Read;
use std::path::{Path, PathBuf};

/// Returns the private token file path for a project root.
pub fn token_path(root: &Path) -> PathBuf {
    root.join(".ayas/agent/token")
}

/// Creates a new 256-bit bearer token and stores it with private permissions.
pub fn write_token(root: &Path) -> io::Result<String> {
    write_token_with(root, fill_entropy)
}

fn write_token_with(
    root: &Path,
    fill: impl FnOnce(&mut [u8]) -> io::Result<()>,
) -> io::Result<String> {
    let path = token_path(root);
    if path.exists() {
        return fs::read_to_string(&path).map(|token| token.trim().to_owned());
    }
    let mut bytes = [0; 32];
    fill(&mut bytes)?;
    let token = bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("invalid token path"))?;
    fs::create_dir_all(dir)?;
    fs::write(&path, &token)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(token)
}

/// Reads and trims a stored token, returning `None` when the file is absent or empty.
pub fn read_token(root: &Path) -> io::Result<Option<String>> {
    let text = match fs::read_to_string(token_path(root)) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let token = text.trim();
    Ok((!token.is_empty()).then(|| token.to_owned()))
}

/// Removes the token file, succeeding when it does not exist.
pub fn remove_token(root: &Path) -> io::Result<()> {
    match fs::remove_file(token_path(root)) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn fill_entropy(buf: &mut [u8]) -> io::Result<()> {
    #[cfg(unix)]
    {
        fs::File::open("/dev/urandom")?.read_exact(buf)
    }
    #[cfg(not(unix))]
    {
        getrandom::fill(buf).map_err(|error| io::Error::other(error.to_string()))
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn entropy_failure_does_not_create_token_or_change_existing_token() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "ayas-token-fail-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let failed = write_token_with(&root, |_| Err(io::Error::other("entropy failed")));
        assert!(failed.is_err());
        assert!(!token_path(&root).exists());
        fs::create_dir_all(token_path(&root).parent().unwrap()).unwrap();
        fs::write(token_path(&root), "existing").unwrap();
        let token = write_token_with(&root, |_| Err(io::Error::other("unused"))).unwrap();
        assert_eq!(token, "existing");
        assert_eq!(fs::read_to_string(token_path(&root)).unwrap(), "existing");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn writes_a_private_roundtrip_token() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "ayas-token-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let token = write_token(&root).expect("token");
        assert_eq!(token.len(), 64);
        assert_eq!(
            read_token(&root).expect("read").as_deref(),
            Some(token.as_str())
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(token_path(&root))
                    .expect("metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        remove_token(&root).expect("remove");
        let _ = fs::remove_dir_all(root);
    }
}
