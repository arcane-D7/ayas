//! Pure keyboard focus and activation state for desktop hosts.

use ayas_core::{Event, EventPayload};
use ayas_scene::{SceneNodeId, a11y::SceneA11yNode};

/// Result of handling a focus-related key press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusAction {
    /// No focus action was requested.
    None,
    /// Focus changed to the provided node, or cleared when `None`.
    Changed(Option<SceneNodeId>),
    /// Activate the focused interactive node.
    Activate(SceneNodeId),
}

/// Maintains a focus target and the latest sequential focus order.
#[derive(Debug, Default, Clone)]
pub struct FocusManager {
    order: Vec<SceneNodeId>,
    focused: Option<SceneNodeId>,
}

impl FocusManager {
    /// Creates an empty focus manager.
    pub fn new() -> Self {
        Self::default()
    }
    /// Returns the current focused scene node.
    pub fn focused(&self) -> Option<SceneNodeId> {
        self.focused
    }
    /// Replaces the order, clearing focus if it no longer exists.
    pub fn update_order(&mut self, order: &[SceneNodeId]) -> FocusAction {
        self.order = order.to_vec();
        if self.focused.is_some_and(|id| !self.order.contains(&id)) {
            self.focused = None;
            FocusAction::Changed(None)
        } else {
            FocusAction::None
        }
    }
    /// Sets focus to a node, or clears it. Returns a change only when needed.
    pub fn focus(&mut self, target: Option<SceneNodeId>) -> FocusAction {
        if self.focused == target {
            return FocusAction::None;
        }
        self.focused = target;
        FocusAction::Changed(target)
    }
    /// Focuses a node only when it appears in the current focus order.
    pub fn focus_if_focusable(&mut self, node: SceneNodeId) -> FocusAction {
        if self.order.contains(&node) {
            self.focus(Some(node))
        } else {
            FocusAction::None
        }
    }
    /// Handles Tab, Escape, Enter and Space keydown events.
    pub fn handle_key(&mut self, event: &Event, activatable: bool) -> FocusAction {
        if event.kind() != "keydown" {
            return FocusAction::None;
        }
        let EventPayload::Key { key, modifiers, .. } = event.payload() else {
            return FocusAction::None;
        };
        match key.as_str() {
            "tab" => {
                let next =
                    ayas_scene::interact::next_focus(&self.order, self.focused, modifiers.shift);
                self.focus(next)
            }
            "escape" => self.focus(None),
            "enter" | "space" if activatable => self
                .focused
                .map_or(FocusAction::None, FocusAction::Activate),
            _ => FocusAction::None,
        }
    }
}

/// Walks from a hit-test node up to its nearest focusable ancestor.
/// Returns `None` when the hit is absent or has no focusable ancestor.
pub fn nearest_focusable_ancestor(root: &SceneA11yNode, hit: SceneNodeId) -> Option<SceneNodeId> {
    fn walk(
        node: &SceneA11yNode,
        hit: SceneNodeId,
        nearest: Option<SceneNodeId>,
    ) -> (bool, Option<SceneNodeId>) {
        let nearest = if node.focusable {
            Some(node.id)
        } else {
            nearest
        };
        if node.id == hit {
            return (true, nearest);
        }
        for child in &node.children {
            let (found, result) = walk(child, hit, nearest);
            if found {
                return (true, result);
            }
        }
        (false, nearest)
    }
    let (found, nearest) = walk(root, hit, None);
    found.then_some(nearest).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ayas_core::Modifiers;
    fn key(key: &str, shift: bool) -> Event {
        Event::with_payload(
            "keydown",
            EventPayload::Key {
                key: key.into(),
                code: String::new(),
                repeat: false,
                modifiers: Modifiers {
                    shift,
                    ..Modifiers::default()
                },
            },
        )
    }
    #[test]
    fn cycles_and_activates() {
        let a = SceneNodeId(1);
        let b = SceneNodeId(2);
        let mut f = FocusManager::new();
        f.update_order(&[a, b]);
        assert_eq!(
            f.handle_key(&key("tab", false), false),
            FocusAction::Changed(Some(a))
        );
        assert_eq!(
            f.handle_key(&key("tab", false), false),
            FocusAction::Changed(Some(b))
        );
        assert_eq!(
            f.handle_key(&key("tab", true), false),
            FocusAction::Changed(Some(a))
        );
        assert_eq!(
            f.handle_key(&key("enter", false), true),
            FocusAction::Activate(a)
        );
        assert_eq!(
            f.handle_key(&key("escape", false), false),
            FocusAction::Changed(None)
        );
    }
}
