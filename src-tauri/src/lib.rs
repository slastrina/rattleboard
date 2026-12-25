pub mod agents;
mod community;
mod calls;
mod focus;
mod fullscreen;
mod notify;
mod saver;
mod updates;

// The board engine, shared with Rattleboard Web (crates/rattleboard-core).
use rattleboard_core::{boards, plugins, secrets, send, sequence, server, settings, sources, vestaboard};
pub(crate) use rattleboard_core::now_ms;

use boards::SavedBoard;
use rattleboard_core::dots::Dots;
use sequence::Sequence;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use settings::{NotifyApp, Point, Settings};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalRect, PhysicalSize, RunEvent,
    State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tokio::sync::Notify;
use vestaboard::{Grid, Transition};

/// Transparent margin around the board inside its window, so the drop shadow isn't clipped.
const SHADOW: f64 = 36.0;
/// Gap between the board and the screen edge when parked in a corner (from the design).
const MARGIN: f64 = 20.0;
const HISTORY_MAX: usize = 12;
const RECENT_MAX: usize = 50;
const TRAY_W: f64 = 336.0;
const TRAY_PAD: f64 = 14.0;
/// Rattleboard's page, linked from the tray menu, Settings and full screen
const SITE: &str = "https://www.iokig.com/rattleboard";
const KOFI: &str = "https://ko-fi.com/slastrina";

#[cfg(target_os = "macos")]
const OS: &str = "mac";
#[cfg(target_os = "windows")]
const OS: &str = "win";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const OS: &str = "linux";

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct HistoryEntry {
    id: i64,
    at: i64,
    /// Where it came from: "Claude Code via MCP", "API server", "Compose", "Sequence", a source
    src: String,
    layout: Grid,
    /// The web address it came with, if any (a feed story's page, a notification's link)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link: Option<String>,
}

/// A message sent from Compose, for its Recent list.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct RecentEntry {
    at: i64,
    target_name: String,
    layout: Grid,
}

#[derive(Default)]
struct Runtime {
    layout: Option<Grid>,
    /// A layout chosen from history ("Flip again"); cleared by the next real change.
    display: Option<Grid>,
    msg_id: Option<String>,
    /// How the flaps of the current message start
    transition: Transition,
    seq: u64,
    conn: String,
    error: Option<String>,
    last_checked: Option<i64>,
    last_change_at: Option<i64>,
    unread: bool,
    history: Vec<HistoryEntry>,
    /// A mirror card in the Sources rotation can be newer than the message history.
    last_mirror_card: Option<Grid>,
    /// The last message read from the mirrored board, kept apart from what's on screen
    /// so a message sent to the API server isn't mistaken for a change on the real board.
    remote_id: Option<String>,
    remote_layout: Option<Grid>,
    api_seq: u64,
    tray_hidden_at: Option<Instant>,
    drag_origin: Option<PhysicalPosition<i32>>,
    /// Why the last sequence stopped early, if it did
    play_error: Option<String>,
    /// The display full screen covers: its position and size
    covered: Option<(i32, i32, u32, u32)>,
    /// What was on the board when a source's alert interrupted it, to put back afterwards
    alert_return: Option<(Grid, Transition, Option<String>)>,
    /// The web address of the message on the board, and of a history entry shown instead
    link: Option<String>,
    display_link: Option<String>,
    /// A timed notification on the board, and what goes back when it's over
    notice: Option<NoticeUp>,
    /// Focus / Do Not Disturb as last read (see focus.rs)
    focus: focus::Status,
    /// Messages that didn't pop up during the Focus, for the summary when it ends
    held: focus::Held,
    /// "3 messages while you were focused", while that summary is up
    focus_summary: Option<String>,
    /// What's on the board came as an alert (it was let through a Focus, sound and all)
    shown_alert: bool,
    /// Messages from outside waiting for the rotation's card that just popped up: the
    /// latest one's number (see `after_card`)
    waiting: u64,
    /// The last picture asked about, and its key (working it out reads the whole picture)
    dots_key: Mutex<Option<(Arc<Dots>, String)>>,
}

fn dots_key(last: &Mutex<Option<(Arc<Dots>, String)>>, d: &Arc<Dots>) -> String {
    let mut last = last.lock().unwrap();
    match &*last {
        Some((have, key)) if Arc::ptr_eq(have, d) => key.clone(),
        _ => {
            let key = d.key();
            *last = Some((d.clone(), key.clone()));
            key
        }
    }
}

/// A timed notification showing (see `show_notice`).
struct NoticeUp {
    id: String,
    /// What it covered: the layout, how its flaps start, its message id and its link
    back: (Grid, Transition, Option<String>, Option<String>),
}

struct Secrets {
    local_key: String,
    cloud_token: String,
    server_key: String,
}

impl Runtime {
    fn last_replay(&self) -> Option<(&Grid, Option<&str>)> {
        if let Some(grid) = &self.last_mirror_card {
            return Some((grid, None));
        }
        self.history.first().map(|h| (&h.layout, h.link.as_deref()))
    }
}

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct ServerStatus {
    running: bool,
    error: Option<String>,
    /// Base URLs apps can use, e.g. http://192.168.1.20:7070
    urls: Vec<String>,
}

/// A sequence this computer is playing, on this board or on a real Vestaboard.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Playing {
    /// "this" or a saved board's id
    target: String,
    target_name: String,
    /// What the user picked: this board, a board, a group or all, so the tray can show a
    /// group's players together
    via: String,
    via_name: String,
    #[serde(flatten)]
    status: server::SequenceStatus,
}

struct Player {
    info: Playing,
    task: tauri::async_runtime::JoinHandle<()>,
}

/// Notification forwarding, which only Windows supports.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct NotifyInfo {
    supported: bool,
    /// "allowed" | "denied" | "unspecified" | "unavailable"
    access: String,
    /// Apps seen sending notifications since launch
    apps: Vec<NotifyApp>,
}

struct AppState {
    settings: Mutex<Settings>,
    rt: Mutex<Runtime>,
    secrets: Mutex<Secrets>,
    http: reqwest::Client,
    wake: Notify,
    server: Mutex<Option<server::Handle>>,
    /// The screen saver's local feed, while it's installed (saver.rs)
    saver: Mutex<Option<saver::Feed>>,
    server_status: Mutex<ServerStatus>,
    advert: Mutex<Option<boards::Advert>>,
    boards: Mutex<Vec<SavedBoard>>,
    /// Saved boards' keys, read from the credential store when first needed
    board_keys: Mutex<HashMap<String, String>>,
    players: Mutex<HashMap<String, Player>>,
    groups: Mutex<Vec<send::Group>>,
    /// When each real board may next take a message (see `queue_turn`)
    sent_at: Mutex<HashMap<String, Instant>>,
    notify: Mutex<NotifyInfo>,
    /// Sources: the rotation of plugin cards (see sources.rs)
    sources: Arc<sources::Engine>,
    /// Saved boards the sources engine drives as a hub, and how each is doing
    hub: Mutex<HashMap<String, HubTarget>>,
    settings_path: PathBuf,
    history_path: PathBuf,
    boards_path: PathBuf,
    drafts_path: PathBuf,
    recent_path: PathBuf,
    groups_path: PathBuf,
    /// This computer's name, as in the pair QR code and `/rattleboard/info`
    device: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    os: &'static str,
    version: &'static str,
    settings: Settings,
    /// Where clicking the board goes, for what's on it now
    link: Option<String>,
    /// The board's size, from its preset or custom size
    rows: usize,
    cols: usize,
    display: Grid,
    /// Changes with the picture that goes with `display`, which the board window asks for
    /// itself (`board_dots`): it can be large, and this goes to every window all the time
    dots_key: Option<String>,
    has_layout: bool,
    last_replay: Option<Grid>,
    transition: Transition,
    seq: u64,
    conn: String,
    error: Option<String>,
    last_checked: Option<i64>,
    last_change_at: Option<i64>,
    unread: bool,
    history: Vec<HistoryEntry>,
    has_local_key: bool,
    has_cloud_token: bool,
    server: ServerStatus,
    boards: Vec<SavedBoard>,
    groups: Vec<send::Group>,
    playing: Vec<Playing>,
    play_error: Option<String>,
    notify: NotifyInfo,
    sources: sources::Status,
    /// False on a Linux desktop with no tray (see `fullscreen::linux::tray_available`)
    has_tray: bool,
    update: UpdateInfo,
    /// Updates offered for plugins installed from Community plugins (see community.rs)
    plugin_updates: usize,
    focus: FocusInfo,
}

/// Focus / Do Not Disturb, for Settings, the tray and the board.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct FocusInfo {
    #[serde(flatten)]
    status: focus::Status,
    /// A Focus is on, or a call or slideshow that counts as one
    quiet: bool,
    /// Pop-ups are being held now
    holding: bool,
    /// The flaps are silent now
    muted: bool,
    /// Messages held so far
    held: usize,
    summary: Option<String>,
}

/// What a message does now: as the Focus rules say, unless pop-ups are paused from the tray.
fn decide(s: &Settings, rt: &Runtime, alert: bool) -> focus::Decision {
    if s.paused() {
        return focus::PAUSED;
    }
    let rules = focus_rules(s);
    focus::decide(rules, rt.focus.quiet(rules), alert, s.fullscreen())
}

fn focus_rules(s: &Settings) -> focus::Rules {
    focus::Rules { mode: focus::Mode::of(&s.focus_mode), alerts_through: s.focus_alerts, fullscreen_obeys: s.focus_fullscreen, calls: s.focus_calls }
}

fn focus_info(s: &Settings, rt: &Runtime) -> FocusInfo {
    let rules = focus_rules(s);
    let on = rt.focus.quiet(rules);
    let quiet = decide(s, rt, false);
    FocusInfo {
        status: rt.focus.clone(),
        quiet: on,
        holding: quiet.held,
        muted: !decide(s, rt, rt.shown_alert).sound,
        held: rt.held.count,
        summary: rt.focus_summary.clone(),
    }
}

/// A newer release, for the tray's "Update available" item and Settings.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UpdateInfo {
    /// The newer version, when automatic checks are on and found one
    available: Option<String>,
    /// Installed with the Homebrew cask, so `brew upgrade` is the way to update
    homebrew: bool,
    /// How this copy updates: "install" | "homebrew" | "download" (see `updates::how`)
    how: &'static str,
}

/// Whether the tray icon was put up, set once at launch.
static HAS_TRAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// This computer's name as people know it ("Sam's MacBook").
fn device_name() -> String {
    #[cfg(target_os = "macos")]
    let name = std::process::Command::new("scutil")
        .args(["--get", "ComputerName"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok());
    #[cfg(not(target_os = "macos"))]
    let name = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        // Linux desktops rarely export HOSTNAME.
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok());
    name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Rattleboard".into())
}

/// Debug builds only: RATTLEBOARD_PROFILE=<name> keeps settings and keys apart from the real
/// ones, in config and data folders of its own (keys in a file there, see `secrets.rs`), for
/// trying changes out without touching them.
pub(crate) fn profile() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var("RATTLEBOARD_PROFILE").ok().filter(|p| !p.is_empty())
}

fn profile_dir(dir: PathBuf) -> PathBuf {
    match (profile(), dir.file_name()) {
        (Some(p), Some(name)) => dir.with_file_name(format!("{}.{p}", name.to_string_lossy())),
        _ => dir,
    }
}

fn blank(s: &Settings) -> Grid {
    let (r, c) = s.dims();
    vec![vec![0; c]; r].into()
}

fn snapshot(st: &AppState) -> Snapshot {
    let s = st.settings.lock().unwrap().clone();
    let rt = st.rt.lock().unwrap();
    let sec = st.secrets.lock().unwrap();
    let display = rt.display.clone().or_else(|| rt.layout.clone()).unwrap_or_else(|| blank(&s));
    // An adaptive board is the size of whatever it shows.
    let (rows, cols) = if s.adaptive { vestaboard::dims_of(&display) } else { s.dims() };
    Snapshot {
        os: OS,
        version: env!("CARGO_PKG_VERSION"),
        link: if rt.display.is_some() { rt.display_link.clone() } else { rt.link.clone() },
        dots_key: display.dots.as_ref().map(|d| dots_key(&rt.dots_key, d)),
        display,
        has_layout: rt.layout.is_some(),
        last_replay: rt.last_replay().map(|(grid, _)| grid.clone()),
        transition: rt.transition.clone(),
        rows,
        cols,
        seq: rt.seq,
        conn: if rt.conn.is_empty() { "idle".into() } else { rt.conn.clone() },
        error: rt.error.clone(),
        last_checked: rt.last_checked,
        last_change_at: rt.last_change_at,
        unread: rt.unread,
        history: rt.history.clone(),
        has_local_key: !sec.local_key.is_empty(),
        has_cloud_token: !sec.cloud_token.is_empty(),
        server: st.server_status.lock().unwrap().clone(),
        boards: st.boards.lock().unwrap().clone(),
        groups: st.groups.lock().unwrap().clone(),
        playing: st.players.lock().unwrap().values().map(|p| p.info.clone()).collect(),
        play_error: rt.play_error.clone(),
        notify: st.notify.lock().unwrap().clone(),
        sources: st.sources.status(),
        has_tray: HAS_TRAY.load(std::sync::atomic::Ordering::Relaxed),
        update: UpdateInfo {
            available: (s.update_check && rattleboard_core::update::is_newer(&s.update_latest, env!("CARGO_PKG_VERSION"))).then(|| s.update_latest.clone()),
            homebrew: updates::from_homebrew(),
            how: updates::how(),
        },
        plugin_updates: if s.plugin_update_check { community::offered() } else { 0 },
        focus: focus_info(&s, &rt),
        settings: s,
    }
}

fn broadcast(app: &AppHandle) {
    let st = app.state::<AppState>();
    let _ = app.emit("rb://state", snapshot(&st));
    refresh_tray_icon(app);
}

fn save_history(st: &AppState) {
    let rt = st.rt.lock().unwrap();
    if let Some(dir) = st.history_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(s) = serde_json::to_string(&rt.history) {
        let _ = std::fs::write(&st.history_path, s);
    }
}

// ---------------------------------------------------------------- polling

async fn check(app: &AppHandle) -> Result<Grid, String> {
    let st = app.state::<AppState>();
    let (source, host) = {
        let s = st.settings.lock().unwrap();
        (s.source.clone(), s.host.clone())
    };
    let (key, token) = {
        let sec = st.secrets.lock().unwrap();
        (sec.local_key.clone(), sec.cloud_token.clone())
    };
    let res = match source.as_str() {
        "virtual" => {
            // Nothing to mirror: the board shows what apps send to the API server.
            let mut rt = st.rt.lock().unwrap();
            let s = st.settings.lock().unwrap();
            rt.last_checked = Some(now_ms());
            let (ok, err) = if !s.server_enabled {
                ("error", Some("Turn on the API server in Settings → API".to_string()))
            } else {
                match st.server_status.lock().unwrap().error.clone() {
                    Some(e) => ("error", Some(e)),
                    None => ("ok", None),
                }
            };
            rt.conn = ok.into();
            rt.error = err.clone();
            let layout = rt.layout.clone().unwrap_or_else(|| blank(&s));
            drop((rt, s));
            broadcast(app);
            return match err {
                Some(e) => Err(e),
                None => Ok(layout),
            };
        }
        "demo" => {
            let (rows, cols) = st.settings.lock().unwrap().dims();
            let secs = (now_ms() / 1000) as u64;
            Ok(vestaboard::demo(rows, cols, (secs / vestaboard::DEMO_EVERY_SECS) as usize))
        }
        "cloud" => vestaboard::read_cloud(&st.http, &token).await,
        _ => match vestaboard::read_local(&st.http, &host, &key).await {
            Ok(r) if st.settings.lock().unwrap().dots() => {
                // Another Rattleboard's picture, too (a Vestaboard just has none).
                let have = st.rt.lock().unwrap().remote_layout.as_ref().and_then(|g| g.dots.clone());
                let layout = boards::read_dots(&st.http, &vestaboard::base_url(&host, 7000), &key, r.layout, have.as_ref()).await;
                Ok(vestaboard::Reading { layout, id: r.id })
            }
            r => r,
        },
    };

    let reading = match res {
        Ok(r) => r,
        Err(e) => {
            {
                let mut rt = st.rt.lock().unwrap();
                rt.conn = "error".into();
                rt.error = Some(e.clone());
                rt.last_checked = Some(now_ms());
            }
            broadcast(app);
            return Err(e);
        }
    };

    let changed = {
        let mut rt = st.rt.lock().unwrap();
        rt.conn = "ok".into();
        rt.error = None;
        rt.last_checked = Some(now_ms());
        let changed = match (&reading.id, &rt.remote_id) {
            (Some(new), Some(old)) => new != old,
            _ => rt.remote_layout.as_ref() != Some(&reading.layout),
        };
        rt.remote_id = reading.id.clone();
        rt.remote_layout = Some(reading.layout.clone());
        changed
    };
    let src = match source.as_str() {
        "cloud" => "Cloud API",
        "demo" => "Demo",
        _ => "Local API",
    };
    if changed {
        show_message(app, reading.layout.clone(), reading.id, src, Transition::default(), None);
    } else {
        broadcast(app);
    }
    Ok(reading.layout)
}

/// Puts a new message on the virtual board: history, unread dot, and the flip. It holds the
/// sources rotation for a while (see `sources::Engine::note_message`).
fn show_message(app: &AppHandle, layout: Grid, id: Option<String>, src: &str, tr: Transition, link: Option<String>) {
    put_on_board(app, layout, id, src, tr, Shown::Message, link);
}

/// A notification for this board (`POST /rattleboard/notify`, agents, forwarded system
/// notifications): it ends a running sequence and is shown once. Returns its id.
fn notify_here(app: &AppHandle, n: server::Notice) -> String {
    let id = next_id(app, "note");
    stop_player(app, HERE);
    let (a, i) = (app.clone(), id.clone());
    after_card(app, move || show_notice(&a, i, n));
    id
}

/// Runs `f` (putting a message from outside on the board) on the main thread, where windows
/// must be touched: at once, or once the rotation's card that just popped up has had its
/// pop-up time. Of the messages that arrive meanwhile only the latest goes up.
fn after_card(app: &AppHandle, f: impl FnOnce() + Send + 'static) {
    let st = app.state::<AppState>();
    let wait = st.sources.wait_for_card(now_ms());
    let n = {
        let mut rt = st.rt.lock().unwrap();
        rt.waiting += 1;
        rt.waiting
    };
    if wait == 0 {
        let _ = app.run_on_main_thread(f);
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(wait as u64)).await;
        if app.state::<AppState>().rt.lock().unwrap().waiting == n {
            let _ = app.run_on_main_thread(f);
        }
    });
}

/// Shows a notification. One that stays is a message like any other, labelled with who sent
/// it. A timed one interrupts like a source's alert: it goes in the history once, doesn't
/// hold the Sources rotation, and when its time is up whatever it covered goes back quietly
/// (no history entry, no pop-up), so nothing about it is ever shown again as a new message.
/// A second one while the first is up replaces it, still going back to what was there first.
fn show_notice(app: &AppHandle, id: String, n: server::Notice) {
    let Some(secs) = n.seconds else {
        put_on_board_as(app, n.layout, Some(id), &n.source, n.tr, Shown::Message, n.link, n.alert);
        return;
    };
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    let flip = {
        let mut rt = st.rt.lock().unwrap();
        let from = rt.display.clone().or_else(|| rt.layout.clone()).unwrap_or_else(|| blank(&s));
        let back = match rt.notice.take() {
            Some(up) => up.back,
            None => (rt.layout.clone().unwrap_or_else(|| blank(&s)), rt.transition.clone(), rt.msg_id.clone(), rt.link.clone()),
        };
        rt.notice = Some(NoticeUp { id: id.clone(), back });
        rattleboard_core::dots::change_ms(s.dots(), &from, &n.layout, &n.tr, s.speed)
    };
    // Counted, like a sequence frame's hold, from when the flaps finish.
    let ms = flip + secs * 1000;
    st.sources.begin_notice(now_ms(), ms as i64);
    put_on_board_as(app, n.layout, Some(id.clone()), &n.source, n.tr, Shown::Notice, n.link, n.alert);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(ms)).await;
        let a = app.clone();
        let _ = app.run_on_main_thread(move || end_notice(&a, &id));
    });
}

/// A notification's time is up: what it covered goes back, if nothing has replaced it since.
fn end_notice(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    let back = {
        let mut rt = st.rt.lock().unwrap();
        match &rt.notice {
            Some(up) if up.id == id => rt.notice.take().map(|up| up.back),
            _ => None,
        }
    };
    let Some((layout, tr, msg_id, link)) = back else { return };
    // A notification of the very picture that was up leaves nothing to put back (putting
    // it back would replay its flaps).
    let same = st.rt.lock().unwrap().layout.as_ref() == Some(&layout);
    if !same {
        let msg_id = msg_id.or_else(|| Some(next_id(app, "msg")));
        put_on_board(app, layout, msg_id, "Notification", tr, Shown::Restore, link);
    }
    st.sources.end_notice(now_ms());
}

/// How something gets onto this board.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shown {
    /// A message from outside the engine: Compose, the API, a sequence, the mirrored board
    Message,
    /// The rotation's next card, or a live card re-drawn: no pop-up, no history
    Ambient,
    /// A mirror in the rotation, available for replay without adding a history entry.
    Mirror,
    /// A source's alert, or its once-a-day message: pops up and goes in the history
    Alert,
    /// A timed notification (see `show_notice`): pops up and goes in the history like an
    /// alert, and like one never holds the rotation
    Notice,
    /// What was there before an alert or a notification: no pop-up, no history
    Restore,
}

fn put_on_board(app: &AppHandle, layout: Grid, id: Option<String>, src: &str, tr: Transition, how: Shown, link: Option<String>) {
    put_on_board_as(app, layout, id, src, tr, how, link, false);
}

/// `alert`: a source's alert, or a message sent with priority "alert", which a Focus may let
/// through (see focus.rs). During a Focus that holds pop-ups, the board still changes (a
/// pinned or full-screen board shows it at once) but doesn't pop up, and the message counts
/// towards the summary shown when the Focus ends.
#[allow(clippy::too_many_arguments)]
fn put_on_board_as(app: &AppHandle, layout: Grid, id: Option<String>, src: &str, tr: Transition, how: Shown, link: Option<String>, alert: bool) {
    let st = app.state::<AppState>();
    let loud = matches!(how, Shown::Message | Shown::Alert | Shown::Notice);
    if how == Shown::Message {
        st.sources.note_message(now_ms());
    }
    // A fixed board takes on the size of a board it mirrors (posted messages arrive fitted to
    // it already); an adaptive one just shows each message at its own size.
    let detected = vestaboard::dims_of(&layout);
    let (setup_done, stays, s) = {
        let mut s = st.settings.lock().unwrap();
        if !s.adaptive && s.dims() != detected {
            s.set_dims(detected);
            s.save(&st.settings_path);
        }
        (s.setup_done, s.floating() || s.fullscreen(), s.clone())
    };
    // Ask the window system first: on macOS that call waits for the main thread, which may
    // itself be waiting for `rt`, so it must never happen while a lock is held.
    let tray_open = app.get_webview_window("tray").and_then(|w| w.is_visible().ok()).unwrap_or(false);
    let pop_up = {
        let mut rt = st.rt.lock().unwrap();
        let d = decide(&s, &rt, alert);
        if loud && d.held {
            rt.held.note(layout.clone(), link.clone());
        }
        if loud && d.pop_up {
            // A pop-up of its own takes the summary's place.
            rt.focus_summary = None;
        }
        rt.shown_alert = alert;
        let first = rt.layout.is_none();
        if rt.layout.as_ref() == Some(&layout) && rt.display.is_none() {
            // Same picture as before (e.g. an app re-sent it): replay the flip.
            rt.seq += 1;
        }
        rt.layout = Some(layout.clone());
        rt.msg_id = id;
        rt.transition = tr;
        rt.display = None;
        rt.display_link = None;
        rt.link = link.clone();
        if !first || rt.last_change_at.is_none() {
            rt.last_change_at = Some(now_ms());
        }
        if how == Shown::Message {
            // Nothing to go back to: the message replaced the alert, or the notification.
            rt.alert_return = None;
            rt.notice = None;
        }
        if matches!(how, Shown::Ambient | Shown::Mirror) {
            // The rotation's card replaced a notification (they kept coming, and the rotation
            // got its turn): nothing goes back when it's over.
            rt.notice = None;
        }
        if how == Shown::Mirror {
            rt.last_mirror_card = Some(layout.clone());
        } else if loud {
            rt.last_mirror_card = None;
        }
        record(&mut rt.history, layout, src, link, how, now_ms());
        if loud {
            rt.unread = !tray_open;
        }
        loud && d.pop_up
    };
    if loud {
        save_history(&st);
    }
    broadcast(app);
    // A source's next card never pops the board up, but a pinned or full-screen board is on
    // screen anyway, so it's made sure of.
    if setup_done && (pop_up || stays) {
        present_board(app, false);
    }
}

// ---------------------------------------------------------------- Focus / Do Not Disturb

/// A new reading of Focus / Do Not Disturb (from `focus::watch`'s thread). When a Focus that
/// held pop-ups ends, one summary pops up, showing the latest message held.
fn focus_changed(app: &AppHandle, now: focus::Status) {
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    let summary = {
        let mut rt = st.rt.lock().unwrap();
        let rules = focus_rules(&s);
        // While pop-ups are paused, the pause holds them and has the summary when it ends.
        let (was, is) = (s.paused() || rt.focus.quiet(rules), s.paused() || now.quiet(rules));
        // A call or slideshow held them, rather than a Focus.
        let by = if rt.focus.on { focus::HeldBy::Focus } else { focus::HeldBy::Call };
        rt.focus = now.clone();
        if !was && is {
            rt.held = focus::Held::default();
            None
        } else if was && !is {
            take_summary(&mut rt, by)
        } else {
            None
        }
    };
    eprintln!(
        "[focus] {} via {} ({}){}{}",
        if now.on { "on" } else { "off" },
        if now.via.is_empty() { "nothing" } else { &now.via },
        now.access,
        if now.call.is_empty() { String::new() } else { format!("; {}", now.call) },
        summary.as_ref().map(|t| format!(": {t}")).unwrap_or_default()
    );
    broadcast(app);
    if let Some(text) = summary {
        show_summary(app, text, s.setup_done);
    }
}

/// The summary of what was held, once a Focus or a pause is over: nothing if nothing was.
fn take_summary(rt: &mut Runtime, by: focus::HeldBy) -> Option<String> {
    let (n, latest) = rt.held.take()?;
    let text = focus::summary_text(n, by);
    rt.focus_summary = Some(text.clone());
    // The latest held message, if the board has moved on since (a source's card), as "Flip
    // again" shows a history entry.
    if rt.layout.as_ref() != Some(&latest.layout) {
        rt.display = Some(latest.layout);
        rt.display_link = latest.link;
    }
    Some(text)
}

/// Pops the summary up (the state already has it).
fn show_summary(app: &AppHandle, text: String, setup_done: bool) {
    if setup_done {
        let a = app.clone();
        let _ = app.run_on_main_thread(move || present_board(&a, false));
    }
    // A pinned or full-screen board doesn't hide, so the summary goes by itself.
    let a = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(120)).await;
        let st = a.state::<AppState>();
        let gone = {
            let mut rt = st.rt.lock().unwrap();
            let same = rt.focus_summary.as_deref() == Some(text.as_str());
            if same {
                rt.focus_summary = None;
            }
            same
        };
        if gone {
            broadcast(&a);
        }
    });
}

// ---------------------------------------------------------------- Pausing pop-ups

/// Pop-ups paused or resumed (`s` is the new settings). Paused, the board still takes every
/// message (a pinned or full-screen board shows it, silently) but nothing pops up, and a
/// pop-up on screen goes; resumed, one summary pops up, as after a Focus. A Focus that holds
/// pop-ups and a pause run on into each other with one summary, when both are over.
fn pause_changed(app: &AppHandle, s: &Settings) {
    let st = app.state::<AppState>();
    let rules = focus_rules(s);
    let summary = {
        let mut rt = st.rt.lock().unwrap();
        let focus_holds = rt.focus.quiet(rules) && focus::decide(rules, true, false, s.fullscreen()).held;
        if focus_holds {
            None
        } else if s.paused() {
            rt.held = focus::Held::default();
            None
        } else {
            take_summary(&mut rt, focus::HeldBy::Pause)
        }
    };
    eprintln!("[pause] {}", if s.paused() { "pop-ups paused" } else { "pop-ups resumed" });
    if s.paused() {
        let _ = app.emit_to("board", "rb://dismiss", ());
    }
    sync_popup_pause_menu(app);
    broadcast(app);
    if let Some(text) = summary {
        show_summary(app, text, s.setup_done);
    }
}

/// A timed pause ends on its own (checked every second, so a pause that ended while the
/// computer slept, or before a restart, ends on the next check).
async fn pause_loop(app: AppHandle) {
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let over = app.state::<AppState>().settings.lock().unwrap().pause_over(now_ms());
        if over {
            let _ = apply_settings(&app, json!({ "pauseUntil": 0 }));
        }
    }
}

/// Tray: pause pop-ups for `minutes`, or until they're resumed (none).
#[tauri::command]
fn pause_popups(app: AppHandle, minutes: Option<u32>) {
    let until = minutes.map_or(-1, |m| now_ms() + m.max(1) as i64 * 60_000);
    let _ = apply_settings(&app, json!({ "pauseUntil": until }));
}

#[tauri::command]
fn resume_popups(app: AppHandle) {
    let _ = apply_settings(&app, json!({ "pauseUntil": 0 }));
}

/// The native tray menu's "Pause pop-ups" submenu (Windows, Linux): its title says until
/// when, and Resume is there only while paused.
#[cfg(not(target_os = "macos"))]
struct PopupPauseMenu(tauri::menu::Submenu<tauri::Wry>, tauri::menu::MenuItem<tauri::Wry>);

/// " until 3:40 PM", " until tomorrow 9:00 AM", or nothing for a pause until resumed.
#[cfg(not(target_os = "macos"))]
fn pause_until_text(until: i64) -> String {
    if until == -1 {
        return String::new();
    }
    let Some(t) = chrono::DateTime::from_timestamp_millis(until).map(|t| t.with_timezone(&chrono::Local)) else { return String::new() };
    let day = if t.date_naive() == chrono::Local::now().date_naive() { "" } else { "tomorrow " };
    format!(" until {day}{}", t.format("%-I:%M %p"))
}

fn sync_popup_pause_menu(app: &AppHandle) {
    #[cfg(not(target_os = "macos"))]
    {
        let until = app.state::<AppState>().settings.lock().unwrap().pause_until;
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            let Some(m) = h.try_state::<PopupPauseMenu>() else { return };
            let _ = m.0.set_text(if until == 0 { "Pause pop-ups".to_string() } else { format!("Pop-ups paused{}", pause_until_text(until)) });
            let _ = m.1.set_enabled(until != 0);
        });
    }
    #[cfg(target_os = "macos")]
    let _ = app;
}

// ---------------------------------------------------------------- Screen saver

/// What the screen saver shows: this board as it is now (see saver.rs).
fn saver_view(st: &AppState) -> String {
    let s = st.settings.lock().unwrap().clone();
    let rt = st.rt.lock().unwrap();
    // Nothing on the board yet (just started): the last message instead.
    let display = rt.display.clone().or_else(|| rt.layout.clone()).or_else(|| rt.history.first().map(|h| h.layout.clone())).unwrap_or_else(|| blank(&s));
    let (rows, cols) = if s.adaptive { vestaboard::dims_of(&display) } else { s.dims() };
    json!({
        "app": "rattleboard",
        "version": env!("CARGO_PKG_VERSION"),
        "name": s.board_name,
        "rows": rows,
        "cols": cols,
        "display": display,
        "finish": s.finish,
        "kind": s.display,
        "dotColor": s.dot_color,
        "dotMulti": s.dot_multi,
        "dots": if s.dots() { display.dots.clone() } else { None },
        "seq": rt.seq,
        "transition": rt.transition,
    })
    .to_string()
}

/// The feed runs while the screen saver is installed.
async fn sync_saver_feed(app: &AppHandle) {
    let st = app.state::<AppState>();
    // Debug profiles: RATTLEBOARD_SAVER_FEED=1 runs it without installing, to try the screen saver.
    let forced = profile().is_some() && std::env::var("RATTLEBOARD_SAVER_FEED").is_ok_and(|v| v == "1");
    let want = forced || (st.settings.lock().unwrap().screensaver && saver::target().is_some_and(|p| p.exists()));
    let has = st.saver.lock().unwrap().is_some();
    if want == has {
        return;
    }
    if !want {
        drop(st.saver.lock().unwrap().take());
        eprintln!("[saver] feed stopped");
        return;
    }
    let a = app.clone();
    match saver::serve(Arc::new(move || saver_view(&a.state::<AppState>()))).await {
        Ok(f) => {
            *st.saver.lock().unwrap() = Some(f);
            eprintln!("[saver] feed on 127.0.0.1:{}", saver::PORT);
        }
        Err(e) => eprintln!("[saver] couldn't start the feed on port {}: {e}", saver::PORT),
    }
}

/// Settings → Display → Screen saver.
#[tauri::command]
fn saver_status(app: AppHandle) -> saver::Status {
    saver::status(app.path().resource_dir().ok())
}

#[tauri::command]
async fn saver_install(app: AppHandle) -> Result<saver::Status, String> {
    saver::install(app.path().resource_dir().ok(), true)?;
    apply_settings(&app, json!({ "screensaver": true }))?;
    sync_saver_feed(&app).await;
    saver::open_settings();
    Ok(saver::status(app.path().resource_dir().ok()))
}

#[tauri::command]
async fn saver_uninstall(app: AppHandle) -> Result<saver::Status, String> {
    saver::uninstall()?;
    apply_settings(&app, json!({ "screensaver": false }))?;
    sync_saver_feed(&app).await;
    Ok(saver::status(app.path().resource_dir().ok()))
}

#[tauri::command]
fn saver_open_settings() {
    saver::open_settings();
}

fn clear_focus_summary(app: &AppHandle) {
    let st = app.state::<AppState>();
    let had = st.rt.lock().unwrap().focus_summary.take().is_some();
    if had {
        broadcast(app);
    }
}

/// The summary pop-up was clicked: Message history.
#[tauri::command]
fn focus_summary_open(app: AppHandle) {
    clear_focus_summary(&app);
    open_panel(&app, "history");
}

/// Settings → Behavior: asks macOS for the Focus status (it asks only once).
#[tauri::command]
fn focus_request_access() {
    focus::request_access(true);
}

/// The history's part in putting something on the board: a message, an alert or a
/// notification goes in once, labelled with where it came from; a rotation card, or what
/// goes back after an alert or a notification, never does.
fn record(history: &mut Vec<HistoryEntry>, layout: Grid, src: &str, link: Option<String>, how: Shown, at: i64) {
    let loud = matches!(how, Shown::Message | Shown::Alert | Shown::Notice);
    let already = history.first().is_some_and(|h| h.layout == layout);
    if loud && !already {
        history.insert(0, HistoryEntry { id: at, at, src: src.into(), layout, link });
        history.truncate(HISTORY_MAX);
    }
}

async fn poll_loop(app: AppHandle) {
    loop {
        let (go, every) = {
            let st = app.state::<AppState>();
            let s = st.settings.lock().unwrap();
            // A standalone (virtual) board has nothing to pause; its check only reports status.
            ((s.polling || s.source == "virtual") && s.setup_done, if s.source == "virtual" { 5 } else { s.poll_every.max(1) })
        };
        if go {
            let _ = check(&app).await;
        }
        let st = app.state::<AppState>();
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(every as u64)) => {}
            _ = st.wake.notified() => {}
        }
    }
}

// ---------------------------------------------------------------- sources

/// A saved board the engine pushes cards to (hub mode).
#[derive(Default)]
struct HubTarget {
    /// Offline: retried after this, without holding anything up
    backoff_until: Option<Instant>,
    fails: u32,
    flips: std::collections::VecDeque<Instant>,
    /// The latest card meant for it; an older one still waiting for its turn is dropped
    gen: u64,
    last: Option<Grid>,
    before_alert: Option<Grid>,
}

/// The time, this board's size, and whether the rotation is paused: it is while this board
/// mirrors another one (or the demo), unless "Show sources while mirroring" is on.
fn sources_ctx(app: &AppHandle) -> sources::Ctx {
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    let mirroring = matches!(s.source.as_str(), "local" | "cloud" | "demo");
    let paused = if !s.setup_done {
        Some("Finish setting up Rattleboard first".to_string())
    } else if mirroring && !st.sources.while_mirroring() {
        Some(format!("Paused while mirroring {}", if s.source == "demo" { "the demo" } else { "another board" }))
    } else {
        None
    };
    st.sources.set_gap(s.hide_sec as i64 * 1000);
    // Or a flip-dot board somewhere else that the sources show on.
    let hub_dots = !s.dots() && sources_destinations(app).iter().any(|d| find_board(app, d).is_ok_and(|b| b.dots));
    sources::Ctx { now: now_ms(), local: chrono::Local::now().naive_local(), paused, dims: s.dims(), dots: s.dots() || hub_dots }
}

/// The engine: fetches run in tasks of their own, so a slow feed never holds the rotation
/// up; the rotation moves on once a second, or at once when something changes.
async fn sources_loop(app: AppHandle) {
    let engine = app.state::<AppState>().sources.clone();
    loop {
        let ctx = sources_ctx(&app);
        if ctx.paused.is_none() {
            for (id, job) in engine.due_jobs(ctx.now) {
                let (e, local, now) = (engine.clone(), ctx.local, ctx.now);
                tauri::async_runtime::spawn(async move {
                    let r = e.run_job(job, local, now).await;
                    e.store(&id, r, now_ms());
                });
            }
        }
        let actions = engine.tick(&ctx);
        run_actions(&app, actions);
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
            _ = engine.wake.notified() => {}
        }
    }
}

/// Where the engine's cards go: "Show sources on" (this board by default), as boards.
fn sources_destinations(app: &AppHandle) -> Vec<String> {
    let targets = app.state::<AppState>().sources.config().targets;
    let mut out: Vec<String> = vec![];
    for t in targets {
        for d in destinations(app, &t).unwrap_or_default() {
            if !out.contains(&d) {
                out.push(d);
            }
        }
    }
    out
}

fn page_of(card: &sources::Card, page: usize, rows: usize, cols: usize) -> Grid {
    let mut pages = card.face.render(rows, cols);
    let k = page.min(pages.len() - 1);
    pages.swap_remove(k)
}

fn run_actions(app: &AppHandle, actions: Vec<sources::Action>) {
    if actions.is_empty() {
        return;
    }
    let dests = sources_destinations(app);
    for a in actions {
        match a {
            sources::Action::Show { card, page, how } => {
                for d in &dests {
                    if d == HERE {
                        let (rows, cols) = app.state::<AppState>().settings.lock().unwrap().dims();
                        let mut layout = page_of(&card, page, rows, cols);
                        if !app.state::<AppState>().settings.lock().unwrap().dots() {
                            layout.dots = None;
                            // Only the picture moved on, for a flip-dot board elsewhere.
                            if how == sources::How::Update && app.state::<AppState>().rt.lock().unwrap().layout.as_ref() == Some(&layout) {
                                continue;
                            }
                        }
                        let shown = match how {
                            sources::How::Alert | sources::How::Message => Shown::Alert,
                            _ if card.is_mirror_rotation_card() => Shown::Mirror,
                            _ => Shown::Ambient,
                        };
                        let (a, src, id, alert, link) = (app.clone(), format!("{} · Sources", card.name), next_id(app, "src"), how == sources::How::Alert, card.link.clone());
                        // The rotation's next card pops the board up for the source's pop-up
                        // time (not a live card re-drawn, which stays as it is).
                        let pop = (how == sources::How::Ambient).then(|| app.state::<AppState>().sources.popup_of(&card.instance));
                        let _ = app.run_on_main_thread(move || {
                            if alert {
                                let st = a.state::<AppState>();
                                let mut rt = st.rt.lock().unwrap();
                                if rt.alert_return.is_none() {
                                    rt.alert_return = rt.layout.clone().map(|l| (l, rt.transition.clone(), rt.link.clone()));
                                }
                            }
                            put_on_board_as(&a, layout, Some(id), &src, Transition::default(), shown, link, alert);
                            if let Some(secs) = pop {
                                pop_card(&a, secs);
                            }
                        });
                    } else {
                        hub_push(app, d, &card, page, how);
                    }
                }
            }
            sources::Action::Return => {
                let a = app.clone();
                let _ = app.run_on_main_thread(move || {
                    let back = a.state::<AppState>().rt.lock().unwrap().alert_return.take();
                    if let Some((layout, tr, link)) = back {
                        let id = next_id(&a, "src");
                        put_on_board(&a, layout, Some(id), "Sources", tr, Shown::Restore, link);
                    }
                });
                for d in dests.iter().filter(|d| *d != HERE) {
                    let back = app.state::<AppState>().hub.lock().unwrap().get_mut(d).and_then(|t| t.before_alert.take());
                    if let Some(g) = back {
                        hub_send(app, d, g, sources::How::Ambient);
                    }
                }
            }
        }
    }
}

/// One card for a saved board, laid out for its size.
fn hub_push(app: &AppHandle, id: &str, card: &sources::Card, page: usize, how: sources::How) {
    let Ok(b) = find_board(app, id) else { return };
    let layout = page_of(card, page, b.rows, b.cols);
    hub_send(app, id, layout, how);
}

/// Sends to a saved board in the background, within its limits: a real Vestaboard's minimum
/// gap (shared with Compose), the hourly cap, and a backoff while it's offline. A card
/// superseded while it waited is dropped. Nothing here ever holds up the rotation.
fn hub_send(app: &AppHandle, id: &str, layout: Grid, how: sources::How) {
    let Ok(b) = find_board(app, id) else { return };
    let st = app.state::<AppState>();
    let cap = st.sources.config().flips_per_hour as usize;
    let gen = {
        let mut hub = st.hub.lock().unwrap();
        let t = hub.entry(id.to_string()).or_default();
        let now = Instant::now();
        if t.backoff_until.is_some_and(|u| u > now) {
            return;
        }
        while t.flips.front().is_some_and(|f| now.duration_since(*f) > Duration::from_secs(3600)) {
            t.flips.pop_front();
        }
        if how != sources::How::Update && t.flips.len() >= cap {
            return;
        }
        if t.last.as_ref() == Some(&layout) {
            return;
        }
        t.gen += 1;
        t.gen
    };
    let (app, id) = (app.clone(), id.to_string());
    tauri::async_runtime::spawn(async move {
        let wait = queue_turn(&app, &b);
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
        let st = app.state::<AppState>();
        if st.hub.lock().unwrap().get(&id).is_some_and(|t| t.gen != gen) {
            return;
        }
        let key = board_key(&app, &b.id);
        let res = send::post(&st.http, &b, &key, &layout, &Transition::default()).await;
        let mut hub = st.hub.lock().unwrap();
        let t = hub.entry(id).or_default();
        match res {
            Ok(()) => {
                t.fails = 0;
                t.backoff_until = None;
                t.flips.push_back(Instant::now());
                if how == sources::How::Alert && t.before_alert.is_none() {
                    t.before_alert = t.last.clone();
                }
                t.last = Some(layout);
            }
            Err(_) => {
                // Offline or refusing: 30 s, then 1, 2, 4... minutes, up to 10.
                t.fails += 1;
                let secs = (30u64 << (t.fails - 1).min(5)).min(600);
                t.backoff_until = Some(Instant::now() + Duration::from_secs(secs));
            }
        }
    });
}

fn refused(r: sources::Refused) -> String {
    r.1
}

/// Settings → Sources: everything, and Up next.
#[tauri::command]
fn get_sources(app: AppHandle) -> Value {
    let st = app.state::<AppState>();
    let mut v = st.sources.view();
    let ctx = sources_ctx(&app);
    v["upNext"] = json!(st.sources.up_next(&ctx));
    v["targets"] = json!(st.sources.config().targets);
    v
}

#[tauri::command]
fn save_sources(app: AppHandle, sources: Value) -> Result<(), String> {
    app.state::<AppState>().sources.put_rotation(&sources, false).map_err(refused)
}

#[tauri::command]
fn add_source(app: AppHandle, plugin: String, settings: Option<Value>) -> Result<String, String> {
    app.state::<AppState>().sources.add(&plugin, settings.as_ref()).map_err(refused)
}

/// Import: a manifest, or a source exported from another board (with its plugin's manifest).
/// A command plugin can be installed here, but it doesn't run until it's approved.
#[tauri::command]
fn import_plugin(app: AppHandle, manifest: Value) -> Result<Value, String> {
    let e = app.state::<AppState>().sources.clone();
    if manifest["kind"] == "rattleboard-source" {
        let source = manifest.get("source").cloned().ok_or("That file has no source in it")?;
        if let Some(p) = manifest.get("plugin").filter(|p| p.is_object()) {
            let pid = e.install(p, false).map_err(refused)?;
            community::forget(&app, &pid);
        }
        let plugin = source["plugin"].as_str().ok_or("The source names no plugin")?.to_string();
        let id = e.add(&plugin, source.get("settings")).map_err(refused)?;
        // Its name, weight, dwell and schedule, as exported.
        let mut v = e.view()["rotation"].clone();
        if let Some(list) = v.as_array_mut() {
            for x in list.iter_mut().filter(|x| x["id"] == id.as_str()) {
                for k in ["name", "weight", "dwell", "schedule", "chip", "include", "exclude", "alertWords"] {
                    if let Some(val) = source.get(k) {
                        x[k] = val.clone();
                    }
                }
            }
        }
        e.put_rotation(&json!({ "rotation": v }), false).map_err(refused)?;
        return Ok(json!({ "source": id, "plugin": plugin }));
    }
    let id = e.install(&manifest, false).map_err(refused)?;
    // Community plugins record their version again straight after (community_installed).
    community::forget(&app, &id);
    Ok(json!({ "plugin": id }))
}

/// A rattleboard://plugin?url=<https url> link: fetches the manifest to show before installing
/// it. Command plugins are refused from links.
#[tauri::command]
async fn read_plugin_link(app: AppHandle, link: String) -> Result<Value, String> {
    let link = link.trim();
    let target = if link.starts_with("rattleboard://") {
        let u = url::Url::parse(link).map_err(|_| "That isn't a plugin link")?;
        if u.host_str() != Some("plugin") {
            return Err("Plugin links start with rattleboard://plugin".into());
        }
        u.query_pairs().find(|(k, _)| k == "url").map(|(_, v)| v.into_owned()).ok_or("The link has no url")?
    } else {
        link.to_string()
    };
    if !target.starts_with("https://") {
        return Err("Plugin links must point to an https:// address".into());
    }
    let e = app.state::<AppState>().sources.clone();
    let body = plugins::fetch(&e.http, "GET", &target, &[]).await?;
    let mut v = link_json(&body)?;
    // A script plugin's code sits next to its manifest.
    if let Some(file) = rattleboard_core::script::file_to_fetch(&v) {
        let url = rattleboard_core::script::script_url(&target, &file)?;
        let code = plugins::fetch(&e.http, "GET", &url, &[]).await.map_err(|err| format!("Couldn't fetch the plugin's script ({file}): {err}"))?;
        rattleboard_core::script::inline(&mut v, &code)?;
    }
    link_manifest(v)
}

fn link_json(body: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(body).map_err(|_| "That address doesn't hold a plugin manifest".to_string())
}

/// A manifest fetched from a link (or the community directory), checked and described for the
/// confirm step: a script plugin's hosts are shown before it's installed. Command plugins are
/// refused.
fn link_manifest(v: Value) -> Result<Value, String> {
    let m = plugins::parse(&v, false)?;
    if m.kind == "command" {
        return Err("Command plugins can't be installed from a link. If you trust it, download the file and use Import.".into());
    }
    let hosts = m.script.as_ref().map(|s| s.hosts.clone());
    Ok(json!({ "id": m.id, "manifest": v, "name": m.name, "kind": m.kind, "description": m.description, "url": m.fetch.map(|f| f.url), "hosts": hosts }))
}

/// Import from a file: a script plugin is described first (its hosts), so Settings can ask
/// before installing it, as for a link.
#[tauri::command]
fn describe_plugin(manifest: Value) -> Result<Value, String> {
    link_manifest(manifest)
}

#[tauri::command]
fn remove_plugin(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<AppState>().sources.uninstall(&id).map_err(refused)
}

/// The approval dialog's answer, for the manifest exactly as it was shown.
#[tauri::command]
fn approve_plugin(app: AppHandle, id: String, fingerprint: String, approve: bool) -> Result<(), String> {
    app.state::<AppState>().sources.approve(&id, &fingerprint, approve).map_err(refused)
}

#[tauri::command]
fn set_source_secret(app: AppHandle, instance: String, key: String, value: String) -> Result<(), String> {
    app.state::<AppState>().sources.set_secrets(&instance, &json!({ key: value })).map_err(refused)
}

/// Settings' Show button, on this computer only.
#[tauri::command]
fn reveal_source_secret(app: AppHandle, instance: String, key: String) -> String {
    app.state::<AppState>().sources.reveal_secret(&instance, &key)
}

#[tauri::command]
async fn source_preview(app: AppHandle, instance: String, refresh: Option<bool>) -> Result<Value, String> {
    let ctx = sources_ctx(&app);
    let e = app.state::<AppState>().sources.clone();
    let (pages, reason) = e.preview(&instance, &ctx, false, refresh.unwrap_or(false)).await.map_err(refused)?;
    let (fetches, fetched) = e.fetch_state(&instance);
    let dots: Vec<_> = pages.iter().map(|p| &p.dots).collect();
    Ok(json!({ "pages": pages, "dots": dots, "reason": reason, "rows": ctx.dims.0, "cols": ctx.dims.1, "fetches": fetches, "fetched": fetched }))
}

#[tauri::command]
fn sources_next(app: AppHandle) {
    hide_tray(&app);
    app.state::<AppState>().sources.request_next();
}

/// Export: a plugin's manifest, or a source without its secrets, saved to Downloads.
#[tauri::command]
fn export_source(app: AppHandle, id: String) -> Result<String, String> {
    let (name, v) = app.state::<AppState>().sources.export(&id).ok_or("Nothing to export with that id")?;
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>().trim_matches('-').to_string();
    let path = dir.join(format!("{}.rattleboard-plugin.json", if slug.is_empty() { "source" } else { &slug }));
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(&path, text + "\n").map_err(|e| format!("Couldn't save to Downloads: {e}"))?;
    Ok(path.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------- board window

fn board(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("board")
}

fn work_area(app: &AppHandle, w: &WebviewWindow) -> (PhysicalRect<i32, u32>, f64) {
    let mon = w
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten())
        .or_else(|| app.available_monitors().ok().and_then(|m| m.into_iter().next()));
    match mon {
        Some(m) => (*m.work_area(), m.scale_factor()),
        None => (
            PhysicalRect { position: PhysicalPosition::new(0, 0), size: PhysicalSize::new(1440, 900) },
            1.0,
        ),
    }
}

fn corner_positions(wa: &PhysicalRect<i32, u32>, size: PhysicalSize<u32>, scale: f64) -> [(&'static str, i32, i32); 4] {
    let off = ((MARGIN - SHADOW) * scale).round() as i32;
    let (x0, y0) = (wa.position.x, wa.position.y);
    let x1 = x0 + wa.size.width as i32 - size.width as i32;
    let y1 = y0 + wa.size.height as i32 - size.height as i32;
    [("tl", x0 + off, y0 + off), ("tr", x1 - off, y0 + off), ("bl", x0 + off, y1 - off), ("br", x1 - off, y1 - off)]
}

fn clamp_to(wa: &PhysicalRect<i32, u32>, size: PhysicalSize<u32>, scale: f64, x: i32, y: i32) -> (i32, i32) {
    let sh = (SHADOW * scale) as i32;
    let min_x = wa.position.x - sh;
    let min_y = wa.position.y - sh;
    let max_x = (wa.position.x + wa.size.width as i32 - size.width as i32 + sh).max(min_x);
    let max_y = (wa.position.y + wa.size.height as i32 - size.height as i32 + sh).max(min_y);
    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

/// Puts the board in its corner (a pop-up) or at its spot (a pinned widget). `size` is the
/// window's new size when it has just been resized: the window may not report it yet.
/// The display the board lives on, in every mode: the chosen one (Settings → Display, or
/// the one it was last dragged to) while it's plugged in, else the main display. None when
/// no display was ever chosen (settings from before 0.10.1): the board stays where it is.
fn board_screen(app: &AppHandle, s: &Settings) -> Option<Monitor> {
    if s.screen_name.is_empty() {
        return None;
    }
    chosen_screen(app, s)
}

fn place_board(app: &AppHandle, size: Option<PhysicalSize<u32>>) {
    let Some(w) = board(app) else { return };
    let s = app.state::<AppState>().settings.lock().unwrap().clone();
    if s.fullscreen() {
        return;
    }
    let size = size.unwrap_or_else(|| w.outer_size().unwrap_or_default());
    let screen = board_screen(app, &s);
    let (x, y) = if s.floating() {
        let (cx, cy) = (s.custom.x as i32, s.custom.y as i32);
        match screen {
            // The same spot on that display, wherever it is now (or on the main display while
            // it's unplugged): the drop point is kept relative to the display it was on.
            Some(m) => {
                let (x, y) = fullscreen::same_spot((cx, cy), (s.screen_pos.x as i32, s.screen_pos.y as i32), (m.position().x, m.position().y));
                clamp_to(m.work_area(), size, m.scale_factor(), x, y)
            }
            None => {
                let mon = app.monitor_from_point(s.custom.x, s.custom.y).ok().flatten();
                let (wa, scale) = match mon {
                    Some(m) => (*m.work_area(), m.scale_factor()),
                    None => work_area(app, &w),
                };
                clamp_to(&wa, size, scale, cx, cy)
            }
        }
    } else {
        let (wa, scale) = match &screen {
            Some(m) => (*m.work_area(), m.scale_factor()),
            None => work_area(app, &w),
        };
        corner_positions(&wa, size, scale)
            .into_iter()
            .find(|c| c.0 == s.position)
            .map(|c| (c.1, c.2))
            .unwrap_or((wa.position.x, wa.position.y))
    };
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

fn apply_layering(app: &AppHandle) {
    let Some(w) = board(app) else { return };
    let s = app.state::<AppState>().settings.lock().unwrap().clone();
    let desktop = s.floating() && s.float_layer == "desktop";
    // Full screen stays above other apps, but not above Settings or Compose opened over it.
    let top = if s.fullscreen() { app.get_webview_window("panel").is_none() } else { !desktop };
    let _ = w.set_always_on_bottom(desktop);
    let _ = w.set_always_on_top(top);
    if s.fullscreen() && top {
        over_menu_bar(&w);
    }
}

/// A full-screen board on top covers the menu bar and Dock too (on Windows, full screen
/// already covers the taskbar).
fn over_menu_bar(_w: &WebviewWindow) {
    #[cfg(target_os = "macos")]
    if let Ok(p) = _w.ns_window() {
        fullscreen::above_menu_bar(p);
    }
}

/// Shows the board window and tells it to flip into view. `countdown` starts the
/// hide timer immediately ("Show board") instead of waiting for the flaps to settle.
fn present_board(app: &AppHandle, countdown: bool) {
    present_for(app, countdown, None);
}

/// `ms`: how long the pop-up stays, when not the board's own time.
fn present_for(app: &AppHandle, countdown: bool, ms: Option<u64>) {
    if let Some(w) = board(app) {
        apply_layering(app);
        let _ = w.show();
        let _ = app.emit_to("board", "rb://present", json!({ "countdown": countdown, "ms": ms }));
    }
}

/// The rotation's next card pops the board up (a pop-up board; a pinned or full-screen one
/// is up anyway) for `secs`, or the board's own time: not when the source says never (0),
/// nor while a Focus holds pop-ups or they're paused.
fn pop_card(app: &AppHandle, secs: Option<u32>) {
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    if !s.setup_done || s.floating() || s.fullscreen() || secs == Some(0) {
        return;
    }
    let pop_up = decide(&s, &st.rt.lock().unwrap(), false).pop_up;
    if pop_up {
        present_for(app, false, secs.map(|s| s as u64 * 1000));
    }
}

fn create_board(app: &AppHandle) -> tauri::Result<()> {
    let w = WebviewWindowBuilder::new(app, "board", WebviewUrl::App("board.html".into()))
        .title("Rattleboard")
        .inner_size(700.0, 300.0)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .focused(false)
        .focusable(false)
        .accept_first_mouse(true)
        .visible(false)
        .build()?;
    let _ = w.set_background_color(Some(tauri::window::Color(0, 0, 0, 0)));
    Ok(())
}

// ---------------------------------------------------------------- full screen

/// Behind the board in full screen: near-black for a black board, light for a white one
/// (as `--backdrop` in board.html).
fn backdrop(s: &Settings) -> tauri::window::Color {
    if s.finish == "white" {
        tauri::window::Color(0xe4, 0xe2, 0xdc, 255)
    } else {
        tauri::window::Color(0x05, 0x05, 0x06, 255)
    }
}

fn rect_of(m: &Monitor) -> (i32, i32, u32, u32) {
    (m.position().x, m.position().y, m.size().width, m.size().height)
}

/// The display full screen covers: the chosen one, else the main display.
fn chosen_screen(app: &AppHandle, s: &Settings) -> Option<Monitor> {
    let all = app.available_monitors().unwrap_or_default();
    let list: Vec<_> = all.iter().map(|m| (m.name().cloned().unwrap_or_default(), (m.position().x, m.position().y))).collect();
    let pos = (s.screen_pos.x as i32, s.screen_pos.y as i32);
    match fullscreen::pick_screen(&list, &s.screen_name, pos) {
        Some(i) => all.into_iter().nth(i),
        None => app.primary_monitor().ok().flatten().or_else(|| all.into_iter().next()),
    }
}

/// Covers the chosen display with the board, menu bar and dock or taskbar included, and keeps
/// it awake; again after the display changes, to re-fit it. On the main thread, and never
/// with a lock held: every call here goes to the window system.
fn cover_screen(app: &AppHandle) {
    let Some(w) = board(app) else { return };
    let s = app.state::<AppState>().settings.lock().unwrap().clone();
    let Some(m) = chosen_screen(app, &s) else { return };
    let _ = w.set_focusable(true);
    let _ = w.set_background_color(Some(backdrop(&s)));
    apply_layering(app);
    // Shown first: a hidden window isn't on any display yet.
    let _ = w.show();
    #[cfg(target_os = "macos")]
    {
        // Simple full screen covers the display the window is on, without a Space of its own.
        let _ = w.set_simple_fullscreen(false);
        let _ = w.set_position(m.position().to_logical::<f64>(m.scale_factor()));
        let _ = w.set_simple_fullscreen(true);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let p = m.position();
        let _ = w.set_fullscreen_on_monitor(PhysicalPosition::new(p.x as f64, p.y as f64));
    }
    focus_board(&w);
    app.state::<AppState>().rt.lock().unwrap().covered = Some(rect_of(&m));
    fullscreen::keep_awake(true);
    let _ = app.emit_to("board", "rb://present", json!({ "countdown": false }));
}

/// Full screen takes keys (Esc, F11): the window, and the page in it.
fn focus_board(w: &WebviewWindow) {
    let _ = w.set_focus();
    let _ = w.as_ref().set_focus();
}

/// Back from full screen to the pop-up or widget; the display may sleep again.
fn uncover_screen(app: &AppHandle) {
    fullscreen::keep_awake(false);
    app.state::<AppState>().rt.lock().unwrap().covered = None;
    let Some(w) = board(app) else { return };
    #[cfg(target_os = "macos")]
    let _ = w.set_simple_fullscreen(false);
    #[cfg(not(target_os = "macos"))]
    let _ = w.set_fullscreen(false);
    let _ = w.set_focusable(false);
    let _ = w.set_background_color(Some(tauri::window::Color(0, 0, 0, 0)));
    apply_layering(app);
    place_board(app, None);
}

/// Follows display changes while full screen: a new resolution, or the chosen display going
/// away (the board moves to the main display), as after unplugging a monitor or waking up.
async fn watch_screens(app: AppHandle) {
    let mut last: Option<Vec<(i32, i32, u32, u32)>> = None;
    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        if !app.state::<AppState>().settings.lock().unwrap().fullscreen() {
            // A pop-up or widget goes back to its display when it's plugged in again, and to
            // the main display when it's unplugged.
            let now: Vec<_> = app.available_monitors().unwrap_or_default().iter().map(rect_of).collect();
            if last.as_ref().is_some_and(|l| *l != now) {
                let a = app.clone();
                let _ = app.run_on_main_thread(move || place_board(&a, None));
            }
            last = Some(now);
            continue;
        }
        last = None;
        let a = app.clone();
        let _ = app.run_on_main_thread(move || {
            // Looked at again here: full screen may have ended while this waited its turn.
            let st = a.state::<AppState>();
            let s = st.settings.lock().unwrap().clone();
            let covered = st.rt.lock().unwrap().covered;
            if s.fullscreen() && chosen_screen(&a, &s).map(|m| rect_of(&m)) != covered {
                cover_screen(&a);
            }
        });
    }
}

/// Tray, menus and keys (F11, and Control-Command-F on macOS): into full screen, or back to
/// the pop-up or widget it came from.
#[tauri::command]
fn toggle_fullscreen(app: AppHandle) {
    hide_tray(&app);
    let s = app.state::<AppState>().settings.lock().unwrap().clone();
    let mode = if s.fullscreen() { s.windowed_mode.clone() } else { "fullscreen".into() };
    let _ = apply_settings(&app, json!({ "mode": mode }));
    if s.fullscreen() {
        present_board(&app, true);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Screen {
    name: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    primary: bool,
}

/// The displays full screen can cover, for Settings → Display.
#[tauri::command]
fn list_screens(app: AppHandle) -> Vec<Screen> {
    let main = app.primary_monitor().ok().flatten().map(|m| rect_of(&m));
    let all = app.available_monitors().unwrap_or_default();
    all.iter()
        .map(|m| {
            let (x, y, width, height) = rect_of(m);
            Screen { name: m.name().cloned().unwrap_or_default(), x, y, width, height, primary: main == Some((x, y, width, height)) }
        })
        .collect()
}

/// The board page hides the pointer after a while without movement.
#[tauri::command]
fn hide_pointer(app: AppHandle) {
    let _ = app.run_on_main_thread(fullscreen::hide_pointer);
}

/// macOS's menu, with full screen as Rattleboard's own rather than a Space of its own.
#[cfg(target_os = "macos")]
fn app_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem};
    let menu = Menu::default(app)?;
    for item in menu.items()? {
        if let Some(view) = item.as_submenu().filter(|s| s.text().is_ok_and(|t| t == "View")) {
            view.remove_at(0)?;
            view.append(&MenuItem::with_id(app, "fullscreen", "Full Screen", true, Some("Ctrl+Cmd+F"))?)?;
        }
    }
    Ok(menu)
}

/// The Windows tray menu's "Full screen" item, ticked while it is.
#[cfg(not(target_os = "macos"))]
struct FullItem(tauri::menu::CheckMenuItem<tauri::Wry>);

/// The native tray menu's Pause / Resume checking item (Windows, Linux).
#[cfg(not(target_os = "macos"))]
struct PauseItem(tauri::menu::MenuItem<tauri::Wry>);

/// Pause checking reads "Resume checking" while paused, and isn't in the menu at all for a
/// standalone (virtual) board, which has nothing to check. Settings are read first; no lock is
/// held while the menu changes.
fn sync_pause_item(app: &AppHandle) {
    #[cfg(not(target_os = "macos"))]
    {
        let (polling, virt) = {
            let st = app.state::<AppState>();
            let s = st.settings.lock().unwrap();
            (s.polling, s.source == "virtual")
        };
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            let (Some(menu), Some(item)) = (h.try_state::<TrayMenu>(), h.try_state::<PauseItem>()) else { return };
            let (menu, item) = (&menu.0, &item.0);
            let _ = item.set_text(if polling { "Pause checking" } else { "Resume checking" });
            let present = menu.get("pause").is_some();
            if virt && present {
                let _ = menu.remove(item);
            } else if !virt && !present {
                let at = menu.items().ok().and_then(|v| v.iter().position(|i| i.id() == "fullscreen")).map_or(0, |k| k + 1);
                let _ = menu.insert(item, at);
            }
        });
    }
    #[cfg(target_os = "macos")]
    let _ = app;
}

/// The native tray menu (Windows, Linux), which gains an "Update available" item when there is one.
#[cfg(not(target_os = "macos"))]
struct TrayMenu(tauri::menu::Menu<tauri::Wry>);

// ---------------------------------------------------------------- tray

fn tray_image(unread: bool) -> Option<Image<'static>> {
    let bytes: &'static [u8] = match (OS, unread) {
        ("mac", false) => include_bytes!("../icons/tray-mac.png"),
        ("mac", true) => include_bytes!("../icons/tray-mac-unread.png"),
        (_, false) => include_bytes!("../icons/tray-win.png"),
        (_, true) => include_bytes!("../icons/tray-win-unread.png"),
    };
    Image::from_bytes(bytes).ok()
}

fn refresh_tray_icon(app: &AppHandle) {
    let st = app.state::<AppState>();
    let unread = st.rt.lock().unwrap().unread;
    #[cfg(not(target_os = "macos"))]
    if let Some(item) = app.try_state::<FullItem>() {
        let full = st.settings.lock().unwrap().fullscreen();
        let _ = item.0.set_checked(full);
    }
    if let Some(t) = app.tray_by_id("main") {
        let _ = t.set_icon(tray_image(unread));
        #[cfg(target_os = "macos")]
        let _ = t.set_icon_as_template(true);
    }
}

fn create_tray_window(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "tray", WebviewUrl::App("tray.html".into()))
        .title("Rattleboard")
        .inner_size(TRAY_W + TRAY_PAD * 2.0, 420.0)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .accept_first_mouse(true)
        .visible(false)
        .build()?;
    Ok(())
}

fn toggle_tray(app: &AppHandle, rect: tauri::Rect) {
    let Some(w) = app.get_webview_window("tray") else { return };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    {
        // A click on the icon first blurs the open popover; don't immediately reopen it.
        let st = app.state::<AppState>();
        let rt = st.rt.lock().unwrap();
        if rt.tray_hidden_at.is_some_and(|t| t.elapsed() < Duration::from_millis(250)) {
            return;
        }
    }
    let mon = app.monitor_from_point(
        rect.position.to_physical::<f64>(1.0).x,
        rect.position.to_physical::<f64>(1.0).y,
    );
    let (wa, scale) = match mon.ok().flatten().or_else(|| app.primary_monitor().ok().flatten()) {
        Some(m) => (*m.work_area(), m.scale_factor()),
        None => return,
    };
    let ipos = rect.position.to_physical::<f64>(scale);
    let isize = rect.size.to_physical::<f64>(scale);
    let size = w.outer_size().unwrap_or_default();
    let pad = TRAY_PAD * scale;
    let mut x = ipos.x + isize.width / 2.0 - size.width as f64 / 2.0;
    let wa_x0 = wa.position.x as f64;
    let wa_x1 = wa_x0 + wa.size.width as f64;
    x = x.clamp(wa_x0 - pad + 8.0 * scale, wa_x1 - size.width as f64 + pad - 8.0 * scale);
    let mid = wa.position.y as f64 + wa.size.height as f64 / 2.0;
    let y = if ipos.y < mid {
        // menu bar at the top (macOS): hang just below it
        wa.position.y as f64 - pad + 4.0 * scale
    } else {
        // taskbar at the bottom (Windows): sit above it
        wa.position.y as f64 + wa.size.height as f64 - size.height as f64 + pad - 8.0 * scale
    };
    let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
    let _ = app.emit_to("tray", "rb://tray-anchor", if ipos.y < mid { "top" } else { "bottom" });
    let _ = w.show();
    let _ = w.set_focus();
    let st = app.state::<AppState>();
    st.rt.lock().unwrap().unread = false;
    broadcast(app);
}

fn hide_tray(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("tray") {
        let _ = w.hide();
    }
}

// ---------------------------------------------------------------- panel window

fn open_panel(app: &AppHandle, view: &str) {
    hide_tray(app);
    let (title, width) = match view {
        "history" => ("Message History", 680.0),
        "setup" => ("Set up Rattleboard", 640.0),
        "compose" => ("Compose", 780.0),
        "update" => ("Software Update", 560.0),
        _ => ("Rattleboard Settings", 600.0),
    };
    if let Some(w) = app.get_webview_window("panel") {
        let _ = w.set_title(title);
        let _ = app.emit_to("panel", "rb://view", view);
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        lower_fullscreen(app);
        return;
    }
    let url = WebviewUrl::App(format!("panel.html#{view}").into());
    if let Ok(w) = WebviewWindowBuilder::new(app, "panel", url)
        .title(title)
        .inner_size(width, 480.0)
        .min_inner_size(480.0, 320.0)
        // Plugin files dropped on Settings → Sources reach the page.
        .disable_drag_drop_handler()
        .resizable(true)
        .maximizable(false)
        .minimizable(false)
        .center()
        .focused(true)
        // Shown by the first panel_resize, once it has its final size, so it doesn't jump.
        .visible(false)
        .build()
    {
        let w2 = w.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(800)).await;
            if !w2.is_visible().unwrap_or(true) {
                let _ = w2.show();
                let _ = w2.set_focus();
            }
        });
    }
    lower_fullscreen(app);
}

/// A full-screen board makes way for Settings or Compose, and comes back when they close.
fn lower_fullscreen(app: &AppHandle) {
    if app.state::<AppState>().settings.lock().unwrap().fullscreen() {
        apply_layering(app);
    }
}

// ---------------------------------------------------------------- API server

struct ApiBoard(AppHandle);

impl server::Board for ApiBoard {
    fn api_key(&self) -> String {
        self.0.state::<AppState>().secrets.lock().unwrap().server_key.clone()
    }
    fn dims(&self) -> (usize, usize) {
        self.0.state::<AppState>().settings.lock().unwrap().dims()
    }
    fn adaptive(&self) -> bool {
        self.0.state::<AppState>().settings.lock().unwrap().adaptive
    }
    fn dots(&self) -> bool {
        self.0.state::<AppState>().settings.lock().unwrap().dots()
    }
    fn dots_multi(&self) -> bool {
        self.0.state::<AppState>().settings.lock().unwrap().dot_multi
    }
    fn name(&self) -> String {
        format!("Rattleboard ({})", self.0.state::<AppState>().device)
    }
    fn current(&self) -> (Grid, Option<String>) {
        let st = self.0.state::<AppState>();
        let s = st.settings.lock().unwrap().clone();
        let rt = st.rt.lock().unwrap();
        (rt.layout.clone().unwrap_or_else(|| blank(&s)), rt.msg_id.clone())
    }
    fn post(&self, layout: Grid, tr: Transition, link: Option<String>) -> String {
        let id = next_id(&self.0, "api");
        stop_player(&self.0, HERE);
        let (app, l, i) = (self.0.clone(), layout, id.clone());
        after_card(&self.0, move || show_message(&app, l, Some(i), "API server", tr, link));
        id
    }
    fn post_alert(&self, layout: Grid, tr: Transition, link: Option<String>) -> String {
        let id = next_id(&self.0, "api");
        stop_player(&self.0, HERE);
        let (app, l, i) = (self.0.clone(), layout, id.clone());
        after_card(&self.0, move || put_on_board_as(&app, l, Some(i), "API server", tr, Shown::Message, link, true));
        id
    }
    fn link(&self) -> Option<String> {
        let st = self.0.state::<AppState>();
        let rt = st.rt.lock().unwrap();
        if rt.display.is_some() { rt.display_link.clone() } else { rt.link.clone() }
    }
    fn notify(&self, n: server::Notice) -> String {
        notify_here(&self.0, n)
    }
    fn play(&self, seq: Sequence) -> String {
        start_player(&self.0, HERE, "This board", seq, None, (HERE, "This board"))
    }
    fn sequence(&self) -> Option<server::SequenceStatus> {
        let st = self.0.state::<AppState>();
        let players = st.players.lock().unwrap();
        players.get(HERE).map(|p| p.info.status.clone())
    }
    fn stop(&self) {
        stop_player(&self.0, HERE);
    }
    fn sources(&self) -> Option<Arc<sources::Engine>> {
        Some(self.0.state::<AppState>().sources.clone())
    }
    fn sources_ctx(&self) -> Option<sources::Ctx> {
        Some(sources_ctx(&self.0))
    }
    fn boards(&self) -> Option<Value> {
        Some(agents::api_boards(&self.0))
    }
    fn send_to(&self, target: String, message: Value) -> Option<server::SendFut> {
        Some(agents::api_send(&self.0, target, message))
    }
}

fn next_id(app: &AppHandle, prefix: &str) -> String {
    let st = app.state::<AppState>();
    let mut rt = st.rt.lock().unwrap();
    rt.api_seq += 1;
    format!("{prefix}-{}-{}", now_ms(), rt.api_seq)
}

fn ensure_server_key(st: &AppState) -> Result<(), String> {
    if st.secrets.lock().unwrap().server_key.is_empty() {
        let k = server::new_key();
        secrets::set(secrets::SERVER_KEY, &k)?;
        st.secrets.lock().unwrap().server_key = k;
    }
    Ok(())
}

async fn restart_server(app: &AppHandle) {
    let st = app.state::<AppState>();
    // Stop the old listener first so the port is free again.
    drop(st.server.lock().unwrap().take());
    drop(st.advert.lock().unwrap().take());
    let (on, port, lan, name) = {
        let s = st.settings.lock().unwrap();
        (s.server_enabled, s.server_port, s.server_lan, st.device.clone())
    };
    let status = if !on {
        ServerStatus::default()
    } else if let Err(e) = ensure_server_key(&st) {
        ServerStatus { error: Some(format!("Couldn't save the API key: {e}")), ..Default::default() }
    } else {
        let mut res = server::start(Arc::new(ApiBoard(app.clone())), port, lan).await;
        if res.is_err() {
            // The previous listener may take a moment to let go of the port.
            tokio::time::sleep(Duration::from_millis(300)).await;
            res = server::start(Arc::new(ApiBoard(app.clone())), port, lan).await;
        }
        match res {
            Ok(h) => {
                let p = h.addr.port();
                *st.server.lock().unwrap() = Some(h);
                let mut urls = vec![format!("http://127.0.0.1:{p}")];
                if lan {
                    if let Some(ip) = server::lan_ip() {
                        urls.insert(0, format!("http://{ip}:{p}"));
                    }
                    // So other Rattleboards can find this one, as they find a TV.
                    *st.advert.lock().unwrap() = boards::advertise(&name, p);
                }
                ServerStatus { running: true, error: None, urls }
            }
            Err(e) => ServerStatus { error: Some(e), ..Default::default() },
        }
    };
    *st.server_status.lock().unwrap() = status;
    st.wake.notify_one();
    broadcast(app);
}

#[tauri::command]
async fn regenerate_server_key(app: AppHandle) -> Result<(), String> {
    let k = server::new_key();
    secrets::set(secrets::SERVER_KEY, &k)?;
    app.state::<AppState>().secrets.lock().unwrap().server_key = k;
    broadcast(&app);
    Ok(())
}

// ---------------------------------------------------------------- sequences

/// The player key for sequences shown on this computer's own board.
const HERE: &str = "this";

fn stop_player(app: &AppHandle, target: &str) -> bool {
    let st = app.state::<AppState>();
    let p = st.players.lock().unwrap().remove(target);
    let Some(p) = p else { return false };
    p.task.abort();
    broadcast(app);
    true
}

/// Plays `seq` on this board, or on a real Vestaboard (`to`, with its key) by posting each
/// frame. Replaces whatever that target was playing; returns the sequence id.
fn start_player(
    app: &AppHandle,
    target: &str,
    target_name: &str,
    seq: Sequence,
    to: Option<(SavedBoard, String)>,
    (via, via_name): (&str, &str),
) -> String {
    let st = app.state::<AppState>();
    let id = next_id(app, "seq");
    let status = server::SequenceStatus {
        id: id.clone(),
        name: seq.name.clone(),
        frame: 1,
        frames: seq.frames.len(),
        looping: seq.looping,
    };
    let info = Playing { target: target.into(), target_name: target_name.into(), via: via.into(), via_name: via_name.into(), status };
    {
        // Held while spawning, so the task can't report a frame before it's registered.
        let mut players = st.players.lock().unwrap();
        let task = tauri::async_runtime::spawn(play(app.clone(), target.to_string(), id.clone(), seq, to));
        if let Some(old) = players.insert(target.to_string(), Player { info, task }) {
            old.task.abort();
        }
    }
    st.rt.lock().unwrap().play_error = None;
    broadcast(app);
    id
}

/// Marks frame `n` as showing; false once this sequence has been replaced or stopped.
fn on_frame(app: &AppHandle, target: &str, id: &str, n: usize) -> bool {
    let st = app.state::<AppState>();
    {
        let mut players = st.players.lock().unwrap();
        match players.get_mut(target) {
            Some(p) if p.info.status.id == id => p.info.status.frame = n,
            _ => return false,
        }
    }
    broadcast(app);
    true
}

fn end_player(app: &AppHandle, target: &str, id: &str, error: Option<String>) {
    let st = app.state::<AppState>();
    {
        let mut players = st.players.lock().unwrap();
        if players.get(target).is_some_and(|p| p.info.status.id == id) {
            players.remove(target);
        }
    }
    if error.is_some() {
        st.rt.lock().unwrap().play_error = error;
    }
    broadcast(app);
}

/// Each frame is held for `hold` seconds after its flaps finish. This board's flip time is
/// worked out from the replica's own timing (`vestaboard::flip_ms`), which keeps working
/// while the board window is hidden and its animation isn't running. A real Vestaboard is
/// also given its minimum time between messages.
async fn play(app: AppHandle, target: String, id: String, seq: Sequence, to: Option<(SavedBoard, String)>) {
    let st = app.state::<AppState>();
    let mut prev: Option<Grid> = None;
    let mut i = 0;
    // The history says which sequence each frame was.
    let src = if seq.name.is_empty() { "Sequence".to_string() } else { format!("Sequence · {}", seq.name) };
    loop {
        let f = &seq.frames[i];
        if !on_frame(&app, &target, &id, i + 1) {
            return;
        }
        let wait_ms = match &to {
            None => {
                let (from, speed, dots) = {
                    let s = st.settings.lock().unwrap().clone();
                    let rt = st.rt.lock().unwrap();
                    let from = match (&rt.display, &rt.layout) {
                        (Some(d), _) => d.clone(),
                        // The same picture again flips from blank (see show_message).
                        (None, Some(l)) if *l != f.layout => l.clone(),
                        _ => blank(&s),
                    };
                    (from, s.speed, s.dots())
                };
                let flip = rattleboard_core::dots::change_ms(dots, &from, &f.layout, &f.tr, speed);
                let (a, l, tr, mid, src, link) = (app.clone(), f.layout.clone(), f.tr.clone(), format!("{id}-{}", i + 1), src.clone(), f.link.clone());
                let _ = app.run_on_main_thread(move || show_message(&a, l, Some(mid), &src, tr, link));
                flip as f64 + f.hold * 1000.0
            }
            Some((b, key)) => {
                if let Err(e) = send::post(&st.http, b, key, &f.layout, &f.tr).await {
                    return end_player(&app, &target, &id, Some(format!("{}: {e}", b.name)));
                }
                let from = prev.take().unwrap_or_else(|| vec![vec![0; b.cols]; b.rows].into());
                let flip = rattleboard_core::dots::change_ms(b.dots, &from, &f.layout, &f.tr, 1.0);
                (flip as f64 + f.hold * 1000.0).max(b.min_hold() * 1000.0)
            }
        };
        prev = Some(f.layout.clone());
        tokio::time::sleep(Duration::from_millis(wait_ms as u64)).await;
        i += 1;
        if i == seq.frames.len() {
            if !seq.looping {
                break;
            }
            i = 0;
        }
    }
    end_player(&app, &target, &id, None);
}

// ---------------------------------------------------------------- saved boards and Send

fn find_board(app: &AppHandle, id: &str) -> Result<SavedBoard, String> {
    let st = app.state::<AppState>();
    let boards = st.boards.lock().unwrap();
    boards.iter().find(|b| b.id == id).cloned().ok_or_else(|| "That board was removed".to_string())
}

fn board_key(app: &AppHandle, id: &str) -> String {
    let st = app.state::<AppState>();
    if let Some(k) = st.board_keys.lock().unwrap().get(id) {
        return k.clone();
    }
    let k = secrets::get(&secrets::board_account(id));
    st.board_keys.lock().unwrap().insert(id.to_string(), k.clone());
    k
}

fn save_boards(app: &AppHandle) {
    let st = app.state::<AppState>();
    let boards = st.boards.lock().unwrap().clone();
    boards::save(&st.boards_path, &boards);
    broadcast(app);
}

/// Adds a board, or updates the saved one at the same address. The key goes to the
/// credential store only.
fn keep_board(app: &AppHandle, mut b: SavedBoard, key: &str) -> Result<SavedBoard, String> {
    let st = app.state::<AppState>();
    let existing = {
        let boards = st.boards.lock().unwrap();
        boards.iter().find(|o| o.kind != "cloud" && !b.host.is_empty() && o.host == b.host).map(|o| (o.id.clone(), o.name.clone()))
    };
    if let Some((id, name)) = existing {
        b.id = id;
        if b.name.is_empty() {
            b.name = name;
        }
    }
    secrets::set(&secrets::board_account(&b.id), key)?;
    st.board_keys.lock().unwrap().insert(b.id.clone(), key.to_string());
    {
        let mut boards = st.boards.lock().unwrap();
        match boards.iter_mut().find(|o| o.id == b.id) {
            Some(o) => *o = b.clone(),
            None => boards.push(b.clone()),
        }
    }
    save_boards(app);
    Ok(b)
}

/// Shows a message on this board or a saved one, as a normal post: it ends a running sequence.
async fn send_to_target(app: &AppHandle, target: &str, layout: Grid, tr: Transition, src: &str) -> Result<(), String> {
    if target == HERE {
        stop_player(app, HERE);
        let (a, src, id) = (app.clone(), src.to_string(), next_id(app, "msg"));
        return app.run_on_main_thread(move || show_message(&a, layout, Some(id), &src, tr, None)).map_err(|e| e.to_string());
    }
    let b = find_board(app, target)?;
    stop_player(app, target);
    let key = board_key(app, &b.id);
    send::post(&app.state::<AppState>().http, &b, &key, &layout, &tr).await
}

/// What a board shows right now.
#[cfg_attr(not(windows), allow(dead_code))]
async fn read_target(app: &AppHandle, target: &str) -> Result<Grid, String> {
    let st = app.state::<AppState>();
    if target == HERE {
        let s = st.settings.lock().unwrap().clone();
        return Ok(st.rt.lock().unwrap().layout.clone().unwrap_or_else(|| blank(&s)));
    }
    let b = find_board(app, target)?;
    let key = board_key(app, &b.id);
    let r = if b.kind == "cloud" {
        vestaboard::read_cloud(&st.http, &key).await?
    } else {
        vestaboard::read_local(&st.http, &b.host, &key).await?
    };
    Ok(r.layout)
}

#[tauri::command]
async fn discover_boards(app: AppHandle) -> Vec<boards::Found> {
    let skip = {
        let st = app.state::<AppState>();
        let port = st.server.lock().unwrap().as_ref().map(|h| h.addr.port());
        server::lan_ip().zip(port)
    };
    tauri::async_runtime::spawn_blocking(move || boards::discover(Duration::from_secs(3), skip)).await.unwrap_or_default()
}

/// Adds a board by address and key, finding out what kind of board it is.
#[tauri::command]
async fn add_board(app: AppHandle, host: String, key: String, name: String) -> Result<SavedBoard, String> {
    let key = key.trim().to_string();
    let p = boards::probe(&app.state::<AppState>().http, &host, &key).await?;
    let fallback = if p.kind == "rattleboard" { "Rattleboard" } else { "Board" };
    let name = Some(name.trim().to_string()).filter(|n| !n.is_empty()).or(p.name).unwrap_or_else(|| fallback.into());
    let b = SavedBoard { id: boards::new_id(), name, kind: p.kind, host: p.host, rows: p.rows, cols: p.cols, adaptive: p.adaptive, dots: p.dots };
    keep_board(&app, b, &key)
}

#[tauri::command]
async fn add_cloud_board(app: AppHandle, token: String, name: String) -> Result<SavedBoard, String> {
    let token = token.trim().to_string();
    let r = vestaboard::read_cloud(&app.state::<AppState>().http, &token).await?;
    let name = Some(name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Cloud board".into());
    let (rows, cols) = vestaboard::dims_of(&r.layout);
    let b = SavedBoard { id: boards::new_id(), name, kind: "cloud".into(), host: String::new(), rows, cols, adaptive: false, dots: false };
    keep_board(&app, b, &token)
}

/// What a pasted pair link would add, for the confirmation before saving it (no key).
#[tauri::command]
fn read_pair_link(link: String) -> Result<Value, String> {
    let l = boards::parse_pair(&link)?;
    Ok(json!({ "name": l.name, "host": l.host, "rows": l.rows, "cols": l.cols }))
}

/// Adds the board in a rattleboard://pair link, as shown by another Rattleboard's QR code.
#[tauri::command]
async fn add_pair_link(app: AppHandle, link: String) -> Result<SavedBoard, String> {
    let l = boards::parse_pair(&link)?;
    let p = boards::probe(&app.state::<AppState>().http, &l.host, &l.key).await?;
    let b = SavedBoard { id: boards::new_id(), name: l.name, kind: p.kind, host: p.host, rows: p.rows, cols: p.cols, adaptive: p.adaptive, dots: p.dots };
    keep_board(&app, b, &l.key)
}

/// Looks again at what a saved board is (an older Rattleboard may have been updated).
#[tauri::command]
async fn check_board(app: AppHandle, id: String) -> Result<SavedBoard, String> {
    let mut b = find_board(&app, &id)?;
    let key = board_key(&app, &id);
    let http = app.state::<AppState>().http.clone();
    if b.kind == "cloud" {
        let r = vestaboard::read_cloud(&http, &key).await?;
        (b.rows, b.cols) = vestaboard::dims_of(&r.layout);
    } else {
        let p = boards::probe(&http, &b.host, &key).await?;
        (b.kind, b.rows, b.cols, b.adaptive, b.dots) = (p.kind, p.rows, p.cols, p.adaptive, p.dots);
    }
    let st = app.state::<AppState>();
    let changed = {
        let mut boards = st.boards.lock().unwrap();
        match boards.iter_mut().find(|o| o.id == id) {
            Some(o) if *o != b => {
                *o = b.clone();
                true
            }
            _ => false,
        }
    };
    if changed {
        save_boards(&app);
    }
    Ok(b)
}

#[tauri::command]
fn rename_board(app: AppHandle, st: State<AppState>, id: String, name: String) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Give the board a name".into());
    }
    if let Some(b) = st.boards.lock().unwrap().iter_mut().find(|b| b.id == id) {
        b.name = name.to_string();
    }
    save_boards(&app);
    Ok(())
}

#[tauri::command]
fn remove_board(app: AppHandle, st: State<AppState>, id: String) -> Result<(), String> {
    stop_player(&app, &id);
    secrets::set(&secrets::board_account(&id), "")?;
    st.board_keys.lock().unwrap().remove(&id);
    st.boards.lock().unwrap().retain(|b| b.id != id);
    {
        let mut groups = st.groups.lock().unwrap();
        for g in groups.iter_mut() {
            g.members.retain(|m| *m != id);
        }
        send::save_groups(&st.groups_path, &groups);
    }
    {
        let mut s = st.settings.lock().unwrap();
        if s.notify_target == id || s.send_target == id {
            if s.notify_target == id {
                s.notify_target = HERE.into();
            }
            if s.send_target == id {
                s.send_target = HERE.into();
            }
            s.save(&st.settings_path);
        }
    }
    save_boards(&app);
    Ok(())
}

/// The size a board lays text out at, and whether it shows each message at its own size.
fn target_fit(app: &AppHandle, id: &str) -> Result<((usize, usize), bool), String> {
    if id == HERE {
        let s = app.state::<AppState>().settings.lock().unwrap().clone();
        Ok((s.dims(), s.adaptive))
    } else {
        find_board(app, id).map(|b| ((b.rows, b.cols), b.adaptive))
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn target_dims(app: &AppHandle, id: &str) -> Result<(usize, usize), String> {
    target_fit(app, id).map(|f| f.0)
}

/// The boards a target ("this", a board, "group:<id>" or "all") stands for.
fn destinations(app: &AppHandle, target: &str) -> Result<Vec<String>, String> {
    let st = app.state::<AppState>();
    let boards = st.boards.lock().unwrap().clone();
    let groups = st.groups.lock().unwrap().clone();
    send::destinations(target, &boards, &groups)
}

fn target_name(app: &AppHandle, target: &str) -> String {
    let st = app.state::<AppState>();
    if target == HERE {
        return "This board".into();
    }
    if target == send::ALL {
        return "All boards".into();
    }
    if let Some(gid) = target.strip_prefix(send::GROUP_PREFIX) {
        let groups = st.groups.lock().unwrap();
        return groups.iter().find(|g| g.id == gid).map(|g| g.name.clone()).unwrap_or_else(|| "Group".into());
    }
    let boards = st.boards.lock().unwrap();
    boards.iter().find(|b| b.id == target).map(|b| b.name.clone()).unwrap_or_else(|| "Board".into())
}

/// How a send went on one board, for Compose.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Delivery {
    batch: String,
    target: String,
    name: String,
    /// "queued" (waiting for a real board's minimum gap) | "sent" | "failed" | "rate-limited"
    status: String,
    error: Option<String>,
}

/// Real Vestaboards drop messages that come too fast, so each waits for its turn.
fn queue_turn(app: &AppHandle, b: &SavedBoard) -> Duration {
    if b.kind == "rattleboard" {
        return Duration::ZERO;
    }
    let st = app.state::<AppState>();
    let mut sent = st.sent_at.lock().unwrap();
    let now = Instant::now();
    let turn = sent.get(&b.id).map(|t| *t + Duration::from_secs_f64(b.min_hold())).filter(|t| *t > now).unwrap_or(now);
    sent.insert(b.id.clone(), turn);
    turn - now
}

/// One board's copy of a message: laid out for it, queued if it needs a gap, then sent.
async fn deliver(app: AppHandle, batch: String, id: String, message: Value) -> Result<(), String> {
    let (fit, adaptive) = target_fit(&app, &id)?;
    let (layout, tr) = server::message(&message, fit, adaptive)?;
    if id == HERE {
        return send_to_target(&app, HERE, layout, tr, "Compose").await;
    }
    let b = find_board(&app, &id)?;
    let wait = queue_turn(&app, &b);
    if !wait.is_zero() {
        let d = Delivery { batch, target: id.clone(), name: b.name.clone(), status: "queued".into(), error: None };
        let _ = app.emit("rb://delivery", d);
        tokio::time::sleep(wait).await;
    }
    send_to_target(&app, &id, layout, tr, "Compose").await
}

/// Compose → Send, and Message History → Send to: `message` is a POST body ({"characters"}
/// or {"text"}, plus a transition and a size hint) for one board, a group or all of them.
/// Every board gets its copy at once, laid out for its size (see `server::message`), and
/// one failing never holds up the rest. The target becomes the default for next time;
/// `recent` adds the message to Compose's list.
#[tauri::command]
async fn send_message(app: AppHandle, target: String, message: Value, recent: Option<bool>) -> Result<Vec<Delivery>, String> {
    let dests = destinations(&app, &target)?;
    // Check the message once, so a mistake is one error rather than one per board.
    let (fit, adaptive) = target_fit(&app, &dests[0])?;
    let (first, _) = server::message(&message, fit, adaptive)?;
    let batch = next_id(&app, "send");
    let (a, b, m) = (app.clone(), batch.clone(), message.clone());
    let results = send::fan_out(dests, Duration::from_secs(40), move |id| deliver(a.clone(), b.clone(), id, m.clone())).await;
    let out: Vec<Delivery> = results
        .into_iter()
        .map(|(id, r)| {
            let (status, error) = match r {
                Ok(()) => ("sent", None),
                Err(e) => (send::status_of(&e), Some(e)),
            };
            Delivery { batch: batch.clone(), name: target_name(&app, &id), target: id, status: status.into(), error }
        })
        .collect();
    let st = app.state::<AppState>();
    {
        let mut s = st.settings.lock().unwrap();
        if s.send_target != target {
            s.send_target = target.clone();
            s.save(&st.settings_path);
        }
    }
    if recent.unwrap_or(false) && out.iter().any(|d| d.status == "sent") {
        let mut list = read_recent(&st);
        // The grid that was sent, newest first, each layout once.
        list.retain(|r| r.layout != first);
        list.insert(0, RecentEntry { at: now_ms(), target_name: target_name(&app, &target), layout: first });
        list.truncate(RECENT_MAX);
        if let Ok(s) = serde_json::to_string(&list) {
            let _ = std::fs::write(&st.recent_path, s);
        }
    }
    broadcast(&app);
    Ok(out)
}

fn read_recent(st: &AppState) -> Vec<RecentEntry> {
    std::fs::read_to_string(&st.recent_path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

#[tauri::command]
fn get_recent(st: State<AppState>) -> Vec<RecentEntry> {
    read_recent(&st)
}

fn rattleboard_url(b: &SavedBoard, path: &str) -> String {
    format!("{}/rattleboard/{path}", vestaboard::base_url(&b.host, boards::RATTLEBOARD_PORT))
}

/// One board's part of a sequence. Another Rattleboard plays it by itself; for this board and
/// real Vestaboards (under their minimum gap), this computer plays it.
async fn start_on(app: AppHandle, via: String, id: String, sequence: Value) -> Result<(), String> {
    let (fit, adaptive) = target_fit(&app, &id)?;
    let seq = sequence::parse(&sequence, fit, adaptive)?;
    let via_name = target_name(&app, &via);
    if id == HERE {
        start_player(&app, HERE, "This board", seq, None, (&via, &via_name));
        return Ok(());
    }
    let b = find_board(&app, &id)?;
    let key = board_key(&app, &b.id);
    if b.kind == "rattleboard" {
        let http = app.state::<AppState>().http.clone();
        let seq = if seq.has_dots() && !boards::takes_dots(&http, &b.host, &key).await { seq.clone().plain() } else { seq.clone() };
        let res = http
            .post(rattleboard_url(&b, "sequence"))
            .header("X-Vestaboard-Local-Api-Key", &key)
            .json(&seq.to_json())
            .send()
            .await
            .map_err(vestaboard::describe)?;
        match res.status().as_u16() {
            201 | 200 => {
                stop_player(&app, &id);
                return Ok(());
            }
            400 => {
                let v: Value = res.json().await.unwrap_or_default();
                return Err(v["error"].as_str().unwrap_or("The board refused the sequence").to_string());
            }
            401 | 403 => return Err("Key was rejected".into()),
            // Not a protocol v2 board after all: play it from here.
            _ => {}
        }
    }
    let hold = b.min_hold();
    let seq = Sequence {
        frames: seq.frames.into_iter().map(|f| sequence::Frame { hold: f.hold.max(hold), ..f }).collect(),
        ..seq
    };
    let name = b.name.clone();
    start_player(&app, &id, &name, seq, Some((b, key)), (&via, &via_name));
    Ok(())
}

/// Compose → Play sequence, on one board, a group or all of them.
#[tauri::command]
async fn play_sequence(app: AppHandle, target: String, sequence: Value) -> Result<Vec<Delivery>, String> {
    let dests = destinations(&app, &target)?;
    let (fit, adaptive) = target_fit(&app, &dests[0])?;
    sequence::parse(&sequence, fit, adaptive)?;
    let batch = next_id(&app, "play");
    let (a, v, s) = (app.clone(), target.clone(), sequence.clone());
    let results = send::fan_out(dests, send::TIMEOUT, move |id| start_on(a.clone(), v.clone(), id, s.clone())).await;
    Ok(results
        .into_iter()
        .map(|(id, r)| Delivery {
            batch: batch.clone(),
            name: target_name(&app, &id),
            status: if r.is_ok() { "sent".into() } else { "failed".into() },
            error: r.err(),
            target: id,
        })
        .collect())
}

/// Stops what one board, a group or all of them are playing.
#[tauri::command]
async fn stop_sequence(app: AppHandle, target: String) -> Result<(), String> {
    let dests = destinations(&app, &target).unwrap_or_else(|_| vec![target.clone()]);
    let a = app.clone();
    let results = send::fan_out(dests, send::TIMEOUT, move |id| {
        let app = a.clone();
        async move {
            if stop_player(&app, &id) || id == HERE {
                return Ok(());
            }
            let b = find_board(&app, &id)?;
            if b.kind != "rattleboard" {
                return Ok(());
            }
            let key = board_key(&app, &b.id);
            let http = app.state::<AppState>().http.clone();
            let res = http.delete(rattleboard_url(&b, "sequence")).header("X-Vestaboard-Local-Api-Key", &key).send().await.map_err(vestaboard::describe)?;
            vestaboard::ok_or_status(res).await
        }
    })
    .await;
    results.into_iter().find_map(|(_, r)| r.err()).map_or(Ok(()), Err)
}

/// What another Rattleboard is playing, for Compose.
#[tauri::command]
async fn remote_sequence(app: AppHandle, target: String) -> Result<Value, String> {
    let b = find_board(&app, &target)?;
    if b.kind != "rattleboard" {
        return Ok(json!({ "running": false }));
    }
    let key = board_key(&app, &b.id);
    let http = app.state::<AppState>().http.clone();
    let res = http.get(rattleboard_url(&b, "sequence")).header("X-Vestaboard-Local-Api-Key", &key).send().await.map_err(vestaboard::describe)?;
    if !res.status().is_success() {
        return Err(format!("Board answered HTTP {}", res.status().as_u16()));
    }
    res.json().await.map_err(|_| "Response wasn't JSON".to_string())
}

/// Settings → Boards → Groups: the whole list, as edited.
#[tauri::command]
fn set_groups(app: AppHandle, st: State<AppState>, groups: Vec<send::Group>) {
    let boards = st.boards.lock().unwrap().clone();
    let groups = send::clean_groups(groups, &boards);
    send::save_groups(&st.groups_path, &groups);
    *st.groups.lock().unwrap() = groups.clone();
    {
        // Targets that pointed at a deleted group fall back to this board.
        let mut s = st.settings.lock().unwrap();
        let gone = |t: &str| t.strip_prefix(send::GROUP_PREFIX).is_some_and(|g| !groups.iter().any(|x| x.id == g));
        if gone(&s.send_target) || gone(&s.notify_target) {
            if gone(&s.send_target) {
                s.send_target = HERE.into();
            }
            if gone(&s.notify_target) {
                s.notify_target = HERE.into();
            }
            s.save(&st.settings_path);
        }
    }
    broadcast(&app);
}

/// The same layout POST {"text"} produces, for Compose's live preview.
#[tauri::command]
fn layout_text(text: String, rows: usize, cols: usize) -> Grid {
    vestaboard::text_layout(&text, rows.clamp(1, vestaboard::MAX_ROWS), cols.clamp(1, vestaboard::MAX_COLS))
}

#[tauri::command]
fn get_drafts(st: State<AppState>) -> Value {
    std::fs::read_to_string(&st.drafts_path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .filter(|v| v.is_array())
        .unwrap_or_else(|| json!([]))
}

/// Compose drafts: text, grids and sequences, never keys.
#[tauri::command]
fn save_drafts(st: State<AppState>, drafts: Value) -> Result<(), String> {
    if !drafts.is_array() {
        return Err("Drafts must be a list".into());
    }
    if let Some(dir) = st.drafts_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let s = serde_json::to_string(&drafts).map_err(|e| e.to_string())?;
    std::fs::write(&st.drafts_path, s).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- pairing

#[derive(Serialize)]
struct PairQr {
    svg: String,
    url: String,
}

/// The QR code a phone scans to add this board. Only shown on demand, so it isn't part of
/// the state snapshot; the key it carries never leaves this computer otherwise.
#[tauri::command]
fn pair_qr(st: State<AppState>) -> Result<PairQr, String> {
    let s = st.settings.lock().unwrap().clone();
    if !s.server_lan {
        return Err("Turn on Other devices first".into());
    }
    let base = {
        let sv = st.server_status.lock().unwrap();
        if !sv.running {
            return Err("The API server isn't running".into());
        }
        sv.urls.first().filter(|u| !u.contains("127.0.0.1")).cloned()
    };
    let base = base.ok_or("No network address found; is this computer on Wi-Fi or Ethernet?")?;
    let key = st.secrets.lock().unwrap().server_key.clone();
    let (rows, cols) = s.dims();
    let name = st.device.clone();
    let url = boards::pair_url(&base, &key, &name, rows, cols);
    let code = qrcode::QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(232, 232)
        .dark_color(qrcode::render::svg::Color("#1b1b1d"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();
    let svg = svg.find("<svg").map(|i| svg[i..].to_string()).unwrap_or(svg);
    Ok(PairQr { svg, url })
}

// ---------------------------------------------------------------- notifications (Windows)

#[tauri::command]
fn notify_request_access(app: AppHandle) -> Result<(), String> {
    notify::request_access(&app)
}

// ---------------------------------------------------------------- commands

/// The picture on the board now, for flip dots.
#[tauri::command]
fn board_dots(st: State<AppState>) -> Option<Arc<Dots>> {
    let rt = st.rt.lock().unwrap();
    rt.display.as_ref().or(rt.layout.as_ref()).and_then(|g| g.dots.clone())
}

#[tauri::command]
fn get_state(st: State<AppState>) -> Snapshot {
    snapshot(&st)
}

#[tauri::command]
fn update_settings(app: AppHandle, patch: serde_json::Value) -> Result<(), String> {
    apply_settings(&app, patch)
}

fn apply_settings(app: &AppHandle, patch: serde_json::Value) -> Result<(), String> {
    let st = app.state::<AppState>();
    // Window queries happen before any lock is taken (see show_message).
    let board_pos = board(app).filter(|w| w.is_visible().unwrap_or(false)).and_then(|w| w.outer_position().ok());
    let board_mon = board(app).and_then(|w| w.current_monitor().ok().flatten()).map(|m| (m.position().x as f64, m.position().y as f64));
    let (old, new) = {
        let mut s = st.settings.lock().unwrap();
        let old = s.clone();
        let mut new = s.merge(patch)?;
        if old.mode == "toast" && new.floating() {
            // Pinning a visible toast keeps it right where it is.
            if let Some(p) = board_pos {
                new.custom = Point { x: p.x as f64, y: p.y as f64 };
            }
        }
        if !old.fullscreen() && new.fullscreen() {
            new.windowed_mode = old.mode.clone();
        }
        let screen_moved = old.screen_name != new.screen_name || old.screen_pos != new.screen_pos;
        if screen_moved && new.floating() && old.custom == new.custom {
            // A widget moved to another display keeps its spot on the display it was on.
            let (ox, oy) = if old.screen_name.is_empty() { board_mon.unwrap_or((0.0, 0.0)) } else { (old.screen_pos.x, old.screen_pos.y) };
            let (x, y) = fullscreen::same_spot((new.custom.x as i32, new.custom.y as i32), (ox as i32, oy as i32), (new.screen_pos.x as i32, new.screen_pos.y as i32));
            new.custom = Point { x: x as f64, y: y as f64 };
        }
        *s = new.clone();
        new.save(&st.settings_path);
        (old, new)
    };
    focus::set_own_fullscreen(new.fullscreen());
    // Into or out of full screen first, so a pop-up or widget is then placed as usual.
    let screen_moved = old.screen_name != new.screen_name || old.screen_pos != new.screen_pos;
    if old.fullscreen() != new.fullscreen() || (new.fullscreen() && screen_moved) {
        if new.fullscreen() {
            cover_screen(app);
        } else {
            uncover_screen(app);
        }
    } else if new.fullscreen() && old.finish != new.finish {
        if let Some(w) = board(app) {
            let _ = w.set_background_color(Some(backdrop(&new)));
        }
    }
    if old.mode != new.mode || old.float_layer != new.float_layer {
        apply_layering(app);
    }
    if old.mode != new.mode || old.position != new.position || old.custom != new.custom || screen_moved {
        place_board(app, None);
    }
    if old.mode != new.mode {
        let _ = app.emit_to("board", "rb://mode", ());
    }
    if old.server_enabled != new.server_enabled || old.server_port != new.server_port || old.server_lan != new.server_lan {
        let h = app.clone();
        tauri::async_runtime::spawn(async move { restart_server(&h).await });
    }
    if old.source != new.source || old.host != new.host || old.poll_every != new.poll_every || old.polling != new.polling {
        let mut rt = st.rt.lock().unwrap();
        if old.source != new.source || old.host != new.host {
            rt.remote_id = None;
            rt.remote_layout = None;
            rt.conn = "idle".into();
            rt.error = None;
        }
        drop(rt);
        st.wake.notify_one();
    }
    if old.launch_login != new.launch_login && new.setup_done {
        set_autostart(app, new.launch_login);
    }
    if old.update_check != new.update_check {
        updates::sync_tray(app);
    }
    if old.plugin_update_check != new.plugin_update_check {
        community::recheck_cached(app);
    }
    if old.polling != new.polling || old.source != new.source {
        sync_pause_item(app);
    }
    if old.screensaver != new.screensaver {
        let h = app.clone();
        tauri::async_runtime::spawn(async move { sync_saver_feed(&h).await });
    }
    if old.paused() != new.paused() {
        pause_changed(app, &new);
    } else if old.pause_until != new.pause_until {
        sync_popup_pause_menu(app);
    }
    broadcast(app);
    Ok(())
}

fn set_autostart(app: &AppHandle, on: bool) {
    let al = app.autolaunch();
    let _ = if on { al.enable() } else { al.disable() };
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SecretsOut {
    local_key: String,
    cloud_token: String,
    server_key: String,
}

#[tauri::command]
fn get_secrets(st: State<AppState>) -> SecretsOut {
    let s = st.secrets.lock().unwrap();
    SecretsOut { local_key: s.local_key.clone(), cloud_token: s.cloud_token.clone(), server_key: s.server_key.clone() }
}

#[tauri::command]
fn set_secret(app: AppHandle, st: State<AppState>, kind: String, value: String) -> Result<(), String> {
    let value = value.trim().to_string();
    let account = if kind == "cloud" { secrets::CLOUD_TOKEN } else { secrets::LOCAL_KEY };
    secrets::set(account, &value)?;
    {
        let mut s = st.secrets.lock().unwrap();
        if kind == "cloud" {
            s.cloud_token = value;
        } else {
            s.local_key = value;
        }
    }
    {
        let mut rt = st.rt.lock().unwrap();
        rt.remote_id = None;
        rt.remote_layout = None;
    }
    st.wake.notify_one();
    broadcast(&app);
    Ok(())
}

#[derive(Serialize)]
struct TestResult {
    layout: Grid,
}

#[tauri::command]
async fn test_connection(app: AppHandle) -> Result<TestResult, String> {
    {
        let st = app.state::<AppState>();
        st.rt.lock().unwrap().conn = "testing".into();
    }
    broadcast(&app);
    check(&app).await.map(|layout| TestResult { layout })
}

#[derive(Serialize)]
struct Found {
    name: String,
    ip: String,
}

/// Boards to mirror, for setup: Rattleboards announcing themselves first, then a Vestaboard
/// at its default vestaboard.local name.
#[tauri::command]
async fn scan_boards(app: AppHandle) -> Vec<Found> {
    let (rattleboards, vestaboards) = tokio::join!(discover_boards(app), vestaboard::scan());
    let ours = rattleboards.into_iter().map(|f| Found { name: f.name, ip: f.host });
    ours.chain(vestaboards.into_iter().map(|(name, ip)| Found { name: format!("{name} (Local API)"), ip })).collect()
}

#[tauri::command]
fn show_board(app: AppHandle) {
    hide_tray(&app);
    present_board(&app, true);
}

/// The board pops up and plays a short demo of its kind (demo.js), then goes back to its message.
#[tauri::command]
fn show_demo(app: AppHandle) {
    let _ = app.emit_to("board", "rb://demo", ());
    present_board(&app, true);
}

#[tauri::command]
fn replay(app: AppHandle, st: State<AppState>, last_change: Option<bool>) {
    hide_tray(&app);
    {
        let mut rt = st.rt.lock().unwrap();
        // The tray replays the last message even after an alert ends or the rotation moves on.
        // The button on the board replays the picture the user is looking at.
        if last_change == Some(true) {
            if let Some((grid, link)) = rt.last_replay().map(|(g, l)| (g.clone(), l.map(str::to_owned))) {
                if rt.layout.as_ref() != Some(&grid) || rt.link != link {
                    rt.display = Some(grid);
                    rt.display_link = link;
                    rt.transition = Transition::default();
                } else {
                    rt.display = None;
                    rt.display_link = None;
                }
            }
        }
        rt.seq += 1;
    }
    broadcast(&app);
    present_board(&app, false);
}

#[tauri::command]
fn show_history_entry(app: AppHandle, st: State<AppState>, id: i64) {
    {
        let mut rt = st.rt.lock().unwrap();
        let Some(h) = rt.history.iter().find(|h| h.id == id).cloned() else { return };
        rt.transition = Transition::default();
        let current = rt.display.clone().or_else(|| rt.layout.clone());
        if current.as_ref() == Some(&h.layout) {
            rt.seq += 1;
        }
        rt.display_link = h.link.clone();
        rt.display = if rt.layout.as_ref() == Some(&h.layout) { None } else { Some(h.layout) };
    }
    broadcast(&app);
    present_board(&app, false);
}

#[tauri::command]
fn clear_history(app: AppHandle, st: State<AppState>) {
    st.rt.lock().unwrap().history.clear();
    save_history(&st);
    broadcast(&app);
}

/// Opens Rattleboard's page in the default browser. Only ever that one address, so the
/// pages need no opener permission of their own.
#[tauri::command]
fn open_site(app: AppHandle) {
    use tauri_plugin_opener::OpenerExt;
    let _ = app.opener().open_url(SITE, None::<&str>);
}

/// Opens the web address of a card: what's on the board now, or a Message history entry's.
/// Only those addresses, and only http(s) (checked again here), so a page can't open anything
/// else. Debug builds with RATTLEBOARD_OPEN_LINKS=log only log it, for testing without a
/// browser.
#[tauri::command]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let known = {
        let st = app.state::<AppState>();
        let rt = st.rt.lock().unwrap();
        [rt.link.as_ref(), rt.display_link.as_ref()].into_iter().flatten().any(|l| *l == url) || rt.history.iter().any(|h| h.link.as_deref() == Some(url.as_str()))
    };
    let link = rattleboard_core::plugins::safe_link(&url).filter(|l| known && *l == url).ok_or("That link can't be opened")?;
    // One click, one browser tab: the same link again within 2 s is taken as the same click.
    static LAST: Mutex<Option<(String, i64)>> = Mutex::new(None);
    {
        let mut last = LAST.lock().unwrap();
        if last.as_ref().is_some_and(|(l, t)| *l == link && now_ms() - t < 2000) {
            return Ok(());
        }
        *last = Some((link.clone(), now_ms()));
    }
    if cfg!(debug_assertions) && std::env::var("RATTLEBOARD_OPEN_LINKS").as_deref() == Ok("log") {
        eprintln!("open_link: {link}");
        return Ok(());
    }
    app.opener().open_url(link, None::<&str>).map_err(|e| e.to_string())
}

/// Opens the Ko-fi page for supporting Rattleboard. Like open_site, a single fixed address.
#[tauri::command]
fn open_kofi(app: AppHandle) {
    use tauri_plugin_opener::OpenerExt;
    let _ = app.opener().open_url(KOFI, None::<&str>);
}

/// Opens a section of the README on GitHub, e.g. "home-assistant". Only a plain anchor name
/// is accepted, so the address can't be steered anywhere else.
#[tauri::command]
fn open_docs(app: AppHandle, section: String) {
    use tauri_plugin_opener::OpenerExt;
    if section.is_empty() || section.len() > 60 || !section.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
        return;
    }
    let _ = app.opener().open_url(format!("https://github.com/slastrina/rattleboard#{section}"), None::<&str>);
}

#[tauri::command]
fn open_window(app: AppHandle, view: String) {
    open_panel(&app, &view);
}

#[tauri::command]
fn close_window(app: AppHandle, label: String) {
    if let Some(w) = app.get_webview_window(&label) {
        let _ = if label == "panel" { w.close() } else { w.hide() };
    }
}

#[tauri::command]
fn finish_setup(app: AppHandle, st: State<AppState>) {
    let login = {
        let mut s = st.settings.lock().unwrap();
        s.setup_done = true;
        s.save(&st.settings_path);
        s.launch_login
    };
    set_autostart(&app, login);
    if let Some(w) = app.get_webview_window("panel") {
        let _ = w.close();
    }
    st.wake.notify_one();
    broadcast(&app);
    let h = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(350)).await;
        present_board(&h, false);
    });
}

/// Lets the display sleep again, hides the windows and closes the API server, before quitting
/// or restarting into an update.
fn before_exit(app: &AppHandle) {
    fullscreen::keep_awake(false);
    for w in app.webview_windows().values() {
        let _ = w.hide();
    }
    drop(app.state::<AppState>().server.lock().unwrap().take());
}

#[tauri::command]
fn quit(app: AppHandle) {
    before_exit(&app);
    app.exit(0);
    // Backstop: if the event loop doesn't wind down (seen on Windows), leave anyway.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(1500));
        std::process::exit(0);
    });
}

#[tauri::command]
fn board_resize(app: AppHandle, width: f64, height: f64) {
    let Some(w) = board(&app) else { return };
    if app.state::<AppState>().settings.lock().unwrap().fullscreen() {
        // The window is the display's size; the page fits the board into it.
        return;
    }
    let size = tauri::LogicalSize::new(width + SHADOW * 2.0, height + SHADOW * 2.0);
    let _ = w.set_size(size);
    // A message of another size resizes the board: a pop-up stays anchored to its corner and a
    // pinned widget keeps its top-left, both kept on screen.
    place_board(&app, Some(size.to_physical(w.scale_factor().unwrap_or(1.0))));
}

/// Where the pointer really is, relative to the calling window's content, in CSS pixels; None
/// while the window is hidden or the position can't be read. The board checks it because an
/// unfocused, always-on-top window often misses mouseleave, and a stuck hover would hold a
/// pop-up's countdown for ever. Only window queries, no lock.
#[tauri::command]
fn cursor_in_window(app: AppHandle, window: tauri::WebviewWindow) -> Option<Point> {
    if !window.is_visible().unwrap_or(false) {
        return None;
    }
    let c = app.cursor_position().ok()?;
    let p = window.inner_position().ok()?;
    let f = window.scale_factor().ok().filter(|f| *f > 0.0).unwrap_or(1.0);
    Some(Point { x: (c.x - p.x as f64) / f, y: (c.y - p.y as f64) / f })
}

#[tauri::command]
fn board_hidden(app: AppHandle) {
    if let Some(w) = board(&app) {
        let _ = w.hide();
    }
    clear_focus_summary(&app);
}

#[tauri::command]
fn board_drag_start(app: AppHandle, st: State<AppState>) {
    if let Some(w) = board(&app) {
        st.rt.lock().unwrap().drag_origin = w.outer_position().ok();
    }
}

#[tauri::command]
fn board_drag_move(app: AppHandle, st: State<AppState>, dx: f64, dy: f64) {
    let Some(w) = board(&app) else { return };
    let Some(o) = st.rt.lock().unwrap().drag_origin else { return };
    let (wa, scale) = work_area(&app, &w);
    let size = w.outer_size().unwrap_or_default();
    let (x, y) = (o.x + (dx * scale) as i32, o.y + (dy * scale) as i32);
    // Kept on the display under the pointer (or the board's middle), so it can be dragged
    // across to another one, whichever side of this one it's on.
    let under = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.monitor_from_point(x as f64 + size.width as f64 / 2.0, y as f64 + size.height as f64 / 2.0).ok().flatten());
    let (x, y) = match under {
        Some(m) => clamp_to(m.work_area(), size, m.scale_factor(), x, y),
        None => clamp_to(&wa, size, scale, x, y),
    };
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

/// Release: a toast snaps to the nearest corner; a floating board stays where it was dropped.
#[tauri::command]
fn board_drag_end(app: AppHandle, st: State<AppState>) {
    let Some(w) = board(&app) else { return };
    if st.rt.lock().unwrap().drag_origin.take().is_none() {
        return;
    }
    let (wa, scale) = work_area(&app, &w);
    let size = w.outer_size().unwrap_or_default();
    let pos = w.outer_position().unwrap_or_default();
    let centre = (pos.x as f64 + size.width as f64 / 2.0, pos.y as f64 + size.height as f64 / 2.0);
    let dropped_on = app.monitor_from_point(centre.0, centre.1).ok().flatten().or_else(|| w.current_monitor().ok().flatten());
    {
        let mut s = st.settings.lock().unwrap();
        // Dropped on a display: that's the board's display from now on.
        if let Some(m) = &dropped_on {
            s.screen_name = m.name().cloned().unwrap_or_default();
            s.screen_pos = Point { x: m.position().x as f64, y: m.position().y as f64 };
        }
        if s.floating() {
            s.custom = Point { x: pos.x as f64, y: pos.y as f64 };
        } else {
            let dist = |(_, x, y): &(&str, i32, i32)| ((x - pos.x) as f64).hypot((y - pos.y) as f64);
            let corners = corner_positions(&wa, size, scale);
            if let Some(c) = corners.iter().min_by(|a, b| dist(a).total_cmp(&dist(b))) {
                s.position = c.0.into();
            }
        }
        s.save(&st.settings_path);
    }
    place_board(&app, None);
    broadcast(&app);
}

#[tauri::command]
fn tray_resize(app: AppHandle, height: f64) {
    if let Some(w) = app.get_webview_window("tray") {
        let _ = w.set_size(tauri::LogicalSize::new(TRAY_W + TRAY_PAD * 2.0, height));
    }
}

#[tauri::command]
fn panel_resize(app: AppHandle, width: f64, height: f64) {
    if let Some(w) = app.get_webview_window("panel") {
        // Fit the content, but never taller than the screen; the page scrolls beyond that.
        let max_h = w
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| m.work_area().size.height as f64 / m.scale_factor() - 80.0)
            .unwrap_or(800.0);
        let _ = w.set_size(tauri::LogicalSize::new(width, height.min(max_h)));
        // Sized once per view, so re-centring here never moves a window the user placed mid-use.
        let _ = w.center();
        if !w.is_visible().unwrap_or(true) {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }
}

// ---------------------------------------------------------------- app

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Wayland doesn't let apps place their own windows, so the pop-up couldn't go in its
    // corner; run under XWayland where there is one (GTK falls back to Wayland if not).
    // RATTLEBOARD_NATIVE_WAYLAND=1, or a GDK_BACKEND of the user's own, keeps native Wayland.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() && std::env::var_os("GDK_BACKEND").is_none() && std::env::var_os("RATTLEBOARD_NATIVE_WAYLAND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11,wayland");
    }
    #[cfg(target_os = "macos")]
    fullscreen::no_system_fullscreen_item();
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(app_menu).on_menu_event(|app, e| {
        if e.id() == "fullscreen" {
            toggle_fullscreen(app.clone());
        }
    });
    // A profile (debug builds) may run beside the real app, or beside another profile.
    let builder = if profile().is_none() {
        builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let setup = !app.state::<AppState>().settings.lock().unwrap().setup_done;
            open_panel(app, if setup { "setup" } else { "settings" });
        }))
    } else {
        builder
    };
    let app = builder
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_state,
            update_settings,
            get_secrets,
            set_secret,
            test_connection,
            scan_boards,
            show_board,
            replay,
            show_history_entry,
            clear_history,
            open_window,
            close_window,
            finish_setup,
            board_dots,
            quit,
            board_resize,
            board_hidden,
            pause_popups,
            resume_popups,
            saver_status,
            saver_install,
            saver_uninstall,
            saver_open_settings,
            cursor_in_window,
            board_drag_start,
            board_drag_move,
            board_drag_end,
            tray_resize,
            panel_resize,
            regenerate_server_key,
            discover_boards,
            add_board,
            add_cloud_board,
            add_pair_link,
            check_board,
            rename_board,
            remove_board,
            send_message,
            play_sequence,
            stop_sequence,
            remote_sequence,
            layout_text,
            get_drafts,
            save_drafts,
            get_recent,
            pair_qr,
            notify_request_access,
            set_groups,
            read_pair_link,
            toggle_fullscreen,
            list_screens,
            hide_pointer,
            open_site,
            open_kofi,
            open_docs,
            updates::check_for_updates,
            updates::open_update,
            updates::update_notes,
            updates::install_update,
            get_sources,
            save_sources,
            add_source,
            import_plugin,
            read_plugin_link,
            describe_plugin,
            community::community_index,
            community::community_detail,
            community::community_manifest,
            community::community_installed,
            community::community_updates,
            community::community_review,
            community::community_skip,
            community::open_community,
            remove_plugin,
            approve_plugin,
            set_source_secret,
            reveal_source_secret,
            show_demo,
            source_preview,
            open_link,
            sources_next,
            export_source,
            agents::agents_list,
            agents::agents_preview,
            agents::agents_apply,
            focus_summary_open,
            focus_request_access,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let cfg = profile_dir(app.path().app_config_dir()?);
            let data = profile_dir(app.path().app_data_dir()?);
            if profile().is_some() {
                let _ = secrets::PROFILE_FILE.set(cfg.join("secrets.json"));
            }
            std::thread::spawn(agents::refresh_skills);
            let settings_path = cfg.join("settings.json");
            let history_path = data.join("history.json");
            let boards_path = cfg.join("boards.json");
            let drafts_path = cfg.join("drafts.json");
            let groups_path = cfg.join("groups.json");
            let recent_path = data.join("recent.json");
            let engine = Arc::new(sources::Engine::new(sources::Paths {
                config: Some(cfg.join("sources.json")),
                plugins: Some(cfg.join("plugins.json")),
                seen: Some(data.join("seen.json")),
            }));
            let settings = Settings::load(&settings_path).at_launch();
            let history: Vec<HistoryEntry> = std::fs::read_to_string(&history_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            let setup_done = settings.setup_done;
            let floating = settings.floating();
            let full = settings.fullscreen();
            app.manage(AppState {
                settings: Mutex::new(settings),
                rt: Mutex::new(Runtime { history, ..Default::default() }),
                secrets: Mutex::new(Secrets {
                    local_key: secrets::get(secrets::LOCAL_KEY),
                    cloud_token: secrets::get(secrets::CLOUD_TOKEN),
                    server_key: secrets::get(secrets::SERVER_KEY),
                }),
                http: vestaboard::client(),
                wake: Notify::new(),
                server: Mutex::new(None),
                saver: Mutex::new(None),
                server_status: Mutex::new(ServerStatus::default()),
                advert: Mutex::new(None),
                boards: Mutex::new(boards::load(&boards_path)),
                board_keys: Mutex::new(HashMap::new()),
                players: Mutex::new(HashMap::new()),
                groups: Mutex::new(send::load_groups(&groups_path)),
                sent_at: Mutex::new(HashMap::new()),
                notify: Mutex::new(NotifyInfo {
                    supported: notify::SUPPORTED,
                    access: if notify::SUPPORTED { "unspecified" } else { "unavailable" }.into(),
                    apps: vec![],
                }),
                sources: engine.clone(),
                hub: Mutex::new(HashMap::new()),
                settings_path,
                history_path,
                boards_path,
                drafts_path,
                recent_path,
                groups_path,
                device: device_name(),
            });

            let h = app.handle().clone();
            {
                let h = h.clone();
                engine.on_change(Arc::new(move || {
                    let _ = h.emit("rb://sources", ());
                    broadcast(&h);
                }));
            }
            create_board(&h)?;
            #[cfg(target_os = "macos")]
            if let Some(p) = board(&h).and_then(|w| w.ns_window().ok()) {
                let a = h.clone();
                fullscreen::watch_escape(p, move || {
                    let full = a.state::<AppState>().settings.lock().unwrap().fullscreen();
                    if full {
                        toggle_fullscreen(a.clone());
                    }
                    full
                });
            }
            create_tray_window(&h)?;

            let mut tray = TrayIconBuilder::with_id("main")
                .tooltip("Rattleboard")
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { rect, button, button_state: MouseButtonState::Up, .. } = event {
                        // On Windows a right-click opens the native menu instead (the usual convention).
                        if button == MouseButton::Left || (OS == "mac" && button == MouseButton::Right) {
                            toggle_tray(tray.app_handle(), rect);
                        }
                    }
                });
            #[cfg(not(target_os = "macos"))]
            {
                use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
                let full_item = CheckMenuItem::with_id(app, "fullscreen", "Full screen", true, full, Some("F11"))?;
                app.manage(FullItem(full_item.clone()));
                let pause_item = MenuItem::with_id(app, "pause", "Pause checking", true, None::<&str>)?;
                let resume_popups_item = MenuItem::with_id(app, "resume_popups", "Resume pop-ups", false, None::<&str>)?;
                let popup_pause = Submenu::with_id_and_items(
                    app,
                    "pause_popups",
                    "Pause pop-ups",
                    true,
                    &[
                        &MenuItem::with_id(app, "pause_1h", "For 1 hour", true, None::<&str>)?,
                        &MenuItem::with_id(app, "pause_2h", "For 2 hours", true, None::<&str>)?,
                        &MenuItem::with_id(app, "pause_on", "Until I resume", true, None::<&str>)?,
                        &PredefinedMenuItem::separator(app)?,
                        &resume_popups_item,
                    ],
                )?;
                let menu = Menu::with_items(
                    app,
                    &[
                        &MenuItem::with_id(app, "show", "Show board", true, None::<&str>)?,
                        &MenuItem::with_id(app, "next", "Next source", true, None::<&str>)?,
                        &full_item,
                        &pause_item,
                        &popup_pause,
                        &MenuItem::with_id(app, "compose", "Compose…", true, None::<&str>)?,
                        &MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?,
                        &PredefinedMenuItem::separator(app)?,
                        &MenuItem::with_id(app, "check_updates", "Check for updates…", true, None::<&str>)?,
                        &MenuItem::with_id(app, "site", concat!("Rattleboard v", env!("CARGO_PKG_VERSION"), " on iokig.com"), true, None::<&str>)?,
                        &MenuItem::with_id(app, "kofi", "Support Rattleboard on Ko-fi", true, None::<&str>)?,
                        &PredefinedMenuItem::separator(app)?,
                        &MenuItem::with_id(app, "quit", "Quit Rattleboard", true, None::<&str>)?,
                    ],
                )?;
                app.manage(TrayMenu(menu.clone()));
                app.manage(PauseItem(pause_item));
                app.manage(PopupPauseMenu(popup_pause, resume_popups_item));
                sync_pause_item(&h);
                sync_popup_pause_menu(&h);
                tray = tray.menu(&menu).on_menu_event(|app, e| match e.id().as_ref() {
                    "update" | "check_updates" => open_panel(app, "update"),
                    "plugin_updates" => open_panel(app, "settings/sources/updates"),
                    "show" => present_board(app, true),
                    "next" => sources_next(app.clone()),
                    "fullscreen" => toggle_fullscreen(app.clone()),
                    "pause" => {
                        let polling = app.state::<AppState>().settings.lock().unwrap().polling;
                        let _ = apply_settings(app, json!({ "polling": !polling }));
                    }
                    "pause_1h" => pause_popups(app.clone(), Some(60)),
                    "pause_2h" => pause_popups(app.clone(), Some(120)),
                    "pause_on" => pause_popups(app.clone(), None),
                    "resume_popups" => resume_popups(app.clone()),
                    "compose" => open_panel(app, "compose"),
                    "settings" => open_panel(app, "settings"),
                    "site" => open_site(app.clone()),
                    "kofi" => open_kofi(app.clone()),
                    "quit" => quit(app.clone()),
                    _ => {}
                });
            }
            if let Some(img) = tray_image(false) {
                tray = tray.icon(img).icon_as_template(OS == "mac");
            }
            // Linux: only where a tray icon would show (see `fullscreen::linux::tray_available`);
            // otherwise Settings opens as a normal window instead, and launching Rattleboard
            // again brings it back.
            #[cfg(target_os = "linux")]
            let has_tray = fullscreen::linux::tray_available();
            #[cfg(not(target_os = "linux"))]
            let has_tray = true;
            HAS_TRAY.store(has_tray, std::sync::atomic::Ordering::Relaxed);
            if has_tray {
                tray.build(app)?;
            } else {
                eprintln!("Rattleboard: no system tray here (on GNOME, install the AppIndicator extension); opening Settings as a window");
            }

            tauri::async_runtime::spawn(poll_loop(h.clone()));
            tauri::async_runtime::spawn(sources_loop(h.clone()));
            tauri::async_runtime::spawn(pause_loop(h.clone()));
            let h4 = h.clone();
            tauri::async_runtime::spawn(async move {
                // An installed screen saver from an older version becomes this version's.
                if saver::refresh(h4.path().resource_dir().ok()) {
                    eprintln!("[saver] updated the installed screen saver");
                }
                sync_saver_feed(&h4).await;
            });
            tauri::async_runtime::spawn(watch_screens(h.clone()));
            notify::start(&h);
            // Focus / Do Not Disturb: read now and then; macOS asks for access once.
            focus::set_own_fullscreen(full);
            #[cfg(target_os = "macos")]
            eprintln!(
                "[focus] macOS INFocusStatusCenter authorizationStatus at launch: {}; Communication Notifications entitlement: {}",
                focus::mac::authorization().map_or("class missing (before macOS 12)", focus::mac_access_name),
                if focus::mac::entitled() { "yes" } else { "no" }
            );
            let focus_on = h.state::<AppState>().settings.lock().unwrap().focus_mode != "ignore";
            if focus_on && !focus::fake_set() {
                focus::request_access(false);
            }
            let h3 = h.clone();
            focus::watch(move |now| focus_changed(&h3, now));
            tauri::async_runtime::spawn(updates::run(h.clone()));
            tauri::async_runtime::spawn(community::run(h.clone()));
            let h2 = h.clone();
            tauri::async_runtime::spawn(async move { restart_server(&h2).await });
            // Debug profiles: RATTLEBOARD_OPEN=settings/sources opens a window at launch, for
            // trying things out (and screenshots) without clicking through the tray.
            let open = profile().and(std::env::var("RATTLEBOARD_OPEN").ok());
            if let Some(view) = open {
                open_panel(&h, &view);
            } else if !setup_done {
                open_panel(&h, "setup");
            } else if full {
                // Once the event loop runs and the window exists on screen.
                let h2 = h.clone();
                let _ = h.run_on_main_thread(move || cover_screen(&h2));
            } else if floating {
                // A floating board is always on screen, even before the first check answers.
                present_board(&h, false);
            }
            if !has_tray && setup_done && !full {
                open_panel(&h, "settings");
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if w.label() == "panel" {
                if let WindowEvent::Destroyed = e {
                    // Settings or Compose closed over a full-screen board: it's back on top.
                    let app = w.app_handle();
                    if app.state::<AppState>().settings.lock().unwrap().fullscreen() {
                        if let Some(b) = board(app) {
                            let _ = b.set_always_on_top(true);
                            over_menu_bar(&b);
                            focus_board(&b);
                        }
                    }
                }
            }
            if w.label() == "board" {
                if let WindowEvent::Focused(true) = e {
                    // A click that brings Rattleboard forward leaves keys with the window, not
                    // the page, so Esc would go nowhere.
                    let app = w.app_handle();
                    if app.state::<AppState>().settings.lock().unwrap().fullscreen() {
                        if let Some(b) = board(app) {
                            let _ = b.as_ref().set_focus();
                        }
                    }
                }
            }
            if w.label() == "tray" {
                if let WindowEvent::Focused(false) = e {
                    let _ = w.hide();
                    w.app_handle().state::<AppState>().rt.lock().unwrap().tray_hidden_at = Some(Instant::now());
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Rattleboard");

    app.run(|_app, event| {
        // Closing the last window must not quit a menu-bar/tray app.
        if let RunEvent::ExitRequested { api, code: None, .. } = event {
            api.prevent_exit();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What an agent sends shows in the history once, labelled with the agent app; the
    /// message a timed notification covered comes back without a new entry ("Sequence" or
    /// otherwise), so nothing looks like it was sent again.
    #[test]
    fn history_says_who_sent_it_once() {
        let g = |t: &str| vestaboard::text_layout(t, 6, 22);
        let mut h = vec![];
        record(&mut h, g("HELLO FROM MCP"), "Claude Code via MCP", None, Shown::Message, 1);
        record(&mut h, g("RUNNING TESTS"), "Claude Code via MCP", Some("https://example.com/ci".into()), Shown::Notice, 2);
        record(&mut h, g("HELLO FROM MCP"), "Notification", None, Shown::Restore, 3);
        record(&mut h, g("10:42"), "Clock · Sources", None, Shown::Ambient, 4);
        let got: Vec<(&str, Grid)> = h.iter().map(|e| (e.src.as_str(), e.layout.clone())).collect();
        assert_eq!(got, [("Claude Code via MCP", g("RUNNING TESTS")), ("Claude Code via MCP", g("HELLO FROM MCP"))]);
        assert_eq!(h[0].link.as_deref(), Some("https://example.com/ci"));
        // the same message twice running is one entry
        record(&mut h, g("RUNNING TESTS"), "Claude Code via MCP", None, Shown::Notice, 5);
        assert_eq!(h.len(), 2);
        // an older history.json, without links, still loads
        let old: Vec<HistoryEntry> = serde_json::from_str(r#"[{"id": 1, "at": 1, "src": "API server", "layout": [[1]]}]"#).unwrap();
        assert!(old[0].link.is_none());
    }
}
