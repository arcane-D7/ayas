//! Static site export: render routes through the server and write HTML files.

use std::fs;
use std::path::Path;

use http::{Method, Request, StatusCode};

use crate::body::Body;
use crate::error::ServerError;
use crate::router::Router;
use crate::server::Server;

/// Renders each GET route and writes `<out_dir>/<route>/index.html` (`/` becomes
/// `<out_dir>/index.html`). Returns the number of files written.
pub fn export_static(
    router: Router,
    routes: &[&str],
    out_dir: &Path,
) -> Result<usize, ServerError> {
    export_site(router, routes, &[], out_dir)
}

/// Exports static pages and PPR shells, with static routes taking precedence.
pub fn export_site(
    router: Router,
    static_routes: &[&str],
    ppr_routes: &[&str],
    out_dir: &Path,
) -> Result<usize, ServerError> {
    let server = Server::new(router)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|err| ServerError::internal(format!("failed to start runtime: {err}")))?;
    let mut count = 0usize;
    for route in static_routes {
        let html = render_route(&runtime, &server, route)?;
        write_page(out_dir, route, &html)?;
        count += 1;
    }
    for route in ppr_routes {
        if static_routes.contains(route) {
            continue;
        }
        let html = server
            .ppr_shell_route(route)?
            .ok_or_else(|| ServerError::internal(format!("PPR route {route} is not registered")))?;
        write_page(out_dir, route, &html)?;
        count += 1;
    }
    Ok(count)
}

fn render_route(
    runtime: &tokio::runtime::Runtime,
    server: &Server,
    route: &str,
) -> Result<String, ServerError> {
    let request = Request::builder()
        .method(Method::GET)
        .uri(route)
        .body(Body::empty())
        .map_err(|err| ServerError::internal(format!("invalid static route {route}: {err}")))?;
    let response = runtime.block_on(server.handle(request));
    if response.status() != StatusCode::OK {
        return Err(ServerError::internal(format!(
            "static route {route} returned {}",
            response.status()
        )));
    }
    runtime
        .block_on(response.into_body().into_string())
        .map_err(|err| ServerError::internal(format!("failed to read {route}: {err}")))
}

fn write_page(out_dir: &Path, route: &str, html: &str) -> Result<(), ServerError> {
    let trimmed = route.trim_matches('/');
    let mut dir = out_dir.to_path_buf();
    if !trimmed.is_empty() {
        for segment in trimmed.split('/') {
            if segment.is_empty() || segment == ".." || segment == "." {
                return Err(ServerError::internal(format!(
                    "unsafe static route {route}"
                )));
            }
            dir.push(segment);
        }
    }
    fs::create_dir_all(&dir).map_err(|err| {
        ServerError::internal(format!("failed to create {}: {err}", dir.display()))
    })?;
    let path = dir.join("index.html");
    fs::write(&path, html)
        .map_err(|err| ServerError::internal(format!("failed to write {}: {err}", path.display())))
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use ayas_core::Node;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "ayas-ssg-{tag}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn writes_static_pages_for_static_routes() {
        let out = temp_dir("pages");
        let router = Router::new()
            .page("/", |_ctx| Ok(Node::text("home")))
            .page("/about", |_ctx| Ok(Node::text("about")));
        let count = export_static(router, &["/", "/about"], &out).expect("export");
        assert_eq!(count, 2);
        assert_eq!(
            fs::read_to_string(out.join("index.html")).expect("index"),
            "<!DOCTYPE html>home"
        );
        assert_eq!(
            fs::read_to_string(out.join("about/index.html")).expect("about"),
            "<!DOCTYPE html>about"
        );
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn exports_static_html_and_ppr_shell_without_duplicate_routes() {
        let out = temp_dir("ppr");
        let router = Router::new()
            .page("/static", |_ctx| Ok(Node::text("full static content")))
            .page_ppr("/preview", |_ctx| {
                Ok(Node::suspense(Node::text("Loading preview..."), || {
                    Node::text("Streamed hole")
                }))
            });
        let count =
            export_site(router, &["/static"], &["/preview", "/static"], &out).expect("export site");
        assert_eq!(count, 2);
        let static_html = fs::read_to_string(out.join("static/index.html")).expect("static");
        assert!(static_html.contains("full static content"));
        let preview = fs::read_to_string(out.join("preview/index.html")).expect("preview");
        assert!(preview.contains("<ayas-suspense data-ayas-hole=\"0\">"));
        assert!(preview.contains("Loading preview..."));
        assert!(!preview.contains("Streamed hole"));
        let _ = fs::remove_dir_all(out);
    }

    #[test]
    fn unknown_or_failing_routes_error() {
        let out = temp_dir("fail");
        let router = Router::new().page("/boom", |_ctx| Err(ServerError::internal("no")));
        let error = export_static(router, &["/boom"], &out).expect_err("error route");
        assert!(error.to_string().contains("returned 500"), "{error}");
        let router = Router::new();
        let error = export_static(router, &["/missing"], &out).expect_err("404 route");
        assert!(error.to_string().contains("returned 404"), "{error}");
        let _ = fs::remove_dir_all(out);
    }
}
