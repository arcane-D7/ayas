//! Loopback WebSocket transport for development-time hot module updates.

use std::io;
use std::net::TcpListener as StdListener;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::diagnostics::Diagnostic;
use std::thread::{self, JoinHandle};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::get;
use tokio::sync::{broadcast, oneshot};

type ProviderFactory =
    Box<dyn FnOnce(Arc<Mutex<HmrStatus>>) -> Arc<dyn ayas_mcp::provider::AgentProvider> + Send>;

const HMR_CLIENT_JS: &str = r#"(()=>{const origin=new URL(document.currentScript.src);function connect(){const ws=new WebSocket(`ws://${origin.host}/__ayas/hmr`);ws.onmessage=event=>{let data;try{data=JSON.parse(event.data)}catch{return}if(data.type==='css'){document.querySelectorAll('link[rel=\"stylesheet\"]').forEach(link=>{const url=new URL(link.href);url.searchParams.set('hmr',Date.now());link.href=url.href})}else if(data.type==='reload'){location.reload()}else if(data.type==='error'){let overlay=document.getElementById('ayas-overlay');if(!overlay){overlay=document.createElement('div');overlay.id='ayas-overlay';overlay.style.cssText='position:fixed;top:0;left:0;width:100%;padding:16px;box-sizing:border-box;font-family:monospace;background:#300;color:#fff;white-space:pre-wrap;z-index:99999';document.body.appendChild(overlay)}overlay.textContent=data.message}else if(data.type==='ok'){document.getElementById('ayas-overlay')?.remove()}};ws.onclose=()=>setTimeout(connect,500)}connect()})();"#;

/// Current build status exposed by the HMR HTTP endpoint.
#[derive(Debug, Clone, Serialize)]
pub struct HmrStatus {
    /// Build state: `ok`, `building` or `error`.
    pub state: String,
    /// Current error diagnostics.
    pub errors: Vec<Diagnostic>,
    /// Current warning diagnostics.
    pub warnings: Vec<Diagnostic>,
}

/// A running loopback HMR server and its broadcast channel.
#[derive(Clone)]
pub struct HmrHandle {
    port: u16,
    tx: broadcast::Sender<String>,
    shutdown: Arc<Mutex<Option<oneshot::Sender<()>>>>,
    thread: Arc<Mutex<Option<JoinHandle<()>>>>,
    status: Arc<Mutex<HmrStatus>>,
}

impl HmrHandle {
    /// Starts a WebSocket and JavaScript server on an available loopback port.
    pub fn start() -> io::Result<Self> {
        Self::start_inner(None, None)
    }

    /// Starts HMR and mounts the authenticated MCP router on the same listener.
    pub fn start_with_agent<F>(
        root: std::path::PathBuf,
        logs: Arc<Mutex<std::collections::VecDeque<String>>>,
        factory: F,
    ) -> io::Result<Self>
    where
        F: FnOnce(Arc<Mutex<HmrStatus>>) -> Arc<dyn ayas_mcp::provider::AgentProvider>
            + Send
            + 'static,
    {
        let _ = logs;
        Self::start_inner(Some(Box::new(factory)), Some(root))
    }

    fn start_inner(
        factory: Option<ProviderFactory>,
        root: Option<std::path::PathBuf>,
    ) -> io::Result<Self> {
        let listener = StdListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let (tx, _) = broadcast::channel(32);
        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(io::Error::other)?;
        let server_tx = tx.clone();
        let status = Arc::new(Mutex::new(HmrStatus {
            state: "ok".into(),
            errors: Vec::new(),
            warnings: Vec::new(),
        }));
        let server_status = Arc::clone(&status);
        let provider = factory.map(|build| build(Arc::clone(&status)));
        let agent_root = root;
        let thread = thread::Builder::new()
            .name("ayas-hmr".to_owned())
            .spawn(move || {
                runtime.block_on(async move {
                    let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
                        return;
                    };
                    let mut app =
                        axum::Router::new()
                            .route("/__ayas/hmr.js", get(client_js))
                            .route(
                                "/__ayas/status",
                                get(move || status_response(Arc::clone(&server_status))),
                            )
                            .route(
                                "/__ayas/hmr",
                                get(move |upgrade: WebSocketUpgrade| {
                                    let rx = server_tx.subscribe();
                                    async move {
                                        upgrade.on_upgrade(move |socket| websocket(socket, rx))
                                    }
                                }),
                            );
                    if let (Some(provider), Some(root)) = (provider, agent_root) {
                        app = app.merge(ayas_mcp::http::router(provider, root));
                    }
                    let _ = axum::serve(listener, app)
                        .with_graceful_shutdown(async {
                            let _ = shutdown_rx.await;
                        })
                        .await;
                });
            })?;
        Ok(Self {
            port,
            tx,
            shutdown: Arc::new(Mutex::new(Some(shutdown_tx))),
            thread: Arc::new(Mutex::new(Some(thread))),
            status,
        })
    }

    /// Returns the selected loopback port.
    pub fn port(&self) -> u16 {
        self.port
    }
    /// Replaces the build status and separates errors from warnings.
    pub fn set_status(&self, state: &str, diagnostics: Vec<Diagnostic>) {
        let errors = diagnostics
            .iter()
            .filter(|item| item.level == "error")
            .cloned()
            .collect();
        let warnings = diagnostics
            .into_iter()
            .filter(|item| item.level == "warning")
            .collect();
        if let Ok(mut status) = self.status.lock() {
            *status = HmrStatus {
                state: state.to_owned(),
                errors,
                warnings,
            };
        }
    }

    /// Returns a snapshot of the current build status.
    pub fn status(&self) -> HmrStatus {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or(HmrStatus {
                state: "error".into(),
                errors: Vec::new(),
                warnings: Vec::new(),
            })
    }

    /// Broadcasts a stylesheet cache-bust event.
    pub fn broadcast_css(&self) {
        let _ = self.tx.send(r#"{"type":"css"}"#.to_owned());
    }
    /// Broadcasts a full-page reload event.
    pub fn broadcast_reload(&self) {
        let _ = self.tx.send(r#"{"type":"reload"}"#.to_owned());
    }
    /// Broadcasts a build error for display in the browser overlay.
    pub fn broadcast_error(&self, message: &str) {
        let _ = self
            .tx
            .send(serde_json::json!({"type":"error", "message":message}).to_string());
    }
    /// Broadcasts a successful build event to clear the browser overlay.
    pub fn broadcast_ok(&self) {
        let _ = self.tx.send(r#"{"type":"ok"}"#.to_owned());
    }
}

impl Drop for HmrHandle {
    fn drop(&mut self) {
        if Arc::strong_count(&self.thread) != 1 {
            return;
        }
        if let Ok(mut shutdown) = self.shutdown.lock()
            && let Some(sender) = shutdown.take()
        {
            let _ = sender.send(());
        }
        if let Ok(mut thread) = self.thread.lock()
            && let Some(handle) = thread.take()
        {
            let _ = handle.join();
        }
    }
}

async fn status_response(status: Arc<Mutex<HmrStatus>>) -> impl IntoResponse {
    let body = status
        .lock()
        .map(|value| serde_json::to_string(&*value).unwrap_or_else(|_| "{}".into()))
        .unwrap_or_else(|_| "{}".into());
    (
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        body,
    )
}

async fn client_js() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "application/javascript")],
        HMR_CLIENT_JS,
    )
}

async fn websocket(mut socket: WebSocket, mut rx: broadcast::Receiver<String>) {
    if socket
        .send(Message::Text(r#"{"type":"connected"}"#.into()))
        .await
        .is_err()
    {
        return;
    }
    loop {
        match rx.recv().await {
            Ok(message) => {
                if socket.send(Message::Text(message.into())).await.is_err() {
                    break;
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
}
