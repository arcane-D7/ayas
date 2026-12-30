//! Accessibility tree derived from scene semantics and computed layout.

use crate::{Layout, Rect, Scene, SceneNode, SceneNodeId};

/// Accessibility node with scene bounds and semantic metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneA11yNode {
    /// Source scene identity.
    pub id: SceneNodeId,
    /// Accessible role.
    pub role: String,
    /// Accessible name.
    pub name: String,
    /// Current value, when available.
    pub value: Option<String>,
    /// Absolute bounds from the most recent layout.
    pub bounds: Rect,
    /// Whether this node participates in sequential focus.
    pub focusable: bool,
    /// Accessible states such as disabled or expanded.
    pub states: Vec<String>,
    /// Accessible descendants.
    pub children: Vec<SceneA11yNode>,
}

/// Build an accessibility tree. Bounds require a prior `layout_scene` call.
pub fn build_a11y_tree(scene: &Scene, layout: &Layout) -> SceneA11yNode {
    build_node(&scene.root, layout, 0.0, None).unwrap_or_else(|| SceneA11yNode {
        id: scene.root.id,
        role: "generic".into(),
        name: String::new(),
        value: None,
        bounds: layout.get(scene.root.id).unwrap_or_default(),
        focusable: false,
        states: Vec::new(),
        children: Vec::new(),
    })
}

fn build_node(
    node: &SceneNode,
    layout: &Layout,
    offset: f32,
    clip: Option<Rect>,
) -> Option<SceneA11yNode> {
    if is_hidden(node) {
        return None;
    }
    let raw = layout.get(node.id).unwrap_or_default();
    let shifted = Rect {
        y: raw.y - offset,
        ..raw
    };
    let bounds = clip.map_or(shifted, |clip_rect| {
        shifted.intersection(clip_rect).unwrap_or(Rect {
            x: clip_rect.x,
            y: clip_rect.y,
            width: 0.0,
            height: 0.0,
        })
    });
    let next_clip = if node.overflow_y == ayas_style::Overflow::Visible {
        clip
    } else {
        Some(clip.map_or(shifted, |outer| {
            outer.intersection(shifted).unwrap_or(Rect {
                x: outer.x,
                y: outer.y,
                width: 0.0,
                height: 0.0,
            })
        }))
    };
    let next_offset = offset
        + if node.overflow_y == ayas_style::Overflow::Scroll {
            node.scroll_offset
        } else {
            0.0
        };
    let children = node
        .children
        .iter()
        .filter_map(|child| build_node(child, layout, next_offset, next_clip))
        .collect();
    build_semantics(node, bounds, children)
}

fn build_semantics(
    node: &SceneNode,
    bounds: Rect,
    children: Vec<SceneA11yNode>,
) -> Option<SceneA11yNode> {
    if is_hidden(node) {
        return None;
    }
    let tag = node.tag.as_deref().unwrap_or("generic");
    let role = role(node, tag);
    let name = node
        .attrs
        .get("aria-label")
        .filter(|v| !v.trim().is_empty())
        .cloned()
        .or_else(|| {
            let text = text_content(node);
            (!text.is_empty()).then_some(text)
        })
        .or_else(|| node.attrs.get("title").cloned())
        .or_else(|| node.attrs.get("placeholder").cloned())
        .unwrap_or_default();
    let mut states = Vec::new();
    for key in [
        "aria-checked",
        "aria-expanded",
        "aria-selected",
        "aria-disabled",
    ] {
        if let Some(v) = node.attrs.get(key) {
            states.push(format!("{}={v}", key.trim_start_matches("aria-")));
        }
    }
    if node.attrs.contains_key("disabled") {
        states.push("disabled=true".into());
    }
    Some(SceneA11yNode {
        id: node.id,
        role,
        name,
        value: node.attrs.get("value").cloned(),
        bounds,
        focusable: focusable(node, tag),
        states,
        children,
    })
}

fn role(node: &SceneNode, tag: &str) -> String {
    if let Some(role) = node.attrs.get("role")
        && valid_role(role)
    {
        return role.clone();
    }
    match tag {
        "button" => "button",
        "a" if node.attrs.contains_key("href") => "link",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "input" => match node.attrs.get("type").map(String::as_str).unwrap_or("text") {
            "search" => "searchbox",
            "button" | "submit" => "button",
            _ => "textbox",
        },
        "textarea" => "textbox",
        "select" => "combobox",
        "ul" | "ol" => "list",
        "li" => "listitem",
        "img" => "img",
        "nav" => "navigation",
        "main" => "main",
        "header" => "banner",
        "footer" => "contentinfo",
        "form" => "form",
        "section" => "region",
        "article" => "article",
        "label" => "label",
        _ => "generic",
    }
    .into()
}

fn valid_role(role: &str) -> bool {
    matches!(
        role,
        "button"
            | "link"
            | "heading"
            | "textbox"
            | "searchbox"
            | "combobox"
            | "list"
            | "listitem"
            | "img"
            | "navigation"
            | "main"
            | "banner"
            | "contentinfo"
            | "form"
            | "region"
            | "article"
            | "label"
            | "generic"
            | "checkbox"
            | "radio"
            | "switch"
            | "presentation"
            | "none"
    )
}

fn text_content(node: &SceneNode) -> String {
    let mut text = node.text.clone().unwrap_or_default();
    for child in &node.children {
        text.push(' ');
        text.push_str(&text_content(child));
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_hidden(node: &SceneNode) -> bool {
    node.attrs
        .get("aria-hidden")
        .is_some_and(|v| v.eq_ignore_ascii_case("true"))
        || node.attrs.contains_key("hidden")
        || node.style.display == Some(ayas_style::Display::None)
}

fn focusable(node: &SceneNode, tag: &str) -> bool {
    if let Some(value) = node.attrs.get("tabindex") {
        return value.parse::<i32>().is_ok_and(|v| v >= 0);
    }
    matches!(tag, "button" | "input" | "select" | "textarea")
        || (tag == "a" && node.attrs.contains_key("href"))
}

/// Look up a node's computed bounds.
pub fn bounds_of(layout: &Layout, id: SceneNodeId) -> Option<Rect> {
    layout.get(id)
}
