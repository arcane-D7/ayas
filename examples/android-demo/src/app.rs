//! Native UI and event routing for the Android demo.

use crate::model::DemoState;
use ayas::{Node, prelude::*};
use ayas_core::{Event, EventPayload};
use ayas_native::{
    NativeApp, TextImeState,
    text_edit::{TextEdit, field_decorations},
};
use ayas_scene::{Rect, Scene, SceneNode, SceneNodeId};
use std::path::PathBuf;

/// Interactive native list demo.
pub struct DemoApp {
    /// User-visible persisted state.
    pub state: DemoState,
    edit: TextEdit,
    focused: bool,
    field_id: Option<SceneNodeId>,
    add_id: Option<SceneNodeId>,
    row_ids: Vec<SceneNodeId>,
    field_rect: Option<Rect>,
    scene: Option<Scene>,
    data_dir: Option<PathBuf>,
}

impl Default for DemoApp {
    fn default() -> Self {
        let mut edit = TextEdit::new("");
        edit.single_line = true;
        Self {
            state: DemoState::default(),
            edit,
            focused: false,
            field_id: None,
            add_id: None,
            row_ids: Vec::new(),
            field_rect: None,
            scene: None,
            data_dir: None,
        }
    }
}

impl DemoApp {
    fn persist(&self) {
        if let Some(dir) = &self.data_dir
            && let Err(error) = self.state.save(dir)
        {
            log::error!("android_demo: persist_error={error}");
        }
        log::info!(
            "android_demo: state items={} adds={}",
            self.state.items.len(),
            self.state.adds
        );
    }

    fn add_item(&mut self) {
        let text = self.edit.value().to_owned();
        if !self.state.add(&text) {
            return;
        }
        self.edit.set_value("");
        log::info!(
            "android_demo: added item={text:?} count={}",
            self.state.items.len()
        );
        self.persist();
    }

    fn route_field(&mut self, event: &Event) -> bool {
        match event.kind() {
            "keydown" => self.edit.handle_event(event),
            "ime" => {
                if let EventPayload::Input { value } = event.payload() {
                    self.edit.set_value(value.clone());
                    self.edit.set_caret(self.edit.value().chars().count());
                    true
                } else {
                    false
                }
            }
            "composition" => {
                if let EventPayload::Composition { data } = event.payload() {
                    if data.is_empty() {
                        self.edit.cancel_composition();
                    } else {
                        self.edit.update_composition(data.clone());
                    }
                    true
                } else {
                    false
                }
            }
            "imeaction" => {
                if let EventPayload::Input { value } = event.payload() {
                    if matches!(value.as_str(), "Done" | "Go" | "Search" | "Send") {
                        self.focused = false;
                    }
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

impl NativeApp for DemoApp {
    fn render(&mut self) -> Node {
        let field_value = if self.edit.value().is_empty() {
            "New item".to_owned()
        } else {
            self.edit.value().to_owned()
        };
        let rows = self
            .state
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let label = if item.done {
                    format!("[x] {}", item.text)
                } else {
                    item.text.clone()
                };
                let style = if i % 2 == 0 {
                    "p-3 bg-white text-black border rounded"
                } else {
                    "p-3 bg-[#e8f0f5] text-black border rounded"
                };
                rsx! { <button id={format!("item-{i}")} class={style}>{label}</button> }
            })
            .collect::<Vec<_>>();
        let list = rows
            .into_iter()
            .fold(
                Node::element("div").attr_text("class", "flex flex-col gap-2 mt-3"),
                |column, row| column.child(row),
            )
            .build();
        rsx! { <main class="flex flex-col h-full bg-primary text-white p-5 gap-3"><h1 class="text-3xl">"Ayas Demo"</h1><input id="item" aria-label="New item" value={field_value} placeholder="New item" class="p-3 bg-white text-black text-2xl border rounded"/><div class="flex flex-row gap-3"><button id="add" class="p-3 bg-white text-black rounded">"Add"</button><p class="text-lg">{format!("Items: {}", self.state.items.len())}</p></div>{list}</main> }
    }

    fn on_scene(&mut self, scene: &Scene) {
        self.field_id = find_id(&scene.root, "item");
        self.add_id = find_id(&scene.root, "add");
        self.row_ids = (0..self.state.items.len())
            .filter_map(|i| find_id(&scene.root, &format!("item-{i}")))
            .collect();
        self.scene = Some(scene.clone());
    }

    fn on_layout(&mut self, _scene: &Scene, layout: &ayas_scene::Layout) {
        self.field_rect = self.field_id.and_then(|id| layout.get(id));
    }

    fn decorations(&self) -> Vec<ayas_scene::Decoration> {
        if !self.focused {
            return Vec::new();
        }
        let Some(rect) = self.field_rect else {
            return Vec::new();
        };
        let insets = self
            .field_id
            .and_then(|id| {
                self.scene
                    .as_ref()
                    .and_then(|scene| scene_style(&scene.root, id))
            })
            .map_or(ayas_style::Edges::default(), |style| ayas_style::Edges {
                left: style.border_width.left + style.padding.left,
                right: style.border_width.right + style.padding.right,
                top: style.border_width.top + style.padding.top,
                bottom: style.border_width.bottom + style.padding.bottom,
            });
        let content = Rect {
            x: rect.x + insets.left,
            y: rect.y + insets.top,
            width: (rect.width - insets.left - insets.right).max(0.0),
            height: (rect.height - insets.top - insets.bottom).max(0.0),
        };
        field_decorations(&self.edit, content, 24.0, 400, (content.x, content.y))
    }

    fn wants_soft_input(&self) -> bool {
        self.focused
    }
    fn text_input_state(&self) -> Option<TextImeState> {
        self.focused.then(|| TextImeState {
            text: self.edit.value().to_owned(),
            selection: (self.edit.cursor(), self.edit.cursor()),
            composition: self.edit.composition().map(|value| {
                (
                    self.edit.cursor().saturating_sub(value.chars().count()),
                    self.edit.cursor(),
                )
            }),
        })
    }
    fn on_data_dir(&mut self, path: &std::path::Path) {
        self.data_dir = Some(path.to_owned());
        match DemoState::load(path) {
            Ok(state) => {
                self.state = state;
                log::info!(
                    "android_demo: loaded items={} adds={}",
                    self.state.items.len(),
                    self.state.adds
                );
            }
            Err(error) => log::error!("android_demo: load_error={error}"),
        }
    }
    fn on_back(&mut self) -> bool {
        if !self.focused && self.edit.composition().is_none() {
            return false;
        }
        self.edit.commit_composition();
        self.focused = false;
        true
    }
    fn on_focus(&mut self, focus: Option<SceneNodeId>) {
        let focused = focus == self.field_id;
        if self.focused && !focused {
            self.edit.commit_composition();
        }
        self.focused = focused;
    }
    fn on_node_event(&mut self, node: SceneNodeId, event: &Event) {
        if Some(node) == self.field_id && self.route_field(event) {
            if event.kind() == "ime" || event.kind() == "keydown" || event.kind() == "composition" {
                self.persist();
            }
        } else if event.kind() == "click" && Some(node) == self.add_id {
            self.add_item();
        } else if event.kind() == "click"
            && let Some(index) = self.row_ids.iter().position(|id| *id == node)
            && let Some(done) = self.state.toggle(index)
        {
            log::info!("android_demo: toggled item={index} done={done}");
            self.persist();
        }
    }
}

#[cfg(target_os = "android")]
impl ayas_android::AndroidPlatformApp for DemoApp {}

fn find_id(node: &SceneNode, id: &str) -> Option<SceneNodeId> {
    if node.attrs.get("id").is_some_and(|value| value == id) {
        return Some(node.id);
    }
    node.children.iter().find_map(|child| find_id(child, id))
}
fn scene_style(node: &SceneNode, id: SceneNodeId) -> Option<&ayas_style::Style> {
    if node.id == id {
        return Some(&node.style);
    }
    node.children
        .iter()
        .find_map(|child| scene_style(child, id))
}
