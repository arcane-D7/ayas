//! Server: dispatch, SSR responses, tower `Service` and serving on a socket.

use std::cmp::Ordering;
use std::convert::Infallible;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::body::Body as AxumBody;
use ayas_assets::content_type_for;
use ayas_router::RoutePattern;
use http::{Method, Request, Response, StatusCode};
use tower::Service;

use crate::body::Body;
use crate::context::{RequestContext, RequestParts};
use crate::error::ServerError;
use crate::router::{Handler, PageHandler, Router};

const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_CACHE: &str = "no-cache";

#[derive(Clone)]
struct CompiledEntry {
    method: Method,
    pattern: RoutePattern,
    handler: Handler,
}

#[derive(Clone)]
struct StaticDir {
    prefix: String,
    root: PathBuf,
}

#[derive(Clone)]
struct ServerInner {
    entries: Arc<Vec<CompiledEntry>>,
    not_found: Option<PageHandler>,
    static_dirs: Arc<Vec<StaticDir>>,
    timeout: Option<Duration>,
    body_limit: Option<usize>,
}

/// The Ayas HTTP server: compiled routes plus response options.
#[derive(Clone)]
pub struct Server {
    inner: Arc<ServerInner>,
}

impl Server {
    /// Compiles the router patterns and builds the server.
    pub fn new(router: Router) -> Result<Self, ServerError> {
        let mut entries = Vec::with_capacity(router.entries.len());
        for entry in router.entries {
            let pattern = RoutePattern::parse(&entry.pattern).map_err(|err| {
                ServerError::internal(format!("invalid route pattern `{}`: {err}", entry.pattern))
            })?;
            entries.push(CompiledEntry {
                method: entry.method,
                pattern,
                handler: entry.handler,
            });
        }
        entries.sort_by(compare_entries);
        let mut static_dirs = Vec::with_capacity(router.static_dirs.len());
        for (prefix, root) in router.static_dirs {
            let normalized = normalize_prefix(&prefix).ok_or_else(|| {
                ServerError::internal(format!("invalid static prefix `{prefix}`"))
            })?;
            static_dirs.push(StaticDir {
                prefix: normalized,
                root,
            });
        }
        Ok(Self {
            inner: Arc::new(ServerInner {
                entries: Arc::new(entries),
                not_found: router.not_found,
                static_dirs: Arc::new(static_dirs),
                timeout: None,
                body_limit: None,
            }),
        })
    }

    /// Sets a per-request timeout (used while handlers are awaited).
    pub fn timeout(self, duration: Duration) -> Self {
        self.rebuild(|inner| inner.timeout = Some(duration))
    }

    /// Sets the maximum request body size.
    pub fn body_limit(self, bytes: usize) -> Self {
        self.rebuild(|inner| inner.body_limit = Some(bytes))
    }

    fn rebuild(self, mutate: impl FnOnce(&mut ServerInner)) -> Self {
        let mut inner = (*self.inner).clone();
        mutate(&mut inner);
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Handles one request without a socket (used by tests and adapters).
    pub async fn handle(&self, request: Request<Body>) -> Response<Body> {
        let (parts, body) = request.into_parts();
        let axum_request = Request::from_parts(parts, body.into_axum());
        dispatch(&self.inner, axum_request)
            .await
            .map(Body::from_axum)
    }

    /// Binds `addr` and serves every request until the process exits.
    pub async fn serve(self, addr: &str) -> Result<(), ServerError> {
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|err| ServerError::internal(format!("failed to bind {addr}: {err}")))?;
        let inner = Arc::clone(&self.inner);
        let mut app = axum::Router::new().fallback(move |request: axum::extract::Request| {
            let inner = Arc::clone(&inner);
            async move { dispatch(&inner, request).await }
        });
        if let Some(limit) = self.inner.body_limit {
            app = app.layer(axum::extract::DefaultBodyLimit::max(limit));
        }
        axum::serve(listener, app)
            .await
            .map_err(|err| ServerError::internal(format!("server failed: {err}")))
    }

    /// Runs [`Server::serve`] on a new current-thread tokio runtime and blocks.
    ///
    /// Convenience entry point for binaries that do not depend on tokio directly.
    pub fn serve_blocking(self, addr: &str) -> Result<(), ServerError> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|err| ServerError::internal(format!("failed to start runtime: {err}")))?;
        runtime.block_on(self.serve(addr))
    }
}

impl Service<Request<Body>> for Server {
    type Response = Response<Body>;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: Request<Body>) -> Self::Future {
        let server = self.clone();
        Box::pin(async move { Ok(server.handle(request).await) })
    }
}

impl std::fmt::Debug for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Server")
            .field("routes", &self.inner.entries.len())
            .finish_non_exhaustive()
    }
}

fn compare_entries(left: &CompiledEntry, right: &CompiledEntry) -> Ordering {
    let left_segments = left.pattern.segments();
    let right_segments = right.pattern.segments();
    let max = left_segments.len().max(right_segments.len());
    for index in 0..max {
        let left_rank = left_segments
            .get(index)
            .map_or(0, ayas_router::Segment::rank);
        let right_rank = right_segments
            .get(index)
            .map_or(0, ayas_router::Segment::rank);
        let ordering = left_rank.cmp(&right_rank);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.pattern
        .pattern()
        .cmp(right.pattern.pattern())
        .then_with(|| left.method.as_str().cmp(right.method.as_str()))
}

async fn dispatch(
    inner: &ServerInner,
    request: axum::extract::Request,
) -> axum::response::Response {
    let (parts, axum_body) = request.into_parts();
    let limit = inner.body_limit.unwrap_or(1 << 20);
    let mut body = match axum::body::to_bytes(axum_body, limit).await {
        Ok(bytes) => bytes.to_vec(),
        Err(_) => {
            return text_response(StatusCode::PAYLOAD_TOO_LARGE, "Request body too large");
        }
    };
    let method = parts.method.clone();
    let path = parts.uri.path().to_owned();
    let query = parts.uri.query().map(str::to_owned);
    let mut matched_path = false;
    let mut allowed: Vec<Method> = Vec::new();
    for entry in inner.entries.iter() {
        let Some(params) = entry.pattern.match_path(&path) else {
            continue;
        };
        matched_path = true;
        let is_page = matches!(entry.handler, Handler::Page(_));
        let method_matches = entry.method == method
            || (method == Method::HEAD && entry.method == Method::GET && is_page);
        if method_matches {
            let context = RequestContext::new(RequestParts {
                method,
                path,
                params,
                query,
                headers: parts.headers.clone(),
                body: std::mem::take(&mut body),
            });
            return run_entry(inner, entry, &context).await;
        }
        collect_allowed(&mut allowed, entry, is_page);
    }
    if matched_path {
        return method_not_allowed(&allowed);
    }
    if let Some(response) = serve_static(inner, &path) {
        return response;
    }
    let context = RequestContext::new(RequestParts {
        method,
        path,
        params: Default::default(),
        query,
        headers: parts.headers.clone(),
        body,
    });
    match &inner.not_found {
        Some(handler) => {
            page_response(handler, &context, StatusCode::NOT_FOUND, inner.timeout).await
        }
        None => text_response(StatusCode::NOT_FOUND, "Not Found"),
    }
}

fn collect_allowed(allowed: &mut Vec<Method>, entry: &CompiledEntry, is_page: bool) {
    if !allowed.contains(&entry.method) {
        allowed.push(entry.method.clone());
    }
    if is_page && entry.method == Method::GET && !allowed.contains(&Method::HEAD) {
        allowed.push(Method::HEAD);
    }
}

async fn run_entry(
    inner: &ServerInner,
    entry: &CompiledEntry,
    context: &RequestContext,
) -> axum::response::Response {
    match &entry.handler {
        Handler::Page(handler) => {
            page_response(handler, context, StatusCode::OK, inner.timeout).await
        }
        Handler::Api(handler) => api_response(handler, context, inner.timeout).await,
    }
}

async fn page_response(
    handler: &PageHandler,
    context: &RequestContext,
    status: StatusCode,
    timeout: Option<Duration>,
) -> axum::response::Response {
    let result = with_timeout(timeout, || handler(context)).await;
    match result {
        Ok(node) => {
            let body = if context.method() == Method::HEAD {
                AxumBody::empty()
            } else {
                AxumBody::from(ayas_render_ssr::render_document(&node))
            };
            response_with(status, "text/html; charset=utf-8", body)
        }
        Err(err) => text_response(err.status(), err.message()),
    }
}

async fn api_response(
    handler: &crate::router::ApiHandler,
    context: &RequestContext,
    timeout: Option<Duration>,
) -> axum::response::Response {
    let result = with_timeout(timeout, || handler(context)).await;
    match result {
        Ok(response) => response.map(Body::into_axum),
        Err(err) => text_response(err.status(), err.message()),
    }
}

async fn with_timeout<R>(
    timeout: Option<Duration>,
    action: impl FnOnce() -> Result<R, ServerError>,
) -> Result<R, ServerError> {
    match timeout {
        Some(duration) => match tokio::time::timeout(duration, async { action() }).await {
            Ok(result) => result,
            Err(_) => Err(ServerError::new(
                StatusCode::REQUEST_TIMEOUT,
                "request timed out",
            )),
        },
        None => action(),
    }
}

fn text_response(status: StatusCode, text: &str) -> axum::response::Response {
    response_with(
        status,
        "text/plain; charset=utf-8",
        AxumBody::from(text.to_owned()),
    )
}

fn response_with(
    status: StatusCode,
    content_type: &'static str,
    body: AxumBody,
) -> axum::response::Response {
    let mut response = axum::response::Response::new(body);
    *response.status_mut() = status;
    if let Ok(value) = http::HeaderValue::from_str(content_type) {
        response
            .headers_mut()
            .insert(http::header::CONTENT_TYPE, value);
    }
    response
}

fn method_not_allowed(allowed: &[Method]) -> axum::response::Response {
    let mut response = text_response(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed");
    let value = allowed
        .iter()
        .map(Method::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if let Ok(value) = http::HeaderValue::from_str(&value) {
        response.headers_mut().insert(http::header::ALLOW, value);
    }
    response
}

fn normalize_prefix(prefix: &str) -> Option<String> {
    if !prefix.starts_with('/') || prefix.contains("..") {
        return None;
    }
    let trimmed = prefix.trim_end_matches('/');
    if trimmed.is_empty() {
        Some("/".to_owned())
    } else {
        Some(trimmed.to_owned())
    }
}

fn static_relative<'a>(prefix: &str, path: &'a str) -> Option<&'a str> {
    if prefix == "/" {
        return Some(path.trim_start_matches('/'));
    }
    if path == prefix {
        return Some("");
    }
    path.strip_prefix(prefix)?.strip_prefix('/')
}

fn serve_static(inner: &ServerInner, path: &str) -> Option<axum::response::Response> {
    for dir in inner.static_dirs.iter() {
        let Some(relative) = static_relative(&dir.prefix, path) else {
            continue;
        };
        if relative.is_empty() {
            continue;
        }
        if relative.split('/').any(|part| {
            part.is_empty()
                || part == "."
                || part == ".."
                || part.contains('\\')
                || part.contains('%')
        }) {
            continue;
        }
        let candidate = dir.root.join(relative);
        let Ok(resolved) = std::fs::canonicalize(&candidate) else {
            continue;
        };
        let Ok(root) = std::fs::canonicalize(&dir.root) else {
            continue;
        };
        if !resolved.starts_with(&root) || !resolved.is_file() {
            continue;
        }
        let Ok(bytes) = std::fs::read(&resolved) else {
            continue;
        };
        let mut response = axum::response::Response::new(AxumBody::from(bytes));
        if let Ok(value) = http::HeaderValue::from_str(content_type_for(relative)) {
            response
                .headers_mut()
                .insert(http::header::CONTENT_TYPE, value);
        }
        let cache = if relative.starts_with("assets/") {
            IMMUTABLE
        } else {
            NO_CACHE
        };
        response.headers_mut().insert(
            http::header::CACHE_CONTROL,
            http::HeaderValue::from_static(cache),
        );
        return Some(response);
    }
    None
}
