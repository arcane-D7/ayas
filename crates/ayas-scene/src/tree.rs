//! Deterministic scene-tree conversion from core nodes.
//!
//! Structural HTML tags default to block, phrasing tags to inline, and controls to flex.
//! Head-only tags are omitted with their complete subtrees. Inline CSS is intentionally
//! ignored and reported; native utility classes remain the only style source here.

use std::collections::{BTreeMap, BTreeSet};

use ayas_core::{Node, NodeData};
use ayas_style::{Display, Overflow, Style, StyleEngine};

use crate::{SceneNodeId, Size};

/// One element or text entry in the native scene tree.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneNode {
    /// Stable pre-order identity, starting at one.
    pub id: SceneNodeId,
    /// Element tag, or `None` for text and transparent containers.
    pub tag: Option<String>,
    /// Text content for a text node.
    pub text: Option<String>,
    /// Static and resolved attributes retained for accessibility and interaction.
    pub attrs: BTreeMap<String, String>,
    /// Resolved native style.
    pub style: Style,
    /// Vertical scroll offset in logical pixels.
    pub scroll_offset: f32,
    /// Effective vertical overflow mode.
    pub overflow_y: Overflow,
    /// Child scene nodes.
    pub children: Vec<SceneNode>,
}

/// A resolved scene tree and its viewport.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    /// Root scene node.
    pub root: SceneNode,
    /// Definite viewport dimensions in logical pixels.
    pub viewport: Size,
    /// Stable diagnostics for ignored and unsupported style inputs.
    pub warnings: Vec<String>,
}

/// Build a scene from a core node, resolving each dynamic node and attribute once.
pub fn build_scene(node: &Node, engine: &StyleEngine, viewport: Size) -> Scene {
    let mut builder = Builder {
        engine,
        cache: BTreeMap::new(),
        warnings: BTreeSet::new(),
        next_id: 1,
    };
    let mut roots = builder.visit(node);
    let root = if roots.len() == 1 {
        roots.remove(0)
    } else {
        SceneNode {
            id: builder.allocate(),
            tag: None,
            text: None,
            attrs: BTreeMap::new(),
            style: Style::default(),
            scroll_offset: 0.0,
            overflow_y: Overflow::Visible,
            children: roots,
        }
    };
    Scene {
        root,
        viewport,
        warnings: builder.warnings.into_iter().collect(),
    }
}

struct Builder<'a> {
    engine: &'a StyleEngine,
    cache: BTreeMap<String, Style>,
    warnings: BTreeSet<String>,
    next_id: u64,
}

impl Builder<'_> {
    fn allocate(&mut self) -> SceneNodeId {
        let id = SceneNodeId(self.next_id);
        self.next_id += 1;
        id
    }

    fn visit(&mut self, node: &Node) -> Vec<SceneNode> {
        match node.data() {
            NodeData::Text(text) => vec![self.text(text.to_string())],
            NodeData::Static(inner) => self.visit(inner),
            NodeData::Dynamic(compute) => self.visit(&compute()),
            NodeData::Suspense { fallback, .. } => self.visit(fallback),
            NodeData::Fragment(children) => children
                .iter()
                .flat_map(|child| self.visit(child))
                .collect(),
            NodeData::Element {
                tag,
                attrs,
                children,
                ..
            } => self.visit_element(tag, attrs, children),
        }
    }

    fn visit_element(
        &mut self,
        tag: &str,
        attrs: &[ayas_core::Attr],
        children: &[Node],
    ) -> Vec<SceneNode> {
        if is_head_only(tag) {
            return Vec::new();
        }
        let mut classes = Vec::new();
        let mut scene_attrs = BTreeMap::new();
        for attr in attrs {
            self.read_attribute(attr, tag, &mut classes, &mut scene_attrs);
        }
        let style = self.resolve_classes(&classes, tag);
        let scroll_offset = scroll_offset(&style, &scene_attrs);
        let overflow_y = style.overflow_y.unwrap_or(Overflow::Visible);
        let id = self.allocate();
        let mut children = children
            .iter()
            .flat_map(|child| self.visit(child))
            .collect::<Vec<_>>();
        inherit_text_properties(&mut children, &style);
        let text = (matches!(tag, "input" | "textarea") && children.is_empty())
            .then(|| scene_attrs.get("value").cloned())
            .flatten();
        vec![SceneNode {
            id,
            tag: Some(tag.to_owned()),
            text,
            attrs: scene_attrs,
            style,
            scroll_offset,
            overflow_y,
            children,
        }]
    }

    fn read_attribute(
        &mut self,
        attr: &ayas_core::Attr,
        tag: &str,
        classes: &mut Vec<String>,
        attrs: &mut BTreeMap<String, String>,
    ) {
        let value = attr.value.resolve_text();
        if let Some(value) = &value {
            attrs.insert(attr.name.to_owned(), value.to_string());
        }
        if attr.name == "class" {
            if let Some(value) = value {
                classes.extend(value.split_whitespace().map(str::to_owned));
            }
        } else if attr.name == "style" {
            self.warnings
                .insert(format!("inline style ignored on <{tag}>"));
        }
    }

    fn text(&mut self, text: String) -> SceneNode {
        SceneNode {
            id: self.allocate(),
            tag: None,
            text: Some(text),
            attrs: BTreeMap::new(),
            style: Style::default(),
            scroll_offset: 0.0,
            overflow_y: Overflow::Visible,
            children: Vec::new(),
        }
    }

    fn resolve_classes(&mut self, classes: &[String], tag: &str) -> Style {
        let key = classes.join(" ");
        let mut style = if let Some(style) = self.cache.get(&key) {
            style.clone()
        } else {
            let compiled = self.engine.compile_native(classes);
            for warning in compiled.warnings() {
                self.warnings.insert(warning);
            }
            for class in compiled.unknown {
                self.warnings
                    .insert(format!("class {class}: unknown native class"));
            }
            let value = compiled.style;
            self.cache.insert(key, value.clone());
            value
        };
        if style.display.is_none() {
            style.display = tag_display(tag);
        }
        style
    }
}

fn inherit_text_properties(nodes: &mut [SceneNode], parent: &Style) {
    for node in nodes {
        node.style.color = node.style.color.or(parent.color);
        node.style.font_size = node.style.font_size.or(parent.font_size);
        node.style.font_weight = node.style.font_weight.or(parent.font_weight);
        inherit_text_properties(&mut node.children, &node.style);
    }
}

fn scroll_offset(style: &Style, attrs: &BTreeMap<String, String>) -> f32 {
    if style.overflow_y != Some(Overflow::Scroll) {
        return 0.0;
    }
    attrs
        .get("scroll-top")
        .or_else(|| attrs.get("data-scroll-top"))
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value >= 0.0)
        .unwrap_or(0.0)
}

fn is_head_only(tag: &str) -> bool {
    matches!(tag, "head" | "meta" | "link" | "title" | "style" | "script")
}

fn tag_display(tag: &str) -> Option<Display> {
    if matches!(
        tag,
        "html"
            | "body"
            | "main"
            | "section"
            | "div"
            | "article"
            | "header"
            | "footer"
            | "nav"
            | "ul"
            | "ol"
            | "li"
            | "p"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "form"
            | "label"
            | "table"
            | "pre"
    ) {
        Some(Display::Block)
    } else if matches!(tag, "span" | "a" | "strong" | "em" | "small" | "code") {
        Some(Display::Inline)
    } else if matches!(tag, "button" | "input" | "textarea" | "select") {
        Some(Display::Flex)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ayas_style::Theme;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn builds_preorder_skips_head_and_evaluates_dynamic_once() {
        let count = Rc::new(Cell::new(0));
        let observed = Rc::clone(&count);
        let node = Node::element("main")
            .child(Node::element("head").child("hidden").build())
            .child(Node::dynamic(move || {
                observed.set(observed.get() + 1);
                Node::element("p").child("hello").build()
            }))
            .build();
        let scene = build_scene(
            &node,
            &StyleEngine::new(Theme::default()),
            Size {
                width: 200.0,
                height: 100.0,
            },
        );
        assert_eq!(count.get(), 1);
        assert_eq!(scene.root.tag.as_deref(), Some("main"));
        assert_eq!(scene.root.id, SceneNodeId(1));
        assert_eq!(scene.root.children[0].tag.as_deref(), Some("p"));
        assert_eq!(scene.root.children[0].children[0].id, SceneNodeId(3));
        assert_eq!(scene.root.children.len(), 1);
    }

    #[test]
    fn reports_unknown_and_inline_styles_and_uses_fallback() {
        let node = Node::element("section")
            .attr_text("class", "mystery")
            .attr_text("style", "color:red")
            .child(Node::suspense("fallback".into(), || "resolved".into()))
            .build();
        let scene = build_scene(&node, &StyleEngine::new(Theme::default()), Size::default());
        assert_eq!(scene.root.children[0].text.as_deref(), Some("fallback"));
        assert!(scene.warnings.iter().any(|w| w.contains("mystery")));
        assert!(scene.warnings.iter().any(|w| w.contains("inline style")));
    }
}
