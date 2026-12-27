//! Menu state and unstyled trigger, content and item nodes.

use ayas_core::{Attr, Node};
use ayas_reactive::Signal;

/// A menu controlled by a reactive open signal.
pub struct Menu {
    open: Signal<bool>,
}

impl Menu {
    /// Creates a menu backed by `open`.
    pub fn new(open: Signal<bool>) -> Self {
        Self { open }
    }

    /// Returns whether the menu is open.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Sets the open state.
    pub fn set_open(&self, open: bool) {
        self.open.set(open);
    }

    /// Opens the menu.
    pub fn open(&self) {
        self.set_open(true);
    }

    /// Closes the menu.
    pub fn close(&self) {
        self.set_open(false);
    }

    /// Handles Escape and placeholder navigation keys while open.
    ///
    /// ArrowDown, ArrowUp, Enter and Space return true while open. Roving focus is
    /// not wired to DOM events in M2. Other keys and every key while closed return false.
    pub fn handle_key(&self, key: &str) -> bool {
        if !self.is_open() {
            return false;
        }
        if key == "Escape" {
            self.close();
            return true;
        }
        matches!(key, "ArrowDown" | "ArrowUp" | "Enter" | "Space" | " ")
    }

    /// Creates a button that toggles the menu when clicked.
    pub fn trigger(&self, children: Node) -> Node {
        let open = self.open;
        Node::element("button")
            .attr_text("type", "button")
            .attr_text("aria-haspopup", "menu")
            .attr(Attr::dynamic("aria-expanded", move || {
                Some(open.get().to_string())
            }))
            .attr(Attr::dynamic("data-state", move || {
                Some(state(open.get()).to_owned())
            }))
            .listener("onclick", move |_| {
                open.update(|is_open| *is_open = !*is_open)
            })
            .child(children)
            .build()
    }

    /// Creates menu content when open, or an empty fragment when closed.
    pub fn content(&self, children: Node) -> Node {
        let open = self.open;
        Node::dynamic(move || {
            if open.get() {
                Node::element("div")
                    .attr_text("role", "menu")
                    .attr_text("data-state", "open")
                    .child(children.clone())
                    .build()
            } else {
                Node::fragment(Vec::new())
            }
        })
    }

    /// Creates an item that calls `on_select` and then closes the menu when clicked.
    pub fn item(&self, children: Node, on_select: impl Fn() + 'static) -> Node {
        let open = self.open;
        Node::element("div")
            .attr_text("role", "menuitem")
            .attr_text("tabindex", "-1")
            .listener("onclick", move |_| {
                on_select();
                open.set(false);
            })
            .child(children)
            .build()
    }
}

fn state(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}
