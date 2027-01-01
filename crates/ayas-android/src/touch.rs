//! Pure Android density and pointer event mapping helpers.

use ayas_core::{Event, EventPayload};
use ayas_scene::SceneNodeId;

/// Android pointer actions supported by the native host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    /// A pointer began contact.
    Down,
    /// A pointer moved while in contact.
    Move,
    /// A pointer ended contact.
    Up,
    /// A pointer stream was cancelled.
    Cancel,
}

/// Converts display DPI to a logical-pixel scale, clamped to a useful range.
pub fn density_scale(dpi: Option<u32>) -> f32 {
    dpi.map_or(1.0, |value| {
        if value == 0 {
            1.0
        } else {
            (value as f32 / 160.0).clamp(0.5, 8.0)
        }
    })
}

/// Maps a physical pointer location to a logical Ayas event.
pub fn map_touch(action: TouchAction, x: f32, y: f32, scale: f32) -> Option<Event> {
    let kind = match action {
        TouchAction::Down => "pointerdown",
        TouchAction::Move => "pointermove",
        TouchAction::Up => "pointerup",
        TouchAction::Cancel => return None,
    };
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    Some(Event::with_payload(
        kind,
        EventPayload::Pointer {
            x: f64::from(x / scale),
            y: f64::from(y / scale),
            button: 0,
        },
    ))
}

/// Returns the click target only when pointerdown and pointerup hit the same node.
pub fn click_target(
    press: Option<SceneNodeId>,
    release: Option<SceneNodeId>,
) -> Option<SceneNodeId> {
    press.filter(|target| Some(*target) == release)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_and_logical_viewport_are_scaled() {
        assert_eq!(density_scale(Some(320)), 2.0);
        assert_eq!(density_scale(None), 1.0);
        assert_eq!(density_scale(Some(0)), 1.0);
        assert_eq!(720.0 / density_scale(Some(320)), 360.0);
        assert_eq!(1280.0 / density_scale(Some(320)), 640.0);
    }

    #[test]
    fn maps_touch_actions_and_drops_cancel() {
        for (action, kind) in [
            (TouchAction::Down, "pointerdown"),
            (TouchAction::Move, "pointermove"),
            (TouchAction::Up, "pointerup"),
        ] {
            let event = map_touch(action, 20.0, 40.0, 2.0);
            assert_eq!(Some(kind), event.as_ref().map(Event::kind));
            assert_eq!(
                event.map(|value| value.payload().clone()),
                Some(EventPayload::Pointer {
                    x: 10.0,
                    y: 20.0,
                    button: 0
                })
            );
        }
        assert!(map_touch(TouchAction::Cancel, 0.0, 0.0, 2.0).is_none());
    }

    #[test]
    fn click_requires_same_hit_target() {
        let first = SceneNodeId(1);
        assert_eq!(click_target(Some(first), Some(first)), Some(first));
        assert_eq!(click_target(Some(first), Some(SceneNodeId(2))), None);
        assert_eq!(click_target(Some(first), None), None);
    }
}
