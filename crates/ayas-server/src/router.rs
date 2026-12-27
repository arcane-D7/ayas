//! Route registration builder.

use std::sync::Arc;

use ayas_core::Node;
use http::{Method, Response};

use crate::body::Body;
use crate::context::RequestContext;
use crate::error::ServerError;

pub(crate) type PageHandler =
    Arc<dyn Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync>;
pub(crate) type ApiHandler =
    Arc<dyn Fn(&RequestContext) -> Result<Response<Body>, ServerError> + Send + Sync>;

#[derive(Clone)]
pub(crate) enum Handler {
    Page(PageHandler),
    Api(ApiHandler),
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

    /// Sets the page rendered for unknown paths (with status 404).
    pub fn not_found_page(
        mut self,
        handler: impl Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync + 'static,
    ) -> Self {
        self.not_found = Some(Arc::new(handler));
        self
    }
}

impl std::fmt::Debug for Router {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Router")
            .field("entries", &self.entries.len())
            .field("not_found", &self.not_found.is_some())
            .finish()
    }
}
