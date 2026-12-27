//! Request-scoped context passed to page and API handlers.

use std::collections::BTreeMap;

use http::{HeaderMap, Method};

/// Request data available to handlers: method, path, matched params, query, headers.
#[derive(Debug, Clone)]
pub struct RequestContext {
    method: Method,
    path: String,
    params: BTreeMap<String, String>,
    query: Option<String>,
    headers: HeaderMap,
}

impl RequestContext {
    pub(crate) fn new(
        method: Method,
        path: String,
        params: BTreeMap<String, String>,
        query: Option<String>,
        headers: HeaderMap,
    ) -> Self {
        Self {
            method,
            path,
            params,
            query,
            headers,
        }
    }

    /// HTTP method of the request.
    pub fn method(&self) -> &Method {
        &self.method
    }

    /// Request path (without query string).
    pub fn path(&self) -> &str {
        &self.path
    }

    /// All matched path parameters, decoded.
    pub fn params(&self) -> &BTreeMap<String, String> {
        &self.params
    }

    /// One matched path parameter.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name).map(String::as_str)
    }

    /// Raw query string without `?`, when present.
    pub fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    /// Request headers.
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// One request header as text, when it is valid UTF-8.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }
}
