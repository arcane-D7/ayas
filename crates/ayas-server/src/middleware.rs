//! Middleware continuation passed to registered request middleware.

use std::sync::Arc;

use http::Response;

use crate::body::Body;
use crate::context::RequestContext;
use crate::error::ServerError;

/// The continuation for the remaining middleware and terminal request handler.
#[derive(Clone)]
pub struct Next {
    inner: Arc<dyn Fn(RequestContext) -> Result<Response<Body>, ServerError> + Send + Sync>,
}

impl Next {
    /// Runs the remaining request pipeline with the supplied context.
    pub fn run(self, ctx: RequestContext) -> Result<Response<Body>, ServerError> {
        (self.inner)(ctx)
    }

    pub(crate) fn new(
        inner: impl Fn(RequestContext) -> Result<Response<Body>, ServerError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Arc::new(inner),
        }
    }
}
