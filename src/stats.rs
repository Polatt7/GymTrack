use crate::models::{Exercise, MuscleGroup, WorkoutSession};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MuscleStats {
    pub sets_count: usize,
    pub sessions_count: usize,
    pub total_volume_kg: f32,
    pub max_weight_kg: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExerciseStats {
    pub sets_count: usize,
    pub max_weight_kg: f32,
    pub last_set: Option<(String, u32, f32)>, // (date, reps, weight_kg)
}

pub fn compute_muscle_stats(
    group: MuscleGroup,
    exercises: &[Exercise],
    sessions: &[WorkoutSession],
) -> MuscleStats {
    let mut stats = MuscleStats::default();

    for session in sessions {
        let mut hit_in_session = false;

        for set in &session.sets {
            let matches_group = exercises
                .iter()
                .find(|e| e.id == set.exercise_id)
                .map(|e| e.muscle_group == group)
                .unwrap_or(false);

            if matches_group {
                hit_in_session = true;
                stats.sets_count += 1;
                stats.total_volume_kg += set.reps as f32 * set.weight_kg;
                if set.weight_kg > stats.max_weight_kg {
                    stats.max_weight_kg = set.weight_kg;
                }
            }
        }

        if hit_in_session {
            stats.sessions_count += 1;
        }
    }

    stats
}

pub fn compute_exercise_stats(
    exercise_id: u32,
    sessions: &[WorkoutSession],
) -> ExerciseStats {
    let mut stats = ExerciseStats::default();
    let mut latest_key: Option<(&str, u32, u32)> = None;

    for session in sessions {
        for set in &session.sets {
            if set.exercise_id == exercise_id {
                stats.sets_count += 1;
                if set.weight_kg > stats.max_weight_kg {
                    stats.max_weight_kg = set.weight_kg;
                }

                let key = (session.date.as_str(), session.id, set.id);
                if latest_key.map(|k| key > k).unwrap_or(true) {
                    latest_key = Some(key);
                    stats.last_set = Some((session.date.clone(), set.reps, set.weight_kg));
                }
            }
        }
    }

    stats
}