//! NativeActivity smoke app for Android host verification.

use ayas_native::{
    NativeApp, TextImeState,
    text_edit::{TextEdit, field_decorations},
};
use ayas_platform::Platform;
use ayas_scene::{Rect, Scene, SceneNode, SceneNodeId};
use std::{fs, path::PathBuf};

/// Small counter and text-entry app used by the redroid smoke test.
pub struct SmokeApp {
    name: TextEdit,
    focused_field: bool,
    taps: u32,
    services: u32,
    last_action: String,
    field_id: Option<SceneNodeId>,
    button_id: Option<SceneNodeId>,
    services_id: Option<SceneNodeId>,
    open_id: Option<SceneNodeId>,
    field_rect: Option<Rect>,
    scene: Option<Scene>,
    data_dir: Option<PathBuf>,
    platform: Option<crate::AndroidPlatform>,
}
impl Default for SmokeApp {
    fn default() -> Self {
        let mut name = TextEdit::new("");
        name.single_line = true;
        Self {
            name,
            focused_field: false,
            taps: 0,
            services: 0,
            last_action: String::new(),
            field_id: None,
            button_id: None,
            services_id: None,
            open_id: None,
            field_rect: None,
            scene: None,
            data_dir: None,
            platform: None,
        }
    }
}
impl SmokeApp {
    #[allow(clippy::cognitive_complexity)]
    fn run_services(&mut self) {
        let Some(platform) = &self.platform else {
            log::error!("android_smoke: service platform=missing");
            return;
        };
        let clipboard = platform
            .clipboard_set("ayas clipboard")
            .and_then(|_| platform.clipboard_get())
            .and_then(|value| {
                if value == "ayas clipboard" {
                    Ok(())
                } else {
                    Err(ayas_platform::PlatformError::Other(
                        "clipboard mismatch".into(),
                    ))
                }
            });
        match clipboard {
            Ok(()) => log::info!("android_smoke: service clipboard=ok"),
            Err(error) => log::error!("android_smoke: service clipboard error={error}"),
        }
        match platform.vibrate(30) {
            Ok(()) => log::info!("android_smoke: service vibrate=ok"),
            Err(error) => log::error!("android_smoke: service vibrate error={error}"),
        }
        match platform.notify("Ayas", "Hello from Android") {
            Ok(outcome) => log::info!("android_smoke: service notify={outcome:?}"),
            Err(error) => log::error!("android_smoke: service notify error={error}"),
        }
        let vibrate = Platform::has_permission(platform, "android.permission.VIBRATE");
        let camera = Platform::has_permission(platform, "android.permission.CAMERA");
        log::info!("android_smoke: service permissions vibrate={vibrate} camera={camera}");
        self.services = self.services.saturating_add(1);
        self.persist();
    }
    fn run_open(&self) {
        if let Some(platform) = &self.platform {
            match platform.open_url("https://example.com") {
                Ok(()) => log::info!("android_smoke: service open_url=ok"),
                Err(error) => log::error!("android_smoke: service open_url error={error}"),
            }
        } else {
            log::error!("android_smoke: service open_url error=platform missing");
        }
    }
    fn persist(&self) {
        let Some(dir) = &self.data_dir else { return };
        let escaped = json_escape(self.name.value());
        let action = json_escape(&self.last_action);
        let body = format!(
            "{{\"name\":\"{escaped}\",\"taps\":{},\"services\":{},\"last_action\":\"{action}\"}}",
            self.taps, self.services
        );
        if let Err(error) = fs::write(dir.join("state.json"), body) {
            log::error!("android_smoke: persist_error={error}");
        }
        log::info!(
            "android_smoke: state name_len={} taps={} services={}",
            self.name.value().chars().count(),
            self.taps,
            self.services
        );
    }
}
impl NativeApp for SmokeApp {
    #[allow(clippy::too_many_lines)]
    fn render(&mut self) -> ayas_core::Node {
        ayas_core::Node::element("main")
            .attr_text("class", "bg-primary text-white p-6")
            .child(
                ayas_core::Node::element("h1")
                    .attr_text("class", "text-3xl")
                    .child("Ayas Android")
                    .build(),
            )
            .child(
                ayas_core::Node::element("input")
                    .attr_text("id", "name")
                    .attr_text(
                        "value",
                        if self.name.value().is_empty() {
                            "Name".into()
                        } else {
                            self.name.value().to_owned()
                        },
                    )
                    .attr_text("placeholder", "Name")
                    .attr_text("class", "mt-3 p-3 bg-white text-black text-2xl")
                    .build(),
            )
            .child(
                ayas_core::Node::element("p")
                    .attr_text("class", "text-2xl")
                    .child(format!("Taps: {}", self.taps))
                    .build(),
            )
            .child(
                ayas_core::Node::element("button")
                    .attr_text("id", "tap")
                    .attr_text("class", "mt-4 p-6 bg-white text-black text-3xl")
                    .child("Tap me")
                    .build(),
            )
            .child(
                ayas_core::Node::element("div")
                    .attr_text("class", "flex flex-row gap-2 mt-3")
                    .child(
                        ayas_core::Node::element("button")
                            .attr_text("id", "services")
                            .attr_text("class", "p-4 bg-white text-black")
                            .child("Services")
                            .build(),
                    )
                    .child(
                        ayas_core::Node::element("button")
                            .attr_text("id", "open")
                            .attr_text("class", "p-4 bg-white text-black")
                            .child("Open")
                            .build(),
                    )
                    .build(),
            )
            .child(
                ayas_core::Node::element("small")
                    .child(format!("IME: {}", self.last_action))
                    .build(),
            )
            .build()
    }
    fn on_scene(&mut self, scene: &Scene) {
        self.field_id = find_id(&scene.root, "name");
        self.button_id = find_id(&scene.root, "tap");
        self.services_id = find_id(&scene.root, "services");
        self.open_id = find_id(&scene.root, "open");
        self.scene = Some(scene.clone());
    }
    fn on_layout(&mut self, _scene: &Scene, layout: &ayas_scene::Layout) {
        self.field_rect = self.field_id.and_then(|id| layout.get(id));
    }
    fn decorations(&self) -> Vec<ayas_scene::Decoration> {
        if !self.focused_field {
            return Vec::new();
        }
        self.field_rect.map_or_else(Vec::new, |rect| {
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
            field_decorations(&self.name, content, 24.0, 400, (content.x, content.y))
        })
    }
    fn wants_soft_input(&self) -> bool {
        self.focused_field
    }
    fn on_data_dir(&mut self, path: &std::path::Path) {
        self.data_dir = Some(path.to_owned());
        self.persist();
    }
    fn text_input_state(&self) -> Option<TextImeState> {
        self.focused_field.then(|| TextImeState {
            text: self.name.value().to_owned(),
            selection: (self.name.cursor(), self.name.cursor()),
            composition: self.name.composition().map(|s| {
                (
                    self.name.cursor().saturating_sub(s.chars().count()),
                    self.name.cursor(),
                )
            }),
        })
    }
    fn on_back(&mut self) -> bool {
        if self.focused_field || self.name.composition().is_some() {
            self.name.commit_composition();
            self.focused_field = false;
            self.persist();
            log::info!("android_smoke: back handled_target=field");
            true
        } else {
            false
        }
    }
    fn on_focus(&mut self, focus: Option<SceneNodeId>) {
        let focused = focus == self.field_id;
        if self.focused_field && !focused {
            self.name.commit_composition();
        }
        self.focused_field = focused;
        self.persist();
    }
    #[allow(clippy::cognitive_complexity)]
    fn on_node_event(&mut self, node: SceneNodeId, event: &ayas_core::Event) {
        if Some(node) == self.field_id {
            let changed = match event.kind() {
                "keydown" => self.name.handle_event(event),
                "ime" => {
                    if let ayas_core::EventPayload::Input { value } = event.payload() {
                        self.name.set_value(value.clone());
                        self.name.set_caret(self.name.value().chars().count());
                        true
                    } else {
                        false
                    }
                }
                "composition" => {
                    if let ayas_core::EventPayload::Composition { data } = event.payload() {
                        if data.is_empty() {
                            self.name.cancel_composition();
                        } else {
                            self.name.update_composition(data.clone());
                        }
                        true
                    } else {
                        false
                    }
                }
                "imeaction" => {
                    if let ayas_core::EventPayload::Input { value } = event.payload() {
                        self.last_action = value.clone();
                        log::info!("android_smoke: ime_action={value}");
                        if matches!(value.as_str(), "Done" | "Go" | "Search" | "Send") {
                            self.focused_field = false;
                        }
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            };
            if changed {
                log::info!(
                    "android_smoke: text_len={}",
                    self.name.value().chars().count()
                );
                self.persist();
            }
        } else if Some(node) == self.button_id && event.kind() == "click" {
            self.taps = self.taps.saturating_add(1);
            log::info!("android_smoke: click count={}", self.taps);
            self.persist();
        } else if Some(node) == self.services_id && event.kind() == "click" {
            self.run_services();
        } else if Some(node) == self.open_id && event.kind() == "click" {
            self.run_open();
        }
    }
}
impl crate::AndroidPlatformApp for SmokeApp {
    fn on_platform(&mut self, platform: crate::AndroidPlatform) {
        self.platform = Some(platform);
    }
}

fn scene_style(node: &SceneNode, id: SceneNodeId) -> Option<&ayas_style::Style> {
    if node.id == id {
        return Some(&node.style);
    }
    node.children
        .iter()
        .find_map(|child| scene_style(child, id))
}
fn find_id(node: &SceneNode, id: &str) -> Option<SceneNodeId> {
    if node.attrs.get("id").is_some_and(|value| value == id) {
        return Some(node.id);
    }
    node.children.iter().find_map(|child| find_id(child, id))
}
fn json_escape(value: &str) -> String {
    let mut result = String::new();
    for ch in value.chars() {
        match ch {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c < ' ' => result.push_str(&format!("\\u{:04x}", c as u32)),
            c => result.push(c),
        }
    }
    result
}

/// NativeActivity entry point for the `smoke` feature.
#[cfg(all(target_os = "android", feature = "smoke"))]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_tag("ayas")
            .with_max_level(log::LevelFilter::Info),
    );
    crate::host::set_android_app(app);
    let mut theme = ayas_style::Theme::new();
    theme.insert("--color-primary", "#236b9a");
    if let Err(error) =
        crate::run_with_options(SmokeApp::default(), crate::AndroidOptions { theme })
    {
        log::error!("android_smoke: host_error={error}");
    }
}
