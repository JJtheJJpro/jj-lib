use dioxus::prelude::*;

use super::tic_tac_toe::TicTacToeGame;

pub fn GamesPage() -> Element {
    rsx! {
        section { class: "page",
            header { class: "page-header",
                p { class: "eyebrow", "Game library" }
                h1 { "Games" }
            }
            TicTacToeGame {}
        }
    }
}
