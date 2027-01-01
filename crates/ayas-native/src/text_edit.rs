//! UTF-8 safe editable text buffer with character-indexed selection and IME.

mod decorations;
pub use decorations::field_decorations;

use ayas_core::{Event, EventPayload};

/// Editable text whose cursor and selection use Unicode scalar-value indices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    value: String,
    cursor: usize,
    anchor: Option<usize>,
    composition: Option<String>,
    /// Whether Enter is ignored rather than inserting a newline.
    pub single_line: bool,
}

impl Default for TextEdit {
    fn default() -> Self {
        Self::new("")
    }
}
impl TextEdit {
    /// Creates an empty or initialized editor.
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        let cursor = value.chars().count();
        Self {
            value,
            cursor,
            anchor: None,
            composition: None,
            single_line: false,
        }
    }
    /// Returns the committed text, excluding IME preedit.
    pub fn value(&self) -> &str {
        &self.value
    }
    /// Returns the cursor as a Unicode scalar-value index.
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    /// Returns the current IME preedit text, if any.
    pub fn composition(&self) -> Option<&str> {
        self.composition.as_deref()
    }
    /// Replaces all text and places the cursor at the end.
    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.cursor = self.len();
        self.anchor = None;
    }
    /// Moves the caret to a Unicode scalar-value index, clamped to the text length, and clears selection.
    pub fn set_caret(&mut self, cursor: usize) {
        self.cursor = cursor.min(self.len());
        self.anchor = None;
    }
    /// Clears text, selection, and active composition.
    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor = 0;
        self.anchor = None;
        self.composition = None;
    }
    /// Returns the ordered selected character range, or `None` for a caret.
    pub fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        (anchor != self.cursor).then(|| (anchor.min(self.cursor), anchor.max(self.cursor)))
    }
    /// Returns selected committed text, or `None` when there is no selection.
    pub fn copy(&self) -> Option<String> {
        let (start, end) = self.selection_range()?;
        Some(self.value[self.byte_at(start)..self.byte_at(end)].to_owned())
    }
    /// Removes the selection and returns its text, or `None` without a selection.
    pub fn cut(&mut self) -> Option<String> {
        let text = self.copy()?;
        self.remove_selection();
        Some(text)
    }
    /// Inserts text at the cursor, replacing any current selection.
    pub fn paste(&mut self, text: &str) {
        self.insert(text);
    }
    /// Selects all committed text.
    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.len();
    }
    /// Inserts text, replacing the current selection.
    pub fn insert(&mut self, text: &str) {
        self.remove_selection();
        let byte = self.byte_at(self.cursor);
        self.value.insert_str(byte, text);
        self.cursor += text.chars().count();
    }
    /// Deletes the selection or the previous scalar value.
    pub fn backspace(&mut self) {
        if self.selection_range().is_some() {
            self.remove_selection();
        } else if self.cursor > 0 {
            self.anchor = Some(self.cursor - 1);
            self.remove_selection();
        }
    }
    /// Deletes the selection or the next scalar value.
    pub fn delete_forward(&mut self) {
        if self.selection_range().is_some() {
            self.remove_selection();
        } else if self.cursor < self.len() {
            self.anchor = Some(self.cursor + 1);
            self.remove_selection();
        }
    }
    /// Moves one scalar left, optionally extending selection.
    pub fn move_left(&mut self, extend: bool) {
        self.move_to(self.cursor.saturating_sub(1), extend);
    }
    /// Moves one scalar right, optionally extending selection.
    pub fn move_right(&mut self, extend: bool) {
        self.move_to((self.cursor + 1).min(self.len()), extend);
    }
    /// Moves to the start, optionally extending selection.
    pub fn move_home(&mut self, extend: bool) {
        self.move_to(0, extend);
    }
    /// Moves to the end, optionally extending selection.
    pub fn move_end(&mut self, extend: bool) {
        self.move_to(self.len(), extend);
    }
    /// Starts IME composition with empty preedit text.
    pub fn start_composition(&mut self) {
        self.composition = Some(String::new());
    }
    /// Updates the preedit text without inserting it into the committed value.
    pub fn update_composition(&mut self, text: impl Into<String>) {
        self.composition = Some(text.into());
    }
    /// Commits IME text at the cursor and clears composition.
    pub fn commit_composition(&mut self) {
        if let Some(text) = self.composition.take() {
            self.insert(&text);
        }
    }
    /// Cancels IME composition without changing committed text.
    pub fn cancel_composition(&mut self) {
        self.composition = None;
    }
    /// Applies a key or input event. Input payloads are inserted at the selection.
    pub fn handle_event(&mut self, event: &Event) -> bool {
        if event.kind() == "input"
            && let EventPayload::Input { value } = event.payload()
        {
            self.insert(value);
            return true;
        }
        if event.kind() == "composition"
            && let EventPayload::Composition { data } = event.payload()
        {
            self.update_composition(data.clone());
            return true;
        }
        if event.kind() != "keydown" {
            return false;
        }
        let EventPayload::Key { key, modifiers, .. } = event.payload() else {
            return false;
        };
        let extend = modifiers.shift;
        match key.as_str() {
            "backspace" => self.backspace(),
            "delete" => self.delete_forward(),
            "arrowleft" => self.move_left(extend),
            "arrowright" => self.move_right(extend),
            "home" => self.move_home(extend),
            "end" => self.move_end(extend),
            "enter" if !self.single_line => self.insert("\n"),
            "enter" => return false,
            "escape" if self.composition.is_some() => self.cancel_composition(),
            "a" if modifiers.ctrl || modifiers.meta => self.select_all(),
            "space" => self.insert(" "),
            _ if !modifiers.ctrl
                && !modifiers.meta
                && !modifiers.alt
                && key.chars().count() == 1
                && !key.chars().any(char::is_control) =>
            {
                self.insert(key)
            }
            _ => return false,
        }
        true
    }
    fn len(&self) -> usize {
        self.value.chars().count()
    }
    fn byte_at(&self, index: usize) -> usize {
        self.value
            .char_indices()
            .nth(index)
            .map_or(self.value.len(), |(byte, _)| byte)
    }
    fn move_to(&mut self, index: usize, extend: bool) {
        if extend {
            self.anchor.get_or_insert(self.cursor);
        } else {
            self.anchor = None;
        }
        self.cursor = index;
    }
    fn remove_selection(&mut self) {
        if let Some((start, end)) = self.selection_range() {
            let a = self.byte_at(start);
            let b = self.byte_at(end);
            self.value.replace_range(a..b, "");
            self.cursor = start;
        }
        self.anchor = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ayas_core::Modifiers;
    fn key(key: &str, shift: bool, ctrl: bool) -> Event {
        Event::with_payload(
            "keydown",
            EventPayload::Key {
                key: key.into(),
                code: String::new(),
                repeat: false,
                modifiers: Modifiers {
                    shift,
                    ctrl,
                    ..Modifiers::default()
                },
            },
        )
    }
    #[test]
    fn modifier_key_text_is_ignored_and_shifted_character_is_inserted() {
        let mut edit = TextEdit::default();
        assert!(!edit.handle_event(&key("shift", false, false)));
        assert_eq!(edit.value(), "");
        let shifted = Event::with_payload(
            "keydown",
            EventPayload::Key {
                key: "A".into(),
                code: "KeyA".into(),
                repeat: false,
                modifiers: Modifiers {
                    shift: true,
                    ..Modifiers::default()
                },
            },
        );
        assert!(edit.handle_event(&shifted));
        assert_eq!(edit.value(), "A");
    }

    #[test]
    fn selection_editing_is_utf8_safe() {
        let mut e = TextEdit::new("aé🙂");
        e.move_left(false);
        e.backspace();
        assert_eq!(e.value(), "a🙂");
        e.select_all();
        e.insert("ok");
        assert_eq!(e.value(), "ok");
    }
    #[test]
    fn clipboard_selection_handles_unicode_and_insertion() {
        let mut edit = TextEdit::new("aé🙂z");
        edit.move_home(false);
        edit.move_right(true);
        edit.move_right(true);
        assert_eq!(edit.copy().as_deref(), Some("aé"));
        assert_eq!(edit.cut().as_deref(), Some("aé"));
        assert_eq!(edit.value(), "🙂z");
        assert_eq!(edit.cursor(), 0);
        edit.paste("ø");
        assert_eq!(edit.value(), "ø🙂z");
        assert_eq!(edit.copy(), None);
    }

    #[test]
    fn keys_and_composition_work() {
        let mut e = TextEdit::new("ab");
        e.handle_event(&key("a", false, true));
        e.handle_event(&key("x", false, false));
        assert_eq!(e.value(), "x");
        e.start_composition();
        e.update_composition("é");
        assert_eq!(e.value(), "x");
        e.commit_composition();
        assert_eq!(e.value(), "xé");
        e.start_composition();
        e.update_composition("discard");
        e.cancel_composition();
        assert_eq!(e.value(), "xé");
    }

    #[test]
    fn set_caret_clamps_character_index_and_clears_selection() {
        let mut edit = TextEdit::new("aé🙂");
        edit.select_all();
        edit.set_caret(2);
        assert_eq!(edit.cursor(), 2);
        assert_eq!(edit.selection_range(), None);
        edit.set_caret(99);
        assert_eq!(edit.cursor(), 3);
    }

    #[test]
    fn navigation_selection_deletion_and_single_line() {
        let mut e = TextEdit::new("abcd");
        e.move_home(false);
        e.backspace();
        assert_eq!(e.value(), "abcd");
        e.move_right(false);
        e.delete_forward();
        assert_eq!(e.value(), "acd");
        e.move_end(false);
        e.delete_forward();
        assert_eq!(e.value(), "acd");
        e.move_home(false);
        e.move_right(true);
        e.move_right(true);
        assert_eq!(e.selection_range(), Some((0, 2)));
        e.insert("XY");
        assert_eq!(e.value(), "XYd");
        e.single_line = true;
        assert!(!e.handle_event(&key("enter", false, false)));
        assert!(e.handle_event(&key("space", false, false)));
        assert_eq!(e.value(), "XY d");
    }
}
