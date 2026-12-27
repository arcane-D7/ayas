//! Server-sent event channel and response helpers.

use std::convert::Infallible;

use axum::body::Body as AxumBody;
use http::{Response, header};
use tokio::sync::mpsc;
use tokio_stream::{StreamExt, wrappers::ReceiverStream};

use crate::body::Body;

/// One server-sent event with optional event name and text data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    data: String,
    event: Option<String>,
}

impl SseEvent {
    /// Creates an event with the supplied data and no event name.
    pub fn new(data: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            event: None,
        }
    }

    /// Sets the event name.
    pub fn event(mut self, name: impl Into<String>) -> Self {
        self.event = Some(name.into());
        self
    }

    /// Returns the event data.
    pub fn data(&self) -> &str {
        &self.data
    }

    /// Returns the optional event name.
    pub fn event_name(&self) -> Option<&str> {
        self.event.as_deref()
    }

    /// Encodes the event as an SSE frame.
    pub fn to_frame(&self) -> String {
        let mut frame = String::new();
        if let Some(name) = &self.event {
            frame.push_str("event: ");
            frame.push_str(name);
            frame.push('\n');
        }
        for line in self.data.split('\n') {
            frame.push_str("data: ");
            frame.push_str(line);
            frame.push('\n');
        }
        frame.push('\n');
        frame
    }
}

/// A non-blocking sender for server-sent events.
#[derive(Clone)]
pub struct SseSender {
    tx: mpsc::Sender<SseEvent>,
}

impl SseSender {
    /// Attempts to enqueue an event, returning false if full or closed.
    pub fn send(&self, event: SseEvent) -> bool {
        self.tx.try_send(event).is_ok()
    }
}

/// A streamed server-sent event response.
pub struct Sse {
    rx: mpsc::Receiver<SseEvent>,
}

impl Sse {
    /// Converts the channel into a streaming HTTP response.
    pub fn into_response(self) -> Response<Body> {
        let stream = ReceiverStream::new(self.rx)
            .map(|event| Ok::<_, Infallible>(axum::body::Bytes::from(event.to_frame())));
        let mut response = Response::new(Body::from_axum(AxumBody::from_stream(stream)));
        *response.status_mut() = http::StatusCode::OK;
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            http::HeaderValue::from_static("text/event-stream"),
        );
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            http::HeaderValue::from_static("no-cache"),
        );
        response
    }
}

/// Creates a bounded channel for sending events to an SSE response.
pub fn sse_channel(capacity: usize) -> (SseSender, Sse) {
    let (tx, rx) = mpsc::channel(capacity);
    (SseSender { tx }, Sse { rx })
}
