//! Value conversions used by `rsx!` generated code.

use std::borrow::Cow;

use crate::node::{Attr, AttrValue, Node};

/// Converts a value used as a child in `rsx!` into a [`Node`].
pub trait IntoNode {
    /// Performs the conversion.
    fn into_node(self) -> Node;
}

impl IntoNode for Node {
    fn into_node(self) -> Node {
        self
    }
}

impl IntoNode for &'static str {
    fn into_node(self) -> Node {
        Node::text(self)
    }
}

impl IntoNode for String {
    fn into_node(self) -> Node {
        Node::text(self)
    }
}

impl IntoNode for Cow<'static, str> {
    fn into_node(self) -> Node {
        Node::text(self)
    }
}

impl IntoNode for Vec<Node> {
    fn into_node(self) -> Node {
        Node::fragment(self)
    }
}

impl<T: IntoNode> IntoNode for Option<T> {
    fn into_node(self) -> Node {
        match self {
            Some(value) => value.into_node(),
            None => Node::fragment(Vec::new()),
        }
    }
}

/// Converts a value inside `name={expr}` into an optional attribute.
///
/// `false` omits the attribute, `true` emits a boolean attribute.
pub trait IntoAttr {
    /// Converts the value for the attribute called `name`.
    fn into_attr(self, name: &'static str) -> Option<Attr>;
}

impl IntoAttr for &'static str {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        Some(Attr::text(name, self))
    }
}

impl IntoAttr for String {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        Some(Attr::text(name, self))
    }
}

impl IntoAttr for Cow<'static, str> {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        Some(Attr::text(name, self))
    }
}

impl IntoAttr for bool {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        self.then(|| Attr::empty(name))
    }
}

impl IntoAttr for Option<&'static str> {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        self.map(|value| Attr::text(name, value))
    }
}

impl IntoAttr for Option<String> {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        self.map(|value| Attr::text(name, value))
    }
}

impl IntoAttr for AttrValue {
    fn into_attr(self, name: &'static str) -> Option<Attr> {
        Some(Attr { name, value: self })
    }
}

/// Converts the result of a dynamic attribute closure into optional text.
///
/// `None` omits the attribute and `false` also omits it; `true` emits `name=""`.
pub trait IntoOptionalAttrText {
    /// Performs the conversion.
    fn into_optional_attr_text(self) -> Option<String>;
}

impl IntoOptionalAttrText for String {
    fn into_optional_attr_text(self) -> Option<String> {
        Some(self)
    }
}

impl IntoOptionalAttrText for &'static str {
    fn into_optional_attr_text(self) -> Option<String> {
        Some(self.to_owned())
    }
}

impl IntoOptionalAttrText for Cow<'static, str> {
    fn into_optional_attr_text(self) -> Option<String> {
        Some(self.into_owned())
    }
}

impl IntoOptionalAttrText for bool {
    fn into_optional_attr_text(self) -> Option<String> {
        self.then(String::new)
    }
}

impl IntoOptionalAttrText for Option<String> {
    fn into_optional_attr_text(self) -> Option<String> {
        self
    }
}

impl IntoOptionalAttrText for Option<&'static str> {
    fn into_optional_attr_text(self) -> Option<String> {
        self.map(str::to_owned)
    }
}
