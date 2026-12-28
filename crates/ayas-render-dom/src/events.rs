//! Browser event payload extraction for the wasm DOM backend.

use ayas_core::{Event, EventPayload, Modifiers};
use wasm_bindgen::JsCast;
use web_sys::{
    CompositionEvent, Event as WebEvent, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement,
    KeyboardEvent, MouseEvent,
};

pub(crate) fn event_from_web(kind: &'static str, event: &WebEvent) -> Event {
    let payload = match kind {
        "input" | "change" => input_payload(event),
        "keydown" | "keyup" | "keypress" => key_payload(event),
        "click" | "mousedown" | "mouseup" | "mousemove" | "pointerdown" | "pointerup"
        | "pointermove" => pointer_payload(event),
        "focus" | "blur" => EventPayload::Focus {
            focused: event.type_() == "focus",
        },
        "compositionstart" | "compositionupdate" | "compositionend" => composition_payload(event),
        _ => EventPayload::None,
    };
    Event::with_payload(kind, payload)
}

fn input_payload(event: &WebEvent) -> EventPayload {
    let value = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .and_then(|element| {
            element
                .dyn_ref::<HtmlInputElement>()
                .map(HtmlInputElement::value)
                .or_else(|| {
                    element
                        .dyn_ref::<HtmlTextAreaElement>()
                        .map(HtmlTextAreaElement::value)
                })
                .or_else(|| {
                    element
                        .dyn_ref::<HtmlSelectElement>()
                        .map(HtmlSelectElement::value)
                })
                .or_else(|| element.get_attribute("value"))
        });
    value.map_or(EventPayload::None, |value| EventPayload::Input { value })
}

fn key_payload(event: &WebEvent) -> EventPayload {
    let Some(keyboard) = event.dyn_ref::<KeyboardEvent>() else {
        return EventPayload::None;
    };
    EventPayload::Key {
        key: keyboard.key(),
        code: keyboard.code(),
        repeat: keyboard.repeat(),
        modifiers: Modifiers {
            ctrl: keyboard.ctrl_key(),
            alt: keyboard.alt_key(),
            shift: keyboard.shift_key(),
            meta: keyboard.meta_key(),
        },
    }
}

fn pointer_payload(event: &WebEvent) -> EventPayload {
    let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
        return EventPayload::Pointer {
            x: 0.0,
            y: 0.0,
            button: 0,
        };
    };
    EventPayload::Pointer {
        x: mouse.client_x() as f64,
        y: mouse.client_y() as f64,
        button: mouse.button(),
    }
}

fn composition_payload(event: &WebEvent) -> EventPayload {
    event
        .dyn_ref::<CompositionEvent>()
        .map(|composition| EventPayload::Composition {
            data: composition.data().unwrap_or_default(),
        })
        .unwrap_or(EventPayload::None)
}
