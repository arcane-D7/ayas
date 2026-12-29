# Sprint 60: P0 `ayas-gpu` text atlas, shadows, layers and images

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | GPU text, effects and layers |
| **Sprint Goal** | Glyph atlas + textured text pipeline (swash rasterizer from the scene FontCatalog), blurred shadow pipeline, cached offscreen layers, image blits from a texture store; Docker GPU tests with pixel proofs |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; architecture 4.11 |
| **Depends On** | Sprints 58 (FontCatalog/glyph ops), 59 (wgpu core) |
| **Status** | ✅ Complete, commit 1714271 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-60.json`. GPU tests in Docker:
`tools/m4-vm/m4-docker.sh sh -c 'cd /work/ayas && cargo test -p ayas-gpu --features gpu-tests -- --nocapture'`.

## Tickets

### S60-001: Glyph rasterizer, atlas and text pipeline

| Field | Value |
| --- | --- |
| **Ticket ID** | S60-001 |
| **Title** | `GlyphAtlas` (R8Unorm texture + shelf packer + LRU/clear on full), swash rasterization of glyph ids from scene FontCatalog, textured text pipeline with color and subpixel glyph offsets; `Op::TextRun` rendering; `RenderStats.text_glyphs` |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | Display list emits TextRun glyphs; GPU skips text today |
| **Status** | ✅ Complete, commit 1714271 |

#### Acceptance Criteria

- [x] `ayas-gpu` adds `swash = "0.2"` (inspect API; license passes deny). New `src/atlas.rs`: `GlyphKey { font_id: u32, glyph_id: u32, size_q: u32 }` (size quantized to 1/16 px), `GlyphEntry { uv: [f32;4], width, height, left, top, advance }`, `GlyphAtlas { size: 1024 default, texture/view, pixels, cache, packer }`; rasterize glyph from `FontCatalog` entry bytes (`FontRef::from_index(&data, 0)`, swash scale/raster into alpha bitmap); on atlas full clear and repack (document); tests for packer/cache key/size quantization pure logic (host).
- [x] Text pipeline (new WGSL or shared shader module): textured quad sampling atlas alpha * text color, alpha blending; vertex buffer built per glyph from `Op::TextRun` using glyph positions (parley baseline/line coordinates; inspect `GlyphPosition` semantics in ayas-scene/src/text.rs: glyph.x advance offset, glyph.y baseline offset relative to origin; rasterizer top/left offsets align via swash image placement; document baseline convention and test pixel placement within the text bbox). Missing font id or glyph fails gracefully: skip glyph and count `missing_glyphs` in `RenderStats`.
- [x] `Renderer::render` processes `Op::TextRun` in paint order relative to rect ops: split rect/text/shadow batches when op order switches (paint order preserved), upload atlas changes before pass or via texture write; `RenderStats` gains `text_glyphs`, `text_runs`, `missing_glyphs`.
- [x] Host unit tests: glyph quad math for a fake run, atlas packing across two glyphs, full-atlas reset, missing font counted. GPU tests (feature-gated) `crates/ayas-gpu/tests/text.rs`: render "Hello Ayas" (TextRun from a scene built with `build_scene`/layout+display using DejaVu) on white/black background: non-background pixels inside text bounds > threshold and no pixels outside bounds; rendering "Aa" twice reuses atlas (second render has zero new rasterizations if stats exposes it; or atlas entry count unchanged); missing font op renders background only and increments counter.

### S60-002: Shadows, cached layers and image blits

| Field | Value |
| --- | --- |
| **Ticket ID** | S60-002 |
| **Title** | Shadow pipeline (SDF soft blurred rounded rect), layer cache (offscreen texture per layer id keyed by content hash, composite quad, invalidation), image texture store + textured quad; stats + host unit tests + Docker pixel tests + checksum proof |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | Op::Shadow/Layer/Image skipped in sprint 59 |
| **Status** | ✅ Complete, commit 1714271 |

#### Acceptance Criteria

- [x] Shadow: `Op::Shadow { rect, radius, color, offset_x, offset_y, blur }` drawn before following ops using a rounded-rect SDF expanded by blur with soft falloff (smoothstep over blur distance, approximate Gaussian; document formula); color alpha honored; test: pixel at shadow center darker than background, far outside > blur+offset unchanged, soft edge intermediate value; shadows count in `RenderStats.shadows`.
- [x] Layers: `LayerCache` owned by `Renderer` (cleared when viewport size changes or `invalidate_all`): for each `Op::Layer { id, children }`, compute content hash (reuse `ayas_scene::DisplayList` stable hash over children + bounds), if cached entry with same hash and size exists, composite its texture into the parent pass (stats `layers_cached`), otherwise render children into an offscreen texture of layer bounds size (or viewport if bounds empty) with transparent clear, store, then composite (stats `layers_rendered`); nested layers allowed (recursion depth guard, e.g. 8); layer bounds translated; when child hash changes re-render. Docker test: render a layer twice -> second `layers_cached == 1`; mutate layer child -> `layers_rendered == 1` again and pixels reflect new color; nested layer composition pixels correct.
- [x] Images: `TextureStore` API `insert(&mut self, source: &str, width: u32, height: u32, rgba: Vec<u8>) -> Result<(), GpuError>` (validate length), lazily uploads to an `Rgba8UnormSrgb` texture with a `Bgra`? choose RGBA; `Renderer` accepts `&TextureStore` (or stores in renderer state) and renders `Op::Image { rect, source }` as textured quad with bilinear sampling + alpha blending; unknown source increments `skipped_images`/`missing_images` and is skipped; Docker test draws a 2x2 color quad (red/green/blue/white) scaled to 40x40 and checks sampled corner/center pixels; missing image counted and background preserved.
- [x] `RenderStats` extended (rects, batches, skipped, shadows, text_glyphs, text_runs, missing_glyphs, layers_rendered, layers_cached, images, missing_images) with Default/Default docs; existing sprint 59 tests updated. Add a deterministic FNV-1a checksum helper over RGBA bytes (`checksum_rgba(&[u8]) -> u64`) and print it in GPU tests for evidence (not necessarily asserted across drivers).
- [x] Host `cargo xtask ci --report /tmp/sprint-60-retry.json` passes (default tests: planner/atlas/layer hash/cache/store validation/checksum pure logic). Subagent runs Docker GPU tests and reports output including adapter + checksums. Files <=600 lines (split render modules: render.rs, text.rs, layer.rs, image.rs, shadow in shader). Docs on public items.

### S60-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S60-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-60.json`, records Docker GPU test output, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete, commit 1714271 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-60.json` exits 0 on the VM (12 gates).
- [x] Docker GPU tests pass; evidence recorded in close notes.
- [x] The report file is committed on `main`; `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(gpu): glyph atlas, shadows, layers and image blits (p0)

- S60-001: swash glyph atlas and text pipeline
- S60-002: shadows, cached layers, texture store and checksums
- S60-003: gate report artifacts/m4/sprint-60.json"
```
