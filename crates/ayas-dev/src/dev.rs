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
    run_id: String,
    pid: u32,
    host: String,
    port: u16,
    hmr_port: u16,
    mcp_port: u16,
    started_at: u64,
}

struct OwnershipGuard {
    root: PathBuf,
    run_id: String,
}
impl Drop for OwnershipGuard {
    fn drop(&mut self) {
        crate::owner::release(&self.root, &self.run_id);
    }
}

fn push_log(logs: &Mutex<std::collections::VecDeque<String>>, line: String) {
    if let Ok(mut items) = logs.lock() {
        items.push_back(line);
        while items.len() > 500 {
            items.pop_front();
        }
    }
}

/// Runs the dev loop in `root` until Ctrl-C.
pub fn run(root: &Path, port_override: Option<u16>, host_override: Option<String>) -> Result<()> {
    let run_id = crate::owner::acquire(root)
        .map_err(|err| anyhow::anyhow!("failed to acquire dev ownership: {err}"))?;
    let _ownership = OwnershipGuard {
        root: root.to_path_buf(),
        run_id: run_id.clone(),
    };
    let config = Config::load(root)?;
    let host = host_override.unwrap_or_else(|| config.dev_host.clone());
    let port = port_override.unwrap_or(config.dev_port);
    let logs = Arc::new(Mutex::new(std::collections::VecDeque::new()));
    if let Err(err) = ayas_mcp::token::write_token(root) {
        eprintln!("warning: failed to write MCP token: {err}");
    }
    let hmr_port = Arc::new(std::sync::atomic::AtomicU16::new(0));
    let hmr = start_agent_hmr(AgentHmrContext {
        root,
        config: &config,
        host: &host,
        port,
        logs: Arc::clone(&logs),
        hmr_port: Arc::clone(&hmr_port),
    })?;
    hmr_port.store(hmr.port(), std::sync::atomic::Ordering::Relaxed);
    let addr = format!("{host}:{port}");
    write_lock(root, &run_id, &host, port, hmr.port())?;
    let child_slot: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    install_signal_handler(Arc::clone(&child_slot), root.to_path_buf(), run_id);
    println!("Ayas dev server: http://{addr}");
    push_log(&logs, format!("Ayas dev server: http://{addr}"));
    run_watch_loop(WatchContext {
        root,
        config: &config,
        host: &host,
        port,
        addr: &addr,
        child_slot: &child_slot,
        hmr: &hmr,
        logs: &logs,
    })
}

struct AgentHmrContext<'a> {
    root: &'a Path,
    config: &'a Config,
    host: &'a str,
    port: u16,
    logs: Arc<Mutex<std::collections::VecDeque<String>>>,
    hmr_port: Arc<std::sync::atomic::AtomicU16>,
}

fn start_agent_hmr(context: AgentHmrContext<'_>) -> Result<crate::hmr::HmrHandle> {
    let AgentHmrContext {
        root,
        config,
        host,
        port,
        logs,
        hmr_port,
    } = context;
    let provider_root = root.to_path_buf();
    let provider_config = config.clone();
    let provider_host = host.to_owned();
    let provider_logs = Arc::clone(&logs);
    let factory_port = Arc::clone(&hmr_port);
    crate::hmr::HmrHandle::start_with_agent(root.to_path_buf(), logs, move |status| {
        Arc::new(crate::agent_provider::DevAgentProvider::new(
            crate::agent_provider::ProviderContext {
                root: provider_root,
                config: provider_config,
                host: provider_host,
                port,
                hmr_port: factory_port,
                logs: provider_logs,
                status,
            },
        ))
    })
    .map_err(Into::into)
}

struct WatchContext<'a> {
    root: &'a Path,
    config: &'a Config,
    host: &'a str,
    port: u16,
    addr: &'a str,
    child_slot: &'a Mutex<Option<Child>>,
    hmr: &'a crate::hmr::HmrHandle,
    logs: &'a Mutex<std::collections::VecDeque<String>>,
}

fn run_watch_loop(context: WatchContext<'_>) -> Result<()> {
    let WatchContext {
        root,
        config,
        host,
        port,
        addr,
        child_slot,
        hmr,
        ..
    } = context;
    let mut overlay = None;
    let mut observed = HashMap::new();
    match prepare_and_build(root, config) {
        Ok(()) => {
            spawn_app(root, config, addr, child_slot, hmr.port())?;
            hmr.set_status("ok", Vec::new());
        }
        Err(failure) => show_failure(&mut overlay, hmr, host, port, failure),
    }
    let (_watcher, events) = Watcher::start(root, config)?;
    while let Ok(event) = events.recv() {
        process_watch_event(&context, event, &mut overlay, &mut observed)?;
    }
    if let Some(server) = overlay {
        server.stop();
    }
    Ok(())
}

fn process_watch_event(
    context: &WatchContext<'_>,
    event: crate::watcher::WatchEvent,
    overlay: &mut Option<OverlayServer>,
    observed: &mut HashMap<PathBuf, (u64, Option<SystemTime>)>,
) -> Result<()> {
    let WatchContext {
        root,
        config,
        host,
        port,
        addr,
        child_slot,
        hmr,
        logs,
    } = context;
    if !has_new_file_state(&event.paths, observed) {
        return Ok(());
    }
    if is_css_change(root, config, &event.paths) && overlay.is_none() {
        match crate::css::generate(root, config) {
            Ok(_) => {
                hmr.broadcast_css();
                println!("css change; hot-swapped");
            }
            Err(err) => eprintln!("build failed: {err:#}"),
        }
        return Ok(());
    }
    stop_child(child_slot);
    println!(
        "change detected: {} path(s); rebuilding: {:?}",
        event.paths.len(),
        event.paths
    );
    push_log(
        logs,
        format!("change detected: {} path(s); rebuilding", event.paths.len()),
    );
    hmr.set_status("building", Vec::new());
    match prepare_and_build(root, config) {
        Ok(()) => {
            if let Some(server) = overlay.take() {
                server.stop();
            }
            spawn_app(root, config, addr, child_slot, hmr.port())?;
            hmr.set_status("ok", Vec::new());
            hmr.broadcast_reload();
        }
        Err(failure) => show_failure(overlay, hmr, host, *port, failure),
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

fn write_lock(root: &Path, run_id: &str, host: &str, port: u16, hmr_port: u16) -> Result<()> {
    let dir = root.join(".ayas/dev");
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let path = dir.join("lock");
    let started_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock is before unix epoch")?
        .as_secs();
    let lock = DevLock {
        run_id: run_id.to_owned(),
        pid: std::process::id(),
        host: host.to_owned(),
        port,
        hmr_port,
        mcp_port: hmr_port,
        started_at,
    };
    let json = serde_json::to_value(lock).context("failed to encode dev lock")?;
    crate::owner::write_lock(root, run_id, json)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

fn install_signal_handler(slot: Arc<Mutex<Option<Child>>>, root: PathBuf, run_id: String) {
    if let Err(err) = ctrlc::set_handler(move || {
        stop_child(&slot);
        crate::owner::release(&root, &run_id);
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
