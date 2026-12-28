//! Streaming suspense renderer integration tests.

use std::cell::Cell;
use std::rc::Rc;

use ayas_core::{Attr, Node};
use ayas_render_ssr::{
    hole_swap_chunk, render, render_document_shell, render_document_shell_plan,
    render_document_stream, render_fragment, render_shell, render_stream,
};

fn text(value: &'static str) -> Node {
    Node::text(value)
}

#[test]
fn normal_render_uses_suspense_content() {
    let node = Node::suspense(text("loading"), || text("ready"));
    assert_eq!(render(&node), "ready");
}

#[test]
fn stream_shell_has_fallbacks_and_holes_have_content_in_depth_first_order() {
    let node = Node::fragment(vec![
        text("before"),
        Node::suspense(text("wait-a"), || text("done-a")),
        text("middle"),
        Node::suspense(text("wait-b"), || text("done-b")),
        text("after"),
    ]);
    let output = render_stream(&node);
    assert_eq!(
        output.shell,
        "before<ayas-suspense data-ayas-hole=\"0\">wait-a</ayas-suspense>middle<ayas-suspense data-ayas-hole=\"1\">wait-b</ayas-suspense>after"
    );
    assert_eq!(
        output.holes,
        vec![(0, "done-a".to_owned()), (1, "done-b".to_owned())]
    );
}

#[test]
fn shell_plan_reports_nested_holes_depth_first_and_fragment_escapes_without_doctype() {
    let nested = Node::suspense(text("inner wait"), || text("inner content"));
    let node = Node::fragment(vec![
        Node::suspense(Node::fragment(vec![text("outer wait"), nested]), || {
            text("outer content")
        }),
        Node::suspense(text("last wait"), || text("last content")),
    ]);
    let plan = render_document_shell_plan(&node);
    assert_eq!(plan.hole_ids, vec![0, 1, 2]);
    assert_eq!(plan.html, render_document_shell(&node));
    assert_eq!(
        render_fragment(&Node::text("<hello> & \"world\"")),
        "&lt;hello&gt; &amp; \"world\""
    );
    assert!(!render_fragment(&text("fragment")).contains("DOCTYPE"));
}

#[test]
fn shell_only_does_not_evaluate_suspense_content() {
    let called = Rc::new(Cell::new(false));
    let tracked = Rc::clone(&called);
    let node = Node::suspense(text("loading"), move || {
        tracked.set(true);
        text("ready")
    });
    assert_eq!(
        render_shell(&node),
        "<ayas-suspense data-ayas-hole=\"0\">loading</ayas-suspense>"
    );
    assert!(!called.get());
}

#[test]
fn document_variants_prefix_doctype_once() {
    let node = Node::suspense(text("wait"), || text("go"));
    assert!(render_document_shell(&node).starts_with("<!DOCTYPE html>"));
    let output = render_document_stream(&node);
    assert!(output.shell.starts_with("<!DOCTYPE html>"));
    assert_eq!(output.shell.matches("<!DOCTYPE html>").count(), 1);
}

#[test]
fn swap_chunk_contains_the_contract_markup() {
    let chunk = hole_swap_chunk(7, "<p>ready</p>");
    assert!(chunk.contains("<template data-ayas-ppr=\"7\"><p>ready</p></template>"));
    assert!(chunk.contains("h.replaceWith(t.content)"));
    assert!(chunk.contains("ayas-suspense[data-ayas-hole=\"7\"]"));
}

#[test]
fn island_inside_hole_keeps_island_markup_and_slots() {
    let island = Node::element("ayas-island")
        .attr(Attr::empty(ayas_core::island::ISLAND_ATTR))
        .child(Node::dynamic(|| text("slot-value")))
        .build();
    let output = render_stream(&Node::suspense(text("wait"), move || island.clone()));
    assert!(output.holes[0].1.contains("<ayas-island"));
    assert!(output.holes[0].1.contains("<ayas-slot data-ay=\"0\""));
}

#[test]
fn suspense_inside_island_resolves_in_the_shell_without_a_hole() {
    let node = Node::element("ayas-island")
        .attr(Attr::empty(ayas_core::island::ISLAND_ATTR))
        .child(Node::suspense(text("wait"), || text("ready")))
        .build();
    let output = render_stream(&node);
    assert!(output.shell.contains("ready"));
    assert!(!output.shell.contains("ayas-suspense"));
    assert!(output.holes.is_empty());
}
