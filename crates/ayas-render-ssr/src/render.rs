//! Node to HTML writing.

use std::fmt;
use std::rc::Rc;

use ayas_core::{Attr, AttrValue, Node, NodeData};

use crate::escape::{write_escaped_attribute, write_escaped_text};

const DOCTYPE: &str = "<!DOCTYPE html>";
type PendingHole = (usize, Rc<dyn Fn() -> Node>);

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

/// The shell HTML and resolved content for each deferred suspense hole.
#[derive(Debug, Clone, Default)]
pub struct StreamOutput {
    /// HTML rendered without resolving suspense content outside islands.
    pub shell: String,
    /// Hole ids and their fully rendered content, in depth-first order.
    pub holes: Vec<(usize, String)>,
}

/// Renders a static shell and resolves each suspense hole with fresh render state.
pub fn render_stream(node: &Node) -> StreamOutput {
    let mut shell = String::new();
    let mut state = RenderState::default();
    let mut pending = Vec::new();
    let _ = write_plan(node, &mut shell, &mut state, &mut pending);
    let holes = pending
        .into_iter()
        .map(|(id, content)| (id, render(&content())))
        .collect();
    StreamOutput { shell, holes }
}

/// Renders a shell without evaluating suspense content closures.
pub fn render_shell(node: &Node) -> String {
    let mut shell = String::new();
    let mut state = RenderState::default();
    let mut pending = Vec::new();
    let _ = write_plan(node, &mut shell, &mut state, &mut pending);
    shell
}

/// Renders a stream output and prefixes its shell with a document type declaration.
pub fn render_document_stream(node: &Node) -> StreamOutput {
    let mut output = render_stream(node);
    output.shell.insert_str(0, DOCTYPE);
    output
}

/// Renders a node tree as an HTML fragment without a document type declaration.
pub fn render_fragment(node: &Node) -> String {
    render(node)
}

/// The HTML shell and depth-first ids of its pending suspense placeholders.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShellPlan {
    /// Document shell HTML including its doctype.
    pub html: String,
    /// Hole ids in the order placeholders appear in the shell.
    pub hole_ids: Vec<usize>,
}

/// Renders a document shell and returns its pending suspense ids in depth-first order.
pub fn render_document_shell_plan(node: &Node) -> ShellPlan {
    let mut html = String::from(DOCTYPE);
    let mut state = RenderState::default();
    let mut pending = Vec::new();
    let _ = write_plan(node, &mut html, &mut state, &mut pending);
    ShellPlan {
        html,
        hole_ids: pending.into_iter().map(|(id, _)| id).collect(),
    }
}

/// Renders a document shell and prefixes it with a document type declaration.
pub fn render_document_shell(node: &Node) -> String {
    render_document_shell_plan(node).html
}

/// Builds the exact template-and-script chunk that replaces one shell hole.
pub fn hole_swap_chunk(id: usize, content_html: &str) -> String {
    format!(
        "<template data-ayas-ppr=\"{id}\">{content_html}</template><script>(function(){{var t=document.currentScript&&document.currentScript.previousElementSibling;var h=document.querySelector('ayas-suspense[data-ayas-hole=\"{id}\"]');if(h&&t){{h.replaceWith(t.content);}}if(t){{t.remove();}}}})()</script>"
    )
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

fn write_plan(
    node: &Node,
    out: &mut impl fmt::Write,
    state: &mut RenderState,
    pending: &mut Vec<PendingHole>,
) -> fmt::Result {
    match node.data() {
        NodeData::Suspense { fallback, content } if state.island_slot.is_none() => {
            let id = pending.len();
            pending.push((id, content.clone()));
            write!(out, "<ayas-suspense data-ayas-hole=\"{id}\">")?;
            write_plan(fallback, out, state, pending)?;
            out.write_str("</ayas-suspense>")
        }
        NodeData::Suspense { content, .. } => write_plan(&content(), out, state, pending),
        NodeData::Fragment(children) => {
            for child in children {
                write_plan(child, out, state, pending)?;
            }
            Ok(())
        }
        NodeData::Static(inner) => write_plan(inner, out, state, pending),
        NodeData::Dynamic(compute) => write_plan(&compute(), out, state, pending),
        NodeData::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            out.write_char('<')?;
            out.write_str(tag)?;
            for attr in attrs {
                write_attr(attr, out)?;
            }
            out.write_char('>')?;
            if is_void(tag) {
                return Ok(());
            }
            let is_island = *tag == "ayas-island"
                || attrs
                    .iter()
                    .any(|attr| attr.name == ayas_core::island::ISLAND_ATTR);
            let previous = (state.island_slot, state.slots_enabled);
            if is_island {
                state.island_slot = Some(0);
                state.slots_enabled = true;
            }
            for child in children {
                write_plan(child, out, state, pending)?;
            }
            if is_island {
                state.island_slot = previous.0;
                state.slots_enabled = previous.1;
            }
            out.write_str("</")?;
            out.write_str(tag)?;
            out.write_char('>')
        }
        _ => write_node_inner(node, out, state),
    }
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
        NodeData::Suspense { content, .. } => write_node_inner(&content(), out, state),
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
