
use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const BODY_FRONT: Asset = asset!("/assets/body-front.png");
const BODY_BACK: Asset = asset!("/assets/body-back.png");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // Groupe musculaire actuellement sélectionné
    let mut selected_muscle = use_signal(|| "Épaules");

    // Données affichées selon le groupe sélectionné
    let (progression, exercises): (&str, &[&str]) = match selected_muscle() {
        "Pectoraux" => ("+4,0 kg", &["Développé couché", "Développé incliné", "Écartés poulie"]),
        "Épaules" => ("+6,5 kg", &["Développé militaire", "Élévations latérales", "Oiseau"]),
        "Biceps" => ("+2,5 kg", &["Curl barre", "Curl incliné", "Curl marteau"]),
        "Dos" => ("+5,0 kg", &["Tractions", "Rowing barre", "Tirage vertical"]),
        "Quadriceps" => ("+7,5 kg", &["Squat", "Presse à cuisses", "Leg extension"]),
        "Ischio-jambiers" => ("+3,0 kg", &["Soulevé de terre roumain", "Leg curl", "Good morning"]),
        _ => ("+0 kg", &[]),
    };

    rsx! {
        document::Link {
            rel: "stylesheet",
            href: MAIN_CSS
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
                            p { "Sélectionne un groupe musculaire pour consulter ses informations." }
                        }
                        span { "VUE DU CORPS" }
                    }

                    div {
                        class: "anatomy-content",

                        // Silhouettes et sélection des muscles
                        div {
                            class: "anatomy-left",

                            div {
                                class: "body-view",

                                div {
                                    class: "body-image-container",
                                    span { class: "body-label", "FACE" }
                                    img {
                                        src: BODY_FRONT,
                                        alt: "Silhouette musculaire vue de face",
                                        class: "body-image"
                                    }
                                }

                                div {
                                    class: "body-image-container",
                                    span { class: "body-label", "DOS" }
                                    img {
                                        src: BODY_BACK,
                                        alt: "Silhouette musculaire vue de dos",
                                        class: "body-image"
                                    }
                                }
                            }

                            div {
                                class: "muscle-selector",
                                p { "GROUPES MUSCULAIRES" }

                                button {
                                    class: if selected_muscle() == "Pectoraux" { "muscle-choice active" } else { "muscle-choice" },
                                    onclick: move |_| selected_muscle.set("Pectoraux"),
                                    "Pectoraux"
                                }
                                button {
                                    class: if selected_muscle() == "Épaules" { "muscle-choice active" } else { "muscle-choice" },
                                    onclick: move |_| selected_muscle.set("Épaules"),
                                    "Épaules"
                                }
                                button {
                                    class: if selected_muscle() == "Biceps" { "muscle-choice active" } else { "muscle-choice" },
                                    onclick: move |_| selected_muscle.set("Biceps"),
                                    "Biceps"
                                }
                                button {
                                    class: if selected_muscle() == "Dos" { "muscle-choice active" } else { "muscle-choice" },
                                    onclick: move |_| selected_muscle.set("Dos"),
                                    "Dos"
                                }
                                button {
                                    class: if selected_muscle() == "Quadriceps" { "muscle-choice active" } else { "muscle-choice" },
                                    onclick: move |_| selected_muscle.set("Quadriceps"),
                                    "Quadriceps"
                                }
                                button {
                                    class: if selected_muscle() == "Ischio-jambiers" { "muscle-choice active" } else { "muscle-choice" },
                                    onclick: move |_| selected_muscle.set("Ischio-jambiers"),
                                    "Ischio-jambiers"
                                }
                            }
                        }

                        // Informations du groupe sélectionné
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

                            h3 { "{selected_muscle}" }

                            div {
                                class: "progression",
                                p { "Progression" }
                                strong { "{progression}" }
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
                                "Voir les exercices"
                            }
                        }
                    }
                }
            }
        }
    }
}
