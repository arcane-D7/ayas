//! Node to HTML writing.

use std::fmt;

use ayas_core::{Attr, AttrValue, Node, NodeData};

use crate::escape::{write_escaped_attribute, write_escaped_text};

const DOCTYPE: &str = "<!DOCTYPE html>";

/// Rendering state: inside an island every dynamic node becomes a `<ayas-slot>`
/// marker numbered in document order (depth-first, slot content is not numbered).
#[derive(Default)]
struct RenderState {
    island_slot: Option<usize>,
    slots_enabled: bool,
}

/// Renders a node tree to an HTML string.
pub fn render(node: &Node) -> String {
    let mut out = String::new();
    let _ = write_node(node, &mut out);
    out
}

/// Renders a document: `<!DOCTYPE html>` followed by the node tree.
pub fn render_document(node: &Node) -> String {
    let mut out = String::from(DOCTYPE);
    let _ = write_node(node, &mut out);
    out
}

/// Writes a node tree as HTML into any [`fmt::Write`] sink.
///
/// Text and attribute values are escaped; void elements render without a closing
/// tag; dynamic nodes and dynamic attribute closures are evaluated once. Inside an
/// `<ayas-island>` element every dynamic node is wrapped in
/// `<ayas-slot data-ay="N" style="display:contents">` for hydration.
pub fn write_node(node: &Node, out: &mut impl fmt::Write) -> fmt::Result {
    let mut state = RenderState::default();
    write_node_inner(node, out, &mut state)
}

fn write_node_inner(
    node: &Node,
    out: &mut impl fmt::Write,
    state: &mut RenderState,
) -> fmt::Result {
    match node.data() {
        NodeData::Text(text) => write_escaped_text(text, out),
        NodeData::Fragment(children) => {
            for child in children {
                write_node_inner(child, out, state)?;
            }
            Ok(())
        }
        NodeData::Static(inner) => write_node_inner(inner, out, state),
        NodeData::Dynamic(compute) => {
            let child = compute();
            let slot = match (state.island_slot, state.slots_enabled) {
                (Some(slot), true) => Some(slot),
                _ => None,
            };
            if let Some(slot) = slot {
                write!(
                    out,
                    "<ayas-slot data-ay=\"{slot}\" style=\"display:contents\">"
                )?;
                if let Some(counter) = state.island_slot.as_mut() {
                    *counter += 1;
                }
                let previous = state.slots_enabled;
                state.slots_enabled = false;
                write_node_inner(&child, out, state)?;
                state.slots_enabled = previous;
                out.write_str("</ayas-slot>")
            } else {
                write_node_inner(&child, out, state)
            }
        }
        NodeData::Element {
            tag,
            attrs,
            children,
            ..
        } => write_element(tag, attrs, children, out, state),
    }
}

fn write_element(
    tag: &str,
    attrs: &[Attr],
    children: &[Node],
    out: &mut impl fmt::Write,
    state: &mut RenderState,
) -> fmt::Result {
    out.write_char('<')?;
    out.write_str(tag)?;
    for attr in attrs {
        write_attr(attr, out)?;
    }
    out.write_char('>')?;
    if is_void(tag) {
        return Ok(());
    }
    let is_island = tag == "ayas-island"
        || attrs
            .iter()
            .any(|attr| attr.name == ayas_core::island::ISLAND_ATTR);
    if is_island {
        let saved_slot = state.island_slot;
        let saved_enabled = state.slots_enabled;
        state.island_slot = Some(0);
        state.slots_enabled = true;
        for child in children {
            write_node_inner(child, out, state)?;
        }
        state.island_slot = saved_slot;
        state.slots_enabled = saved_enabled;
    } else {
        for child in children {
            write_node_inner(child, out, state)?;
        }
    }
    out.write_str("</")?;
    out.write_str(tag)?;
    out.write_char('>')
}

fn is_void(tag: &str) -> bool {
    ayas_elements::element(tag).is_some_and(|def| def.void)
}

fn write_attr(attr: &Attr, out: &mut impl fmt::Write) -> fmt::Result {
    match &attr.value {
        AttrValue::Empty => {
            out.write_char(' ')?;
            out.write_str(attr.name)
        }
        AttrValue::Text(text) => write_named(attr.name, text, out),
        AttrValue::Dynamic(_) => match attr.value.resolve_text() {
            Some(text) => write_named(attr.name, &text, out),
            None => Ok(()),
        },
    }
}

fn write_named(name: &str, value: &str, out: &mut impl fmt::Write) -> fmt::Result {
    out.write_char(' ')?;
    out.write_str(name)?;
    out.write_str("=\"")?;
    write_escaped_attribute(value, out)?;
    out.write_char('"')
}
