//! Typed request extractors and JSON response helpers.

use http::header::CONTENT_TYPE;
use http::{HeaderValue, Response, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Body, RequestContext, ServerError};

/// A request body decoded as JSON.
#[derive(Debug)]
pub struct Json<T>(pub T);

impl<T: DeserializeOwned> Json<T> {
    /// Decodes the request body as JSON, returning a bad request for invalid input.
    pub fn from_request(ctx: &RequestContext) -> Result<Self, ServerError> {
        serde_json::from_slice(ctx.body_bytes())
            .map(Self)
            .map_err(|err| ServerError::bad_request(format!("invalid JSON body: {err}")))
    }
}

/// Query parameters decoded into a typed value.
#[derive(Debug)]
pub struct Query<T>(pub T);

impl<T: DeserializeOwned> Query<T> {
    /// Decodes the query string, or an empty string when no query is present.
    pub fn from_request(ctx: &RequestContext) -> Result<Self, ServerError> {
        serde_urlencoded::from_str(ctx.query().unwrap_or(""))
            .map(Self)
            .map_err(|err| ServerError::bad_request(format!("invalid query string: {err}")))
    }
}

/// Matched path parameters decoded into a typed value.
#[derive(Debug)]
pub struct Path<T>(pub T);

impl<T: DeserializeOwned> Path<T> {
    /// Decodes matched path parameters using form-style URL encoding.
    pub fn from_request(ctx: &RequestContext) -> Result<Self, ServerError> {
        let encoded = serde_urlencoded::to_string(ctx.params())
            .map_err(|err| ServerError::bad_request(format!("invalid path parameters: {err}")))?;
        serde_urlencoded::from_str(&encoded)
            .map(Self)
            .map_err(|err| ServerError::bad_request(format!("invalid path parameters: {err}")))
    }
}

/// Encodes a value as a JSON response with status 200.
pub fn json_response<T: Serialize>(value: &T) -> Result<Response<Body>, ServerError> {
    json_with_status(StatusCode::OK, value)
}

/// Encodes a value as a JSON response with the supplied status.
pub fn json_with_status<T: Serialize>(
    status: StatusCode,
    value: &T,
) -> Result<Response<Body>, ServerError> {
    let encoded = serde_json::to_string(value)
        .map_err(|err| ServerError::internal(format!("failed to encode JSON: {err}")))?;
    let mut response = Response::new(Body::from_text(encoded));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    Ok(response)
}
