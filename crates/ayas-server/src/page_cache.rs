//! Cached SSR page response rendering.

use std::time::Duration;

use ayas_core::Node;
use http::{Method, Response, StatusCode};

use crate::body::Body;
use crate::context::RequestContext;
use crate::error::ServerError;
use crate::router::PageHandler;

pub(crate) fn cached_page(
    handler: &PageHandler,
    ttl: Duration,
    context: &RequestContext,
) -> Result<Response<Body>, ServerError> {
    let path = context.path();
    let key = format!("page:{path}");
    if let Some(html) = ayas_cache::global().get(&key) {
        return Ok(response(html, context.method() == Method::HEAD, "HIT"));
    }
    let node: Node = handler(context)?;
    let html = ayas_render_ssr::render_document(&node);
    let tag = format!("path:{path}");
    ayas_cache::global().insert(&key, html.clone(), Some(ttl), &["page", tag.as_str()]);
    Ok(response(html, context.method() == Method::HEAD, "MISS"))
}

fn response(html: String, head: bool, status: &'static str) -> Response<Body> {
    let mut response = Response::new(if head {
        Body::empty()
    } else {
        Body::from_text(html)
    });
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    response
        .headers_mut()
        .insert("x-ayas-cache", http::HeaderValue::from_static(status));
    response
}
