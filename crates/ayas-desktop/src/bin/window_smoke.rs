//! Opens a small Xvfb-compatible window and exits after two presented frames.

use ayas_core::Node;
use ayas_desktop::{DesktopOptions, run_with_options};

struct Smoke;

impl ayas_desktop::DesktopApp for Smoke {
    fn render(&mut self) -> Node {
        Node::element("main")
            .attr_text("class", "p-8")
            .child("Ayas desktop smoke")
            .build()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_with_options(
        Smoke,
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
