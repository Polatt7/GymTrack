use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    Exercices,
    Seances,
    Historique,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MuscleGroup {
    Pectoraux,
    Epaules,
    Biceps,
    Triceps,
    Abdominaux,
    Dos,
    Fessiers,
    Quadriceps,
    IschioJambiers,
    Mollets,
}

impl MuscleGroup {
    pub const ALL: [MuscleGroup; 10] = [
        MuscleGroup::Pectoraux,
        MuscleGroup::Epaules,
        MuscleGroup::Biceps,
        MuscleGroup::Triceps,
        MuscleGroup::Abdominaux,
        MuscleGroup::Dos,
        MuscleGroup::Fessiers,
        MuscleGroup::Quadriceps,
        MuscleGroup::IschioJambiers,
        MuscleGroup::Mollets,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MuscleGroup::Pectoraux => "Pectoraux",
            MuscleGroup::Epaules => "Épaules",
            MuscleGroup::Biceps => "Biceps",
            MuscleGroup::Triceps => "Triceps",
            MuscleGroup::Abdominaux => "Abdominaux",
            MuscleGroup::Dos => "Dos",
            MuscleGroup::Fessiers => "Fessiers",
            MuscleGroup::Quadriceps => "Quadriceps",
            MuscleGroup::IschioJambiers => "Ischio-jambiers",
            MuscleGroup::Mollets => "Mollets",
        }
    }

    pub fn demo_progression(self) -> &'static str {
        match self {
            MuscleGroup::Pectoraux => "+4,0 kg",
            MuscleGroup::Epaules => "+6,5 kg",
            MuscleGroup::Biceps => "+2,5 kg",
            MuscleGroup::Triceps => "+3,5 kg",
            MuscleGroup::Abdominaux => "+2,0 kg",
            MuscleGroup::Dos => "+5,0 kg",
            MuscleGroup::Fessiers => "+8,0 kg",
            MuscleGroup::Quadriceps => "+7,5 kg",
            MuscleGroup::IschioJambiers => "+3,0 kg",
            MuscleGroup::Mollets => "+5,0 kg",
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Exercise {
    pub id: u32,
    pub name: String,
    pub muscle_group: MuscleGroup,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct WorkoutSet {
    pub id: u32,
    pub exercise_id: u32,
    pub reps: u32,
    pub weight_kg: f32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct WorkoutSession {
    pub id: u32,
    pub date: String, // Format ISO : "YYYY-MM-DD"
    pub title: String,
    pub sets: Vec<WorkoutSet>,
}

/// Liste d'exercices par défaut au démarrage.
pub fn default_exercises() -> Vec<Exercise> {
    let raw: &[(&str, MuscleGroup)] = &[
        ("Développé couché", MuscleGroup::Pectoraux),
        ("Développé incliné", MuscleGroup::Pectoraux),
        ("Écartés poulie", MuscleGroup::Pectoraux),
        ("Développé militaire", MuscleGroup::Epaules),
        ("Élévations latérales", MuscleGroup::Epaules),
        ("Oiseau", MuscleGroup::Epaules),
        ("Curl barre", MuscleGroup::Biceps),
        ("Curl incliné", MuscleGroup::Biceps),
        ("Curl marteau", MuscleGroup::Biceps),
        ("Extensions poulie haute", MuscleGroup::Triceps),
        ("Barre au front", MuscleGroup::Triceps),
        ("Dips", MuscleGroup::Triceps),
        ("Crunch poulie haute", MuscleGroup::Abdominaux),
        ("Relevé de jambes", MuscleGroup::Abdominaux),
        ("Gainage lesté", MuscleGroup::Abdominaux),
        ("Tractions", MuscleGroup::Dos),
        ("Rowing barre", MuscleGroup::Dos),
        ("Tirage vertical", MuscleGroup::Dos),
        ("Hip thrust", MuscleGroup::Fessiers),
        ("Fentes bulgares", MuscleGroup::Fessiers),
        ("Soulevé de terre roumain", MuscleGroup::Fessiers),
        ("Squat", MuscleGroup::Quadriceps),
        ("Presse à cuisses", MuscleGroup::Quadriceps),
        ("Leg extension", MuscleGroup::Quadriceps),
        ("Leg curl assis", MuscleGroup::IschioJambiers),
        ("Leg curl allongé", MuscleGroup::IschioJambiers),
        ("Nordic curl", MuscleGroup::IschioJambiers),
        ("Mollets debout", MuscleGroup::Mollets),
        ("Mollets assis", MuscleGroup::Mollets),
        ("Presse à mollets", MuscleGroup::Mollets),
    ];

    raw.iter()
        .enumerate()
        .map(|(idx, (name, group))| Exercise {
            id: (idx + 1) as u32,
            name: (*name).to_string(),
            muscle_group: *group,
        })
        .collect()
}