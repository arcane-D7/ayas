//! NativeActivity smoke app for Android host verification.

use ayas_native::NativeApp;
use ayas_scene::{Scene, SceneNode, SceneNodeId};

/// Small counter app used by the redroid smoke test.
#[derive(Default)]
pub struct SmokeApp {
    taps: u32,
    button_id: Option<SceneNodeId>,
}

impl NativeApp for SmokeApp {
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
            .build()
    }
    fn on_scene(&mut self, scene: &Scene) {
        self.button_id = find_button(&scene.root);
    }
    fn on_node_event(&mut self, node: SceneNodeId, event: &ayas_core::Event) {
        if event.kind() == "click" && Some(node) == self.button_id {
            self.taps = self.taps.saturating_add(1);
            log::info!("android_smoke: click count={}", self.taps);
        }
    }
}

fn find_button(node: &SceneNode) -> Option<SceneNodeId> {
    if node.attrs.get("id").is_some_and(|id| id == "tap") {
        return Some(node.id);
    }
    node.children.iter().find_map(find_button)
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
