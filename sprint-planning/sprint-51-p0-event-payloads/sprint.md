# Sprint 51: P0 Event payloads, input, keyboard and focus

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Cross-target event contract |
| **Sprint Goal** | `ayas-core::Event` carries a typed payload (input value, key with modifiers, pointer, focus, composition); DOM listeners receive `&Event`; the wasm backend fills payloads from real web events; the binder forwards them inside the runtime batch |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.7.md`; M4 notes app needs input/keyboard; web forms need values |
| **Depends On** | M3.6 complete |
| **Status** | ✅ Complete, commit 270b23c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m37/sprint-51.json`.

## Tickets

### S51-001: `Event` payload types in `ayas-core`

| Field | Value |
| --- | --- |
| **Ticket ID** | S51-001 |
| **Title** | `EventPayload` and `Modifiers` in `ayas-core`; `Event::{new, with_payload, payload, kind}` plus accessors (`value()`, `key()`, `modifiers()`, `pointer()`, `focused()`); docs and tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Event carries only `kind` today |
| **Status** | ✅ Complete, commit 270b23c |

#### Acceptance Criteria

- [x] New public types in `ayas-core` (node or a new `event.rs` module re-exported):
  - `Modifiers { ctrl: bool, alt: bool, shift: bool, meta: bool }` (Copy, Default, Debug, PartialEq, Eq);
  - `EventPayload` (Debug, Clone, PartialEq): `None`, `Input { value: String }`, `Key { key: String, code: String, repeat: bool, modifiers: Modifiers }`, `Pointer { x: f64, y: f64, button: i16 }`, `Focus { focused: bool }`, `Composition { data: String }`;
  - `Event` keeps `kind()`, gains `payload() -> &EventPayload`, `Event::new(kind)` (payload None), `Event::with_payload(kind, payload)`, and convenience accessors `input_value() -> Option<&str>`, `key() -> Option<&str>`, `key_code() -> Option<&str>`, `modifiers() -> Modifiers` (None payload -> default), `pointer() -> Option<(f64, f64, i16)>`, `focused() -> Option<bool>`.
- [x] `Event` stays `Clone + Debug + PartialEq` (drop `Eq` derive if needed for f64); all existing callers using `Event::new` keep working (search workspace for `Event::new` and pattern matches).
- [x] Unit tests for constructors, accessors, modifiers default, input/key/pointer/focus/composition payload round trips; doc comments on all public items.

### S51-002: Payload-carrying listeners in DOM, wasm backend and binder

| Field | Value |
| --- | --- |
| **Ticket ID** | S51-002 |
| **Title** | `Dom::add_listener` handler takes `&Event`; `WebDom` builds payloads from web-sys MouseEvent/KeyboardEvent/InputEvent/FocusEvent/CompositionEvent; binder forwards the payload inside `thread_runtime().batch`; mocks/tests updated |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | `Dom::add_listener(handler: Box<dyn Fn()>)`; binder passes `&Event::new(kind)` |
| **Status** | ✅ Complete, commit 270b23c |

#### Acceptance Criteria

- [x] `ayas-render-dom::Dom::add_listener(&self, node, event: &str, handler: Box<dyn Fn(&Event)>)` (type from `ayas_core`); update `WebDom` and every mock/implementation in tests (grep `impl Dom for` and `add_listener`); binder attaches `move |event| rt.batch(|| listener.handler(event))` so handlers keep running in one batch and receive the real payload.
- [x] `WebDom` (wasm32) maps the browser event object to a payload by event kind prefix:
  - `input`/`change`: `Input { value }` from the target's value (HTMLInputElement/TextArea/Select fallback to `get_attribute("value")`; enable needed web-sys features);
  - `keydown`/`keyup`/`keypress`: `Key { key, code, repeat, modifiers }` from `KeyboardEvent`;
  - mouse/pointer events (`click`, `mousedown`, `mouseup`, `mousemove`, `pointerdown`, `pointerup`, `pointermove`): `Pointer { x: client_x as f64, y: client_y as f64, button }` from `MouseEvent` (fallback client coords 0 when cast fails);
  - `focus`/`blur`: `Focus { focused: event type is focus }`;
  - `compositionstart`/`update`/`end`: `Composition { data }` when cast works, else None;
  - anything else: payload `None`; unknown casts never panic (`dyn_ref` checks).
- [x] Tests: binder forwards an `Input` and a `Key` payload from a counting mock's fired event to the handler (handler records `event.input_value()` / `event.key()`), inside a batch; existing CountingDom listener tests updated to the new signature; wasm compile validated by WASM gate and full CLI gate.
- [x] No em dash; files <= 600 lines (split `web.rs` event payload builder into `events.rs` if needed).

### S51-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S51-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m37/sprint-51.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.7.md) |
| **Status** | ✅ Complete, commit 270b23c |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m37/sprint-51.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.7.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(core): typed event payloads across DOM and binder (p0)

- S51-001: EventPayload and Modifiers in ayas-core
- S51-002: payload listeners in Dom, WebDom and binder
- S51-003: gate report artifacts/m37/sprint-51.json"
```
