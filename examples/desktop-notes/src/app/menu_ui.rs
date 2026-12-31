pub(super) fn collect_ids(
    node: &ayas_scene::SceneNode,
    ids: &mut std::collections::HashMap<String, ayas_scene::SceneNodeId>,
) {
    if let Some(key) = node.attrs.get("id") {
        ids.insert(key.clone(), node.id);
    }
    for (attribute, prefix) in [
        ("data-note-id", "note-"),
        ("data-menu", "menu-index-"),
        ("data-menu-item", "menu-item-index-"),
    ] {
        if let Some(value) = node.attrs.get(attribute) {
            ids.insert(format!("{prefix}{value}"), node.id);
        }
    }
    for child in &node.children {
        collect_ids(child, ids);
    }
}

use super::NotesApp;
use ayas::Node;
use ayas_desktop::menu::{Menu, MenuBar, MenuItem, MenuOutcome, MenuState};
use ayas_desktop::shortcut::{Shortcut, ShortcutBinding};

pub(super) fn default_menu_bar() -> MenuBar {
    MenuBar {
        menus: vec![
            Menu {
                label: "File".into(),
                items: vec![
                    action("new-note", "New note", "Ctrl+N"),
                    action("delete-note", "Delete note", ""),
                ],
            },
            Menu {
                label: "Edit".into(),
                items: vec![
                    action("copy", "Copy", "Ctrl+C"),
                    action("cut", "Cut", "Ctrl+X"),
                    action("paste", "Paste", "Ctrl+V"),
                    MenuItem::Separator,
                    action("select-all", "Select all", "Ctrl+A"),
                ],
            },
        ],
    }
}

fn action(id: &str, label: &str, shortcut: &str) -> MenuItem {
    MenuItem::Action {
        id: id.into(),
        label: label.into(),
        shortcut: (!shortcut.is_empty()).then(|| shortcut.into()),
    }
}

pub(super) fn route_menu_event(
    app: &mut NotesApp,
    node: ayas_scene::SceneNodeId,
    event: &ayas_core::Event,
) -> bool {
    if event.kind() == "pointerdown" && app.menu_state.is_open() {
        let is_menu_node = app.ids.iter().any(|(key, id)| {
            *id == node && (key.starts_with("menu-") || key.starts_with("menu-item-"))
        });
        if !is_menu_node {
            app.menu_state.close();
        }
    }
    if event.kind() != "click" {
        return false;
    }
    if let Some(index) = event_index(app, node, "menu-index-") {
        app.click_menu(index);
        return true;
    }
    if let Some(index) = event_index(app, node, "menu-item-index-") {
        app.click_menu_item(index);
        return true;
    }
    false
}

fn event_index(app: &NotesApp, node: ayas_scene::SceneNodeId, prefix: &str) -> Option<usize> {
    app.ids.iter().find_map(|(key, id)| {
        (*id == node)
            .then(|| key.strip_prefix(prefix)?.parse().ok())
            .flatten()
    })
}

pub(super) fn render_menu_bar(bar: &MenuBar, state: &MenuState) -> Node {
    let mut row = Node::element("nav")
        .attr_text("id", "menu-bar")
        .attr_text("class", "flex gap-1 p-1 bg-[#e2e8f0]");
    for (index, menu) in bar.menus.iter().enumerate() {
        let mut wrapper = Node::element("div").attr_text("class", "relative");
        let button = Node::element("button")
            .attr_text("id", format!("menu-{}", menu.label.to_lowercase()))
            .attr_text("data-menu", index.to_string())
            .attr_text("class", "rounded px-2 py-1")
            .child(menu.label.clone())
            .build();
        wrapper = wrapper.child(button);
        if state.open == Some(index) {
            let mut panel = Node::element("div").attr_text("class", "absolute top-full left-0 w-[180px] flex flex-col bg-[#ffffff] border rounded p-1 gap-1");
            for (item_index, item) in menu.items.iter().enumerate() {
                match item {
                    MenuItem::Action {
                        id,
                        label,
                        shortcut,
                    } => {
                        let hint = shortcut
                            .as_ref()
                            .map(|value| format!("  {value}"))
                            .unwrap_or_default();
                        panel = panel.child(
                            Node::element("button")
                                .attr_text("id", format!("menu-item-{id}"))
                                .attr_text("data-menu-item", item_index.to_string())
                                .attr_text("class", "flex justify-between rounded px-2 py-1")
                                .child(format!("{label}{hint}"))
                                .build(),
                        );
                    }
                    MenuItem::Separator => {
                        panel = panel.child(
                            Node::element("div")
                                .attr_text("class", "h-[1px] bg-[#cbd5e1]")
                                .build(),
                        );
                    }
                }
            }
            wrapper = wrapper.child(panel.build());
        }
        row = row.child(wrapper.build());
    }
    row.build()
}

impl NotesApp {
    pub(super) fn menu_shortcuts(&self) -> Vec<ShortcutBinding> {
        let mut bindings = self.menu_bar.shortcut_ids();
        for (key, id) in [
            ("arrowup", "menu-key:up"),
            ("arrowdown", "menu-key:down"),
            ("arrowleft", "menu-key:left"),
            ("arrowright", "menu-key:right"),
            ("enter", "menu-key:enter"),
            ("escape", "menu-key:escape"),
        ] {
            if let Ok(shortcut) = Shortcut::parse(key) {
                bindings.push(ShortcutBinding {
                    id: id.into(),
                    shortcut,
                });
            }
        }
        bindings
    }

    pub(super) fn handle_menu_shortcut(&mut self, id: &str) -> bool {
        if let Some(raw) = id.strip_prefix("menu:") {
            if let Ok(index) = raw.parse::<usize>() {
                self.menu_state.toggle(index);
                return true;
            }
            return false;
        }
        let Some(key) = id.strip_prefix("menu-key:") else {
            return false;
        };
        if !self.menu_state.is_open() {
            return false;
        }
        let key = match key {
            "up" => "arrowup",
            "down" => "arrowdown",
            "left" => "arrowleft",
            "right" => "arrowright",
            "enter" => "enter",
            "escape" => "escape",
            _ => return false,
        };
        let outcome = self.menu_state.handle_key(key, false, &self.menu_bar);
        self.execute_menu_outcome(outcome);
        true
    }

    pub(super) fn click_menu(&mut self, index: usize) {
        let _ = self.menu_state.click_menu(index, &self.menu_bar);
    }

    pub(super) fn click_menu_item(&mut self, index: usize) {
        if let Some(action) = self.menu_state.click_item(index, &self.menu_bar) {
            self.run_action(&action);
        }
    }

    fn execute_menu_outcome(&mut self, outcome: MenuOutcome) {
        if let MenuOutcome::Action(action) = outcome {
            self.run_action(&action);
        }
    }

    fn run_action(&mut self, id: &str) {
        match id {
            "new-note" => self.new_note(),
            "delete-note" => self.delete_selected(),
            "copy" | "cut" | "paste" | "select-all" => {
                self.apply_clipboard(id);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::NoteStore;
    use ayas_desktop::DesktopApp;
    use std::{cell::RefCell, rc::Rc};

    struct Clipboard(Rc<RefCell<String>>);
    impl super::super::ClipboardAccess for Clipboard {
        fn get(&self) -> Result<String, String> {
            Ok(self.0.borrow().clone())
        }
        fn set(&self, value: &str) -> Result<(), String> {
            *self.0.borrow_mut() = value.to_owned();
            Ok(())
        }
    }

    fn refresh_scene(app: &mut NotesApp) {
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
    }

    fn test_app() -> (NotesApp, u64, Rc<RefCell<String>>, std::path::PathBuf) {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "ayas-menu-test-{}-{}.json",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut store = NoteStore::new(&path);
        let id = store.add("Example");
        store.set_body(id, "focused field text");
        let mut app = NotesApp::new(store);
        app.sync_edits();
        app.focused = Some(super::super::Field::Body);
        let clipboard = Rc::new(RefCell::new(String::new()));
        app.platform = Some(Box::new(Clipboard(Rc::clone(&clipboard))));
        refresh_scene(&mut app);
        (app, id, clipboard, path)
    }

    fn press_alt_f(app: &mut NotesApp) {
        let event = ayas_core::Event::with_payload(
            "keydown",
            ayas_core::EventPayload::Key {
                key: "f".into(),
                code: "KeyF".into(),
                repeat: false,
                modifiers: ayas_core::Modifiers {
                    alt: true,
                    ..Default::default()
                },
            },
        );
        let map = ayas_desktop::shortcut::ShortcutMap::new(app.shortcuts());
        assert_eq!(map.match_event(&event), Some("menu:0"));
        assert!(app.on_shortcut("menu:0"));
    }

    #[test]
    fn alt_f_opens_file_menu_and_enter_creates_a_note() {
        let (mut app, _, _, path) = test_app();
        press_alt_f(&mut app);
        assert_eq!(app.menu_state.open, Some(0));
        assert!(app.handle_menu_shortcut("menu-key:down"));
        assert!(app.handle_menu_shortcut("menu-key:enter"));
        assert_eq!(app.store.len(), 2);
        assert!(!app.menu_state.is_open());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn edit_menu_copy_and_outside_pointer_close_work() {
        let (mut app, id, clipboard, path) = test_app();
        app.apply_clipboard("select-all");
        app.click_menu(1);
        app.click_menu_item(0);
        assert_eq!(&*clipboard.borrow(), "focused field text");
        assert_eq!(
            app.edits
                .get(&id)
                .and_then(|(_, body)| body.selection_range().map(|_| body.value())),
            Some("focused field text")
        );
        refresh_scene(&mut app);
        app.click_menu(0);
        let outside = app
            .node_id("note-list")
            .unwrap_or(ayas_scene::SceneNodeId(0));
        let event = ayas_core::Event::with_payload(
            "pointerdown",
            ayas_core::EventPayload::Pointer {
                x: 700.0,
                y: 500.0,
                button: 0,
            },
        );
        app.on_node_event(outside, &event);
        assert!(!app.menu_state.is_open());
        let _ = std::fs::remove_file(path);
    }
}
