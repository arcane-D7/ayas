//! Fine-grained DOM bindings used by hydration and rebuilt dynamic slots.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use ayas_core::{Attr, AttrValue, Event, Listener, Node, NodeData};
use ayas_fiber::{Fiber, bridge};
use ayas_reactive::effect;

use crate::dom::{Dom, NodeKind};

pub(crate) fn bind_attrs<D: Dom + Clone + 'static>(dom: &D, node: &D::Node, attrs: &[Attr])
where
    D::Node: 'static,
{
    for attr in attrs {
        match &attr.value {
            AttrValue::Empty => set_attr_if_changed(dom, node, attr.name, Some(String::new())),
            AttrValue::Text(value) => {
                set_attr_if_changed(dom, node, attr.name, Some(value.to_string()))
            }
            AttrValue::Dynamic(compute) => {
                let dom = dom.clone();
                let node = node.clone();
                let compute = compute.clone();
                let name = attr.name;
                effect(move || {
                    set_attr_if_changed(&dom, &node, name, compute());
                });
            }
        }
    }
}

fn set_attr_if_changed<D: Dom>(dom: &D, node: &D::Node, name: &str, value: Option<String>) {
    if dom.get_attr(node, name) != value {
        match value {
            Some(value) => dom.set_attr(node, name, &value),
            None => dom.remove_attr(node, name),
        }
    }
}

pub(crate) fn attach_listeners<D: Dom>(dom: &D, node: &D::Node, listeners: &[Listener]) {
    for listener in listeners {
        let event = listener.event.strip_prefix("on").unwrap_or(listener.event);
        let handler = listener.handler.clone();
        let kind = listener.event;
        dom.add_listener(
            node,
            event,
            Box::new(move || bridge::batch(|| handler(&Event::new(kind)))),
        );
    }
}

pub(crate) fn append_bound<D>(dom: &D, parent: &D::Node, node: &Node)
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    match node.data() {
        NodeData::Text(text) => dom.append(parent, &dom.create_text(text)),
        NodeData::Fragment(children) => {
            for child in children {
                append_bound(dom, parent, child);
            }
        }
        NodeData::Static(inner) => append_bound(dom, parent, inner),
        NodeData::Dynamic(compute) => {
            let slot = dom.create_element("ayas-slot");
            dom.append(parent, &slot);
            bind_slot(dom, &slot, compute.clone());
        }
        NodeData::Suspense { content, .. } => append_bound(dom, parent, &content()),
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
                append_bound(dom, &element, child);
            }
            dom.append(parent, &element);
        }
    }
}

pub(crate) fn bind_slot<D>(dom: &D, slot: &D::Node, compute: Rc<dyn Fn() -> Node>)
where
    D: Dom + Clone + 'static,
    D::Node: 'static,
{
    let dom = dom.clone();
    let slot = slot.clone();
    let parent_fiber = bridge::current_fiber();
    let child_fiber: Rc<RefCell<Option<Fiber>>> = Rc::new(RefCell::new(None));
    effect(move || {
        let child = compute();
        let fiber = bridge::create_fiber(parent_fiber.as_ref());
        fiber.with(|| reconcile_root(&dom, &slot, &child));
        if let Some(old) = child_fiber.borrow_mut().replace(fiber) {
            old.dispose();
        }
    });
}

fn reconcile_root<D: Dom + Clone + 'static>(dom: &D, parent: &D::Node, child: &Node)
where
    D::Node: 'static,
{
    let old = dom.children(parent);
    if old.len() == 1 && same_element(dom, &old[0], child) {
        patch_element(dom, &old[0], child);
    } else if old.len() == 1
        && dom.kind(&old[0]) == NodeKind::Text
        && matches!(child.data(), NodeData::Text(_))
    {
        patch_node(dom, &old[0], child);
    } else {
        for node in old {
            remove_tree(dom, parent, &node);
        }
        append_bound(dom, parent, child);
    }
}

fn same_element<D: Dom>(dom: &D, existing: &D::Node, node: &Node) -> bool {
    matches!(node.data(), NodeData::Element { tag, .. } if dom.kind(existing) == NodeKind::Element && dom.tag(existing).as_deref() == Some(*tag))
}

fn patch_node<D: Dom + Clone + 'static>(dom: &D, existing: &D::Node, node: &Node)
where
    D::Node: 'static,
{
    match node.data() {
        NodeData::Text(text) if dom.kind(existing) == NodeKind::Text => {
            if dom.text(existing).as_deref() != Some(text) {
                dom.set_text(existing, text);
            }
        }
        NodeData::Element { .. } if same_element(dom, existing, node) => {
            patch_element(dom, existing, node)
        }
        _ => {}
    }
}
fn patch_element<D: Dom + Clone + 'static>(dom: &D, element: &D::Node, node: &Node)
where
    D::Node: 'static,
{
    if let NodeData::Element {
        attrs,
        listeners,
        children,
        ..
    } = node.data()
    {
        let names: Vec<&str> = attrs.iter().map(|a| a.name).collect();
        for attr_name in dom.attr_names(element) {
            if !names.contains(&attr_name.as_str()) {
                dom.remove_attr(element, &attr_name);
            }
        }
        bind_attrs(dom, element, attrs);
        dom.remove_listeners(element);
        attach_listeners(dom, element, listeners);
        reconcile_children(dom, element, children);
    }
}
fn reconcile_children<D: Dom + Clone + 'static>(dom: &D, parent: &D::Node, nodes: &[Node])
where
    D::Node: 'static,
{
    let old = dom.children(parent);
    let keyed = prune_missing_keys(dom, parent, &old, nodes);
    let old = dom.children(parent);
    let mut used = Vec::new();
    for (index, child) in nodes.iter().enumerate() {
        let existing = match_old_child(dom, &old, &keyed, index, child);
        let actual = if let Some(existing) = existing {
            patch_node(dom, &existing, child);
            used.push(existing.clone());
            Some(existing)
        } else {
            create_child(dom, parent, child)
        };
        let Some(actual) = actual else { continue };
        place_child(dom, parent, index, &actual);
    }
    remove_unused(dom, parent, &old, &used);
}

fn prune_missing_keys<D: Dom>(
    dom: &D,
    parent: &D::Node,
    old: &[D::Node],
    nodes: &[Node],
) -> BTreeMap<String, D::Node> {
    let desired: Vec<String> = nodes.iter().filter_map(extract_key).collect();
    let mut keyed = BTreeMap::new();
    for item in old {
        if let Some(key) = dom.get_attr(item, "data-ay-key") {
            if desired.contains(&key) {
                keyed.insert(key, item.clone());
            } else {
                remove_tree(dom, parent, item);
            }
        }
    }
    keyed
}

fn match_old_child<D: Dom>(
    dom: &D,
    old: &[D::Node],
    keyed: &BTreeMap<String, D::Node>,
    index: usize,
    child: &Node,
) -> Option<D::Node> {
    let key = extract_key(child);
    key.as_ref()
        .and_then(|value| keyed.get(value))
        .cloned()
        .or_else(|| {
            if key.is_none() {
                old.get(index)
                    .filter(|node| dom.get_attr(node, "data-ay-key").is_none())
                    .cloned()
            } else {
                None
            }
        })
}

fn create_child<D: Dom + Clone + 'static>(
    dom: &D,
    parent: &D::Node,
    child: &Node,
) -> Option<D::Node>
where
    D::Node: 'static,
{
    let before = dom.children(parent).len();
    append_bound(dom, parent, child);
    dom.children(parent).get(before).cloned()
}

fn place_child<D: Dom>(dom: &D, parent: &D::Node, index: usize, actual: &D::Node) {
    let next = dom.children(parent).get(index).cloned();
    if !next
        .as_ref()
        .is_some_and(|node| dom.same_node(node, actual))
    {
        if let Some(reference) = next {
            dom.insert_before(parent, actual, &reference);
        } else {
            dom.append(parent, actual);
        }
    }
}

fn remove_unused<D: Dom>(dom: &D, parent: &D::Node, old: &[D::Node], used: &[D::Node]) {
    for item in old {
        if !used.iter().any(|kept| dom.same_node(kept, item)) {
            remove_tree(dom, parent, item);
        }
    }
}

fn extract_key(node: &Node) -> Option<String> {
    let NodeData::Element { attrs, .. } = node.data() else {
        return None;
    };
    attrs.iter().find_map(|attr| {
        if attr.name == "data-ay-key" {
            match &attr.value {
                AttrValue::Text(v) => Some(v.to_string()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn remove_tree<D: Dom>(dom: &D, parent: &D::Node, node: &D::Node) {
    remove_tree_listeners(dom, node);
    dom.remove_child(parent, node);
}
pub(crate) fn remove_tree_listeners<D: Dom>(dom: &D, node: &D::Node) {
    dom.remove_listeners(node);
    for child in dom.children(node) {
        remove_tree_listeners(dom, &child);
    }
}
