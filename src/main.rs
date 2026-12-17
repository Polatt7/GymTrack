use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const BODY_FRONT: Asset = asset!("/assets/body-front.png");
const BODY_BACK: Asset = asset!("/assets/body-back.png");

const MUSCLE_GROUPS: [&str; 10] = [
    "Pectoraux",
    "Épaules",
    "Biceps",
    "Triceps",
    "Abdominaux",
    "Dos",
    "Fessiers",
    "Quadriceps",
    "Ischio-jambiers",
    "Mollets",
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut selected_muscle = use_signal(|| String::from("Pectoraux"));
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
        "Triceps" => (
            "+3,5 kg",
            &["Extensions poulie haute", "Barre au front", "Dips"],
        ),
        "Abdominaux" => (
            "+2,0 kg",
            &["Crunch poulie haute", "Relevé de jambes", "Gainage lesté"],
        ),
        "Dos" => ("+5,0 kg", &["Tractions", "Rowing barre", "Tirage vertical"]),
        "Fessiers" => (
            "+8,0 kg",
            &["Hip thrust", "Fentes bulgares", "Soulevé de terre roumain"],
        ),
        "Quadriceps" => ("+7,5 kg", &["Squat", "Presse à cuisses", "Leg extension"]),
        "Ischio-jambiers" => (
            "+3,0 kg",
            &["Leg curl assis", "Leg curl allongé", "Nordic curl"],
        ),
        "Mollets" => (
            "+5,0 kg",
            &["Mollets debout", "Mollets assis", "Presse à mollets"],
        ),
        _ => ("+0 kg", &[]),
    };

    let zone_class = |name: &str| {
        if selected.as_str() == name {
            "muscle-path selected"
        } else {
            "muscle-path"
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
                                "Clique sur un muscle ou sélectionne un groupe pour consulter ses informations."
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

                                        svg {
                                            class: "muscle-svg",
                                            view_box: "0 0 1075 1463",
                                            xmlns: "http://www.w3.org/2000/svg",

                                            // Pectoraux
                                            g {
                                                class: zone_class("Pectoraux"),
                                                onclick: move |_| selected_muscle.set("Pectoraux".to_string()),
                                                path { d: "M 400 295 C 430 272, 495 275, 530 295 L 530 390 C 495 418, 435 415, 405 385 C 392 365, 392 315, 400 295 Z" }
                                                path { d: "M 675 295 C 645 272, 580 275, 545 295 L 545 390 C 580 418, 640 415, 670 385 C 683 365, 683 315, 675 295 Z" }
                                            }

                                            // Épaules (face)
                                            g {
                                                class: zone_class("Épaules"),
                                                onclick: move |_| selected_muscle.set("Épaules".to_string()),
                                                path { d: "M 385 268 C 345 275, 315 310, 315 360 C 318 390, 340 402, 365 390 C 385 370, 398 320, 402 285 Z" }
                                                path { d: "M 690 268 C 730 275, 760 310, 760 360 C 757 390, 735 402, 710 390 C 690 370, 677 320, 673 285 Z" }
                                            }

                                            // Biceps
                                            g {
                                                class: zone_class("Biceps"),
                                                onclick: move |_| selected_muscle.set("Biceps".to_string()),
                                                path { d: "M 355 382 C 330 395, 295 445, 282 505 C 292 528, 325 530, 348 505 C 372 470, 390 420, 385 388 Z" }
                                                path { d: "M 720 382 C 745 395, 780 445, 793 505 C 783 528, 750 530, 727 505 C 703 470, 685 420, 690 388 Z" }
                                            }

                                            // Abdominaux
                                            g {
                                                class: zone_class("Abdominaux"),
                                                onclick: move |_| selected_muscle.set("Abdominaux".to_string()),
                                                path { d: "M 465 415 C 505 405, 570 405, 610 415 L 600 570 C 585 615, 558 635, 538 640 C 518 635, 490 615, 475 570 Z" }
                                            }

                                            // Quadriceps
                                            g {
                                                class: zone_class("Quadriceps"),
                                                onclick: move |_| selected_muscle.set("Quadriceps".to_string()),
                                                path { d: "M 425 628 C 385 665, 365 755, 372 845 C 382 905, 408 948, 445 952 C 478 948, 502 895, 515 805 C 520 735, 502 665, 425 628 Z" }
                                                path { d: "M 650 628 C 690 665, 710 755, 703 845 C 693 905, 667 948, 630 952 C 597 948, 573 895, 560 805 C 555 735, 573 665, 650 628 Z" }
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

                                        svg {
                                            class: "muscle-svg",
                                            view_box: "0 0 1075 1463",
                                            xmlns: "http://www.w3.org/2000/svg",

                                            // Épaules (dos)
                                            g {
                                                class: zone_class("Épaules"),
                                                onclick: move |_| selected_muscle.set("Épaules".to_string()),
                                                path { d: "M 390 268 C 345 275, 312 310, 310 358 C 315 388, 342 398, 368 385 C 390 365, 405 320, 408 285 Z" }
                                                path { d: "M 685 268 C 730 275, 763 310, 765 358 C 760 388, 733 398, 707 385 C 685 365, 670 320, 667 285 Z" }
                                            }

                                            // Dos
                                            g {
                                                class: zone_class("Dos"),
                                                onclick: move |_| selected_muscle.set("Dos".to_string()),
                                                path { d: "M 412 280 C 460 250, 505 245, 538 245 C 571 245, 615 250, 663 280 C 685 335, 680 405, 655 470 C 635 520, 610 565, 595 595 C 565 575, 550 565, 538 565 C 526 565, 510 575, 480 595 C 465 565, 440 520, 420 470 C 395 405, 390 335, 412 280 Z" }
                                            }

                                            // Triceps
                                            g {
                                                class: zone_class("Triceps"),
                                                onclick: move |_| selected_muscle.set("Triceps".to_string()),
                                                path { d: "M 358 378 C 328 395, 295 445, 282 505 C 295 528, 328 525, 352 498 C 378 462, 392 415, 386 385 Z" }
                                                path { d: "M 717 378 C 747 395, 780 445, 793 505 C 780 528, 747 525, 723 498 C 697 462, 683 415, 689 385 Z" }
                                            }

                                            // Fessiers
                                            g {
                                                class: zone_class("Fessiers"),
                                                onclick: move |_| selected_muscle.set("Fessiers".to_string()),
                                                path { d: "M 435 605 C 475 585, 525 605, 534 655 L 534 745 C 505 775, 450 775, 422 745 C 405 710, 408 640, 435 605 Z" }
                                                path { d: "M 640 605 C 600 585, 550 605, 541 655 L 541 745 C 570 775, 625 775, 653 745 C 670 710, 667 640, 640 605 Z" }
                                            }

                                            // Ischio-jambiers
                                            g {
                                                class: zone_class("Ischio-jambiers"),
                                                onclick: move |_| selected_muscle.set("Ischio-jambiers".to_string()),
                                                path { d: "M 412 752 C 445 775, 502 775, 528 758 C 522 835, 495 925, 468 975 C 435 980, 402 965, 388 925 C 375 865, 385 795, 412 752 Z" }
                                                path { d: "M 663 752 C 630 775, 573 775, 547 758 C 553 835, 580 925, 607 975 C 640 980, 673 965, 687 925 C 700 865, 690 795, 663 752 Z" }
                                            }

                                            // Mollets
                                            g {
                                                class: zone_class("Mollets"),
                                                onclick: move |_| selected_muscle.set("Mollets".to_string()),
                                                path { d: "M 405 1015 C 432 995, 468 1005, 480 1045 C 488 1095, 475 1165, 442 1215 C 412 1215, 382 1180, 368 1125 C 360 1080, 378 1035, 405 1015 Z" }
                                                path { d: "M 670 1015 C 643 995, 607 1005, 595 1045 C 587 1095, 600 1165, 633 1215 C 663 1215, 693 1180, 707 1125 C 715 1080, 697 1035, 670 1015 Z" }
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