//! `ayas new`: project scaffolding from the built-in M0 template.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Built-in project template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    /// Single styled page (M0 hello).
    Hello,
    /// Blog with static home/about, a post page with an island and server functions.
    Blog,
    /// Todo list with CRUD, cache, SSE, OpenAPI and an island.
    Todo,
}

impl Template {
    /// Parses `--template <name>`.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "hello" => Ok(Self::Hello),
            "blog" => Ok(Self::Blog),
            "todo" => Ok(Self::Todo),
            other => Err(format!(
                "unknown template `{other}` (expected `hello`, `blog` or `todo`)"
            )),
        }
    }
}

/// Validates a project name: lowercase letter first, then lowercase letters, digits,
/// `-` or `_`; at most 64 characters.
pub fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("project name is empty".to_owned());
    }
    if name.len() > 64 {
        return Err("project name is longer than 64 characters".to_owned());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or(' ');
    if !first.is_ascii_lowercase() {
        return Err("project name must start with a lowercase letter".to_owned());
    }
    if !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') {
        return Err(
            "project name may only contain lowercase letters, digits, `-` and `_`".to_owned(),
        );
    }
    Ok(())
}

/// Creates `parent/<name>` with the template files; the facade path is written into
/// the generated `Cargo.toml`.
pub fn create_project(
    parent: &Path,
    name: &str,
    facade: &Path,
    template: Template,
) -> Result<PathBuf> {
    validate_name(name).map_err(|message| anyhow::anyhow!(message))?;
    let dir = parent.join(name);
    if dir.exists() {
        bail!("directory `{}` already exists", dir.display());
    }
    fs::create_dir_all(dir.join("app"))
        .with_context(|| format!("failed to create {}", dir.display()))?;
    fs::create_dir_all(dir.join("src"))
        .with_context(|| format!("failed to create {}", dir.display()))?;
    let facade = facade.to_string_lossy().replace('\\', "/");
    write_file(&dir, "Cargo.toml", &cargo_toml(name, &facade))?;
    write_file(&dir, "ayas.toml", &manifest(name))?;
    write_file(&dir, "theme.css", THEME_CSS)?;
    write_file(&dir, "src/main.rs", MAIN_RS)?;
    write_file(&dir, ".gitignore", GITIGNORE)?;
    write_file(&dir, "README.md", &readme(name, template))?;
    match template {
        Template::Hello => write_file(&dir, "app/page.rs", PAGE_RS)?,
        Template::Blog => write_blog_pages(&dir)?,
        Template::Todo => crate::todo_template::write_todo_pages(&dir)?,
    }
    ayas_build::write_routes(&dir, "app").context("failed to generate the initial routes")?;
    Ok(dir)
}

fn write_blog_pages(dir: &Path) -> Result<()> {
    write_file(dir, "app/layout.rs", BLOG_LAYOUT_RS)?;
    write_file(dir, "app/page.rs", BLOG_HOME_RS)?;
    write_file(dir, "app/about/page.rs", BLOG_ABOUT_RS)?;
    write_file(dir, "app/posts/[slug]/page.rs", BLOG_POST_RS)?;
    write_file(dir, "app/preview/page.rs", BLOG_PREVIEW_RS)?;
    write_file(dir, "app/_components/post_view.rs", BLOG_POST_VIEW_RS)?;
    Ok(())
}

pub(super) fn write_file(dir: &Path, relative: &str, content: &str) -> Result<()> {
    let path = dir.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    fs::write(&path, content).with_context(|| format!("failed to write {}", path.display()))
}

fn cargo_toml(name: &str, facade: &str) -> String {
    CARGO_TOML
        .replace("__NAME__", name)
        .replace("__FACADE__", facade)
}

fn manifest(name: &str) -> String {
    MANIFEST.replace("__NAME__", name)
}

fn readme(name: &str, template: Template) -> String {
    match template {
        Template::Hello => README.replace("__NAME__", name),
        Template::Blog => BLOG_README.replace("__NAME__", name),
        Template::Todo => crate::todo_template::TODO_README.replace("__NAME__", name),
    }
}

const CARGO_TOML: &str = r#"[package]
name = "__NAME__"
version = "0.1.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
ayas = { path = "__FACADE__" }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
schemars = "1"
"#;

const MANIFEST: &str = r#"name = "__NAME__"
app_dir = "app"
css = "theme.css"
dev_host = "127.0.0.1"
dev_port = 3000
"#;

const THEME_CSS: &str = r#"@import "tailwindcss";

@theme {
  --color-background: oklch(0.98 0.005 250);
  --color-foreground: oklch(0.2 0.02 250);
  --color-primary: oklch(0.55 0.18 250);
  --color-muted: oklch(0.45 0.02 250);
}
"#;

const PAGE_RS: &str = r#"use ayas::prelude::*;

/// Rendered at build time by `ayas build --ssg`.
pub const STATIC: bool = true;

/// The home page.
pub fn page(_ctx: &RequestContext) -> Node {
    rsx! {
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Hello Ayas"</title>
                <link rel="stylesheet" href="/style.css">
            </head>
            <body class="bg-background text-foreground">
                <main class="mx-auto max-w-3xl p-6">
                    <h1 class="text-3xl font-semibold text-primary">"Hello, Ayas"</h1>
                    <p class="mt-4 text-muted">"Styled with the Ayas utility engine."</p>
                    <button class="mt-6 rounded-xl bg-primary px-4 py-2 text-white hover:bg-primary">
                        "Increment"
                    </button>
                </main>
            </body>
        </html>
    }
}
"#;

const MAIN_RS: &str = r#"use ayas::prelude::*;

mod generated {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/.ayas/gen/routes.rs"));
}

fn main() -> Result<(), ServerError> {
    let router = generated::register(Router::new()).static_dir("/", ".ayas/public");
    if let Some(dir) = std::env::args().nth(1).and_then(|arg| arg.strip_prefix("--ssg=").map(str::to_owned)) {
        let count = ayas::export_site(router, generated::static_routes(), generated::ppr_routes(), std::path::Path::new(&dir))?;
        println!("exported {count} static page(s) to {dir}");
        return Ok(());
    }
    let addr = std::env::var("AYAS_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_owned());
    Server::new(router)?.serve_blocking(&addr)
}
"#;

const GITIGNORE: &str = r#"/target
/.ayas/
"#;

const README: &str = r#"# __NAME__

An Ayas project created by `ayas new`.

- `app/page.rs`: the home page (`rsx!`).
- `theme.css`: `@theme` design tokens.
- `src/main.rs`: server entry (generated routes plus `.ayas/public` static files).

Run `ayas dev` and open http://127.0.0.1:3000.
"#;

const BLOG_README: &str = r#"# __NAME__

An Ayas blog project created by `ayas new --template blog`.

- `/`: static home page (exported by `ayas build`).
- `/about`: static about page.
- `/posts/[slug]`: server-rendered post with an island and server functions.
- `/preview`: PPR shell with a streamed hole and island.
- `app/_components/post_view.rs`: `#[server]` functions (`load_post`, `ping`) and the
  `#[island]` post widget.

Run `ayas dev` and open http://127.0.0.1:3000. `ayas build` writes the static export to
`.ayas/static`.
"#;

const BLOG_LAYOUT_RS: &str = r#"use ayas::prelude::*;

/// Root layout: html shell shared by every page.
pub fn layout(children: Node) -> Node {
    rsx! {
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Ayas Blog"</title>
                <link rel="stylesheet" href="/style.css">
                <script type="module" src="/islands-init.js"></script>
            </head>
            <body class="bg-background text-foreground">
                {children}
            </body>
        </html>
    }
}
"#;

const BLOG_HOME_RS: &str = r#"use ayas::prelude::*;

/// Rendered at build time by `ayas build`.
pub const STATIC: bool = true;

/// The home page.
pub fn page(_ctx: &RequestContext) -> Node {
    rsx! {
        <main class="mx-auto max-w-3xl p-6">
            <h1 class="text-3xl font-semibold text-primary">"Ayas Blog"</h1>
            <p class="mt-4 text-muted">
                "A static home page with an island and a server function one click away."
            </p>
            <nav class="mt-6 flex gap-4">
                <a class="rounded-xl bg-primary px-4 py-2 text-white" href="/posts/hello-ayas">
                    "Read the post"
                </a>
                <a class="rounded-xl border px-4 py-2" href="/about">"About"</a>
            </nav>
        </main>
    }
}
"#;

const BLOG_ABOUT_RS: &str = r#"use ayas::prelude::*;

/// Rendered at build time by `ayas build`.
pub const STATIC: bool = true;

/// The about page.
pub fn page(_ctx: &RequestContext) -> Node {
    rsx! {
        <main class="mx-auto max-w-3xl p-6">
            <a class="text-primary" href="/">"Home"</a>
            <h1 class="mt-4 text-3xl font-semibold">"About this blog"</h1>
            <p class="mt-4 text-muted">
                "Built with Ayas: static pages, an island and server functions in one project."
            </p>
        </main>
    }
}
"#;

const BLOG_POST_RS: &str = r#"use ayas::prelude::*;

#[path = "../../_components/post_view.rs"]
mod post_view;

/// Rendered on the server for every slug.
pub fn page(ctx: &RequestContext) -> Node {
    let slug = ctx.param("slug").unwrap_or("hello-ayas").to_owned();
    let post = match post_view::load_post(slug) {
        Ok(post) => post,
        Err(_) => {
            return rsx! {
                <main class="mx-auto max-w-3xl p-6">
                    <a class="text-primary" href="/">"Home"</a>
                    <h1 class="mt-4 text-3xl font-semibold">"Post not found"</h1>
                </main>
            };
        }
    };
    rsx! {
        <main class="mx-auto max-w-3xl p-6">
            <a class="text-primary" href="/">"Home"</a>
            <h1 class="mt-4 text-3xl font-semibold text-primary">{post.title.clone()}</h1>
            <p class="mt-4 text-muted">{post.body.clone()}</p>
            {post_view::post_island(post.slug.clone(), post.title.clone())}
        </main>
    }
}
"#;

const BLOG_PREVIEW_RS: &str = r#"use ayas::prelude::*;

#[path = "../_components/post_view.rs"]
mod post_view;

/// PPR demo with an island in a streamed hole.
pub const PPR: bool = true;

/// The streamed preview page.
pub fn page(_ctx: &RequestContext) -> Node {
    rsx! {
        <main class="mx-auto max-w-3xl p-6">
            <h1 class="text-3xl font-semibold">"Preview"</h1>
            <Suspense fallback={rsx! { <p class="text-muted">"Loading preview..."</p> }}>
                <p>"Streamed hole"</p>
                {post_view::post_island(String::from("preview"), String::from("Preview hole"))}
            </Suspense>
        </main>
    }
}
"#;

const BLOG_POST_VIEW_RS: &str = r#"use ayas::prelude::*;
use serde::{Deserialize, Serialize};

/// One blog post loaded by a server function.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub slug: String,
    pub title: String,
    pub body: String,
}

/// Loads a post by slug (server function, called from the page).
#[server]
pub fn load_post(slug: String) -> Result<Post, ServerError> {
    let (title, body) = match slug.as_str() {
        "hello-ayas" => (
            "Hello, Ayas",
            "The first post written for the Ayas blog template.",
        ),
        _ => return Err(ServerError::not_found(format!("post `{slug}` was not found"))),
    };
    Ok(Post {
        slug,
        title: title.to_owned(),
        body: body.to_owned(),
    })
}

/// Greets a name (server function, called from the island).
#[server]
pub fn ping(name: String) -> Result<String, ServerError> {
    Ok(format!("Hello, {name}! (from the server)"))
}

#[cfg(target_arch = "wasm32")]
fn ask(target: String, reply: Signal<String>) {
    spawn(async move {
        match ping(target).await {
            Ok(text) => reply.set(text),
            Err(err) => reply.set(format!("error: {}", err.message())),
        }
    });
}

/// Client island: renames the headline and calls the `ping` server function.
#[island]
pub fn post_island(slug: String, title: String) -> Node {
    let message = signal(title);
    let reply = signal(String::new());
    rsx! {
        <section class="mt-6 rounded-xl border p-4">
            <p id="island-title">"Island: " {move || message.get()}</p>
            <p class="mt-2 text-muted">"Slug: " {slug}</p>
            <button id="rename" class="mt-2 rounded-xl bg-primary px-4 py-2 text-white" onclick={move |_| {
                message.update(|value| *value = format!("{value} (hydrated)"));
            }}>
                "Hydrate me"
            </button>
            <button id="ping" class="mt-2 rounded-xl border px-4 py-2" onclick={move |_| {
                let target = message.get();
                #[cfg(target_arch = "wasm32")]
                ask(target, reply);
            }}>
                "Call server"
            </button>
            <p id="reply">{move || reply.get()}</p>
        </section>
    }
}
"#;

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_parent(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "ayas-cli-scaffold-{tag}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn validates_project_names() {
        assert!(validate_name("hello").is_ok());
        assert!(validate_name("my-app_2").is_ok());
        assert!(validate_name("").is_err());
        assert!(validate_name("Hello").is_err());
        assert!(validate_name("1app").is_err());
        assert!(validate_name("a b").is_err());
        assert!(validate_name(&"a".repeat(65)).is_err());
    }

    #[test]
    #[allow(clippy::cognitive_complexity)]
    fn creates_the_template_files() {
        let parent = temp_parent("create");
        let dir = create_project(
            &parent,
            "hello",
            Path::new("/opt/ayas/crates/ayas"),
            Template::Hello,
        )
        .expect("create");
        assert!(dir.join("Cargo.toml").exists());
        assert!(dir.join("ayas.toml").exists());
        assert!(dir.join("theme.css").exists());
        assert!(dir.join("app/page.rs").exists());
        assert!(dir.join("src/main.rs").exists());
        assert!(dir.join(".gitignore").exists());
        let cargo = fs::read_to_string(dir.join("Cargo.toml")).expect("cargo");
        assert!(cargo.contains("name = \"hello\""));
        assert!(cargo.contains("/opt/ayas/crates/ayas"));
        let manifest = fs::read_to_string(dir.join("ayas.toml")).expect("manifest");
        assert!(manifest.contains("name = \"hello\""));
        let page = fs::read_to_string(dir.join("app/page.rs")).expect("page");
        assert!(page.contains("Hello, Ayas"));
        let main = fs::read_to_string(dir.join("src/main.rs")).expect("main");
        assert!(main.contains("generated::register"));
        assert!(main.contains("static_dir"));
        assert!(main.contains("export_site"));
        assert!(page.contains("STATIC: bool = true"));
        let routes = fs::read_to_string(dir.join(".ayas/gen/routes.rs")).expect("routes");
        assert!(routes.contains(".page(\"/\""));
        let _ = fs::remove_dir_all(parent);
    }

    #[test]
    #[allow(clippy::cognitive_complexity)]
    fn creates_the_blog_template() {
        let parent = temp_parent("blog");
        let dir = create_project(
            &parent,
            "blog",
            Path::new("/opt/ayas/crates/ayas"),
            Template::Blog,
        )
        .expect("create");
        for relative in [
            "app/layout.rs",
            "app/page.rs",
            "app/about/page.rs",
            "app/posts/[slug]/page.rs",
            "app/preview/page.rs",
            "app/_components/post_view.rs",
        ] {
            assert!(dir.join(relative).exists(), "{relative}");
        }
        let routes = fs::read_to_string(dir.join(".ayas/gen/routes.rs")).expect("routes");
        assert!(routes.contains("pub fn static_routes()"), "{routes}");
        assert!(routes.contains("&[\"/\", \"/about\"]"), "{routes}");
        assert!(routes.contains("/__ayas/fn/load_post"), "{routes}");
        assert!(routes.contains("/__ayas/fn/ping"), "{routes}");
        assert!(routes.contains("::layout("), "{routes}");
        let page = fs::read_to_string(dir.join("app/page.rs")).expect("page");
        assert!(page.contains("STATIC: bool = true"));
        let view = fs::read_to_string(dir.join("app/_components/post_view.rs")).expect("view");
        assert!(view.contains("#[island]"));
        assert!(view.contains("#[server]"));
        let _ = fs::remove_dir_all(parent);
    }

    #[test]
    #[allow(clippy::cognitive_complexity)]
    fn creates_the_todo_template() {
        assert_eq!(
            Template::parse("todo").expect("todo template"),
            Template::Todo
        );
        let parent = temp_parent("todo");
        let dir = create_project(
            &parent,
            "todo",
            Path::new("/opt/ayas/crates/ayas"),
            Template::Todo,
        )
        .expect("create todo template");
        for relative in [
            "app/layout.rs",
            "app/page.rs",
            "app/_controllers/todos.rs",
            "app/_components/todo_board.rs",
        ] {
            assert!(dir.join(relative).exists(), "{relative}");
        }
        let page = fs::read_to_string(dir.join("app/page.rs")).expect("page");
        assert!(page.contains("STATIC: bool = true"));
        let controller =
            fs::read_to_string(dir.join("app/_controllers/todos.rs")).expect("controller");
        assert!(controller.contains("#[controller(\"/api/todos\")]"));
        assert!(controller.contains("#[openapi(body = NewTodo"));
        let island = fs::read_to_string(dir.join("app/_components/todo_board.rs")).expect("island");
        assert!(island.contains("#[island]"));
        let readme = fs::read_to_string(dir.join("README.md")).expect("readme");
        assert!(readme.contains("Ayas todo project"));
        let _ = fs::remove_dir_all(parent);
    }

    #[test]
    fn refuses_an_existing_directory() {
        let parent = temp_parent("exists");
        fs::create_dir_all(parent.join("taken")).expect("dir");
        let error = create_project(&parent, "taken", Path::new("/tmp/ayas"), Template::Hello)
            .expect_err("exists");
        assert!(format!("{error}").contains("already exists"));
        let _ = fs::remove_dir_all(parent);
    }
}
