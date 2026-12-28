//! Fine-grained DOM bindings used by hydration and rebuilt dynamic slots.
use std::cell::RefCell;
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
            AttrValue::Empty => dom.set_attr(node, attr.name, ""),
            AttrValue::Text(value) => dom.set_attr(node, attr.name, value),
            AttrValue::Dynamic(compute) => {
                let dom = dom.clone();
                let node = node.clone();
                let compute = compute.clone();
                let name = attr.name;
                let previous = Rc::new(RefCell::new(Some(dom.get_attr(&node, name))));
                effect(move || {
                    let value = compute();
                    let mut old = previous.borrow_mut();
                    if old.as_ref() == Some(&value) {
                        return;
                    }
                    match &value {
                        Some(value) => dom.set_attr(&node, name, value),
                        None => dom.remove_attr(&node, name),
                    }
                    *old = Some(value);
                });
            }
        }
    }
}

pub(crate) fn attach_listeners<D: Dom>(dom: &D, node: &D::Node, listeners: &[Listener]) {
    for listener in listeners {
        let event = listener.event.strip_prefix("on").unwrap_or(listener.event);
        let handler = listener.handler.clone();
        let kind = listener.event;
        dom.add_listener(node, event, Box::new(move || handler(&Event::new(kind))));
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
    let old_text = Rc::new(RefCell::new(None::<String>));
    effect(move || {
        let child = compute();
        if let Some(text) = single_text(&child) {
            let children = dom.children(&slot);
            if children.len() == 1 && dom.kind(&children[0]) == NodeKind::Text {
                let mut old = old_text.borrow_mut();
                if old.as_deref() != Some(text) {
                    dom.set_text(&children[0], text);
                    *old = Some(text.to_owned());
                }
                return;
            }
        }
        if let Some(fiber) = child_fiber.borrow_mut().take() {
            fiber.dispose();
        }
        remove_tree_listeners(&dom, &slot);
        dom.clear(&slot);
        old_text.borrow_mut().take();
        let fiber = bridge::create_fiber(parent_fiber.as_ref());
        fiber.with(|| append_bound(&dom, &slot, &child));
        *child_fiber.borrow_mut() = Some(fiber);
    });
}

fn single_text(node: &Node) -> Option<&str> {
    match node.data() {
        NodeData::Text(text) => Some(text),
        _ => None,
    }
}

pub(crate) fn remove_tree_listeners<D: Dom>(dom: &D, node: &D::Node) {
    dom.remove_listeners(node);
    for child in dom.children(node) {
        remove_tree_listeners(dom, &child);
    }
}
