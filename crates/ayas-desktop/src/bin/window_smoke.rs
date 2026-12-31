//! Opens a small Xvfb-compatible window and exits after two presented frames.

use ayas_core::Node;
use ayas_desktop::{DesktopOptions, DesktopPlatformApp, run_with_options};

struct Smoke {
    frame: usize,
}

impl ayas_desktop::DesktopApp for Smoke {
    fn on_frame_stats(&mut self, stats: &ayas_gpu::RenderStats) {
        self.frame += 1;
        println!(
            "window_smoke: stats frame={} full_redraw={} damage_rects={} layers_cached={} layers_rendered={}",
            self.frame,
            stats.full_redraw,
            stats.damage_rects,
            stats.layers_cached,
            stats.layers_rendered
        );
    }

    fn render(&mut self) -> Node {
        Node::element("main")
            .attr_text("class", "p-8")
            .child("Ayas desktop smoke")
            .build()
    }
}

impl DesktopPlatformApp for Smoke {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_with_options(
        Smoke { frame: 0 },
        DesktopOptions {
            title: "Ayas window smoke".into(),
            width: 320,
            height: 240,
            resizable: false,
            max_frames: Some(2),
        },
    )?;
    println!("window_smoke: frames_rendered=2 status=presented");
    Ok(())
}
