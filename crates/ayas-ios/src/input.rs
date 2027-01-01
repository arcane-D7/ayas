//! Pure iOS touch and keyboard mapping helpers.

use ayas_core::{Event, EventPayload, Modifiers};
use ayas_scene::SceneNodeId;

/// Touch actions accepted from the iOS host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    /// A touch began.
    Down,
    /// A touch moved.
    Move,
    /// A touch ended.
    Up,
    /// A touch was cancelled and should be dropped.
    Cancel,
}

/// Converts a screen content scale to a valid points-to-logical scale.
pub fn logical_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// Converts a point coordinate to logical Ayas coordinates.
pub fn points_to_logical(value: f32, scale: f32) -> f64 {
    f64::from(value / logical_scale(scale))
}

/// Maps a touch action and point position to an Ayas pointer event.
pub fn map_touch(action: TouchAction, x: f32, y: f32, scale: f32) -> Option<Event> {
    let kind = match action {
        TouchAction::Down => "pointerdown",
        TouchAction::Move => "pointermove",
        TouchAction::Up => "pointerup",
        TouchAction::Cancel => return None,
    };
    Some(Event::with_payload(
        kind,
        EventPayload::Pointer {
            x: points_to_logical(x, scale),
            y: points_to_logical(y, scale),
            button: 0,
        },
    ))
}

/// Returns a click target only when the down and up hit the same scene node.
pub fn click_target(down: Option<SceneNodeId>, up: Option<SceneNodeId>) -> Option<SceneNodeId> {
    down.filter(|target| Some(*target) == up)
}

/// Key information supplied by a UIKit key event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyInput {
    /// Event kind, normally `keydown` or `keyup`.
    pub kind: &'static str,
    /// Key value supplied by UIKit.
    pub characters: String,
    /// Stable key-code name.
    pub code: String,
    /// Whether this event repeats a held key.
    pub repeat: bool,
    /// Modifier state for this key event.
    pub modifiers: Modifiers,
}

/// Maps a UIKit key record to a browser-style Ayas key payload.
pub fn map_key(input: KeyInput) -> Event {
    let key = match input.characters.as_str() {
        "\u{8}" | "\u{7f}" => "backspace".to_owned(),
        "\r" | "\n" => "enter".to_owned(),
        " " => "space".to_owned(),
        _ => input.characters,
    };
    Event::with_payload(
        input.kind,
        EventPayload::Key {
            key,
            code: input.code,
            repeat: input.repeat,
            modifiers: input.modifiers,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_touch_points_and_drops_cancel() {
        let Some(event) = map_touch(TouchAction::Down, 24.0, 40.0, 2.0) else {
            panic!("down action must produce an event");
        };
        assert_eq!(event.kind(), "pointerdown");
        assert_eq!(event.pointer(), Some((12.0, 20.0, 0)));
        assert!(map_touch(TouchAction::Cancel, 0.0, 0.0, 1.0).is_none());
        assert_eq!(points_to_logical(12.0, 0.0), 12.0);
    }

    #[test]
    fn clicks_require_the_same_scene_node() {
        let node = SceneNodeId(3);
        assert_eq!(click_target(Some(node), Some(node)), Some(node));
        assert_eq!(click_target(Some(node), Some(SceneNodeId(4))), None);
    }

    #[test]
    fn preserves_navigation_key_names_and_keyup_kind() {
        let event = map_key(KeyInput {
            kind: "keyup",
            characters: "arrowleft".into(),
            code: "KeyboardLeftArrow".into(),
            repeat: false,
            modifiers: Modifiers::default(),
        });
        assert_eq!(event.kind(), "keyup");
        assert_eq!(event.key(), Some("arrowleft"));
        assert_eq!(event.key_code(), Some("KeyboardLeftArrow"));
    }

    #[test]
    fn maps_key_characters_and_modifiers() {
        let event = map_key(KeyInput {
            kind: "keydown",
            characters: "\r".into(),
            code: "Return".into(),
            repeat: true,
            modifiers: Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        });
        assert_eq!(event.key(), Some("enter"));
        assert_eq!(event.key_code(), Some("Return"));
        assert!(event.modifiers().shift);
    }
}
