mod components;
mod models;
mod stats;
mod storage;

use dioxus::prelude::*;

use crate::components::body_map::BodyMap;
use crate::models::{Exercise, MuscleGroup, Page, WorkoutSession, WorkoutSet};
use crate::stats::{compute_exercise_stats, compute_muscle_stats};
use crate::storage::{
    backup_data_url, export_backup_json, import_backup_json, load_exercises, load_sessions,
    save_exercises, save_sessions,
};

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut current_page = use_signal(|| Page::Dashboard);
    let mut selected_muscle = use_signal(|| MuscleGroup::Pectoraux);
    let mut exercise_filter = use_signal(|| Option::<MuscleGroup>::None);

    // État page Exercices
    let mut search_query = use_signal(String::new);
    let mut new_exercise_name = use_signal(String::new);
    let mut new_exercise_group = use_signal(|| MuscleGroup::Pectoraux);

    // État page Séances (brouillon en cours)
    let mut session_title = use_signal(|| String::from("Séance du jour"));
    let mut session_date = use_signal(|| String::from("2026-12-18"));
    let mut selected_exo_id = use_signal(|| 1u32);
    let mut input_reps = use_signal(|| String::from("10"));
    let mut input_weight = use_signal(|| String::from("60"));
    let mut draft_sets = use_signal(Vec::<WorkoutSet>::new);
    let mut session_feedback = use_signal(String::new);

    // État page Historique & Sauvegarde
    let mut history_date_filter = use_signal(String::new);
    let mut expanded_session_id = use_signal(|| Option::<u32>::None);
    let mut import_json_input = use_signal(String::new);
    let mut backup_feedback = use_signal(|| Option::<(bool, String)>::None);

    // Données persistantes
    let mut exercises = use_signal(load_exercises);
    let mut sessions = use_signal(load_sessions);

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
    let all_sessions = sessions();
    let current_draft_sets = draft_sets();
    let total_sessions = all_sessions.len();
    let query_lower = search_query().trim().to_lowercase();

    let muscle_stats = compute_muscle_stats(selected, &all_exercises, &all_sessions);

    let effective_exo_id = if all_exercises.iter().any(|e| e.id == selected_exo_id()) {
        selected_exo_id()
    } else {
        all_exercises.first().map(|e| e.id).unwrap_or(0)
    };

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

    let date_filter = history_date_filter();
    let mut visible_sessions: Vec<WorkoutSession> = all_sessions
        .iter()
        .filter(|s| date_filter.is_empty() || s.date == date_filter)
        .cloned()
        .collect();
    visible_sessions.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));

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
                                        p { "Volume total travaillé" }
                                        if muscle_stats.sets_count == 0 {
                                            strong { "0 kg" }
                                            p {
                                                class: "data-note",
                                                "Aucune série enregistrée pour ce groupe."
                                            }
                                        } else {
                                            strong { "{muscle_stats.total_volume_kg:.0} kg" }
                                            p {
                                                class: "data-note",
                                                "{muscle_stats.sets_count} série(s) sur {muscle_stats.sessions_count} séance(s) • Record : {muscle_stats.max_weight_kg} kg"
                                            }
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
                                        {
                                            let exo_stats = compute_exercise_stats(exo.id, &all_sessions);
                                            rsx! {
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
                                                    if exo_stats.sets_count == 0 {
                                                        p {
                                                            class: "data-note",
                                                            "Aucune série enregistrée pour le moment."
                                                        }
                                                    } else {
                                                        p {
                                                            class: "exercise-stat-line",
                                                            "Record : "
                                                            strong { "{exo_stats.max_weight_kg} kg" }
                                                            " • {exo_stats.sets_count} série(s)"
                                                        }
                                                        if let Some((last_date, reps, weight)) = exo_stats.last_set {
                                                            p {
                                                                class: "data-note",
                                                                "Dernière : {reps} reps × {weight} kg ({last_date})"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },

                    Page::Seances => rsx! {
                        div {
                            class: "anatomy-card",

                            div {
                                class: "section-heading",
                                div {
                                    h2 { "Nouvelle séance" }
                                    p { "Ajoute tes séries au fil de l'entraînement puis enregistre la séance." }
                                }
                                span { "{total_sessions} SÉANCE(S) ENREGISTRÉE(S)" }
                            }

                            // Infos de la séance (titre + date)
                            div {
                                class: "session-meta",
                                div {
                                    class: "field-group",
                                    label { class: "field-label", "TITRE DE LA SÉANCE" }
                                    input {
                                        class: "form-input",
                                        r#type: "text",
                                        placeholder: "Ex: Push, Haut du corps, Jambes...",
                                        value: "{session_title}",
                                        oninput: move |evt| session_title.set(evt.value()),
                                    }
                                }
                                div {
                                    class: "field-group",
                                    label { class: "field-label", "DATE" }
                                    input {
                                        class: "form-input",
                                        r#type: "date",
                                        value: "{session_date}",
                                        oninput: move |evt| session_date.set(evt.value()),
                                    }
                                }
                            }

                            // Formulaire d'ajout d'une série
                            form {
                                class: "set-form",
                                onsubmit: move |evt| {
                                    evt.prevent_default();
                                    let reps = input_reps().trim().parse::<u32>().unwrap_or(0);
                                    let weight = input_weight()
                                        .trim()
                                        .replace(',', ".")
                                        .parse::<f32>()
                                        .unwrap_or(-1.0);

                                    if effective_exo_id > 0 && reps > 0 && weight >= 0.0 {
                                        let next_set_id = draft_sets
                                            .read()
                                            .iter()
                                            .map(|s| s.id)
                                            .max()
                                            .unwrap_or(0)
                                            + 1;
                                        draft_sets.write().push(WorkoutSet {
                                            id: next_set_id,
                                            exercise_id: effective_exo_id,
                                            reps,
                                            weight_kg: weight,
                                        });
                                        session_feedback.set(String::new());
                                    }
                                },

                                div {
                                    class: "field-group",
                                    label { class: "field-label", "EXERCICE" }
                                    select {
                                        class: "form-select",
                                        value: "{effective_exo_id}",
                                        onchange: move |evt| {
                                            if let Ok(id) = evt.value().parse::<u32>() {
                                                selected_exo_id.set(id);
                                            }
                                        },
                                        for exo in all_exercises.iter() {
                                            option {
                                                key: "exo-opt-{exo.id}",
                                                value: "{exo.id}",
                                                "{exo.name} ({exo.muscle_group.label()})"
                                            }
                                        }
                                    }
                                }

                                div {
                                    class: "field-group",
                                    label { class: "field-label", "RÉPÉTITIONS" }
                                    input {
                                        class: "form-input",
                                        r#type: "number",
                                        min: "1",
                                        placeholder: "10",
                                        value: "{input_reps}",
                                        oninput: move |evt| input_reps.set(evt.value()),
                                    }
                                }

                                div {
                                    class: "field-group",
                                    label { class: "field-label", "CHARGE (KG)" }
                                    input {
                                        class: "form-input",
                                        r#type: "number",
                                        step: "0.5",
                                        min: "0",
                                        placeholder: "60",
                                        value: "{input_weight}",
                                        oninput: move |evt| input_weight.set(evt.value()),
                                    }
                                }

                                button {
                                    class: "btn btn-inline set-submit",
                                    r#type: "submit",
                                    "+ Série"
                                }
                            }

                            // Liste des séries ajoutées à la séance en cours
                            div {
                                class: "draft-sets-box",
                                p {
                                    class: "field-label",
                                    "SÉRIES DE CETTE SÉANCE ({current_draft_sets.len()})"
                                }

                                if current_draft_sets.is_empty() {
                                    p {
                                        class: "empty-search",
                                        "Aucune série ajoutée pour l'instant. Sélectionne un exercice ci-dessus pour commencer."
                                    }
                                } else {
                                    div {
                                        class: "sets-list",
                                        for (index, set) in current_draft_sets.iter().enumerate() {
                                            {
                                                let set_id = set.id;
                                                let exo_name = all_exercises
                                                    .iter()
                                                    .find(|e| e.id == set.exercise_id)
                                                    .map(|e| e.name.as_str())
                                                    .unwrap_or("Exercice supprimé");
                                                rsx! {
                                                    div {
                                                        key: "draft-set-{set_id}",
                                                        class: "set-row",
                                                        span { class: "set-index", "#{index + 1}" }
                                                        strong { class: "set-exo", "{exo_name}" }
                                                        span { class: "set-metrics", "{set.reps} reps × {set.weight_kg} kg" }
                                                        button {
                                                            class: "btn-delete",
                                                            title: "Supprimer cette série",
                                                            onclick: move |_| {
                                                                draft_sets.write().retain(|s| s.id != set_id);
                                                            },
                                                            "×"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Pied de page : enregistrer la séance
                            div {
                                class: "session-actions",
                                if !session_feedback().is_empty() {
                                    span {
                                        class: "feedback-success",
                                        "{session_feedback}"
                                    }
                                }
                                button {
                                    class: "btn btn-inline",
                                    disabled: current_draft_sets.is_empty(),
                                    onclick: move |_| {
                                        let sets_to_save = draft_sets.read().clone();
                                        if !sets_to_save.is_empty() {
                                            let next_id = sessions
                                                .read()
                                                .iter()
                                                .map(|s| s.id)
                                                .max()
                                                .unwrap_or(0)
                                                + 1;
                                            let title = {
                                                let t = session_title().trim().to_string();
                                                if t.is_empty() {
                                                    String::from("Séance sans titre")
                                                } else {
                                                    t
                                                }
                                            };
                                            sessions.write().push(WorkoutSession {
                                                id: next_id,
                                                date: session_date(),
                                                title,
                                                sets: sets_to_save,
                                            });
                                            draft_sets.write().clear();
                                            session_feedback.set(String::from("✓ Séance enregistrée !"));
                                        }
                                    },
                                    "Enregistrer la séance"
                                }
                            }
                        }
                    },

                    Page::Historique => {
                        let backup_json = export_backup_json(&all_exercises, &all_sessions);
                        let backup_href = backup_data_url(&backup_json);

                        rsx! {
                            div {
                                class: "anatomy-card",

                                div {
                                    class: "section-heading",
                                    div {
                                        h2 { "Historique des séances" }
                                        p { "Retrouve tes entraînements par date et consulte le détail de chaque série." }
                                    }
                                    button {
                                        class: "btn-secondary",
                                        onclick: move |_| current_page.set(Page::Seances),
                                        "+ Nouvelle séance"
                                    }
                                }

                                // Filtre par date
                                div {
                                    class: "history-toolbar",
                                    div {
                                        class: "field-group",
                                        label { class: "field-label", "FILTRER PAR DATE" }
                                        input {
                                            class: "form-input",
                                            r#type: "date",
                                            value: "{history_date_filter}",
                                            oninput: move |evt| history_date_filter.set(evt.value()),
                                        }
                                    }
                                    if !date_filter.is_empty() {
                                        button {
                                            class: "btn-secondary",
                                            onclick: move |_| history_date_filter.set(String::new()),
                                            "Afficher toutes les dates"
                                        }
                                    }
                                }

                                if visible_sessions.is_empty() {
                                    div {
                                        class: "empty-page",
                                        h2 {
                                            if total_sessions == 0 {
                                                "Aucune séance enregistrée"
                                            } else {
                                                "Aucune séance à cette date"
                                            }
                                        }
                                        p {
                                            if total_sessions == 0 {
                                                "Enregistre ta première séance dans l'onglet Séances pour commencer ton historique."
                                            } else {
                                                "Sélectionne une autre date ou affiche toutes les séances."
                                            }
                                        }
                                    }
                                } else {
                                    div {
                                        class: "history-list",
                                        for session in visible_sessions {
                                            {
                                                let session_id = session.id;
                                                let is_expanded = expanded_session_id() == Some(session_id);
                                                let sets_count = session.sets.len();
                                                let total_volume: f32 = session
                                                    .sets
                                                    .iter()
                                                    .map(|s| s.reps as f32 * s.weight_kg)
                                                    .sum();

                                                rsx! {
                                                    article {
                                                        key: "hist-{session_id}",
                                                        class: "history-card",

                                                        div {
                                                            class: "history-card-header",
                                                            div {
                                                                span { class: "eyebrow", "{session.date}" }
                                                                h3 { "{session.title}" }
                                                                p {
                                                                    class: "history-summary",
                                                                    "{sets_count} série(s) • Volume total : {total_volume:.0} kg"
                                                                }
                                                            }

                                                            div {
                                                                class: "history-card-actions",
                                                                button {
                                                                    class: "btn-secondary",
                                                                    onclick: move |_| {
                                                                        if expanded_session_id() == Some(session_id) {
                                                                            expanded_session_id.set(None);
                                                                        } else {
                                                                            expanded_session_id.set(Some(session_id));
                                                                        }
                                                                    },
                                                                    if is_expanded { "Masquer" } else { "Détails" }
                                                                }
                                                                button {
                                                                    class: "btn-delete",
                                                                    title: "Supprimer cette séance",
                                                                    onclick: move |_| {
                                                                        sessions.write().retain(|s| s.id != session_id);
                                                                        if expanded_session_id() == Some(session_id) {
                                                                            expanded_session_id.set(None);
                                                                        }
                                                                    },
                                                                    "×"
                                                                }
                                                            }
                                                        }

                                                        if is_expanded {
                                                            div {
                                                                class: "history-sets",
                                                                for (idx, set) in session.sets.iter().enumerate() {
                                                                    {
                                                                        let exo_name = all_exercises
                                                                            .iter()
                                                                            .find(|e| e.id == set.exercise_id)
                                                                            .map(|e| e.name.as_str())
                                                                            .unwrap_or("Exercice supprimé");
                                                                        rsx! {
                                                                            div {
                                                                                key: "hset-{session_id}-{set.id}",
                                                                                class: "set-row history-set-row",
                                                                                span { class: "set-index", "#{idx + 1}" }
                                                                                strong { class: "set-exo", "{exo_name}" }
                                                                                span { class: "set-metrics", "{set.reps} reps × {set.weight_kg} kg" }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                // Bloc Sauvegarde & Transfert JSON
                                div {
                                    class: "backup-panel",
                                    div {
                                        class: "backup-header",
                                        div {
                                            span { class: "eyebrow", "SAUVEGARDE & TRANSFERT" }
                                            h3 { "Exporter ou restaurer tes données" }
                                            p {
                                                class: "data-note",
                                                "Télécharge une copie JSON de tes exercices et séances, ou colle une sauvegarde pour la restaurer."
                                            }
                                        }
                                        a {
                                            class: "btn btn-inline backup-download",
                                            href: "{backup_href}",
                                            download: "gymtrack-backup.json",
                                            "↓ Télécharger (.json)"
                                        }
                                    }

                                    div {
                                        class: "backup-import",
                                        label { class: "field-label", "IMPORTER UNE SAUVEGARDE JSON" }
                                        textarea {
                                            class: "form-textarea",
                                            rows: "4",
                                            placeholder: "Colle ici le contenu de ton fichier gymtrack-backup.json...",
                                            value: "{import_json_input}",
                                            oninput: move |evt| {
                                                import_json_input.set(evt.value());
                                                backup_feedback.set(None);
                                            },
                                        }
                                        div {
                                            class: "backup-actions",
                                            if let Some((ok, msg)) = backup_feedback() {
                                                span {
                                                    class: if ok { "feedback-success" } else { "feedback-error" },
                                                    "{msg}"
                                                }
                                            }
                                            button {
                                                class: "btn-secondary",
                                                onclick: move |_| {
                                                    match import_backup_json(&import_json_input()) {
                                                        Ok(backup) => {
                                                            let ex_count = backup.exercises.len();
                                                            let sess_count = backup.sessions.len();
                                                            exercises.set(backup.exercises);
                                                            sessions.set(backup.sessions);
                                                            import_json_input.set(String::new());
                                                            backup_feedback.set(Some((
                                                                true,
                                                                format!("✓ Import réussi : {ex_count} exercice(s) et {sess_count} séance(s) restaurés."),
                                                            )));
                                                        }
                                                        Err(err) => {
                                                            backup_feedback.set(Some((false, err)));
                                                        }
                                                    }
                                                },
                                                "Importer la sauvegarde"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}