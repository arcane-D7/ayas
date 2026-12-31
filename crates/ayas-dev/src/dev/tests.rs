use super::{changed_files, is_css_change, wait_for_app};
use crate::config::Config;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[cfg(unix)]
fn sleeper() -> Command {
    let mut command = Command::new("sleep");
    command.arg("2");
    command
}

#[cfg(windows)]
fn sleeper() -> Command {
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-Command", "Start-Sleep -Seconds 2"]);
    command
}

#[cfg(unix)]
fn quick_exit() -> Command {
    Command::new("true")
}

#[cfg(windows)]
fn quick_exit() -> Command {
    let mut command = Command::new("cmd");
    command.args(["/C", "exit 0"]);
    command
}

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
fn readiness_wait_times_out_for_closed_port() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let child = sleeper().spawn().unwrap();
    let slot = Mutex::new(Some(child));
    assert!(!wait_for_app(
        &addr.to_string(),
        &slot,
        Duration::from_millis(120)
    ));
}

#[test]
fn readiness_wait_observes_listener_that_starts_later() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let server = thread::spawn(move || {
        thread::sleep(Duration::from_millis(150));
        TcpListener::bind(addr).unwrap()
    });
    let child = sleeper().spawn().unwrap();
    let slot = Mutex::new(Some(child));
    assert!(wait_for_app(
        &addr.to_string(),
        &slot,
        Duration::from_secs(1)
    ));
    drop(server.join().unwrap());
}

#[test]
fn readiness_wait_stops_when_child_exits() {
    let child = quick_exit().spawn().unwrap();
    let slot = Arc::new(Mutex::new(Some(child)));
    thread::sleep(Duration::from_millis(20));
    assert!(!wait_for_app("127.0.0.1:1", &slot, Duration::from_secs(1)));
}

#[test]
fn changed_files_filters_directories_and_unchanged_files() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir().join(format!(
        "ayas-changed-files-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("app/page.rs"), "same").unwrap();
    std::fs::write(root.join("theme.css"), "old").unwrap();

    let mut observed = super::snapshot_file_state(&root, &config());
    assert!(changed_files(&[root.join("app"), root.join("app/page.rs")], &mut observed).is_empty());
    std::fs::write(root.join("theme.css"), "new").unwrap();
    let changed = changed_files(
        &[
            root.join("app"),
            root.join("src"),
            root.join("app/page.rs"),
            root.join("theme.css"),
        ],
        &mut observed,
    );
    assert_eq!(changed, vec![root.join("theme.css")]);
    assert!(changed_files(&[root.join("app"), root.join("src")], &mut observed).is_empty());

    std::fs::remove_dir_all(root).unwrap();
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
