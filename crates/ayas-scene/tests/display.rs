//! Display-list geometry, hashing, and damage regression tests.

use ayas_scene::{Color, Corners, DisplayList, Op, Point, Rect, SceneNodeId, diff, diff_in};

fn rect(x: f32, y: f32, width: f32, height: f32) -> Op {
    Op::Rect {
        node: Some(SceneNodeId(1)),
        rect: Rect {
            x,
            y,
            width,
            height,
        },
        color: Color {
            r: 10,
            g: 20,
            b: 30,
            a: 255,
        },
        radius: Corners::default(),
    }
}

#[test]
fn geometry_helpers_cover_edges_overlap_union_and_containment() {
    let a = Rect {
        x: 1.0,
        y: 2.0,
        width: 3.0,
        height: 4.0,
    };
    let b = Rect {
        x: 3.0,
        y: 3.0,
        width: 2.0,
        height: 4.0,
    };
    assert_eq!(a.right(), 4.0);
    assert_eq!(a.bottom(), 6.0);
    assert_eq!(a.area(), 12.0);
    assert!(a.contains(Point { x: 4.0, y: 6.0 }));
    assert!(a.intersects(b));
    assert_eq!(
        a.union(b),
        Rect {
            x: 1.0,
            y: 2.0,
            width: 4.0,
            height: 5.0
        }
    );
}

#[test]
fn bounds_cover_ops_and_nested_groups() {
    assert_eq!(
        rect(1.0, 2.0, 3.0, 4.0).bounds(),
        Rect {
            x: 1.0,
            y: 2.0,
            width: 3.0,
            height: 4.0
        }
    );
    let layer = Op::Layer {
        id: 8,
        children: vec![rect(1.0, 2.0, 3.0, 4.0), rect(10.0, 4.0, 2.0, 2.0)],
    };
    assert_eq!(
        layer.bounds(),
        Rect {
            x: 1.0,
            y: 2.0,
            width: 11.0,
            height: 4.0
        }
    );
    let clipped = Op::Clip {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width: 2.0,
            height: 2.0,
        },
        children: vec![rect(1.0, 1.0, 3.0, 3.0)],
    };
    assert_eq!(
        clipped.bounds(),
        Rect {
            x: 1.0,
            y: 1.0,
            width: 1.0,
            height: 1.0
        }
    );
}

#[test]
fn stable_hash_is_repeatable_and_sensitive_to_fields() {
    let first = DisplayList {
        ops: vec![rect(1.0, 2.0, 3.0, 4.0)],
    };
    let same = first.clone();
    let changed = DisplayList {
        ops: vec![rect(1.0, 2.0, 3.0, 5.0)],
    };
    assert_eq!(first.stable_hash(), same.stable_hash());
    assert_ne!(first.stable_hash(), changed.stable_hash());
    assert_eq!(first.stable_hash(), 11_116_774_767_150_416_814);
}

#[test]
fn diff_skips_equal_lists_and_reports_insert_change_and_removal() {
    let original = DisplayList {
        ops: vec![rect(0.0, 0.0, 2.0, 2.0), rect(8.0, 8.0, 2.0, 2.0)],
    };
    assert!(diff(&original, &original.clone()).is_empty());
    let appended = DisplayList {
        ops: vec![
            original.ops[0].clone(),
            original.ops[1].clone(),
            rect(20.0, 3.0, 4.0, 5.0),
        ],
    };
    assert_eq!(
        diff(&original, &appended).rects,
        vec![Rect {
            x: 20.0,
            y: 3.0,
            width: 4.0,
            height: 5.0
        }]
    );
    let changed = DisplayList {
        ops: vec![original.ops[0].clone(), rect(10.0, 8.0, 2.0, 2.0)],
    };
    assert_eq!(
        diff(&original, &changed).rects,
        vec![Rect {
            x: 8.0,
            y: 8.0,
            width: 4.0,
            height: 2.0
        }]
    );
    let removed = DisplayList {
        ops: vec![original.ops[0].clone()],
    };
    assert_eq!(
        diff(&original, &removed).rects,
        vec![Rect {
            x: 8.0,
            y: 8.0,
            width: 2.0,
            height: 2.0
        }]
    );
}

#[test]
fn changed_layer_damages_union_of_children_and_touching_rects_merge() {
    let before = DisplayList {
        ops: vec![Op::Layer {
            id: 3,
            children: vec![rect(0.0, 0.0, 2.0, 2.0)],
        }],
    };
    let after = DisplayList {
        ops: vec![Op::Layer {
            id: 3,
            children: vec![rect(0.0, 0.0, 2.0, 2.0), rect(2.0, 0.0, 2.0, 2.0)],
        }],
    };
    assert_eq!(
        diff(&before, &after).rects,
        vec![Rect {
            x: 0.0,
            y: 0.0,
            width: 4.0,
            height: 2.0
        }]
    );
    let separate = DisplayList {
        ops: vec![rect(0.0, 0.0, 1.0, 1.0), rect(2.0, 0.0, 1.0, 1.0)],
    };
    let merged = diff(&DisplayList::default(), &separate);
    assert_eq!(
        merged.rects,
        vec![Rect {
            x: 0.0,
            y: 0.0,
            width: 3.0,
            height: 1.0
        }]
    );
}

#[test]
fn heavy_churn_uses_viewport_fallback() {
    let old = DisplayList {
        ops: (0..10)
            .map(|i| rect(i as f32 * 10.0, 0.0, 1.0, 1.0))
            .collect(),
    };
    let new = DisplayList {
        ops: (0..10)
            .map(|i| rect(i as f32 * 10.0, 1.0, 1.0, 1.0))
            .collect(),
    };
    let viewport = Rect {
        x: 0.0,
        y: 0.0,
        width: 200.0,
        height: 100.0,
    };
    let damage = diff_in(&old, &new, viewport);
    assert!(damage.full);
    assert_eq!(damage.rects, vec![viewport]);
}
