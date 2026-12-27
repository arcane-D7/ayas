//! `ayas dev`: prepare, build, run and restart the app when watched files change.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::config::Config;
use crate::{generate, paths, watcher::Watcher};

#[derive(Serialize)]
struct DevLock {
    pid: u32,
    host: String,
    port: u16,
    hmr_port: u16,
    started_at: u64,
}

struct LockGuard(PathBuf);
impl Drop for LockGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Runs the dev loop in `root` until Ctrl-C.
pub fn run(root: &Path, port_override: Option<u16>, host_override: Option<String>) -> Result<()> {
    let config = Config::load(root)?;
    let host = host_override.unwrap_or_else(|| config.dev_host.clone());
    let hmr = crate::hmr::HmrHandle::start()?;
    let port = port_override.unwrap_or(config.dev_port);
    let addr = format!("{host}:{port}");
    generate::prepare(root, &config)?;
    let lock_path = write_lock(root, &host, port, hmr.port())?;
    let _lock_guard = LockGuard(lock_path.clone());
    let child_slot: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    install_signal_handler(Arc::clone(&child_slot), lock_path);
    println!("Ayas dev server: http://{addr}");
    if let Err(err) = restart_app(root, &config, &addr, &child_slot, hmr.port()) {
        eprintln!("build failed: {err:#}");
    }
    let (_watcher, events) = Watcher::start(root, &config)?;
    while let Ok(event) = events.recv() {
        if is_css_change(root, &config, &event.paths) {
            match crate::css::generate(root, &config) {
                Ok(_) => {
                    hmr.broadcast_css();
                    println!("css change; hot-swapped");
                }
                Err(err) => eprintln!("build failed: {err:#}"),
            }
            continue;
        }
        reap_child(&child_slot);
        println!("change detected: {} path(s); rebuilding", event.paths.len());
        match generate::prepare(root, &config)
            .and_then(|()| restart_app(root, &config, &addr, &child_slot, hmr.port()))
        {
            Ok(()) => hmr.broadcast_reload(),
            Err(err) => eprintln!("build failed: {err:#}"),
        }
    }
    Ok(())
}

pub(crate) fn is_css_change(root: &Path, config: &Config, paths: &[PathBuf]) -> bool {
    if paths.is_empty() {
        return false;
    }
    let css = root.join(&config.css);
    let parent = css.parent().unwrap_or(root);
    paths.iter().all(|path| {
        path == &css
            || (path.starts_with(parent) && path.extension().is_some_and(|ext| ext == "css"))
    })
}

fn write_lock(root: &Path, host: &str, port: u16, hmr_port: u16) -> Result<PathBuf> {
    let dir = root.join(".ayas/dev");
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let path = dir.join("lock");
    let started_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock is before unix epoch")?
        .as_secs();
    let lock = DevLock {
        pid: std::process::id(),
        host: host.to_owned(),
        port,
        hmr_port,
        started_at,
    };
    let json = serde_json::to_vec(&lock).context("failed to encode dev lock")?;
    fs::write(&path, json).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}

fn install_signal_handler(slot: Arc<Mutex<Option<Child>>>, lock: PathBuf) {
    if let Err(err) = ctrlc::set_handler(move || {
        stop_child(&slot);
        let _ = fs::remove_file(&lock);
        std::process::exit(0);
    }) {
        eprintln!("warning: failed to install the Ctrl-C handler: {err}");
    }
}

fn stop_child(slot: &Mutex<Option<Child>>) {
    if let Ok(mut guard) = slot.lock() {
        if let Some(child) = guard.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
        *guard = None;
    }
}

fn reap_child(slot: &Mutex<Option<Child>>) {
    let exited = match slot.lock() {
        Ok(mut guard) => match guard.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(Some(status)) => {
                    if !status.success() {
                        eprintln!("app exited with {status}; waiting for changes");
                    }
                    true
                }
                Ok(None) => false,
                Err(err) => {
                    eprintln!("failed to poll the app: {err}");
                    false
                }
            },
            None => false,
        },
        Err(_) => false,
    };
    if exited && let Ok(mut guard) = slot.lock() {
        *guard = None;
    }
}

fn restart_app(
    root: &Path,
    config: &Config,
    addr: &str,
    slot: &Mutex<Option<Child>>,
    hmr_port: u16,
) -> Result<()> {
    stop_child(slot);
    build_app(root)?;
    let binary = paths::app_binary(root, &config.name, false);
    if !binary.exists() {
        bail!(
            "built binary {} was not found; check that `name` in ayas.toml matches the Cargo package name",
            binary.display()
        );
    }
    let child = Command::new(&binary)
        .current_dir(root)
        .env("AYAS_ADDR", addr)
        .env("AYAS_DEV_HMR_URL", format!("http://127.0.0.1:{hmr_port}"))
        .stdin(Stdio::null())
        .spawn()
        .with_context(|| format!("failed to run {}", binary.display()))?;
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(child);
    }
    Ok(())
}

fn build_app(root: &Path) -> Result<()> {
    let status = Command::new("cargo")
        .args(["build", "--quiet"])
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .current_dir(root)
        .status()
        .context("failed to run cargo build")?;
    if !status.success() {
        bail!("cargo build failed");
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::is_css_change;
    use crate::config::Config;
    use std::path::PathBuf;

    fn config() -> Config {
        Config {
            name: "test".into(),
            app_dir: "app".into(),
            css: "theme.css".into(),
            dev_host: "127.0.0.1".into(),
            dev_port: 3000,
            debounce_ms: 80,
        }
    }

    #[test]
    fn classifies_css_only_events_but_not_mixed_changes() {
        let root = PathBuf::from("/project");
        assert!(is_css_change(&root, &config(), &[root.join("theme.css")]));
        assert!(is_css_change(
            &root,
            &config(),
            &[root.join("assets/extra.css")]
        ));
        assert!(!is_css_change(
            &root,
            &config(),
            &[root.join("app/page.rs")]
        ));
        assert!(!is_css_change(
            &root,
            &config(),
            &[root.join("theme.css"), root.join("app/page.rs")]
        ));
    }
}
