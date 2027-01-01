#![allow(unsafe_code)]
//! Scene rendering and input routing for the iOS host.
use super::a11y::A11yBridge;
use crate::{
    IosOptions, IosPlatform, IosPlatformApp,
    input::{KeyInput, TouchAction, click_target, map_key, map_touch},
};
use accesskit::{Action, ActionData};
use accesskit_ios::SubclassingAdapter;
use ayas_gpu::{FrameTarget, Renderer, SurfaceContext};

use ayas_native::{
    accessibility::build_tree_update,
    focus::{FocusAction, FocusManager, nearest_focusable_ancestor},
    host_render::{PixelSize, SurfaceRender, render_surface},
};
use ayas_platform::{Platform, PlatformChange, SafeArea, ThemeMode};
use ayas_scene::{
    DisplayList, Layout, Point, Scene, SceneNodeId, Size,
    a11y::SceneA11yNode,
    build_display_list,
    interact::{focus_order, hit_test},
    layout_scene,
};
use raw_window_handle::{
    DisplayHandle, HasDisplayHandle, HasWindowHandle, RawWindowHandle, UiKitDisplayHandle,
    UiKitWindowHandle, WindowHandle,
};
use std::{ffi::c_void, ptr::NonNull, sync::Arc};
struct UIKitWindow(usize);
// SAFETY: UIKit access is serialized by the main-thread rendering host.
unsafe impl Send for UIKitWindow {}
// SAFETY: Delegate retains UIView for the lifetime of this surface wrapper.
unsafe impl Sync for UIKitWindow {}
impl HasWindowHandle for UIKitWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
        let ptr = NonNull::new(self.0 as *mut c_void)
            .ok_or(raw_window_handle::HandleError::Unavailable)?;
        let raw = RawWindowHandle::UiKit(UiKitWindowHandle::new(ptr));
        // SAFETY: UIView remains retained by UIKit's window and host state.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}
impl HasDisplayHandle for UIKitWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, raw_window_handle::HandleError> {
        let raw = raw_window_handle::RawDisplayHandle::UiKit(UiKitDisplayHandle::new());
        // SAFETY: UIKit display handles contain no borrowed data.
        Ok(unsafe { DisplayHandle::borrow_raw(raw) })
    }
}
/// Native UIKit bounds and handles used to initialize the host.
pub(super) struct InitialViewport {
    pub view: *mut c_void,
    pub window: *mut c_void,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub safe_area: SafeArea,
}

/// Main-thread scene, surface, focus, and input state.
pub(crate) struct Host {
    app: Box<dyn IosPlatformApp>,
    options: IosOptions,
    platform: IosPlatform,
    surface: Option<SurfaceContext>,
    renderer: Option<Renderer>,
    frame: Option<FrameTarget>,
    frame_size: (u32, u32),
    last_list: Option<DisplayList>,
    scene: Option<Scene>,
    layout: Option<Layout>,
    a11y: Option<SceneA11yNode>,
    a11y_bridge: A11yBridge,
    adapter: Option<SubclassingAdapter>,
    a11y_logged: bool,
    focus: FocusManager,
    press_target: Option<SceneNodeId>,
    view: Option<usize>,
    size: (u32, u32),
    scale: f32,
    frames: u32,
    paused: bool,
    dirty: bool,
    settle_pending: bool,
    initialized: bool,
}
impl Host {
    pub(super) fn new(app: Box<dyn IosPlatformApp>, options: IosOptions) -> Self {
        Self {
            app,
            options,
            platform: IosPlatform::default(),
            surface: None,
            renderer: None,
            frame: None,
            frame_size: (0, 0),
            last_list: None,
            scene: None,
            layout: None,
            a11y: None,
            a11y_bridge: A11yBridge::default(),
            adapter: None,
            a11y_logged: false,
            focus: FocusManager::new(),
            press_target: None,
            view: None,
            size: (0, 0),
            scale: 1.0,
            frames: 0,
            paused: false,
            dirty: true,
            settle_pending: true,
            initialized: false,
        }
    }
    pub(super) fn initialize(&mut self, viewport: InitialViewport) {
        self.resize(
            viewport.view,
            viewport.width,
            viewport.height,
            viewport.scale,
        );
        self.platform = IosPlatform::from_view(
            viewport.view as *mut objc2_ui_kit::UIView,
            viewport.safe_area,
        );
        self.adapter = Some(self.a11y_bridge.create_adapter(viewport.window));
        if !self.initialized {
            self.app.on_platform(self.platform.clone());
            self.initialized = true;
        }
    }
    pub(super) fn resize(&mut self, view: *mut c_void, width: f32, height: f32, scale: f32) {
        self.view = Some(view as usize);
        self.scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        self.size = (
            (width.max(0.0) * self.scale) as u32,
            (height.max(0.0) * self.scale) as u32,
        );
        self.frame = None;
        self.last_list = None;
        self.dirty = true;
        if self.surface.is_none() && self.size.0 > 0 && self.size.1 > 0 {
            match SurfaceContext::new(Arc::new(UIKitWindow(view as usize))) {
                Ok(surface) => {
                    self.renderer = Some(Renderer::with_format(&surface.gpu, surface.format()));
                    self.surface = Some(surface);
                }
                Err(error) => super::log_line(&format!("ios_surface: create_error={error}")),
            }
        }
        if let Some(surface) = self.surface.as_mut() {
            surface.resize(self.size.0, self.size.1);
        }
    }
    pub(super) fn update_safe_area(&mut self, area: SafeArea) {
        self.platform.update_safe_area(area);
        self.app.on_platform_change(PlatformChange::SafeArea(area));
        self.dirty = true;
        super::log_line(&format!(
            "ios_platform: safe_area top={} right={} bottom={} left={}",
            area.top, area.right, area.bottom, area.left
        ));
    }
    pub(super) fn platform_theme_changed(&mut self, theme: ThemeMode) {
        if self.platform.theme() == theme {
            return;
        }
        self.platform.update_theme(theme);
        self.app.on_platform_change(PlatformChange::Theme(theme));
        self.dirty = true;
    }
    pub(super) fn handle_back(&mut self) -> bool {
        let handled = self.app.on_back();
        super::log_line(if handled {
            "ios_back: handled"
        } else {
            "ios_back: system"
        });
        if handled {
            self.dirty = true;
        }
        handled
    }
    pub(super) fn pause(&mut self) {
        self.paused = true;
        super::log_line("ios_lifecycle: pause");
    }
    pub(super) fn resume(&mut self) {
        self.paused = false;
        self.dirty = true;
        super::log_line("ios_lifecycle: resume");
    }
    pub(super) fn render_if_dirty(&mut self) {
        self.apply_a11y_actions();
        if self.paused
            || !self.dirty
            || self.surface.is_none()
            || self.size.0 == 0
            || self.size.1 == 0
        {
            return;
        }
        let (scene, layout, a11y) = self.resolve_scene();
        let list = self.display_list(&scene, &layout);
        let Some(stats) = self.render_list(&list, &layout) else {
            return;
        };
        self.last_list = Some(list);
        self.scene = Some(scene);
        self.layout = Some(layout);
        self.a11y = Some(a11y);
        self.app.on_frame_stats(&stats);
        self.frames += 1;
        super::log_line(&format!(
            "ios_frame: frame={} damage_rects={} full_redraw={} rects={} text_glyphs={}",
            self.frames, stats.damage_rects, stats.full_redraw, stats.rects, stats.text_glyphs
        ));
        // Present one settle frame after the first draw so layout/scale changes
        // done during the first tick (drawable size, safe area) reach the screen.
        self.dirty = self.settle_pending;
        self.settle_pending = false;
    }
    fn resolve_scene(&mut self) -> (Scene, Layout, SceneA11yNode) {
        let scene = ayas_scene::build_scene(
            &self.app.render(),
            &ayas_style::StyleEngine::new(self.options.theme.clone()),
            Size {
                width: self.size.0 as f32 / self.scale,
                height: self.size.1 as f32 / self.scale,
            },
        );
        let layout = layout_scene(&scene);
        let a11y = ayas_scene::a11y::build_a11y_tree(&scene, &layout);
        if !self.a11y_logged {
            super::log_line(&format!("ios_a11y: nodes={}", count_nodes(&a11y)));
            self.a11y_logged = true;
        }
        self.app.on_scene(&scene);
        self.app.on_layout(&scene, &layout);
        if let FocusAction::Changed(node) = self.focus.update_order(&focus_order(&scene, &layout)) {
            self.app.on_focus(node);
        }
        let update = build_tree_update(&a11y, f64::from(self.scale), self.focus.focused());
        if let Some(adapter) = &self.adapter
            && let Some(events) = self.a11y_bridge.publish(adapter, update)
        {
            events.raise();
        }
        (scene, layout, a11y)
    }
    fn display_list(&self, scene: &Scene, layout: &Layout) -> DisplayList {
        let mut list = build_display_list(scene, layout);
        if let Some(rect) = self.focus.focused().and_then(|id| layout.get(id)) {
            ayas_native::overlay::append_decorations(
                &mut list,
                ayas_native::overlay::focus_ring(rect),
            );
        }
        ayas_native::overlay::append_decorations(&mut list, self.app.decorations());
        list
    }
    fn render_list(
        &mut self,
        list: &DisplayList,
        layout: &Layout,
    ) -> Option<ayas_gpu::RenderStats> {
        let (Some(surface), Some(renderer)) = (&mut self.surface, &mut self.renderer) else {
            return None;
        };
        match render_surface(
            surface,
            renderer,
            &mut self.frame,
            &mut self.frame_size,
            SurfaceRender {
                size: PixelSize {
                    width: self.size.0,
                    height: self.size.1,
                },
                scale: self.scale,
                list,
                previous: self.last_list.as_ref(),
                layout,
            },
        ) {
            Ok(stats) => Some(stats),
            Err(error) => {
                super::log_line(&format!("ios_frame: render_error={error}"));
                None
            }
        }
    }
    fn apply_a11y_actions(&mut self) {
        for request in self.a11y_bridge.drain() {
            let id = SceneNodeId(request.target_node.0);
            super::log_line(&format!("ios_a11y: action={:?}", request.action));
            match (request.action, request.data) {
                (Action::Focus, _) => {
                    if let FocusAction::Changed(next) = self.focus.focus_if_focusable(id) {
                        self.app.on_focus(next);
                    }
                }
                (Action::Blur, _) => {
                    if let FocusAction::Changed(next) = self.focus.focus(None) {
                        self.app.on_focus(next);
                    }
                }
                (Action::Click, _) => {
                    if let Some(node) = self.a11y.as_ref().and_then(|tree| find_a11y(tree, id)) {
                        let event = ayas_core::Event::with_payload(
                            "click",
                            ayas_core::EventPayload::Pointer {
                                x: f64::from(node.bounds.x + node.bounds.width / 2.0),
                                y: f64::from(node.bounds.y + node.bounds.height / 2.0),
                                button: 0,
                            },
                        );
                        self.app.on_node_event(id, &event);
                    }
                }
                (Action::SetValue, Some(ActionData::Value(value))) => {
                    self.app.on_node_value(id, &value);
                }
                _ => {}
            }
            self.dirty = true;
        }
    }
    pub(super) fn touch(&mut self, action: TouchAction, x: f32, y: f32, scale: f32) {
        if action == TouchAction::Cancel {
            self.press_target = None;
            return;
        }
        let Some(event) = map_touch(action, x, y, scale) else {
            return;
        };
        let target = self
            .scene
            .as_ref()
            .zip(self.layout.as_ref())
            .and_then(|(scene, layout)| {
                hit_test(
                    scene,
                    layout,
                    Point {
                        x: x / scale,
                        y: y / scale,
                    },
                )
            });
        let click_node = if action == TouchAction::Up {
            click_target(self.press_target.take(), target)
        } else {
            None
        };
        if action == TouchAction::Down {
            self.press_target = target;
            if let (Some(tree), Some(hit)) = (self.a11y.as_ref(), target)
                && let Some(node) = nearest_focusable_ancestor(tree, hit)
                && let FocusAction::Changed(focus) = self.focus.focus_if_focusable(node)
            {
                self.app.on_focus(focus);
                super::log_line(&format!("ios_focus: node={node:?}"));
            }
        }
        if let Some(node) = target {
            self.app.on_node_event(node, &event);
        } else {
            self.app.on_event(&event);
        }
        if let Some(node) = click_node {
            let click = ayas_core::Event::with_payload(
                "click",
                ayas_core::EventPayload::Pointer {
                    x: f64::from(x / scale),
                    y: f64::from(y / scale),
                    button: 0,
                },
            );
            self.app.on_node_event(node, &click);
        }
        self.dirty = true;
    }
    pub(super) fn key(&mut self, input: KeyInput) {
        let event = map_key(input);
        if event.kind() == "keydown" {
            let shortcuts = ayas_native::shortcut::ShortcutMap::new(self.app.shortcuts());
            if let Some(id) = shortcuts.match_event(&event).map(str::to_owned)
                && self.app.on_shortcut(&id)
            {
                self.dirty = true;
                return;
            }
            let activatable = self.focus.focused().is_some_and(|id| {
                self.a11y
                    .as_ref()
                    .and_then(|tree| find_a11y(tree, id))
                    .is_some()
            });
            match self.focus.handle_key(&event, activatable) {
                FocusAction::Changed(node) => {
                    self.app.on_focus(node);
                    self.dirty = true;
                    return;
                }
                FocusAction::Activate(node) => {
                    let click = ayas_core::Event::new("click");
                    self.app.on_node_event(node, &click);
                    self.dirty = true;
                    return;
                }
                FocusAction::None => {}
            }
        }
        if let Some(node) = self.focus.focused() {
            self.app.on_node_event(node, &event);
        } else {
            self.app.on_event(&event);
        }
        self.dirty = true;
    }
}

fn find_a11y(tree: &SceneA11yNode, id: SceneNodeId) -> Option<&SceneA11yNode> {
    if tree.id == id {
        return Some(tree);
    }
    tree.children.iter().find_map(|child| find_a11y(child, id))
}
fn count_nodes(tree: &SceneA11yNode) -> usize {
    1 + tree.children.iter().map(count_nodes).sum::<usize>()
}
