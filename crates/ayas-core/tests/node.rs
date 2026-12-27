//! Integration tests for the `Node` IR and its builders.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::cell::Cell;
use std::rc::Rc;

use ayas_core::{Attr, AttrValue, Event, Key, Node, NodeData};

#[test]
fn builds_text_nodes_and_conversions() {
    let text = Node::text("hello");
    match text.data() {
        NodeData::Text(value) => assert_eq!(value, "hello"),
        _ => panic!("expected a text node"),
    }
    let from_str: Node = "from &str".into();
    match from_str.data() {
        NodeData::Text(value) => assert_eq!(value, "from &str"),
        _ => panic!("expected a text node"),
    }
    let from_string: Node = String::from("owned").into();
    match from_string.data() {
        NodeData::Text(value) => assert_eq!(value, "owned"),
        _ => panic!("expected a text node"),
    }
}

#[test]
fn builds_elements_with_attributes_children_and_keys() {
    let node = Node::element("button")
        .attr_text("class", "btn primary")
        .attr(Attr::empty("disabled"))
        .attr(Attr::dynamic("data-count", || Some("3".to_owned())))
        .child("Click")
        .child(Node::element("span").child("me").build())
        .key("first")
        .build();
    match node.data() {
        NodeData::Element {
            tag,
            attrs,
            listeners,
            children,
            key,
        } => {
            assert_eq!(*tag, "button");
            assert_eq!(attrs.len(), 3);
            assert!(listeners.is_empty());
            assert_eq!(children.len(), 2);
            assert_eq!(key.as_ref(), Some(&Key::from("first")));
            assert_eq!(
                attrs[0].value.resolve_text().as_deref(),
                Some("btn primary")
            );
            assert_eq!(attrs[1].value.resolve_text().as_deref(), Some(""));
            assert_eq!(attrs[2].value.resolve_text().as_deref(), Some("3"));
        }
        _ => panic!("expected an element"),
    }
}

#[test]
fn dynamic_attribute_can_omit_itself() {
    let attr = Attr::dynamic("title", || None);
    assert!(attr.value.resolve_text().is_none());
    let attr = Attr::text("title", "hello");
    assert_eq!(attr.value.resolve_text().as_deref(), Some("hello"));
    let attr = Attr::empty("hidden");
    assert!(matches!(attr.value, AttrValue::Empty));
}

#[test]
fn listeners_store_the_event_name_and_run_the_handler() {
    let calls = Rc::new(Cell::new(0));
    let captured = Rc::clone(&calls);
    let node = Node::element("button")
        .listener("onclick", move |event| {
            if event.kind() == "click" {
                captured.set(captured.get() + 1);
            }
        })
        .build();
    match node.data() {
        NodeData::Element { listeners, .. } => {
            assert_eq!(listeners.len(), 1);
            assert_eq!(listeners[0].event, "onclick");
            (listeners[0].handler)(&Event::new("click"));
            assert_eq!(calls.get(), 1);
            (listeners[0].handler)(&Event::new("input"));
            assert_eq!(calls.get(), 1);
        }
        _ => panic!("expected an element"),
    }
}

#[test]
fn builds_fragments_static_subtrees_and_dynamic_slots() {
    let fragment = Node::fragment(vec![Node::text("a"), Node::text("b")]);
    match fragment.data() {
        NodeData::Fragment(children) => assert_eq!(children.len(), 2),
        _ => panic!("expected a fragment"),
    }

    let static_node = Node::static_node(Node::text("frozen"));
    match static_node.data() {
        NodeData::Static(inner) => match inner.data() {
            NodeData::Text(text) => assert_eq!(text, "frozen"),
            _ => panic!("expected text inside static"),
        },
        _ => panic!("expected a static subtree"),
    }

    let label = Rc::new(Cell::new(1));
    let captured = Rc::clone(&label);
    let dynamic = Node::dynamic(move || Node::text(format!("value {}", captured.get())));
    match dynamic.data() {
        NodeData::Dynamic(compute) => {
            let first = compute();
            assert!(format!("{first:?}").contains("value 1"));
            label.set(2);
            let second = compute();
            assert!(format!("{second:?}").contains("value 2"));
        }
        _ => panic!("expected a dynamic slot"),
    }
}

#[test]
fn cloned_nodes_share_their_data() {
    let node = Node::element("p").child("text").build();
    let clone = node.clone();
    assert!(std::ptr::eq(node.data(), clone.data()));
}

#[test]
fn debug_output_lists_the_tree() {
    let node = Node::element("section")
        .attr_text("class", "box")
        .child(Node::element("p").child("hi").build())
        .build();
    let text = format!("{node:?}");
    assert!(text.contains("<section"));
    assert!(text.contains("class=Text(\"box\")"));
    assert!(text.contains("<p>"));
    assert!(text.contains("text \"hi\""));
}
