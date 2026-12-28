//! The `Node` IR and accessibility model shared by every Ayas renderer.
//!
//! ```
//! use ayas_core::{Node, a11y};
//!
//! let page = Node::element("button")
//!     .attr_text("aria-label", "Increment")
//!     .child("Clicks: 0")
//!     .build();
//! let tree = a11y::build_a11y_tree(&page).expect("button is visible");
//! assert_eq!(tree.role, Some("button"));
//! assert_eq!(tree.name.as_deref(), Some("Increment"));
//! ```

#![forbid(unsafe_code)]

pub mod a11y;
mod convert;
mod event;
pub mod island;
mod node;
mod props;

pub use convert::{IntoAttr, IntoNode, IntoOptionalAttrText};
pub use event::{Event, EventPayload, Modifiers};
pub use node::{Attr, AttrValue, Element, Key, Listener, Node, NodeData};
pub use props::{PropDecode, PropValue, Props, decode_prop, parse_props};
