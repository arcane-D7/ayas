//! Per-project bearer-token storage.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// Returns the private token file path for a project root.
pub fn token_path(root: &Path) -> PathBuf {
    root.join(".ayas/agent/token")
}

/// Creates a new 256-bit bearer token and stores it with private permissions.
pub fn write_token(root: &Path) -> io::Result<String> {
    let path = token_path(root);
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("invalid token path"))?;
    fs::create_dir_all(dir)?;
    let bytes = random_bytes()?;
    let token = bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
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

fn random_bytes() -> io::Result<[u8; 32]> {
    let mut bytes = [0; 32];
    #[cfg(unix)]
    if fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .is_ok()
    {
        return Ok(bytes);
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut hasher = Sha256::new();
    hasher.update(timestamp.to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let first = hasher.finalize();
    let mut second = Sha256::new();
    second.update(first);
    second.update(b"ayas-mcp-token-fallback");
    bytes[..].copy_from_slice(&[first.as_slice(), second.finalize().as_slice()].concat());
    Ok(bytes)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_private_roundtrip_token() {
        let root = std::env::temp_dir().join(format!("ayas-token-{}", std::process::id()));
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
