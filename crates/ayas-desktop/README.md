# ayas-desktop

Native Linux/Windows/macOS host built on winit 0.30 and wgpu 31. Use
`run_with_options(app, DesktopOptions { .. })`; implement `DesktopApp::render`
to return the root `ayas_core::Node` and handle typed input in `on_event`.
Window dimensions and pointer locations use logical pixels for scene layout and
input. Surface dimensions are physical pixels and resize with the OS scale factor.
IME committed strings are sent as `EventPayload::Input`. Physical key codes use
the debug spelling of winit's `KeyCode`; named logical keys use lowercase names.

Clipboard, notifications, and URL launching currently report `Unsupported` from
`DesktopPlatform`. Accessibility integration is scheduled separately. Default
host tests do not create a window. An Xvfb smoke binary is available with
`cargo run -p ayas-desktop --features window-tests --bin window_smoke`.
