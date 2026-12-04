#![allow(non_snake_case)]

mod app;
mod components;
mod pages;
mod state;

/// Starts the cross-platform Dioxus application.
pub fn run() {
    dioxus::launch(app::App);
}
