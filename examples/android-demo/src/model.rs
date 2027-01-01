//! Persistent list state for the Android demo.

use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

/// One user-created list item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// User-entered item text.
    pub text: String,
    /// Whether the item is complete.
    pub done: bool,
}

/// Persisted demo state.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoState {
    /// List items in insertion order.
    pub items: Vec<Item>,
    /// Number of accepted additions during the app's lifetime.
    pub adds: u32,
}

impl DemoState {
    /// Loads state from `state.json`, returning an empty state when absent.
    pub fn load(dir: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let path = dir.join("state.json");
        if !path.exists() {
            return Ok(Self::default());
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    /// Saves state as `state.json`.
    pub fn save(&self, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(dir)?;
        let path = dir.join("state.json");
        let temp = dir.join("state.json.tmp");
        fs::write(&temp, serde_json::to_vec(self)?)?;
        fs::rename(temp, path)?;
        Ok(())
    }

    /// Adds non-whitespace text and returns whether an item was added.
    pub fn add(&mut self, text: &str) -> bool {
        if text.trim().is_empty() {
            return false;
        }
        self.items.push(Item {
            text: text.to_owned(),
            done: false,
        });
        self.adds = self.adds.saturating_add(1);
        true
    }

    /// Toggles an item's completion state, returning its new state.
    pub fn toggle(&mut self, index: usize) -> Option<bool> {
        let item = self.items.get_mut(index)?;
        item.done = !item.done;
        Some(item.done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_escaped_item_text() {
        let dir = std::env::temp_dir().join(format!("ayas-demo-{}", std::process::id()));
        let mut state = DemoState::default();
        assert!(state.add("Milk \"and\" \\\\"));
        assert!(state.save(&dir).is_ok());
        let loaded = DemoState::load(&dir);
        assert!(loaded.is_ok());
        if let Ok(loaded) = loaded {
            assert_eq!(loaded, state);
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn add_rejects_whitespace_and_toggle_flips_done() {
        let mut state = DemoState::default();
        assert!(!state.add("  \n"));
        assert_eq!(state.adds, 0);
        assert!(state.add("Bread"));
        assert_eq!(state.toggle(0), Some(true));
        assert_eq!(state.toggle(0), Some(false));
        assert_eq!(state.toggle(1), None);
    }
}
