//! Spotify's Web API is only wired up on Windows.

#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub current: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Off,
    Context,
    Track,
}

impl Repeat {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Context,
            Self::Context => Self::Track,
            Self::Track => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controls {
    pub shuffle: bool,
    pub repeat: Repeat,
}

pub fn liked(_title: &str, _app: &str) -> Option<bool> {
    None
}

pub fn toggle_like(_title: &str) -> bool {
    false
}

pub fn fails() -> u32 {
    0
}

pub fn volume() -> Option<f32> {
    None
}

pub fn set_volume(_to: f32) {}

pub fn status() -> (&'static str, Option<bool>) {
    ("Only on Windows", None)
}

pub fn set_id(_text: &str) {}

pub fn connect() {}

pub fn devices() -> Vec<Device> {
    vec![]
}

pub fn transfer(_id: String) {}

pub fn controls_for(_title: &str, _app: &str) -> Option<Controls> {
    None
}

pub fn set_shuffle(_enabled: bool) {}

pub fn set_repeat(_repeat: Repeat) {}
