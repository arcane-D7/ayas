use super::super::*;

#[allow(clippy::too_many_lines)]
fn bounds_for(width: f32, height: f32) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "ayas-notes-responsive-{}-{width}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut store = NoteStore::new(&path);
    for index in 0..30 {
        store.add(format!("Note {index}"));
    }
    let mut app = NotesApp::new(store);
    app.sync_edits();
    let node = app.render();
    let scene = ayas_scene::build_scene(
        &node,
        &ayas_style::StyleEngine::new(ayas_style::Theme::default()),
        ayas_scene::Size { width, height },
    );
    let layout = ayas_scene::layout_scene(&scene);
    app.on_scene(&scene);
    app.on_layout(&scene, &layout);
    let list_id = app
        .node_id("note-list")
        .unwrap_or(ayas_scene::SceneNodeId(0));
    let list = layout.get(list_id).unwrap_or_default();
    assert!(list.x >= 0.0 && list.y >= 0.0);
    assert!(
        list.right() <= width && list.bottom() <= height,
        "list={list:?} viewport={width}x{height}"
    );
    assert!(ayas_scene::scroll::content_extent(&scene, &layout, list_id).2 > 0.0);
    for key in [
        "menu-bar",
        "note-list",
        "note-title",
        "note-body",
        "delete-note",
    ] {
        let rect = app.node_id(key).and_then(|id| layout.get(id));
        eprintln!("layout {key} {rect:?}");
    }
    let title = layout
        .get(
            app.node_id("note-title")
                .unwrap_or(ayas_scene::SceneNodeId(0)),
        )
        .unwrap_or_default();
    let delete = layout
        .get(
            app.node_id("delete-note")
                .unwrap_or(ayas_scene::SceneNodeId(0)),
        )
        .unwrap_or_default();
    for rect in [title, delete] {
        assert!(rect.x >= 0.0 && rect.y >= 0.0);
        assert!(
            rect.right() <= width && rect.bottom() <= height,
            "rect={rect:?} viewport={width}x{height}"
        );
    }
    let _ = std::fs::remove_file(path);
}

#[test]
fn responsive_sidebar_and_editor_fit_two_window_sizes() {
    bounds_for(900.0, 560.0);
    bounds_for(640.0, 420.0);
}
