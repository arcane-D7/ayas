//! Integration tests for `rsx!` and `rsx_file!` expansions.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::cell::Cell;
use std::rc::Rc;

use ayas_core::{Attr, Node, NodeData};
use ayas_macros::{rsx, rsx_file};
use ayas_reactive::{Owner, signal};

fn element_parts(node: &Node) -> (&'static str, &[Attr], &[Node]) {
    match node.data() {
        NodeData::Element {
            tag,
            attrs,
            children,
            ..
        } => (tag, attrs, children),
        other => panic!("expected an element, got {other:?}"),
    }
}

#[test]
fn builds_a_single_element_without_a_fragment_wrapper() {
    let node = rsx! {
        <div class="card">
            <p>"Hello"</p>
        </div>
    };
    let (tag, attrs, children) = element_parts(&node);
    assert_eq!(tag, "div");
    assert_eq!(attrs.len(), 1);
    assert_eq!(attrs[0].value.resolve_text().as_deref(), Some("card"));
    assert_eq!(children.len(), 1);
    let (child_tag, _, child_children) = element_parts(&children[0]);
    assert_eq!(child_tag, "p");
    match child_children[0].data() {
        NodeData::Text(text) => assert_eq!(text, "Hello"),
        other => panic!("expected text, got {other:?}"),
    }
}

#[test]
fn concatenates_repeated_class_attributes() {
    let node = rsx! {
        <div class="btn" class="btn-primary" class={String::from("px-4")}></div>
    };
    let (_, attrs, _) = element_parts(&node);
    let class = attrs
        .iter()
        .find(|attr| attr.name == "class")
        .expect("class attribute");
    assert_eq!(
        class.value.resolve_text().as_deref(),
        Some("btn btn-primary px-4")
    );
}

#[test]
fn dynamic_class_and_dynamic_child_follow_signals() {
    let owner = Owner::new();
    owner.with(|| {
        let count = signal(0);
        let node = rsx! {
            <p class={move || format!("text-{}", count.get())}>
                {move || format!("clicks: {}", count.get())}
            </p>
        };
        let (_, attrs, children) = element_parts(&node);
        let class = attrs
            .iter()
            .find(|attr| attr.name == "class")
            .expect("class attribute");
        assert_eq!(class.value.resolve_text().as_deref(), Some("text-0"));
        let NodeData::Dynamic(slot) = children[0].data() else {
            panic!("expected a dynamic slot");
        };
        assert!(format!("{:?}", slot()).contains("clicks: 0"));
        count.set(3);
        assert_eq!(class.value.resolve_text().as_deref(), Some("text-3"));
        assert!(format!("{:?}", slot()).contains("clicks: 3"));
    });
    owner.dispose();
}

#[test]
fn supports_boolean_dynamic_and_expression_attributes() {
    let label = String::from("Save");
    let show_title = false;
    let node = rsx! {
        <button disabled aria-label={label.clone()} title={if show_title { "Shown" } else { "" }} data-empty={show_title}>
            "Save"
        </button>
    };
    let (_, attrs, _) = element_parts(&node);
    let find = |name: &str| {
        attrs
            .iter()
            .find(|attr| attr.name == name)
            .unwrap_or_else(|| panic!("missing attribute {name}"))
    };
    assert_eq!(find("disabled").value.resolve_text().as_deref(), Some(""));
    assert_eq!(
        find("aria-label").value.resolve_text().as_deref(),
        Some("Save")
    );
    assert_eq!(find("title").value.resolve_text().as_deref(), Some(""));
    assert!(!attrs.iter().any(|attr| attr.name == "data-empty"));
}

#[test]
fn dynamic_attributes_evaluate_closures_and_omit_false() {
    let owner = Owner::new();
    owner.with(|| {
        let on = signal(true);
        let node = rsx! {
            <div aria-hidden={move || !on.get()} data-count={move || format!("n={}", 4)}></div>
        };
        let (_, attrs, _) = element_parts(&node);
        let find = |name: &str| attrs.iter().find(|attr| attr.name == name).expect(name);
        assert_eq!(find("aria-hidden").value.resolve_text(), None);
        assert_eq!(
            find("data-count").value.resolve_text().as_deref(),
            Some("n=4")
        );
        on.set(false);
        assert_eq!(
            find("aria-hidden").value.resolve_text().as_deref(),
            Some("")
        );
    });
    owner.dispose();
}

#[test]
fn supports_attribute_spreads_and_keys() {
    let extra = vec![Attr::text("id", "main"), Attr::text("data-x", "1")];
    let node = rsx! {
        <section {..extra} key="k1"></section>
    };
    match node.data() {
        NodeData::Element { attrs, key, .. } => {
            assert_eq!(attrs.len(), 2);
            assert_eq!(attrs[0].name, "id");
            assert_eq!(key.as_ref().map(ToString::to_string).as_deref(), Some("k1"));
        }
        other => panic!("expected element, got {other:?}"),
    }
}

#[test]
fn event_attributes_become_listeners() {
    let calls = Rc::new(Cell::new(0));
    let captured = Rc::clone(&calls);
    let node = rsx! {
        <button onclick={move |_event| captured.set(captured.get() + 1)}>"Go"</button>
    };
    match node.data() {
        NodeData::Element { listeners, .. } => {
            assert_eq!(listeners.len(), 1);
            assert_eq!(listeners[0].event, "onclick");
            (listeners[0].handler)(&ayas_core::Event::new("click"));
            assert_eq!(calls.get(), 1);
        }
        other => panic!("expected element, got {other:?}"),
    }
}

#[test]
fn fragments_and_multiple_roots_become_fragment_nodes() {
    let fragment = rsx! {
        <>
            <span>"a"</span>
            <span>"b"</span>
        </>
    };
    match fragment.data() {
        NodeData::Fragment(children) => assert_eq!(children.len(), 2),
        other => panic!("expected fragment, got {other:?}"),
    }
    let multiple = rsx! {
        <h1>"Title"</h1>
        <p>"Body"</p>
    };
    match multiple.data() {
        NodeData::Fragment(children) => assert_eq!(children.len(), 2),
        other => panic!("expected fragment, got {other:?}"),
    }
    let empty = rsx! {};
    match empty.data() {
        NodeData::Fragment(children) => assert!(children.is_empty()),
        other => panic!("expected fragment, got {other:?}"),
    }
}

#[test]
fn expression_children_accept_strings_options_and_node_lists() {
    let name = String::from("Ayas");
    let maybe: Option<&'static str> = Some("extra");
    let list = vec![rsx! { <li>"one"</li> }, rsx! { <li>"two"</li> }];
    let node = rsx! {
        <div>
            {name}
            {maybe}
            {list}
        </div>
    };
    let (_, _, children) = element_parts(&node);
    assert_eq!(children.len(), 3);
    assert!(format!("{:?}", children[0]).contains("text \"Ayas\""));
    assert!(format!("{:?}", children[1]).contains("text \"extra\""));
    assert!(format!("{:?}", children[2]).contains("fragment"));
}

#[test]
fn dynamic_closure_can_return_any_into_node_type() {
    let node = rsx! {
        <div>{move || Some("conditional")}</div>
    };
    let (_, _, children) = element_parts(&node);
    let NodeData::Dynamic(slot) = children[0].data() else {
        panic!("expected dynamic slot");
    };
    assert!(format!("{:?}", slot()).contains("text \"conditional\""));
}

#[test]
fn nested_elements_and_void_elements_parse() {
    let node = rsx! {
        <div>
            <br>
            <img src="/logo.png" alt="Logo" />
            <hr />
            <input type="text" placeholder="Name">
        </div>
    };
    let (_, _, children) = element_parts(&node);
    assert_eq!(children.len(), 4);
    assert_eq!(element_parts(&children[0]).0, "br");
    assert_eq!(element_parts(&children[1]).0, "img");
    assert_eq!(element_parts(&children[3]).0, "input");
}

#[test]
fn parses_an_rsx_file() {
    let node = rsx_file!("tests/fixtures/card.rsx");
    let (tag, _, children) = element_parts(&node);
    assert_eq!(tag, "article");
    assert_eq!(element_parts(&children[0]).0, "h2");
}
