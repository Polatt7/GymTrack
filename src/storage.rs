use serde::{Deserialize, Serialize};

use crate::models::{default_exercises, Exercise, WorkoutSession};

const EXERCISES_KEY: &str = "gymtrack_exercises_v1";
const SESSIONS_KEY: &str = "gymtrack_sessions_v1";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GymTrackBackup {
    pub version: u32,
    pub exercises: Vec<Exercise>,
    pub sessions: Vec<WorkoutSession>,
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load_exercises() -> Vec<Exercise> {
    let Some(storage) = local_storage() else {
        return default_exercises();
    };

    match storage.get_item(EXERCISES_KEY) {
        Ok(Some(json)) => serde_json::from_str(&json).unwrap_or_else(|_| default_exercises()),
        _ => default_exercises(),
    }
}

pub fn save_exercises(exercises: &[Exercise]) {
    let Some(storage) = local_storage() else {
        return;
    };

    if let Ok(json) = serde_json::to_string(exercises) {
        let _ = storage.set_item(EXERCISES_KEY, &json);
    }
}

pub fn load_sessions() -> Vec<WorkoutSession> {
    let Some(storage) = local_storage() else {
        return Vec::new();
    };

    match storage.get_item(SESSIONS_KEY) {
        Ok(Some(json)) => serde_json::from_str(&json).unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub fn save_sessions(sessions: &[WorkoutSession]) {
    let Some(storage) = local_storage() else {
        return;
    };

    if let Ok(json) = serde_json::to_string(sessions) {
        let _ = storage.set_item(SESSIONS_KEY, &json);
    }
}

pub fn export_backup_json(exercises: &[Exercise], sessions: &[WorkoutSession]) -> String {
    let backup = GymTrackBackup {
        version: 1,
        exercises: exercises.to_vec(),
        sessions: sessions.to_vec(),
    };
    serde_json::to_string_pretty(&backup).unwrap_or_default()
}

pub fn backup_data_url(json: &str) -> String {
    let mut encoded = String::with_capacity(json.len() + 36);
    encoded.push_str("data:application/json;charset=utf-8,");
    for byte in json.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

pub fn import_backup_json(raw: &str) -> Result<GymTrackBackup, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(String::from("Colle d'abord le contenu JSON de ta sauvegarde."));
    }

    let backup: GymTrackBackup = serde_json::from_str(trimmed)
        .map_err(|_| String::from("Format JSON invalide. Vérifie que tu as copié tout le fichier."))?;

    if backup.exercises.is_empty() {
        return Err(String::from("La sauvegarde ne contient aucun exercice."));
    }

    Ok(backup)
}