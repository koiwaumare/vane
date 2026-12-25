use std::fs;
use std::path::Path;

use crate::model::AppStateSnapshot;

pub const STATE_VERSION: u32 = 3;

#[derive(Debug)]
pub struct LoadOutcome {
    pub state: AppStateSnapshot,
    pub notice: Option<String>,
    pub is_error: bool,
}

pub fn save_state_atomic(path: &Path, state: &AppStateSnapshot) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create state dir: {e}"))?;
        }
    }

    let mut sanitized = state.clone();
    let private_ids: std::collections::BTreeSet<u64> = sanitized
        .tabs
        .iter()
        .filter(|t| t.is_private)
        .map(|t| t.id)
        .collect();
    if !private_ids.is_empty() {
        sanitized.tabs.retain(|t| !t.is_private);
        for t in &mut sanitized.tabs {
            if t.split_partner.is_some_and(|p| private_ids.contains(&p)) {
                t.split_partner = None;
            }
        }
        if sanitized.tabs.is_empty() {
            let fallback_id = sanitized.next_tab_id.max(1);
            sanitized.next_tab_id = fallback_id + 1;
            sanitized
                .tabs
                .push(crate::model::Tab::new(fallback_id, "vane://newtab".to_string()));
            sanitized.active_tab_id = fallback_id;
        } else if private_ids.contains(&sanitized.active_tab_id) {
            sanitized.active_tab_id = sanitized.tabs[0].id;
        }
        if sanitized
            .split_view
            .secondary_tab_id
            .is_some_and(|id| private_ids.contains(&id))
        {
            sanitized.split_view.enabled = false;
            sanitized.split_view.secondary_tab_id = None;
            sanitized.split_view.focused_pane = crate::model::PaneFocus::Primary;
        }
    }

    let tmp = path.with_extension("json.tmp");
    let bak = path.with_extension("json.bak");
    let encoded = serde_json::to_string_pretty(&sanitized)
        .map_err(|e| format!("Failed to serialize state: {e}"))?;

    fs::write(&tmp, encoded).map_err(|e| format!("Failed to write temp state: {e}"))?;
    if path.exists() {
        let _ = fs::copy(path, &bak);
        if cfg!(windows) {
            let _ = fs::remove_file(path);
        }
    }
    fs::rename(&tmp, path).map_err(|e| format!("Failed to replace state file: {e}"))?;
    Ok(())
}

pub fn load_state(path: &Path) -> LoadOutcome {
    let bak = path.with_extension("json.bak");
    if !path.exists() && !bak.exists() {
        return LoadOutcome {
            state: AppStateSnapshot::default(),
            notice: None,
            is_error: false,
        };
    }

    if path.exists() {
        match read_and_validate(path) {
            Ok(outcome) => return outcome,
            Err((msg, true)) => {
                return LoadOutcome {
                    state: AppStateSnapshot::default(),
                    notice: Some(msg),
                    is_error: true,
                };
            }
            Err((_, false)) => {}
        }
    }

    if bak.exists() {
        if let Ok(mut outcome) = read_and_validate(&bak) {
            outcome.notice = Some(
                "Primary state file was corrupted. Restored from backup copy.".to_string(),
            );
            outcome.is_error = false;
            return outcome;
        }
    }

    LoadOutcome {
        state: AppStateSnapshot::default(),
        notice: Some("Saved state could not be read. Opened fresh Vane session.".to_string()),
        is_error: true,
    }
}

fn read_and_validate(path: &Path) -> Result<LoadOutcome, (String, bool)> {
    let raw = fs::read_to_string(path).map_err(|e| (format!("Read error: {e}"), false))?;
    let val: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| (format!("Invalid JSON: {e}"), false))?;
    let version = val.get("version").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if version > STATE_VERSION {
        return Err((
            format!("State version {version} is newer than supported v{STATE_VERSION}."),
            true,
        ));
    }
    if version < STATE_VERSION {
        return Ok(LoadOutcome {
            state: AppStateSnapshot::default(),
            notice: Some(format!(
                "Upgraded session state from v{version} to Vane Engine v{STATE_VERSION}."
            )),
            is_error: false,
        });
    }
    let snapshot: AppStateSnapshot =
        serde_json::from_value(val).map_err(|e| (format!("Schema mismatch: {e}"), false))?;
    Ok(LoadOutcome {
        state: snapshot,
        notice: None,
        is_error: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_save_backup_recovery_migration_and_version_guard() {
        let dir = std::env::temp_dir().join(format!("vane_store_v3_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("vane_state.json");

        let s1 = AppStateSnapshot::default();
        save_state_atomic(&path, &s1).unwrap();

        let mut s2 = s1.clone();
        s2.tabs[0].url = "https://www.rust-lang.org/".to_string();
        save_state_atomic(&path, &s2).unwrap();

        fs::write(&path, "{bad json").unwrap();
        let recovered = load_state(&path);
        assert!(recovered.notice.is_some());
        assert!(!recovered.is_error);
        assert_eq!(recovered.state.tabs[0].url, "vane://newtab");

        fs::write(&path, r#"{"version": 2}"#).unwrap();
        let migrated = load_state(&path);
        assert!(!migrated.is_error);
        assert_eq!(migrated.state.version, STATE_VERSION);

        fs::write(&path, r#"{"version": 99}"#).unwrap();
        let refused = load_state(&path);
        assert!(refused.is_error);
        assert!(refused.notice.unwrap().contains("99"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn strips_private_tabs_on_save() {
        let dir = std::env::temp_dir().join(format!("vane_store_priv_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("vane_state.json");

        let mut s = AppStateSnapshot::default();
        s.tabs.push(crate::model::Tab::new_private(
            2,
            "https://private.example".to_string(),
        ));
        s.active_tab_id = 2;
        s.next_tab_id = 3;
        s.split_view.enabled = true;
        s.split_view.secondary_tab_id = Some(2);
        save_state_atomic(&path, &s).unwrap();

        let loaded = load_state(&path);
        assert_eq!(loaded.state.tabs.len(), 1);
        assert!(!loaded.state.tabs[0].is_private);
        assert_eq!(loaded.state.active_tab_id, 1);
        assert!(!loaded.state.split_view.enabled);
        let _ = fs::remove_dir_all(&dir);
    }
}
