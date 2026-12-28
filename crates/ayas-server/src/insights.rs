//! Request entries for streaming responses are recorded when the response is produced,
//! which measures time to response headers rather than full stream completion.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

const DEFAULT_CAPACITY: usize = 200;

#[derive(Clone)]
/// Cloneable handle to a bounded, per-server request metadata ring.
pub struct RequestInsights(Arc<Mutex<Ring>>);

struct Ring {
    capacity: usize,
    entries: VecDeque<Entry>,
}

/// One completed request's safe, header-free metadata.
#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    /// Unix epoch timestamp in milliseconds.
    pub time_ms: u64,
    /// HTTP method.
    pub method: String,
    /// Request path without its query string.
    pub path: String,
    /// Final response status code.
    pub status: u16,
    /// Elapsed time until the response was produced, in milliseconds.
    pub duration_ms: u64,
}

/// A point-in-time view of the bounded request ring.
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    /// Entries ordered oldest to newest.
    pub entries: Vec<Entry>,
    /// Maximum number of retained entries.
    pub capacity: usize,
    /// Number of retained entries.
    pub count: usize,
}

impl RequestInsights {
    /// Creates a ring with the default capacity of 200 entries.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    /// Creates a ring with a caller-selected capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self(Arc::new(Mutex::new(Ring {
            capacity,
            entries: VecDeque::with_capacity(capacity),
        })))
    }

    /// Records a response with its query-free path and final status.
    pub fn record(&self, method: &str, path: &str, status: u16, duration_ms: u64) {
        let Ok(mut ring) = self.0.lock() else {
            return;
        };
        if ring.capacity == 0 {
            return;
        }
        while ring.entries.len() >= ring.capacity {
            ring.entries.pop_front();
        }
        ring.entries.push_back(Entry {
            time_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| {
                    duration.as_millis().min(u64::MAX as u128) as u64
                }),
            method: method.to_owned(),
            path: path
                .split_once('?')
                .map_or(path, |(pathname, _)| pathname)
                .to_owned(),
            status,
            duration_ms,
        });
    }

    /// Returns retained entries ordered oldest to newest.
    pub fn snapshot(&self) -> Snapshot {
        let ring = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Snapshot {
            entries: ring.entries.iter().cloned().collect(),
            capacity: ring.capacity,
            count: ring.entries.len(),
        }
    }
}

impl Default for RequestInsights {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn dev_hmr_enabled() -> bool {
    std::env::var("AYAS_DEV_HMR_URL").is_ok_and(|url| !url.is_empty())
}

pub(crate) async fn run_request(
    inner: &super::server::ServerInner,
    request: axum::extract::Request,
    method: &http::Method,
    path: &str,
) -> axum::response::Response {
    if method == http::Method::GET && path == "/__ayas/insights" {
        return insights_response(inner);
    }
    let started = std::time::Instant::now();
    let response = match inner.timeout {
        Some(duration) => {
            match tokio::time::timeout(duration, super::server::dispatch(inner, request)).await {
                Ok(response) => response,
                Err(_) => super::server::text_response(
                    http::StatusCode::REQUEST_TIMEOUT,
                    "request timed out",
                ),
            }
        }
        None => super::server::dispatch(inner, request).await,
    };
    if !path.starts_with("/__ayas/")
        && let Some(insights) = &inner.insights
    {
        let duration = started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        insights.record(method.as_str(), path, response.status().as_u16(), duration);
    }
    response
}

fn insights_response(inner: &super::server::ServerInner) -> axum::response::Response {
    let Some(insights) = &inner.insights else {
        return super::server::text_response(http::StatusCode::NOT_FOUND, "Not Found");
    };
    match serde_json::to_string(&insights.snapshot()) {
        Ok(json) => {
            let mut response = super::server::text_response(http::StatusCode::OK, &json);
            response.headers_mut().insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("application/json; charset=utf-8"),
            );
            response
        }
        Err(_) => super::server::text_response(
            http::StatusCode::INTERNAL_SERVER_ERROR,
            "failed to encode insights",
        ),
    }
}
