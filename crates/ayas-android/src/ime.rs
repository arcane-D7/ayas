//! Pure Android key mapping and host dispatch helpers.
use android_activity::input::{KeyAction, KeyEvent, Keycode};
use ayas_core::{Event, EventPayload, Modifiers};

#[allow(clippy::too_many_lines)]
pub(crate) fn key_event(key: &KeyEvent) -> Option<Event> {
    let action = match key.action() {
        KeyAction::Down => "keydown",
        KeyAction::Up => "keyup",
        _ => return None,
    };
    let code = key.key_code();
    let name: String = match code {
        Keycode::ShiftLeft
        | Keycode::ShiftRight
        | Keycode::CtrlLeft
        | Keycode::CtrlRight
        | Keycode::AltLeft
        | Keycode::AltRight
        | Keycode::MetaLeft
        | Keycode::MetaRight => return None,
        Keycode::Del => "backspace".into(),
        Keycode::ForwardDel => "delete".into(),
        Keycode::Enter | Keycode::NumpadEnter => "enter".into(),
        Keycode::Escape => "escape".into(),
        Keycode::Back => "back".into(),
        Keycode::Space => "space".into(),
        Keycode::Tab => "tab".into(),
        Keycode::DpadLeft => "arrowleft".into(),
        Keycode::DpadRight => "arrowright".into(),
        Keycode::DpadUp => "arrowup".into(),
        Keycode::DpadDown => "arrowdown".into(),
        Keycode::MoveHome => "home".into(),
        Keycode::MoveEnd => "end".into(),
        Keycode::A => "a".into(),
        Keycode::B => "b".into(),
        Keycode::C => "c".into(),
        Keycode::D => "d".into(),
        Keycode::E => "e".into(),
        Keycode::F => "f".into(),
        Keycode::G => "g".into(),
        Keycode::H => "h".into(),
        Keycode::I => "i".into(),
        Keycode::J => "j".into(),
        Keycode::K => "k".into(),
        Keycode::L => "l".into(),
        Keycode::M => "m".into(),
        Keycode::N => "n".into(),
        Keycode::O => "o".into(),
        Keycode::P => "p".into(),
        Keycode::Q => "q".into(),
        Keycode::R => "r".into(),
        Keycode::S => "s".into(),
        Keycode::T => "t".into(),
        Keycode::U => "u".into(),
        Keycode::V => "v".into(),
        Keycode::W => "w".into(),
        Keycode::X => "x".into(),
        Keycode::Y => "y".into(),
        Keycode::Z => "z".into(),
        Keycode::Keycode0 => "0".into(),
        Keycode::Keycode1 => "1".into(),
        Keycode::Keycode2 => "2".into(),
        Keycode::Keycode3 => "3".into(),
        Keycode::Keycode4 => "4".into(),
        Keycode::Keycode5 => "5".into(),
        Keycode::Keycode6 => "6".into(),
        Keycode::Keycode7 => "7".into(),
        Keycode::Keycode8 => "8".into(),
        Keycode::Keycode9 => "9".into(),
        _ => return None,
    };
    let meta = key.meta_state();
    let name = if meta.shift_on() && name.len() == 1 {
        name.to_uppercase()
    } else {
        name
    };
    Some(Event::with_payload(
        action,
        EventPayload::Key {
            key: name,
            code: format!("{code:?}"),
            repeat: key.repeat_count() > 0,
            modifiers: Modifiers {
                shift: meta.shift_on(),
                ctrl: meta.ctrl_on(),
                alt: meta.alt_on(),
                meta: meta.meta_on(),
            },
        },
    ))
}
