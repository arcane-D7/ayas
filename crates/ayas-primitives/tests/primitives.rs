//! A11y snapshots and state/event behavior for the public primitives.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::cell::Cell;
use std::rc::Rc;

use ayas_core::a11y::build_a11y_tree;
use ayas_core::{Event, Node, NodeData};
use ayas_primitives::dialog::Dialog;
use ayas_primitives::menu::Menu;
use ayas_reactive::{Owner, signal};

fn dialog_tree(open: bool) -> ayas_core::a11y::A11yNode {
    let owner = Owner::new();
    owner.with(|| {
        let dialog = Dialog::new(signal(open));
        let node = Node::fragment(vec![
            dialog.trigger(Node::text("Open dialog")),
            dialog.content(Node::text("Are you sure?")),
        ]);
        build_a11y_tree(&node).expect("dialog tree")
    })
}

fn menu_tree(open: bool) -> ayas_core::a11y::A11yNode {
    let owner = Owner::new();
    owner.with(|| {
        let menu = Menu::new(signal(open));
        let items = Node::fragment(vec![
            menu.item(Node::text("Edit"), || {}),
            menu.item(Node::text("Delete"), || {}),
        ]);
        let node = Node::fragment(vec![
            menu.trigger(Node::text("Actions")),
            menu.content(items),
        ]);
        build_a11y_tree(&node).expect("menu tree")
    })
}

#[test]
fn snapshot_dialog_closed() {
    insta::assert_debug_snapshot!(dialog_tree(false));
}

#[test]
fn snapshot_dialog_open() {
    insta::assert_debug_snapshot!(dialog_tree(true));
}

#[test]
fn snapshot_menu_closed() {
    insta::assert_debug_snapshot!(menu_tree(false));
}

#[test]
fn snapshot_menu_open() {
    insta::assert_debug_snapshot!(menu_tree(true));
}

fn click(node: &Node) -> bool {
    match node.data() {
        NodeData::Element {
            listeners,
            children,
            ..
        } => {
            if let Some(listener) = listeners.iter().find(|item| item.event == "onclick") {
                (listener.handler)(&Event::new("click"));
                true
            } else {
                children.iter().any(click)
            }
        }
        NodeData::Fragment(children) => children.iter().any(click),
        NodeData::Static(inner) => click(inner),
        NodeData::Dynamic(compute) => click(&compute()),
        NodeData::Suspense { content, .. } => click(&content()),
        NodeData::Text(_) => false,
    }
}

#[test]
fn dialog_trigger_opens_and_close_button_closes() {
    let owner = Owner::new();
    owner.with(|| {
        let dialog = Dialog::new(signal(false));
        let trigger = dialog.trigger(Node::text("Open"));
        assert!(click(&trigger));
        assert!(dialog.is_open());
        assert!(build_a11y_tree(&dialog.content(Node::text("Body"))).is_some());

        let close = dialog.close_button(Node::text("Close"));
        assert!(click(&close));
        assert!(!dialog.is_open());
    });
}

#[test]
fn dialog_escape_closes_only_when_open() {
    let owner = Owner::new();
    owner.with(|| {
        let dialog = Dialog::new(signal(true));
        assert!(dialog.handle_key("Escape"));
        assert!(!dialog.is_open());
        assert!(!dialog.handle_key("Escape"));
    });
}

#[test]
fn menu_trigger_toggles_and_item_selects_once_then_closes() {
    let owner = Owner::new();
    owner.with(|| {
        let menu = Menu::new(signal(false));
        let trigger = menu.trigger(Node::text("Actions"));
        assert!(click(&trigger));
        assert!(menu.is_open());
        assert!(click(&trigger));
        assert!(!menu.is_open());
        menu.open();
        let selections = Rc::new(Cell::new(0));
        let count = Rc::clone(&selections);
        let item = menu.item(Node::text("Edit"), move || count.set(count.get() + 1));
        assert!(click(&item));
        assert_eq!(selections.get(), 1);
        assert!(!menu.is_open());
    });
}

#[test]
fn menu_escape_and_navigation_keys_report_handling() {
    let owner = Owner::new();
    owner.with(|| {
        let menu = Menu::new(signal(false));
        assert!(!menu.handle_key("ArrowDown"));
        menu.open();
        for key in ["ArrowDown", "ArrowUp", "Enter", "Space"] {
            assert!(menu.handle_key(key));
        }
        assert!(menu.handle_key("Escape"));
        assert!(!menu.is_open());
        assert!(!menu.handle_key("Escape"));
    });
}
