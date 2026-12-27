//! `ayas dev`: compile CSS, build the app, run it and restart on changes.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, bail};

use crate::config::Config;
use crate::{css, generate};

/// Runs the dev loop in `root` until Ctrl-C.
pub fn run(root: &Path, port_override: Option<u16>, host_override: Option<String>) -> Result<()> {
    let config = Config::load(root)?;
    let host = host_override.unwrap_or_else(|| config.dev_host.clone());
    let port = port_override.unwrap_or(config.dev_port);
    let addr = format!("{host}:{port}");

    css::generate(root, &config)?;
    generate::routes(root, &config)?;

    let child_slot: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    install_signal_handler(Arc::clone(&child_slot));
    println!("Ayas dev server: http://{addr}");

    let mut last_fingerprint = fingerprint(root, &config)?;
    if let Err(err) = restart_app(root, &config, &addr, &child_slot) {
        eprintln!("build failed: {err:#}");
    }

    loop {
        thread::sleep(Duration::from_millis(300));
        reap_child(&child_slot);
        let next = fingerprint(root, &config)?;
        if next == last_fingerprint {
            continue;
        }
        last_fingerprint = next;
        println!("change detected; rebuilding");
        if let Err(err) = generate::routes(root, &config) {
            eprintln!("route error: {err:#}");
            continue;
        }
        match css::generate(root, &config) {
            Ok(_) => {
                if let Err(err) = restart_app(root, &config, &addr, &child_slot) {
                    eprintln!("build failed: {err:#}");
                }
            }
            Err(err) => eprintln!("css error: {err:#}"),
        }
    }
}

fn install_signal_handler(slot: Arc<Mutex<Option<Child>>>) {
    let result = ctrlc::set_handler(move || {
        stop_child(&slot);
        std::process::exit(0);
    });
    if let Err(err) = result {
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
) -> Result<()> {
    stop_child(slot);
    build_app(root)?;
    let binary = binary_path(root, config)?;
    let child = Command::new(&binary)
        .current_dir(root)
        .env("AYAS_ADDR", addr)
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
        .arg("build")
        .arg("--quiet")
        .current_dir(root)
        .status()
        .context("failed to run cargo build")?;
    if !status.success() {
        bail!("cargo build failed");
    }
    Ok(())
}

fn binary_path(root: &Path, config: &Config) -> Result<PathBuf> {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                root.join(path)
            }
        }
        None => root.join("target"),
    };
    let binary = target.join("debug").join(&config.name);
    if !binary.exists() {
        bail!(
            "built binary {} was not found; check that `name` in ayas.toml matches the Cargo package name",
            binary.display()
        );
    }
    Ok(binary)
}

fn fingerprint(root: &Path, config: &Config) -> Result<u64> {
    let mut entries: Vec<(String, u64, u64)> = Vec::new();
    {
        let mut collect = |path: &Path| {
            if let Ok(meta) = std::fs::metadata(path) {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
                    .map(|duration| duration.as_nanos() as u64)
                    .unwrap_or(0);
                entries.push((path.to_string_lossy().into_owned(), modified, meta.len()));
            }
        };
        for relative in [
            config.app_dir.as_str(),
            "src",
            "components",
            config.css.as_str(),
            "ayas.toml",
        ] {
            collect_tree(&root.join(relative), &mut collect);
        }
    }
    entries.sort();
    let mut hasher = DefaultHasher::new();
    entries.hash(&mut hasher);
    Ok(hasher.finish())
}

fn collect_tree(path: &Path, visit: &mut impl FnMut(&Path)) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    if meta.is_file() {
        visit(path);
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let child = entry.path();
        if child.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if matches!(name.as_ref(), "target" | ".ayas" | ".git") {
                continue;
            }
            collect_tree(&child, visit);
        } else {
            visit(&child);
        }
    }
}
