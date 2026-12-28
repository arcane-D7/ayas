//! The concrete `Node` IR: elements, text, fragments, static subtrees and dynamic slots.

use std::borrow::Cow;
use std::fmt;
use std::rc::Rc;

/// A key that identifies a node among its siblings in a keyed list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key(Cow<'static, str>);

impl Key {
    /// Creates a key from a string-like value.
    pub fn new(value: impl Into<Cow<'static, str>>) -> Self {
        Self(value.into())
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&'static str> for Key {
    fn from(value: &'static str) -> Self {
        Self(Cow::Borrowed(value))
    }
}

impl From<String> for Key {
    fn from(value: String) -> Self {
        Self(Cow::Owned(value))
    }
}

/// The value of an attribute.
#[derive(Clone)]
pub enum AttrValue {
    /// Boolean attribute with no value (`disabled`).
    Empty,
    /// Static text value.
    Text(Cow<'static, str>),
    /// Computed value; `None` omits the attribute.
    Dynamic(Rc<dyn Fn() -> Option<String>>),
}

impl AttrValue {
    /// Resolves the value to text (`Empty` resolves to an empty string).
    ///
    /// Returns `None` when a dynamic value is omitted.
    pub fn resolve_text(&self) -> Option<Cow<'static, str>> {
        match self {
            Self::Empty => Some(Cow::Borrowed("")),
            Self::Text(text) => Some(text.clone()),
            Self::Dynamic(compute) => compute().map(Cow::Owned),
        }
    }
}

impl fmt::Debug for AttrValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("Empty"),
            Self::Text(text) => f.debug_tuple("Text").field(text).finish(),
            Self::Dynamic(_) => f.write_str("Dynamic(..)"),
        }
    }
}

/// One attribute of an element.
#[derive(Clone)]
pub struct Attr {
    /// Attribute name (`class`, `aria-label`, `data-*`, ...).
    pub name: &'static str,
    /// Attribute value.
    pub value: AttrValue,
}

impl Attr {
    /// A text attribute (`name="value"`).
    pub fn text(name: &'static str, value: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name,
            value: AttrValue::Text(value.into()),
        }
    }

    /// Converts a value from `name={expr}` into an optional attribute.
    ///
    /// Strings become text attributes, `true` becomes a boolean attribute and `false`
    /// or `None` omit the attribute.
    pub fn from_value(name: &'static str, value: impl crate::IntoAttr) -> Option<Self> {
        value.into_attr(name)
    }

    /// A boolean attribute written without a value (`disabled`).
    pub fn empty(name: &'static str) -> Self {
        Self {
            name,
            value: AttrValue::Empty,
        }
    }

    /// A computed attribute; the closure returns `None` to omit the attribute.
    pub fn dynamic(name: &'static str, compute: impl Fn() -> Option<String> + 'static) -> Self {
        Self {
            name,
            value: AttrValue::Dynamic(Rc::new(compute)),
        }
    }
}

impl fmt::Debug for Attr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attr")
            .field("name", &self.name)
            .field("value", &self.value)
            .finish()
    }
}

/// A DOM event passed to a listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    kind: &'static str,
}

impl Event {
    /// Creates an event with its HTML kind (`click`, `input`, ...).
    pub fn new(kind: &'static str) -> Self {
        Self { kind }
    }

    /// The event kind without the `on` prefix.
    pub fn kind(&self) -> &'static str {
        self.kind
    }
}

/// An event listener attached to an element.
#[derive(Clone)]
pub struct Listener {
    /// HTML event attribute name (`onclick`, `oninput`, ...).
    pub event: &'static str,
    /// Handler called when the event fires.
    pub handler: Rc<dyn Fn(&Event)>,
}

impl Listener {
    /// Creates a listener from an HTML event name and a handler closure.
    pub fn new(event: &'static str, handler: impl Fn(&Event) + 'static) -> Self {
        Self {
            event,
            handler: Rc::new(handler),
        }
    }
}

impl fmt::Debug for Listener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Listener")
            .field("event", &self.event)
            .finish_non_exhaustive()
    }
}

/// A cheap-to-clone handle to an immutable render tree node.
#[derive(Clone)]
pub struct Node(Rc<NodeData>);

/// The data behind a [`Node`].
pub enum NodeData {
    /// An HTML element with its attributes, listeners, children and optional key.
    Element {
        /// Lowercase element name.
        tag: &'static str,
        /// Element attributes in source order.
        attrs: Vec<Attr>,
        /// Event listeners.
        listeners: Vec<Listener>,
        /// Child nodes.
        children: Vec<Node>,
        /// Optional key for keyed lists.
        key: Option<Key>,
    },
    /// A text node.
    Text(Cow<'static, str>),
    /// An immutable subtree that renderers may treat as a unit.
    Static(Node),
    /// A reactive slot: evaluated and re-subscribed by the renderer.
    Dynamic(Rc<dyn Fn() -> Node>),
    /// A server-rendered boundary with fallback content and deferred content.
    Suspense {
        /// Content rendered in a shell until deferred content is available.
        fallback: Node,
        /// Content produced when the boundary is resolved.
        content: Rc<dyn Fn() -> Node>,
    },
    /// A list of nodes without a wrapper element.
    Fragment(Vec<Node>),
}

impl Node {
    /// Creates a text node.
    pub fn text(text: impl Into<Cow<'static, str>>) -> Self {
        Self(Rc::new(NodeData::Text(text.into())))
    }

    /// Starts building an element with the given lowercase tag name.
    pub fn element(tag: &'static str) -> Element {
        Element {
            tag,
            attrs: Vec::new(),
            listeners: Vec::new(),
            children: Vec::new(),
            key: None,
        }
    }

    /// Creates a fragment (a list of nodes without a wrapper element).
    pub fn fragment(children: Vec<Node>) -> Self {
        Self(Rc::new(NodeData::Fragment(children)))
    }

    /// Creates a dynamic slot backed by a closure.
    pub fn dynamic(compute: impl Fn() -> Node + 'static) -> Self {
        Self(Rc::new(NodeData::Dynamic(Rc::new(compute))))
    }

    /// Creates a suspense boundary with fallback and deferred content.
    pub fn suspense(fallback: Node, content: impl Fn() -> Node + 'static) -> Self {
        Self(Rc::new(NodeData::Suspense {
            fallback,
            content: Rc::new(content),
        }))
    }

    /// Marks an existing node as an immutable subtree.
    pub fn static_node(node: Node) -> Self {
        Self(Rc::new(NodeData::Static(node)))
    }

    /// Borrows the node data for rendering or inspection.
    pub fn data(&self) -> &NodeData {
        &self.0
    }
}

impl From<&'static str> for Node {
    fn from(text: &'static str) -> Self {
        Self::text(text)
    }
}

impl From<String> for Node {
    fn from(text: String) -> Self {
        Self::text(text)
    }
}

impl From<Cow<'static, str>> for Node {
    fn from(text: Cow<'static, str>) -> Self {
        Self::text(text)
    }
}

/// Builder for an element node.
pub struct Element {
    tag: &'static str,
    attrs: Vec<Attr>,
    listeners: Vec<Listener>,
    children: Vec<Node>,
    key: Option<Key>,
}

impl Element {
    /// Appends a prebuilt attribute.
    pub fn attr(mut self, attr: Attr) -> Self {
        self.attrs.push(attr);
        self
    }

    /// Appends a static text attribute.
    pub fn attr_text(mut self, name: &'static str, value: impl Into<Cow<'static, str>>) -> Self {
        self.attrs.push(Attr::text(name, value));
        self
    }

    /// Appends a boolean attribute written without a value.
    pub fn bool_attr(mut self, name: &'static str) -> Self {
        self.attrs.push(Attr::empty(name));
        self
    }

    /// Appends an event listener.
    pub fn listener(mut self, event: &'static str, handler: impl Fn(&Event) + 'static) -> Self {
        self.listeners.push(Listener::new(event, handler));
        self
    }

    /// Appends one child; a string becomes a text node.
    pub fn child(mut self, child: impl Into<Node>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Appends many children.
    pub fn children(mut self, children: impl IntoIterator<Item = Node>) -> Self {
        self.children.extend(children);
        self
    }

    /// Sets the stable identity hint used by keyed lists.
    ///
    /// The key is rendered as the normal `data-ay-key` HTML attribute.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.attrs.retain(|attr| attr.name != "data-ay-key");
        self.attrs.push(Attr::text("data-ay-key", key.clone()));
        self.key = Some(Key::new(Cow::Owned(key)));
        self
    }

    /// Appends an attribute only when the option is `Some`.
    pub fn optional_attr(mut self, attr: Option<Attr>) -> Self {
        if let Some(attr) = attr {
            self.attrs.push(attr);
        }
        self
    }

    /// Appends every attribute produced by an iterator (used by `{..spread}`).
    pub fn attr_list(mut self, attrs: impl IntoIterator<Item = Attr>) -> Self {
        self.attrs.extend(attrs);
        self
    }

    /// Finishes the builder and returns the node.
    pub fn build(self) -> Node {
        Node(Rc::new(NodeData::Element {
            tag: self.tag,
            attrs: self.attrs,
            listeners: self.listeners,
            children: self.children,
            key: self.key,
        }))
    }
}

impl fmt::Debug for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_node(f, &self.0, 0)
    }
}

impl fmt::Debug for NodeData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_node(f, self, 0)
    }
}

fn write_node(f: &mut fmt::Formatter<'_>, node: &NodeData, depth: usize) -> fmt::Result {
    let pad = "  ".repeat(depth);
    match node {
        NodeData::Text(text) => writeln!(f, "{pad}text {text:?}"),
        NodeData::Element {
            tag,
            attrs,
            children,
            key,
            ..
        } => {
            write!(f, "{pad}<{tag}")?;
            for attr in attrs {
                write!(f, " {}={:?}", attr.name, attr.value)?;
            }
            if let Some(key) = key {
                write!(f, " key={key}")?;
            }
            writeln!(f, ">")?;
            for child in children {
                write_node(f, child.data(), depth + 1)?;
            }
            Ok(())
        }
        NodeData::Fragment(children) => {
            writeln!(f, "{pad}fragment")?;
            for child in children {
                write_node(f, child.data(), depth + 1)?;
            }
            Ok(())
        }
        NodeData::Static(inner) => write_node(f, inner.data(), depth),
        NodeData::Dynamic(_) => writeln!(f, "{pad}dynamic(..)"),
        NodeData::Suspense { .. } => writeln!(f, "{pad}suspense(..)"),
    }
}
