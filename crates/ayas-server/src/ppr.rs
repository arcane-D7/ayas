//! PPR response streaming and shell rendering helpers.

pub use crate::router::{AsyncHole, DEFAULT_PPR_HOLE_TIMEOUT, PprPage};

use std::convert::Infallible;

use axum::body::{Body as AxumBody, Bytes};
use http::{Method, Response, StatusCode};
use tokio_stream::iter;

use crate::body::Body;
use crate::context::{RequestContext, RequestParts};
use crate::error::ServerError;
use crate::router::{Handler, PageHandler};
use crate::server::Server;

/// Runs the page handler synchronously, then renders the shell and eagerly evaluates
/// all holes before creating the infallible response stream. Handler errors are returned
/// to dispatch and become normal 500 responses without PPR stream headers. This sync
/// contract is unchanged; use `Router::page_ppr_async` for deferred Send HTML futures.
pub(crate) fn ppr_response(
    handler: &PageHandler,
    context: &RequestContext,
    hmr_url: Option<&str>,
) -> Result<Response<Body>, ServerError> {
    let node = handler(context)?;
    let output = ayas_render_ssr::render_document_stream(&node);
    let mut response = Response::new({
        let shell = hmr_url.map_or(output.shell.clone(), |url| {
            crate::dev_hmr::inject_hmr_script(&output.shell, url)
        });
        let chunks = std::iter::once(shell)
            .chain(
                output
                    .holes
                    .into_iter()
                    .map(|(id, html)| ayas_render_ssr::hole_swap_chunk(id, &html)),
            )
            .map(|chunk| Ok::<_, Infallible>(Bytes::from(chunk)));
        Body::from_axum(AxumBody::from_stream(iter(chunks)))
    });
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    response.headers_mut().insert(
        http::HeaderName::from_static("x-ayas-ppr"),
        http::HeaderValue::from_static("stream"),
    );
    Ok(response)
}

impl Server {
    pub(crate) fn ppr_shell_route(&self, route: &str) -> Result<Option<String>, ServerError> {
        let Some(entry) = self.inner.entries.iter().find(|entry| {
            entry.pattern.pattern() == route && matches!(entry.handler, Handler::PprPage(_))
        }) else {
            return Ok(None);
        };
        let Handler::PprPage(handler) = &entry.handler else {
            return Ok(None);
        };
        let context = RequestContext::new(RequestParts {
            method: Method::GET,
            path: route.to_owned(),
            params: Default::default(),
            query: None,
            headers: Default::default(),
            body: Vec::new(),
        });
        let node = handler(&context)?;
        Ok(Some(ayas_render_ssr::render_document_shell(&node)))
    }
}
