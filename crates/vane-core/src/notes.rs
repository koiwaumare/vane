use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::model::now_secs;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteFolder {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteItem {
    pub id: String,
    pub folder_id: String,
    pub title: String,
    pub body_html: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub created_secs: u64,
    #[serde(default)]
    pub updated_secs: u64,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotesStore {
    #[serde(default)]
    pub folders: Vec<NoteFolder>,
    #[serde(default)]
    pub notes: Vec<NoteItem>,
}

impl Default for NotesStore {
    fn default() -> Self {
        let ts = now_secs();
        Self {
            folders: vec![
                NoteFolder {
                    id: "quick".to_string(),
                    name: "Quick Notes".to_string(),
                },
                NoteFolder {
                    id: "clips".to_string(),
                    name: "Web Clips".to_string(),
                },
                NoteFolder {
                    id: "personal".to_string(),
                    name: "Personal".to_string(),
                },
            ],
            notes: vec![NoteItem {
                id: "welcome".to_string(),
                folder_id: "quick".to_string(),
                title: "Welcome to Vane Notes".to_string(),
                body_html: "<h2>Welcome to Vane Notes</h2><p>A calm, fast note-taker built right into Vane with instant auto-save on your device.</p><ul><li>Use the <b>Checklist</b> button to track tasks</li><li>Tap <b>Aa</b> for Title, Heading, Body, Mono, Bold, Italic &amp; lists</li><li>Right-click any webpage to <b>Clip to Vane Notes</b></li><li>Export any note to Markdown (<code>.md</code>) anytime</li></ul>".to_string(),
                pinned: true,
                created_secs: ts,
                updated_secs: ts,
                source_url: String::new(),
                deleted: false,
            }],
        }
    }
}

pub fn load_notes(path: &Path) -> NotesStore {
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => return NotesStore::default(),
    };
    serde_json::from_str::<NotesStore>(&raw).unwrap_or_default()
}

pub fn save_notes_atomic(path: &Path, store: &NotesStore) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create notes directory: {e}"))?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| format!("Failed to serialize notes: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("Failed to write temp notes file: {e}"))?;
    if path.exists() {
        let bak = path.with_extension("json.bak");
        let _ = fs::copy(path, &bak);
    }
    fs::rename(&tmp, path).map_err(|e| format!("Failed to commit notes file: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_round_trip_and_atomic_save() {
        let dir = std::env::temp_dir().join(format!("vane_notes_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("vane_notes.json");

        let mut store = NotesStore::default();
        store.notes.push(NoteItem {
            id: "n2".to_string(),
            folder_id: "clips".to_string(),
            title: "Rust FFT".to_string(),
            body_html: "<p>Spectrum notes</p>".to_string(),
            pinned: false,
            created_secs: 100,
            updated_secs: 200,
            source_url: "https://www.rust-lang.org/".to_string(),
            deleted: false,
        });
        save_notes_atomic(&path, &store).unwrap();
        let loaded = load_notes(&path);
        assert_eq!(loaded.folders.len(), 3);
        assert_eq!(loaded.notes.len(), 2);
        assert_eq!(loaded.notes[1].title, "Rust FFT");
        assert_eq!(loaded.notes[1].source_url, "https://www.rust-lang.org/");
        let _ = fs::remove_dir_all(&dir);
    }
}
