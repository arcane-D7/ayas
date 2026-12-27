# Sprint 27: P0 Todo template (CRUD API, cache, SSE, OpenAPI, island)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Todo template and M2 exit scenario |
| **Sprint Goal** | `ayas new todo --template todo` scaffolds a todo app: controller CRUD under `/api/todos` with `ayas-cache` list caching (`x-ayas-cache`), tag revalidation, SSE at `/api/todos/events`, OpenAPI at `/openapi.json`, a static shell page with a wasm island that loads/toggles/removes todos through REST; the CLI gate exercises all of it |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | CLI / Template |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 12 (M2 exit), 5.6; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprints 19-26 |
| **Status** | ✅ Complete, commit 42c3310 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-27.json`.

## Tickets

### S27-001: General wasm fetch helper

| Field | Value |
| --- | --- |
| **Ticket ID** | S27-001 |
| **Title** | `ayas_render_dom::web::fetch(method, path, body) -> Result<(u16, String), ServerError>` exported as `ayas::dom::fetch`; `fetch_text` delegates to it |
| **Priority** | P0 |
| **Type** | Dom |
| **Estimated Effort** | S |
| **Source Finding** | FR-K1 islands calling REST endpoints |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `fetch` builds a `web_sys::RequestInit` with the given method, optional JSON body, `content-type: application/json` when a body is sent, returns `(status, body_text)`; JS/network errors map to `ServerError::internal`.
- [x] `fetch_text` uses `fetch("POST", ..)` and keeps its error behaviour (non-2xx -> `ServerError::new(status, text)`).
- [x] Export updated in `ayas-render-dom` and compiles for `--target wasm32-unknown-unknown --no-default-features --features dom` on `ayas`.

### S27-002: `Template::Todo` scaffold

| Field | Value |
| --- | --- |
| **Ticket ID** | S27-002 |
| **Title** | `ayas new <name> --template todo`; `app/layout.rs`, static `app/page.rs`, `app/_controllers/todos.rs`, `app/_components/todo_board.rs`, README |
| **Priority** | P0 |
| **Type** | Template |
| **Estimated Effort** | M |
| **Source Finding** | PRD 5.6 (templates), M2 exit |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Template::Todo` parsed from `--template todo`; CLI usage/help lists hello, blog, todo; scaffold unit test checks files, controller markers, static page, README.
- [x] `app/_controllers/todos.rs`: `#[controller("/api/todos")] impl Todos` with in-memory store (`OnceLock<Mutex<Vec<Todo>>>`, atomic ids) and subscribers list (`Vec<SseSender>`); methods:
  - `#[get("/")]` list: `ayas::cache::global().get_or_compute("todos:list", Some(60s), &["todos"], ..)` serializing the store; response JSON with `x-ayas-cache: HIT|MISS`.
  - `#[post("/")] #[openapi(body = NewTodo, response = Todo, summary = "Create a todo")]` create: `Json<NewTodo>`, 201, revalidate tag `todos`, broadcast SSE event `todo`.
  - `#[get("/[id]")]` get by `Path<IdParams>` (404 when missing).
  - `#[patch("/[id]")] #[openapi(body = PatchTodo, response = Todo, summary = "Update a todo")]` update title/done, revalidate, broadcast, 404 when missing.
  - `#[delete("/[id]")]` delete, revalidate, broadcast, 404 when missing; returns JSON `{ "deleted": id }`.
  - `#[get("/events")]` SSE: `sse_channel(16)`, push sender into subscribers, return `sse.into_response()`; broadcasts use `SseEvent::new(json).event("todo")`, dropping closed senders.
- [x] Types `Todo { id: u64, title: String, done: bool }`, `NewTodo { title: String }`, `PatchTodo { title: Option<String>, done: Option<bool> }`, `IdParams { id: u64 }` derive serde + `schemars::JsonSchema` where used by `#[openapi]`.
- [x] `app/_components/todo_board.rs`: `#[island] todo_board()` with signals (items, draft, error); on wasm32 the component body starts `load(...)` via `spawn` + `ayas::dom::fetch("GET", "/api/todos", None)`; form input bound to draft and Add button (`POST /api/todos`), item toggle (`PATCH`) and remove (`DELETE`) buttons; dynamic list rendered as Node children (empty text when no items); host build compiles without wasm code.
- [x] `app/page.rs`: `pub const STATIC: bool = true;` shell with title "Ayas Todo", endpoint hints, `{todo_board::todo_board()}` imported via `#[path = "../_components/todo_board.rs"] mod todo_board;`.
- [x] `app/layout.rs` wraps with html shell including `/style.css` and `/islands-init.js` module script (same pattern as blog).
- [x] `cargo build` of the template succeeds with the shared target dir.

### S27-003: CLI gate todo scenario

| Field | Value |
| --- | --- |
| **Ticket ID** | S27-003 |
| **Title** | `xtask` CLI gate: `ayas new todo --template todo`, `ayas build`, static shell export, `ayas dev`, CRUD + cache headers + SSE + OpenAPI checks |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Estimated Effort** | M |
| **Source Finding** | M2 exit criterion |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `run_todo` (xtask/src/cli_smoke.rs): creates the project, runs `ayas build` (assert `.ayas/static/index.html` contains "Ayas Todo" and `.ayas/public/islands_bg.wasm` exists), starts `ayas dev --port <free>`, waits for `/` with "Ayas Todo".
- [x] `verify_todo`: GET `/api/todos` 200 empty list + `x-ayas-cache: MISS`; second GET HIT; POST `/api/todos` `{"title":"Gate task"}` 201 JSON with id; GET list MISS and contains "Gate task"; GET `/api/todos/<id>` 200; PATCH done true 200; DELETE 200 then GET id 404; GET `/openapi.json` 200 contains `/api/todos` and `Todos.`.
- [x] SSE check: open a raw TCP GET `/api/todos/events`, confirm 200 and `text/event-stream`, POST another todo on a second connection, read from the SSE socket (with read timeout) until a frame containing `event: todo` and the title arrives.
- [x] HTTP helper in `cli_smoke.rs` can return response headers for header assertions (keep existing `http_get`/`http_post` working); new functions stay under 60 lines.
- [x] Gate `CLI` output mentions the todo scenario; full `cargo xtask ci` runtime stays reasonable.

### S27-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S27-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-27.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-27.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(cli): todo template (p0)

- S27-001: ayas::dom::fetch helper
- S27-002: todo template (controller CRUD, cache, SSE, OpenAPI, island)
- S27-003: CLI gate todo scenario
- S27-004: gate report artifacts/m2/sprint-27.json"
```
