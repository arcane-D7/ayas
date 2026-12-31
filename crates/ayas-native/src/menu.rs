//! Pure menu models and keyboard/pointer state transitions.

use crate::shortcut::{Shortcut, ShortcutBinding};

/// One actionable menu row or a visual separator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    /// A command with a stable action id, visible label, and optional hint.
    Action {
        /// Stable command identifier.
        id: String,
        /// Visible row label.
        label: String,
        /// Optional display-only shortcut hint.
        shortcut: Option<String>,
    },
    /// A non-actionable divider row.
    Separator,
}

/// A top-level menu and its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    /// Visible top-level label.
    pub label: String,
    /// Rows in display order.
    pub items: Vec<MenuItem>,
}

/// The ordered menus displayed in one menu bar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuBar {
    /// Top-level menus in display order.
    pub menus: Vec<Menu>,
}

impl MenuBar {
    /// Returns the first menu whose first alphabetic label character matches `ch`.
    /// Matching is case-insensitive; punctuation and whitespace are skipped.
    pub fn mnemonic(&self, ch: char) -> Option<usize> {
        self.menus.iter().position(|menu| {
            menu.label
                .chars()
                .find(|character| character.is_alphabetic())
                .is_some_and(|first| first.eq_ignore_ascii_case(&ch))
        })
    }

    /// Builds exact Alt+mnemonic shortcuts named `menu:<index>`.
    pub fn shortcut_ids(&self) -> Vec<ShortcutBinding> {
        self.menus
            .iter()
            .enumerate()
            .filter_map(|(index, menu)| {
                let ch = menu
                    .label
                    .chars()
                    .find(|character| character.is_alphabetic())?;
                let shortcut = Shortcut::parse(&format!("alt+{ch}")).ok()?;
                Some(ShortcutBinding {
                    id: format!("menu:{index}"),
                    shortcut,
                })
            })
            .collect()
    }
}

/// Current open menu and highlighted actionable row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MenuState {
    /// Open menu index, if any.
    pub open: Option<usize>,
    /// Highlighted row index within the open menu.
    pub active: Option<usize>,
}

/// Result of handling a menu key or pointer action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuOutcome {
    /// The input did not belong to an open menu or known mnemonic.
    Ignored,
    /// The input changed menu state without activating a command.
    Handled,
    /// A command was activated.
    Action(String),
}

impl MenuState {
    /// Returns whether a menu is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Opens a valid menu and clears the active row.
    pub fn open_menu(&mut self, index: usize) {
        self.open = Some(index);
        self.active = None;
    }

    /// Closes the menu and clears the active row.
    pub fn close(&mut self) {
        self.open = None;
        self.active = None;
    }

    /// Toggles a menu, closing it when it is already open.
    pub fn toggle(&mut self, index: usize) {
        if self.open == Some(index) {
            self.close();
        } else {
            self.open_menu(index);
        }
    }

    /// Cycles top-level menus by signed delta and resets the active row.
    pub fn switch(&mut self, delta: i32, bar: &MenuBar) {
        if bar.menus.is_empty() {
            self.close();
            return;
        }
        let current = self.open.unwrap_or(0) as i64;
        let count = bar.menus.len() as i64;
        let next = (current + i64::from(delta)).rem_euclid(count) as usize;
        self.open_menu(next);
    }

    /// Moves among actionable rows, skipping separators and wrapping at either end.
    /// From no active row, positive movement starts at the first action and negative at the last.
    pub fn move_item(&mut self, delta: i32, bar: &MenuBar) {
        let Some(menu) = self.open.and_then(|index| bar.menus.get(index)) else {
            return;
        };
        let actions = menu
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| matches!(item, MenuItem::Action { .. }).then_some(index))
            .collect::<Vec<_>>();
        if actions.is_empty() {
            self.active = None;
            return;
        }
        let position = self
            .active
            .and_then(|active| actions.iter().position(|index| *index == active));
        let next = match position {
            Some(position) => {
                (position as i64 + i64::from(delta)).rem_euclid(actions.len() as i64) as usize
            }
            None if delta < 0 => actions.len() - 1,
            None => 0,
        };
        self.active = actions.get(next).copied();
    }

    /// Returns the active action identifier, if the active row is actionable.
    pub fn activate(&self, bar: &MenuBar) -> Option<String> {
        let menu = bar.menus.get(self.open?)?;
        match menu.items.get(self.active?)? {
            MenuItem::Action { id, .. } => Some(id.clone()),
            MenuItem::Separator => None,
        }
    }

    /// Toggles or switches to the clicked top-level menu.
    pub fn click_menu(&mut self, index: usize, bar: &MenuBar) -> MenuOutcome {
        if index >= bar.menus.len() {
            return MenuOutcome::Ignored;
        }
        self.toggle(index);
        MenuOutcome::Handled
    }

    /// Activates a clicked row and closes the menu when it is actionable.
    pub fn click_item(&mut self, index: usize, bar: &MenuBar) -> Option<String> {
        let menu = bar.menus.get(self.open?)?;
        let MenuItem::Action { id, .. } = menu.items.get(index)? else {
            return None;
        };
        let id = id.clone();
        self.close();
        Some(id)
    }

    /// Handles menu navigation and Alt+mnemonic input. Enter activates and closes.
    pub fn handle_key(&mut self, key: &str, alt: bool, bar: &MenuBar) -> MenuOutcome {
        if !self.is_open() {
            if alt && let Some(index) = key.chars().next().and_then(|ch| bar.mnemonic(ch)) {
                self.open_menu(index);
                return MenuOutcome::Handled;
            }
            return MenuOutcome::Ignored;
        }
        match key.to_ascii_lowercase().as_str() {
            "escape" => {
                self.close();
                MenuOutcome::Handled
            }
            "arrowleft" => {
                self.switch(-1, bar);
                MenuOutcome::Handled
            }
            "arrowright" => {
                self.switch(1, bar);
                MenuOutcome::Handled
            }
            "arrowdown" => {
                self.move_item(1, bar);
                MenuOutcome::Handled
            }
            "arrowup" => {
                self.move_item(-1, bar);
                MenuOutcome::Handled
            }
            "enter" => match self.activate(bar) {
                Some(id) => {
                    self.close();
                    MenuOutcome::Action(id)
                }
                None => MenuOutcome::Handled,
            },
            _ => MenuOutcome::Ignored,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar() -> MenuBar {
        MenuBar {
            menus: vec![
                Menu {
                    label: "File".into(),
                    items: vec![
                        MenuItem::Action {
                            id: "new".into(),
                            label: "New".into(),
                            shortcut: None,
                        },
                        MenuItem::Separator,
                        MenuItem::Action {
                            id: "delete".into(),
                            label: "Delete".into(),
                            shortcut: None,
                        },
                    ],
                },
                Menu {
                    label: "Edit".into(),
                    items: vec![MenuItem::Action {
                        id: "copy".into(),
                        label: "Copy".into(),
                        shortcut: None,
                    }],
                },
            ],
        }
    }

    #[test]
    fn mnemonic_toggle_switch_and_escape_are_handled() {
        let bar = bar();
        let mut state = MenuState::default();
        assert_eq!(state.handle_key("f", true, &bar), MenuOutcome::Handled);
        assert_eq!(state.open, Some(0));
        state.active = Some(2);
        assert_eq!(state.click_menu(1, &bar), MenuOutcome::Handled);
        assert_eq!((state.open, state.active), (Some(1), None));
        state.toggle(1);
        assert!(!state.is_open());
        state.open_menu(0);
        assert_eq!(
            state.handle_key("escape", false, &bar),
            MenuOutcome::Handled
        );
        assert!(!state.is_open());
        assert_eq!(state.handle_key("z", true, &bar), MenuOutcome::Ignored);
    }

    #[test]
    fn movement_skips_separators_wraps_and_enter_closes() {
        let bar = bar();
        let mut state = MenuState::default();
        state.open_menu(0);
        state.move_item(1, &bar);
        assert_eq!(state.active, Some(0));
        state.move_item(1, &bar);
        assert_eq!(state.active, Some(2));
        state.move_item(1, &bar);
        assert_eq!(state.active, Some(0));
        assert_eq!(
            state.handle_key("enter", false, &bar),
            MenuOutcome::Action("new".into())
        );
        assert!(!state.is_open());
        state.open_menu(0);
        assert_eq!(state.click_item(2, &bar), Some("delete".into()));
        assert!(!state.is_open());
    }

    #[test]
    fn menu_shortcuts_use_first_alphabetic_label_character() {
        let bar = MenuBar {
            menus: vec![Menu {
                label: "! Edit".into(),
                items: vec![],
            }],
        };
        assert_eq!(bar.mnemonic('e'), Some(0));
        assert_eq!(bar.shortcut_ids()[0].id, "menu:0");
    }
}
