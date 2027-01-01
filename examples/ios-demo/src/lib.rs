#![deny(missing_docs)]
#![cfg_attr(target_os = "ios", allow(unsafe_code))]

//! Native Ayas demo used to exercise the UIKit and Metal iOS host.

use ayas::{Node, prelude::*};
use ayas_core::Event;
use ayas_native::NativeApp;
use ayas_platform::Platform;
use ayas_scene::{Scene, SceneNode, SceneNodeId};

/// Small interactive application displayed by the iOS simulator smoke test.
#[derive(Default)]
pub struct DemoApp {
    taps: usize,
    frames: usize,
    tap_id: Option<SceneNodeId>,
    platform: Option<ayas_ios::IosPlatform>,
}

impl NativeApp for DemoApp {
    fn render(&mut self) -> Node {
        rsx! { <main class="flex flex-col h-full bg-primary text-white px-5 pt-16 pb-8 gap-3"><h1 class="text-3xl">"Ayas iOS"</h1><p>"Native UI on UIKit + Metal"</p><p class="text-2xl">{format!("Taps: {}", self.taps)}</p><div class="flex flex-col gap-2"><div class="bg-white text-black rounded p-4">"[x] Milk"</div><div class="bg-white text-black rounded p-4">"Bread"</div></div><button id="tap-me" class="bg-white text-black rounded p-4">"Tap me"</button></main> }
    }

    fn on_scene(&mut self, scene: &Scene) {
        self.tap_id = find_id(&scene.root, "tap-me");
    }

    fn on_node_event(&mut self, node: SceneNodeId, event: &Event) {
        if Some(node) == self.tap_id && event.kind() == "click" {
            self.taps += 1;
            log_line(&format!("ios_demo: tap count={}", self.taps));
        }
    }

    fn on_frame_stats(&mut self, _stats: &ayas_gpu::RenderStats) {
        self.frames += 1;
        if self.frames == 2 {
            log_line("ios_demo: ready frames=2");
        }
    }
}

impl ayas_ios::IosPlatformApp for DemoApp {
    fn on_platform(&mut self, platform: ayas_ios::IosPlatform) {
        self.platform = Some(platform);
        log_line("ios_demo: platform");
        let Some(platform) = self.platform.as_ref() else {
            return;
        };
        let caps = platform.capabilities();
        log_line(&format!(
            "ios_demo: capabilities touch={} virtual_keyboard={} ime={} a11y={} back_gesture={} notifications={} haptics={} permissions={} theme_change_events={}",
            caps.touch,
            caps.virtual_keyboard,
            caps.ime,
            caps.a11y,
            caps.back_gesture,
            caps.notifications,
            caps.haptics,
            caps.permissions,
            caps.theme_change_events,
        ));
        let clipboard_ok = platform
            .clipboard_set("ayas-ios")
            .and_then(|()| platform.clipboard_get())
            .is_ok_and(|value| value == "ayas-ios");
        let vibrate_ok = platform.vibrate(20).is_ok();
        log_line(&format!(
            "ios_demo: services clipboard={} vibrate={} notify_perm={:?}",
            if clipboard_ok { "ok" } else { "error" },
            if vibrate_ok { "ok" } else { "error" },
            platform.notification_permission(),
        ));
    }
}

fn find_id(node: &SceneNode, id: &str) -> Option<SceneNodeId> {
    if node.attrs.get("id").is_some_and(|value| value == id) {
        return Some(node.id);
    }
    node.children.iter().find_map(|child| find_id(child, id))
}

fn log_line(message: &str) {
    use std::io::Write;
    println!("{message}");
    let _ = std::io::stdout().flush();
}

/// C ABI entry point called by the Objective-C simulator application.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn ayas_ios_demo_main(
    argc: std::ffi::c_int,
    argv: *mut *mut std::ffi::c_char,
) -> std::ffi::c_int {
    let mut theme = ayas_style::Theme::new();
    theme.insert("--color-primary", "#236b9a");
    match ayas_ios::run_main_with_options(
        argc,
        argv,
        DemoApp::default(),
        ayas_ios::IosOptions { theme },
    ) {
        Ok(()) => 0,
        Err(error) => {
            log_line(&format!("ios_demo: host_error={error}"));
            1
        }
    }
}
