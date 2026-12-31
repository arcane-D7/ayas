//! Route table code generation: `app/` files to `.ayas/gen/routes.rs`.

#[cfg(test)]
#[path = "routes_openapi_tests.rs"]
mod openapi_tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ayas_router::{RouteKind, RouteTable, scan_dir};

use crate::controllers::scan_controllers;
use crate::fns::scan_server_fns;
use crate::markers;
use crate::middlewares::scan_middlewares;

use crate::error::BuildError;

/// Path of the generated routes module, relative to the project root.
pub const ROUTES_FILE: &str = ".ayas/gen/routes.rs";

/// Generates the Rust source that registers every page, layout and the not-found page.
pub fn generate_routes(root: &Path, app_dir: &str) -> Result<String, BuildError> {
    let table = scan_dir(root, app_dir)?;
    render_table(&root.join(app_dir), &table)
}

/// Generates and writes `.ayas/gen/routes.rs`; returns the written path.
pub fn write_routes(root: &Path, app_dir: &str) -> Result<PathBuf, BuildError> {
    let code = generate_routes(root, app_dir)?;
    let path = root.join(ROUTES_FILE);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, code)?;
    Ok(path)
}

#[derive(Default)]
struct ModuleTable {
    by_file: BTreeMap<String, String>,
    entries: Vec<(String, String)>,
}

impl ModuleTable {
    fn module(&mut self, app_root: &Path, file: &str) -> String {
        if let Some(existing) = self.by_file.get(file) {
            return existing.clone();
        }
        let name = format!("m{}", self.entries.len());
        let path = app_root.join(file);
        let path = path.canonicalize().unwrap_or(path);
        let path = path.to_string_lossy().replace('\\', "/");
        self.by_file.insert(file.to_owned(), name.clone());
        self.entries.push((name.clone(), path));
        name
    }
}

fn render_table(app_root: &Path, table: &RouteTable) -> Result<String, BuildError> {
    let mut modules = ModuleTable::default();
    let (registrations, static_routes, ppr_routes) = collect_routes(app_root, table, &mut modules)?;
    let controller_modules = scan_controllers(app_root)?
        .iter()
        .map(|controller| modules.module(app_root, &controller.relative))
        .collect::<Vec<_>>();
    let mut registrations = registrations;
    if !controller_modules.is_empty() {
        registrations.push("        .route(::ayas::http::Method::GET, \"/openapi.json\", |_ctx| ::ayas::openapi::response(\"Ayas API\", \"0.1.0\", &openapi_routes()))".to_owned());
    }
    let middleware_registrations = scan_middlewares(app_root)?
        .iter()
        .map(|middleware| {
            let module = modules.module(app_root, &middleware.relative);
            (middleware.prefix.clone(), module)
        })
        .collect::<Vec<_>>();
    Ok(render_source(
        &modules,
        &registrations,
        &controller_modules,
        &middleware_registrations,
        &static_routes,
        &ppr_routes,
    ))
}

type RouteCollections = (Vec<String>, Vec<String>, Vec<String>);

fn collect_routes(
    app_root: &Path,
    table: &RouteTable,
    modules: &mut ModuleTable,
) -> Result<RouteCollections, BuildError> {
    let mut registrations = Vec::new();
    let mut static_routes = Vec::new();
    let mut ppr_routes = Vec::new();
    for route in table.routes() {
        if route.kind() == RouteKind::Api {
            collect_api_route(
                app_root,
                route.file(),
                route.pattern(),
                modules,
                &mut registrations,
            )?;
            continue;
        }
        let is_static = markers::is_static_page(app_root, route.file());
        markers::collect_static_route(app_root, route, &mut static_routes)?;
        let page_module = modules.module(app_root, route.file());
        let mut call = format!("{page_module}::page(ctx)");
        for layout in route.layouts() {
            let layout_module = modules.module(app_root, layout);
            call = format!("{layout_module}::layout({call})");
        }
        let pattern = route.pattern();
        let is_ppr = markers::page_ppr(app_root, route.file());
        if is_ppr && !is_static && !pattern.contains('[') {
            ppr_routes.push(pattern.to_owned());
        }
        let registration = if is_static {
            format!("        .page({pattern:?}, |ctx| ::std::result::Result::Ok({call}))")
        } else if is_ppr {
            format!("        .page_ppr({pattern:?}, |ctx| ::std::result::Result::Ok({call}))")
        } else if let Some(ttl) = markers::page_revalidate(app_root, route.file()) {
            format!(
                "        .page_cached({pattern:?}, ::std::time::Duration::from_secs({ttl}), |ctx| ::std::result::Result::Ok({call}))"
            )
        } else {
            format!("        .page({pattern:?}, |ctx| ::std::result::Result::Ok({call}))")
        };
        registrations.push(registration);
    }
    if let Some(file) = table.routes().iter().find_map(|route| route.not_found()) {
        let module = modules.module(app_root, file);
        registrations.push(format!(
            "        .not_found_page(|ctx| ::std::result::Result::Ok({module}::not_found(ctx)))"
        ));
    }
    for server_fn in scan_server_fns(app_root)? {
        let module = modules.module(app_root, &server_fn.relative);
        registrations.push(format!(
            "        .route(::ayas::http::Method::POST, \"/__ayas/fn/{id}\", |ctx| {module}::__ayas_server_handler_{name}(ctx))",
            id = server_fn.id,
            name = server_fn.fn_name,
        ));
    }
    Ok((registrations, static_routes, ppr_routes))
}

fn collect_api_route(
    app_root: &Path,
    file: &str,
    pattern: &str,
    modules: &mut ModuleTable,
    registrations: &mut Vec<String>,
) -> Result<(), BuildError> {
    let source = fs::read_to_string(app_root.join(file))?;
    let methods = scan_route_methods(&source);
    if methods.is_empty() {
        return Err(BuildError::EmptyApiRoute(file.to_owned()));
    }
    let module = modules.module(app_root, file);
    for method in methods {
        registrations.push(format!(
            "        .route(::ayas::http::Method::{method}, {pattern:?}, |ctx| {module}::{method}(ctx))"
        ));
    }
    Ok(())
}

fn scan_route_methods(source: &str) -> Vec<&'static str> {
    const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
    let code = mask_comments_and_literals(source);
    let bytes = code.as_bytes();
    let mut found = Vec::new();
    for method in METHODS {
        let mut start = 0;
        while let Some(offset) = code[start..].find("pub fn ") {
            let name_start = start + offset + "pub fn ".len();
            let tail = &code[name_start..];
            if tail.starts_with(method)
                && tail
                    .as_bytes()
                    .get(method.len())
                    .is_some_and(|byte| !is_ident_byte(*byte))
                && tail[method.len()..].trim_start().starts_with('(')
            {
                found.push(method);
                break;
            }
            start = name_start;
            if start >= bytes.len() {
                break;
            }
        }
    }
    found
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn mask_comments_and_literals(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut masked = bytes.to_vec();
    let mut index = 0;
    while index < bytes.len() {
        let line_comment = bytes[index..].starts_with(b"//");
        let block_comment = bytes[index..].starts_with(b"/*");
        if line_comment {
            while index < bytes.len() && bytes[index] != b'\n' {
                masked[index] = b' ';
                index += 1;
            }
        } else if block_comment {
            index = mask_block_comment(bytes, &mut masked, index);
        } else if bytes[index] == b'"' {
            index = mask_quoted_literal(bytes, &mut masked, index, bytes[index]);
        } else {
            index += 1;
        }
    }
    String::from_utf8(masked).unwrap_or_default()
}

fn mask_block_comment(bytes: &[u8], masked: &mut [u8], mut index: usize) -> usize {
    let mut depth = 0usize;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"/*") {
            depth += 1;
            masked[index] = b' ';
            if index + 1 < bytes.len() {
                masked[index + 1] = b' ';
            }
            index += 2;
        } else if bytes[index..].starts_with(b"*/") {
            depth = depth.saturating_sub(1);
            masked[index] = b' ';
            if index + 1 < bytes.len() {
                masked[index + 1] = b' ';
            }
            index += 2;
            if depth == 0 {
                break;
            }
        } else {
            masked[index] = if bytes[index] == b'\n' { b'\n' } else { b' ' };
            index += 1;
        }
    }
    index
}

fn mask_quoted_literal(bytes: &[u8], masked: &mut [u8], mut index: usize, quote: u8) -> usize {
    masked[index] = b' ';
    index += 1;
    while index < bytes.len() {
        let current = bytes[index];
        masked[index] = if current == b'\n' { b'\n' } else { b' ' };
        index += 1;
        if current == b'\\' && index < bytes.len() {
            masked[index] = b' ';
            index += 1;
        } else if current == quote {
            break;
        }
    }
    index
}

#[allow(clippy::too_many_arguments)]
fn render_source(
    modules: &ModuleTable,
    registrations: &[String],
    controller_modules: &[String],
    middleware_registrations: &[(String, String)],
    static_routes: &[String],
    ppr_routes: &[String],
) -> String {
    let mut out = String::from(
        "// @generated by ayas-build. Do not edit; run `ayas build` or `ayas dev`.\n\n",
    );
    for (module, path) in &modules.entries {
        out.push_str(&format!("#[path = {path:?}] mod {module};\n"));
    }
    out.push_str(
        "\n/// Registers generated pages, layouts, routes and controllers.\npub fn register(router: ::ayas::Router) -> ::ayas::Router {\n    let router = router",
    );
    for registration in registrations {
        out.push('\n');
        out.push_str(registration.trim_start());
    }
    out.push_str(";\n");
    for module in controller_modules {
        out.push_str(&format!(
            "    let router = {module}::__ayas_controller_register(router);\n"
        ));
    }
    for (prefix, module) in middleware_registrations {
        out.push_str(&format!(
            "    let router = router.middleware({prefix:?}, {module}::middleware);\n"
        ));
    }
    out.push_str("    router\n}\n");
    if !controller_modules.is_empty() {
        out.push_str("\npub fn openapi_routes() -> ::std::vec::Vec<::ayas::openapi::RouteDoc> {\n    let mut routes = ::std::vec::Vec::new();\n");
        for module in controller_modules {
            out.push_str(&format!(
                "    routes.extend({module}::__ayas_openapi_routes());\n"
            ));
        }
        out.push_str("    routes\n}\n");
    }
    let routes: Vec<String> = static_routes
        .iter()
        .map(|route| format!("{route:?}"))
        .collect();
    out.push_str(&format!(
        "\n/// Statically rendered routes (pages with `pub const STATIC: bool = true;`).\npub fn static_routes() -> &'static [&'static str] {{\n    &[{}]\n}}\n",
        routes.join(", ")
    ));
    let ppr: Vec<String> = ppr_routes
        .iter()
        .map(|route| format!("{route:?}"))
        .collect();
    out.push_str(&format!(
        "\n/// PPR shell routes with no dynamic path segments.\npub fn ppr_routes() -> &'static [&'static str] {{\n    &[{}]\n}}\n",
        ppr.join(", ")
    ));
    out
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    pub(super) struct AppDir {
        pub(super) root: PathBuf,
    }

    impl AppDir {
        pub(super) fn new(tag: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let root = std::env::temp_dir().join(format!(
                "ayas-build-{tag}-{}-{nanos}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("app")).expect("app dir");
            Self { root }
        }

        pub(super) fn file(&self, relative: &str, content: &str) {
            let path = self.root.join("app").join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("parent");
            }
            fs::write(path, content).expect("write");
        }
    }

    impl Drop for AppDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn wraps_pages_in_layouts_and_registers_not_found() {
        let app = AppDir::new("layout");
        app.file(
            "page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "layout.rs",
            "pub fn layout(children: Node) -> Node { children }",
        );
        app.file(
            "not_found.rs",
            "pub fn not_found(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "blog/[slug]/page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "blog/layout.rs",
            "pub fn layout(children: Node) -> Node { children }",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(code.contains("#[path = "));
        assert!(code.contains(".page(\"/\", |ctx| ::std::result::Result::Ok("));
        assert!(code.contains(".page(\"/blog/[slug]\", |ctx| ::std::result::Result::Ok("));
        assert!(code.contains("::layout("));
        assert!(code.contains(".not_found_page(|ctx|"));
        let root_pos = code.find(".page(\"/\", |ctx|").expect("root page");
        let root_line = code[root_pos..].lines().next().expect("line");
        assert_eq!(root_line.matches("::layout(").count(), 1);
        let blog_pos = code.find(".page(\"/blog/[slug]\"").expect("blog page");
        let blog_line = code[blog_pos..].lines().next().expect("line");
        assert_eq!(blog_line.matches("::layout(").count(), 2);
    }

    #[test]
    fn dynamic_route_patterns_are_preserved() {
        let app = AppDir::new("dynamic");
        app.file(
            "blog/[slug]/page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "docs/[...path]/page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(code.contains("\"/blog/[slug]\""));
        assert!(code.contains("\"/docs/[...path]\""));
    }

    #[test]
    fn api_route_registers_each_exported_method_once() {
        let app = AppDir::new("api-methods");
        app.file(
            "api/items/route.rs",
            "pub fn GET(ctx: &RequestContext) {}\npub fn POST(ctx: &RequestContext) {}",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(code.contains("Method::GET, \"/api/items\", |ctx| m0::GET(ctx)"));
        assert!(code.contains("Method::POST, \"/api/items\", |ctx| m0::POST(ctx)"));
        assert_eq!(code.matches("#[path = ").count(), 1);
    }

    #[test]
    fn empty_api_route_returns_empty_api_error() {
        let app = AppDir::new("api-empty");
        app.file(
            "api/health/route.rs",
            "pub fn helper() {}\n// pub fn GET(ctx) {}",
        );
        let error = generate_routes(&app.root, "app").expect_err("empty api route");
        assert!(matches!(error, BuildError::EmptyApiRoute(file) if file == "api/health/route.rs"));
    }

    #[test]
    fn route_conflicts_surface_as_route_errors() {
        let app = AppDir::new("conflict");
        app.file(
            "blog/page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "(group)/blog/page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        let error = generate_routes(&app.root, "app").expect_err("conflict");
        assert!(matches!(error, BuildError::Routes(_)));
    }

    #[test]
    fn registers_server_functions_as_post_routes() {
        let app = AppDir::new("fns");
        app.file(
            "_components/comments.rs",
            "use ayas::prelude::*;\n#[server]\npub fn latest(limit: u32) -> Result<u32, ServerError> { Ok(limit) }",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(
            code.contains(".route(::ayas::http::Method::POST, \"/__ayas/fn/latest\", |ctx|"),
            "{code}"
        );
        assert!(
            code.contains("::__ayas_server_handler_latest(ctx)"),
            "{code}"
        );
    }

    #[test]
    fn marks_static_pages_and_rejects_dynamic_ones() {
        let app = AppDir::new("static");
        app.file(
            "page.rs",
            "pub const STATIC: bool = true;\npub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "about/page.rs",
            "pub const STATIC: bool = true;\npub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(
            code.contains("pub fn static_routes() -> &'static [&'static str]"),
            "{code}"
        );
        assert!(code.contains("&[\"/\", \"/about\"]"), "{code}");

        let bad = AppDir::new("static-dynamic");
        bad.file(
            "blog/[slug]/page.rs",
            "pub const STATIC: bool = true;\npub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        let error = generate_routes(&bad.root, "app").expect_err("dynamic static");
        assert!(matches!(error, BuildError::DynamicStaticRoute(_)));
    }

    #[test]
    fn discovers_controller_files_and_chains_registration_after_pages() {
        let app = AppDir::new("controllers");
        app.file(
            "page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        app.file(
            "_controllers/todos.rs",
            "#[controller(\"/api/todos\")]\nimpl Todos {}\n",
        );
        app.file(
            "_controllers/commented.rs",
            "// #[controller(\"/ignored\")]\n",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(code.contains("#[path = "));
        assert!(
            code.contains("::__ayas_controller_register(router)"),
            "{code}"
        );
        assert_eq!(
            code.matches("::__ayas_controller_register(router)").count(),
            1
        );
        assert!(code.contains(".page(\"/\""), "{code}");
    }

    #[test]
    fn discovers_and_registers_static_middleware_prefixes() {
        let app = AppDir::new("middleware-prefixes");
        app.file(
            "middleware.rs",
            "pub fn middleware(ctx: RequestContext, next: Next) {} ",
        );
        app.file(
            "admin/middleware.rs",
            "pub fn middleware(ctx: RequestContext, next: Next) {} ",
        );
        app.file(
            "(marketing)/admin/middleware.rs",
            "pub fn middleware(ctx: RequestContext, next: Next) {} ",
        );
        let code = generate_routes(&app.root, "app").expect("routes");
        assert!(code.contains(".middleware(\"/\", m"), "{code}");
        assert!(code.contains(".middleware(\"/admin\", m"), "{code}");
        assert_eq!(code.matches(".middleware(\"/admin\"").count(), 2);

        let dynamic = AppDir::new("middleware-dynamic");
        dynamic.file(
            "blog/[slug]/middleware.rs",
            "pub fn middleware(ctx: RequestContext, next: Next) {}",
        );
        let error = generate_routes(&dynamic.root, "app").expect_err("dynamic middleware");
        assert!(
            matches!(error, BuildError::DynamicMiddleware(file) if file == "blog/[slug]/middleware.rs")
        );

        let empty = AppDir::new("middleware-empty");
        let code = generate_routes(&empty.root, "app").expect("empty routes");
        assert!(!code.contains(".middleware("));
    }

    #[test]
    fn writes_the_generated_file() {
        let app = AppDir::new("write");
        app.file(
            "page.rs",
            "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
        );
        let path = write_routes(&app.root, "app").expect("write");
        assert_eq!(path, app.root.join(".ayas/gen/routes.rs"));
        let written = fs::read_to_string(&path).expect("file");
        assert!(written.contains(".page(\"/\""));
    }
}
