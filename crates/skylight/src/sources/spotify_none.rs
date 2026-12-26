//! Spotify's Web API is only wired up on Windows.

#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub current: bool,
}

pub fn liked(_title: &str, _app: &str) -> Option<bool> {
    None
}

pub fn toggle_like(_title: &str) -> bool {
    false
}

pub fn devices() -> Vec<Device> {
    vec![]
}

pub fn transfer(_id: String) {}
