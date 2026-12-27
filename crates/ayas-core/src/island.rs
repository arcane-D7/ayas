//! Island wrappers: hydration root elements emitted around client islands.

use crate::{Node, Props};

/// Attribute that marks the hydration root of an island.
pub const ISLAND_ATTR: &str = "data-ay-island";

/// Wraps an island subtree in the `<ayas-island>` hydration root.
///
/// The wrapper carries the island id, the component name, the JSON props and
/// `display: contents` so it does not affect layout.
pub fn wrap(id: &'static str, name: &'static str, props: &Props, body: Node) -> Node {
    Node::element("ayas-island")
        .attr_text(ISLAND_ATTR, id)
        .attr_text("data-ay-name", name)
        .attr_text("data-ay-props", props.to_json())
        .attr_text("style", "display:contents")
        .child(body)
        .build()
}
