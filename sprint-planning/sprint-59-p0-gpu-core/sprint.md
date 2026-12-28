# Sprint 59: P0 `ayas-gpu` wgpu core: context, rounded rectangles and readback

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | wgpu renderer foundation |
| **Sprint Goal** | New L1 crate `ayas-gpu` on wgpu 31: headless context (adapter/device/queue), offscreen RGBA target with readback, WGSL instanced rounded-rectangle pipeline with per-corner radii, fill and border, clip/scissor batches, display-list rendering for Rect ops; GPU integration tests behind `--features gpu-tests` verified in Docker |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; architecture 4.1/4.11 |
| **Depends On** | Sprints 56-58; VM Docker env |
| **Status** | ✅ Complete, commit bf0050c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-59.json`. GPU integration tests run separately in Docker:
`tools/m4-vm/m4-docker.sh cargo test -p ayas-gpu --features gpu-tests -- --nocapture`.

## Tickets

### S59-001: `ayas-gpu` crate, context, offscreen target and readback

| Field | Value |
| --- | --- |
| **Ticket ID** | S59-001 |
| **Title** | L1 crate `ayas-gpu` (wgpu 31, pollster, bytemuck): `GpuContext::headless()`, adapter/device selection, `GpuError`, offscreen RGBA8 sRGB texture + readback (row padding), pure unit tests; xtask layer map |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Native backend absent; wgpu 31.0.1 verified in Docker probe |
| **Status** | ✅ Complete, commit bf0050c |

#### Acceptance Criteria

- [x] `crates/ayas-gpu` L1 with deps `ayas-scene`, `ayas-platform`, `wgpu = "31"`, `pollster = "1"`, `bytemuck = "1"` (features derive/minimal; licenses pass deny); `xtask/src/deps.rs` layer entry L1 with dependency edges; crate README + docs; `#![forbid(unsafe_code)]` (bytemuck derives avoid unsafe code in our crate).
- [x] `GpuError` enum (Display + Error): NoAdapter(String), Device(String), Surface(String), Readback(String), Unsupported(String).
- [x] `GpuContext { pub adapter_info: AdapterInfo-ish fields (name, backend, device_type as strings or wgpu types), device: wgpu::Device, queue: wgpu::Queue, ... }`; `GpuContext::headless()` blocking (pollster) requests adapter without surface (Backends::all(), fallback allowed if needed with a clear error listing tried backends), requests device+queue with default limits and no device features beyond defaults; document it uses wgpu 31 API (`Instance::new`, `request_adapter` returns Result, `request_device` returns Result; check exact signatures in the crate source).
- [x] `OffscreenTarget::new(device, width, height)` creating `Rgba8UnormSrgb` texture (RENDER_ATTACHMENT | COPY_SRC) + view; `read_rgba(device, queue, &target) -> Result<Vec<u8>, GpuError>` copying texture to a padded buffer (bytes_per_row aligned to 256), mapping async with device.poll/PollType, returning tightly packed width*height*4 RGBA bytes (sRGB encoded) with correct row stripping; handle zero-size gracefully (error).
- [x] Host unit tests (default features, no device): error Display, pixel row stripping helper for padded buffers, NDC/rect-to-vertices math helpers, adapter option builder; the crate must compile on host without Vulkan (wgpu compiles; no device created in tests).

### S59-002: WGSL rounded-rect renderer, clip batches and display list path

| Field | Value |
| --- | --- |
| **Ticket ID** | S59-002 |
| **Title** | `Renderer`: instanced rounded-rect pipeline (per-corner radii SDF, fill, border ring), scissor clip batching, `plan_batches` pure planner, render DisplayList Rect/Clip/Layer ops, headless render API; GPU tests in Docker |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | Architecture 4.11 display list -> GPU |
| **Status** | ✅ Complete, commit bf0050c |

#### Acceptance Criteria

- [x] `crates/ayas-gpu/src/shader.wgsl` (or inline `concat!`/include_str): instanced rectangle vertex shader (rect corners + local coords, viewport size uniform) and fragment shader computing a rounded-box SDF with per-corner radii (pick radius by corner quadrant), antialiased edge (`fwidth` or smoothstep ~1px), fill color, optional border: `GpuInstance { rect, color, radius: [f32;4], border_width: f32, border_color: Color }`; colors converted from `ayas_style::native::Color` sRGB bytes to linear f32 in Rust before upload so the sRGB target encodes back to the same bytes (document; expected readback tolerance ±2 per channel). If scene Rect ops carry no border, keep border fields in the instance ready for future ops (border=0 default) and expose a helper `Instance::from_rect`.
- [x] `Renderer::new(&GpuContext)` builds pipeline, uniform bind group (viewport size), instance buffer sized dynamically; `plan_batches(&DisplayList, viewport: Rect) -> Vec<DrawBatch { scissor: Option<Rect>, instances: Vec<Instance>, skips: Vec<SkipReason>? }>` pure planner: walks ops in paint order, flattens `Layer` children (no layer caching yet), `Clip { rect, children }` intersects the active clip rect and sets scissor for child batches; `Rect` -> instance; `Shadow`/`Text`/`TextRun`/`Image` are skipped in this sprint and counted (documented; text arrives sprint 60); empty batches omitted; scissor clamped to viewport; tests for nested clips intersection, layer flattening, skipping count, order preserved.
- [x] `Renderer::render(ctx: &GpuContext, target_view: &TextureView, width, height, clear: Color, list: &DisplayList) -> Result<RenderStats, GpuError>`: single render pass with clear color (converted to linear? clear color in wgpu expects linear for sRGB target? wgpu clear color is in the texture's format: specify sRGB values or linear conversion; ensure readback matches expected background bytes; document tested behavior), upload instances, set scissor per batch, draw instanced; `RenderStats { rects, batches, skipped }`. Provide `render_to_rgba(ctx, width, height, clear, list) -> Result<(Vec<u8>, RenderStats), GpuError>` using OffscreenTarget + readback.
- [x] GPU integration tests `crates/ayas-gpu/tests/headless.rs` gated `#![cfg(feature = "gpu-tests")]` with `required-features` in Cargo.toml `[[test]]` entry: headless context creation succeeds on llvmpipe (print adapter info); render solid red rect on black -> center pixels red within tolerance, outside black; rounded rect with radius half the size -> corner pixel stays background, center filled; border ring -> edge pixel border color, inner pixel fill color; nested clip -> clipped region keeps background while unclipped sibling draws; alpha blending (semi-transparent rect over background) approximate expected blend if blending enabled (add alpha blending to pipeline; test tolerance ±3). Tests must not silently pass without a device: context creation error fails the test with the adapter error.
- [x] Host `cargo xtask ci` does NOT enable `gpu-tests`; default tests cover pure planner/instance math. Full host gate `cargo xtask ci --report /tmp/sprint-59-retry.json` passes 12 gates. Subagent runs the Docker GPU test command in `tools/m4-vm/m4-docker.sh` (note: it stages the current workspace via tar; cargo inside container may need network/cache — report the exact command and output). If Docker test fails for an environment reason, report exact error.
- [x] Files <=600 lines (split shader/pipeline/plan); docs on public items.

### S59-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S59-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-59.json`, records Docker GPU test evidence, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete, commit bf0050c |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-59.json` exits 0 on the VM (12 gates).
- [x] Docker GPU tests pass with real output captured in the close notes.
- [x] The report file is committed on `main`; `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(gpu): wgpu 31 headless context and rounded-rect renderer (p0)

- S59-001: ayas-gpu context, offscreen target and readback
- S59-002: WGSL rounded rects, clip batches and display list path
- S59-003: gate report artifacts/m4/sprint-59.json"
```
