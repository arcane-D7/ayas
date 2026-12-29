# Sprint 61: P0 `ayas-desktop` winit host and input

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Desktop window host |
| **Sprint Goal** | New L3 crate `ayas-desktop` on winit 0.30: window + wgpu surface via an `ayas-gpu` surface context, redraw loop rendering scene display lists, DPI/resize handling, winit events mapped to `ayas_core::Event` payloads, `DesktopApp` trait; Xvfb window smoke binary verified in Docker |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; PRD FR-P2; architecture 4.1/4.11 |
| **Depends On** | Sprints 51 (EventPayload), 57-60 (scene + gpu); VM Docker env |
| **Status** | ✅ Complete, commit 9960807 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-61.json`. Window smoke in Docker:
`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p ayas-desktop --features window-tests --bin window_smoke'`.

## Tickets

### S61-001: `ayas-gpu` surface context and `ayas-desktop` crate skeleton

| Field | Value |
| --- | --- |
| **Ticket ID** | S61-001 |
| **Title** | `ayas-gpu::surface::SurfaceContext` (create wgpu surface from a window handle, adapter compatible with surface, device/queue/config/format, resize, acquire frame, Lost/Outdated reconfigure); new L3 crate `ayas-desktop` with winit 0.30, xtask layer map, `DesktopError` |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Sprint 59 context is headless-only; desktop host needs a surface |
| **Status** | ✅ Complete, commit 9960807 |

#### Acceptance Criteria

- [x] `ayas-gpu` gains `src/surface.rs`: `SurfaceError`/reuse `GpuError`; `SurfaceContext::new(window: Arc<W>) -> Result<Self, GpuError>` generic over raw-window-handle (winit 0.30 rwh_06 implements HasWindowHandle + HasDisplayHandle; wgpu 31 `Instance::create_surface` accepts Arc<W> where W: WindowHandle + Send + Sync + 'static? inspect wgpu 31 API and add `raw-window-handle = "0.6"` only if needed); picks adapter compatible with surface (`request_adapter(..., compatible_surface: Some(&surface))`), device/queue, surface capabilities (pick `Rgba8UnormSrgb` or first sRGB format; present mode Fifo), default config = window inner size (min 1x1, max texture dimension clamp), `resize(width, height)` reconfigures; `acquire() -> Result<SurfaceFrame, GpuError>` handling Timeout/Outdated/Lost (Lost/Outdated reconfigure and return retryable error; surface error variants in wgpu 31 inspect); exposes `device`, `queue`, `format`, `size`, `adapter_info`; docs; host compile test (type exists) without opening a window.
- [x] `crates/ayas-desktop` L3 in workspace and `xtask/src/deps.rs`: deps `ayas-gpu`, `ayas-platform`, `ayas-scene`, `winit = "0.30"` (features default x11+wayland+wayland-dlopen; check host compile/link without X11 dev libs — winit x11-dl/wayland-dlopen should not need system libs; if host build fails, reduce features to x11 only or cfg-gate; report), zero unsafe in our crate; README + docs; `DesktopError` (Display + Error wrapping wgpu/winit/event-loop errors).
- [x] Host `cargo check -p ayas-desktop` and full host gate compile (default tests do not open a window or require a display).

### S61-002: Desktop host loop, event mapping, DPI and `DesktopApp`

| Field | Value |
| --- | --- |
| **Ticket ID** | S61-002 |
| **Title** | winit 0.30 `ApplicationHandler` host: `DesktopApp` trait (`render(&mut self) -> Node`, `on_event(&mut self, &Event)`), hit-tested event dispatch, winit events -> `EventPayload` mapping, redraw loop rendering nodes through scene + Renderer, resize/scale factor, close/redraw control; pure mapping tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | PRD FR-P2, FR-P4; desktop host absent |
| **Status** | ✅ Complete, commit 9960807 |

#### Acceptance Criteria

- [x] Public API: `pub trait DesktopApp: 'static { fn render(&mut self) -> Node; fn on_event(&mut self, _event: &ayas_core::Event) {} }` (document that render is called on start, after each event batch and on redraw; state lives in the app with `ayas_reactive`/`ayas_fiber` signals or plain fields); `pub struct Desktop { ... }` or `pub fn run<A: DesktopApp>(title: &str, app: A) -> Result<(), DesktopError>` with `DesktopOptions { title, width, height, resizable }` + `run_with_options`; `DesktopPlatform` implements `ayas_platform::Platform` (name "desktop", capabilities pointer/keyboard/notifications/ime flags as supported, clipboard via winit clipboard? winit 0.30 has no clipboard; return Unsupported for clipboard/notify/open_url with documented future work, raw_handle returns None).
- [x] Event mapping module `src/input.rs` (pure, host-testable): winit `WindowEvent` -> `ayas_core::Event`: CursorMoved -> kind "pointermove" payload Pointer{x logical px, y, button -1}; MouseInput pressed/released -> "pointerdown"/"pointerup" with last cursor position and button 0 left / 1 right / 2 middle; KeyboardInput pressed/released -> "keydown"/"keyup" payload Key { key from logical_key/Key::Character/Key::Named names, code = "", repeat, modifiers from tracked ModifiersState }; Ime::Commit(text) -> "input" payload Input{value:text} (or Composition? choose Input so text fields get text; document); Focused(bool) -> "focus" payload Focus{focused}; CursorLeft -> pointermove outside? optional; ModifiersChanged tracked. Provide `InputMapper { cursor: (f64,f64), modifiers: ModifiersState }` with `map(&mut self, event: &WindowEvent) -> Option<Event>` and unit tests constructing winit events (KeyboardInput/CursorMoved/MouseInput/Ime/Focused structs are public; build with WindowId::dummy? check winit API; if WindowId cannot be constructed, abstract a small `InputEvent` enum or test helper). Scale factor: physical/logical conversion documented (Event pointer coords in physical pixels or logical? use logical CSS-like px to match layout units: scene uses logical px; window inner size converted to logical via scale_factor; surface size physical = logical*scale; document).
- [x] Host loop: winit `ApplicationHandler` with `resumed` creating `Arc<Window>` + `SurfaceContext` + `Renderer` + `StyleEngine` from a default theme (text engine from ayas-scene) and building scene/layout/display list from `app.render()`; redraw via `Window::request_redraw` on events/expose; render display list through `Renderer::render_frame` (needs `&mut Renderer`, FontCatalog, textures); present; handle Resized (surface.resize + request redraw), ScaleFactorChanged, CloseRequested/escape? (exit on CloseRequested; optional Escape close behind option), RedrawRequested re-renders current display list (cache current node/display list; rebuild when dirty); focus/keyboard/pointer events map and call `app.on_event`, mark dirty + request redraw; error handling (surface Lost/Outdated -> reconfigure; other errors -> return Err after logging); Linux X11 under Xvfb and Wayland supported by winit default; document.
- [x] Tests (host, pure): input mapper tests for cursor/mouse/keyboard/IME/focus/modifiers, logical-to-physical scaling helper, DesktopOptions defaults, platform capabilities. A feature `window-tests = []` gates `[[bin]] window_smoke` (required-features) that opens a 320x240 window, renders a trivial display list (blue background + red rounded rect, or an app returning an rsx! node with classes `bg-primary p-4` etc) for at least 2 frames using the desktop host, prints adapter + frames rendered + a pixel checksum/status line, then exits 0 automatically (timer ~500ms or after 2 redraws). Host gate does NOT build/run window_smoke by default? (required-features ensures cargo test/workspace --all-targets behavior: check cargo xtask ci CLIPPY uses --all-targets which ignores required-features bins unless feature enabled; fine).
- [x] Subagent runs host gate `cargo xtask ci --report /tmp/sprint-61-retry.json` (12 gates; fix any winit host compile issues) and Docker window smoke:
  `tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p ayas-desktop --features window-tests --bin window_smoke'`
  (this compiles winit/wgpu in Docker ~minutes; report full stdout/stderr, adapter line, frames rendered, exit code; if X11/Vulkan surface fails under Xvfb, try `WGPU_BACKEND=vulkan`, `WINIT_UNIX_BACKEND=x11`, and report exact error; if software Vulkan cannot present on Xvfb, check wgpu GL backend with LIBGL_ALWAYS_SOFTWARE=1 and document). Files <=600 lines (split host.rs/input.rs/surface.rs); docs on public items.

### S61-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S61-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-61.json`, records Docker window smoke output, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete, commit 9960807 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-61.json` exits 0 on the VM (12 gates).
- [x] Docker window smoke passes with real output captured.
- [x] The report file is committed on `main`; `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(desktop): winit 0.30 host, wgpu surface and event mapping (p0)

- S61-001: ayas-gpu surface context and ayas-desktop crate
- S61-002: desktop host loop, input mapping and Xvfb window smoke
- S61-003: gate report artifacts/m4/sprint-61.json"
```
