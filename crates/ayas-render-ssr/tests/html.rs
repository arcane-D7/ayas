//! Integration tests and snapshots for the HTML renderer.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_core::{Attr, Node};
use ayas_macros::rsx;
use ayas_reactive::{Owner, signal};
use ayas_render_ssr::{render, render_document, write_node};

#[test]
fn snapshot_page() {
    let node = rsx! {
        <main class="mx-auto max-w-3xl p-6">
            <header>
                <h1 class="text-2xl font-semibold">"Ayas"</h1>
            </header>
            <img src="/logo.png" alt="Ayas logo">
            <p class="text-sm">"Server rendered HTML"</p>
            <button class="btn" disabled>"Increment"</button>
        </main>
    };
    insta::assert_snapshot!(render(&node));
}

#[test]
fn snapshot_dynamic_slots_and_classes() {
    let owner = Owner::new();
    owner.with(|| {
        let count = signal(0);
        let node = rsx! {
            <button class={move || format!("btn btn-{}", count.get())}>
                "Clicks: " {move || count.get().to_string()}
            </button>
        };
        insta::assert_snapshot!("initial", render(&node));
        count.set(2);
        assert_eq!(
            render(&node),
            "<button class=\"btn btn-2\">Clicks: 2</button>"
        );
    });
    owner.dispose();
}

#[test]
fn escapes_text_and_attributes() {
    let node = rsx! {
        <p title="a\"b'c<d>e&f">"<script>alert('x & y')</script>"</p>
    };
    assert_eq!(
        render(&node),
        "<p title=\"a&quot;b&#x27;c&lt;d&gt;e&amp;f\">&lt;script&gt;alert('x &amp; y')&lt;/script&gt;</p>"
    );
}

#[test]
fn escapes_expression_and_dynamic_attributes() {
    let value = String::from("<b>bold</b>");
    let node = rsx! {
        <div data-value={value}
             title={move || Some(String::from("a \"quote\""))}
             aria-hidden={move || false}>
        </div>
    };
    assert_eq!(
        render(&node),
        "<div data-value=\"&lt;b&gt;bold&lt;/b&gt;\" title=\"a &quot;quote&quot;\"></div>"
    );
}

#[test]
fn boolean_attributes_render_without_a_value() {
    let node = rsx! {
        <input type="checkbox" checked disabled>
    };
    assert_eq!(render(&node), "<input type=\"checkbox\" checked disabled>");
}

#[test]
fn omits_an_attribute_when_the_value_is_false() {
    let node = Node::element("input")
        .optional_attr(Attr::from_value("disabled", false))
        .optional_attr(Attr::from_value("title", "kept"))
        .build();
    assert_eq!(render(&node), "<input title=\"kept\">");
}

#[test]
fn renders_fragments_and_multiple_roots() {
    let node = rsx! {
        <>
            <span>"one"</span>
            <span>"two"</span>
        </>
    };
    assert_eq!(render(&node), "<span>one</span><span>two</span>");
    let multiple = rsx! {
        <li>"a"</li>
        <li>"b"</li>
    };
    assert_eq!(render(&multiple), "<li>a</li><li>b</li>");
}

#[test]
fn renders_static_and_dynamic_nodes() {
    let frozen = Node::static_node(rsx! { <em>"static"</em> });
    assert_eq!(render(&frozen), "<em>static</em>");
    let dynamic = Node::dynamic(|| rsx! { <strong>"computed"</strong> });
    assert_eq!(render(&dynamic), "<strong>computed</strong>");
}

#[test]
fn renders_a_document_with_the_doctype() {
    let node = rsx! {
        <html lang="en">
            <body><p>"Hi"</p></body>
        </html>
    };
    let document = render_document(&node);
    assert!(document.starts_with("<!DOCTYPE html><html lang=\"en\">"));
    assert!(document.ends_with("</html>"));
}

#[test]
fn write_node_appends_to_a_fmt_write_sink() {
    let node = rsx! { <p>"stream"</p> };
    let mut out = String::from("<body>");
    write_node(&node, &mut out).expect("write");
    out.push_str("</body>");
    assert_eq!(out, "<body><p>stream</p></body>");
}

#[test]
fn renders_text_only_and_empty_fragments() {
    assert_eq!(render(&Node::text("plain & simple")), "plain &amp; simple");
    assert_eq!(render(&Node::fragment(Vec::new())), "");
}

#[test]
fn island_markers_number_dynamic_slots() {
    use ayas_core::{Props, island};
    let first = island::wrap(
        "counter",
        "Counter",
        &Props::new().with("start", 3u32),
        Node::fragment(vec![
            Node::dynamic(|| Node::text("3")),
            Node::dynamic(|| Node::dynamic(|| Node::text("nested"))),
            Node::dynamic(|| Node::element("span").child("done").build()),
        ]),
    );
    let second = island::wrap(
        "other",
        "Other",
        &Props::new(),
        Node::dynamic(|| Node::text("x")),
    );
    let html = render(&Node::fragment(vec![first, second]));
    assert_eq!(
        html,
        concat!(
            "<ayas-island data-ay-island=\"counter\" data-ay-name=\"Counter\" ",
            "data-ay-props=\"{&quot;start&quot;:3}\" style=\"display:contents\">",
            "<ayas-slot data-ay=\"0\" style=\"display:contents\">3</ayas-slot>",
            "<ayas-slot data-ay=\"1\" style=\"display:contents\">nested</ayas-slot>",
            "<ayas-slot data-ay=\"2\" style=\"display:contents\"><span>done</span></ayas-slot>",
            "</ayas-island>",
            "<ayas-island data-ay-island=\"other\" data-ay-name=\"Other\" ",
            "data-ay-props=\"{}\" style=\"display:contents\">",
            "<ayas-slot data-ay=\"0\" style=\"display:contents\">x</ayas-slot></ayas-island>",
        )
    );
}
