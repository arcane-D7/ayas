//! `ayas dev`: prepare, build, run and restart the app when watched files change.

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::config::Config;
use crate::diagnostics::{BuildFailure, Diagnostic, parse_cargo_json};
use crate::overlay::OverlayServer;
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
    let lock_path = write_lock(root, &host, port, hmr.port())?;
    let _lock_guard = LockGuard(lock_path.clone());
    let child_slot: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    install_signal_handler(Arc::clone(&child_slot), lock_path);
    println!("Ayas dev server: http://{addr}");
    let mut overlay = None;
    let mut observed = HashMap::new();
    match prepare_and_build(root, &config) {
        Ok(()) => {
            spawn_app(root, &config, &addr, &child_slot, hmr.port())?;
            hmr.set_status("ok", Vec::new());
        }
        Err(failure) => {
            show_failure(&mut overlay, &hmr, &host, port, failure);
        }
    }
    let (_watcher, events) = Watcher::start(root, &config)?;
    while let Ok(event) = events.recv() {
        if !has_new_file_state(&event.paths, &mut observed) {
            continue;
        }
        if is_css_change(root, &config, &event.paths) && overlay.is_none() {
            match crate::css::generate(root, &config) {
                Ok(_) => {
                    hmr.broadcast_css();
                    println!("css change; hot-swapped");
                }
                Err(err) => eprintln!("build failed: {err:#}"),
            }
            continue;
        }
        stop_child(&child_slot);
        println!(
            "change detected: {} path(s); rebuilding: {:?}",
            event.paths.len(),
            event.paths
        );
        hmr.set_status("building", Vec::new());
        match prepare_and_build(root, &config) {
            Ok(()) => {
                if let Some(server) = overlay.take() {
                    server.stop();
                }
                spawn_app(root, &config, &addr, &child_slot, hmr.port())?;
                hmr.set_status("ok", Vec::new());
                hmr.broadcast_reload();
            }
            Err(failure) => show_failure(&mut overlay, &hmr, &host, port, failure),
        }
    }
    if let Some(server) = overlay {
        server.stop();
    }
    Ok(())
}

fn has_new_file_state(
    paths: &[PathBuf],
    observed: &mut HashMap<PathBuf, (u64, Option<SystemTime>)>,
) -> bool {
    let mut changed = false;
    for path in paths {
        let Ok(metadata) = fs::metadata(path) else {
            continue;
        };
        let current = (metadata.len(), metadata.modified().ok());
        if observed.get(path) != Some(&current) {
            changed = true;
        }
        observed.insert(path.clone(), current);
    }
    changed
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

fn prepare_and_build(root: &Path, config: &Config) -> std::result::Result<(), BuildFailure> {
    if let Err(err) = generate::prepare(root, config) {
        return Err(synthetic_failure(format!("{err:#}")));
    }
    let output = Command::new("cargo")
        .args(["build", "--message-format=json"])
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|err| synthetic_failure(format!("failed to run cargo build: {err}")))?;
    collect_build(output)
}

fn collect_build(mut command: Child) -> std::result::Result<(), BuildFailure> {
    let diagnostics = command
        .stdout
        .take()
        .map(|stdout| parse_cargo_json(BufReader::new(stdout).lines().map_while(Result::ok)))
        .unwrap_or_default();
    let status = command
        .wait()
        .map_err(|err| synthetic_failure(format!("failed to wait for cargo build: {err}")))?;
    if status.success() {
        return Ok(());
    }
    let mut failure = BuildFailure {
        diagnostics,
        summary: String::new(),
    };
    failure.summary = failure.format_summary(8);
    if failure.summary.is_empty() {
        failure.summary = "cargo build failed without compiler diagnostics".to_owned();
    }
    Err(failure)
}

fn synthetic_failure(message: String) -> BuildFailure {
    let diagnostic = Diagnostic {
        level: "error".into(),
        code: None,
        message: message.clone(),
        file: None,
        line: None,
        column: None,
        snippet: None,
        rendered: message.clone(),
    };
    BuildFailure {
        diagnostics: vec![diagnostic],
        summary: message,
    }
}

fn show_failure(
    overlay: &mut Option<OverlayServer>,
    hmr: &crate::hmr::HmrHandle,
    host: &str,
    port: u16,
    failure: BuildFailure,
) {
    eprintln!("build failed: {}", failure.summary);
    if let Some(server) = overlay.as_ref() {
        server.update(failure.diagnostics.clone());
    } else {
        match OverlayServer::start(
            host,
            port,
            failure.diagnostics.clone(),
            Some(format!("http://127.0.0.1:{}", hmr.port())),
        ) {
            Ok(server) => *overlay = Some(server),
            Err(err) => eprintln!("warning: {err}"),
        }
    }
    hmr.set_status("error", failure.diagnostics);
    hmr.broadcast_error(&failure.summary);
}

fn spawn_app(
    root: &Path,
    config: &Config,
    addr: &str,
    slot: &Mutex<Option<Child>>,
    hmr_port: u16,
) -> Result<()> {
    let binary = paths::app_binary(root, &config.name, false);
    if !binary.exists() {
        bail!("built binary {} was not found", binary.display());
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
            budget: crate::config::BudgetConfig::default(),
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
