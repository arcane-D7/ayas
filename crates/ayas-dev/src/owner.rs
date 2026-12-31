//! Exclusive ownership for a project's active development run.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct Owner {
    run_id: String,
    pid: u32,
    started: u64,
}

/// Acquires project ownership, recovering once from a dead process owner.
pub fn acquire(root: &Path) -> io::Result<String> {
    let dir = root.join(".ayas/dev");
    fs::create_dir_all(&dir)?;
    let path = dir.join("owner.lock");
    let run_id = make_run_id();
    let owner = Owner {
        run_id: run_id.clone(),
        pid: std::process::id(),
        started: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    };
    match create_owner(&path, &owner) {
        Ok(()) => Ok(run_id),
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
            let existing = read_owner(&path)?;
            if process_alive(existing.pid) {
                return Err(io::Error::other(format!(
                    "another ayas dev is running for this project (pid {})",
                    existing.pid
                )));
            }
            fs::remove_file(&path)?;
            let _ = fs::remove_file(dir.join("lock"));
            let _ = ayas_mcp::token::remove_token(root);
            create_owner(&path, &owner)?;
            Ok(run_id)
        }
        Err(err) => Err(err),
    }
}

/// Removes this run's lock, owner and token only while it still owns the files.
pub fn release(root: &Path, run_id: &str) {
    let dir = root.join(".ayas/dev");
    let owner_path = dir.join("owner.lock");
    if read_owner(&owner_path).is_ok_and(|owner| owner.run_id == run_id) {
        remove_matching_lock(&dir.join("lock"), run_id);
        let _ = ayas_mcp::token::remove_token(root);
        let _ = fs::remove_file(owner_path);
    }
}

fn create_owner(path: &Path, owner: &Owner) -> io::Result<()> {
    let data = serde_json::to_vec(owner).map_err(io::Error::other)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(&data)?;
    file.sync_all()
}

fn read_owner(path: &Path) -> io::Result<Owner> {
    let data = fs::read(path)?;
    serde_json::from_slice(&data).map_err(io::Error::other)
}

fn remove_matching_lock(path: &Path, run_id: &str) {
    let Ok(data) = fs::read(path) else {
        return;
    };
    let matches = serde_json::from_slice::<serde_json::Value>(&data)
        .ok()
        .and_then(|value| {
            value
                .get("run_id")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|stored| stored == run_id);
    if matches {
        let _ = fs::remove_file(path);
    }
}

#[cfg(unix)]
#[allow(unsafe_code)]
fn process_alive(pid: u32) -> bool {
    let Ok(pid) = i32::try_from(pid) else {
        return false;
    };
    // SAFETY: kill(pid, 0) only checks process existence and sends no signal.
    let result = unsafe { libc::kill(pid, 0) };
    result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    // SAFETY: OpenProcess returns either a null handle or an owned process handle.
    // The successful handle is used only for querying its exit code and is closed once.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return GetLastError() == 5;
        }
        let mut code = 0;
        let alive = GetExitCodeProcess(handle, &mut code) != 0 && code == 259;
        CloseHandle(handle);
        alive
    }
}

fn make_run_id() -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!(
        "{}-{time:x}-{:x}",
        std::process::id(),
        COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}

/// Writes a lock record for callers that need ownership-aware cleanup.
pub fn write_lock(root: &Path, run_id: &str, data: serde_json::Value) -> io::Result<PathBuf> {
    let path = root.join(".ayas/dev/lock");
    let mut lock = data;
    if let Some(object) = lock.as_object_mut() {
        object.insert(
            "run_id".into(),
            serde_json::Value::String(run_id.to_owned()),
        );
    }
    fs::write(&path, serde_json::to_vec(&lock).map_err(io::Error::other)?)?;
    Ok(path)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "ayas-owner-{}-{}",
            std::process::id(),
            make_run_id()
        ));
        fs::create_dir_all(path.join(".ayas/agent")).unwrap();
        path
    }

    #[test]
    fn acquires_free_owner_and_rejects_live_owner_without_touching_files() {
        let root = root();
        let run = acquire(&root).unwrap();
        write_lock(&root, &run, serde_json::json!({"pid":std::process::id()})).unwrap();
        fs::write(ayas_mcp::token::token_path(&root), "stable").unwrap();
        let lock_before = fs::read(root.join(".ayas/dev/lock")).unwrap();
        assert!(
            acquire(&root)
                .unwrap_err()
                .to_string()
                .contains(&std::process::id().to_string())
        );
        assert_eq!(fs::read(root.join(".ayas/dev/lock")).unwrap(), lock_before);
        assert_eq!(
            fs::read_to_string(ayas_mcp::token::token_path(&root)).unwrap(),
            "stable"
        );
        release(&root, &run);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn takes_over_dead_owner_and_release_checks_run_id() {
        let root = root();
        let dir = root.join(".ayas/dev");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("owner.lock"),
            format!("{{\"run_id\":\"dead\",\"pid\":{},\"started\":0}}", u32::MAX),
        )
        .unwrap();
        fs::write(dir.join("lock"), "stale").unwrap();
        fs::write(ayas_mcp::token::token_path(&root), "stale-token").unwrap();
        let run = acquire(&root).unwrap();
        assert!(!dir.join("lock").exists());
        assert!(!ayas_mcp::token::token_path(&root).exists());
        write_lock(&root, &run, serde_json::json!({"pid":std::process::id()})).unwrap();
        release(&root, "other");
        assert!(dir.join("owner.lock").exists());
        assert!(dir.join("lock").exists());
        release(&root, &run);
        assert!(!dir.join("owner.lock").exists());
        assert!(!dir.join("lock").exists());
        let _ = fs::remove_dir_all(root);
    }
}
