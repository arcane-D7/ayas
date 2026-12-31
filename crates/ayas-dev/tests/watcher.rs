//! Filesystem watcher integration tests.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ayas_dev::config::Config;
use ayas_dev::watcher::Watcher;

struct Project(PathBuf);
impl Project {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let root = std::env::temp_dir().join(format!(
            "ayas-watcher-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("app")).expect("create app directory");
        fs::write(root.join("ayas.toml"), "name = \"watcher\"\n").expect("write config");
        fs::write(root.join("app/page.rs"), "initial").expect("write page");
        Self(root)
    }
    fn config(&self, debounce_ms: u64) -> Config {
        Config {
            name: "watcher".into(),
            app_dir: "app".into(),
            css: "theme.css".into(),
            dev_host: "127.0.0.1".into(),
            dev_port: 3000,
            debounce_ms,
            budget: ayas_dev::config::BudgetConfig::default(),
        }
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn file_write_yields_event_within_three_seconds() {
    let project = Project::new();
    let (_watcher, events) = Watcher::start(&project.0, &project.config(80)).expect("watch");
    fs::write(project.0.join("app/page.rs"), "changed").expect("update page");
    let event = events
        .recv_timeout(Duration::from_secs(3))
        .expect("change event");
    assert!(event.paths.iter().any(|path| path.ends_with("page.rs")));
}

#[test]
fn burst_is_coalesced_into_one_event() {
    let project = Project::new();
    let (_watcher, events) = Watcher::start(&project.0, &project.config(120)).expect("watch");
    for index in 0..3 {
        fs::write(project.0.join(format!("app/{index}.rs")), "changed").expect("write");
    }
    let event = events
        .recv_timeout(Duration::from_secs(3))
        .expect("change event");
    assert!(!event.paths.is_empty());
    assert!(matches!(
        events.recv_timeout(Duration::from_millis(250)),
        Err(RecvTimeoutError::Timeout)
    ));
}

#[test]
fn generated_and_target_paths_are_ignored() {
    let project = Project::new();
    fs::create_dir_all(project.0.join("target")).expect("target dir");
    fs::create_dir_all(project.0.join(".ayas")).expect("generated dir");
    let (_watcher, events) = Watcher::start(&project.0, &project.config(80)).expect("watch");
    std::thread::sleep(Duration::from_millis(150));
    while events.try_recv().is_ok() {}
    fs::write(project.0.join(".ayas/ignored.rs"), "ignored").expect("write ignored");
    fs::write(project.0.join("target/ignored.rs"), "ignored").expect("write ignored");
    assert!(matches!(
        events.recv_timeout(Duration::from_millis(350)),
        Err(RecvTimeoutError::Timeout)
    ));
}
