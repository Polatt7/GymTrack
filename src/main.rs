use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const BODY_FRONT: Asset = asset!("/assets/body-front.png");
const BODY_BACK: Asset = asset!("/assets/body-back.png");

const MUSCLE_GROUPS: [&str; 6] = [
    "Pectoraux",
    "Épaules",
    "Biceps",
    "Dos",
    "Quadriceps",
    "Ischio-jambiers",
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // String évite les problèmes de durée de vie avec le signal.
    let mut selected_muscle = use_signal(|| String::from("Épaules"));
    let selected = selected_muscle();

    let (progression, exercises): (&str, &[&str]) = match selected.as_str() {
        "Pectoraux" => (
            "+4,0 kg",
            &["Développé couché", "Développé incliné", "Écartés poulie"],
        ),
        "Épaules" => (
            "+6,5 kg",
            &["Développé militaire", "Élévations latérales", "Oiseau"],
        ),
        "Biceps" => ("+2,5 kg", &["Curl barre", "Curl incliné", "Curl marteau"]),
        "Dos" => ("+5,0 kg", &["Tractions", "Rowing barre", "Tirage vertical"]),
        "Quadriceps" => ("+7,5 kg", &["Squat", "Presse à cuisses", "Leg extension"]),
        "Ischio-jambiers" => (
            "+3,0 kg",
            &["Leg curl assis", "Leg curl allongé", "Nordic curl"],
        ),
        _ => ("+0 kg", &[]),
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
                    h1 { "GYMTRACK" }
                    p { "Ton entraînement. Tes données. Ta progression." }
                }
                div {
                    class: "profile",
                    "MP"
                }
            }

            section {
                class: "dashboard",
                div {
                    class: "anatomy-card",

                    div {
                        class: "section-heading",
                        div {
                            h2 { "Carte musculaire" }
                            p {
                                "Sélectionne un groupe musculaire pour consulter ses informations."
                            }
                        }
                        span { "VUE DU CORPS" }
                    }

                    div {
                        class: "anatomy-content",

                        div {
                            class: "anatomy-left",

                            div {
                                class: "body-view",

                                // Silhouette de face.
                                div {
                                    class: "body-image-container",
                                    span {
                                        class: "body-label",
                                        "FACE"
                                    }

                                    div {
                                        class: "body-image-wrapper",
                                        img {
                                            src: BODY_FRONT,
                                            alt: "Anatomie musculaire vue de face",
                                            class: "body-image",
                                        }

                                        div {
                                            class: "muscle-overlay",

                                            div {
                                                class: if selected.as_str() == "Pectoraux" {
                                                    "muscle-zone front-pecs selected"
                                                } else {
                                                    "muscle-zone front-pecs"
                                                }
                                            }
                                            div {
                                                class: if selected.as_str() == "Épaules" {
                                                    "muscle-zone front-delts selected"
                                                } else {
                                                    "muscle-zone front-delts"
                                                }
                                            }
                                            div {
                                                class: if selected.as_str() == "Biceps" {
                                                    "muscle-zone front-biceps selected"
                                                } else {
                                                    "muscle-zone front-biceps"
                                                }
                                            }
                                            div {
                                                class: if selected.as_str() == "Quadriceps" {
                                                    "muscle-zone front-quads selected"
                                                } else {
                                                    "muscle-zone front-quads"
                                                }
                                            }
                                        }
                                    }
                                }

                                // Silhouette de dos.
                                div {
                                    class: "body-image-container",
                                    span {
                                        class: "body-label",
                                        "DOS"
                                    }

                                    div {
                                        class: "body-image-wrapper",
                                        img {
                                            src: BODY_BACK,
                                            alt: "Anatomie musculaire vue de dos",
                                            class: "body-image",
                                        }

                                        div {
                                            class: "muscle-overlay",

                                            div {
                                                class: if selected.as_str() == "Épaules" {
                                                    "muscle-zone back-delts selected"
                                                } else {
                                                    "muscle-zone back-delts"
                                                }
                                            }
                                            div {
                                                class: if selected.as_str() == "Dos" {
                                                    "muscle-zone back-lats selected"
                                                } else {
                                                    "muscle-zone back-lats"
                                                }
                                            }
                                            div {
                                                class: if selected.as_str() == "Biceps" {
                                                    "muscle-zone back-arms selected"
                                                } else {
                                                    "muscle-zone back-arms"
                                                }
                                            }
                                            div {
                                                class: if selected.as_str() == "Ischio-jambiers" {
                                                    "muscle-zone back-hamstrings selected"
                                                } else {
                                                    "muscle-zone back-hamstrings"
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div {
                                class: "muscle-selector",
                                p { "GROUPES MUSCULAIRES" }

                                div {
                                    class: "muscle-options",

                                    for muscle in MUSCLE_GROUPS.iter().copied() {
                                        button {
                                            key: "{muscle}",
                                            class: if selected.as_str() == muscle {
                                                "muscle-choice active"
                                            } else {
                                                "muscle-choice"
                                            },
                                            onclick: move |_| {
                                                selected_muscle.set(muscle.to_string());
                                            },
                                            "{muscle}"
                                        }
                                    }
                                }

                                p {
                                    class: "anatomy-hint",
                                    "Les zones turquoise indiquent le groupe sélectionné."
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

                            h3 { "{selected}" }

                            div {
                                class: "progression",
                                p { "Progression" }
                                strong { "{progression}" }
                                p {
                                    class: "data-note",
                                    "Valeur de démonstration — à relier à tes séances enregistrées."
                                }
                            }

                            div {
                                class: "exercise-list",
                                p { "EXERCICES ASSOCIÉS" }
                                ul {
                                    for exercise in exercises.iter() {
                                        li { "{exercise}" }
                                    }
                                }
                            }

                            button {
                                class: "btn btn-accent",
                                disabled: true,
                                "Voir les exercices"
                            }
                        }
                    }
                }
            }
        }
    }
}
