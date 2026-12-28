# ayas-gpu

`ayas-gpu` provides the wgpu 31 headless context, RGBA8 sRGB offscreen target,
rounded-rectangle pipeline, and display-list rendering used by Ayas native hosts.

The default feature set creates no GPU resources in unit tests. Run device-backed
pixel tests with `cargo test -p ayas-gpu --features gpu-tests -- --nocapture` in an
environment with Vulkan or another wgpu backend. Sprint 59 renders rectangle fill,
per-corner rounded edges, nested rectangular clips, and alpha blending. Text,
shadows, and images are counted as skipped until later pipelines.

Colors enter as sRGBA bytes and are converted to linear light before shader output.
The `Rgba8UnormSrgb` attachment encodes them back to sRGB on write. Clear values
are explicitly converted the same way. Readback returns tightly packed, sRGB-coded
RGBA bytes after removing wgpu's 256-byte row padding.
