// VerseKit — companion for Star Citizen.
// Copyright (C) 2026 Xharig
//
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The overlay window: takes the news of the watcher thread, follows the
//! game, the settings and the pointer, places the window (corner, bar,
//! fold, strip) and draws it with `versekit_ui::overlay`.
//!
//! ⚠ The window is never hidden: eframe draws nothing while a window is
//! hidden. A waiting overlay is the window cut down to its strip.
//!
//! ⚠ Folding never changes the size of the window: the system would show
//! the last picture stretched to the new size until the next one arrives.
//! The window spans the open place and the visible part; egui lays out in
//! the visible part, the rest stays transparent, and the window region cuts
//! the window down to that part, so clicks beside it reach the game.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use versekit_core::language::SpawnWithLanguage as _;

use eframe::egui;
use egui::{ViewportCommand, WindowLevel};
use versekit_core::armistice::Zone;
use versekit_core::basetool::demand::{self, Material};
use versekit_core::contested;
use versekit_core::contract_cooldowns::Waiting;
use versekit_core::game_rates::Rates;
use versekit_core::game_start::{self, Spawner};
use versekit_core::language::{self, Arg, Lang, Phrase};
use versekit_core::live_contracts::Line as ContractLine;
use versekit_core::overlay::{
    self, BarSide, Corner, DRAG_SLACK, Event, Hotkey, Layout, MIN_BAR_WIDTH, Message, Mode, OPEN_EXTRA_HEIGHT, Pointer,
    Rect, Remembered, Row, Rows, Screens, Section, Settings, Shown, Visibility, keys,
};
use versekit_core::overlay_control::{self, Control, Place};
use versekit_core::paths::{Host, Paths};
use versekit_core::shard::{self, Joins};
use versekit_core::sound::Cue;
use versekit_core::window_signal::{self, Role, Signal};
use versekit_core::{font_size, jsonio::Value, location, screen, theme, writeguard};
use versekit_ui::handle_search::HandleSearch;
use versekit_ui::overlay::{self as view, Action, BAR_HEIGHT, Drag, STRIP_HEIGHT};

use crate::Args;
use crate::files;
use crate::scanner::{self, LEARN_SWITCH, MAIN_WINDOW_SWITCH, Scanner};
use crate::watcher::{self, Ask, News};

#[path = "hint_window.rs"]
mod hint_window;
#[path = "hotkey_x11.rs"]
mod hotkey_x11;
#[path = "info_window.rs"]
mod info_window;
#[path = "memo_window.rs"]
mod memo_window;
#[path = "pane_window.rs"]
mod pane_window;
#[path = "x11.rs"]
mod x11;

/// The window functions of the system: Windows, X11; on macOS the window ones do nothing.
mod os {
    #[cfg(not(windows))]
    use versekit_core::overlay::Pointer;
    #[cfg(target_os = "macos")]
    use versekit_core::overlay::Rect;

    #[cfg(windows)]
    pub use crate::win::{
        allow_typing, game_process, move_to, nudge_pointer, pointer, reassert_topmost, set_rect, set_region,
        window_rect,
    };

    #[cfg(all(unix, not(target_os = "macos")))]
    pub use super::x11::{allow_typing, move_to, reassert_topmost, set_region, window_manager_places, window_rect};

    /// The window stays where the overlay puts it: a move of the system is the player's or the system's own.
    #[cfg(any(windows, target_os = "macos"))]
    pub fn window_manager_places() -> bool {
        false
    }

    #[cfg(target_os = "macos")]
    pub fn set_region(_hwnd: isize, _r: Option<Rect>, _radius: i32) -> bool {
        false
    }
    /// Nothing to do: X11 tells the window itself where the pointer is once its input shape takes it again.
    #[cfg(not(windows))]
    pub fn nudge_pointer(_hwnd: isize, _x: i32, _y: i32) {}
    #[cfg(not(windows))]
    pub fn game_process() -> Option<bool> {
        versekit_core::game_start::game_process()
    }
    /// The pointer where the system tells it (macOS, X11); never hidden, as nothing tells that.
    #[cfg(not(windows))]
    pub fn pointer() -> Option<Pointer> {
        versekit_core::screen::pointer_position().map(|(x, y)| Pointer { hidden: false, x, y })
    }
    #[cfg(target_os = "macos")]
    pub fn reassert_topmost(_hwnd: isize) {}
    #[cfg(target_os = "macos")]
    pub fn move_to(_hwnd: isize, _x: i32, _y: i32) -> bool {
        false
    }
    #[cfg(target_os = "macos")]
    pub fn allow_typing(_hwnd: isize, _on: bool) -> bool {
        false
    }
    /// The place of the window as macOS has it (it moves a window that lies over the menu bar and tells nothing
    /// else): found by its title, as there is no handle. Empty where it cannot be asked.
    #[cfg(target_os = "macos")]
    pub fn window_rect(_hwnd: isize) -> Rect {
        let title = versekit_core::language::window_title(&versekit_core::language::t("ov_fenstertitel"));
        versekit_core::screen::window_area_titled(&title).map_or_else(Rect::default, Rect::from_area)
    }
}

/// The id of the bell in the bar: it always stands there, green while a newer version is on offer.
pub const BELL: &str = "bell";
/// The id of the button that shows and hides the memos over the game.
pub const STICKY: &str = "haftzettel";

/// The bell: like the other buttons and meaning the history of versions, green and naming the version while one
/// is on offer; a click opens „Update & Über“ in the main window either way.
fn bell(version: Option<&str>) -> view::Extra {
    let (meaning, tone) = match version {
        Some(version) => (language::tf("hf_hinweis_update_da", &[("0", version.into())]), view::Tone::Lit),
        None => (language::t("hinweis_versionen"), view::Tone::Normal),
    };
    view::Extra { action: Action::Extra(BELL), icon: "bell", meaning, id: BELL, tone }
}

/// The button of the memos over the game: lit while they are shown, its hint says what a click does.
fn sticky_extra(on: bool) -> view::Extra {
    let (meaning, tone) = if on {
        (language::t("s_nz_draussen_ausblenden"), view::Tone::Lit)
    } else {
        (language::t("s_nz_draussen_einblenden"), view::Tone::Normal)
    };
    view::Extra { action: Action::Extra(STICKY), icon: "sticky-note", meaning, id: STICKY, tone }
}

/// How long the hiding of a contract can be taken back.
pub const UNHIDE_SECONDS: f64 = 10.0;
/// The least time, in seconds, the notice of an armistice zone stays.
pub const ZONE_SECONDS_MIN: f64 = 10.0;

/// A contract the player hid by hand, kept for taking it back.
#[derive(Clone, Debug)]
pub struct HiddenNote {
    pub title: String,
    /// The line it had, to put back where no watcher reads the log (the preview with sample contents).
    pub line: Option<ContractLine>,
    /// When it was hidden (the clock of the window, in seconds).
    pub at: f64,
}

/// How long a started main program has to mark its window.
const MAIN_STARTING: Duration = Duration::from_secs(10);

/// How long after a second start the main window is given the front once it shows.
const FRONT_WAIT: Duration = Duration::from_secs(15);

/// What a frame does about the front a second start asked for.
#[derive(Debug, PartialEq, Eq)]
enum Front {
    Wait,
    Give(isize),
    Drop,
}

/// The front for the main window `shown` (none while it is not on a screen yet), `waited` after the second start.
fn front_step(waited: Duration, shown: Option<isize>) -> Front {
    match shown {
        _ if waited > FRONT_WAIT => Front::Drop,
        Some(window) => Front::Give(window),
        None => Front::Wait,
    }
}
/// How long a page asked for waits for the main window that is being started.
const PAGE_WAIT: Duration = Duration::from_secs(60);
/// How often the game and the location are looked at.
const GAME_EVERY: Duration = Duration::from_secs(2);
const LOCATION_EVERY: Duration = Duration::from_secs(10);
/// How often it is asked whether the game is in front again while a hint row says it is not.
const AWAY_ASK: Duration = Duration::from_millis(250);
/// How often the open overlay reads the refinery jobs again (the time left counts on in between).
const REFINERY_READ_EVERY: Duration = Duration::from_secs(15);
/// How often the line "earned today" is worked out again, in a thread of its own: it reads the files the finance
/// page reads.
const EARNED_EVERY: Duration = Duration::from_secs(60);
/// How often the switch "Game Telemetry" of the game is read again while the overlay waits for the telemetry.
const GAME_SWITCH_EVERY: Duration = Duration::from_secs(10);

/// The line "earned today": what was worked out last and the working out under way.
#[derive(Default)]
pub struct EarnedToday {
    pub shown: Option<versekit_ui::earned_today::Earned>,
    /// The balance of the account of the finance page, as last worked out.
    pub account: Option<f64>,
    asked: Option<Instant>,
    pending: Option<Receiver<versekit_ui::earned_today::Money>>,
}
/// The figures of the key "Zahlen" of the Stream Deck: when they were asked for last, the count under way, and what
/// the last count knew (so that the next one reads only what changed).
#[derive(Default)]
pub struct DeckNumbers {
    cache: versekit_ui::deck_numbers::Cache,
    /// The figures as last worked out.
    figures: serde_json::Value,
    asked: Option<Instant>,
    pending: Option<Receiver<(serde_json::Value, versekit_ui::deck_numbers::Cache)>>,
}

/// A frame at least this often: pointer, click-through and the timers.
const TICK: Duration = Duration::from_millis(120);
/// The place is written once the window stood still this long.
const PLACE_SETTLE: Duration = Duration::from_millis(750);
/// How long the window region keeps a part the overlay gave up: the system
/// may still show the picture painted before for a few frames.
pub const REGION_SETTLE: Duration = Duration::from_millis(150);
/// How long a place sent to the window system may take to arrive: until then the window standing where it
/// was is no move of the system.
const PLACE_ARRIVES: Duration = Duration::from_secs(1);

/// What the game watch tells the window.
pub enum GameNews {
    Running(bool),
    Location(Option<Phrase>),
    /// Writes the lock refused in that thread.
    Denied(Vec<String>),
}

/// The screens as the system reports them, in pixels.
pub fn screens_now() -> (Rect, Rect) {
    let fallback = Rect::new(0, 0, 1920, 1080);
    let primary = screen::primary_area(false).map_or(fallback, Rect::from_area);
    let work = screen::primary_area(true).map_or(primary, Rect::from_area);
    (primary, work)
}

pub fn work_at(x: i32, y: i32) -> Rect {
    screen::monitor_area(x, y, true).map_or_else(|| screens_now().1, Rect::from_area)
}

/// Everything the screens cover together, in pixels; `None` where they cannot be asked.
fn all_screens() -> Option<Rect> {
    screen::screens().into_iter().map(Rect::from_area).reduce(|a, b| a.union(b))
}

fn screens_with<R>(f: impl FnOnce(&Screens) -> R) -> R {
    let (primary, primary_work) = screens_now();
    let on = |x: i32, y: i32, w: i32| screen::on_a_screen(x, y, w);
    let at = |x: i32, y: i32| work_at(x, y);
    f(&Screens { primary, primary_work, on_a_screen: &on, work_at: &at })
}

/// Where the overlay starts, in pixels: the remembered place if the strip
/// of its bar lies on a screen, otherwise the middle of the main screen with
/// the remembered size, or with `default_size` when nothing is remembered.
pub fn start_rect(remembered: Option<Remembered>, default_size: (i32, i32), bar: BarSide, scale: f32) -> Rect {
    screens_with(|s| overlay::start_place(remembered.map(|r| r.to_pixels(scale)), default_size, bar, s))
}

/// A window of `size` pixels in the middle of the main screen, on its work area.
pub fn centered_on_main(size: (i32, i32)) -> Rect {
    screens_with(|s| overlay::centered_on_main(size, s))
}

/// The default size before a frame was measured, in pixels: six rows of
/// the usual text heights at `points` and the overlay's size `percent` (corrected in the first frame).
fn estimated_default(points: i64, percent: i64, scale: f32) -> (i32, i32) {
    let zoom = versekit_ui::window_zoom(points, percent) * scale;
    ((overlay::DEFAULT_WIDTH as f32 * zoom).round() as i32, (272.0 * zoom).round() as i32)
}

/// What the command line and the control file set over the settings: mode, seconds, corner, bar.
fn apply_overrides(settings: &mut Settings, args: &Args) {
    if let Some(mode) = &args.mode {
        settings.mode = Mode::from_setting(Some(mode));
    }
    if let Some(seconds) = args.seconds {
        settings.popup_seconds = seconds.clamp(2, 60);
    }
    if args.corner.is_some() || args.bar.is_some() {
        let corner = args.corner.as_deref().or(Some(settings.layout.corner.setting()));
        let bar = args.bar.as_deref().or(Some(settings.layout.bar.setting()));
        settings.layout = Layout { corner: Corner::from_setting(corner), bar: BarSide::from_settings(bar, corner) };
    }
}

/// Whether the game counts as running whatever the system says: `--spiel` or the control file.
/// Shared with the game watch, which decides on the location with it.
#[derive(Debug, Default)]
pub struct ForcedGame(AtomicU8);

impl ForcedGame {
    const OFF: u8 = 1;
    const ON: u8 = 2;

    pub fn new(forced: Option<bool>) -> ForcedGame {
        let game = ForcedGame::default();
        game.set(forced);
        game
    }

    pub fn get(&self) -> Option<bool> {
        match self.0.load(Ordering::Relaxed) {
            Self::OFF => Some(false),
            Self::ON => Some(true),
            _ => None,
        }
    }

    pub fn set(&self, forced: Option<bool>) {
        let value = match forced {
            Some(false) => Self::OFF,
            Some(true) => Self::ON,
            None => 0,
        };
        self.0.store(value, Ordering::Relaxed);
    }
}

pub struct OverlayApp {
    pub hwnd: isize,
    pub paths: Option<Paths>,
    pub settings: Settings,
    /// The settings as the file says, before the command line and the control file change them.
    file_settings: Settings,
    /// The game state forced from outside, and what the game watch found last.
    forced_game: Arc<ForcedGame>,
    game_real: bool,
    /// The live switches: what the file watch sends, the file it watches, and the state taken over last.
    control: Option<Receiver<Control>>,
    control_path: Option<String>,
    control_taken: Option<Control>,
    /// The file thread; `None` with sample contents.
    pub files: Option<files::Files>,
    /// Under `--gegenprobe im_bildfaden`: the last read here and the writes done here.
    inline_read: Instant,
    inline_writes: u64,
    /// The main window changed the settings: the search reads its own anew with the next snapshot.
    search_reload_due: bool,
    args: Args,
    pub vis: Visibility,
    /// Until then (seconds of the run) the line of the scanner shows in the open overlay, also where the
    /// player did not ask for it: a reading opened the overlay, and it should show why.
    scanner_line_until: f64,
    /// The armistice zone the player left or entered last, shown until the moment (seconds of the run).
    zone_note: Option<(Zone, f64)>,
    /// The materials the unit wants, as the main window last handed them over; in memory only.
    demand: Arc<Mutex<Vec<Material>>>,
    /// What the main window last handed over of the Kartellbank; in memory only.
    bank: Arc<Mutex<versekit_core::basetool::bank::Handed>>,
    /// What the Basetool waits for the member to do over there, as the main window last handed it over; in memory
    /// only, and gone with the main window.
    notice: Arc<Mutex<Option<&'static str>>>,
    /// The code whose hint row stands among the hints now.
    notice_hint: Option<&'static str>,
    /// The codes whose hint was told as new once already.
    notice_told: Vec<&'static str>,
    /// The round of queue news last seen; `None` before the first handing over (whose round is taken, not told).
    bank_round: Option<u64>,
    /// What the list of the own reports says that the overlay shows, and since when it was last read.
    reports: Reports,
    /// Whether a main window runs: without one the bank it handed over is not shown any more.
    main_alive: fn() -> bool,
    /// When the main window was last looked for.
    main_looked: Option<Instant>,
    pub rows: Rows,
    /// The running contracts, as the watcher tells them.
    pub contracts: Vec<ContractLine>,
    /// The contracts that ended in this session and wait to be taken again, as the watcher tells them.
    pub waiting: Vec<Waiting>,
    /// Messages for the system, not yet shown: (title, text).
    pub notices: Vec<(String, String)>,
    /// The notice after a scan by hotkey, shown over the game for a moment ([`OverlayApp::show_scan_notice`]).
    scan_notices: crate::notice::Notices,
    /// Set by the reading of the refinery once its picture is taken: only then the notice that it runs shows, so the
    /// notice never stands in the picture read.
    refinery_grabbed: Arc<AtomicBool>,
    /// The text of the last hint row of the refinery scan: the next one takes its place instead of standing under it.
    refinery_hint: Option<String>,
    /// The texts of the hint rows that say Star Citizen is not in front; they go once it is in front again.
    away_hints: Vec<String>,
    /// When it was last asked whether the game is in front for [`OverlayApp::away_hints`].
    away_asked: Option<Instant>,
    /// Is Star Citizen the window in front? The system's answer; a test sets its own.
    game_in_front: fn() -> bool,
    /// The area of the game while it is in front, for the notice over it. The system's answer; a test sets its own.
    game_area: fn() -> Option<versekit_core::screen_grab::Area>,
    /// The sounds played, in their order: a test hears none.
    #[cfg(test)]
    played: Vec<versekit_core::sound::Cue>,
    /// How often a warning of the telemetry asked to open the overlay (tests only).
    #[cfg(test)]
    warning_opens: u32,
    /// The icon next to the clock; under `--probe` its shell is a recorder.
    #[cfg(windows)]
    pub tray: Option<crate::tray::Tray>,
    #[cfg(windows)]
    pub tray_log: Option<Arc<crate::tray::Recorder>>,
    /// Under `--probe`: the addresses the menu would have opened.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub opened: Vec<String>,
    pub status: Message,
    location: Option<Phrase>,
    pub update: Option<String>,
    /// Whole days the version on offer has waited, from one day on.
    pub update_days: Option<u64>,
    news: Receiver<News>,
    asks: Option<Sender<Ask>>,
    game_news: Receiver<GameNews>,
    hotkey: Arc<Mutex<Option<Hotkey>>>,
    hotkey_presses: Receiver<()>,
    refinery: crate::refinery::RefineryKey,
    /// The hotkey of the picture of the game and the grab it started.
    picture: crate::picture::PictureKey,
    /// The hotkey of the handle search in the info bar, read at every key, and its presses.
    search_hotkey: Arc<Mutex<Option<Hotkey>>>,
    search_presses: Receiver<()>,
    /// The hotkey of the main window, read at every key, and its presses.
    main_hotkey: Arc<Mutex<Option<Hotkey>>>,
    main_presses: Receiver<()>,
    /// The hotkey that switches the signature scanner on and off, read at every key, and its presses.
    scanner_hotkey: Arc<Mutex<Option<Hotkey>>>,
    scanner_presses: Receiver<()>,
    /// The hotkey that clears the rows of the overlay, read at every key, and its presses.
    clear_hotkey: Arc<Mutex<Option<Hotkey>>>,
    clear_presses: Receiver<()>,
    /// The hotkey that opens the teaching of the signature scanner, read at every key, and its presses.
    learn_hotkey: Arc<Mutex<Option<Hotkey>>>,
    learn_presses: Receiver<()>,
    /// The hotkey that shows and hides the memos over the game, read at every key, and its presses.
    sticky_hotkey: Arc<Mutex<Option<Hotkey>>>,
    sticky_presses: Receiver<()>,
    /// The hotkey of the blueprint scan at the crafting terminal and the scan it started.
    blueprint: crate::blueprint::BlueprintKey,
    /// The hotkeys of the stock scan into the own stock and into the stock of the unit, and the scans they started.
    stock_own: crate::stock_keys::StockKey,
    stock_unit: crate::stock_keys::StockKey,
    /// The bridge to scmdb.net (`apply_scmdb`).
    scmdb: versekit_core::scmdb_bridge::Bridge,
    started: Instant,
    /// The visible part of the window now and the place it has when open,
    /// in screen pixels.
    pub current: Rect,
    /// The open place the player chose, without [`Self::grow`]: what is remembered.
    pub last_open: Rect,
    /// How many pixels the open overlay is taller than [`Self::last_open`] so the running contracts stand whole
    /// ([`overlay::grown`]); nought again once they fit.
    pub grow: i32,
    /// The window itself, in screen pixels: around the visible part and the
    /// place the overlay opens at.
    pub canvas: Rect,
    /// The window place asked for in this frame, not yet sent to the window system (elsewhere than Windows,
    /// and on Windows without a window handle).
    window_to: Option<Rect>,
    /// When a window place was sent to the window system last, while it may not have arrived yet.
    place_sent: Option<Instant>,
    /// The hint that the window region was refused is in the rows already.
    #[cfg(all(unix, not(target_os = "macos")))]
    region_refused_told: bool,
    /// Outside Windows the window itself is hidden while the overlay waits without the game.
    #[cfg(not(windows))]
    os_hidden: bool,
    /// The window region, in window pixels, and the rounding of its corners in pixels.
    pub region: Option<Rect>,
    region_rounding: i32,
    /// The visible part painted in the last frame, in window pixels.
    painted: Rect,
    /// When the region shrinks to the visible part again.
    shrink_at: Option<Instant>,
    /// For which state the window was placed last.
    placed_for: Option<(Shown, Layout)>,
    /// Whether the overlay stood open and visible in the last frame: the usage report counts each time it comes up
    /// (`overlay_gezeigt`), not each frame.
    open_counted: bool,
    drag: Option<(Drag, (i32, i32), Rect)>,
    pub passing: bool,
    was_locked: bool,
    last_topmost: Instant,
    place_changed: Option<Instant>,
    /// The remembered place exists; its removal resets the place.
    place_known: bool,
    /// No size was remembered: the first frame measures the default size.
    pub default_pending: bool,
    /// What the bar and the strip need, from the last frame (points).
    min_width: f32,
    strip: egui::Vec2,
    pub lock: Option<egui::Rect>,
    pub drawn: Vec<String>,
    pub visible_rows: usize,
    /// What the bar of the contracts drew in the last frame, and where its ban buttons are.
    pub contract_texts: Vec<String>,
    pub hide_buttons: Vec<egui::Rect>,
    /// The contract hidden last, kept for a few seconds so the player can take it back: its line
    /// (to put back when there is no watcher) and when it was hidden.
    pub hidden_note: Option<HiddenNote>,
    /// The line "earned today" under the balance.
    pub earned: EarnedToday,
    /// The figures of the key "Zahlen" of the Stream Deck.
    deck_numbers: DeckNumbers,
    /// The switch "Game Telemetry" of the game as read last, and when.
    pub game_switch_read: Option<(Instant, versekit_core::telemetry::game_switch::GameSwitch)>,
    /// The text key of the hint row about the telemetry switch that stands among the hints now.
    telemetry_hint: Option<&'static str>,
    /// The causes of that hint told in this run, for the count of new hints.
    telemetry_hint_told: Vec<&'static str>,
    /// The refinery jobs kept in the data, read every [`REFINERY_READ_EVERY`], and when.
    pub refinery_jobs: Vec<versekit_core::jsonio::Map>,
    refinery_read: Option<Instant>,
    /// The jobs of the fabricator kept in the data, read as often as the refinery jobs, and when.
    pub workbench_jobs: Vec<versekit_core::workbench_jobs::Job>,
    workbench_read: Option<Instant>,
    /// Where the button that takes the hiding back was drawn in the last frame.
    pub unhide_button: Option<egui::Rect>,
    /// A way to start the game is known (the watcher says so): the rocket and the entry of the icon's menu.
    pub launcher: bool,
    /// The game already ran when the overlay started: the start programs for that are started once (4.12).
    game_programs_checked: bool,
    /// What starts the game: the real start, and under `--probe` a recorder that starts nothing.
    spawner: Arc<dyn Spawner>,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub spawn_log: Option<Arc<game_start::Recorder>>,
    /// How a start went (the lookup of the way is done in a thread of its own, not in the frame).
    launch_tx: Sender<Result<(), String>>,
    launch_rx: Receiver<Result<(), String>>,
    scale: f32,
    points: i64,
    /// The language the window title was set in.
    title_lang: Lang,
    /// Writes the lock refused in the other threads.
    pub denied: Vec<String>,
    /// The `Data.p4k` the thread of the finds reads, as it said.
    pub archive_read: Option<String>,
    pub probe: Option<probe_type::Probe>,
    /// Counter check: after coming back from the strip the rows stay empty.
    pub counter: Option<String>,
    was_waiting: bool,
    /// This frame's view is laid out.
    laid_out: bool,
    /// The channels of the game and what to ask about them; looked at while the overlay runs.
    channel: versekit_ui::channel_switch::ChannelSwitch,
    /// The question the overlay showed last, to open a folded one for a new question.
    channel_offered: Option<versekit_core::channel_watch::Offer>,
    /// The answer buttons of that question in window points: they take clicks like the lock.
    channel_buttons: Vec<egui::Rect>,
    /// The buttons of the bar in the last frame, the extras behind "⋯",
    /// the "⋯" button and where the title ends.
    pub buttons: Vec<(Action, egui::Rect)>,
    pub in_menu: Vec<Action>,
    pub more: Option<egui::Rect>,
    pub title_end: f32,
    /// The hint of the bar shown in the last frame.
    pub hint: Option<String>,
    /// Where the symbol of that hint stands, in window points.
    pub hint_rect: Option<egui::Rect>,
    /// Buttons besides the fixed ones of the bar.
    pub extras: Vec<view::Extra>,
    /// The extras were set from outside (the self-check's placeholders): the frames leave them as they are.
    pub extras_kept: bool,
    /// The signature scanner: the watch, the window with the material and the two buttons of the bar.
    scanner: Scanner,
    /// The joins of a shard in the running session, as the watcher tells them.
    shard: Joins,
    /// The readable name of the last ship of the running session, as the watcher tells it.
    ship: Option<String>,
    /// The readable names of the weapons carried on foot, the one in the hand first.
    weapons: Vec<String>,
    /// The info bar: a window of its own with the shard and the scanned material.
    pub info: info_window::InfoWindow,
    /// The hint of a button of the bar, in a window of its own next to the pointer.
    hint_window: hint_window::HintWindow,
    /// The tabs pulled out into windows of their own.
    pane_windows: Vec<pane_window::PaneWindow>,
    /// The memos over the game: a window of its own for each, never inside the overlay.
    sticky: memo_window::MemoWindows,
    /// The reader of the game telemetry, while the dashboard is on; it asks this switch before each connection.
    telemetry: Option<versekit_core::telemetry::Reader>,
    telemetry_allowed: Arc<AtomicBool>,
    /// When a message of the telemetry draws a picture: shared with the thread of the reader.
    telemetry_pace: Arc<Mutex<crate::telemetry_pace::Pace>>,
    /// How many messages the Stream Deck was given the values of: new ones only after new messages.
    telemetry_told: Option<u64>,
    /// The last balance the telemetry told, for the Stream Deck, while the game runs.
    balance_held: Option<serde_json::Value>,
    /// The values of the info line the telemetry sent in the last frame (empty while it is not read).
    telemetry_rates: Rates,
    /// The line of the start trail about where the values of the info line come from, as written last.
    rates_trail: Option<String>,
    /// The seat of the player from the telemetry, for the page of the Stream Deck.
    seat_watch: versekit_core::streamdeck::SeatWatch,
    /// Follows the working mode of the ship, to ask the deck for its page.
    work_watch: versekit_core::streamdeck::WorkWatch,
    /// Asks the deck once for the page of where the player is when the telemetry first tells it.
    first_page: versekit_core::streamdeck::FirstPage,
    /// The dashboard took the preset of the first seat the telemetry told (the watch tells changes only).
    seat_preset_taken: bool,
    /// Whether health, hunger and thirst stand below their thresholds, so sound and opening come once per fall.
    health_fall: versekit_core::telemetry::warnings::Fall,
    hunger_fall: versekit_core::telemetry::warnings::Fall,
    thirst_fall: versekit_core::telemetry::warnings::Fall,
    /// Whether the helmet is worn, from the Game.log, and whether the reminder of this time off has come (sound and
    /// opening once).
    helmet: versekit_core::helmet::Worn,
    helmet_warned: bool,
    /// The search of handles in the middle of the info bar, with its log monitor.
    search: HandleSearch,
    /// The frame rates read from the picture of the game, while the player switched them on.
    fps: crate::fps::FpsLine,
    /// The start of the hangar cycle, read with the settings while the line of the hangar is on.
    hangar_start: Option<i64>,
    /// Under `--probe`: the main program that would have been started, and its arguments.
    pub launched: Option<(std::path::PathBuf, Vec<String>)>,
    /// Under `--probe`: the overlay was closed (the window stays for the checks).
    pub quit_asked: bool,
    /// The program asked the overlay to end (an update handed over, a request of the main window), not the player.
    pub ended_by_program: bool,
    /// The player ended the overlay: its button, „Quit“ at the icon. Only then an update comes at the end.
    pub ended_by_player: bool,
    /// The closing of the overlay was done.
    closed: bool,
    /// The main program this overlay started.
    main_child: Option<std::process::Child>,
    /// The small window for teaching the digits, while it runs.
    learn_child: Option<std::process::Child>,
    /// When the main program was started.
    started_main: Option<Instant>,
    /// A page the icon's menu asked for while the main window was not there yet: handed on once it is.
    pending_page: Option<(Signal, Instant)>,
    /// A page a key of the Stream Deck asked for while the main window was not there yet, by its key.
    pending_key: Option<(String, Instant)>,
    /// A second start asked for the main window, at this time: it gets the front once it shows.
    front_wanted: Option<Instant>,
    /// What [`Self::keep_open_contracts`] wrote last.
    open_written: Option<Vec<versekit_core::live_contracts::Open>>,
    /// The interface of the Stream Deck, once its setting was on.
    deck: Option<crate::streamdeck_host::Deck>,
    /// What the interface needs to start, until it starts.
    deck_parts: Option<crate::streamdeck_host::DeckParts>,
    /// What the overlay shows, for the state of the interface.
    deck_snapshot: Arc<Mutex<crate::streamdeck_host::Snapshot>>,
    /// What the keys of the Stream Deck ask of the overlay.
    deck_orders: Receiver<crate::streamdeck_host::Order>,
    deck_orders_tx: Sender<crate::streamdeck_host::Order>,
    /// The newer plugin file to open once the game is not running.
    deck_plugin_waiting: Option<String>,
    /// The main window said it changed the settings.
    pub settings_told: Arc<AtomicBool>,
    /// A second start asked for the main window.
    pub overview_asked: Arc<AtomicBool>,
    /// The main window asked to show the area the signature scanner reads.
    pub frame_asked: Arc<AtomicBool>,
    /// Under `--probe`: the pointer as the self-check places it, the input
    /// it hands to egui in the next frame, and the pointer moves the window
    /// was told of (window pixels).
    pub pointer_override: Option<Pointer>,
    /// Where the window system says the window stands, instead of asking it: a double for the tests.
    pub window_override: Option<Rect>,
    /// The window manager places the window by itself ([`os::window_manager_places`]): a move of the system is
    /// undone instead of followed.
    pub system_places: bool,
    pub injected: Vec<egui::Event>,
    pub nudged: Vec<(i32, i32)>,
}

/// Does the interface of the Stream Deck run: switched on, in a real start (on the own data or on a copy of the data,
/// which leaves its key file apart from the real one, `Deck::start`), never in the self-check (`--probe`), so no
/// window of the Stream Deck program comes up.
pub fn deck_wanted(on: bool, probe: bool, real: bool) -> bool {
    on && !probe && real
}

/// The probe of Windows and the one of X11; on macOS a placeholder type.
pub mod probe_type {
    #[cfg(windows)]
    pub use crate::probe::Probe;
    #[cfg(all(unix, not(target_os = "macos")))]
    pub use crate::probe_x11::Probe;
    #[cfg(target_os = "macos")]
    pub struct Probe;
}

impl OverlayApp {
    /// What the command line asked for.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn args(&self) -> &Args {
        &self.args
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    fn popup_seconds(&self) -> f64 {
        self.settings.popup_seconds as f64
    }

    /// Writes a setting to the copy, or only remembers it with sample
    /// contents; the main window is told once it is written, so it shows
    /// the change.
    pub fn store(&mut self, key: &str, value: Value) {
        self.file_job(files::Job::Setting(key.to_string(), value));
    }

    fn sample_rows() -> Rows {
        let mut rows = Rows::default();
        let samples = [
            ("Ultra-Fine", "Kühler", "Militär · S1 · A", "21:14:03"),
            ("Morningstar Helm", "Helm", "", "21:02:47"),
            ("P8-AR Gewehr", "Handfeuerwaffe", "S3", "20:51:10"),
        ];
        for (name, kind, code, time) in samples.iter().rev() {
            let row = Row::Found {
                name: name.to_string(),
                kind: kind.to_string(),
                code: code.to_string(),
                time: time.to_string(),
                caught_up: false,
            };
            rows.push(row, 20);
        }
        rows
    }

    /// The visible part goes to `target`. The window follows at the end of
    /// this frame, and only where the part leaves it (see [`Self::canvas_needed`]).
    fn resize_window(&mut self, target: Rect) {
        self.current = target;
        // Counter check: the window gets its rect before the frame is laid out.
        if self.counter.as_deref() == Some("frueh") {
            self.apply_canvas(self.canvas.union(target));
        }
    }

    /// Where the overlay stands once it opens from `shown`, as [`Self::place`]
    /// puts it, in screen pixels.
    fn open_place(&self, ctx: &egui::Context, shown: Shown) -> Rect {
        if shown == Shown::Open {
            return self.current;
        }
        let size = self.size_for(ctx, Shown::Open);
        let from = overlay::placed_from(Some(shown), self.current, self.last_open);
        overlay::place(self.settings.layout, size, from, work_at(from.x, from.y))
    }

    /// The window this frame needs: around the visible part and the place
    /// the overlay opens at, so folding, waiting and coming back keep its
    /// size. While it is dragged it moves along as it is.
    fn canvas_needed(&self, ctx: &egui::Context, shown: Shown) -> Rect {
        if matches!(self.drag, Some((Drag::Move, ..))) {
            return self.canvas;
        }
        // Counter check: the window as large as its visible part, resized on every fold.
        if self.counter.as_deref() == Some("groesse") {
            return self.current;
        }
        // Resized at the grip: the window already spans everything the drag can reach, so
        // that only the region follows the pointer, not the size of the window.
        if let Some((Drag::Resize, _, start)) = self.drag {
            return self.canvas.union(self.resize_reach(ctx, start));
        }
        self.open_place(ctx, shown).union(self.current)
    }

    /// Everything the window can cover while the grip drags it from `start`.
    fn resize_reach(&self, ctx: &egui::Context, start: Rect) -> Rect {
        let min_w = self.px(ctx, self.min_width).max(MIN_BAR_WIDTH);
        let work = work_at(start.x, start.y);
        let at = |x: i32, y: i32| overlay::resized(self.settings.layout, start, (x, y), min_w, Some(work));
        at(work.x, work.y).union(at(work.right(), work.bottom()))
    }

    /// Puts the window at `r` (pixels). Windows moves it at once; elsewhere, and on Windows without a
    /// window handle, the move is sent to the window system at the end of the frame, in the points of the
    /// window functions.
    fn set_window(&mut self, r: Rect) {
        #[cfg(windows)]
        if self.hwnd != 0 {
            os::set_rect(self.hwnd, r);
            return;
        }
        self.window_to = Some(r);
    }

    /// Sends the last asked-for window place (see [`Self::set_window`]) to the window system.
    fn flush_window(&mut self, ctx: &egui::Context) {
        if let Some(r) = self.window_to.take() {
            // The window functions take points of egui, which are pixels over the native
            // scale times the zoom: the pixels of the overlay are points times `pixels_per_point`.
            for command in window_commands(r, ctx.pixels_per_point()) {
                ctx.send_viewport_cmd(command);
            }
            self.place_sent = Some(Instant::now());
        }
    }

    /// The system moved the window: the visible part and the open place move along. A place sent to the
    /// window system that did not arrive yet is no such move (see [`system_move`]).
    fn follow_system_move(&mut self) {
        let real = self.window_override.unwrap_or_else(|| os::window_rect(self.hwnd));
        if (real.x, real.y) == (self.canvas.x, self.canvas.y) {
            self.place_sent = None;
        }
        let Some((dx, dy)) = system_move(real, self.canvas, self.place_sent.map(|at| at.elapsed())) else { return };
        self.place_sent = None;
        if self.system_places {
            // The window goes back to where the overlay put it, and the place sent gets its time to arrive again.
            if os::move_to(self.hwnd, self.canvas.x, self.canvas.y) {
                self.place_sent = Some(Instant::now());
            }
            return;
        }
        for r in [&mut self.current, &mut self.last_open, &mut self.canvas] {
            r.x += dx;
            r.y += dy;
        }
    }

    /// Moves or sizes the window. A new size comes right before painting,
    /// the frame laid out for it already: the system shows the old picture
    /// stretched until this one arrives.
    fn apply_canvas(&mut self, target: Rect) {
        let before = self.canvas;
        self.canvas = target;
        self.set_window(target);
        let before_layout = !self.laid_out;
        #[cfg(windows)]
        if let Some(probe) = self.probe.as_mut() {
            probe.resized(before, target, before_layout);
        }
        let _ = (before, before_layout);
    }

    /// The window region follows the visible part. A part that grows is in
    /// it before its frame is painted; a part given up stays in it for
    /// [`REGION_SETTLE`], while the system may still show the picture painted
    /// before. A window that moved or got a new size takes the part at once,
    /// and so does one that is resized at the grip: its edge follows the pointer.
    fn follow_region(&mut self, ctx: &egui::Context, canvas_changed: bool) {
        // Waiting hidden: an empty region, so nothing of the window is drawn and it takes no clicks.
        if self.waits_hidden() {
            // Outside Windows an empty region leaves a dead window in the task bar: the window goes away there.
            #[cfg(not(windows))]
            if !std::mem::replace(&mut self.os_hidden, true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
            if self.region != Some(Rect::default()) && os::set_region(self.hwnd, Some(Rect::default()), 0) {
                self.region = Some(Rect::default());
            }
            self.painted = Rect::default();
            return;
        }
        #[cfg(not(windows))]
        if std::mem::replace(&mut self.os_hidden, false) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        }
        // Back from waiting hidden: the region takes the visible part at once, as for a new window.
        let canvas_changed = canvas_changed || self.region == Some(Rect::default());
        let visible = self.current.relative_to(self.canvas.x, self.canvas.y);
        let Some(wanted) = self.region_wanted(ctx, canvas_changed, visible) else { return };
        let radius = self.region_radius(ctx);
        if self.region == Some(wanted) && self.region_rounding == radius {
            return;
        }
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        // Counter check: the open overlay without a region, its corners left to the alpha alone.
        let shape = if self.counter.as_deref() == Some("offen_ohne_bereich") && wanted.holds(whole) {
            None
        } else {
            Some(wanted)
        };
        if !os::set_region(self.hwnd, shape, radius) {
            // Refused: the next frame tries again as for a new part.
            self.painted = Rect::default();
            // Under X11 without a region the window takes the clicks beside the visible part: said once.
            #[cfg(all(unix, not(target_os = "macos")))]
            if self.hwnd != 0 && !std::mem::replace(&mut self.region_refused_told, true) {
                let hint = Row::Hint { text: Phrase::new("ov_durchklick_geht_nicht").into(), contract: None };
                self.rows.push(hint, self.settings.rows);
            }
            return;
        }
        self.region = Some(wanted);
        self.region_rounding = radius;
        #[cfg(windows)]
        if let Some(probe) = self.probe.as_mut() {
            probe.region_set(wanted);
        }
    }

    /// The part the region holds for the `visible` one of this frame; `None`
    /// where it is left as it is.
    fn region_wanted(&mut self, ctx: &egui::Context, canvas_changed: bool, visible: Rect) -> Option<Rect> {
        let counter = self.counter.as_deref();
        // Counter checks: no region at all, or the whole window as before.
        if matches!(counter, Some("ohne_region" | "groesse")) {
            self.painted = visible;
            return None;
        }
        let now = Instant::now();
        let resizing = matches!(self.drag, Some((Drag::Resize, ..)));
        let wanted = if canvas_changed || resizing {
            self.shrink_at = None;
            visible
        } else if visible != self.painted {
            match counter {
                // Counter check: the region takes the new part one frame late.
                Some("spaet_gross") => {
                    self.shrink_at = Some(now);
                    self.region.unwrap_or(visible)
                }
                _ => {
                    // Counter check: the part given up goes with the next frame.
                    let settle = if counter == Some("sofort_klein") { Duration::ZERO } else { REGION_SETTLE };
                    self.shrink_at = Some(now + settle);
                    ctx.request_repaint_after(settle);
                    self.region.unwrap_or(self.painted).union(visible)
                }
            }
        } else if self.shrink_at.is_some_and(|t| now >= t) {
            self.shrink_at = None;
            visible
        } else {
            self.region.unwrap_or(visible)
        };
        self.painted = visible;
        Some(wanted)
    }

    /// The rounding of the window region in pixels: the corners of the painted box (none in square schemes).
    fn region_radius(&self, ctx: &egui::Context) -> i32 {
        // Counter check: the region keeps square corners.
        if self.counter.as_deref() == Some("eckig") {
            return 0;
        }
        let points = versekit_ui::box_radius(theme::current()).nw;
        (f32::from(points) * ctx.pixels_per_point()).round() as i32
    }

    /// Where this frame draws, in points: the visible part of `canvas`.
    /// egui lays out in the part known when the frame began (`began`);
    /// `None` when that is it already.
    fn drawn_rect(&self, ctx: &egui::Context, began: egui::Rect, canvas: Rect) -> Option<egui::Rect> {
        if self.current.w <= 0 || self.current.h <= 0 || self.counter.as_deref() == Some("altes_mass") {
            return None;
        }
        let ppp = ctx.pixels_per_point();
        let rect = to_points(self.current.relative_to(canvas.x, canvas.y), ppp);
        let off = (began.min - rect.min).abs().max_elem().max((began.size() - rect.size()).abs().max_elem());
        (off * ppp > 0.5).then_some(rect)
    }

    /// Sets the open place and moves the window there; it is remembered at once.
    fn move_open(&mut self, target: Rect) {
        self.last_open = target;
        self.resize_window(target);
        self.placed_for = None;
        self.place_changed = Some(Instant::now() - PLACE_SETTLE);
    }

    /// The first frame without a remembered size: the default size from the
    /// text heights in use, in the middle of the main screen.
    fn measure_default(&mut self, ui: &egui::Ui) {
        if !self.default_pending {
            return;
        }
        self.default_pending = false;
        let size = view::default_size(ui) * ui.ctx().pixels_per_point();
        self.move_open(centered_on_main((size.x.round() as i32, size.y.round() as i32)));
        // Nothing was remembered: the default stays unremembered until the user moves it.
        self.place_changed = None;
    }

    /// A new corner or bar side: the open place moves with it, so the strip
    /// and the next opening stand in the new corner.
    pub fn layout_changed(&mut self) {
        let work = work_at(self.last_open.x, self.last_open.y);
        self.last_open =
            overlay::place(self.settings.layout, (self.last_open.w, self.last_open.h), self.last_open, work);
        self.placed_for = None;
    }

    /// The zoom of the context: the text size of the main window times the overlay's size.
    fn apply_zoom(&self, ctx: &egui::Context) {
        versekit_ui::apply_window_size(ctx, self.points, self.file_settings.size_percent);
    }

    /// The overlay got another size: the open place grows or shrinks with it in its corner and stays wholly on the
    /// work area.
    fn size_changed(&mut self, before: i64, now: i64) {
        let ratio = now as f32 / before.max(1) as f32;
        let open = self.last_open;
        let work = work_at(open.x, open.y);
        let grown = ((open.w as f32 * ratio).round() as i32, (open.h as f32 * ratio).round() as i32);
        let (w, h) = overlay::limit_size(grown.0, grown.1, work);
        let r = overlay::place(self.settings.layout, (w, h), open, work);
        let x = r.x.min(work.right() - r.w).max(work.x);
        let y = r.y.min(work.bottom() - r.h).max(work.y);
        self.move_open(Rect { x, y, ..r });
    }

    /// A file job: in the file thread, or at once here under the counter
    /// check `im_bildfaden`. Returns a snapshot read here at once.
    fn file_job(&mut self, job: files::Job) -> Option<files::Snapshot> {
        if self.counter.as_deref() == Some("im_bildfaden") {
            let paths = self.paths.as_ref()?;
            return files::run(paths, job, &mut self.inline_writes);
        }
        let files = self.files.as_mut()?;
        match job {
            files::Job::Read { .. } => files.ask(job),
            _ => files.write(job),
        }
        None
    }

    /// Takes over what the settings say: the file thread reads them once a
    /// second (a file edited by hand) and at once when the main window said
    /// it changed them, past any cached stamp.
    fn refresh_settings(&mut self, ctx: &egui::Context) {
        let told = self.settings_told.swap(false, Ordering::Relaxed) && self.counter.as_deref() != Some("einstellung");
        // The fresh read comes from the file thread a few frames later: what was told waits for it.
        self.search_reload_due |= told;
        let snapshot = if self.counter.as_deref() == Some("im_bildfaden") {
            if !told && !files::read_due(self.inline_read) {
                return;
            }
            self.inline_read = Instant::now();
            self.file_job(files::Job::Read { fresh: told })
        } else {
            if told {
                self.file_job(files::Job::Read { fresh: true });
            }
            self.files.as_ref().and_then(files::Files::take)
        };
        let Some(snapshot) = snapshot else { return };
        let Some(paths) = &self.paths else { return };
        if let Some(recovered) = snapshot.recovered.filter(|_| self.counter.as_deref() != Some("ohne_einst_hinweis")) {
            self.rows.push(
                Row::Hint { text: watcher::recovered_phrase(recovered).into(), contract: None },
                self.settings.rows,
            );
        }
        self.file_settings = snapshot.settings;
        // The search reads its settings and relations anew only when the main window changed something.
        if std::mem::take(&mut self.search_reload_due) {
            self.search.reload_settings();
        }
        self.hangar_start = snapshot.hangar_start;
        follow_streamer_mode(paths);
        let data = snapshot.data;
        if data.iter().any(|(k, _)| k == theme::SETTING) && theme::set_current(theme::choice_of(&data).id) {
            versekit_ui::apply(ctx, theme::current());
        }
        // Stronger contrast and reduced motion follow the main window at once.
        let contrast = theme::contrast_of(&data);
        if contrast != theme::high_contrast() {
            theme::set_high_contrast(contrast);
            versekit_ui::apply(ctx, theme::current());
        }
        let still = versekit_core::motion::choice_of(&data, versekit_core::motion::system_reduces());
        if still != versekit_core::motion::reduced() {
            versekit_core::motion::set_reduced(still);
            versekit_ui::apply_motion(ctx, still);
        }
        language::set_language(language::choice_of(&data));
        self.points = font_size::font_points(&data, &paths.host);
        self.apply_zoom(ctx);
        // „In die Mitte holen“ in the settings keeps only the size: back to the
        // middle of the main screen with it. A removed file means the default size.
        let remembered = snapshot.remembered;
        let place_known = remembered.is_some();
        if let Some(Remembered { w, h, place: None }) = remembered {
            let size = Remembered { w, h, place: None }.to_pixels(self.scale);
            self.move_open(centered_on_main((size.w, size.h)));
        } else if self.place_known && !place_known {
            self.default_pending = true;
        }
        self.place_known = place_known;
        self.adopt_settings();
    }

    /// The settings of the file with the command line and the control file over them, taken over
    /// where they differ from the ones in use.
    fn adopt_settings(&mut self) {
        let mut fresh = self.file_settings.clone();
        apply_overrides(&mut fresh, &self.args);
        self.adopt(fresh);
    }

    /// Takes over `fresh` where it differs from the settings in use.
    fn adopt(&mut self, fresh: Settings) {
        if fresh != self.settings {
            let layout_changed = fresh.layout != self.settings.layout;
            self.vis.set_mode(fresh.mode);
            self.rows.trim(fresh.rows);
            *self.hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.hotkey;
            *self.refinery.hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.scan_hotkey;
            *self.picture.hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.picture_hotkey;
            *self.search_hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.search_hotkey;
            *self.main_hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.main_hotkey;
            *self.scanner_hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.scanner_hotkey;
            *self.clear_hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.clear_hotkey;
            *self.learn_hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.learn_hotkey;
            *self.sticky_hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.sticky_hotkey;
            *self.blueprint.hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.blueprint_hotkey;
            *self.stock_own.hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.stock_hotkey;
            *self.stock_unit.hotkey.lock().unwrap_or_else(|e| e.into_inner()) = fresh.unit_stock_hotkey;
            let scmdb_changed = fresh.scmdb != self.settings.scmdb;
            let sizes = (self.settings.size_percent, fresh.size_percent);
            self.settings = fresh;
            if layout_changed {
                self.layout_changed();
            }
            if sizes.0 != sizes.1 {
                self.size_changed(sizes.0, sizes.1);
            }
            if scmdb_changed {
                self.apply_scmdb();
            }
        }
    }

    /// The bridge to scmdb.net as the switch says (`scmdb_bridge.apply_setting`): only on own data, never in the
    /// self-check. A port in use or refused says so once in a hint row; what came of it goes into the start trail,
    /// so that a report shows it.
    pub fn apply_scmdb(&mut self) {
        self.start_scmdb();
        let line = versekit_core::scmdb_bridge::trail_line(self.settings.scmdb, &self.scmdb.status());
        versekit_core::trail::step(&line);
    }

    fn start_scmdb(&mut self) {
        use versekit_core::scmdb_bridge::State;
        let on = self.settings.scmdb && self.args.probe.is_none();
        // The switch off: turned on again, the scmdb page gets the whole stock once more.
        if !self.settings.scmdb
            && self.args.probe.is_none()
            && let Some(paths) = self.paths.as_ref()
        {
            versekit_core::scmdb_bridge::forget_stock(paths);
        }
        let Some(paths) = self.paths.as_ref().filter(|_| on) else {
            self.scmdb.stop();
            return;
        };
        let setup = versekit_core::scmdb_bridge::Setup {
            host: paths.host.clone(),
            version: versekit_core::edition::VERSION.to_string(),
            namer: Box::new(|paths: &Paths| {
                let catalog = versekit_gamedata::list::list_catalog_offline(paths);
                let known = versekit_core::collection::Known::new(
                    catalog.iter().flat_map(|c| c.blueprints.iter()).map(|b| (b.key.clone(), Some(b.name.clone()))),
                );
                versekit_core::scmdb_bridge::namer(paths, known)
            }),
            poll: versekit_core::scmdb_bridge::POLL,
        };
        if !self.scmdb.start(setup) {
            let status = self.scmdb.status();
            let text = match status.state {
                State::Refused => Phrase::new("s_scmdb_gesperrt").with("0", status.port.to_string()),
                _ => Phrase::new("s_scmdb_belegt"),
            };
            self.rows.push(Row::Hint { text: text.into(), contract: None }, self.settings.rows);
        }
    }

    /// Takes over what the control file asks for. The state asked for is the whole file: a key that
    /// is gone means "as the data say" again. The place is taken only when it is a new request.
    pub fn apply_control(&mut self, control: Control) {
        if self.control_taken.as_ref() == Some(&control) {
            return;
        }
        self.forced_game.set(control.game);
        self.vis.set_game(control.game.unwrap_or(self.game_real));
        self.update = control.update.clone();
        self.args.corner = control.corner.clone();
        self.args.bar = control.bar.clone();
        self.args.mode = control.mode.clone();
        self.args.seconds = control.seconds;
        // Only what the file can force is set again; a change made here and not yet read back from
        // the file (the lock, a corner freed by dragging) stays as it is.
        let mut fresh = self.settings.clone();
        fresh.mode = self.file_settings.mode;
        fresh.popup_seconds = self.file_settings.popup_seconds;
        fresh.layout = self.file_settings.layout;
        apply_overrides(&mut fresh, &self.args);
        self.adopt(fresh);
        let new_request = self
            .control_taken
            .as_ref()
            .is_none_or(|taken| taken.place_nr != control.place_nr || taken.place != control.place);
        if new_request && let Some(place) = control.place {
            self.go_to(place);
        }
        self.control_taken = Some(control);
    }

    /// Moves the overlay as at the start: to the remembered place, or to the given one, which
    /// finds its way back onto a screen when none shows it.
    fn go_to(&mut self, place: Place) {
        let remembered = match place {
            Place::Remembered => self.paths.as_ref().and_then(overlay::load_remembered),
            Place::Given((w, h, place)) => Some(Remembered { w, h, place }),
        };
        let default = estimated_default(self.points, self.settings.size_percent, self.scale);
        let target = start_rect(remembered, default, self.settings.layout.bar, self.scale);
        self.move_open(target);
    }

    /// The newest request of the control file, if one came since the last look.
    fn take_control(&mut self) {
        let newest = self.control.as_ref().and_then(|rx| rx.try_iter().last());
        if let Some(control) = newest {
            self.apply_control(control);
        }
    }

    /// Reads the control file here and now: a find must be judged by the switches that were
    /// written before the Game.log line that caused it.
    fn read_control_now(&mut self) {
        if let Some(control) = self.control_path.as_deref().and_then(overlay_control::read) {
            self.apply_control(control);
        }
    }

    /// An event that may open the overlay for a while: it does where the player chose it, as the settings
    /// stand now.
    pub(crate) fn opens_for(&mut self, event: Event, now: f64) {
        if !self.settings.events.contains(event) {
            return;
        }
        self.vis.found(now, self.popup_seconds());
        if event == Event::Scanner {
            self.scanner_line_until = now + self.popup_seconds();
        }
    }

    /// A status line the player caused (a key, a button of the bar, the tray): the line, and a folded or waiting
    /// overlay opens for the time of a find, so it is seen.
    pub(crate) fn tell(&mut self, message: impl Into<Message>) {
        self.status = message.into();
        let now = self.now();
        self.vis.found(now, self.popup_seconds());
    }

    /// How long the notice of an armistice zone stays, and how long it opens a folded overlay: the time the player set
    /// for the opening, but not less than ten seconds, which a warning needs to be read.
    fn zone_seconds(&self) -> f64 {
        self.popup_seconds().max(ZONE_SECONDS_MIN)
    }

    /// The HUD told that the player left or entered an armistice zone: the notice stands in the open overlay for a
    /// while, if the player did not switch it off. Leaving it, when weapons are free again, also opens a folded or
    /// waiting overlay; entering it opens nothing.
    pub(crate) fn zone_told(&mut self, zone: Zone, now: f64) {
        if !self.settings.sections.contains(Section::Armistice) {
            return;
        }
        let seconds = self.zone_seconds();
        self.zone_note = Some((zone, now + seconds));
        if zone == Zone::Left {
            self.read_control_now();
            self.vis.found(now, seconds);
        }
    }

    /// The log asked for a page of the Stream Deck: handed to the plugin while the interface runs and the player did
    /// not switch it off.
    pub(crate) fn device_page_told(&mut self, page: versekit_core::streamdeck::DevicePage) {
        self.device_page_asked(page, false);
    }

    /// [`device_page_told`](Self::device_page_told); `by_mode` for a page the working mode of the ship asks for,
    /// which the player may switch off apart from the pages of the seats.
    fn device_page_asked(&mut self, page: versekit_core::streamdeck::DevicePage, by_mode: bool) {
        use versekit_core::streamdeck::{SETTING_AUTO_PAGE, SETTING_AUTO_PAGE_MODE};
        let wanted = self.paths.as_ref().is_some_and(|p| {
            p.setting_bool(SETTING_AUTO_PAGE, true) && (!by_mode || p.setting_bool(SETTING_AUTO_PAGE_MODE, true))
        });
        if let Some(deck) = &self.deck
            && wanted
            && deck.server.enabled()
        {
            deck.host.ask_page(page);
            if by_mode {
                versekit_core::trail::step(&format!("Stream Deck: page {page:?} asked for the working mode"));
            }
        }
    }

    /// Whether the telemetry is read and tells the seat of the player right now.
    fn telemetry_tells_seats(&self) -> bool {
        self.telemetry.as_ref().is_some_and(|reader| {
            let (state, link) = reader.snapshot();
            link == versekit_core::telemetry::Link::Reading
                && versekit_core::streamdeck::Seat::of(&state, Instant::now()).is_some()
        })
    }

    fn take_news(&mut self) {
        let now = self.now();
        // A settings file that broke here, in the window's own reading, is told like the one the watcher finds.
        if let Some(hint) = self.paths.as_ref().and_then(watcher::recovered_hint)
            && self.counter.as_deref() != Some("ohne_einst_hinweis")
        {
            self.rows.push(Row::Hint { text: hint.into(), contract: None }, self.settings.rows);
        }
        while let Ok(news) = self.news.try_recv() {
            match news {
                News::Status(m) => self.status = m,
                // Counter checks: a kind of news is not taken over.
                News::Row(Row::Hint { text: Message::Phrase(p), .. })
                    if self.counter.as_deref() == Some("ohne_merkliste") && p.key == "ov_a_merk" => {}
                News::Row(Row::Hint { text: Message::Phrase(p), .. })
                    if self.counter.as_deref() == Some("ohne_raffinerie") && p.key == "s_rf_fertig_hinweis" => {}
                News::Row(Row::Hint { text: Message::Phrase(p), .. })
                    if self.counter.as_deref() == Some("ohne_einst_hinweis")
                        && matches!(p.key.as_str(), "ov_a_einst_bak" | "ov_a_einst_neu") => {}
                News::Catalog { .. } if self.counter.as_deref() == Some("ohne_katalog_wache") => {}
                // ⚠ A hint of a contract that stands in the bar says the same again right below it: the bar wins.
                News::Row(Row::Hint { contract: Some(title), .. })
                    if self.contracts.iter().any(|c| c.title == title) => {}
                News::Row(row) => self.rows.push(row, self.settings.rows),
                // Counter check: an empty state is not taken over, so what ended stays on screen.
                News::Contracts(lines) if lines.is_empty() && self.counter.as_deref() == Some("stand_haengt") => {}
                News::Contracts(lines) => self.contracts = lines,
                News::ContractGone(title) => self.rows.remove_contract(&title),
                News::Waiting(waiting) => self.waiting = waiting,
                News::Catalog { rows, loud } => {
                    for row in rows {
                        self.rows.push(row, self.settings.rows);
                    }
                    // No opening and no flash: it is news from the catalog, not a find of the player. One sound for
                    // the whole look, however many it found.
                    if self.settings.sound {
                        self.sound(if loud { Cue::Watch } else { Cue::Find });
                    }
                }
                News::System(title, text) => self.notices.push((title.to_string(), text.to_string())),
                News::Found => {
                    self.read_control_now();
                    self.opens_for(Event::Blueprint, now);
                    if self.settings.sound {
                        self.sound(Cue::Find);
                    }
                }
                // The sound of a refinery job that is done: its own switch, checked where it is told.
                News::Beep => self.sound(Cue::Find),
                // No sound: the blueprint has its own, the others open quietly.
                News::Opens(event) => {
                    self.read_control_now();
                    self.opens_for(event, now);
                }
                News::Denied(list) => self.denied.extend(list),
                News::Archive(file) => self.archive_read = file,
                // Counter check: the way found is not taken over, no rocket and no entry.
                News::Starter(_) if self.counter.as_deref() == Some("starter_vergessen") => {}
                News::Starter(known) => self.launcher = known,
                News::Shard(joins) => self.shard = joins,
                News::LogLines(lines) => {
                    self.search.take_log(&lines.join("\n"), versekit_ui::handle_search::now());
                }
                News::OwnHandle(handle) => self.search.set_own_handle(Some(handle)),
                News::Zone(zone) => self.zone_told(zone, now),
                // While the telemetry tells the seat, the line of the log is not asked again.
                News::DevicePage(page) if !self.telemetry_tells_seats() => self.device_page_told(page),
                News::DevicePage(_) => {}
                News::LogFound(found) => {
                    self.deck_snapshot.lock().unwrap_or_else(|e| e.into_inner()).log_found = Some(found)
                }
                News::Ship(name) => self.ship = name,
                News::Helmet(worn) => self.helmet_told(worn),
                News::Weapons(names) => self.weapons = names,
            }
        }
        // How a start went: a reason is shown and noted, as in 4.12.
        while let Ok(result) = self.launch_rx.try_recv() {
            if let Err(reason) = result {
                self.tell(Phrase::new("s_sp_start_nein").with("0", reason.as_str()));
                versekit_core::errors::record("overlay.spiel_starten", &reason);
            }
        }
        while let Ok(news) = self.game_news.try_recv() {
            match news {
                GameNews::Running(real) => {
                    // The game ended: the contracts that stayed silent go with it, and the start programs that
                    // asked for it. The game started: the start programs for that.
                    if self.game_real && !real {
                        self.ask(Ask::GameEnded);
                        self.game_programs(false);
                    }
                    if !self.game_real && real {
                        self.game_programs(true);
                    }
                    self.game_real = real;
                    self.vis.set_game(self.forced_game.get().unwrap_or(real));
                }
                GameNews::Location(place) => self.location = place,
                GameNews::Denied(list) => self.denied.extend(list),
            }
        }
        while self.hotkey_presses.try_recv().is_ok() {
            self.fold_by_hand(now);
        }
        self.keep_open_contracts();
        self.follow_deck(now);
        // The hotkey of the refinery scan: one reading at a time; its notice over the game says what came of it, and
        // the main window opens on what it read.
        let paths = self.paths.as_ref().map(|p| Paths::new(p.host.clone()));
        let mut pressed = false;
        let grabbed = self.refinery_grabbed.clone();
        let read = self.refinery.poll(|done| match paths {
            Some(paths) => {
                pressed = true;
                grabbed.store(false, Ordering::SeqCst);
                let wake = || {
                    if let Some(ctx) = crate::CONTEXT.get() {
                        ctx.request_repaint();
                    }
                };
                crate::refinery::read_screen(paths, writeguard::state(), done, grabbed, wake);
            }
            None => {
                pressed = true;
                let _ = done.send(crate::refinery::Outcome::NoGame);
            }
        });
        self.key_pressed(pressed);
        // The reading of the whole screen takes seconds: the player sees that it runs, but only once the picture is
        // taken; shown before, the notice stood in the picture over the terminal (Levski, 22.11.2026).
        let taken = self.refinery_grabbed.swap(false, Ordering::SeqCst);
        if taken
            && read.is_none()
            && self.refinery.running()
            && self.args.probe.is_none()
            && (self.game_area)().is_some()
        {
            self.show_scan_notice(&crate::refinery::Outcome::working());
        }
        if let Some(outcome) = read {
            self.show_refinery_notice(&outcome.notice());
            if outcome.opens_main() {
                self.open_main(Signal::OpenStockScan);
            }
        }
        // The hotkey of the picture of the game: one grab at a time, kept for the main window; a hint row says what
        // came of it.
        let paths = self.paths.as_ref().map(|p| Paths::new(p.host.clone()));
        let mut pressed = false;
        let taken = self.picture.poll(|done| match paths {
            Some(paths) => {
                pressed = true;
                let wake = || {
                    if let Some(ctx) = crate::CONTEXT.get() {
                        ctx.request_repaint();
                    }
                };
                crate::picture::take(paths, writeguard::state(), done, wake);
            }
            None => {
                pressed = true;
                let _ = done.send(crate::picture::Outcome::Failed);
            }
        });
        self.key_pressed(pressed);
        if let Some(outcome) = taken {
            self.show_scan_notice(&outcome.notice());
        }
        // The hotkey of the blueprint scan: the name beside the pointer read where the pointer stands at the press,
        // one scan at a time; its notice over the game says what came of it.
        let paths = self.paths.as_ref().map(|p| Paths::new(p.host.clone()));
        let mut pressed = false;
        let scanned = self.blueprint.poll(|done| match paths {
            Some(paths) => {
                pressed = true;
                let pointer = os::pointer().map(|p| (p.x, p.y));
                let wake = || {
                    if let Some(ctx) = crate::CONTEXT.get() {
                        ctx.request_repaint();
                    }
                };
                crate::blueprint::start(paths, pointer, writeguard::state(), done, wake);
            }
            None => {
                pressed = true;
                let _ = done.send(crate::blueprint::Outcome::NoGame);
            }
        });
        self.key_pressed(pressed);
        if let Some(outcome) = scanned {
            self.show_scan_notice(&outcome.notice());
        }
        // The hotkeys of the stock scan: the card under the pointer read where the pointer stands at the press, one
        // scan at a time over both keys; the notice over the game names the stock it was for.
        for target in [versekit_core::scan_notice::Target::Own, versekit_core::scan_notice::Target::Unit] {
            let (key, other_busy) = match target {
                versekit_core::scan_notice::Target::Own => (&mut self.stock_own, self.stock_unit.running()),
                versekit_core::scan_notice::Target::Unit => (&mut self.stock_unit, self.stock_own.running()),
            };
            let mut pressed = false;
            let paths = self.paths.as_ref().map(|p| Paths::new(p.host.clone()));
            let outcome = if other_busy {
                // Presses that come while the other key's scan runs are dropped.
                while key.presses.try_recv().is_ok() {}
                key.poll(|_| {})
            } else {
                key.poll(|done| match paths {
                    Some(paths) => {
                        pressed = true;
                        let pointer = os::pointer().map(|p| (p.x, p.y));
                        let wake = || {
                            if let Some(ctx) = crate::CONTEXT.get() {
                                ctx.request_repaint();
                            }
                        };
                        crate::stock_keys::start(paths, target, pointer, writeguard::state(), done, wake);
                    }
                    None => {
                        pressed = true;
                        let _ = done.send(versekit_core::stock_scan_book::Outcome::NoGame(target));
                    }
                })
            };
            self.key_pressed(pressed);
            if let Some(outcome) = outcome {
                let notice = outcome.notice_in(versekit_core::language::current());
                self.show_scan_notice(&notice);
            }
        }
        // The hotkey of the handle search: the info bar takes the keyboard and its field the cursor; without the bar
        // on the screen a hint row says where the search is.
        let mut search_asked = false;
        while self.search_presses.try_recv().is_ok() {
            search_asked = true;
        }
        if search_asked {
            if self.info_bar_on() {
                self.info.type_by_key();
            } else {
                let hint = Row::Hint { text: Phrase::new("ov_hk_suche_ohne_leiste").into(), contract: None };
                self.rows.push(hint, self.settings.rows);
            }
        }
        // The hotkey of the main window: started where it does not run, brought to the front where it is behind,
        // closed where it is in front. Several presses in one frame are one.
        let mut main_asked = false;
        while self.main_presses.try_recv().is_ok() {
            main_asked = true;
        }
        if main_asked {
            self.toggle_main_by_key();
        }
        // The hotkey of the signature scanner: the same as a click on the eye of the bar. Several presses in one frame
        // are one.
        let mut scanner_asked = false;
        while self.scanner_presses.try_recv().is_ok() {
            scanner_asked = true;
        }
        if scanner_asked {
            self.toggle_scanner_by_key();
        }
        // The hotkey that clears the overlay: the same as a click on the eraser of the bar. Several presses in one frame
        // are one.
        let mut clear_asked = false;
        while self.clear_presses.try_recv().is_ok() {
            clear_asked = true;
        }
        if clear_asked {
            self.clear_by_key();
        }
        // The hotkey of the teaching: the same as a click on its button in the bar. Several presses in one frame are one.
        let mut learn_asked = false;
        while self.learn_presses.try_recv().is_ok() {
            learn_asked = true;
        }
        if learn_asked {
            self.learn_by_key();
        }
        // The hotkey of the memos over the game: the same as a click on their button in the bar. Several presses in one frame
        // are one.
        let mut sticky_asked = false;
        while self.sticky_presses.try_recv().is_ok() {
            sticky_asked = true;
        }
        if sticky_asked {
            self.toggle_sticky_by_key();
        }
        // What became of the hotkey grab under X11: taken, no such key, or a new one that works.
        for phrase in hotkey_x11::take_told() {
            self.rows.push(Row::Hint { text: phrase.into(), contract: None }, self.settings.rows);
        }
        self.clear_away_hints(Instant::now());
    }

    /// The hint rows that say Star Citizen is not in front go once it is in front again; asked at most four times a
    /// second, and only while there is such a row.
    fn clear_away_hints(&mut self, now: Instant) {
        if self.away_hints.is_empty() || self.away_asked.is_some_and(|at| now.duration_since(at) < AWAY_ASK) {
            return;
        }
        self.away_asked = Some(now);
        if !(self.game_in_front)() {
            return;
        }
        let gone = std::mem::take(&mut self.away_hints);
        self.rows.remove_hints(|text| matches!(text, Message::Plain(text) if gone.contains(text)));
    }

    /// The click of a scan key that was pressed, if the sounds are on.
    fn key_pressed(&mut self, pressed: bool) {
        if pressed && self.settings.sound {
            self.sound(Cue::Press);
        }
    }

    /// The hotkey of the signature scanner: the same as a click on the eye of the bar (the other state, the line
    /// "Automatisch erkennen: an/aus" in the status), and the click of the sounds when they are on.
    fn toggle_scanner_by_key(&mut self) {
        self.toggle_scanner();
        self.key_pressed(true);
    }

    /// The hotkey that clears the overlay: the same as a click on the eraser of the bar (the rows go, the blueprints
    /// stay), said in the status line, with the click of the sounds when they are on.
    fn clear_by_key(&mut self) {
        self.rows.clear();
        self.tell(Phrase::new("ov_geleert"));
        self.key_pressed(true);
    }

    /// The hotkey of the teaching: the same as a click on its button in the bar (the scanner goes on where it is off,
    /// the small window opens), said in the status line, with the click of the sounds when they are on.
    fn learn_by_key(&mut self) {
        self.learn_scanner();
        self.tell(Phrase::new("ov_anlernen_offen"));
        self.key_pressed(true);
    }

    /// The hotkey of the memos over the game: the same as a click on their button in the bar (shown or hidden, said in the
    /// status line), with the click of the sounds when they are on.
    fn toggle_sticky_by_key(&mut self) {
        self.toggle_sticky();
        self.key_pressed(true);
    }

    /// Plays `cue` at the volume of the settings; a test only notes it.
    fn sound(&mut self, cue: Cue) {
        #[cfg(test)]
        self.played.push(cue);
        #[cfg(not(test))]
        versekit_core::sound::play_cue(cue, self.settings.volume);
    }

    /// The player takes a contract out of the bar. The watcher keeps the ids in its file, so it stays
    /// away after a restart; with sample contents the line just goes.
    pub fn hide_contract(&mut self, title: &str) {
        // Counter check: the button does nothing.
        if self.counter.as_deref() == Some("ausblenden_klemmt") {
            return;
        }
        let line = self.contracts.iter().find(|c| c.title == title).cloned();
        if !self.ask(Ask::Hide(title.to_string())) {
            self.contracts.retain(|c| c.title != title);
            self.rows.remove_contract(title);
        }
        self.hidden_note = Some(HiddenNote { title: title.to_string(), line, at: self.now() });
    }

    /// The player takes the hiding back. The watcher reads the log once more and tells the bar; with
    /// sample contents the line just comes back.
    pub fn unhide_contract(&mut self) {
        let Some(note) = self.hidden_note.take() else { return };
        // Counter check: the button does nothing.
        if self.counter.as_deref() == Some("ohne_rueckgaengig") {
            return;
        }
        if !self.ask(Ask::Unhide(note.title.clone()))
            && let Some(line) = note.line
            && !self.contracts.iter().any(|c| c.title == note.title)
        {
            self.contracts.push(line);
        }
    }

    /// The player asked for the waiting update now (the button of its line, only while the game is closed): the
    /// thread of the updates fetches it at once. Without that thread (sample contents, the self-check) the main
    /// window opens on the page about the update instead.
    pub fn update_now(&mut self) {
        if self.args.probe.is_none() && crate::ask_update_now() {
            self.tell(Phrase::new("ov_update_holt"));
        } else {
            self.open_main(Signal::OpenAbout);
        }
    }

    /// The lines of the refinery jobs for this frame, while their part is shown: the file is read again once
    /// [`REFINERY_READ_EVERY`] is over, the time left counts every second.
    fn refinery_lines(&mut self, ctx: &egui::Context) -> Vec<(String, bool)> {
        if !self.settings.sections.contains(Section::Refinery) {
            return Vec::new();
        }
        if self.refinery_read.is_none_or(|at| at.elapsed() >= REFINERY_READ_EVERY) {
            self.refinery_read = Some(Instant::now());
            if let Some(paths) = self.paths.as_ref().map(|p| Paths::new(p.host.clone())) {
                self.refinery_jobs = versekit_core::refinery_jobs::load(&paths);
            }
        }
        let lines = versekit_core::overview::refinery_lines(&self.refinery_jobs, contested::now());
        if lines.iter().any(|(_, done)| !done) {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        lines
    }

    /// The lines of the contracts that wait to be taken again for this frame, while their part is shown: the ones
    /// whose time is over leave the list, and as long as a line stands a frame is asked for at the turn of the
    /// second, so the time counts down once a second.
    fn cooldown_lines(&mut self, ctx: &egui::Context) -> Vec<String> {
        let now = contested::now();
        let whole = now as i64;
        self.waiting.retain(|w| w.at > whole);
        if !self.settings.sections.contains(Section::Cooldowns) {
            return Vec::new();
        }
        let lines: Vec<String> = self.waiting.iter().filter_map(|w| w.line(whole)).collect();
        if !lines.is_empty() {
            ctx.request_repaint_after(Duration::from_secs_f64(1.0 - now.fract() + 0.02));
        }
        lines
    }

    /// Keeps one hint row in step with what the Basetool waits for the member to do over there: it stands while
    /// the main window says so (a pending home location, new terms) and goes by itself with the answer. Counted as
    /// new once per code.
    fn sync_basetool_hint(&mut self) {
        let want = *self.notice.lock().unwrap_or_else(|e| e.into_inner());
        if want == self.notice_hint {
            return;
        }
        if let Some(old) = self.notice_hint {
            let key = versekit_core::basetool::waiting::hint_key(old);
            self.rows.remove_hints(|text| matches!(text, Message::Phrase(p) if p.key == key));
        }
        if let Some(code) = want {
            let row = Row::Hint {
                text: Phrase::new(versekit_core::basetool::waiting::hint_key(code)).into(),
                contract: None,
            };
            if self.notice_told.contains(&code) {
                self.rows.push_quiet(row, self.settings.rows);
            } else {
                self.notice_told.push(code);
                self.rows.push(row, self.settings.rows);
            }
        }
        self.notice_hint = want;
    }

    /// The lines of the Kartellbank under the jobs: the balance of each account, then the pending own requests or
    /// the queue. The streamer mode covers the balances. Nothing while the main window handed no bank over. The
    /// balances stand only with the switch "Kartellbank"; the line of the open requests or of the queue stands
    /// without it, and the notice of new queue entries ([`Self::bank_news`]) does not depend on it at all.
    fn bank_lines(&self) -> Vec<(String, bool)> {
        let handed = self.bank.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let balances = self.settings.sections.contains(Section::Bank);
        bank_lines_of(&handed.shown_at(versekit_core::export::now_unix() as f64), balances)
    }

    /// A pass of the main window found new entries in the queue: one notice next to the clock per round. The round
    /// of the first handing over is taken without a notice. Without a main window (looked for every few seconds)
    /// the bank handed over is thrown away.
    fn bank_news(&mut self) {
        if self.main_looked.is_none_or(|at| at.elapsed() >= Duration::from_secs(5)) {
            self.main_looked = Some(Instant::now());
            // A consent for the Stream Deck noted while the game ran is written once the game is quiet.
            if let Some(paths) = &self.paths {
                let _ = versekit_core::telemetry::consent::write_noted(paths);
            }
            if !(self.main_alive)() {
                // Without a main window no pass runs: what it said the Basetool waits for is old.
                *self.notice.lock().unwrap_or_else(|e| e.into_inner()) = None;
                let mut handed = self.bank.lock().unwrap_or_else(|e| e.into_inner());
                if !handed.is_empty() {
                    *handed = versekit_core::basetool::bank::Handed {
                        news: handed.news,
                        at: handed.at,
                        ..Default::default()
                    };
                }
            }
        }
        let (news, at) = {
            let handed = self.bank.lock().unwrap_or_else(|e| e.into_inner());
            (handed.news, handed.at)
        };
        if at.is_none() {
            return;
        }
        match self.bank_round {
            None => self.bank_round = Some(news.round),
            Some(seen) if news.round > seen => {
                self.bank_round = Some(news.round);
                if news.count > 0 {
                    let text = language::tf("ov_bank_neu_text", &[("0", Arg::Int(news.count as i64))]);
                    self.notices.push((language::t("ov_bank_neu_titel"), text));
                }
            }
            Some(_) => {}
        }
    }

    /// The lines of the jobs of the fabricator for this frame, while their part is shown, read as the refinery
    /// jobs are.
    fn workbench_lines(&mut self, ctx: &egui::Context) -> Vec<(String, bool)> {
        if !self.settings.sections.contains(Section::Workbench) {
            return Vec::new();
        }
        if self.workbench_read.is_none_or(|at| at.elapsed() >= REFINERY_READ_EVERY) {
            self.workbench_read = Some(Instant::now());
            if let Some(paths) = self.paths.as_ref().map(|p| Paths::new(p.host.clone())) {
                self.workbench_jobs = versekit_core::workbench_jobs::load(&paths);
            }
        }
        let lines = versekit_core::workbench_jobs::lines(&self.workbench_jobs, contested::now());
        if lines.iter().any(|(_, done)| !done) {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        lines
    }

    /// The note of the contract hidden last stays for [`UNHIDE_SECONDS`].
    fn expire_hidden_note(&mut self) {
        let now = self.now();
        if self.hidden_note.as_ref().is_some_and(|n| now - n.at > UNHIDE_SECONDS) {
            self.hidden_note = None;
        }
    }

    /// The icon next to the clock follows the setting: made when it is wanted, taken away when
    /// not. Only with data of the user or under `--probe` (the preview with sample contents has none).
    #[cfg(windows)]
    fn sync_tray(&mut self) {
        let probing = self.args.probe.is_some();
        let wanted = self.settings.tray && !self.closed && (self.paths.is_some() || probing);
        match (wanted, self.tray.is_some()) {
            (true, false) => {
                let shell: Arc<dyn crate::tray::Shell> = if probing {
                    let recorder = Arc::new(crate::tray::Recorder::default());
                    self.tray_log = Some(Arc::clone(&recorder));
                    recorder
                } else {
                    Arc::new(crate::tray::System)
                };
                let counter = self.counter.as_deref();
                self.tray = Some(crate::tray::Tray::start(
                    shell,
                    &language::t("hf_titel"),
                    versekit_core::edition::VERSION,
                    counter,
                ));
                // Counter check: the icon takes the guard of the focus away.
                if counter == Some("symbol_fokus") {
                    crate::win::install(self.hwnd, false, true, true);
                }
            }
            (false, true) => self.tray = None,
            _ => {}
        }
    }

    /// What the icon reports (a click, a choice in its menu) and the messages for the system.
    fn take_tray(&mut self, ctx: &egui::Context) {
        #[cfg(windows)]
        {
            self.sync_tray();
            if let Some(tray) = &self.tray {
                // Counter check: the entry stays out of the menu.
                tray.set_launcher(self.launcher && self.counter.as_deref() != Some("menue_ohne_start"));
            }
            let events = self.tray.as_ref().map(crate::tray::Tray::events).unwrap_or_default();
            for event in events {
                use crate::tray::{Entry, Event};
                match event {
                    Event::Show | Event::Pick(Entry::Open) => self.act(ctx, Action::Overview),
                    Event::Pick(Entry::Quit) => self.act(ctx, Action::Quit),
                    Event::Pick(Entry::Launcher) => self.act(ctx, Action::Launch),
                    Event::Pick(entry) => {
                        if let Some(signal) = entry.signal() {
                            // Counter check: every entry only brings the main window, none its page.
                            let signal = if self.counter.as_deref() == Some("menue_ohne_seite") {
                                Signal::Overview
                            } else {
                                signal
                            };
                            self.open_main(signal);
                        } else if let Some(url) = entry.address() {
                            self.open_link(url);
                        }
                    }
                }
            }
        }
        // An update was handed over: the program ends as the player would end it, so that its file can be replaced.
        if crate::QUIT_ASKED.swap(false, Ordering::Relaxed) && self.args.probe.is_none() {
            self.ended_by_program = true;
            self.act(ctx, Action::Quit);
        }
        self.take_told();
        self.deliver_notices();
    }

    /// Takes over what the thread of the updates told: the version on offer and sentences for the status line.
    fn take_told(&mut self) {
        let told = std::mem::take(&mut *crate::told());
        self.apply_told(told);
    }

    fn apply_told(&mut self, told: crate::Told) {
        if let Some(version) = told.update {
            self.update = version;
        }
        if let Some(days) = told.days {
            self.update_days = days;
        }
        if let Some(said) = told.say.into_iter().last() {
            self.status = said;
        }
    }

    /// Opens the page that settles the hint `key` ("the Basetool waits for you") in the browser.
    fn open_notice_page(&mut self, key: &str) {
        use versekit_core::basetool::{config::Config, waiting};
        if let Some(code) = waiting::code_of_hint(key) {
            self.open_link(&waiting::address(code, &Config::current()));
        }
    }

    /// Opens an address in the browser; the self-check only notes it.
    #[cfg_attr(not(windows), allow(dead_code))]
    fn open_link(&mut self, url: &str) {
        if self.args.probe.is_some() {
            self.opened.push(url.to_string());
        } else if !versekit_core::browser::open_in_browser(url) {
            self.tell(Phrase::new("s_ub_auf_nein").with("0", url));
        }
    }

    /// Hands the messages for the system on: at the icon (Windows) or by `notify-send`.
    /// Switched off by the setting `systemmeldung`; without an icon Windows has no way to show one.
    fn deliver_notices(&mut self) {
        self.bank_news();
        self.sync_basetool_hint();
        // The message about the update of the start waits until the icon stands.
        #[cfg(windows)]
        let ready = self.tray.as_ref().is_some_and(|tray| tray.placed());
        #[cfg(not(windows))]
        let ready = true;
        if ready && let Some(text) = self.args.notice.take() {
            self.notices.push((language::t("hf_update"), text));
        }
        if std::mem::take(&mut self.args.open_overview) {
            self.open_main(Signal::Overview);
        }
        if self.notices.is_empty() {
            return;
        }
        let notices = std::mem::take(&mut self.notices);
        // Counter check: nothing is handed on.
        if !self.settings.system_notice || self.counter.as_deref() == Some("ohne_systemmeldung") {
            return;
        }
        for (title, text) in notices {
            #[cfg(windows)]
            if let Some(tray) = &self.tray {
                tray.notice(&title, &text);
            }
            #[cfg(not(windows))]
            versekit_core::notify::show(&title, &text);
        }
    }

    /// The fold arrow or the hotkey: open what is closed, close what is open, and remember it for the next start.
    fn fold_by_hand(&mut self, now: f64) {
        self.vis.toggle(now, self.popup_seconds());
        if let Some(folded) = self.vis.folded_by_hand() {
            self.store(keys::FOLDED, Value::Bool(folded));
        }
    }

    /// Asks the watcher thread; with sample contents there is none.
    fn ask(&self, ask: Ask) -> bool {
        self.asks.as_ref().is_some_and(|asks| asks.send(ask).is_ok())
    }

    fn px(&self, ctx: &egui::Context, points: f32) -> i32 {
        (points * ctx.pixels_per_point()).round() as i32
    }

    /// The size the window has in a state, in pixels.
    fn size_for(&self, ctx: &egui::Context, shown: Shown) -> (i32, i32) {
        let bar_h = self.px(ctx, BAR_HEIGHT);
        let min_w = self.px(ctx, self.min_width).max(MIN_BAR_WIDTH);
        match shown {
            Shown::Open => (self.last_open.w.max(min_w), self.last_open.h.max(bar_h + OPEN_EXTRA_HEIGHT)),
            Shown::Bar => (min_w, bar_h),
            Shown::Strip => (self.px(ctx, self.strip.x).max(40), self.px(ctx, STRIP_HEIGHT)),
        }
    }

    /// Places the window when its state or the layout changed.
    fn place(&mut self, ctx: &egui::Context, shown: Shown) {
        if self.drag.is_some() {
            return;
        }
        let key = (shown, self.settings.layout);
        let size = self.size_for(ctx, shown);
        let mut base = None;
        let target = match shown {
            Shown::Strip => overlay::strip_place(self.settings.layout, self.last_open, size.0, size.1),
            _ => {
                let open = shown == Shown::Open;
                let grow = if open { self.grow } else { 0 };
                if self.placed_for == Some(key) && (self.current.w, self.current.h) == (size.0, size.1 + grow) {
                    return;
                }
                let before = self.placed_for.map(|k| k.0);
                // Open it starts from the place without the growth: the window goes back there once the
                // contracts fit again.
                let from = match before {
                    None | Some(Shown::Open) if open => self.last_open,
                    _ => overlay::placed_from(before, self.current, self.last_open),
                };
                let placed = overlay::place(self.settings.layout, size, from, work_at(from.x, from.y));
                base = Some(placed);
                overlay::grown(self.settings.layout, placed, grow, work_at(placed.x, placed.y))
            }
        };
        self.placed_for = Some(key);
        if target != self.current {
            self.resize_window(target);
            ctx.request_repaint();
        }
        if shown == Shown::Open {
            let base = base.unwrap_or(self.current);
            if self.last_open != base {
                // A new corner or size counts as the place to remember.
                self.place_changed = Some(Instant::now());
            }
            self.last_open = base;
        }
    }

    /// The running contracts or the small tiles of the dashboard need `need` points more (less than nought: they have
    /// room to spare; `None`: none stands): the open overlay grows or shrinks by as much, never below the place the player chose and never
    /// past the work area of its screen ([`overlay::grown`]). It shows in the next frame.
    fn follow_contracts(&mut self, ctx: &egui::Context, need: Option<f32>) {
        // Counter check: the window keeps its size, the bar rolls.
        if self.counter.as_deref() == Some("ohne_wachsen") {
            return;
        }
        let base = self.last_open;
        let work = work_at(base.x + base.w / 2, base.y + base.h / 2);
        let want = need.map_or(0, |points| self.grow + self.px(ctx, points)).clamp(0, overlay::growth_room(base, work));
        // A pixel of rounding is no change: the window would tremble.
        if want == self.grow || (want != 0 && (want - self.grow).abs() <= 1) {
            return;
        }
        self.grow = want;
        ctx.request_repaint();
    }

    /// The custom drag: moving at the bar, resizing at the grip.
    fn follow_drag(&mut self, ctx: &egui::Context, shown: Shown) {
        let Some((kind, grab, start)) = self.drag else { return };
        if ctx.input(|i| i.pointer.primary_down()) {
            // Without the pointer this step is left out.
            let Some(p) = os::pointer() else { return };
            self.drag_to(ctx, kind, grab, start, p);
            ctx.request_repaint();
            return;
        }
        self.drag_ended(kind, start, shown);
    }

    /// The overlay follows the pointer `p` of a drag that began at `start`.
    fn drag_to(&mut self, ctx: &egui::Context, kind: Drag, grab: (i32, i32), start: Rect, p: Pointer) {
        match kind {
            // The whole window moves along, its size and region stay; it cannot leave what the screens cover.
            Drag::Move => {
                let r = Rect { x: p.x - grab.0, y: p.y - grab.1, ..self.current };
                let r = all_screens().map_or(r, |bounds| overlay::held_inside(r, bounds));
                self.move_visible(r);
            }
            // The visible part takes the size at once. The window around it keeps its
            // size (see [`Self::canvas_needed`]) and the region follows this frame.
            Drag::Resize => {
                let min_w = self.px(ctx, self.min_width).max(MIN_BAR_WIDTH);
                let work = Some(work_at(start.x, start.y));
                self.current = overlay::resized(self.settings.layout, start, (p.x, p.y), min_w, work);
            }
        }
    }

    /// Moves the visible part to `r` and the window around it by as much; size and region stay.
    fn move_visible(&mut self, r: Rect) {
        if r != self.current {
            self.canvas.x += r.x - self.current.x;
            self.canvas.y += r.y - self.current.y;
            self.set_window(self.canvas);
            self.current = r;
        }
    }

    /// A drag that began at `start` is over: let go near an edge of the screen under its middle, the window goes
    /// onto that edge and wholly onto that screen; the open place follows it, and a real move frees the corner
    /// (written at once, the main window told).
    pub fn drag_ended(&mut self, kind: Drag, start: Rect, shown: Shown) {
        self.drag = None;
        let dragged = (self.current.x - start.x).abs() + (self.current.y - start.y).abs();
        if kind == Drag::Move && dragged > DRAG_SLACK {
            let (cx, cy) = (self.current.x + self.current.w / 2, self.current.y + self.current.h / 2);
            if let (Some(area), Some(work)) = (screen::monitor_area(cx, cy, false), screen::monitor_area(cx, cy, true))
            {
                let others: Vec<Rect> = self.pane_windows.iter().map(|w| w.shown_rect()).collect();
                self.move_visible(overlay::snapped_to(
                    self.current,
                    Rect::from_area(area),
                    Rect::from_area(work),
                    &others,
                ));
            }
        }
        match (shown, kind) {
            // A new size by hand is the place without growth; the next frame grows again if it must.
            (Shown::Open, Drag::Resize) => {
                self.last_open = self.current;
                self.grow = 0;
            }
            // Moved: the place without growth moves along.
            (Shown::Open, Drag::Move) => {
                self.last_open.x += self.current.x - start.x;
                self.last_open.y += self.current.y - start.y;
            }
            // A folded bar carries the open place along: the same left
            // edge, and the edge of the bar.
            (Shown::Bar, _) => {
                self.last_open.x = self.current.x;
                self.last_open.y = match self.settings.layout.bar {
                    BarSide::Top => self.current.y,
                    BarSide::Bottom => self.current.bottom() - self.last_open.h,
                };
            }
            (Shown::Strip, _) => {}
        }
        let moved = (self.current.x - start.x).abs() + (self.current.y - start.y).abs();
        // A real move frees the corner; a click on the bar does not.
        if kind == Drag::Move
            && moved > DRAG_SLACK
            && self.settings.layout.corner != Corner::Free
            && self.counter.as_deref() != Some("frei")
        {
            self.settings.layout.corner = Corner::Free;
            self.store(keys::CORNER, Value::str(Corner::Free.setting()));
        }
        self.placed_for = None;
        self.place_changed = Some(Instant::now());
    }

    /// Remembers the open place once the window stood still, in the file thread.
    fn remember_place(&mut self) {
        let Some(since) = self.place_changed else { return };
        if since.elapsed() < PLACE_SETTLE || self.drag.is_some() {
            return;
        }
        self.place_changed = None;
        if self.paths.is_some() {
            self.file_job(files::Job::Place(overlay::to_points(self.last_open, self.scale)));
        }
    }

    pub fn act(&mut self, ctx: &egui::Context, action: Action) {
        let now = self.now();
        match action {
            Action::Quit => {
                // The button or „Quit“ at the icon: the player's end. The program's own request is not.
                if !self.ended_by_program {
                    self.ended_by_player = true;
                    if self.args.probe.is_none() {
                        crate::ENDED_BY_PLAYER.store(true, Ordering::Relaxed);
                    }
                }
                self.closing();
                // Under `--probe` the window stays for the checks after it.
                if self.args.probe.is_some() {
                    self.quit_asked = true;
                    return;
                }
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Action::Clear => self.rows.clear(),
            Action::Fold => self.fold_by_hand(now),
            Action::Lock => self.toggle_click_through(),
            Action::Overview => self.open_main(Signal::Overview),
            Action::Launch => self.launch_game(),
            Action::Extra(BELL) => self.open_main(Signal::OpenAbout),
            Action::Extra(scanner::EYE) => self.toggle_scanner(),
            Action::Extra(scanner::LEARN) => self.learn_scanner(),
            Action::Extra(STICKY) => self.toggle_sticky(),
            // An extra without a task does nothing (the placeholders of the self-check).
            Action::Extra(_) => {}
            Action::Rescan => match &self.asks {
                Some(asks) if asks.send(Ask::Rescan).is_ok() => self.tell(Phrase::new("ov_liest")),
                _ => self.tell(Phrase::new("s_be_neu_kein")),
            },
        }
    }

    /// The overlay closes, by its button, by "Beenden" of the icon's menu or by the system: its place is
    /// written here and now (the file thread ends with the program), and every main window of the run
    /// closes too. Done once.
    fn closing(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        // Keys held for the Stream Deck come up, and its key file goes.
        if let Some(deck) = &self.deck {
            deck.stop();
        }
        if let Some(paths) = self.paths.as_ref() {
            self.sticky.flush(paths);
        }
        self.scanner.close();
        self.fps.close();
        // The icon next to the clock goes first: a dead shell would stay there until the pointer passes over it.
        #[cfg(windows)]
        {
            self.tray = None;
        }
        if let Some(paths) = &self.paths {
            overlay::save_place(paths, overlay::to_points(self.last_open, self.scale));
        }
        // Counter check: the main window stays open.
        if self.counter.as_deref() == Some("hauptfenster_bleibt") {
            return;
        }
        // Every main window of the run on the desktop, whoever started it: the program is one program, as 4.12
        // was one process, and its end is the end of all its windows. ⚠ A main window left running could not be
        // brought back once it is hidden, and would hold the program file and its ports unseen.
        let found = window_signal::find_all(Role::Main);
        let mut told = 0;
        for &hwnd in &found {
            if window_signal::send(hwnd, Signal::Close) {
                told += 1;
            }
        }
        versekit_core::trail::step(&closing_line(found.len(), told));
    }

    /// The main window on the overview, or on the page `signal` names: brought to the front
    /// when it runs (without the keyboard, the game keeps it), otherwise started: the
    /// program of `--hauptprogramm` with its arguments, or the preview with
    /// the same data folder. Under `--probe` the start is only noted.
    ///
    /// A page asked for while the window is not there yet is kept and handed on as soon as the
    /// started window shows up (`deliver_pending_page`).
    /// The hotkey of the main window: as [`OverlayApp::open_main`] without a page, and under Windows the running window
    /// takes the front and the keyboard as well, so that it can be used at once (the game keeps running behind it).
    fn show_main_by_key(&mut self) {
        self.open_main(Signal::Show);
        #[cfg(windows)]
        if self.args.probe.is_none()
            && self.counter.as_deref() != Some("uebersicht")
            && let Some(hwnd) = window_signal::find(Role::Main)
        {
            crate::win::give_front(hwnd);
        }
    }

    /// The hotkey of the main window and its key on the Stream Deck: a main window in front is closed as by its own
    /// button (the program goes on); one that is behind, hidden or not there is shown as by
    /// [`OverlayApp::show_main_by_key`].
    fn toggle_main_by_key(&mut self) {
        // The same decision as the key of the Stream Deck shows (`streamdeck::MainWindow`).
        let found = window_signal::find(Role::Main);
        let window = main_window_of(found);
        match window.press() {
            versekit_core::streamdeck::MainPress::Close => {
                if let Some(hwnd) = found {
                    window_signal::close_window(hwnd);
                }
            }
            versekit_core::streamdeck::MainPress::Open | versekit_core::streamdeck::MainPress::ToFront => {
                self.show_main_by_key()
            }
        }
    }

    /// A page of the main window asked for by a key of the Stream Deck: handed to the running window, or kept until
    /// the started one shows up.
    fn open_page_by_key(&mut self, key: &str) {
        if !versekit_core::streamdeck::page_allowed(key) {
            return;
        }
        if let Some(hwnd) = window_signal::find(Role::Main) {
            window_signal::bring_to_front(hwnd);
            window_signal::send_data(hwnd, window_signal::DataKind::Page, key.as_bytes());
            return;
        }
        self.open_main(Signal::Show);
        self.pending_key = Some((key.to_string(), Instant::now()));
    }

    /// The interface of the Stream Deck as its setting says: started the first time it is on (only on the own data,
    /// never in the self-check), on or off afterwards; the state it shows, and what its keys asked of the overlay.
    /// Keeps what runs, as the bar shows it, in a file for the main window; written only when it changed.
    fn keep_open_contracts(&mut self) {
        let open = versekit_core::live_contracts::open_of(&self.contracts);
        if self.open_written.as_ref() == Some(&open) {
            return;
        }
        if let Some(paths) = &self.paths {
            versekit_core::live_contracts::save_open(paths, &open);
        }
        self.open_written = Some(open);
    }

    fn follow_deck(&mut self, now: f64) {
        let wanted = deck_wanted(
            self.settings.streamdeck,
            self.args.probe.is_some(),
            self.args.real || self.args.data.is_some(),
        );
        if wanted
            && self.deck.is_none()
            && let (Some(paths), Some(parts)) = (&self.paths, self.deck_parts.take())
        {
            let host = crate::streamdeck_host::system_host(
                paths.host.clone(),
                self.deck_snapshot.clone(),
                parts.senders,
                self.deck_orders_tx.clone(),
                parts.wake,
            );
            self.deck = crate::streamdeck_host::Deck::start(paths, host);
        }
        if let Some(deck) = &self.deck
            && deck.server.enabled() != wanted
        {
            deck.set_on(wanted);
        }
        if self.deck.is_none() {
            return;
        }
        let mut shared = self.deck_snapshot.lock().unwrap_or_else(|e| e.into_inner());
        // What the watch of the log said last stays; the rest is what the overlay shows now.
        *shared = crate::streamdeck_host::Snapshot {
            overlay_open: self.vis.shown(now) == Shown::Open,
            mining_scanner: self.settings.scanner,
            click_through: self.settings.click_through,
            sounds: self.settings.sound,
            auto_page: self
                .paths
                .as_ref()
                .is_some_and(|p| p.setting_bool(versekit_core::streamdeck::SETTING_AUTO_PAGE, true)),
            sticky_notes: self.settings.sticky_shown,
            game_runs: self.game_real,
            log_found: shared.log_found,
        };
        drop(shared);
        if let Some(deck) = &self.deck {
            deck.host.set_contracts(&self.contracts);
            deck.host.set_ship(self.ship.as_deref());
            deck.host.set_weapons(&self.weapons);
        }
        self.deck_numbers(Instant::now());
        while let Ok(order) = self.deck_orders.try_recv() {
            match order {
                crate::streamdeck_host::Order::Main => self.toggle_main_by_key(),
                crate::streamdeck_host::Order::Page(key) => self.open_page_by_key(&key),
                crate::streamdeck_host::Order::Folder(folder) => {
                    if !versekit_core::browser::show_folder(&folder) {
                        versekit_core::errors::record("streamdeck.belegungsordner", &"Ordner ließ sich nicht öffnen");
                    }
                }
                crate::streamdeck_host::Order::PluginFile(file) => self.deck_plugin_waiting = Some(file),
                crate::streamdeck_host::Order::ClickThrough => self.toggle_click_through(),
                crate::streamdeck_host::Order::Sounds => self.toggle_sounds(),
                crate::streamdeck_host::Order::AutoPage => {
                    let on = !self
                        .paths
                        .as_ref()
                        .is_some_and(|p| p.setting_bool(versekit_core::streamdeck::SETTING_AUTO_PAGE, true));
                    self.store(versekit_core::streamdeck::SETTING_AUTO_PAGE, Value::Bool(on));
                }
                crate::streamdeck_host::Order::StickyNotes => self.toggle_sticky(),
            }
        }
        // A window of the Stream Deck program never comes up over the game: the newer plugin waits for its end. Under
        // `--probe` it never comes up at all.
        if !self.game_real
            && self.args.probe.is_none()
            && let Some(file) = self.deck_plugin_waiting.take()
            && !versekit_core::browser::open_stream_deck_plugin(&file)
        {
            versekit_core::errors::record("streamdeck.plugin_update", &"Plugin-Datei ließ sich nicht öffnen");
        }
    }

    /// Shows the notice of a scan by hotkey (any scan: blueprint, refinery): its sound, if the sounds are on, and the
    /// notice for a moment in the middle over the game while the game is in front. Without the game in front, or
    /// without a window for it, the notice becomes a hint row of the overlay.
    pub fn show_scan_notice(&mut self, notice: &versekit_core::scan_notice::Notice) {
        self.scan_notice_row(notice);
    }

    /// [`OverlayApp::show_scan_notice`]; the text of the hint row it became, `None` where it stood over the game.
    fn scan_notice_row(&mut self, notice: &versekit_core::scan_notice::Notice) -> Option<String> {
        if self.settings.sound
            && let Some(cue) = notice.cue()
        {
            self.sound(cue);
        }
        let game = if self.args.probe.is_none() { (self.game_area)() } else { None };
        let shown = game.is_some_and(|area| self.scan_notices.show(notice, area, theme::current(), Instant::now()));
        if shown {
            return None;
        }
        let text = if notice.detail.is_empty() {
            notice.title.clone()
        } else {
            format!("{}: {}", notice.title, notice.detail)
        };
        // Said that the game is not in front: the row goes once it is.
        if notice.away && !self.away_hints.contains(&text) {
            self.away_hints.push(text.clone());
        }
        self.rows.push(Row::Hint { text: Message::Plain(text.clone()), contract: None }, self.settings.rows);
        // The player pressed the key: a folded or waiting overlay opens for a while, so the row is seen.
        let now = self.now();
        self.vis.found(now, self.popup_seconds());
        Some(text)
    }

    /// The notice of a refinery scan: as [`OverlayApp::show_scan_notice`], but its hint row takes the place of the
    /// one the last refinery scan left (Levski, 22.11.2026: „Unsicher …“ and „Kein Raffinerie-Auftrag erkannt“ stood
    /// one under the other, both of old readings).
    pub fn show_refinery_notice(&mut self, notice: &versekit_core::scan_notice::Notice) {
        if let Some(old) = self.refinery_hint.take() {
            self.rows.remove_hints(|text| matches!(text, Message::Plain(text) if *text == old));
        }
        self.refinery_hint = self.scan_notice_row(notice);
    }

    /// Gives the main window the front and the keyboard after a second start ([`front_step`]), on whatever screen it
    /// lies.
    fn follow_front(&mut self, ctx: &egui::Context) {
        let Some(asked) = self.front_wanted else { return };
        let shown = window_signal::find(Role::Main).filter(|&hwnd| window_signal::is_shown(hwnd));
        match front_step(asked.elapsed(), shown) {
            Front::Wait => ctx.request_repaint_after(Duration::from_millis(100)),
            Front::Give(_hwnd) => {
                self.front_wanted = None;
                #[cfg(windows)]
                if self.args.probe.is_none() {
                    crate::win::give_front(_hwnd);
                }
            }
            Front::Drop => self.front_wanted = None,
        }
    }

    pub fn open_main(&mut self, signal: Signal) {
        if self.counter.as_deref() == Some("uebersicht") {
            return;
        }
        if let Some(hwnd) = window_signal::find(Role::Main) {
            window_signal::bring_to_front(hwnd);
            window_signal::send(hwnd, signal);
            tell_if_main_hangs(hwnd, window_signal::answers, tell_main_hangs, &MAIN_ASKED);
            return;
        }
        // Counter check: the page is forgotten, the started window shows its overview.
        // The overview and the bare showing need no page: the started window shows its overview.
        let page = !matches!(signal, Signal::Overview | Signal::Show);
        self.pending_page =
            (page && self.counter.as_deref() != Some("seite_vergessen")).then(|| (signal, Instant::now()));
        // Started a moment ago, still running and not yet marked: a second click starts no second one.
        let running = self.main_child.as_mut().is_some_and(|child| matches!(child.try_wait(), Ok(None)));
        if running && self.started_main.is_some_and(|t| t.elapsed() < MAIN_STARTING) {
            return;
        }
        // Counter check: the program given on the command line is passed over.
        let given = self.args.main_program.as_deref().filter(|_| self.counter.as_deref() != Some("hauptprogramm"));
        let folder = std::env::current_exe().ok().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
        let preview = if given.is_none() { main_program() } else { None };
        let chosen = main_command(given, &self.args.main_args, self.args.data.as_deref(), preview, folder.as_deref());
        let Some((program, args)) = chosen else {
            self.tell(Phrase::new("ov_uebersicht_fehlt"));
            return;
        };
        // The probe is taken out of `self` while it runs a step: the switch decides.
        if self.args.probe.is_some() {
            self.launched = Some((program, args));
            return;
        }
        let mut command = std::process::Command::new(&program);
        command.args(&args);
        // Without a console window of its own above the game.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        match command.spawn() {
            Ok(child) => {
                self.started_main = Some(Instant::now());
                self.main_child = Some(child);
                self.tell(Phrase::new("ov_haupt_startet"));
            }
            Err(e) => {
                versekit_core::errors::record("overlay.hauptfenster", &e);
                self.tell(Phrase::new("ov_uebersicht_fehlt"));
            }
        }
    }
}

/// How often the list of the own reports is read.
const REPORTS_READ_EVERY: Duration = Duration::from_secs(5);

/// What the overlay keeps of the own reports.
#[derive(Default)]
struct Reports {
    looked: Option<Instant>,
    /// How many reports have an unread answer.
    unread: usize,
    /// What the setting [`keys::REPORTS_TOLD`] holds, once it was read.
    told: Option<std::collections::BTreeMap<String, (u64, bool)>>,
    /// The row that stands for them: how many and the title of the newest.
    row: Option<(usize, String)>,
    /// The numbers of the closed reports whose row stands.
    done: std::collections::BTreeSet<String>,
    /// The cross of the line above the tabs was used; until the next start.
    line_hidden: bool,
}

/// The setting [`keys::REPORTS_TOLD`]: per number the answers and whether the end was told.
fn told_of(text: &str) -> std::collections::BTreeMap<String, (u64, bool)> {
    text.split(';')
        .filter_map(|one| {
            let mut parts = one.split(':');
            let number = parts.next()?;
            let answers = parts.next()?.parse().ok()?;
            Some((number.to_string(), (answers, parts.next()? == "1")))
        })
        .collect()
}

fn told_text(told: &std::collections::BTreeMap<String, (u64, bool)>) -> String {
    let one =
        |(number, (answers, closed)): (&String, &(u64, bool))| format!("{number}:{answers}:{}", u8::from(*closed));
    told.iter().map(one).collect::<Vec<_>>().join(";")
}

/// Whether a thread asks a main window whether it answers right now ([`tell_if_main_hangs`]).
static MAIN_ASKED: AtomicBool = AtomicBool::new(false);

/// The main window `hwnd` does not answer: the player chooses between waiting and ending it and opening it anew
/// (`hang_choice`; the overlay asks itself for the main window again, as a click on the icon does); either way one
/// entry in the error log.
fn tell_main_hangs(hwnd: isize) {
    use crate::hang_choice;
    let title = language::t("hauptfenster_haengt_titel");
    let outcome = hang_choice::decide(
        || hang_choice::ask(&title, &language::t("hauptfenster_haengt_text")),
        || versekit_core::hung_end::end_process_of_window(hwnd),
        || {
            window_signal::send_to(Role::Overlay, Signal::Overview);
        },
        || crate::tell_with_title(&title, &language::t("haengt_nicht_beendet_text")),
    );
    let line = hang_choice::log_line("Overlay: das Hauptfenster antwortet nicht", outcome);
    versekit_core::diagnostics::record(hang_choice::LABEL_MAIN, versekit_core::hang_guard::KIND, &line, None);
}

/// A main window that hangs neither comes to the front nor takes a signal: asks the window `hwnd` in a thread of its
/// own whether it answers (the asking may take some seconds, the frame does not wait) and, when it does not, tells
/// the player (`tell`). One asking at a time (`asking`): clicks while it runs tell nothing twice.
fn tell_if_main_hangs(hwnd: isize, answers: fn(isize) -> bool, tell: fn(isize), asking: &'static AtomicBool) {
    if asking.swap(true, Ordering::SeqCst) {
        return;
    }
    versekit_core::language::spawn_with_language(move || {
        if !answers(hwnd) {
            tell(hwnd);
        }
        asking.store(false, Ordering::SeqCst);
    });
}

impl OverlayApp {
    /// The game started or ended: the start programs of the player that go with it (`spiel`), or the
    /// ones that are to end with it. In a thread of its own: the files of the programs may lie on a share.
    pub fn game_programs(&self, started: bool) {
        let Some(paths) = self.paths.as_ref().map(Paths::working_copy) else { return };
        let spawner = Arc::clone(&self.spawner);
        versekit_core::language::spawn_with_language(move || {
            if started {
                versekit_core::start_programs::on_game_started(&paths, &spawner);
            } else {
                versekit_core::start_programs::on_game_ended();
            }
        });
    }

    /// Starts the game by the way the player has (the rocket, the entry of the icon's menu): the
    /// lookup of the way and the start itself run in a thread of their own, the frame does not wait
    /// for the file system. A reason it did not work comes back through `launch_rx`.
    fn launch_game(&mut self) {
        // Counter check: the button does nothing.
        if self.counter.as_deref() == Some("rakete_tot") {
            return;
        }
        let Some(paths) = self.paths.as_ref().map(Paths::working_copy) else { return };
        self.tell(Phrase::new("s_sp_start_lauft"));
        let (spawner, sender) = (Arc::clone(&self.spawner), self.launch_tx.clone());
        versekit_core::language::spawn_with_language(move || {
            let _ = sender.send(game_start::start_game(&paths, &spawner));
        });
    }

    /// Does a page asked for wait for the main window to show up?
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn page_waits(&self) -> bool {
        self.pending_page.is_some() || self.pending_key.is_some()
    }

    /// Hands a page asked for before the main window was there on to it, once it is marked; gives up
    /// after [`PAGE_WAIT`] (the start failed or took too long: the window shows the overview).
    fn deliver_pending_page(&mut self) {
        if let Some((key, since)) = &self.pending_key {
            if since.elapsed() > PAGE_WAIT {
                self.pending_key = None;
            } else if let Some(hwnd) = window_signal::find(Role::Main)
                && window_signal::send_data(hwnd, window_signal::DataKind::Page, key.as_bytes())
            {
                self.pending_key = None;
            }
        }
        let Some((signal, since)) = self.pending_page else { return };
        if since.elapsed() > PAGE_WAIT {
            self.pending_page = None;
        } else if let Some(hwnd) = window_signal::find(Role::Main) {
            window_signal::send(hwnd, signal);
            self.pending_page = None;
        }
    }

    /// The lock in the bar in screen pixels, where it was drawn last.
    pub fn lock_on_screen(&self, ppp: f32) -> Option<Rect> {
        self.lock.map(|r| {
            Rect::new(
                self.canvas.x + (r.min.x * ppp).round() as i32,
                self.canvas.y + (r.min.y * ppp).round() as i32,
                (r.width() * ppp).round() as i32,
                (r.height() * ppp).round() as i32,
            )
        })
    }

    /// The question about the channel of the game for this frame, while its part is shown; a new question opens a
    /// folded or waiting overlay for the time of a find.
    fn channel_prompt(&mut self, ctx: &egui::Context, now: f64) -> Option<view::ChannelPrompt> {
        use versekit_core::channel_watch::Offer;
        let paths = self.paths.as_ref()?;
        self.channel.poll(paths, ctx.input(|i| i.time), ctx);
        let on = self.settings.sections.contains(Section::Channel);
        let offer = self.channel.offer().filter(|_| on).cloned();
        if offer != self.channel_offered {
            if offer.is_some() {
                self.vis.found(now, self.popup_seconds());
            }
            self.channel_offered = offer.clone();
        }
        let offer = offer?;
        let (text, yes, yes_hint) = match &offer {
            Offer::Switch(channel) => (
                language::tf("kw_frage_laeuft", &[("0", Arg::from(channel.as_str()))]),
                language::t("kw_umschalten"),
                language::tf("kw_umschalten_h", &[("0", Arg::from(channel.as_str()))]),
            ),
            Offer::Back => (language::t("kw_frage_zurueck"), language::t("kw_zurueck"), language::t("kw_zurueck_h")),
        };
        Some(view::ChannelPrompt {
            text,
            yes,
            yes_hint,
            no: language::t("kw_nicht_fragen"),
            no_hint: language::t("kw_nicht_fragen_h"),
        })
    }

    /// The answer to the question: the game folder follows the channel, or the question is not asked again.
    fn channel_answered(&mut self, yes: bool) {
        let Some(paths) = self.paths.as_ref() else { return };
        let Some(offer) = self.channel.offer().cloned() else { return };
        if yes {
            self.channel.switch_to(paths, offer.target());
        } else {
            self.channel.dismiss(paths);
        }
        self.channel_offered = None;
    }

    /// The answer button of the channel question under the pointer, in screen pixels.
    fn channel_button_under(&self, pointer: Option<Pointer>, ppp: f32) -> Option<Rect> {
        let pointer = pointer?;
        self.channel_buttons.iter().map(|r| self.on_screen(*r, ppp)).find(|r| r.contains(pointer.x, pointer.y))
    }

    /// A rect of the window in screen pixels.
    fn on_screen(&self, r: egui::Rect, ppp: f32) -> Rect {
        Rect::new(
            self.canvas.x + (r.min.x * ppp).round() as i32,
            self.canvas.y + (r.min.y * ppp).round() as i32,
            (r.width() * ppp).round() as i32,
            (r.height() * ppp).round() as i32,
        )
    }

    /// Clicks through or not, as the lock, the pointer and the state say.
    fn pass_clicks(&mut self, ctx: &egui::Context, shown: Shown, pointer: Option<Pointer>) {
        let lock = self.lock_on_screen(ctx.pixels_per_point());
        // The answers of the channel question take clicks as the lock does.
        let lock = self.channel_button_under(pointer, ctx.pixels_per_point()).or(lock);
        // Opening the lock catches clicks again; only then the hidden pointer decides anew.
        let current = self.passing && !(self.was_locked && !self.settings.click_through);
        self.was_locked = self.settings.click_through;
        let lock = if self.counter.as_deref() == Some("schloss") { None } else { lock };
        let wanted = overlay::passes_clicks(&self.settings, current, pointer, self.current, lock, shown);
        // Under X11 the lock takes clicks while the rest passes them, over what winit set: every frame, as winit
        // empties the input shape at the switch and at every new size.
        #[cfg(all(unix, not(target_os = "macos")))]
        if let Some(r) = x11::passing_input(self.passing, self.settings.click_through, lock) {
            x11::set_input(self.hwnd, r.relative_to(self.canvas.x, self.canvas.y));
        }
        if wanted != self.passing {
            self.passing = wanted;
            ctx.send_viewport_cmd(ViewportCommand::MousePassthrough(wanted));
            // The next frame comes after the switch: under X11 it gives the lock its clicks again.
            ctx.request_repaint();
            // The window got no pointer moves while clicks passed: tell it where the pointer is.
            if !wanted
                && let Some(p) = pointer
                && self.counter.as_deref() != Some("kein_anstoss")
            {
                let at = (p.x - self.canvas.x, p.y - self.canvas.y);
                os::nudge_pointer(self.hwnd, at.0, at.1);
                if self.args.probe.is_some() {
                    self.nudged.push(at);
                }
            }
        }
    }

    /// The signature scanner: starts or ends the watch as the settings say, moves the window with the material
    /// and stores the place the player dragged it to.
    fn step_scanner(&mut self, ctx: &egui::Context) {
        let waking = ctx.clone();
        let (on, layout, lock_open) =
            (self.settings.scanner, self.settings.scanner_window, !self.settings.click_through);
        let hint = self.settings.scanner_hint.clone();
        self.scanner.apply(on, layout, &hint, lock_open, move || waking.request_repaint());
        // The player asked in the settings to see the area that is read: for a few seconds over the game.
        if self.frame_asked.swap(false, Ordering::Relaxed) {
            if self.scanner.show_frame(theme::current()) {
                ctx.request_repaint_after(Duration::from_secs_f64(scanner::FRAME_SHOW_S + 0.3));
            } else {
                self.tell(Phrase::new("ov_rahmen_kein_spiel"));
            }
        }
        // The info bar shows the reading itself: the window of the scanner then stays closed, unless the player
        // wants it above the signature as well.
        let in_bar_only = layout.place == versekit_core::signature_window::Place::InfoBar;
        self.scanner.set_window_off(self.info_bar_on() && in_bar_only);
        if let Some((key, value)) = self.scanner.follow_rock(self.paths.as_ref()) {
            self.store(key, value);
        }
        let step = self.scanner.step(theme::current());
        // A number that left the HUD stays for a while: a frame comes when it goes.
        if let Some(left) = self.scanner.wake_in() {
            ctx.request_repaint_after(left + Duration::from_millis(50));
        }
        if step.hit {
            versekit_core::usage::count_event("signatur_gelesen");
            // The reading is judged by the switches written before it, like a find.
            self.read_control_now();
            let now = self.now();
            self.opens_for(Event::Scanner, now);
        }
        if let Some((dx, dy)) = step.offset {
            self.settings.scanner_window.dx = dx;
            self.settings.scanner_window.dy = dy;
            self.store(versekit_core::signature_window::keys::OFFSET_X, Value::int(i64::from(dx)));
            self.store(versekit_core::signature_window::keys::OFFSET_Y, Value::int(i64::from(dy)));
        }
        // A number that was not sure: a short word in the overlay, the picture is kept to teach later.
        if step.unsure {
            self.status = Phrase::new("ov_signatur_unsicher").into();
        }
        // The pill was found in a place the settings do not hold yet: kept for this size of the game window.
        if let Some((key, place)) = step.place {
            let kept = hint.with_place(&key, place);
            self.store(versekit_core::signature_window::keys::PLACES, kept.places_value());
            self.settings.scanner_hint = kept;
        }
    }

    /// The eye of the bar: the scanner on or off, the same switch as on the page Mining.
    /// Clicks through the overlay into the game on or off: the lock of the bar and the key of the Stream Deck.
    fn toggle_click_through(&mut self) {
        let on = !self.settings.click_through;
        self.settings.click_through = on;
        self.store(keys::CLICK_THROUGH, Value::Bool(on));
        self.tell(Phrase::new(if on { "ov_v_schloss_zu" } else { "ov_schloss_offen" }));
    }

    /// The memos over the game shown or hidden, said in the status line; kept for the next start.
    fn toggle_sticky(&mut self) {
        let on = !self.settings.sticky_shown;
        self.settings.sticky_shown = on;
        self.store(keys::STICKY_SHOWN, Value::Bool(on));
        self.tell(Phrase::new("s_nz_draussen_sagen").with("0", Phrase::new(if on { "e_an" } else { "e_aus" })));
    }

    /// The sounds of the overlay on or off, as the setting of the overlay page.
    fn toggle_sounds(&mut self) {
        let on = !self.settings.sound;
        self.settings.sound = on;
        self.store(keys::SOUND, Value::Bool(on));
    }

    fn toggle_scanner(&mut self) {
        let on = !self.settings.scanner;
        self.settings.scanner = on;
        self.store(versekit_core::signature_watch::SETTING, Value::Bool(on));
        self.tell(Scanner::said(on));
    }

    /// The teaching: the scanner goes on with it (without a running watch there is no picture to teach from), and
    /// a small window opens above the game (the program with `--anlernen`; where that cannot be started, the page
    /// Mining of the main window takes it over). A second click while it is open starts no second one.
    fn learn_scanner(&mut self) {
        if !self.settings.scanner {
            self.toggle_scanner();
        }
        if self.learn_child.as_mut().is_some_and(|child| matches!(child.try_wait(), Ok(None))) {
            return;
        }
        let folder = std::env::current_exe().ok().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
        let given = self.args.main_program.as_deref();
        let Some((program, args)) =
            main_command(given, &self.args.main_args, self.args.data.as_deref(), None, folder.as_deref())
                .filter(|(_, args)| args.iter().any(|a| a == MAIN_WINDOW_SWITCH))
        else {
            self.open_main(Signal::OpenSignature);
            return;
        };
        let args: Vec<String> =
            args.into_iter().map(|a| if a == MAIN_WINDOW_SWITCH { LEARN_SWITCH.to_string() } else { a }).collect();
        if self.args.probe.is_some() {
            self.launched = Some((program, args));
            return;
        }
        let mut command = std::process::Command::new(&program);
        command.args(&args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        match command.spawn() {
            Ok(child) => self.learn_child = Some(child),
            Err(_) => self.open_main(Signal::OpenSignature),
        }
    }

    /// The buttons of the bar beside the fixed ones: the scanner, the memos and the bell, in the state of their switch.
    fn step_extras(&mut self) {
        let mut extras: Vec<_> = self.scanner.extras();
        extras.push(sticky_extra(self.settings.sticky_shown));
        extras.push(bell(self.update.as_deref()));
        if !self.extras_kept {
            self.extras = extras;
        }
    }

    /// While the start waits for the catalogue (no cache to take; the watcher builds it first), the line "Starting …"
    /// tells how far the build stands; once the watcher says something else, that stays.
    fn show_catalog_build(&mut self) {
        let starting =
            matches!(&self.status, Message::Phrase(p) if p.key == "ov_starte" || p.key == "ov_starte_katalog");
        if !starting {
            return;
        }
        let seen = versekit_core::build_progress::snapshot().filter(|seen| !seen.waiting);
        self.status = match seen {
            Some(seen) => Phrase::new("ov_starte_katalog")
                .with("0", seen.percent())
                .with("1", seen.step.number())
                .with("2", versekit_core::build_progress::Step::count())
                .with("3", Phrase::new(seen.step.key()))
                .into(),
            None => Phrase::new("ov_starte").into(),
        };
    }

    /// One frame of the overlay.
    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.laid_out = false;
        self.take_control();
        self.refresh_settings(&ctx);
        self.take_news();
        self.sync_reports(&ctx);
        self.show_catalog_build();
        if !std::mem::replace(&mut self.game_programs_checked, true) && self.game_real {
            self.game_programs(true);
        }
        self.take_tray(&ctx);
        self.step_scanner(&ctx);
        self.fps.apply(self.scan_wanted(), &ctx);
        self.note_rates();
        self.step_extras();
        self.deliver_pending_page();
        // A second start asked for the main window (counter check: it is passed over).
        if self.overview_asked.swap(false, Ordering::Relaxed) && self.counter.as_deref() != Some("zweiter_start") {
            self.act(&ctx, Action::Overview);
            self.front_wanted = Some(Instant::now());
        }
        self.follow_front(&ctx);
        self.measure_default(ui);
        if language::current() != self.title_lang {
            self.title_lang = language::current();
            ctx.send_viewport_cmd(ViewportCommand::Title(language::window_title(&language::t("ov_fenstertitel"))));
        }
        let now = self.now();
        #[cfg(windows)]
        crate::probe::step(self, &ctx, now);
        #[cfg(all(unix, not(target_os = "macos")))]
        crate::probe_x11::step(self, &ctx, now);
        if self.drag.is_none() {
            self.follow_system_move();
        }
        let pointer = self.pointer_override.or_else(os::pointer);
        // A hidden overlay is not there for the pointer either.
        let hovered = !self.waits_hidden() && pointer.is_some_and(|p| self.current.contains(p.x, p.y));
        if self.probe.is_none() {
            self.vis.set_hovered(now, hovered, self.popup_seconds());
        }
        let shown = self.vis.shown(now);
        let open = shown == Shown::Open && !self.waits_hidden();
        if open && !self.open_counted {
            versekit_core::usage::count_event("overlay_gezeigt");
        }
        self.open_counted = open;
        self.place(&ctx, shown);
        self.follow_drag(&ctx, shown);
        if self.last_topmost.elapsed() >= Duration::from_secs(1) {
            os::reassert_topmost(self.hwnd);
            self.last_topmost = Instant::now();
        }

        let scheme = theme::current();
        // The refinery jobs, then the jobs of the fabricator, in the same lines under the contracts.
        // The windows of the parts follow the settings; their content is drawn with the overlay's.
        let panes = self.settings.panes.clone();
        let (dashboard, telemetry_lines, heading) = self.dashboard(&ctx);
        // Earned today and the balance of the log need no telemetry.
        let mut telemetry_lines = self.money_lines(telemetry_lines, Instant::now());
        // The helmet reminder stands with the warnings of the telemetry, but comes from the log: without the telemetry
        // it is the only line.
        if let Some(alarm) = self.helmet_alarm(&ctx) {
            telemetry_lines.get_or_insert_with(Default::default).alarms.push(alarm);
        }
        // The compass shows only while the telemetry sends a heading (in a vehicle), its window too.
        self.sync_pane_windows(&panes, heading.is_some());
        let windows_shown = !self.pane_windows.is_empty() && !self.waits_hidden() && !self.closed;
        let inside = panes.inside();
        let tab = panes.shown_tab().unwrap_or(versekit_core::overlay_tabs::Pane::Blueprints);
        let parts = if panes.tabs { view::Parts::only(tab) } else { view::Parts::of(&inside) };
        self.see_hints(panes.tabs, &inside, tab, open);
        let refinery = if shown == Shown::Open || windows_shown {
            let mut lines = self.refinery_lines(&ctx);
            lines.extend(self.workbench_lines(&ctx));
            lines
        } else {
            Vec::new()
        };
        let bank = if shown == Shown::Open || windows_shown { self.bank_lines() } else { Vec::new() };
        let contracts_shown =
            self.settings.sections.contains(Section::Contracts) && self.counter.as_deref() != Some("ohne_leiste");
        let cooldowns = if contracts_shown && (shown == Shown::Open || windows_shown) {
            self.cooldown_lines(&ctx)
        } else {
            Vec::new()
        };
        let channel_prompt = self.channel_prompt(&ctx, now);
        // Counter check: the content is lost after coming back from the strip.
        let lost = self.counter.as_deref() == Some("leer") && self.was_waiting;
        let empty = Rows::default();
        let rows = if lost { &empty } else { &self.rows };
        let hangar = self.hangar_line(contested::now());
        let signature = self.scanner.line(now < self.scanner_line_until);
        let wanted = signature.as_ref().and_then(|_| self.demand_line());
        let lang = language::current();
        // The frame rates stand in the info bar while it shows, not twice.
        let rates = self.rates();
        let line_rates = (!self.info_bar_on()).then_some(&rates);
        let shard_part = shard::status_part(&self.shard, line_rates, self.shown_parts(), lang);
        let shard_hint = join_hints(shard::hint(&self.shard, lang), rates.hint(self.shown_parts(), lang));
        // The parts the player switched off are not drawn at all.
        let sections = self.settings.sections;
        let report_line = self.report_line();
        let shown_view = view::View {
            scheme,
            shown,
            rows,
            // Counter check: the bar is not drawn.
            contracts: if contracts_shown { self.contracts.as_slice() } else { &[] },
            contracts_max: self.settings.contracts_max as usize,
            bounty_line: self.settings.bounty_line,
            behind: self.settings.contract_behind,
            hidden: self.hidden_note.as_ref().map(|n| n.title.as_str()).filter(|_| contracts_shown),
            cooldowns: &cooldowns,
            refinery: &refinery,
            bank: &bank,
            launcher: self.launcher,
            status: &self.status,
            location: self.location.as_ref().filter(|_| sections.contains(Section::Location)),
            shard: shard_part.as_deref().filter(|_| sections.contains(Section::Shard)),
            shard_hint: shard_hint.as_deref(),
            signature: signature.as_deref(),
            demand: wanted.as_deref(),
            update: self.update.as_deref().filter(|_| sections.contains(Section::Update)),
            update_days: self.update_days.filter(|_| self.update.is_some()),
            zone: self
                .zone_note
                .filter(|(_, until)| now < *until)
                .map(|(zone, _)| zone)
                .filter(|_| sections.contains(Section::Armistice)),
            game: self.vis.game(),
            locked: self.settings.click_through,
            bar: self.settings.layout.bar,
            anchored: self.settings.layout.anchored(),
            // A window drawn without DirectComposition shows no transparency: the background stands solid.
            opacity: if versekit_ui::renderer::draws_transparent() {
                self.settings.opacity as f32 / 100.0
            } else {
                1.0
            },
            extras: &self.extras,
            menu: self.counter.as_deref() != Some("menue"),
            drag_under_buttons: self.counter.as_deref() == Some("ziehhinweis"),
            hangar: hangar.as_ref(),
            hints_outside: true,
            parts,
            tabs: panes.tabs.then_some(inside.as_slice()),
            tab,
            dashboard: dashboard.as_ref(),
            telemetry: telemetry_lines.as_ref(),
            compass: heading,
            compass_inside: panes.compass_inside(),
            channel: channel_prompt.as_ref(),
            report_line: report_line.as_deref(),
        };
        // The window of this frame; it gets its rect after the layout.
        let canvas = self.canvas_needed(&ctx, shown);
        let out = match self.drawn_rect(&ctx, ui.max_rect(), canvas) {
            Some(rect) => view::show(&mut sized_child(ui, rect), &shown_view),
            None => view::show(ui, &shown_view),
        };
        let mut pane_steps = Vec::new();
        if windows_shown {
            let (movable, auto, overlay) = (!self.settings.click_through, self.settings.auto_through, self.current);
            let pointer_now = self.pointer_override.or_else(os::pointer);
            let places: Vec<(versekit_core::overlay_tabs::Pane, Rect)> =
                self.pane_windows.iter().map(|w| (w.pane(), w.shown_rect())).collect();
            for window in &mut self.pane_windows {
                let saved = panes.window(window.pane()).map_or(window.rect(), |w| w.rect);
                // A window let go beside the overlay or another part lines up with it.
                let mut others = vec![overlay];
                others.extend(places.iter().filter(|(pane, _)| *pane != window.pane()).map(|(_, rect)| *rect));
                let step = window.step(&ctx, &shown_view, saved, pointer_now, movable, auto, overlay, &others);
                pane_steps.push((window.pane(), step));
            }
        }
        if let Some(pane) = out.tab {
            self.choose_tab(pane);
        }
        if let Some(pane) = out.pull_out {
            self.pull_out(pane);
        }
        for (pane, step) in pane_steps {
            if step.open_reports {
                self.open_main(Signal::OpenReports);
            }
            if let Some(rect) = step.store {
                let window = versekit_core::overlay_tabs::Window { rect, out: true };
                let (key, value) = self.settings.panes.set_window(pane, window);
                self.file_settings.panes.set_window(pane, window);
                self.store(key, value);
            }
            if step.put_back {
                self.put_back(pane);
            }
            if let Some(index) = step.preset {
                self.choose_preset(index);
            }
        }
        if let Some(index) = out.preset {
            self.choose_preset(index);
        }
        self.laid_out = true;
        self.channel_buttons = out.channel_buttons.clone();
        if let Some(yes) = out.channel_answer {
            self.channel_answered(yes);
        }
        if shown == Shown::Open && self.drag.is_none() {
            self.follow_contracts(&ctx, out.need());
        }
        if shown == Shown::Strip {
            self.was_waiting = true;
            if out.strip.x > 0.0 {
                self.strip = out.strip;
            }
        } else if out.min_width > 0.0 {
            self.min_width = out.min_width;
        }
        self.lock = out.lock;
        self.buttons = out.buttons;
        self.in_menu = out.in_menu;
        self.more = out.more;
        self.title_end = out.title_end;
        self.hint = out.hint;
        self.hint_rect = out.hint_rect;
        self.drawn = out.drawn;
        self.visible_rows = out.visible_rows;
        self.contract_texts = out.contract_texts;
        self.hide_buttons = out.hide_buttons;
        self.unhide_button = out.unhide_button;
        if let Some(behind) = out.behind {
            self.choose_behind(behind);
        }
        if let Some(title) = out.hide {
            self.hide_contract(&title);
        }
        if out.unhide {
            self.unhide_contract();
        }
        // The overlay only shows the bank; a click on its line opens the bank page of the main window.
        if out.open_bank {
            self.open_main(Signal::OpenBank);
        }
        if out.open_reports {
            self.open_main(Signal::OpenReports);
        }
        if out.hide_report_line {
            self.reports.line_hidden = true;
            ctx.request_repaint();
        }
        // Only on a click: the page where the member settles what the Basetool waits for.
        if let Some(key) = out.open_notice {
            self.open_notice_page(key);
        }
        if out.update_now {
            self.update_now();
        }
        self.expire_hidden_note();
        if let Some(kind) = out.drag
            && let Some(p) = os::pointer()
        {
            self.drag = Some((kind, (p.x - self.current.x, p.y - self.current.y), self.current));
        }
        for action in out.actions {
            self.act(&ctx, action);
        }
        // Right before eframe paints this frame, laid out for the window.
        let canvas_changed = canvas != self.canvas;
        if canvas_changed {
            self.apply_canvas(canvas);
        }
        self.flush_window(&ctx);
        self.follow_region(&ctx, canvas_changed);
        #[cfg(windows)]
        if let Some(probe) = self.probe.as_mut() {
            probe.painted_part(self.hwnd, self.painted);
        }
        self.pass_clicks(&ctx, shown, pointer);
        let pointer_now = self.pointer_override.or_else(os::pointer);
        self.step_info_bar(&ctx, pointer_now);
        self.step_sticky(&ctx, pointer_now);
        // No hint while a drag runs: it would follow the pointer over the screen.
        let hint = self.hint.as_deref().filter(|_| self.drag.is_none() && !self.waits_hidden());
        let ppp = ctx.pixels_per_point();
        let symbol = self.hint_rect.map(|r| {
            let (min, max) = (r.min * ppp, r.max * ppp);
            let (x, y) = (
                self.canvas.x.saturating_add(min.x.round() as i32),
                self.canvas.y.saturating_add(min.y.round() as i32),
            );
            Rect::new(x, y, (max.x - min.x).round() as i32, (max.y - min.y).round() as i32)
        });
        self.hint_window.step(&ctx, hint, pointer_now, symbol, scheme);
        self.remember_place();
        if let Some(left) = self.scan_notices.expire(Instant::now()) {
            ctx.request_repaint_after(left + Duration::from_millis(30));
        }
        ctx.request_repaint_after(TICK);
    }

    /// Whether the info bar shows: its switch is on, the overlay is not closed and the game runs (without the game
    /// the bar has nothing to show and waits hidden). While it shows, the frame rates and the scanner reading
    /// stand in it alone.
    /// The parts of the picture's reading the player switched on.
    /// Whether a value of the info line is switched on and the game runs: then the telemetry is read for it.
    fn telemetry_rates_wanted(&self) -> bool {
        self.settings.telemetry_on && self.vis.game() && self.settings.reads_picture()
    }

    /// Whether the picture of the game is read: a part switched on that the telemetry does not send right now.
    fn scan_wanted(&self) -> bool {
        self.settings.reads_picture() && self.telemetry_rates.needs_scan(self.shown_parts())
    }

    /// The values of the info line now: the telemetry first, the picture for what it lacks.
    fn rates(&self) -> Rates {
        let scanned = self.fps.reading().map(|reading| Rates::of_scan(&reading)).unwrap_or_default();
        self.telemetry_rates.clone().or(scanned)
    }

    /// A change of where the values of the info line come from goes into the start trail (and with it into the
    /// error report).
    fn note_rates(&mut self) {
        let trail = self.rates().trail(self.shown_parts());
        if let Some(line) = trail.as_deref().filter(|_| trail != self.rates_trail) {
            versekit_core::trail::step(line);
            self.rates_trail = trail;
        }
    }

    fn shown_parts(&self) -> shard::Show {
        shard::Show { own: self.settings.fps_line, server: self.settings.server_fps, players: self.settings.players }
    }

    /// One window for each part standing out of the overlay; the others go, and so does the compass while no heading
    /// comes (`heading`).
    fn sync_pane_windows(&mut self, panes: &versekit_core::overlay_tabs::Panes, heading: bool) {
        let mut outside = panes.outside();
        outside.retain(|(pane, _)| heading || *pane != versekit_core::overlay_tabs::Pane::Compass);
        self.pane_windows.retain(|w| outside.iter().any(|(p, _)| *p == w.pane()));
        for (pane, rect) in outside {
            if !self.pane_windows.iter().any(|w| w.pane() == pane) {
                self.pane_windows.push(pane_window::PaneWindow::new(pane, rect));
            }
        }
    }

    /// The tab shown in the overlay, kept for the next start.
    fn choose_tab(&mut self, pane: versekit_core::overlay_tabs::Pane) {
        self.settings.panes.chosen = pane;
        self.file_settings.panes.chosen = pane;
        self.store(versekit_core::overlay_tabs::keys::CHOSEN, Value::str(pane.saved()));
    }

    /// A tab goes into a window of its own: beside the pointer, with the size it had last.
    fn pull_out(&mut self, pane: versekit_core::overlay_tabs::Pane) {
        let pointer = self.pointer_override.or_else(os::pointer);
        let last = self.settings.panes.window(pane).map(|w| w.rect);
        let mut rect = pane_window::first_rect(last, pointer, self.current);
        // The compass is a narrow band: its first window only as high as the least window.
        if pane == versekit_core::overlay_tabs::Pane::Compass && last.is_none() {
            rect.h = versekit_core::overlay_tabs::MIN_SIZE.1;
        }
        let (key, value) = self.settings.panes.pull_out(pane, rect);
        self.file_settings.panes.pull_out(pane, rect);
        self.store(key, value);
    }

    /// A part in a window of its own goes back into the tabs and shows there.
    fn put_back(&mut self, pane: versekit_core::overlay_tabs::Pane) {
        if let Some((key, value)) = self.settings.panes.put_back(pane) {
            self.file_settings.panes.put_back(pane);
            self.store(key, value);
            if pane.is_tab() {
                self.choose_tab(pane);
            }
        }
    }

    /// The seat changed to the one of `page`: while the board follows the seat, the dashboard shows the flight preset
    /// in a seat and the one on foot out of it. A preset chosen by hand stays until the seat changes again.
    pub(crate) fn preset_for_seat(&mut self, page: versekit_core::streamdeck::DevicePage) {
        let board = &self.settings.telemetry_board;
        if board.follow_seat
            && let Some(at) = board.preset_for_seat(page)
            && at != self.settings.telemetry_tab
        {
            self.choose_preset(at);
        }
    }

    /// The preset the dashboard of the overlay shows.
    fn choose_preset(&mut self, index: usize) {
        self.settings.telemetry_tab = index;
        self.file_settings.telemetry_tab = index;
        self.store(versekit_core::telemetry::board::SETTING_OVERLAY_TAB, Value::int(index as i64));
    }

    /// The player chose in the head of the contracts what stands behind each.
    fn choose_behind(&mut self, behind: versekit_core::live_contracts::Behind) {
        self.settings.contract_behind = behind;
        self.file_settings.contract_behind = behind;
        self.store(versekit_core::overlay::keys::BEHIND_CONTRACT, Value::str(behind.saved()));
    }

    /// The log told whether the helmet is worn: a new time off may remind again.
    fn helmet_told(&mut self, worn: versekit_core::helmet::Worn) {
        if worn != self.helmet {
            self.helmet = worn;
            self.helmet_warned = false;
        }
    }

    /// The line of the helmet reminder while the game runs and the helmet has been off for the time of the settings;
    /// the sound and the opening of the overlay come once each time off. Asks for a frame when it becomes due.
    fn helmet_alarm(&mut self, ctx: &egui::Context) -> Option<view::Alarm> {
        let reminder = self.settings.helmet;
        let left = self.helmet.due_in(&reminder, versekit_core::export::now_unix())?;
        if !self.vis.game() {
            return None;
        }
        if left > 0 {
            ctx.request_repaint_after(Duration::from_secs(left as u64));
            return None;
        }
        if !self.helmet_warned {
            self.helmet_warned = true;
            if reminder.sound {
                self.sound(Cue::Warning);
            }
            let at = self.now();
            #[cfg(test)]
            {
                self.warning_opens += 1;
            }
            self.opens_for(Event::Warning, at);
        }
        let text = versekit_core::helmet::text_in(language::current());
        Some(view::Alarm { icon: versekit_core::helmet::ICON, text, severe: false })
    }

    /// The figures of the key "Zahlen": takes over what the thread worked out and hands it to the Stream Deck
    /// interface (which wakes the plugin only when they changed); starts a new count in a thread of its own once
    /// [`EARNED_EVERY`] has passed and none is under way. Nothing without a data folder or a Stream Deck interface.
    fn deck_numbers(&mut self, now: Instant) {
        let (Some(deck), Some(paths)) = (&self.deck, &self.paths) else { return };
        if let Some(pending) = &self.deck_numbers.pending {
            match pending.try_recv() {
                Ok((figures, cache)) => {
                    self.deck_numbers.figures = figures;
                    self.deck_numbers.cache = cache;
                    self.deck_numbers.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.deck_numbers.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        // Every frame: the host wakes the plugin only when the figures or streamer mode changed them.
        deck.host.set_numbers(&self.deck_numbers.figures);
        // Nothing is worked out or read while no key or dial "Zahlen" is on a deck; the next one gets its figures at once.
        if !deck.host.numbers_wanted() {
            self.deck_numbers.asked = None;
            return;
        }
        let due = self.deck_numbers.asked.is_none_or(|at| now.saturating_duration_since(at) >= EARNED_EVERY);
        if self.deck_numbers.pending.is_none() && due {
            self.deck_numbers.asked = Some(now);
            let (tx, rx) = mpsc::channel();
            let paths = paths.working_copy();
            let mut cache = std::mem::take(&mut self.deck_numbers.cache);
            versekit_core::language::spawn_with_language(move || {
                let figures = cache.figures(&paths, versekit_core::export::now_unix());
                let _ = tx.send((figures, cache));
            });
            self.deck_numbers.pending = Some(rx);
        }
    }

    /// The money of today as last worked out; starts a new working out in a thread of its own once
    /// [`EARNED_EVERY`] has passed and none is under way. Nothing without a data folder.
    fn earned_today(&mut self, now: Instant) -> Option<versekit_ui::earned_today::Earned> {
        let paths = self.paths.as_ref()?;
        if let Some(pending) = &self.earned.pending {
            match pending.try_recv() {
                Ok(found) => {
                    self.earned.shown = found.earned;
                    self.earned.account = found.account;
                    self.earned.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.earned.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let due = self.earned.asked.is_none_or(|at| now.saturating_duration_since(at) >= EARNED_EVERY);
        if self.earned.pending.is_none() && due {
            self.earned.asked = Some(now);
            let (tx, rx) = mpsc::channel();
            let paths = paths.working_copy();
            versekit_core::language::spawn_with_language(move || {
                let _ = tx.send(versekit_ui::earned_today::load(&paths, versekit_core::export::now_unix()));
            });
            self.earned.pending = Some(rx);
        }
        self.earned.shown.clone()
    }

    /// The lines that need no telemetry, put on the lines the telemetry gave (`None` while it reads nothing): "earned
    /// today" while its switch is on, and while the telemetry gives no balance the balance of the finance page marked
    /// "according to the log" (only with the switch of the balance and once the player entered a balance there).
    fn money_lines(&mut self, lines: Option<view::TelemetryLines>, now: Instant) -> Option<view::TelemetryLines> {
        let (want_earned, want_balance) =
            (self.settings.earned_today, self.settings.sections.contains(Section::Balance));
        if !want_earned && !want_balance {
            return lines;
        }
        let earned = self.earned_today(now);
        let account = self.earned.account;
        let mut lines = lines.unwrap_or_default();
        if want_earned && lines.earned.is_none() {
            lines.earned = earned;
        }
        if want_balance && lines.balance.is_none() {
            lines.balance_log = account.map(|balance| {
                versekit_ui::earned_today::account_line(balance, language::current(), versekit_core::streamer::active())
            });
        }
        (lines != view::TelemetryLines::default()).then_some(lines)
    }

    /// Whether a line of the telemetry (balance, warnings) is switched on and the game runs: only then the lines read
    /// the telemetry without the dashboard.
    fn telemetry_lines_wanted(&self) -> bool {
        let sections = self.settings.sections;
        self.settings.telemetry_on
            && self.vis.game()
            && [Section::Balance, Section::Needs, Section::Health].into_iter().any(|s| sections.contains(s))
    }

    /// The lines of the telemetry for this frame: the balance and the warnings the switches allow, only while the
    /// stream is read. The sound of the health warning comes here too, once per fall below the threshold.
    fn telemetry_lines(
        &mut self,
        state: &versekit_core::telemetry::State,
        link: versekit_core::telemetry::Link,
        now: Instant,
    ) -> Option<view::TelemetryLines> {
        use versekit_core::telemetry::warnings::{self, Vitals};
        if link != versekit_core::telemetry::Link::Reading {
            return None;
        }
        let (sections, limits, lang) = (self.settings.sections, self.settings.warnings, language::current());
        let vitals = Vitals::of(state, now);
        let mut lines = view::TelemetryLines::default();
        if sections.contains(Section::Balance) {
            lines.balance = warnings::balance_text_in(lang, state, now, versekit_core::streamer::active());
        }
        if self.settings.earned_today {
            lines.earned = self.earned_today(now);
        }
        // A warning that falls below its threshold opens the overlay once; the sound comes with the same fall.
        let mut opens = false;
        if sections.contains(Section::Needs) {
            if let Some(needs) = vitals.needs(limits.needs_below) {
                lines.alarms.push(view::Alarm { icon: needs.icon(), text: needs.text_in(lang), severe: false });
            }
            let (hunger, thirst) = if vitals.is_down() { (None, None) } else { (vitals.hunger, vitals.thirst) };
            let hungry = self.hunger_fall.step(hunger, limits.needs_below);
            let thirsty = self.thirst_fall.step(thirst, limits.needs_below);
            opens |= hungry || thirsty;
        }
        if sections.contains(Section::Health) {
            if let Some(percent) = vitals.health_low(limits.health_below) {
                lines.alarms.push(view::Alarm {
                    icon: "heart-pulse",
                    text: warnings::health_text_in(lang, percent),
                    severe: true,
                });
            }
            let fell = self.health_fall.step(vitals.health, limits.health_below);
            if fell && limits.health_sound {
                self.sound(Cue::Warning);
            }
            opens |= fell;
        }
        if opens {
            let at = self.now();
            #[cfg(test)]
            {
                self.warning_opens += 1;
            }
            self.opens_for(Event::Warning, at);
        }
        Some(lines)
    }

    /// The small tiles of the dashboard, the lines of the telemetry and the heading of the compass; each `None` while
    /// its switch is off (then nothing reads the telemetry either) or the telemetry does not carry it.
    fn dashboard(
        &mut self,
        ctx: &egui::Context,
    ) -> (Option<view::Dashboard>, Option<view::TelemetryLines>, Option<f64>) {
        let deck = self.deck.as_ref().map(|deck| Arc::clone(&deck.host));
        let lines_wanted = self.telemetry_lines_wanted();
        let compass = self.settings.panes.compass;
        let rates_wanted = self.telemetry_rates_wanted();
        if !self.settings.panes.dashboard && !compass && deck.is_none() && !lines_wanted && !rates_wanted {
            self.telemetry = None;
            self.telemetry_rates = Rates::default();
            return (None, None, None);
        }
        self.telemetry_allowed.store(self.settings.telemetry_on, Ordering::Relaxed);
        let shown = crate::telemetry_pace::Shown {
            board: self
                .settings
                .panes
                .dashboard
                .then(|| (self.settings.telemetry_board.clone(), self.settings.telemetry_tab)),
            limits: self.settings.warnings,
            compass,
            balance: lines_wanted && self.settings.sections.contains(Section::Balance),
            every: deck.is_some(),
            rates: rates_wanted.then(|| self.shown_parts()),
        };
        {
            let mut pace = self.telemetry_pace.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if pace.shown != shown {
                pace.shown = shown;
            }
        }
        let allowed = Arc::clone(&self.telemetry_allowed);
        let (wake, paced, pace) = (ctx.clone(), ctx.clone(), Arc::clone(&self.telemetry_pace));
        // The self-check writes nothing into the game.
        let key_paths = self.paths.as_ref().filter(|_| self.probe.is_none());
        let reader = self.telemetry.get_or_insert_with(|| {
            let own = key_paths.map(|paths| Paths::new(paths.host.clone()));
            let key = own.map(versekit_core::telemetry::passphrase_of);
            versekit_core::telemetry::Reader::start_watching(
                move || key.as_ref().map(|offer| offer()).unwrap_or_default(),
                move || allowed.load(Ordering::Relaxed),
                move || wake.request_repaint(),
                // Each message draws a picture only when something shown looks different (`telemetry_pace`).
                move |state, now| {
                    use crate::telemetry_pace::Wake;
                    match pace.lock().unwrap_or_else(std::sync::PoisonError::into_inner).news(state, now) {
                        Wake::Not => {}
                        Wake::Now => paced.request_repaint(),
                        Wake::After(after) => paced.request_repaint_after(after),
                    }
                },
            )
        });
        let (state, link) = reader.snapshot();
        let now = Instant::now();
        let switch = self.game_switch(now);
        self.sync_telemetry_hint(link, switch, self.vis.game());
        self.telemetry_rates = if link == versekit_core::telemetry::Link::Reading {
            Rates::of_telemetry(&state, now)
        } else {
            Rates::default()
        };
        let seat = versekit_core::streamdeck::Seat::of(&state, now);
        // The first seat the telemetry tells sets the preset once (on foot: the one on foot); the deck keeps its page.
        if let Some(first) = seat.filter(|_| !self.seat_preset_taken) {
            self.seat_preset_taken = true;
            self.preset_for_seat(first.page().unwrap_or(versekit_core::streamdeck::DevicePage::Back));
        }
        // The deck goes once to the page of where the player is when the telemetry first tells it; after a game has
        // ended, again for the next one. In the pilot seat the working mode of the ship goes before the seat.
        if !self.vis.game() {
            self.first_page = Default::default();
        }
        if let Some((first, page)) = self.first_page.step(seat, now) {
            self.device_page_told(page);
            if first == versekit_core::streamdeck::Seat::Ship
                && let Some(Some(work)) = versekit_core::streamdeck::work_page(&state, now)
            {
                self.device_page_asked(work, true);
            }
        }
        if let Some(page) = self.seat_watch.step(seat, now) {
            self.device_page_told(page);
            self.preset_for_seat(page);
        }
        // The working mode of the ship (fight, mining, salvage, scanning, refuelling) asks for its page too.
        if let Some(page) = self.work_watch.step(versekit_core::streamdeck::work_page(&state, now), now) {
            self.device_page_asked(page, true);
        }
        // The Stream Deck takes every value; the plugin picks what its keys and dials show.
        if let Some(host) = deck.filter(|_| self.telemetry_told != Some(state.messages())) {
            self.telemetry_told = Some(state.messages());
            let now = Instant::now();
            let values =
                versekit_core::streamdeck::telemetry_value(&state, now, language::current(), &self.settings.warnings);
            // The balance of the player group stays (as an older value) while the game runs and the group is
            // missing for a moment.
            let values = versekit_core::streamdeck::hold_balance(values, &mut self.balance_held, self.vis.game());
            let health = state
                .read_key("gesundheit", now)
                .and_then(|reading| reading.number())
                .map(|share| (share * 100.0, 100.0));
            host.set_telemetry(values, versekit_core::streamdeck::health_value(health));
            host.set_ship_weapons(&state.weapon_classes(now));
        }
        let lines = if lines_wanted { self.telemetry_lines(&state, link, Instant::now()) } else { None };
        let heading = (compass && link == versekit_core::telemetry::Link::Reading)
            .then(|| versekit_core::telemetry::compass::heading(&state, Instant::now()))
            .flatten();
        if !self.settings.panes.dashboard {
            return (None, lines, heading);
        }
        let mut dashboard = versekit_ui::telemetry_board::dashboard_of(
            &self.settings.telemetry_board,
            self.settings.telemetry_tab,
            &state,
            link,
            Instant::now(),
            &self.settings.warnings,
            self.settings.tile_names,
        );
        dashboard.rows = self.settings.dash_rows;
        // While nothing comes the tiles stand dimmed with "–" and no line over them: what the player can do about it
        // stands in the tab of the hints ([`OverlayApp::sync_telemetry_hint`]).
        // Only "off in VerseKit" keeps its line: it is the player's own choice and no hint stands for it.
        if !matches!(link, versekit_core::telemetry::Link::Reading | versekit_core::telemetry::Link::Off) {
            dashboard.waiting = Some(String::new());
        }
        (Some(dashboard), lines, heading)
    }

    /// The hints count as seen only while their area is really in sight: in the open overlay (the tab of the hints
    /// where there are tabs) or in the window of their own. Where the part is switched off no number can stand for
    /// them, so they count as seen.
    fn see_hints(
        &mut self,
        tabs: bool,
        inside: &[versekit_core::overlay_tabs::Pane],
        tab: versekit_core::overlay_tabs::Pane,
        open: bool,
    ) {
        use versekit_core::overlay_tabs::Pane;
        let seen = if inside.contains(&Pane::Logs) {
            open && (!tabs || tab == Pane::Logs)
        } else if self.pane_windows.iter().any(|window| window.pane() == Pane::Logs) {
            !self.waits_hidden() && !self.closed
        } else {
            true
        };
        if seen {
            self.rows.mark_seen();
        }
    }

    /// Takes over what the list of the own reports says, read from the data folder at most every few seconds (the
    /// main window asks the relay and writes it, the overlay never asks and never writes the list). One row among the
    /// hints for the unread answers, told once per answer also across starts; one for each report that is done, which
    /// stands until the report was opened and counts as new once per closing. The unread reports count as new until
    /// they are read. The answer itself is never read into the overlay.
    fn sync_reports(&mut self, ctx: &egui::Context) {
        use versekit_core::my_reports::{HINT_KEYS, List};
        if self.reports.looked.is_some_and(|at| at.elapsed() < REPORTS_READ_EVERY) {
            return;
        }
        self.reports.looked = Some(Instant::now());
        ctx.request_repaint_after(REPORTS_READ_EVERY);
        let on = self.settings.sections.contains(Section::Reports);
        let Some(paths) = &self.paths else { return };
        let list = if on {
            let target = versekit_core::report_send::Target::from_host(&paths.host);
            // An unreadable list leaves what was shown.
            let Some(list) = List::load(paths, &target) else { return };
            list
        } else {
            List::default()
        };
        let unread: Vec<_> = list.entries.iter().filter(|e| e.unread() && !e.gone).collect();
        // Read once: the setting is written by another thread and may not be there yet at the next look.
        let mut told =
            self.reports.told.take().unwrap_or_else(|| told_of(&paths.setting(keys::REPORTS_TOLD).unwrap_or_default()));
        let said = told_text(&told);
        let new = unread.iter().any(|e| told.get(&e.number).is_none_or(|&(answers, _)| answers < e.answers));
        let shown = (!unread.is_empty()).then(|| (unread.len(), unread[0].title.clone()));
        // The row stands as long as an answer is unread, also after a new start: the number on the tab always has
        // something to open. A new answer puts it on top again.
        if shown.is_none() || new || self.reports.row != shown {
            if self.reports.row.take().is_some() || shown.is_none() {
                self.rows.remove_hints(
                    |text| matches!(text, Message::Phrase(p) if HINT_KEYS[..2].contains(&p.key.as_str())),
                );
            }
            if let Some((count, title)) = &shown {
                let text = match count {
                    1 => Phrase::new(HINT_KEYS[0]).with("0", title.clone()),
                    _ => Phrase::new(HINT_KEYS[1]).with("0", *count as i64),
                };
                self.rows.push_quiet(Row::Hint { text: text.into(), contract: None }, self.settings.rows);
                self.reports.row = shown.clone();
            }
        }
        self.rows.set_standing(unread.len());
        self.reports.unread = unread.len();
        if !on {
            self.rows.remove_hints(|text| matches!(text, Message::Phrase(p) if HINT_KEYS.contains(&p.key.as_str())));
            self.reports.done.clear();
            return;
        }
        let done: std::collections::BTreeSet<String> =
            list.entries.iter().filter(|e| e.end_unseen()).map(|e| e.number.clone()).collect();
        // A row goes for its own report only: it carries the number beside the title.
        for number in self.reports.done.difference(&done) {
            let its = ("number".to_string(), versekit_core::language::Arg::from(number.as_str()));
            self.rows.remove_hints(
                |text| matches!(text, Message::Phrase(p) if p.key == HINT_KEYS[2] && p.args.contains(&its)),
            );
        }
        for entry in list.entries.iter().filter(|e| e.end_unseen() && !self.reports.done.contains(&e.number)) {
            let text = Phrase::new(HINT_KEYS[2]).with("0", entry.title.clone()).with("number", entry.number.as_str());
            let row = Row::Hint { text: text.into(), contract: None };
            if told.get(&entry.number).is_some_and(|&(_, closed)| closed) {
                self.rows.push_quiet(row, self.settings.rows);
            } else {
                self.rows.push(row, self.settings.rows);
            }
        }
        self.reports.done = done;
        // Only what stands in the list is kept, so the setting stays as small as the list.
        told.retain(|number, _| list.entries.iter().any(|e| &e.number == number));
        for entry in &list.entries {
            // A report opened again is noted as such: its next closing is news.
            if entry.answers > 0 || entry.closed || told.contains_key(&entry.number) {
                told.insert(entry.number.clone(), (entry.answers, entry.closed));
            }
        }
        let now = told_text(&told);
        self.reports.told = Some(told);
        if now != said {
            self.store(keys::REPORTS_TOLD, Value::str(&now));
        }
    }

    /// The line above the tabs while an answer is unread and the player has not taken it away.
    fn report_line(&self) -> Option<String> {
        let on = self.settings.sections.contains(Section::Reports);
        let key = match self.reports.unread {
            0 => return None,
            1 => "ov_meldung_zeile",
            _ => "ov_meldung_zeile_viele",
        };
        (on && !self.reports.line_hidden).then(|| language::t(key))
    }

    /// Keeps the hint row about the telemetry switch of the game in step with the state: while the game runs and its
    /// telemetry does not come for the reason of `game_hint_key`, one hint row stands among the hints; it goes by
    /// itself as soon as the cause is gone (values come, the game ends, the switch is on).
    fn sync_telemetry_hint(
        &mut self,
        link: versekit_core::telemetry::Link,
        switch: versekit_core::telemetry::game_switch::GameSwitch,
        game_runs: bool,
    ) {
        let want = link_hint_key(link, switch, game_runs);
        if want == self.telemetry_hint {
            return;
        }
        if let Some(old) = self.telemetry_hint {
            self.rows.remove_hints(|text| matches!(text, Message::Phrase(p) if p.key == old));
        }
        if let Some(key) = want {
            let row = Row::Hint { text: Phrase::new(key).into(), contract: None };
            // Counted as new once per run and cause: a row that stands again after the values came and went is not.
            if self.telemetry_hint_told.contains(&key) {
                self.rows.push_quiet(row, self.settings.rows);
            } else {
                self.telemetry_hint_told.push(key);
                self.rows.push(row, self.settings.rows);
            }
        }
        self.telemetry_hint = want;
    }

    /// The switch "Game Telemetry" of the game (5.0), read at most every [`GAME_SWITCH_EVERY`]; no switch without a
    /// data folder.
    fn game_switch(&mut self, now: Instant) -> versekit_core::telemetry::game_switch::GameSwitch {
        use versekit_core::telemetry::game_switch::{self, GameSwitch};
        if let Some((at, switch)) = self.game_switch_read
            && now.saturating_duration_since(at) < GAME_SWITCH_EVERY
        {
            return switch;
        }
        let switch = self.paths.as_ref().map_or(GameSwitch::NoSwitch, |paths| game_switch::read(paths, None));
        self.game_switch_read = Some((now, switch));
        switch
    }

    fn info_bar_on(&self) -> bool {
        self.settings.info_bar && !self.closed && (self.vis.game() || self.settings.info_bar_always)
    }

    /// Whether the overlay waits hidden: the game does not run and the player did not ask for the overlay without
    /// it. The self-check (`--probe`) always has it on the screen.
    fn waits_hidden(&self) -> bool {
        !self.vis.game() && !self.settings.overlay_always && self.probe.is_none()
    }

    /// The info bar: shown while its switch is on, with the frame rates and the shard while the game runs and the
    /// scanned material while the scanner is on; a place it was dragged to is stored.
    fn step_info_bar(&mut self, ctx: &egui::Context, pointer: Option<Pointer>) {
        if self.info.set_corner(self.settings.info_bar_corner) {
            // Another corner chosen: the place dragged to on this screen size goes, so the bar moves there.
            let key = versekit_core::info_bar::screen_key(screens_now().0);
            let places = versekit_core::info_bar::Places(
                self.settings.info_bar_places.0.iter().filter(|(k, _)| *k != key).cloned().collect(),
            );
            self.store(versekit_core::info_bar::keys::PLACES, places.value());
            self.settings.info_bar_places = places.clone();
            self.file_settings.info_bar_places = places;
        }
        self.info.set_places(self.settings.info_bar_places.clone());
        let rates = self.rates();
        let shard = shard::current_short(&self.shard, Some(&rates)).filter(|_| self.vis.game());
        // The reading stands in the bar unless the player chose the window above the signature for it.
        let in_bar = self.settings.scanner_window.place == versekit_core::signature_window::Place::InfoBar;
        let text = self.scanner.shown().filter(|_| self.settings.scanner && in_bar);
        let mining = text.map(|text| versekit_ui::info_bar::Mining {
            material: text.material.as_str(),
            known: text.known,
            number: text.number.as_str(),
        });
        let (show, lang) = (self.shown_parts(), language::current());
        let fps = versekit_core::game_rates::fps_part(&rates, show, lang);
        let players = versekit_core::game_rates::players_part(&rates, show, lang);
        let hint = rates.hint(show, lang);
        let transparent = versekit_ui::renderer::draws_transparent();
        let content = versekit_ui::info_bar::View {
            scheme: theme::current(),
            fps: fps.as_deref(),
            players: players.as_deref(),
            shard: shard.as_deref(),
            hint: hint.as_deref(),
            mining,
            opacity: if transparent { self.settings.opacity as f32 / 100.0 } else { 1.0 },
            // The lock of the overlay is the lock of the bar: closed, clicks pass through both.
            movable: !self.settings.click_through,
        };
        let on = self.info_bar_on();
        // The context draws at the overlay's size; the bar's viewport at its own.
        let zoom = self.settings.info_bar_size_percent as f32 / self.settings.size_percent.max(1) as f32;
        self.info.set_zoom(ctx, zoom);
        self.info.set_auto_through(self.settings.auto_through);
        let step = self.info.step(ctx, on, &content, pointer, Some(&mut self.search));
        if let Some(places) = step.store {
            self.store(versekit_core::info_bar::keys::PLACES, places.value());
            self.settings.info_bar_places = places.clone();
            self.file_settings.info_bar_places = places;
        }
    }

    /// The memos over the game: a window of its own for each while they are shown and the overlay is up (the lock of the
    /// overlay is theirs: closed, clicks pass through), kept where the player moved them.
    fn step_sticky(&mut self, ctx: &egui::Context, pointer: Option<Pointer>) {
        let Some(paths) = self.paths.as_ref() else { return };
        let on = self.settings.sticky_shown && !self.closed && !self.waits_hidden();
        let movable = !self.settings.click_through;
        self.sticky.step(ctx, paths, on, movable, self.settings.auto_through, pointer);
    }

    /// The visible part in points of the window as it stands; `None` before it has a size.
    fn visible_points(&self, ppp: f32) -> Option<egui::Rect> {
        let part = self.current.relative_to(self.canvas.x, self.canvas.y);
        (part.w > 0 && part.h > 0 && self.canvas.w > 0).then(|| to_points(part, ppp))
    }
}

/// Two hints one below the other, either alone where the other is missing.
fn join_hints(first: Option<String>, second: Option<String>) -> Option<String> {
    match (first, second) {
        (Some(first), Some(second)) => Some(format!("{first}\n{second}")),
        (first, second) => first.or(second),
    }
}

/// How far the system moved the window: from where the overlay put it (`canvas`) to where it stands
/// (`real`, empty where it cannot be asked), in pixels; `None` without a move. While a place sent `sent`
/// ago may still be on its way ([`PLACE_ARRIVES`]), the window standing elsewhere is not counted: the
/// window system may move it a little later.
fn system_move(real: Rect, canvas: Rect, sent: Option<Duration>) -> Option<(i32, i32)> {
    let offset = (real.x - canvas.x, real.y - canvas.y);
    if real.w <= 0 || offset == (0, 0) || sent.is_some_and(|age| age < PLACE_ARRIVES) {
        return None;
    }
    Some(offset)
}

/// The window place `r` (pixels) as the window system takes it: the outer
/// place and the inner size, in points. The window has no frame, so both
/// are the same rectangle.
fn window_commands(r: Rect, scale: f32) -> [ViewportCommand; 2] {
    let scale = scale.max(0.01);
    [
        ViewportCommand::OuterPosition(egui::pos2(r.x as f32 / scale, r.y as f32 / scale)),
        ViewportCommand::InnerSize(egui::vec2(r.w as f32 / scale, r.h as f32 / scale)),
    ]
}

/// Window pixels to points.
fn to_points(r: Rect, ppp: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(r.x as f32, r.y as f32) / ppp, egui::vec2(r.w as f32, r.h as f32) / ppp)
}

impl eframe::App for OverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.telemetry_pace.lock().unwrap_or_else(std::sync::PoisonError::into_inner).painted(Instant::now());
        self.frame(ui);
    }

    /// Closed by the system (task bar, Alt+F4): the same closing as by the button.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.closing();
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        raw_input.events.append(&mut self.injected);
        // egui lays out in the visible part of the window: tooltips stay inside it.
        let native = raw_input.viewports.get(&raw_input.viewport_id).and_then(|v| v.native_pixels_per_point);
        let ppp = native.map_or_else(|| ctx.pixels_per_point(), |n| n * ctx.zoom_factor());
        if let Some(rect) = self.visible_points(ppp) {
            raw_input.screen_rect = Some(rect);
        }
    }
}

/// The main program next to the overlay: the preview, alone or in the
/// `examples` folder of a build.
fn main_program() -> Option<std::path::PathBuf> {
    let folder = std::env::current_exe().ok()?.parent()?.to_path_buf();
    [folder.join("vorschau.exe"), folder.join("examples").join("vorschau.exe")].into_iter().find(|p| p.is_file())
}

/// What the button "Übersicht öffnen" starts: the `given` program with
/// exactly `given_args` (relative to the overlay's `folder`), otherwise the
/// `preview` with the data folder; `None` when there is neither.
fn main_command(
    given: Option<&std::path::Path>,
    given_args: &[String],
    data: Option<&str>,
    preview: Option<std::path::PathBuf>,
    folder: Option<&std::path::Path>,
) -> Option<(std::path::PathBuf, Vec<String>)> {
    match given {
        Some(program) => {
            let program = match folder {
                Some(folder) if program.is_relative() => folder.join(program),
                _ => program.to_path_buf(),
            };
            Some((program, given_args.to_vec()))
        }
        None => preview.map(|p| (p, data.iter().flat_map(|d| ["--daten".to_string(), d.to_string()]).collect())),
    }
}

/// The line of the trail at the end of the overlay: how many main windows of the run were found, and how many of
/// them took the request to close.
fn closing_line(found: usize, told: usize) -> String {
    format!("Overlay endet: {found} Hauptfenster gefunden, {told} zum Schließen gebeten")
}

/// A `Ui` over `rect` that paints there and keeps the widget ids of `ui`:
/// scroll position, hover and drags stay the same as in a frame without it.
fn sized_child(ui: &mut egui::Ui, rect: egui::Rect) -> egui::Ui {
    let mut sized = ui.new_child(egui::UiBuilder::new().max_rect(rect).scope_id(ui.scope_id()));
    sized.set_clip_rect(rect);
    sized
}

/// The handle of the window: the HWND on Windows, the XID under X11; 0 elsewhere (Wayland, macOS).
fn hwnd_of(window: &impl raw_window_handle::HasWindowHandle) -> isize {
    match window.window_handle().map(|h| h.as_raw()) {
        Ok(raw_window_handle::RawWindowHandle::Win32(h)) => h.hwnd.get(),
        Ok(raw_window_handle::RawWindowHandle::Xlib(h)) => h.window as isize,
        Ok(raw_window_handle::RawWindowHandle::Xcb(h)) => h.window.get() as isize,
        _ => 0,
    }
}

/// Opens the window on the window system [`screen::backend`] chooses. winit takes Wayland wherever it is
/// there; X11 is asked for by name.
#[cfg(all(unix, not(target_os = "macos")))]
fn choose_window_system(options: &mut eframe::NativeOptions) {
    if screen::backend() == screen::Backend::X11 {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11 as _;
            builder.with_x11();
        }));
    }
}

/// Watches the game: running or not every two seconds, the location every
/// ten while it runs. Writes under the same lock as the window.
fn start_game_watch(
    host: Option<Host>,
    forced: Arc<ForcedGame>,
    guard: writeguard::State,
    news: Sender<GameNews>,
    wake: impl Fn() + Send + 'static,
) {
    std::thread::Builder::new()
        .name("spielwache".into())
        .spawn_with_language(move || {
            writeguard::adopt(&guard);
            let paths = host.map(Paths::new);
            let mut last_location = Instant::now() - LOCATION_EVERY;
            loop {
                let age = paths.as_ref().and_then(overlay::log_age);
                let real = overlay::game_running(os::game_process(), age);
                let running = forced.get().unwrap_or(real);
                if news.send(GameNews::Running(real)).is_err() {
                    return;
                }
                if let Some(paths) = &paths
                    && last_location.elapsed() >= LOCATION_EVERY
                {
                    last_location = Instant::now();
                    let phrase = if running {
                        let place = location::place(paths, None);
                        location::overlay_phrase(place.as_ref(), &location::names(paths))
                    } else {
                        None
                    };
                    let _ = news.send(GameNews::Location(phrase));
                    let denied = writeguard::take_denied();
                    if !denied.is_empty() {
                        let _ = news.send(GameNews::Denied(denied));
                    }
                }
                wake();
                std::thread::sleep(GAME_EVERY);
            }
        })
        .expect("game watch thread");
}

/// How often the control file is looked at.
const CONTROL_EVERY: Duration = Duration::from_millis(100);

/// Watches the control file: every new content comes as a request; `wake` brings a frame.
/// A file that is not there (yet, or any more) asks for nothing.
fn start_control_watch(path: String, wake: impl Fn() + Send + 'static) -> Receiver<Control> {
    let (requests, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("steuerung".into())
        .spawn_with_language(move || {
            let mut last: Option<Vec<u8>> = None;
            loop {
                let now = std::fs::read(&path).ok();
                if now != last {
                    if let Some(bytes) = &now {
                        let control = Control::parse(&String::from_utf8_lossy(bytes));
                        if requests.send(control).is_err() {
                            return;
                        }
                        wake();
                    }
                    last = now;
                }
                std::thread::sleep(CONTROL_EVERY);
            }
        })
        .expect("control watch thread");
    receiver
}

/// What the overlay is put together from at its start.
struct Parts {
    hwnd: isize,
    paths: Option<Paths>,
    files: Option<files::Files>,
    args: Args,
    file_settings: Settings,
    game_real: bool,
    forced_game: Arc<ForcedGame>,
    news: Receiver<News>,
    asks: Option<Sender<Ask>>,
    game_news: Receiver<GameNews>,
    hotkey: Arc<Mutex<Option<Hotkey>>>,
    hotkey_presses: Receiver<()>,
    refinery: crate::refinery::RefineryKey,
    picture: crate::picture::PictureKey,
    search_hotkey: Arc<Mutex<Option<Hotkey>>>,
    search_presses: Receiver<()>,
    main_hotkey: Arc<Mutex<Option<Hotkey>>>,
    main_presses: Receiver<()>,
    scanner_hotkey: Arc<Mutex<Option<Hotkey>>>,
    scanner_presses: Receiver<()>,
    clear_hotkey: Arc<Mutex<Option<Hotkey>>>,
    clear_presses: Receiver<()>,
    learn_hotkey: Arc<Mutex<Option<Hotkey>>>,
    learn_presses: Receiver<()>,
    sticky_hotkey: Arc<Mutex<Option<Hotkey>>>,
    sticky_presses: Receiver<()>,
    blueprint: crate::blueprint::BlueprintKey,
    stock_own: crate::stock_keys::StockKey,
    stock_unit: crate::stock_keys::StockKey,
    control: Option<Receiver<Control>>,
    start: Rect,
    /// A size or place was remembered: the first frame does not measure a default size.
    remembered: bool,
    place_known: bool,
    scale: f32,
    points: i64,
    settings_told: Arc<AtomicBool>,
    overview_asked: Arc<AtomicBool>,
    frame_asked: Arc<AtomicBool>,
    /// Where the demand the main window hands over lands.
    demand: Arc<Mutex<Vec<Material>>>,
    /// Where the bank the main window hands over lands.
    bank: Arc<Mutex<versekit_core::basetool::bank::Handed>>,
    /// Where what the Basetool waits for lands.
    notice: Arc<Mutex<Option<&'static str>>>,
    /// The channels for the interface of the Stream Deck; none in a test.
    deck: Option<crate::streamdeck_host::DeckParts>,
}

/// Is the main window `hwnd` shown and the window in front?
#[cfg(windows)]
fn main_in_front(hwnd: isize) -> bool {
    window_signal::is_shown(hwnd) && crate::win::in_front(hwnd)
}

/// Elsewhere the front cannot be told: the key shows the window.
#[cfg(not(windows))]
fn main_in_front(_hwnd: isize) -> bool {
    false
}

/// The main window as the key shows it: closed, open behind another window, or open in front.
pub(crate) fn main_window_of(found: Option<isize>) -> versekit_core::streamdeck::MainWindow {
    let shown = found.is_some_and(window_signal::is_shown);
    versekit_core::streamdeck::MainWindow::of(shown, shown && found.is_some_and(main_in_front))
}

/// The overlay lines of a bank handed over (see [`OverlayApp::bank_lines`]).
fn bank_lines_of(handed: &versekit_core::basetool::bank::Handed, balances: bool) -> Vec<(String, bool)> {
    let mut lines: Vec<(String, bool)> = handed
        .accounts
        .iter()
        .filter(|_| balances)
        .map(|(_, name, balance)| {
            let shown = if versekit_core::streamer::active() {
                versekit_core::streamer::placeholder()
            } else {
                versekit_core::formats::money(language::current(), *balance as f64)
            };
            (language::tf("ov_bank_konto", &[("0", Arg::from(name.as_str())), ("1", Arg::from(shown))]), false)
        })
        .collect();
    match handed.queue {
        Some(waiting) if waiting > 0 => {
            lines.push((language::tf("ov_bank_warteschlange", &[("0", Arg::Int(waiting))]), true));
        }
        _ if handed.pending > 0 => {
            lines.push((language::tf("ov_bank_offen", &[("0", Arg::Int(handed.pending))]), false));
        }
        _ => {}
    }
    lines
}

impl OverlayApp {
    /// "Die Einheit sucht: …" for the ores behind the signature shown now, when the unit wants one of them.
    fn demand_line(&self) -> Option<String> {
        let wanted = self.demand.lock().unwrap_or_else(|e| e.into_inner());
        Some(demand::overlay_line(&demand::matching_in(&wanted, self.scanner.names()))).filter(|l| !l.is_empty())
    }

    /// The line of the Executive Hangar at `wall` (Unix seconds), when the player switched it on.
    fn hangar_line(&self, wall: f64) -> Option<contested::OverlayLine> {
        self.settings.hangar_timer.then(|| contested::overlay_line(self.hangar_start, wall))
    }

    fn new(p: Parts) -> OverlayApp {
        let sample = p.paths.is_none();
        // The scanner and the frame rates read the screen only on real data and never in the self-check.
        let reads_screen = p.args.probe.is_none() && (p.args.real || p.args.data.is_some());
        let scanner = Scanner::new(p.paths.as_ref(), reads_screen);
        let fps = crate::fps::FpsLine::new(reads_screen);
        // The self-check and the preview never ask the RSI website.
        let search = match &p.paths {
            Some(paths) if p.args.probe.is_none() => HandleSearch::with_files(paths),
            Some(paths) => HandleSearch::with_net(paths, None),
            None => HandleSearch::empty(),
        };
        let mut settings = p.file_settings.clone();
        apply_overrides(&mut settings, &p.args);
        let start = p.start;
        // The self-check never starts the launcher or the game: its start goes to a recorder.
        let spawn_log = p.args.probe.is_some().then(|| Arc::new(game_start::Recorder::default()));
        let spawner: Arc<dyn Spawner> = match &spawn_log {
            Some(recorder) => recorder.clone(),
            None => Arc::new(game_start::System),
        };
        let (launch_tx, launch_rx) = mpsc::channel();
        let mut vis = Visibility::new(settings.mode, p.forced_game.get().unwrap_or(p.game_real));
        // Folded or opened by hand at the last run, as 4.12 keeps it; the self-check starts from the game alone.
        if p.args.probe.is_none()
            && let Some(folded) = p.paths.as_ref().and_then(folded_by_hand)
        {
            vis.restore(folded);
        }
        let (deck_orders_tx, deck_orders) = mpsc::channel();
        OverlayApp {
            hwnd: p.hwnd,
            paths: p.paths,
            settings: settings.clone(),
            file_settings: p.file_settings,
            forced_game: p.forced_game.clone(),
            game_real: p.game_real,
            control: p.control,
            control_path: p.args.control.clone(),
            control_taken: None,
            files: p.files,
            inline_read: Instant::now(),
            inline_writes: 0,
            search_reload_due: false,
            scanner_line_until: 0.0,
            demand: p.demand,
            bank: p.bank,
            notice: p.notice,
            notice_hint: None,
            notice_told: Vec::new(),
            bank_round: None,
            reports: Reports::default(),
            main_alive: || window_signal::find(Role::Main).is_some(),
            main_looked: None,
            update: p.args.update.clone(),
            update_days: None,
            counter: p.args.counter.clone(),
            zone_note: None,
            args: p.args,
            vis,
            rows: if sample { OverlayApp::sample_rows() } else { Rows::default() },
            contracts: Vec::new(),
            waiting: Vec::new(),
            notices: Vec::new(),
            scan_notices: crate::notice::Notices::default(),
            refinery_grabbed: Arc::new(AtomicBool::new(false)),
            refinery_hint: None,
            away_hints: Vec::new(),
            away_asked: None,
            game_in_front: versekit_core::screen_grab::foreground_is_game,
            game_area: versekit_core::screen_grab::game_rect,
            #[cfg(test)]
            played: Vec::new(),
            #[cfg(test)]
            warning_opens: 0,
            #[cfg(windows)]
            tray: None,
            #[cfg(windows)]
            tray_log: None,
            opened: Vec::new(),
            status: if sample {
                Phrase::new("ov_status").with("0", 3).with("1", "21:14:05").into()
            } else {
                Phrase::new("ov_starte").into()
            },
            location: None,
            news: p.news,
            asks: p.asks,
            game_news: p.game_news,
            hotkey: p.hotkey,
            hotkey_presses: p.hotkey_presses,
            refinery: p.refinery,
            picture: p.picture,
            search_hotkey: p.search_hotkey,
            search_presses: p.search_presses,
            main_hotkey: p.main_hotkey,
            main_presses: p.main_presses,
            scanner_hotkey: p.scanner_hotkey,
            scanner_presses: p.scanner_presses,
            clear_hotkey: p.clear_hotkey,
            clear_presses: p.clear_presses,
            learn_hotkey: p.learn_hotkey,
            learn_presses: p.learn_presses,
            sticky_hotkey: p.sticky_hotkey,
            sticky_presses: p.sticky_presses,
            blueprint: p.blueprint,
            stock_own: p.stock_own,
            stock_unit: p.stock_unit,
            scmdb: versekit_core::scmdb_bridge::Bridge::new(),
            started: Instant::now(),
            current: start,
            last_open: start,
            canvas: start,
            window_to: None,
            place_sent: None,
            #[cfg(all(unix, not(target_os = "macos")))]
            region_refused_told: false,
            #[cfg(not(windows))]
            os_hidden: false,
            region: None,
            region_rounding: 0,
            painted: Rect::default(),
            shrink_at: None,
            placed_for: None,
            open_counted: false,
            drag: None,
            passing: false,
            was_locked: false,
            last_topmost: Instant::now(),
            place_changed: None,
            place_known: p.place_known,
            default_pending: !p.remembered,
            min_width: 300.0,
            strip: egui::vec2(180.0, STRIP_HEIGHT),
            lock: None,
            drawn: Vec::new(),
            visible_rows: 0,
            grow: 0,
            contract_texts: Vec::new(),
            hide_buttons: Vec::new(),
            hidden_note: None,
            earned: EarnedToday::default(),
            deck_numbers: DeckNumbers::default(),
            game_switch_read: None,
            telemetry_hint: None,
            telemetry_hint_told: Vec::new(),
            refinery_jobs: Vec::new(),
            refinery_read: None,
            workbench_jobs: Vec::new(),
            workbench_read: None,
            unhide_button: None,
            launcher: false,
            game_programs_checked: false,
            spawner,
            spawn_log,
            launch_tx,
            launch_rx,
            scale: p.scale,
            points: p.points,
            title_lang: language::current(),
            denied: Vec::new(),
            archive_read: None,
            probe: None,
            was_waiting: false,
            laid_out: false,
            channel: versekit_ui::channel_switch::ChannelSwitch::looking_by_hand(cfg!(test)),
            channel_offered: None,
            channel_buttons: Vec::new(),
            buttons: Vec::new(),
            in_menu: Vec::new(),
            more: None,
            title_end: 0.0,
            hint: None,
            hint_rect: None,
            extras: Vec::new(),
            extras_kept: false,
            scanner,
            shard: Joins::default(),
            ship: None,
            weapons: Vec::new(),
            info: info_window::InfoWindow::new(settings.info_bar_places.clone()),
            sticky: memo_window::MemoWindows::new(),
            hint_window: hint_window::HintWindow::new(),
            pane_windows: Vec::new(),
            telemetry: None,
            telemetry_allowed: Arc::new(AtomicBool::new(false)),
            telemetry_pace: Arc::default(),
            telemetry_told: None,
            balance_held: None,
            telemetry_rates: Rates::default(),
            rates_trail: None,
            seat_watch: Default::default(),
            work_watch: Default::default(),
            first_page: Default::default(),
            seat_preset_taken: false,
            health_fall: Default::default(),
            hunger_fall: Default::default(),
            thirst_fall: Default::default(),
            helmet: Default::default(),
            helmet_warned: false,
            search,
            fps,
            hangar_start: None,
            launched: None,
            quit_asked: false,
            ended_by_program: false,
            ended_by_player: false,
            closed: false,
            main_child: None,
            learn_child: None,
            started_main: None,
            pending_page: None,
            pending_key: None,
            front_wanted: None,
            open_written: None,
            deck: None,
            deck_parts: p.deck,
            deck_snapshot: Arc::default(),
            deck_orders,
            deck_orders_tx,
            deck_plugin_waiting: None,
            settings_told: p.settings_told,
            overview_asked: p.overview_asked,
            frame_asked: p.frame_asked,
            pointer_override: None,
            window_override: None,
            system_places: os::window_manager_places(),
            injected: Vec::new(),
            nudged: Vec::new(),
        }
    }
}

/// Whether the player left the overlay folded (`true`) or opened (`false`) by hand; `None` when it follows the game.
fn folded_by_hand(paths: &Paths) -> Option<bool> {
    paths.settings().into_iter().find(|(k, _)| k == keys::FOLDED).and_then(|(_, v)| match v {
        Value::Bool(folded) => Some(folded),
        _ => None,
    })
}

/// The window of the overlay before size and place are set: title, the class every window of the program carries
/// (the desktop entry on Linux is matched against it, so the overlay groups with the main window), no frame,
/// transparent, always on top, in the taskbar with the icon of the program.
fn base_viewport() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title(language::window_title(&language::t("ov_fenstertitel")))
        .with_icon(versekit_ui::window_look::program_icon())
        .with_app_id(versekit_core::paths::WM_CLASS)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top()
        .with_active(false)
        .with_taskbar(true)
}

/// Streamer mode follows the setting of the main window, which switches it: when it turns on, what
/// the program knows about the person at the machine (home, folders, accounts) is learned.
fn follow_streamer_mode(paths: &Paths) {
    let on = versekit_core::streamer::load(paths);
    if on != versekit_core::streamer::active() {
        versekit_core::streamer::set_active(on);
        if on {
            versekit_core::streamer::learn_paths(paths);
        }
    }
}

pub fn run(args: Args, paths: Option<Paths>, points: i64) -> eframe::Result {
    if let Some(paths) = &paths {
        follow_streamer_mode(paths);
    }
    let scale = screen::system_scale();
    let file_settings = paths.as_ref().map(Settings::read).unwrap_or_default();
    let mut settings = file_settings.clone();
    apply_overrides(&mut settings, &args);
    let remembered = match &args.place {
        Some(text) => overlay::parse_geometry(text).map(|(w, h, place)| Remembered { w, h, place }),
        None => paths.as_ref().and_then(overlay::load_remembered),
    };
    let size_percent = settings.size_percent;
    let start = start_rect(remembered, estimated_default(points, size_percent, scale), settings.layout.bar, scale);
    let game_real = overlay::game_running(os::game_process(), paths.as_ref().and_then(overlay::log_age));
    let forced_game = Arc::new(ForcedGame::new(args.game.then_some(true)));

    let viewport = base_viewport()
        .with_inner_size([start.w as f32 / scale, start.h as f32 / scale])
        .with_position([start.x as f32 / scale, start.y as f32 / scale]);
    #[cfg_attr(target_os = "macos", allow(unused_mut))]
    let mut options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, ..Default::default() };
    // OpenGL drops the alpha of the window on Windows (see `win`).
    #[cfg(windows)]
    {
        options.renderer = crate::win::RENDERER;
        options.wgpu_options = crate::win::wgpu_options();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    choose_window_system(&mut options);
    // The self-check runs where nobody could close a message box.
    versekit_ui::renderer::keep_quiet(args.probe.is_some());
    if args.counter.as_deref() == Some("ohne_dcomp") {
        let composed = versekit_ui::renderer::Stage::ALL.into_iter().filter(|s| s.transparent()).collect::<Vec<_>>();
        versekit_ui::renderer::refuse_for_check(&composed);
    }

    versekit_ui::renderer::run_native(
        "versekit-overlay",
        options,
        versekit_ui::renderer::Look::Transparent,
        Box::new(move |cc| {
            versekit_ui::install(&cc.egui_ctx);
            let _ = crate::CONTEXT.set(cc.egui_ctx.clone());
            versekit_ui::apply(&cc.egui_ctx, theme::current());
            versekit_ui::apply_motion(&cc.egui_ctx, versekit_core::motion::reduced());
            versekit_ui::apply_window_size(&cc.egui_ctx, points, size_percent);
            cc.egui_ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
            let hwnd = hwnd_of(cc);
            #[cfg(windows)]
            crate::win::spoil_border_request(args.counter.as_deref() == Some("rand_abgelehnt"));
            #[cfg(windows)]
            let guard_ok = hwnd != 0
                && crate::win::install(
                    hwnd,
                    args.counter.as_deref() != Some("fokus"),
                    args.counter.as_deref() == Some("rahmen"),
                    args.counter.as_deref() != Some("eckig"),
                );
            // Under X11 the window never takes the keyboard (counter check: it is left as winit makes it).
            #[cfg(all(unix, not(target_os = "macos")))]
            let guard_ok = args.counter.as_deref() != Some("fokus") && x11::install(hwnd);
            #[cfg(target_os = "macos")]
            let guard_ok = false;
            #[cfg(windows)]
            os::set_rect(hwnd, start);
            // The main window finds the overlay and says when it changed the
            // settings; a second start asks it for the main window.
            let settings_told = Arc::new(AtomicBool::new(false));
            let overview_asked = Arc::new(AtomicBool::new(false));
            let frame_asked = Arc::new(AtomicBool::new(false));
            let (told, asked, framed, ctx) =
                (settings_told.clone(), overview_asked.clone(), frame_asked.clone(), cc.egui_ctx.clone());
            window_signal::serve(hwnd, Role::Overlay, move |signal| {
                let flag = match signal {
                    Signal::Settings => &told,
                    Signal::Overview => &asked,
                    Signal::ShowFrame => &framed,
                    // The pages are for the main window; the overlay has none.
                    Signal::Close
                    | Signal::Show
                    | Signal::OpenGeneral
                    | Signal::OpenTranslation
                    | Signal::OpenAbout
                    | Signal::OpenMining
                    | Signal::OpenStockScan
                    | Signal::OpenBank
                    | Signal::OpenSignature
                    | Signal::OpenReports
                    | Signal::DemandWanted => return,
                };
                flag.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            });
            // The demand of the unit comes from the main window, in memory only; a main window that runs already is
            // asked for it, one that starts later hands it over by itself.
            let demand: Arc<Mutex<Vec<Material>>> = Arc::new(Mutex::new(Vec::new()));
            let bank: Arc<Mutex<versekit_core::basetool::bank::Handed>> = Arc::default();
            let notice: Arc<Mutex<Option<&'static str>>> = Arc::default();
            let (handed, bank_handed, ctx) = (demand.clone(), bank.clone(), cc.egui_ctx.clone());
            let notice_handed = notice.clone();
            window_signal::on_data(move |kind, bytes| {
                match kind {
                    window_signal::DataKind::Demand => {
                        *handed.lock().unwrap_or_else(|e| e.into_inner()) = demand::taken_over(&bytes);
                    }
                    window_signal::DataKind::Bank => {
                        *bank_handed.lock().unwrap_or_else(|e| e.into_inner()) =
                            versekit_core::basetool::bank::taken_over(&bytes);
                    }
                    window_signal::DataKind::Notice => {
                        *notice_handed.lock().unwrap_or_else(|e| e.into_inner()) =
                            versekit_core::basetool::waiting::taken_over(&bytes);
                    }
                    // Pages are for the main window.
                    window_signal::DataKind::Page => return,
                }
                ctx.request_repaint();
            });
            window_signal::send_to(Role::Main, Signal::DemandWanted);
            let (news_tx, news_rx) = mpsc::channel();
            let texts_news = news_tx.clone();
            let stock_news = news_tx.clone();
            let (game_tx, game_rx) = mpsc::channel();
            let (hotkey_tx, hotkey_rx) = mpsc::channel();
            let deck_overlay = hotkey_tx.clone();
            let hotkey = Arc::new(Mutex::new(settings.hotkey));
            let place_known =
                paths.as_ref().is_some_and(|p| std::path::Path::new(&p.app_file(overlay::GEOMETRY_FILE)).exists());
            // The other threads write under the same lock as this one.
            let guard = writeguard::state();
            // The files of the overlay on a `Paths` of their own, in their own thread.
            if args.probe.is_some() {
                files::set_slow(args.slow.unwrap_or(0));
            }
            let own_files = if args.real && args.data.is_none() {
                Some(Paths::new(Host::current()))
            } else {
                args.data.as_deref().and_then(|root| Paths::for_copy(Host::current(), root))
            };
            let files = own_files.map(|own| {
                let ctx = cc.egui_ctx.clone();
                files::start(own, guard.clone(), move || ctx.request_repaint())
            });
            let mut asks = None;
            if let Some(paths) = &paths {
                let (asks_tx, asks_rx) = mpsc::channel();
                let ctx = cc.egui_ctx.clone();
                let start = watcher::Start {
                    host: paths.host.clone(),
                    version: versekit_core::edition::VERSION,
                    guard: guard.clone(),
                    counter_write: args.counter.as_deref() == Some("schreiben"),
                    archive: args.archive.clone(),
                    counter_archive: args.counter.as_deref() == Some("archiv"),
                    // The self-check cannot wait twenty seconds for the way to start the game.
                    starter_every: if args.probe.is_some() { Duration::from_secs(1) } else { watcher::STARTER_EVERY },
                };
                watcher::start(start, news_tx, asks_rx, move || ctx.request_repaint());
                asks = Some(asks_tx);
            }
            if args.probe.is_none() {
                // The signatures of the game data for the scanner, read when the game archive changed.
                if let Some(paths) = &paths {
                    let archive = args.archive.as_deref();
                    watcher::keep_signatures(watcher::thread_paths(paths, archive), guard.clone());
                    // The game's texts are kept here, not in the main window: the overlay runs the whole session.
                    let ctx = cc.egui_ctx.clone();
                    let texts = watcher::thread_paths(paths, archive);
                    watcher::keep_texts(texts, guard.clone(), texts_news, move || ctx.request_repaint());
                    // The live game build and the goods list, for every list fetched in the session.
                    let ctx = cc.egui_ctx.clone();
                    let stock = watcher::thread_paths(paths, archive);
                    watcher::keep_stock(stock, guard.clone(), stock_news, move || ctx.request_repaint());
                }
                let ctx = cc.egui_ctx.clone();
                let host = paths.as_ref().map(|p| p.host.clone());
                start_game_watch(host, forced_game.clone(), guard, game_tx, move || ctx.request_repaint());
            }
            // The live switches are watched only when asked for, and in a thread of their own.
            let control_rx = args.control.clone().map(|path| {
                let ctx = cc.egui_ctx.clone();
                start_control_watch(path, move || ctx.request_repaint())
            });
            // What the settings make of the hotkeys; the start trail says what came of them, as in 4.12.
            let hotkey_choice = paths.as_ref().map(overlay::HotkeyChoice::read);
            let scan_choice = paths.as_ref().map(overlay::HotkeyChoice::read_scan);
            let (scan_tx, scan_rx) = mpsc::channel();
            let deck_refinery = scan_tx.clone();
            let refinery = crate::refinery::RefineryKey::new(settings.scan_hotkey, scan_rx);
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut scan_registered: Result<(), String> = Err("kein System, das es kann".into());
            // The refinery scan reads only where the screen can be read (Windows with its text recognition, Linux
            // on X11 with the own one).
            #[cfg(windows)]
            if args.probe.is_none() && versekit_core::refinery_scan::screen::supported() {
                let ctx = cc.egui_ctx.clone();
                scan_registered =
                    crate::win::start_hotkeys(refinery.hotkey.clone(), scan_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() && versekit_core::refinery_scan::screen::supported() {
                let ctx = cc.egui_ctx.clone();
                scan_registered = hotkey_x11::start(refinery.hotkey.clone(), scan_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(scan_tx);
            #[cfg(windows)]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                // A refused registration is not shown at the start, as in 4.12; the start trail says it.
                registered = crate::win::start_hotkeys(hotkey.clone(), hotkey_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                // Without an X server there is no grab; what became of one shows in the rows.
                registered = hotkey_x11::start(hotkey.clone(), hotkey_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(hotkey_tx);
            // The hotkey of the handle search, the same way as the one of the overlay.
            let search_hotkey = Arc::new(Mutex::new(settings.search_hotkey));
            let (search_tx, search_rx) = mpsc::channel();
            let deck_search = search_tx.clone();
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut search_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                search_registered =
                    crate::win::start_hotkeys(search_hotkey.clone(), search_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                search_registered = hotkey_x11::start(search_hotkey.clone(), search_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(search_tx);
            // The hotkey of the picture of the game grabs the screen: only where that works, as the refinery scan.
            let (picture_tx, picture_rx) = mpsc::channel();
            let deck_picture = picture_tx.clone();
            let picture = crate::picture::PictureKey::new(settings.picture_hotkey, picture_rx);
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut picture_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                picture_registered =
                    crate::win::start_hotkeys(picture.hotkey.clone(), picture_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                picture_registered =
                    hotkey_x11::start(picture.hotkey.clone(), picture_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(picture_tx);
            // The hotkey of the main window, the same way as the one of the handle search.
            let main_hotkey = Arc::new(Mutex::new(settings.main_hotkey));
            let (main_tx, main_rx) = mpsc::channel();
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut main_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                main_registered =
                    crate::win::start_hotkeys(main_hotkey.clone(), main_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                main_registered = hotkey_x11::start(main_hotkey.clone(), main_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(main_tx);
            // The hotkey of the signature scanner: only where the screen can be read (Windows, X11).
            let scanner_hotkey = Arc::new(Mutex::new(settings.scanner_hotkey));
            let (scanner_tx, scanner_rx) = mpsc::channel();
            // The key of the Stream Deck takes the way of the hotkey (`toggle_scanner_by_key`).
            let deck_scanner = scanner_tx.clone();
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut scanner_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                scanner_registered =
                    crate::win::start_hotkeys(scanner_hotkey.clone(), scanner_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                scanner_registered =
                    hotkey_x11::start(scanner_hotkey.clone(), scanner_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(scanner_tx);
            // The hotkey that clears the overlay: wherever the system lets keys be read (Windows, X11).
            let clear_hotkey = Arc::new(Mutex::new(settings.clear_hotkey));
            let (clear_tx, clear_rx) = mpsc::channel();
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut clear_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                clear_registered =
                    crate::win::start_hotkeys(clear_hotkey.clone(), clear_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                clear_registered = hotkey_x11::start(clear_hotkey.clone(), clear_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(clear_tx);
            // The hotkey of the teaching of the scanner: only where the screen can be read (Windows, X11).
            let learn_hotkey = Arc::new(Mutex::new(settings.learn_hotkey));
            let (learn_tx, learn_rx) = mpsc::channel();
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut learn_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                learn_registered =
                    crate::win::start_hotkeys(learn_hotkey.clone(), learn_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                learn_registered = hotkey_x11::start(learn_hotkey.clone(), learn_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(learn_tx);
            // The hotkey of the memos over the game: they are windows of the overlay, so wherever it runs.
            let sticky_hotkey = Arc::new(Mutex::new(settings.sticky_hotkey));
            let (sticky_tx, sticky_rx) = mpsc::channel();
            #[cfg_attr(target_os = "macos", allow(unused_mut))]
            let mut sticky_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                sticky_registered =
                    crate::win::start_hotkeys(sticky_hotkey.clone(), sticky_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if args.probe.is_none() {
                let ctx = cc.egui_ctx.clone();
                sticky_registered = hotkey_x11::start(sticky_hotkey.clone(), sticky_tx, move || ctx.request_repaint())
                    .then_some(())
                    .ok_or_else(|| "kein X-Server".to_string());
            }
            #[cfg(target_os = "macos")]
            drop(sticky_tx);
            // The hotkey of the blueprint scan reads letters with the recognition of Windows: only there.
            let (blueprint_tx, blueprint_rx) = mpsc::channel();
            let deck_blueprint = blueprint_tx.clone();
            let blueprint = crate::blueprint::BlueprintKey::new(settings.blueprint_hotkey, blueprint_rx);
            #[cfg_attr(not(windows), allow(unused_mut))]
            let mut blueprint_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                blueprint_registered =
                    crate::win::start_hotkeys(blueprint.hotkey.clone(), blueprint_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(not(windows))]
            drop(blueprint_tx);
            // The hotkeys of the stock scan read the card with the recognition of Windows too: only there.
            let (stock_own_tx, stock_own_rx) = mpsc::channel();
            let (stock_unit_tx, stock_unit_rx) = mpsc::channel();
            let wake = cc.egui_ctx.clone();
            let deck_parts = crate::streamdeck_host::DeckParts {
                senders: crate::streamdeck_host::Senders {
                    overlay: deck_overlay,
                    refinery: deck_refinery,
                    picture: deck_picture,
                    search: deck_search,
                    blueprint: deck_blueprint,
                    stock: stock_own_tx.clone(),
                    unit_stock: stock_unit_tx.clone(),
                    mining_scanner: deck_scanner,
                },
                wake: Arc::new(move || wake.request_repaint()),
            };
            let stock_own = crate::stock_keys::StockKey::new(settings.stock_hotkey, stock_own_rx);
            let stock_unit = crate::stock_keys::StockKey::new(settings.unit_stock_hotkey, stock_unit_rx);
            #[cfg_attr(not(windows), allow(unused_mut))]
            let mut stock_own_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg_attr(not(windows), allow(unused_mut))]
            let mut stock_unit_registered: Result<(), String> = Err("kein System, das es kann".into());
            #[cfg(windows)]
            if args.probe.is_none() && versekit_core::screen_grab::supported() {
                let ctx = cc.egui_ctx.clone();
                stock_own_registered =
                    crate::win::start_hotkeys(stock_own.hotkey.clone(), stock_own_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
                let ctx = cc.egui_ctx.clone();
                stock_unit_registered =
                    crate::win::start_hotkeys(stock_unit.hotkey.clone(), stock_unit_tx, move || ctx.request_repaint())
                        .then_some(())
                        .ok_or_else(|| "Windows nimmt die Tastatur nicht an".to_string());
            }
            #[cfg(not(windows))]
            drop((stock_own_tx, stock_unit_tx));
            if args.probe.is_none()
                && let Some(choice) = &hotkey_choice
            {
                let scan = scan_choice
                    .as_ref()
                    .filter(|_| versekit_core::refinery_scan::screen::supported())
                    .map(|scan| (scan, scan_registered));
                for line in overlay::hotkey_trail(choice, registered, scan) {
                    versekit_core::trail::step(&line);
                }
                if let Some(paths) = &paths {
                    let search = overlay::HotkeyChoice::read_search(paths);
                    versekit_core::trail::step(&overlay::search_hotkey_trail(&search, search_registered));
                    if versekit_core::screen_grab::supported() {
                        let picture = overlay::HotkeyChoice::read_picture(paths);
                        versekit_core::trail::step(&overlay::picture_hotkey_trail(&picture, picture_registered));
                    }
                    let main = overlay::HotkeyChoice::read_main(paths);
                    versekit_core::trail::step(&overlay::main_hotkey_trail(&main, main_registered));
                    let scanner = overlay::HotkeyChoice::read_scanner(paths);
                    versekit_core::trail::step(&overlay::scanner_hotkey_trail(&scanner, scanner_registered));
                    let clear = overlay::HotkeyChoice::read_clear(paths);
                    versekit_core::trail::step(&overlay::clear_hotkey_trail(&clear, clear_registered));
                    let learn = overlay::HotkeyChoice::read_learn(paths);
                    versekit_core::trail::step(&overlay::learn_hotkey_trail(&learn, learn_registered));
                    let sticky = overlay::HotkeyChoice::read_sticky(paths);
                    versekit_core::trail::step(&overlay::sticky_hotkey_trail(&sticky, sticky_registered));
                    if cfg!(windows) {
                        let blueprint = overlay::HotkeyChoice::read_blueprint(paths);
                        versekit_core::trail::step(&overlay::blueprint_hotkey_trail(&blueprint, blueprint_registered));
                        let own = overlay::HotkeyChoice::read_stock(paths);
                        versekit_core::trail::step(&overlay::stock_hotkey_trail(&own, stock_own_registered));
                        let unit = overlay::HotkeyChoice::read_unit_stock(paths);
                        versekit_core::trail::step(&overlay::unit_stock_hotkey_trail(&unit, stock_unit_registered));
                    }
                }
            }
            let mut app = OverlayApp::new(Parts {
                hwnd,
                paths,
                files,
                args: args.clone(),
                file_settings,
                game_real,
                forced_game,
                news: news_rx,
                asks,
                game_news: game_rx,
                hotkey,
                hotkey_presses: hotkey_rx,
                refinery,
                picture,
                search_hotkey,
                search_presses: search_rx,
                main_hotkey,
                main_presses: main_rx,
                scanner_hotkey,
                scanner_presses: scanner_rx,
                clear_hotkey,
                clear_presses: clear_rx,
                learn_hotkey,
                learn_presses: learn_rx,
                sticky_hotkey,
                sticky_presses: sticky_rx,
                blueprint,
                stock_own,
                stock_unit,
                control: control_rx,
                start,
                remembered: remembered.is_some(),
                place_known,
                scale,
                points,
                settings_told,
                overview_asked,
                frame_asked,
                demand,
                bank,
                notice,
                deck: Some(deck_parts),
            });
            #[cfg(windows)]
            if let Some(file) = &args.probe {
                app.probe = Some(crate::probe::Probe::new(
                    file.clone(),
                    guard_ok,
                    remembered,
                    scale,
                    args.counter.clone(),
                    args.slow.is_some(),
                ));
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            if let Some(file) = &args.probe {
                app.probe = Some(crate::probe_x11::Probe::new(file.clone(), guard_ok, args.counter.clone()));
            }
            // Without an X11 window (Wayland) the overlay is neither placed nor kept on top: said once.
            #[cfg(all(unix, not(target_os = "macos")))]
            if hwnd == 0 {
                let hint = Row::Hint { text: Phrase::new("ov_wayland_eingeschraenkt").into(), contract: None };
                app.rows.push(hint, app.settings.rows);
            }
            // A combination the settings hold but 4.12 would not take is said once; the hotkey is off then.
            if let Some(overlay::HotkeyChoice::Wrong(text)) = &hotkey_choice {
                let hint = Row::Hint {
                    text: Phrase::new("ov_hotkey_ungueltig").with("0", text.as_str()).into(),
                    contract: None,
                };
                app.rows.push(hint, app.settings.rows);
            }
            // The bridge to scmdb.net, only when switched on.
            app.apply_scmdb();
            let _ = (guard_ok, &mut app);
            Ok(Box::new(app))
        }),
    )
}

/// The text key of the hint about the telemetry switch of the game, only while the game runs: with the switch off, or
/// with the Game.log saying the game started no service (not "no connection"). `None` says nothing.
fn game_hint_key(game_runs: bool, switch: versekit_core::telemetry::game_switch::GameSwitch) -> Option<&'static str> {
    if !game_runs {
        None
    } else if switch.blocks() {
        Some("tm_status_spiel_aus_hinweis")
    } else if switch.no_service() {
        Some("tm_status_dienst_aus_hinweis")
    } else {
        None
    }
}

/// The text key of the hint for the reason no telemetry comes, only while the game runs. Switched off in VerseKit
/// itself (`Off`) and reading say nothing.
fn link_hint_key(
    link: versekit_core::telemetry::Link,
    switch: versekit_core::telemetry::game_switch::GameSwitch,
    game_runs: bool,
) -> Option<&'static str> {
    use versekit_core::telemetry::Link;
    match link {
        Link::Waiting => game_hint_key(game_runs, switch),
        Link::NoPassphrase => game_runs.then_some("tm_status_kennwort_fehlt_hinweis"),
        Link::WrongPassphrase => game_runs.then_some("tm_status_kennwort_falsch_hinweis"),
        Link::Locked => game_runs.then_some("tm_status_gesperrt_hinweis"),
        Link::NoPassphraseYet => game_runs.then_some("tm_status_kennwort_noch_keins_hinweis"),
        Link::Off | Link::Reading => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An unread answer to an own report: one row among the hints, told once also across starts, counted until it is
    /// read, the line above the tabs until it is read or crossed out. A report that is done says so once. With the
    /// switch off there is nothing, and the text of the list never stands in the overlay.
    #[test]
    fn an_unread_answer_stands_in_the_overlay_until_it_is_read() {
        use versekit_core::my_reports::{Entry, List};
        let root = scratch("meldungen");
        let data = root.join("data");
        std::fs::create_dir_all(&data).expect("folder");
        let (root, data) = (root.to_string_lossy().into_owned(), data.to_string_lossy().into_owned());
        let vars = [(versekit_core::envvars::ENV_HOME, data.as_str()), ("HOME", root.as_str())];
        let host = Host::new(versekit_core::pypath::Flavor::native(), &vars, &root).with_drives(&[]);
        let target = versekit_core::report_send::Target::from_host(&host);
        let entry = |number: &str, title: &str, answers: u64, seen: u64, closed: bool| Entry {
            number: number.into(),
            secret: "s".into(),
            title: title.into(),
            text: "Wortlaut".into(),
            sent: true,
            answers,
            seen,
            closed,
            ..Entry::default()
        };
        let write = |entries: Vec<Entry>| {
            let paths = Paths::new(host.clone());
            let mut list = List::load(&paths, &target).expect("list");
            list.entries = entries;
            list.save(&paths).expect("saved");
        };
        let start = || {
            // The bench has no thread for the files: the settings are written in the frame.
            let args = Args { counter: Some("im_bildfaden".into()), ..Args::default() };
            let mut bench = bench(args, false, Some(Paths::new(host.clone())));
            bench.app.rows.clear();
            bench
        };
        let look = |bench: &mut Bench| {
            bench.app.reports.looked = None;
            bench.app.sync_reports(&egui::Context::default());
        };
        let said = |bench: &Bench| -> Vec<String> {
            bench
                .app
                .rows
                .iter()
                .filter_map(|row| match row {
                    Row::Hint { text, .. } => Some(text.render()),
                    _ => None,
                })
                .collect()
        };
        // What a next start reads.
        let written = |what: &str| {
            let told = Paths::new(host.clone()).setting(keys::REPORTS_TOLD).unwrap_or_default();
            assert!(told.contains(what), "{what} not written: {told}");
        };
        write(vec![entry("VK-1", "Karte leer", 1, 0, false)]);
        let mut first = start();
        look(&mut first);
        look(&mut first);
        assert_eq!(said(&first).len(), 1, "one row: {:?}", said(&first));
        assert!(said(&first)[0].contains("Karte leer"), "{:?}", said(&first));
        assert!(!said(&first)[0].contains("Wortlaut"), "only the title");
        assert_eq!(first.app.rows.unseen(), 1);
        first.app.rows.mark_seen();
        assert_eq!(first.app.rows.unseen(), 1, "new until the report is read");
        assert!(first.app.report_line().is_some());
        first.app.reports.line_hidden = true;
        assert!(first.app.report_line().is_none(), "crossed out");

        written("VK-1:1:0");
        let mut second = start();
        look(&mut second);
        assert_eq!(said(&second).len(), 1, "after a start the row stands again: {:?}", said(&second));
        assert_eq!(second.app.rows.unseen(), 1, "but still unread");
        second.app.rows.clear();
        assert_eq!(said(&second).len(), 1, "the eraser leaves it");
        for i in 0..40 {
            let text = Message::Plain(format!("Hinweis {i}"));
            second.app.rows.push(Row::Hint { text, contract: None }, 3);
        }
        assert!(said(&second).iter().any(|s| s.contains("Karte leer")), "the row limit too: {:?}", said(&second));
        second.app.rows.clear();
        assert!(second.app.report_line().is_some(), "and the line is back");

        write(vec![entry("VK-2", "Ton fehlt", 1, 0, false), entry("VK-1", "Karte leer", 1, 0, false)]);
        look(&mut second);
        assert_eq!(said(&second).len(), 1, "one row for both: {:?}", said(&second));
        assert!(said(&second)[0].contains('2'), "{:?}", said(&second));
        assert_eq!(second.app.rows.unseen(), 2);

        write(vec![entry("VK-2", "Ton fehlt", 1, 1, false), entry("VK-1", "Karte leer", 1, 1, false)]);
        look(&mut second);
        assert_eq!((said(&second), second.app.rows.unseen()), (Vec::new(), 0), "read: gone");
        assert!(second.app.report_line().is_none());

        write(vec![entry("VK-1", "Karte leer", 1, 1, true)]);
        look(&mut second);
        look(&mut second);
        assert_eq!((said(&second).len(), second.app.rows.unseen()), (1, 1), "done, said once: {:?}", said(&second));
        assert!(said(&second)[0].contains("Karte leer"));
        written("VK-1:1:1");
        let mut third = start();
        look(&mut third);
        assert_eq!(said(&third).len(), 1, "not looked at: it stands after a start: {:?}", said(&third));
        assert_eq!(third.app.rows.unseen(), 0, "but is not new again");

        // Two done reports with the same title: looking at one takes away its row only.
        let looked = |number: &str| Entry { end_seen: true, ..entry(number, "Karte leer", 1, 1, true) };
        write(vec![entry("VK-4", "Karte leer", 1, 1, true), entry("VK-1", "Karte leer", 1, 1, true)]);
        look(&mut third);
        assert_eq!(said(&third).len(), 2, "one each: {:?}", said(&third));
        write(vec![entry("VK-4", "Karte leer", 1, 1, true), looked("VK-1")]);
        look(&mut third);
        assert_eq!(said(&third).len(), 1, "only the other one stays: {:?}", said(&third));
        let mut fourth = start();
        look(&mut fourth);
        assert_eq!(said(&fourth).len(), 1, "what was looked at stays away after a start: {:?}", said(&fourth));

        // Opened again: the row goes. Closed once more: it is news once.
        write(vec![entry("VK-4", "Karte leer", 1, 1, false), looked("VK-1")]);
        look(&mut fourth);
        assert_eq!(said(&fourth), Vec::<String>::new(), "open again");
        fourth.app.rows.mark_seen();
        write(vec![entry("VK-4", "Karte leer", 1, 1, true), looked("VK-1")]);
        look(&mut fourth);
        look(&mut fourth);
        assert_eq!((said(&fourth).len(), fourth.app.rows.unseen()), (1, 1), "closed again: {:?}", said(&fourth));
        // The same for a report without any answer.
        write(vec![entry("VK-5", "Ohne Antwort", 0, 0, true)]);
        let mut fifth = start();
        look(&mut fifth);
        write(vec![entry("VK-5", "Ohne Antwort", 0, 0, false)]);
        look(&mut fifth);
        fifth.app.rows.mark_seen();
        write(vec![entry("VK-5", "Ohne Antwort", 0, 0, true)]);
        look(&mut fifth);
        assert_eq!((said(&fifth).len(), fifth.app.rows.unseen()), (1, 1), "news again: {:?}", said(&fifth));

        write(vec![entry("VK-3", "Neu", 1, 0, true)]);
        let mut off = start();
        off.app.settings.sections = off.app.settings.sections.with(Section::Reports, false);
        look(&mut off);
        assert_eq!((said(&off), off.app.rows.unseen()), (Vec::new(), 0), "switched off");
        assert!(off.app.report_line().is_none());
    }

    /// Hints count as seen only where their area is really in sight: nothing while the overlay is folded or hidden,
    /// with tabs or without.
    #[test]
    fn hints_stay_new_while_their_area_is_not_in_sight() {
        use versekit_core::overlay_tabs::Pane;
        let mut bench = bench(Args::default(), false, None);
        let inside = [Pane::Blueprints, Pane::Logs];
        for (tabs, tab, open) in [(false, Pane::Logs, false), (true, Pane::Logs, false), (true, Pane::Blueprints, true)]
        {
            bench.app.rows.clear();
            bench.app.rows.push(Row::Hint { text: Message::Plain("Neu".into()), contract: None }, 9);
            bench.app.see_hints(tabs, &inside, tab, open);
            assert_eq!(bench.app.rows.unseen(), 1, "tabs {tabs}, {tab:?}, open {open}");
        }
        for tabs in [false, true] {
            bench.app.see_hints(tabs, &inside, Pane::Logs, true);
            assert_eq!(bench.app.rows.unseen(), 0, "in sight (tabs {tabs})");
        }
    }

    /// What the Basetool waits for the member to do stands as one hint row, counts once per code, and goes with
    /// the answer and with the main window.
    #[test]
    fn the_basetool_waiting_for_the_member_stands_among_the_hints_counts_once_and_goes_with_the_answer() {
        use versekit_core::basetool::waiting;
        let mut bench = bench(Args::default(), false, None);
        bench.app.rows.clear();
        let reloc = Some("RELOCATION_PENDING");
        let set = |app: &OverlayApp, code| *app.notice.lock().unwrap() = waiting::taken_over(&waiting::handover(code));
        set(&bench.app, reloc);
        bench.app.sync_basetool_hint();
        bench.app.sync_basetool_hint();
        assert_eq!((bench.app.rows.len(), bench.app.rows.unseen()), (1, 1), "one row, new once");
        bench.app.rows.mark_seen();
        // The sync went through: gone. The same wait again is not new again.
        set(&bench.app, None);
        bench.app.sync_basetool_hint();
        assert_eq!(bench.app.rows.len(), 0);
        set(&bench.app, reloc);
        bench.app.sync_basetool_hint();
        assert_eq!((bench.app.rows.len(), bench.app.rows.unseen()), (1, 0), "stands again, not new again");
        // Another cause is new, and replaces the first.
        set(&bench.app, Some("TERMS_NOT_ACCEPTED"));
        bench.app.sync_basetool_hint();
        assert_eq!((bench.app.rows.len(), bench.app.rows.unseen()), (1, 1));
        // The main window is gone: no pass runs, the old word goes.
        bench.app.main_alive = || false;
        bench.app.main_looked = None;
        bench.app.bank_news();
        bench.app.sync_basetool_hint();
        assert_eq!(bench.app.rows.len(), 0, "{:?}", bench.app.rows);
    }

    /// A click on the hint opens the page that settles it: the home location page for a pending home location, the
    /// start page of the website for new terms; the self-check only notes the address, no browser opens.
    #[test]
    fn a_click_on_the_basetool_hint_opens_the_page_that_settles_it() {
        use versekit_core::basetool::{config::Config, waiting};
        let args = Args { probe: Some("probe.txt".into()), ..Args::default() };
        let mut bench = bench(args, false, None);
        let config = Config::current();
        bench.app.open_notice_page("ov_hinweis_heimatort");
        bench.app.open_notice_page("ov_hinweis_bedingungen");
        bench.app.open_notice_page("unbekannt");
        assert_eq!(bench.app.opened, vec![config.home_location_url(), config.website()]);
        assert!(bench.app.opened[0].ends_with("/home-location"));
        for code in ["RELOCATION_PENDING", "TERMS_NOT_ACCEPTED"] {
            assert_eq!(waiting::code_of_hint(waiting::hint_key(code)), Some(code));
        }
    }

    /// Every reason that keeps the telemetry from coming has a hint of its own while the game runs; "off in
    /// VerseKit" and "reading" have none.
    #[test]
    fn every_reason_without_telemetry_has_its_own_hint_while_the_game_runs() {
        use versekit_core::telemetry::Link;
        use versekit_core::telemetry::game_switch::GameSwitch;
        let reasons = [
            (Link::NoPassphrase, "tm_status_kennwort_fehlt_hinweis"),
            (Link::WrongPassphrase, "tm_status_kennwort_falsch_hinweis"),
            (Link::Locked, "tm_status_gesperrt_hinweis"),
            (Link::NoPassphraseYet, "tm_status_kennwort_noch_keins_hinweis"),
        ];
        for (link, key) in reasons {
            assert_eq!(link_hint_key(link, GameSwitch::On, true), Some(key), "{link:?}");
            assert_eq!(link_hint_key(link, GameSwitch::On, false), None, "{link:?}: no game, no hint");
            for lang in Lang::ALL {
                let text = language::with_language(lang, || language::t(key));
                assert!(text != key && text.chars().count() < 140, "{key}: {text}");
            }
        }
        assert_eq!(link_hint_key(Link::Off, GameSwitch::Off, true), None, "the player's own choice");
        assert_eq!(link_hint_key(Link::Reading, GameSwitch::Off, true), None);
        // The hint of the switch still stands where only the wait is the reason.
        assert_eq!(link_hint_key(Link::Waiting, GameSwitch::Off, true), Some("tm_status_spiel_aus_hinweis"));
    }

    /// The row of such a hint stands among the hints and goes when the reason goes.
    #[test]
    fn a_passphrase_hint_stands_among_the_hints_and_goes_with_its_reason() {
        use versekit_core::telemetry::Link;
        use versekit_core::telemetry::game_switch::GameSwitch;
        let mut bench = bench(Args::default(), false, None);
        bench.app.rows.clear();
        bench.app.sync_telemetry_hint(Link::WrongPassphrase, GameSwitch::On, false);
        assert_eq!(bench.app.rows.len(), 0, "no game, no hint");
        bench.app.sync_telemetry_hint(Link::WrongPassphrase, GameSwitch::On, true);
        assert_eq!(bench.app.rows.len(), 1);
        bench.app.sync_telemetry_hint(Link::Locked, GameSwitch::On, true);
        assert_eq!(bench.app.rows.len(), 1, "the other reason takes its place");
        bench.app.sync_telemetry_hint(Link::Off, GameSwitch::On, true);
        assert_eq!(bench.app.rows.len(), 0, "off in VerseKit: no hint");
    }

    #[test]
    fn the_game_hint_key_is_there_only_while_the_game_runs() {
        use versekit_core::telemetry::game_switch::GameSwitch;
        for switch in [GameSwitch::Off, GameSwitch::NotSet, GameSwitch::NoService] {
            assert_eq!(game_hint_key(false, switch), None, "{switch:?}: no game, no game hint");
        }
        assert_eq!(game_hint_key(true, GameSwitch::Off), Some("tm_status_spiel_aus_hinweis"));
        assert_eq!(game_hint_key(true, GameSwitch::NotSet), Some("tm_status_spiel_aus_hinweis"));
        assert_eq!(game_hint_key(true, GameSwitch::NoService), Some("tm_status_dienst_aus_hinweis"));
        assert_eq!(game_hint_key(true, GameSwitch::On), None);
        assert_eq!(game_hint_key(true, GameSwitch::Unknown), None);
        assert_eq!(game_hint_key(true, GameSwitch::NoSwitch), None);
    }

    /// The hint about the telemetry switch stands among the hints (not on the dashboard) while the game runs and
    /// nothing comes; without the game it stands nowhere, and it goes by itself when values come.
    #[test]
    fn the_telemetry_hint_stands_among_the_hints_while_the_game_runs_and_goes_when_values_come() {
        use versekit_core::telemetry::Link;
        use versekit_core::telemetry::game_switch::GameSwitch;
        let mut bench = bench(Args::default(), false, None);
        bench.app.rows.clear();
        let told = |app: &OverlayApp, key: &str| {
            app.rows
                .iter()
                .filter(|row| matches!(row, Row::Hint { text: Message::Phrase(p), .. } if p.key == key))
                .count()
        };
        let (off, service) = ("tm_status_spiel_aus_hinweis", "tm_status_dienst_aus_hinweis");
        // No game: nowhere.
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::Off, false);
        assert_eq!(bench.app.rows.len(), 0, "no game, no hint");
        // The game runs, the switch is off: one row, not one more at each look.
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::Off, true);
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::NotSet, true);
        assert_eq!(told(&bench.app, off), 1, "{:?}", bench.app.rows);
        // The cause changes: the other text takes its place.
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::NoService, true);
        assert_eq!((told(&bench.app, off), told(&bench.app, service)), (0, 1));
        // Values come: gone.
        bench.app.sync_telemetry_hint(Link::Reading, GameSwitch::NoService, true);
        assert_eq!(bench.app.rows.len(), 0, "{:?}", bench.app.rows);
        // Another hint stays where this one goes.
        let other = Row::Hint { text: Message::Plain("Anderer Hinweis".into()), contract: None };
        bench.app.rows.push(other.clone(), 9);
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::Off, true);
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::On, true);
        assert_eq!(bench.app.rows.iter().cloned().collect::<Vec<_>>(), vec![other]);
    }

    /// The count of new hints: the telemetry hint counts once per run and cause, and the hints count as seen where the
    /// tab of the hints is the one shown, or where no dot can stand at it (no tabs, a window of its own).
    #[test]
    fn new_hints_count_until_the_tab_of_the_hints_is_in_sight() {
        use versekit_core::overlay_tabs::Pane;
        use versekit_core::telemetry::Link;
        use versekit_core::telemetry::game_switch::GameSwitch;
        let mut bench = bench(Args::default(), false, None);
        bench.app.rows.clear();
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::Off, true);
        assert_eq!(bench.app.rows.unseen(), 1, "the hint is new");
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::Off, true);
        assert_eq!(bench.app.rows.unseen(), 1, "not again at each look");
        bench.app.rows.mark_seen();
        bench.app.sync_telemetry_hint(Link::Reading, GameSwitch::Off, true);
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::Off, true);
        assert_eq!(bench.app.rows.len(), 1, "it stands again");
        assert_eq!(bench.app.rows.unseen(), 0, "but it is not new again for the same cause");
        bench.app.sync_telemetry_hint(Link::Waiting, GameSwitch::NoService, true);
        assert_eq!(bench.app.rows.unseen(), 1, "another cause is new");
        // Seen or not.
        let inside = [Pane::Blueprints, Pane::Logs, Pane::Other];
        bench.app.see_hints(true, &inside, Pane::Blueprints, true);
        assert_eq!(bench.app.rows.unseen(), 1, "another tab: still new");
        bench.app.see_hints(true, &inside, Pane::Logs, false);
        assert_eq!(bench.app.rows.unseen(), 1, "folded: not in sight");
        bench.app.see_hints(true, &inside, Pane::Logs, true);
        assert_eq!(bench.app.rows.unseen(), 0, "the tab of the hints is open");
        for (tabs, inside) in [(false, &inside[..]), (true, &[Pane::Blueprints, Pane::Other][..])] {
            bench.app.rows.push(Row::Hint { text: Message::Plain(format!("{tabs}")), contract: None }, 9);
            assert_eq!(bench.app.rows.unseen(), 1);
            bench.app.see_hints(tabs, inside, Pane::Blueprints, true);
            assert_eq!(bench.app.rows.unseen(), 0, "no dot can stand: seen (tabs {tabs})");
        }
    }

    static HANG_TOLD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static HANG_ASKING: AtomicBool = AtomicBool::new(false);
    static HANG_RELEASE: AtomicBool = AtomicBool::new(false);

    /// Reported on 29.11.: the main window hung while the game ran, and a second start of VerseKit brought up
    /// nothing until the hanging process was ended. The overlay took the start and only asked the main window to
    /// come to the front, which a hanging window never does. A main window that does not answer is told to the
    /// player now, once per asking, and the frame never waits for the answer.
    #[test]
    fn a_main_window_that_does_not_answer_is_told_and_the_frame_does_not_wait() {
        fn told(hwnd: isize) {
            assert_eq!(hwnd, 7, "the window that hangs is the one told of");
            HANG_TOLD.fetch_add(1, Ordering::SeqCst);
        }
        fn hangs(_: isize) -> bool {
            // As a hanging window: the answer takes its time.
            while !HANG_RELEASE.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(2));
            }
            false
        }
        let wait_for = |count: usize| {
            let start = Instant::now();
            while (HANG_TOLD.load(Ordering::SeqCst) < count || HANG_ASKING.load(Ordering::SeqCst))
                && start.elapsed() < Duration::from_secs(5)
            {
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        let start = Instant::now();
        tell_if_main_hangs(7, hangs, told, &HANG_ASKING);
        // A second click while the first asking runs tells nothing twice.
        tell_if_main_hangs(7, hangs, told, &HANG_ASKING);
        assert!(start.elapsed() < Duration::from_millis(500), "the frame waited for the window");
        assert_eq!(HANG_TOLD.load(Ordering::SeqCst), 0, "not told before the answer");
        HANG_RELEASE.store(true, Ordering::SeqCst);
        wait_for(1);
        assert_eq!(HANG_TOLD.load(Ordering::SeqCst), 1, "a hanging main window is told, once");
        // A main window that answers is told nothing; a later click on a hanging one tells again.
        tell_if_main_hangs(7, |_| true, told, &HANG_ASKING);
        wait_for(1);
        assert_eq!(HANG_TOLD.load(Ordering::SeqCst), 1, "an answering window: no message");
        tell_if_main_hangs(7, |_| false, told, &HANG_ASKING);
        wait_for(2);
        assert_eq!(HANG_TOLD.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn the_stream_deck_interface_never_runs_in_the_self_check() {
        assert!(deck_wanted(true, false, true), "on, a real start (also on a copy of the data)");
        assert!(!deck_wanted(true, true, true), "--probe: never, the plugin must not meet a test overlay");
        assert!(!deck_wanted(true, false, false), "no real start");
        assert!(!deck_wanted(false, false, true), "switched off");
    }

    #[test]
    fn the_window_of_the_overlay_carries_the_class_of_the_program() {
        let viewport = base_viewport();
        assert_eq!(viewport.app_id.as_deref(), Some("Versekit"));
        assert_eq!(viewport.app_id.as_deref(), Some(versekit_core::paths::WM_CLASS));
        // In the taskbar with the icon of the program, not the one of eframe.
        let icon = viewport.icon.expect("an icon");
        assert!(Arc::ptr_eq(&icon, &versekit_ui::window_look::program_icon()));
    }

    /// Open and folded the window has a rounded region: the corners stay round where the alpha of the window is
    /// lost (30.10.: OpenGL on NVIDIA 621.01, the open overlay without a region stood with black square corners).
    /// Folded, the region is the bar and the part beside it is not shown. The window is never shown.
    #[cfg(windows)]
    #[test]
    fn the_open_and_the_folded_overlay_have_a_rounded_region() {
        let mut bench = bench(Args::default(), true, None);
        let hwnd = crate::win::hidden_window();
        assert_ne!(hwnd, 0);
        let ctx = egui::Context::default();
        let app = &mut bench.app;
        app.hwnd = hwnd;
        let open = Rect::new(100, 100, 400, 300);
        crate::win::set_rect(hwnd, open);
        app.canvas = open;
        let (middle, above_bar, on_bar) = ((200, 150), (200, 100), (200, 285));
        let corners = [(0, 0), (399, 0), (0, 299), (399, 299)];
        let open_points = [middle, corners[0], corners[1], corners[2], corners[3]];
        let round = Some(vec![true, false, false, false, false]);
        app.current = open;
        app.follow_region(&ctx, true);
        assert_eq!(crate::win::in_region(hwnd, &open_points), round, "open: rounded region");
        app.current = Rect::new(100, 370, 400, 30);
        app.follow_region(&ctx, true);
        assert_eq!(crate::win::in_region(hwnd, &[above_bar, on_bar]), Some(vec![false, true]), "folded: the bar");
        app.current = open;
        app.follow_region(&ctx, true);
        assert_eq!(crate::win::in_region(hwnd, &open_points), round, "open again: rounded region");
        crate::win::destroy_window(hwnd);
    }

    /// Without the game the region of the window is empty: nothing of it is shown and it takes no clicks. With the
    /// game the visible part comes back at once, and so it does with the switch for showing without the game.
    #[cfg(windows)]
    #[test]
    fn the_region_is_empty_while_the_overlay_waits_hidden() {
        let mut bench = bench(Args::default(), true, None);
        let hwnd = crate::win::hidden_window();
        assert_ne!(hwnd, 0);
        let ctx = egui::Context::default();
        let app = &mut bench.app;
        app.hwnd = hwnd;
        // Shown without the game is the default: the player switched it off here.
        app.settings.overlay_always = false;
        let open = Rect::new(100, 100, 400, 300);
        crate::win::set_rect(hwnd, open);
        (app.canvas, app.current) = (open, open);
        let points = [(200, 150), (20, 20), (380, 280), (200, 20)];
        let everywhere = Some(vec![true; points.len()]);
        app.follow_region(&ctx, true);
        assert_eq!(crate::win::in_region(hwnd, &points), everywhere, "the game runs: shown");
        app.vis.set_game(false);
        app.follow_region(&ctx, false);
        assert!(crate::win::region_is_empty(hwnd), "no game: nothing of the window");
        app.follow_region(&ctx, false);
        assert!(crate::win::region_is_empty(hwnd), "and it stays so");
        app.vis.set_game(true);
        app.follow_region(&ctx, false);
        assert_eq!(crate::win::in_region(hwnd, &points), everywhere, "the game again: the whole part at once");
        app.vis.set_game(false);
        app.follow_region(&ctx, false);
        app.settings.overlay_always = true;
        app.follow_region(&ctx, false);
        assert_eq!(crate::win::in_region(hwnd, &points), everywhere, "the switch: shown without the game");
        crate::win::destroy_window(hwnd);
    }

    /// An overlay without a window, fed through the channels the threads use.
    struct Bench {
        app: OverlayApp,
        news: Sender<News>,
        game: Sender<GameNews>,
        control: Sender<Control>,
        /// A press of the hotkey of the handle search.
        search_key: Sender<()>,
        /// A press of the hotkey of the picture of the game.
        picture_key: Sender<()>,
        /// A press of the hotkey of the main window.
        main_key: Sender<()>,
        /// A press of the hotkey of the signature scanner.
        scanner_key: Sender<()>,
        /// A press of the hotkey that clears the overlay.
        clear_key: Sender<()>,
        /// A press of the hotkey of the teaching (its check runs only under Windows, where the window starts).
        #[cfg_attr(not(windows), allow(dead_code))]
        learn_key: Sender<()>,
        /// A press of the hotkey of the memos over the game.
        sticky_key: Sender<()>,
        /// A press of the hotkey of the blueprint scan.
        blueprint_key: Sender<()>,
        /// A press of the hotkeys of the stock scan into the own stock and into the stock of the unit.
        stock_own_key: Sender<()>,
        stock_unit_key: Sender<()>,
    }

    fn bench(args: Args, real_game: bool, paths: Option<Paths>) -> Bench {
        bench_at(args, real_game, paths, 1.0)
    }

    /// Sitting down shows the flight preset, getting up the one on foot; the switch off, or a kind of preset deleted,
    /// leaves the dashboard where it is.
    #[test]
    fn the_dashboard_follows_the_seat_while_the_switch_is_on() {
        use versekit_core::streamdeck::DevicePage;
        use versekit_core::telemetry::board::Kind;
        let mut bench = bench(Args::default(), false, None);
        let at = |bench: &Bench, kind| bench.app.settings.telemetry_board.presets.iter().position(|p| p.kind == kind);
        let (flight, on_foot) = (at(&bench, Kind::Flight).unwrap(), at(&bench, Kind::OnFoot).unwrap());
        bench.app.settings.telemetry_tab = 0;
        assert!(bench.app.settings.telemetry_board.follow_seat, "on as shipped");
        bench.app.preset_for_seat(DevicePage::Flight);
        assert_eq!(bench.app.settings.telemetry_tab, flight, "in the pilot seat: the flight preset");
        bench.app.preset_for_seat(DevicePage::Back);
        assert_eq!(bench.app.settings.telemetry_tab, on_foot, "out of the seat: the preset on foot");
        bench.app.preset_for_seat(DevicePage::Turret);
        assert_eq!(bench.app.settings.telemetry_tab, flight, "a turret is a seat in a ship too");
        bench.app.settings.telemetry_board.follow_seat = false;
        bench.app.preset_for_seat(DevicePage::Back);
        assert_eq!(bench.app.settings.telemetry_tab, flight, "switched off: nothing follows");
        bench.app.settings.telemetry_board.follow_seat = true;
        bench.app.settings.telemetry_board.presets.retain(|p| p.kind != Kind::OnFoot);
        bench.app.preset_for_seat(DevicePage::Back);
        assert_eq!(bench.app.settings.telemetry_tab, flight, "no preset on foot: nothing changes");
    }

    #[test]
    fn the_hangar_line_is_there_only_while_the_switch_is_on_and_says_what_the_page_says() {
        let mut bench = bench(Args::default(), false, None);
        let start = 1_792_860_059;
        bench.app.hangar_start = Some(start);
        let now = (start + contested::CLOSED - (14 * 60 + 39)) as f64;
        assert_eq!(bench.app.hangar_line(now), None, "off from the start: no line");
        bench.app.settings.hangar_timer = true;
        let line = bench.app.hangar_line(now).expect("on: a line");
        assert_eq!((line.label.as_str(), line.text.as_str()), ("EXHANG", "öffnet in 14:39"));
        assert_eq!(line, contested::overlay_line(Some(start), now), "the one calculation of the page");
        assert_eq!(line.lamps.iter().filter(|lamp| **lamp == contested::Lamp::Green).count(), 4);
        // Without a start the line says so instead of showing times.
        bench.app.hangar_start = None;
        assert_eq!(bench.app.hangar_line(now).map(|l| l.text), Some("keine Startzeit".to_string()));
        bench.app.settings.hangar_timer = false;
        assert_eq!(bench.app.hangar_line(now), None);
    }

    /// The hotkey of the handle search asks the info bar for the cursor while the bar is on the screen; without the
    /// bar a hint row says where the search is.
    #[test]
    fn the_hotkey_of_the_search_asks_the_bar_or_says_where_the_search_is() {
        let mut bench = bench(Args::default(), false, None);
        let hint = language::t("ov_hk_suche_ohne_leiste");
        let hints = |app: &OverlayApp| {
            app.rows.iter().filter(|row| matches!(row, Row::Hint { text, .. } if text.render() == hint)).count()
        };
        bench.app.settings.info_bar = false;
        bench.app.rows.clear();
        bench.search_key.send(()).unwrap();
        bench.app.take_news();
        assert!(!bench.app.info.key_asked(), "the bar is off: nothing to ask");
        assert_eq!(hints(&bench.app), 1, "the hint row");
        (bench.app.settings.info_bar, bench.app.settings.info_bar_always) = (true, true);
        bench.search_key.send(()).unwrap();
        bench.search_key.send(()).unwrap();
        bench.app.take_news();
        assert!(bench.app.info.key_asked(), "the bar is asked for the cursor");
        assert_eq!(hints(&bench.app), 1, "no second hint");
    }

    /// The hotkey of the main window starts it where none runs, without a page to hand on (the started window shows
    /// its overview); presses that come together are one.
    #[test]
    fn the_hotkey_of_the_main_window_starts_it_without_a_page() {
        let args = Args {
            probe: Some("probe.txt".into()),
            main_program: Some(std::path::PathBuf::from("versekit-test.exe")),
            ..Args::default()
        };
        let mut bench = bench(args, false, None);
        bench.app.take_news();
        assert!(bench.app.launched.is_none(), "no press, nothing started");
        bench.main_key.send(()).unwrap();
        bench.main_key.send(()).unwrap();
        bench.app.take_news();
        let started = bench.app.launched.as_ref().map(|l| l.0.clone()).expect("the main window is started");
        assert!(started.ends_with("versekit-test.exe"), "{started:?}");
        assert!(bench.app.pending_page.is_none(), "no page waits for the started window");
        bench.app.launched = None;
        bench.app.take_news();
        assert!(bench.app.launched.is_none(), "the presses were taken");
    }

    /// The hotkey of the signature scanner does what a click on the eye of the bar does: a press switches the scanner
    /// on, the next one off, each said in the status line, with the click of the sounds while they are on; presses
    /// that come together are one.
    #[test]
    fn the_hotkey_of_the_scanner_switches_it_like_the_eye_and_says_so() {
        let mut bench = bench(Args::default(), false, None);
        bench.app.settings.sound = true;
        bench.app.settings.scanner = false;
        bench.app.take_news();
        assert!(!bench.app.settings.scanner && bench.app.played.is_empty(), "no press, nothing");
        bench.scanner_key.send(()).unwrap();
        bench.app.take_news();
        assert!(bench.app.settings.scanner, "switched on");
        assert_eq!(bench.app.status, Message::from(Scanner::said(true)));
        assert_eq!(bench.app.played, [Cue::Press], "the click of the sounds");
        bench.scanner_key.send(()).unwrap();
        bench.app.take_news();
        assert!(!bench.app.settings.scanner, "the next press switches it off");
        assert_eq!(bench.app.status, Message::from(Scanner::said(false)));
        // Two presses in one frame are one.
        bench.scanner_key.send(()).unwrap();
        bench.scanner_key.send(()).unwrap();
        bench.app.take_news();
        assert!(bench.app.settings.scanner, "one switching for two presses");
        // Sounds off: the same, without the click.
        bench.app.played.clear();
        bench.app.settings.sound = false;
        bench.scanner_key.send(()).unwrap();
        bench.app.take_news();
        assert!(!bench.app.settings.scanner);
        assert!(bench.app.played.is_empty(), "no sound");
    }

    /// The hotkey that clears the overlay does what a click on the eraser does: the rows go, the status line says so,
    /// with the click of the sounds while they are on; presses that come together are one.
    #[test]
    fn the_hotkey_that_clears_the_overlay_takes_the_rows_like_the_eraser_and_says_so() {
        let mut bench = bench(Args::default(), false, None);
        bench.app.settings.sound = true;
        bench.app.take_news();
        let hint = |text: &str| Row::Hint { text: Message::Plain(text.into()), contract: None };
        bench.app.rows.push(hint("eins"), 9);
        bench.app.rows.push(hint("zwei"), 9);
        let shown = bench.app.rows.len();
        bench.app.played.clear();
        bench.app.take_news();
        assert!(shown >= 2);
        assert_eq!(bench.app.rows.len(), shown, "no press, the rows stay");
        bench.clear_key.send(()).unwrap();
        bench.clear_key.send(()).unwrap();
        bench.app.take_news();
        assert!(bench.app.rows.is_empty(), "the rows are gone");
        assert_eq!(bench.app.status, Message::from(Phrase::new("ov_geleert")));
        assert_eq!(bench.app.played, [Cue::Press], "one click for two presses");
        // Sounds off: the same, without the click.
        bench.app.played.clear();
        bench.app.settings.sound = false;
        bench.app.rows.push(hint("drei"), 9);
        bench.clear_key.send(()).unwrap();
        bench.app.take_news();
        assert!(bench.app.rows.is_empty());
        assert!(bench.app.played.is_empty(), "no sound");
    }

    /// The hotkey of the picture of the game: two quick presses are one grab, and its notice says what came of it,
    /// as a hint row where the game is not in front (without own data there is no folder to keep it in).
    #[test]
    fn the_hotkey_of_the_picture_says_what_came_of_the_grab() {
        let mut bench = bench(Args::default(), false, None);
        let failed = crate::picture::Outcome::Failed.notice();
        let hint = format!("{}: {}", failed.title, failed.detail);
        let hints = |app: &OverlayApp| {
            app.rows.iter().filter(|row| matches!(row, Row::Hint { text, .. } if text.render() == hint)).count()
        };
        bench.app.rows.clear();
        bench.app.take_news();
        assert_eq!(hints(&bench.app), 0, "no press, nothing");
        bench.picture_key.send(()).unwrap();
        bench.picture_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(hints(&bench.app), 1, "one hint for two quick presses");
        bench.app.take_news();
        assert_eq!(hints(&bench.app), 1, "told once");
    }

    /// A press of the hotkey of the blueprint scan without data says once that Star Citizen is not in front: without
    /// the game in front its notice becomes a hint row, two quick presses one notice.
    #[test]
    fn the_hotkey_of_the_blueprint_scan_says_once_what_came_of_it() {
        let mut bench = bench(Args::default(), false, None);
        bench.app.settings.sound = false;
        let hint = language::t("s_bpscan_kein_spiel");
        let hints = |app: &OverlayApp| {
            app.rows.iter().filter(|row| matches!(row, Row::Hint { text, .. } if text.render() == hint)).count()
        };
        bench.app.rows.clear();
        bench.app.take_news();
        assert_eq!(hints(&bench.app), 0, "no press, nothing");
        bench.blueprint_key.send(()).unwrap();
        bench.blueprint_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(hints(&bench.app), 1, "one notice for two quick presses");
        bench.app.take_news();
        assert_eq!(hints(&bench.app), 1, "told once");
        assert!(!bench.app.scan_notices.showing(), "no window without the game in front");
    }

    /// Levski, 22.11.2026: „Unsicher: 2 Werte prüfen“ and „Kein Raffinerie-Auftrag erkannt“ of two old readings stood
    /// one under the other. The hint row of a refinery scan takes the place of the last one; other rows stay.
    #[test]
    fn the_hint_row_of_a_refinery_scan_takes_the_place_of_the_last_one() {
        use crate::refinery::{Found, Outcome};
        let mut bench = bench(Args::default(), false, None);
        bench.app.settings.sound = false;
        let other = Row::Hint { text: Message::Plain("Anderer Hinweis".into()), contract: None };
        bench.app.rows.clear();
        bench.app.rows.push(other.clone(), 9);
        let unsure = Found { materials: 4, unsure: 2, known: false, covered: false };
        let hints = |app: &OverlayApp| app.rows.iter().filter(|row| **row != other).count();
        bench.app.show_refinery_notice(&Outcome::Read(unsure).notice());
        bench.app.show_refinery_notice(&Outcome::Read(Found::default()).notice());
        assert_eq!(hints(&bench.app), 1, "{:?}", bench.app.rows);
        let last = Outcome::Read(Found::default()).notice().title;
        assert!(bench.app.rows.iter().any(|row| matches!(row, Row::Hint { text, .. } if text.render() == last)));
        assert!(bench.app.rows.iter().any(|row| *row == other), "another hint stays");
        // Counter-check: the other scans keep their rows as before.
        bench.app.show_scan_notice(&crate::picture::Outcome::Failed.notice());
        bench.app.show_scan_notice(&crate::picture::Outcome::Failed.notice());
        assert_eq!(hints(&bench.app), 3);
    }

    /// The hint row that Star Citizen is not in front goes by itself once it is in front again; the other hint rows
    /// stay, and the row does not go while the game stays away.
    #[test]
    fn the_hint_that_the_game_is_not_in_front_goes_once_it_is() {
        let mut bench = bench(Args::default(), false, None);
        let away = |app: &OverlayApp| {
            let texts = [language::t("s_bpscan_kein_spiel"), language::t("rf_hk_kein_spiel")];
            app.rows
                .iter()
                .filter(|row| matches!(row, Row::Hint { text, .. } if texts.contains(&text.render())))
                .count()
        };
        let other = Row::Hint { text: Message::Plain("Anderer Hinweis".into()), contract: None };
        bench.app.rows.clear();
        bench.app.rows.push(other.clone(), 9);
        bench.app.show_scan_notice(&crate::blueprint::Outcome::NoGame.notice());
        bench.app.show_scan_notice(&crate::refinery::Outcome::NoGame.notice());
        bench.app.show_scan_notice(&crate::picture::Outcome::Failed.notice());
        assert_eq!(away(&bench.app), 2, "{:?}", bench.app.rows);
        let start = Instant::now();
        bench.app.clear_away_hints(start);
        assert_eq!(away(&bench.app), 2, "the game is still away: the rows stay");
        bench.app.game_in_front = || true;
        bench.app.clear_away_hints(start + Duration::from_millis(100));
        assert_eq!(away(&bench.app), 2, "not asked again so soon");
        bench.app.clear_away_hints(start + AWAY_ASK);
        assert_eq!(away(&bench.app), 0, "in front again: gone, {:?}", bench.app.rows);
        assert!(bench.app.rows.iter().any(|row| *row == other), "another hint stays");
        let failed = crate::picture::Outcome::Failed.notice();
        let failed = format!("{}: {}", failed.title, failed.detail);
        assert!(bench.app.rows.iter().any(|row| matches!(row, Row::Hint { text, .. } if text.render() == failed)));
        assert!(bench.app.away_hints.is_empty());
        // Through the news of a frame, as the overlay runs (the moments above are made up: forgotten).
        bench.app.away_asked = None;
        bench.app.game_in_front = || false;
        bench.blueprint_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(away(&bench.app), 1);
        bench.app.game_in_front = || true;
        std::thread::sleep(AWAY_ASK);
        bench.app.take_news();
        assert_eq!(away(&bench.app), 0, "gone in the next frame with the game in front");
    }

    /// Each scan by hotkey clicks when its key is pressed and then plays the sound of what came of it: taken,
    /// already there, a question, nothing or a fault, the game not in front. A reading that runs has no sound of its
    /// own; without the sounds there is none.
    #[test]
    fn every_outcome_of_a_scan_has_its_own_sound() {
        use versekit_core::blueprint_scan::Action;
        let mut bench = bench(Args::default(), false, None);
        let mut heard = |notice: versekit_core::scan_notice::Notice| {
            bench.app.played.clear();
            bench.app.show_scan_notice(&notice);
            std::mem::take(&mut bench.app.played)
        };
        let found = crate::refinery::Found { materials: 2, unsure: 0, known: false, covered: false };
        assert_eq!(heard(crate::blueprint::Outcome::Done(Action::Add("Arclight".into())).notice()), [Cue::Done]);
        assert_eq!(heard(crate::refinery::Outcome::Read(found).notice()), [Cue::Done]);
        assert_eq!(heard(crate::picture::Outcome::Taken.notice()), [Cue::Done]);
        let known = crate::refinery::Found { known: true, ..found };
        assert_eq!(heard(crate::refinery::Outcome::Read(known).notice()), [Cue::AlreadyThere]);
        let there = crate::blueprint::Outcome::Done(Action::AlreadyThere("Arclight".into()));
        assert_eq!(heard(there.notice()), [Cue::AlreadyThere]);
        let unsure = crate::refinery::Found { unsure: 1, ..found };
        assert_eq!(heard(crate::refinery::Outcome::Read(unsure).notice()), [Cue::Ask]);
        let confirm = crate::blueprint::Outcome::Done(Action::Confirm(vec!["Arclight".into(), "Arrowhead".into()]));
        assert_eq!(heard(confirm.notice()), [Cue::Ask]);
        let not_found = crate::blueprint::Outcome::Done(Action::NotFound);
        assert_eq!(heard(not_found.notice()), [Cue::Failed]);
        for nothing in [
            crate::blueprint::Outcome::NoGame.notice(),
            crate::blueprint::Outcome::Failed.notice(),
            crate::refinery::Outcome::NoGame.notice(),
            crate::refinery::Outcome::Read(crate::refinery::Found::default()).notice(),
            crate::picture::Outcome::Failed.notice(),
        ] {
            assert_eq!(heard(nothing.clone()), [Cue::Failed], "{nothing:?}");
        }
        assert!(heard(crate::refinery::Outcome::working()).is_empty(), "the reading runs: no sound of its own");
        // The key: a click first, then the outcome (without data: not in front).
        bench.app.played.clear();
        bench.blueprint_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(bench.app.played, [Cue::Press, Cue::Failed]);
        bench.app.played.clear();
        bench.picture_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(bench.app.played, [Cue::Press, Cue::Failed]);
        // Sounds off: none at all.
        bench.app.settings.sound = false;
        bench.app.played.clear();
        bench.blueprint_key.send(()).unwrap();
        bench.app.take_news();
        bench.app.show_scan_notice(&crate::picture::Outcome::Taken.notice());
        assert!(bench.app.played.is_empty(), "{:?}", bench.app.played);
    }

    /// A stock scan sounds by the stock it went to: a taken one in the own stock has its sound and a taken one in the
    /// stock of the unit another; a refused one sounds as any failure. The notice names the stock either way, and the
    /// two keys are two scans that never run at once.
    #[test]
    fn a_stock_scan_sounds_and_looks_by_its_stock() {
        use versekit_core::scan_notice::Target;
        use versekit_core::stock_scan_book::{Measure, Outcome, Scan, ScannedItem, What};
        let mut bench = bench(Args::default(), false, None);
        let scan = |target| Scan {
            id: 1,
            at: 0,
            target,
            item: ScannedItem::new("Parallax", 3.0, Measure::Pieces, None),
            place: "Orison".into(),
            round: 1,
            before: None,
            after: 3.0,
            what: What::Set,
            undone: false,
        };
        let mut heard = |outcome: Outcome| {
            bench.app.played.clear();
            let notice = outcome.notice_in(language::Lang::De);
            bench.app.show_scan_notice(&notice);
            (notice.target, std::mem::take(&mut bench.app.played))
        };
        assert_eq!(heard(Outcome::Booked(scan(Target::Own))), (Some(Target::Own), vec![Cue::StockOwn]));
        assert_eq!(heard(Outcome::Booked(scan(Target::Unit))), (Some(Target::Unit), vec![Cue::StockUnit]));
        assert_eq!(heard(Outcome::Same(scan(Target::Unit))), (Some(Target::Unit), vec![Cue::AlreadyThere]));
        assert_eq!(heard(Outcome::Added(scan(Target::Own))), (Some(Target::Own), vec![Cue::StockOwn]));
        assert_eq!(heard(Outcome::Added(scan(Target::Unit))), (Some(Target::Unit), vec![Cue::StockUnit]));
        let counted = Outcome::Counted(Target::Unit, "Parallax".into());
        assert_eq!(heard(counted), (Some(Target::Unit), vec![Cue::Counted]));
        assert_eq!(heard(Outcome::NoPlace(Target::Own)), (Some(Target::Own), vec![Cue::Failed]));
        assert_eq!(heard(Outcome::NotLogistician), (Some(Target::Unit), vec![Cue::Failed]));
        assert_eq!(heard(Outcome::Asked { target: Target::Own, candidates: 2 }), (Some(Target::Own), vec![Cue::Ask]));
        // Each key clicks and, without a pointer to read at, says the game was not in front.
        bench.app.played.clear();
        bench.stock_own_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(bench.app.played, [Cue::Press, Cue::Failed]);
        bench.app.played.clear();
        bench.stock_unit_key.send(()).unwrap();
        bench.app.take_news();
        assert_eq!(bench.app.played, [Cue::Press, Cue::Failed]);
    }

    /// The jobs of the fabricator come to the open overlay while their switch is on, and the switch takes them away.
    #[test]
    fn the_jobs_of_the_fabricator_follow_their_switch() {
        use versekit_core::workbench_jobs::Job;
        let mut bench = bench(Args::default(), false, None);
        let ctx = egui::Context::default();
        let now = contested::now();
        bench.app.workbench_jobs =
            vec![Job { id: 1, name: "Helm".into(), seconds: 600, entered: now - 60.0, notified: false }];
        bench.app.workbench_read = Some(Instant::now());
        let lines = bench.app.workbench_lines(&ctx);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].0.starts_with("Helm") && !lines[0].1, "{lines:?}");
        bench.app.settings.sections = bench.app.settings.sections.with(Section::Workbench, false);
        assert!(bench.app.workbench_lines(&ctx).is_empty(), "switched off: nothing");
    }

    /// The refinery jobs come to the open overlay while their switch is on, and the switch takes them away.
    #[test]
    fn the_refinery_jobs_follow_their_switch() {
        use versekit_core::jsonio::Value;
        let mut bench = bench(Args::default(), false, None);
        let ctx = egui::Context::default();
        let ends = contested::now() + 600.0;
        bench.app.refinery_jobs = vec![vec![
            ("ends".to_string(), Value::Float(ends)),
            ("materials".to_string(), Value::Array(vec![Value::str("Gold")])),
        ]];
        bench.app.refinery_read = Some(Instant::now());
        let lines = bench.app.refinery_lines(&ctx);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].0.starts_with("Gold") && !lines[0].1, "{lines:?}");
        bench.app.settings.sections = bench.app.settings.sections.with(Section::Refinery, false);
        assert!(bench.app.refinery_lines(&ctx).is_empty(), "switched off: nothing");
    }

    /// The countdowns of the contracts that ended come with the news of the watcher, count down with the clock, go
    /// when their time is over, and their own switch takes them away without touching the bar of the running ones.
    #[test]
    fn the_cooldowns_of_ended_contracts_follow_the_news_the_clock_and_their_switch() {
        let mut bench = bench(Args::default(), false, None);
        let ctx = egui::Context::default();
        let now = contested::now() as i64;
        let waiting = |title: &str, left: i64| Waiting { title: title.into(), at: now + left, approx: false };
        bench
            .news
            .send(News::Waiting(vec![waiting("Eins", 125), waiting("Zwei", 3725), waiting("Drei", -5)]))
            .expect("sent");
        bench.app.take_news();
        let lines = bench.app.cooldown_lines(&ctx);
        assert_eq!(lines.len(), 2, "{lines:?}: the one that is over is not drawn");
        assert!(lines[0].starts_with("Eins · verfügbar in: 0") && lines[0].contains(':'), "{lines:?}");
        assert!(lines[1].starts_with("Zwei · verfügbar in: 1:0"), "h:mm:ss above an hour: {lines:?}");
        assert_eq!(bench.app.waiting.len(), 2, "and it is dropped from the list");
        // Once the time is over the line goes by itself.
        bench.app.waiting = vec![waiting("Eins", 0)];
        assert!(bench.app.cooldown_lines(&ctx).is_empty());
        assert!(bench.app.waiting.is_empty());
        bench.app.waiting = vec![waiting("Eins", 600)];
        bench.app.settings.sections = bench.app.settings.sections.with(Section::Cooldowns, false);
        assert!(bench.app.cooldown_lines(&ctx).is_empty(), "switched off: nothing");
        bench.app.settings.sections = bench.app.settings.sections.with(Section::Cooldowns, true);
        assert_eq!(bench.app.cooldown_lines(&ctx).len(), 1, "on again");
        // The news replaces the state as a whole: an empty one takes the lines away.
        bench.news.send(News::Waiting(Vec::new())).expect("sent");
        bench.app.take_news();
        assert!(bench.app.cooldown_lines(&ctx).is_empty());
    }

    /// The lines of the telemetry: each by its own switch, only while the stream is read, the warnings only below the
    /// thresholds, and the sound of the health warning once per fall and only when it is on.
    #[test]
    fn the_telemetry_lines_follow_their_switches_the_link_and_the_thresholds() {
        use versekit_core::telemetry::{Link, State, sample};
        let mut bench = bench(Args::default(), false, None);
        let at = Instant::now();
        let state_of = |health: f32, hunger: f32, thirst: f32| {
            let mut state = State::default();
            for message in sample::on_foot_with(health, hunger, thirst) {
                state.take(&message, at);
            }
            state
        };
        let app = &mut bench.app;
        let healthy = state_of(100.0, 82.0, 64.0);
        let lines = app.telemetry_lines(&healthy, Link::Reading, at).expect("read");
        assert!(lines.alarms.is_empty(), "nothing low: no warning");
        assert!(lines.balance.is_none(), "the balance is off without its switch");
        assert!(app.telemetry_lines(&healthy, Link::Waiting, at).is_none(), "no telemetry: no lines");
        assert!(app.telemetry_lines(&healthy, Link::Off, at).is_none());

        app.settings.sections = app.settings.sections.with(Section::Balance, true);
        let lines = app.telemetry_lines(&healthy, Link::Reading, at).expect("read");
        assert!(
            lines.balance.as_deref().is_some_and(|b| b.contains("1.250.000") || b.contains("1,250,000")),
            "{lines:?}"
        );

        let low = state_of(25.0, 10.0, 64.0);
        let lines = app.telemetry_lines(&low, Link::Reading, at).expect("read");
        assert_eq!(lines.alarms.len(), 2, "{lines:?}");
        assert!(!lines.alarms[0].severe && lines.alarms[1].severe, "needs yellow, health red");
        assert!(app.played.is_empty(), "the sound is off from the factory");

        app.settings.sections = app.settings.sections.with(Section::Needs, false);
        assert_eq!(app.telemetry_lines(&low, Link::Reading, at).expect("read").alarms.len(), 1);
        app.settings.sections = app.settings.sections.with(Section::Health, false);
        assert!(app.telemetry_lines(&low, Link::Reading, at).expect("read").alarms.is_empty());
        app.settings.sections = app.settings.sections.with(Section::Health, true);

        // The sound: once when it falls below, silent while it stays low, again after a recovery.
        app.settings.warnings.health_sound = true;
        app.health_fall = Default::default();
        app.telemetry_lines(&healthy, Link::Reading, at);
        assert!(app.played.is_empty());
        app.telemetry_lines(&low, Link::Reading, at);
        app.telemetry_lines(&low, Link::Reading, at);
        assert_eq!(app.played, [Cue::Warning], "one sound for the fall");
        app.telemetry_lines(&healthy, Link::Reading, at);
        app.telemetry_lines(&low, Link::Reading, at);
        assert_eq!(app.played, [Cue::Warning, Cue::Warning], "again after the recovery");
        // The dead player: no warning and no sound.
        let dead = state_of(0.0, 5.0, 5.0);
        let lines = app.telemetry_lines(&dead, Link::Reading, at).expect("read");
        assert!(lines.alarms.is_empty());
        assert_eq!(app.played.len(), 2);
    }

    fn bench_at(args: Args, real_game: bool, paths: Option<Paths>, scale: f32) -> Bench {
        // The language of this thread only: asking for the program's would decide it from the
        // real data of whoever runs the test, and race with the tests that set it.
        language::set_thread_language(language::Choice::De);
        // No icon next to the clock: with a data folder the overlay would place a real one in the taskbar of
        // whoever runs the test, and its window would take the messages of the icon the tray tests start.
        if let Some(paths) = &paths {
            paths.set_setting(keys::TRAY, Value::Bool(false));
        }
        let (news, news_rx) = mpsc::channel();
        let (game, game_rx) = mpsc::channel();
        let (_presses, presses_rx) = mpsc::channel();
        let (control, control_rx) = mpsc::channel();
        let (search_key, search_rx) = mpsc::channel();
        let (picture_key, picture_rx) = mpsc::channel();
        let (main_key, main_rx) = mpsc::channel();
        let (scanner_key, scanner_rx) = mpsc::channel();
        let (clear_key, clear_rx) = mpsc::channel();
        let (learn_key, learn_rx) = mpsc::channel();
        let (sticky_key, sticky_rx) = mpsc::channel();
        let (blueprint_key, blueprint_rx) = mpsc::channel();
        let (stock_own_key, stock_own_rx) = mpsc::channel();
        let (stock_unit_key, stock_unit_rx) = mpsc::channel();
        let file_settings = Settings::default();
        let forced_game = Arc::new(ForcedGame::new(args.game.then_some(true)));
        let app = OverlayApp::new(Parts {
            hwnd: 0,
            paths,
            files: None,
            args,
            file_settings,
            game_real: real_game,
            forced_game,
            news: news_rx,
            asks: None,
            game_news: game_rx,
            hotkey: Arc::new(Mutex::new(None)),
            hotkey_presses: presses_rx,
            refinery: crate::refinery::RefineryKey::new(None, mpsc::channel().1),
            picture: crate::picture::PictureKey::new(None, picture_rx),
            search_hotkey: Arc::new(Mutex::new(None)),
            search_presses: search_rx,
            main_hotkey: Arc::new(Mutex::new(None)),
            main_presses: main_rx,
            scanner_hotkey: Arc::new(Mutex::new(None)),
            scanner_presses: scanner_rx,
            clear_hotkey: Arc::new(Mutex::new(None)),
            clear_presses: clear_rx,
            learn_hotkey: Arc::new(Mutex::new(None)),
            learn_presses: learn_rx,
            sticky_hotkey: Arc::new(Mutex::new(None)),
            sticky_presses: sticky_rx,
            blueprint: crate::blueprint::BlueprintKey::new(None, blueprint_rx),
            stock_own: crate::stock_keys::StockKey::new(None, stock_own_rx),
            stock_unit: crate::stock_keys::StockKey::new(None, stock_unit_rx),
            control: Some(control_rx),
            start: Rect::new(10, 20, 540, 390),
            remembered: true,
            place_known: false,
            scale,
            points: 0,
            settings_told: Arc::new(AtomicBool::new(false)),
            overview_asked: Arc::new(AtomicBool::new(false)),
            frame_asked: Arc::new(AtomicBool::new(false)),
            demand: Arc::new(Mutex::new(Vec::new())),
            bank: Arc::default(),
            notice: Arc::default(),
            deck: None,
        });
        // The game of whoever runs the test does not decide: not in front.
        let mut app = app;
        app.game_in_front = || false;
        app.game_area = || None;
        Bench {
            app,
            news,
            game,
            control,
            search_key,
            picture_key,
            main_key,
            scanner_key,
            clear_key,
            learn_key,
            sticky_key,
            blueprint_key,
            stock_own_key,
            stock_unit_key,
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vk-overlay-{name}-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        dir
    }

    // ------------------------------------------------ dummy screens

    use versekit_core::screen::{self, Monitor, Setup};

    fn monitor(area: screen::Area, work: screen::Area) -> Monitor {
        Monitor { area, work }
    }

    /// The Retina laptop screen of the dev machine: 1710 x 1107 points at 2.0, the work area
    /// below the menu bar (35 points) and above the dock (55 points).
    fn laptop() -> Setup {
        Setup { scale: 2.0, primary: 0, monitors: vec![monitor((0, 0, 3420, 2214), (0, 70, 3420, 2034))] }
    }

    /// The laptop with a 2560 x 1440 point screen to its left, 200 points higher: negative places.
    fn laptop_with_screen_to_the_left() -> Setup {
        Setup {
            scale: 2.0,
            primary: 1,
            monitors: vec![
                monitor((-5120, -400, 5120, 2880), (-5120, -400, 5120, 2880)),
                monitor((0, 0, 3420, 2214), (0, 70, 3420, 2034)),
            ],
        }
    }

    /// Linux, scale 1.0: a small screen and the main one to its right, with a panel on top.
    fn linux_two_screens() -> Setup {
        Setup {
            scale: 1.0,
            primary: 1,
            monitors: vec![
                monitor((0, 0, 1280, 1024), (0, 0, 1280, 1024)),
                monitor((1280, 0, 1920, 1080), (1280, 30, 1920, 1050)),
            ],
        }
    }

    /// Dragged, the overlay cannot leave what the screens cover; let go a few pixels before an edge it goes onto it,
    /// wholly onto the screen under its middle, and the window around it moves by as much. A click on the bar (a drag
    /// of at most [`DRAG_SLACK`]) moves nothing.
    #[test]
    fn a_dragged_overlay_stays_on_the_screens_and_snaps_onto_an_edge() {
        let _screens = screen::fixed(linux_two_screens());
        let ctx = egui::Context::default();
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        let start = Rect::new(1500, 300, 400, 300);
        (app.current, app.last_open, app.canvas) = (start, start, start);
        let to = |app: &mut OverlayApp, x: i32, y: i32| {
            app.drag_to(&ctx, Drag::Move, (10, 10), start, Pointer { hidden: false, x: x + 10, y: y + 10 })
        };
        // Far beyond the right and the top edge: held where the screens end (both together are 3200 x 1080).
        to(app, 9000, -500);
        assert_eq!(app.current, Rect::new(2800, 0, 400, 300));
        assert_eq!(app.canvas, app.current, "the window moves along");
        // Let go 9 pixels before the right edge of the main screen: onto it.
        to(app, 2791, 500);
        app.drag_ended(Drag::Move, start, Shown::Open);
        assert_eq!(app.current, Rect::new(2800, 500, 400, 300));
        assert_eq!((app.canvas, app.last_open), (app.current, app.current), "window and open place follow");
        // Over the lower edge of the small screen on the left (1024 high, the main one 1080): let go there, the
        // whole window comes back onto the small screen.
        to(app, 300, 900);
        assert_eq!(app.current, Rect::new(300, 780, 400, 300), "held at the bottom of what the screens cover");
        app.drag_ended(Drag::Move, start, Shown::Open);
        assert_eq!(app.current, Rect::new(300, 724, 400, 300), "wholly on the screen under its middle");
        // A click 2 pixels from the left edge keeps the place.
        let near = Rect::new(2, 500, 400, 300);
        (app.current, app.canvas) = (near, near);
        app.drag_ended(Drag::Move, Rect { x: 0, ..near }, Shown::Open);
        assert_eq!(app.current, near);
    }

    /// While the overlay is dragged nothing is marked for writing and nothing snaps: every step only moves the window.
    /// The place is marked once the drag ends, and written only after it stood still for [`PLACE_SETTLE`].
    #[test]
    fn a_drag_writes_the_place_only_once_it_ends() {
        let _screens = screen::fixed(linux_two_screens());
        let ctx = egui::Context::default();
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        let start = Rect::new(1500, 300, 400, 300);
        (app.current, app.last_open, app.canvas) = (start, start, start);
        app.place_changed = None;
        app.drag = Some((Drag::Move, (10, 10), start));
        for step in 0..200 {
            // Each step a few pixels before the left edge of the main screen: no step snaps onto it.
            let p = Pointer { hidden: false, x: 1300 + step + 10, y: 400 + step + 10 };
            app.drag_to(&ctx, Drag::Move, (10, 10), start, p);
            assert_eq!(app.current, Rect::new(1300 + step, 400 + step, 400, 300), "step {step} follows the pointer");
            assert!(app.place_changed.is_none(), "step {step} marks the place for writing");
        }
        // Marked long ago while dragging: still nothing is written.
        app.place_changed = Some(Instant::now() - PLACE_SETTLE * 4);
        app.remember_place();
        assert!(app.place_changed.is_some(), "the place is written while the overlay is dragged");
        app.place_changed = None;
        app.drag_ended(Drag::Move, start, Shown::Open);
        assert!(app.place_changed.is_some(), "the end of the drag marks the place");
    }

    const DEFAULT: (i32, i32) = (880, 544);

    fn remembered(w: i32, h: i32, x: i32, y: i32) -> Option<Remembered> {
        Some(Remembered { w, h, place: Some((x, y)) })
    }

    /// The place from the PC (`709x289+1203+783`, points) is taken on the laptop as it is when its
    /// grab strip lies on the screen; a place off the screen, from a PC with other screens, comes
    /// back to the middle of the main screen with the remembered size.
    #[test]
    fn a_place_from_another_machine_is_kept_where_it_fits_and_brought_back_where_not() {
        let _screens = screen::fixed(laptop());
        let bar = BarSide::Top;
        assert_eq!(
            start_rect(remembered(709, 289, 1203, 783), DEFAULT, bar, 2.0),
            Rect::new(2406, 1566, 1418, 578),
            "points to pixels, the place stays"
        );
        let middle = Rect::new((3420 - 1418) / 2, (2214 - 578) / 2, 1418, 578);
        for (x, y) in [(-1500, 300), (4000, 700), (300, 5000), (-30_000, 15)] {
            assert_eq!(start_rect(remembered(709, 289, x, y), DEFAULT, bar, 2.0), middle, "{x},{y}");
        }
        // The size alone, or nothing: the middle, with the size or the default.
        assert_eq!(start_rect(Some(Remembered { w: 709, h: 289, place: None }), DEFAULT, bar, 2.0), middle);
        assert_eq!(start_rect(None, DEFAULT, bar, 2.0), Rect::new((3420 - 880) / 2, (2214 - 544) / 2, 880, 544));
        // With the bar below, its lower strip is the one to grab: 1100 points down lies
        // in the dock zone below the screen for it, but on the screen for the top bar.
        let low = remembered(709, 289, 600, 1100);
        assert_eq!(start_rect(low, DEFAULT, BarSide::Top, 2.0), Rect::new(1200, 2200, 1418, 578));
        assert_eq!(start_rect(low, DEFAULT, BarSide::Bottom, 2.0), middle);
    }

    /// The same place is on a screen of the laptop with a screen to its left, and off every
    /// screen once that one is gone.
    #[test]
    fn a_place_on_a_second_screen_with_negative_coordinates() {
        let bar = BarSide::Top;
        // Points: a place 2000 left of and 100 above the main screen's corner.
        let on_the_left = remembered(709, 289, -2000, -100);
        {
            let _screens = screen::fixed(laptop_with_screen_to_the_left());
            assert_eq!(start_rect(on_the_left, DEFAULT, bar, 2.0), Rect::new(-4000, -200, 1418, 578));
            // The middle of the *main* screen, the one that is marked, not the first of the list.
            assert_eq!(start_rect(None, DEFAULT, bar, 2.0), Rect::new(1270, 835, 880, 544));
        }
        let _screens = screen::fixed(laptop());
        assert_eq!(start_rect(on_the_left, DEFAULT, bar, 2.0), Rect::new(1001, 818, 1418, 578));
    }

    /// The main screen is the one marked, away from the origin (Windows takes the one at 0, 0 on a real
    /// system; dummy screens answer the same everywhere).
    #[test]
    fn linux_at_scale_one_with_the_main_screen_not_first() {
        let _screens = screen::fixed(linux_two_screens());
        let bar = BarSide::Top;
        // The middle of the main screen (right), on its work area for the size limit.
        assert_eq!(
            start_rect(None, (440, 300), bar, 1.0),
            Rect::new(1280 + (1920 - 440) / 2, (1080 - 300) / 2, 440, 300)
        );
        // A place on the small screen stays, one far away comes back to the main one.
        assert_eq!(start_rect(remembered(600, 500, 100, 100), (440, 300), bar, 1.0), Rect::new(100, 100, 600, 500));
        assert_eq!(
            start_rect(remembered(600, 500, -30_000, 100), (440, 300), bar, 1.0),
            Rect::new(1280 + (1920 - 600) / 2, (1080 - 500) / 2, 600, 500)
        );
        // Too large for the work area of the small screen: shrunk to it.
        let big = start_rect(remembered(5000, 3000, 100, 100), (440, 300), bar, 1.0);
        assert_eq!((big.x, big.y, big.w, big.h), (100, 100, 1280 - 16, 1024 - 16));
    }

    /// Every corner on the work area of the laptop (below the menu bar, above the dock), and on
    /// the work area of the screen the window stands on.
    #[test]
    fn the_corners_stand_on_the_work_area_of_the_screen_the_window_is_on() {
        let _screens = screen::fixed(laptop_with_screen_to_the_left());
        let mut bench = bench_at(Args::default(), false, None, 2.0);
        let app = &mut bench.app;
        let size = (1418, 578);
        let corner = |app: &mut OverlayApp, corner: Corner, from: (i32, i32)| {
            app.settings.layout = Layout { corner, bar: BarSide::Top };
            app.last_open = Rect::new(from.0, from.1, size.0, size.1);
            app.layout_changed();
            app.last_open
        };
        // On the laptop: work area (0, 70, 3420, 2034), a gap of 8.
        assert_eq!(corner(app, Corner::TopLeft, (2000, 900)), Rect::new(8, 78, 1418, 578));
        assert_eq!(corner(app, Corner::TopRight, (2000, 900)), Rect::new(3420 - 1418 - 8, 78, 1418, 578));
        assert_eq!(corner(app, Corner::BottomLeft, (2000, 900)), Rect::new(8, 70 + 2034 - 578 - 8, 1418, 578));
        assert_eq!(corner(app, Corner::BottomRight, (2000, 900)), Rect::new(1994, 1518, 1418, 578));
        // Free keeps the place.
        assert_eq!(corner(app, Corner::Free, (2000, 900)), Rect::new(2000, 900, 1418, 578));
        // On the screen to the left (negative places) the corners are that screen's.
        assert_eq!(corner(app, Corner::TopRight, (-4000, 0)), Rect::new(-1426, -392, 1418, 578));
        assert_eq!(corner(app, Corner::BottomLeft, (-4000, 0)), Rect::new(-5112, 2880 - 400 - 578 - 8, 1418, 578));
    }

    /// One frame without a window on a screen of native scale 2.0; the commands it sends to the
    /// window system.
    fn run_frame(app: &mut OverlayApp, ctx: &egui::Context) -> Vec<ViewportCommand> {
        let info = egui::ViewportInfo { native_pixels_per_point: Some(2.0), ..Default::default() };
        let input = egui::RawInput {
            viewports: std::iter::once((egui::ViewportId::ROOT, info)).collect(),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        out.viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.commands.clone()).unwrap_or_default()
    }

    /// The overlay asks about a PTU that runs while LIVE is followed: with its part switched on only, nothing is
    /// switched without the click, and the answer buttons take the mouse also with the lock closed.
    #[test]
    fn a_running_ptu_is_asked_about_and_the_click_switches() {
        use versekit_core::channel_watch::Look;
        let _screens = screen::fixed(laptop());
        let root = scratch("kanalfrage");
        let games = root.to_string_lossy().replace('\\', "/");
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        let played = |channel: &str, at: std::time::SystemTime| {
            let log = format!("{games}/{channel}/Game.log");
            let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(log).expect("log");
            file.set_modified(at).expect("time");
        };
        for channel in ["LIVE", "PTU"] {
            std::fs::create_dir_all(format!("{games}/{channel}")).expect("folder");
            std::fs::write(format!("{games}/{channel}/Data.p4k"), "").expect("game");
            played(channel, hour_ago);
        }
        let data = format!("{games}/data");
        std::fs::create_dir_all(&data).expect("folder");
        let vars = [(versekit_core::envvars::ENV_HOME, data.as_str()), ("HOME", games.as_str())];
        // No real drives: an installed game would be found too, and a running one would pass for the one played.
        let paths = Paths::new(Host::new(versekit_core::pypath::Flavor::native(), &vars, &games).with_drives(&[]));
        assert!(paths.set_setting("spiel_ordner", Value::str(format!("{games}/LIVE"))));
        paths.forget_channel_memos();
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let mut bench = bench_at(Args { game: true, ..Args::default() }, true, Some(paths), 2.0);
        let app = &mut bench.app;
        app.pointer_override = Some(Pointer { hidden: false, x: -30_000, y: -30_000 });
        let look = |app: &mut OverlayApp, process: bool| {
            let paths = app.paths.as_ref().expect("data");
            let look = Look::of(paths, Some(process));
            app.channel.take(paths, look.clone());
            look
        };
        let followed = |app: &OverlayApp| {
            let paths = app.paths.as_ref().expect("data");
            paths.forget_channel_memos();
            paths.test_channel()
        };

        look(app, false);
        run_frame(app, &ctx);
        assert!(app.channel_buttons.is_empty(), "no game: no question");

        played("PTU", std::time::SystemTime::now());
        let looks = [look(app, true), look(app, true)];
        for seen in &looks {
            assert_eq!(seen.installed.len(), 2, "{looks:?}");
            assert_eq!(seen.current.as_deref(), Some("LIVE"), "{looks:?}");
            assert_eq!(seen.running.as_deref(), Some("PTU"), "{looks:?}");
        }
        let sections = app.settings.sections;
        app.settings.sections = sections.with(Section::Channel, false);
        run_frame(app, &ctx);
        assert!(app.channel_buttons.is_empty(), "the part is switched off");
        app.settings.sections = sections.with(Section::Channel, true);
        run_frame(app, &ctx);
        run_frame(app, &ctx);
        assert_eq!(app.channel_buttons.len(), 2, "switch and do not ask again: {:?}", app.channel.offer());
        assert_eq!(followed(app), None, "asking switches nothing");

        app.settings.click_through = true;
        let yes = app.channel_buttons[0];
        let on = app.on_screen(yes, ctx.pixels_per_point());
        app.pointer_override = Some(Pointer { hidden: false, x: on.x + on.w / 2, y: on.y + on.h / 2 });
        run_frame(app, &ctx);
        assert!(!app.passing, "the button takes the mouse with the lock closed");
        app.pointer_override = Some(Pointer { hidden: false, x: -30_000, y: -30_000 });
        run_frame(app, &ctx);
        assert!(app.passing, "beside the buttons the clicks go to the game");
        app.settings.click_through = false;

        let at = app.channel_buttons[0].center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)], Vec::new()] {
            let info = egui::ViewportInfo { native_pixels_per_point: Some(2.0), ..Default::default() };
            let input = egui::RawInput {
                viewports: std::iter::once((egui::ViewportId::ROOT, info)).collect(),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| app.frame(ui));
            out.textures_delta.clear();
        }
        assert_eq!(followed(app), Some("PTU"), "the click switches");
        run_frame(app, &ctx);
        assert!(app.channel_buttons.is_empty(), "answered");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A click on the line about an answer asks the main window for the own reports, through the frame of the
    /// program.
    #[test]
    fn a_click_on_the_line_about_an_answer_asks_the_main_window_for_the_reports() {
        use versekit_core::my_reports::{Entry, List};
        let _screens = screen::fixed(laptop());
        let root = scratch("meldung-klick");
        let data = root.join("data");
        std::fs::create_dir_all(&data).expect("folder");
        let (root, data) = (root.to_string_lossy().into_owned(), data.to_string_lossy().into_owned());
        let vars = [(versekit_core::envvars::ENV_HOME, data.as_str()), ("HOME", root.as_str())];
        let host = Host::new(versekit_core::pypath::Flavor::native(), &vars, &root).with_drives(&[]);
        let paths = Paths::new(host.clone());
        let target = versekit_core::report_send::Target::from_host(&host);
        let mut list = List::load(&paths, &target).expect("list");
        let entry = Entry { number: "VK-1".into(), sent: true, answers: 1, title: "Karte".into(), ..Entry::default() };
        list.entries = vec![entry];
        list.save(&paths).expect("saved");
        let args = Args {
            game: true,
            probe: Some("probe.txt".into()),
            main_program: Some(std::path::PathBuf::from("versekit-test.exe")),
            counter: Some("im_bildfaden".into()),
            ..Args::default()
        };
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let mut bench = bench_at(args, true, Some(paths), 2.0);
        let app = &mut bench.app;
        app.pointer_override = Some(Pointer { hidden: false, x: -30_000, y: -30_000 });
        // Without a window system the info bar is drawn into this very picture and lies over the line.
        app.settings.info_bar = false;
        app.file_settings.info_bar = false;
        let frame = |app: &mut OverlayApp, events: Vec<egui::Event>| {
            let info = egui::ViewportInfo { native_pixels_per_point: Some(2.0), ..Default::default() };
            let input = egui::RawInput {
                viewports: std::iter::once((egui::ViewportId::ROOT, info)).collect(),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| app.frame(ui));
            out.textures_delta.clear();
            out.shapes
        };
        for _ in 0..3 {
            frame(app, Vec::new());
        }
        let line = language::t("ov_meldung_zeile");
        let at = frame(app, Vec::new())
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(text) if text.galley.text() == line => Some(text.visual_bounding_rect().center()),
                _ => None,
            })
            .expect("the line is drawn");
        app.pending_page = None;
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for events in [vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)], Vec::new()] {
            frame(app, events);
        }
        assert!(matches!(app.pending_page, Some((Signal::OpenReports, _))), "{:?}", app.pending_page.map(|p| p.0));
    }

    /// The info bar stands over the running game at first and goes and comes with its switch; the lock of the
    /// overlay locks it too and opens it again: one switch for both windows.
    #[test]
    fn the_lock_of_the_overlay_locks_the_info_bar_too() {
        let _screens = screen::fixed(laptop());
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let mut bench = bench_at(Args { game: true, ..Args::default() }, true, None, 2.0);
        let app = &mut bench.app;
        // A pointer of its own, shown and far from the bar: the real one of the computer may be hidden (a game, a
        // film), and a hidden pointer lets the clicks through the bar on its own.
        app.pointer_override = Some(Pointer { hidden: false, x: -30_000, y: -30_000 });
        run_frame(app, &ctx);
        assert!(app.info.shown(), "on by default while the game runs");
        app.settings.info_bar = false;
        run_frame(app, &ctx);
        assert!(!app.info.shown(), "switched off: gone");
        app.settings.info_bar = true;
        run_frame(app, &ctx);
        assert!(app.info.shown() && !app.info.passing(), "on, lock open: the bar takes the mouse");
        app.act(&ctx, Action::Lock);
        run_frame(app, &ctx);
        assert!(app.settings.click_through && app.info.passing(), "the lock of the overlay closes the bar too");
        app.act(&ctx, Action::Lock);
        run_frame(app, &ctx);
        assert!(!app.settings.click_through && !app.info.passing(), "and opens it again");
        app.settings.info_bar = false;
        run_frame(app, &ctx);
        assert!(!app.info.shown(), "switched off: gone");
    }

    /// The info bar shows without the game by default; whoever switched that off gets a bar that waits hidden.
    #[test]
    fn the_info_bar_shows_without_the_game_unless_the_player_switched_that_off() {
        let _screens = screen::fixed(laptop());
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let mut bench = bench_at(Args::default(), false, None, 2.0);
        let app = &mut bench.app;
        assert!(app.settings.info_bar && app.settings.info_bar_always, "the defaults: on, also without the game");
        run_frame(app, &ctx);
        assert!(app.info.shown(), "no game, nothing chosen: the bar shows");
        app.settings.info_bar_always = false;
        run_frame(app, &ctx);
        assert!(!app.info.shown(), "switched off without the game: the bar waits hidden");
    }

    /// Without the game the overlay waits hidden, and the pointer on its place neither opens it nor gets a hint; with
    /// the game it is there, and with its switch on it is there without the game too.
    #[test]
    fn the_overlay_waits_hidden_while_the_game_does_not_run() {
        let _screens = screen::fixed(laptop());
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        let app = &mut bench.app;
        app.settings.auto_through = false;
        app.settings.overlay_always = false;
        let on_it = |app: &OverlayApp| Some(Pointer { hidden: false, x: app.current.x + 4, y: app.current.y + 4 });
        for _ in 0..3 {
            run_frame(app, &ctx);
        }
        assert!(app.waits_hidden(), "no game: hidden");
        app.pointer_override = on_it(app);
        run_frame(app, &ctx);
        let now = app.now();
        assert_eq!(app.vis.shown(now), Shown::Strip, "the pointer on its place does not open a hidden overlay");
        app.pointer_override = None;
        app.vis.set_game(true);
        for _ in 0..3 {
            run_frame(app, &ctx);
        }
        assert!(!app.waits_hidden(), "the game runs: it is there");
        app.pointer_override = on_it(app);
        run_frame(app, &ctx);
        let now = app.now();
        assert_eq!(app.vis.shown(now), Shown::Open, "the pointer on the strip opens it");
        app.pointer_override = None;
        app.vis.set_game(false);
        assert!(app.waits_hidden(), "the game ended: hidden again");
        app.settings.overlay_always = true;
        assert!(!app.waits_hidden(), "asked for without the game: it is there");
    }

    /// The size of the overlay makes only the overlay larger, the size of the bar only the bar: the context draws at
    /// the overlay's size, the bar's viewport at its own relative to it, and the open place grows in its corner and
    /// stays on the work area. Back at 100 % both are as before.
    #[test]
    fn each_size_makes_only_its_own_window_larger() {
        use versekit_ui::viewport_zoom::factor_of;
        let _screens = screen::fixed(laptop());
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let mut bench = bench_at(Args { game: true, ..Args::default() }, true, None, 2.0);
        let app = &mut bench.app;
        let corner = Layout { corner: Corner::TopRight, bar: BarSide::Top };
        (app.settings.info_bar, app.file_settings.info_bar) = (true, true);
        (app.settings.layout, app.file_settings.layout) = (corner, corner);
        app.last_open = Rect::new(3420 - 700 - 8, 78, 700, 400);
        let sizes = |app: &mut OverlayApp, overlay: i64, bar: i64| {
            app.file_settings.size_percent = overlay;
            app.file_settings.info_bar_size_percent = bar;
            app.adopt_settings();
            app.apply_zoom(&ctx);
            run_frame(app, &ctx);
            run_frame(app, &ctx);
        };
        sizes(app, 150, 200);
        let bar = app.info.id();
        assert_eq!(ctx.zoom_factor(), versekit_ui::window_zoom(app.points, 150), "the overlay at its size");
        assert_eq!(factor_of(&ctx, bar), 200.0 / 150.0, "the bar at its own, over the overlay's");
        assert_eq!(factor_of(&ctx, egui::ViewportId::ROOT), 1.0, "the overlay has nothing of the bar's");
        let open = app.last_open;
        assert_eq!((open.w, open.h), (1050, 600), "the open place grew with it");
        assert_eq!((open.right(), open.y), (3420 - 8, 78), "in its corner");
        assert!(Rect::new(0, 70, 3420, 2034).holds(open), "on the work area: {open:?}");
        // Only the bar larger: the overlay is as large as the main window, the bar twice.
        sizes(app, 100, 200);
        assert_eq!(ctx.zoom_factor(), versekit_ui::window_zoom(app.points, 100));
        assert_eq!(factor_of(&ctx, bar), 2.0);
        assert_eq!((app.last_open.w, app.last_open.h), (700, 400), "back to the size it had");
        sizes(app, 100, 100);
        assert_eq!(factor_of(&ctx, bar), 1.0, "both as the main window again");
    }

    /// Two running contracts in the largest text on a small screen (1366 × 768 points, the task bar below): the open
    /// overlay grows by itself until they stand whole, away from its anchored edge and wholly on the work area,
    /// never past it; the place the player chose stays what is remembered, and once the contracts are gone the window
    /// is as it was.
    #[test]
    fn the_overlay_grows_with_its_contracts_and_stays_on_a_small_screen() {
        let small =
            || Setup { scale: 2.0, primary: 0, monitors: vec![monitor((0, 0, 2732, 1536), (0, 0, 2732, 1456))] };
        let _screens = screen::fixed(small());
        let work = Rect::new(0, 0, 2732, 1456);
        let goals: Vec<String> = (1..=4).map(|n| format!("Ziel {n} mit einem etwas längeren Wortlaut")).collect();
        let contract = |n: usize| ContractLine {
            bounty: None,
            contract: None,
            title: format!("Auftrag {n}"),
            text: Message::Plain(format!("Auftrag {n}  →  Baupläne 1/3 · dir fehlt: Helm")),
            goals: goals.clone(),
            steps: None,
            grey: false,
            count: 1,
            complete: false,
        };
        let layouts = [
            (Layout { corner: Corner::TopLeft, bar: BarSide::Top }, Rect::new(16, 16, 900, 500)),
            (
                Layout { corner: Corner::BottomRight, bar: BarSide::Bottom },
                Rect::new(2732 - 900 - 16, 1456 - 500 - 16, 900, 500),
            ),
        ];
        for (layout, chosen) in layouts {
            let ctx = egui::Context::default();
            versekit_ui::install(&ctx);
            let mut bench = bench_at(Args { game: true, ..Args::default() }, true, None, 2.0);
            let app = &mut bench.app;
            app.points = versekit_core::font_size::POINTS_RANGE.1;
            app.apply_zoom(&ctx);
            (app.settings.layout, app.file_settings.layout) = (layout, layout);
            // The tabs are on from the start: the tab of the contracts is the one that grows with them.
            app.settings.panes.chosen = versekit_core::overlay_tabs::Pane::Contracts;
            (app.current, app.last_open, app.canvas) = (chosen, chosen, chosen);
            app.placed_for = None;
            for _ in 0..3 {
                run_frame(app, &ctx);
            }
            // The place as its corner puts it: what the player has.
            let chosen = app.current;
            assert_eq!(app.last_open, chosen, "{layout:?}: nothing runs, nothing grows");
            app.contracts = vec![contract(1), contract(2)];
            for _ in 0..8 {
                run_frame(app, &ctx);
            }
            let grown = app.current;
            assert!(grown.h > chosen.h, "{layout:?}: the window grew: {grown:?}");
            assert!(work.holds(grown), "{layout:?}: on the work area: {grown:?}");
            assert_eq!(app.last_open, chosen, "{layout:?}: the chosen place stays what is remembered");
            match layout.bar {
                BarSide::Top => assert_eq!(grown.y, chosen.y, "{layout:?}: at the top it grows downwards"),
                BarSide::Bottom => assert_eq!(grown.bottom(), chosen.bottom(), "{layout:?}: at the bottom upwards"),
            }
            let settled = app.current;
            run_frame(app, &ctx);
            assert_eq!(app.current, settled, "{layout:?}: it settles and does not tremble");
            // Many contracts: never past the work area.
            app.contracts = (1..=8).map(contract).collect();
            for _ in 0..8 {
                run_frame(app, &ctx);
            }
            assert!(work.holds(app.current), "{layout:?}: {:?}", app.current);
            assert_eq!(app.current.h, work.h - 2 * overlay::EDGE, "{layout:?}: as high as the screen allows");
            // At the edge of the screen the growth stops too and nothing asks for frames any more.
            assert!(app.grow <= overlay::growth_room(app.last_open, work), "{layout:?}: grow {}", app.grow);
            let full = (app.current, app.grow);
            run_frame(app, &ctx);
            assert_eq!((app.current, app.grow), full, "{layout:?}: at the edge it settles");
            // Gone: back to the chosen place.
            app.contracts.clear();
            for _ in 0..4 {
                run_frame(app, &ctx);
            }
            assert_eq!((app.current, app.grow), (chosen, 0), "{layout:?}: back as it was");
        }
    }

    /// A frame without a window: a new corner reaches the window system as the place and size
    /// of the window in the points of egui, which the window system multiplies by the native
    /// scale and the zoom (the text size of the settings is a zoom), on the screen, and nothing
    /// is sent while nothing changed. (Windows moves a window with a handle itself, see `set_window`;
    /// this one has none.)
    #[test]
    fn a_new_corner_moves_the_window_on_the_screen() {
        for zoom in [1.0, 1.45] {
            let _screens = screen::fixed(laptop());
            let ctx = egui::Context::default();
            versekit_ui::install(&ctx);
            ctx.set_zoom_factor(zoom);
            let mut bench = bench_at(Args { game: true, ..Args::default() }, true, None, 2.0);
            let app = &mut bench.app;
            run_frame(app, &ctx);
            let before = run_frame(app, &ctx);
            assert!(!before.iter().any(|c| matches!(c, ViewportCommand::OuterPosition(_))), "{before:?}");
            app.apply_control(Control {
                corner: Some("unten-rechts".into()),
                bar: Some("unten".into()),
                ..Control::default()
            });
            let sent = run_frame(app, &ctx);
            let place =
                sent.iter().find_map(|c| if let ViewportCommand::OuterPosition(p) = c { Some(*p) } else { None });
            let size = sent.iter().find_map(|c| if let ViewportCommand::InnerSize(s) = c { Some(*s) } else { None });
            let (place, size) = (place.expect("the window was moved"), size.expect("and sized"));
            // What the window system makes of it (egui-winit): points times native scale times zoom.
            let ppp = 2.0 * zoom;
            assert_eq!(ctx.pixels_per_point(), ppp, "the scale this test assumes");
            let window = Rect::new(
                (place.x * ppp).round() as i32,
                (place.y * ppp).round() as i32,
                (size.x * ppp).round() as i32,
                (size.y * ppp).round() as i32,
            );
            assert_eq!(window, app.canvas, "zoom {zoom}: what was sent is the window the overlay has");
            let screen = Rect::new(0, 70, 3420, 2034);
            assert!(screen.holds(window), "zoom {zoom}: {window:?} lies on the work area");
            assert_eq!(window.right(), 3420 - 8, "in the corner at the right");
            assert_eq!(window.bottom(), 70 + 2034 - 8, "at the bottom, above the dock");
        }
    }

    /// The numbers of a trace from the Mac of the dev machine (area y 70, scale 2 times a text zoom of 1.18): the
    /// pointer rests on the gear, and the hint window stood 8 pixels under an anchor that lay 70 pixels above the
    /// gear: the overlay believed its window to stand at the top of the screen, macOS had moved it below the menu
    /// bar and said nothing. The overlay learns where the system has its window (as it does on Windows and X11), and
    /// the anchor lies under the pointer; the hint stands under the real gear and covers no button.
    #[test]
    fn the_anchor_lies_where_the_system_has_the_window_not_where_it_was_asked_to_be() {
        let _screens = screen::fixed(laptop());
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let zoom = 2.3636364 / 2.0;
        ctx.set_zoom_factor(zoom);
        let mut bench = bench_at(Args { game: true, ..Args::default() }, true, None, 2.0);
        let app = &mut bench.app;
        let info = egui::ViewportInfo { native_pixels_per_point: Some(2.0), ..Default::default() };
        let frame = |app: &mut OverlayApp, time: f64, event: Option<egui::Event>| {
            let input = egui::RawInput {
                viewports: std::iter::once((egui::ViewportId::ROOT, info.clone())).collect(),
                time: Some(time),
                events: event.into_iter().collect(),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| app.frame(ui));
            out.textures_delta.clear();
        };
        frame(app, 0.0, None);
        app.apply_control(Control {
            corner: Some("oben-links".into()),
            bar: Some("unten".into()),
            ..Control::default()
        });
        for n in 0..3 {
            frame(app, f64::from(n) * 0.1, None);
        }
        // The overlay believes its window stands at the very top of the screen; macOS has put it below the menu bar.
        let believed = app.canvas;
        for r in [&mut app.canvas, &mut app.current, &mut app.last_open] {
            r.y = 0;
        }
        let real = Rect::new(believed.x, 70, believed.w, believed.h);
        app.window_override = Some(real);
        app.place_sent = None;
        let ppp = ctx.pixels_per_point();
        assert!((ppp - 2.3636364).abs() < 1e-3, "the scale of the trace: {ppp}");
        let gear = app.buttons.iter().find(|(a, _)| *a == Action::Overview).map(|(_, r)| *r).expect("gear");
        let c = gear.center();
        // The pointer is where the gear really is: the window of the system plus the point of the gear.
        let (px, py) = (real.x + (c.x * ppp) as i32, real.y + (c.y * ppp) as i32);
        app.pointer_override = Some(Pointer { hidden: false, x: px, y: py });
        let mut time = 1.0;
        for n in 0..10 {
            time += 0.3;
            frame(app, time, (n == 0).then_some(egui::Event::PointerMoved(c)));
        }
        assert_eq!((app.canvas.x, app.canvas.y), (real.x, real.y), "the overlay follows the window of the system");
        let told = app.hint_rect.expect("the hint says where its symbol is");
        let symbol = Rect::new(
            app.canvas.x + (told.min.x * ppp).round() as i32,
            app.canvas.y + (told.min.y * ppp).round() as i32,
            (told.width() * ppp).round() as i32,
            (told.height() * ppp).round() as i32,
        );
        assert!(symbol.contains(px, py), "the anchor {symbol:?} lies under the pointer ({px},{py})");
        let hint = app.hint_window.window().expect("the hint window");
        assert!(!hint.overlaps(symbol), "{hint:?} covers the gear {symbol:?}");
        assert!(hint.y >= symbol.bottom(), "the hint stands under the gear: {hint:?} under {symbol:?}");
    }

    /// The pointer sweeps over every button of the bar, as a hand does, on the retina laptop with the overlay in each
    /// corner and the bar at either side, at two text sizes: the window of the hint stands wholly on the screen and
    /// never on the symbol the pointer is on.
    #[test]
    fn the_hint_stays_off_every_button_of_the_bar_on_the_retina_laptop() {
        let layouts = [
            ("oben-links", "unten"),
            ("oben-links", "oben"),
            ("oben-rechts", "unten"),
            ("oben-rechts", "oben"),
            ("unten-links", "unten"),
            ("unten-links", "oben"),
            ("unten-rechts", "unten"),
            ("unten-rechts", "oben"),
        ];
        // The retina laptop, and the scales of Windows screens: 125 %, 150 % and 200 % (1920 x 1080 points, and 4K).
        let screens = [
            (2.0f32, (2880, 1864), (0, 76, 2880, 1788)),
            (1.5, (2880, 1620), (0, 0, 2880, 1572)),
            (1.25, (2400, 1350), (0, 0, 2400, 1310)),
            (2.0, (3840, 2160), (0, 0, 3840, 2112)),
        ];
        for ((native, area, work_area), zoom) in screens.into_iter().flat_map(|s| [(s, 1.0f32), (s, 1.45)]) {
            for (corner, bar) in layouts {
                let setup =
                    Setup { scale: native, primary: 0, monitors: vec![monitor((0, 0, area.0, area.1), work_area)] };
                let _screens = screen::fixed(setup);
                let ctx = egui::Context::default();
                versekit_ui::install(&ctx);
                ctx.set_zoom_factor(zoom);
                let mut bench = bench_at(Args { game: true, ..Args::default() }, true, None, native);
                let app = &mut bench.app;
                let info = egui::ViewportInfo { native_pixels_per_point: Some(native), ..Default::default() };
                let frame = |app: &mut OverlayApp| {
                    let input = egui::RawInput {
                        viewports: std::iter::once((egui::ViewportId::ROOT, info.clone())).collect(),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| app.frame(ui));
                    out.textures_delta.clear();
                };
                frame(app);
                app.apply_control(Control { corner: Some(corner.into()), bar: Some(bar.into()), ..Control::default() });
                for _ in 0..3 {
                    frame(app);
                }
                let ppp = ctx.pixels_per_point();
                let work = work_at(0, 0);
                let mut clock = 0.0;
                let buttons: Vec<egui::Rect> = app.buttons.iter().map(|(_, r)| *r).collect();
                assert!(buttons.len() >= 6, "the buttons of the bar are there: {}", buttons.len());
                for button in buttons {
                    let c = button.center();
                    let (x, y) = (app.canvas.x + (c.x * ppp) as i32, app.canvas.y + (c.y * ppp) as i32);
                    app.pointer_override = Some(Pointer { hidden: false, x, y });
                    for n in 0..8 {
                        clock += 0.3;
                        let input = egui::RawInput {
                            viewports: std::iter::once((egui::ViewportId::ROOT, info.clone())).collect(),
                            time: Some(clock),
                            events: if n == 0 { vec![egui::Event::PointerMoved(c)] } else { vec![] },
                            ..Default::default()
                        };
                        let mut out = ctx.run_ui(input, |ui| app.frame(ui));
                        out.textures_delta.clear();
                    }
                    let what = format!("zoom {zoom} {corner}/{bar} pointer ({x},{y})");
                    let hint = app.hint_window.window().unwrap_or_else(|| panic!("{what}: no hint window"));
                    let on_screen = |r: egui::Rect| {
                        Rect::new(
                            app.canvas.x + (r.min.x * ppp).round() as i32,
                            app.canvas.y + (r.min.y * ppp).round() as i32,
                            (r.width() * ppp).round() as i32,
                            (r.height() * ppp).round() as i32,
                        )
                    };
                    // What the pointer is on (the button; the grip no longer lies over one): the hint has to say
                    // where that is, and the window of the hint keeps off it.
                    let told = app.hint_rect.unwrap_or_else(|| panic!("{what}: the hint does not say where it is"));
                    assert!(told.contains(c), "{what}: {told:?} is not where the pointer is ({c:?})");
                    let symbol = on_screen(told);
                    assert!(work.holds(hint), "{what}: {hint:?} runs off {work:?}");
                    assert!(!hint.overlaps(symbol), "{what}: {hint:?} covers the symbol {symbol:?}");
                }
            }
        }
    }

    /// What the window and the region do in the step of each pointer position of a drag at the
    /// grip, as the frame does them: how often the window got a new size, and per step the part
    /// the overlay shows, the part the region holds and the window.
    fn resize_steps(layout: Layout, counter: Option<&str>, drag: bool) -> (usize, Vec<(Rect, Rect, Rect)>) {
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let args = Args { counter: counter.map(String::from), ..Args::default() };
        let mut bench = bench_at(args, false, None, 2.0);
        let app = &mut bench.app;
        app.settings.layout = layout;
        let start = Rect::new(1200, 600, 700, 400);
        (app.current, app.last_open, app.canvas) = (start, start, start);
        if drag {
            app.drag = Some((Drag::Resize, (0, 0), start));
        } else {
            // Without a drag the window is the whole screen, so that only the region differs.
            app.canvas = Rect::new(0, 0, 3420, 2214);
        }
        let shown = start.relative_to(app.canvas.x, app.canvas.y);
        (app.painted, app.region) = (shown, Some(shown));
        let (mut resizes, mut steps) = (0, Vec::new());
        // Out, back in, far out, in beyond where it began, and out to the left and up.
        for (x, y) in [(1960, 1060), (2400, 1300), (2000, 1100), (3300, 2000), (1800, 900), (1100, 500)] {
            app.drag_to(&ctx, Drag::Resize, (0, 0), start, Pointer { hidden: false, x, y });
            let canvas = if drag { app.canvas_needed(&ctx, Shown::Open) } else { app.canvas };
            let changed = canvas != app.canvas;
            if changed {
                resizes += 1;
                app.apply_canvas(canvas);
            }
            let visible = app.current.relative_to(app.canvas.x, app.canvas.y);
            let region = app.region_wanted(&ctx, changed, visible).unwrap_or(visible);
            app.region = Some(region);
            steps.push((visible, region, app.canvas));
        }
        (resizes, steps)
    }

    /// Resized at the grip, the window keeps its size once it spans what the drag reaches and
    /// the region has the size of the pointer's step already. Counter checks: a window sized to
    /// the part resizes on every step; the same steps outside a drag give the part up late.
    #[test]
    fn a_resize_at_the_grip_moves_the_region_and_leaves_the_window_its_size() {
        let _screens = screen::fixed(laptop());
        let corners = [Corner::TopLeft, Corner::BottomRight, Corner::Free];
        for corner in corners {
            let layout = Layout { corner, bar: BarSide::Top };
            let (resizes, steps) = resize_steps(layout, None, true);
            assert_eq!(resizes, 1, "{corner:?}: sized once, at the first step, not with every step");
            let window = steps[0].2;
            for (n, (visible, region, canvas)) in steps.iter().enumerate() {
                assert_eq!(*canvas, window, "{corner:?} step {n}: the window keeps its size");
                assert_eq!(region, visible, "{corner:?} step {n}: the region has the part of this step");
                assert!(Rect::new(0, 0, window.w, window.h).holds(*visible), "{corner:?} step {n}: inside the window");
            }
            let (resizes, _) = resize_steps(layout, Some("groesse"), true);
            assert!(resizes > 1, "{corner:?}: the counter check sizes the window with more than one step");
            let (_, late) = resize_steps(layout, None, false);
            assert!(
                late.iter().any(|(visible, region, _)| region != visible),
                "{corner:?}: outside a drag the region gives a part up late"
            );
        }
    }

    /// A place sent to the window system takes a moment to arrive: meanwhile the window standing where it
    /// was is no move of the system; once it is late, or nothing was sent, a difference is one.
    #[test]
    fn a_place_on_its_way_is_no_move_of_the_system() {
        let canvas = Rect::new(500, 300, 400, 200);
        let old = Rect::new(100, 80, 400, 200);
        assert_eq!(system_move(old, canvas, Some(Duration::from_millis(200))), None, "on its way");
        assert_eq!(system_move(old, canvas, Some(PLACE_ARRIVES)), Some((-400, -220)), "too late: the system placed it");
        assert_eq!(system_move(old, canvas, None), Some((-400, -220)), "nothing sent: the system moved it");
        assert_eq!(system_move(canvas, canvas, None), None, "where it was put");
        assert_eq!(system_move(Rect::default(), canvas, None), None, "nothing known about the window");
    }

    /// A frame follows a move of the system only once the place it sent had its time to arrive.
    #[test]
    fn the_frame_follows_the_system_only_after_the_place_sent_arrived_or_is_late() {
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        let start = (app.current, app.last_open, app.canvas);
        // Without a window the system tells no place: nothing moves.
        app.place_sent = Some(Instant::now());
        app.follow_system_move();
        assert_eq!((app.current, app.last_open, app.canvas), start);
        assert!(app.place_sent.is_some(), "still on its way");
    }

    /// Where the window manager places the window by itself (KWin and the on-screen display), its move is not
    /// taken as the overlay's place: the overlay and the place it remembers stay where they were.
    #[test]
    fn a_window_the_window_manager_placed_is_not_followed() {
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        let start = (app.current, app.last_open, app.canvas);
        let moved = Rect::new(app.canvas.x - 400, app.canvas.y + 300, app.canvas.w.max(1), app.canvas.h.max(1));
        app.window_override = Some(moved);
        app.system_places = true;
        app.place_sent = None;
        app.follow_system_move();
        assert_eq!((app.current, app.last_open, app.canvas), start, "placed by KWin");
        app.system_places = false;
        app.follow_system_move();
        assert_eq!((app.canvas.x, app.canvas.y), (moved.x, moved.y), "elsewhere the system move is followed");
    }

    #[test]
    fn the_window_commands_are_points() {
        let [place, size] = window_commands(Rect::new(2406, 1566, 1418, 578), 2.0);
        assert!(matches!(place, ViewportCommand::OuterPosition(p) if p == egui::pos2(1203.0, 783.0)));
        assert!(matches!(size, ViewportCommand::InnerSize(s) if s == egui::vec2(709.0, 289.0)));
        let [place, _] = window_commands(Rect::new(-250, -10, 100, 100), 1.25);
        assert!(matches!(place, ViewportCommand::OuterPosition(p) if p == egui::pos2(-200.0, -8.0)));
    }

    #[test]
    fn a_control_request_changes_what_the_running_overlay_does() {
        let mut bench = bench(Args { game: true, ..Args::default() }, false, None);
        let app = &mut bench.app;
        assert!(app.vis.game(), "started with the game counted as running");
        assert_eq!(app.update, None);
        app.apply_control(Control {
            game: Some(false),
            update: Some("5.0.1".into()),
            corner: Some("unten-rechts".into()),
            bar: Some("unten".into()),
            mode: Some("popup".into()),
            seconds: Some(9),
            ..Control::default()
        });
        assert!(!app.vis.game(), "the game switch takes effect at once");
        assert_eq!(app.update.as_deref(), Some("5.0.1"));
        assert_eq!(app.settings.layout.corner, Corner::BottomRight);
        assert_eq!(app.settings.layout.bar, BarSide::Bottom);
        assert_eq!(app.settings.mode, Mode::Popup);
        assert_eq!(app.settings.popup_seconds, 9);
        // A game found by the watch does not undo what was forced.
        bench.game.send(GameNews::Running(true)).expect("sent");
        bench.app.take_news();
        assert!(!bench.app.vis.game(), "the forced state wins over the system");
        // Every key gone: back to what the data say, and the real game counts again.
        bench.app.apply_control(Control::default());
        assert!(bench.app.vis.game(), "the real game state is back");
        assert_eq!(bench.app.update, None);
        assert_eq!(bench.app.settings, Settings::default());
    }

    #[test]
    fn the_newest_request_in_the_channel_is_taken_in_the_frame() {
        let mut bench = bench(Args::default(), false, None);
        bench.control.send(Control { update: Some("5.0.1".into()), ..Control::default() }).expect("sent");
        bench.control.send(Control { update: Some("5.2.0".into()), ..Control::default() }).expect("sent");
        bench.app.take_control();
        assert_eq!(bench.app.update.as_deref(), Some("5.2.0"), "the newest request wins");
        bench.app.take_control();
        assert_eq!(bench.app.update.as_deref(), Some("5.2.0"), "nothing new, nothing changes");
    }

    #[test]
    fn a_change_made_here_and_not_yet_read_back_survives_a_control_request() {
        let mut bench = bench(Args::default(), false, None);
        // The user locked the overlay; the file thread has not read the setting back yet.
        bench.app.settings.click_through = true;
        bench.app.apply_control(Control { mode: Some("popup".into()), ..Control::default() });
        assert_eq!(bench.app.settings.mode, Mode::Popup);
        assert!(bench.app.settings.click_through, "the lock is not undone by a control request");
    }

    #[test]
    fn a_place_is_taken_when_asked_for_and_asked_for_again_only_with_a_new_number() {
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        let ask = |nr| Control {
            place: Some(Place::Given((300, 200, Some((100, 120))))),
            place_nr: nr,
            ..Control::default()
        };
        app.apply_control(ask(1));
        assert_eq!(app.last_open, Rect::new(100, 120, 300, 200), "the overlay went there");
        // The user dragged it away; a change of another switch must not pull it back.
        app.last_open = Rect::new(5, 6, 300, 200);
        app.apply_control(Control { game: Some(true), ..ask(1) });
        assert_eq!(app.last_open, Rect::new(5, 6, 300, 200));
        // The same place, asked for again with a new number: it goes there again.
        app.apply_control(ask(2));
        assert_eq!(app.last_open, Rect::new(100, 120, 300, 200));
    }

    #[test]
    fn the_remembered_place_is_taken_back_from_the_data() {
        let root = scratch("remembered");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        // A made-up computer: nothing of the shell the check runs in counts.
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        assert!(overlay::save_place(&paths, Rect::new(40, 50, 410, 330)));
        let mut bench = bench(Args::default(), false, Some(paths));
        bench
            .app
            .apply_control(Control { place: Some(Place::Given((300, 200, Some((100, 120))))), ..Control::default() });
        assert_eq!(bench.app.last_open, Rect::new(100, 120, 300, 200));
        bench.app.apply_control(Control { place: Some(Place::Remembered), place_nr: 1, ..Control::default() });
        assert_eq!(bench.app.last_open, Rect::new(40, 50, 410, 330), "back where the data say");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The bank the main window handed over: one line per account, then the queue or the pending own requests; the
    /// streamer mode covers the balances; the round of the first handing over is taken without a notice, every later
    /// round gives one; without a main window and after seven days nothing is shown.
    #[test]
    fn the_overlay_shows_the_bank_and_tells_new_queue_entries_once() {
        use versekit_core::basetool::bank::{self, Account, Bank, News, Queue, QueueEntry, Request};
        language::set_thread_language(language::Choice::De);
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        app.settings.sections = app.settings.sections.with(Section::Bank, true);
        app.main_alive = || true;
        let now = versekit_core::export::now_unix() as f64;
        assert!(app.bank_lines().is_empty(), "nothing handed over");
        let mut read = Bank {
            accounts: vec![Account {
                id: "a".into(),
                no: "KB-1".into(),
                name: "KRT".into(),
                balance: 1_250_000,
                ..Account::default()
            }],
            requests: vec![Request { id: "r".into(), status: "PENDING".into(), ..Request::default() }],
            open_cap: 20,
            ..Bank::default()
        };
        // A main window that ran a while already: its round is taken, not told.
        *app.bank.lock().unwrap() = bank::taken_over(&bank::handover(Some(&read), News { round: 4, count: 2 }, now));
        app.bank_news();
        assert!(app.notices.is_empty(), "the first handing over is no news");
        versekit_core::streamer::set_thread_active(Some(false));
        let lines: Vec<String> = app.bank_lines().into_iter().map(|(l, _)| l).collect();
        assert_eq!(lines, ["KB-1 KRT: 1.250.000 aUEC", "Bank: offene Anträge 1"]);
        versekit_core::streamer::set_thread_active(Some(true));
        assert!(!app.bank_lines()[0].0.contains("1.250.000"), "streamer mode covers the balance");
        versekit_core::streamer::set_thread_active(None);

        read.queue =
            Some(Queue { open: vec![QueueEntry { id: "q".into(), ..QueueEntry::default() }], ..Queue::default() });
        *app.bank.lock().unwrap() = bank::taken_over(&bank::handover(Some(&read), News { round: 5, count: 1 }, now));
        assert_eq!(app.bank_lines().last().map(|(l, _)| l.as_str()), Some("Bank: Warteschlange 1"));
        app.bank_news();
        assert_eq!(app.notices.len(), 1, "one notice");
        app.bank_news();
        assert_eq!(app.notices.len(), 1, "the same round: no second notice");

        // Handed over more than seven days ago: nothing shows.
        *app.bank.lock().unwrap() =
            bank::taken_over(&bank::handover(Some(&read), News { round: 5, count: 1 }, now - bank::KEEP - 60.0));
        assert!(app.bank_lines().is_empty());
        // The main window is gone: what it handed over goes.
        *app.bank.lock().unwrap() = bank::taken_over(&bank::handover(Some(&read), News { round: 5, count: 1 }, now));
        app.main_alive = || false;
        app.main_looked = None;
        app.bank_news();
        assert!(app.bank_lines().is_empty());
    }

    /// The switch "Kartellbank" takes only the balance lines away, and it is off without a setting: the line of the
    /// open requests, the line of the queue and the notice of new queue entries stay.
    #[test]
    fn the_bank_balances_have_their_own_switch_and_the_requests_and_the_news_stay() {
        use versekit_core::basetool::bank::{self, Account, Bank, News, Queue, QueueEntry, Request};
        language::set_thread_language(language::Choice::De);
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        app.main_alive = || true;
        assert!(!app.settings.sections.contains(Section::Bank), "off without a setting");
        let now = versekit_core::export::now_unix() as f64;
        let mut read = Bank {
            accounts: vec![Account {
                id: "a".into(),
                no: "KB-1".into(),
                name: "KRT".into(),
                balance: 1_250_000,
                ..Account::default()
            }],
            requests: vec![Request { id: "r".into(), status: "PENDING".into(), ..Request::default() }],
            open_cap: 20,
            ..Bank::default()
        };
        *app.bank.lock().unwrap() = bank::taken_over(&bank::handover(Some(&read), News { round: 4, count: 0 }, now));
        app.bank_news();
        let lines = |app: &OverlayApp| -> Vec<String> { app.bank_lines().into_iter().map(|(l, _)| l).collect() };
        // Off: no balance, the open requests stay.
        assert_eq!(lines(app), ["Bank: offene Anträge 1"]);
        // On: the balance stands above them.
        app.settings.sections = app.settings.sections.with(Section::Bank, true);
        assert_eq!(lines(app), ["KB-1 KRT: 1.250.000 aUEC", "Bank: offene Anträge 1"]);
        // Off again, with a queue and a new round: the queue line and the notice stay.
        app.settings.sections = app.settings.sections.with(Section::Bank, false);
        read.queue =
            Some(Queue { open: vec![QueueEntry { id: "q".into(), ..QueueEntry::default() }], ..Queue::default() });
        *app.bank.lock().unwrap() = bank::taken_over(&bank::handover(Some(&read), News { round: 5, count: 1 }, now));
        assert_eq!(lines(app), ["Bank: Warteschlange 1"]);
        app.bank_news();
        assert_eq!(app.notices.len(), 1, "the notice of new queue entries does not depend on the switch");
    }

    /// "Die Einheit sucht: …" stands under the signature line when the unit wants one of the ores behind it, as the
    /// main window handed the demand over; no signature line, no wanted ore or no demand: no line.
    #[test]
    fn the_overlay_names_what_the_unit_wants_of_the_ores_behind_the_signature() {
        use versekit_core::signature_window::Text;
        let mut bench = bench(Args::default(), false, None);
        let app = &mut bench.app;
        let text = Text { material: "2× Agricium".into(), number: "8,420".into(), known: true };
        let handed = demand::handover(&[Material {
            name: "Agricium".into(),
            raw: vec!["Agricium (Ore)".into()],
            min_quality: 650,
            amount: 40.0,
            unit: "SCU".into(),
            source: String::new(),
        }]);
        assert_eq!(app.demand_line(), None, "nothing read yet");
        app.scanner.show_read(text.clone(), vec!["Agricium".into()], true);
        assert_eq!(app.demand_line(), None, "nothing handed over yet");
        *app.demand.lock().unwrap() = demand::taken_over(&handed);
        assert_eq!(app.demand_line().as_deref(), Some("Die Einheit sucht: 40 SCU Agricium (ab Q 650)"));
        app.scanner.show_read(text.clone(), vec!["Quantainium".into()], true);
        assert_eq!(app.demand_line(), None, "an ore the unit does not want");
        *app.demand.lock().unwrap() = demand::taken_over(&demand::handover(&[]));
        app.scanner.show_read(text, vec!["Agricium".into()], true);
        assert_eq!(app.demand_line(), None, "the demand went away (switched off, disconnected)");
    }

    /// „In die Mitte holen“ while the overlay runs: the main window forgets size and place and says so, and the
    /// running overlay stands in the middle of the main screen in the default size a start without them measures.
    #[test]
    fn a_forgotten_place_brings_the_running_overlay_to_the_middle_in_its_default_size() {
        let _screens = screen::fixed(laptop());
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let root = scratch("mitte");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let main_window = Paths::for_copy(host.clone(), &root.to_string_lossy()).expect("a copy");
        assert!(overlay::save_place(&main_window, Rect::new(1500, 900, 600, 400)));
        let args = || Args { game: true, counter: Some("im_bildfaden".into()), ..Args::default() };
        let mut running = bench_at(args(), true, Paths::for_copy(host.clone(), &root.to_string_lossy()), 2.0);
        let told = |bench: &Bench| bench.app.settings_told.store(true, Ordering::Relaxed);
        running.app.place_known = true;
        told(&running);
        run_frame(&mut running.app, &ctx);
        let moved = running.app.last_open;
        assert!(versekit_core::overlay::forget_place(&main_window));
        told(&running);
        run_frame(&mut running.app, &ctx);
        run_frame(&mut running.app, &ctx);
        // A start without a remembered size, for the default size the text heights give.
        let fresh_ctx = egui::Context::default();
        versekit_ui::install(&fresh_ctx);
        let mut fresh = bench_at(args(), true, None, 2.0);
        fresh.app.default_pending = true;
        run_frame(&mut fresh.app, &fresh_ctx);
        run_frame(&mut fresh.app, &fresh_ctx);
        let back = running.app.last_open;
        assert_ne!(back, moved, "the running overlay followed");
        assert_eq!(back, fresh.app.last_open, "the default size in the middle of the main screen");
        assert_eq!(back, centered_on_main((back.w, back.h)));
        assert!(running.app.place_changed.is_none(), "nothing remembered until the player moves it");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A setting of the search changed in the main window reaches the running overlay through its file thread,
    /// although the fresh read arrives frames after the main window told it.
    #[test]
    fn a_search_setting_changed_in_the_main_window_reaches_the_running_overlay() {
        use versekit_core::handle_query::cache::KEY_AFFILIATIONS;
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let root = scratch("suche-einst");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let copy = || Paths::for_copy(host.clone(), &root.to_string_lossy()).expect("a copy");
        let main_window = copy();
        assert!(main_window.set_setting(KEY_AFFILIATIONS, Value::int(1)));
        let mut running = bench(Args::default(), false, Some(copy()));
        running.app.files = Some(files::start(copy(), versekit_core::writeguard::state(), || {}));
        // The first read of the thread is taken here, the next one comes a second later.
        std::thread::sleep(std::time::Duration::from_millis(150));
        run_frame(&mut running.app, &ctx);
        assert_eq!(running.app.search.current_settings().affiliations, 1);
        assert!(main_window.set_setting(KEY_AFFILIATIONS, Value::int(2)));
        running.app.settings_told.store(true, Ordering::Relaxed);
        let deadline = Instant::now() + std::time::Duration::from_secs(5);
        while running.app.search.current_settings().affiliations != 2 && Instant::now() < deadline {
            run_frame(&mut running.app, &ctx);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(running.app.search.current_settings().affiliations, 2, "the overlay shows three organizations");
        running.app.files = None;
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Folded by hand at the last run: it starts folded, also while the game runs; the fold arrow writes what the
    /// player left it in (`eingeklappt`, as 4.12).
    #[test]
    fn the_overlay_starts_as_the_player_left_it_by_hand() {
        let root = scratch("eingeklappt");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        assert!(paths.set_setting(keys::FOLDED, Value::Bool(true)));
        let reading = Paths::new(paths.host.clone());
        let args = Args { counter: Some("im_bildfaden".into()), ..Args::default() };
        let mut folded = bench(args, true, Some(paths));
        let now = folded.app.now();
        assert_eq!(folded.app.vis.shown(now), Shown::Bar, "folded, although the game runs");
        let ctx = egui::Context::default();
        folded.app.act(&ctx, Action::Fold);
        assert_eq!(folded.app.vis.shown(now), Shown::Open);
        assert_eq!(folded_by_hand(&reading), Some(false), "opened by hand is remembered too");
        // Nothing written: it follows the game.
        let fresh = scratch("eingeklappt-nie");
        std::fs::create_dir_all(fresh.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &fresh.to_string_lossy()).with_drives(&[]);
        let mut open = bench(Args::default(), true, Paths::for_copy(host, &fresh.to_string_lossy()));
        let now = open.app.now();
        assert_eq!(open.app.vis.shown(now), Shown::Open, "with the game, as without a remembered state");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&fresh);
    }

    /// The choice clicked in the head of the contracts is kept, and one made in the settings window is taken over.
    #[test]
    fn what_stands_behind_a_contract_is_kept_and_read_again() {
        use versekit_core::live_contracts::Behind;
        let root = scratch("hinter-dem-auftrag");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        let settings_window = Paths::new(paths.host.clone());
        let args = Args { counter: Some("im_bildfaden".into()), ..Args::default() };
        let mut run = bench(args, true, Some(paths));
        let ctx = egui::Context::default();
        let saved = || settings_window.setting(keys::BEHIND_CONTRACT);
        assert_eq!(run.app.settings.contract_behind, Behind::Blueprints);
        run.app.choose_behind(Behind::Objective);
        assert_eq!(run.app.settings.contract_behind, Behind::Objective);
        let end = Instant::now() + Duration::from_secs(10);
        while saved().is_none() && Instant::now() < end {
            std::thread::yield_now();
        }
        assert_eq!(saved().as_deref(), Some("ziel"));
        assert!(settings_window.set_setting(keys::BEHIND_CONTRACT, Value::str("bauplaene")));
        run.app.settings_told.store(true, Ordering::Relaxed);
        run.app.refresh_settings(&ctx);
        assert_eq!(run.app.settings.contract_behind, Behind::Blueprints);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Switched off and on again in the settings: the line is back without a restart, with nought
    /// while nothing was booked today.
    #[test]
    fn the_switch_brings_the_line_earned_today_back_also_without_a_booking() {
        let root = scratch("heute-verdient-zurueck");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        let settings_window = Paths::for_copy(paths.host.clone(), &root.to_string_lossy()).expect("a copy");
        let args = Args { counter: Some("im_bildfaden".into()), ..Args::default() };
        let mut bench = bench(args, true, Some(paths));
        let app = &mut bench.app;
        let ctx = egui::Context::default();
        // The working out runs in a thread of its own: ask until it has answered.
        let line = |app: &mut OverlayApp| {
            let end = Instant::now() + Duration::from_secs(20);
            loop {
                let found = app.money_lines(None, Instant::now()).and_then(|lines| lines.earned);
                if found.is_some()
                    || (app.earned.pending.is_none() && app.earned.asked.is_some())
                    || Instant::now() > end
                {
                    return found;
                }
                std::thread::yield_now();
            }
        };
        assert_eq!(line(app).map(|earned| earned.net), Some(0), "switch on, nothing booked: the line stands");
        // The switch in the settings window writes the file and tells the overlay: off, then on again.
        assert!(settings_window.set_setting(keys::SHOW_EARNED_TODAY, Value::Bool(false)));
        app.settings_told.store(true, Ordering::Relaxed);
        app.refresh_settings(&ctx);
        assert!(app.money_lines(None, Instant::now()).and_then(|lines| lines.earned).is_none(), "off");
        assert!(settings_window.set_setting(keys::SHOW_EARNED_TODAY, Value::Bool(true)));
        app.settings_told.store(true, Ordering::Relaxed);
        app.refresh_settings(&ctx);
        assert!(app.settings.earned_today, "the switch is read again");
        assert_eq!(line(app).map(|earned| earned.net), Some(0), "the line is back without a restart");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Earned today and the balance of the log stand without telemetry; the live balance of the telemetry wins, and
    /// each line follows its own switch and the balance only stands once one was entered.
    #[test]
    fn earned_today_and_the_balance_of_the_log_stand_without_telemetry_and_the_live_balance_wins() {
        let root = scratch("geld-ohne-telemetrie");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        let args = Args { counter: Some("im_bildfaden".into()), ..Args::default() };
        let mut bench = bench(args, true, Some(paths));
        let app = &mut bench.app;
        let now = Instant::now();
        app.settings.sections = app.settings.sections.with(Section::Balance, true);
        app.earned.shown = Some(versekit_ui::earned_today::Earned { net: 1_000, ..Default::default() });
        // Worked out just now: no new working out replaces the made-up values below.
        app.earned.asked = Some(now);
        let line = |balance: f64| versekit_ui::earned_today::account_line(balance, language::current(), false);

        // No balance entered: earned today alone, no balance line.
        let lines = app.money_lines(None, now).expect("earned today without telemetry");
        assert_eq!(lines.earned.as_ref().map(|earned| earned.net), Some(1_000));
        assert!(lines.balance_log.is_none(), "no balance entered: nothing to show");

        // A balance entered: the line of the log, marked as such.
        app.earned.account = Some(1_250_000.0);
        let lines = app.money_lines(None, now).expect("lines");
        assert_eq!(lines.balance_log, Some(line(1_250_000.0)));
        assert!(lines.balance.is_none());

        // The telemetry gives its balance: the live one stands alone.
        let live = view::TelemetryLines { balance: Some("live".into()), ..Default::default() };
        let lines = app.money_lines(Some(live), now).expect("lines");
        assert_eq!((lines.balance.as_deref(), lines.balance_log.as_ref()), (Some("live"), None));
        assert!(lines.earned.is_some());

        // The switches: the balance off takes its line away, earned today off takes that one.
        app.settings.sections = app.settings.sections.with(Section::Balance, false);
        let lines = app.money_lines(None, now).expect("lines");
        assert!(lines.balance_log.is_none() && lines.earned.is_some());
        app.settings.sections = app.settings.sections.with(Section::Balance, true);
        app.settings.earned_today = false;
        let lines = app.money_lines(None, now).expect("lines");
        assert!(lines.earned.is_none() && lines.balance_log.is_some());
        app.settings.sections = app.settings.sections.with(Section::Balance, false);
        assert!(app.money_lines(None, now).is_none(), "both off: no lines");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_find_is_judged_by_the_switches_written_before_the_line_that_caused_it() {
        let dir = scratch("race");
        let file = dir.join(overlay_control::FILE);
        let mut bench = bench(Args { game: true, ..Args::default() }, false, None);
        bench.app.control_path = Some(file.to_string_lossy().into_owned());
        // The switches are written first, then the line: the find arrives at once after them.
        let control = Control { game: Some(true), mode: Some("popup".into()), seconds: Some(9), ..Control::default() };
        overlay_control::write(&file.to_string_lossy(), &control).expect("written");
        bench.news.send(News::Found).expect("sent");
        bench.app.take_news();
        assert_eq!(bench.app.settings.mode, Mode::Popup, "the mode was read before the find was judged");
        let now = bench.app.now();
        assert!(
            matches!(bench.app.vis.peek(now), Some(versekit_core::overlay::Peek::Closes(left)) if left > 8.0),
            "the pop-up opens for the seconds just written"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn popup_bench(events: versekit_core::overlay::Events) -> Bench {
        let mut bench = bench(Args::default(), false, None);
        bench.app.vis.set_mode(Mode::Popup);
        bench.app.settings.mode = Mode::Popup;
        bench.app.settings.events = events;
        bench
    }

    fn only(event: Event) -> versekit_core::overlay::Events {
        versekit_core::overlay::Events::default().with(Event::Blueprint, false).with(event, true)
    }

    #[test]
    fn a_chosen_event_opens_the_waiting_strip_and_one_not_chosen_does_not() {
        for event in [Event::Scanner, Event::Contract, Event::Refinery, Event::Workbench, Event::Catalog] {
            let mut on = popup_bench(only(event));
            on.news.send(News::Opens(event)).expect("sent");
            on.app.take_news();
            let now = on.app.now();
            assert_eq!(on.app.vis.shown(now), Shown::Open, "{event:?} chosen: opens");
            let mut off = popup_bench(versekit_core::overlay::Events::default());
            off.news.send(News::Opens(event)).expect("sent");
            off.app.take_news();
            let now = off.app.now();
            assert_eq!(off.app.vis.shown(now), Shown::Strip, "{event:?} not chosen: stays a strip");
        }
    }

    /// What the player caused by a key, a button or the tray is seen: the waiting strip opens with the status line,
    /// whatever events the player chose. A scan notice that becomes a hint row (no game in front) opens it too.
    #[test]
    fn what_the_player_caused_opens_the_waiting_strip() {
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        let now = bench.app.now();
        assert_eq!(bench.app.vis.shown(now), Shown::Strip, "waiting at first");
        bench.app.clear_by_key();
        let now = bench.app.now();
        assert_eq!(bench.app.vis.shown(now), Shown::Open, "the clearing is said and seen");
        assert!(matches!(&bench.app.status, Message::Phrase(p) if p.key == "ov_geleert"));
        let mut quiet = popup_bench(versekit_core::overlay::Events::default());
        quiet.app.show_scan_notice(&crate::picture::Outcome::Failed.notice());
        let now = quiet.app.now();
        assert_eq!(quiet.app.vis.shown(now), Shown::Open, "the notice as a row is seen");
    }

    /// A warning of the telemetry opens the waiting strip once per fall below its threshold, only where the player
    /// kept its event on, and not for a warning whose line is switched off.
    #[test]
    fn a_warning_of_the_telemetry_opens_the_waiting_strip_once_per_fall() {
        use versekit_core::telemetry::{Link, State, sample};
        let at = Instant::now();
        let state_of = |health: f32, hunger: f32, thirst: f32| {
            let mut state = State::default();
            for message in sample::on_foot_with(health, hunger, thirst) {
                state.take(&message, at);
            }
            state
        };
        let (healthy, hurt, hungry) =
            (state_of(100.0, 82.0, 64.0), state_of(20.0, 82.0, 64.0), state_of(100.0, 10.0, 64.0));
        let shown = |bench: &mut Bench| {
            let now = bench.app.now();
            bench.app.vis.shown(now)
        };

        // The default: the warnings open.
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        bench.app.telemetry_lines(&healthy, Link::Reading, at);
        assert_eq!((shown(&mut bench), bench.app.warning_opens), (Shown::Strip, 0), "healthy: nothing opens");
        bench.app.telemetry_lines(&hurt, Link::Reading, at);
        assert_eq!((shown(&mut bench), bench.app.warning_opens), (Shown::Open, 1), "health falls: opens");
        bench.app.telemetry_lines(&hurt, Link::Reading, at);
        assert_eq!(bench.app.warning_opens, 1, "still low: no second opening");
        bench.app.telemetry_lines(&healthy, Link::Reading, at);
        bench.app.telemetry_lines(&hurt, Link::Reading, at);
        assert_eq!(bench.app.warning_opens, 2, "after a recovery it opens again");

        // Hunger opens on its own, once.
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        bench.app.telemetry_lines(&hungry, Link::Reading, at);
        bench.app.telemetry_lines(&hungry, Link::Reading, at);
        assert_eq!((shown(&mut bench), bench.app.warning_opens), (Shown::Open, 1));

        // Its event switched off: the line stays, the overlay stays a strip.
        let mut off = popup_bench(versekit_core::overlay::Events::default().with(Event::Warning, false));
        let lines = off.app.telemetry_lines(&hurt, Link::Reading, at).expect("read");
        assert_eq!(lines.alarms.len(), 1);
        assert_eq!(shown(&mut off), Shown::Strip, "the event is off");

        // The line switched off: neither line nor opening.
        let mut quiet = popup_bench(versekit_core::overlay::Events::default());
        quiet.app.settings.sections = quiet.app.settings.sections.with(Section::Health, false);
        quiet.app.telemetry_lines(&hurt, Link::Reading, at);
        assert_eq!((shown(&mut quiet), quiet.app.warning_opens), (Shown::Strip, 0));
    }

    /// The helmet reminder: the line comes once the helmet has been off for the seconds of the settings while the game
    /// runs, opens the waiting strip once per time off (the sound only when it is on), and goes when the helmet is on.
    #[test]
    fn the_helmet_reminder_comes_after_its_seconds_once_per_time_off_and_goes_with_the_helmet() {
        use versekit_core::helmet::Worn;
        let ctx = egui::Context::default();
        let now = versekit_core::export::now_unix();
        let tell = |bench: &mut Bench, worn: Worn| {
            bench.news.send(News::Helmet(worn)).expect("sent");
            bench.app.take_news();
        };
        let shown = |bench: &mut Bench| {
            let at = bench.app.now();
            bench.app.vis.shown(at)
        };
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        bench.app.vis.set_game(true);
        assert_eq!(bench.app.helmet_alarm(&ctx), None, "nothing known");
        tell(&mut bench, Worn::Off { since: now });
        assert_eq!(bench.app.helmet_alarm(&ctx), None, "just taken off: not yet");
        assert_eq!((shown(&mut bench), bench.app.warning_opens), (Shown::Strip, 0));
        tell(&mut bench, Worn::Off { since: now - 61 });
        let alarm = bench.app.helmet_alarm(&ctx).expect("off for over a minute");
        assert_eq!((alarm.icon, alarm.severe), ("hard-hat", false));
        assert_eq!(alarm.text, versekit_core::helmet::text_in(language::current()));
        assert_eq!((shown(&mut bench), bench.app.warning_opens), (Shown::Open, 1), "opens");
        assert!(bench.app.played.is_empty(), "the sound is off from the factory");
        assert!(bench.app.helmet_alarm(&ctx).is_some());
        assert_eq!(bench.app.warning_opens, 1, "still off: no second opening");
        tell(&mut bench, Worn::On);
        assert_eq!(bench.app.helmet_alarm(&ctx), None, "put on: the line goes");
        // The next time off reminds again, with the sound where it is on.
        bench.app.settings.helmet.sound = true;
        tell(&mut bench, Worn::Off { since: now - 600 });
        assert!(bench.app.helmet_alarm(&ctx).is_some());
        assert_eq!((bench.app.warning_opens, bench.app.played.as_slice()), (2, [Cue::Warning].as_slice()));
        // Without the game, or switched off: no line.
        bench.app.vis.set_game(false);
        assert_eq!(bench.app.helmet_alarm(&ctx), None, "no game");
        bench.app.vis.set_game(true);
        bench.app.settings.helmet.on = false;
        assert_eq!(bench.app.helmet_alarm(&ctx), None, "switched off");
        // A longer time in the settings: not yet after a minute.
        bench.app.settings.helmet = versekit_core::helmet::Reminder { after: 300, ..Default::default() };
        tell(&mut bench, Worn::Off { since: now - 61 });
        assert_eq!(bench.app.helmet_alarm(&ctx), None);
    }

    #[test]
    fn the_blueprint_opens_only_while_it_is_chosen_and_the_other_events_stay_shut_by_default() {
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        bench.news.send(News::Found).expect("sent");
        bench.app.take_news();
        let now = bench.app.now();
        assert_eq!(bench.app.vis.shown(now), Shown::Open, "the default: the blueprint opens, as in 4.12");
        let mut off = popup_bench(only(Event::Scanner));
        off.news.send(News::Found).expect("sent");
        off.app.take_news();
        let now = off.app.now();
        assert_eq!(off.app.vis.shown(now), Shown::Strip, "the blueprint is switched off");
    }

    #[test]
    fn an_event_opens_the_folded_bar_of_the_always_on_mode_too() {
        let mut bench = bench(Args::default(), false, None);
        bench.app.settings.events = only(Event::Contract);
        let now = bench.app.now();
        assert_eq!(bench.app.vis.shown(now), Shown::Bar);
        bench.news.send(News::Opens(Event::Contract)).expect("sent");
        bench.app.take_news();
        let now = bench.app.now();
        assert_eq!(bench.app.vis.shown(now), Shown::Open);
    }

    /// Leaving an armistice zone is the warning: it opens the waiting strip and the folded bar for a while and puts the
    /// notice up; entering one puts the notice up without opening anything.
    #[test]
    fn leaving_an_armistice_zone_opens_the_overlay_and_entering_one_only_notes_it() {
        use versekit_core::armistice::Zone;
        let mut left = popup_bench(versekit_core::overlay::Events::default());
        left.news.send(News::Zone(Zone::Left)).expect("sent");
        left.app.take_news();
        let now = left.app.now();
        assert_eq!(left.app.vis.shown(now), Shown::Open, "left: the strip opens");
        assert!(matches!(left.app.zone_note, Some((Zone::Left, until)) if until > now));
        let mut entered = popup_bench(versekit_core::overlay::Events::default());
        entered.news.send(News::Zone(Zone::Entered)).expect("sent");
        entered.app.take_news();
        let now = entered.app.now();
        assert_eq!(entered.app.vis.shown(now), Shown::Strip, "entered: stays a strip");
        assert!(matches!(entered.app.zone_note, Some((Zone::Entered, _))), "entered: the notice stands all the same");
        // The folded bar of the always-on mode opens for leaving too.
        let mut always = bench(Args::default(), false, None);
        let now = always.app.now();
        assert_eq!(always.app.vis.shown(now), Shown::Bar);
        always.news.send(News::Zone(Zone::Left)).expect("sent");
        always.app.take_news();
        let now = always.app.now();
        assert_eq!(always.app.vis.shown(now), Shown::Open);
    }

    /// The switch "Schutzzone-Hinweis" takes both the notice and the opening away, and it is on without a setting.
    #[test]
    fn the_armistice_notice_is_on_without_a_setting_and_its_switch_takes_all_of_it_away() {
        use versekit_core::armistice::Zone;
        let mut on = popup_bench(versekit_core::overlay::Events::default());
        assert!(on.app.settings.sections.contains(Section::Armistice), "on by default");
        let mut off = popup_bench(versekit_core::overlay::Events::default());
        off.app.settings.sections = off.app.settings.sections.with(Section::Armistice, false);
        for bench in [&mut on, &mut off] {
            bench.news.send(News::Zone(Zone::Left)).expect("sent");
            bench.app.take_news();
        }
        let now = off.app.now();
        assert_eq!(off.app.vis.shown(now), Shown::Strip, "switched off: no opening");
        assert!(off.app.zone_note.is_none(), "switched off: no notice");
        assert!(on.app.zone_note.is_some());
    }

    /// The notice stays at least ten seconds, longer when the player set a longer opening, and is gone afterwards.
    #[test]
    fn the_armistice_notice_stays_for_the_opening_time_but_not_less_than_ten_seconds() {
        use versekit_core::armistice::Zone;
        for (popup, held) in [(6, 10.0), (30, 30.0)] {
            let mut bench = popup_bench(versekit_core::overlay::Events::default());
            bench.app.settings.popup_seconds = popup;
            bench.app.zone_told(Zone::Left, 100.0);
            let (_, until) = bench.app.zone_note.expect("a notice");
            assert_eq!(until, 100.0 + held, "popup {popup} s");
        }
    }

    #[test]
    fn several_events_in_a_row_share_one_clock() {
        let mut bench = popup_bench(versekit_core::overlay::Events::default().with(Event::Scanner, true));
        bench.news.send(News::Found).expect("sent");
        bench.news.send(News::Opens(Event::Scanner)).expect("sent");
        bench.app.take_news();
        let now = bench.app.now();
        assert!(
            matches!(bench.app.vis.peek(now), Some(versekit_core::overlay::Peek::Closes(left)) if left > 5.0),
            "one open time for both, started over by the second"
        );
    }

    #[test]
    fn a_scanner_event_shows_the_line_of_the_reading_for_the_open_time_only() {
        let mut bench = popup_bench(only(Event::Scanner));
        bench.news.send(News::Opens(Event::Scanner)).expect("sent");
        bench.app.take_news();
        let now = bench.app.now();
        assert!(now < bench.app.scanner_line_until, "the line is forced while the overlay stands open");
        assert!(bench.app.scanner_line_until <= now + bench.app.popup_seconds() + 0.5);
        let mut other = popup_bench(only(Event::Contract));
        other.news.send(News::Opens(Event::Contract)).expect("sent");
        other.app.take_news();
        assert_eq!(other.app.scanner_line_until, 0.0, "another event leaves the line to the player's choice");
        let mut off = popup_bench(versekit_core::overlay::Events::default());
        off.news.send(News::Opens(Event::Scanner)).expect("sent");
        off.app.take_news();
        assert_eq!(off.app.scanner_line_until, 0.0, "not chosen: no line");
    }

    #[test]
    fn a_change_of_the_chosen_events_is_taken_while_running() {
        let mut bench = popup_bench(versekit_core::overlay::Events::default());
        let mut fresh = bench.app.settings.clone();
        fresh.events = only(Event::Refinery);
        bench.app.adopt(fresh);
        assert!(bench.app.settings.events.contains(Event::Refinery));
        assert!(!bench.app.settings.events.contains(Event::Blueprint));
        bench.news.send(News::Opens(Event::Refinery)).expect("sent");
        bench.app.take_news();
        let now = bench.app.now();
        assert_eq!(bench.app.vis.shown(now), Shown::Open);
    }

    #[test]
    fn the_control_watch_hands_over_every_new_content_of_the_file() {
        let dir = scratch("watch");
        let file = dir.join(overlay_control::FILE).to_string_lossy().into_owned();
        let receiver = start_control_watch(file.clone(), || {});
        assert!(receiver.recv_timeout(Duration::from_millis(400)).is_err(), "no file, no request");
        let first = Control { update: Some("5.0.1".into()), ..Control::default() };
        overlay_control::write(&file, &first).expect("written");
        assert_eq!(receiver.recv_timeout(Duration::from_secs(5)).expect("a request"), first);
        let second = Control { game: Some(false), ..Control::default() };
        overlay_control::write(&file, &second).expect("rewritten");
        assert_eq!(receiver.recv_timeout(Duration::from_secs(5)).expect("a request"), second);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The frame of a resize draws in a child: the rows keep their scroll
    /// position and the grip its drag only with the same widget ids.
    #[test]
    fn the_sized_child_keeps_the_widget_ids() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let plain = ui.make_persistent_id("overlay-zeilen");
            let rect = egui::Rect::from_min_size(ui.max_rect().min, egui::vec2(300.0, 40.0));
            let sized = sized_child(ui, rect);
            assert_eq!(sized.make_persistent_id("overlay-zeilen"), plain);
            assert_eq!(sized.max_rect(), rect);
            assert_eq!(sized.clip_rect(), rect);
        });
        output.textures_delta.clear();
    }

    /// A given program gets exactly its own arguments, never the data folder;
    /// the preview gets the data folder; a relative program lies next to the overlay.
    #[cfg(windows)]
    #[test]
    fn the_button_starts_the_given_program_with_its_arguments() {
        use std::path::{Path, PathBuf};
        let own = vec!["--quelle".to_string(), "test".to_string()];
        let folder = Some(Path::new(r"C:\Kit"));
        let preview = PathBuf::from(r"C:\Kit\vorschau.exe");
        let given = main_command(Some(Path::new(r"D:\Werkzeug\haupt.exe")), &own, Some(r"E:\Kopie"), None, folder);
        assert_eq!(given, Some((PathBuf::from(r"D:\Werkzeug\haupt.exe"), own.clone())));
        let relative = main_command(Some(Path::new("haupt.exe")), &own, None, None, folder);
        assert_eq!(relative.map(|c| c.0), Some(PathBuf::from(r"C:\Kit\haupt.exe")));
        let plain = main_command(None, &[], Some(r"E:\Kopie"), Some(preview.clone()), folder);
        assert_eq!(plain, Some((preview, vec!["--daten".to_string(), r"E:\Kopie".to_string()])));
        assert_eq!(main_command(None, &own, None, None, folder), None);
    }

    /// The hotkey of the teaching does what its button does: the scanner goes on where it is off, the small window
    /// opens (the program of the main window with the one switch exchanged), the status line says so, with the click
    /// of the sounds; presses that come together are one.
    #[cfg(windows)]
    #[test]
    fn the_hotkey_of_the_teaching_opens_it_like_its_button_and_says_so() {
        let args = Args {
            probe: Some("probe.txt".into()),
            main_program: Some(std::path::PathBuf::from(r"D:\Kit\versekit.exe")),
            main_args: vec!["--hauptfenster".into(), "--daten".into(), r"E:\Kopie".into()],
            ..Args::default()
        };
        let mut bench = bench(args, false, None);
        bench.app.settings.sound = true;
        bench.app.settings.scanner = false;
        bench.app.take_news();
        assert!(bench.app.launched.is_none() && bench.app.played.is_empty(), "no press, nothing");
        bench.learn_key.send(()).unwrap();
        bench.learn_key.send(()).unwrap();
        bench.app.take_news();
        assert!(bench.app.settings.scanner, "the scanner goes on with it");
        assert_eq!(
            bench.app.launched,
            Some((
                std::path::PathBuf::from(r"D:\Kit\versekit.exe"),
                vec!["--anlernen".to_string(), "--daten".to_string(), r"E:\Kopie".to_string()]
            ))
        );
        assert_eq!(bench.app.status, Message::from(Phrase::new("ov_anlernen_offen")));
        assert_eq!(bench.app.played, [Cue::Press], "one click for two presses");
    }

    /// The button of the memos over the game stands in the bar (so behind "⋯" where the bar is narrow), its tone and hint
    /// follow the state; a click and the hotkey do the same: shown or hidden, said in the status line, one click of
    /// the sounds however many presses came in one frame.
    #[test]
    fn the_sticky_notes_button_and_hotkey_show_and_hide_them_and_say_so() {
        let args = Args { probe: Some("probe.txt".into()), ..Args::default() };
        let mut bench = bench(args, false, None);
        let ctx = egui::Context::default();
        bench.app.settings.sound = true;
        bench.app.step_extras();
        let off = bench.app.extras.iter().find(|e| e.id == STICKY).expect("the button");
        assert_eq!(off.icon, "sticky-note");
        assert_eq!(
            (off.tone, off.meaning.as_str()),
            (view::Tone::Normal, language::t("s_nz_draussen_einblenden").as_str())
        );
        assert!(!bench.app.settings.sticky_shown, "off until the player turns it on");
        bench.app.act(&ctx, Action::Extra(STICKY));
        assert!(bench.app.settings.sticky_shown);
        assert_eq!(bench.app.status, Message::from(Phrase::new("s_nz_draussen_sagen").with("0", Phrase::new("e_an"))));
        bench.app.step_extras();
        let on = bench.app.extras.iter().find(|e| e.id == STICKY).expect("the button stays");
        assert_eq!((on.tone, on.meaning.as_str()), (view::Tone::Lit, language::t("s_nz_draussen_ausblenden").as_str()));
        // The hotkey: two presses in one frame are one, and it hides what is shown.
        bench.app.played.clear();
        bench.sticky_key.send(()).unwrap();
        bench.sticky_key.send(()).unwrap();
        bench.app.take_news();
        assert!(!bench.app.settings.sticky_shown, "two presses are one press");
        assert_eq!(bench.app.status, Message::from(Phrase::new("s_nz_draussen_sagen").with("0", Phrase::new("e_aus"))));
        assert_eq!(bench.app.played, [Cue::Press]);
    }

    /// What the player chose is kept for the next start: showing and hiding both reach the file.
    #[test]
    fn showing_and_hiding_the_sticky_notes_is_kept_in_the_file_for_the_next_start() {
        let root = scratch("haft-gemerkt");
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host = Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy()).with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        let reading = Paths::new(paths.host.clone());
        let args = Args { counter: Some("im_bildfaden".into()), ..Args::default() };
        let mut bench = bench(args, false, Some(paths));
        let ctx = egui::Context::default();
        assert!(!versekit_core::overlay::sticky_shown(&reading), "nothing written yet");
        bench.app.act(&ctx, Action::Extra(STICKY));
        assert!(versekit_core::overlay::sticky_shown(&reading), "shown: written");
        bench.app.act(&ctx, Action::Extra(STICKY));
        assert!(!versekit_core::overlay::sticky_shown(&reading), "hidden: written");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The teaching opens the small window: the program of the main window with the one switch exchanged.
    #[cfg(windows)]
    #[test]
    fn the_teaching_button_starts_the_small_window_with_the_arguments_of_the_main_window() {
        let args = Args {
            probe: Some("probe.txt".into()),
            main_program: Some(std::path::PathBuf::from(r"D:\Kit\versekit.exe")),
            main_args: vec!["--hauptfenster".into(), "--daten".into(), r"E:\Kopie".into()],
            ..Args::default()
        };
        let mut bench = bench(args, false, None);
        bench.app.learn_scanner();
        assert_eq!(
            bench.app.launched,
            Some((
                std::path::PathBuf::from(r"D:\Kit\versekit.exe"),
                vec!["--anlernen".to_string(), "--daten".to_string(), r"E:\Kopie".to_string()]
            ))
        );
    }

    /// What the thread of the updates tells is taken over: the version on offer (and its going) and the
    /// sentences for the status line, the later one standing.
    #[test]
    fn what_the_update_thread_tells_is_taken_over_by_the_overlay() {
        let mut bench = bench(Args::default(), false, None);
        let said = |key: &str| -> Message { Phrase::new(key).with("0", "5.0.1").into() };
        let told = crate::Told {
            update: Some(Some("5.0.1".into())),
            days: Some(Some(3)),
            say: vec![said("up_auto_wartet"), said("up_auto_laeuft")],
        };
        bench.app.apply_told(told);
        assert_eq!(bench.app.update.as_deref(), Some("5.0.1"));
        assert_eq!(bench.app.update_days, Some(3));
        assert_eq!(bench.app.status.render(), language::tf("up_auto_laeuft", &[("0", "5.0.1".into())]));
        // A sentence written already stands as it is.
        bench.app.apply_told(crate::Told { say: vec![Message::Plain("fertig".into())], ..crate::Told::default() });
        assert_eq!(bench.app.status.render(), "fertig");
        assert_eq!(bench.app.update_days, Some(3), "days not told, days stay");
        // Nothing newer any more: the version and its days go, a status line stays as it was.
        bench.app.apply_told(crate::Told { update: Some(None), days: Some(None), say: Vec::new() });
        assert_eq!((bench.app.update.as_deref(), bench.app.update_days), (None, None));
        bench.app.apply_told(crate::Told::default());
        assert_eq!(bench.app.update, None, "nothing told, nothing changes");
    }

    /// Only the player's end counts (the button, „Quit“ at the icon): the end the program asks for itself (an update
    /// handed over, a request of the main window) does not, so no update comes at that end. The self-check never
    /// marks the process.
    #[test]
    fn only_the_end_by_the_player_counts_for_an_update_at_the_end() {
        let args = Args { probe: Some("probe.txt".into()), ..Args::default() };
        let ctx = egui::Context::default();
        let mut by_player = bench(args.clone(), false, None);
        assert!(!by_player.app.ended_by_player);
        by_player.app.act(&ctx, Action::Quit);
        assert!(by_player.app.ended_by_player, "the button or the icon");
        let mut by_program = bench(args, false, None);
        by_program.app.ended_by_program = true;
        by_program.app.act(&ctx, Action::Quit);
        assert!(!by_program.app.ended_by_player, "the program's own request");
        assert!(!crate::ended_by_player(), "the self-check leaves the process unmarked");
    }

    /// The button of a waiting update hands the request to the thread of the updates when there is one; the
    /// self-check has none and opens the page about the update in the main window instead.
    #[test]
    fn the_button_of_a_waiting_update_without_a_thread_of_updates_opens_the_page_about_it() {
        let args = Args {
            probe: Some("probe.txt".into()),
            main_program: Some(std::path::PathBuf::from("versekit-test.exe")),
            ..Args::default()
        };
        let mut bench = bench(args, false, None);
        bench.app.update = Some("5.0.1".into());
        bench.app.update_days = Some(2);
        bench.app.update_now();
        assert!(matches!(bench.app.pending_page, Some((Signal::OpenAbout, _))), "the page about the update opens");
        assert!(bench.app.launched.is_some(), "the main window is started");
    }

    /// The bell is there while a version is on offer, names it, stands in the accent, and opens „Update & Über“.
    #[test]
    fn the_bell_stands_in_the_bar_with_a_version_on_offer_and_opens_the_page_about_it() {
        let args = Args {
            probe: Some("probe.txt".into()),
            main_program: Some(std::path::PathBuf::from("versekit-test.exe")),
            ..Args::default()
        };
        let mut bench = bench(args, false, None);
        let ctx = egui::Context::default();
        bench.app.step_extras();
        let plain = bench.app.extras.iter().find(|e| e.id == BELL).expect("the bell without a version too");
        assert_eq!(
            (plain.tone, plain.meaning.as_str()),
            (view::Tone::Normal, language::t("hinweis_versionen").as_str()),
            "like the other buttons, the history of versions"
        );
        bench.app.update = Some("5.0.1".into());
        bench.app.step_extras();
        let bell = bench.app.extras.iter().find(|e| e.id == BELL).expect("the bell");
        assert_eq!(bell.icon, "bell");
        assert_eq!(bell.tone, view::Tone::Lit);
        assert_eq!(bell.meaning, language::tf("hf_hinweis_update_da", &[("0", "5.0.1".into())]));
        assert_eq!(bell.action, Action::Extra(BELL));
        // The version is gone (installed, or the list is empty): the bell turns plain again.
        let mut gone = bench.app.update.take();
        bench.app.step_extras();
        let plain = bench.app.extras.iter().find(|e| e.id == BELL).expect("the bell stays");
        assert_eq!(plain.tone, view::Tone::Normal, "plain without a version");
        bench.app.update = gone.take();
        bench.app.step_extras();
        bench.app.act(&ctx, Action::Extra(BELL));
        assert!(matches!(bench.app.pending_page, Some((Signal::OpenAbout, _))), "the page about the update opens");
        assert!(bench.app.launched.is_some(), "the main window is started");
    }

    /// The end of the overlay asks every main window of the run to close, whoever started it and on screen or not:
    /// a window of a test process standing in for one the player opened besides. Hidden windows of this test, never
    /// shown, taking no focus; the request is a message nobody takes, since no window of this test serves a role.
    #[cfg(windows)]
    #[test]
    fn the_end_of_the_overlay_asks_every_main_window_of_the_run_to_close() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use versekit_core::window_signal;
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let make = || {
            // SAFETY: a plain window of a system class without parent, never shown; destroyed below.
            let window = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    std::ptr::null(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            assert!(!window.is_null());
            window as isize
        };
        // A key of this run: a second run of the same checks at the same time makes windows of the same kind.
        let key = format!("pruefung-overlay-ende-{}", versekit_core::testdir::run_tag());
        let key = key.as_str();
        let (first, second) = (make(), make());
        let asked = std::sync::Arc::new(AtomicUsize::new(0));
        for window in [first, second] {
            let count = std::sync::Arc::clone(&asked);
            assert!(window_signal::serve_as(window, Role::Main, key, move |signal| {
                if signal == Signal::Close {
                    count.fetch_add(1, Ordering::Relaxed);
                }
            }));
        }
        let found = window_signal::find_all_as(Role::Main, key);
        assert_eq!(found.len(), 2, "both main windows of the run, whoever opened them");
        let told = found.iter().filter(|&&hwnd| window_signal::send(hwnd, Signal::Close)).count();
        assert_eq!(told, 2, "both take the request");
        // The requests sit in the queue of this thread until it takes its messages.
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
        }
        assert_eq!(asked.load(Ordering::Relaxed), 2, "both windows were asked to close");
        assert_eq!(closing_line(2, 2), "Overlay endet: 2 Hauptfenster gefunden, 2 zum Schließen gebeten");
        // SAFETY: the windows made above.
        unsafe {
            DestroyWindow(first as _);
            DestroyWindow(second as _);
        }
    }
}

#[cfg(test)]
mod second_start_tests {
    use super::*;

    /// A second start gives the main window the front and the keyboard as soon as it shows (hidden or minimized
    /// windows come up first), and gives up after a while, so that no later opening takes the front out of the blue.
    #[test]
    fn a_second_start_gives_the_main_window_the_front_once_it_shows() {
        let soon = Duration::from_millis(50);
        assert_eq!(front_step(soon, None), Front::Wait);
        assert_eq!(front_step(soon, Some(7)), Front::Give(7));
        assert_eq!(front_step(FRONT_WAIT + soon, None), Front::Drop);
        assert_eq!(front_step(FRONT_WAIT + soon, Some(7)), Front::Drop);
    }
}
