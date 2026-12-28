//! Debounced filesystem notifications for an Ayas project.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use notify::{Event, PollWatcher, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher};

use crate::config::Config;

/// A coalesced set of project paths changed during one debounce window.
#[derive(Debug, Clone)]
pub struct WatchEvent {
    /// Changed paths, excluding generated and build directories.
    pub paths: Vec<PathBuf>,
}

/// Owns the filesystem watcher and debounce worker for a development session.
pub struct Watcher {
    _watcher: WatchBackend,
}

enum WatchBackend {
    Native(RecommendedWatcher),
    Poll(PollWatcher),
}

impl WatchBackend {
    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        match self {
            Self::Native(watcher) => watcher.watch(path, mode),
            Self::Poll(watcher) => watcher.watch(path, mode),
        }
    }
}

impl Watcher {
    /// Starts watching project source, configuration, and the configured stylesheet.
    pub fn start(root: &Path, config: &Config) -> Result<(Self, Receiver<WatchEvent>)> {
        let (raw_tx, raw_rx) = mpsc::channel::<notify::Result<Event>>();
        let watcher = create_backend(raw_tx)?;
        let watcher = watch_targets(watcher, root, config)?;
        discard_startup_events(&raw_rx, Duration::from_millis(config.debounce_ms));
        let (event_tx, event_rx) = mpsc::channel();
        start_debounce_worker(raw_rx, event_tx, Duration::from_millis(config.debounce_ms))?;
        Ok((Self { _watcher: watcher }, event_rx))
    }
}

fn create_backend(raw_tx: Sender<notify::Result<Event>>) -> Result<WatchBackend> {
    let poll_tx = raw_tx.clone();
    match notify::recommended_watcher(move |event| {
        let _ = raw_tx.send(event);
    }) {
        Ok(watcher) => Ok(WatchBackend::Native(watcher)),
        Err(native_error) => {
            eprintln!(
                "warning: native filesystem watcher unavailable ({native_error}); using polling"
            );
            let poll = PollWatcher::new(
                move |event| {
                    let _ = poll_tx.send(event);
                },
                notify::Config::default().with_poll_interval(Duration::from_secs(2)),
            )
            .context("failed to create polling filesystem watcher")?;
            Ok(WatchBackend::Poll(poll))
        }
    }
}

fn watch_targets(mut watcher: WatchBackend, root: &Path, config: &Config) -> Result<WatchBackend> {
    let mut targets = vec![
        root.join(&config.app_dir),
        root.join("src"),
        root.join("components"),
        root.join("ayas.toml"),
    ];
    let css = root.join(&config.css);
    targets.push(if css.exists() {
        css
    } else {
        css.parent().unwrap_or(root).to_path_buf()
    });
    targets.sort();
    targets.dedup();
    for path in targets {
        if path.exists() {
            let mode = if path.is_dir() {
                RecursiveMode::Recursive
            } else {
                RecursiveMode::NonRecursive
            };
            watcher
                .watch(&path, mode)
                .with_context(|| format!("failed to watch {}", path.display()))?;
        }
    }
    Ok(watcher)
}

fn discard_startup_events(raw: &Receiver<notify::Result<Event>>, quiet: Duration) {
    let quiet = quiet.max(Duration::from_millis(150));
    let started = Instant::now();
    let mut deadline = started + quiet;
    let limit = started + Duration::from_secs(2);
    loop {
        let remaining = deadline
            .min(limit)
            .saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return;
        }
        match raw.recv_timeout(remaining) {
            Ok(Ok(_)) => deadline = Instant::now() + quiet,
            Ok(Err(err)) => eprintln!("warning: filesystem watch event failed: {err}"),
            Err(mpsc::RecvTimeoutError::Timeout | mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn start_debounce_worker(
    raw: Receiver<notify::Result<Event>>,
    output: Sender<WatchEvent>,
    debounce: Duration,
) -> Result<()> {
    thread::Builder::new()
        .name("ayas-watcher-debounce".to_owned())
        .spawn(move || debounce_events(raw, output, debounce))
        .context("failed to start filesystem debounce worker")?;
    Ok(())
}

fn debounce_events(
    raw: Receiver<notify::Result<Event>>,
    output: Sender<WatchEvent>,
    debounce: Duration,
) {
    // Reset the quiet period for every notification so delayed duplicate native
    // watcher events from one save remain in one rebuild batch.
    while let Ok(Ok(first)) = raw.recv() {
        let mut deadline = Instant::now() + debounce;
        let mut paths = event_paths(first);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match raw.recv_timeout(remaining) {
                Ok(Ok(event)) => {
                    paths.extend(event_paths(event));
                    deadline = Instant::now() + debounce;
                }
                Ok(Err(err)) => eprintln!("warning: filesystem watch event failed: {err}"),
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
        paths.sort();
        paths.dedup();
        if !paths.is_empty() && output.send(WatchEvent { paths }).is_err() {
            return;
        }
    }
}

fn event_paths(event: Event) -> Vec<PathBuf> {
    event
        .paths
        .into_iter()
        .filter(|path| !ignored(path))
        .collect()
}
fn ignored(path: &Path) -> bool {
    path.components().any(|component| {
        matches!(
            component.as_os_str().to_str(),
            Some("target" | ".ayas" | ".git")
        )
    })
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::discard_startup_events;
    use notify::{Event, EventKind};
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn startup_drain_waits_for_minimum_and_settles_after_delayed_events() {
        let (sender, receiver) = mpsc::channel();
        let delayed_sender = sender.clone();
        let producer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(70));
            delayed_sender.send(Ok(Event::new(EventKind::Any))).unwrap();
        });
        let started = Instant::now();
        discard_startup_events(&receiver, Duration::from_millis(10));
        let elapsed = started.elapsed();
        producer.join().unwrap();
        assert!(
            elapsed >= Duration::from_millis(200),
            "elapsed: {elapsed:?}"
        );
    }
}
