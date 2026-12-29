//! Persistent note model and JSON file store.

use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// One user-authored note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// Stable store-local identity.
    pub id: u64,
    /// Note title.
    pub title: String,
    /// Note body.
    pub body: String,
}

#[derive(Serialize, Deserialize)]
struct FileData {
    notes: Vec<Note>,
}

/// In-memory notes and optional persistence destination.
#[derive(Debug, Clone)]
pub struct NoteStore {
    /// All notes in display order.
    pub notes: Vec<Note>,
    /// Currently selected note id.
    pub selected: Option<u64>,
    next_id: u64,
    path: Option<PathBuf>,
    /// Most recent load or save failure, retained for the status line.
    pub last_error: Option<String>,
}

impl NoteStore {
    /// Creates an empty store that persists to `path` when saved.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            notes: Vec::new(),
            selected: None,
            next_id: 1,
            path: Some(path.into()),
            last_error: None,
        }
    }
    /// Loads a store. Missing files are empty; malformed files are preserved and reported.
    pub fn load(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        match fs::read(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::new(path),
            Err(error) => {
                let mut s = Self::new(path);
                s.last_error = Some(error.to_string());
                s
            }
            Ok(bytes) => match serde_json::from_slice::<FileData>(&bytes) {
                Ok(data) => {
                    let next_id = data
                        .notes
                        .iter()
                        .map(|n| n.id)
                        .max()
                        .unwrap_or(0)
                        .saturating_add(1);
                    let selected = data.notes.first().map(|n| n.id);
                    Self {
                        notes: data.notes,
                        selected,
                        next_id,
                        path: Some(path),
                        last_error: None,
                    }
                }
                Err(error) => {
                    let mut s = Self::new(path);
                    s.last_error = Some(format!("invalid notes JSON: {error}"));
                    s
                }
            },
        }
    }
    /// Saves through a same-directory temporary file and atomic rename.
    pub fn save(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let data = serde_json::to_vec_pretty(&FileData {
            notes: self.notes.clone(),
        })
        .map_err(io::Error::other)?;
        let temp = temp_path(path);
        let result = (|| {
            fs::write(&temp, data)?;
            fs::rename(&temp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result
    }
    /// Adds and selects a note, returning its id.
    pub fn add(&mut self, title: impl Into<String>) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.notes.push(Note {
            id,
            title: title.into(),
            body: String::new(),
        });
        self.selected = Some(id);
        id
    }
    /// Selects an existing note.
    pub fn select(&mut self, id: u64) {
        if self.notes.iter().any(|note| note.id == id) {
            self.selected = Some(id);
        }
    }
    /// Returns the selected note.
    pub fn selected_note(&self) -> Option<&Note> {
        self.notes
            .iter()
            .find(|note| Some(note.id) == self.selected)
    }
    /// Returns the selected note mutably.
    pub fn selected_note_mut(&mut self) -> Option<&mut Note> {
        self.notes
            .iter_mut()
            .find(|note| Some(note.id) == self.selected)
    }
    /// Updates a title by id.
    pub fn set_title(&mut self, id: u64, value: &str) {
        if let Some(note) = self.notes.iter_mut().find(|n| n.id == id) {
            note.title = value.into();
        }
    }
    /// Updates a body by id.
    pub fn set_body(&mut self, id: u64, value: &str) {
        if let Some(note) = self.notes.iter_mut().find(|n| n.id == id) {
            note.body = value.into();
        }
    }
    /// Deletes a note and selects the nearest remaining entry when needed.
    pub fn delete(&mut self, id: u64) -> Option<Note> {
        let index = self.notes.iter().position(|n| n.id == id)?;
        let removed = self.notes.remove(index);
        if self.selected == Some(id) {
            self.selected = self
                .notes
                .get(index.min(self.notes.len().saturating_sub(1)))
                .map(|n| n.id);
        }
        Some(removed)
    }
    /// Filters titles and bodies case-insensitively.
    pub fn filtered(&self, query: &str) -> Vec<&Note> {
        let q = query.to_lowercase();
        self.notes
            .iter()
            .filter(|n| n.title.to_lowercase().contains(&q) || n.body.to_lowercase().contains(&q))
            .collect()
    }
    /// Returns the number of notes.
    pub fn len(&self) -> usize {
        self.notes.len()
    }
    /// Returns whether there are no notes.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }
}

fn temp_path(path: &Path) -> PathBuf {
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{tick}.tmp"))
}
