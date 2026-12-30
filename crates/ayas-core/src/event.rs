//! Typed browser event data shared by renderers and application handlers.

/// Modifier keys held while a keyboard event was dispatched.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Whether Control was held.
    pub ctrl: bool,
    /// Whether Alt was held.
    pub alt: bool,
    /// Whether Shift was held.
    pub shift: bool,
    /// Whether Meta was held.
    pub meta: bool,
}

/// Typed data carried by a DOM event.
#[derive(Debug, Clone, PartialEq)]
pub enum EventPayload {
    /// Event without a recognized payload.
    None,
    /// Current value from an input-like element.
    Input {
        /// Current text value.
        value: String,
    },
    /// Keyboard input and modifiers.
    Key {
        /// Key value reported by the browser.
        key: String,
        /// Physical key code reported by the browser.
        code: String,
        /// Whether the key is repeating.
        repeat: bool,
        /// Modifier keys held during the event.
        modifiers: Modifiers,
    },
    /// Wheel or trackpad scroll at a logical window position. Positive `dy` scrolls down.
    Scroll {
        /// Cursor x position in logical window coordinates.
        x: f64,
        /// Cursor y position in logical window coordinates.
        y: f64,
        /// Horizontal scroll distance in logical pixels.
        dx: f64,
        /// Vertical scroll distance in logical pixels, positive toward content end.
        dy: f64,
    },
    /// Pointer coordinates and button.
    Pointer {
        /// Horizontal client coordinate.
        x: f64,
        /// Vertical client coordinate.
        y: f64,
        /// Mouse button index.
        button: i16,
    },
    /// Whether a focus event entered or left the element.
    Focus {
        /// True for focus and false for blur.
        focused: bool,
    },
    /// Text associated with a composition event.
    Composition {
        /// Composition text data.
        data: String,
    },
}

/// A DOM event with its kind and typed payload.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    kind: &'static str,
    payload: EventPayload,
}

impl Event {
    /// Creates an event with no payload and the given HTML event kind.
    pub fn new(kind: &'static str) -> Self {
        Self::with_payload(kind, EventPayload::None)
    }

    /// Creates an event with its HTML kind and typed payload.
    pub fn with_payload(kind: &'static str, payload: EventPayload) -> Self {
        Self { kind, payload }
    }

    /// Returns the event kind without the `on` prefix.
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// Returns this event's typed payload.
    pub fn payload(&self) -> &EventPayload {
        &self.payload
    }

    /// Returns the input value when this is an input payload.
    pub fn input_value(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Input { value } => Some(value),
            _ => None,
        }
    }

    /// Returns the keyboard key when this is a keyboard payload.
    pub fn key(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Key { key, .. } => Some(key),
            _ => None,
        }
    }

    /// Returns the keyboard code when this is a keyboard payload.
    pub fn key_code(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Key { code, .. } => Some(code),
            _ => None,
        }
    }

    /// Returns keyboard modifiers, or defaults when this is not a keyboard payload.
    pub fn modifiers(&self) -> Modifiers {
        match &self.payload {
            EventPayload::Key { modifiers, .. } => *modifiers,
            _ => Modifiers::default(),
        }
    }

    /// Returns pointer coordinates and button for a pointer payload.
    pub fn pointer(&self) -> Option<(f64, f64, i16)> {
        match self.payload {
            EventPayload::Pointer { x, y, button } => Some((x, y, button)),
            _ => None,
        }
    }

    /// Returns the focus state for a focus payload.
    pub fn focused(&self) -> Option<bool> {
        match self.payload {
            EventPayload::Focus { focused } => Some(focused),
            _ => None,
        }
    }

    /// Returns composition text when this is a composition payload.
    pub fn composition_data(&self) -> Option<&str> {
        match &self.payload {
            EventPayload::Composition { data } => Some(data),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, EventPayload, Modifiers};

    #[test]
    fn constructors_and_nonmatching_accessors_have_defaults() {
        let event = Event::new("click");
        assert_eq!(event.kind(), "click");
        assert_eq!(event.payload(), &EventPayload::None);
        assert_eq!(event.input_value(), None);
        assert_eq!(event.key(), None);
        assert_eq!(event.key_code(), None);
        assert_eq!(event.modifiers(), Modifiers::default());
        assert_eq!(event.pointer(), None);
        assert_eq!(event.focused(), None);
    }

    #[test]
    fn payload_accessors_round_trip_each_variant() {
        let input = Event::with_payload(
            "input",
            EventPayload::Input {
                value: "text".into(),
            },
        );
        assert_eq!(input.input_value(), Some("text"));
        let modifiers = Modifiers {
            ctrl: true,
            alt: false,
            shift: true,
            meta: false,
        };
        let key = Event::with_payload(
            "keydown",
            EventPayload::Key {
                key: "Enter".into(),
                code: "NumpadEnter".into(),
                repeat: true,
                modifiers,
            },
        );
        assert_eq!(key.key(), Some("Enter"));
        assert_eq!(key.key_code(), Some("NumpadEnter"));
        assert_eq!(key.modifiers(), modifiers);
        let pointer = Event::with_payload(
            "click",
            EventPayload::Pointer {
                x: 1.5,
                y: -2.0,
                button: 1,
            },
        );
        assert_eq!(pointer.pointer(), Some((1.5, -2.0, 1)));
        let focus = Event::with_payload("blur", EventPayload::Focus { focused: false });
        assert_eq!(focus.focused(), Some(false));
        let composition = Event::with_payload(
            "compositionend",
            EventPayload::Composition { data: "字".into() },
        );
        assert_eq!(composition.composition_data(), Some("字"));
    }
}
