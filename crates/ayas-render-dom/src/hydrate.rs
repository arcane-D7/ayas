//! Hydration walker: matches SSR DOM with a `Node` tree and binds reactive changes.
use ayas_core::{Node, NodeData};
use ayas_fiber::bridge;

use crate::binder::{attach_listeners, bind_attrs, bind_slot};
use crate::dom::{Dom, NodeKind};

/// Hydrates the children of `root` against `node` inside a new runtime fiber.
pub fn hydrate_root<D>(dom: &D, root: &D::Node, node: &Node)
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    let fiber = bridge::create_fiber(bridge::current_fiber().as_ref());
    fiber.with(|| {
        let dom_children = dom.children(root);
        if !hydrate_children(dom, &dom_children, std::slice::from_ref(node)) {
            dom.clear(root);
            crate::binder::append_bound(dom, root, node);
        }
    });
}

fn hydrate_children<D>(dom: &D, dom_children: &[D::Node], nodes: &[Node]) -> bool
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    let mut flat = Vec::new();
    flatten(nodes, &mut flat);
    let mut index = 0;
    for item in flat {
        while index < dom_children.len() && dom.kind(&dom_children[index]) == NodeKind::Comment {
            index += 1;
        }
        let Some(dom_node) = dom_children.get(index) else {
            return false;
        };
        index += 1;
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
                if !hydrate_children(
                    dom,
                    std::slice::from_ref(dom_node),
                    std::slice::from_ref(&content()),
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
                if !hydrate_children(dom, &dom.children(dom_node), children) {
                    dom.clear(dom_node);
                    for child in children {
                        crate::binder::append_bound(dom, dom_node, child);
                    }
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
