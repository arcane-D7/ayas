//! HTML build error overlay served on the public development address.

use std::net::TcpListener;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::any;

use crate::diagnostics::Diagnostic;

/// Escapes text for safe insertion into HTML.
pub fn escape_html(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&#39;".to_owned(),
            _ => ch.to_string(),
        })
        .collect()
}

/// Renders a self-contained page containing compiler errors and warnings.
pub fn render_overlay_page(diagnostics: &[Diagnostic], hmr_url: Option<&str>) -> String {
    let mut html = String::from(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Ayas build error</title><style>body{margin:0;padding:2rem;background:#111827;color:#e5e7eb;font:15px ui-monospace,monospace}main{max-width:1000px;margin:auto}h1{color:#fca5a5}.diagnostic{background:#1f2937;border-left:4px solid #ef4444;padding:1rem;margin:1rem 0}.warning{border-color:#f59e0b}.meta{color:#9ca3af}pre{overflow:auto;background:#111827;padding:1rem;white-space:pre-wrap}</style></head><body><main><h1>Ayas build error</h1>",
    );
    if diagnostics.is_empty() {
        html.push_str("<p>Build failed</p>");
    } else {
        for level in ["error", "warning"] {
            for diagnostic in diagnostics.iter().filter(|item| item.level == level) {
                render_diagnostic(&mut html, diagnostic);
            }
        }
    }
    if let Some(url) = hmr_url {
        html.push_str("<script src=\"");
        html.push_str(&escape_html(url.trim_end_matches('/')));
        html.push_str("/__ayas/hmr.js\"></script>");
    }
    html.push_str("</main></body></html>");
    html
}

fn render_diagnostic(html: &mut String, diagnostic: &Diagnostic) {
    let class = if diagnostic.level == "warning" {
        "diagnostic warning"
    } else {
        "diagnostic"
    };
    html.push_str(&format!(
        "<section class=\"{class}\"><strong>{}</strong>",
        escape_html(&diagnostic.level)
    ));
    if let Some(code) = &diagnostic.code {
        html.push_str(" <strong>");
        html.push_str(&escape_html(code));
        html.push_str("</strong>");
    }
    html.push_str("<p>");
    html.push_str(&escape_html(&diagnostic.message));
    html.push_str("</p>");
    if let Some(file) = &diagnostic.file {
        let line = diagnostic
            .line
            .map(|n| n.to_string())
            .unwrap_or_else(|| "?".into());
        let column = diagnostic
            .column
            .map(|n| n.to_string())
            .unwrap_or_else(|| "?".into());
        html.push_str(&format!(
            "<div class=\"meta\">{}:{line}:{column}</div>",
            escape_html(file)
        ));
    }
    if let Some(snippet) = diagnostic
        .snippet
        .as_deref()
        .or_else(|| (!diagnostic.rendered.is_empty()).then_some(diagnostic.rendered.as_str()))
    {
        html.push_str("<pre>");
        html.push_str(&escape_html(snippet));
        html.push_str("</pre>");
    }
    html.push_str("</section>");
}

#[derive(Clone)]
struct OverlayState {
    diagnostics: Arc<Mutex<Vec<Diagnostic>>>,
    hmr_url: Option<String>,
}

/// A background HTTP server that serves the current build overlay.
pub struct OverlayServer {
    diagnostics: Arc<Mutex<Vec<Diagnostic>>>,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl OverlayServer {
    /// Starts serving the overlay at the requested host and port.
    pub fn start(
        host: &str,
        port: u16,
        diagnostics: Vec<Diagnostic>,
        hmr_url: Option<String>,
    ) -> Result<Self, String> {
        let listener = TcpListener::bind(format!("{host}:{port}"))
            .map_err(|err| format!("failed to bind overlay: {err}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|err| format!("failed to configure overlay listener: {err}"))?;
        let state = Arc::new(Mutex::new(diagnostics));
        let (shutdown_tx, thread, ready_rx) =
            spawn_overlay_thread(listener, state.clone(), hmr_url)?;
        match ready_rx.recv_timeout(std::time::Duration::from_secs(3)) {
            Ok(Ok(())) => Ok(Self {
                diagnostics: state,
                shutdown: Some(shutdown_tx),
                thread: Some(thread),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(format!("failed to start overlay: {err}"))
            }
            Err(err) => {
                let _ = thread.join();
                Err(format!("overlay startup timed out: {err}"))
            }
        }
    }

    /// Replaces the diagnostics shown by subsequent requests.
    pub fn update(&self, diagnostics: Vec<Diagnostic>) {
        if let Ok(mut current) = self.diagnostics.lock() {
            *current = diagnostics;
        }
    }

    /// Stops the server and joins its thread, releasing the bound port.
    pub fn stop(mut self) {
        self.shutdown.take().map(|sender| sender.send(()));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

type OverlayStartup = (
    tokio::sync::oneshot::Sender<()>,
    JoinHandle<()>,
    mpsc::Receiver<Result<(), String>>,
);

fn spawn_overlay_thread(
    listener: TcpListener,
    diagnostics: Arc<Mutex<Vec<Diagnostic>>>,
    hmr_url: Option<String>,
) -> Result<OverlayStartup, String> {
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let thread = thread::Builder::new()
        .name("ayas-overlay".to_owned())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(err) => {
                    let _ = ready_tx.send(Err(err.to_string()));
                    return;
                }
            };
            runtime.block_on(async move {
                let listener = match tokio::net::TcpListener::from_std(listener) {
                    Ok(listener) => listener,
                    Err(err) => {
                        let _ = ready_tx.send(Err(err.to_string()));
                        return;
                    }
                };
                let app =
                    axum::Router::new()
                        .fallback(any(serve_overlay))
                        .with_state(OverlayState {
                            diagnostics,
                            hmr_url,
                        });
                let _ = ready_tx.send(Ok(()));
                let _ = axum::serve(listener, app)
                    .with_graceful_shutdown(async {
                        let _ = shutdown_rx.await;
                    })
                    .await;
            });
        })
        .map_err(|err| format!("failed to spawn overlay thread: {err}"))?;
    Ok((shutdown_tx, thread, ready_rx))
}

async fn serve_overlay(State(state): State<OverlayState>) -> impl IntoResponse {
    let items = state
        .diagnostics
        .lock()
        .map(|items| items.clone())
        .unwrap_or_default();
    let page = render_overlay_page(&items, state.hmr_url.as_deref());
    (
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        page,
    )
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::{OverlayServer, render_overlay_page};
    use crate::diagnostics::Diagnostic;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;

    fn diagnostic() -> Diagnostic {
        Diagnostic {
            level: "error".into(),
            code: Some("E0308".into()),
            message: "<script>alert(1)</script>".into(),
            file: Some("app/page.rs".into()),
            line: Some(4),
            column: Some(2),
            snippet: Some("bad".into()),
            rendered: String::new(),
        }
    }

    #[test]
    fn renders_escaped_details_and_hmr_client() {
        let page = render_overlay_page(&[diagnostic()], Some("http://localhost:9000"));
        assert!(page.contains("<title>Ayas build error</title>"));
        assert!(!page.contains("<script>alert(1)</script>"));
        assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(page.contains("E0308") && page.contains("app/page.rs:4:2"));
        assert!(page.contains("http://localhost:9000/__ayas/hmr.js"));
    }

    #[test]
    fn serves_overlay_and_releases_port_on_stop() {
        let reservation = TcpListener::bind("127.0.0.1:0").expect("reserve port");
        let port = reservation.local_addr().expect("address").port();
        drop(reservation);
        let server = OverlayServer::start("127.0.0.1", port, vec![diagnostic()], None)
            .expect("start overlay");
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout");
        write!(
            stream,
            "GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .expect("request");
        let mut reply = String::new();
        stream.read_to_string(&mut reply).expect("read");
        assert!(
            reply.contains("200 OK")
                && reply.contains("Ayas build error")
                && reply.contains("app/page.rs")
        );
        server.stop();
        assert!(TcpListener::bind(("127.0.0.1", port)).is_ok());
    }
}
