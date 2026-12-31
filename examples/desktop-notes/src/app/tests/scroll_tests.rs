use super::super::*;

fn make_layout(app: &mut NotesApp) -> ayas_scene::Layout {
    let node = app.render();
    let scene = ayas_scene::build_scene(
        &node,
        &ayas_style::StyleEngine::new(ayas_style::Theme::default()),
        ayas_scene::Size {
            width: 900.0,
            height: 560.0,
        },
    );
    let layout = ayas_scene::layout_scene(&scene);
    app.on_scene(&scene);
    app.on_layout(&scene, &layout);
    layout
}

fn selected_bounds(
    app: &NotesApp,
    layout: &ayas_scene::Layout,
) -> Option<(ayas_scene::Rect, ayas_scene::Rect)> {
    let selected = app.store.selected?;
    let container = layout.get(app.node_id("note-list")?)?;
    let item = layout.get(app.node_id(&format!("note-{selected}"))?)?;
    Some((container, item))
}

#[test]
fn scrolling_and_selected_notes_are_kept_visible_in_long_lists() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "ayas-notes-scroll-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut store = NoteStore::new(&path);
    for index in 0..30 {
        store.add(format!("Note {index}"));
    }
    let mut app = NotesApp::new(store);
    app.sync_edits();
    let _layout = make_layout(&mut app);
    assert!(app.list_scroll > 0.0, "last note should scroll into view");
    let before = app.list_scroll;
    if let Some(list) = app.node_id("note-list") {
        app.on_node_event(
            list,
            &Event::with_payload(
                "scroll",
                ayas_core::EventPayload::Scroll {
                    x: 1.0,
                    y: 1.0,
                    dx: 0.0,
                    dy: -20.0,
                },
            ),
        );
    }
    assert!(app.list_scroll < before);
    app.new_note();
    let layout = make_layout(&mut app);
    let bounds = selected_bounds(&app, &layout);
    assert!(bounds.is_some(), "selected note bounds missing");
    if let Some((container, item)) = bounds {
        assert!(
            item.y - app.list_scroll >= container.y
                && item.bottom() - app.list_scroll <= container.bottom()
        );
    }
    let _ = std::fs::remove_file(path);
}
