#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Games,
    Settings,
}

pub type Route = Page;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}
