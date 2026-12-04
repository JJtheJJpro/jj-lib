use dioxus::prelude::*;

use crate::gui::{
    pages::{GamesPage, HomePage, SettingsPage},
    state::{Page, Route, Theme},
};

#[derive(Props, Clone, PartialEq)]
pub struct AppShellProps {
    pub route: Signal<Route>,
    pub theme: Signal<Theme>,
}

pub fn AppShell(props: AppShellProps) -> Element {
    let mut route = props.route;
    let theme = props.theme;
    let theme_class = match *theme.read() {
        Theme::Light => "app theme-light",
        Theme::Dark => "app theme-dark",
    };

    rsx! {
        style { { include_str!("styles.css") } }
        div { class: theme_class,
            aside { class: "sidebar",
                div { class: "brand",
                    div { class: "brand-mark", "JJ" }
                    div { class: "brand-name", "LoT" }
                }
                nav { class: "nav",
                    button {
                        class: if *route.read() == Page::Home { "nav-item active" } else { "nav-item" },
                        onclick: move |_| route.set(Page::Home),
                        span { class: "nav-icon", "⌂" }
                        "Home"
                    }
                    button {
                        class: if *route.read() == Page::Games { "nav-item active" } else { "nav-item" },
                        onclick: move |_| route.set(Page::Games),
                        span { class: "nav-icon", "◆" }
                        "Games"
                    }
                    button {
                        class: if *route.read() == Page::Settings { "nav-item active" } else { "nav-item" },
                        onclick: move |_| route.set(Page::Settings),
                        span { class: "nav-icon", "⚙" }
                        "Settings"
                    }
                }
            }
            main { class: "content",
                match *route.read() {
                    Page::Home => rsx! { HomePage {} },
                    Page::Games => rsx! { GamesPage {} },
                    Page::Settings => rsx! { SettingsPage { theme } },
                }
            }
        }
    }
}
