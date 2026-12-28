//! Minimal DOM abstraction used by the hydration engine and its test backends.

/// Kind of a DOM node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// Element node.
    Element,
    /// Text node.
    Text,
    /// Comment node.
    Comment,
    /// Anything else.
    Other,
}

use ayas_core::Event;

/// Minimal DOM operations needed to hydrate and patch an [`ayas_core::Node`] tree.
///
/// Implementations use interior mutability so the engine can hold `&D` in reactive
/// effects and event listeners.
pub trait Dom {
    /// Opaque DOM node handle.
    type Node: Clone;

    /// Node kind.
    fn kind(&self, node: &Self::Node) -> NodeKind;

    /// Lowercase tag name for elements.
    fn tag(&self, node: &Self::Node) -> Option<String>;

    /// Direct children in document order.
    fn children(&self, node: &Self::Node) -> Vec<Self::Node>;

    /// Attribute value, when the node is an element and the attribute exists.
    fn get_attr(&self, node: &Self::Node, name: &str) -> Option<String>;

    /// Attribute names currently present on an element.
    fn attr_names(&self, node: &Self::Node) -> Vec<String>;

    /// Text content of a text node.
    fn text(&self, node: &Self::Node) -> Option<String>;

    /// Sets an element attribute.
    fn set_attr(&self, node: &Self::Node, name: &str, value: &str);

    /// Removes an element attribute.
    fn remove_attr(&self, node: &Self::Node, name: &str);

    /// Creates a detached element.
    fn create_element(&self, tag: &str) -> Self::Node;

    /// Creates a detached text node.
    fn create_text(&self, text: &str) -> Self::Node;

    /// Appends `child` to `parent`.
    fn append(&self, parent: &Self::Node, child: &Self::Node);

    /// Returns whether two handles refer to the same underlying node.
    fn same_node(&self, left: &Self::Node, right: &Self::Node) -> bool;

    /// Removes `child` from `parent`.
    fn remove_child(&self, parent: &Self::Node, child: &Self::Node);

    /// Moves `child` directly before `reference` in `parent`.
    fn insert_before(&self, parent: &Self::Node, child: &Self::Node, reference: &Self::Node);

    /// Removes every child of `parent`.
    fn clear(&self, parent: &Self::Node);

    /// Replaces a text node's content.
    fn set_text(&self, node: &Self::Node, text: &str);

    /// Registers an event listener that receives the dispatched event payload.
    fn add_listener(&self, node: &Self::Node, event: &str, handler: Box<dyn Fn(&Event)>);

    /// Removes listeners previously registered on this node.
    fn remove_listeners(&self, _node: &Self::Node) {}
}
