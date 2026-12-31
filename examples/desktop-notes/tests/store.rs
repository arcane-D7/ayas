//! Headless model tests for the notes exemplar.
#![allow(clippy::unwrap_used)]
use desktop_notes::model::NoteStore;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
fn path(label: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "ayas-notes-{label}-{}-{}-{}.json",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
#[test]
fn crud_filter_selection_and_reload() {
    let file = path("crud");
    let mut store = NoteStore::new(&file);
    let a = store.add("Alpha");
    let b = store.add("Beta");
    store.set_body(a, "Find me");
    assert_eq!(store.filtered("FIND").len(), 1);
    store.select(a);
    assert_eq!(store.delete(a).map(|n| n.title), Some("Alpha".into()));
    assert_eq!(store.selected, Some(b));
    store.save().unwrap();
    let loaded = NoteStore::load(&file);
    assert_eq!(loaded.notes.len(), 1);
    let next = {
        let mut s = loaded;
        s.add("Next")
    };
    assert_eq!(next, b + 1);
    let _ = fs::remove_file(file);
}
#[test]
fn missing_and_corrupt_files_are_graceful() {
    let file = path("bad");
    let empty = NoteStore::load(&file);
    assert!(empty.is_empty());
    fs::write(&file, "not-json").unwrap();
    let bad = NoteStore::load(&file);
    assert!(bad.is_empty());
    assert!(bad.last_error.is_some());
    assert_eq!(fs::read_to_string(&file).unwrap(), "not-json");
    let _ = fs::remove_file(file);
}
#[test]
fn save_leaves_no_temporary_file() {
    let file = path("atomic");
    let mut store = NoteStore::new(&file);
    store.add("One");
    store.save().unwrap();
    let prefix = format!(
        ".{}.",
        file.file_name().unwrap_or_default().to_string_lossy()
    );
    let leftovers = fs::read_dir(file.parent().unwrap_or_else(|| std::path::Path::new(".")))
        .unwrap()
        .filter_map(Result::ok)
        .any(|e| e.file_name().to_string_lossy().starts_with(&prefix));
    assert!(!leftovers);
    let _ = fs::remove_file(file);
}
