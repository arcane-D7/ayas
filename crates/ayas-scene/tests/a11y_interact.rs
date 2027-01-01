//! Integration coverage for scene accessibility and interaction.
#![allow(clippy::expect_used)]

use ayas_core::Node;
use ayas_scene::{
    Point, Size,
    a11y::build_a11y_tree,
    build_scene,
    interact::{focus_order, hit_test, next_focus},
    layout_scene,
};
use ayas_style::{StyleEngine, Theme};

fn build(node: &Node) -> (ayas_scene::Scene, ayas_scene::Layout) {
    let scene = build_scene(
        node,
        &StyleEngine::new(Theme::default()),
        Size {
            width: 320.0,
            height: 240.0,
        },
    );
    let layout = layout_scene(&scene);
    (scene, layout)
}

fn card_node() -> Node {
    let heading = Node::element("h2").child("Card heading").build();
    let button = Node::element("button")
        .attr_text("aria-label", "Override")
        .child("Button text")
        .build();
    let link = Node::element("a")
        .attr_text("href", "/item")
        .child("Read more")
        .build();
    let input = Node::element("input")
        .attr_text("type", "search")
        .attr_text("placeholder", "Find")
        .build();
    let list = Node::element("ul")
        .child(Node::element("li").child("Entry").build())
        .build();
    let hidden = Node::element("div")
        .attr_text("aria-hidden", "true")
        .child(Node::element("button").child("Hidden").build())
        .build();
    Node::element("main")
        .child(
            Node::element("section")
                .attr_text("aria-label", "Card label")
                .child(heading)
                .child(button)
                .child(link)
                .child(input)
                .child(list)
                .child(hidden)
                .build(),
        )
        .build()
}

#[test]
fn accessibility_roles_and_bounds_are_derived_from_scene() {
    let (scene, layout) = build(&card_node());
    let section = &build_a11y_tree(&scene, &layout).children[0];
    assert_eq!(section.role, "region");
    assert_eq!(section.name, "Card label");
    assert!(section.bounds.width > 0.0 && section.bounds.height > 0.0);
    assert_eq!(section.children[0].role, "heading");
    assert_eq!(section.children[0].name, "Card heading");
    assert!(!section.children[0].focusable);
}

fn scroll_fixture() -> (ayas_scene::Scene, ayas_scene::Layout) {
    let list = Node::element("div")
        .attr_text("class", "h-[100px] overflow-y-auto")
        .attr_text("scroll-top", "50")
        .child(
            Node::element("div")
                .attr_text("class", "h-[80px] bg-[#ffffff]")
                .build(),
        )
        .child(
            Node::element("div")
                .attr_text("class", "h-[80px] bg-[#ffffff]")
                .build(),
        )
        .child(
            Node::element("div")
                .attr_text("class", "h-[80px] bg-[#ffffff]")
                .build(),
        )
        .build();
    build(&Node::element("main").child(list).build())
}

#[test]
fn scroll_container_clips_paint_and_hits_shifted_children() {
    let (scene, layout) = scroll_fixture();
    let container = &scene.root.children[0];
    let has_clip = ayas_scene::build_display_list(&scene, &layout)
        .ops
        .iter()
        .any(|op| {
            matches!(op, ayas_scene::Op::Layer { children, .. }
            if children.iter().any(|item| matches!(item, ayas_scene::Op::Clip { rect, children }
                if rect.height == 100.0 && children.iter().any(|item|
                    matches!(item, ayas_scene::Op::Rect { rect, .. } if rect.y == 30.0)))))
        });
    assert!(has_clip);
    assert_eq!(
        hit_test(&scene, &layout, Point { x: 10.0, y: 40.0 }),
        Some(container.children[1].id)
    );
    assert_eq!(
        hit_test(&scene, &layout, Point { x: 10.0, y: 110.0 }),
        Some(scene.root.id)
    );
}

#[test]
fn scrolled_accessibility_bounds_and_helpers_are_clamped() {
    let (scene, layout) = scroll_fixture();
    let container = &scene.root.children[0];
    assert_eq!(container.scroll_offset, 50.0);
    let (_, viewport, max_offset) =
        ayas_scene::scroll::content_extent(&scene, &layout, container.id);
    assert_eq!((viewport, max_offset), (100.0, 140.0));
    assert_eq!(
        ayas_scene::scroll::scroll_ancestor(&scene, container.children[1].id),
        Some(container.id)
    );
    let a11y = build_a11y_tree(&scene, &layout);
    assert_eq!(
        (
            a11y.children[0].children[1].bounds.y,
            a11y.children[0].children[1].bounds.height
        ),
        (30.0, 70.0)
    );
}

#[test]
fn aria_label_overrides_text_and_hidden_subtrees_are_excluded() {
    let (scene, layout) = build(&card_node());
    assert_eq!(
        scene.root.children[0]
            .attrs
            .get("aria-label")
            .map(String::as_str),
        Some("Card label")
    );
    let section = &build_a11y_tree(&scene, &layout).children[0];
    assert_eq!(section.children[1].role, "button");
    assert_eq!(section.children[1].name, "Override");
    assert!(section.children[1].focusable);
    assert_eq!(section.children[2].role, "link");
    assert_eq!(section.children[3].role, "searchbox");
    assert_eq!(section.children[4].role, "list");
    assert_eq!(section.children[4].children[0].role, "listitem");
    assert_eq!(section.children.len(), 5);
}

#[test]
fn hit_test_selects_deepest_last_child_and_root_for_empty_space() {
    let node = Node::element("main")
        .child(
            Node::element("button")
                .attr_text("class", "w-full h-10")
                .child("go")
                .build(),
        )
        .build();
    let (scene, layout) = build(&node);
    let button = &scene.root.children[0];
    let rect = layout.get(button.id).expect("button bounds");
    assert_eq!(
        hit_test(
            &scene,
            &layout,
            Point {
                x: rect.x + 2.0,
                y: rect.y + 2.0
            }
        ),
        Some(button.id)
    );
    assert_eq!(
        hit_test(&scene, &layout, Point { x: 319.0, y: 239.0 }),
        Some(scene.root.id)
    );
    assert_eq!(hit_test(&scene, &layout, Point { x: 321.0, y: 10.0 }), None);
}

#[test]
fn overlapping_siblings_hit_the_later_painted_node() {
    let node = Node::element("main")
        .child(
            Node::element("button")
                .attr_text("class", "h-10")
                .child("first")
                .build(),
        )
        .child(
            Node::element("button")
                .attr_text("class", "h-10")
                .child("later")
                .build(),
        )
        .build();
    let (scene, mut layout) = build(&node);
    let first = &scene.root.children[0];
    let later = &scene.root.children[1];
    let first_rect = layout.get(first.id).expect("first bounds");
    if let Some((_, rect)) = layout.rects.iter_mut().find(|(id, _)| *id == later.id) {
        *rect = first_rect;
    }
    assert_eq!(
        hit_test(
            &scene,
            &layout,
            Point {
                x: first_rect.x + 1.0,
                y: first_rect.y + 1.0
            }
        ),
        Some(later.id)
    );
}

#[test]
fn value_input_is_hittable_but_button_text_resolves_to_button() {
    let input = Node::element("input")
        .attr_text("id", "name")
        .attr_text("value", "abc")
        .attr_text("class", "h-10")
        .build();
    let button = Node::element("button")
        .attr_text("class", "h-10")
        .child("Button label")
        .build();
    let (scene, layout) = build(&Node::element("main").child(input).child(button).build());
    let input = &scene.root.children[0];
    let button = &scene.root.children[1];
    let input_rect = layout.get(input.id).expect("input bounds");
    let button_rect = layout.get(button.id).expect("button bounds");
    assert_eq!(
        hit_test(
            &scene,
            &layout,
            Point {
                x: input_rect.x + 2.0,
                y: input_rect.y + 2.0
            }
        ),
        Some(input.id)
    );
    assert_eq!(
        hit_test(
            &scene,
            &layout,
            Point {
                x: button_rect.x + 2.0,
                y: button_rect.y + 2.0
            }
        ),
        Some(button.id)
    );
}

#[test]
fn focus_order_sorts_positive_then_document_and_wraps() {
    let node = Node::element("main")
        .child(
            Node::element("button")
                .attr_text("tabindex", "2")
                .child("two")
                .build(),
        )
        .child(
            Node::element("button")
                .attr_text("tabindex", "-1")
                .child("skip")
                .build(),
        )
        .child(Node::element("button").child("default").build())
        .child(Node::element("input").attr_text("class", "h-10").build())
        .build();
    let (scene, layout) = build(&node);
    let order = focus_order(&scene, &layout);
    let buttons = &scene.root.children;
    assert_eq!(order, vec![buttons[0].id, buttons[2].id, buttons[3].id]);
    assert_eq!(next_focus(&order, Some(order[2]), false), Some(order[0]));
    assert_eq!(next_focus(&order, Some(order[0]), true), Some(order[2]));
}
