//! Scene layer emission and stable identity tests.
use ayas_core::Node;
use ayas_scene::{Op, Size, build_display_list, build_scene, layout_scene};
use ayas_style::{StyleEngine, Theme};

#[test]
fn scroll_container_layers_have_stable_identity_and_clip_bounds() {
    let make_tree = |label: &str| {
        Node::element("main")
            .child(
                Node::element("section")
                    .attr_text("class", "w-[80px] h-[40px] overflow-y-auto")
                    .child(Node::element("p").child(label.to_owned()).build())
                    .build(),
            )
            .child(
                Node::element("section")
                    .attr_text("class", "w-[80px] h-[40px] overflow-y-auto")
                    .child(Node::element("p").child("second").build())
                    .build(),
            )
            .build()
    };
    let engine = StyleEngine::new(Theme::default());
    let build = |text| {
        let scene = build_scene(
            &make_tree(text),
            &engine,
            Size {
                width: 200.0,
                height: 100.0,
            },
        );
        let layout = layout_scene(&scene);
        let list = build_display_list(&scene, &layout);
        (scene, layout, list)
    };
    let (scene, layout, first) = build("before");
    let (_, _, repeat) = build("before");
    let (_, _, changed) = build("after");
    assert_eq!(first, repeat);
    assert_eq!(first.stable_hash(), repeat.stable_hash());
    assert_ne!(first.stable_hash(), changed.stable_hash());
    assert_eq!(layer_ids(&first), layer_ids(&changed));
    let layers: Vec<_> = first
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Layer { id, .. } => Some((*id, op.bounds())),
            _ => None,
        })
        .collect();
    assert_eq!(layers.len(), 2);
    assert_ne!(layers[0].0, layers[1].0);
    assert_eq!(
        layers[0].0,
        0x4c41_5900_0000_0000 | scene.root.children[0].id.0
    );
    assert_eq!(
        layers[0].1,
        layout.get(scene.root.children[0].id).unwrap_or_default()
    );
    assert!(first.ops.iter().any(layer_contains_clip));
}

fn layer_ids(list: &ayas_scene::DisplayList) -> Vec<u64> {
    list.ops
        .iter()
        .filter_map(|op| match op {
            Op::Layer { id, .. } => Some(*id),
            _ => None,
        })
        .collect()
}

fn layer_contains_clip(op: &Op) -> bool {
    matches!(op, Op::Layer { children, .. } if matches!(children.first(), Some(Op::Clip { .. })))
}
