//! NativeActivity lifecycle, input, focus, and damage-aware rendering.
#![allow(unsafe_code)]
use crate::touch::{TouchAction, click_target, density_scale, map_touch};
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
use raw_window_handle::{AndroidDisplayHandle, DisplayHandle, HasDisplayHandle};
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
}
impl fmt::Display for AndroidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gpu(e) => write!(f, "{e}"),
        }
    }
}
impl Error for AndroidError {}
impl From<GpuError> for AndroidError {
    fn from(e: GpuError) -> Self {
        Self::Gpu(e)
    }
}
struct Window(Arc<ndk::native_window::NativeWindow>);
impl raw_window_handle::HasWindowHandle for Window {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        self.0.window_handle()
    }
}
impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, raw_window_handle::HandleError> {
        let h = AndroidDisplayHandle::new(); // SAFETY: AndroidDisplayHandle is valid and owns no borrowed data.
        Ok(unsafe { DisplayHandle::borrow_raw(h.into()) })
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
}
impl<A: NativeApp> Host<A> {
    fn new(app: A, options: AndroidOptions, dpi: Option<u32>) -> Self {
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
        let list = build_display_list(&scene, &layout);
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
pub fn run<A: NativeApp>(app: A) -> Result<(), AndroidError> {
    run_with_options(app, AndroidOptions::default())
}
/// Runs an app until NativeActivity destruction.
#[allow(clippy::too_many_lines, clippy::collapsible_if)]
pub fn run_with_options<A: NativeApp>(app: A, options: AndroidOptions) -> Result<(), AndroidError> {
    let Some(android) = HANDLE.with(|h| h.borrow().clone()) else {
        log::error!("android_lifecycle: missing_activity_handle");
        return Ok(());
    };
    let mut host = Host::new(app, options, android.config().density());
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
            PollEvent::Main(MainEvent::ConfigChanged { .. }) => {
                let dpi = android.config().density();
                host.scale = density_scale(dpi);
                host.dirty = true;
                log::info!(
                    "android_lifecycle: config_changed dpi={dpi:?} scale={}",
                    host.scale
                )
            }
            PollEvent::Main(MainEvent::InputAvailable) => {
                if let Ok(mut iter) = android.input_events_iter() {
                    while iter.next(|event| {
                        if let InputEvent::MotionEvent(m) = event {
                            if m.pointer_count() > 0 {
                                let p = m
                                    .pointer_at_index(m.pointer_index().min(m.pointer_count() - 1));
                                let a = match m.action() {
                                    MotionAction::Down => Some(TouchAction::Down),
                                    MotionAction::Move => Some(TouchAction::Move),
                                    MotionAction::Up => Some(TouchAction::Up),
                                    MotionAction::Cancel => Some(TouchAction::Cancel),
                                    _ => None,
                                };
                                if let Some(a) = a {
                                    host.touch(a, p.x(), p.y())
                                }
                            }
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
        host.redraw()
    }
    Ok(())
}
