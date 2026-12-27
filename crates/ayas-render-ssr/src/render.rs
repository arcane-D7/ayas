//! Node to HTML writing.

use std::fmt;

use ayas_core::{Attr, AttrValue, Node, NodeData};

use crate::escape::{write_escaped_attribute, write_escaped_text};

const DOCTYPE: &str = "<!DOCTYPE html>";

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
/// tag; dynamic nodes and dynamic attribute closures are evaluated once.
pub fn write_node(node: &Node, out: &mut impl fmt::Write) -> fmt::Result {
    match node.data() {
        NodeData::Text(text) => write_escaped_text(text, out),
        NodeData::Fragment(children) => {
            for child in children {
                write_node(child, out)?;
            }
            Ok(())
        }
        NodeData::Static(inner) => write_node(inner, out),
        NodeData::Dynamic(compute) => {
            let child = compute();
            write_node(&child, out)
        }
        NodeData::Element {
            tag,
            attrs,
            children,
            ..
        } => write_element(tag, attrs, children, out),
    }
}

fn write_element(
    tag: &str,
    attrs: &[Attr],
    children: &[Node],
    out: &mut impl fmt::Write,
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
    for child in children {
        write_node(child, out)?;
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
