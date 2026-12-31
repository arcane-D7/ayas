//! Application-level keyboard shortcut parsing and matching.

use ayas_core::{Event, EventPayload, Modifiers};
use std::{fmt, str::FromStr};

/// Modifier keys required by a shortcut.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShortcutModifiers {
    /// Control modifier.
    pub ctrl: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Alt modifier.
    pub alt: bool,
    /// Meta modifier.
    pub meta: bool,
}

/// A normalized key and its exact modifier combination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// Lowercase key name.
    pub key: String,
    /// Required modifiers.
    pub modifiers: ShortcutModifiers,
}

/// Shortcut syntax or token error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutError(pub String);

impl fmt::Display for ShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ShortcutError {}

impl Shortcut {
    /// Parses modifiers followed by one supported key, such as `ctrl+shift+s`.
    pub fn parse(input: &str) -> Result<Self, ShortcutError> {
        let tokens = input
            .split('+')
            .map(str::trim)
            .map(str::to_lowercase)
            .collect::<Vec<_>>();
        if tokens.iter().any(String::is_empty) {
            return Err(ShortcutError("empty shortcut token".into()));
        }
        let key = tokens
            .last()
            .cloned()
            .ok_or_else(|| ShortcutError("empty shortcut".into()))?;
        if !valid_key(&key) {
            return Err(ShortcutError(format!("unknown key: {key}")));
        }
        let mut modifiers = ShortcutModifiers::default();
        for token in &tokens[..tokens.len().saturating_sub(1)] {
            let flag = match token.as_str() {
                "ctrl" => &mut modifiers.ctrl,
                "shift" => &mut modifiers.shift,
                "alt" => &mut modifiers.alt,
                "meta" => &mut modifiers.meta,
                _ => return Err(ShortcutError(format!("unknown modifier: {token}"))),
            };
            if *flag {
                return Err(ShortcutError(format!("duplicate modifier: {token}")));
            }
            *flag = true;
        }
        Ok(Self { key, modifiers })
    }
}

fn valid_key(key: &str) -> bool {
    let named = [
        "enter",
        "escape",
        "tab",
        "space",
        "backspace",
        "delete",
        "arrowup",
        "arrowdown",
        "arrowleft",
        "arrowright",
    ];
    key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric()
        || named.contains(&key)
        || key
            .strip_prefix('f')
            .and_then(|n| n.parse::<u8>().ok())
            .is_some_and(|n| (1..=12).contains(&n))
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (enabled, name) in [
            (self.modifiers.ctrl, "ctrl"),
            (self.modifiers.shift, "shift"),
            (self.modifiers.alt, "alt"),
            (self.modifiers.meta, "meta"),
        ] {
            if enabled {
                write!(f, "{name}+")?;
            }
        }
        f.write_str(&self.key)
    }
}
impl FromStr for Shortcut {
    type Err = ShortcutError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// An application shortcut with a stable action identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutBinding {
    /// Action identifier delivered to the application.
    pub id: String,
    /// Key combination.
    pub shortcut: Shortcut,
}

/// Ordered shortcut registry. The first matching binding wins.
#[derive(Debug, Clone, Default)]
pub struct ShortcutMap {
    bindings: Vec<ShortcutBinding>,
}
impl ShortcutMap {
    /// Creates a registry from bindings. Duplicate bindings preserve first-match order.
    pub fn new(bindings: Vec<ShortcutBinding>) -> Self {
        Self { bindings }
    }
    /// Finds the first matching keydown action, ignoring repeat and keyup events.
    pub fn match_event<'a>(&'a self, event: &Event) -> Option<&'a str> {
        if event.kind() != "keydown" {
            return None;
        }
        let EventPayload::Key {
            key,
            repeat,
            modifiers,
            ..
        } = event.payload()
        else {
            return None;
        };
        if *repeat {
            return None;
        }
        self.bindings
            .iter()
            .find(|binding| {
                binding.shortcut.key == key.to_lowercase()
                    && exact(binding.shortcut.modifiers, *modifiers)
            })
            .map(|binding| binding.id.as_str())
    }
}
fn exact(a: ShortcutModifiers, b: Modifiers) -> bool {
    a.ctrl == b.ctrl && a.shift == b.shift && a.alt == b.alt && a.meta == b.meta
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(kind: &'static str, key: &str, repeat: bool, modifiers: Modifiers) -> Event {
        Event::with_payload(
            kind,
            EventPayload::Key {
                key: key.into(),
                code: String::new(),
                repeat,
                modifiers,
            },
        )
    }
    #[test]
    fn parse_normalizes_and_roundtrips() {
        assert_eq!(
            Shortcut::parse("CTRL+Shift+S").map(|value| value.to_string()),
            Ok("ctrl+shift+s".into())
        );
        assert_eq!(
            Shortcut::parse("ctrl+shift+s").map(|value| value.to_string()),
            Ok("ctrl+shift+s".into())
        );
    }
    #[test]
    fn rejects_bad_tokens_and_duplicates() {
        for input in [
            "",
            "ctrl++s",
            "ctrl+ctrl+s",
            "wat+s",
            "ctrl+f13",
            "ctrl+home",
        ] {
            assert!(Shortcut::parse(input).is_err(), "{input}");
        }
    }
    #[test]
    fn matches_exact_modifiers_and_ignores_repeat_keyup() {
        let map = ShortcutMap::new(vec![ShortcutBinding {
            id: "save".into(),
            shortcut: Shortcut {
                key: "s".into(),
                modifiers: ShortcutModifiers {
                    ctrl: true,
                    ..ShortcutModifiers::default()
                },
            },
        }]);
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        assert_eq!(
            map.match_event(&event("keydown", "S", false, ctrl)),
            Some("save")
        );
        assert_eq!(
            map.match_event(&event(
                "keydown",
                "s",
                false,
                Modifiers {
                    ctrl: true,
                    shift: true,
                    ..Modifiers::default()
                }
            )),
            None
        );
        assert_eq!(map.match_event(&event("keydown", "s", true, ctrl)), None);
        assert_eq!(map.match_event(&event("keyup", "s", false, ctrl)), None);
    }
    #[test]
    fn first_duplicate_binding_wins() {
        let shortcut = Shortcut {
            key: "s".into(),
            modifiers: ShortcutModifiers {
                ctrl: true,
                ..ShortcutModifiers::default()
            },
        };
        let map = ShortcutMap::new(vec![
            ShortcutBinding {
                id: "first".into(),
                shortcut: shortcut.clone(),
            },
            ShortcutBinding {
                id: "second".into(),
                shortcut,
            },
        ]);
        assert_eq!(
            map.match_event(&event(
                "keydown",
                "s",
                false,
                Modifiers {
                    ctrl: true,
                    ..Modifiers::default()
                }
            )),
            Some("first")
        );
    }
}
