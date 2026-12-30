# Sprint 70: P0 Host damage-driven redraw

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Host damage-driven redraw |
| **Sprint Goal** | Connect the desktop host to the damage substrate: persistent frame target, `diff_in` between consecutive display lists, damaged rendering into the frame, blit to the surface every redraw (unchanged frames present cached pixels), and per-frame stats delivered to the app and printed by the smokes |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (item 5: host rebuilds and full-renders every event) |
| **Depends On** | Sprint 69 |
| **Status** | ✅ Complete, commit 73e263e |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-70.json`. Docker: window_smoke and notes_smoke.

## Tickets

### S70-001: Host persistent frame and damage pipeline

| Field | Value |
| --- | --- |
| **Ticket ID** | S70-001 |
| **Title** | Host keeps the previous display list and a persistent `FrameTarget`; computes `diff_in`, renders damaged or full into the frame, blits to the surface each redraw; `DesktopApp::on_frame_stats(&RenderStats)` |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Source Finding** | Audit item 5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `DesktopApp` gains `fn on_frame_stats(&mut self, _stats: &ayas_gpu::RenderStats) {}` (documented), called once per presented frame with the stats of the work that produced it (for cached presentations: `damage_rects = 0`, `full_redraw = false`, layer counters as reported or zero, document).
- [x] Host state: `last_list: Option<DisplayList>`, `frame: Option<FrameTarget>`, `frame_size: (u32, u32)` (invalidated on resize / scale change). The frame target uses the renderer/surface target format and is recreated when the physical size changes.
- [x] Redraw flow after building the list (with decorations and focus ring): determine damage. First frame, resized frame, or `last_list.is_none()`: full render (`Renderer::render_frame` into the frame target, `full_redraw = true`). Otherwise `let damage = diff_in(prev, &list, Rect { x: 0.0, y: 0.0, width: logical.width, height: logical.height })`: if `damage.is_empty()` skip GPU rendering entirely; if `damage.full` render full; else scale the logical damage rects by the window scale factor (ceil to pixels, clamp to the surface, drop empty) and call `render_damage` into the frame target. Then always `blit_frame` the frame target into the acquired surface view and present, so every redraw still presents a frame (smokes with `max_frames = Some(2)` keep `frames_rendered=2`). Store the new list as `last_list` after a successful render path.
- [x] Errors from `render_damage`/`blit_frame`/`FrameTarget` creation map to `DesktopError` like the existing GPU errors; a `reconfigured` surface error still retries next redraw (existing behaviour).
- [x] Pure helpers extracted and unit-tested: `scale_damage_rects(rects: &[Rect], scale: f32, width: u32, height: u32) -> Vec<Rect>` (ceil, clamp, drop empty, dedupe optional) and the empty/full decision function. Host tests do not need a window; the real flow is proven by the Docker smokes.
- [x] Existing host behaviour preserved: focus, shortcuts, AccessKit publication, decorations/focus ring, resize, theme change; `host.rs` stays <= 600 lines (split helpers).
- [x] `cargo test -p ayas-desktop` passes; clippy clean.

### S70-002: Smoke stats output

| Field | Value |
| --- | --- |
| **Ticket ID** | S70-002 |
| **Title** | `window_smoke` and `notes_smoke` record frame stats via `on_frame_stats` and print one line per frame showing the first frame is full and the second identical frame is presented without repaint |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | S |
| **Source Finding** | Evidence for item 5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-desktop/src/bin/window_smoke.rs` wraps its app (or implements the callback) to collect `RenderStats` and prints after the run, for each frame: `window_smoke: stats frame=1 full_redraw=true damage_rects=0 layers_cached=0 layers_rendered=0` and `window_smoke: stats frame=2 full_redraw=false damage_rects=0 ...` (two frames, second with no damage), keeping the existing `window_smoke: frames_rendered=2 status=presented` line.
- [x] `examples/desktop-notes/src/bin/notes_smoke.rs` does the same for the notes app: `notes_smoke: stats frame=1 full_redraw=true ...` and `notes_smoke: stats frame=2 full_redraw=false damage_rects=0 ...`, keeping `frames_rendered=2 status=presented notes=1` and the RGBA checksum line.
- [x] If the second frame is not damage-free (e.g. focus ring or decorations vary), report the actual stats honestly and explain in the ticket close notes; do not force `damage_rects=0` in code.
- [x] Docker runs exit 0; `cargo test -p ayas-desktop -p desktop-notes` passes.

### S70-003: Gate green, Docker smokes, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S70-003 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-70.json`), Docker window_smoke and notes_smoke, records stats evidence, commits and records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-70.json` exits 0 (12 gates).
- [x] Docker window_smoke and notes_smoke exit 0 with stats lines recorded; notes checksum recorded.
- [x] Report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(desktop): host damage-driven redraw with persistent frame (p0)

- S70-001: host persistent frame, diff_in damage and blit pipeline
- S70-002: frame stats in window_smoke and notes_smoke
- S70-003: gate report artifacts/m4/sprint-70.json"
```
