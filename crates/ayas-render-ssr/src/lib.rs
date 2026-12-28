//! HTML renderer for Ayas nodes, with escaping enabled by default.
//!
//! ```
//! use ayas_core::Node;
//! use ayas_render_ssr::render;
//!
//! let node = Node::element("button")
//!     .attr_text("class", "btn")
//!     .child("Click <here>")
//!     .build();
//! assert_eq!(
//!     render(&node),
//!     "<button class=\"btn\">Click &lt;here&gt;</button>"
//! );
//! ```

#![forbid(unsafe_code)]

mod escape;
mod render;

pub use escape::{escape_attribute, escape_text, write_escaped_attribute, write_escaped_text};
pub use render::{
    ShellPlan, StreamOutput, hole_swap_chunk, render, render_document, render_document_shell,
    render_document_shell_plan, render_document_stream, render_fragment, render_shell,
    render_stream, write_node,
};
