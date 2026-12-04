use dioxus::prelude::*;

use crate::gui::state::Theme;

#[derive(Props, Clone, PartialEq)]
pub struct SettingsPageProps {
    pub theme: Signal<Theme>,
}

pub fn SettingsPage(props: SettingsPageProps) -> Element {
    let mut theme = props.theme;
    let is_dark = *theme.read() == Theme::Dark;

    rsx! {
        section { class: "page",
            header { class: "page-header",
                p { class: "eyebrow", "Preferences" }
                h1 { "Settings" }
            }
            div { class: "settings-card",
                h2 { "Appearance" }
                div { class: "setting-row",
                    div {
                        h3 { "Dark theme" }
                        p { if is_dark { "Dark mode is enabled." } else { "Light mode is enabled." } }
                    }
                    button {
                        class: if is_dark { "theme-toggle active" } else { "theme-toggle" },
                        role: "switch",
                        aria_checked: is_dark,
                        aria_label: "Toggle dark theme",
                        onclick: move |_| {
                            theme.set(if *theme.read() == Theme::Dark {
                                Theme::Light
                            } else {
                                Theme::Dark
                            });
                        },
                        span { class: "theme-toggle-knob" }
                    }
                }
            }
        }
    }
}
