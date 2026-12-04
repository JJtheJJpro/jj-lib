use dioxus::prelude::*;

use crate::gui::components::GameCard;

pub fn HomePage() -> Element {
    rsx! {
        section { class: "page",
            header { class: "page-header",
                p { class: "eyebrow", "Library of Things" }
                h1 { "Pick a game" }
            }
            div { class: "hero",
                div {
                    p { class: "hero-kicker", "Ready to play" }
                    h2 { "A quieter place for games" }
                    p { "No ads. No distractions. Just you and the board." }
                }
                div { class: "hero-art", "JJ" }
            }
            div { class: "section-heading",
                h2 { "Available games" }
            }
            div { class: "game-grid",
                GameCard {
                    title: "Tic-Tac-Toe",
                    subtitle: "Classic two-player strategy",
                    icon: "#",
                }
                GameCard {
                    title: "Chess",
                    subtitle: "A compact classic",
                    icon: "♛",
                }
            }
        }
    }
}
