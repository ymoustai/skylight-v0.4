//! Spotify's Web API: what plays on any of the account's devices, and Liked Songs.
//! Off until a Client ID is in %APPDATA%\Windows Island\spotify-id.txt.

use super::media::{Art, Command};
use super::voice::{base64, noise, seal, sha256};
use super::web::{self, encode};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING};
use windows::Foundation::Uri;
use windows::Storage::Streams::RandomAccessStreamReference;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const REDIRECT: &str = "http://127.0.0.1:8898/callback";
const SCOPES: &str = "user-read-playback-state user-modify-playback-state user-library-read user-library-modify";

/// What the account is playing, wherever that is.
#[derive(Clone)]
pub struct Now {
    uri: String,
    pub title: String,
    pub artist: String,
    pub device: String,
    pub playing: bool,
    /// Seconds, as of `at`.
    pub position: f64,
    pub length: f64,
    pub at: Instant,
    pub art: Option<Arc<Art>>,
    liked: Option<bool>,
    liked_checked_at: Instant,
    shuffle: Option<bool>,
    repeat: Option<Repeat>,
    /// Of the device it plays on, when that can be changed.
    volume: Option<u32>,
}

/// Spotify's repeat modes, kept separate from generic media commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Off,
    Context,
    Track,
}

impl Repeat {
    fn api_value(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Context => "context",
            Self::Track => "track",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Context,
            Self::Context => Self::Track,
            Self::Track => Self::Off,
        }
    }
}

/// Current Spotify-only controls, available only for a matching Spotify track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controls {
    pub shuffle: bool,
    pub repeat: Repeat,
}

/// A Spotify Connect device of the account.
#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub current: bool,
}

enum Wish {
    /// Ask again now.
    Look,
    Transfer(String),
    Like(String, bool),
    Control(Command),
    Shuffle(bool),
    Repeat(Repeat),
    Volume(u32),
    Connect,
}

static NOW: Mutex<Option<Now>> = Mutex::new(None);
static WISHES: OnceLock<Sender<Wish>> = OnceLock::new();

pub fn now() -> Option<Now> {
    NOW.lock().unwrap().clone()
}

/// Higher resolution album artwork for the local Spotify media session.
pub fn art_for(title: &str, app: &str) -> Option<Arc<Art>> {
    if !app.to_lowercase().contains("spotify") {
        return None;
    }
    now().filter(|n| same(&n.title, title)).and_then(|n| n.art)
}

static DEVICES: Mutex<Vec<Device>> = Mutex::new(Vec::new());
/// The last title that did not match, so it is only asked about once.
static ASKED: Mutex<String> = Mutex::new(String::new());

/// Players and the Web API do not always write a title the same way.
fn same(a: &str, b: &str) -> bool {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    a == b || (!plain(a).is_empty() && plain(a) == plain(b))
}

fn wish(wish: Wish) {
    if let Some(send) = WISHES.get() {
        let _ = send.send(wish);
    }
}

static CONNECTED: AtomicBool = AtomicBool::new(false);
/// Counts likes that Spotify turned down.
static FAILS: AtomicU32 = AtomicU32::new(0);

pub fn fails() -> u32 {
    FAILS.load(Relaxed)
}

pub fn volume() -> Option<f32> {
    now()?.volume.map(|v| v as f32 / 100.0)
}

pub fn set_volume(to: f32) {
    let percent = (to.clamp(0.0, 1.0) * 100.0).round() as u32;
    if let Some(n) = NOW.lock().unwrap().as_mut() {
        n.volume = Some(percent);
    }
    wish(Wish::Volume(percent));
}

fn read_id() -> String {
    let id = std::fs::read_to_string(file("spotify-id.txt")).unwrap_or_default();
    // Some editors put a byte order mark first.
    id.trim_start_matches('\u{feff}').trim().to_string()
}

/// How the connection is doing, and whether it is good.
pub fn status() -> (&'static str, Option<bool>) {
    match (CONNECTED.load(Relaxed), read_id().is_empty()) {
        (true, _) => ("Connected", Some(true)),
        (false, true) => ("Copy your app's Client ID, then paste it here", None),
        (false, false) => ("Not connected. Press Connect and approve in the browser", Some(false)),
    }
}

/// Keeps a Client ID, if the text looks like one.
pub fn set_id(text: &str) {
    let id = text.trim();
    if id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit()) {
        let _ = std::fs::write(file("spotify-id.txt"), id);
    } else {
        note("the pasted text is not a Client ID");
    }
}

pub fn connect() {
    wish(Wish::Connect);
}

/// None when there is no like button to show. A Spotify player keeps its
/// button while the answer for a new song is on its way.
pub fn liked(title: &str, app: &str) -> Option<bool> {
    WISHES.get()?;
    let spotify = app.to_lowercase().contains("spotify");
    if !CONNECTED.load(Relaxed) {
        // Still shown once set up: pressing it signs in.
        return (spotify && !read_id().is_empty()).then_some(false);
    }
    let now = NOW.lock().unwrap();
    if let Some(n) = now.as_ref().filter(|n| same(&n.title, title)) {
        return n.liked.or(spotify.then_some(false));
    }
    if !spotify {
        return None;
    }
    let mut asked = ASKED.lock().unwrap();
    if *asked != title {
        *asked = title.into();
        let theirs = now.as_ref().map_or("nothing", |n| n.title.as_str());
        note(&format!("player has '{title}', Spotify reports '{theirs}'"));
        wish(Wish::Look);
    }
    Some(false)
}

/// False when the press could not be acted on, so the heart must not change.
pub fn toggle_like(title: &str) -> bool {
    if !CONNECTED.load(Relaxed) {
        note("like pressed while not connected, signing in");
        connect();
        return false;
    }
    let mut now = NOW.lock().unwrap();
    let Some(n) = now.as_mut().filter(|n| same(&n.title, title)) else {
        note(&format!("like ignored, Spotify does not report '{title}'"));
        wish(Wish::Look);
        return false;
    };
    let Some(liked) = n.liked else {
        note("like ignored, liked state unknown");
        return false;
    };
    n.liked = Some(!liked);
    wish(Wish::Like(n.uri.clone(), !liked));
    true
}

/// As last reported; also asks for a fresh list.
pub fn devices() -> Vec<Device> {
    wish(Wish::Look);
    DEVICES.lock().unwrap().clone()
}

pub fn transfer(id: String) {
    wish(Wish::Transfer(id));
}

pub fn control(command: Command) {
    if let Some(send) = WISHES.get() {
        let _ = send.send(Wish::Control(command));
    }
}

/// Returns Spotify controls only when the visible Spotify track matches the
/// account's current Web API playback state. This also supports Spotify's local
/// Windows session while still sending these controls through the Web API.
pub fn controls_for(title: &str, app: &str) -> Option<Controls> {
    if !app.to_lowercase().contains("spotify") {
        return None;
    }
    let now = NOW.lock().unwrap();
    let now = now.as_ref().filter(|n| same(&n.title, title))?;
    Some(Controls {
        shuffle: now.shuffle?,
        repeat: now.repeat?,
    })
}

pub fn set_shuffle(enabled: bool) {
    if NOW.lock().unwrap().is_some() {
        wish(Wish::Shuffle(enabled));
    }
}

pub fn set_repeat(repeat: Repeat) {
    if NOW.lock().unwrap().is_some() {
        wish(Wish::Repeat(repeat));
    }
}

fn file(name: &str) -> PathBuf {
    let base = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
    let path = base.join("Windows Island").join(name);
    let old = base.join("Skylight").join(name);
    if !path.exists() && old.is_file() {
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = std::fs::copy(old, &path);
    }
    path
}

/// One line per step, in %APPDATA%\Windows Island\spotify.log. Never holds tokens.
fn note(text: &str) {
    let log = std::fs::OpenOptions::new().create(true).append(true).open(file("spotify.log"));
    if let Ok(mut log) = log {
        let _ = writeln!(log, "{text}");
    }
}

/// `media` is told to look again after each answer.
pub fn start(media: Sender<Command>, side: u32) {
    let _ = std::fs::remove_file(file("spotify.log"));
    let (send, receive) = channel();
    if WISHES.set(send).is_err() {
        return;
    }
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let kept = std::fs::read(file("spotify.key")).ok().and_then(|d| seal(&d, false).ok());
        let mut account = Account {
            id: read_id(), access: String::new(), until: Instant::now(), refresh: String::new(),
            library_retry_after: Instant::now(), library_quota_logged: false,
        };
        note(&format!("Client ID: {} characters (expected 32)", account.id.len()));
        match kept.and_then(|d| String::from_utf8(d).ok()) {
            Some(refresh) => account.refresh = refresh,
            None if !account.id.is_empty() => account.sign_in(),
            None => {}
        }
        let mut polls = 0u32;
        let mut pause = Duration::ZERO;
        loop {
            CONNECTED.store(!account.refresh.is_empty(), Relaxed);
            match receive.recv_timeout(pause) {
                Err(RecvTimeoutError::Disconnected) => return,
                Ok(Wish::Look) => account.list_devices(),
                Ok(Wish::Connect) => {
                    account.id = read_id();
                    account.refresh.clear();
                    account.access.clear();
                    if !account.id.is_empty() {
                        account.sign_in();
                    }
                }
                Ok(wish) => {
                    account.grant(wish);
                    // Spotify takes a moment to report the change.
                    std::thread::sleep(Duration::from_millis(400));
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
            CONNECTED.store(!account.refresh.is_empty(), Relaxed);
            if account.refresh.is_empty() {
                pause = Duration::from_secs(3600);
                continue;
            }
            polls = polls.wrapping_add(1);
            if polls % 4 == 1 {
                account.list_devices();
            }
            pause = if account.poll(side) { Duration::from_secs(4) } else { Duration::from_secs(30) };
            // Only asks the media thread to report again.
            let _ = media.send(Command::Refresh(usize::MAX, super::media::What::Time));
        }
    });
}

struct Account {
    id: String,
    access: String,
    until: Instant,
    refresh: String,
    library_retry_after: Instant,
    library_quota_logged: bool,
}

impl Account {
    /// Login in the browser (PKCE, so there is no client secret).
    fn sign_in(&mut self) {
        let Ok(listener) = TcpListener::bind("127.0.0.1:8898") else {
            return note("port 8898 is taken, cannot sign in");
        };
        note("opening the browser to sign in");
        let mut random = [0u8; 48];
        noise(&mut random);
        let verifier = base64(&random);
        noise(&mut random);
        let state = base64(&random[..12]);
        let address = format!(
            "https://accounts.spotify.com/authorize?response_type=code&client_id={}&redirect_uri={}&scope={}&state={state}&code_challenge_method=S256&code_challenge={}",
            encode(&self.id), encode(REDIRECT), encode(SCOPES), base64(&sha256(verifier.as_bytes())),
        );
        unsafe {
            ShellExecuteW(None, w!("open"), &HSTRING::from(address), None, None, SW_SHOWNORMAL);
        }
        let _ = listener.set_nonblocking(true);
        let until = Instant::now() + Duration::from_secs(180);
        while Instant::now() < until {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(200));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let mut buffer = [0u8; 4096];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]);
            let query = request.split_whitespace().nth(1).and_then(|p| p.strip_prefix("/callback?"));
            let Some(query) = query else { continue };
            let value = |name: &str| query.split('&').find_map(|p| p.strip_prefix(name));
            if value("state=") != Some(state.as_str()) {
                continue;
            }
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\nDone. You can close this tab.");
            if let Some(code) = value("code=") {
                self.token(&[
                    ("grant_type", "authorization_code"), ("code", code),
                    ("redirect_uri", REDIRECT), ("code_verifier", &verifier),
                ]);
            }
            return;
        }
    }

    fn token(&mut self, fields: &[(&str, &str)]) {
        let mut form = format!("client_id={}", encode(&self.id));
        for (key, value) in fields {
            form += &format!("&{key}={}", encode(value));
        }
        let (status, body, _) = match web::call("POST", "accounts.spotify.com", "/api/token", None, Some(&form)) {
            Ok(answer) => answer,
            Err(error) => return note(&format!("token request failed: {error}")),
        };
        let Ok(answer) = serde_json::from_slice::<Value>(&body) else { return };
        note(&format!("token answer: {status} {}", answer["error"].as_str().unwrap_or_default()));
        if status != 200 {
            // Revoked or expired: sign in again at the next start.
            if answer["error"] == "invalid_grant" {
                self.refresh.clear();
                let _ = std::fs::remove_file(file("spotify.key"));
            }
            return;
        }
        self.access = answer["access_token"].as_str().unwrap_or_default().into();
        self.until = Instant::now() + Duration::from_secs(answer["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60));
        if let Some(refresh) = answer["refresh_token"].as_str() {
            self.refresh = refresh.into();
            if let Ok(locked) = seal(refresh.as_bytes(), true) {
                let _ = std::fs::write(file("spotify.key"), locked);
            }
        }
    }

    fn api(&mut self, method: &str, path: &str, body: Option<&str>) -> Option<(u32, Vec<u8>, Option<u64>)> {
        if self.refresh.is_empty() {
            return None;
        }
        if self.access.is_empty() || Instant::now() >= self.until {
            let refresh = self.refresh.clone();
            self.token(&[("grant_type", "refresh_token"), ("refresh_token", &refresh)]);
        }
        let answer = web::call(method, "api.spotify.com", path, Some(&self.access), body);
        let name = path.split('?').next().unwrap_or(path);
        match &answer {
            Ok((429, _body, _)) if name == "/v1/me/library/contains" && self.library_quota_logged => {}
            Ok((status @ 400.., body, _)) => {
                note(&format!("{method} {name}: {status} {}", String::from_utf8_lossy(body)))
            }
            Err(error) => note(&format!("{method} {name}: {error}")),
            Ok((status, _, _)) if method != "GET" => note(&format!("{method} {name}: {status}")),
            Ok(_) => {}
        }
        answer.ok()
    }

    fn list_devices(&mut self) {
        let Some((200, body, _)) = self.api("GET", "/v1/me/player/devices", None) else { return };
        let Ok(answer) = serde_json::from_slice::<Value>(&body) else { return };
        let found = answer["devices"].as_array().into_iter().flatten().filter_map(|d| {
            Some(Device {
                id: d["id"].as_str()?.into(),
                name: d["name"].as_str()?.into(),
                current: d["is_active"].as_bool().unwrap_or(false),
            })
        });
        *DEVICES.lock().unwrap() = found.collect();
    }

    fn grant(&mut self, wish: Wish) {
        let mut body = None;
        let like = match &wish {
            Wish::Like(uri, on) => Some((uri.clone(), *on)),
            _ => None,
        };
        let (method, path) = match wish {
            Wish::Look | Wish::Connect => return,
            Wish::Volume(percent) => ("PUT", format!("/v1/me/player/volume?volume_percent={percent}")),
            Wish::Transfer(id) => {
                let playing = now().is_some_and(|n| n.playing);
                body = Some(serde_json::json!({ "device_ids": [id], "play": playing }).to_string());
                ("PUT", "/v1/me/player".into())
            }
            Wish::Like(uri, on) => (if on { "PUT" } else { "DELETE" }, format!("/v1/me/library?uris={}", encode(&uri))),
            Wish::Shuffle(enabled) => ("PUT", format!("/v1/me/player/shuffle?state={enabled}")),
            Wish::Repeat(repeat) => ("PUT", format!("/v1/me/player/repeat?state={}", repeat.api_value())),
            Wish::Control(Command::Toggle) => {
                let playing = now().is_some_and(|n| n.playing);
                ("PUT", format!("/v1/me/player/{}", if playing { "pause" } else { "play" }))
            }
            Wish::Control(Command::Next) => ("POST", "/v1/me/player/next".into()),
            Wish::Control(Command::Previous) => ("POST", "/v1/me/player/previous".into()),
            Wish::Control(Command::Seek(to)) => ("PUT", format!("/v1/me/player/seek?position_ms={}", (to * 1000.0) as u64)),
            Wish::Control(_) => return,
        };
        let done = self.api(method, &path, body.as_deref()).is_some_and(|(status, _, _)| status < 300);
        if let (Some((uri, on)), false) = (like, done) {
            if let Some(n) = NOW.lock().unwrap().as_mut().filter(|n| n.uri == uri) {
                n.liked = Some(!on);
            }
            FAILS.fetch_add(1, Relaxed);
        }
    }

    /// False when it is worth waiting longer before the next look.
    fn poll(&mut self, side: u32) -> bool {
        let Some((status, body, _)) = self.api("GET", "/v1/me/player", None) else { return false };
        // Nothing is playing anywhere.
        if status == 204 {
            *NOW.lock().unwrap() = None;
            return true;
        }
        if status != 200 {
            return false;
        }
        let Ok(player) = serde_json::from_slice::<Value>(&body) else { return false };
        let item = &player["item"];
        let (Some(uri), Some(title)) = (item["uri"].as_str(), item["name"].as_str()) else {
            *NOW.lock().unwrap() = None;
            return true;
        };
        let before = now().filter(|n| n.uri == uri);
        let mut liked = before.as_ref().and_then(|n| n.liked);
        let mut liked_checked_at = before.as_ref().map_or(Instant::now(), |n| n.liked_checked_at);
        let should_check_like = liked.is_none() || liked_checked_at.elapsed() >= Duration::from_secs(600);
        if should_check_like && Instant::now() >= self.library_retry_after {
            liked_checked_at = Instant::now();
            let path = format!("/v1/me/library/contains?uris={}", encode(uri));
            if let Some((status, body, retry_after)) = self.api("GET", &path, None) {
                if status == 200 {
                    liked = serde_json::from_slice::<Value>(&body).ok().and_then(|v| v[0].as_bool());
                    self.library_quota_logged = false;
                } else if status == 429 {
                    let seconds = retry_after.unwrap_or(3600).clamp(60, 86_400);
                    self.library_retry_after = Instant::now() + Duration::from_secs(seconds);
                    if !self.library_quota_logged {
                        note(&format!("Spotify library lookup paused for {seconds} seconds after HTTP 429"));
                        self.library_quota_logged = true;
                    }
                }
            }
        }
        // Use Spotify's largest cover and enough pixels for the expanded player.
        let art = before.and_then(|n| n.art).or_else(|| {
            let images = &item["album"]["images"];
            let image = images.as_array()?.iter()
                .filter(|image| image["url"].as_str().is_some())
                .max_by_key(|image| image["width"].as_u64().unwrap_or(0))?;
            let url = image["url"].as_str()?;
            let from = Uri::CreateUri(&HSTRING::from(url)).ok()?;
            let from = RandomAccessStreamReference::CreateFromUri(&from).ok()?;
            super::media::decode(&from.into(), side.max(1024)).ok().map(Arc::new)
        });
        let artists = item["artists"].as_array().map(|a| {
            a.iter().filter_map(|a| a["name"].as_str()).collect::<Vec<_>>().join(", ")
        });
        *NOW.lock().unwrap() = Some(Now {
            uri: uri.into(),
            title: title.into(),
            artist: artists.unwrap_or_default(),
            device: player["device"]["name"].as_str().unwrap_or_default().into(),
            playing: player["is_playing"].as_bool().unwrap_or(false),
            position: player["progress_ms"].as_f64().unwrap_or(0.0) / 1000.0,
            length: item["duration_ms"].as_f64().unwrap_or(0.0) / 1000.0,
            at: Instant::now(),
            art,
            liked,
            liked_checked_at,
            volume: player["device"]["volume_percent"].as_u64()
                .filter(|_| player["device"]["supports_volume"].as_bool() != Some(false))
                .map(|v| v.min(100) as u32),
            shuffle: player["shuffle_state"].as_bool(),
            repeat: match player["repeat_state"].as_str() {
                Some("off") => Some(Repeat::Off),
                Some("context") => Some(Repeat::Context),
                Some("track") => Some(Repeat::Track),
                _ => None,
            },
        });
        true
    }
}
