//! Battery levels of 2.4 GHz devices, asked for over USB HID: Logitech by
//! HID++ 2.0, Razer by its 90-byte feature report. Each round is written to
//! %APPDATA%\Skylight\battery.log.
// The structs mirror Windows ones, so not every field is read.
#![allow(dead_code, clashing_extern_declarations)]

use super::bluetooth::{Battery, Device, Kind};
use super::{post, Event};
use serde_json::Value;
use std::ffi::c_void;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Level {
    pub name: &'static str,
    pub percent: u8,
    pub charging: bool,
}

static LEVELS: Mutex<Vec<Level>> = Mutex::new(Vec::new());

pub fn levels() -> Vec<Level> {
    LEVELS.lock().unwrap().clone()
}

/// One line for the card, empty when nothing answered.
pub fn line() -> String {
    let each = levels().into_iter().map(|l| format!("{} {}%{}", l.name, l.percent, if l.charging { " \u{26a1}" } else { "" }));
    each.collect::<Vec<_>>().join("  \u{b7}  ")
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

#[repr(C)]
#[derive(Default)]
struct Caps {
    usage: u16,
    usage_page: u16,
    input: u16,
    output: u16,
    feature: u16,
    rest: [u16; 27],
}

#[repr(C)]
#[derive(Default)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    offset: u32,
    offset_high: u32,
    event: isize,
}

#[link(name = "cfgmgr32")]
extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(len: *mut u32, class: *const Guid, id: *const u16, flags: u32) -> u32;
    fn CM_Get_Device_Interface_ListW(class: *const Guid, id: *const u16, buffer: *mut u16, len: u32, flags: u32) -> u32;
}

#[link(name = "hid")]
extern "system" {
    fn HidD_GetPreparsedData(device: isize, data: *mut isize) -> u8;
    fn HidD_FreePreparsedData(data: isize) -> u8;
    fn HidP_GetCaps(data: isize, caps: *mut Caps) -> i32;
    fn HidD_SetFeature(device: isize, report: *const c_void, len: u32) -> u8;
    fn HidD_GetFeature(device: isize, report: *mut c_void, len: u32) -> u8;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, how: u32, flags: u32, template: isize) -> isize;
    fn CloseHandle(handle: isize) -> i32;
    fn CreateEventW(security: *const c_void, manual: i32, state: i32, name: *const u16) -> isize;
    fn WriteFile(file: isize, data: *const u8, len: u32, done: *mut u32, over: *mut Overlapped) -> i32;
    fn ReadFile(file: isize, data: *mut u8, len: u32, done: *mut u32, over: *mut Overlapped) -> i32;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn CancelIo(file: isize) -> i32;
    fn GetOverlappedResult(file: isize, over: *mut Overlapped, done: *mut u32, wait: i32) -> i32;
    fn GetLastError() -> u32;
}

const OVERLAPPED: u32 = 0x4000_0000;

struct Handle(isize);

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

impl Handle {
    fn open(path: &[u16], access: u32, flags: u32) -> Option<Self> {
        let handle = unsafe { CreateFileW(path.as_ptr(), access, 3, std::ptr::null(), 3, flags, 0) };
        (handle != -1).then_some(Self(handle))
    }

    fn caps(&self) -> Option<Caps> {
        let (mut data, mut caps) = (0, Caps::default());
        unsafe {
            if HidD_GetPreparsedData(self.0, &mut data) == 0 {
                return None;
            }
            let status = HidP_GetCaps(data, &mut caps);
            HidD_FreePreparsedData(data);
            (status == 0x0011_0000).then_some(caps)
        }
    }

    /// Writes or reads one report, giving up after `ms`.
    fn transfer(&self, data: &mut [u8], write: bool, ms: u32) -> bool {
        unsafe {
            let event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
            if event == 0 {
                return false;
            }
            let _event = Handle(event);
            let mut over = Overlapped { event, ..Default::default() };
            let (len, mut done) = (data.len() as u32, 0);
            let ok = if write {
                WriteFile(self.0, data.as_ptr(), len, std::ptr::null_mut(), &mut over)
            } else {
                ReadFile(self.0, data.as_mut_ptr(), len, std::ptr::null_mut(), &mut over)
            };
            // 997: still on its way.
            if ok == 0 && GetLastError() != 997 {
                return false;
            }
            if WaitForSingleObject(event, ms) != 0 {
                CancelIo(self.0);
            }
            // Waits, so the buffer is not written to after this returns.
            GetOverlappedResult(self.0, &mut over, &mut done, 1) != 0
        }
    }

    /// One HID++ 2.0 request and its answer. Other programs' answers are skipped.
    fn ask(&self, device: u8, feature: u8, function: u8, params: [u8; 2]) -> Option<[u8; 20]> {
        // The low half marks our own requests.
        let function = function << 4 | 0x0d;
        let mut request = [0u8; 20];
        request[..6].copy_from_slice(&[0x11, device, feature, function, params[0], params[1]]);
        if !self.transfer(&mut request, true, 300) {
            return None;
        }
        let until = Instant::now() + Duration::from_millis(400);
        while Instant::now() < until {
            let mut answer = [0u8; 20];
            if !self.transfer(&mut answer, false, 200) {
                continue;
            }
            if answer[1] == device && answer[2] == 0xff && answer[3] == feature {
                return None;
            }
            if answer[1..4] == [device, feature, function] {
                return Some(answer);
            }
        }
        None
    }

    /// Where the device keeps a feature, if it has it.
    fn find(&self, device: u8, feature: u16) -> Option<u8> {
        let answer = self.ask(device, 0, 0, feature.to_be_bytes())?;
        (answer[4] != 0).then_some(answer[4])
    }
}

/// Every HID interface that is plugged in, as a path and its lower-case text.
fn paths() -> Vec<(Vec<u16>, String)> {
    let hid = Guid(0x4d1e55b2, 0xf16f, 0x11cf, [0x88, 0xcb, 0, 0x11, 0x11, 0, 0, 0x30]);
    let mut len = 0;
    unsafe {
        if CM_Get_Device_Interface_List_SizeW(&mut len, &hid, std::ptr::null(), 0) != 0 {
            return vec![];
        }
        let mut all = vec![0u16; len as usize];
        if CM_Get_Device_Interface_ListW(&hid, std::ptr::null(), all.as_mut_ptr(), len, 0) != 0 {
            return vec![];
        }
        all.split(|c| *c == 0).filter(|p| !p.is_empty()).map(|p| {
            let text = String::from_utf16_lossy(p).to_lowercase();
            (p.iter().copied().chain([0]).collect(), text)
        }).collect()
    }
}

/// The percentage on a curve of (millivolts, percent).
fn curve(mv: u16, points: &[(u16, u8)]) -> u8 {
    if mv <= points[0].0 {
        return points[0].1;
    }
    for pair in points.windows(2) {
        let ((a, low), (b, high)) = (pair[0], pair[1]);
        if mv <= b {
            return low + ((mv - a) as u32 * (high - low) as u32 / (b - a) as u32) as u8;
        }
    }
    100
}

// Approximate, from what G HUB shows for these voltages.
const HEADSET: [(u16, u8); 8] = [(3300, 0), (3600, 12), (3700, 30), (3760, 50), (3820, 66), (3925, 80), (3950, 85), (4100, 100)];
const KEYBOARD: [(u16, u8); 7] = [(3500, 0), (3700, 15), (3750, 30), (3800, 50), (3900, 70), (4000, 85), (4150, 100)];

fn logitech(all: &[(Vec<u16>, String)], product: &str, devices: &[u8], points: &[(u16, u8)]) -> Option<(u8, bool)> {
    for (path, _) in all.iter().filter(|p| p.1.contains("vid_046d") && p.1.contains(product)) {
        let Some(h) = Handle::open(path, 0xC000_0000, OVERLAPPED) else { continue };
        if !h.caps().is_some_and(|c| c.output == 20 && c.input == 20 && c.usage_page >= 0xff00) {
            continue;
        }
        for &d in devices {
            // Headsets: ADC measurement.
            if let Some(a) = h.find(d, 0x1f20).and_then(|at| h.ask(d, at, 0, [0, 0])) {
                if a[6] & 1 != 0 {
                    return Some((curve(u16::from_be_bytes([a[4], a[5]]), points), a[6] & 2 != 0));
                }
            }
            // Battery voltage, then the two that give a percentage.
            if let Some(a) = h.find(d, 0x1001).and_then(|at| h.ask(d, at, 0, [0, 0])) {
                return Some((curve(u16::from_be_bytes([a[4], a[5]]), points), a[6] & 0x80 != 0));
            }
            if let Some(a) = h.find(d, 0x1004).and_then(|at| h.ask(d, at, 1, [0, 0])) {
                return Some((a[4].min(100), (1..=3).contains(&a[6])));
            }
            if let Some(a) = h.find(d, 0x1000).and_then(|at| h.ask(d, at, 0, [0, 0])) {
                return Some((a[4].min(100), (1..=4).contains(&a[6])));
            }
        }
    }
    None
}

/// Viper Ultimate, on its dongle (007B) or its cable (007A).
fn razer(all: &[(Vec<u16>, String)]) -> Option<(u8, bool)> {
    let mine = |p: &str| p.contains("vid_1532") && (p.contains("pid_007b") || p.contains("pid_007a"));
    for (path, _) in all.iter().filter(|p| mine(&p.1)) {
        // No access rights: enough for feature reports, even on a mouse.
        let Some(h) = Handle::open(path, 0, 0) else { continue };
        if h.caps().is_none_or(|c| c.feature != 91) {
            continue;
        }
        let ask = |transaction: u8, command: u8| {
            let mut report = [0u8; 91];
            (report[2], report[6], report[7], report[8]) = (transaction, 2, 0x07, command);
            report[89] = report[3..89].iter().fold(0, |all, b| all ^ b);
            if unsafe { HidD_SetFeature(h.0, report.as_ptr().cast(), 91) } == 0 {
                return None;
            }
            std::thread::sleep(Duration::from_millis(80));
            let mut answer = [0u8; 91];
            let ok = unsafe { HidD_GetFeature(h.0, answer.as_mut_ptr().cast(), 91) } != 0;
            (ok && answer[1] == 2 && answer[7] == 0x07 && answer[8] == command).then_some(answer[10])
        };
        for transaction in [0x3f, 0x1f, 0xff] {
            if let Some(level) = ask(transaction, 0x80).filter(|l| *l > 0) {
                let percent = (level as u32 * 100 / 255) as u8;
                return Some((percent, ask(transaction, 0x84) == Some(1)));
            }
        }
    }
    None
}

/// One answer from G HUB's local WebSocket to a GET of `path`.
fn get(socket: &mut TcpStream, path: &str) -> Option<Value> {
    let ask = format!("{{\"msgId\":\"\",\"verb\":\"GET\",\"path\":\"{path}\"}}");
    // A short text frame. Clients must mask, and a mask of zeros changes nothing.
    let mut frame = vec![0x81, 0x80 | ask.len() as u8, 0, 0, 0, 0];
    frame.extend_from_slice(ask.as_bytes());
    socket.write_all(&frame).ok()?;
    // It greets and broadcasts too, so look for the answer to this path.
    for _ in 0..40 {
        let mut head = [0u8; 2];
        socket.read_exact(&mut head).ok()?;
        let len = match head[1] & 0x7f {
            126 => {
                let mut b = [0u8; 2];
                socket.read_exact(&mut b).ok()?;
                u16::from_be_bytes(b) as u64
            }
            127 => {
                let mut b = [0u8; 8];
                socket.read_exact(&mut b).ok()?;
                u64::from_be_bytes(b)
            }
            short => short as u64,
        };
        if len > 4 << 20 {
            return None;
        }
        let mut body = vec![0; len as usize];
        socket.read_exact(&mut body).ok()?;
        let Ok(mut answer) = serde_json::from_slice::<Value>(&body) else { continue };
        if answer["path"] == path {
            return Some(answer["payload"].take());
        }
    }
    None
}

/// What G HUB itself shows: the kind of device, its percentage and whether it charges.
fn ghub() -> Vec<(String, u8, bool)> {
    let read = || -> Option<Vec<(String, u8, bool)>> {
        let address = SocketAddr::from(([127, 0, 0, 1], 9010));
        let mut socket = TcpStream::connect_timeout(&address, Duration::from_millis(300)).ok()?;
        socket.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
        socket.write_all(b"GET / HTTP/1.1\r\nHost: localhost:9010\r\nOrigin: file://\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Protocol: json\r\n\r\n").ok()?;
        let mut header = vec![];
        while !header.ends_with(b"\r\n\r\n") && header.len() < 4096 {
            let mut byte = [0u8];
            socket.read_exact(&mut byte).ok()?;
            header.push(byte[0]);
        }
        if !header.starts_with(b"HTTP/1.1 101") {
            return None;
        }
        let list = get(&mut socket, "/devices/list")?;
        let mut all = vec![];
        for device in list["deviceInfos"].as_array()? {
            let (Some(id), Some(kind)) = (device["id"].as_str(), device["deviceType"].as_str()) else { continue };
            if let Some(state) = get(&mut socket, &format!("/battery/{id}/state")) {
                if let Some(percent) = state["percentage"].as_u64() {
                    all.push((kind.to_string(), percent.min(100) as u8, state["charging"].as_bool().unwrap_or(false)));
                }
            }
        }
        Some(all)
    };
    read().unwrap_or_default()
}

pub fn start() {
    std::thread::spawn(|| {
        // Devices already warned about.
        let mut warned: Vec<&str> = vec![];
        // Rounds in a row without an answer, and the last level, of each.
        let mut kept: [(u8, Option<Level>); 3] = Default::default();
        let mut shown = String::new();
        loop {
            let all = paths();
            let theirs = ghub();
            // A Logitech device is there only if it answers over USB; G HUB
            // remembers ones that are off. Its number beats the estimate.
            let exact = |kind: &str, own: Option<(u8, bool)>| {
                let found = theirs.iter().find(|t| t.0 == kind);
                own.map(|own| found.map_or((own.0, own.1, "estimate"), |t| (t.1, t.2, "G HUB")))
            };
            let found = [
                ("Viper Ultimate", Kind::Mouse, razer(&all).map(|r| (r.0, r.1, "mouse"))),
                ("G915", Kind::Keyboard, exact("KEYBOARD", logitech(&all, "pid_c547", &[1, 2, 3], &KEYBOARD))),
                ("PRO X", Kind::Headset, exact("HEADSET", logitech(&all, "pid_0aba", &[0xff], &HEADSET))),
            ];
            let mut now = vec![];
            let mut log = String::new();
            for ((name, kind, answer), (missed, last)) in found.into_iter().zip(kept.iter_mut()) {
                match answer {
                    Some((percent, charging, from)) => {
                        log += &format!("{name}: {percent}% charging={charging} ({from})\n");
                        (*missed, *last) = (0, Some(Level { name, percent, charging }));
                        if percent <= 20 && !charging && !warned.contains(&name) {
                            warned.push(name);
                            post(Event::Device(Device { name: name.into(), kind, maker: None, on: true, battery: Battery::of(percent), chosen: None }));
                        } else if percent > 25 || charging {
                            warned.retain(|w| *w != name);
                        }
                    }
                    None => {
                        log += &format!("{name}: no answer\n");
                        *missed = missed.saturating_add(1);
                        // One miss can be chance; two mean it is gone.
                        if *missed >= 2 {
                            *last = None;
                        }
                    }
                }
                now.extend(last.clone());
            }
            *LEVELS.lock().unwrap() = now;
            if line() != shown {
                shown = line();
                post(Event::Batteries);
            }
            let base = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
            let _ = std::fs::write(base.join("Skylight").join("battery.log"), log);
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}
