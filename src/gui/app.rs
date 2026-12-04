use dioxus::prelude::*;

use super::{
    components::AppShell,
    state::{Route, Theme},
};

pub fn App() -> Element {
    let route = use_signal(|| Route::Home);
    let theme = use_signal(|| Theme::Dark);

    rsx! {
        AppShell { route, theme }
    }
}
