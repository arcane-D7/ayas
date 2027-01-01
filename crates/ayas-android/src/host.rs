//! NativeActivity lifecycle, input, focus, and damage-aware rendering.
#![allow(unsafe_code)]
use crate::{
    AndroidPlatform, AndroidPlatformApp,
    a11y::A11yBridge,
    host_window::Window,
    touch::{TouchAction, click_target, density_scale, map_touch},
};
use android_activity::{
    AndroidApp, MainEvent, PollEvent,
    input::{InputEvent, MotionAction},
};
use ayas_gpu::{FrameTarget, GpuError, Renderer, SurfaceContext};
use ayas_native::{
    NativeApp,
    focus::{FocusAction, FocusManager, nearest_focusable_ancestor},
    host_render::{PixelSize, SurfaceRender, render_surface},
};
use ayas_scene::{
    DisplayList, Layout, Point, Scene, SceneNodeId, Size,
    a11y::{SceneA11yNode, build_a11y_tree},
    build_display_list,
    interact::{focus_order, hit_test},
    layout_scene,
};
use ayas_style::{StyleEngine, Theme};
use std::{cell::RefCell, error::Error, fmt, sync::Arc};
thread_local! {static HANDLE:RefCell<Option<AndroidApp>>=const{RefCell::new(None)};}
/// Stores the activity handle for subsequent `run` calls.
pub fn set_android_app(app: AndroidApp) {
    HANDLE.with(|h| *h.borrow_mut() = Some(app));
}
/// Android host options.
#[derive(Debug, Clone, Default)]
pub struct AndroidOptions {
    /// Theme used for utility class resolution.
    pub theme: Theme,
}
/// Android host setup or rendering failure.
#[derive(Debug)]
pub enum AndroidError {
    /// GPU operation failed.
    Gpu(GpuError),
    /// JNI platform setup failed.
    Platform(String),
}
impl fmt::Display for AndroidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gpu(e) => write!(f, "{e}"),
            Self::Platform(message) => write!(f, "android platform error: {message}"),
        }
    }
}
impl Error for AndroidError {}
impl From<GpuError> for AndroidError {
    fn from(e: GpuError) -> Self {
        Self::Gpu(e)
    }
}
struct Host<A: NativeApp> {
    app: A,
    options: AndroidOptions,
    surface: Option<SurfaceContext>,
    renderer: Option<Renderer>,
    frame: Option<FrameTarget>,
    frame_size: (u32, u32),
    last_list: Option<DisplayList>,
    scene: Option<Scene>,
    layout: Option<Layout>,
    a11y: Option<SceneA11yNode>,
    focus: FocusManager,
    press_target: Option<SceneNodeId>,
    scale: f32,
    size: (u32, u32),
    frames: u32,
    paused: bool,
    dirty: bool,
    soft_input: bool,
    pushed_text: Option<ayas_native::TextImeState>,
    ime_state: Option<android_activity::input::TextInputState>,
    platform: AndroidPlatform,
    android: AndroidApp,
    a11y_bridge: A11yBridge,
    safe_area_refreshed: bool,
    ime_observed: bool,
}
impl<A: NativeApp + AndroidPlatformApp> Host<A> {
    fn new(
        app: A,
        options: AndroidOptions,
        dpi: Option<u32>,
        platform: AndroidPlatform,
        android: AndroidApp,
    ) -> Self {
        Self {
            app,
            options,
            surface: None,
            renderer: None,
            frame: None,
            frame_size: (0, 0),
            last_list: None,
            scene: None,
            layout: None,
            a11y: None,
            focus: FocusManager::new(),
            press_target: None,
            scale: density_scale(dpi),
            size: (0, 0),
            frames: 0,
            paused: false,
            dirty: true,
            soft_input: false,
            pushed_text: None,
            ime_state: None,
            platform,
            android,
            a11y_bridge: A11yBridge::new(),
            safe_area_refreshed: false,
            ime_observed: false,
        }
    }
    fn init(&mut self, app: &AndroidApp) {
        let Some(w) = app.native_window() else {
            log::warn!("android_lifecycle: init_window null_native_window");
            return;
        };
        self.size = (w.width() as u32, w.height() as u32);
        match SurfaceContext::new(Arc::new(Window(Arc::new(w)))) {
            Ok(mut s) => {
                s.resize(self.size.0, self.size.1);
                let i = &s.gpu.adapter_info;
                log::info!(
                    "android_adapter: name={} backend={:?} device_type={:?}",
                    i.name,
                    i.backend,
                    i.device_type
                );
                self.renderer = Some(Renderer::with_format(&s.gpu, s.format()));
                self.surface = Some(s);
                self.dirty = true;
                log::info!(
                    "android_lifecycle: init_window width={} height={}",
                    self.size.0,
                    self.size.1
                )
            }
            Err(e) => log::error!("android_lifecycle: surface_error={e}"),
        }
        self.platform.refresh_safe_area(app);
    }
    fn resize(&mut self, app: &AndroidApp) {
        if let Some(w) = app.native_window() {
            self.size = (w.width() as u32, w.height() as u32);
            if let Some(s) = &mut self.surface {
                s.resize(self.size.0, self.size.1)
            }
            self.frame = None;
            self.last_list = None;
            self.dirty = true;
            log::info!(
                "android_lifecycle: resize width={} height={}",
                self.size.0,
                self.size.1
            )
        }
    }
    #[allow(clippy::too_many_lines, clippy::collapsible_if)]
    fn redraw(&mut self) {
        if self.paused || !self.dirty || self.surface.is_none() {
            return;
        }
        let scene = ayas_scene::build_scene(
            &self.app.render(),
            &StyleEngine::new(self.options.theme.clone()),
            Size {
                width: self.size.0 as f32 / self.scale,
                height: self.size.1 as f32 / self.scale,
            },
        );
        let layout = layout_scene(&scene);
        let a11y = build_a11y_tree(&scene, &layout);
        self.app.on_scene(&scene);
        self.app.on_layout(&scene, &layout);
        if let FocusAction::Changed(n) = self.focus.update_order(&focus_order(&scene, &layout)) {
            self.app.on_focus(n);
            log::info!("android_focus: node={n:?}")
        }
        let update = ayas_native::accessibility::build_tree_update(
            &a11y,
            f64::from(self.scale),
            self.focus.focused(),
        );
        self.a11y_bridge.install(&self.android, update);
        let mut list = build_display_list(&scene, &layout);
        if let Some(rect) = self.focus.focused().and_then(|id| layout.get(id)) {
            ayas_native::overlay::append_decorations(
                &mut list,
                ayas_native::overlay::focus_ring(rect),
            );
        }
        ayas_native::overlay::append_decorations(&mut list, self.app.decorations());
        let (Some(s), Some(r)) = (&mut self.surface, &mut self.renderer) else {
            return;
        };
        let stats = match render_surface(
            s,
            r,
            &mut self.frame,
            &mut self.frame_size,
            SurfaceRender {
                size: PixelSize {
                    width: self.size.0,
                    height: self.size.1,
                },
                scale: self.scale,
                list: &list,
                previous: self.last_list.as_ref(),
                layout: &layout,
            },
        ) {
            Ok(x) => x,
            Err(e) => {
                log::error!("android_frame: render_error={e}");
                return;
            }
        };
        self.last_list = Some(list);
        self.scene = Some(scene);
        self.layout = Some(layout);
        self.a11y = Some(a11y);
        self.app.on_frame_stats(&stats);
        if !self.safe_area_refreshed {
            self.platform.refresh_safe_area(&self.android);
            self.safe_area_refreshed = true;
        }
        self.frames += 1;
        log::info!(
            "android_frame: frame={} damage_rects={} full_redraw={} rects={} text_glyphs={}",
            self.frames,
            stats.damage_rects,
            stats.full_redraw,
            stats.rects,
            stats.text_glyphs
        );
        if self.frames == 2 {
            log::info!("android_smoke: ready frames=2")
        }
        self.dirty = false
    }
    #[allow(clippy::cognitive_complexity)]
    fn dispatch_key(&mut self, event: &ayas_core::Event) -> bool {
        if event.kind() == "keydown"
            && matches!(event.payload(), ayas_core::EventPayload::Key { key, .. } if key == "back")
        {
            if self.app.on_back() {
                log::info!("android_back: handled");
                self.focus.focus(None);
                self.app.on_focus(None);
                self.dirty = true;
                return true;
            }
            log::info!("android_back: system");
            self.platform.finish_activity();
            return false;
        }
        if event.kind() == "keydown" {
            let map = ayas_native::shortcut::ShortcutMap::new(self.app.shortcuts());
            if let Some(id) = map.match_event(event).map(str::to_owned)
                && self.app.on_shortcut(&id)
            {
                self.dirty = true;
                return true;
            }
            let activatable = self
                .focus
                .focused()
                .and_then(|id| {
                    self.a11y
                        .as_ref()
                        .and_then(|tree| crate::host_actions::find_a11y(tree, id))
                })
                .is_some_and(|node| matches!(node.role.as_str(), "button" | "link"));
            let action = self.focus.handle_key(event, activatable);
            if action != FocusAction::None {
                if let FocusAction::Changed(id) = action {
                    self.app.on_focus(id);
                }
                self.dirty = true;
                return true;
            }
        }
        if let Some(id) = self.focus.focused() {
            self.app.on_node_event(id, event);
        } else {
            self.app.on_event(event);
        }
        if event.kind() == "keydown" {
            log::info!(
                "android_key: key={} action=down",
                match event.payload() {
                    ayas_core::EventPayload::Key { key, .. } => key,
                    _ => "",
                }
            );
        }
        self.dirty = true;
        true
    }
    fn sync_ime(&mut self, android: &AndroidApp) {
        let wants = self.app.wants_soft_input();
        if wants != self.soft_input {
            if wants {
                android.set_ime_editor_info(
                    android_activity::input::InputType::TYPE_CLASS_TEXT,
                    android_activity::input::TextInputAction::Done,
                    android_activity::input::ImeOptions::empty(),
                );
                android.show_soft_input(true);
            } else {
                android.hide_soft_input(false);
            }
            self.soft_input = wants;
            log::info!("android_lifecycle: soft_input={wants}");
        }
        if wants
            && let Some(state) = self.app.text_input_state()
            && self.pushed_text.as_ref() != Some(&state)
        {
            let next = android_activity::input::TextInputState {
                text: state.text.clone(),
                selection: android_activity::input::TextSpan {
                    start: state.selection.0,
                    end: state.selection.1,
                },
                compose_region: state
                    .composition
                    .map(|(start, end)| android_activity::input::TextSpan { start, end }),
            };
            android.set_text_input_state(next);
            self.ime_state = Some(android_activity::input::TextInputState {
                text: state.text.clone(),
                selection: android_activity::input::TextSpan {
                    start: state.selection.0,
                    end: state.selection.1,
                },
                compose_region: state
                    .composition
                    .map(|(start, end)| android_activity::input::TextSpan { start, end }),
            });
            self.pushed_text = Some(state);
        }
    }
    fn ime_text(&mut self, state: android_activity::input::TextInputState) {
        let old = self.ime_state.as_ref();
        if old.is_none_or(|previous| previous.text != state.text)
            && let Some(id) = self.focus.focused()
        {
            self.app.on_node_event(
                id,
                &ayas_core::Event::with_payload(
                    "ime",
                    ayas_core::EventPayload::Input {
                        value: state.text.clone(),
                    },
                ),
            );
        }
        if old.is_none_or(|previous| {
            previous.compose_region.map(|span| (span.start, span.end))
                != state.compose_region.map(|span| (span.start, span.end))
        }) {
            let data = state
                .compose_region
                .map(|span| {
                    state
                        .text
                        .chars()
                        .skip(span.start)
                        .take(span.end.saturating_sub(span.start))
                        .collect::<String>()
                })
                .unwrap_or_default();
            if let Some(id) = self.focus.focused() {
                self.app.on_node_event(
                    id,
                    &ayas_core::Event::with_payload(
                        "composition",
                        ayas_core::EventPayload::Composition { data },
                    ),
                );
            }
        }
        log::info!(
            "android_ime: text_len={} composing={} selection={}..{}",
            state.text.chars().count(),
            state.compose_region.is_some(),
            state.selection.start,
            state.selection.end
        );
        self.ime_state = Some(state);
        self.dirty = true;
    }
    #[allow(clippy::collapsible_if)]
    fn touch(&mut self, a: TouchAction, x: f32, y: f32) {
        let Some(e) = map_touch(a, x, y, self.scale) else {
            self.press_target = None;
            return;
        };
        let hit = match (&self.scene, &self.layout, e.payload()) {
            (Some(s), Some(l), ayas_core::EventPayload::Pointer { x, y, .. }) => hit_test(
                s,
                l,
                Point {
                    x: *x as f32,
                    y: *y as f32,
                },
            ),
            _ => None,
        };
        if a == TouchAction::Down {
            self.press_target = hit;
            if let Some(n) = hit.and_then(|id| {
                self.a11y
                    .as_ref()
                    .and_then(|t| nearest_focusable_ancestor(t, id))
            }) {
                if let FocusAction::Changed(f) = self.focus.focus_if_focusable(n) {
                    self.app.on_focus(f);
                    log::info!("android_focus: node={f:?}")
                }
            }
        }
        if let Some(n) = hit {
            self.app.on_node_event(n, &e)
        } else {
            self.app.on_event(&e)
        }
        if a == TouchAction::Up {
            if let Some(n) = click_target(self.press_target, hit) {
                self.app.on_node_event(
                    n,
                    &ayas_core::Event::with_payload("click", e.payload().clone()),
                )
            }
            self.press_target = None
        }
        self.dirty = true
    }
}
/// Runs an app using default Android options.
pub fn run<A: NativeApp + AndroidPlatformApp>(app: A) -> Result<(), AndroidError> {
    run_with_options(app, AndroidOptions::default())
}
/// Runs an app until NativeActivity destruction.
#[allow(clippy::too_many_lines, clippy::collapsible_if)]
pub fn run_with_options<A: NativeApp + AndroidPlatformApp>(
    app: A,
    options: AndroidOptions,
) -> Result<(), AndroidError> {
    let Some(android) = HANDLE.with(|h| h.borrow().clone()) else {
        log::error!("android_lifecycle: missing_activity_handle");
        return Ok(());
    };
    let scale = density_scale(android.config().density());
    let platform = AndroidPlatform::new(&android, scale)
        .map_err(|error| AndroidError::Platform(error.to_string()))?;
    platform.refresh_safe_area(&android);
    let mut app = app;
    app.on_platform(platform.clone());
    let mut host = Host::new(
        app,
        options,
        android.config().density(),
        platform,
        android.clone(),
    );
    if let Some(path) = android.internal_data_path() {
        host.app.on_data_dir(&path);
    }
    let mut done = false;
    while !done {
        android.poll_events(None, |ev| match ev {
            PollEvent::Main(MainEvent::InitWindow { .. }) => host.init(&android),
            PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                host.surface = None;
                host.renderer = None;
                host.frame = None;
                host.last_list = None;
                log::info!("android_lifecycle: terminate_window")
            }
            PollEvent::Main(
                MainEvent::WindowResized { .. } | MainEvent::ContentRectChanged { .. },
            ) => host.resize(&android),
            PollEvent::Main(MainEvent::RedrawNeeded { .. }) => {
                host.dirty = true;
                host.redraw()
            }
            PollEvent::Main(MainEvent::InsetsChanged { .. }) => {
                host.platform.refresh_safe_area(&android);
            }
            PollEvent::Main(MainEvent::ConfigChanged { .. }) => {
                let dpi = android.config().density();
                host.scale = density_scale(dpi);
                host.platform.refresh_safe_area(&android);
                host.dirty = true;
                log::info!(
                    "android_lifecycle: config_changed dpi={dpi:?} scale={}",
                    host.scale
                )
            }
            PollEvent::Main(MainEvent::InputAvailable) => {
                if let Ok(mut iter) = android.input_events_iter() {
                    while iter.next(|event| {
                        match event {
                            InputEvent::MotionEvent(m) => {
                                if m.pointer_count() > 0 {
                                    let p = m.pointer_at_index(
                                        m.pointer_index().min(m.pointer_count() - 1),
                                    );
                                    let a = match m.action() {
                                        MotionAction::Down => Some(TouchAction::Down),
                                        MotionAction::Move => Some(TouchAction::Move),
                                        MotionAction::Up => Some(TouchAction::Up),
                                        MotionAction::Cancel => Some(TouchAction::Cancel),
                                        _ => None,
                                    };
                                    if let Some(a) = a {
                                        host.touch(a, p.x(), p.y());
                                    }
                                }
                            }
                            InputEvent::TextEvent(state) => host.ime_text(state.clone()),
                            InputEvent::TextAction(action) => {
                                if let Some(id) = host.focus.focused() {
                                    host.app.on_node_event(
                                        id,
                                        &ayas_core::Event::with_payload(
                                            "imeaction",
                                            ayas_core::EventPayload::Input {
                                                value: format!("{action:?}"),
                                            },
                                        ),
                                    );
                                }
                                log::info!("android_ime: action={action:?}");
                                host.dirty = true;
                            }
                            InputEvent::KeyEvent(key) => {
                                if let Some(event) = crate::ime::key_event(key) {
                                    if !host.dispatch_key(&event) {
                                        return android_activity::InputStatus::Unhandled;
                                    }
                                }
                            }
                            _ => {}
                        }
                        android_activity::InputStatus::Handled
                    }) {}
                }
            }
            PollEvent::Main(MainEvent::Pause) => {
                host.paused = true;
                log::info!("android_lifecycle: pause")
            }
            PollEvent::Main(MainEvent::Resume { .. }) => {
                host.paused = false;
                host.dirty = true;
                log::info!("android_lifecycle: resume")
            }
            PollEvent::Main(MainEvent::LowMemory) => log::info!("android_lifecycle: low_memory"),
            PollEvent::Main(MainEvent::Destroy) => {
                done = true;
                log::info!("android_lifecycle: destroy")
            }
            _ => {}
        });
        crate::host_actions::apply(
            &host.a11y_bridge,
            &mut host.focus,
            &mut host.app,
            &host.a11y,
            &mut host.dirty,
        );
        crate::host_actions::observe_ime_back(
            &host.platform,
            host.soft_input,
            &mut host.ime_observed,
            &mut host.focus,
            &mut host.app,
            &mut host.dirty,
        );
        host.sync_ime(&android);
        host.redraw()
    }
    Ok(())
}
