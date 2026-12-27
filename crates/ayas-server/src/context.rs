//! Request-scoped context passed to page and API handlers.

use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::{Arc, Mutex};

use http::{HeaderMap, Method};

/// Request data available to handlers: method, path, params, query, headers, body and
/// a per-request memoization cache.
#[derive(Clone)]
pub struct RequestContext {
    method: Method,
    path: String,
    params: BTreeMap<String, String>,
    query: Option<String>,
    headers: HeaderMap,
    body: Vec<u8>,
    cache: Arc<Mutex<HashMap<String, Arc<dyn Any + Send + Sync>>>>,
}

impl fmt::Debug for RequestContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequestContext")
            .field("method", &self.method)
            .field("path", &self.path)
            .field("params", &self.params)
            .field("query", &self.query)
            .field("body_len", &self.body.len())
            .finish_non_exhaustive()
    }
}

/// Raw pieces of one incoming request used to build a [`RequestContext`].
pub(crate) struct RequestParts {
    pub method: Method,
    pub path: String,
    pub params: BTreeMap<String, String>,
    pub query: Option<String>,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

impl RequestContext {
    pub(crate) fn new(parts: RequestParts) -> Self {
        Self {
            method: parts.method,
            path: parts.path,
            params: parts.params,
            query: parts.query,
            headers: parts.headers,
            body: parts.body,
            cache: Arc::new(Mutex::new(HashMap::new())),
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

    /// Raw request body bytes.
    pub fn body_bytes(&self) -> &[u8] {
        &self.body
    }

    /// Request body as UTF-8 text, when valid.
    pub fn body_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.body).ok()
    }

    /// Per-request memoization: computes `compute` once per key and clones the result.
    ///
    /// Shared by clones of this context for the lifetime of one request.
    pub fn memoize<T, F>(&self, key: &str, compute: F) -> T
    where
        T: Clone + Send + Sync + 'static,
        F: FnOnce() -> T,
    {
        if let Ok(cache) = self.cache.lock()
            && let Some(value) = cache.get(key).and_then(|slot| slot.downcast_ref::<T>())
        {
            return value.clone();
        }
        let value = compute();
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(key.to_owned(), Arc::new(value.clone()));
        }
        value
    }
}
