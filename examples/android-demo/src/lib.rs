//! Android NativeActivity entry point for the Ayas demo.
#![allow(unsafe_code)]

mod app;
mod model;

pub use app::DemoApp;
pub use model::{DemoState, Item};

/// Android NativeActivity entry point.
#[cfg(target_os = "android")]
#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
pub extern "C" fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_tag("ayas")
            .with_max_level(log::LevelFilter::Info),
    );
    ayas_android::host::set_android_app(app);
    let mut theme = ayas_style::Theme::new();
    theme.insert("--color-primary", "#236b9a");
    if let Err(error) =
        ayas_android::run_with_options(DemoApp::default(), ayas_android::AndroidOptions { theme })
    {
        log::error!("android_demo: host_error={error}");
    }
}
