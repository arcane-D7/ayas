//! Winit application lifecycle and scene redraw implementation.

use std::{error::Error, fmt, panic::AssertUnwindSafe, sync::Arc};

use crate::{DesktopPlatformApp, input::InputMapper};
use ayas_gpu::{FrameTarget, GpuError, Renderer, SurfaceContext};
use ayas_native::NativeApp as DesktopApp;
use ayas_native::host_render::{PixelSize, SurfaceRender, render_surface};
use ayas_scene::{
    Layout, Point, Scene, Size,
    a11y::{SceneA11yNode, build_a11y_tree},
    build_display_list,
    interact::{focus_order, hit_test},
    layout_scene,
};
use ayas_style::{StyleEngine, Theme};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    window::{Window, WindowAttributes},
};

#[path = "host_helpers.rs"]
mod host_helpers;
use host_helpers::{
    AccessibilityAction, accessibility_action_kind, accessibility_bus_available, dispatch_scroll,
    find_a11y,
};
#[derive(Debug)]
enum HostEvent {
    Accessibility(accesskit_winit::Event),
}
impl From<accesskit_winit::Event> for HostEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Accessibility(event)
    }
}

/// Desktop host settings.
#[derive(Debug, Clone)]
pub struct DesktopOptions {
    /// Window title.
    pub title: String,
    /// Initial logical width.
    pub width: u32,
    /// Initial logical height.
    pub height: u32,
    /// Whether the user may resize the window.
    pub resizable: bool,
    /// Optional frame limit for smoke tests and finite render sessions.
    pub max_frames: Option<u32>,
}

impl Default for DesktopOptions {
    fn default() -> Self {
        Self {
            title: "Ayas application".into(),
            width: 800,
            height: 600,
            resizable: true,
            max_frames: None,
        }
    }
}

/// Errors returned by native host setup or rendering.
#[derive(Debug)]
pub enum DesktopError {
    /// Winit event loop or window creation failed.
    Window(String),
    /// GPU setup or frame rendering failed.
    Gpu(GpuError),
}

impl fmt::Display for DesktopError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Window(message) => write!(formatter, "desktop window error: {message}"),
            Self::Gpu(error) => write!(formatter, "{error}"),
        }
    }
}
impl Error for DesktopError {}
impl From<GpuError> for DesktopError {
    fn from(error: GpuError) -> Self {
        Self::Gpu(error)
    }
}

/// Stateful winit host application.
pub struct Desktop<A: DesktopApp + DesktopPlatformApp> {
    app: A,
    options: DesktopOptions,
    window: Option<Arc<Window>>,
    surface: Option<SurfaceContext>,
    renderer: Option<Renderer>,
    frame: Option<FrameTarget>,
    frame_size: (u32, u32),
    last_list: Option<ayas_scene::DisplayList>,
    input: InputMapper,
    focus: crate::focus::FocusManager,
    scene: Option<Scene>,
    layout: Option<Layout>,
    a11y: Option<SceneA11yNode>,
    platform: Option<crate::DesktopPlatform>,
    adapter: Option<accesskit_winit::Adapter>,
    proxy: EventLoopProxy<HostEvent>,
    a11y_warned: bool,
    a11y_reported: bool,
    error: Option<DesktopError>,
    frames: u32,
}

impl<A: DesktopApp + DesktopPlatformApp> Desktop<A> {
    /// Creates a host that can be run with a winit event loop.
    fn new(app: A, options: DesktopOptions, proxy: EventLoopProxy<HostEvent>) -> Self {
        Self {
            app,
            options,
            window: None,
            surface: None,
            renderer: None,
            frame: None,
            frame_size: (0, 0),
            last_list: None,
            input: InputMapper::default(),
            focus: crate::focus::FocusManager::new(),
            scene: None,
            layout: None,
            a11y: None,
            platform: None,
            adapter: None,
            proxy,
            a11y_warned: false,
            a11y_reported: false,
            error: None,
            frames: 0,
        }
    }

    fn initialize(&mut self, event_loop: &ActiveEventLoop) -> Result<(), DesktopError> {
        let attributes = WindowAttributes::default()
            .with_title(self.options.title.clone())
            .with_inner_size(winit::dpi::LogicalSize::new(
                self.options.width,
                self.options.height,
            ))
            .with_resizable(self.options.resizable)
            .with_visible(false);
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(|error| DesktopError::Window(error.to_string()))?,
        );
        let mut surface = SurfaceContext::new(window.clone())?;
        let size = window.inner_size();
        surface.resize(size.width, size.height);
        eprintln!("desktop adapter: {:?}", surface.gpu.adapter_info);
        self.renderer = Some(Renderer::with_format(&surface.gpu, surface.format()));
        if accessibility_bus_available() {
            match std::panic::catch_unwind(AssertUnwindSafe(|| {
                accesskit_winit::Adapter::with_event_loop_proxy(
                    event_loop,
                    &window,
                    self.proxy.clone(),
                )
            })) {
                Ok(adapter) => self.adapter = Some(adapter),
                Err(_) => self.warn_a11y_inactive("adapter initialization panicked"),
            }
        } else {
            self.warn_a11y_inactive("no AT-SPI D-Bus session");
        }
        window.set_visible(true);
        self.surface = Some(surface);
        self.platform = Some(crate::DesktopPlatform::new(
            window.clone(),
            window_theme(&window),
        ));
        if let Some(platform) = &self.platform {
            self.app.on_platform(platform.clone());
        }
        self.window = Some(window);
        Ok(())
    }

    fn theme_changed(&mut self, theme: winit::window::Theme) {
        if let Some(platform) = &self.platform {
            let mode = if theme == winit::window::Theme::Dark {
                ayas_platform::ThemeMode::Dark
            } else {
                ayas_platform::ThemeMode::Light
            };
            platform.set_theme(mode);
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn warn_a11y_inactive(&mut self, reason: &str) {
        if !self.a11y_warned {
            eprintln!("accessibility: adapter inactive ({reason})");
            self.a11y_warned = true;
        }
    }

    fn frame_limit_reached(&self) -> bool {
        self.options
            .max_frames
            .is_some_and(|limit| self.frames >= limit)
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let size = window.inner_size();
        let scale = window.scale_factor();
        let logical = Size {
            width: size.width as f32 / scale as f32,
            height: size.height as f32 / scale as f32,
        };
        let (list, layout) = self.build_redraw_content(logical, scale);
        let (Some(surface), Some(renderer)) = (&mut self.surface, &mut self.renderer) else {
            return;
        };
        match render_surface(
            surface,
            renderer,
            &mut self.frame,
            &mut self.frame_size,
            SurfaceRender {
                size: PixelSize {
                    width: size.width,
                    height: size.height,
                },
                scale: scale as f32,
                list: &list,
                previous: self.last_list.as_ref(),
                layout: &layout,
            },
        ) {
            Ok(stats) => {
                self.last_list = Some(list);
                self.app.on_frame_stats(&stats);
                self.frames = self.frames.saturating_add(1);
                if self.frame_limit_reached() {
                    event_loop.exit();
                } else if self.options.max_frames.is_some() {
                    window.request_redraw();
                }
            }
            Err(GpuError::Surface(message)) if message.contains("reconfigured") => {
                window.request_redraw()
            }
            Err(error) => {
                self.error = Some(error.into());
                event_loop.exit();
            }
        }
    }

    fn build_redraw_content(
        &mut self,
        logical: Size,
        scale: f64,
    ) -> (ayas_scene::DisplayList, Layout) {
        let (scene, layout, mut list, a11y) = build_scene_data(&self.app.render(), logical);
        self.app.on_scene(&scene);
        self.app.on_layout(&scene, &layout);
        let _ = self.focus.update_order(&focus_order(&scene, &layout));
        if let Some(rect) = self.focus.focused().and_then(|id| layout.get(id)) {
            crate::overlay::append_decorations(&mut list, crate::overlay::focus_ring(rect));
        }
        crate::overlay::append_decorations(&mut list, self.app.decorations());
        self.scene = Some(scene.clone());
        self.layout = Some(layout.clone());
        self.a11y = Some(a11y.clone());
        if let Some(requested) = self.app.take_focus_request() {
            let action = self.focus.focus(Some(requested));
            self.apply_focus(action);
        }
        publish_accessibility(
            &mut self.adapter,
            &mut self.a11y_reported,
            &a11y,
            scale,
            self.focus.focused(),
        );
        (list, layout)
    }

    fn accessibility_action(&mut self, request: accesskit::ActionRequest) {
        let id = ayas_scene::SceneNodeId(request.target_node.0);
        match accessibility_action_kind(request.action, request.data) {
            Some(AccessibilityAction::Focus) => {
                let action = self.focus.focus_if_focusable(id);
                self.apply_focus(action);
            }
            Some(AccessibilityAction::Click) => {
                self.apply_focus(crate::focus::FocusAction::Activate(id))
            }
            Some(AccessibilityAction::SetValue(value)) => {
                if self
                    .a11y
                    .as_ref()
                    .and_then(|tree| find_a11y(tree, id))
                    .is_some()
                    && self.app.on_node_value(id, &value)
                    && let Some(window) = &self.window
                {
                    window.request_redraw();
                }
                return;
            }
            None => {}
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn dispatch_event(&mut self, event: &ayas_core::Event) {
        if dispatch_scroll(&mut self.app, &self.scene, &self.layout, event) {
            return;
        }
        if let (Some(scene), Some(layout), ayas_core::EventPayload::Pointer { x, y, .. }) =
            (&self.scene, &self.layout, event.payload())
        {
            let target = hit_test(
                scene,
                layout,
                Point {
                    x: *x as f32,
                    y: *y as f32,
                },
            );
            let focus_target = self.a11y.as_ref().and_then(|tree| {
                target.and_then(|hit| crate::focus::nearest_focusable_ancestor(tree, hit))
            });
            if event.kind() == "pointerdown"
                && let Some(id) = focus_target
            {
                let action = self.focus.focus_if_focusable(id);
                self.apply_focus(action);
            }
            if let Some(target) = focus_target.or(target) {
                self.app.on_node_event(target, event);
                return;
            }
        }
        if let ayas_core::EventPayload::Key { .. } = event.payload() {
            if event.kind() == "keydown" {
                let map = crate::shortcut::ShortcutMap::new(self.app.shortcuts());
                if let Some(id) = map.match_event(event).map(str::to_owned)
                    && self.app.on_shortcut(&id)
                {
                    return;
                }
                let activatable = self
                    .focus
                    .focused()
                    .and_then(|id| self.a11y.as_ref().and_then(|tree| find_a11y(tree, id)))
                    .is_some_and(|node| matches!(node.role.as_str(), "button" | "link"));
                let action = self.focus.handle_key(event, activatable);
                if action != crate::focus::FocusAction::None {
                    self.apply_focus(action);
                    return;
                }
            }
            if let Some(target) = self.focus.focused() {
                self.app.on_node_event(target, event);
            } else {
                self.app.on_event(event);
            }
            return;
        }
        self.app.on_event(event);
    }

    fn apply_focus(&mut self, action: crate::focus::FocusAction) {
        match action {
            crate::focus::FocusAction::Changed(focus) => self.app.on_focus(focus),
            crate::focus::FocusAction::Activate(id) => {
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
            crate::focus::FocusAction::None => {}
        }
        if let (Some(adapter), Some(tree), Some(window)) =
            (&mut self.adapter, &self.a11y, &self.window)
        {
            adapter.update_if_active(|| {
                crate::accessibility::build_tree_update(
                    tree,
                    window.scale_factor(),
                    self.focus.focused(),
                )
            });
        }
    }
}

fn build_scene_data(
    node: &ayas_core::Node,
    viewport: Size,
) -> (Scene, Layout, ayas_scene::DisplayList, SceneA11yNode) {
    let scene = ayas_scene::build_scene(node, &StyleEngine::new(Theme::default()), viewport);
    let layout = layout_scene(&scene);
    let list = build_display_list(&scene, &layout);
    let a11y = build_a11y_tree(&scene, &layout);
    (scene, layout, list, a11y)
}

fn publish_accessibility(
    adapter: &mut Option<accesskit_winit::Adapter>,
    reported: &mut bool,
    tree: &SceneA11yNode,
    scale: f64,
    focused: Option<ayas_scene::SceneNodeId>,
) {
    let update = crate::accessibility::build_tree_update(tree, scale, focused);
    if !*reported {
        println!("a11y: tree nodes={}", update.nodes.len());
        *reported = true;
    }
    if let Some(adapter) = adapter {
        adapter.update_if_active(|| update);
    }
}
fn window_theme(window: &Window) -> ayas_platform::ThemeMode {
    if window.theme() == Some(winit::window::Theme::Dark) {
        ayas_platform::ThemeMode::Dark
    } else {
        ayas_platform::ThemeMode::Light
    }
}

impl<A: DesktopApp + DesktopPlatformApp> ApplicationHandler<HostEvent> for Desktop<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            if let Err(error) = self.initialize(event_loop) {
                self.error = Some(error);
                event_loop.exit();
            } else if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if let (Some(adapter), Some(window)) = (&mut self.adapter, &self.window) {
            adapter.process_event(window, &event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.last_list = None;
                if let Some(surface) = &mut self.surface {
                    surface.resize(size.width, size.height);
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.last_list = None;
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    if let Some(surface) = &mut self.surface {
                        surface.resize(size.width, size.height);
                    }
                    window.request_redraw();
                }
            }
            WindowEvent::ThemeChanged(theme) => self.theme_changed(theme),
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            other => {
                if let Some(event) = self.input.map(&other) {
                    self.dispatch_event(&event);
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: HostEvent) {
        let HostEvent::Accessibility(event) = event;
        match event.window_event {
            accesskit_winit::WindowEvent::InitialTreeRequested => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            accesskit_winit::WindowEvent::ActionRequested(request) => {
                self.accessibility_action(request)
            }
            accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
        }
    }
}

/// Runs an app using default desktop options.
pub fn run<A: DesktopApp + DesktopPlatformApp>(title: &str, app: A) -> Result<(), DesktopError> {
    run_with_options(
        app,
        DesktopOptions {
            title: title.into(),
            ..DesktopOptions::default()
        },
    )
}

/// Runs an app until its window is closed or a host error occurs.
pub fn run_with_options<A: DesktopApp + DesktopPlatformApp>(
    app: A,
    options: DesktopOptions,
) -> Result<(), DesktopError> {
    let event_loop = EventLoop::<HostEvent>::with_user_event()
        .build()
        .map_err(|error| DesktopError::Window(error.to_string()))?;
    let proxy = event_loop.create_proxy();
    let mut desktop = Desktop::new(app, options, proxy);
    event_loop
        .run_app(&mut desktop)
        .map_err(|error| DesktopError::Window(error.to_string()))?;
    desktop.error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accesskit_action_mapping_is_limited_to_focus_click_and_string_value() {
        assert_eq!(
            accessibility_action_kind(accesskit::Action::Focus, None),
            Some(AccessibilityAction::Focus)
        );
        assert_eq!(
            accessibility_action_kind(accesskit::Action::Click, None),
            Some(AccessibilityAction::Click)
        );
        assert_eq!(
            accessibility_action_kind(
                accesskit::Action::SetValue,
                Some(accesskit::ActionData::Value("text".into()))
            ),
            Some(AccessibilityAction::SetValue("text".into()))
        );
        assert_eq!(
            accessibility_action_kind(
                accesskit::Action::SetValue,
                Some(accesskit::ActionData::NumericValue(2.0))
            ),
            None
        );
        assert_eq!(
            accessibility_action_kind(accesskit::Action::ScrollDown, None),
            None
        );
    }
}
