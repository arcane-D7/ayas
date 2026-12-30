# Sprint 69: P0 Damage rendering substrate and scene layers

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Damage rendering substrate and scene layers |
| **Sprint Goal** | Make the scene emit `Layer` operations for scroll/clip containers, and give `ayas-gpu` the primitives for incremental frames: a persistent frame texture, scissored damaged rendering with partial clear, a full-screen blit to a surface, and stats counters, proven in Docker GPU tests |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (item 5: damage diff and layers never used) |
| **Depends On** | Sprints 66, 67 |
| **Status** | ✅ Complete, commit 595ff0c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-69.json`. GPU tests in Docker:
`tools/m4-vm/m4-docker.sh sh -c 'cd /work/ayas && cargo test -p ayas-gpu --features gpu-tests -- --nocapture'`.

## Tickets

### S69-001: Scene emits Layer ops for scroll containers

| Field | Value |
| --- | --- |
| **Ticket ID** | S69-001 |
| **Title** | Paint scroll/clip containers as `Op::Layer { id, children }` with deterministic ids so the GPU layer cache is exercised by real scenes; tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | S |
| **Source Finding** | Audit item 5 (Layer never emitted by the scene) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-scene/src/layout.rs` painting: a node with `overflow_y == Scroll` that clips children wraps its clipped children in `Op::Layer { id, children: vec![Op::Clip { rect, children }] }` where `id` is derived deterministically from the node's `SceneNodeId` (e.g. `0x4c41_5900_0000_0000 | u64::from(node.id.0)`; document the tag) and the layer id is stable across rebuilds of the same tree and distinct for distinct nodes. Nodes without clipping keep the existing flat painting.
- [x] Painting order is unchanged: layer at the same position in the list where the clip was; the container box itself stays outside the layer.
- [x] Tests in `ayas-scene`: rebuilding the same tree produces the same layer id and identical ops (stable hash equal); two scroll containers produce different ids; changing a child inside the layer changes the display-list hash while the layer id stays the same; the layer's bounds equal the clip rect (so `diff` reports the container area when scrolled content changes).
- [x] Existing scene tests updated if they inspect ops inside scroll containers; `cargo test -p ayas-scene` passes; clippy clean.

### S69-002: Persistent frame, damaged rendering and blit in ayas-gpu

| Field | Value |
| --- | --- |
| **Ticket ID** | S69-002 |
| **Title** | `ayas-gpu`: format-aware persistent frame target, `Renderer::render_damage` (per-rect scissor + partial clear, LoadOp::Load), `Renderer::blit_frame` full-screen sampler to the surface format, `RenderStats { damage_rects, full_redraw }`; Docker GPU tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Source Finding** | Audit item 5 (damage diff never consumed by the renderer) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New `ayas-gpu` public type (e.g. `FrameTarget`) holding a persistent texture + view with `RENDER_ATTACHMENT | COPY_SRC | TEXTURE_BINDING`, created for the renderer's target format (the `Renderer::with_format` format, e.g. `Bgra8UnormSrgb` on Xvfb, `Rgba8UnormSrgb` headless) and recreated on size change; readback helper for tests (`read_rgba`) works for both formats (convert BGRA to RGBA on readback if needed, document).
- [x] `Renderer::render_damage(ctx, frame_view, width, height, clear, list, catalog, textures, rects: &[Rect]) -> Result<RenderStats, GpuError>`: renders with `LoadOp::Load`; for each damage rect clipped to the viewport and rounded to pixels (skip empty): set the scissor to that rect, paint `clear` over it with the rect pipeline, then draw the display list batches restricted by the same scissor (all op types: rects, shadows, text, images, layers). `render_frame` keeps its current behaviour (LoadOp::Clear, full viewport) and existing tests pass unchanged.
- [x] `Renderer::blit_frame(ctx, target_view, width, height, frame_view, frame_format)`: full-screen textured quad (new WGSL shader or reuse an existing pipeline if suitable) sampling the frame texture into the surface view (LoadOp::DontCare/Clear), format-aware (pipeline cached per target format); nearest/no filtering issue for 1:1 blit. Unit/Docker test: render a list into a `FrameTarget`, blit into an offscreen target of the surface format, read RGBA, checksum equals direct `render_frame_to_rgba` checksum for the same list.
- [x] `RenderStats` gains `damage_rects: usize` (number of scissored rects painted; 0 when nothing repainted) and `full_redraw: bool` (true for `render_frame` / full fallback); all existing constructions/assertions updated, defaults zero/false. Existing fields keep their meaning; layers cache stats must still be accurate across damaged frames.
- [x] Docker GPU tests (`crates/ayas-gpu/tests/` feature `gpu-tests`): (a) full render list A into a FrameTarget; mutate one rect; compute `ayas_scene::diff`; `render_damage` into the same FrameTarget; read RGBA and compare checksum with a fresh full render of list B into another target (must be equal, including the cleared area where an op was removed); (b) `render_damage` with an empty rect list changes no pixels and reports `damage_rects == 0`; (c) a layer rendered twice with unchanged content reports `layers_cached >= 1` and `layers_rendered == 0` on the second frame, and changing layer content renders it again (extend `tests/layers.rs`); (d) `blit_frame` equivalence test above.
- [x] Host tests still compile (`RenderStats` literal usages fixed); `cargo test -p ayas-gpu` (host, no feature) passes; clippy clean; files <= 600 lines (split `render/` modules as needed).

### S69-003: Gate green, GPU Docker tests, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S69-003 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-69.json`), GPU Docker tests, records evidence, commits and records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-69.json` exits 0 (12 gates).
- [x] Docker `cargo test -p ayas-gpu --features gpu-tests -- --nocapture` exits 0; record the checksum equivalence and layer cache lines; window_smoke and notes_smoke still exit 0.
- [x] Report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(gpu): damaged frame rendering, frame blit and scene layers (p0)

- S69-001: scene emits Layer ops for scroll containers
- S69-002: persistent frame, render_damage, blit_frame and stats
- S69-003: gate report artifacts/m4/sprint-69.json"
```
