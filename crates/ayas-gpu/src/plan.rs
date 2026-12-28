use crate::pipeline::from_op;
use ayas_scene::{DisplayList, Op, Rect};

/// Why an operation was not rendered by the sprint 59 pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// Text is rendered by the sprint 60 atlas pipeline.
    Text,
    /// Shadows are deferred to a later pipeline.
    Shadow,
    /// Images are deferred to a later pipeline.
    Image,
}

/// A contiguous draw batch sharing one effective clip rectangle.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawBatch {
    /// Effective pixel scissor, absent when the viewport is the only clip.
    pub scissor: Option<Rect>,
    /// Rectangles in original paint order.
    pub instances: Vec<crate::pipeline::Instance>,
}

/// Creates ordered batches, flattening layers and intersecting nested clips.
pub fn plan_batches(list: &DisplayList, viewport: Rect) -> (Vec<DrawBatch>, Vec<SkipReason>) {
    let mut batches = Vec::new();
    let mut skipped = Vec::new();
    walk(&list.ops, viewport, viewport, &mut batches, &mut skipped);
    (batches, skipped)
}

fn walk(
    ops: &[Op],
    viewport: Rect,
    active: Rect,
    batches: &mut Vec<DrawBatch>,
    skipped: &mut Vec<SkipReason>,
) {
    for op in ops {
        match op {
            Op::Rect { .. } => {
                if op.bounds().intersection(active).is_some() {
                    let scissor = (active != viewport).then_some(active);
                    if batches.last().is_none_or(|batch| batch.scissor != scissor) {
                        batches.push(DrawBatch {
                            scissor,
                            instances: Vec::new(),
                        });
                    }
                    if let Some(batch) = batches.last_mut()
                        && let Some(instance) = from_op(op)
                    {
                        batch.instances.push(instance);
                    }
                }
            }
            Op::Clip { rect, children } => {
                if let Some(clip) = active
                    .intersection(*rect)
                    .and_then(|item| item.intersection(viewport))
                {
                    walk(children, viewport, clip, batches, skipped);
                }
            }
            Op::Layer { children, .. } => walk(children, viewport, active, batches, skipped),
            Op::Shadow { .. } => skipped.push(SkipReason::Shadow),
            Op::Text { .. } | Op::TextRun { .. } => skipped.push(SkipReason::Text),
            Op::Image { .. } => skipped.push(SkipReason::Image),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ayas_scene::{Color, Corners};

    fn rect(x: f32, y: f32) -> Op {
        Op::Rect {
            node: None,
            rect: Rect {
                x,
                y,
                width: 10.0,
                height: 10.0,
            },
            color: Color {
                r: 255,
                g: 0,
                b: 0,
                a: 255,
            },
            radius: Corners::default(),
        }
    }

    #[test]
    fn nested_clips_intersect_and_layer_order_is_preserved() {
        let list = DisplayList {
            ops: vec![Op::Layer {
                id: 1,
                children: vec![Op::Clip {
                    rect: Rect {
                        x: 2.0,
                        y: 2.0,
                        width: 8.0,
                        height: 8.0,
                    },
                    children: vec![Op::Clip {
                        rect: Rect {
                            x: 5.0,
                            y: 0.0,
                            width: 8.0,
                            height: 8.0,
                        },
                        children: vec![rect(5.0, 2.0), rect(20.0, 2.0)],
                    }],
                }],
            }],
        };
        let (batches, _) = plan_batches(
            &list,
            Rect {
                x: 0.0,
                y: 0.0,
                width: 30.0,
                height: 30.0,
            },
        );
        assert_eq!(batches.len(), 1);
        assert_eq!(
            batches[0].scissor,
            Some(Rect {
                x: 5.0,
                y: 2.0,
                width: 5.0,
                height: 6.0
            })
        );
        assert_eq!(batches[0].instances.len(), 1);
    }

    #[test]
    fn counts_unsupported_ops() {
        let list = DisplayList {
            ops: vec![Op::Image {
                node: None,
                rect: Rect::default(),
                source: "x".into(),
            }],
        };
        assert_eq!(
            plan_batches(
                &list,
                Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 10.0,
                    height: 10.0
                }
            )
            .1,
            [SkipReason::Image]
        );
    }
}
