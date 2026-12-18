mod components;
mod models;
mod storage;

use dioxus::prelude::*;

use crate::components::body_map::BodyMap;
use crate::models::{Exercise, MuscleGroup, Page};
use crate::storage::{load_exercises, load_sessions, save_exercises, save_sessions};

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut current_page = use_signal(|| Page::Dashboard);
    let mut selected_muscle = use_signal(|| MuscleGroup::Pectoraux);
    let mut exercise_filter = use_signal(|| Option::<MuscleGroup>::None);

    let mut search_query = use_signal(String::new);
    let mut new_exercise_name = use_signal(String::new);
    let mut new_exercise_group = use_signal(|| MuscleGroup::Pectoraux);

    let mut exercises = use_signal(load_exercises);
    let sessions = use_signal(load_sessions);

    // Sauvegarde automatique dans le navigateur à chaque modification.
    use_effect(move || {
        save_exercises(&exercises.read());
    });

    use_effect(move || {
        save_sessions(&sessions.read());
    });

    let active_page = current_page();
    let selected = selected_muscle();
    let current_filter = exercise_filter();
    let all_exercises = exercises();
    let query_lower = search_query().trim().to_lowercase();

    let filtered_exercises: Vec<Exercise> = all_exercises
        .iter()
        .filter(|e| {
            let matches_group = current_filter.is_none() || current_filter == Some(e.muscle_group);
            let matches_search =
                query_lower.is_empty() || e.name.to_lowercase().contains(&query_lower);
            matches_group && matches_search
        })
        .cloned()
        .collect();

    let nav_class = |page: Page| {
        if active_page == page {
            "nav-item active"
        } else {
            "nav-item"
        }
    };

    rsx! {
        document::Link {
            rel: "stylesheet",
            href: MAIN_CSS,
        }

        main {
            id: "main",

            header {
                class: "app-header",
                div {
                    class: "brand",
                    onclick: move |_| current_page.set(Page::Dashboard),
                    h1 { "GYMTRACK" }
                    p { "Ton entraînement. Tes données. Ta progression." }
                }

                nav {
                    class: "app-nav",
                    button {
                        class: nav_class(Page::Dashboard),
                        onclick: move |_| current_page.set(Page::Dashboard),
                        "Tableau de bord"
                    }
                    button {
                        class: nav_class(Page::Exercices),
                        onclick: move |_| current_page.set(Page::Exercices),
                        "Exercices"
                    }
                    button {
                        class: nav_class(Page::Seances),
                        onclick: move |_| current_page.set(Page::Seances),
                        "Séances"
                    }
                    button {
                        class: nav_class(Page::Historique),
                        onclick: move |_| current_page.set(Page::Historique),
                        "Historique"
                    }
                }

                div {
                    class: "profile",
                    "MP"
                }
            }

            section {
                class: "dashboard",

                match active_page {
                    Page::Dashboard => rsx! {
                        div {
                            class: "anatomy-card",

                            div {
                                class: "section-heading",
                                div {
                                    h2 { "Carte musculaire" }
                                    p {
                                        "Clique sur un muscle ou sélectionne un groupe pour consulter ses informations."
                                    }
                                }
                                span { "VUE DU CORPS" }
                            }

                            div {
                                class: "anatomy-content",

                                div {
                                    class: "anatomy-left",

                                    BodyMap {
                                        selected,
                                        on_select: move |group| selected_muscle.set(group),
                                    }

                                    div {
                                        class: "muscle-selector",
                                        p { "GROUPES MUSCULAIRES" }

                                        div {
                                            class: "muscle-options",

                                            for group in MuscleGroup::ALL {
                                                button {
                                                    key: "{group.label()}",
                                                    class: if selected == group {
                                                        "muscle-choice active"
                                                    } else {
                                                        "muscle-choice"
                                                    },
                                                    onclick: move |_| {
                                                        selected_muscle.set(group);
                                                    },
                                                    "{group.label()}"
                                                }
                                            }
                                        }

                                        p {
                                            class: "anatomy-hint",
                                            "Clique directement sur une zone du corps ou sur un bouton ci-dessus."
                                        }
                                    }
                                }

                                aside {
                                    class: "muscle-card",

                                    div {
                                        class: "muscle-icon",
                                        "✦"
                                    }

                                    p {
                                        class: "eyebrow",
                                        "GROUPE MUSCULAIRE"
                                    }

                                    h3 { "{selected.label()}" }

                                    div {
                                        class: "progression",
                                        p { "Progression" }
                                        strong { "{selected.demo_progression()}" }
                                        p {
                                            class: "data-note",
                                            "Valeur de démonstration — à relier à tes séances enregistrées."
                                        }
                                    }

                                    div {
                                        class: "exercise-list",
                                        p { "EXERCICES ASSOCIÉS" }
                                        ul {
                                            for exo in all_exercises.iter().filter(|e| e.muscle_group == selected) {
                                                li { key: "{exo.id}", "{exo.name}" }
                                            }
                                        }
                                    }

                                    button {
                                        class: "btn btn-accent",
                                        onclick: move |_| {
                                            exercise_filter.set(Some(selected));
                                            current_page.set(Page::Exercices);
                                        },
                                        "Voir les exercices"
                                    }
                                }
                            }
                        }
                    },

                    Page::Exercices => rsx! {
                        div {
                            class: "anatomy-card",

                            div {
                                class: "section-heading",
                                div {
                                    h2 { "Bibliothèque d'exercices" }
                                    p { "Ajoute tes exercices, recherche par nom ou filtre par groupe musculaire." }
                                }
                                button {
                                    class: "btn-secondary",
                                    onclick: move |_| current_page.set(Page::Dashboard),
                                    "← Retour à la carte"
                                }
                            }

                            // Formulaire d'ajout d'exercice
                            form {
                                class: "exercise-form",
                                onsubmit: move |evt| {
                                    evt.prevent_default();
                                    let trimmed = new_exercise_name().trim().to_string();
                                    if !trimmed.is_empty() {
                                        let next_id = exercises
                                            .read()
                                            .iter()
                                            .map(|e| e.id)
                                            .max()
                                            .unwrap_or(0)
                                            + 1;
                                        exercises.write().push(Exercise {
                                            id: next_id,
                                            name: trimmed,
                                            muscle_group: new_exercise_group(),
                                        });
                                        new_exercise_name.set(String::new());
                                    }
                                },
                                input {
                                    class: "form-input",
                                    r#type: "text",
                                    placeholder: "Nom du nouvel exercice (ex: Développé haltères)",
                                    value: "{new_exercise_name}",
                                    oninput: move |evt| new_exercise_name.set(evt.value()),
                                }
                                select {
                                    class: "form-select",
                                    value: "{new_exercise_group().label()}",
                                    onchange: move |evt| {
                                        if let Some(group) = MuscleGroup::ALL
                                            .iter()
                                            .copied()
                                            .find(|g| g.label() == evt.value())
                                        {
                                            new_exercise_group.set(group);
                                        }
                                    },
                                    for group in MuscleGroup::ALL {
                                        option {
                                            key: "opt-{group.label()}",
                                            value: "{group.label()}",
                                            "{group.label()}"
                                        }
                                    }
                                }
                                button {
                                    class: "btn btn-inline",
                                    r#type: "submit",
                                    "+ Ajouter"
                                }
                            }

                            // Barre de recherche
                            div {
                                class: "search-bar",
                                input {
                                    class: "form-input",
                                    r#type: "search",
                                    placeholder: "Rechercher un exercice...",
                                    value: "{search_query}",
                                    oninput: move |evt| search_query.set(evt.value()),
                                }
                            }

                            // Filtres par groupe musculaire
                            div {
                                class: "filter-bar",
                                button {
                                    class: if current_filter.is_none() {
                                        "muscle-choice active"
                                    } else {
                                        "muscle-choice"
                                    },
                                    onclick: move |_| exercise_filter.set(None),
                                    "Tous"
                                }
                                for group in MuscleGroup::ALL {
                                    button {
                                        key: "filter-{group.label()}",
                                        class: if current_filter == Some(group) {
                                            "muscle-choice active"
                                        } else {
                                            "muscle-choice"
                                        },
                                        onclick: move |_| exercise_filter.set(Some(group)),
                                        "{group.label()}"
                                    }
                                }
                            }

                            // Grille des exercices
                            if filtered_exercises.is_empty() {
                                p {
                                    class: "empty-search",
                                    "Aucun exercice ne correspond à ta recherche."
                                }
                            } else {
                                div {
                                    class: "exercises-grid",
                                    for exo in filtered_exercises {
                                        div {
                                            key: "{exo.id}",
                                            class: "exercise-item-card",
                                            div {
                                                class: "exercise-card-top",
                                                span {
                                                    class: "eyebrow",
                                                    "{exo.muscle_group.label()}"
                                                }
                                                button {
                                                    class: "btn-delete",
                                                    title: "Supprimer cet exercice",
                                                    onclick: move |_| {
                                                        exercises.write().retain(|e| e.id != exo.id);
                                                    },
                                                    "×"
                                                }
                                            }
                                            h3 { "{exo.name}" }
                                            p {
                                                class: "data-note",
                                                "Aucune série enregistrée pour le moment."
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },

                    Page::Seances => rsx! {
                        div {
                            class: "anatomy-card empty-page",
                            span { class: "eyebrow", "PROCHAINE ÉTAPE" }
                            h2 { "Enregistrement des séances" }
                            p { "Tu pourras bientôt démarrer une séance, saisir tes séries, répétitions et charges ici." }
                            button {
                                class: "btn-secondary",
                                onclick: move |_| current_page.set(Page::Dashboard),
                                "← Retour au tableau de bord"
                            }
                        }
                    },

                    Page::Historique => rsx! {
                        div {
                            class: "anatomy-card empty-page",
                            span { class: "eyebrow", "PROCHAINE ÉTAPE" }
                            h2 { "Historique & calendrier" }
                            p { "Tes séances passées apparaîtront ici par date dès que la base de données sera branchée." }
                            button {
                                class: "btn-secondary",
                                onclick: move |_| current_page.set(Page::Dashboard),
                                "← Retour au tableau de bord"
                            }
                        }
                    },
                }
            }
        }
    }
}