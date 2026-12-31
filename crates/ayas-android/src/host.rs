//! NativeActivity event loop and two-frame Vulkan scene smoke test.

#![allow(unsafe_code)]

use std::sync::Arc;

use android_activity::{AndroidApp, MainEvent, PollEvent};
use ayas_scene::{Size, build_display_list, build_scene, layout_scene};
use ayas_style::{StyleEngine, Theme};
use raw_window_handle::{AndroidDisplayHandle, DisplayHandle, HasDisplayHandle};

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
        let handle = AndroidDisplayHandle::new();
        // SAFETY: AndroidDisplayHandle contains no borrowed data and is valid for this platform.
        Ok(unsafe { DisplayHandle::borrow_raw(handle.into()) })
    }
}

/// NativeActivity entry point invoked by android-activity.
#[allow(clippy::too_many_lines, clippy::cognitive_complexity)]
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_tag("ayas")
            .with_max_level(log::LevelFilter::Info),
    );
    let mut destroyed = false;
    let mut presented = false;
    while !destroyed {
        app.poll_events(None, |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. }) if !presented => {
                let Some(window) = app.native_window() else {
                    return;
                };
                match ayas_gpu::SurfaceContext::new(Arc::new(Window(Arc::new(window)))) {
                    Ok(mut surface) => {
                        let info = &surface.gpu.adapter_info;
                        log::info!(
                            "android_adapter: name={} backend={:?} device_type={:?}",
                            info.name,
                            info.backend,
                            info.device_type
                        );
                        let node = ayas_core::Node::element("main")
                            .attr_text("class", "bg-primary p-8 text-white text-3xl")
                            .child("Ayas Android")
                            .build();
                        let mut theme = Theme::new();
                        theme.insert("--color-primary", "#236b9a");
                        let style = StyleEngine::new(theme);
                        let scene = build_scene(
                            &node,
                            &style,
                            Size {
                                width: 720.0,
                                height: 1280.0,
                            },
                        );
                        let layout = layout_scene(&scene);
                        log::info!(
                            "android_scene: font_catalog_entries={}",
                            layout.fonts.fonts.len()
                        );
                        let display = build_display_list(&scene, &layout);
                        let (width, height) = (720, 1280);
                        surface.resize(width, height);
                        let mut renderer =
                            ayas_gpu::Renderer::with_format(&surface.gpu, surface.format());
                        let mut count = 0;
                        while count < 2 {
                            match surface.acquire() {
                                Ok(frame) => {
                                    match renderer.render_frame(
                                        &surface.gpu,
                                        &frame.view,
                                        width,
                                        height,
                                        ayas_scene::Color {
                                            r: 12,
                                            g: 24,
                                            b: 42,
                                            a: 255,
                                        },
                                        &display,
                                        &layout.fonts,
                                        None,
                                    ) {
                                        Ok(_) => {
                                            frame.present();
                                            count += 1;
                                        }
                                        Err(error) => {
                                            log::error!("android_smoke: render_error={error}");
                                            break;
                                        }
                                    }
                                }
                                Err(error) => {
                                    log::error!("android_smoke: surface_error={error}");
                                    break;
                                }
                            }
                        }
                        if count == 2 {
                            log::info!("android_smoke: frames_rendered=2 status=presented");
                            presented = true;
                        }
                    }
                    Err(error) => log::error!("android_smoke: surface_error={error}"),
                }
            }
            PollEvent::Main(MainEvent::Destroy) => destroyed = true,
            _ => {}
        });
    }
}
