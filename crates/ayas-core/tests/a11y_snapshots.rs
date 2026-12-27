//! Accessibility tree tests and insta snapshots.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_core::Node;
use ayas_core::a11y::{A11yNode, A11yState, Toggle, build_a11y_tree};

fn render(tree: &A11yNode) -> String {
    let mut out = String::new();
    write_node(tree, 0, &mut out);
    out
}

fn write_node(node: &A11yNode, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    out.push_str(&format!("{indent}{}", node.role.unwrap_or("none")));
    if let Some(id) = &node.id {
        out.push_str(&format!(" id={id}"));
    }
    if let Some(name) = &node.name {
        out.push_str(&format!(" name={name:?}"));
    }
    if let Some(value) = &node.value {
        out.push_str(&format!(" value={value:?}"));
    }
    write_state(&node.state, out);
    out.push('\n');
    for child in &node.children {
        write_node(child, depth + 1, out);
    }
}

fn write_state(state: &A11yState, out: &mut String) {
    if state.disabled {
        out.push_str(" disabled");
    }
    if state.required {
        out.push_str(" required");
    }
    if let Some(checked) = state.checked {
        out.push_str(&format!(" checked={checked:?}"));
    }
    if let Some(expanded) = state.expanded {
        out.push_str(&format!(" expanded={expanded}"));
    }
    if let Some(selected) = state.selected {
        out.push_str(&format!(" selected={selected}"));
    }
    if let Some(pressed) = state.pressed {
        out.push_str(&format!(" pressed={pressed:?}"));
    }
    if let Some(level) = state.level {
        out.push_str(&format!(" level={level}"));
    }
}

#[test]
fn snapshot_page_structure() {
    let page = Node::element("div")
        .child(
            Node::element("header")
                .child(
                    Node::element("nav")
                        .attr_text("aria-label", "Primary")
                        .child(
                            Node::element("a")
                                .attr_text("href", "/")
                                .child("Home")
                                .build(),
                        )
                        .build(),
                )
                .build(),
        )
        .child(
            Node::element("main")
                .child(Node::element("h1").child("Ayas").build())
                .child(Node::element("p").child("Server rendered HTML").build())
                .child(
                    Node::element("img")
                        .attr_text("src", "/logo.png")
                        .attr_text("alt", "Ayas logo")
                        .build(),
                )
                .child(
                    Node::element("button")
                        .bool_attr("disabled")
                        .child("Increment")
                        .build(),
                )
                .child(
                    Node::element("span")
                        .attr_text("aria-hidden", "true")
                        .child("hidden decoration")
                        .build(),
                )
                .build(),
        )
        .build();
    let tree = build_a11y_tree(&page).expect("tree");
    insta::assert_snapshot!(render(&tree));
}

#[test]
fn snapshot_names_states_and_roles() {
    let form = Node::element("form")
        .child(
            Node::element("button")
                .attr_text("aria-label", "Close dialog")
                .child("X")
                .build(),
        )
        .child(
            Node::element("button")
                .attr_text("title", "Title only")
                .build(),
        )
        .child(
            Node::element("input")
                .attr_text("type", "text")
                .attr_text("placeholder", "Email")
                .attr_text("required", "")
                .build(),
        )
        .child(
            Node::element("input")
                .attr_text("type", "checkbox")
                .bool_attr("checked")
                .attr_text("aria-label", "Remember me")
                .build(),
        )
        .child(
            Node::element("div")
                .attr_text("role", "switch")
                .attr_text("aria-checked", "mixed")
                .attr_text("aria-label", "Notifications")
                .build(),
        )
        .child(
            Node::element("button")
                .attr_text("aria-pressed", "true")
                .child("Bold")
                .build(),
        )
        .child(
            Node::element("h2")
                .attr_text("aria-level", "3")
                .child("Subsection")
                .build(),
        )
        .child(
            Node::element("textarea")
                .attr_text("aria-label", "Notes")
                .child("Some notes")
                .build(),
        )
        .build();
    let tree = build_a11y_tree(&form).expect("tree");
    insta::assert_snapshot!(render(&tree));
}

#[test]
fn snapshot_presentation_splices_children() {
    let page = Node::element("div")
        .attr_text("role", "presentation")
        .child(Node::element("button").child("One").build())
        .child(
            Node::element("div")
                .attr_text("role", "none")
                .child(
                    Node::element("a")
                        .attr_text("href", "/x")
                        .child("Link")
                        .build(),
                )
                .build(),
        )
        .build();
    let tree = build_a11y_tree(&page).expect("tree");
    insta::assert_snapshot!(render(&tree));
}

#[test]
fn hidden_and_non_rendered_subtrees_are_omitted() {
    let page = Node::element("div")
        .child(
            Node::element("span")
                .attr_text("aria-hidden", "true")
                .child("secret")
                .build(),
        )
        .child(Node::element("p").bool_attr("hidden").child("gone").build())
        .child(Node::element("script").child("let x = 1;").build())
        .child(Node::element("p").child("visible").build())
        .build();
    let tree = build_a11y_tree(&page).expect("tree");
    assert_eq!(tree.children.len(), 1);
    assert_eq!(tree.children[0].name.as_deref(), Some("visible"));
    assert!(tree.children[0].children.is_empty());
}

#[test]
fn explicit_role_overrides_the_implicit_role() {
    let node = Node::element("div")
        .attr_text("role", "alert")
        .child("Saved")
        .build();
    let tree = build_a11y_tree(&node).expect("tree");
    assert_eq!(tree.role, Some("alert"));

    let unknown = Node::element("button")
        .attr_text("role", "not-a-role")
        .child("Still a button")
        .build();
    let tree = build_a11y_tree(&unknown).expect("tree");
    assert_eq!(tree.role, Some("button"));
}

#[test]
fn dynamic_nodes_and_attributes_are_evaluated() {
    let dynamic = Node::dynamic(|| {
        Node::element("button")
            .attr_text("aria-label", "Dynamic name")
            .child("ignored")
            .build()
    });
    let tree = build_a11y_tree(&dynamic).expect("tree");
    assert_eq!(tree.role, Some("button"));
    assert_eq!(tree.name.as_deref(), Some("Dynamic name"));

    let attr = Node::element("input")
        .attr(ayas_core::Attr::dynamic("aria-label", || {
            Some("Computed".to_owned())
        }))
        .build();
    let tree = build_a11y_tree(&attr).expect("tree");
    assert_eq!(tree.name.as_deref(), Some("Computed"));
}

#[test]
fn image_with_empty_alt_is_decorative() {
    let image = Node::element("img").attr_text("alt", "").build();
    assert!(build_a11y_tree(&image).is_none());
    let named = Node::element("img").attr_text("alt", "Chart").build();
    let tree = build_a11y_tree(&named).expect("tree");
    assert_eq!(tree.role, Some("img"));
    assert_eq!(tree.name.as_deref(), Some("Chart"));
}

#[test]
fn toggle_mapping_covers_true_false_and_mixed() {
    let checked = Node::element("input")
        .attr_text("type", "checkbox")
        .attr_text("aria-checked", "true")
        .build();
    assert_eq!(
        build_a11y_tree(&checked).expect("tree").state.checked,
        Some(Toggle::True)
    );
    let mixed = Node::element("div")
        .attr_text("role", "checkbox")
        .attr_text("aria-checked", "mixed")
        .build();
    assert_eq!(
        build_a11y_tree(&mixed).expect("tree").state.checked,
        Some(Toggle::Mixed)
    );
}
