//! Runnable native notes application.

use ayas_desktop::{DesktopOptions, run_with_options};
use desktop_notes::app::NotesApp;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_with_options(
        NotesApp::from_environment(),
        DesktopOptions {
            title: "Ayas Notes".into(),
            width: 900,
            height: 560,
            ..DesktopOptions::default()
        },
    )?;
    Ok(())
}
