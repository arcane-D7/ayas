//! Dialog state and unstyled trigger, content, close button and root nodes.

use ayas_core::{Attr, Node};
use ayas_reactive::Signal;

/// A dialog controlled by a reactive open signal.
pub struct Dialog {
    open: Signal<bool>,
}

impl Dialog {
    /// Creates a dialog backed by `open`.
    pub fn new(open: Signal<bool>) -> Self {
        Self { open }
    }

    /// Returns whether the dialog is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Sets the open state.
    pub fn set_open(&self, open: bool) {
        self.open.set(open);
    }

    /// Opens the dialog.
    pub fn open(&self) {
        self.set_open(true);
    }

    /// Closes the dialog.
    pub fn close(&self) {
        self.set_open(false);
    }

    /// Closes an open dialog on Escape and reports whether the key was handled.
    pub fn handle_key(&self, key: &str) -> bool {
        if key == "Escape" && self.is_open() {
            self.close();
            true
        } else {
            false
        }
    }

    /// Creates a button that opens the dialog when clicked.
    pub fn trigger(&self, children: Node) -> Node {
        let open = self.open;
        Node::element("button")
            .attr_text("type", "button")
            .attr_text("aria-haspopup", "dialog")
            .attr(Attr::dynamic("aria-expanded", move || {
                Some(open.get().to_string())
            }))
            .attr(Attr::dynamic("data-state", move || {
                Some(state(open.get()).to_owned())
            }))
            .listener("onclick", move |_| open.set(true))
            .child(children)
            .build()
    }

    /// Creates dialog content when open, or an empty fragment when closed.
    pub fn content(&self, children: Node) -> Node {
        let open = self.open;
        Node::dynamic(move || {
            if open.get() {
                Node::element("div")
                    .attr_text("role", "dialog")
                    .attr_text("aria-modal", "true")
                    .attr_text("data-state", "open")
                    .child(children.clone())
                    .build()
            } else {
                Node::fragment(Vec::new())
            }
        })
    }

    /// Creates a button that closes the dialog when clicked.
    pub fn close_button(&self, children: Node) -> Node {
        let open = self.open;
        Node::element("button")
            .attr_text("type", "button")
            .listener("onclick", move |_| open.set(false))
            .child(children)
            .build()
    }

    /// Wraps children in a stateful dialog root element.
    pub fn root(&self, children: Node) -> Node {
        let open = self.open;
        Node::element("div")
            .attr(Attr::dynamic("data-state", move || {
                Some(state(open.get()).to_owned())
            }))
            .child(children)
            .build()
    }
}

fn state(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}
