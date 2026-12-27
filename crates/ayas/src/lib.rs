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

pub use ayas_core::{
    Attr, AttrValue, Event, IntoAttr, IntoNode, IntoOptionalAttrText, Key, Listener, Node,
    NodeData, PropDecode, PropValue, Props, decode_prop, island, parse_props,
};
pub use ayas_macros::{island, rsx, rsx_file};
pub use ayas_reactive::{Effect, Memo, Owner, Signal, batch, effect, memo, signal, untrack};
pub use ayas_render_ssr::{render, render_document, write_node};
pub use ayas_server::http;
pub use ayas_server::{Body, BodyError, RequestContext, Router, Server, ServerError};

/// The common imports for Ayas application code.
pub mod prelude {
    pub use ayas_core::Node;
    pub use ayas_macros::{island, rsx, rsx_file};
    pub use ayas_reactive::{Effect, Memo, Owner, Signal, batch, effect, memo, signal, untrack};
    pub use ayas_server::{Body, RequestContext, Router, Server, ServerError};
}
