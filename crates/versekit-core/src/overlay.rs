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

//! The overlay above the game, without a window: where it sits (corners,
//! bar side, work area, remembered place), what it shows (rows), when it is
//! open, folded to its bar or waiting as a strip, and when clicks pass
//! through it. The window itself and the drawing live elsewhere; everything
//! here is plain numbers and can be checked without a screen.
//!
//! All places are screen pixels. The remembered place in `watcher.json` is
//! in points of the system scaling, as 4.12 writes it; [`to_pixels`] and
//! [`to_points`] convert at that boundary.

use std::collections::VecDeque;

use crate::jsonio::{self, Value};
use crate::language::{self, Phrase};
use crate::paths::Paths;
use crate::text::py_strip;

/// The file with the remembered place of the overlay (`{"geometry": …}`).
pub const GEOMETRY_FILE: &str = "watcher.json";
/// Width of the overlay on the very first start, in points; its height comes
/// from the rows it should show (`versekit_ui::overlay::default_size`).
pub const DEFAULT_WIDTH: i32 = 440;
/// Gap between the overlay and the screen edge in a corner.
pub const EDGE: i32 = 8;
/// Lowest height when resizing at the grip.
pub const MIN_RESIZE_HEIGHT: i32 = 160;
/// How much an open overlay is taller than its bar at least.
pub const OPEN_EXTRA_HEIGHT: i32 = 120;
/// A narrow bar is never narrower than this.
pub const MIN_BAR_WIDTH: i32 = 260;
/// A drag of at most this many pixels is a click and keeps the corner.
pub const DRAG_SLACK: i32 = 2;
/// How many rows the overlay keeps without a setting, and the fewest and most a setting may ask for.
pub const ROWS_DEFAULT: i64 = 20;
pub const ROWS_RANGE: (i64, i64) = (2, 100);
/// How many contracts the game lets a player hold, as long as the player set nothing else.
pub const CONTRACTS_MAX_DEFAULT: i64 = 10;
pub const CONTRACTS_MAX_RANGE: (i64, i64) = (1, 50);
/// Fewer blueprints caught up at once are shown one by one.
pub const CAUGHT_UP_ROWS: usize = 10;
/// The hotkey without a setting, the same on every system. Without Strg: under Wayland no program can keep a key
/// from the game, and Strg alone makes the figure lie down. The game binds Alt+F12 to nothing. A hotkey the player
/// saved stays.
pub const DEFAULT_HOTKEY: &str = "Alt+F12";
/// The hotkey that reads the refinery terminal, without a setting, in the same way. At the refinery the player stands
/// on foot, where the game binds F9 to nothing.
pub const DEFAULT_SCAN_HOTKEY: &str = "F9";
/// The hotkey that puts the cursor into the handle search of the info bar, without a setting. It is on until
/// switched off ([`keys::HOTKEY_SEARCH_ON`]).
pub const DEFAULT_SEARCH_HOTKEY: &str = "Alt+F8";
/// The hotkey that takes the picture of the game for the signature window at once, without a setting, in the same
/// way. It is on until switched off ([`keys::HOTKEY_PICTURE_ON`]).
pub const DEFAULT_PICTURE_HOTKEY: &str = "Alt+F10";
/// The hotkey that reads the name of the blueprint beside the mouse pointer at the crafting terminal, without a
/// setting. The game binds F10 only in a ship (power up); at the terminal the player stands on foot, where the game
/// binds it to nothing. It is on until switched off ([`keys::HOTKEY_BLUEPRINT_ON`]).
pub const DEFAULT_BLUEPRINT_HOTKEY: &str = "F10";
/// The hotkey that shows the main window and brings it to the front, without a setting, in the same way. It is on
/// until switched off ([`keys::HOTKEY_MAIN_ON`]).
pub const DEFAULT_MAIN_HOTKEY: &str = "Alt+F11";
/// The hotkey that reads the info card under the mouse pointer and sets the amount at the place in the own stock
/// ("Mein Lager"), without a setting. The handle search sits on Alt+F8, so the plain key is free. It is on until
/// switched off ([`keys::HOTKEY_STOCK_ON`]).
pub const DEFAULT_STOCK_HOTKEY: &str = "F8";
/// The hotkey that does the same into the stock of the unit ("Lager der Einheit"); it works only for a logistician
/// ([`keys::LOGISTICIAN`]). It is on until switched off ([`keys::HOTKEY_UNIT_STOCK_ON`]).
pub const DEFAULT_UNIT_STOCK_HOTKEY: &str = "Umschalt+F8";
/// The hotkey that switches Anti-AFK on and off has no default: it holds no key until the player sets one
/// (every free combination of the game is somebody's). Empty here, [`Shortcut::AntiAfk`] reads it as "none".
pub const DEFAULT_ANTI_AFK_HOTKEY: &str = "";
/// The hotkey that switches the signature scanner on and off has no default either: empty, [`Shortcut::Scanner`]
/// reads it as "none".
pub const DEFAULT_SCANNER_HOTKEY: &str = "";
/// The hotkey that clears the rows of the overlay has no default either: empty, [`Shortcut::Clear`] reads it as
/// "none".
pub const DEFAULT_CLEAR_HOTKEY: &str = "";
/// The hotkey that opens the teaching of the signature scanner has no default either: empty, [`Shortcut::Learn`]
/// reads it as "none".
pub const DEFAULT_LEARN_HOTKEY: &str = "";
/// The hotkey that shows and hides the memos over the game has no default either: empty, [`Shortcut::Sticky`] reads it as
/// "none".
pub const DEFAULT_STICKY_HOTKEY: &str = "";

/// The first version whose hotkeys without a setting lie on the F keys.
pub const F_KEYS_FROM: &str = "5.4.3";

/// The hotkeys without a setting before [`F_KEYS_FROM`], by their setting.
pub const OLD_DEFAULT_HOTKEYS: [(&str, &str); 5] = [
    (keys::HOTKEY, "Alt+Umschalt+V"),
    (keys::HOTKEY_SCAN, "Alt+Umschalt+R"),
    (keys::HOTKEY_SEARCH, "Alt+Umschalt+H"),
    (keys::HOTKEY_PICTURE, "Alt+Umschalt+B"),
    (keys::HOTKEY_MAIN, "Alt+Umschalt+F"),
];

/// A player who used a version before [`F_KEYS_FROM`] keeps the hotkeys he had: each of [`OLD_DEFAULT_HOTKEYS`]
/// without a setting is written with its old default. `previous` is the version that ran last, `None` for data of a
/// version that did not note it (an old one too). Called on a change of version with data of one's own; the number of
/// hotkeys written.
pub fn keep_old_hotkeys(paths: &Paths, previous: Option<&str>) -> usize {
    if previous.is_some_and(|version| !crate::version::is_newer(F_KEYS_FROM, version)) {
        return 0;
    }
    let mut written = 0;
    for (key, old) in OLD_DEFAULT_HOTKEYS {
        if paths.setting(key).is_none() && paths.set_setting(key, Value::str(old)) {
            written += 1;
        }
    }
    written
}
/// The info bar stands over the running game while its setting is missing; a stored setting wins.
pub const INFO_BAR_DEFAULT: bool = true;
/// The info bar shows without the game too while its setting is missing; a stored setting wins (a player who
/// switched it off keeps that, one who never chose gets the bar).
pub const INFO_BAR_ALWAYS_DEFAULT: bool = true;
/// The overlay shows without the game too while its setting is missing; a stored setting wins.
pub const OVERLAY_ALWAYS_DEFAULT: bool = true;
/// A start by hand opens the main window while its setting is missing (also for players who set up before);
/// a stored setting wins.
pub const MAIN_AT_START_DEFAULT: bool = true;
/// After a game exit, a log written this recently still counts as running
/// while the process list says the game is gone.
pub const EXIT_QUIET_SECONDS: f64 = 30.0;

/// The settings the overlay reads and writes, as 4.12 names them.
pub mod keys {
    pub const CLICK_THROUGH: &str = "durchklickbar";
    pub const AUTO_THROUGH: &str = "durchklick_auto";
    pub const ROWS: &str = "max_zeilen";
    pub const HOTKEY: &str = "hotkey";
    pub const HOTKEY_ON: &str = "hotkey_an";
    /// The hotkey of the refinery scan is registered (only a literal `false` switches it off).
    pub const HOTKEY_SCAN_ON: &str = "hotkey_scan_an";
    pub const HOTKEY_SCAN: &str = "hotkey_scan";
    /// The hotkey of the handle search in the info bar is registered (only a literal `false` switches it off).
    /// [`HOTKEY_SEARCH_ON_OLD`] is not read: it held `false` wherever the settings were saved while off was the
    /// default.
    pub const HOTKEY_SEARCH_ON: &str = "hotkey_suche_ein";
    /// The earlier switch of the hotkey of the handle search, left unread.
    pub const HOTKEY_SEARCH_ON_OLD: &str = "hotkey_suche_an";
    pub const HOTKEY_SEARCH: &str = "hotkey_suche";
    /// The hotkey of the picture of the game is registered (only a literal `false` switches it off).
    pub const HOTKEY_PICTURE_ON: &str = "hotkey_bild_an";
    pub const HOTKEY_PICTURE: &str = "hotkey_bild";
    /// The hotkey of the main window is registered (only a literal `false` switches it off).
    pub const HOTKEY_MAIN_ON: &str = "hotkey_hauptfenster_an";
    pub const HOTKEY_MAIN: &str = "hotkey_hauptfenster";
    /// The hotkey of the blueprint scan is registered (only a literal `false` switches it off).
    pub const HOTKEY_BLUEPRINT_ON: &str = "hotkey_bauplan_an";
    pub const HOTKEY_BLUEPRINT: &str = "hotkey_bauplan";
    /// The hotkey of the stock scan into the own stock is registered (only a literal `false` switches it off).
    pub const HOTKEY_STOCK_ON: &str = "hotkey_lager_an";
    pub const HOTKEY_STOCK: &str = "hotkey_lager";
    /// The hotkey of the stock scan into the stock of the unit is registered (only a literal `false` switches it off).
    pub const HOTKEY_UNIT_STOCK_ON: &str = "hotkey_staffellager_an";
    pub const HOTKEY_UNIT_STOCK: &str = "hotkey_staffellager";
    /// The hotkey that switches Anti-AFK on and off is registered (only a literal `false` switches it off). It has
    /// no default key: without [`HOTKEY_ANTI_AFK`] it holds nothing.
    pub const HOTKEY_ANTI_AFK_ON: &str = "hotkey_antiafk_an";
    pub const HOTKEY_ANTI_AFK: &str = "hotkey_antiafk";
    /// The hotkey that switches the signature scanner on and off is registered (only a literal `false` switches it
    /// off). It has no default key: without [`HOTKEY_SCANNER`] it holds nothing.
    pub const HOTKEY_SCANNER_ON: &str = "hotkey_scanner_an";
    pub const HOTKEY_SCANNER: &str = "hotkey_scanner";
    /// The hotkey that clears the rows of the overlay is registered (only a literal `false` switches it off). It has
    /// no default key: without [`HOTKEY_CLEAR`] it holds nothing.
    pub const HOTKEY_CLEAR_ON: &str = "hotkey_leeren_an";
    pub const HOTKEY_CLEAR: &str = "hotkey_leeren";
    /// The hotkey that opens the teaching of the signature scanner is registered (only a literal `false` switches it
    /// off). It has no default key: without [`HOTKEY_LEARN`] it holds nothing.
    pub const HOTKEY_LEARN_ON: &str = "hotkey_anlernen_an";
    pub const HOTKEY_LEARN: &str = "hotkey_anlernen";
    /// The hotkey that shows and hides the memos over the game is registered (only a literal `false` switches it off). It
    /// has no default key: without [`HOTKEY_STICKY`] it holds nothing.
    pub const HOTKEY_STICKY_ON: &str = "hotkey_haftzettel_an";
    pub const HOTKEY_STICKY: &str = "hotkey_haftzettel";
    /// The memos over the game are shown over the game (off until set).
    pub const STICKY_SHOWN: &str = "haftzettel_sichtbar";
    /// The player books as a logistician of the unit ("Als Logistiker buchen" under Connection & sync): the scan
    /// into the stock of the unit is allowed.
    pub const LOGISTICIAN: &str = crate::basetool::scopes::SETTING_ORGSTOCK_WRITE;
    pub const CORNER: &str = "overlay_ecke";
    pub const BAR: &str = "overlay_leiste";
    pub const SOUND: &str = "signalton";
    /// The sound when a refinery job is done, and the volume of every sound in percent.
    pub const SOUND_REFINERY: &str = crate::sound::REFINERY_SETTING;
    pub const VOLUME: &str = crate::sound::VOLUME_SETTING;
    pub const MODE: &str = "overlay_modus";
    pub const POPUP_SECONDS: &str = "popup_sekunden";
    pub const OPACITY: &str = "deckkraft_prozent";
    pub const INTERVAL: &str = "pruefintervall_sekunden";
    /// A counter the main window raises to ask the overlay to read all logs again (the account was changed):
    /// the overlay does it whenever the number is not the one it saw last.
    pub const RESCAN_NR: &str = "einlesen_nr";
    /// What the last reading of all logs came to ([`super::RescanResult`]), for the main window to tell.
    pub const RESCAN_RESULT: &str = "einlesen_ergebnis";
    /// The overlay was folded to its bar by hand (4.12 `eingeklappt`); it starts so.
    pub const FOLDED: &str = "eingeklappt";
    /// The icon next to the clock, and the messages of the system.
    pub const TRAY: &str = "tray";
    pub const SYSTEM_NOTICE: &str = "systemmeldung";
    /// A start by hand opens the main window ([`super::MAIN_AT_START_DEFAULT`] without the key). A start with the
    /// system never does.
    pub const MAIN_AT_START: &str = "hauptfenster_beim_start";
    /// The line of the Executive Hangar in the open overlay (the page Contested Zones sets it).
    pub const HANGAR_TIMER: &str = "overlay_hangar_timer";
    /// The own frame rate of `r_DisplayInfo` read from the picture of the game, beside the shard (off by default).
    pub const FPS_LINE: &str = "overlay_fps_zeile";
    /// The frame rate of the server from the same picture; without the key it follows [`FPS_LINE`].
    pub const SERVER_FPS: &str = "overlay_server_fps";
    /// The players on the shard and on the own server from the same picture; without the key it follows
    /// [`FPS_LINE`].
    pub const PLAYERS: &str = "overlay_spieler";
    /// The info bar: a small window of its own with the shard and the scanned material
    /// ([`super::INFO_BAR_DEFAULT`] without the key).
    pub const INFO_BAR: &str = "infoleiste";
    /// The info bar shows while the game does not run too ([`super::INFO_BAR_ALWAYS_DEFAULT`] without the key).
    pub const INFO_BAR_ALWAYS: &str = "infoleiste_ohne_spiel";
    /// The overlay shows while the game does not run too ([`super::OVERLAY_ALWAYS_DEFAULT`] without the key:
    /// without the game it waits hidden).
    pub const OVERLAY_ALWAYS: &str = "overlay_ohne_spiel";
    /// The size of the overlay window in percent of the main window's size (one of [`super::SIZE_STEPS`]).
    pub const SIZE: &str = "overlay_groesse_prozent";
    /// The size of the info bar with its card and lines in percent of the main window's size, in the same steps.
    pub const INFO_BAR_SIZE: &str = "infoleiste_groesse_prozent";
    /// One switch for each event that may open the overlay (see [`super::Event`]).
    pub const EVENT_BLUEPRINT: &str = "overlay_bei_bauplan";
    pub const EVENT_SCANNER: &str = "overlay_bei_scanner";
    pub const EVENT_CONTRACT: &str = "overlay_bei_auftrag";
    pub const EVENT_REFINERY: &str = "overlay_bei_raffinerie";
    pub const EVENT_WORKBENCH: &str = "overlay_bei_werkbank";
    pub const EVENT_CATALOG: &str = "overlay_bei_katalog";
    /// A warning of the game telemetry opens the overlay (on without the key).
    pub const EVENT_WARNING: &str = "overlay_bei_warnung";
    /// One switch for each part the open overlay shows (see [`super::Section`]).
    pub const SHOW_SHARD: &str = "overlay_zeige_server";
    pub const SHOW_LOCATION: &str = "overlay_zeige_ort";
    pub const SHOW_CONTRACTS: &str = "overlay_zeige_auftraege";
    pub const SHOW_UPDATE: &str = "overlay_zeige_update";
    pub const SHOW_REFINERY: &str = "overlay_zeige_raffinerie";
    /// The jobs of the fabricator in the open overlay.
    pub const SHOW_WORKBENCH: &str = "overlay_zeige_werkbank";
    /// The notice that an armistice zone was left or entered.
    pub const SHOW_ARMISTICE: &str = "overlay_zeige_schutzzone";
    /// The question about the channel of the game (on unless switched off).
    pub const SHOW_CHANNEL: &str = "overlay_zeige_kanalfrage";
    /// The balance lines of the Cartel Bank in the open overlay (off without the key).
    pub const SHOW_BANK: &str = "overlay_zeige_kartellbank";
    /// The countdowns of the contracts that ended in this session.
    pub const SHOW_COOLDOWNS: &str = "overlay_zeige_wartezeiten";
    /// The balance line from the game telemetry (off without the key).
    pub const SHOW_BALANCE: &str = "overlay_zeige_kontostand";
    /// The line "earned today" (income less spending of the calendar day, as the finance page counts it) under the
    /// balance; on without the key. Not one of the [`super::Section`]s: the overlay hides it with its own button, and
    /// the row of the settings page that turns it on again is still to come.
    pub const SHOW_EARNED_TODAY: &str = "overlay_zeige_heute_verdient";
    /// The count of the kills under a standing bounty contract.
    pub const SHOW_BOUNTY: &str = "overlay_zeige_abschuesse";
    /// The warning line for hunger and thirst from the game telemetry.
    pub const SHOW_NEEDS: &str = "overlay_zeige_hunger_durst";
    /// The warning line for low health from the game telemetry.
    pub const SHOW_HEALTH: &str = "overlay_zeige_gesundheit";
    /// How many contracts the game lets a player hold, for the count in the head of the bar
    /// ([`super::CONTRACTS_MAX_DEFAULT`] without the key).
    pub const CONTRACTS_MAX: &str = "overlay_auftraege_hoechstzahl";
}

// ------------------------------------------------------------ places

/// A rectangle in screen pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn from_area((x, y, w, h): crate::screen::Area) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.w)
    }

    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.h)
    }

    /// Whether the point lies inside (right and bottom edge excluded).
    pub fn contains(&self, x: i32, y: i32) -> bool {
        self.x <= x && x < self.right() && self.y <= y && y < self.bottom()
    }

    /// Whether `other` lies wholly inside.
    pub fn holds(&self, other: Rect) -> bool {
        self.x <= other.x && other.right() <= self.right() && self.y <= other.y && other.bottom() <= self.bottom()
    }

    /// The smallest rectangle around both.
    pub fn union(&self, other: Rect) -> Rect {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Rect { x, y, w: self.right().max(other.right()) - x, h: self.bottom().max(other.bottom()) - y }
    }

    /// The same rectangle relative to the point `(x, y)`.
    pub fn relative_to(&self, x: i32, y: i32) -> Rect {
        Rect { x: self.x - x, y: self.y - y, ..*self }
    }

    /// Whether the two share at least one pixel.
    pub fn overlaps(&self, other: Rect) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }

    /// How many pixels the two share.
    pub fn overlap_area(&self, other: Rect) -> i64 {
        let w = i64::from(self.right().min(other.right())) - i64::from(self.x.max(other.x));
        let h = i64::from(self.bottom().min(other.bottom())) - i64::from(self.y.max(other.y));
        w.max(0) * h.max(0)
    }
}

/// How far a hint stands from the symbol it belongs to, in screen pixels.
pub const HINT_GAP: i32 = 8;

/// The strip along the edges of the screen a hint keeps clear of, in screen pixels: a window put at a rounded
/// size (at a scale of 1.25 or 1.5) must not reach over the edge by a rounding.
pub const HINT_RESERVE: i32 = 1;

/// Where the window of a hint goes, with its size: the rectangle in screen pixels. `anchor` is the symbol (or the
/// part of the bar) the pointer rests on, `near` the pointer, `size` the size the hint asks for and `area` the
/// screen the overlay stands on. The hint stands below the symbol, or above it where there is no room below, or to
/// its right or left; it always lies wholly on `area` (a strip of [`HINT_RESERVE`] pixels inside its edges stays
/// free) and never on `anchor`, so it neither runs off the screen nor hides the symbols. A hint larger than the
/// screen is cut to it: the rectangle returned is the size the window is to be made at. Along the symbol the hint
/// follows the pointer (a wide part of the bar does not push the hint to its middle).
///
/// ⚠ Only where `area` is too small for the symbol and the hint together is there no place without overlap: then
/// the one with the least overlap wins.
pub fn hint_place(anchor: Rect, near: (i32, i32), size: (i32, i32), area: Rect) -> Rect {
    let area = match area.w > 2 * HINT_RESERVE && area.h > 2 * HINT_RESERVE {
        true => Rect::new(
            area.x.saturating_add(HINT_RESERVE),
            area.y.saturating_add(HINT_RESERVE),
            area.w - 2 * HINT_RESERVE,
            area.h - 2 * HINT_RESERVE,
        ),
        false => area,
    };
    let (w, h) = (size.0.clamp(1, area.w.max(1)), size.1.clamp(1, area.h.max(1)));
    let along_x = near.0.clamp(anchor.x, anchor.right().max(anchor.x));
    let along_y = near.1.clamp(anchor.y, anchor.bottom().max(anchor.y));
    let inside_x = |x: i32| x.clamp(area.x, area.right().saturating_sub(w).max(area.x));
    let inside_y = |y: i32| y.clamp(area.y, area.bottom().saturating_sub(h).max(area.y));
    let centred_x = inside_x(along_x.saturating_sub(w / 2));
    let centred_y = inside_y(along_y.saturating_sub(h / 2));
    let candidates = [
        (centred_x, anchor.bottom().saturating_add(HINT_GAP)),
        (centred_x, anchor.y.saturating_sub(HINT_GAP).saturating_sub(h)),
        (anchor.right().saturating_add(HINT_GAP), centred_y),
        (anchor.x.saturating_sub(HINT_GAP).saturating_sub(w), centred_y),
    ];
    let rect = |(x, y): (i32, i32)| Rect::new(x, y, w, h);
    if let Some(clean) = candidates.into_iter().find(|c| area.holds(rect(*c)) && !rect(*c).overlaps(anchor)) {
        return rect(clean);
    }
    candidates
        .into_iter()
        .map(|(x, y)| (inside_x(x), inside_y(y)))
        .min_by_key(|c| rect(*c).overlap_area(anchor))
        .map_or(Rect::new(area.x, area.y, w, h), rect)
}

/// Where the overlay is pinned (`overlay_ecke`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    #[default]
    Free,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

const CORNERS: [(Corner, &str); 5] = [
    (Corner::Free, "frei"),
    (Corner::TopLeft, "oben-links"),
    (Corner::TopRight, "oben-rechts"),
    (Corner::BottomLeft, "unten-links"),
    (Corner::BottomRight, "unten-rechts"),
];

impl Corner {
    /// The corner of a stored value; anything unknown is free, as in 4.12.
    pub fn from_setting(value: Option<&str>) -> Corner {
        let value = value.map(py_strip).unwrap_or_default();
        CORNERS.iter().find(|(_, name)| *name == value).map_or(Corner::Free, |(c, _)| *c)
    }

    pub fn setting(self) -> &'static str {
        CORNERS.iter().find(|(c, _)| *c == self).map_or("frei", |(_, name)| name)
    }

    pub fn is_bottom(self) -> bool {
        matches!(self, Corner::BottomLeft | Corner::BottomRight)
    }

    pub fn is_right(self) -> bool {
        matches!(self, Corner::TopRight | Corner::BottomRight)
    }

    pub fn is_left(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::BottomLeft)
    }
}

/// On which edge of the overlay its bar sits (`overlay_leiste`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarSide {
    #[default]
    Top,
    Bottom,
}

impl BarSide {
    /// The bar side: its own setting; without one, a bottom corner puts it
    /// at the bottom (4.12 `_leiste_seite_wunsch`).
    pub fn from_settings(bar: Option<&str>, corner: Option<&str>) -> BarSide {
        match bar.map(py_strip) {
            Some("unten") => BarSide::Bottom,
            Some("oben") => BarSide::Top,
            _ if corner.map(py_strip).is_some_and(|c| c.starts_with("unten")) => BarSide::Bottom,
            _ => BarSide::Top,
        }
    }

    pub fn setting(self) -> &'static str {
        match self {
            BarSide::Top => "oben",
            BarSide::Bottom => "unten",
        }
    }
}

/// Corner and bar side together: everything that decides a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub corner: Corner,
    pub bar: BarSide,
}

impl Layout {
    /// Which window edges stay put: `(bottom, right)`. A bar at the bottom
    /// fixes the bottom edge also without a corner, so the grip never lies
    /// on the bar.
    pub fn anchored(&self) -> (bool, bool) {
        (self.corner.is_bottom() || self.bar == BarSide::Bottom, self.corner.is_right())
    }
}

/// Where a window of `w` × `h` goes: into its corner on the work area, or,
/// free, where it stands, keeping the edge of the bar (4.12 `_klapp_ecke`).
pub fn corner_place(layout: Layout, w: i32, h: i32, current: Rect, work: Rect) -> (i32, i32) {
    if layout.corner == Corner::Free {
        let y = if layout.bar == BarSide::Bottom { current.y + current.h - h } else { current.y };
        return (current.x, y);
    }
    let x = if layout.corner.is_left() { work.x + EDGE } else { work.x + work.w - w - EDGE };
    let y = if layout.corner.is_bottom() { work.y + work.h - h - EDGE } else { work.y + EDGE };
    // Rather lose the gap than push the bar over the top or left edge.
    (x.max(work.x), y.max(work.y))
}

/// The window kept on its work area: never larger than it, and in a corner
/// wholly on it; free windows keep their place (4.12 `_in_arbeitsflaeche`).
pub fn fit_work_area(corner: Corner, r: Rect, work: Rect) -> Rect {
    let w = r.w.min(work.w - 2 * EDGE).max(1);
    let h = r.h.min(work.h - 2 * EDGE).max(1);
    let (mut x, mut y) = (r.x, r.y);
    if corner != Corner::Free {
        x = x.min(work.x + work.w - w - EDGE).max(work.x);
        y = y.min(work.y + work.h - h - EDGE).max(work.y);
    }
    Rect { x, y, w, h }
}

/// The window of `size` placed for `layout` and kept on the work area.
pub fn place(layout: Layout, size: (i32, i32), current: Rect, work: Rect) -> Rect {
    let (x, y) = corner_place(layout, size.0, size.1, current, work);
    fit_work_area(layout.corner, Rect::new(x, y, size.0, size.1), work)
}

/// The open window `base` taller by `grow` pixels, so the running contracts stand whole: it grows away from its
/// anchored edge (upwards with the bar or a corner at the bottom, downwards otherwise) up to the height of the work
/// area `work` less [`EDGE`] at top and bottom, and stays wholly on it: where the free side has no room left the
/// window moves the other way. It never shrinks below `base`.
pub fn grown(layout: Layout, base: Rect, grow: i32, work: Rect) -> Rect {
    if grow <= 0 {
        return base;
    }
    let h = base.h.saturating_add(grow).min(work.h - 2 * EDGE).max(base.h);
    if h == base.h {
        return base;
    }
    let (bottom, _) = layout.anchored();
    let y = if bottom { base.bottom() - h } else { base.y };
    let y = y.min(work.bottom() - h).max(work.y);
    Rect { y, h, ..base }
}

/// The most a window `base` can still grow on the work area `work` ([`grown`]).
pub fn growth_room(base: Rect, work: Rect) -> i32 {
    (work.h - 2 * EDGE - base.h).max(0)
}

/// The window resized at the grip from its free corner: the anchored edges
/// stay, the size follows the pointer within the screen (4.12 `_resize`).
pub fn resized(layout: Layout, window: Rect, pointer: (i32, i32), min_width: i32, work: Option<Rect>) -> Rect {
    let (bottom, right) = layout.anchored();
    let (max_w, max_h) = work.map_or((100_000, 100_000), |a| (a.w - 16, a.h - 16));
    let w = if right { window.right() - pointer.0 } else { pointer.0 - window.x };
    let w = w.max(min_width).min(max_w);
    let x = if right { window.right() - w } else { window.x };
    let h = if bottom { window.bottom() - pointer.1 } else { pointer.1 - window.y };
    let h = h.max(MIN_RESIZE_HEIGHT).min(max_h);
    let y = if bottom { window.bottom() - h } else { window.y };
    Rect { x, y, w, h }
}

/// A window let go after a drag at most this many pixels from an edge of its screen goes onto that edge.
pub const SNAP: i32 = 16;

/// The window `r` held wholly inside `bounds`; a window larger than `bounds` keeps its left or top edge on it.
pub fn held_inside(r: Rect, bounds: Rect) -> Rect {
    let x = r.x.min(bounds.right() - r.w).max(bounds.x);
    let y = r.y.min(bounds.bottom() - r.h).max(bounds.y);
    Rect { x, y, ..r }
}

/// The window `r` let go after a drag on the screen `screen` with its work area `work`: an edge at most [`SNAP`]
/// pixels from an edge of the screen or of the work area goes onto the nearest of them, and the window then lies
/// wholly on the screen ([`held_inside`]). The size stays.
pub fn snapped(r: Rect, screen: Rect, work: Rect) -> Rect {
    snapped_to(r, screen, work, &[])
}

/// [`snapped`] with the other windows of the program in `others` besides: an edge of `r` at most [`SNAP`] pixels from
/// an edge of one of them that stands beside it (their spans across overlap, or lie at most [`SNAP`] apart) goes onto
/// it too, so the windows line up edge to edge. The edges of the screen and the windows count alike, the nearest
/// wins; the window then lies wholly on the screen.
pub fn snapped_to(r: Rect, screen: Rect, work: Rect, others: &[Rect]) -> Rect {
    let near = |at: i32, edges: &[i32]| {
        edges.iter().copied().filter(|edge| (edge - at).abs() <= SNAP).min_by_key(|edge| (edge - at).abs())
    };
    let others: Vec<&Rect> = others.iter().filter(|o| **o != r).collect();
    let beside: Vec<&Rect> = others.iter().copied().filter(|o| o.y - SNAP <= r.bottom() && r.y <= o.bottom() + SNAP).collect();
    let above: Vec<&Rect> = others.iter().copied().filter(|o| o.x - SNAP <= r.right() && r.x <= o.right() + SNAP).collect();
    let edges = |first: [i32; 2], spans: &[&Rect], start: fn(&Rect) -> i32, end: fn(&Rect) -> i32| {
        let mut all = first.to_vec();
        all.extend(spans.iter().flat_map(|o| [start(o), end(o)]));
        all
    };
    let x = near(r.x, &edges([screen.x, work.x], &beside, |o| o.x, Rect::right))
        .or_else(|| near(r.right(), &edges([screen.right(), work.right()], &beside, |o| o.x, Rect::right)).map(|e| e - r.w));
    let y = near(r.y, &edges([screen.y, work.y], &above, |o| o.y, Rect::bottom))
        .or_else(|| near(r.bottom(), &edges([screen.bottom(), work.bottom()], &above, |o| o.y, Rect::bottom)).map(|e| e - r.h));
    held_inside(Rect { x: x.unwrap_or(r.x), y: y.unwrap_or(r.y), ..r }, screen)
}

/// A size limited to a work area with a 16 pixel margin (4.12 `groesse_begrenzen`).
pub fn limit_size(w: i32, h: i32, work: Rect) -> (i32, i32) {
    (w.min(work.w - 16).max(1), h.min(work.h - 16).max(1))
}

/// A window of `w` × `h` in the middle of a screen, never over its top or
/// left edge (4.12 `screen.centered`).
pub fn centered(w: i32, h: i32, screen: Rect) -> Rect {
    Rect { x: screen.x + ((screen.w - w) / 2).max(0), y: screen.y + ((screen.h - h) / 2).max(0), w, h }
}

/// Width, height and, if given, the place of a remembered window.
pub type Geometry = (i32, i32, Option<(i32, i32)>);

/// A remembered place, `BxH+X+Y` or `BxH`, as 4.12 writes it; `+-571` is
/// a negative place.
pub fn parse_geometry(text: &str) -> Option<Geometry> {
    let (size, place) = match text.split_once('+') {
        Some((size, rest)) => (size, Some(rest)),
        None => (text, None),
    };
    let (w, h) = size.split_once('x')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(w) || !digits(h) {
        return None;
    }
    let number = |s: &str| {
        let body = s.strip_prefix('-').unwrap_or(s);
        if digits(body) { s.parse::<i32>().ok() } else { None }
    };
    let place = match place {
        None => None,
        Some(rest) => {
            let (x, y) = rest.split_once('+')?;
            Some((number(x)?, number(y)?))
        }
    };
    Some((w.parse().ok()?, h.parse().ok()?, place))
}

/// The place as 4.12 writes it: `541x387+-571+15`.
pub fn geometry_text(r: Rect) -> String {
    format!("{}x{}+{}+{}", r.w, r.h, r.x, r.y)
}

/// Points of the system scaling to screen pixels.
pub fn to_pixels(r: Rect, scale: f32) -> Rect {
    let px = |v: i32| (v as f32 * scale).round() as i32;
    Rect { x: px(r.x), y: px(r.y), w: px(r.w), h: px(r.h) }
}

/// Screen pixels to points of the system scaling.
pub fn to_points(r: Rect, scale: f32) -> Rect {
    let pt = |v: i32| (v as f32 / scale.max(0.01)).round() as i32;
    Rect { x: pt(r.x), y: pt(r.y), w: pt(r.w), h: pt(r.h) }
}

/// What a start needs to know about the screens, in screen pixels.
pub struct Screens<'a> {
    /// The main screen.
    pub primary: Rect,
    /// The work area of the main screen.
    pub primary_work: Rect,
    /// Whether the title strip of a window at `x`, `y`, `width` lies on a screen.
    pub on_a_screen: &'a dyn Fn(i32, i32, i32) -> bool,
    /// The work area of the monitor at a point.
    pub work_at: &'a dyn Fn(i32, i32) -> Rect,
}

/// A remembered window: its size, and its place if one was kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remembered {
    pub w: i32,
    pub h: i32,
    pub place: Option<(i32, i32)>,
}

impl Remembered {
    /// Points of the system scaling to screen pixels.
    pub fn to_pixels(self, scale: f32) -> Remembered {
        let px = |v: i32| (v as f32 * scale).round() as i32;
        Remembered { w: px(self.w), h: px(self.h), place: self.place.map(|(x, y)| (px(x), px(y))) }
    }
}

/// A window of `size` (pixels), limited to the main work area, in the
/// middle of the main screen.
pub fn centered_on_main(size: (i32, i32), screens: &Screens) -> Rect {
    let (w, h) = limit_size(size.0, size.1, screens.primary_work);
    centered(w, h, screens.primary)
}

/// Where the overlay starts (pixels): the remembered place, if the strip of
/// its bar still lies on a screen, with the size limited to that screen.
/// A place off every screen, or a size kept without a place, comes back to
/// the middle of the main screen with the remembered size. Without anything
/// remembered: `default_size` in the middle. With the bar below, the
/// bottom strip is the one to grab.
pub fn start_place(remembered: Option<Remembered>, default_size: (i32, i32), bar: BarSide, screens: &Screens) -> Rect {
    let Some(r) = remembered else { return centered_on_main(default_size, screens) };
    let Some((x, y)) = r.place else { return centered_on_main((r.w, r.h), screens) };
    let grab_y = if bar == BarSide::Bottom { y + r.h - 20 } else { y };
    if !(screens.on_a_screen)(x, grab_y, r.w) {
        return centered_on_main((r.w, r.h), screens);
    }
    let (w, h) = limit_size(r.w, r.h, (screens.work_at)(x, y));
    Rect { x, y, w, h }
}

/// The remembered window from `watcher.json`, in points; `None` without one.
pub fn load_remembered(paths: &Paths) -> Option<Remembered> {
    let value = jsonio::read_json(&paths.app_file(GEOMETRY_FILE)).ok()?;
    let text = value.get("geometry").and_then(Value::as_str)?;
    let (w, h, place) = parse_geometry(text)?;
    Some(Remembered { w, h, place })
}

/// Remembers the place (points) in `watcher.json` as 4.12 writes it.
pub fn save_place(paths: &Paths, place: Rect) -> bool {
    write_geometry(paths, &geometry_text(place))
}

/// Keeps only the size (points), `BxH`: the overlay comes to the middle of
/// the main screen with it, at once if it runs and at the next start.
pub fn save_size_only(paths: &Paths, w: i32, h: i32) -> bool {
    write_geometry(paths, &format!("{w}x{h}"))
}

/// Forgets size and place (`watcher.json` goes): the overlay comes to the middle of the main screen in its
/// default size, at once if it runs and at the next start. True when nothing is left.
pub fn forget_place(paths: &Paths) -> bool {
    match jsonio::remove_file(&paths.app_file(GEOMETRY_FILE)) {
        Ok(()) => true,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

fn write_geometry(paths: &Paths, text: &str) -> bool {
    let target = paths.app_file(GEOMETRY_FILE);
    let value = Value::Object(vec![("geometry".into(), Value::Str(text.to_string()))]);
    let folder = paths.host.flavor.dirname(&target);
    if !folder.is_empty() && jsonio::make_dirs(&folder).is_err() {
        return false;
    }
    jsonio::write_text_atomic(&target, &jsonio::dumps(&value, None, false), jsonio::Newline::Keep).is_ok()
}

/// The window a placement starts from: coming back from the waiting strip
/// it is the last open place, otherwise the window as it stands. The strip
/// sits elsewhere than the open window; starting from it would move the
/// overlay with every pop-up.
pub fn placed_from(before: Option<Shown>, current: Rect, last_open: Rect) -> Rect {
    if before == Some(Shown::Strip) { last_open } else { current }
}

/// The strip that stands for a waiting overlay: at the edge and side of the
/// last open place that fit its corner and bar (4.12 `_anfasser_x/_y`).
pub fn strip_place(layout: Layout, last_open: Rect, w: i32, h: i32) -> Rect {
    let (bottom, _) = layout.anchored();
    let x = if layout.corner.is_left() {
        last_open.x
    } else if layout.corner.is_right() {
        last_open.x + (last_open.w - w).max(0)
    } else {
        last_open.x + ((last_open.w - w) / 2).max(0)
    };
    let y = if bottom { last_open.y + (last_open.h - h).max(0) } else { last_open.y };
    Rect { x, y, w, h }
}

// ------------------------------------------------------------ settings

/// When the overlay shows (`overlay_modus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Open while the game runs, folded to its bar otherwise.
    #[default]
    Always,
    /// Waits as a strip and opens for a while on a new blueprint.
    Popup,
}

impl Mode {
    pub fn from_setting(value: Option<&str>) -> Mode {
        if value.map(py_strip) == Some("popup") { Mode::Popup } else { Mode::Always }
    }

    pub fn setting(self) -> &'static str {
        match self {
            Mode::Always => "immer",
            Mode::Popup => "popup",
        }
    }
}

/// What can open a folded or waiting overlay for a while (`overlay_bei_*`): the player chooses which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A blueprint unlocked in the game (also the ones read back).
    Blueprint,
    /// The signature scanner reads a number.
    Scanner,
    /// A hint of a running contract.
    Contract,
    /// A refinery job is over.
    Refinery,
    /// A job of the fabricator is over.
    Workbench,
    /// Something is newly craftable in the game.
    Catalog,
    /// Hunger, thirst or health fell below its threshold (from the game telemetry), once per fall.
    Warning,
}

impl Event {
    pub const ALL: [Event; 7] = [
        Event::Blueprint,
        Event::Scanner,
        Event::Contract,
        Event::Refinery,
        Event::Workbench,
        Event::Catalog,
        Event::Warning,
    ];

    /// The settings key of the switch.
    pub fn key(self) -> &'static str {
        match self {
            Event::Blueprint => keys::EVENT_BLUEPRINT,
            Event::Scanner => keys::EVENT_SCANNER,
            Event::Contract => keys::EVENT_CONTRACT,
            Event::Refinery => keys::EVENT_REFINERY,
            Event::Workbench => keys::EVENT_WORKBENCH,
            Event::Catalog => keys::EVENT_CATALOG,
            Event::Warning => keys::EVENT_WARNING,
        }
    }

    /// What a missing switch means: the blueprint opens, as in 4.12, and the warnings of the telemetry.
    pub fn default_on(self) -> bool {
        matches!(self, Event::Blueprint | Event::Warning)
    }

    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

/// The events that open the overlay: a set of [`Event`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Events(u8);

impl Default for Events {
    fn default() -> Events {
        Event::ALL.iter().fold(Events(0), |set, &e| set.with(e, e.default_on()))
    }
}

impl Events {
    pub fn contains(self, event: Event) -> bool {
        self.0 & event.bit() != 0
    }

    pub fn with(self, event: Event, on: bool) -> Events {
        Events(if on { self.0 | event.bit() } else { self.0 & !event.bit() })
    }

    /// From the settings: a switch that is missing, or holds no true/false, keeps the default.
    pub fn read(paths: &Paths) -> Events {
        Event::ALL.iter().fold(Events(0), |set, &e| set.with(e, paths.setting_bool(e.key(), e.default_on())))
    }
}

/// A part of the open overlay the player may switch off (`overlay_zeige_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// The shard of the session (with the frame rates) at the right of the first line.
    Shard,
    /// The place the log names, under the status.
    Location,
    /// The bar of the running contracts above the rows.
    Contracts,
    /// The refinery jobs, running with the time left and done, under the contracts.
    Refinery,
    /// The jobs of the fabricator, under the refinery jobs.
    Workbench,
    /// The line that a newer version is ready.
    Update,
    /// The notice that the player left an armistice zone (and entered one); it also opens a folded overlay.
    Armistice,
    /// The balance of each account of the Cartel Bank, under the jobs. The lines of the open requests and of the
    /// queue, and the notice of new queue entries, do not belong to it.
    Bank,
    /// The contracts that ended in this session and wait to be taken again, with the time left, in the bar of the
    /// contracts.
    Cooldowns,
    /// The balance in aUEC from the game telemetry, in the tab "Sonstiges".
    Balance,
    /// The warning that hunger or thirst fell below the threshold, from the game telemetry, above the tabs.
    Needs,
    /// The warning that the health fell below the threshold, from the game telemetry, above the tabs.
    Health,
    /// The question whether to follow another channel of the game that is running, and back to LIVE after it.
    Channel,
}

impl Section {
    pub const ALL: [Section; 13] = [
        Section::Shard,
        Section::Location,
        Section::Contracts,
        Section::Refinery,
        Section::Workbench,
        Section::Update,
        Section::Armistice,
        Section::Bank,
        Section::Cooldowns,
        Section::Balance,
        Section::Needs,
        Section::Health,
        Section::Channel,
    ];

    /// Whether the part shows while the settings hold no switch for it.
    pub fn default_on(self) -> bool {
        !matches!(self, Section::Bank | Section::Balance)
    }

    /// The settings key of the switch.
    pub fn key(self) -> &'static str {
        match self {
            Section::Shard => keys::SHOW_SHARD,
            Section::Location => keys::SHOW_LOCATION,
            Section::Contracts => keys::SHOW_CONTRACTS,
            Section::Refinery => keys::SHOW_REFINERY,
            Section::Workbench => keys::SHOW_WORKBENCH,
            Section::Update => keys::SHOW_UPDATE,
            Section::Armistice => keys::SHOW_ARMISTICE,
            Section::Channel => keys::SHOW_CHANNEL,
            Section::Bank => keys::SHOW_BANK,
            Section::Cooldowns => keys::SHOW_COOLDOWNS,
            Section::Balance => keys::SHOW_BALANCE,
            Section::Needs => keys::SHOW_NEEDS,
            Section::Health => keys::SHOW_HEALTH,
        }
    }

    fn bit(self) -> u16 {
        1 << (self as u8)
    }
}

/// The parts the open overlay shows: a set of [`Section`]s, the ones that are on by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sections(u16);

impl Default for Sections {
    fn default() -> Sections {
        Section::ALL.iter().fold(Sections(0), |set, &s| set.with(s, s.default_on()))
    }
}

impl Sections {
    pub fn contains(self, section: Section) -> bool {
        self.0 & section.bit() != 0
    }

    pub fn with(self, section: Section, on: bool) -> Sections {
        Sections(if on { self.0 | section.bit() } else { self.0 & !section.bit() })
    }

    /// From the settings: a switch that is missing keeps the default of its part.
    pub fn read(paths: &Paths) -> Sections {
        Section::ALL.iter().fold(Sections(0), |set, &s| set.with(s, paths.setting_bool(s.key(), s.default_on())))
    }
}

/// Which readings of the scanner are new: a number that was not shown before, or another one than before.
///
/// The scanner state also counts up when the pill only moves; that is no new reading.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanHits {
    shown: Option<u64>,
}

impl ScanHits {
    /// Takes the number shown now (`None`: none); `true` when it is a new reading. A number that left and
    /// comes back is a new one.
    pub fn update(&mut self, shown: Option<u64>) -> bool {
        let hit = shown.is_some() && shown != self.shown;
        self.shown = shown;
        hit
    }
}

/// A hotkey: modifier keys and one key, as 4.12 accepts it, or one key of [`Hotkey::stands_alone`] by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// The Windows key code: `A`–`Z`, `0`–`9`, `F1` = 0x70 … `F24` = 0x87, or one of [`NAMED_KEYS`].
    pub key: u16,
}

/// The highest function key a hotkey can use.
pub const LAST_F_KEY: u16 = 24;

/// The keys with a name of their own: (the name the settings store, the Windows key code, other names read too,
/// lower case and without spaces). None of them is typed in a chat or a text field, so each can stand without a
/// modifier ([`Hotkey::stands_alone`]). The keys of the number block keep their code with Num Lock on or off; `+`
/// and `-` part a combination, so those two are written as words.
pub const NAMED_KEYS: [(&str, u16, &[&str]); 7] = [
    ("Pause", 0x13, &[]),
    ("Rollen", 0x91, &["scrolllock", "scroll", "rollen"]),
    ("Einfg", 0x2d, &["insert", "ins", "einfügen"]),
    ("NumGeteilt", 0x6f, &["numdivide", "num/"]),
    ("NumMal", 0x6a, &["nummultiply", "num*"]),
    ("NumMinus", 0x6d, &["numsubtract"]),
    ("NumPlus", 0x6b, &["numadd"]),
];

/// The Windows key code of a key as the settings write it (`B`, `7`, `F13`, `Einfg`); case and spaces do not
/// matter. `None` for a key a hotkey cannot use.
pub fn key_code(name: &str) -> Option<u16> {
    let upper = name.to_uppercase();
    match upper.as_bytes() {
        [c] if c.is_ascii_alphanumeric() => return Some(u16::from(*c)),
        [b'F', rest @ ..] if !rest.is_empty() && rest.iter().all(u8::is_ascii_digit) => {
            return match std::str::from_utf8(rest).ok()?.parse::<u16>().ok()? {
                n @ 1..=LAST_F_KEY => Some(0x70 + n - 1),
                _ => None,
            };
        }
        _ => {}
    }
    let word: String = name.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    NAMED_KEYS
        .iter()
        .find(|(stored, _, other)| stored.to_lowercase() == word || other.contains(&word.as_str()))
        .map(|(_, code, _)| *code)
}

impl Hotkey {
    /// Whether `key` makes a hotkey by itself, without Strg, Alt or Umschalt: F1–F24 and the [`NAMED_KEYS`]
    /// (Pause, Rollen, Einfg, the arithmetic keys of the number block). A letter or a digit by itself is not taken:
    /// the system-wide hotkey would catch every time it is typed in the game, in the chat as anywhere.
    pub fn stands_alone(key: u16) -> bool {
        (0x70..=0x87).contains(&key) || NAMED_KEYS.iter().any(|(_, code, _)| *code == key)
    }

    /// `Strg+Alt+B`; case, spaces and `-` instead of `+` do not matter. At
    /// least one modifier and exactly one key, a letter, a digit, F1–F24 or one of [`NAMED_KEYS`]
    /// (4.12 `hotkey.parse`, which took F1–F12); without a modifier only a key of [`Hotkey::stands_alone`],
    /// such as `F13`. Letters beyond A–Z are not taken.
    pub fn parse(text: &str) -> Option<Hotkey> {
        let mut hotkey = Hotkey { ctrl: false, alt: false, shift: false, key: 0 };
        let mut key = None;
        for part in text.replace('-', "+").split('+') {
            let part = py_strip(part);
            if part.is_empty() {
                continue;
            }
            match part.to_lowercase().as_str() {
                "strg" | "ctrl" | "control" => hotkey.ctrl = true,
                "alt" => hotkey.alt = true,
                "umschalt" | "shift" => hotkey.shift = true,
                _ if key.is_some() => return None,
                _ => key = Some(part.to_string()),
            }
        }
        hotkey.key = key_code(&key?)?;
        (hotkey.ctrl || hotkey.alt || hotkey.shift || Hotkey::stands_alone(hotkey.key)).then_some(hotkey)
    }

    /// The hotkey as the settings store it (`Strg+Alt+B`).
    pub fn text(self) -> String {
        let mut parts = Vec::new();
        for (on, name) in [(self.ctrl, "Strg"), (self.alt, "Alt"), (self.shift, "Umschalt")] {
            if on {
                parts.push(name.to_string());
            }
        }
        parts.push(match self.key {
            0x70..=0x87 => format!("F{}", self.key - 0x70 + 1),
            key => match NAMED_KEYS.iter().find(|(_, code, _)| *code == key) {
                Some((name, _, _)) => (*name).to_string(),
                None => char::from_u32(u32::from(key)).map_or_else(String::new, String::from),
            },
        });
        parts.join("+")
    }
}

/// Whether the setting `key` is a literal `false` (4.12 reads its switches of the hotkeys so: anything else is on).
fn literal_false(paths: &Paths, key: &str) -> bool {
    paths.settings().iter().any(|(k, v)| k == key && *v == Value::Bool(false))
}

/// The shortcuts of the overlay in the order they came. A later one never takes the key of an earlier one: one
/// press would do both (5.2.1: the overlay and the picture of the game on Alt+Umschalt+B).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    Overlay,
    Scan,
    Search,
    Picture,
    /// Shows the main window and brings it to the front.
    Main,
    /// Reads the name of the blueprint beside the mouse pointer at the crafting terminal.
    Blueprint,
    /// Reads the info card under the pointer into the own stock.
    Stock,
    /// Reads the info card under the pointer into the stock of the unit.
    UnitStock,
    /// Switches Anti-AFK on and off, as a click on its button in the bar does. No default key.
    AntiAfk,
    /// Switches the signature scanner on and off, as the eye in the bar does. No default key.
    Scanner,
    /// Clears the rows of the overlay, as the eraser in the bar does; the blueprints stay. No default key.
    Clear,
    /// Opens the teaching of the signature scanner, as its button in the bar does. No default key.
    Learn,
    /// Shows and hides the memos over the game, as their button in the bar does. No default key.
    Sticky,
}

/// How many shortcuts there are.
pub const SHORTCUTS: usize = 13;

impl Shortcut {
    pub const ALL: [Shortcut; SHORTCUTS] = [
        Shortcut::Overlay,
        Shortcut::Scan,
        Shortcut::Search,
        Shortcut::Picture,
        Shortcut::Main,
        Shortcut::Blueprint,
        Shortcut::Stock,
        Shortcut::UnitStock,
        Shortcut::AntiAfk,
        Shortcut::Scanner,
        Shortcut::Clear,
        Shortcut::Learn,
        Shortcut::Sticky,
    ];

    /// Its name in the start trail, where it holds the key another one wanted.
    pub fn trail_name(self) -> &'static str {
        match self {
            Shortcut::Overlay => "Overlay-Hotkey",
            Shortcut::Scan => "Scan-Hotkey",
            Shortcut::Search => "Such-Hotkey",
            Shortcut::Picture => "Bild-Hotkey",
            Shortcut::Main => "Hauptfenster-Hotkey",
            Shortcut::Blueprint => "Bauplan-Hotkey",
            Shortcut::Stock => "Lager-Hotkey",
            Shortcut::UnitStock => "Staffellager-Hotkey",
            Shortcut::AntiAfk => "Anti-AFK-Hotkey",
            Shortcut::Scanner => "Scanner-Hotkey",
            Shortcut::Clear => "Leeren-Hotkey",
            Shortcut::Learn => "Anlern-Hotkey",
            Shortcut::Sticky => "Haftzettel-Hotkey",
        }
    }

    /// The text key of its short name, without „Tastenkombination:“ in front: how a message names the shortcut that
    /// holds a key.
    pub fn short_key(self) -> &'static str {
        match self {
            Shortcut::Overlay => "s_hk_kurz_overlay",
            Shortcut::Scan => "s_hk_kurz_scan",
            Shortcut::Search => "s_hk_kurz_suche",
            Shortcut::Picture => "s_hk_kurz_bild",
            Shortcut::Main => "s_hk_kurz_haupt",
            Shortcut::Blueprint => "s_hk_kurz_bauplan",
            Shortcut::Stock => "s_hk_kurz_lager",
            Shortcut::UnitStock => "s_hk_kurz_staffellager",
            Shortcut::AntiAfk => "s_hk_kurz_antiafk",
            Shortcut::Scanner => "s_hk_kurz_scanner",
            Shortcut::Clear => "s_hk_kurz_leeren",
            Shortcut::Learn => "s_hk_kurz_anlernen",
            Shortcut::Sticky => "s_hk_kurz_haftzettel",
        }
    }

    /// Its setting, its default and the switch that turns it off.
    fn setting(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Shortcut::Overlay => (keys::HOTKEY, DEFAULT_HOTKEY, keys::HOTKEY_ON),
            Shortcut::Scan => (keys::HOTKEY_SCAN, DEFAULT_SCAN_HOTKEY, keys::HOTKEY_SCAN_ON),
            Shortcut::Search => (keys::HOTKEY_SEARCH, DEFAULT_SEARCH_HOTKEY, keys::HOTKEY_SEARCH_ON),
            Shortcut::Picture => (keys::HOTKEY_PICTURE, DEFAULT_PICTURE_HOTKEY, keys::HOTKEY_PICTURE_ON),
            Shortcut::Main => (keys::HOTKEY_MAIN, DEFAULT_MAIN_HOTKEY, keys::HOTKEY_MAIN_ON),
            Shortcut::Blueprint => (keys::HOTKEY_BLUEPRINT, DEFAULT_BLUEPRINT_HOTKEY, keys::HOTKEY_BLUEPRINT_ON),
            Shortcut::Stock => (keys::HOTKEY_STOCK, DEFAULT_STOCK_HOTKEY, keys::HOTKEY_STOCK_ON),
            Shortcut::UnitStock => (keys::HOTKEY_UNIT_STOCK, DEFAULT_UNIT_STOCK_HOTKEY, keys::HOTKEY_UNIT_STOCK_ON),
            Shortcut::AntiAfk => (keys::HOTKEY_ANTI_AFK, DEFAULT_ANTI_AFK_HOTKEY, keys::HOTKEY_ANTI_AFK_ON),
            Shortcut::Scanner => (keys::HOTKEY_SCANNER, DEFAULT_SCANNER_HOTKEY, keys::HOTKEY_SCANNER_ON),
            Shortcut::Clear => (keys::HOTKEY_CLEAR, DEFAULT_CLEAR_HOTKEY, keys::HOTKEY_CLEAR_ON),
            Shortcut::Learn => (keys::HOTKEY_LEARN, DEFAULT_LEARN_HOTKEY, keys::HOTKEY_LEARN_ON),
            Shortcut::Sticky => (keys::HOTKEY_STICKY, DEFAULT_STICKY_HOTKEY, keys::HOTKEY_STICKY_ON),
        }
    }
}

/// The keys a shortcut left at its default takes, in this order, where an earlier one holds its default.
pub const SPARE_HOTKEYS: [&str; 4] = ["Alt+Umschalt+N", "Alt+Umschalt+J", "Alt+Umschalt+K", "Alt+Umschalt+L"];

/// What the settings make of the hotkey that shows the bar, before it is registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotkeyChoice {
    /// `hotkey_an` is a literal `false`.
    Off,
    /// The setting holds a combination [`Hotkey::parse`] does not take (a letter or a digit without a modifier,
    /// two keys, a key it does not know): the text as it stands.
    Wrong(String),
    Combination(Hotkey),
    /// The combination an earlier shortcut holds already: not registered.
    Taken(Hotkey, Shortcut),
}

impl HotkeyChoice {
    /// The shortcuts in the order of [`Shortcut::ALL`], as the overlay registers them: each from its setting,
    /// its default where none is set. A later one whose combination an earlier one holds is [`HotkeyChoice::Taken`];
    /// one left at its default takes the first of [`SPARE_HOTKEYS`] no other shortcut holds instead.
    ///
    /// ⚠ A setting equal to the default counts as left at the default: the settings page of 5.2.1 wrote every
    /// shortcut into the settings, the untouched ones with their default.
    pub fn read_all(paths: &Paths) -> [HotkeyChoice; SHORTCUTS] {
        // The refinery scan and the picture of the game are registered only where the screen can be read, the
        // blueprint scan only where the recognition of the system reads letters.
        let blueprint = crate::screen_grab::supported() && crate::win_ocr::supported();
        let registered = [
            true,
            crate::refinery_scan::screen::supported(),
            true,
            crate::screen_grab::supported(),
            true,
            blueprint,
            blueprint,
            blueprint,
            // Anti-AFK presses keys only where the system can do it (Windows).
            crate::anti_afk::supported(),
            // The signature scanner reads the screen: only where that works.
            crate::screen_grab::supported(),
            true,
            // The teaching shows pictures of the scanner: only where the screen can be read.
            crate::screen_grab::supported(),
            true,
        ];
        let read = Shortcut::ALL.map(|shortcut| {
            let (key, default, switch) = shortcut.setting();
            // The switch of the overlay's own shortcut is off only by a literal `false`, as the others.
            if literal_false(paths, switch) {
                return (HotkeyChoice::Off, false);
            }
            let stored = paths.setting(key);
            // A shortcut without a default key holds nothing until the player set one.
            if default.is_empty() && stored.is_none() {
                return (HotkeyChoice::Off, false);
            }
            let text = stored.clone().unwrap_or_else(|| default.to_string());
            // Without a default there is no key to give way: a taken key stays taken.
            let factory = !default.is_empty()
                && (stored.is_none() || Hotkey::parse(&text).is_some_and(|h| Hotkey::parse(default) == Some(h)));
            (Hotkey::parse(&text).map_or(HotkeyChoice::Wrong(text), HotkeyChoice::Combination), factory)
        });
        resolve(read, registered)
    }

    /// The hotkey of the settings, [`DEFAULT_HOTKEY`] where none is set.
    pub fn read(paths: &Paths) -> HotkeyChoice {
        let [overlay, ..] = HotkeyChoice::read_all(paths);
        overlay
    }

    /// The hotkey of the refinery scan, [`DEFAULT_SCAN_HOTKEY`] where none is set.
    pub fn read_scan(paths: &Paths) -> HotkeyChoice {
        let [_, scan, ..] = HotkeyChoice::read_all(paths);
        scan
    }

    /// The hotkey of the handle search in the info bar, [`DEFAULT_SEARCH_HOTKEY`] where none is set.
    pub fn read_search(paths: &Paths) -> HotkeyChoice {
        let [_, _, search, ..] = HotkeyChoice::read_all(paths);
        search
    }

    /// The hotkey of the picture of the game, [`DEFAULT_PICTURE_HOTKEY`] where none is set.
    pub fn read_picture(paths: &Paths) -> HotkeyChoice {
        let [_, _, _, picture, ..] = HotkeyChoice::read_all(paths);
        picture
    }

    /// The hotkey of the main window, [`DEFAULT_MAIN_HOTKEY`] where none is set.
    pub fn read_main(paths: &Paths) -> HotkeyChoice {
        let [_, _, _, _, main, ..] = HotkeyChoice::read_all(paths);
        main
    }

    /// The hotkey of the blueprint scan, [`DEFAULT_BLUEPRINT_HOTKEY`] where none is set.
    pub fn read_blueprint(paths: &Paths) -> HotkeyChoice {
        let [_, _, _, _, _, blueprint, ..] = HotkeyChoice::read_all(paths);
        blueprint
    }

    /// The hotkey of the stock scan into the own stock, [`DEFAULT_STOCK_HOTKEY`] where none is set.
    pub fn read_stock(paths: &Paths) -> HotkeyChoice {
        let [.., stock, _, _, _, _, _, _] = HotkeyChoice::read_all(paths);
        stock
    }

    /// The hotkey of the stock scan into the stock of the unit, [`DEFAULT_UNIT_STOCK_HOTKEY`] where none is set.
    pub fn read_unit_stock(paths: &Paths) -> HotkeyChoice {
        let [.., unit_stock, _, _, _, _, _] = HotkeyChoice::read_all(paths);
        unit_stock
    }

    /// The hotkey that switches Anti-AFK on and off: [`HotkeyChoice::Off`] where none is set (it has no default).
    pub fn read_anti_afk(paths: &Paths) -> HotkeyChoice {
        let [.., anti_afk, _, _, _, _] = HotkeyChoice::read_all(paths);
        anti_afk
    }

    /// The hotkey that switches the signature scanner on and off: [`HotkeyChoice::Off`] where none is set (it has no
    /// default).
    pub fn read_scanner(paths: &Paths) -> HotkeyChoice {
        let [.., scanner, _, _, _] = HotkeyChoice::read_all(paths);
        scanner
    }

    /// The hotkey that clears the rows of the overlay: [`HotkeyChoice::Off`] where none is set (it has no default).
    pub fn read_clear(paths: &Paths) -> HotkeyChoice {
        let [.., clear, _, _] = HotkeyChoice::read_all(paths);
        clear
    }

    /// The hotkey that opens the teaching of the signature scanner: [`HotkeyChoice::Off`] where none is set (it has
    /// no default).
    pub fn read_learn(paths: &Paths) -> HotkeyChoice {
        let [.., learn, _] = HotkeyChoice::read_all(paths);
        learn
    }

    /// The hotkey that shows and hides the memos over the game: [`HotkeyChoice::Off`] where none is set (it has no
    /// default).
    pub fn read_sticky(paths: &Paths) -> HotkeyChoice {
        let [.., sticky] = HotkeyChoice::read_all(paths);
        sticky
    }

    /// The combination that is registered; none where it is off, wrong or taken.
    pub fn hotkey(&self) -> Option<Hotkey> {
        match self {
            HotkeyChoice::Combination(hotkey) => Some(*hotkey),
            HotkeyChoice::Off | HotkeyChoice::Wrong(_) | HotkeyChoice::Taken(..) => None,
        }
    }

    /// The combination the settings hold, taken or not.
    pub fn combination(&self) -> Option<Hotkey> {
        match self {
            HotkeyChoice::Combination(hotkey) | HotkeyChoice::Taken(hotkey, _) => Some(*hotkey),
            HotkeyChoice::Off | HotkeyChoice::Wrong(_) => None,
        }
    }
}

/// The shortcuts as read (the order of [`Shortcut::ALL`], each with whether it is left at its default) as they are
/// registered: see [`HotkeyChoice::read_all`]. Only one that is `registered` on this system holds its key.
pub fn resolve(
    read: [(HotkeyChoice, bool); SHORTCUTS],
    registered: [bool; SHORTCUTS],
) -> [HotkeyChoice; SHORTCUTS] {
    let wanted: Vec<Option<Hotkey>> =
        read.iter().zip(registered).map(|((choice, _), on)| choice.hotkey().filter(|_| on)).collect();
    let mut done: Vec<HotkeyChoice> = Vec::with_capacity(read.len());
    for (at, (choice, factory)) in read.into_iter().enumerate() {
        let holder = |hotkey: Hotkey, done: &[HotkeyChoice]| {
            done.iter().zip(registered).position(|(c, on)| on && c.hotkey() == Some(hotkey))
        };
        let next = match choice {
            HotkeyChoice::Combination(hotkey) => match holder(hotkey, &done) {
                None => HotkeyChoice::Combination(hotkey),
                Some(by) => {
                    // A spare no earlier shortcut holds and no later one wants.
                    let spare = SPARE_HOTKEYS.iter().filter_map(|text| Hotkey::parse(text)).find(|spare| {
                        holder(*spare, &done).is_none() && !wanted[at + 1..].contains(&Some(*spare))
                    });
                    match spare.filter(|_| factory) {
                        Some(spare) => HotkeyChoice::Combination(spare),
                        None => HotkeyChoice::Taken(hotkey, Shortcut::ALL[by]),
                    }
                }
            },
            other => other,
        };
        done.push(next);
    }
    let mut all = done.into_iter();
    std::array::from_fn(|_| all.next().unwrap_or(HotkeyChoice::Off))
}

/// Whether the hotkey of the overlay is to be registered: off only by a literal `false` (`hotkey_an`). The settings
/// page has no switch for it, but a hotkey switched off holds no key.
pub fn overlay_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_ON)
}

/// Whether the hotkey of the refinery scan is to be registered: off only by a literal `false` (`hotkey_scan_an`).
pub fn scan_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_SCAN_ON)
}

/// Whether the hotkey of the handle search is to be registered: off only by a literal `false` (`hotkey_suche_ein`).
pub fn search_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_SEARCH_ON)
}

/// Whether the hotkey of the picture of the game is to be registered: off only by a literal `false` (`hotkey_bild_an`).
pub fn picture_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_PICTURE_ON)
}

/// Whether the hotkey of the main window is to be registered: off only by a literal `false`
/// (`hotkey_hauptfenster_an`).
pub fn main_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_MAIN_ON)
}

/// Whether the hotkey of the blueprint scan is to be registered: off only by a literal `false` (`hotkey_bauplan_an`).
pub fn blueprint_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_BLUEPRINT_ON)
}

/// Whether the hotkey of the stock scan into the own stock is to be registered: off only by a literal `false`
/// (`hotkey_lager_an`).
pub fn stock_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_STOCK_ON)
}

/// Whether the hotkey of the stock scan into the stock of the unit is to be registered: off only by a literal
/// `false` (`hotkey_staffellager_an`).
pub fn unit_stock_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_UNIT_STOCK_ON)
}

/// Whether the hotkey of Anti-AFK is to be registered: off only by a literal `false` (`hotkey_antiafk_an`). Without a
/// key set ([`keys::HOTKEY_ANTI_AFK`]) it holds nothing either way.
pub fn anti_afk_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_ANTI_AFK_ON)
}

/// Whether the hotkey of the signature scanner is to be registered: off only by a literal `false`
/// (`hotkey_scanner_an`). Without a key set ([`keys::HOTKEY_SCANNER`]) it holds nothing either way.
pub fn scanner_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_SCANNER_ON)
}

/// Whether the hotkey that clears the rows of the overlay is to be registered: off only by a literal `false`
/// (`hotkey_leeren_an`). Without a key set ([`keys::HOTKEY_CLEAR`]) it holds nothing either way.
pub fn clear_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_CLEAR_ON)
}

/// Whether the hotkey that opens the teaching of the signature scanner is to be registered: off only by a literal
/// `false` (`hotkey_anlernen_an`). Without a key set ([`keys::HOTKEY_LEARN`]) it holds nothing either way.
pub fn learn_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_LEARN_ON)
}

/// Whether the hotkey that shows and hides the memos over the game is to be registered: off only by a literal `false`
/// (`hotkey_haftzettel_an`). Without a key set ([`keys::HOTKEY_STICKY`]) it holds nothing either way.
pub fn sticky_hotkey_on(paths: &Paths) -> bool {
    !literal_false(paths, keys::HOTKEY_STICKY_ON)
}

/// Whether the memos over the game are shown over the game (`haftzettel_sichtbar`, off until set).
pub fn sticky_shown(paths: &Paths) -> bool {
    paths.setting_bool(keys::STICKY_SHOWN, false)
}

/// Whether the player books as a logistician of the unit (`basetool_staffellager_buchen`): only then the stock of
/// the unit takes a scan.
pub fn is_logistician(paths: &Paths) -> bool {
    paths.setting_bool(keys::LOGISTICIAN, false)
}

/// One line of the start trail about a hotkey: its name and what came of its registration.
fn trail_line(name: &str, choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    match (choice, registered) {
        (HotkeyChoice::Off, _) => format!("{name}: ausgeschaltet"),
        (HotkeyChoice::Wrong(text), _) => format!("{name}: entfaellt (ungueltig: {text})"),
        (HotkeyChoice::Taken(hotkey, by), _) => {
            format!("{name}: {} entfaellt (belegt durch {})", hotkey.text(), by.trail_name())
        }
        (HotkeyChoice::Combination(hotkey), Ok(())) => format!("{name}: {} angemeldet (ok)", hotkey.text()),
        (HotkeyChoice::Combination(_), Err(reason)) => format!("{name}: entfaellt ({reason})"),
    }
}

/// The line of the start trail about the hotkey of the handle search, in the way of [`hotkey_trail`].
pub fn search_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line("Such-Hotkey", choice, registered)
}

/// The line of the start trail about the hotkey of the picture of the game, in the way of [`hotkey_trail`].
pub fn picture_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line("Bild-Hotkey", choice, registered)
}

/// The line of the start trail about the hotkey of the main window, in the way of [`hotkey_trail`].
pub fn main_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line(Shortcut::Main.trail_name(), choice, registered)
}

/// The line of the start trail about the hotkey of the blueprint scan, in the way of [`hotkey_trail`].
pub fn blueprint_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line(Shortcut::Blueprint.trail_name(), choice, registered)
}

/// The line of the start trail about the hotkey of the stock scan into the own stock.
pub fn stock_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line(Shortcut::Stock.trail_name(), choice, registered)
}

/// The line of the start trail about the hotkey of the stock scan into the stock of the unit.
pub fn unit_stock_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line(Shortcut::UnitStock.trail_name(), choice, registered)
}

/// The line of the start trail about the hotkey of Anti-AFK: where the system cannot press keys (not Windows) it
/// says so and registers nothing; else as the others.
pub fn anti_afk_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    let name = Shortcut::AntiAfk.trail_name();
    if !crate::anti_afk::supported() {
        return format!("{name}: entfaellt (Anti-AFK geht nur unter Windows)");
    }
    trail_line(name, choice, registered)
}

/// The line of the start trail about the hotkey of the signature scanner: where the screen cannot be read it says so
/// and registers nothing; else as the others.
pub fn scanner_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    let name = Shortcut::Scanner.trail_name();
    if !crate::screen_grab::supported() {
        return format!("{name}: entfaellt (der Scanner liest hier keinen Bildschirm)");
    }
    trail_line(name, choice, registered)
}

/// The line of the start trail about the hotkey that clears the rows of the overlay, in the way of [`hotkey_trail`].
pub fn clear_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line(Shortcut::Clear.trail_name(), choice, registered)
}

/// The line of the start trail about the hotkey that opens the teaching of the signature scanner: where the screen
/// cannot be read it says so and registers nothing; else as the others.
pub fn learn_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    let name = Shortcut::Learn.trail_name();
    if !crate::screen_grab::supported() {
        return format!("{name}: entfaellt (der Scanner liest hier keinen Bildschirm)");
    }
    trail_line(name, choice, registered)
}

/// The line of the start trail about the hotkey that shows and hides the memos over the game, in the way of
/// [`hotkey_trail`].
pub fn sticky_hotkey_trail(choice: &HotkeyChoice, registered: Result<(), String>) -> String {
    trail_line(Shortcut::Sticky.trail_name(), choice, registered)
}

/// The lines of the start trail about the hotkeys, as 4.12 writes them (`hotkey_anmelden`, `hotkey_scan_anmelden`):
/// each hotkey with what came of its registration (`registered`, the reason where the system did not take it).
/// `scan` is `None` where the refinery scan cannot read at all: then 4.12 says nothing of it.
pub fn hotkey_trail(
    choice: &HotkeyChoice,
    registered: Result<(), String>,
    scan: Option<(&HotkeyChoice, Result<(), String>)>,
) -> Vec<String> {
    let mut lines = vec![trail_line("Hotkey", choice, registered)];
    if let Some((scan, registered)) = scan {
        lines.push(trail_line("Scan-Hotkey", scan, registered));
    }
    lines
}

/// The sizes the overlay and the info bar can take, in percent of the main window's size; the first is the default.
pub const SIZE_STEPS: [i64; 6] = [100, 115, 130, 150, 175, 200];

/// The step nearest to `percent`, the smaller one of two as near.
pub fn size_step(percent: i64) -> i64 {
    SIZE_STEPS.into_iter().min_by_key(|step| step.abs_diff(percent)).unwrap_or(SIZE_STEPS[0])
}

/// A size setting as a step: missing or unreadable is the default, anything else the nearest step.
pub fn size_setting(paths: &Paths, key: &str) -> i64 {
    let (smallest, largest) = (SIZE_STEPS[0], SIZE_STEPS[SIZE_STEPS.len() - 1]);
    size_step(paths.setting_int(key, smallest, Some(smallest), Some(largest)))
}

/// Everything the overlay takes from the settings, read fresh each time.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub click_through: bool,
    pub auto_through: bool,
    pub rows: usize,
    pub hotkey: Option<Hotkey>,
    /// The hotkey that reads the refinery terminal.
    pub scan_hotkey: Option<Hotkey>,
    /// The hotkey that puts the cursor into the handle search of the info bar.
    pub search_hotkey: Option<Hotkey>,
    /// The hotkey that takes the picture of the game for the signature window at once.
    pub picture_hotkey: Option<Hotkey>,
    /// The hotkey that shows the main window and brings it to the front.
    pub main_hotkey: Option<Hotkey>,
    /// The hotkey that reads the name of the blueprint beside the mouse pointer at the crafting terminal.
    pub blueprint_hotkey: Option<Hotkey>,
    /// The hotkey that reads the info card under the pointer into the own stock.
    pub stock_hotkey: Option<Hotkey>,
    /// The hotkey that reads the info card under the pointer into the stock of the unit.
    pub unit_stock_hotkey: Option<Hotkey>,
    /// The hotkey that switches Anti-AFK on and off; none until the player sets one.
    pub anti_afk_hotkey: Option<Hotkey>,
    /// The hotkey that switches the signature scanner on and off; none until the player sets one.
    pub scanner_hotkey: Option<Hotkey>,
    /// The hotkey that clears the rows of the overlay; none until the player sets one.
    pub clear_hotkey: Option<Hotkey>,
    /// The hotkey that opens the teaching of the signature scanner; none until the player sets one.
    pub learn_hotkey: Option<Hotkey>,
    /// The hotkey that shows and hides the memos over the game; none until the player sets one.
    pub sticky_hotkey: Option<Hotkey>,
    /// The memos over the game are shown over the game.
    pub sticky_shown: bool,
    pub layout: Layout,
    pub sound: bool,
    /// The volume of every sound in percent.
    pub volume: i64,
    pub mode: Mode,
    pub popup_seconds: i64,
    /// Background opacity in percent; text and icons stay solid.
    pub opacity: i64,
    /// Seconds between two looks at the Game.log.
    pub interval: i64,
    /// The icon next to the clock (Windows).
    pub tray: bool,
    /// The messages of the system, such as a refinery job that is over.
    pub system_notice: bool,
    /// The line with the state of the Executive Hangar in the open overlay.
    pub hangar_timer: bool,
    /// The own frame rate read from the picture of the game. With [`Settings::server_fps`] and
    /// [`Settings::players`] at the same time the consent to grab the screen: any of the three reads it.
    pub fps_line: bool,
    /// The frame rate of the server from the picture.
    pub server_fps: bool,
    /// The players on the shard and on the own server from the picture.
    pub players: bool,
    /// The info bar stands over the game.
    pub info_bar: bool,
    /// The size of the overlay in percent of the main window's size.
    pub size_percent: i64,
    /// The info bar shows while the game does not run too.
    pub info_bar_always: bool,
    /// The overlay shows while the game does not run too.
    pub overlay_always: bool,
    /// The size of the info bar in percent of the main window's size.
    pub info_bar_size_percent: i64,
    /// Where the info bar starts at the top while it was not dragged.
    pub info_bar_corner: crate::info_bar::Corner,
    /// Where the player dragged the info bar, per size of the main screen.
    pub info_bar_places: crate::info_bar::Places,
    /// The bridge to scmdb.net runs (`scmdb_bruecke`, off by default).
    pub scmdb: bool,
    /// The signature scanner is on (at the same time the consent to grab the screen).
    pub scanner: bool,
    /// Place, size and the extra line of the window with the scanned material.
    pub scanner_window: crate::signature_window::Layout,
    /// Where the scanner reads: the frame the player drew and the places found.
    pub scanner_hint: crate::signature_window::Hint,
    /// What opens a folded or waiting overlay for a while.
    pub events: Events,
    /// What the open overlay shows besides its rows.
    pub sections: Sections,
    /// The line "earned today" under the balance ([`keys::SHOW_EARNED_TODAY`]); on until the player hides it.
    pub earned_today: bool,
    /// The count under a standing bounty contract ([`keys::SHOW_BOUNTY`]); on until the player hides it.
    pub bounty_line: bool,
    /// The tabs of the overlay and the parts standing in windows of their own.
    pub panes: crate::overlay_tabs::Panes,
    /// The game telemetry is read (the setting of the game page), its presets and the one the overlay shows.
    pub telemetry_on: bool,
    pub telemetry_board: crate::telemetry::board::Board,
    pub telemetry_tab: usize,
    /// The small tiles of the dashboard name their value (off from the start: ring and value, the name on hover).
    pub tile_names: bool,
    /// The dashboard shows each value in a row with its name instead of the small tiles.
    pub dash_rows: bool,
    /// The thresholds of the warnings from the telemetry and the sound of the health warning.
    pub warnings: crate::telemetry::warnings::Limits,
    /// The reminder to put the helmet back on.
    pub helmet: crate::helmet::Reminder,
    /// The most contracts the game allows at a time, for the head of the bar (`3/10`).
    pub contracts_max: i64,
    /// The interface for the Stream Deck plugin runs (`streamdeck_an`, off by default).
    pub streamdeck: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            click_through: false,
            auto_through: true,
            rows: ROWS_DEFAULT as usize,
            hotkey: Hotkey::parse(DEFAULT_HOTKEY),
            scan_hotkey: Hotkey::parse(DEFAULT_SCAN_HOTKEY),
            search_hotkey: None,
            picture_hotkey: Hotkey::parse(DEFAULT_PICTURE_HOTKEY),
            main_hotkey: Hotkey::parse(DEFAULT_MAIN_HOTKEY),
            blueprint_hotkey: Hotkey::parse(DEFAULT_BLUEPRINT_HOTKEY),
            stock_hotkey: Hotkey::parse(DEFAULT_STOCK_HOTKEY),
            unit_stock_hotkey: Hotkey::parse(DEFAULT_UNIT_STOCK_HOTKEY),
            anti_afk_hotkey: None,
            scanner_hotkey: None,
            clear_hotkey: None,
            learn_hotkey: None,
            sticky_hotkey: None,
            sticky_shown: false,
            layout: Layout::default(),
            sound: true,
            volume: crate::sound::VOLUME_DEFAULT,
            mode: Mode::Always,
            popup_seconds: 6,
            opacity: 93,
            interval: 3,
            tray: true,
            system_notice: true,
            hangar_timer: false,
            fps_line: false,
            server_fps: false,
            players: false,
            size_percent: SIZE_STEPS[0],
            info_bar: INFO_BAR_DEFAULT,
            info_bar_always: INFO_BAR_ALWAYS_DEFAULT,
            overlay_always: OVERLAY_ALWAYS_DEFAULT,
            info_bar_size_percent: SIZE_STEPS[0],
            info_bar_corner: crate::info_bar::Corner::default(),
            info_bar_places: crate::info_bar::Places::default(),
            scmdb: false,
            scanner: false,
            scanner_window: crate::signature_window::Layout::default(),
            scanner_hint: crate::signature_window::Hint::default(),
            events: Events::default(),
            sections: Sections::default(),
            earned_today: true,
            bounty_line: true,
            panes: crate::overlay_tabs::Panes::default(),
            telemetry_on: true,
            telemetry_board: crate::telemetry::board::Board::shipped(),
            telemetry_tab: 0,
            tile_names: false,
            dash_rows: crate::overlay_tabs::DASH_ROWS_FROM_THE_START,
            warnings: crate::telemetry::warnings::Limits::default(),
            helmet: crate::helmet::Reminder::default(),
            contracts_max: CONTRACTS_MAX_DEFAULT,
            streamdeck: false,
        }
    }
}

impl Settings {
    /// Whether the picture of the game is read at all: any of the frame rates or the players is on.
    pub fn reads_picture(&self) -> bool {
        self.fps_line || self.server_fps || self.players
    }

    /// The settings with the limits and defaults of 4.12.
    pub fn read(paths: &Paths) -> Settings {
        let corner = paths.setting(keys::CORNER);
        let bar = paths.setting(keys::BAR);
        // Switched off only by a literal `false`, as 4.12 reads both.
        let off = |key: &str| literal_false(paths, key);
        let [
            hotkey,
            scan_hotkey,
            search_hotkey,
            picture_hotkey,
            main_hotkey,
            blueprint_hotkey,
            stock_hotkey,
            unit_stock_hotkey,
            anti_afk_hotkey,
            scanner_hotkey,
            clear_hotkey,
            learn_hotkey,
            sticky_hotkey,
        ] = HotkeyChoice::read_all(paths).map(|c| c.hotkey());
        // The overlay follows the clock of the main window the next time it reads its settings.
        crate::formats::apply_clock(paths);
        Settings {
            click_through: paths.setting_bool(keys::CLICK_THROUGH, false),
            auto_through: !off(keys::AUTO_THROUGH),
            rows: paths.setting_int(keys::ROWS, ROWS_DEFAULT, Some(ROWS_RANGE.0), Some(ROWS_RANGE.1)) as usize,
            hotkey,
            scan_hotkey,
            search_hotkey,
            picture_hotkey,
            main_hotkey,
            blueprint_hotkey,
            stock_hotkey,
            unit_stock_hotkey,
            anti_afk_hotkey,
            scanner_hotkey,
            clear_hotkey,
            learn_hotkey,
            sticky_hotkey,
            sticky_shown: sticky_shown(paths),
            layout: Layout {
                corner: Corner::from_setting(corner.as_deref()),
                bar: BarSide::from_settings(bar.as_deref(), corner.as_deref()),
            },
            sound: paths.setting_bool(keys::SOUND, true),
            volume: crate::sound::volume(paths),
            mode: Mode::from_setting(paths.setting(keys::MODE).as_deref()),
            popup_seconds: paths.setting_int(keys::POPUP_SECONDS, 6, Some(2), Some(60)),
            opacity: paths.setting_int(keys::OPACITY, 93, Some(30), Some(100)),
            interval: paths.setting_int(keys::INTERVAL, 3, Some(1), Some(60)),
            tray: paths.setting_bool(keys::TRAY, true),
            system_notice: paths.setting_bool(keys::SYSTEM_NOTICE, true),
            hangar_timer: paths.setting_bool(keys::HANGAR_TIMER, false),
            fps_line: paths.setting_bool(keys::FPS_LINE, false),
            server_fps: paths.setting_bool(keys::SERVER_FPS, paths.setting_bool(keys::FPS_LINE, false)),
            players: paths.setting_bool(keys::PLAYERS, paths.setting_bool(keys::FPS_LINE, false)),
            size_percent: size_setting(paths, keys::SIZE),
            info_bar: paths.setting_bool(keys::INFO_BAR, INFO_BAR_DEFAULT),
            info_bar_always: paths.setting_bool(keys::INFO_BAR_ALWAYS, INFO_BAR_ALWAYS_DEFAULT),
            overlay_always: paths.setting_bool(keys::OVERLAY_ALWAYS, OVERLAY_ALWAYS_DEFAULT),
            info_bar_size_percent: size_setting(paths, keys::INFO_BAR_SIZE),
            info_bar_corner: crate::info_bar::Corner::read(paths),
            info_bar_places: crate::info_bar::Places::read(paths),
            scmdb: crate::scmdb_bridge::enabled(paths),
            scanner: paths.setting_bool(crate::signature_watch::SETTING, false),
            scanner_window: crate::signature_window::Layout::read(paths),
            scanner_hint: crate::signature_window::Hint::read(paths),
            events: Events::read(paths),
            sections: Sections::read(paths),
            earned_today: paths.setting_bool(keys::SHOW_EARNED_TODAY, true),
            bounty_line: paths.setting_bool(keys::SHOW_BOUNTY, true),
            panes: crate::overlay_tabs::Panes::read(paths),
            telemetry_on: crate::telemetry::enabled(paths),
            telemetry_board: crate::telemetry::board::Board::read(paths),
            telemetry_tab: paths.setting_int(crate::telemetry::board::SETTING_OVERLAY_TAB, 0, Some(0), None) as usize,
            tile_names: paths.setting_bool(crate::overlay_tabs::keys::TILE_NAMES, false),
            dash_rows: paths.setting_bool(crate::overlay_tabs::keys::DASH_ROWS, crate::overlay_tabs::DASH_ROWS_FROM_THE_START),
            warnings: crate::telemetry::warnings::Limits::read(paths),
            helmet: crate::helmet::Reminder::read(paths),
            contracts_max: paths.setting_int(
                keys::CONTRACTS_MAX,
                CONTRACTS_MAX_DEFAULT,
                Some(CONTRACTS_MAX_RANGE.0),
                Some(CONTRACTS_MAX_RANGE.1),
            ),
            streamdeck: paths.setting_bool(crate::streamdeck::SETTING_ON, false),
        }
    }
}

// ------------------------------------------------------------ reading all logs again

/// What a reading of all logs came to (4.12 `_alles_neu_einlesen`): the logs read, the blueprints added and the
/// contracts the mission log took in or corrected. The overlay keeps it in the settings ([`keys::RESCAN_RESULT`]),
/// the main window tells it as a notice that stays until it is closed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RescanResult {
    /// When it was done (seconds since 1970); a result is told once, and only while it is fresh.
    pub at: f64,
    pub files: usize,
    pub blueprints: usize,
    pub contracts_new: usize,
    pub contracts_corrected: usize,
    /// The logs could not be read; the numbers are zero then.
    pub failed: bool,
}

/// A result older than this is not told any more (the main window was out of sight while it came).
pub const RESCAN_FRESH_SECONDS: f64 = 120.0;

impl RescanResult {
    /// A reading at `at` that could not read the logs.
    pub fn failure(at: f64) -> RescanResult {
        RescanResult { at, failed: true, ..RescanResult::default() }
    }

    /// The sentence of 4.12 with its four numbers, or the one for a reading that failed.
    pub fn phrase(&self) -> Phrase {
        if self.failed {
            return Phrase::new("neu_gelesen_fehler");
        }
        Phrase::new("neu_gelesen")
            .with("0", self.files)
            .with("1", self.blueprints)
            .with("2", self.contracts_new)
            .with("3", self.contracts_corrected)
    }

    pub fn save(&self, paths: &Paths) -> bool {
        let number = |n: usize| Value::int(i64::try_from(n).unwrap_or(i64::MAX));
        let mut fields = vec![
            ("zeit".into(), Value::Float(self.at)),
            ("dateien".into(), number(self.files)),
            ("bauplaene".into(), number(self.blueprints)),
            ("auftraege_neu".into(), number(self.contracts_new)),
            ("auftraege_berichtigt".into(), number(self.contracts_corrected)),
        ];
        if self.failed {
            fields.push(("fehler".into(), Value::Bool(true)));
        }
        paths.set_setting(keys::RESCAN_RESULT, Value::Object(fields))
    }

    /// The result kept in the settings; `None` without one or with one that cannot be read.
    pub fn load(paths: &Paths) -> Option<RescanResult> {
        let settings = paths.settings();
        let (_, value) = settings.iter().find(|(k, _)| k == keys::RESCAN_RESULT)?;
        let number = |key: &str| match value.get(key) {
            Some(Value::Int(text)) => text.parse::<usize>().ok(),
            _ => None,
        };
        let at = match value.get("zeit") {
            Some(Value::Float(at)) => *at,
            Some(Value::Int(text)) => text.parse().ok()?,
            _ => return None,
        };
        Some(RescanResult {
            at,
            files: number("dateien")?,
            blueprints: number("bauplaene")?,
            contracts_new: number("auftraege_neu")?,
            contracts_corrected: number("auftraege_berichtigt")?,
            failed: matches!(value.get("fehler"), Some(Value::Bool(true))),
        })
    }
}

// ------------------------------------------------------------ rows

/// A message that renders in the language shown, or a fixed text.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Phrase(Phrase),
    Plain(String),
}

impl Message {
    pub fn render(&self) -> String {
        match self {
            Message::Phrase(p) => p.to_string(),
            Message::Plain(s) => s.clone(),
        }
    }
}

impl From<Phrase> for Message {
    fn from(p: Phrase) -> Message {
        Message::Phrase(p)
    }
}

/// One row of the overlay.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A blueprint unlocked in the game (green tick); `caught_up` for one
    /// read back from an earlier session.
    Found { name: String, kind: String, code: String, time: String, caught_up: bool },
    /// Something explained, grey and silent; `contract` ties it to a running
    /// contract so it goes when that ends.
    Hint { text: Message, contract: Option<String> },
    /// Newly craftable in the game (blue); with a watch list title in gold.
    Catalog { name: String, kind: String, time: String, watch_title: Option<String> },
}

impl Row {
    /// The quiet line under a found blueprint: kind, code, time and the mark
    /// for a caught up one, joined by middle dots.
    pub fn found_line(kind: &str, code: &str, time: &str, caught_up: bool) -> String {
        let mut parts: Vec<String> = [kind, code].iter().filter(|p| !p.is_empty()).map(|p| p.to_string()).collect();
        parts.push(time.to_string());
        if caught_up {
            parts.push(language::t("nachlese_marke"));
        }
        parts.join(" · ")
    }
}

/// The rows, newest first, never more than the setting allows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    list: VecDeque<Row>,
}

impl Rows {
    /// Puts a row on top and lets the oldest fall out beyond `max`.
    pub fn push(&mut self, row: Row, max: usize) {
        self.list.push_front(row);
        self.trim(max);
    }

    pub fn trim(&mut self, max: usize) {
        self.list.truncate(max.max(1));
    }

    /// Clears what is shown; the blueprints stay in the collection.
    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Takes away the hint rows of a contract that ended.
    pub fn remove_contract(&mut self, contract: &str) {
        self.list.retain(|r| !matches!(r, Row::Hint { contract: Some(c), .. } if c == contract));
    }

    /// Takes away the hint rows without a contract whose text `gone` names.
    pub fn remove_hints(&mut self, gone: impl Fn(&Message) -> bool) {
        self.list.retain(|r| !matches!(r, Row::Hint { text, contract: None } if gone(text)));
    }

    pub fn iter(&self) -> impl Iterator<Item = &Row> {
        self.list.iter()
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

// ------------------------------------------------------------ when it shows

/// What the overlay is right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Open with its rows.
    Open,
    /// Folded to its bar.
    Bar,
    /// Waiting as a narrow strip with a visible hint (pop-up mode).
    Strip,
}

/// Why the overlay is open for a while only, for the hint it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Peek {
    /// Goes back after `f64` more seconds.
    Closes(f64),
    /// Stays because the pointer is on it.
    Held,
}

/// When the overlay is open, folded or waiting: the game opens it and its
/// end folds it to the bar; a find opens a folded or waiting overlay for
/// the pop-up time, held while the pointer is on it; in pop-up mode it
/// waits as a strip and the pointer on the strip opens it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Visibility {
    mode: Mode,
    game: bool,
    /// Opened or folded by hand; forgotten when the game starts or ends.
    by_hand: Option<bool>,
    /// Open for a while until then (a find, the pointer on the strip, the hotkey).
    peek_until: Option<f64>,
    hovered: bool,
}

impl Visibility {
    pub fn new(mode: Mode, game: bool) -> Visibility {
        Visibility { mode, game, ..Visibility::default() }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if mode != self.mode {
            self.mode = mode;
            self.by_hand = None;
        }
    }

    pub fn game(&self) -> bool {
        self.game
    }

    /// The state the player left it in by hand at the last run (`eingeklappt`): folded or open, until the game
    /// starts or ends. Only the mode "always" has such a state.
    pub fn restore(&mut self, folded: bool) {
        if self.mode == Mode::Always {
            self.by_hand = Some(!folded);
        }
    }

    /// Folded (`true`) or opened (`false`) by hand; `None` while it follows the game.
    pub fn folded_by_hand(&self) -> Option<bool> {
        self.by_hand.map(|open| !open)
    }

    /// The game started or ended: open with the game, folded without it.
    pub fn set_game(&mut self, running: bool) {
        if running != self.game {
            self.game = running;
            self.by_hand = None;
        }
    }

    fn resting(&self) -> Shown {
        match (self.mode, self.by_hand) {
            (Mode::Popup, _) => Shown::Strip,
            (Mode::Always, Some(true)) => Shown::Open,
            (Mode::Always, Some(false)) => Shown::Bar,
            (Mode::Always, None) if self.game => Shown::Open,
            (Mode::Always, None) => Shown::Bar,
        }
    }

    /// A new blueprint: a folded or waiting overlay opens for `seconds`;
    /// several in a row start the time over.
    pub fn found(&mut self, now: f64, seconds: f64) {
        if self.resting() != Shown::Open {
            self.peek_until = Some(now + seconds);
        }
    }

    /// The pointer came onto the window or left it. On the waiting strip it
    /// opens the overlay; on a folded bar it does nothing.
    pub fn set_hovered(&mut self, now: f64, on: bool, seconds: f64) {
        if on && !self.hovered && self.shown(now) == Shown::Strip {
            self.peek_until = Some(now + seconds);
        }
        self.hovered = on;
    }

    /// The fold arrow or the hotkey: open what is closed, close what is open.
    pub fn toggle(&mut self, now: f64, seconds: f64) {
        let open = self.shown(now) == Shown::Open;
        self.peek_until = None;
        match self.mode {
            Mode::Always => self.by_hand = Some(!open),
            Mode::Popup if !open => self.peek_until = Some(now + seconds),
            Mode::Popup => {}
        }
    }

    /// What the overlay is at `now`. A while ended with the pointer still on
    /// it keeps the overlay open until the pointer leaves.
    pub fn shown(&mut self, now: f64) -> Shown {
        let resting = self.resting();
        match self.peek_until {
            Some(_) if resting == Shown::Open => {
                self.peek_until = None;
                Shown::Open
            }
            Some(until) if now < until || self.hovered => Shown::Open,
            Some(_) => {
                self.peek_until = None;
                resting
            }
            None => resting,
        }
    }

    /// Whether and why the overlay is open for a while only.
    pub fn peek(&mut self, now: f64) -> Option<Peek> {
        if self.shown(now) != Shown::Open || self.resting() == Shown::Open {
            return None;
        }
        let until = self.peek_until?;
        Some(if self.hovered { Peek::Held } else { Peek::Closes((until - now).max(0.0)) })
    }
}

// ------------------------------------------------------------ clicks

/// The pointer: hidden by the game, and where it is (screen pixels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub hidden: bool,
    pub x: i32,
    pub y: i32,
}

/// Should clicks pass through the overlay now?
///
/// * The lock (`click_through`): yes, except where the visible pointer is on
///   the lock in the bar; that one spot stays clickable and is the way back.
/// * Else, with `auto_through`: while the game hides the pointer. Over an
///   overlay that catches clicks the system shows the pointer, so nothing
///   switches while it stands there (4.12 `auto_through_wanted`).
/// * A waiting strip never passes clicks: the pointer on it opens the overlay.
///
/// Unknown pointer: the lock passes clicks; otherwise everything stays as it is.
pub fn passes_clicks(
    settings: &Settings,
    current: bool,
    pointer: Option<Pointer>,
    window: Rect,
    lock: Option<Rect>,
    shown: Shown,
) -> bool {
    if shown == Shown::Strip {
        return false;
    }
    if settings.click_through {
        return !matches!((pointer, lock), (Some(p), Some(lock)) if !p.hidden && lock.contains(p.x, p.y));
    }
    if !settings.auto_through {
        return false;
    }
    let Some(p) = pointer else { return current };
    if window.contains(p.x, p.y) && !current {
        return current;
    }
    p.hidden
}

// ------------------------------------------------------------ the game

/// Does the game run? The process list decides; without it the log alone,
/// with the long quiet time of the contract log (4.12 `auto_update.game_running`).
pub fn game_running(process: Option<bool>, log_age: Option<f64>) -> bool {
    match process {
        Some(true) => true,
        Some(false) => log_age.is_some_and(|age| age < EXIT_QUIET_SECONDS),
        None => log_age.is_some_and(|age| age < crate::mission_log::GAME_IDLE_SEC),
    }
}

/// Seconds since the Game.log was last written, or `None` without one.
pub fn log_age(paths: &Paths) -> Option<f64> {
    let log = paths.game_log(None)?;
    let modified = std::fs::metadata(log).and_then(|m| m.modified()).ok()?;
    Some(std::time::SystemTime::now().duration_since(modified).map_or(0.0, |d| d.as_secs_f64()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect::new(0, 0, 1920, 1040);
    const SCREEN: Rect = Rect::new(0, 0, 1920, 1080);

    fn layout(corner: Corner, bar: BarSide) -> Layout {
        Layout { corner, bar }
    }

    /// A small screen (1366×768, the task bar below): the window grows away from its anchored edge, stays on the
    /// work area, moves where the free side has no room and never grows past the work area.
    #[test]
    fn the_window_grows_for_the_contracts_away_from_its_anchor_and_stays_on_the_work_area() {
        let work = Rect::new(0, 0, 1366, 728);
        let top = layout(Corner::Free, BarSide::Top);
        let bottom = layout(Corner::BottomRight, BarSide::Bottom);
        // At the top: downwards.
        let base = Rect::new(100, 20, 420, 300);
        assert_eq!(grown(top, base, 200, work), Rect::new(100, 20, 420, 500));
        // At the bottom: upwards, the bottom edge stays.
        let base = Rect::new(900, 420, 420, 300);
        let r = grown(bottom, base, 200, work);
        assert_eq!((r.y, r.h, r.bottom()), (220, 500, base.bottom()));
        // Anchored at the top but standing low: it moves up instead of leaving the screen.
        let base = Rect::new(100, 400, 420, 300);
        let r = grown(top, base, 200, work);
        assert_eq!((r.h, r.bottom()), (500, work.bottom()));
        // More than the screen holds: as high as the work area less the gaps, wholly on it.
        for (l, base) in [(top, Rect::new(100, 20, 420, 300)), (bottom, Rect::new(900, 420, 420, 300))] {
            let r = grown(l, base, 5000, work);
            assert_eq!(r.h, work.h - 2 * EDGE, "{l:?}");
            assert!(work.holds(r), "{l:?}: {r:?}");
            assert_eq!((r.x, r.w), (base.x, base.w), "the width stays");
        }
        // Nothing to grow and a window that already fills the screen: no change.
        let base = Rect::new(100, 20, 420, 300);
        assert_eq!(grown(top, base, 0, work), base);
        assert_eq!(grown(top, base, -50, work), base);
        let full = Rect::new(0, 0, 420, 728);
        assert_eq!(grown(top, full, 100, work), full);
        assert_eq!(growth_room(base, work), 728 - 16 - 300);
        assert_eq!(growth_room(full, work), 0);
    }

    #[test]
    fn corners_sit_on_the_work_area_with_a_gap() {
        let here = Rect::new(500, 300, 400, 600);
        let at = |c| corner_place(layout(c, BarSide::Top), 400, 600, here, WORK);
        assert_eq!(at(Corner::TopLeft), (8, 8));
        assert_eq!(at(Corner::TopRight), (1920 - 400 - 8, 8));
        assert_eq!(at(Corner::BottomLeft), (8, 1040 - 600 - 8));
        assert_eq!(at(Corner::BottomRight), (1512, 432));
        assert_eq!(at(Corner::Free), (500, 300), "free stays where it is");
    }

    #[test]
    fn a_free_overlay_with_the_bar_below_keeps_its_bottom_edge() {
        // Folding from 600 to 26 high: the bar must not jump up.
        let open = Rect::new(500, 300, 400, 600);
        let (x, y) = corner_place(layout(Corner::Free, BarSide::Bottom), 400, 26, open, WORK);
        assert_eq!((x, y + 26), (500, open.bottom()));
        let (_, y) = corner_place(layout(Corner::Free, BarSide::Top), 400, 26, open, WORK);
        assert_eq!(y, 300, "bar on top keeps the top edge");
    }

    #[test]
    fn a_window_larger_than_the_screen_is_made_smaller_not_pushed_out() {
        let huge = Rect::new(1700, 900, 3000, 2000);
        let fitted = fit_work_area(Corner::BottomRight, huge, WORK);
        assert_eq!(fitted, Rect::new(8, 8, 1920 - 16, 1040 - 16));
        assert!(fitted.right() <= WORK.right() && fitted.bottom() <= WORK.bottom());
        // Free keeps its place, only the size is capped.
        let free = fit_work_area(Corner::Free, huge, WORK);
        assert_eq!((free.x, free.y, free.w), (1700, 900, 1904));
    }

    #[test]
    fn the_grip_grows_away_from_the_anchored_edges() {
        let window = Rect::new(1000, 400, 400, 500);
        // Free, bar on top: top left stays.
        let r = resized(layout(Corner::Free, BarSide::Top), window, (1600, 1100), 300, Some(WORK));
        assert_eq!(r, Rect::new(1000, 400, 600, 700));
        // Bottom right corner: bottom right stays, the window grows up and left.
        let r = resized(layout(Corner::BottomRight, BarSide::Bottom), window, (800, 100), 300, Some(WORK));
        assert_eq!((r.right(), r.bottom()), (window.right(), window.bottom()));
        assert_eq!((r.w, r.h), (600, 800));
        // Never narrower than the bar, never lower than 160.
        let r = resized(layout(Corner::Free, BarSide::Top), window, (1001, 401), 300, Some(WORK));
        assert_eq!((r.w, r.h), (300, MIN_RESIZE_HEIGHT));
        // A free overlay with the bar below fixes the bottom edge.
        assert_eq!(layout(Corner::Free, BarSide::Bottom).anchored(), (true, false));
    }

    #[test]
    fn geometry_reads_and_writes_like_4_12() {
        assert_eq!(parse_geometry("541x387+-571+15"), Some((541, 387, Some((-571, 15)))));
        assert_eq!(parse_geometry("440x1000"), Some((440, 1000, None)));
        assert_eq!(geometry_text(Rect::new(-571, 15, 541, 387)), "541x387+-571+15");
        for wrong in ["", "x", "10x", "10x10+5", "10x10+a+5", "-10x10+0+0", "10x10+0+0+0", "10x10-5-5"] {
            assert_eq!(parse_geometry(wrong), None, "{wrong}");
        }
    }

    fn screens<'a>(on: &'a dyn Fn(i32, i32, i32) -> bool, work: &'a dyn Fn(i32, i32) -> Rect) -> Screens<'a> {
        Screens { primary: SCREEN, primary_work: WORK, on_a_screen: on, work_at: work }
    }

    const DEFAULT: (i32, i32) = (440, 300);

    /// A place off every screen comes back to the middle of the main screen
    /// and keeps the size the user gave it.
    #[test]
    fn a_place_off_every_screen_comes_back_with_its_size() {
        let on = |x: i32, y: i32, w: i32| x + w > 40 && x < 1920 - 40 && (0..1080).contains(&y);
        let work = |_: i32, _: i32| WORK;
        let s = screens(&on, &work);
        let bar = BarSide::Top;
        let lost = Remembered { w: 541, h: 387, place: Some((-30_000, 15)) };
        assert_eq!(start_place(Some(lost), DEFAULT, bar, &s), Rect::new((1920 - 541) / 2, (1080 - 387) / 2, 541, 387));
        // „In die Mitte holen“: the size alone, also centred with it.
        let size_only = Remembered { w: 541, h: 387, place: None };
        assert_eq!(start_place(Some(size_only), DEFAULT, bar, &s), Rect::new(689, 346, 541, 387));
        // Too large for the main screen: shrunk to its work area.
        let huge = Remembered { w: 5000, h: 3000, place: None };
        assert_eq!(start_place(Some(huge), DEFAULT, bar, &s), Rect::new(8, 28, 1920 - 16, 1040 - 16));
        // A place on the screen stays, its size limited to the work area.
        let kept = Remembered { w: 600, h: 2000, place: Some((100, 50)) };
        assert_eq!(start_place(Some(kept), DEFAULT, bar, &s), Rect::new(100, 50, 600, 1040 - 16));
        // Nothing remembered: the default size in the middle.
        assert_eq!(start_place(None, DEFAULT, bar, &s), Rect::new(740, 390, 440, 300));
    }

    /// Three monitors: the main one, one above it, a tall one left above. A
    /// folded overlay remembered just below the main screen lies on none of
    /// them and comes back to the middle of the main screen with its size.
    #[test]
    fn a_folded_bar_below_the_main_screen_comes_back() {
        let monitors = [(0, 0, 5120, 1440), (0, -1440, 5120, 1440), (-1440, -2018, 1440, 3440)];
        let on = |x: i32, y: i32, w: i32| crate::screen::title_visible(x, y, w, &monitors);
        let work = |_: i32, _: i32| Rect::new(0, 0, 5120, 1400);
        let s = Screens {
            primary: Rect::new(0, 0, 5120, 1440),
            primary_work: Rect::new(0, 0, 5120, 1400),
            on_a_screen: &on,
            work_at: &work,
        };
        let lost = Remembered { w: 612, h: 26, place: Some((9, 1451)) };
        for bar in [BarSide::Bottom, BarSide::Top] {
            let back = start_place(Some(lost), DEFAULT, bar, &s);
            assert_eq!(back, Rect::new((5120 - 612) / 2, (1440 - 26) / 2, 612, 26), "{bar:?}");
        }
        // Counterpart: the same window just above the edge stays where it is.
        let seen = Remembered { w: 612, h: 26, place: Some((9, 1400)) };
        assert_eq!(start_place(Some(seen), DEFAULT, BarSide::Top, &s), Rect::new(9, 1400, 612, 26));
    }

    #[test]
    fn with_the_bar_below_its_strip_must_be_on_a_screen() {
        let on = |x: i32, y: i32, w: i32| x + w > 40 && x < 1880 && (0..1070).contains(&y);
        let work = |_: i32, _: i32| WORK;
        let s = screens(&on, &work);
        let low = Remembered { w: 400, h: 900, place: Some((100, 600)) };
        assert_eq!(start_place(Some(low), DEFAULT, BarSide::Top, &s).y, 600);
        let back = start_place(Some(low), DEFAULT, BarSide::Bottom, &s);
        assert_eq!((back.w, back.h, back.y), (400, 900, (1080 - 900) / 2), "back to the middle, size kept");
    }

    #[test]
    fn a_remembered_size_reads_back_in_pixels() {
        let r = Remembered { w: 400, h: 300, place: Some((-571, 15)) };
        assert_eq!(r.to_pixels(1.25), Remembered { w: 500, h: 375, place: Some((-714, 19)) });
        assert_eq!(Remembered { place: None, ..r }.to_pixels(1.5).place, None);
    }

    #[test]
    fn coming_back_from_the_strip_starts_at_the_last_open_place() {
        let open = Rect::new(1000, 200, 400, 600);
        let layout = Layout::default();
        // Ten pop-ups in a row: the open place never moves.
        let mut last = open;
        for _ in 0..10 {
            let strip = strip_place(layout, last, 150, 22);
            let from = placed_from(Some(Shown::Strip), strip, last);
            last = place(layout, (open.w, open.h), from, WORK);
        }
        assert_eq!(last, open);
        // Folding from the open window starts where it stands.
        assert_eq!(placed_from(Some(Shown::Open), open, Rect::default()), open);
    }

    #[test]
    fn corner_and_bar_settings_like_4_12() {
        assert_eq!(Corner::from_setting(Some("unten-rechts")), Corner::BottomRight);
        assert_eq!(Corner::from_setting(Some("irgendwo")), Corner::Free);
        assert_eq!(Corner::from_setting(None), Corner::Free);
        for (c, name) in CORNERS {
            assert_eq!(Corner::from_setting(Some(name)), c);
            assert_eq!(c.setting(), name);
        }
        // Own setting first, then the corner.
        assert_eq!(BarSide::from_settings(Some("oben"), Some("unten-links")), BarSide::Top);
        assert_eq!(BarSide::from_settings(None, Some("unten-links")), BarSide::Bottom);
        assert_eq!(BarSide::from_settings(Some("quer"), Some("oben-links")), BarSide::Top);
        assert_eq!(BarSide::from_settings(Some(" unten "), None), BarSide::Bottom);
    }

    #[test]
    fn the_strip_sits_where_the_overlay_waits() {
        let last = Rect::new(1000, 200, 400, 600);
        assert_eq!(strip_place(layout(Corner::TopLeft, BarSide::Top), last, 100, 20), Rect::new(1000, 200, 100, 20));
        assert_eq!(strip_place(layout(Corner::TopRight, BarSide::Top), last, 100, 20).x, 1300);
        assert_eq!(strip_place(layout(Corner::Free, BarSide::Top), last, 100, 20).x, 1150);
        assert_eq!(strip_place(layout(Corner::BottomLeft, BarSide::Bottom), last, 100, 20).y, 780);
    }

    /// Folded bar and waiting strip lie inside the open place in every
    /// layout: the window can keep the open size while it folds.
    #[test]
    fn bar_and_strip_lie_inside_the_open_place() {
        let work = Rect::new(0, 0, 1920, 1040);
        let corners = [Corner::Free, Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight];
        for corner in corners {
            for bar in [BarSide::Top, BarSide::Bottom] {
                let l = layout(corner, bar);
                let open = place(l, (440, 300), Rect::new(700, 300, 440, 300), work);
                let folded = place(l, (MIN_BAR_WIDTH, 30), open, work);
                let strip = strip_place(l, open, 180, 22);
                assert!(open.holds(folded), "{corner:?} {bar:?}: bar {folded:?} outside {open:?}");
                assert!(open.holds(strip), "{corner:?} {bar:?}: strip {strip:?} outside {open:?}");
            }
        }
        let a = Rect::new(10, 20, 30, 40);
        assert_eq!(a.union(Rect::new(0, 50, 5, 30)), Rect::new(0, 20, 40, 60));
        assert!(a.holds(a) && !a.holds(Rect::new(11, 20, 30, 40)));
        assert_eq!(a.relative_to(10, 10), Rect::new(0, 10, 30, 40));
    }

    /// Let go a few pixels beside another window of the program, a window goes edge to edge with it, by the same
    /// distance as onto the edge of the screen; a window that does not stand beside it (its span across lies further
    /// off) pulls nothing, and the screen still holds the window.
    #[test]
    fn a_window_let_go_near_another_window_snaps_onto_its_edge() {
        let screen = Rect::new(0, 0, 1920, 1080);
        let work = Rect::new(0, 0, 1920, 1032);
        let overlay = Rect::new(600, 200, 400, 500);
        let at = |x, y| snapped_to(Rect::new(x, y, 300, 200), screen, work, &[overlay]);
        // Right of the overlay, 12 pixels off: onto its right edge; its top lines up with the overlay's too.
        assert_eq!(at(1012, 209), Rect::new(1000, 200, 300, 200));
        // Left of it, 16 pixels off: still; 17: it stays.
        assert_eq!(at(600 - 300 - 16, 400), Rect::new(300, 400, 300, 200));
        assert_eq!(at(600 - 300 - 17, 400), Rect::new(283, 400, 300, 200));
        // Under it, a little over its foot: onto it, the left edges line up.
        assert_eq!(at(590, 694), Rect::new(600, 700, 300, 200));
        // Far below the overlay its left edge pulls nothing.
        assert_eq!(at(1010, 700), Rect::new(1000, 700, 300, 200), "at its foot corner: still beside it");
        assert_eq!(at(1010, 760), Rect::new(1010, 760, 300, 200), "no longer beside it");
        // Half over the top left corner of the screen: onto the screen, the window beside it does not pull it off.
        assert_eq!(snapped_to(Rect::new(-150, -90, 300, 200), screen, work, &[overlay]), Rect::new(0, 0, 300, 200));
        // Its own place in the list does not count.
        let me = Rect::new(1012, 500, 300, 200);
        assert_eq!(snapped_to(me, screen, work, &[me]), me);
        // Without other windows it is [`snapped`].
        for x in [-12, 9, 600, 1503, 1520, 1700] {
            let r = Rect::new(x, 13, 400, 300);
            assert_eq!(snapped_to(r, screen, work, &[]), snapped(r, screen, work));
        }
    }

    /// Let go a few pixels before an edge of the screen or of the work area, the window goes onto it; further away
    /// it stays where it was let go, but never beyond the screen.
    #[test]
    fn a_window_let_go_near_an_edge_snaps_onto_it_and_stays_on_the_screen() {
        // 1920 x 1080 with a task bar of 48 at the bottom.
        let screen = Rect::new(0, 0, 1920, 1080);
        let work = Rect::new(0, 0, 1920, 1032);
        let at = |x, y| snapped(Rect::new(x, y, 400, 300), screen, work);
        assert_eq!(at(9, 13), Rect::new(0, 0, 400, 300), "near the top left corner");
        assert_eq!(at(1920 - 400 - 16, 500), Rect::new(1520, 500, 400, 300), "16 pixels: still onto the right edge");
        assert_eq!(at(1920 - 400 - 17, 500), Rect::new(1503, 500, 400, 300), "17 pixels: it stays");
        assert_eq!(at(-12, 500), Rect::new(0, 500, 400, 300), "a little over the edge: back onto it");
        // Above the task bar, onto the work area; over it, onto the bottom of the screen.
        assert_eq!(at(700, 1032 - 300 - 5), Rect::new(700, 732, 400, 300));
        assert_eq!(at(700, 1080 - 300 - 4), Rect::new(700, 780, 400, 300));
        // Far off the screen: held on it.
        assert_eq!(at(5000, -900), Rect::new(1520, 0, 400, 300));
        assert_eq!(at(-5000, 4000), Rect::new(0, 780, 400, 300));
        // In the middle nothing moves.
        assert_eq!(at(600, 400), Rect::new(600, 400, 400, 300));
        // A second screen to the right with negative places above: its own edges.
        let right = Rect::new(1920, -200, 2560, 1440);
        assert_eq!(snapped(Rect::new(1930, -190, 400, 300), right, right), Rect::new(1920, -200, 400, 300));
        // A window larger than the screen keeps its top left corner on it.
        assert_eq!(snapped(Rect::new(300, 200, 3000, 2000), screen, work), Rect::new(0, 0, 3000, 2000));
        assert_eq!(held_inside(Rect::new(10, 20, 30, 40), Rect::new(0, 0, 100, 100)), Rect::new(10, 20, 30, 40));
        assert_eq!(held_inside(Rect::new(90, -5, 30, 40), Rect::new(0, 0, 100, 100)), Rect::new(70, 0, 30, 40));
    }

    #[test]
    fn hotkeys_like_4_12() {
        let b = Hotkey::parse("Strg+Alt+B").unwrap();
        assert_eq!((b.ctrl, b.alt, b.shift, b.key), (true, true, false, u16::from(b'B')));
        assert_eq!(Hotkey::parse("ctrl - shift - f12").unwrap().key, 0x7b);
        assert_eq!(Hotkey::parse("Alt+7").unwrap().key, u16::from(b'7'));
        for wrong in ["", "B", "7", "Strg+Alt", "Strg+A+B", "Strg+F25", "Strg+F0", "Strg+Ä", "Strg+Tab", "Strg+F1x"] {
            assert_eq!(Hotkey::parse(wrong), None, "{wrong}");
        }
    }

    /// One key by itself, as Kuehlwagen asked for (F13 for the handle search): F1–F24, Pause, Rollen, Einfg and the
    /// arithmetic keys of the number block. A letter or a digit by itself would catch what is typed in the game, and
    /// keys the parser does not know (Space, Enter, Esc, Tab, the arrows) stay out with a modifier as without.
    #[test]
    fn a_key_that_is_never_typed_is_a_hotkey_by_itself() {
        let f13 = Hotkey::parse("F13").expect("F13 by itself");
        assert_eq!(f13, Hotkey { ctrl: false, alt: false, shift: false, key: 0x7c });
        assert_eq!(f13.text(), "F13", "written as read");
        for (text, code) in [
            ("F1", 0x70),
            ("f24", 0x87),
            ("Pause", 0x13),
            ("Rollen", 0x91),
            ("Scroll Lock", 0x91),
            ("Einfg", 0x2d),
            ("Insert", 0x2d),
            ("NumGeteilt", 0x6f),
            ("Num/", 0x6f),
            ("NumMal", 0x6a),
            ("NumMinus", 0x6d),
            ("numplus", 0x6b),
        ] {
            let hotkey = Hotkey::parse(text).unwrap_or_else(|| panic!("{text}"));
            assert_eq!((hotkey.ctrl, hotkey.alt, hotkey.shift, hotkey.key), (false, false, false, code), "{text}");
            assert!(Hotkey::stands_alone(code), "{text}");
        }
        // The named keys are written by their names, with a modifier as without, and read back the same.
        for (name, code, _) in NAMED_KEYS {
            for text in [name.to_string(), format!("Strg+Umschalt+{name}")] {
                let hotkey = Hotkey::parse(&text).unwrap_or_else(|| panic!("{text}"));
                assert_eq!((hotkey.key, hotkey.text()), (code, text.clone()), "{text}");
            }
        }
        // Letters and digits only with a modifier.
        for text in ["A", "a", "Z", "0", "9", " q "] {
            assert_eq!(Hotkey::parse(text), None, "{text}");
            assert!(Hotkey::parse(&format!("Alt+{text}")).is_some(), "Alt+{text}");
        }
        for code in (u16::from(b'A')..=u16::from(b'Z')).chain(u16::from(b'0')..=u16::from(b'9')) {
            assert!(!Hotkey::stands_alone(code), "{code:#x}");
        }
        // Keys of typing are no hotkey at all.
        for text in ["Space", "Leertaste", "Enter", "Esc", "Tab", "Links", "Left", "Up", "Entf", "Num", "Num+", "Num-"] {
            assert_eq!(Hotkey::parse(text), None, "{text}");
            assert_eq!(Hotkey::parse(&format!("Strg+{text}")), None, "Strg+{text}");
        }
    }

    /// F13 to F24 (keys of macro keyboards and of tools such as AutoHotkey) are taken with the Windows key codes
    /// 0x7C to 0x87 and are written back as they were typed.
    #[test]
    fn the_function_keys_run_to_f24() {
        assert_eq!(Hotkey::parse("Strg+F13").unwrap().key, 0x7c);
        assert_eq!(Hotkey::parse("alt + umschalt + f24").unwrap().key, 0x87);
        for n in 1..=LAST_F_KEY {
            let text = format!("Alt+F{n}");
            let hotkey = Hotkey::parse(&text).unwrap_or_else(|| panic!("{text}"));
            assert_eq!(hotkey.key, 0x70 + n - 1, "{text}");
            assert_eq!(hotkey.text(), text, "written as read");
        }
    }

    #[test]
    fn rows_stay_newest_first_and_within_the_limit() {
        let mut rows = Rows::default();
        for n in 0..8 {
            let row = Row::Found {
                name: format!("BP {n}"),
                kind: String::new(),
                code: String::new(),
                time: String::new(),
                caught_up: false,
            };
            rows.push(row, 5);
        }
        let names: Vec<String> = rows
            .iter()
            .filter_map(|r| match r {
                Row::Found { name, .. } => Some(name.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["BP 7", "BP 6", "BP 5", "BP 4", "BP 3"]);
        rows.push(Row::Hint { text: Message::Plain("x".into()), contract: Some("A".into()) }, 5);
        rows.remove_contract("A");
        assert_eq!(rows.len(), 4);
        // Only the hints without a contract whose text is named go; the others stay where they are.
        rows.push(Row::Hint { text: Message::Plain("weg".into()), contract: None }, 9);
        rows.push(Row::Hint { text: Message::Plain("bleibt".into()), contract: None }, 9);
        rows.push(Row::Hint { text: Message::Plain("weg".into()), contract: Some("B".into()) }, 9);
        rows.remove_hints(|text| text.render() == "weg");
        assert_eq!(rows.len(), 6, "{rows:?}");
        assert!(rows.iter().all(|r| !matches!(r, Row::Hint { text, contract: None } if text.render() == "weg")));
        rows.clear();
        assert!(rows.is_empty());
    }

    #[test]
    fn the_found_line_joins_what_is_known() {
        assert_eq!(
            Row::found_line("Kühler", "Militär · S2 · A", "12:00:01", false),
            "Kühler · Militär · S2 · A · 12:00:01"
        );
        assert_eq!(Row::found_line("", "", "12:00:01", false), "12:00:01");
        assert!(Row::found_line("Helm", "", "08:00:00", true).starts_with("Helm · 08:00:00 · "));
    }

    #[test]
    fn the_overlay_comes_with_the_game_and_folds_without_it() {
        let mut v = Visibility::new(Mode::Always, false);
        assert_eq!(v.shown(0.0), Shown::Bar);
        v.set_game(true);
        assert_eq!(v.shown(1.0), Shown::Open);
        v.toggle(2.0, 6.0);
        assert_eq!(v.shown(2.0), Shown::Bar, "folded by hand");
        // A find opens the folded bar for a while, then it folds again.
        v.found(3.0, 6.0);
        assert_eq!(v.shown(4.0), Shown::Open);
        assert_eq!(v.peek(5.0), Some(Peek::Closes(4.0)));
        assert_eq!(v.shown(9.5), Shown::Bar);
        // The game ends: folded, also after opening by hand before.
        v.toggle(10.0, 6.0);
        assert_eq!(v.shown(10.0), Shown::Open);
        v.set_game(false);
        assert_eq!(v.shown(11.0), Shown::Bar);
    }

    #[test]
    fn the_pointer_on_it_holds_the_overlay_open() {
        let mut v = Visibility::new(Mode::Always, false);
        v.found(0.0, 6.0);
        v.set_hovered(1.0, true, 6.0);
        assert_eq!(v.shown(30.0), Shown::Open, "held while the pointer is on it");
        assert_eq!(v.peek(30.0), Some(Peek::Held));
        v.set_hovered(31.0, false, 6.0);
        assert_eq!(v.shown(31.0), Shown::Bar);
        // The pointer on a folded bar opens nothing.
        v.set_hovered(32.0, true, 6.0);
        assert_eq!(v.shown(33.0), Shown::Bar);
    }

    /// Pop-up mode: waits as a strip, a find opens it, it goes back, after a
    /// wait the pointer brings it back. (That the rows are drawn again is
    /// checked on the real window by the self-check.)
    #[test]
    fn popup_hides_waits_and_comes_back() {
        let mut v = Visibility::new(Mode::Popup, true);
        assert_eq!(v.shown(0.0), Shown::Strip, "waits as a strip, also while the game runs");
        v.found(1.0, 6.0);
        assert_eq!(v.shown(2.0), Shown::Open);
        assert_eq!(v.peek(2.0), Some(Peek::Closes(5.0)), "says it hides");
        assert_eq!(v.shown(7.5), Shown::Strip, "hidden after the pop-up time");
        // Wait, then the pointer on the strip brings it back.
        v.set_hovered(60.0, true, 6.0);
        assert_eq!(v.shown(60.1), Shown::Open);
        v.set_hovered(61.0, false, 6.0);
        assert_eq!(v.shown(62.0), Shown::Open, "the time still runs after the pointer left");
        assert_eq!(v.shown(66.5), Shown::Strip);
        // The hotkey opens it too.
        v.toggle(70.0, 6.0);
        assert_eq!(v.shown(70.0), Shown::Open);
        v.toggle(71.0, 6.0);
        assert_eq!(v.shown(71.0), Shown::Strip);
    }

    #[test]
    fn clicks_pass_through_except_on_the_lock() {
        let window = Rect::new(100, 100, 400, 600);
        let lock = Rect::new(400, 104, 20, 20);
        let mut s = Settings { click_through: true, ..Settings::default() };
        let at = |x, y, hidden| Some(Pointer { hidden, x, y });
        assert!(passes_clicks(&s, false, at(200, 300, false), window, Some(lock), Shown::Open));
        assert!(!passes_clicks(&s, true, at(410, 110, false), window, Some(lock), Shown::Open), "the hole");
        assert!(passes_clicks(&s, true, at(410, 110, true), window, Some(lock), Shown::Open), "hidden: no hole");
        assert!(!passes_clicks(&s, true, at(410, 110, false), window, Some(lock), Shown::Strip), "strip catches");
        assert!(passes_clicks(&s, false, None, window, Some(lock), Shown::Open), "unknown pointer: the lock decides");
        // Automatic: only while the game hides the pointer.
        s.click_through = false;
        assert!(passes_clicks(&s, false, at(900, 900, true), window, None, Shown::Open));
        assert!(!passes_clicks(&s, true, at(900, 900, false), window, None, Shown::Open));
        assert!(!passes_clicks(&s, false, at(200, 200, true), window, None, Shown::Open), "inside: stays");
        assert!(passes_clicks(&s, true, at(200, 200, true), window, None, Shown::Open), "already through: stays");
        assert!(passes_clicks(&s, true, None, window, None, Shown::Open), "unknown pointer: stays");
        s.auto_through = false;
        assert!(!passes_clicks(&s, true, at(900, 900, true), window, None, Shown::Open));
    }

    fn events_paths(name: &str) -> (Paths, std::path::PathBuf) {
        use crate::paths::Host;
        use crate::pypath::Flavor;
        let dir = crate::testdir::fresh(name);
        let home = dir.to_string_lossy().into_owned();
        (Paths::new(Host::new(Flavor::Posix, &[("HOME", &home)], &home)), dir)
    }

    #[test]
    fn only_the_blueprint_and_the_warnings_open_by_default() {
        let events = Events::default();
        for event in Event::ALL {
            assert_eq!(events.contains(event), matches!(event, Event::Blueprint | Event::Warning), "{event:?}");
        }
        assert_eq!(keys::EVENT_WARNING, "overlay_bei_warnung");
        assert_eq!(Settings::default().events, events);
    }

    #[test]
    fn every_event_has_a_key_of_its_own() {
        let mut keys: Vec<&str> = Event::ALL.iter().map(|e| e.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), Event::ALL.len());
        let mut set = Events::default();
        for event in Event::ALL {
            set = set.with(event, true);
        }
        for event in Event::ALL {
            assert!(set.contains(event));
            let without = set.with(event, false);
            assert!(!without.contains(event));
            assert_eq!(Event::ALL.iter().filter(|e| without.contains(**e)).count(), Event::ALL.len() - 1);
        }
    }

    #[test]
    fn every_part_shows_by_default_but_the_bank_and_one_switch_takes_away_only_its_own() {
        let (paths, dir) = events_paths("anzeigen-lesen");
        assert_eq!(Settings::read(&paths).sections, Sections::default());
        assert_eq!(Settings::default().sections, Sections::default());
        for section in Section::ALL {
            let off = matches!(section, Section::Bank | Section::Balance);
            assert_eq!(Sections::default().contains(section), !off, "{section:?}");
        }
        // The bank balances come with their own switch only.
        paths.set_setting(keys::SHOW_BANK, Value::Bool(true));
        assert!(Settings::read(&paths).sections.contains(Section::Bank));
        paths.set_setting(keys::SHOW_BANK, Value::Bool(false));
        assert!(!Settings::read(&paths).sections.contains(Section::Bank));
        paths.set_setting(keys::SHOW_BANK, Value::Bool(true));
        let mut keys: Vec<&str> = Section::ALL.iter().map(|s| s.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), Section::ALL.len());
        paths.set_setting(keys::SHOW_CONTRACTS, Value::Bool(false));
        let read = Settings::read(&paths).sections;
        assert!(!read.contains(Section::Contracts));
        for section in [
            Section::Location,
            Section::Shard,
            Section::Refinery,
            Section::Workbench,
            Section::Update,
            Section::Armistice,
            Section::Cooldowns,
            Section::Needs,
            Section::Health,
        ] {
            assert!(read.contains(section), "{section:?}");
        }
        // The countdowns of ended contracts by their own switch, on without the key.
        assert_eq!(keys::SHOW_COOLDOWNS, "overlay_zeige_wartezeiten");
        paths.set_setting(keys::SHOW_COOLDOWNS, Value::Bool(false));
        let read = Settings::read(&paths).sections;
        assert!(!read.contains(Section::Cooldowns) && read.contains(Section::Refinery) && read.contains(Section::Update));
        paths.set_setting(keys::SHOW_COOLDOWNS, Value::Bool(true));
        // The jobs of the fabricator by their own switch, the others stay.
        paths.set_setting(keys::SHOW_WORKBENCH, Value::Bool(false));
        let read = Settings::read(&paths).sections;
        assert!(!read.contains(Section::Workbench) && read.contains(Section::Refinery));
        // The most contracts: ten by default, the player's number within its limits.
        assert_eq!(Settings::read(&paths).contracts_max, 10);
        paths.set_setting(keys::CONTRACTS_MAX, Value::int(12));
        assert_eq!(Settings::read(&paths).contracts_max, 12);
        paths.set_setting(keys::CONTRACTS_MAX, Value::int(0));
        assert_eq!(Settings::read(&paths).contracts_max, CONTRACTS_MAX_RANGE.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_lines_of_the_telemetry_each_have_their_own_switch_and_the_warnings_their_limits() {
        let (paths, dir) = events_paths("telemetrie-zeilen");
        assert_eq!(
            (keys::SHOW_BALANCE, keys::SHOW_NEEDS, keys::SHOW_HEALTH),
            ("overlay_zeige_kontostand", "overlay_zeige_hunger_durst", "overlay_zeige_gesundheit")
        );
        let read = Settings::read(&paths);
        assert_eq!(read.warnings, crate::telemetry::warnings::Limits::default());
        assert_eq!(read.warnings.needs_below, 20);
        assert_eq!(read.warnings.health_below, 30);
        assert!(!read.warnings.health_sound, "the sound is off from the factory");
        assert!(!read.sections.contains(Section::Balance));
        assert!(read.sections.contains(Section::Needs) && read.sections.contains(Section::Health));
        paths.set_setting(keys::SHOW_BALANCE, Value::Bool(true));
        paths.set_setting(keys::SHOW_NEEDS, Value::Bool(false));
        let read = Settings::read(&paths).sections;
        assert!(read.contains(Section::Balance) && !read.contains(Section::Needs) && read.contains(Section::Health));
        paths.set_setting(keys::SHOW_HEALTH, Value::Bool(false));
        let read = Settings::read(&paths).sections;
        assert!(!read.contains(Section::Health) && read.contains(Section::Balance) && read.contains(Section::Cooldowns));
        assert!(Section::ALL.len() <= 16, "the set holds sixteen bits");
        // The line "earned today" is on until hidden, apart from the switches of the settings page.
        assert_eq!(keys::SHOW_EARNED_TODAY, "overlay_zeige_heute_verdient");
        assert!(Settings::read(&paths).earned_today && Settings::default().earned_today);
        paths.set_setting(keys::SHOW_EARNED_TODAY, Value::Bool(false));
        assert!(!Settings::read(&paths).earned_today, "hidden stays hidden");
        assert!(!Section::ALL.iter().any(|s| s.key() == keys::SHOW_EARNED_TODAY), "no row of the settings page moves");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// ⚠ Off Windows the game gets every key of a combination, and Strg alone makes the figure lie down: the
    /// defaults have no Strg, and they are the same on every system.
    #[test]
    fn the_default_hotkeys_are_the_same_everywhere_and_without_strg() {
        let defaults = [
            DEFAULT_HOTKEY,
            DEFAULT_SCAN_HOTKEY,
            DEFAULT_SEARCH_HOTKEY,
            DEFAULT_PICTURE_HOTKEY,
            DEFAULT_MAIN_HOTKEY,
            DEFAULT_BLUEPRINT_HOTKEY,
            DEFAULT_STOCK_HOTKEY,
            DEFAULT_UNIT_STOCK_HOTKEY,
        ];
        for text in defaults {
            let hotkey = Hotkey::parse(text).unwrap_or_else(|| panic!("{text}"));
            // Umschalt only for the scan into the stock of the unit: the pair F8 and Umschalt+F8 is the rule of that
            // scan, and no key of the game is bound to it.
            assert!(!hotkey.ctrl && (!hotkey.shift || text == DEFAULT_UNIT_STOCK_HOTKEY), "{text}");
            assert_eq!(hotkey.text(), text, "written as read");
        }
        let unique: std::collections::HashSet<&str> = defaults.into_iter().collect();
        assert_eq!(unique.len(), defaults.len(), "no two shortcuts share a default");
    }

    /// A player of a version before the F keys keeps the hotkeys he had; a hotkey he set stays, and a newer
    /// version or a first start writes nothing.
    #[test]
    fn a_player_of_an_older_version_keeps_his_hotkeys() {
        let (paths, dir) = events_paths("alte-tasten");
        paths.set_setting(keys::HOTKEY_SCAN, Value::str("Strg+Alt+R"));
        assert_eq!(keep_old_hotkeys(&paths, Some("5.4.2")), 4);
        assert_eq!(HotkeyChoice::read(&paths).hotkey().map(Hotkey::text).as_deref(), Some("Alt+Umschalt+V"));
        assert_eq!(paths.setting(keys::HOTKEY_SCAN).as_deref(), Some("Strg+Alt+R"), "set by the player: stays");
        assert_eq!(paths.setting(keys::HOTKEY_MAIN).as_deref(), Some("Alt+Umschalt+F"));
        assert_eq!(keep_old_hotkeys(&paths, Some("5.4.2")), 0, "written once");
        let _ = std::fs::remove_dir_all(dir);

        for previous in [Some(F_KEYS_FROM), Some("5.5.0")] {
            let (paths, dir) = events_paths("neue-tasten");
            assert_eq!(keep_old_hotkeys(&paths, previous), 0, "{previous:?}");
            assert_eq!(HotkeyChoice::read(&paths).hotkey().map(Hotkey::text).as_deref(), Some(DEFAULT_HOTKEY));
            let _ = std::fs::remove_dir_all(dir);
        }
        // Data of a version that did not note itself is old too.
        let (paths, dir) = events_paths("ohne-version");
        assert_eq!(keep_old_hotkeys(&paths, None), 5);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey of the handle search is on until a literal `false` switches it off, the earlier switch is not
    /// read; on, it is the default or the one saved, and the start trail says what came of it.
    #[test]
    fn the_hotkey_of_the_handle_search_is_on_until_switched_off() {
        let (paths, dir) = events_paths("suchtaste");
        assert!(search_hotkey_on(&paths), "on without a setting");
        paths.set_setting(keys::HOTKEY_SEARCH_ON_OLD, Value::Bool(false));
        assert!(search_hotkey_on(&paths), "the earlier switch does not turn it off");
        paths.set_setting(keys::HOTKEY_SEARCH_ON, Value::Bool(false));
        assert!(!search_hotkey_on(&paths));
        assert_eq!(HotkeyChoice::read_search(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).search_hotkey, None);
        assert_eq!(search_hotkey_trail(&HotkeyChoice::read_search(&paths), Ok(())), "Such-Hotkey: ausgeschaltet");
        for (value, on) in [(Value::str("false"), true), (Value::int(0), true), (Value::Bool(true), true)] {
            paths.set_setting(keys::HOTKEY_SEARCH_ON, value.clone());
            assert_eq!(search_hotkey_on(&paths), on, "{value:?}");
        }
        let h = Hotkey::parse(DEFAULT_SEARCH_HOTKEY).unwrap();
        assert!(!h.ctrl && !h.shift, "like the other defaults, without Strg");
        assert_eq!(Settings::read(&paths).search_hotkey, Some(h));
        let trail = search_hotkey_trail(&HotkeyChoice::read_search(&paths), Ok(()));
        assert_eq!(trail, format!("Such-Hotkey: {DEFAULT_SEARCH_HOTKEY} angemeldet (ok)"));
        paths.set_setting(keys::HOTKEY_SEARCH, Value::str("Strg+F13"));
        assert_eq!(Settings::read(&paths).search_hotkey.map(Hotkey::text).as_deref(), Some("Strg+F13"));
        // F13 by itself (Kuehlwagen): taken, registered and said in the trail.
        paths.set_setting(keys::HOTKEY_SEARCH, Value::str("F13"));
        let f13 = HotkeyChoice::read_search(&paths);
        assert_eq!(f13, HotkeyChoice::Combination(Hotkey { ctrl: false, alt: false, shift: false, key: 0x7c }));
        assert_eq!(Settings::read(&paths).search_hotkey.map(Hotkey::text).as_deref(), Some("F13"));
        assert_eq!(search_hotkey_trail(&f13, Ok(())), "Such-Hotkey: F13 angemeldet (ok)");
        paths.set_setting(keys::HOTKEY_SEARCH, Value::str("H"));
        assert_eq!(HotkeyChoice::read_search(&paths), HotkeyChoice::Wrong("H".into()));
        assert_eq!(Settings::read(&paths).search_hotkey, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey of the picture of the game is on until a literal `false` switches it off; then it is the default
    /// or the one saved, by the rules of the other hotkeys, and the start trail says what came of it.
    #[test]
    fn the_hotkey_of_the_picture_of_the_game_is_on_until_switched_off() {
        let (paths, dir) = events_paths("bildtaste");
        assert!(picture_hotkey_on(&paths), "on without a setting");
        let h = Hotkey::parse(DEFAULT_PICTURE_HOTKEY).unwrap();
        assert!(!h.ctrl && !h.shift, "like the other defaults, without Strg");
        assert_eq!(Settings::read(&paths).picture_hotkey, Some(h));
        assert_eq!(Settings::default().picture_hotkey, Some(h));
        let trail = picture_hotkey_trail(&HotkeyChoice::read_picture(&paths), Ok(()));
        assert_eq!(trail, format!("Bild-Hotkey: {DEFAULT_PICTURE_HOTKEY} angemeldet (ok)"));
        for (value, on) in [(Value::str("false"), true), (Value::int(0), true), (Value::Bool(false), false)] {
            paths.set_setting(keys::HOTKEY_PICTURE_ON, value.clone());
            assert_eq!(picture_hotkey_on(&paths), on, "{value:?}");
        }
        assert_eq!(HotkeyChoice::read_picture(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).picture_hotkey, None);
        assert_eq!(picture_hotkey_trail(&HotkeyChoice::Off, Ok(())), "Bild-Hotkey: ausgeschaltet");
        paths.set_setting(keys::HOTKEY_PICTURE_ON, Value::Bool(true));
        paths.set_setting(keys::HOTKEY_PICTURE, Value::str("F14"));
        assert_eq!(Settings::read(&paths).picture_hotkey.map(Hotkey::text).as_deref(), Some("F14"));
        paths.set_setting(keys::HOTKEY_PICTURE, Value::str("B"));
        assert_eq!(HotkeyChoice::read_picture(&paths), HotkeyChoice::Wrong("B".into()), "a letter needs a modifier");
        assert_eq!(Settings::read(&paths).picture_hotkey, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey of the main window is on until a literal `false` switches it off, on a default no other shortcut
    /// has; a setting of the player is read like the others, and the start trail says what came of it.
    #[test]
    fn the_hotkey_of_the_main_window_is_on_until_switched_off() {
        let (paths, dir) = events_paths("haupttaste");
        assert!(main_hotkey_on(&paths), "on without a setting");
        let h = Hotkey::parse(DEFAULT_MAIN_HOTKEY).unwrap();
        assert!(!h.ctrl && !h.shift, "like the other defaults, without Strg");
        assert_eq!(Settings::read(&paths).main_hotkey, Some(h));
        assert_eq!(Settings::default().main_hotkey, Some(h));
        assert_eq!(HotkeyChoice::read_main(&paths), HotkeyChoice::Combination(h));
        let trail = main_hotkey_trail(&HotkeyChoice::read_main(&paths), Ok(()));
        assert_eq!(trail, format!("Hauptfenster-Hotkey: {DEFAULT_MAIN_HOTKEY} angemeldet (ok)"));
        for (value, on) in [(Value::str("false"), true), (Value::int(0), true), (Value::Bool(false), false)] {
            paths.set_setting(keys::HOTKEY_MAIN_ON, value.clone());
            assert_eq!(main_hotkey_on(&paths), on, "{value:?}");
        }
        assert_eq!(HotkeyChoice::read_main(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).main_hotkey, None);
        assert_eq!(main_hotkey_trail(&HotkeyChoice::Off, Ok(())), "Hauptfenster-Hotkey: ausgeschaltet");
        paths.set_setting(keys::HOTKEY_MAIN_ON, Value::Bool(true));
        paths.set_setting(keys::HOTKEY_MAIN, Value::str("Strg+F15"));
        assert_eq!(Settings::read(&paths).main_hotkey.map(Hotkey::text).as_deref(), Some("Strg+F15"));
        paths.set_setting(keys::HOTKEY_MAIN, Value::str("F"));
        assert_eq!(HotkeyChoice::read_main(&paths), HotkeyChoice::Wrong("F".into()), "a letter needs a modifier");
        assert_eq!(Settings::read(&paths).main_hotkey, None);
        // Set by the player to the key of the overlay: not registered, the trail names the holder.
        paths.set_setting(keys::HOTKEY_MAIN, Value::str(DEFAULT_HOTKEY));
        let v = Hotkey::parse(DEFAULT_HOTKEY).unwrap();
        assert_eq!(HotkeyChoice::read_main(&paths), HotkeyChoice::Taken(v, Shortcut::Overlay));
        assert_eq!(Settings::read(&paths).main_hotkey, None);
        let trail = main_hotkey_trail(&HotkeyChoice::read_main(&paths), Ok(()));
        assert_eq!(trail, format!("Hauptfenster-Hotkey: {DEFAULT_HOTKEY} entfaellt (belegt durch Overlay-Hotkey)"));
        // Left at its default while the overlay was set to it: the first free spare instead.
        paths.set_setting(keys::HOTKEY_MAIN, Value::str(DEFAULT_MAIN_HOTKEY));
        paths.set_setting(keys::HOTKEY, Value::str(DEFAULT_MAIN_HOTKEY));
        let n = Hotkey::parse(SPARE_HOTKEYS[0]).unwrap();
        assert_eq!(HotkeyChoice::read_main(&paths), HotkeyChoice::Combination(n));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey that switches Anti-AFK has no default key: without one set it holds nothing, a literal `false`
    /// switches it off, a key the player set is read like the others, and a key another shortcut holds is never
    /// given up for it (there is no default to give way).
    #[test]
    fn the_hotkey_of_anti_afk_has_no_default_and_holds_only_a_key_the_player_set() {
        let (paths, dir) = events_paths("antiafk-taste");
        // Nothing set: nothing held, said so in the trail; the switch alone does not make a key.
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Off, "no default key");
        assert_eq!(Settings::read(&paths).anti_afk_hotkey, None);
        assert_eq!(Settings::default().anti_afk_hotkey, None);
        assert!(DEFAULT_ANTI_AFK_HOTKEY.is_empty());
        paths.set_setting(keys::HOTKEY_ANTI_AFK_ON, Value::Bool(true));
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Off, "on, but without a key");
        assert_eq!(anti_afk_hotkey_trail(&HotkeyChoice::Off, Ok(())).contains("ausgeschaltet"), crate::anti_afk::supported());
        // The names of the shortcut.
        assert_eq!(Shortcut::AntiAfk.trail_name(), "Anti-AFK-Hotkey");
        assert_eq!(Shortcut::AntiAfk.short_key(), "s_hk_kurz_antiafk");
        assert_eq!(Shortcut::ALL.len(), SHORTCUTS);
        assert_eq!(Shortcut::ALL[SHORTCUTS - 5], Shortcut::AntiAfk);
        // A key the player set: registered, and the trail says so (where the system can press keys).
        paths.set_setting(keys::HOTKEY_ANTI_AFK, Value::str("Alt+F9"));
        let h = Hotkey::parse("Alt+F9").unwrap();
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Combination(h));
        assert_eq!(Settings::read(&paths).anti_afk_hotkey, Some(h));
        assert!(anti_afk_hotkey_on(&paths));
        let trail = anti_afk_hotkey_trail(&HotkeyChoice::read_anti_afk(&paths), Ok(()));
        if crate::anti_afk::supported() {
            assert_eq!(trail, "Anti-AFK-Hotkey: Alt+F9 angemeldet (ok)");
        } else {
            assert_eq!(trail, "Anti-AFK-Hotkey: entfaellt (Anti-AFK geht nur unter Windows)");
        }
        // Switched off by a literal `false`: it holds nothing, the key stays in the settings.
        paths.set_setting(keys::HOTKEY_ANTI_AFK_ON, Value::Bool(false));
        assert!(!anti_afk_hotkey_on(&paths));
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).anti_afk_hotkey, None);
        paths.set_setting(keys::HOTKEY_ANTI_AFK_ON, Value::Bool(true));
        // A letter without a modifier is none.
        paths.set_setting(keys::HOTKEY_ANTI_AFK, Value::str("A"));
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Wrong("A".into()));
        assert_eq!(Settings::read(&paths).anti_afk_hotkey, None);
        // The key of the overlay: taken, not given up and not moved to a spare, and the trail names the holder.
        let overlay = Hotkey::parse(DEFAULT_HOTKEY).unwrap();
        paths.set_setting(keys::HOTKEY_ANTI_AFK, Value::str(DEFAULT_HOTKEY));
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Taken(overlay, Shortcut::Overlay));
        assert_eq!(Settings::read(&paths).anti_afk_hotkey, None);
        assert_eq!(Settings::read(&paths).hotkey, Some(overlay), "the earlier shortcut keeps its key");
        if crate::anti_afk::supported() {
            let trail = anti_afk_hotkey_trail(&HotkeyChoice::read_anti_afk(&paths), Ok(()));
            assert_eq!(trail, format!("Anti-AFK-Hotkey: {DEFAULT_HOTKEY} entfaellt (belegt durch Overlay-Hotkey)"));
        }
        // The key of the main window, left at its default: the same.
        paths.set_setting(keys::HOTKEY_ANTI_AFK, Value::str(DEFAULT_MAIN_HOTKEY));
        let main = Hotkey::parse(DEFAULT_MAIN_HOTKEY).unwrap();
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Taken(main, Shortcut::Main));
        assert_eq!(HotkeyChoice::read_main(&paths), HotkeyChoice::Combination(main));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey that switches the signature scanner has no default key either: without one set it holds nothing,
    /// a literal `false` switches it off, a key the player set is read like the others (F22 by itself too, as the
    /// Stream Deck sends it), and a key another shortcut holds is never given up for it. Its own reading is the last
    /// of all: the others keep their places.
    #[test]
    fn the_hotkey_of_the_scanner_has_no_default_and_holds_only_a_key_the_player_set() {
        let (paths, dir) = events_paths("scanner-taste");
        assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Off, "no default key");
        assert_eq!(Settings::read(&paths).scanner_hotkey, None);
        assert_eq!(Settings::default().scanner_hotkey, None);
        assert!(DEFAULT_SCANNER_HOTKEY.is_empty());
        paths.set_setting(keys::HOTKEY_SCANNER_ON, Value::Bool(true));
        assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Off, "on, but without a key");
        assert_eq!(Shortcut::Scanner.trail_name(), "Scanner-Hotkey");
        assert_eq!(Shortcut::Scanner.short_key(), "s_hk_kurz_scanner");
        assert_eq!(Shortcut::ALL[SHORTCUTS - 4], Shortcut::Scanner);
        // F22 without a modifier, as the key of the Stream Deck sends it.
        paths.set_setting(keys::HOTKEY_SCANNER, Value::str("F22"));
        let f22 = Hotkey::parse("F22").expect("F22 is a hotkey by itself");
        assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Combination(f22));
        assert!(scanner_hotkey_on(&paths));
        let trail = scanner_hotkey_trail(&HotkeyChoice::read_scanner(&paths), Ok(()));
        if crate::screen_grab::supported() {
            assert_eq!(Settings::read(&paths).scanner_hotkey, Some(f22));
            assert_eq!(trail, "Scanner-Hotkey: F22 angemeldet (ok)");
        } else {
            assert_eq!(trail, "Scanner-Hotkey: entfaellt (der Scanner liest hier keinen Bildschirm)");
        }
        // The shortcuts before it keep their places in the reading.
        paths.set_setting(keys::HOTKEY_ANTI_AFK, Value::str("Alt+F9"));
        let alt_f9 = Hotkey::parse("Alt+F9").unwrap();
        assert_eq!(HotkeyChoice::read_anti_afk(&paths), HotkeyChoice::Combination(alt_f9));
        assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Combination(f22));
        assert_eq!(HotkeyChoice::read_stock(&paths).combination(), Hotkey::parse(DEFAULT_STOCK_HOTKEY));
        assert_eq!(HotkeyChoice::read_unit_stock(&paths).combination(), Hotkey::parse(DEFAULT_UNIT_STOCK_HOTKEY));
        // Switched off by a literal `false`: it holds nothing, the key stays in the settings.
        paths.set_setting(keys::HOTKEY_SCANNER_ON, Value::Bool(false));
        assert!(!scanner_hotkey_on(&paths));
        assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).scanner_hotkey, None);
        paths.set_setting(keys::HOTKEY_SCANNER_ON, Value::Bool(true));
        // The key of Anti-AFK: taken by the earlier one, never moved.
        paths.set_setting(keys::HOTKEY_SCANNER, Value::str("Alt+F9"));
        if crate::anti_afk::supported() && crate::screen_grab::supported() {
            assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Taken(alt_f9, Shortcut::AntiAfk));
            assert_eq!(Settings::read(&paths).scanner_hotkey, None);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey that clears the rows of the overlay has no default key either: without one set it holds nothing,
    /// a literal `false` switches it off, F23 by itself is read as the Stream Deck sends it, and a key an earlier
    /// shortcut holds is never given up for it. Its own reading is the last of all: the others keep their places.
    #[test]
    fn the_hotkey_that_clears_the_overlay_has_no_default_and_holds_only_a_key_the_player_set() {
        let (paths, dir) = events_paths("leeren-taste");
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Off, "no default key");
        assert_eq!(Settings::read(&paths).clear_hotkey, None);
        assert_eq!(Settings::default().clear_hotkey, None);
        assert!(DEFAULT_CLEAR_HOTKEY.is_empty());
        paths.set_setting(keys::HOTKEY_CLEAR_ON, Value::Bool(true));
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Off, "on, but without a key");
        assert_eq!(Shortcut::Clear.trail_name(), "Leeren-Hotkey");
        assert_eq!(Shortcut::Clear.short_key(), "s_hk_kurz_leeren");
        assert_eq!(Shortcut::ALL[SHORTCUTS - 3], Shortcut::Clear);
        paths.set_setting(keys::HOTKEY_CLEAR, Value::str("F23"));
        let f23 = Hotkey::parse("F23").expect("F23 is a hotkey by itself");
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Combination(f23));
        assert_eq!(Settings::read(&paths).clear_hotkey, Some(f23));
        assert!(clear_hotkey_on(&paths));
        let trail = clear_hotkey_trail(&HotkeyChoice::read_clear(&paths), Ok(()));
        assert_eq!(trail, "Leeren-Hotkey: F23 angemeldet (ok)");
        // The shortcuts before it keep their places in the reading.
        paths.set_setting(keys::HOTKEY_SCANNER, Value::str("F22"));
        let f22 = Hotkey::parse("F22").unwrap();
        assert_eq!(HotkeyChoice::read_scanner(&paths), HotkeyChoice::Combination(f22));
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Combination(f23));
        assert_eq!(HotkeyChoice::read_stock(&paths).combination(), Hotkey::parse(DEFAULT_STOCK_HOTKEY));
        // Switched off by a literal `false`: it holds nothing, the key stays in the settings.
        paths.set_setting(keys::HOTKEY_CLEAR_ON, Value::Bool(false));
        assert!(!clear_hotkey_on(&paths));
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).clear_hotkey, None);
        paths.set_setting(keys::HOTKEY_CLEAR_ON, Value::Bool(true));
        // The key of the overlay: taken by the earlier one, never moved.
        let overlay = Hotkey::parse(DEFAULT_HOTKEY).unwrap();
        paths.set_setting(keys::HOTKEY_CLEAR, Value::str(DEFAULT_HOTKEY));
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Taken(overlay, Shortcut::Overlay));
        assert_eq!(Settings::read(&paths).clear_hotkey, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey that opens the teaching of the scanner has no default key either: without one set it holds nothing,
    /// a literal `false` switches it off, F24 by itself is read as the Stream Deck sends it, and the shortcuts before
    /// it keep their places. It is registered only where the screen can be read, as the scanner.
    #[test]
    fn the_hotkey_of_the_teaching_has_no_default_and_holds_only_a_key_the_player_set() {
        let (paths, dir) = events_paths("anlernen-taste");
        assert_eq!(HotkeyChoice::read_learn(&paths), HotkeyChoice::Off, "no default key");
        assert_eq!(Settings::read(&paths).learn_hotkey, None);
        assert_eq!(Settings::default().learn_hotkey, None);
        assert!(DEFAULT_LEARN_HOTKEY.is_empty());
        assert_eq!(Shortcut::Learn.trail_name(), "Anlern-Hotkey");
        assert_eq!(Shortcut::Learn.short_key(), "s_hk_kurz_anlernen");
        assert_eq!(Shortcut::ALL[SHORTCUTS - 2], Shortcut::Learn);
        paths.set_setting(keys::HOTKEY_LEARN, Value::str("F24"));
        let f24 = Hotkey::parse("F24").expect("F24 is a hotkey by itself");
        assert_eq!(HotkeyChoice::read_learn(&paths), HotkeyChoice::Combination(f24));
        assert_eq!(Settings::read(&paths).learn_hotkey, Some(f24));
        assert!(learn_hotkey_on(&paths));
        let trail = learn_hotkey_trail(&HotkeyChoice::read_learn(&paths), Ok(()));
        if crate::screen_grab::supported() {
            assert_eq!(trail, "Anlern-Hotkey: F24 angemeldet (ok)");
        } else {
            assert_eq!(trail, "Anlern-Hotkey: entfaellt (der Scanner liest hier keinen Bildschirm)");
        }
        // The shortcuts before it keep their places in the reading.
        paths.set_setting(keys::HOTKEY_CLEAR, Value::str("F23"));
        let f23 = Hotkey::parse("F23").unwrap();
        assert_eq!(HotkeyChoice::read_clear(&paths), HotkeyChoice::Combination(f23));
        assert_eq!(HotkeyChoice::read_learn(&paths), HotkeyChoice::Combination(f24));
        // Switched off by a literal `false`: it holds nothing.
        paths.set_setting(keys::HOTKEY_LEARN_ON, Value::Bool(false));
        assert!(!learn_hotkey_on(&paths));
        assert_eq!(HotkeyChoice::read_learn(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).learn_hotkey, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey of the memos over the game has no default either: it holds only a key the player set, it is the last
    /// shortcut, it never takes the key of an earlier one, and a literal `false` turns it off. The notes are shown
    /// where the setting says on.
    #[test]
    fn the_hotkey_of_the_sticky_notes_has_no_default_and_holds_only_a_key_the_player_set() {
        let (paths, dir) = events_paths("haftzettel-taste");
        assert_eq!(HotkeyChoice::read_sticky(&paths), HotkeyChoice::Off, "no default key");
        assert_eq!(Settings::read(&paths).sticky_hotkey, None);
        assert_eq!(Settings::default().sticky_hotkey, None);
        assert!(DEFAULT_STICKY_HOTKEY.is_empty());
        assert_eq!(Shortcut::Sticky.trail_name(), "Haftzettel-Hotkey");
        assert_eq!(Shortcut::Sticky.short_key(), "s_hk_kurz_haftzettel");
        assert_eq!(Shortcut::ALL[SHORTCUTS - 1], Shortcut::Sticky);
        paths.set_setting(keys::HOTKEY_STICKY, Value::str("F22"));
        let f22 = Hotkey::parse("F22").expect("F22 is a hotkey by itself");
        assert_eq!(HotkeyChoice::read_sticky(&paths), HotkeyChoice::Combination(f22));
        assert_eq!(Settings::read(&paths).sticky_hotkey, Some(f22));
        assert!(sticky_hotkey_on(&paths));
        assert_eq!(
            sticky_hotkey_trail(&HotkeyChoice::read_sticky(&paths), Ok(())),
            "Haftzettel-Hotkey: F22 angemeldet (ok)"
        );
        // A key an earlier shortcut holds is not given twice.
        paths.set_setting(keys::HOTKEY_CLEAR, Value::str("F22"));
        assert_eq!(HotkeyChoice::read_sticky(&paths), HotkeyChoice::Taken(f22, Shortcut::Clear));
        assert_eq!(Settings::read(&paths).sticky_hotkey, None);
        // Switched off by a literal `false`: it holds nothing.
        paths.set_setting(keys::HOTKEY_CLEAR, Value::str("F23"));
        paths.set_setting(keys::HOTKEY_STICKY_ON, Value::Bool(false));
        assert!(!sticky_hotkey_on(&paths));
        assert_eq!(HotkeyChoice::read_sticky(&paths), HotkeyChoice::Off);
        // The notes show where the setting says on.
        assert!(!sticky_shown(&paths) && !Settings::read(&paths).sticky_shown);
        paths.set_setting(keys::STICKY_SHOWN, Value::str("ja"));
        assert!(sticky_shown(&paths), "read as every switch of the settings is");
        paths.set_setting(keys::STICKY_SHOWN, Value::str("nein"));
        assert!(!sticky_shown(&paths));
        paths.set_setting(keys::STICKY_SHOWN, Value::Bool(true));
        assert!(sticky_shown(&paths) && Settings::read(&paths).sticky_shown);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The hotkey of the blueprint scan: F10 without a setting where the system reads letters, off by a literal
    /// `false`, and it never takes the key of an earlier shortcut.
    #[test]
    fn the_hotkey_of_the_blueprint_scan_is_f10_and_holds_no_taken_key() {
        let (paths, dir) = events_paths("bauplan-kuerzel");
        let p = Hotkey::parse(DEFAULT_BLUEPRINT_HOTKEY).unwrap();
        assert!(!p.ctrl && !p.alt && !p.shift, "a single key, without Strg");
        assert_eq!(p.text(), "F10");
        assert!(blueprint_hotkey_on(&paths));
        assert_eq!(Settings::default().blueprint_hotkey, Some(p));
        let reads = crate::screen_grab::supported() && crate::win_ocr::supported();
        if reads {
            assert_eq!(HotkeyChoice::read_blueprint(&paths), HotkeyChoice::Combination(p));
            assert_eq!(Settings::read(&paths).blueprint_hotkey, Some(p));
            let trail = blueprint_hotkey_trail(&HotkeyChoice::read_blueprint(&paths), Ok(()));
            assert_eq!(trail, "Bauplan-Hotkey: F10 angemeldet (ok)");
            paths.set_setting(keys::HOTKEY_BLUEPRINT, Value::str(DEFAULT_MAIN_HOTKEY));
            let f = Hotkey::parse(DEFAULT_MAIN_HOTKEY).unwrap();
            assert_eq!(HotkeyChoice::read_blueprint(&paths), HotkeyChoice::Taken(f, Shortcut::Main));
        }
        paths.set_setting(keys::HOTKEY_BLUEPRINT_ON, Value::Bool(false));
        assert_eq!(HotkeyChoice::read_blueprint(&paths), HotkeyChoice::Off);
        assert_eq!(Settings::read(&paths).blueprint_hotkey, None);
        assert_eq!(Shortcut::Blueprint.short_key(), "s_hk_kurz_bauplan");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// No key is registered twice (5.2.1: the overlay on Alt+Umschalt+B, the picture of the game on its default
    /// Alt+Umschalt+B, one press did both). A shortcut set by the player whose key an earlier one holds is not
    /// registered, and the trail names the holder; one left at its default takes the first free spare.
    #[test]
    fn no_key_is_registered_for_two_shortcuts() {
        let (paths, dir) = events_paths("doppelt");
        let b = Hotkey::parse(DEFAULT_PICTURE_HOTKEY).unwrap();
        let n = Hotkey::parse(SPARE_HOTKEYS[0]).unwrap();
        // The case of 5.2.1: the overlay on the default of the picture, the picture left at its default.
        paths.set_setting(keys::HOTKEY, Value::str(DEFAULT_PICTURE_HOTKEY));
        let all = HotkeyChoice::read_all(&paths);
        assert_eq!(all[0], HotkeyChoice::Combination(b));
        assert_eq!(all[3], HotkeyChoice::Combination(n), "the spare instead of the default");
        assert_eq!(Settings::read(&paths).picture_hotkey, Some(n));
        assert_eq!(picture_hotkey_trail(&all[3], Ok(())), "Bild-Hotkey: Alt+Umschalt+N angemeldet (ok)");
        // The settings page of 5.2.1 wrote the default into the settings: it still counts as the default.
        paths.set_setting(keys::HOTKEY_PICTURE, Value::str(DEFAULT_PICTURE_HOTKEY));
        assert_eq!(HotkeyChoice::read_picture(&paths), HotkeyChoice::Combination(n));
        // A spare a later shortcut is set to is skipped, so the later one keeps it.
        paths.set_setting(keys::HOTKEY_SCAN, Value::str(DEFAULT_PICTURE_HOTKEY));
        paths.set_setting(keys::HOTKEY_PICTURE, Value::str(SPARE_HOTKEYS[0]));
        let all = HotkeyChoice::read_all(&paths);
        assert_eq!(all[1], HotkeyChoice::Taken(b, Shortcut::Overlay), "set by the player: not moved, not registered");
        assert_eq!(all[3], HotkeyChoice::Combination(n));
        assert_eq!(Settings::read(&paths).scan_hotkey, None);
        let trail = hotkey_trail(&all[0], Ok(()), Some((&all[1], Ok(()))));
        assert_eq!(trail[1], format!("Scan-Hotkey: {DEFAULT_PICTURE_HOTKEY} entfaellt (belegt durch Overlay-Hotkey)"));
        // The picture set by the player to the key of the search: taken, said so.
        paths.set_setting(keys::HOTKEY_SCAN, Value::str(DEFAULT_SCAN_HOTKEY));
        paths.set_setting(keys::HOTKEY_PICTURE, Value::str("Strg+F9"));
        paths.set_setting(keys::HOTKEY_SEARCH, Value::str("Strg+F9"));
        let f9 = Hotkey::parse("Strg+F9").unwrap();
        let all = HotkeyChoice::read_all(&paths);
        assert_eq!(all[3], HotkeyChoice::Taken(f9, Shortcut::Search));
        assert_eq!(all[3].combination(), Some(f9));
        assert_eq!(picture_hotkey_trail(&all[3], Ok(())), "Bild-Hotkey: Strg+F9 entfaellt (belegt durch Such-Hotkey)");
        // Switched off, the search holds nothing: the picture is registered.
        paths.set_setting(keys::HOTKEY_SEARCH_ON, Value::Bool(false));
        assert_eq!(HotkeyChoice::read_picture(&paths), HotkeyChoice::Combination(f9));
        // Every default and every spare apart: nothing moves without a collision.
        // (Anti-AFK has no default key: it holds nothing.)
        let defaults = Shortcut::ALL.map(|s| match Hotkey::parse(s.setting().1) {
            Some(hotkey) => (HotkeyChoice::Combination(hotkey), true),
            None => (HotkeyChoice::Off, true),
        });
        let fresh = resolve(defaults.clone(), [true; SHORTCUTS]);
        assert_eq!(
            fresh.clone().map(|c| c.hotkey().map(Hotkey::text)),
            Shortcut::ALL.map(|s| Hotkey::parse(s.setting().1).map(|_| s.setting().1.to_string()))
        );
        // Where the refinery scan cannot be registered (no screen to read), it holds no key: the search keeps its own.
        let mut read = defaults;
        read[1] = (HotkeyChoice::Combination(f9), false);
        read[2] = (HotkeyChoice::Combination(f9), false);
        assert_eq!(resolve(read.clone(), [true; SHORTCUTS])[2], HotkeyChoice::Taken(f9, Shortcut::Scan));
        assert_eq!(resolve(read, [true, false, true, true, true, true, true, true, true, true, true, true, true])[2], HotkeyChoice::Combination(f9));
        let spares: Vec<Hotkey> = SPARE_HOTKEYS.iter().filter_map(|s| Hotkey::parse(s)).collect();
        assert_eq!(spares.len(), SPARE_HOTKEYS.len());
        assert!(fresh.iter().filter_map(HotkeyChoice::hotkey).all(|h| !spares.contains(&h)));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_hotkey_is_written_back_as_it_is_read() {
        for text in ["Strg+Alt+B", "Alt+7", "Strg+Umschalt+F12", "Umschalt+F1", "F13", "Pause", "Alt+NumPlus"] {
            assert_eq!(Hotkey::parse(text).map(Hotkey::text).as_deref(), Some(text));
        }
    }

    #[test]
    fn the_events_come_from_the_settings() {
        let (paths, dir) = events_paths("ereignisse-lesen");
        // Nothing written: the defaults.
        assert_eq!(Settings::read(&paths).events, Events::default());
        paths.set_setting(keys::EVENT_SCANNER, Value::Bool(true));
        paths.set_setting(keys::EVENT_BLUEPRINT, Value::Bool(false));
        paths.set_setting(keys::EVENT_CATALOG, Value::str("ja"));
        paths.set_setting(keys::EVENT_REFINERY, Value::str("unsinn"));
        paths.set_setting(keys::EVENT_WORKBENCH, Value::Bool(true));
        let events = Settings::read(&paths).events;
        assert!(events.contains(Event::Workbench), "the fabricator has its own switch");
        assert!(events.contains(Event::Scanner));
        assert!(!events.contains(Event::Blueprint), "ein falsch gesetzter Schalter gilt");
        assert!(events.contains(Event::Catalog), "\"ja\" gilt wie bei den anderen Schaltern");
        assert!(!events.contains(Event::Refinery), "Unsinn gilt als der Standardwert");
        assert!(!events.contains(Event::Contract));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Without its keys the info bar stands over the running game and without it too (also for a player who set
    /// the program up before and never chose); a choice stored before, either way, stays.
    #[test]
    fn the_info_bar_is_on_with_and_without_the_game_until_the_player_chooses() {
        let (paths, dir) = events_paths("infoleiste-lesen");
        let read = || {
            let s = Settings::read(&paths);
            (s.info_bar, s.info_bar_always)
        };
        assert_eq!(read(), (true, true), "nothing written: on with the game and without it");
        assert_eq!((Settings::default().info_bar, Settings::default().info_bar_always), (true, true));
        paths.set_setting(keys::INFO_BAR, Value::Bool(false));
        assert_eq!(read(), (false, true), "switched off before: stays off");
        paths.set_setting(keys::INFO_BAR, Value::Bool(true));
        paths.set_setting(keys::INFO_BAR_ALWAYS, Value::Bool(false));
        assert_eq!(read(), (true, false), "hidden without the game before: stays hidden");
        paths.set_setting(keys::INFO_BAR_ALWAYS, Value::Bool(true));
        assert_eq!(read(), (true, true), "shown without the game: stays shown");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Without its key the overlay shows without the game too; a stored choice stays either way.
    #[test]
    fn the_overlay_shows_without_the_game_until_the_player_chooses() {
        let (paths, dir) = events_paths("overlay-ohne-spiel-lesen");
        let read = || Settings::read(&paths).overlay_always;
        assert!(read(), "nothing written: shown without the game");
        assert!(Settings::default().overlay_always);
        paths.set_setting(keys::OVERLAY_ALWAYS, Value::Bool(false));
        assert!(!read(), "hidden without the game: stays hidden");
        paths.set_setting(keys::OVERLAY_ALWAYS, Value::Bool(true));
        assert!(read());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Data the overlay already ran with (its `watcher.json` is there) show without the game too, like new data.
    #[test]
    fn an_overlay_that_ran_before_shows_without_the_game_too() {
        let (paths, dir) = events_paths("overlay-ohne-spiel-bestand");
        assert!(save_place(&paths, Rect::new(10, 20, 440, 300)), "the overlay ran: its place is kept");
        assert!(load_remembered(&paths).is_some());
        assert!(Settings::read(&paths).overlay_always, "ran before: shown without the game all the same");
        let settings = std::fs::read_to_string(paths.settings_file()).unwrap_or_default();
        assert!(!settings.contains(keys::OVERLAY_ALWAYS), "nothing written for it: {settings}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_reading_is_new_when_the_number_is_new() {
        let mut hits = ScanHits::default();
        assert!(!hits.update(None));
        assert!(hits.update(Some(4200)), "first number");
        assert!(!hits.update(Some(4200)), "the same number again (the pill only moved)");
        assert!(hits.update(Some(4350)), "another number");
        assert!(!hits.update(None));
        assert!(hits.update(Some(4350)), "gone and back is a new reading");
    }

    #[test]
    fn the_overlay_opens_for_every_event_the_same_way() {
        // Folded bar of the always-on mode and waiting strip of the pop-up mode both open for a while.
        let mut bar = Visibility::new(Mode::Always, false);
        assert_eq!(bar.shown(0.0), Shown::Bar);
        bar.found(1.0, 6.0);
        assert_eq!(bar.shown(2.0), Shown::Open);
        assert_eq!(bar.shown(8.0), Shown::Bar);
        let mut strip = Visibility::new(Mode::Popup, true);
        strip.found(1.0, 6.0);
        assert_eq!(strip.shown(2.0), Shown::Open);
        assert_eq!(strip.shown(8.0), Shown::Strip);
    }

    #[test]
    fn a_state_left_by_hand_comes_back_until_the_game_starts_or_ends() {
        // Folded by hand at the last run, the game running at the start: it stays folded.
        let mut v = Visibility::new(Mode::Always, true);
        v.restore(true);
        assert_eq!(v.shown(0.0), Shown::Bar);
        assert_eq!(v.folded_by_hand(), Some(true));
        // The game ends: it follows the game again.
        v.set_game(false);
        assert_eq!(v.folded_by_hand(), None);
        v.set_game(true);
        assert_eq!(v.shown(1.0), Shown::Open);
        // Opened by hand without the game: it stays open.
        let mut v = Visibility::new(Mode::Always, false);
        v.restore(false);
        assert_eq!(v.shown(0.0), Shown::Open);
        v.toggle(1.0, 6.0);
        assert_eq!(v.folded_by_hand(), Some(true), "the fold arrow says what is to be remembered");
        // The pop-up mode waits as a strip whatever was left.
        let mut strip = Visibility::new(Mode::Popup, true);
        strip.restore(false);
        assert_eq!(strip.shown(0.0), Shown::Strip);
        assert_eq!(strip.folded_by_hand(), None);
    }

    #[test]
    fn the_result_of_reading_all_logs_again_is_kept_and_read_back() {
        let (paths, dir) = events_paths("einlesen-ergebnis");
        assert_eq!(RescanResult::load(&paths), None, "nothing kept");
        let result = RescanResult {
            at: 1_790_000_000.5,
            files: 132,
            blueprints: 3,
            contracts_new: 7,
            contracts_corrected: 2,
            failed: false,
        };
        assert!(result.save(&paths));
        assert_eq!(RescanResult::load(&paths), Some(result));
        let said = result.phrase().render(crate::language::Lang::De);
        assert_eq!(said, "132 Protokolle neu gelesen. Baupläne: 3 neu. Aufträge: 7 neu, 2 berichtigt.");
        // A reading that failed is kept as such and says so instead of numbers.
        let failed = RescanResult::failure(1_790_000_100.0);
        assert!(failed.save(&paths));
        assert_eq!(RescanResult::load(&paths), Some(failed));
        assert_eq!(failed.phrase().render(crate::language::Lang::De), "Erneutes Einlesen fehlgeschlagen.");
        assert_eq!(failed.phrase().render(crate::language::Lang::En), "Rereading the logs failed.");
        // Something else under the key is no result.
        paths.set_setting(keys::RESCAN_RESULT, Value::str("kaputt"));
        assert_eq!(RescanResult::load(&paths), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn forgetting_the_place_drops_size_and_place() {
        let (paths, dir) = events_paths("lage-vergessen");
        assert!(save_place(&paths, Rect::new(10, 20, 900, 700)));
        assert!(load_remembered(&paths).is_some());
        assert!(forget_place(&paths));
        assert_eq!(load_remembered(&paths), None, "the default size and the middle at the next start");
        assert!(forget_place(&paths), "nothing to forget is no failure");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_game_runs_by_process_list_or_log() {
        assert!(game_running(Some(true), None));
        assert!(game_running(Some(false), Some(10.0)));
        assert!(!game_running(Some(false), Some(31.0)));
        assert!(game_running(None, Some(200.0)));
        assert!(!game_running(None, Some(301.0)));
        assert!(!game_running(None, None));
    }

    /// The window of a hint for a symbol at `anchor` on `area`, as the overlay asks for it: the pointer in the
    /// middle of the symbol.
    fn hint_rect(anchor: Rect, size: (i32, i32), area: Rect) -> Rect {
        let near = (anchor.x + anchor.w / 2, anchor.y + anchor.h / 2);
        hint_place(anchor, near, size, area)
    }

    /// The hint lies wholly on the screen and not on its symbol, wherever the overlay stands: at the top, the
    /// bottom, the left and the right edge and in every corner, on a second screen left of the first (negative
    /// coordinates) and above it, at both sizes of the symbol and of the hint.
    #[test]
    fn a_hint_never_leaves_the_screen_and_never_covers_its_symbol() {
        let screens = [
            Rect::new(0, 0, 1920, 1080),
            Rect::new(-2560, -200, 2560, 1440),
            Rect::new(1920, -1080, 3840, 2160),
            Rect::new(0, 70, 3420, 2034),
        ];
        let sizes = [(40, 24), (360, 60), (360, 140)];
        // The symbols: a button, a whole bar, the narrow bar of a window the size of the overlay.
        let anchors = [(26, 26), (440, 28), (18, 18), (120, 24)];
        for area in screens {
            let (right, bottom) = (area.right(), area.bottom());
            let xs = [area.x, area.x + 1, area.x + area.w / 2, right - 440, right - 26];
            let ys = [area.y, area.y + 1, area.y + area.h / 2, bottom - 28, bottom - 100];
            for (aw, ah) in anchors {
                for x in xs {
                    for y in ys {
                        let anchor = Rect::new(x.max(area.x), y.max(area.y), aw, ah);
                        let anchor = Rect { x: anchor.x.min(right - aw), y: anchor.y.min(bottom - ah), ..anchor };
                        for size in sizes {
                            let hint = hint_rect(anchor, size, area);
                            assert!(area.holds(hint), "{hint:?} runs off {area:?} for {anchor:?}");
                            assert_eq!((hint.w, hint.h), size, "the size the hint asked for stays");
                            assert!(!hint.overlaps(anchor), "{hint:?} covers {anchor:?}");
                        }
                    }
                }
            }
        }
    }

    /// Where the hint goes follows the room: below a bar at the top, above a bar at the bottom, and beside a symbol
    /// at the left and right edge it stays on the screen; where the pointer rests on a wide bar the hint follows it.
    #[test]
    fn a_hint_takes_the_room_there_is() {
        let area = Rect::new(0, 0, 1920, 1080);
        let size = (200, 40);
        let top = Rect::new(900, 0, 26, 26);
        assert_eq!(hint_rect(top, size, area).y, top.bottom() + HINT_GAP, "below a bar at the top");
        let bottom = Rect::new(900, 1080 - 26, 26, 26);
        assert_eq!(hint_rect(bottom, size, area).bottom(), bottom.y - HINT_GAP, "above a bar at the bottom");
        let left = Rect::new(0, 500, 26, 26);
        assert_eq!(hint_rect(left, size, area).x, HINT_RESERVE, "pushed in from the left edge");
        let right = Rect::new(1920 - 26, 500, 26, 26);
        assert_eq!(hint_rect(right, size, area).right(), 1920 - HINT_RESERVE, "pushed in from the right edge");
        let bar = Rect::new(100, 500, 1000, 28);
        let x = hint_place(bar, (160, 514), size, area).x;
        assert_eq!(x, 160 - 100, "under the pointer, not under the middle of the bar");
    }

    /// A hint larger than the screen is cut to it: the rectangle given back is the size the window is to be made
    /// at, not the size that was asked for.
    #[test]
    fn a_hint_larger_than_the_screen_is_cut_to_it() {
        let tiny = Rect::new(0, 0, 100, 60);
        let anchor = Rect::new(40, 20, 20, 20);
        let asked = (300, 200);
        let hint = hint_place(anchor, (50, 30), asked, tiny);
        assert!(tiny.holds(hint), "inside the screen: {hint:?}");
        assert!(hint.w < asked.0 && hint.h < asked.1, "cut, not as asked: {hint:?}");
        assert!(
            hint.x >= HINT_RESERVE && hint.y >= HINT_RESERVE && hint.right() <= 100 - HINT_RESERVE,
            "the reserve at the edges: {hint:?}"
        );
    }

    /// Where the screen has no room for the symbol and the hint together, the hint takes the place with the least
    /// overlap that there is (every place on the screen was tried), and it is still wholly on the screen.
    #[test]
    fn without_a_clean_place_the_hint_covers_the_least_there_is() {
        let area = Rect::new(0, 0, 120, 80);
        let anchor = Rect::new(10, 10, 100, 60);
        let size = (90, 50);
        let hint = hint_place(anchor, (60, 40), size, area);
        assert!(area.holds(hint) && (hint.w, hint.h) == size, "wholly on the screen at its size: {hint:?}");
        // Put in the middle of the symbol the hint would hide all of it; pushed to an edge it hides less.
        let middle = Rect::new(anchor.x + (anchor.w - size.0) / 2, anchor.y + (anchor.h - size.1) / 2, size.0, size.1);
        assert!(hint.overlap_area(anchor) < middle.overlap_area(anchor), "{hint:?} covers as much as the middle");
        // With room the same call is clean: the check above is about the lack of room only.
        let wide = Rect::new(0, 0, 400, 300);
        assert!(!hint_place(anchor, (60, 40), size, wide).overlaps(anchor), "clean where there is room");
    }

    /// A hint at the very edge of the screen keeps the strip of reserve free, whichever way it is placed.
    #[test]
    fn a_hint_keeps_a_strip_free_at_every_edge() {
        let area = Rect::new(0, 0, 1920, 1080);
        for (x, y) in [(0, 0), (1894, 0), (0, 1054), (1894, 1054), (900, 0), (900, 1054), (0, 500), (1894, 500)] {
            let hint = hint_rect(Rect::new(x, y, 26, 26), (360, 60), area);
            assert!(hint.x >= 1 && hint.y >= 1, "{hint:?} for {x},{y}");
            assert!(hint.right() < area.right(), "{hint:?} for {x},{y}");
            assert!(hint.bottom() < area.bottom(), "{hint:?} for {x},{y}");
        }
    }

    /// Gegenprobe: a hint put where the old window put it, right and below the pointer, does run off the screen at
    /// the bottom and the right, which the check above would see.
    #[test]
    fn the_old_place_next_to_the_pointer_did_run_off_the_screen() {
        let area = Rect::new(0, 0, 1920, 1080);
        let (pointer, size) = ((1900, 1070), (200, 40));
        let old = Rect::new(pointer.0 + 14, pointer.1 + 22, size.0, size.1);
        assert!(!area.holds(old), "the old place is off the screen");
        let anchor = Rect::new(1880, 1050, 26, 26);
        assert!(area.holds(hint_rect(anchor, size, area)), "the new place is on it");
    }
}
