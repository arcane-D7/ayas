//! Disclosure state and unstyled trigger and dynamic content nodes.

use ayas_core::{Attr, Node};
use ayas_reactive::Signal;

/// A disclosure controlled by a reactive open signal.
pub struct Disclosure {
    open: Signal<bool>,
}

impl Disclosure {
    /// Creates a disclosure backed by `open`.
    pub fn new(open: Signal<bool>) -> Self {
        Self { open }
    }

    /// Returns whether the disclosure is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Sets the open state.
    pub fn set_open(&self, open: bool) {
        self.open.set(open);
    }

    /// Toggles the open state.
    pub fn toggle(&self) {
        self.open.update(|open| *open = !*open);
    }

    /// Toggles on Enter or Space and reports whether the key was handled.
    pub fn handle_key(&self, key: &str) -> bool {
        if matches!(key, "Enter" | "Space" | " ") {
            self.toggle();
            true
        } else {
            false
        }
    }

    /// Creates a button that toggles the disclosure when clicked.
    pub fn trigger(&self, children: Node) -> Node {
        let open_expanded = self.open;
        let open_state = self.open;
        let open_click = self.open;
        Node::element("button")
            .attr_text("type", "button")
            .attr(Attr::dynamic("aria-expanded", move || {
                Some(open_expanded.get().to_string())
            }))
            .attr(Attr::dynamic("data-state", move || {
                Some(state(open_state.get()).to_owned())
            }))
            .listener("onclick", move |_| open_click.update(|open| *open = !*open))
            .child(children)
            .build()
    }

    /// Creates a region when open, or an empty fragment when closed.
    pub fn content(&self, children: Node) -> Node {
        let open = self.open;
        Node::dynamic(move || {
            if open.get() {
                Node::element("div")
                    .attr_text("role", "region")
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
