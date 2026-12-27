//! `#[island]` end to end: SSR wrapper, props and slot markers.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas::prelude::*;

#[island]
fn counter(start: u32) -> Node {
    let count = signal(start);
    rsx! {
        <button class="btn" onclick={move |_| count.update(|n| *n += 1)}>
            "Clicks: " {move || count.get().to_string()}
        </button>
    }
}

#[test]
fn renders_the_island_wrapper_and_slots() {
    let owner = Owner::new();
    let html = owner.with(|| ayas::render_document(&counter(3)));
    assert!(html.starts_with("<!DOCTYPE html><ayas-island "), "{html}");
    assert!(html.contains("data-ay-island=\"counter\""), "{html}");
    assert!(html.contains("data-ay-name=\"counter\""), "{html}");
    assert!(
        html.contains("data-ay-props=\"{&quot;start&quot;:3}\""),
        "{html}"
    );
    assert!(html.contains("style=\"display:contents\""), "{html}");
    assert!(
        html.contains("Clicks: <ayas-slot data-ay=\"0\" style=\"display:contents\">3</ayas-slot>"),
        "{html}"
    );
    assert!(html.contains("<button class=\"btn\">"), "{html}");
}
