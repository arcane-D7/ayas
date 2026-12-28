//! Final response handling for HEAD requests.

use axum::body::{Body, HttpBody};
use http::{Method, Response, header};

/// Normalizes a middleware prefix.
pub(super) fn normalize_middleware_prefix(prefix: &str) -> Option<String> {
    if prefix.is_empty() || !prefix.starts_with('/') || prefix.contains("..") {
        return None;
    }
    let trimmed = prefix.trim_end_matches('/');
    Some(if trimmed.is_empty() {
        "/".to_owned()
    } else {
        trimmed.to_owned()
    })
}

/// Normalizes a static-file prefix.
pub(super) fn normalize_prefix(prefix: &str) -> Option<String> {
    if !prefix.starts_with('/') || prefix.contains("..") {
        return None;
    }
    let trimmed = prefix.trim_end_matches('/');
    Some(if trimmed.is_empty() {
        "/".to_owned()
    } else {
        trimmed.to_owned()
    })
}

/// Removes a HEAD response body after all dispatch and middleware processing.
pub(crate) fn suppress_body(method: &Method, mut response: Response<Body>) -> Response<Body> {
    if method == Method::HEAD {
        if !response.headers().contains_key(header::CONTENT_LENGTH)
            && let Some(length) = response.body().size_hint().exact()
            && let Ok(value) = header::HeaderValue::from_str(&length.to_string())
        {
            response.headers_mut().insert(header::CONTENT_LENGTH, value);
        }
        *response.body_mut() = Body::empty();
    }
    response
}
