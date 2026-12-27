# Sprint 29: P0 Suspense PPR core

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Suspense node and streaming render plan |
| **Sprint Goal** | Add `NodeData::Suspense` (`Node::suspense(fallback, content)`), `<Suspense fallback={..}>` in `rsx!`, and SSR plan functions (`render_stream`, `render_shell`, `hole_swap_chunk`) so a page can expose a static shell plus hole content |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Rendering |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-V4, 7.2; `sprint-planning/PLAN-M3.md` (PPR carry-over) |
| **Depends On** | M2 complete (sprints 19-28) |
| **Status** | ✅ Complete, commit 29750e3 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-29.json`.

## Tickets

### S29-001: `ayas-core` Suspense node

| Field | Value |
| --- | --- |
| **Ticket ID** | S29-001 |
| **Title** | `NodeData::Suspense { fallback: Node, content: Rc<dyn Fn() -> Node> }`, `Node::suspense(fallback, content)` |
| **Priority** | P0 |
| **Type** | Core |
| **Estimated Effort** | S |
| **Source Finding** | FR-V4; PLAN-M3 row 29 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New `NodeData::Suspense { fallback: Node, content: Rc<dyn Fn() -> Node> }` and `Node::suspense(fallback: Node, content: impl Fn() -> Node + 'static) -> Self`; Debug impl updated (`Suspense(..)`).
- [x] Exhaustive matches updated across the workspace: `ayas-render-ssr` (normal render chooses `content()`), `ayas-render-dom::hydrate` (treat as a dynamic container rendering `content()`), `ayas-core::a11y` (traverse `content()`), any other `NodeData::` matches compiles.
- [x] `ayas` facade/prelude exports `suspense` helper (or `Node::suspense` is reachable via `ayas::Node` already; add prelude function `pub fn suspense(fallback: Node, content: impl Fn() -> Node + 'static) -> Node`).
- [x] Unit test: `render(&Node::suspense(Node::text("loading"), || Node::text("ready")))` returns the content `"ready"` in normal SSR.

### S29-002: `rsx!` `<Suspense fallback={expr}>`

| Field | Value |
| --- | --- |
| **Ticket ID** | S29-002 |
| **Title** | `ayas-macros` parser/codegen special-case for `<Suspense fallback={...}>children</Suspense>` |
| **Priority** | P0 |
| **Type** | Macros |
| **Estimated Effort** | M |
| **Source Finding** | FR-V4 (`<Suspense>` fallback) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Parser recognizes the uppercase tag `Suspense` before schema validation; requires a single `fallback` attribute whose value is a block expression `fallback={ ... }` that evaluates to a `Node` (children may be arbitrary rsx content).
- [x] Codegen emits `::ayas_core::Node::suspense(fallback_node, move || children_node)` (module path as existing codegen uses for Node constructors; check how rsx! resolves `ayas` paths and follow it). The closure must be `Fn` (build children nodes from captured values without consuming non-Copy state).
- [x] Missing `fallback`, duplicate fallback, or non-expression fallback produce clear macro errors; other attrs on Suspense rejected.
- [x] Trybuild pass case (`<Suspense fallback={...}>`) and fail cases (missing fallback, invalid attr) with re-blessed snapshots.
- [x] Facade test (for example in `crates/ayas/tests/suspense.rs`) uses `rsx! { <Suspense fallback={rsx!{<p>"loading"</p>}}><p>{text}</p></Suspense> }` and renders with `ayas::render::render` (or the facade SSR render path) to the content HTML.

### S29-003: Streaming render plan in `ayas-render-ssr`

| Field | Value |
| --- | --- |
| **Ticket ID** | S29-003 |
| **Title** | `render_stream`/`render_document_stream`, `render_shell`, `render_document_shell`, `hole_swap_chunk`, `StreamOutput { shell, holes }` |
| **Priority** | P0 |
| **Type** | Rendering |
| **Estimated Effort** | M |
| **Source Finding** | FR-V4; PLAN-M3 row 29 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `pub struct StreamOutput { pub shell: String, pub holes: Vec<(usize, String)> }`; `pub fn render_stream(node: &Node) -> StreamOutput` and `render_document_stream(node: &Node) -> StreamOutput`.
- [x] In stream mode every `Suspense` renders its fallback inside `<ayas-suspense data-ayas-hole="N">fallback html</ayas-suspense>` and pushes `(N, content html)` in depth-first order; nested Suspense inside a hole content is rendered inline (no extra hole) or documented; `<ayas-island>` inside hole content renders normal island markup (island slot numbering rules apply per island).
- [x] `pub fn render_shell(node: &Node) -> String` and `render_document_shell(node: &Node) -> String` return the shell without evaluating any Suspense content closure (test with a `Cell<bool>` flag proving the closure is not called).
- [x] `pub fn hole_swap_chunk(id: usize, content_html: &str) -> String` returns `<template data-ayas-ppr="ID">content</template><script>(function(){var t=document.currentScript&&document.currentScript.previousElementSibling;var h=document.querySelector('ayas-suspense[data-ayas-hole="ID"]');if(h&&t){h.replaceWith(t.content);}if(t){t.remove();}})()</script>` (exact contract documented; user content is HTML rendered by our renderer and stays inside a template element).
- [x] `render`/`render_document` keep existing behaviour (Suspense -> content).
- [x] Unit tests: mixed static text + one Suspense; two Suspense holes depth-first ids 0 and 1; shell does not call closures; document variants include DOCTYPE; hole_swap_chunk shape; island markup inside hole.

### S29-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S29-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-29.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-29.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(render): Suspense PPR core (p0)

- S29-001: NodeData::Suspense and Node::suspense
- S29-002: rsx! Suspense fallback tag
- S29-003: render_stream/render_shell/hole_swap_chunk
- S29-004: gate report artifacts/m3/sprint-29.json"
```
