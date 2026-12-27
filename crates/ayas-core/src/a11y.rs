//! Accessibility tree model and builder (roles, names, states).

use std::borrow::Cow;

use crate::node::{Attr, AttrValue, Node, NodeData};
use ayas_elements as elements;

/// Toggle state for checkable controls and pressed buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
    /// Off or not pressed (`false`).
    False,
    /// On or pressed (`true`).
    True,
    /// Partially checked (`mixed`).
    Mixed,
}

/// Accessibility state derived from HTML and ARIA attributes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct A11yState {
    /// Control is disabled.
    pub disabled: bool,
    /// Field is required.
    pub required: bool,
    /// Check state of a checkbox, radio or switch.
    pub checked: Option<Toggle>,
    /// Expansion state of a disclosure control.
    pub expanded: Option<bool>,
    /// Selection state of an option, tab or row.
    pub selected: Option<bool>,
    /// Pressed state of a toggle button.
    pub pressed: Option<Toggle>,
    /// Heading or tree level.
    pub level: Option<u8>,
}

/// One node of the accessibility tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A11yNode {
    /// HTML `id` attribute, when present.
    pub id: Option<String>,
    /// Resolved concrete ARIA role, when one applies.
    pub role: Option<&'static str>,
    /// Accessible name.
    pub name: Option<String>,
    /// Current value (form fields, range widgets).
    pub value: Option<String>,
    /// Derived state.
    pub state: A11yState,
    /// Child accessibility nodes.
    pub children: Vec<A11yNode>,
}

/// Builds the accessibility tree for `node`.
///
/// Returns `None` when nothing accessible is produced. Subtrees with
/// `aria-hidden="true"`, `hidden`, or a non-rendered tag (`script`, `style`, ...) are
/// skipped. `role="presentation"` and `role="none"` splice their children into the
/// parent. Dynamic nodes and dynamic attribute closures are evaluated once.
pub fn build_a11y_tree(node: &Node) -> Option<A11yNode> {
    let mut collected = Vec::new();
    collect(node, &mut collected);
    match collected.len() {
        0 => None,
        1 => collected.pop(),
        _ => Some(A11yNode {
            id: None,
            role: None,
            name: None,
            value: None,
            state: A11yState::default(),
            children: collected,
        }),
    }
}

fn collect(node: &Node, out: &mut Vec<A11yNode>) {
    match node.data() {
        NodeData::Text(_) => {}
        NodeData::Fragment(children) => {
            for child in children {
                collect(child, out);
            }
        }
        NodeData::Static(inner) => collect(inner, out),
        NodeData::Dynamic(compute) => {
            let child = compute();
            collect(&child, out);
        }
        NodeData::Suspense { content, .. } => collect(&content(), out),
        NodeData::Element { .. } => collect_element(node, out),
    }
}

fn collect_element(node: &Node, out: &mut Vec<A11yNode>) {
    let NodeData::Element {
        tag,
        attrs,
        children,
        ..
    } = node.data()
    else {
        return;
    };
    if is_hidden(attrs) || is_skipped_tag(tag) {
        return;
    }
    let role = resolve_role(tag, attrs);
    if matches!(role, Some("presentation" | "none")) {
        for child in children {
            collect(child, out);
        }
        return;
    }
    let mut a11y_children = Vec::new();
    for child in children {
        collect(child, &mut a11y_children);
    }
    out.push(A11yNode {
        id: attr_string(attrs, "id"),
        role,
        name: accessible_name(tag, attrs, role, children),
        value: accessible_value(tag, attrs, children),
        state: a11y_state(tag, attrs),
        children: a11y_children,
    });
}

fn is_hidden(attrs: &[Attr]) -> bool {
    attr_equals(attrs, "aria-hidden", "true") || attr_is_present(attrs, "hidden")
}

fn attr_is_present(attrs: &[Attr], name: &str) -> bool {
    attrs
        .iter()
        .rev()
        .find(|attr| attr.name == name)
        .is_some_and(|attr| attr.value.resolve_text().is_some())
}

fn is_skipped_tag(tag: &str) -> bool {
    matches!(
        tag,
        "script" | "style" | "head" | "meta" | "link" | "template" | "noscript" | "title" | "base"
    )
}

fn resolve_role(tag: &'static str, attrs: &[Attr]) -> Option<&'static str> {
    if let Some(explicit) = attr_string(attrs, "role") {
        let mut tokens = explicit.split_whitespace();
        if let Some(found) = tokens.find_map(elements::role) {
            return Some(found.name);
        }
    }
    let def = elements::element(tag)?;
    def.implicit_role(&|name| static_attr(attrs, name).map(str::to_owned))
}

fn accessible_name(
    tag: &'static str,
    attrs: &[Attr],
    role: Option<&'static str>,
    children: &[Node],
) -> Option<String> {
    if let Some(label) = attr_string(attrs, "aria-label")
        && !label.trim().is_empty()
    {
        return Some(label);
    }
    if matches!(tag, "img" | "area" | "input")
        && let Some(alt) = attr_string(attrs, "alt")
        && !alt.trim().is_empty()
    {
        return Some(alt);
    }
    if takes_name_from_contents(role)
        || (role.is_some()
            && children
                .iter()
                .all(|child| matches!(child.data(), NodeData::Text(_))))
    {
        let text = text_content(children);
        if !text.is_empty() {
            return Some(text);
        }
    }
    for name in ["title", "placeholder"] {
        if let Some(value) = attr_string(attrs, name)
            && !value.trim().is_empty()
        {
            return Some(value);
        }
    }
    None
}

fn accessible_value(tag: &str, attrs: &[Attr], children: &[Node]) -> Option<String> {
    if tag == "textarea" {
        let text = text_content(children);
        return (!text.is_empty()).then_some(text);
    }
    if matches!(
        tag,
        "input" | "select" | "progress" | "meter" | "output" | "option"
    ) {
        return attr_string(attrs, "value");
    }
    None
}

fn takes_name_from_contents(role: Option<&'static str>) -> bool {
    matches!(
        role,
        Some(
            "button"
                | "link"
                | "heading"
                | "checkbox"
                | "radio"
                | "switch"
                | "option"
                | "menuitem"
                | "menuitemcheckbox"
                | "menuitemradio"
                | "tab"
                | "treeitem"
                | "tooltip"
                | "cell"
                | "gridcell"
                | "columnheader"
                | "rowheader"
                | "status"
                | "alert"
                | "log"
                | "timer"
                | "progressbar"
                | "meter"
                | "paragraph"
                | "strong"
                | "emphasis"
                | "code"
                | "blockquote"
                | "deletion"
                | "insertion"
                | "mark"
                | "subscript"
                | "superscript"
                | "term"
                | "time"
                | "caption"
                | "definition"
                | "listitem"
        )
    )
}

fn text_content(children: &[Node]) -> String {
    let mut raw = String::new();
    for child in children {
        text_of_node(child, &mut raw);
    }
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_of_node(node: &Node, out: &mut String) {
    match node.data() {
        NodeData::Text(text) => out.push_str(text),
        NodeData::Fragment(children) => {
            for child in children {
                text_of_node(child, out);
            }
        }
        NodeData::Static(inner) => text_of_node(inner, out),
        NodeData::Dynamic(compute) => {
            let child = compute();
            text_of_node(&child, out);
        }
        NodeData::Suspense { content, .. } => text_of_node(&content(), out),
        NodeData::Element { tag, children, .. } => {
            if !matches!(*tag, "script" | "style") {
                for child in children {
                    text_of_node(child, out);
                }
            }
        }
    }
}

fn a11y_state(tag: &str, attrs: &[Attr]) -> A11yState {
    A11yState {
        disabled: has_attr(attrs, "disabled") || attr_equals(attrs, "aria-disabled", "true"),
        required: has_attr(attrs, "required") || attr_equals(attrs, "aria-required", "true"),
        checked: toggle_from_aria(attrs, "aria-checked")
            .or_else(|| has_attr(attrs, "checked").then_some(Toggle::True)),
        expanded: bool_from_aria(attrs, "aria-expanded"),
        selected: bool_from_aria(attrs, "aria-selected"),
        pressed: toggle_from_aria(attrs, "aria-pressed"),
        level: aria_level(attrs).or_else(|| heading_level(tag)),
    }
}

fn toggle_from_aria(attrs: &[Attr], name: &str) -> Option<Toggle> {
    match attr_string(attrs, name)?.as_str() {
        "true" => Some(Toggle::True),
        "false" => Some(Toggle::False),
        "mixed" => Some(Toggle::Mixed),
        _ => None,
    }
}

fn bool_from_aria(attrs: &[Attr], name: &str) -> Option<bool> {
    match attr_string(attrs, name)?.as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn aria_level(attrs: &[Attr]) -> Option<u8> {
    let level = attr_string(attrs, "aria-level")?.parse::<u8>().ok()?;
    (level > 0).then_some(level)
}

fn heading_level(tag: &str) -> Option<u8> {
    match tag {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

fn has_attr(attrs: &[Attr], name: &str) -> bool {
    attrs.iter().any(|attr| attr.name == name)
}

fn attr_equals(attrs: &[Attr], name: &str, expected: &str) -> bool {
    attr_string(attrs, name).is_some_and(|value| value.eq_ignore_ascii_case(expected))
}

/// Resolves the last attribute with `name` to an owned string, evaluating dynamic values.
fn attr_string(attrs: &[Attr], name: &str) -> Option<String> {
    let attr = attrs.iter().rev().find(|attr| attr.name == name)?;
    attr.value.resolve_text().map(Cow::into_owned)
}

/// Returns a borrowed value for static attributes (used by the role lookup).
fn static_attr<'a>(attrs: &'a [Attr], name: &str) -> Option<&'a str> {
    let attr = attrs.iter().rev().find(|attr| attr.name == name)?;
    match &attr.value {
        AttrValue::Empty => Some(""),
        AttrValue::Text(text) => Some(text.as_ref()),
        AttrValue::Dynamic(_) => None,
    }
}
