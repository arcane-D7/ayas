//! Winit event conversion kept independent of window creation for host tests.

use ayas_core::{Event, EventPayload, Modifiers};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};

/// Maps native input events while retaining cursor and modifier state.
#[derive(Debug, Default)]
pub struct InputMapper {
    cursor: (f64, f64),
    modifiers: ModifiersState,
}

impl InputMapper {
    /// Maps one window event to a typed Ayas event when applicable.
    pub fn map(&mut self, event: &WindowEvent) -> Option<Event> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x, position.y);
                Some(pointer_event("pointermove", self.cursor, -1))
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = wheel_delta(delta);
                Some(Event::with_payload(
                    "scroll",
                    EventPayload::Scroll {
                        x: self.cursor.0,
                        y: self.cursor.1,
                        dx,
                        dy,
                    },
                ))
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let kind = if *state == ElementState::Pressed {
                    "pointerdown"
                } else {
                    "pointerup"
                };
                Some(pointer_event(kind, self.cursor, mouse_button(*button)))
            }
            WindowEvent::KeyboardInput { event, .. } => Some(key_event(event, self.modifiers)),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                None
            }
            WindowEvent::Ime(Ime::Commit(value)) => Some(Event::with_payload(
                "input",
                EventPayload::Input {
                    value: value.clone(),
                },
            )),
            WindowEvent::Focused(focused) => Some(Event::with_payload(
                "focus",
                EventPayload::Focus { focused: *focused },
            )),
            _ => None,
        }
    }
}

/// Convert wheel deltas to logical pixels. Pixel deltas follow winit's platform convention.
pub fn wheel_delta(delta: &MouseScrollDelta) -> (f64, f64) {
    match delta {
        MouseScrollDelta::LineDelta(x, y) => (-f64::from(*x) * 40.0, -f64::from(*y) * 40.0),
        MouseScrollDelta::PixelDelta(position) => (position.x, position.y),
    }
}

/// Converts logical window coordinates to physical surface pixels.
pub fn physical_size(logical_width: f64, logical_height: f64, scale_factor: f64) -> (u32, u32) {
    (
        (logical_width * scale_factor).round().max(1.0) as u32,
        (logical_height * scale_factor).round().max(1.0) as u32,
    )
}

fn pointer_event(kind: &'static str, (x, y): (f64, f64), button: i16) -> Event {
    Event::with_payload(kind, EventPayload::Pointer { x, y, button })
}

fn mouse_button(button: MouseButton) -> i16 {
    match button {
        MouseButton::Left => 0,
        MouseButton::Right => 1,
        MouseButton::Middle => 2,
        MouseButton::Back => 3,
        MouseButton::Forward => 4,
        MouseButton::Other(number) => i16::try_from(number).unwrap_or(i16::MAX),
    }
}

fn key_event(event: &winit::event::KeyEvent, modifiers: ModifiersState) -> Event {
    let key = logical_key(&event.logical_key);
    let code = match event.physical_key {
        PhysicalKey::Code(code) => format!("{code:?}"),
        PhysicalKey::Unidentified(_) => String::new(),
    };
    let kind = if event.state == ElementState::Pressed {
        "keydown"
    } else {
        "keyup"
    };
    Event::with_payload(
        kind,
        EventPayload::Key {
            key,
            code,
            repeat: event.repeat,
            modifiers: Modifiers {
                ctrl: modifiers.control_key(),
                alt: modifiers.alt_key(),
                shift: modifiers.shift_key(),
                meta: modifiers.super_key(),
            },
        },
    )
}

fn logical_key(key: &Key) -> String {
    match key {
        Key::Character(value) => value.to_string(),
        Key::Named(named) => match named {
            NamedKey::Space => "space",
            NamedKey::Enter => "enter",
            NamedKey::Escape => "escape",
            NamedKey::Tab => "tab",
            NamedKey::Backspace => "backspace",
            NamedKey::ArrowUp => "arrowup",
            NamedKey::ArrowDown => "arrowdown",
            NamedKey::ArrowLeft => "arrowleft",
            NamedKey::ArrowRight => "arrowright",
            NamedKey::Shift
            | NamedKey::Control
            | NamedKey::Alt
            | NamedKey::AltGraph
            | NamedKey::Super
            | NamedKey::Meta
            | NamedKey::CapsLock
            | NamedKey::NumLock
            | NamedKey::ScrollLock
            | NamedKey::Fn
            | NamedKey::FnLock
            | NamedKey::Hyper
            | NamedKey::Symbol
            | NamedKey::SymbolLock => return String::new(),
            _ => return format!("{named:?}").to_lowercase(),
        }
        .to_owned(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_delta_maps_line_and_pixel_signs() {
        assert_eq!(
            wheel_delta(&MouseScrollDelta::LineDelta(2.0, -3.0)),
            (-80.0, 120.0)
        );
        let pixels = winit::dpi::PhysicalPosition::new(-7.0, 11.0);
        assert_eq!(
            wheel_delta(&MouseScrollDelta::PixelDelta(pixels)),
            (-7.0, 11.0)
        );
    }

    #[test]
    fn physical_scaling_rounds_and_clamps() {
        assert_eq!(physical_size(320.0, 240.0, 1.5), (480, 360));
        assert_eq!(physical_size(0.0, 0.0, 2.0), (1, 1));
    }

    #[test]
    fn button_indexes_are_stable() {
        assert_eq!(mouse_button(MouseButton::Left), 0);
        assert_eq!(mouse_button(MouseButton::Right), 1);
        assert_eq!(mouse_button(MouseButton::Middle), 2);
    }

    #[test]
    fn named_modifier_keys_are_not_text() {
        for key in [
            NamedKey::Shift,
            NamedKey::Control,
            NamedKey::Alt,
            NamedKey::Super,
            NamedKey::Meta,
            NamedKey::CapsLock,
        ] {
            assert_eq!(logical_key(&Key::Named(key)), "");
        }
    }

    #[test]
    fn named_keys_use_lowercase_browser_names() {
        assert_eq!(logical_key(&Key::Named(NamedKey::ArrowLeft)), "arrowleft");
    }
}
