//! Route registration builder.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use ayas_core::Node;
use http::{Method, Response};

use crate::body::Body;
use crate::context::RequestContext;
use crate::error::ServerError;
use crate::middleware::Next;

use crate::ws::{WsFuture, WsSocket};

pub(crate) type PprAsyncHandler =
    Arc<dyn Fn(&RequestContext) -> Result<PprPage, ServerError> + Send + Sync>;

/// One server-side async hole that resolves to HTML or a descriptive error.
pub struct AsyncHole {
    pub(crate) future: Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'static>>,
}

impl AsyncHole {
    /// Wraps a Send future producing a hole's HTML fragment.
    pub fn new(future: impl Future<Output = Result<String, String>> + Send + 'static) -> Self {
        Self {
            future: Box::pin(future),
        }
    }
}

/// A shell node and async hole futures corresponding to its suspense placeholders.
pub struct PprPage {
    pub(crate) shell: Node,
    pub(crate) holes: Vec<AsyncHole>,
    pub(crate) timeout: Duration,
}

/// Default timeout applied independently to each async PPR hole.
pub const DEFAULT_PPR_HOLE_TIMEOUT: Duration = Duration::from_secs(10);

impl PprPage {
    /// Creates a PPR page with no holes and the default hole timeout.
    pub fn new(shell: Node) -> Self {
        Self {
            shell,
            holes: Vec::new(),
            timeout: DEFAULT_PPR_HOLE_TIMEOUT,
        }
    }

    /// Adds a Send future producing an HTML fragment. Await data first, then render
    /// locally constructed nodes with `ayas_render_ssr::render_fragment` if needed.
    pub fn hole(
        mut self,
        future: impl Future<Output = Result<String, String>> + Send + 'static,
    ) -> Self {
        self.holes.push(AsyncHole::new(future));
        self
    }

    /// Adds a pre-boxed async hole and returns the page builder.
    pub fn hole_boxed(mut self, hole: AsyncHole) -> Self {
        self.holes.push(hole);
        self
    }

    /// Sets the independent timeout for every hole.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}

pub(crate) type WsHandler = Arc<dyn Fn(&RequestContext, WsSocket) -> WsFuture + Send + Sync>;

pub(crate) type MiddlewareHandler =
    Arc<dyn Fn(RequestContext, Next) -> Result<Response<Body>, ServerError> + Send + Sync>;

pub(crate) type PageHandler =
    Arc<dyn Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync>;
pub(crate) type ApiHandler =
    Arc<dyn Fn(&RequestContext) -> Result<Response<Body>, ServerError> + Send + Sync>;

#[derive(Clone)]
pub(crate) enum Handler {
    Page(PageHandler),
    PprAsyncPage(PprAsyncHandler),
    PprPage(PageHandler),
    Api(ApiHandler),
    PageCached(PageHandler, std::time::Duration),
    Ws(WsHandler),
}

#[derive(Clone)]
pub(crate) struct Entry {
    pub method: Method,
    pub pattern: String,
    pub handler: Handler,
}

/// Builder that registers page routes, API routes and the not-found page.
#[derive(Default)]
pub struct Router {
    pub(crate) entries: Vec<Entry>,
    pub(crate) not_found: Option<PageHandler>,
    pub(crate) static_dirs: Vec<(String, PathBuf)>,
    pub(crate) middlewares: Vec<(String, MiddlewareHandler)>,
}

impl Router {
    /// Creates an empty router.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a page route (`GET` and `HEAD`), rendered with the SSR renderer.
    pub fn page(
        mut self,
        pattern: &str,
        handler: impl Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.entries.push(Entry {
            method: Method::GET,
            pattern: pattern.to_owned(),
            handler: Handler::Page(Arc::new(handler)),
        });
        self
    }

    /// Evaluates the handler synchronously before returning a response. Suspense holes
    /// are evaluated eagerly by the synchronous renderer before chunks are streamed.
    /// The response body stream is infallible; handler errors become normal 500 responses.
    /// Async hole data is deferred to M4.
    pub fn page_ppr(
        mut self,
        pattern: &str,
        handler: impl Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.entries.push(Entry {
            method: Method::GET,
            pattern: pattern.to_owned(),
            handler: Handler::PprPage(Arc::new(handler)),
        });
        self
    }

    /// Registers an asynchronous PPR page. The shell streams first; Send HTML futures
    /// resolve concurrently, with independent 10 second default timeouts and error chunks.
    pub fn page_ppr_async(
        mut self,
        pattern: &str,
        handler: impl Fn(&RequestContext) -> Result<PprPage, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.entries.push(Entry {
            method: Method::GET,
            pattern: pattern.to_owned(),
            handler: Handler::PprAsyncPage(Arc::new(handler)),
        });
        self
    }

    /// Registers a page with a process-local rendered HTML cache.
    ///
    /// Cache keys include the path and raw query string. Pages that vary by request
    /// headers or cookies must not use this cache. TTL and path/tag revalidation apply.
    /// Cached responses expose `x-ayas-cache` as `HIT` or `MISS`.
    pub fn page_cached(
        mut self,
        pattern: &str,
        ttl: std::time::Duration,
        handler: impl Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.entries.push(Entry {
            method: Method::GET,
            pattern: pattern.to_owned(),
            handler: Handler::PageCached(Arc::new(handler), ttl),
        });
        self
    }

    /// Registers an API route for one HTTP method.
    pub fn route(
        mut self,
        method: Method,
        pattern: &str,
        handler: impl Fn(&RequestContext) -> Result<Response<Body>, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.entries.push(Entry {
            method,
            pattern: pattern.to_owned(),
            handler: Handler::Api(Arc::new(handler)),
        });
        self
    }

    /// Registers a WebSocket route for GET requests. These routes bypass middleware.
    pub fn ws(
        mut self,
        pattern: &str,
        handler: impl Fn(&RequestContext, WsSocket) -> WsFuture + Send + Sync + 'static,
    ) -> Self {
        self.entries.push(Entry {
            method: Method::GET,
            pattern: pattern.to_owned(),
            handler: Handler::Ws(Arc::new(handler)),
        });
        self
    }

    /// Sets the page rendered for unknown paths (with status 404).
    pub fn not_found_page(
        mut self,
        handler: impl Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.not_found = Some(Arc::new(handler));
        self
    }

    /// Registers request middleware for a path prefix.
    ///
    /// Matching middleware runs from the shortest prefix to the longest prefix.
    pub fn middleware(
        mut self,
        prefix: &str,
        handler: impl Fn(RequestContext, Next) -> Result<Response<Body>, ServerError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.middlewares
            .push((prefix.to_owned(), Arc::new(handler)));
        self
    }

    /// Serves files under `dir` at `prefix` (for example `/` or `/assets`) when no
    /// route matches. Paths are sanitized; missing files fall through to the 404 page.
    pub fn static_dir(mut self, prefix: &str, dir: impl Into<PathBuf>) -> Self {
        self.static_dirs.push((prefix.to_owned(), dir.into()));
        self
    }
}

impl std::fmt::Debug for Router {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Router")
            .field("entries", &self.entries.len())
            .field("not_found", &self.not_found.is_some())
            .field("static_dirs", &self.static_dirs.len())
            .field("middlewares", &self.middlewares.len())
            .finish()
    }
}
