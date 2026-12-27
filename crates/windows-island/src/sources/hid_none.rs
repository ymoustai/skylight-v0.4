//! Battery levels over HID are only read on Windows.

pub struct Level {
    pub name: &'static str,
    pub percent: u8,
    pub charging: bool,
}

pub fn levels() -> Vec<Level> {
    vec![]
}

pub fn line() -> String {
    String::new()
}

pub fn start() {}
