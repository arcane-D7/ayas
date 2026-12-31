//! Native notes application state and desktop event routing.

mod menu_ui;

use crate::model::NoteStore;
use ayas::{Node, prelude::*};
use ayas_core::Event;
use ayas_desktop::{DesktopApp, DesktopPlatformApp, text_edit::TextEdit};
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
    Search,
}

/// Native notes UI state.
pub struct NotesApp {
    /// Persistent note model.
    pub store: NoteStore,
    edits: HashMap<u64, (TextEdit, TextEdit)>,
    ids: HashMap<String, SceneNodeId>,
    focused: Option<Field>,
    query: Signal<String>,
    search_edit: TextEdit,
    focus_title_after_scene: bool,
    pending_focus: Option<SceneNodeId>,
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
            query: signal(String::new()),
            search_edit: TextEdit::new(String::new()),
            focus_title_after_scene: false,
            pending_focus: None,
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
        self.focused = Some(Field::Title);
        self.focus_title_after_scene = true;
        if let Some((title, _)) = self.edits.get_mut(&id) {
            title.select_all();
        }
        self.persist();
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
            || self.node_id("search") == Some(id)
            || self.node_id("note-title") == Some(id)
            || self.node_id("note-body") == Some(id)
            || self
                .ids
                .values()
                .any(|node| *node == id && event.kind() == "pointerdown")
    }
    fn node_id(&self, key: &str) -> Option<SceneNodeId> {
        self.ids.get(key).copied()
    }
    fn route_edit(&mut self, event: &Event) {
        if self.focused == Some(Field::Search) {
            if self.search_edit.handle_event(event) {
                self.query.set(self.search_edit.value().to_owned());
            }
            return;
        }
        let Some(id) = self.store.selected else {
            return;
        };
        let Some((title, body)) = self.edits.get_mut(&id) else {
            return;
        };
        let edit = match self.focused {
            Some(Field::Title) => title,
            Some(Field::Body) => body,
            Some(Field::Search) | None => return,
        };
        if edit.handle_event(event) {
            let value = edit.value().to_owned();
            match self.focused {
                Some(Field::Title) => self.store.set_title(id, &value),
                Some(Field::Body) => self.store.set_body(id, &value),
                Some(Field::Search) | None => {}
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
                Some(Field::Search) | None => return false,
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
                Some(Field::Search) | None => {}
            }
            self.persist();
        }
        true
    }
    fn map_scene(&mut self, scene: &Scene) {
        self.ids.clear();
        menu_ui::collect_ids(&scene.root, &mut self.ids);
        self.scene = Some(scene.clone());
        if self.focus_title_after_scene {
            self.pending_focus = self.node_id("note-title");
            self.focus_title_after_scene = false;
        }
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
        let query = self.query.get();
        let notes = self.store.filtered(&query).into_iter().map(|note| { let selected = self.store.selected == Some(note.id); let style = if selected { "bg-[#cbd5e1] rounded p-2" } else { "bg-[#e2e8f0] rounded p-2" }; rsx! { <button id={format!("note-{}", note.id)} data-note-id={note.id.to_string()} class={style}>{note.title.clone()}</button> } }).collect::<Vec<_>>();
        let list = notes
            .into_iter()
            .fold(
                Node::element("div")
                    .attr_text("id", "note-list")
                    .attr_text(
                        "class",
                        "flex-1 min-h-0 overflow-y-auto gap-2 flex flex-col",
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
            .unwrap_or_else(|| note_count_label(self.store.len()));
        rsx! { <main class="flex flex-col h-full bg-[#f8fafc] text-[#0f172a]">{menu_ui::render_menu_bar(&self.menu_bar, &self.menu_state)}<div class="flex flex-row flex-1 min-h-0"><aside class="w-[260px] min-h-0 bg-[#e2e8f0] p-3 gap-2 flex flex-col"><h1 class="text-lg font-bold">"Notes"</h1><button id="new-note" class="rounded bg-[#334155] text-[#ffffff] p-2">"New note"</button><input id="search" value={query} class="border rounded p-2"/>{list}</aside><section class="flex-1 min-h-0 p-4 gap-3 flex flex-col"><input id="note-title" value={title} class="border rounded p-2"/><textarea id="note-body" class="flex-1 min-h-0 border rounded p-2">{body}</textarea><button id="delete-note" class="rounded bg-[#cbd5e1] p-2">"Delete note"</button><small>{status}</small></section></div></main> }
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
                Some(Field::Search) | None => return Vec::new(),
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
            Field::Search => return Vec::new(),
        };
        let style = self
            .scene
            .as_ref()
            .and_then(|scene| scene_style(&scene.root, id));
        let insets = style.map_or(ayas_style::Edges::default(), |style| ayas_style::Edges {
            left: style.border_width.left + style.padding.left,
            right: style.border_width.right + style.padding.right,
            top: style.border_width.top + style.padding.top,
            bottom: style.border_width.bottom + style.padding.bottom,
        });
        let content = ayas_scene::Rect {
            x: rect.x + insets.left,
            y: rect.y + insets.top,
            width: (rect.width - insets.left - insets.right).max(0.0),
            height: (rect.height - insets.top - insets.bottom).max(0.0),
        };
        ayas_desktop::text_edit::field_decorations(edit, content, 16.0, 400, (content.x, content.y))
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
    fn take_focus_request(&mut self) -> Option<SceneNodeId> {
        self.pending_focus.take()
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
        self.focused = if focus == self.node_id("search") {
            Some(Field::Search)
        } else if focus == self.node_id("note-title") {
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
        if self.node_id("search") == Some(node) {
            self.route_edit(event);
            return;
        }
        if self.event_for(node, event) {
            self.route_edit(event);
        }
    }
    fn on_node_value(&mut self, node: SceneNodeId, value: &str) -> bool {
        if self.node_id("search") == Some(node) {
            self.search_edit.set_value(value);
            self.query.set(value.to_owned());
            return true;
        }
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
            Field::Search => return false,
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

impl DesktopPlatformApp for NotesApp {
    fn on_platform(&mut self, platform: ayas_desktop::DesktopPlatform) {
        self.platform = Some(Box::new(platform));
    }
}

fn note_count_label(count: usize) -> String {
    if count == 1 {
        "1 note".into()
    } else {
        format!("{count} notes")
    }
}

fn scene_style(node: &ayas_scene::SceneNode, id: SceneNodeId) -> Option<&ayas_style::Style> {
    if node.id == id {
        return Some(&node.style);
    }
    node.children
        .iter()
        .find_map(|child| scene_style(child, id))
}

#[cfg(test)]
#[path = "app/tests/mod.rs"]
mod tests;
