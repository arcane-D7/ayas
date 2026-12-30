//! Native notes application state and desktop event routing.

mod menu_ui;

use crate::model::NoteStore;
use ayas::{Node, prelude::*};
use ayas_core::Event;
use ayas_desktop::{DesktopApp, text_edit::TextEdit};
use ayas_scene::{
    Scene, SceneNodeId,
    scroll::{clamp_scroll, content_extent, scroll_into_view},
};
use std::collections::HashMap;

/// The two editable note fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Title,
    Body,
}

/// Native notes UI state.
pub struct NotesApp {
    /// Persistent note model.
    pub store: NoteStore,
    edits: HashMap<u64, (TextEdit, TextEdit)>,
    ids: HashMap<String, SceneNodeId>,
    focused: Option<Field>,
    layout: Option<ayas_scene::Layout>,
    scene: Option<Scene>,
    list_scroll: f32,
    platform: Option<Box<dyn ClipboardAccess>>,
    menu_bar: ayas_desktop::menu::MenuBar,
    menu_state: ayas_desktop::menu::MenuState,
    frame_stats_count: usize,
}
trait ClipboardAccess {
    fn get(&self) -> Result<String, String>;
    fn set(&self, value: &str) -> Result<(), String>;
}
impl ClipboardAccess for ayas_desktop::DesktopPlatform {
    fn get(&self) -> Result<String, String> {
        ayas_platform::Platform::clipboard_get(self).map_err(|error| error.to_string())
    }
    fn set(&self, value: &str) -> Result<(), String> {
        ayas_platform::Platform::clipboard_set(self, value).map_err(|error| error.to_string())
    }
}

impl NotesApp {
    /// Loads notes from the configured file or `notes.json`.
    pub fn from_environment() -> Self {
        let path: std::path::PathBuf = std::env::var_os("AYAS_NOTES_FILE")
            .map(Into::into)
            .unwrap_or_else(|| "notes.json".into());
        Self::new(NoteStore::load(path))
    }
    /// Creates an app around a store.
    pub fn new(store: NoteStore) -> Self {
        Self {
            store,
            edits: HashMap::new(),
            ids: HashMap::new(),
            focused: None,
            layout: None,
            scene: None,
            list_scroll: 0.0,
            platform: None,
            menu_bar: menu_ui::default_menu_bar(),
            menu_state: ayas_desktop::menu::MenuState::default(),
            frame_stats_count: 0,
        }
    }
    /// Adds a blank note and persists it.
    pub fn new_note(&mut self) {
        self.prepare_append_scroll();
        let id = self.store.add("Untitled note");
        self.sync_edits();
        self.persist();
        let _ = id;
    }
    /// Deletes the selected note and persists it.
    pub fn delete_selected(&mut self) {
        if let Some(id) = self.store.selected {
            self.store.delete(id);
            self.edits.remove(&id);
            self.sync_edits();
            self.persist();
        }
    }
    fn sync_edits(&mut self) {
        for note in &self.store.notes {
            self.edits.entry(note.id).or_insert_with(|| {
                let mut title = TextEdit::new(note.title.clone());
                title.single_line = true;
                (title, TextEdit::new(note.body.clone()))
            });
        }
    }
    fn persist(&mut self) {
        if let Err(error) = self.store.save() {
            self.store.last_error = Some(error.to_string());
        } else {
            self.store.last_error = None;
        }
    }
    fn event_for(&self, id: SceneNodeId, event: &Event) -> bool {
        self.ids.get("new-note") == Some(&id)
            || self.ids.get("delete-note") == Some(&id)
            || self
                .ids
                .values()
                .any(|node| *node == id && event.kind() == "pointerdown")
    }
    fn node_id(&self, key: &str) -> Option<SceneNodeId> {
        self.ids.get(key).copied()
    }
    fn route_edit(&mut self, event: &Event) {
        let Some(id) = self.store.selected else {
            return;
        };
        let Some((title, body)) = self.edits.get_mut(&id) else {
            return;
        };
        let edit = match self.focused {
            Some(Field::Title) => title,
            Some(Field::Body) => body,
            None => return,
        };
        if edit.handle_event(event) {
            let value = edit.value().to_owned();
            match self.focused {
                Some(Field::Title) => self.store.set_title(id, &value),
                Some(Field::Body) => self.store.set_body(id, &value),
                None => {}
            }
            self.persist();
        }
    }
    fn apply_clipboard(&mut self, action: &str) -> bool {
        let Some(id) = self.store.selected else {
            return false;
        };
        let paste_value = if action == "paste" {
            match self.platform.as_ref() {
                Some(platform) => match platform.get() {
                    Ok(value) => Some(value),
                    Err(error) => {
                        self.store.last_error = Some(error);
                        return true;
                    }
                },
                None => return true,
            }
        } else {
            None
        };
        let result = {
            let Some((title, body)) = self.edits.get_mut(&id) else {
                return false;
            };
            let edit = match self.focused {
                Some(Field::Title) => title,
                Some(Field::Body) => body,
                None => return false,
            };
            edit_clipboard(edit, action, paste_value.as_deref())
        };
        if !result.handled {
            return false;
        }
        if let Some(value) = result.copy
            && let Some(platform) = &self.platform
            && let Err(error) = platform.set(&value)
        {
            self.store.last_error = Some(error);
        }
        if let Some(value) = result.changed {
            match self.focused {
                Some(Field::Title) => self.store.set_title(id, &value),
                Some(Field::Body) => self.store.set_body(id, &value),
                None => {}
            }
            self.persist();
        }
        true
    }
    fn map_scene(&mut self, scene: &Scene) {
        self.ids.clear();
        menu_ui::collect_ids(&scene.root, &mut self.ids);
        self.scene = Some(scene.clone());
    }
    fn prepare_append_scroll(&mut self) {
        let (Some(scene), Some(layout), Some(container), Some(last)) = (
            &self.scene,
            &self.layout,
            self.node_id("note-list"),
            self.store.notes.last(),
        ) else {
            return;
        };
        let (_, _, max_offset) = content_extent(scene, layout, container);
        let row_height = self
            .node_id(&format!("note-{}", last.id))
            .and_then(|id| layout.get(id))
            .map(|rect| rect.height)
            .unwrap_or(40.0);
        self.list_scroll = max_offset + row_height + 8.0;
    }

    fn set_scroll_by(&mut self, dy: f32) {
        let (Some(scene), Some(layout), Some(container)) =
            (&self.scene, &self.layout, self.node_id("note-list"))
        else {
            return;
        };
        let (_, _, max_offset) = content_extent(scene, layout, container);
        self.list_scroll = clamp_scroll(self.list_scroll + dy, max_offset);
    }
    fn ensure_visible(&mut self, item: SceneNodeId) {
        let (Some(layout), Some(container)) = (&self.layout, self.node_id("note-list")) else {
            return;
        };
        let (Some(view), Some(rect)) = (layout.get(container), layout.get(item)) else {
            return;
        };
        let max_offset = self
            .scene
            .as_ref()
            .map(|scene| content_extent(scene, layout, container).2)
            .unwrap_or(0.0);
        self.list_scroll = scroll_into_view(
            self.list_scroll,
            max_offset,
            view.height,
            rect.y - view.y,
            rect.bottom() - view.y,
        );
    }
}
struct ClipboardResult {
    handled: bool,
    copy: Option<String>,
    changed: Option<String>,
}
fn edit_clipboard(edit: &mut TextEdit, action: &str, paste: Option<&str>) -> ClipboardResult {
    let (copy, changed) = match action {
        "copy" => (edit.copy(), None),
        "cut" => {
            let value = edit.cut();
            let changed = value.as_ref().map(|_| edit.value().to_owned());
            (value, changed)
        }
        "paste" => {
            if let Some(value) = paste {
                edit.paste(value);
                (None, Some(edit.value().to_owned()))
            } else {
                (None, None)
            }
        }
        "select-all" => {
            edit.select_all();
            (None, None)
        }
        _ => {
            return ClipboardResult {
                handled: false,
                copy: None,
                changed: None,
            };
        }
    };
    ClipboardResult {
        handled: true,
        copy,
        changed,
    }
}

impl DesktopApp for NotesApp {
    fn on_frame_stats(&mut self, stats: &ayas_gpu::RenderStats) {
        self.frame_stats_count += 1;
        println!(
            "notes_smoke: stats frame={} full_redraw={} damage_rects={} layers_cached={} layers_rendered={}",
            self.frame_stats_count,
            stats.full_redraw,
            stats.damage_rects,
            stats.layers_cached,
            stats.layers_rendered
        );
    }

    fn render(&mut self) -> Node {
        self.sync_edits();
        let notes = self.store.notes.iter().map(|note| { let selected = self.store.selected == Some(note.id); let style = if selected { "bg-[#cbd5e1] rounded p-2" } else { "bg-[#e2e8f0] rounded p-2" }; rsx! { <button id={format!("note-{}", note.id)} data-note-id={note.id.to_string()} class={style}>{note.title.clone()}</button> } }).collect::<Vec<_>>();
        let list = notes
            .into_iter()
            .fold(
                Node::element("div")
                    .attr_text("id", "note-list")
                    .attr_text(
                        "class",
                        "flex-1 h-[460px] overflow-y-auto gap-2 flex flex-col",
                    )
                    .attr_text("scroll-top", self.list_scroll.to_string()),
                |container, note| container.child(note),
            )
            .build();
        let selected = self.store.selected_note().cloned();
        let title = selected
            .as_ref()
            .map(|n| n.title.clone())
            .unwrap_or_default();
        let body = selected
            .as_ref()
            .map(|n| n.body.clone())
            .unwrap_or_default();
        let status = self
            .store
            .last_error
            .clone()
            .unwrap_or_else(|| format!("{} notes", self.store.len()));
        rsx! { <main class="flex h-full bg-[#f8fafc] text-[#0f172a]">{menu_ui::render_menu_bar(&self.menu_bar, &self.menu_state)}<div class="flex h-full"><aside class="w-[260px] h-full bg-[#e2e8f0] p-3 gap-2 flex flex-col"><h1 class="text-lg font-bold">"Notes"</h1><button id="new-note" class="rounded bg-[#334155] text-[#ffffff] p-2">"New note"</button>{list}</aside><section class="flex-1 p-4 gap-3 flex flex-col"><input id="note-title" value={title} class="border rounded p-2"/><textarea id="note-body" class="flex-1 border rounded p-2">{body}</textarea><button id="delete-note" class="rounded bg-[#cbd5e1] p-2">"Delete note"</button><small>{status}</small></section></div></main> }
    }
    fn on_scene(&mut self, scene: &Scene) {
        self.map_scene(scene);
    }
    fn on_layout(&mut self, _scene: &Scene, layout: &ayas_scene::Layout) {
        self.layout = Some(layout.clone());
        if let Some(id) = self
            .store
            .selected
            .and_then(|id| self.node_id(&format!("note-{id}")))
        {
            self.ensure_visible(id);
        }
    }
    fn decorations(&self) -> Vec<ayas_scene::Decoration> {
        let (Some(field), Some(id), Some(layout), Some(note_id)) = (
            self.focused,
            self.node_id(match self.focused {
                Some(Field::Title) => "note-title",
                Some(Field::Body) => "note-body",
                None => return Vec::new(),
            }),
            self.layout.as_ref(),
            self.store.selected,
        ) else {
            return Vec::new();
        };
        let (Some(rect), Some((title, body))) = (layout.get(id), self.edits.get(&note_id)) else {
            return Vec::new();
        };
        let edit = match field {
            Field::Title => title,
            Field::Body => body,
        };
        ayas_desktop::text_edit::field_decorations(edit, rect, 16.0, 400, (rect.x, rect.y))
    }
    fn on_platform(&mut self, platform: ayas_desktop::DesktopPlatform) {
        self.platform = Some(Box::new(platform));
    }
    fn shortcuts(&self) -> Vec<ayas_desktop::shortcut::ShortcutBinding> {
        let mut bindings = [
            ("new-note", "ctrl+n"),
            ("copy", "ctrl+c"),
            ("cut", "ctrl+x"),
            ("paste", "ctrl+v"),
            ("select-all", "ctrl+a"),
        ]
        .into_iter()
        .filter_map(|(id, shortcut)| {
            ayas_desktop::shortcut::Shortcut::parse(shortcut)
                .ok()
                .map(|shortcut| ayas_desktop::shortcut::ShortcutBinding {
                    id: id.into(),
                    shortcut,
                })
        })
        .collect::<Vec<_>>();
        bindings.extend(self.menu_shortcuts());
        bindings
    }
    fn on_shortcut(&mut self, id: &str) -> bool {
        if self.handle_menu_shortcut(id) {
            return true;
        }
        if id == "new-note" {
            self.new_note();
            return true;
        }
        self.apply_clipboard(id)
    }
    fn on_focus(&mut self, focus: Option<SceneNodeId>) {
        if let Some(id) = focus {
            let is_note = self
                .ids
                .iter()
                .any(|(key, value)| key.starts_with("note-") && *value == id);
            if is_note {
                self.ensure_visible(id);
            }
        }
        self.focused = if focus == self.node_id("note-title") {
            Some(Field::Title)
        } else if focus == self.node_id("note-body") {
            Some(Field::Body)
        } else {
            None
        };
    }
    fn on_node_event(&mut self, node: SceneNodeId, event: &Event) {
        if menu_ui::route_menu_event(self, node, event) {
            return;
        }
        if let ayas_core::EventPayload::Scroll { dy, .. } = event.payload() {
            if self.node_id("note-list") == Some(node) {
                self.set_scroll_by(*dy as f32);
            }
            return;
        }
        if event.kind() == "click" && self.node_id("new-note") == Some(node) {
            self.new_note();
            return;
        }
        if event.kind() == "click" && self.node_id("delete-note") == Some(node) {
            self.delete_selected();
            return;
        }
        if event.kind() == "pointerdown" {
            for (key, id) in &self.ids {
                if *id == node
                    && let Some(raw) = key.strip_prefix("note-")
                    && let Ok(note_id) = raw.parse()
                {
                    self.store.select(note_id);
                    self.sync_edits();
                    if let Some(selected) = self.node_id(&format!("note-{note_id}")) {
                        self.ensure_visible(selected);
                    }
                    return;
                }
            }
        }
        if self.event_for(node, event) {
            self.route_edit(event);
        }
    }
    fn on_node_value(&mut self, node: SceneNodeId, value: &str) -> bool {
        let field = if self.node_id("note-title") == Some(node) {
            Field::Title
        } else if self.node_id("note-body") == Some(node) {
            Field::Body
        } else {
            return false;
        };
        let Some(id) = self.store.selected else {
            return false;
        };
        let Some((title, body)) = self.edits.get_mut(&id) else {
            return false;
        };
        match field {
            Field::Title => {
                title.set_value(value);
                self.store.set_title(id, value);
            }
            Field::Body => {
                body.set_value(value);
                self.store.set_body(id, value);
            }
        }
        self.persist();
        true
    }
    fn on_event(&mut self, event: &Event) {
        if event.kind() == "pointerdown" && self.menu_state.is_open() {
            self.menu_state.close();
        }
        self.route_edit(event);
    }
}

#[cfg(test)]
mod tests {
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

    #[path = "scroll_tests.rs"]
    mod scroll_tests;

    #[allow(
        clippy::expect_used,
        reason = "the test asserts its setup was synchronized"
    )]
    #[test]
    fn clipboard_shortcuts_edit_focused_field_with_mock_platform() {
        let file =
            std::env::temp_dir().join(format!("ayas-notes-clipboard-{}.json", std::process::id()));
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
        let path =
            std::env::temp_dir().join(format!("ayas-notes-setvalue-{}.json", std::process::id()));
        let mut store = NoteStore::new(&path);
        let id = store.add("Old title");
        store.set_body(id, "Old body");
        let mut app = NotesApp::new(store);
        let node = app.render();
        let scene = ayas_scene::build_scene(
            &node,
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
}
