//! Ayas facade: the core IR, `rsx!`, reactivity, SSR rendering and the server in one
//! import.
//!
//! ```
//! use ayas::prelude::*;
//!
//! let node = rsx! { <h1 class="text-2xl">"Ayas"</h1> };
//! assert!(ayas::render_document(&node).starts_with("<!DOCTYPE html>"));
//! ```

#![forbid(unsafe_code)]

extern crate self as ayas;

pub use ayas_cache as cache;
pub use ayas_cache::{revalidate_path, revalidate_tag};
pub use ayas_core::{
    Attr, AttrValue, Event, EventPayload, IntoAttr, IntoNode, IntoOptionalAttrText, Key, Listener,
    Modifiers, Node, NodeData, PropDecode, PropValue, Props, decode_prop, island, parse_props,
};
pub use ayas_macros::{cache, controller, island, rsx, rsx_file, server};
pub use ayas_primitives as primitives;
pub use ayas_reactive::{Effect, Memo, Owner, Signal, batch, effect, memo, signal, untrack};
#[cfg(feature = "dom")]
pub use ayas_render_dom as dom;
#[cfg(all(feature = "dom", not(feature = "ssr")))]
pub use ayas_render_dom::ServerError;
#[cfg(feature = "dom")]
pub use ayas_render_dom::persist::{clear_persisted, persisted_signal};
#[cfg(all(feature = "ssr", not(feature = "dom")))]
/// Creates a regular signal on server builds; browser builds persist it per tab.
pub fn persisted_signal<T>(key: &str, default: T) -> Signal<T>
where
    T: Clone + serde::Serialize + serde::de::DeserializeOwned + 'static,
{
    let _ = key;
    signal(default)
}

/// Clears a persisted signal value; this is a no-op on server builds.
#[cfg(all(feature = "ssr", not(feature = "dom")))]
pub fn clear_persisted(key: &str) {
    let _ = key;
}
#[cfg(feature = "ssr")]
pub use ayas_render_ssr::{
    ShellPlan, StreamOutput, hole_swap_chunk, render, render_document, render_document_shell,
    render_document_shell_plan, render_document_stream, render_fragment, render_shell,
    render_stream, write_node,
};
#[cfg(feature = "ssr")]
pub mod ppr {
    //! Async PPR page builder types.
    pub use ayas_server::ppr::{AsyncHole, DEFAULT_PPR_HOLE_TIMEOUT, PprPage};
}

#[cfg(feature = "ssr")]
pub use ayas_server::http;
#[cfg(feature = "ssr")]
pub use ayas_server::openapi;
#[cfg(feature = "ssr")]
pub use ayas_server::{
    Body, BodyError, Json, Next, Path, Query, RequestContext, Router, Server, ServerError, Sse,
    SseEvent, SseSender, WsError, WsFuture, WsMessage, WsSocket, export_site, export_static,
    json_response, json_with_status, sse_channel,
};

/// Creates a suspense boundary with fallback and deferred content.
pub fn suspense(fallback: Node, content: impl Fn() -> Node + 'static) -> Node {
    Node::suspense(fallback, content)
}

/// Spawns a client task on wasm32; a no-op on the server build.
pub fn spawn<F>(future: F)
where
    F: std::future::Future<Output = ()> + 'static,
{
    #[cfg(all(feature = "dom", target_arch = "wasm32"))]
    {
        ayas_render_dom::spawn(future);
    }
    #[cfg(not(all(feature = "dom", target_arch = "wasm32")))]
    {
        drop(future);
    }
}

/// The common imports for Ayas application code.
pub mod prelude {
    pub use crate::{clear_persisted, persisted_signal, spawn, suspense};
    pub use ayas_cache::{revalidate_path, revalidate_tag};
    pub use ayas_core::Node;
    pub use ayas_macros::{cache, controller, island, rsx, rsx_file, server};
    pub use ayas_reactive::{Effect, Memo, Owner, Signal, batch, effect, memo, signal, untrack};
    #[cfg(all(feature = "dom", not(feature = "ssr")))]
    pub use ayas_render_dom::ServerError;
    #[cfg(feature = "dom")]
    pub use ayas_render_dom::{Dom, fetch, hydrate_root};
    #[cfg(feature = "ssr")]
    pub use ayas_server::{
        Body, Next, RequestContext, Router, Server, ServerError, SseEvent, WsMessage, sse_channel,
    };
}
