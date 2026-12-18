use crate::models::{default_exercises, Exercise, WorkoutSession};

const EXERCISES_KEY: &str = "gymtrack_exercises_v1";
const SESSIONS_KEY: &str = "gymtrack_sessions_v1";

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