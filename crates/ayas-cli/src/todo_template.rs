//! Source files for the built-in todo project template.

use std::path::Path;

use anyhow::Result;

use crate::scaffold::write_file;

/// Writes the todo application's pages, controller and island.
pub fn write_todo_pages(dir: &Path) -> Result<()> {
    write_file(dir, "app/layout.rs", LAYOUT)?;
    write_file(dir, "app/page.rs", PAGE)?;
    write_file(dir, "app/_controllers/todos.rs", CONTROLLER)?;
    write_file(dir, "app/_components/todo_board.rs", ISLAND)?;
    Ok(())
}

pub const TODO_README: &str = r#"# __NAME__

An Ayas todo project with an in-memory REST API, cache, SSE updates, OpenAPI and a hydrated island.

- `/`: static page with the todo island.
- `GET /api/todos`, `POST /api/todos`: list and create.
- `GET /api/todos/[id]`, `PATCH /api/todos/[id]`, `DELETE /api/todos/[id]`: item operations.
- `GET /api/todos/events`: SSE stream with `todo` events.
- `GET /openapi.json`: generated API schema.
- List responses include `x-ayas-cache: HIT|MISS`; mutations revalidate the `todos` cache tag.

The server stores todos in memory, so data resets when it restarts. The island uses click controls to add, toggle and remove todos. Run `ayas dev` and open http://127.0.0.1:3000.
"#;

const LAYOUT: &str = r#"use ayas::prelude::*;

/// Root layout shared by every page.
pub fn layout(children: Node) -> Node {
    rsx! {
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Ayas Todo"</title>
                <link rel="stylesheet" href="/style.css">
                <script type="module" src="/islands-init.js"></script>
            </head>
            <body class="bg-background text-foreground">{children}</body>
        </html>
    }
}
"#;

const PAGE: &str = r#"use ayas::prelude::*;

#[path = "_components/todo_board.rs"]
mod todo_board;

/// Rendered at build time by `ayas build`.
pub const STATIC: bool = true;

/// The todo application shell.
pub fn page(_ctx: &RequestContext) -> Node {
    rsx! {
        <main class="mx-auto max-w-3xl p-6">
            <h1 class="text-3xl font-semibold text-primary">"Ayas Todo"</h1>
            <p class="mt-3 text-muted">"REST: GET/POST /api/todos, PATCH/DELETE /api/todos/[id]"</p>
            <p class="mt-2 text-muted">"Live events: /api/todos/events; schema: /openapi.json"</p>
            {todo_board::todo_board()}
        </main>
    }
}
"#;

const CONTROLLER: &str = r#"use ayas::prelude::*;
use ayas::{Body, Json, Path, SseSender, json_response, json_with_status};
use ayas::http::{Response, StatusCode, HeaderValue};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Todo { pub id: u64, pub title: String, pub done: bool }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct NewTodo { pub title: String }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PatchTodo { pub title: Option<String>, pub done: Option<bool> }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct IdParams { pub id: u64 }

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static STORE: OnceLock<Mutex<Vec<Todo>>> = OnceLock::new();
static SUBSCRIBERS: OnceLock<Mutex<Vec<SseSender>>> = OnceLock::new();

fn store() -> &'static Mutex<Vec<Todo>> { STORE.get_or_init(|| Mutex::new(Vec::new())) }
fn subscribers() -> &'static Mutex<Vec<SseSender>> { SUBSCRIBERS.get_or_init(|| Mutex::new(Vec::new())) }
fn store_snapshot() -> Vec<Todo> { store().lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone() }
fn broadcast(json: String) {
    let event = SseEvent::new(json).event("todo");
    subscribers().lock().unwrap_or_else(std::sync::PoisonError::into_inner)
        .retain(|sender| sender.send(event.clone()));
}
fn changed(todo: &Todo) {
    ayas::revalidate_tag("todos");
    if let Ok(json) = serde_json::to_string(todo) { broadcast(json); }
}

struct Todos;
#[controller("/api/todos")]
impl Todos {
    #[get("/")]
    fn list(_ctx: &RequestContext) -> Result<Response<Body>, ServerError> {
        let (json, status) = ayas::cache::global().get_or_compute(
            "todos:list", Some(Duration::from_secs(60)), &["todos"],
            || serde_json::to_string(&store_snapshot()).unwrap_or_default(),
        );
        let value: serde_json::Value = serde_json::from_str(&json).unwrap_or(serde_json::Value::Null);
        let mut response = json_response(&value)?;
        response.headers_mut().insert("x-ayas-cache", HeaderValue::from_static(
            if status == ayas::cache::CacheStatus::Hit { "HIT" } else { "MISS" },
        ));
        Ok(response)
    }

    #[post("/")]
    #[openapi(body = NewTodo, response = Todo, summary = "Create a todo")]
    fn create(ctx: &RequestContext) -> Result<Response<Body>, ServerError> {
        let body = Json::<NewTodo>::from_request(ctx)?.0;
        if body.title.trim().is_empty() { return Err(ServerError::bad_request("title must not be empty")); }
        let todo = Todo { id: NEXT_ID.fetch_add(1, Ordering::Relaxed), title: body.title, done: false };
        store().lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(todo.clone());
        changed(&todo);
        json_with_status(StatusCode::CREATED, &todo)
    }

    #[get("/[id]")]
    fn one(ctx: &RequestContext) -> Result<Response<Body>, ServerError> {
        let id = Path::<IdParams>::from_request(ctx)?.0.id;
        let todo = store_snapshot().into_iter().find(|todo| todo.id == id)
            .ok_or_else(|| ServerError::not_found(format!("todo {id} was not found")))?;
        json_response(&todo)
    }

    #[patch("/[id]")]
    #[openapi(body = PatchTodo, response = Todo, summary = "Update a todo")]
    fn update(ctx: &RequestContext) -> Result<Response<Body>, ServerError> {
        let id = Path::<IdParams>::from_request(ctx)?.0.id;
        let patch = Json::<PatchTodo>::from_request(ctx)?.0;
        if patch.title.as_ref().is_some_and(|title| title.trim().is_empty()) {
            return Err(ServerError::bad_request("title must not be empty"));
        }
        let mut items = store().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let todo = items.iter_mut().find(|todo| todo.id == id)
            .ok_or_else(|| ServerError::not_found(format!("todo {id} was not found")))?;
        if let Some(title) = patch.title { todo.title = title; }
        if let Some(done) = patch.done { todo.done = done; }
        let todo = todo.clone();
        drop(items);
        changed(&todo);
        json_response(&todo)
    }

    #[delete("/[id]")]
    fn remove(ctx: &RequestContext) -> Result<Response<Body>, ServerError> {
        let id = Path::<IdParams>::from_request(ctx)?.0.id;
        let mut items = store().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let index = items.iter().position(|todo| todo.id == id)
            .ok_or_else(|| ServerError::not_found(format!("todo {id} was not found")))?;
        let todo = items.remove(index);
        drop(items);
        changed(&todo);
        json_response(&serde_json::json!({"deleted": id}))
    }

    #[get("/events")]
    fn events(_ctx: &RequestContext) -> Result<Response<Body>, ServerError> {
        let (tx, sse) = sse_channel(16);
        subscribers().lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(tx);
        Ok(sse.into_response())
    }
}
"#;

const ISLAND: &str = r#"use ayas::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Todo { id: u64, title: String, done: bool }

#[cfg(target_arch = "wasm32")]
fn load(items: Signal<Vec<Todo>>, error: Signal<String>) {
    spawn(async move {
        match ayas::dom::fetch("GET", "/api/todos", None).await {
            Ok((200..=299, text)) => match serde_json::from_str(&text) {
                Ok(value) => { items.set(value); error.set(String::new()); }
                Err(err) => error.set(format!("invalid todo response: {err}")),
            },
            Ok((status, text)) => error.set(format!("load failed ({status}): {text}")),
            Err(err) => error.set(format!("load failed: {}", err.message())),
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn mutate(method: &'static str, path: String, body: Option<String>, items: Signal<Vec<Todo>>, error: Signal<String>) {
    spawn(async move {
        match ayas::dom::fetch(method, &path, body.as_deref()).await {
            Ok((200..=299, _)) => load(items, error),
            Ok((status, text)) => error.set(format!("request failed ({status}): {text}")),
            Err(err) => error.set(format!("request failed: {}", err.message())),
        }
    });
}

/// Interactive todo controls; the click-only UI adds generated titles.
#[island]
pub fn todo_board() -> Node {
    let items = signal(Vec::<Todo>::new());
    let error = signal(String::new());
    let next = signal(1_u64);
    #[cfg(target_arch = "wasm32")]
    load(items, error);
    let list = Node::dynamic(move || {
        let children: Vec<Node> = items.get().into_iter().map(|todo| {
            let id = todo.id;
            let done = todo.done;
            let title = todo.title.clone();
            let label = if done { format!("✓ {title}") } else { title };
            let toggle_items = items;
            let toggle_error = error;
            let delete_items = items;
            let delete_error = error;
            #[cfg(not(target_arch = "wasm32"))]
            let _ = (toggle_items, toggle_error, delete_items, delete_error);
            Node::element("li").key(id.to_string()).attr_text("data-todo-id", id.to_string())
                .child(Node::text(label))
                .child(Node::element("button").attr_text("type", "button")
                    .listener("onclick", move |_| {
                        #[cfg(target_arch = "wasm32")]
                        mutate("PATCH", format!("/api/todos/{id}"), Some(format!("{{\"done\":{}}}", !done)), toggle_items, toggle_error);
                    }).child(Node::text(if done { "Undo" } else { "Done" })).build())
                .child(Node::element("button").attr_text("type", "button")
                    .listener("onclick", move |_| {
                        #[cfg(target_arch = "wasm32")]
                        mutate("DELETE", format!("/api/todos/{id}"), None, delete_items, delete_error);
                    }).child(Node::text("Remove")).build())
                .build()
        }).collect();
        Node::element("ul").children(children).build()
    });
    rsx! {
        <section class="mt-6 rounded-xl border p-4">
            <button type="button" class="rounded-xl bg-primary px-4 py-2 text-white" onclick={move |_| {
                let title = format!("Todo {}", next.get());
                #[cfg(not(target_arch = "wasm32"))]
                let _ = &title;
                next.update(|value| *value += 1);
                #[cfg(target_arch = "wasm32")]
                mutate("POST", "/api/todos".to_owned(), Some(format!("{{\"title\":\"{title}\"}}")), items, error);
            }}>"Add todo"</button>
            {list}
            <p class="text-muted">{move || error.get()}</p>
        </section>
    }
}
"#;
