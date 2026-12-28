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
use axum::extract::FromRequestParts;
use ayas_assets::content_type_for;
use ayas_router::RoutePattern;
use http::{Method, Request, Response, StatusCode};
use tower::Service;

use crate::body::Body;
use crate::context::{RequestContext, RequestParts};
use crate::error::ServerError;
use crate::insights::RequestInsights;
use crate::middleware::Next;
use crate::router::{Handler, PageHandler, Router};

const IMMUTABLE: &str = "public, max-age=31536000, immutable";
const NO_CACHE: &str = "no-cache";

#[derive(Clone)]
pub(crate) struct CompiledEntry {
    pub method: Method,
    pub pattern: RoutePattern,
    pub handler: Handler,
}

#[derive(Clone)]
struct CompiledMiddleware {
    prefix: String,
    segments: usize,
    handler: crate::router::MiddlewareHandler,
}

#[derive(Clone)]
struct StaticDir {
    prefix: String,
    root: PathBuf,
}

#[derive(Clone)]
pub(crate) struct ServerInner {
    pub entries: Arc<Vec<CompiledEntry>>,
    not_found: Option<PageHandler>,
    static_dirs: Arc<Vec<StaticDir>>,
    middlewares: Arc<Vec<CompiledMiddleware>>,
    pub(super) timeout: Option<Duration>,
    body_limit: Option<usize>,
    hmr_url: Option<String>,
    pub(super) insights: Option<RequestInsights>,
}

/// The Ayas HTTP server: compiled routes plus response options.
#[derive(Clone)]
pub struct Server {
    pub(crate) inner: Arc<ServerInner>,
}

impl Server {
    /// Compiles the router patterns and builds the server.
    pub fn new(router: Router) -> Result<Self, ServerError> {
        let hmr_url = std::env::var("AYAS_DEV_HMR_URL")
            .ok()
            .filter(|url| !url.is_empty());
        Self::with_hmr_url(router, hmr_url)
    }

    /// Compiles routes and injects a development HMR client when `url` is provided.
    pub fn with_hmr_url(router: Router, url: Option<String>) -> Result<Self, ServerError> {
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
            let normalized = crate::head::normalize_prefix(&prefix).ok_or_else(|| {
                ServerError::internal(format!("invalid static prefix `{prefix}`"))
            })?;
            static_dirs.push(StaticDir {
                prefix: normalized,
                root,
            });
        }
        let mut middlewares = Vec::with_capacity(router.middlewares.len());
        for (prefix, handler) in router.middlewares {
            let normalized =
                crate::head::normalize_middleware_prefix(&prefix).ok_or_else(|| {
                    ServerError::internal(format!("invalid middleware prefix `{prefix}`"))
                })?;
            let segments = normalized
                .split('/')
                .filter(|part| !part.is_empty())
                .count();
            middlewares.push(CompiledMiddleware {
                prefix: normalized,
                segments,
                handler,
            });
        }
        middlewares.sort_by_key(|middleware| middleware.segments);
        Ok(Self {
            inner: Arc::new(ServerInner {
                entries: Arc::new(entries),
                not_found: router.not_found,
                static_dirs: Arc::new(static_dirs),
                middlewares: Arc::new(middlewares),
                timeout: None,
                body_limit: None,
                hmr_url: url.filter(|value| !value.is_empty()),
                insights: None,
            }),
        })
    }

    /// Enables or disables the bounded development request-insights ring.
    pub fn with_request_insights(self, enabled: bool) -> Self {
        self.rebuild(|inner| {
            inner.insights = enabled.then(RequestInsights::new);
        })
    }

    /// Enables insights with a custom capacity for deterministic tests.
    #[doc(hidden)]
    pub fn with_request_insights_capacity(self, capacity: usize) -> Self {
        self.rebuild(|inner| inner.insights = Some(RequestInsights::with_capacity(capacity)))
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
        let method = request.method().clone();
        let (parts, body) = request.into_parts();
        let path = parts.uri.path().to_owned();
        let axum_request = Request::from_parts(parts, body.into_axum());
        let response =
            crate::insights::run_request(&self.inner, axum_request, &method, &path).await;
        crate::head::suppress_body(&method, response).map(Body::from_axum)
    }

    /// Binds `addr` and serves every request until the process exits.
    pub async fn serve(self, addr: &str) -> Result<(), ServerError> {
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|err| ServerError::internal(format!("failed to bind {addr}: {err}")))?;
        let mut serving_inner = (*self.inner).clone();
        if serving_inner.insights.is_none() && crate::insights::dev_hmr_enabled() {
            serving_inner.insights = Some(RequestInsights::new());
        }
        let inner = Arc::new(serving_inner);
        let mut app = axum::Router::new().fallback(move |request: axum::extract::Request| {
            let inner = Arc::clone(&inner);
            async move {
                let method = request.method().clone();
                let path = request.uri().path().to_owned();
                let response = crate::insights::run_request(&inner, request, &method, &path).await;
                crate::head::suppress_body(&method, response)
            }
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

pub(super) async fn dispatch(
    inner: &ServerInner,
    request: axum::extract::Request,
) -> axum::response::Response {
    let (mut parts, axum_body) = request.into_parts();
    if parts.method == Method::GET
        && let Some(entry) = inner.entries.iter().find(|entry| {
            entry.method == Method::GET
                && matches!(entry.handler, Handler::Ws(_))
                && entry.pattern.match_path(parts.uri.path()).is_some()
        })
    {
        let handler = match &entry.handler {
            Handler::Ws(handler) => Arc::clone(handler),
            _ => {
                return text_response(StatusCode::INTERNAL_SERVER_ERROR, "invalid websocket route");
            }
        };
        let context = RequestContext::new(RequestParts {
            method: parts.method.clone(),
            path: parts.uri.path().to_owned(),
            params: entry
                .pattern
                .match_path(parts.uri.path())
                .unwrap_or_default(),
            query: parts.uri.query().map(str::to_owned),
            headers: parts.headers.clone(),
            body: Vec::new(),
        });
        match axum::extract::ws::WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
            Ok(upgrade) => {
                return upgrade.on_upgrade(move |socket| async move {
                    handler(&context, crate::ws::WsSocket::new(socket)).await;
                });
            }
            Err(_) => {
                return text_response(StatusCode::BAD_REQUEST, "websocket upgrade required");
            }
        }
    }
    let limit = inner.body_limit.unwrap_or(1 << 20);
    let body = match axum::body::to_bytes(axum_body, limit).await {
        Ok(bytes) => bytes.to_vec(),
        Err(_) => return text_response(StatusCode::PAYLOAD_TOO_LARGE, "Request body too large"),
    };
    dispatch_ready(inner, parts, body)
}

fn dispatch_ready(
    inner: &ServerInner,
    parts: http::request::Parts,
    body: Vec<u8>,
) -> axum::response::Response {
    let method = parts.method.clone();
    let path = parts.uri.path().to_owned();
    let query = parts.uri.query().map(str::to_owned);
    let path_matches = inner
        .entries
        .iter()
        .filter_map(|entry| {
            entry
                .pattern
                .match_path(&path)
                .map(|params| (entry, params))
        })
        .collect::<Vec<_>>();
    let matched = path_matches.iter().find_map(|(entry, params)| {
        let is_page = matches!(
            entry.handler,
            Handler::Page(_)
                | Handler::PprPage(_)
                | Handler::PprAsyncPage(_)
                | Handler::PageCached(_, _)
        );
        let method_matches = entry.method == method
            || (method == Method::HEAD && entry.method == Method::GET && is_page);
        method_matches.then(|| ((*entry).clone(), params.clone()))
    });
    let (params, selected) = match matched {
        Some((entry, params)) => (params, Some(entry)),
        None if !path_matches.is_empty() => return method_mismatch(inner, parts, body),
        None => (Default::default(), None),
    };
    let context = RequestContext::new(RequestParts {
        method,
        path: path.clone(),
        params,
        query,
        headers: parts.headers,
        body,
    });
    let terminal_inner = inner.clone();
    let terminal = Next::new(move |ctx| match &selected {
        Some(entry) => terminal_entry(&terminal_inner, entry, &ctx),
        None => terminal_missing(&terminal_inner, &ctx, &path),
    });
    apply_middlewares(inner, &context, terminal)
        .unwrap_or_else(|error| plain_response(error.status(), error.message()))
        .map(Body::into_axum)
}

fn method_mismatch(
    inner: &ServerInner,
    parts: http::request::Parts,
    body: Vec<u8>,
) -> axum::response::Response {
    let path = parts.uri.path();
    let mut allowed = Vec::new();
    for entry in inner
        .entries
        .iter()
        .filter(|entry| entry.pattern.match_path(path).is_some())
    {
        collect_allowed(
            &mut allowed,
            entry,
            matches!(
                entry.handler,
                Handler::Page(_)
                    | Handler::PprPage(_)
                    | Handler::PprAsyncPage(_)
                    | Handler::PageCached(_, _)
            ),
        );
    }
    let params = inner
        .entries
        .iter()
        .find_map(|entry| entry.pattern.match_path(path))
        .unwrap_or_default();
    let context = RequestContext::new(RequestParts {
        method: parts.method,
        path: path.to_owned(),
        params,
        query: parts.uri.query().map(str::to_owned),
        headers: parts.headers,
        body,
    });
    let terminal = Next::new(move |_| Ok(method_not_allowed(&allowed)));
    apply_middlewares(inner, &context, terminal)
        .unwrap_or_else(|error| plain_response(error.status(), error.message()))
        .map(Body::into_axum)
}

fn apply_middlewares(
    inner: &ServerInner,
    context: &RequestContext,
    mut next: crate::middleware::Next,
) -> Result<Response<Body>, ServerError> {
    let matching = inner
        .middlewares
        .iter()
        .filter(|middleware| {
            middleware.prefix == "/"
                || context.path() == middleware.prefix
                || context
                    .path()
                    .starts_with(&format!("{}/", middleware.prefix))
        })
        .collect::<Vec<_>>();
    for middleware in matching.into_iter().rev() {
        let handler = Arc::clone(&middleware.handler);
        let continuation = next.clone();
        next = crate::middleware::Next::new(move |ctx| handler(ctx, continuation.clone()));
    }
    next.run(context.clone())
}

fn terminal_entry(
    inner: &ServerInner,
    entry: &CompiledEntry,
    context: &RequestContext,
) -> Result<Response<Body>, ServerError> {
    match &entry.handler {
        Handler::Page(handler) => {
            let node = handler(context)?;
            let mut response = Response::new(Body::from_text(inject_html(
                inner,
                ayas_render_ssr::render_document(&node),
            )));
            *response.status_mut() = StatusCode::OK;
            response.headers_mut().insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("text/html; charset=utf-8"),
            );
            Ok(response)
        }
        Handler::PprAsyncPage(handler) => {
            crate::ppr_async::ppr_response_async(handler, context, inner.hmr_url.as_deref())
        }
        Handler::PprPage(handler) => {
            crate::ppr::ppr_response(handler, context, inner.hmr_url.as_deref())
        }
        Handler::PageCached(handler, ttl) => crate::page_cache::cached_page(handler, *ttl, context),
        Handler::Api(handler) => handler(context),
        Handler::Ws(_) => Ok(plain_response(
            StatusCode::BAD_REQUEST,
            "websocket upgrade required",
        )),
    }
}

fn inject_html(inner: &ServerInner, html: String) -> String {
    inner.hmr_url.as_deref().map_or(html.clone(), |url| {
        crate::dev_hmr::inject_hmr_script(&html, url)
    })
}

fn terminal_missing(
    inner: &ServerInner,
    context: &RequestContext,
    path: &str,
) -> Result<Response<Body>, ServerError> {
    if let Some(response) = serve_static(inner, path) {
        return Ok(response.map(Body::from_axum));
    }
    match &inner.not_found {
        Some(handler) => {
            let node = handler(context)?;
            let mut response = Response::new(Body::from_text(inject_html(
                inner,
                ayas_render_ssr::render_document(&node),
            )));
            *response.status_mut() = StatusCode::NOT_FOUND;
            response.headers_mut().insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("text/html; charset=utf-8"),
            );
            Ok(response)
        }
        None => Ok(plain_response(StatusCode::NOT_FOUND, "Not Found")),
    }
}

fn plain_response(status: StatusCode, text: &str) -> Response<Body> {
    let mut response = Response::new(Body::from_text(text.to_owned()));
    *response.status_mut() = status;
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    response
}

fn collect_allowed(allowed: &mut Vec<Method>, entry: &CompiledEntry, is_page: bool) {
    if !allowed.contains(&entry.method) {
        allowed.push(entry.method.clone());
    }
    if is_page && entry.method == Method::GET && !allowed.contains(&Method::HEAD) {
        allowed.push(Method::HEAD);
    }
}

fn method_not_allowed(allowed: &[Method]) -> Response<Body> {
    let mut response = plain_response(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed");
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

pub(super) fn text_response(status: StatusCode, text: &str) -> axum::response::Response {
    let mut response = axum::response::Response::new(AxumBody::from(text.to_owned()));
    *response.status_mut() = status;
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    response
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
