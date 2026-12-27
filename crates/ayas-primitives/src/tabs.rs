//! Tabs state and unstyled tab list, tab and panel nodes.

use ayas_core::{Attr, Node};
use ayas_reactive::Signal;

/// A tab set controlled by a reactive selected index.
pub struct Tabs {
    selected: Signal<usize>,
}

impl Tabs {
    /// Creates tabs backed by `selected`.
    pub fn new(selected: Signal<usize>) -> Self {
        Self { selected }
    }

    /// Returns the selected tab index.
    pub fn selected(&self) -> usize {
        self.selected.get()
    }

    /// Selects the tab at `index`.
    pub fn select(&self, index: usize) {
        self.selected.set(index);
    }

    /// Creates a horizontal tab list containing `children`.
    pub fn tab_list(&self, children: Node) -> Node {
        Node::element("div")
            .attr_text("role", "tablist")
            .attr_text("aria-orientation", "horizontal")
            .child(children)
            .build()
    }

    /// Creates a tab button that selects `index` when clicked.
    pub fn tab(&self, index: usize, children: Node) -> Node {
        let selected = self.selected;
        Node::element("button")
            .attr_text("type", "button")
            .attr_text("role", "tab")
            .attr(Attr::dynamic("aria-selected", move || {
                Some((selected.get() == index).to_string())
            }))
            .attr(Attr::dynamic("data-state", move || {
                Some(state(selected.get() == index).to_owned())
            }))
            .attr(Attr::dynamic("tabindex", move || {
                Some(if selected.get() == index { "0" } else { "-1" }.to_owned())
            }))
            .listener("onclick", move |_| selected.set(index))
            .child(children)
            .build()
    }

    /// Creates a panel that stays in the tree and is hidden when not selected.
    pub fn panel(&self, index: usize, children: Node) -> Node {
        let selected = self.selected;
        Node::element("div")
            .attr_text("role", "tabpanel")
            .attr(Attr::dynamic("data-state", move || {
                Some(state(selected.get() == index).to_owned())
            }))
            .attr(Attr::dynamic("hidden", move || {
                (selected.get() != index).then(String::new)
            }))
            .child(children)
            .build()
    }

    /// Handles tab navigation keys and reports whether the key was handled.
    pub fn handle_key(&self, key: &str, count: usize) -> bool {
        if matches!(key, "Enter" | "Space" | " ") {
            return true;
        }
        if count == 0 {
            return false;
        }
        let current = self.selected.get().min(count - 1);
        let next = match key {
            "ArrowRight" => (current + 1) % count,
            "ArrowLeft" => (current + count - 1) % count,
            "Home" => 0,
            "End" => count - 1,
            _ => return false,
        };
        self.select(next);
        true
    }
}

fn state(active: bool) -> &'static str {
    if active { "active" } else { "inactive" }
}
