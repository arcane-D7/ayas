//! `ayas new`: project scaffolding from the built-in M0 template.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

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
pub fn create_project(parent: &Path, name: &str, facade: &Path) -> Result<PathBuf> {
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
    write_file(&dir, "app/page.rs", PAGE_RS)?;
    write_file(&dir, "src/main.rs", MAIN_RS)?;
    write_file(&dir, ".gitignore", GITIGNORE)?;
    write_file(&dir, "README.md", &readme(name))?;
    ayas_build::write_routes(&dir, "app").context("failed to generate the initial routes")?;
    Ok(dir)
}

fn write_file(dir: &Path, relative: &str, content: &str) -> Result<()> {
    let path = dir.join(relative);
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

fn readme(name: &str) -> String {
    README.replace("__NAME__", name)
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
        let count = ayas::export_static(router, generated::static_routes(), std::path::Path::new(&dir))?;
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

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_parent(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "ayas-cli-scaffold-{tag}-{}-{nanos}",
            std::process::id()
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
        let dir =
            create_project(&parent, "hello", Path::new("/opt/ayas/crates/ayas")).expect("create");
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
        assert!(main.contains("export_static"));
        assert!(page.contains("STATIC: bool = true"));
        let routes = fs::read_to_string(dir.join(".ayas/gen/routes.rs")).expect("routes");
        assert!(routes.contains(".page(\"/\""));
        let _ = fs::remove_dir_all(parent);
    }

    #[test]
    fn refuses_an_existing_directory() {
        let parent = temp_parent("exists");
        fs::create_dir_all(parent.join("taken")).expect("dir");
        let error = create_project(&parent, "taken", Path::new("/tmp/ayas")).expect_err("exists");
        assert!(format!("{error}").contains("already exists"));
        let _ = fs::remove_dir_all(parent);
    }
}
