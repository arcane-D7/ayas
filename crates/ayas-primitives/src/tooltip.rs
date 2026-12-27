//! Tooltip state and unstyled trigger and dynamic content nodes.

use ayas_core::{Attr, Node};
use ayas_reactive::Signal;

/// A tooltip controlled by a reactive open signal.
pub struct Tooltip {
    open: Signal<bool>,
}

impl Tooltip {
    /// Creates a tooltip backed by `open`.
    pub fn new(open: Signal<bool>) -> Self {
        Self { open }
    }

    /// Returns whether the tooltip is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Sets the open state.
    pub fn set_open(&self, open: bool) {
        self.open.set(open);
    }

    /// Opens the tooltip.
    pub fn open(&self) {
        self.set_open(true);
    }

    /// Closes the tooltip.
    pub fn close(&self) {
        self.set_open(false);
    }

    /// Closes an open tooltip on Escape and reports whether the key was handled.
    pub fn handle_key(&self, key: &str) -> bool {
        if key == "Escape" && self.is_open() {
            self.close();
            true
        } else {
            false
        }
    }

    /// Creates a focusable button that opens on pointer enter or focus and closes on leave or blur.
    pub fn trigger(&self, children: Node) -> Node {
        let open_enter = self.open;
        let open_focus = self.open;
        let close_leave = self.open;
        let close_blur = self.open;
        Node::element("button")
            .attr_text("type", "button")
            .attr(Attr::dynamic("data-state", move || {
                Some(state(open_enter.get()).to_owned())
            }))
            .listener("onmouseenter", move |_| open_enter.set(true))
            .listener("onmouseleave", move |_| close_leave.set(false))
            .listener("onfocus", move |_| open_focus.set(true))
            .listener("onblur", move |_| close_blur.set(false))
            .child(children)
            .build()
    }

    /// Creates tooltip content when open, or an empty fragment when closed.
    pub fn content(&self, children: Node) -> Node {
        let open = self.open;
        Node::dynamic(move || {
            if open.get() {
                Node::element("div")
                    .attr_text("role", "tooltip")
                    .attr_text("data-state", "open")
                    .child(children.clone())
                    .build()
            } else {
                Node::fragment(Vec::new())
            }
        })
    }
}

fn state(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}
