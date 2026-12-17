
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
    let mut selected_muscle = use_signal(|| "Épaules");

    let selected = selected_muscle();

    let (progression, exercises): (&str, &[&str]) = match selected {
        "Pectoraux" => (
            "+4,0 kg",
            &[
                "Développé couché",
                "Développé incliné",
                "Écartés poulie",
            ],
        ),
        "Épaules" => (
            "+6,5 kg",
            &[
                "Développé militaire",
                "Élévations latérales",
                "Oiseau",
            ],
        ),
        "Biceps" => (
            "+2,5 kg",
            &[
                "Curl barre",
                "Curl incliné",
                "Curl marteau",
            ],
        ),
        "Dos" => (
            "+5,0 kg",
            &[
                "Tractions",
                "Rowing barre",
                "Tirage vertical",
            ],
        ),
        "Quadriceps" => (
            "+7,5 kg",
            &[
                "Squat",
                "Presse à cuisses",
                "Leg extension",
            ],
        ),
        "Ischio-jambiers" => (
            "+3,0 kg",
            &[
                "Leg curl assis",
                "Leg curl allongé",
                "Nordic curl",
            ],
        ),
        _ => ("+0 kg", &[]),
    };

    rsx! {
        document::Link {
            rel: "stylesheet",
            href: MAIN_CSS
        }

        main {
            id: "main",

            // En-tête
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

            // Tableau de bord
            section {
                class: "dashboard",

                div {
                    class: "anatomy-card",

                    // Titre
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

                    // Contenu
                    div {
                        class: "anatomy-content",

                        // Silhouettes et sélection
                        div {
                            class: "anatomy-left",

                            div {
                                class: "body-view",

                                div {
                                    class: "body-image-container",

                                    span {
                                        class: "body-label",
                                        "FACE"
                                    }

                                    img {
                                        src: BODY_FRONT,
                                        alt: "Silhouette musculaire vue de face",
                                        class: "body-image"
                                    }
                                }

                                div {
                                    class: "body-image-container",

                                    span {
                                        class: "body-label",
                                        "DOS"
                                    }

                                    img {
                                        src: BODY_BACK,
                                        alt: "Silhouette musculaire vue de dos",
                                        class: "body-image"
                                    }
                                }
                            }

                            // Boutons des groupes musculaires
                            div {
                                class: "muscle-selector",

                                p { "GROUPES MUSCULAIRES" }

                                div {
                                    class: "muscle-options",

                                    for muscle in MUSCLE_GROUPS {
                                        button {
                                            key: "{muscle}",
                                            class: if selected == muscle {
                                                "muscle-choice active"
                                            } else {
                                                "muscle-choice"
                                            },
                                            onclick: move |_| {
                                                selected_muscle.set(muscle);
                                            },
                                            "{muscle}"
                                        }
                                    }
                                }
                            }
                        }

                        // Carte d'informations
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
                            }

                            div {
                                class: "exercise-list",

                                p { "EXERCICES ASSOCIÉS" }

                                ul {
                                    for exercise in exercises {
                                        li {
                                            "{exercise}"
                                        }
                                    }
                                }
                            }

                            button {
                                class: "btn btn-accent",
                                "Voir les exercices"
                            }
                        }
                    }
                }
            }
        }
    }
}
