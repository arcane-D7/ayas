//! HTTP server facade for Ayas, including route registration, SSR dispatch, typed request
//! extractors and JSON response helpers.
//!
//! ```
//! use ayas_core::Node;
//! use ayas_server::{Router, Server};
//!
//! # async fn example() -> Result<(), ayas_server::ServerError> {
//! let router = Router::new()
//!     .page("/", |_ctx| Ok(Node::element("h1").child("Ayas").build()));
//! let server = Server::new(router)?;
//! # let _ = server;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod body;
mod context;
mod dev_hmr;
mod error;
mod extract;
mod head;
/// Development request metadata ring types.
pub mod insights;
mod middleware;
/// OpenAPI document generation for registered route descriptions.
pub mod openapi;
mod page_cache;
/// PPR response helpers and async hole types.
pub mod ppr;
mod ppr_async;
mod router;
mod server;
mod sse;
mod ssg;
mod ws;

/// Vocabulary types re-exported from the `http` crate.
pub mod http {
    pub use http::{
        HeaderMap, HeaderName, HeaderValue, Method, Request, Response, StatusCode, Uri, Version,
    };
}

pub use body::{Body, BodyError};
pub use context::RequestContext;
pub use error::ServerError;
pub use extract::{Json, Path, Query, json_response, json_with_status};
pub use middleware::Next;
pub use router::Router;
pub use server::Server;
pub use sse::{Sse, SseEvent, SseSender, sse_channel};
pub use ssg::{export_site, export_static};
pub use ws::{WsError, WsFuture, WsMessage, WsSocket};
