use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct GameCardProps {
    pub title: String,
    pub subtitle: String,
    pub icon: String,
}

pub fn GameCard(props: GameCardProps) -> Element {
    rsx! {
        article { class: "game-card",
            div { class: "game-icon", { props.icon } }
            div {
                h3 { { props.title } }
                p { { props.subtitle } }
            }
            button { class: "play-button", "Play" }
        }
    }
}
