//! Winit application lifecycle and scene redraw implementation.

use std::{error::Error, fmt, sync::Arc};

use ayas_gpu::{GpuError, Renderer, SurfaceContext};
use ayas_scene::{Size, build_display_list, layout_scene};
use ayas_style::{StyleEngine, Theme};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowAttributes},
};

use crate::{DesktopApp, input::InputMapper};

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
pub struct Desktop<A: DesktopApp> {
    app: A,
    options: DesktopOptions,
    window: Option<Arc<Window>>,
    surface: Option<SurfaceContext>,
    renderer: Option<Renderer>,
    input: InputMapper,
    error: Option<DesktopError>,
    frames: u32,
}

impl<A: DesktopApp> Desktop<A> {
    /// Creates a host that can be run with a winit event loop.
    pub fn new(app: A, options: DesktopOptions) -> Self {
        Self {
            app,
            options,
            window: None,
            surface: None,
            renderer: None,
            input: InputMapper::default(),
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
            .with_resizable(self.options.resizable);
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
        self.surface = Some(surface);
        self.window = Some(window);
        Ok(())
    }

    fn frame_limit_reached(&self) -> bool {
        self.options
            .max_frames
            .is_some_and(|limit| self.frames >= limit)
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let (Some(surface), Some(renderer)) = (&mut self.surface, &mut self.renderer) else {
            return;
        };
        let size = window.inner_size();
        let scale = window.scale_factor();
        let logical = Size {
            width: size.width as f32 / scale as f32,
            height: size.height as f32 / scale as f32,
        };
        let node = self.app.render();
        let engine = StyleEngine::new(Theme::default());
        let scene = ayas_scene::build_scene(&node, &engine, logical);
        let layout = layout_scene(&scene);
        let list = build_display_list(&scene, &layout);
        match surface.acquire() {
            Ok(frame) => {
                let result = renderer.render_frame(
                    &surface.gpu,
                    &frame.view,
                    size.width.max(1),
                    size.height.max(1),
                    ayas_scene::Color {
                        r: 0,
                        g: 0,
                        b: 0,
                        a: 255,
                    },
                    &list,
                    &layout.fonts,
                    None,
                );
                frame.present();
                self.frames = self.frames.saturating_add(1);
                if self.frame_limit_reached() {
                    event_loop.exit();
                }
                if let Err(error) = result {
                    self.error = Some(error.into());
                    event_loop.exit();
                } else if self.options.max_frames.is_some() && !self.frame_limit_reached() {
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
}

impl<A: DesktopApp> ApplicationHandler for Desktop<A> {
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
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(surface) = &mut self.surface {
                    surface.resize(size.width, size.height);
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(window) = &self.window {
                    let size = window.inner_size();
                    if let Some(surface) = &mut self.surface {
                        surface.resize(size.width, size.height);
                    }
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            other => {
                if let Some(event) = self.input.map(&other) {
                    self.app.on_event(&event);
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
        }
    }
}

/// Runs an app using default desktop options.
pub fn run<A: DesktopApp>(title: &str, app: A) -> Result<(), DesktopError> {
    run_with_options(
        app,
        DesktopOptions {
            title: title.into(),
            ..DesktopOptions::default()
        },
    )
}

/// Runs an app until its window is closed or a host error occurs.
pub fn run_with_options<A: DesktopApp>(
    app: A,
    options: DesktopOptions,
) -> Result<(), DesktopError> {
    let event_loop = EventLoop::new().map_err(|error| DesktopError::Window(error.to_string()))?;
    let mut desktop = Desktop::new(app, options);
    event_loop
        .run_app(&mut desktop)
        .map_err(|error| DesktopError::Window(error.to_string()))?;
    desktop.error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options_have_reasonable_defaults() {
        let options = DesktopOptions::default();
        assert_eq!((options.width, options.height), (800, 600));
        assert!(options.resizable);
    }
}
