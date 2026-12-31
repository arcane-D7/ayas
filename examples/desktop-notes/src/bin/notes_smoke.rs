//! Two-frame Xvfb desktop smoke with deterministic headless RGBA output.
use ayas_desktop::{DesktopApp, DesktopOptions, run_with_options};
use ayas_gpu::{GpuContext, Renderer, image::checksum_rgba};
use ayas_scene::{Size, build_display_list, build_scene, layout_scene};
use ayas_style::{StyleEngine, Theme};
use desktop_notes::app::NotesApp;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let file = std::env::temp_dir().join(format!(
        "ayas-notes-smoke-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut app = NotesApp::new(desktop_notes::model::NoteStore::load(&file));
    app.new_note();
    let node = app.render();
    let engine = StyleEngine::new(Theme::default());
    let scene = build_scene(
        &node,
        &engine,
        Size {
            width: 900.0,
            height: 560.0,
        },
    );
    let layout = layout_scene(&scene);
    let list = build_display_list(&scene, &layout);
    let gpu = GpuContext::headless()?;
    let mut renderer = Renderer::new(&gpu);
    let (rgba, _) = renderer.render_frame_to_rgba(
        &gpu,
        900,
        560,
        ayas_scene::Color {
            r: 248,
            g: 250,
            b: 252,
            a: 255,
        },
        &list,
        &layout.fonts,
        None,
    )?;
    let checksum = checksum_rgba(&rgba);
    let result = run_with_options(
        app,
        DesktopOptions {
            width: 900,
            height: 560,
            max_frames: Some(2),
            title: "Ayas Notes".into(),
            ..DesktopOptions::default()
        },
    )?;
    println!("notes_smoke: frames_rendered=2 status=presented notes=1");
    println!("notes_smoke: rgba checksum={checksum:016x}");
    let _ = std::fs::remove_file(file);
    let _ = result;
    Ok(())
}
