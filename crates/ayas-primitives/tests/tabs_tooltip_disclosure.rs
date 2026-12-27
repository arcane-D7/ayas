//! A11y snapshots and behavior tests for tabs, tooltip and disclosure.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_core::a11y::build_a11y_tree;
use ayas_core::{Event, Node, NodeData};
use ayas_primitives::disclosure::Disclosure;
use ayas_primitives::tabs::Tabs;
use ayas_primitives::tooltip::Tooltip;
use ayas_reactive::{Owner, signal};

fn click(node: &Node) -> bool {
    listener(node, "onclick", "click")
}

fn listener(node: &Node, event_name: &str, kind: &'static str) -> bool {
    match node.data() {
        NodeData::Element {
            listeners,
            children,
            ..
        } => {
            if let Some(item) = listeners.iter().find(|item| item.event == event_name) {
                (item.handler)(&Event::new(kind));
                true
            } else {
                children
                    .iter()
                    .any(|child| listener(child, event_name, kind))
            }
        }
        NodeData::Fragment(children) => children
            .iter()
            .any(|child| listener(child, event_name, kind)),
        NodeData::Static(inner) => listener(inner, event_name, kind),
        NodeData::Dynamic(compute) => listener(&compute(), event_name, kind),
        NodeData::Suspense { content, .. } => listener(&content(), event_name, kind),
        NodeData::Text(_) => false,
    }
}

fn hidden(node: &Node) -> bool {
    match node.data() {
        NodeData::Element { attrs, .. } => attrs
            .iter()
            .any(|item| item.name == "hidden" && item.value.resolve_text().is_some()),
        _ => false,
    }
}

fn tab_nodes() -> (Node, Node) {
    let tabs = Tabs::new(signal(1));
    let list = tabs.tab_list(Node::fragment(vec![
        tabs.tab(0, Node::text("First")),
        tabs.tab(1, Node::text("Second")),
        tabs.tab(2, Node::text("Third")),
    ]));
    let panels = Node::fragment(vec![
        tabs.panel(0, Node::text("First panel")),
        tabs.panel(1, Node::text("Second panel")),
    ]);
    (list, panels)
}

fn tab_list_tree() -> ayas_core::a11y::A11yNode {
    let owner = Owner::new();
    owner.with(|| build_a11y_tree(&tab_nodes().0).expect("tab list tree"))
}

fn tab_panels_tree() -> ayas_core::a11y::A11yNode {
    let owner = Owner::new();
    owner.with(|| build_a11y_tree(&tab_nodes().1).expect("tab panels tree"))
}

fn tooltip_tree(open: bool) -> ayas_core::a11y::A11yNode {
    let owner = Owner::new();
    owner.with(|| {
        let tooltip = Tooltip::new(signal(open));
        build_a11y_tree(&Node::fragment(vec![
            tooltip.trigger(Node::text("Help")),
            tooltip.content(Node::text("More information")),
        ]))
        .expect("tooltip tree")
    })
}

fn disclosure_tree(open: bool) -> ayas_core::a11y::A11yNode {
    let owner = Owner::new();
    owner.with(|| {
        let disclosure = Disclosure::new(signal(open));
        build_a11y_tree(&Node::fragment(vec![
            disclosure.trigger(Node::text("Details")),
            disclosure.content(Node::text("Hidden details")),
        ]))
        .expect("disclosure tree")
    })
}

#[test]
fn snapshot_tabs_selected_one() {
    insta::assert_debug_snapshot!(tab_list_tree());
}

#[test]
fn snapshot_tabs_panels_selected_one() {
    insta::assert_debug_snapshot!(tab_panels_tree());
}

#[test]
fn snapshot_tooltip_closed() {
    insta::assert_debug_snapshot!(tooltip_tree(false));
}

#[test]
fn snapshot_tooltip_open() {
    insta::assert_debug_snapshot!(tooltip_tree(true));
}

#[test]
fn snapshot_disclosure_closed() {
    insta::assert_debug_snapshot!(disclosure_tree(false));
}

#[test]
fn snapshot_disclosure_open() {
    insta::assert_debug_snapshot!(disclosure_tree(true));
}

#[test]
fn tab_click_updates_selection_and_panel_visibility() {
    let owner = Owner::new();
    owner.with(|| {
        let tabs = Tabs::new(signal(0));
        let tab = tabs.tab(1, Node::text("Second"));
        let first = tabs.panel(0, Node::text("First"));
        let second = tabs.panel(1, Node::text("Second"));
        assert!(click(&tab));
        assert_eq!(tabs.selected(), 1);
        assert!(hidden(&first));
        assert!(!hidden(&second));
    });
}

#[test]
fn tab_navigation_wraps_and_handles_home_end() {
    let owner = Owner::new();
    owner.with(|| {
        let tabs = Tabs::new(signal(2));
        assert!(tabs.handle_key("ArrowRight", 3));
        assert_eq!(tabs.selected(), 0);
        assert_navigation(&tabs, "ArrowLeft", 2);
        assert_navigation(&tabs, "Home", 0);
        assert_navigation(&tabs, "End", 2);
        assert!(!tabs.handle_key("ArrowRight", 0));
        assert!(!tabs.handle_key("Unknown", 3));
        assert!(tabs.handle_key("Enter", 0));
    });
}

fn assert_navigation(tabs: &Tabs, key: &str, selected: usize) {
    assert!(tabs.handle_key(key, 3));
    assert_eq!(tabs.selected(), selected);
}

#[test]
fn tooltip_listeners_and_escape_change_open_state() {
    let owner = Owner::new();
    owner.with(|| {
        let tooltip = Tooltip::new(signal(false));
        let trigger = tooltip.trigger(Node::text("Help"));
        tooltip_listener_changes(&tooltip, &trigger, "onmouseenter", "mouseenter", true);
        tooltip_listener_changes(&tooltip, &trigger, "onfocus", "focus", true);
        tooltip_listener_changes(&tooltip, &trigger, "onmouseleave", "mouseleave", false);
        tooltip_listener_changes(&tooltip, &trigger, "onblur", "blur", false);
        tooltip.open();
        assert!(tooltip.handle_key("Escape"));
        assert!(!tooltip.is_open());
        assert!(!tooltip.handle_key("Escape"));
    });
}

fn tooltip_listener_changes(
    tooltip: &Tooltip,
    trigger: &Node,
    listener_name: &str,
    kind: &'static str,
    expected: bool,
) {
    assert!(listener(trigger, listener_name, kind));
    assert_eq!(tooltip.is_open(), expected);
}

#[test]
fn disclosure_click_toggle_and_keys_update_content() {
    let owner = Owner::new();
    owner.with(|| {
        let disclosure = Disclosure::new(signal(false));
        let trigger = disclosure.trigger(Node::text("Details"));
        let content = disclosure.content(Node::text("Body"));
        assert!(!disclosure.is_open());
        assert!(click(&trigger));
        assert!(disclosure.is_open());
        assert!(matches!(content.data(), NodeData::Dynamic(_)));
        assert_disclosure_key(&disclosure, "Space", true, false);
        assert_disclosure_key(&disclosure, "ArrowDown", false, false);
        assert_disclosure_key(&disclosure, "Enter", true, true);
    });
}

fn assert_disclosure_key(disclosure: &Disclosure, key: &str, handled: bool, is_open: bool) {
    assert_eq!(disclosure.handle_key(key), handled);
    assert_eq!(disclosure.is_open(), is_open);
}
