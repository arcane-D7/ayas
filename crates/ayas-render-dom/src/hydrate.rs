//! Hydration walker: matches the SSR DOM with a `Node` tree and binds reactivity.

use std::rc::Rc;

use ayas_core::{Attr, AttrValue, Event, Listener, Node, NodeData};
use ayas_reactive::effect;

use crate::dom::{Dom, NodeKind};

/// Hydrates the children of `root` (the `<ayas-island>` element) against `node`.
pub fn hydrate_root<D>(dom: &D, root: &D::Node, node: &Node)
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    let dom_children = dom.children(root);
    if !hydrate_children(dom, &dom_children, std::slice::from_ref(node)) {
        rebuild_children(dom, root, std::slice::from_ref(node));
    }
}

fn hydrate_children<D>(dom: &D, dom_children: &[D::Node], nodes: &[Node]) -> bool
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    let mut flat = Vec::new();
    flatten(nodes, &mut flat);
    let mut dom_index = 0usize;
    for item in flat {
        while dom_index < dom_children.len()
            && dom.kind(&dom_children[dom_index]) == NodeKind::Comment
        {
            dom_index += 1;
        }
        let Some(dom_node) = dom_children.get(dom_index) else {
            return false;
        };
        dom_index += 1;
        match item.data() {
            NodeData::Text(_) => {
                if dom.kind(dom_node) != NodeKind::Text {
                    return false;
                }
            }
            NodeData::Dynamic(compute) => {
                if dom.kind(dom_node) != NodeKind::Element
                    || dom.tag(dom_node).as_deref() != Some("ayas-slot")
                {
                    return false;
                }
                bind_slot(dom, dom_node, compute.clone());
            }
            NodeData::Suspense { content, .. } => {
                let child = content();
                if !hydrate_children(
                    dom,
                    std::slice::from_ref(dom_node),
                    std::slice::from_ref(&child),
                ) {
                    return false;
                }
            }
            NodeData::Element {
                tag,
                attrs,
                listeners,
                children,
                ..
            } => {
                if dom.kind(dom_node) != NodeKind::Element
                    || dom.tag(dom_node).as_deref() != Some(*tag)
                {
                    return false;
                }
                bind_attrs(dom, dom_node, attrs);
                attach_listeners(dom, dom_node, listeners);
                let children_dom = dom.children(dom_node);
                if !hydrate_children(dom, &children_dom, children) {
                    rebuild_children(dom, dom_node, children);
                }
            }
            NodeData::Fragment(_) | NodeData::Static(_) => {}
        }
    }
    true
}

fn flatten<'a>(nodes: &'a [Node], out: &mut Vec<&'a Node>) {
    for node in nodes {
        match node.data() {
            NodeData::Fragment(children) => flatten(children, out),
            NodeData::Static(inner) => flatten(std::slice::from_ref(inner), out),
            _ => out.push(node),
        }
    }
}

fn bind_slot<D>(dom: &D, slot: &D::Node, compute: Rc<dyn Fn() -> Node>)
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    let dom = dom.clone();
    let slot = slot.clone();
    effect(move || {
        let child = compute();
        dom.clear(&slot);
        append_created(&dom, &slot, &child);
    });
}

fn bind_attrs<D>(dom: &D, node: &D::Node, attrs: &[Attr])
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    for attr in attrs {
        match &attr.value {
            AttrValue::Empty => dom.set_attr(node, attr.name, ""),
            AttrValue::Text(text) => dom.set_attr(node, attr.name, text),
            AttrValue::Dynamic(compute) => {
                let dom = dom.clone();
                let node = node.clone();
                let compute = compute.clone();
                let name = attr.name;
                effect(move || match compute() {
                    Some(value) => dom.set_attr(&node, name, &value),
                    None => dom.remove_attr(&node, name),
                });
            }
        }
    }
}

fn attach_listeners<D>(dom: &D, node: &D::Node, listeners: &[Listener])
where
    D: Dom,
{
    for listener in listeners {
        let event = listener.event.strip_prefix("on").unwrap_or(listener.event);
        let handler = listener.handler.clone();
        let kind = listener.event;
        dom.add_listener(node, event, Box::new(move || handler(&Event::new(kind))));
    }
}

fn rebuild_children<D>(dom: &D, parent: &D::Node, nodes: &[Node])
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    dom.clear(parent);
    for node in nodes {
        append_created(dom, parent, node);
    }
}

fn append_created<D>(dom: &D, parent: &D::Node, node: &Node)
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    match node.data() {
        NodeData::Text(text) => {
            let child = dom.create_text(text);
            dom.append(parent, &child);
        }
        NodeData::Fragment(children) => {
            for child in children {
                append_created(dom, parent, child);
            }
        }
        NodeData::Static(inner) => append_created(dom, parent, inner),
        NodeData::Dynamic(compute) => append_created(dom, parent, &compute()),
        NodeData::Suspense { content, .. } => append_created(dom, parent, &content()),
        NodeData::Element {
            tag,
            attrs,
            listeners,
            children,
            ..
        } => {
            let element = dom.create_element(tag);
            bind_attrs(dom, &element, attrs);
            attach_listeners(dom, &element, listeners);
            for child in children {
                append_created(dom, &element, child);
            }
            dom.append(parent, &element);
        }
    }
}
