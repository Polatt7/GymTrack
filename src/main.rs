
use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const BODY_FRONT: Asset = asset!("/assets/body-front.png");
const BODY_BACK: Asset = asset!("/assets/body-back.png");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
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

            // Contenu principal
            section {
                class: "dashboard",

                // Carte anatomique
                div {
                    class: "anatomy-card",

                    div {
                        class: "section-heading",
                        div {
                            h2 { "Carte musculaire" }
                            p { "Visualise ta progression musculaire." }
                        }
                        span { "VUE DU CORPS" }
                    }

                    div {
                        class: "anatomy-content",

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

                        // Statistiques du muscle sélectionné
                        aside {
                            class: "muscle-card",

                            div {
                                class: "muscle-icon",
                                "✦"
                            }

                            p { class: "eyebrow", "GROUPE MUSCULAIRE" }
                            h3 { "Épaules" }

                            div {
                                class: "progression",
                                p { "Progression" }
                                strong { "+6,5 kg" }
                            }

                            div {
                                class: "chart-placeholder",
                                "Évolution de tes performances"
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
