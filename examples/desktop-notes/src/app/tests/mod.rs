use super::*;
use std::cell::RefCell;

#[derive(Default)]
struct MockClipboard(RefCell<String>);
impl ClipboardAccess for MockClipboard {
    fn get(&self) -> Result<String, String> {
        Ok(self.0.borrow().clone())
    }
    fn set(&self, value: &str) -> Result<(), String> {
        *self.0.borrow_mut() = value.to_owned();
        Ok(())
    }
}

#[path = "responsive_tests.rs"]
mod responsive_tests;
#[path = "scroll_tests.rs"]
mod scroll_tests;
#[path = "search_tests.rs"]
mod search_tests;

#[test]
fn note_count_label_pluralizes() {
    assert_eq!(note_count_label(1), "1 note");
    assert_eq!(note_count_label(0), "0 notes");
    assert_eq!(note_count_label(2), "2 notes");
}

#[test]
fn new_note_requests_host_focus_after_scene_rebuild() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "ayas-notes-focus-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut app = NotesApp::new(NoteStore::new(&path));
    app.new_note();
    let scene = ayas_scene::build_scene(
        &app.render(),
        &ayas_style::StyleEngine::new(ayas_style::Theme::default()),
        ayas_scene::Size {
            width: 900.0,
            height: 560.0,
        },
    );
    app.on_scene(&scene);
    let title_id = app.node_id("note-title");
    assert_eq!(app.take_focus_request(), title_id);
    assert_eq!(app.take_focus_request(), None);
    let _ = std::fs::remove_file(path);
}

#[allow(
    clippy::expect_used,
    reason = "the test asserts its setup was synchronized"
)]
#[test]
fn clipboard_shortcuts_edit_focused_field_with_mock_platform() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let file = std::env::temp_dir().join(format!(
        "ayas-notes-clipboard-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut store = NoteStore::new(&file);
    let id = store.add("é🙂");
    let mut app = NotesApp::new(store);
    app.sync_edits();
    app.focused = Some(Field::Title);
    app.platform = Some(Box::new(MockClipboard::default()));
    let (title, _) = app.edits.get_mut(&id).expect("synced edit");
    title.move_home(false);
    title.move_right(true);
    assert!(app.apply_clipboard("copy"));
    assert!(app.apply_clipboard("cut"));
    assert_eq!(
        app.store.selected_note().map(|note| note.title.as_str()),
        Some("🙂")
    );
    assert!(app.apply_clipboard("paste"));
    assert_eq!(
        app.store.selected_note().map(|note| note.title.as_str()),
        Some("é🙂")
    );
    app.focused = None;
    assert!(!app.apply_clipboard("copy"));
    let _ = std::fs::remove_file(file);
}

#[test]
fn accessibility_set_value_updates_note_and_edit_buffer() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "ayas-notes-setvalue-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut store = NoteStore::new(&path);
    let id = store.add("Old title");
    store.set_body(id, "Old body");
    let mut app = NotesApp::new(store);
    let scene = ayas_scene::build_scene(
        &app.render(),
        &ayas_style::StyleEngine::new(ayas_style::Theme::default()),
        ayas_scene::Size {
            width: 800.0,
            height: 600.0,
        },
    );
    app.on_scene(&scene);
    let title_id = app
        .node_id("note-title")
        .unwrap_or(ayas_scene::SceneNodeId(0));
    let body_id = app
        .node_id("note-body")
        .unwrap_or(ayas_scene::SceneNodeId(0));
    assert!(app.on_node_value(title_id, "New title"));
    assert!(app.on_node_value(body_id, "New body"));
    assert_eq!(
        app.store
            .selected_note()
            .map(|note| (&*note.title, &*note.body)),
        Some(("New title", "New body"))
    );
    let _ = std::fs::remove_file(path);
}
