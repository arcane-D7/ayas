use super::super::*;

fn key(value: &str) -> Event {
    Event::with_payload(
        "keydown",
        ayas_core::EventPayload::Key {
            key: value.to_owned(),
            code: format!("Key{}", value.to_uppercase()),
            repeat: false,
            modifiers: Default::default(),
        },
    )
}

fn note_buttons(node: &ayas_scene::SceneNode) -> usize {
    usize::from(node.attrs.contains_key("data-note-id"))
        + node.children.iter().map(note_buttons).sum::<usize>()
}

fn rendered_button_count(app: &mut NotesApp) -> usize {
    let scene = ayas_scene::build_scene(
        &app.render(),
        &ayas_style::StyleEngine::new(ayas_style::Theme::default()),
        ayas_scene::Size {
            width: 900.0,
            height: 560.0,
        },
    );
    note_buttons(&scene.root)
}

#[test]
fn typed_search_filters_buttons_but_preserves_selected_editor() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "ayas-notes-search-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut store = NoteStore::new(&path);
    let first = store.add("Alpha record");
    store.set_body(first, "Keep this editor visible");
    store.add("Beta record");
    store.select(first);
    let mut app = NotesApp::new(store);
    app.sync_edits();
    let scene = ayas_scene::build_scene(
        &app.render(),
        &ayas_style::StyleEngine::new(ayas_style::Theme::default()),
        ayas_scene::Size {
            width: 900.0,
            height: 560.0,
        },
    );
    app.on_scene(&scene);
    let search = app.node_id("search").unwrap_or(ayas_scene::SceneNodeId(0));
    app.on_focus(Some(search));
    for value in "beta".chars() {
        app.on_node_event(search, &key(&value.to_string()));
    }
    assert_eq!(rendered_button_count(&mut app), 1);
    assert_eq!(app.query.get(), "beta");
    for value in "no-match".chars() {
        app.on_node_event(search, &key(&value.to_string()));
    }
    assert_eq!(rendered_button_count(&mut app), 0);
    assert_eq!(app.store.selected, Some(first));
    assert_eq!(
        app.store.selected_note().map(|note| note.body.as_str()),
        Some("Keep this editor visible")
    );
    let _ = std::fs::remove_file(path);
}
