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

//! The page "Tasten & Stream Deck": the switch of the interface for the Stream Deck plugin with what became of it,
//! the setting up of the plugin, and the keys for the game actions on the Stream Deck that have none on the
//! keyboard ([`versekit_core::streamdeck_fill`]): a plan first, then the writing on a second click, afterwards the
//! way back.
//!
//! The interface itself runs in the overlay; this page reads its report over the interface (`/v1/verbindung`) in a
//! thread of its own, every few seconds while it is shown.

use crate::game_look::Look;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use egui::{Role, Ui, WidgetInfo};
use versekit_core::jsonio::Value;
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::streamdeck::{self, SETTING_ON};

/// The setting that holds the profiles (by name) the note about the new profile beside the old one was understood for.
const SETTING_PROFILE_NOTE: &str = "streamdeck_profilhinweis_gesehen";
use versekit_core::streamdeck_fill::{self, Item, Outcome, Record};
use versekit_core::telemetry::consent::{self, Consent};
use versekit_core::theme::Scheme;

use crate::settings;
use crate::widgets::{self, ButtonKind};

mod touchportal;
pub use touchportal::show_touch_portal_page;

const ASK_EVERY: Duration = Duration::from_secs(2);
/// How often the profiles of the Stream Deck program are read.
const PROFILES_EVERY: Duration = Duration::from_secs(10);

/// What the overlay reports of the interface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The interface answered.
    pub reachable: bool,
    /// The Stream Deck plugin asks.
    pub connected: bool,
    /// The Touch Portal plugin asks.
    pub touch_portal: bool,
    pub failures: u64,
    pub device_hint: Option<String>,
    pub in_use: Vec<String>,
    /// The version the installed plugin told, and the one of the plugin file beside VerseKit.
    pub plugin_version: Option<String>,
    pub shipped_version: Option<String>,
    /// The connected devices with a profile of their own, as the plugin told: id and name.
    pub devices: Vec<streamdeck::DeckDevice>,
}

impl Report {
    /// Is the installed plugin older than the one VerseKit brings?
    pub fn plugin_old(&self) -> bool {
        match (&self.plugin_version, &self.shipped_version) {
            (Some(installed), Some(shipped)) => streamdeck::version_older(installed, shipped),
            _ => false,
        }
    }
}

/// The version of the plugin file beside VerseKit.
fn shipped_version() -> Option<String> {
    let file = streamdeck::plugin_file()?;
    streamdeck::plugin_file_version(&std::fs::read(file).ok()?)
}

/// Names worked out for actions: the actions and their names.
type Named = (Vec<String>, Vec<String>);

/// The plan worked out in a thread: the items and the names of the actions.
type Planned = Option<Result<(Vec<Item>, Vec<String>), String>>;

/// How long an answer whether the Stream Deck program is there stands (seconds).
const APP_LOOK_SECONDS: f64 = 5.0;

#[derive(Default)]
pub struct StreamDeckState {
    paths: Option<Paths>,
    /// On a copy of the data the interface does not run.
    copy: bool,
    on: bool,
    /// Every game action key shows its key of the game (`streamdeck_tasten_anzeigen`).
    keys_shown: bool,
    /// The start of the game switches the deck to the profile of the plugin (`streamdeck_auto_profil`).
    auto_profile: bool,
    /// The page of the device follows the game (`streamdeck_seite_auto`).
    auto_page: bool,
    /// The page also follows the working mode of the ship (`streamdeck_seite_modus`).
    auto_mode: bool,
    report: Arc<Mutex<Report>>,
    asked: Option<Instant>,
    asking: Arc<Mutex<bool>>,
    /// The keyboard lines the player emptied in the game get a key too; off unless the player ticks it.
    add_deleted: bool,
    /// The actions of the plan that already have a key are shown (folded under one line until then).
    show_done: bool,
    /// The keys of the plan that move are shown (folded under one line until then).
    show_moves: bool,
    /// The actions whose suggestion for a key the deck cannot press the player ticked himself: only these are written.
    confirmed: std::collections::BTreeSet<String>,
    planned: Arc<Mutex<Planned>>,
    planning: bool,
    record: Option<Record>,
    /// The names of the actions of the record, worked out in a thread: the actions they were worked out for and
    /// the names.
    record_named: Arc<Mutex<Option<Named>>>,
    /// The actions the names of the record were last asked for.
    record_naming: Option<Vec<String>>,
    message: Option<(String, bool)>,
    /// The old VerseKit profiles per device, the names of them the player has understood (joined by `|`), and when
    /// both were read.
    old: Vec<streamdeck::OldProfiles>,
    old_understood: String,
    profiles_at: Option<Instant>,
    /// The kinds of device whose installed profiles are all of an older edition.
    outdated: Vec<&'static str>,
    /// „Später“ in the bar about the new profile: hidden until the next start.
    profile_later: bool,
    /// A message came after a click far down the page (put in, taken back): the page goes up to it once.
    message_in_sight: bool,
    /// What the last press held back because it was asked already; the same press again opens it after all.
    held_back: Option<String>,
    /// When the plugin file was handed to the Stream Deck program.
    opened: Option<Instant>,
    /// The plan worked out by itself for the numbers beside the button, and whether the game is quiet.
    counted: Arc<Mutex<Option<Counted>>>,
    counted_at: Option<Instant>,
    counting: Arc<Mutex<bool>>,
    /// The player closed the preview the page opened by itself: it does not open again until something changes.
    preview_closed: Option<(Vec<String>, bool, String)>,
    /// „Später“ in the bar of the main window: hidden until the next start.
    bar_hidden: bool,
    /// The state of the `actionmaps.xml` the open preview was worked out on.
    preview_stamp: Option<String>,
    /// What only the tab Touch Portal keeps.
    touch_portal: touchportal::TouchPortalState,
    /// Where the consent in the game stands, and when it was looked for.
    consent: Option<(Instant, Consent)>,
    /// The player said no (or "later") to the consent: not asked again until the next start.
    consent_declined: bool,
    /// Whether the Stream Deck program is there, looked up beside the window for the setup assistant.
    app_there: Look<bool>,
}

/// The plan of the game actions the plugin reported, worked out without a click, for the numbers beside the button.
#[derive(Clone, Debug)]
struct Counted {
    /// What it was worked out for: the actions, whether deleted lines stay, the state of the `actionmaps.xml`.
    key: (Vec<String>, bool, String),
    /// The items and the names of their actions.
    items: Result<(Vec<Item>, Vec<String>), String>,
    /// `Err` with the reason while the game runs or nobody can tell.
    quiet: Result<(), String>,
    /// When a game that ended lately counts as quiet: the line beside the buttons counts down to it.
    quiet_at: Option<Instant>,
    /// How many actions have own lines in a group the game of this channel no longer has them in
    /// ([`versekit_core::joysticks_write::move_home_text`]).
    moved: usize,
}

/// How many actions of the `actionmaps.xml` of the channel have own lines in a group where the factory setting no
/// longer has them: the game does not take those lines.
fn moved_count(paths: &Paths) -> usize {
    let Some(file) = versekit_core::joysticks::actionmaps_path(paths, None) else { return 0 };
    let Ok(text) = std::fs::read_to_string(&file) else { return 0 };
    let profile = versekit_gamedata::control_profile::profile(paths);
    if profile.is_empty() {
        return 0;
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    versekit_core::joysticks_write::move_home_text(text, &profile).map_or(0, |(_, moved)| moved.len())
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Asks the interface for its report; `None` when it does not answer.
fn ask(paths: &Paths) -> Option<Report> {
    let key = streamdeck::read_key_file(paths)?;
    let address = std::net::SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, key.port));
    let mut stream = std::net::TcpStream::connect_timeout(&address, Duration::from_secs(1)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
        streamdeck::PATH_REPORT,
        key.port,
        key.key
    );
    use std::io::{Read, Write};
    stream.write_all(request.as_bytes()).ok()?;
    let mut answer = Vec::new();
    stream.take(256 * 1024).read_to_end(&mut answer).ok()?;
    let text = String::from_utf8(answer).ok()?;
    let (head, body) = text.split_once("\r\n\r\n")?;
    if head.split(' ').nth(1) != Some("200") {
        return None;
    }
    let value = versekit_core::jsonio::loads(body).ok()?;
    Some(Report {
        reachable: true,
        connected: value.get("verbunden") == Some(&Value::Bool(true)),
        touch_portal: value.get(streamdeck::REPORT_TOUCH_PORTAL) == Some(&Value::Bool(true)),
        failures: match value.get("fehlversuche") {
            Some(Value::Int(n)) => n.parse().unwrap_or(0),
            _ => 0,
        },
        device_hint: value.get("geraet_ohne_profil").and_then(Value::as_str).map(String::from),
        in_use: match value.get("spielaktionen") {
            Some(Value::Array(list)) => list.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
            _ => Vec::new(),
        },
        plugin_version: value.get("plugin_version").and_then(Value::as_str).map(String::from),
        shipped_version: shipped_version(),
        devices: match value.get("geraete") {
            Some(Value::Array(list)) => list
                .iter()
                .filter_map(|d| {
                    let text = |key: &str| Some(d.get(key)?.as_str()?.to_string());
                    let number = |key: &str| match d.get(key) {
                        Some(Value::Int(number)) => number.parse::<u64>().ok(),
                        _ => None,
                    };
                    Some(streamdeck::DeckDevice {
                        id: text("id")?,
                        name: text("name")?,
                        kind: number("art"),
                        size: number("spalten").zip(number("zeilen")),
                    })
                })
                .collect(),
            _ => Vec::new(),
        },
    })
}

/// The question for the two lines of the `user.cfg`, or the word that they come after the game: `Some(true)` for a
/// yes, `Some(false)` for a no. Nothing where they stand already or there is no game.
pub(crate) fn consent_box(ui: &mut Ui, scheme: &Scheme, consent: Consent) -> Option<bool> {
    match consent {
        Consent::NoGame | Consent::Given => None,
        Consent::Pending => {
            widgets::status_box(ui, scheme, scheme.accent, "clock", &t("sd_fg_titel"), &t("sd_fg_vorgemerkt"));
            None
        }
        Consent::Missing => {
            widgets::status_box(ui, scheme, scheme.yellow, "triangle-alert", &t("sd_fg_titel"), &t("sd_fg_frage"));
            let mut answer = None;
            ui.horizontal(|row| {
                let (yes, no) = (t("sd_fg_ja"), t("sd_fg_nein"));
                if row.add(widgets::Button::new(&yes, ButtonKind::Strong, scheme).icon("check")).clicked() {
                    answer = Some(true);
                }
                if row.add(widgets::Button::new(&no, ButtonKind::Normal, scheme)).clicked() {
                    answer = Some(false);
                }
            });
            answer
        }
    }
}

/// What came of a yes, in words, and whether it went well.
pub(crate) fn consent_answer(outcome: consent::Outcome) -> (String, bool) {
    match outcome {
        consent::Outcome::Written => (t("sd_fg_geschrieben"), true),
        consent::Outcome::Already => (t("sd_fg_da"), true),
        consent::Outcome::Pending => (t("sd_fg_vorgemerkt"), true),
        consent::Outcome::NoGame => (t("sd_fg_kein_spiel"), false),
        consent::Outcome::Failed(reason) => (reason, false),
    }
}

/// The kind of reason the game is not quiet, without its numbers (the age of a log grows every frame).
type QuietKind = Option<std::mem::Discriminant<versekit_core::game_start::NotQuiet>>;

/// Whether `reason` is of another kind than the one in `last`, which then takes the new kind.
fn reason_changed(last: &mut Option<QuietKind>, reason: Option<&versekit_core::game_start::NotQuiet>) -> bool {
    let kind = reason.map(std::mem::discriminant);
    if *last == Some(kind) {
        return false;
    }
    *last = Some(kind);
    true
}

/// Puts `reason` into the error log when it is of another kind than the one in `last`.
fn note_not_quiet(last: &mut Option<QuietKind>, reason: Option<&versekit_core::game_start::NotQuiet>) {
    if reason_changed(last, reason) {
        versekit_core::errors::note("streamdeck.eintragen_gesperrt", &not_quiet_note(reason));
    }
}

/// The sentence for the error log: one for each reason, without numbers, in English like the other notes.
fn not_quiet_note(reason: Option<&versekit_core::game_start::NotQuiet>) -> &'static str {
    use versekit_core::game_start::NotQuiet;
    match reason {
        Some(NotQuiet::Process) => "Keys not written: Star Citizen is running",
        Some(NotQuiet::LogFresh { listed: true, .. }) => {
            "Keys not written: Star Citizen ended a moment ago and its Game.log is still fresh"
        }
        Some(NotQuiet::LogFresh { listed: false, .. }) => {
            "Keys not written: a Game.log was written lately and the process list cannot be read"
        }
        Some(NotQuiet::Unknown) => "Keys not written: it cannot be told whether Star Citizen is running",
        None => "Keys not written: Star Citizen still counted as running a moment ago",
    }
}

/// Why the keys cannot be written while the game is not quiet, exactly ([`versekit_core::game_start::not_quiet`]);
/// a reason of another kind than the last one goes to the error log.
fn game_not_quiet(paths: &Paths) -> String {
    static LAST: std::sync::Mutex<Option<QuietKind>> = std::sync::Mutex::new(None);
    let reason = versekit_core::game_start::not_quiet(paths);
    let mut last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    note_not_quiet(&mut last, reason.as_ref());
    not_quiet_text(reason.as_ref())
}

/// When a game that ended lately (gone from the process list, its log still fresh) counts as quiet; `None` for the
/// other reasons, which have no end in sight.
fn quiet_in(reason: Option<&versekit_core::game_start::NotQuiet>) -> Option<Instant> {
    match reason {
        Some(versekit_core::game_start::NotQuiet::LogFresh { age, listed: true }) => {
            let left = (versekit_core::game_start::quiet_after(true) - age).max(0.0);
            Some(Instant::now() + Duration::from_secs_f64(left))
        }
        _ => None,
    }
}

/// The line beside the buttons while a game that ended lately is not quiet yet: the time left as `m:ss`.
fn countdown_text(left: Duration) -> String {
    let seconds = left.as_secs() + u64::from(left.subsec_nanos() > 0);
    tf("sd_f_spiel_beendet_uhr", &[("0", Arg::from(format!("{}:{:02}", seconds / 60, seconds % 60).as_str()))])
}

fn not_quiet_text(reason: Option<&versekit_core::game_start::NotQuiet>) -> String {
    use versekit_core::game_start::NotQuiet;
    match reason {
        Some(NotQuiet::Process) => t("sd_f_spiel_prozess"),
        // The game is gone from the process list: seconds are left, shown as m:ss like the counting line.
        Some(fresh @ NotQuiet::LogFresh { listed: true, .. }) => {
            countdown_text(Duration::from_secs(fresh.seconds_left().unwrap_or(0)))
        }
        // The process list cannot be read: minutes are left (at the end of them fewer than one is not named).
        Some(fresh @ NotQuiet::LogFresh { age, listed: false }) => {
            let minutes = fresh.minutes_left().unwrap_or(1) as usize;
            tf("sd_f_spiel_log", &[("0", Arg::from(*age as usize)), ("1", Arg::from(minutes))])
        }
        Some(NotQuiet::Unknown) => t("sd_f_spiel_unklar"),
        None => t("sd_f_spiel_laeuft"),
    }
}

/// The name of a game action as the deck shows it: the text of the game in the language of the program, the short
/// name of the profiles where the game has none, the technical name made readable where the game does not know it.
fn action_namer(paths: &Paths, profile: &versekit_core::controls::Profile) -> impl Fn(&str) -> String {
    action_namer_in(profile, paths.game_folder(), versekit_core::language::current())
}

/// [`action_namer`] with the texts of the game folder `folder` in `lang`.
fn action_namer_in(
    profile: &versekit_core::controls::Profile,
    folder: Option<String>,
    lang: versekit_core::language::Lang,
) -> impl Fn(&str) -> String {
    let labels = match &folder {
        Some(folder) => versekit_core::controls::labels_from_folder(profile, folder, lang),
        None => Default::default(),
    };
    let without_text = versekit_core::controls::without_own_text(profile, folder.as_deref(), lang);
    move |action: &str| {
        let plain = action.split_once('.').map_or(action, |(_, p)| p);
        let label = labels.get(plain);
        let game = label.map_or_else(|| versekit_core::controls::technical_readable(plain), |l| l.name.clone());
        let own_text = !without_text.contains(plain) && label.is_some_and(|l| l.real);
        streamdeck::game_action_name(plain, &game, own_text, lang)
    }
}

/// The names of the actions of the keys put in last, as the plan names them.
fn record_names(paths: &Paths, actions: &[String]) -> Vec<String> {
    let profile = versekit_gamedata::control_profile::profile(paths);
    let name_of = action_namer(paths, &profile);
    actions.iter().map(|action| name_of(action)).collect()
}

/// The name of the action of line `r` of the keys put in last: the name of the game once it was worked out for
/// these actions, until then the technical name made readable.
fn record_line_name(named: Option<&(Vec<String>, Vec<String>)>, actions: &[String], r: usize) -> String {
    match named {
        Some((for_actions, names)) if for_actions == actions && r < names.len() => names[r].clone(),
        _ => versekit_core::controls::technical_readable(&actions[r]),
    }
}

/// The plan for the game actions of the plugin, with the bindings, the factory setting and the hotkeys of VerseKit.
fn work_out_plan(paths: &Paths, in_use: &[String], keep_deleted: bool) -> Result<(Vec<Item>, Vec<String>), String> {
    let profile = versekit_gamedata::control_profile::profile(paths);
    let own = match versekit_core::joysticks::actionmaps_path(paths, None) {
        Some(file) if std::path::Path::new(&file).is_file() => {
            versekit_core::joysticks::bindings(paths, Some(&file), None)
        }
        _ => return Err(t("s_js_f_datei")),
    };
    let hotkeys: Vec<versekit_core::overlay::Hotkey> =
        versekit_core::overlay::HotkeyChoice::read_all(paths).iter().filter_map(|c| c.hotkey()).collect();
    let mut items = streamdeck_fill::plan(in_use, &own, &profile, &hotkeys, keep_deleted);
    // A key the player put back himself on the card of missing bindings stays, safe for the deck or not.
    streamdeck_fill::keep_chosen(&mut items, &streamdeck_fill::chosen(paths));
    streamdeck_fill::keep_players(paths, &mut items);
    // Where the card of missing bindings would put a key of the player's back, it comes first.
    if items
        .iter()
        .any(|item| item.outcome != Outcome::HasKey && streamdeck_fill::count(std::slice::from_ref(item)).addable > 0)
    {
        streamdeck_fill::wait_for_card(&mut items, &crate::joysticks_carry::lost_actions(paths));
    }
    let name_of = action_namer(paths, &profile);
    // The action the key alone presses, by its name: the line of the plan says it.
    for item in &mut items {
        if let Outcome::Relocate { alone: Some(alone), .. } = &mut item.outcome {
            *alone = name_of(alone);
        }
    }
    let names = items.iter().map(|item| name_of(&item.action)).collect();
    Ok((items, names))
}

/// [`StreamDeckState::held_back`] for the plugin file.
const HELD_PLUGIN: &str = "plugin";

impl StreamDeckState {
    /// Opens the profile files of these kinds of device with the Stream Deck program; the plugin file instead while
    /// the installed plugin does not bring them yet. Never both: the program asks by itself after a new plugin.
    fn open_profiles(&mut self, bases: &[&str]) {
        if self.copy {
            return;
        }
        match self.shipped_files(bases) {
            Some(_) => self.ask_profiles(bases),
            None => self.set_up(bases),
        }
    }

    /// Opens the profile files the plan lets through ([`streamdeck::profile_plan`]) and says which devices the
    /// questions are for.
    fn ask_profiles(&mut self, bases: &[&str]) {
        let Some(paths) = &self.paths else { return };
        let bases: Vec<&'static str> =
            streamdeck::PROFILE_DEVICES.iter().map(|(_, base, _)| *base).filter(|base| bases.contains(base)).collect();
        let now = versekit_core::contested::now() as u64;
        let asked: Vec<&str> =
            streamdeck::open_profile_asks(paths, streamdeck::app_run(), now).iter().map(|a| a.base).collect();
        let installed = self.installed_bases();
        let plan = streamdeck::profile_plan(&bases, &asked, &installed, self.held_back.as_deref());
        self.held_back = plan.held_key();
        if plan.open.is_empty() {
            let (key, held) = if plan.asked.is_empty() {
                ("sd_s_profil_vorhanden", &plan.installed)
            } else {
                ("sd_s_profil_offen", &plan.asked)
            };
            self.message = Some((tf(key, &[("0", Arg::from(self.device_names(held)))]), true));
            self.message_in_sight = true;
            return;
        }
        let Some(files) = self.shipped_files(&plan.open) else { return };
        for base in &plan.open {
            streamdeck::note_profile_ask(paths, base, streamdeck::BY_VERSEKIT, now);
        }
        self.open_files(&files);
        if self.message.as_ref().is_some_and(|(_, ok)| *ok) {
            let names = self.device_names(&plan.open);
            self.message = Some((tf("sd_s_profil_geoeffnet", &[("0", Arg::from(names))]), true));
        }
    }

    /// The connected devices of these kinds by their names; the kind itself where none of it is connected.
    fn device_names(&self, bases: &[&str]) -> String {
        let devices = lock(&self.report).devices.clone();
        let mut names = Vec::new();
        for &base in bases {
            let before = names.len();
            names.extend(devices.iter().filter(|d| d.base() == Some(base)).map(|d| d.name.clone()));
            if names.len() == before {
                names.push(tf("sd_s_geraet_art", &[("0", Arg::from(shown(streamdeck::device_label(base)).as_str()))]));
            }
        }
        names.join(", ")
    }

    /// The names of all old profiles, sorted and joined by `|`: what „Verstanden“ keeps.
    fn old_names(&self) -> String {
        let mut names: Vec<&str> = self.old.iter().flat_map(|d| d.old.iter().map(String::as_str)).collect();
        names.sort_unstable();
        names.join("|")
    }

    /// The note about old profiles: a block per device with what to keep and what can go, and whether one of the
    /// old ones is bound to the game. `None` without old profiles, and once each of them has been understood.
    fn old_profiles_note(&self) -> Option<(String, bool)> {
        let understood: Vec<&str> = self.old_understood.split('|').collect();
        if self.old.iter().flat_map(|d| &d.old).all(|name| understood.contains(&name.as_str())) {
            return None;
        }
        let quoted = |name: &String| tf("sd_s_profil_name", &[("0", Arg::from(name.as_str()))]);
        let mut blocks: Vec<String> = self
            .old
            .iter()
            .map(|d| {
                let old: Vec<String> = d.old.iter().map(quoted).collect();
                format!(
                    "{}\n{}\n{}",
                    self.device_names(&[d.base]),
                    tf("sd_s_alt_behalten", &[("0", Arg::from(quoted(&d.keep).as_str()))]),
                    tf("sd_s_alt_weg", &[("0", Arg::from(old.join(", ").as_str()))]),
                )
            })
            .collect();
        blocks.push(t("sd_s_alt_warum"));
        Some((blocks.join("\n\n"), self.old.iter().any(|d| d.bound)))
    }

    /// The profiles the connected devices get.
    fn connected_bases(&self) -> Vec<&'static str> {
        lock(&self.report).devices.iter().filter_map(streamdeck::DeckDevice::base).collect()
    }

    fn installed_bases(&self) -> Vec<&'static str> {
        let Some(paths) = &self.paths else { return Vec::new() };
        let profiles = streamdeck::elgato_profiles(&streamdeck::elgato_profile_folders(&paths.host));
        streamdeck::installed_bases(&self.connected_bases(), &profiles)
    }

    /// The profile files of the installed plugin for these kinds of device; `None` while it does not bring them.
    fn shipped_files(&self, bases: &[&str]) -> Option<Vec<std::path::PathBuf>> {
        let paths = self.paths.as_ref()?;
        let folder = streamdeck::installed_profiles_folder(&paths.host)?;
        streamdeck::profile_files(&folder, bases, versekit_core::language::current(), streamdeck::PROFILE_EDITION)
    }

    /// The kinds of the connected decks that have no profile of this edition yet.
    fn missing_bases(&self) -> Vec<&'static str> {
        let installed = self.installed_bases();
        let mut bases: Vec<&'static str> =
            self.connected_bases().into_iter().filter(|base| !installed.contains(base)).collect();
        bases.sort_unstable();
        bases.dedup();
        bases
    }

    /// Whether the installed plugin brings the profile files of `wanted` and of the connected decks without one.
    fn profiles_complete(&self, wanted: &[&str]) -> bool {
        let mut bases = self.missing_bases();
        bases.extend(streamdeck::PROFILE_DEVICES.iter().map(|d| d.1).filter(|base| wanted.contains(base)));
        bases.is_empty() || self.shipped_files(&bases).is_some()
    }

    fn open_files(&mut self, files: &[std::path::PathBuf]) {
        let mut opened = true;
        for file in files {
            opened &= versekit_core::browser::open_stream_deck_profile(file);
        }
        self.message = Some(if opened {
            (t("sd_s_profil_geoeffnet"), true)
        } else {
            (tf("sd_s_oeffnen_fehler", &[("0", Arg::from("streamDeckProfile"))]), false)
        });
        self.message_in_sight = true;
    }

    /// Reads the profiles of the Stream Deck program, not more often than every [`PROFILES_EVERY`]; a copy of the
    /// data reads none.
    fn follow_profiles(&mut self) {
        if self.copy || self.profiles_at.is_some_and(|at| at.elapsed() < PROFILES_EVERY) {
            return;
        }
        let Some(paths) = &self.paths else { return };
        self.profiles_at = Some(Instant::now());
        let folders = streamdeck::elgato_profile_folders(&paths.host);
        let profiles = streamdeck::elgato_profiles(&folders);
        self.old = streamdeck::old_profiles(&profiles);
        self.old_understood = paths.setting(SETTING_PROFILE_NOTE).unwrap_or_default();
        self.outdated = streamdeck::outdated_profiles(&profiles, streamdeck::PROFILE_EDITION);
    }

    /// The page on these data; `copy` for a copy of the data, where the interface does not run.
    pub fn with_paths(paths: &Paths, copy: bool) -> StreamDeckState {
        let on = paths.setting_bool(SETTING_ON, false);
        let keys_shown = paths.setting_bool(streamdeck::SETTING_KEYS_SHOWN, false);
        let auto_profile = paths.setting_bool(streamdeck::SETTING_AUTO_PROFILE, true);
        let auto_page = paths.setting_bool(streamdeck::SETTING_AUTO_PAGE, true);
        let auto_mode = paths.setting_bool(streamdeck::SETTING_AUTO_PAGE_MODE, true);
        let record = streamdeck_fill::load_record(paths);
        StreamDeckState {
            paths: Some(Paths::new(paths.host.clone())),
            copy,
            on,
            keys_shown,
            auto_profile,
            auto_page,
            auto_mode,
            record,
            ..StreamDeckState::default()
        }
    }

    /// Made-up for the pictures of the website: the interface on, the plugin connected, and three game actions of
    /// the deck without a key on the keyboard, their plan open with the button to put them in. Without a data
    /// folder: nothing is asked and nothing is written.
    pub fn example() -> StreamDeckState {
        // Keys of the sets of the program (Ctrl right, Alt left), the names the way the page names an action without
        // a name of the game: the short names of the profiles in the language of the preview.
        let actions: [(&str, &str, Outcome); 4] = [
            // Deck actions without a factory key (`keyboard=" "`): the toggles of mining and salvage take none at all.
            ("v_set_scan_mode", "seat_general", Outcome::Add("rctrl+np_5".into())),
            ("v_ifcs_speed_limiter_toggle", "spaceship_movement", Outcome::Add("rctrl+np_7".into())),
            ("v_toggle_landing_system", "spaceship_general", Outcome::Add("lalt+g".into())),
            ("v_lights", "lights_controller", Outcome::HasKey),
        ];
        let items: Vec<Item> = actions
            .iter()
            .map(|(action, group, outcome)| Item {
                action: (*action).into(),
                group: (*group).into(),
                outcome: outcome.clone(),
            })
            .collect();
        let lang = versekit_core::language::current();
        let names: Vec<String> = actions
            .iter()
            .map(|(action, ..)| {
                streamdeck::game_action_name(action, &versekit_core::controls::technical_readable(action), false, lang)
            })
            .collect();
        let in_use: Vec<String> = actions.iter().map(|(action, ..)| (*action).to_string()).collect();
        let report = Report { reachable: true, connected: true, in_use: in_use.clone(), ..Report::default() };
        let counted = Counted {
            key: (in_use, false, String::new()),
            items: Ok((items, names)),
            quiet: Ok(()),
            quiet_at: None,
            moved: 0,
        };
        let mut state = StreamDeckState {
            on: true,
            auto_page: true,
            auto_mode: true,
            report: Arc::new(Mutex::new(report)),
            counted: Arc::new(Mutex::new(Some(counted))),
            ..StreamDeckState::default()
        };
        state.assume_touch_portal();
        state
    }

    fn set_auto_profile(&mut self, on: bool) {
        self.auto_profile = on;
        if let Some(paths) = &self.paths {
            paths.set_setting(streamdeck::SETTING_AUTO_PROFILE, Value::Bool(on));
        }
    }

    fn set_keys_shown(&mut self, on: bool) {
        self.keys_shown = on;
        if let Some(paths) = &self.paths {
            paths.set_setting(streamdeck::SETTING_KEYS_SHOWN, Value::Bool(on));
        }
    }

    fn set_auto_page(&mut self, on: bool) {
        self.auto_page = on;
        if let Some(paths) = &self.paths {
            paths.set_setting(streamdeck::SETTING_AUTO_PAGE, Value::Bool(on));
        }
    }

    fn set_auto_mode(&mut self, on: bool) {
        self.auto_mode = on;
        if let Some(paths) = &self.paths {
            paths.set_setting(streamdeck::SETTING_AUTO_PAGE_MODE, Value::Bool(on));
        }
    }

    fn set_on(&mut self, on: bool) {
        self.on = on;
        if let Some(paths) = &self.paths {
            paths.set_setting(SETTING_ON, Value::Bool(on));
            // The overlay reads its settings again and starts or stops the interface.
            versekit_core::window_signal::send_to(
                versekit_core::window_signal::Role::Overlay,
                versekit_core::window_signal::Signal::Settings,
            );
        }
    }

    /// Where the consent in the game stands, read now and then; `NoGame` for a copy of the data.
    fn consent(&mut self) -> Consent {
        if self.on { self.consent_read() } else { Consent::NoGame }
    }

    /// [`Self::consent`], also while the interface is off.
    fn consent_read(&mut self) -> Consent {
        let Some(paths) = self.paths.as_ref().filter(|_| !self.copy) else { return Consent::NoGame };
        match self.consent {
            Some((at, consent)) if at.elapsed() < ASK_EVERY => consent,
            _ => {
                let consent = consent::state(paths);
                self.consent = Some((Instant::now(), consent));
                consent
            }
        }
    }

    /// The player said yes: the two lines are written, or noted while the game runs.
    fn give_consent(&mut self) {
        let Some(paths) = self.paths.as_ref().filter(|_| !self.copy) else { return };
        self.message = Some(consent_answer(consent::give(paths)));
        self.consent = None;
    }

    /// The part of the setup assistant: the question for the consent, only where the Stream Deck program is there.
    pub(crate) fn consent_part(&mut self, ui: &mut Ui, scheme: &Scheme) {
        let Some(paths) = &self.paths else { return };
        let host = paths.host.clone();
        let now = ui.input(|i| i.time);
        let there = self.app_there.get(now, APP_LOOK_SECONDS, Some(ui.ctx()), move || streamdeck::app_installed(&host));
        if there != Some(true) {
            return;
        }
        let consent = self.consent_read();
        if consent == Consent::NoGame {
            return;
        }
        ui.add_space(14.0);
        widgets::heading(ui, scheme, &t("sd_fg_titel"));
        match consent_box(ui, scheme, consent) {
            Some(true) => self.give_consent(),
            Some(false) => self.consent_declined = true,
            None => {}
        }
        if consent == Consent::Given {
            ui.label(t("sd_fg_da"));
        }
    }

    /// Asks the interface for its report now and then, in a thread.
    fn keep_asking(&mut self, ui: &Ui) {
        let Some(paths) = &self.paths else { return };
        if !self.on || self.copy || self.asked.is_some_and(|at| at.elapsed() < ASK_EVERY) || *lock(&self.asking) {
            return;
        }
        self.asked = Some(Instant::now());
        *lock(&self.asking) = true;
        let (paths, report, asking, ctx) =
            (Paths::new(paths.host.clone()), self.report.clone(), self.asking.clone(), ui.ctx().clone());
        let spawned = std::thread::Builder::new().name("streamdeck-bericht".into()).spawn(move || {
            *lock(&report) = ask(&paths).unwrap_or_default();
            *lock(&asking) = false;
            ctx.request_repaint();
        });
        if spawned.is_err() {
            *lock(&self.asking) = false;
        }
        ui.ctx().request_repaint_after(ASK_EVERY);
    }

    /// Works the plan out again in a thread when the reported actions, the set or the `actionmaps.xml` changed, and
    /// looks whether the game is quiet; not more often than the report is asked for.
    fn keep_counting(&mut self, ui: &Ui) {
        let Some(paths) = &self.paths else { return };
        if !self.on || self.copy || self.counted_at.is_some_and(|at| at.elapsed() < ASK_EVERY) || *lock(&self.counting)
        {
            return;
        }
        let in_use = lock(&self.report).in_use.clone();
        if in_use.is_empty() {
            *lock(&self.counted) = None;
            return;
        }
        self.counted_at = Some(Instant::now());
        *lock(&self.counting) = true;
        let before = lock(&self.counted).clone();
        let (paths, counted, counting, keep, ctx) = (
            Paths::new(paths.host.clone()),
            self.counted.clone(),
            self.counting.clone(),
            !self.add_deleted,
            ui.ctx().clone(),
        );
        let lang = versekit_core::language::current();
        let spawned = std::thread::Builder::new().name("streamdeck-zaehlen".into()).spawn(move || {
            let key = (in_use, keep, versekit_core::game_keys::stamp(&paths));
            let items = match before {
                Some(done) if done.key == key => done.items,
                _ => versekit_core::language::with_language(lang, || work_out_plan(&paths, &key.0, key.1)),
            };
            let quiet = versekit_core::game_files::check_quiet(&paths)
                .map_err(|_| versekit_core::language::with_language(lang, || game_not_quiet(&paths)));
            let quiet_at =
                quiet.is_err().then(|| quiet_in(versekit_core::game_start::not_quiet(&paths).as_ref())).flatten();
            let moved = moved_count(&paths);
            *lock(&counted) = Some(Counted { key, items, quiet, quiet_at, moved });
            *lock(&counting) = false;
            ctx.request_repaint();
        });
        if spawned.is_err() {
            *lock(&self.counting) = false;
        }
        ui.ctx().request_repaint_after(ASK_EVERY);
    }

    /// How many keys the bar offers to put in ([`bar_count`]), and whether the game runs (then nothing can be put in);
    /// `None` while nothing is counted or there is nothing to put in.
    pub fn missing(&self) -> Option<(usize, bool)> {
        if !self.on || self.copy {
            return None;
        }
        let counted = lock(&self.counted).clone()?;
        let (items, _) = counted.items.ok()?;
        let missing = bar_count(&items).0;
        (missing > 0).then_some((missing, counted.quiet.is_err()))
    }

    /// Whether every key the bar counts has a key, but one the deck finds not safe.
    fn only_unsafe(&self) -> bool {
        let counted = lock(&self.counted).clone();
        counted.and_then(|c| c.items.ok()).is_some_and(|(items, _)| bar_count(&items).1)
    }

    /// While keys are missing the preview stands open by itself, unless the player closed it for this state of the
    /// keys and the bindings.
    fn open_preview_by_itself(&mut self) {
        if self.planning || lock(&self.planned).is_some() || self.missing().is_none() {
            return;
        }
        let Some(counted) = lock(&self.counted).clone() else { return };
        if self.preview_closed.as_ref() == Some(&counted.key) {
            return;
        }
        if let Ok(plan) = counted.items {
            *lock(&self.planned) = Some(Ok(plan));
            self.planning = true;
            self.preview_stamp = Some(counted.key.2);
        }
    }

    /// The preview is closed (cancelled or written): it does not open by itself again for the same state.
    fn close_preview(&mut self) {
        self.preview_closed = lock(&self.counted).as_ref().map(|c| c.key.clone());
        *lock(&self.planned) = None;
        self.planning = false;
        self.preview_stamp = None;
    }

    /// The numbers beside the button, and why it cannot be pressed (`None` when it can).
    fn count_text(&self) -> (String, Option<String>) {
        if self.copy {
            return (t("sd_f_hinweis"), Some(t("sd_s_kopie")));
        }
        if !self.on {
            return (t("sd_f_hinweis"), Some(t("sd_s_aus")));
        }
        if lock(&self.report).in_use.is_empty() {
            return (t("sd_f_hinweis"), Some(t("sd_f_keine_tasten")));
        }
        let Some(counted) = lock(&self.counted).clone() else { return (t("sd_f_zaehlt"), Some(t("sd_f_zaehlt"))) };
        let items = match counted.items {
            Ok((items, _)) => items,
            Err(reason) => return (tf("sd_f_fehler_zaehlen", &[("0", Arg::from(reason.as_str()))]), Some(reason)),
        };
        let count = streamdeck_fill::count(&items);
        let mut text = tf("sd_f_zahl", &[("0", Arg::from(count.without_key))]);
        if count.deleted > 0 {
            text.push(' ');
            text.push_str(&tf("sd_f_zahl_geloescht", &[("0", Arg::from(count.deleted))]));
        }
        let blocked = if count.addable == 0 {
            Some(if count.without_key == 0 {
                t("sd_f_alle_da")
            } else if count.deleted == count.without_key {
                t("sd_f_nur_geloescht")
            } else if items.iter().any(|item| matches!(item.outcome, Outcome::Unreachable(_))) {
                let own = items.iter().filter(|item| matches!(item.outcome, Outcome::Unreachable(_))).count();
                tf("sd_f_nur_eigene", &[("0", Arg::from(own))])
            } else {
                t("sd_f_nichts_frei")
            })
        } else {
            self.wait_text()
        };
        (text, blocked)
    }

    /// Why the keys cannot be written now; `None` when the game is quiet.
    fn write_blocked(&self) -> Option<String> {
        if lock(&self.counted).is_none() {
            return Some(t("sd_f_spiel_laeuft"));
        }
        self.wait_text()
    }

    /// Why the game files cannot be written now, as the line beside the buttons says it: the time left for a game
    /// that ended lately, else the reason; `None` while the game is quiet or nothing is counted yet.
    fn wait_text(&self) -> Option<String> {
        let counted = lock(&self.counted);
        let counted = counted.as_ref()?;
        let why = counted.quiet.clone().err()?;
        Some(match counted.quiet_at {
            Some(at) => countdown_text(at.saturating_duration_since(Instant::now())),
            None => why,
        })
    }

    /// The line beside the buttons that says without hovering why nothing can be written now; only while there is
    /// something to put in or to take back.
    fn wait_line(&self, plan_open: bool) -> Option<String> {
        let wait = self.wait_text()?;
        let addable = lock(&self.counted)
            .as_ref()
            .and_then(|c| c.items.as_ref().ok().map(|(items, _)| streamdeck_fill::count(items).addable > 0))
            .unwrap_or(false);
        (plan_open || self.record.is_some() || addable).then_some(wait)
    }

    /// Is a game that ended lately counted down to the time the keys can go in?
    fn counting_down(&self) -> bool {
        lock(&self.counted).as_ref().is_some_and(|c| c.quiet.is_err() && c.quiet_at.is_some())
    }

    /// Draws again every second while the line counts down.
    fn keep_counting_down(&self, ui: &Ui) {
        if self.counting_down() {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }

    /// The preview worked out on a former state of the `actionmaps.xml` (the game wrote it since, when it ended)
    /// goes; while keys are missing it opens again on the new state.
    fn drop_stale_preview(&mut self) {
        let now = lock(&self.counted).as_ref().map(|c| c.key.2.clone());
        if self.planning && self.preview_stamp.is_some() && now.is_some() && now != self.preview_stamp {
            *lock(&self.planned) = None;
            self.planning = false;
            self.preview_stamp = None;
        }
    }

    fn status_text(&self) -> String {
        if self.copy {
            return t("sd_s_kopie");
        }
        if !self.on {
            return t("sd_s_aus");
        }
        let report = lock(&self.report).clone();
        let mut text = if !report.reachable {
            t("sd_s_antwortet_nicht")
        } else if report.connected {
            t("sd_s_verbunden")
        } else {
            t("sd_s_wartet")
        };
        if report.failures > 0 {
            text.push_str("  ·  ");
            text.push_str(&tf("sd_s_fehlversuche", &[("0", Arg::from(report.failures as usize))]));
        }
        if report.connected
            && report.plugin_old()
            && let (Some(installed), Some(shipped)) = (&report.plugin_version, &report.shipped_version)
        {
            text.push_str("  ·  ");
            text.push_str(&tf(
                "sd_s_veraltet",
                &[("0", Arg::from(installed.as_str())), ("1", Arg::from(shipped.as_str()))],
            ));
        }
        text
    }

    /// Installs the plugin and, where it is installed already, the profiles the connected decks lack. `wanted` are
    /// kinds of device whose profile file the installed plugin has to bring as well.
    fn set_up(&mut self, wanted: &[&str]) {
        let host_ok = self.paths.as_ref().is_some_and(|p| streamdeck::app_installed(&p.host));
        if !host_ok {
            self.message = Some((t("sd_s_keine_app"), false));
            return;
        }
        let Some(file) = streamdeck::plugin_file() else {
            self.message = Some((tf("sd_s_keine_datei", &[("0", Arg::from(streamdeck::PLUGIN_FILE))]), false));
            return;
        };
        if !self.on {
            self.set_on(true);
        }
        // Setting up asks for the consent again, also after a no.
        self.consent_declined = false;
        self.consent = None;
        let Some(paths) = &self.paths else { return };
        let shipped = std::fs::read(&file).ok().and_then(|bytes| streamdeck::plugin_file_version(&bytes));
        let now = versekit_core::contested::now() as u64;
        let again = self.held_back.as_deref() == Some(HELD_PLUGIN);
        // A copy of the data keeps no record and reads no installed plugin.
        let step = if self.copy {
            streamdeck::PluginStep::Open
        } else {
            let installed = streamdeck::installed_plugin_version(&paths.host);
            let complete = self.profiles_complete(wanted);
            let app = streamdeck::app_run();
            streamdeck::plugin_step_now(paths, installed.as_deref(), shipped.as_deref(), complete, again, app, now)
        };
        match step {
            // With the plugin installed already, the program does not ask for it again: only profiles are left.
            streamdeck::PluginStep::Installed => {
                let missing = self.missing_bases();
                if missing.is_empty() {
                    self.message = Some((t("sd_s_schon_eingerichtet"), true));
                } else {
                    self.ask_profiles(&missing);
                }
                return;
            }
            streamdeck::PluginStep::Waiting => {
                self.held_back = Some(HELD_PLUGIN.to_string());
                self.message = Some((t("sd_s_plugin_offen"), true));
                return;
            }
            streamdeck::PluginStep::Open => self.held_back = None,
        }
        if versekit_core::browser::open_stream_deck_plugin(&file) {
            if !self.copy
                && let Some(shipped) = &shipped
            {
                streamdeck::note_plugin_ask(paths, shipped, now);
            }
            self.opened = Some(Instant::now());
            let text = t("sd_s_bestaetigen");
            self.profiles_at = None;
            self.message = Some((text, true));
        } else {
            self.message = Some((tf("sd_s_oeffnen_fehler", &[("0", Arg::from(file.as_str()))]), false));
        }
    }

    fn start_plan(&mut self, ui: &Ui) {
        let Some(paths) = &self.paths else { return };
        let in_use = lock(&self.report).in_use.clone();
        if in_use.is_empty() {
            self.message = Some((t("sd_f_keine_tasten"), false));
            return;
        }
        self.planning = true;
        *lock(&self.planned) = None;
        self.preview_stamp = lock(&self.counted).as_ref().map(|c| c.key.2.clone());
        let (paths, planned, keep, ctx) =
            (Paths::new(paths.host.clone()), self.planned.clone(), !self.add_deleted, ui.ctx().clone());
        let lang = versekit_core::language::current();
        let spawned = std::thread::Builder::new().name("streamdeck-plan".into()).spawn(move || {
            let result = versekit_core::language::with_language(lang, || work_out_plan(&paths, &in_use, keep));
            *lock(&planned) = Some(result);
            ctx.request_repaint();
        });
        if spawned.is_err() {
            self.planning = false;
        }
    }

    /// Starts working out the names of the actions of the record in a thread, once for each set of actions.
    fn keep_naming_record(&mut self, ui: &Ui) {
        let Some(paths) = &self.paths else { return };
        let Some(record) = &self.record else { return };
        let actions: Vec<String> = record.entries.iter().map(|(action, _, _)| action.clone()).collect();
        if self.record_naming.as_ref() == Some(&actions) {
            return;
        }
        self.record_naming = Some(actions.clone());
        let (paths, named, ctx) = (Paths::new(paths.host.clone()), self.record_named.clone(), ui.ctx().clone());
        let lang = versekit_core::language::current();
        let _ = std::thread::Builder::new().name("streamdeck-record-names".into()).spawn(move || {
            let names = versekit_core::language::with_language(lang, || record_names(&paths, &actions));
            *lock(&named) = Some((actions, names));
            ctx.request_repaint();
        });
    }

    fn write_plan(&mut self, items: &[Item]) {
        let Some(paths) = &self.paths else { return };
        let now = versekit_core::contested::now() as i64;
        match streamdeck_fill::apply(paths, items, now) {
            Ok(record) => {
                self.message = Some((tf("sd_f_fertig", &[("0", Arg::from(record.entries.len()))]), true));
                self.record = Some(record);
                self.close_preview();
            }
            Err(failure) => {
                let reason = if failure.game_not_quiet() { game_not_quiet(paths) } else { failure.text() };
                self.message = Some((tf("sd_f_fehler", &[("0", Arg::from(reason))]), false));
            }
        }
    }

    /// Moves the own lines of the actions the game of this channel keeps in another group to that group, with a copy
    /// of the file first ([`versekit_core::joysticks_write::move_home`]); then counts again.
    fn move_home(&mut self) {
        let Some(paths) = &self.paths else { return };
        let profile = versekit_gamedata::control_profile::profile(paths);
        match versekit_core::joysticks_write::move_home(paths, &profile, None, None) {
            Ok((_, moved)) => {
                self.message = Some((tf("sd_f_umgezogen", &[("0", Arg::from(moved.len()))]), true));
            }
            Err(failure) => {
                let reason = if failure.game_not_quiet() { game_not_quiet(paths) } else { failure.text() };
                self.message = Some((tf("sd_f_fehler", &[("0", Arg::from(reason))]), false));
            }
        }
        self.counted_at = None;
    }

    fn undo(&mut self, whole: bool) {
        let Some(paths) = &self.paths else { return };
        let result = if whole {
            streamdeck_fill::restore_copy(paths).map(|()| Vec::new())
        } else {
            streamdeck_fill::undo(paths)
        };
        match result {
            Ok(found) => {
                // Nothing of the record stood in the file any more (changed in the game since): the way back is dropped.
                let text = if whole {
                    t("sd_f_ganz_fertig")
                } else if found.is_empty() {
                    t("sd_f_zurueck_veraltet")
                } else {
                    tf("sd_f_zurueck_fertig", &[("0", Arg::from(found.len()))])
                };
                self.message = Some((text, true));
                self.record = streamdeck_fill::load_record(paths);
            }
            Err(failure) => {
                let reason = if failure.game_not_quiet() { game_not_quiet(paths) } else { failure.text() };
                self.message = Some((tf("sd_f_fehler", &[("0", Arg::from(reason))]), false));
            }
        }
    }
}

/// The bar at the top of the main window while keys of the Stream Deck have no binding: how many, that the game
/// must be closed while it runs, „Jetzt eintragen“ and „Später“ (hidden until the next start). True when the
/// player wants to put them in: the page of the keys opens with the preview.
/// The text of the bar: how many keys of the deck have no binding (one key in the singular), and that the game
/// must be closed first while it runs, or `wait` (the time left after a game that ended lately).
#[cfg(test)]
fn missing_text(lang: versekit_core::language::Lang, missing: usize, game_runs: bool, wait: Option<&str>) -> String {
    bar_text(lang, missing, false, game_runs, wait)
}

/// What the bar of the overview counts: only the keys that are missing and VerseKit may put in. A key of the player's
/// that stays, a suggestion still to be ticked and a line he emptied are no reason for the bar. The second value: all
/// counted keys replace a key the deck finds not safe.
fn bar_count(items: &[Item]) -> (usize, bool) {
    let count = streamdeck_fill::count(items);
    let only_replaced =
        !items.iter().any(|i| matches!(i.outcome, Outcome::Add(_) | Outcome::Move { .. } | Outcome::Refill(_)));
    (count.addable, count.addable > 0 && only_replaced)
}

/// [`missing_text`]; `only_unsafe` where every counted key has a key in the game that the deck finds not safe: that is
/// no key without a binding, and the bar says so.
fn bar_text(
    lang: versekit_core::language::Lang,
    missing: usize,
    only_unsafe: bool,
    game_runs: bool,
    wait: Option<&str>,
) -> String {
    use versekit_core::language::{t_in, tf_in};
    let (one, many) =
        if only_unsafe { ("sd_leiste_unsicher_1", "sd_leiste_unsicher") } else { ("sd_leiste_1", "sd_leiste") };
    let mut message = if missing == 1 { t_in(lang, one) } else { tf_in(lang, many, &[("0", Arg::from(missing))]) };
    if game_runs {
        message.push(' ');
        match wait {
            Some(wait) => message.push_str(wait),
            None => message.push_str(&t_in(lang, "sd_leiste_spiel")),
        }
    }
    message
}

/// The bar about a new edition of the shipped profile, on every page: one click sets it up.
pub fn profile_bar(ui: &mut Ui, scheme: &Scheme, state: &mut StreamDeckState) {
    if state.paths.is_none() || state.profile_later {
        return;
    }
    state.follow_profiles();
    if state.outdated.is_empty() {
        return;
    }
    let (message, now_word, later_word) = (t("sd_leiste_profil"), t("sd_leiste_profil_jetzt"), t("hf_update_spaeter"));
    let texts = settings::UpdateTexts {
        message: &message,
        update: &now_word,
        news: &later_word,
        update_blocked: None,
        urgent: true,
    };
    let choice = settings::keys_bar(ui, scheme, &texts);
    ui.add_space(4.0);
    match choice {
        Some(settings::UpdateChoice::Update) => {
            let bases = state.outdated.clone();
            state.open_profiles(&bases);
            // The page says what came of it; the bar comes back at the next start while the old profile is the only one.
            state.profile_later = true;
        }
        Some(settings::UpdateChoice::News) => state.profile_later = true,
        None => {}
    }
}

pub fn missing_bar(ui: &mut Ui, scheme: &Scheme, state: &mut StreamDeckState) -> bool {
    if state.paths.is_none() || state.bar_hidden {
        return false;
    }
    state.keep_asking(ui);
    state.keep_counting(ui);
    if state.consent() == Consent::Missing && !state.consent_declined {
        let (message, now_word, later_word) = (t("sd_fg_leiste"), t("sd_fg_ja"), t("hf_update_spaeter"));
        let texts = settings::UpdateTexts {
            message: &message,
            update: &now_word,
            news: &later_word,
            update_blocked: None,
            urgent: false,
        };
        let choice = settings::keys_bar(ui, scheme, &texts);
        ui.add_space(4.0);
        return match choice {
            // The page shows what came of it.
            Some(settings::UpdateChoice::Update) => {
                state.give_consent();
                true
            }
            Some(settings::UpdateChoice::News) => {
                state.consent_declined = true;
                false
            }
            None => false,
        };
    }
    let Some((missing, game_runs)) = state.missing() else { return false };
    let wait = state.counting_down().then(|| state.wait_text()).flatten();
    state.keep_counting_down(ui);
    let message =
        bar_text(versekit_core::language::current(), missing, state.only_unsafe(), game_runs, wait.as_deref());
    let (now_word, later_word) = (t("sd_leiste_jetzt"), t("hf_update_spaeter"));
    let texts = settings::UpdateTexts {
        message: &message,
        update: &now_word,
        news: &later_word,
        update_blocked: None,
        urgent: false,
    };
    let choice = settings::keys_bar(ui, scheme, &texts);
    ui.add_space(4.0);
    match choice {
        Some(settings::UpdateChoice::Update) => true,
        Some(settings::UpdateChoice::News) => {
            state.bar_hidden = true;
            false
        }
        None => false,
    }
}

/// A row of the list of the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanRow {
    /// The item with this index.
    Item(usize),
    /// The line that folds the keys that move to a safe key or back to the factory key: how many.
    Moves(usize),
    /// The line that folds the actions with a key already: how many.
    Done(usize),
}

/// Does the plan move this key (a safe key of its own, or back to the factory key)?
fn moves(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Relocate { .. } | Outcome::Restore { .. })
}

/// The rows of the list of the plan: one line for the keys that move, and these only when `show_moves`; then what
/// needs something else (written, on the mouse, deleted, no free key); then one line for the actions that already
/// have a key, and these only when `show_done`.
fn plan_rows(items: &[Item], show_moves: bool, show_done: bool) -> Vec<PlanRow> {
    let moved: Vec<usize> = (0..items.len()).filter(|&i| moves(&items[i].outcome)).collect();
    let done: Vec<usize> = (0..items.len()).filter(|&i| items[i].outcome == Outcome::HasKey).collect();
    let mut rows = Vec::new();
    if !moved.is_empty() {
        rows.push(PlanRow::Moves(moved.len()));
        if show_moves {
            rows.extend(moved.iter().copied().map(PlanRow::Item));
        }
    }
    rows.extend((0..items.len()).filter(|i| !moved.contains(i) && !done.contains(i)).map(PlanRow::Item));
    if !done.is_empty() {
        rows.push(PlanRow::Done(done.len()));
        if show_done {
            rows.extend(done.into_iter().map(PlanRow::Item));
        }
    }
    rows
}

/// The head of the folded moves: how many keys move, and what their modifier does alone in the game (the names of
/// those actions, each once, at most three).
fn moves_head(items: &[Item]) -> String {
    let count = items.iter().filter(|i| moves(&i.outcome)).count();
    let mut why: Vec<String> = Vec::new();
    for item in items {
        if let Outcome::Relocate { alone: Some(alone), .. } = &item.outcome
            && !why.contains(alone)
            && why.len() < 3
        {
            why.push(alone.clone());
        }
    }
    let reason = if why.is_empty() { t("sd_f_umzug_grund") } else { why.join(", ") };
    if count == 1 {
        tf("sd_f_umzug_kopf_1", &[("0", Arg::from(reason))])
    } else {
        tf("sd_f_umzug_kopf", &[("0", Arg::from(count)), ("1", Arg::from(reason))])
    }
}

/// The first modifier of `input` that VerseKit does not give out ([`streamdeck_fill::SAFE_MODIFIERS`]).
fn busy_of(input: &str) -> String {
    let parts: Vec<&str> = input.split('+').collect();
    let modifiers = &parts[..parts.len().saturating_sub(1)];
    modifiers
        .iter()
        .find(|m| !streamdeck_fill::SAFE_MODIFIERS.contains(m))
        .or(modifiers.first())
        .map_or_else(String::new, |m| m.to_string())
}

/// One line of the plan: the name of the action and what happens with it.
fn plan_line(item: &Item, name: &str) -> String {
    let what = match &item.outcome {
        Outcome::Add(key) => {
            let shown = versekit_core::controls::input_readable(key, Some(versekit_core::joysticks::Kind::Keyboard));
            tf("sd_f_neu", &[("0", Arg::from(shown))])
        }
        Outcome::Move { mouse, key } => {
            let kind = Some(versekit_core::joysticks::Kind::Keyboard);
            let (mouse, key) = (
                versekit_core::controls::input_readable(mouse, kind),
                versekit_core::controls::input_readable(key, kind),
            );
            tf("sd_f_verschieben", &[("0", Arg::from(mouse)), ("1", Arg::from(key))])
        }
        Outcome::NotSendable(input) => {
            let shown = versekit_core::controls::input_readable(input, Some(versekit_core::joysticks::Kind::Keyboard));
            tf("sd_f_maus", &[("0", Arg::from(shown))])
        }
        // „Vorschlag: Alt Gr + P wird Strg rechts + A, weil das Deck Alt Gr nicht zuverlässig drücken kann; P allein
        // löst im Spiel auch aus: Energie Waffen“.
        Outcome::Relocate { from, key, alone, .. } | Outcome::Suggest { from, key, alone, .. } => {
            let kind = Some(versekit_core::joysticks::Kind::Keyboard);
            let readable = |input: &str| versekit_core::controls::input_readable(input, kind);
            let args = [("0", Arg::from(readable(from))), ("1", Arg::from(readable(key)))];
            match alone {
                Some(alone) => {
                    let mut with = args.to_vec();
                    with.push(("2", Arg::from(alone.as_str())));
                    tf("sd_f_vorschlag_mit", &with)
                }
                None => tf("sd_f_vorschlag", &args),
            }
        }
        Outcome::Restore { from, factory, .. } => {
            let kind = Some(versekit_core::joysticks::Kind::Keyboard);
            let readable = |input: &str| versekit_core::controls::input_readable(input, kind);
            let args = [
                ("0", Arg::from(readable(from))),
                ("1", Arg::from(readable(factory))),
                ("2", Arg::from(readable(&busy_of(from)))),
            ];
            tf("sd_f_werk", &args)
        }
        Outcome::Refill(key) => {
            let shown = versekit_core::controls::input_readable(key, Some(versekit_core::joysticks::Kind::Keyboard));
            tf("sd_f_wieder", &[("0", Arg::from(shown))])
        }
        Outcome::Kept(input) | Outcome::Unreachable(input) => {
            let shown = versekit_core::controls::input_readable(input, Some(versekit_core::joysticks::Kind::Keyboard));
            tf(item.outcome.text_key(), &[("0", Arg::from(shown))])
        }
        other => t(other.text_key()),
    };
    format!("{name}: {what}")
}

/// One field of „Profil installieren“: a kind of device, the word on the field and, with a connected device, its
/// name.
struct DeviceTile {
    base: &'static str,
    word: String,
    device: Option<String>,
}

/// The connected devices in the order the plugin told them, then every kind without one. The word is the short name
/// of the profile (with the size where the player sets it); of several connected devices that get the same one each
/// carries its own name.
fn device_tiles(devices: &[streamdeck::DeckDevice]) -> Vec<DeviceTile> {
    let connected: Vec<(&'static str, &str)> =
        devices.iter().filter_map(|d| Some((d.base()?, d.name.as_str()))).collect();
    let mut tiles: Vec<DeviceTile> = connected
        .iter()
        .map(|&(base, name)| {
            let alone = connected.iter().filter(|other| other.0 == base).count() == 1;
            let word = if alone { shown(streamdeck::device_label(base)) } else { name.to_string() };
            DeviceTile { base, word, device: Some(name.to_string()) }
        })
        .collect();
    tiles.extend(
        streamdeck::profile_kinds()
            .filter(|(kind, _)| streamdeck::profile_bases(*kind).all(|base| connected.iter().all(|c| c.0 != base)))
            .map(|(_, base)| DeviceTile { base, word: shown(streamdeck::kind_label(base)), device: None }),
    );
    tiles
}

/// A label of a kind of device in the language of the page.
fn shown(label: &str) -> String {
    streamdeck::shown_label(label, versekit_core::language::current())
}

/// What to do while no device of the kind of `base` is there: a virtual deck is created, the phone app is
/// connected, every other device is plugged in.
fn missing_hint(base: &str) -> &'static str {
    match streamdeck::profile_kinds().find(|kind| kind.1 == base).map(|kind| kind.0) {
        Some(11) => "sd_s_virtuell_fehlt_h",
        Some(3) => "sd_s_mobil_fehlt_h",
        _ => "sd_s_geraet_fehlt_h",
    }
}

/// The area „Profil installieren“: a small field for every device, the ones without a connected device dashed and
/// locked. Returns the kind whose field was clicked.
fn profile_fields(ui: &mut Ui, scheme: &Scheme, tiles: &[DeviceTile], copy: bool) -> Option<&'static str> {
    let heading = t("sd_s_profil_installieren");
    let note = t("sd_s_gestrichelt");
    let line = ui.horizontal_wrapped(|line| {
        line.label(heading.as_str());
        line.label(egui::RichText::new(note.as_str()).small().color(crate::color(scheme.sub)));
    });
    crate::highlight::mark(ui, scheme, line.response.rect, &[&heading]);
    let mut clicked = None;
    ui.horizontal_wrapped(|fields| {
        for tile in tiles {
            let reason = match (&tile.device, copy) {
                (_, true) => Some(t("sd_s_kopie")),
                (None, false) => Some(t(missing_hint(tile.base))),
                (Some(_), false) => None,
            };
            let spoken = match &tile.device {
                Some(device) => tf("sd_s_profil_installieren_auf", &[("0", Arg::from(device.as_str()))]),
                None => {
                    let kind = shown(streamdeck::kind_label(tile.base));
                    let name = tf("sd_s_geraet_art", &[("0", Arg::from(kind.as_str()))]);
                    tf("sd_s_geraet_fehlt", &[("0", Arg::from(name.as_str()))])
                }
            };
            let mut button = widgets::Button::new(&tile.word, ButtonKind::Normal, scheme)
                .icon("plug-zap")
                .spoken(&spoken)
                .wrapping()
                .blocked(reason.as_deref());
            if tile.device.is_none() {
                button = button.dashed();
            }
            let response = fields.add(button);
            if response.clicked() && reason.is_none() {
                clicked = Some(tile.base);
            }
            if tile.device.is_some() && reason.is_none() {
                response.on_hover_text(spoken.as_str());
            }
        }
    });
    clicked
}

/// Draws the page.
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut StreamDeckState) {
    state.keep_asking(ui);
    state.keep_counting(ui);
    state.keep_naming_record(ui);
    // Keys are missing: the preview stands open at once (after setting up, after a press on such a key, from the bar).
    state.drop_stale_preview();
    state.open_preview_by_itself();
    state.keep_counting_down(ui);
    // Once the plugin asks, the request to confirm is done: the state row says "Connected".
    if state.opened.is_some() && lock(&state.report).connected {
        state.opened = None;
        state.message = None;
    }
    if let Some(result) = lock(&state.planned).as_ref()
        && state.planning
        && let Err(reason) = result
    {
        state.message = Some((tf("sd_f_fehler", &[("0", Arg::from(reason.as_str()))]), false));
    }
    if let Some((text, ok)) = state.message.clone() {
        let (tone, icon) = if ok { (scheme.accent, "circle-check") } else { (scheme.yellow, "triangle-alert") };
        let shown = widgets::status_box(ui, scheme, tone, icon, &t("hf_streamdeck"), &text);
        if std::mem::take(&mut state.message_in_sight) {
            shown.scroll_to_me(Some(egui::Align::Min));
        }
        ui.add_space(6.0);
    }
    let consent = state.consent();
    if consent != Consent::Missing || !state.consent_declined {
        match consent_box(ui, scheme, consent) {
            Some(true) => state.give_consent(),
            Some(false) => state.consent_declined = true,
            None => {}
        }
        if matches!(consent, Consent::Missing | Consent::Pending) {
            ui.add_space(6.0);
        }
    }
    state.follow_profiles();
    if let Some((note, bound)) = state.old_profiles_note() {
        let (tone, icon) = if bound { (scheme.yellow, "triangle-alert") } else { (scheme.sub, "info") };
        widgets::status_box(ui, scheme, tone, icon, &t("sd_s_alt_titel"), &note);
        let word = t("sd_s_profil_verstanden");
        let button = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("circle-check");
        if ui.add(button).on_hover_text(t("sd_s_profil_verstanden_h")).clicked() {
            state.old_understood = state.old_names();
            if let Some(paths) = &state.paths {
                paths.set_setting(SETTING_PROFILE_NOTE, Value::str(state.old_understood.as_str()));
            }
        }
        ui.add_space(6.0);
    }
    let plugin = t("sd_s_gruppe");
    let fill = t("sd_f_gruppe");
    let plan: Option<(Vec<Item>, Vec<String>)> = lock(&state.planned).as_ref().and_then(|r| r.as_ref().ok()).cloned();
    // The actions the player deleted in the game: a box of their own above the list, so they are not missed, and the
    // switch whether they get a key too.
    let deleted: Vec<String> = plan
        .as_ref()
        .map(|(items, names)| {
            let was_deleted = |o: &Outcome| matches!(o, Outcome::Deleted | Outcome::Refill(_));
            items.iter().zip(names).filter(|(i, _)| was_deleted(&i.outcome)).map(|(_, n)| n.clone()).collect()
        })
        .unwrap_or_default();
    let deleted_rows = if deleted.is_empty() { 0 } else { 2 };
    let mut deleted_switched = None;
    let rows_of_plan: Vec<PlanRow> =
        plan.as_ref().map(|(items, _)| plan_rows(items, state.show_moves, state.show_done)).unwrap_or_default();
    // The buttons first, then the deleted lines, then the list: „Eintragen“ stands in sight however long the list is.
    let plan_rows = plan.as_ref().map_or(0, |_| 1 + deleted_rows + rows_of_plan.len());
    let mut fold_switched = false;
    let mut moves_switched = false;
    let (count_text, check_blocked) = state.count_text();
    let write_blocked = state.write_blocked();
    let record_rows = state.record.as_ref().map_or(0, |r| r.entries.len() + 1);
    let wait_line = state.wait_line(plan.is_some());
    let wait_icon = if state.counting_down() { "clock" } else { "triangle-alert" };
    let wait_rows = usize::from(wait_line.is_some());
    // Own lines in a group the game of this channel no longer reads them from (5.0 moved the doors): one row to move
    // them over.
    let moved = lock(&state.counted).as_ref().map_or(0, |c| c.moved);
    let moved_rows = usize::from(moved > 0 && !state.copy);
    let mut move_home = false;
    let fill_rows = 1 + moved_rows + wait_rows + plan_rows + record_rows;
    let mut switched = None;
    let mut auto_switched = None;
    let mut mode_switched = None;
    let mut set_up = false;
    let mut elgato = false;
    let mut check = false;
    let mut write = false;
    let mut cancel = false;
    let mut undo = false;
    let mut whole = false;
    let hint = lock(&state.report).device_hint.clone();
    let copy = state.copy;
    let mut keys_switched = None;
    let mut auto_profile_switched = None;
    settings::settings_page_capped(
        ui,
        scheme,
        "streamdeck",
        &[(plugin.as_str(), 8), (fill.as_str(), fill_rows)],
        &mut |ui, g, r| {
            match (g, r) {
                (0, 0) => {
                    let name = t("sd_s_an");
                    settings::setting_row(ui, scheme, &name, &t("sd_s_an_h"), false, |row| {
                        let mut on = state.on;
                        let switch = row.add_enabled(!copy, widgets::Toggle::new(&mut on, scheme));
                        let enabled = switch.enabled();
                        switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                        if switch.changed() {
                            switched = Some(on);
                        }
                    });
                }
                (0, 1) => {
                    let name = t("sd_s_seite_auto");
                    settings::setting_row(ui, scheme, &name, &t("sd_s_seite_auto_h"), false, |row| {
                        let mut on = state.auto_page;
                        let switch = row.add_enabled(!copy, widgets::Toggle::new(&mut on, scheme));
                        let enabled = switch.enabled();
                        switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                        if switch.changed() {
                            auto_switched = Some(on);
                        }
                    });
                }
                (0, 2) => {
                    // The state stands in the row itself, not only behind the symbol `info`.
                    let status = state.status_text();
                    settings::setting_row(ui, scheme, &t("sd_s_status"), "", false, |row| {
                        row.add(egui::Label::new(status.as_str()).wrap());
                    });
                }
                (0, 3) => {
                    settings::setting_row(ui, scheme, &t("sd_s_einrichten"), &t("sd_s_einrichten_h"), false, |row| {
                        let word = t("sd_s_einrichten_knopf");
                        let reason = t("sd_s_kopie");
                        let button = widgets::Button::new(&word, ButtonKind::Strong, scheme)
                            .icon("plug-zap")
                            .blocked(copy.then_some(reason.as_str()));
                        set_up = row.add(button).clicked() && !copy;
                    });
                    let devices = lock(&state.report).devices.clone();
                    if let Some(base) = profile_fields(ui, scheme, &device_tiles(&devices), copy) {
                        state.open_profiles(&[base]);
                    }
                }
                (0, 4) => {
                    let name = t("sd_s_tasten_anzeigen");
                    settings::setting_row(ui, scheme, &name, &t("sd_s_tasten_anzeigen_h"), false, |row| {
                        let mut on = state.keys_shown;
                        let switch = row.add_enabled(!copy, widgets::Toggle::new(&mut on, scheme));
                        let enabled = switch.enabled();
                        switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                        if switch.changed() {
                            keys_switched = Some(on);
                        }
                    });
                }
                (0, 5) => {
                    let name = t("sd_s_seite_modus");
                    settings::setting_row(ui, scheme, &name, &t("sd_s_seite_modus_h"), false, |row| {
                        let mut on = state.auto_mode;
                        let switch = row.add_enabled(!copy && state.auto_page, widgets::Toggle::new(&mut on, scheme));
                        let enabled = switch.enabled();
                        switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                        if switch.changed() {
                            mode_switched = Some(on);
                        }
                    });
                }
                (0, 6) => {
                    let name = t("sd_s_auto_profil");
                    settings::setting_row(ui, scheme, &name, &t("sd_s_auto_profil_h"), false, |row| {
                        let mut on = state.auto_profile;
                        let switch = row.add_enabled(!copy, widgets::Toggle::new(&mut on, scheme));
                        let enabled = switch.enabled();
                        switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                        if switch.changed() {
                            auto_profile_switched = Some(on);
                        }
                    });
                }
                (0, _) => {
                    let text = hint.as_ref().map_or_else(
                        || t("sd_s_elgato_h"),
                        |device| tf("sd_geraet_kein_profil", &[("0", Arg::from(device.as_str()))]),
                    );
                    settings::setting_row(ui, scheme, &t("sd_s_programm"), &text, false, |row| {
                        let word = t("sd_s_elgato");
                        let button = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("external-link");
                        elgato = row.add(button).clicked();
                    });
                }
                (_, 0) => {
                    settings::setting_row(ui, scheme, &t("sd_f_pruefen"), &count_text, false, |row| {
                        let word = t("sd_f_pruefen_knopf");
                        let blocked = check_blocked.as_deref();
                        let button =
                            widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("keyboard").blocked(blocked);
                        check = row.add(button).clicked() && blocked.is_none();
                    });
                }
                (_, r) => {
                    if moved_rows == 1 && r == 1 {
                        let help = tf("sd_f_alte_gruppe_h", &[("0", Arg::from(moved))]);
                        settings::setting_row(ui, scheme, &t("sd_f_alte_gruppe"), &help, false, |row| {
                            let word = t("sd_f_umziehen_knopf");
                            let blocked = write_blocked.as_deref();
                            let button = widgets::Button::new(&word, ButtonKind::Normal, scheme)
                                .icon("arrow-left-right")
                                .blocked(blocked);
                            move_home = row.add(button).clicked() && blocked.is_none();
                        });
                        return;
                    }
                    if let Some(wait) = &wait_line
                        && r == 1 + moved_rows
                    {
                        widgets::status_box(ui, scheme, scheme.yellow, wait_icon, &t("sd_f_gesperrt"), wait);
                        return;
                    }
                    let r = r - 1 - moved_rows - wait_rows;
                    if let Some((items, names)) = &plan {
                        if r == 0 {
                            let adds = streamdeck_fill::confirm(items, &state.confirmed).iter().any(|i| {
                                matches!(
                                    i.outcome,
                                    Outcome::Add(_)
                                        | Outcome::Move { .. }
                                        | Outcome::Relocate { .. }
                                        | Outcome::Restore { .. }
                                        | Outcome::Refill(_)
                                )
                            });
                            let none = t("sd_f_nichts_frei");
                            let reason = if adds { write_blocked.as_deref() } else { Some(none.as_str()) };
                            ui.horizontal(|row| {
                                let (yes, no) = (t("sd_f_eintragen"), t("sd_f_abbrechen"));
                                let go = widgets::Button::new(&yes, ButtonKind::Strong, scheme)
                                    .icon("check")
                                    .blocked(reason);
                                write = row.add(go).clicked() && reason.is_none();
                                cancel = row.add(widgets::Button::new(&no, ButtonKind::Normal, scheme)).clicked();
                            });
                            return;
                        }
                        let r = r - 1;
                        if r == 0 && deleted_rows > 0 {
                            let head = tf("sd_f_geloescht_kopf", &[("0", Arg::from(deleted.len()))]);
                            let which = if state.add_deleted { "sd_f_geloescht_mit" } else { "sd_f_geloescht_zeile" };
                            let line = format!(
                                "{} {}",
                                t("sd_f_geloescht_satz"),
                                tf(which, &[("0", Arg::from(deleted.join(", ").as_str()))])
                            );
                            widgets::status_box(ui, scheme, scheme.yellow, "triangle-alert", &head, &line);
                            return;
                        }
                        if r == 1 && deleted_rows > 1 {
                            let name = t("sd_f_auch_geloeschte");
                            settings::setting_row(ui, scheme, &name, &t("sd_f_auch_geloeschte_h"), false, |row| {
                                let mut on = state.add_deleted;
                                let switch = row.add(widgets::Toggle::new(&mut on, scheme));
                                let enabled = switch.enabled();
                                switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                                if switch.changed() {
                                    deleted_switched = Some(on);
                                }
                            });
                            return;
                        }
                        let r = r - deleted_rows;
                        match rows_of_plan.get(r) {
                            Some(PlanRow::Item(i)) => {
                                if matches!(items[*i].outcome, Outcome::Suggest { .. }) {
                                    // A key the deck cannot press: a suggestion, never ticked beforehand.
                                    let action = items[*i].action.clone();
                                    let mut on = state.confirmed.contains(&action);
                                    ui.horizontal_wrapped(|row| {
                                        let name = t("sd_f_vorschlag_haken");
                                        let switch = row.add(widgets::Toggle::new(&mut on, scheme));
                                        let enabled = switch.enabled();
                                        let label = format!("{name}: {}", names[*i]);
                                        switch
                                            .widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &label));
                                        row.label(plan_line(&items[*i], &names[*i]));
                                        if switch.changed() {
                                            if on {
                                                state.confirmed.insert(action.clone());
                                            } else {
                                                state.confirmed.remove(&action);
                                            }
                                        }
                                    });
                                    return;
                                }
                                ui.label(plan_line(&items[*i], &names[*i]));
                                return;
                            }
                            Some(PlanRow::Moves(_)) => {
                                ui.horizontal_wrapped(|row| {
                                    row.label(moves_head(items));
                                    let (word, icon) = if state.show_moves {
                                        (t("sd_f_ausblenden"), "chevron-up")
                                    } else {
                                        (t("sd_f_anzeigen"), "chevron-down")
                                    };
                                    moves_switched = row
                                        .add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon(icon))
                                        .clicked();
                                });
                                return;
                            }
                            Some(PlanRow::Done(count)) => {
                                let text = if *count == 1 {
                                    t("sd_f_haben_taste_1")
                                } else {
                                    tf("sd_f_haben_taste", &[("0", Arg::from(*count))])
                                };
                                ui.horizontal(|row| {
                                    row.label(text);
                                    let (word, icon) = if state.show_done {
                                        (t("sd_f_ausblenden"), "chevron-up")
                                    } else {
                                        (t("sd_f_anzeigen"), "chevron-down")
                                    };
                                    fold_switched = row
                                        .add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon(icon))
                                        .clicked();
                                });
                                return;
                            }
                            None => {}
                        }
                    }
                    let r = r - plan_rows;
                    if let Some(record) = &state.record {
                        if r < record.entries.len() {
                            let (_, _, key) = &record.entries[r];
                            let shown = versekit_core::controls::input_readable(
                                key,
                                Some(versekit_core::joysticks::Kind::Keyboard),
                            );
                            let actions: Vec<String> =
                                record.entries.iter().map(|(action, _, _)| action.clone()).collect();
                            let name = record_line_name(lock(&state.record_named).as_ref(), &actions, r);
                            ui.label(format!("{name}: {shown}"));
                        } else {
                            ui.horizontal(|row| {
                                let (back_word, all_word) = (t("sd_f_rueckgaengig"), t("sd_f_ganz"));
                                let reason = write_blocked.as_deref();
                                let back = widgets::Button::new(&back_word, ButtonKind::Normal, scheme)
                                    .icon("undo-2")
                                    .blocked(reason);
                                undo = row.add(back).clicked() && reason.is_none();
                                let all = widgets::Button::new(&all_word, ButtonKind::Danger, scheme).blocked(reason);
                                whole = row.add(all).on_hover_text(t("sd_f_ganz_h")).clicked() && reason.is_none();
                            });
                        }
                    }
                }
            }
        },
    );
    if let Some(on) = switched {
        state.set_on(on);
    }
    if let Some(on) = keys_switched {
        state.set_keys_shown(on);
    }
    if let Some(on) = auto_profile_switched {
        state.set_auto_profile(on);
    }
    if fold_switched {
        state.show_done = !state.show_done;
    }
    if moves_switched {
        state.show_moves = !state.show_moves;
    }
    // The plan and the count are worked out again with the new choice.
    if let Some(on) = deleted_switched {
        state.add_deleted = on;
        state.counted_at = None;
        state.start_plan(ui);
    }
    if let Some(on) = auto_switched {
        state.set_auto_page(on);
    }
    if let Some(on) = mode_switched {
        state.set_auto_mode(on);
    }
    if set_up {
        state.set_up(&[]);
    }
    if elgato {
        versekit_core::browser::open_in_browser(streamdeck::ELGATO_URL);
    }
    if check {
        state.message = None;
        state.start_plan(ui);
    }
    if write && let Some((items, _)) = &plan {
        state.write_plan(&streamdeck_fill::confirm(items, &state.confirmed));
        state.confirmed.clear();
        state.message_in_sight = true;
    }
    if cancel {
        state.close_preview();
    }
    if undo {
        state.undo(false);
        state.message_in_sight = true;
    }
    if whole {
        state.undo(true);
        state.message_in_sight = true;
    }
    if move_home {
        state.move_home();
        state.message_in_sight = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The error log gets a sentence for each reason, never the name of a variant, and only on a change of kind.
    #[test]
    fn the_reason_goes_to_the_error_log_as_a_sentence() {
        use versekit_core::game_start::NotQuiet;
        let reasons = [
            Some(NotQuiet::Process),
            Some(NotQuiet::LogFresh { age: 30.0, listed: true }),
            None,
            Some(NotQuiet::LogFresh { age: 30.0, listed: false }),
            Some(NotQuiet::Unknown),
        ];
        let ((), noted) = versekit_core::errors::captured(|| {
            let mut last = None;
            for reason in &reasons {
                note_not_quiet(&mut last, reason.as_ref());
                note_not_quiet(&mut last, reason.as_ref());
            }
        });
        let texts: Vec<&str> = noted.iter().map(|n| n.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Keys not written: Star Citizen is running",
                "Keys not written: Star Citizen ended a moment ago and its Game.log is still fresh",
                "Keys not written: Star Citizen still counted as running a moment ago",
                "Keys not written: a Game.log was written lately and the process list cannot be read",
                "Keys not written: it cannot be told whether Star Citizen is running",
            ]
        );
        assert!(noted.iter().all(|n| n.note && n.label == "streamdeck.eintragen_gesperrt"));
    }

    /// A log that grows older stays the same reason: only a new kind of reason goes to the error log.
    #[test]
    fn the_lock_is_noted_once_per_kind_of_reason_not_per_age_of_the_log() {
        use versekit_core::game_start::NotQuiet;
        let mut last = None;
        let fresh = |age| NotQuiet::LogFresh { age, listed: true };
        assert!(reason_changed(&mut last, Some(&fresh(130.4))), "the first reason is noted");
        assert!(!reason_changed(&mut last, Some(&fresh(132.5))), "older log, same kind");
        assert!(!reason_changed(&mut last, Some(&fresh(140.8))));
        assert!(reason_changed(&mut last, Some(&NotQuiet::Process)), "the game came back");
        assert!(!reason_changed(&mut last, Some(&NotQuiet::Process)));
        assert!(reason_changed(&mut last, None), "quiet again");
        assert!(!reason_changed(&mut last, None));
    }

    #[test]
    fn what_needs_something_comes_first_and_the_keys_already_bound_fold_under_one_line() {
        let item = |action: &str, outcome: Outcome| Item { action: action.into(), group: "g".into(), outcome };
        let items = [
            item("a", Outcome::HasKey),
            item("b", Outcome::Add("ralt+b".into())),
            item("c", Outcome::HasKey),
            item("d", Outcome::NotSendable("mouse4".into())),
            item("e", Outcome::Deleted),
            item("f", Outcome::NoFreeKey),
        ];
        let folded = plan_rows(&items, false, false);
        assert_eq!(folded, [PlanRow::Item(1), PlanRow::Item(3), PlanRow::Item(4), PlanRow::Item(5), PlanRow::Done(2)]);
        let open = plan_rows(&items, false, true);
        assert_eq!(&open[5..], [PlanRow::Item(0), PlanRow::Item(2)], "unfolded: below the line");
        let all_bound = [item("a", Outcome::HasKey)];
        assert_eq!(plan_rows(&all_bound, false, false), [PlanRow::Done(1)]);
        assert_eq!(plan_rows(&items[1..2], false, false), [PlanRow::Item(0)], "nothing bound already: no line");
        // The keys that move fold under one line at the top.
        let relocate = Outcome::Relocate {
            from: "lctrl+lshift+l".into(),
            key: "rctrl+a".into(),
            alone: Some("Boost".into()),
            factory: false,
            on_mouse: false,
        };
        let restore = Outcome::Restore { from: "lshift+r".into(), factory: "lalt+1".into(), on_mouse: false };
        let moving = [item("m", relocate), item("n", Outcome::Add("rctrl+b".into())), item("o", restore)];
        assert_eq!(plan_rows(&moving, false, false), [PlanRow::Moves(2), PlanRow::Item(1)]);
        assert_eq!(
            plan_rows(&moving, true, false),
            [PlanRow::Moves(2), PlanRow::Item(0), PlanRow::Item(2), PlanRow::Item(1)]
        );
        let head = moves_head(&moving);
        assert!(head.contains('2') && head.contains("Boost"), "{head}");
        assert_eq!(t_in_de("sd_f_haben_taste_1"), "1 Aktion hat schon eine Taste.");
    }

    #[test]
    fn an_installed_plugin_without_a_profile_file_is_not_complete() {
        let root = versekit_core::testdir::fresh("deck-plugin-damaged");
        let text = root.to_string_lossy().into_owned();
        let env: [(&str, &str); 3] = [("HOME", &text), ("USERPROFILE", &text), ("APPDATA", &text)];
        let host =
            versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &env, &text).with_drives(&[]);
        let folder = streamdeck::installed_profiles_folder(&host).expect("folder");
        std::fs::create_dir_all(&folder).expect("folder");
        let base = streamdeck::PROFILE_DEVICES[0].1;
        let state = StreamDeckState { paths: Some(Paths::new(host)), ..StreamDeckState::default() };
        assert!(state.profiles_complete(&[]), "no deck, nothing needed");
        assert!(!state.profiles_complete(&[base]), "the profile file is missing");
        let lang = versekit_core::language::current();
        let name = streamdeck::shipped_profile(base, lang, streamdeck::PROFILE_EDITION);
        std::fs::write(folder.join(format!("{name}.streamDeckProfile")), b"x").expect("file");
        assert!(state.profiles_complete(&[base]), "the file is there in {lang:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    fn t_in_de(key: &str) -> String {
        versekit_core::language::t_in(versekit_core::language::Lang::De, key)
    }

    #[test]
    fn with_a_long_plan_the_button_to_put_in_stands_in_sight_and_the_moves_are_folded() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable as _;
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let items: Vec<Item> = (0..60)
            .map(|n| Item {
                action: format!("v_{n}"),
                group: "g".into(),
                outcome: Outcome::Relocate {
                    from: format!("lctrl+lshift+{}", (b'a' + (n % 26) as u8) as char),
                    key: format!("rctrl+{}", (b'a' + (n % 26) as u8) as char),
                    alone: Some("Boost".into()),
                    factory: false,
                    on_mouse: false,
                },
            })
            .collect();
        let names: Vec<String> = (0..60).map(|n| format!("Aktion {n}")).collect();
        let state =
            StreamDeckState { planned: Arc::new(Mutex::new(Some(Ok((items, names))))), ..StreamDeckState::default() };
        let height = 700.0;
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1000.0, height))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, state: &mut StreamDeckState| {
                    egui::ScrollArea::vertical().show(ui, |ui| show_page(ui, versekit_core::theme::current(), state));
                },
                state,
            );
        harness.run_steps(3);
        let word = t("sd_f_eintragen");
        let rect = harness.get_by_label(&word).rect();
        assert!(rect.max.y <= height, "„Eintragen“ in sight without scrolling: {rect:?}");
        assert!(harness.query_by_label_contains("Aktion 59").is_none(), "the moves are folded");
        assert!(harness.query_by_label_contains("60 Tasten ziehen").is_some(), "the head says how many move");
        harness.get_by_label(&t("sd_f_anzeigen")).click();
        harness.run_steps(3);
        assert!(harness.query_by_label_contains("Aktion 59").is_some(), "shown after „Anzeigen“");
        let rect = harness.get_by_label(&word).rect();
        assert!(rect.max.y <= height, "„Eintragen“ stays in sight with the whole list open: {rect:?}");
    }

    #[test]
    fn the_consent_is_asked_for_written_on_a_yes_and_left_alone_on_a_no() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable as _;
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        for yes in [false, true] {
            let home =
                std::env::temp_dir().join(format!("versekit-sd-freigabe-{yes}-{}", versekit_core::testdir::run_tag()));
            let _ = std::fs::remove_dir_all(&home);
            let game = home.join("StarCitizen").join("LIVE");
            std::fs::create_dir_all(&game).expect("folder");
            std::fs::write(game.join("build_manifest.id"), "{\"Data\": {\"Branch\": \"sc-alpha-5.0.0\"}}")
                .expect("manifest");
            // A log written long ago: the folder counts as the game and the game as closed.
            std::fs::write(game.join("Game.log"), "x").expect("log");
            let long_ago = std::time::SystemTime::now() - Duration::from_secs(7200);
            let log = std::fs::File::options().write(true).open(game.join("Game.log"));
            log.and_then(|file| file.set_modified(long_ago)).expect("age");
            let text = home.to_string_lossy().replace('\\', "/");
            let folder = game.to_string_lossy().replace('\\', "/");
            let host = versekit_core::paths::Host::new(
                versekit_core::pypath::Flavor::Posix,
                &[
                    (versekit_core::envvars::ENV_HOME, text.as_str()),
                    (versekit_core::game_start::ENV_NO_PROCESS, "1"),
                    (versekit_core::paths::ENV_INSTALL_DIR, folder.as_str()),
                ],
                &text,
            );
            let paths = Paths::new(host);
            paths.set_setting(SETTING_ON, Value::Bool(true));
            let mut harness = Harness::builder()
                .with_size(egui::vec2(1000.0, 700.0))
                .with_context_setup(crate::install)
                .with_accessibility_check(false)
                .allow_missing_glyphs()
                .build_ui_state(
                    |ui, state: &mut StreamDeckState| {
                        egui::ScrollArea::vertical()
                            .show(ui, |ui| show_page(ui, versekit_core::theme::current(), state));
                    },
                    StreamDeckState::with_paths(&paths, false),
                );
            harness.run_steps(3);
            harness.get_by_label(&t(if yes { "sd_fg_ja" } else { "sd_fg_nein" })).click();
            harness.run_steps(3);
            let cfg = std::fs::read_to_string(game.join("user.cfg")).unwrap_or_default();
            if yes {
                assert!(cfg.contains("server.game.telemetry.trigger.actions.enabled = 1"), "{cfg}");
                assert!(cfg.contains("server.game.telemetry.enabled = 1"), "{cfg}");
                assert!(harness.query_by_label_contains(&t("sd_fg_geschrieben")).is_some(), "said so");
            } else {
                assert!(cfg.is_empty(), "nothing written after a no: {cfg}");
                assert!(harness.query_by_label_contains(&t("sd_fg_frage")).is_none(), "not asked again");
            }
            let _ = std::fs::remove_dir_all(home);
        }
        versekit_core::language::set_thread_language(versekit_core::language::Choice::Auto);
    }

    #[test]
    fn the_switch_at_the_game_start_is_on_at_first_and_kept_in_the_settings() {
        let home = std::env::temp_dir().join(format!("versekit-sd-auto-profil-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&home).expect("folder");
        let text = home.to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, text.as_str())],
            &text,
        );
        let paths = Paths::new(host);
        let mut state = StreamDeckState::with_paths(&paths, false);
        assert!(state.auto_profile, "on unless the player switches it off");
        state.set_auto_profile(false);
        assert!(!paths.setting_bool(streamdeck::SETTING_AUTO_PROFILE, true), "kept");
        assert!(!StreamDeckState::with_paths(&paths, false).auto_profile, "read again on the next opening");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn the_switch_to_show_the_keys_is_off_at_first_and_kept_in_the_settings() {
        let home =
            std::env::temp_dir().join(format!("versekit-sd-tasten-anzeigen-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&home).expect("folder");
        let text = home.to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, text.as_str())],
            &text,
        );
        let paths = Paths::new(host);
        let mut state = StreamDeckState::with_paths(&paths, false);
        assert!(!state.keys_shown, "off unless the player switches it on");
        state.set_keys_shown(true);
        assert!(paths.setting_bool(streamdeck::SETTING_KEYS_SHOWN, false), "kept for the interface");
        assert!(StreamDeckState::with_paths(&paths, false).keys_shown, "read again on the next opening");
        assert_eq!(t_in_de("sd_s_tasten_anzeigen"), "Tasten anzeigen");
        assert!(!versekit_core::language::t_in(versekit_core::language::Lang::En, "sd_s_tasten_anzeigen_h").is_empty());
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn the_state_stands_in_its_row_and_a_message_after_putting_in_comes_into_sight() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable as _;
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let items: Vec<Item> = (0..60)
            .map(|n| Item { action: format!("v_{n}"), group: "g".into(), outcome: Outcome::Add(format!("rctrl+{n}")) })
            .collect();
        let names: Vec<String> = (0..60).map(|n| format!("Aktion {n}")).collect();
        let report = Report { reachable: true, connected: true, ..Report::default() };
        let state = StreamDeckState {
            on: true,
            report: Arc::new(Mutex::new(report)),
            planned: Arc::new(Mutex::new(Some(Ok((items, names))))),
            show_done: true,
            ..StreamDeckState::default()
        };
        let height = 500.0;
        // The first pictures stand scrolled to the end of the page, where the list ends.
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1000.0, height))
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, (state, frames): &mut (StreamDeckState, u32)| {
                    let mut area = egui::ScrollArea::vertical();
                    if *frames < 3 {
                        area = area.vertical_scroll_offset(100_000.0);
                    }
                    *frames += 1;
                    area.show(ui, |ui| show_page(ui, versekit_core::theme::current(), state));
                },
                (state, 0),
            );
        harness.run_steps(3);
        assert!(
            harness.query_by_label(&t("sd_s_verbunden")).is_some(),
            "the state is written in the row, not only on hover"
        );
        assert!(
            harness.query_by_label_contains("Aktion 59").is_some_and(|n| n.rect().max.y <= height),
            "scrolled down"
        );
        let done = tf("sd_f_fertig", &[("0", Arg::from(60usize))]);
        {
            let (state, _) = harness.state_mut();
            state.message = Some((done.clone(), true));
            state.message_in_sight = true;
        }
        harness.run_steps(4);
        let shown = harness.get_by_label_contains(&done).rect();
        assert!(shown.min.y >= 0.0 && shown.max.y <= height, "the message is in sight: {shown:?}");
        assert!(!harness.state().0.message_in_sight, "once");
    }

    #[test]
    fn the_bar_says_one_key_in_the_singular_and_more_in_the_plural() {
        use versekit_core::language::Lang;
        assert_eq!(missing_text(Lang::De, 1, false, None), "1 Stream-Deck-Taste ist im Spiel nicht belegt.");
        assert_eq!(missing_text(Lang::De, 3, false, None), "3 Stream-Deck-Tasten sind im Spiel nicht belegt.");
        assert_eq!(missing_text(Lang::En, 1, false, None), "1 Stream Deck key has no binding in the game.");
        assert_eq!(missing_text(Lang::En, 2, false, None), "2 Stream Deck keys have no binding in the game.");
        assert!(
            missing_text(Lang::De, 1, true, None)
                .ends_with(&versekit_core::language::t_in(Lang::De, "sd_leiste_spiel"))
        );
    }

    /// The bar that asks for the permission, in both languages: the picture of the guide. With `VERSEKIT_PICTURES` set
    /// the pictures are kept in that folder.
    #[test]
    fn the_bar_of_the_permission_is_the_picture_of_the_guide() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::language::Choice;
        let _guard = crate::language_lock();
        let scheme = dark_and_light()[0];
        for (language, name) in [(Choice::De, "freigabe.png"), (Choice::En, "freigabe-en.png")] {
            versekit_core::language::set_thread_language(language);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let mut bar = egui::Rect::NOTHING;
            let image = frame(&ctx, scheme, egui::vec2(640.0, 60.0), 1.0, |ui| {
                let (message, now, later) = (t("sd_fg_leiste"), t("sd_fg_ja"), t("hf_update_spaeter"));
                let texts = settings::UpdateTexts {
                    message: &message,
                    update: &now,
                    news: &later,
                    update_blocked: None,
                    urgent: false,
                };
                bar = ui.scope(|ui| settings::keys_bar(ui, scheme, &texts)).response.rect;
            });
            // One line with the text and both buttons; the picture ends where the bar ends.
            assert!(bar.height() > 0.0 && bar.height() < 48.0 && bar.max.x <= 640.0, "{name}: one line, {bar:?}");
            let (wide, high) = (bar.max.x.ceil() as u32, bar.max.y.ceil() as u32);
            let image = image::imageops::crop_imm(&image, 0, 0, wide, high).to_image();
            let first = image.get_pixel(0, 0);
            assert!(image.pixels().any(|p| p != first), "{name}: the bar is drawn");
            if let Some(path) = keep(&image, name) {
                eprintln!("picture: {}", path.display());
            }
        }
    }

    /// The bar about the new profile shows while a device has only an older one, in both languages at a narrow
    /// width; „Später“ puts it away. The state is on a copy of the data, so nothing is read or opened.
    #[test]
    fn the_bar_about_the_new_profile_shows_and_can_be_put_away() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::language::Choice;
        let _guard = crate::language_lock();
        let scheme = dark_and_light()[0];
        let folder = versekit_core::testdir::Dir::new("sd-profilleiste");
        let text = folder.path().to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, text.as_str())],
            &text,
        );
        let mut state = StreamDeckState::with_paths(&Paths::new(host), true);
        for (language, name) in [(Choice::De, "neues-profil.png"), (Choice::En, "neues-profil-en.png")] {
            versekit_core::language::set_thread_language(language);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let empty = frame(&ctx, scheme, egui::vec2(381.0, 60.0), 2.0, |ui| profile_bar(ui, scheme, &mut state));
            state.outdated = vec!["VerseKit-StreamDeck-XL"];
            let image = frame(&ctx, scheme, egui::vec2(381.0, 60.0), 2.0, |ui| profile_bar(ui, scheme, &mut state));
            assert!(empty.pixels().zip(image.pixels()).any(|(a, b)| a != b), "{name}: the bar is drawn");
            if let Some(path) = keep(&image, name) {
                eprintln!("picture: {}", path.display());
            }
            state.profile_later = true;
            let put_away = frame(&ctx, scheme, egui::vec2(381.0, 60.0), 2.0, |ui| profile_bar(ui, scheme, &mut state));
            assert!(put_away.pixels().eq(empty.pixels()), "{name}: put away");
            state.profile_later = false;
            state.outdated.clear();
        }
    }

    #[test]
    fn hints_alone_bring_no_bar() {
        let item = |outcome| Item { action: "a".into(), group: "g".into(), outcome };
        let mut items: Vec<Item> = (0..5).map(|_| item(Outcome::Unreachable("ralt+p".into()))).collect();
        items.push(item(Outcome::HasKey));
        items.push(item(Outcome::Kept("lshift+r".into())));
        items.push(item(Outcome::Deleted));
        items.push(item(Outcome::Suggest {
            from: "ralt+o".into(),
            key: "rctrl+a".into(),
            alone: None,
            factory: true,
            on_mouse: false,
        }));
        assert_eq!(bar_count(&items), (0, false), "nothing VerseKit may put in: no bar");
        items.push(item(Outcome::Add("rctrl+b".into())));
        assert_eq!(bar_count(&items), (1, false));
    }

    #[test]
    fn a_plan_line_names_the_action_and_what_happens() {
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let add = Item { action: "v_eject".into(), group: "g".into(), outcome: Outcome::Add("ralt+b".into()) };
        assert!(plan_line(&add, "Aussteigen").starts_with("Aussteigen: "));
        let kept = Item { action: "v_x".into(), group: "g".into(), outcome: Outcome::Deleted };
        assert_eq!(plan_line(&kept, "X"), format!("X: {}", t("sd_f_geloescht")));
        let filled = Item { action: "v_x".into(), group: "g".into(), outcome: Outcome::Refill("lalt+lshift+b".into()) };
        let key =
            versekit_core::controls::input_readable("lalt+lshift+b", Some(versekit_core::joysticks::Kind::Keyboard));
        assert_eq!(plan_line(&filled, "X"), format!("X: {}", tf("sd_f_wieder", &[("0", Arg::from(key))])));
        // Deleted lines stay empty unless the player ticks it.
        assert!(!StreamDeckState::default().add_deleted);
        let mouse = Item { action: "v_m".into(), group: "g".into(), outcome: Outcome::NotSendable("mouse4".into()) };
        let line = plan_line(&mouse, "Master-Modus");
        let button = versekit_core::controls::input_readable("mouse4", Some(versekit_core::joysticks::Kind::Keyboard));
        assert!(line.starts_with("Master-Modus: ") && line.contains(&button), "{line}");
        // Before the click the page says what moves: the mouse button stays, a key comes.
        let moved = Item {
            action: "v_m".into(),
            group: "g".into(),
            outcome: Outcome::Move { mouse: "mouse4".into(), key: "ralt+b".into() },
        };
        let line = plan_line(&moved, "Master-Modus");
        let key = versekit_core::controls::input_readable("ralt+b", Some(versekit_core::joysticks::Kind::Keyboard));
        assert_eq!(
            line,
            format!("Master-Modus: {}", tf("sd_f_verschieben", &[("0", Arg::from(button)), ("1", Arg::from(key))]))
        );
        // A key with Alt Gr moves, and the line says why, with what the key alone does.
        let moved = Item {
            action: "zoom_in".into(),
            group: "player".into(),
            outcome: Outcome::Relocate {
                from: "ralt+p".into(),
                key: "rctrl+b".into(),
                alone: Some("Energie Waffen".into()),
                factory: false,
                on_mouse: false,
            },
        };
        let line = plan_line(&moved, "Zoom");
        let kind = Some(versekit_core::joysticks::Kind::Keyboard);
        let readable = |i: &str| versekit_core::controls::input_readable(i, kind);
        assert!(
            line.starts_with("Zoom: ") && line.contains(&readable("ralt+p")) && line.contains(&readable("rctrl+b")),
            "{line}"
        );
        assert!(line.contains("Energie Waffen") && line.contains("Haken"), "{line}");
        let without = Item {
            outcome: Outcome::Relocate {
                from: "ralt+q".into(),
                key: "rctrl+c".into(),
                alone: None,
                factory: true,
                on_mouse: false,
            },
            ..moved.clone()
        };
        assert!(!plan_line(&without, "Quantum").contains(": :"), "no empty name at the end");
        // A suggestion reads the same as the key it would write, and says that it needs the tick of the player.
        let suggested = Item {
            outcome: Outcome::Suggest {
                from: "ralt+p".into(),
                key: "rctrl+a".into(),
                alone: Some("Nachbrenner".into()),
                factory: false,
                on_mouse: false,
            },
            ..moved.clone()
        };
        let line = plan_line(&suggested, "Waffenmodus");
        let args = [
            ("0", Arg::from(readable("ralt+p"))),
            ("1", Arg::from(readable("rctrl+a"))),
            ("2", Arg::from("Nachbrenner")),
        ];
        assert_eq!(line, format!("Waffenmodus: {}", tf("sd_f_vorschlag_mit", &args)));
        // Back to the factory key: the line says the own key goes and the factory key counts again.
        let back = Item {
            outcome: Outcome::Restore { from: "lctrl+lshift+d".into(), factory: "t".into(), on_mouse: false },
            ..moved
        };
        let line = plan_line(&back, "Ziele");
        assert!(line.contains(&readable("lctrl+lshift+d")) && line.contains(&readable("t")), "{line}");
        assert_eq!(t_in_de("sd_f_werk").matches('{').count(), 3);
    }

    #[test]
    fn an_older_plugin_is_said_in_the_state_with_both_versions() {
        let report = Report {
            reachable: true,
            connected: true,
            plugin_version: Some("5.7.0.100".into()),
            shipped_version: Some("5.7.1.200".into()),
            ..Report::default()
        };
        let state =
            StreamDeckState { on: true, report: Arc::new(Mutex::new(report.clone())), ..StreamDeckState::default() };
        let text = state.status_text();
        let old = tf("sd_s_veraltet", &[("0", Arg::from("5.7.0.100")), ("1", Arg::from("5.7.1.200"))]);
        assert!(text.contains(&old), "{text}");
        // The same version, or no plugin file beside VerseKit: nothing said.
        for (installed, shipped) in [(Some("5.7.1.200"), Some("5.7.1.200")), (Some("5.7.0.100"), None)] {
            let same = Report {
                plugin_version: installed.map(String::from),
                shipped_version: shipped.map(String::from),
                ..report.clone()
            };
            let state = StreamDeckState { on: true, report: Arc::new(Mutex::new(same)), ..StreamDeckState::default() };
            assert!(!state.status_text().contains(&old), "{installed:?} {shipped:?}");
        }
    }

    #[test]
    fn a_game_ended_lately_says_when_the_keys_can_go_in_instead_of_asking_to_close_it() {
        use versekit_core::game_start::NotQuiet;
        let ended = |age: f64| NotQuiet::LogFresh { age, listed: true };
        assert_eq!(not_quiet_text(None), t("sd_f_spiel_laeuft"));
        // Gone from the process list: the 30 s of the foot bar count down in seconds, never as a minute.
        assert_eq!(not_quiet_text(Some(&ended(5.0))), tf("sd_f_spiel_beendet_uhr", &[("0", Arg::from("0:25"))]));
        assert_eq!(not_quiet_text(Some(&ended(29.5))), tf("sd_f_spiel_beendet_uhr", &[("0", Arg::from("0:01"))]));
        // Each reason says itself: the process, a fresh log without the process list, nothing to go by.
        let texts = [
            not_quiet_text(Some(&NotQuiet::Process)),
            not_quiet_text(Some(&NotQuiet::LogFresh { age: 70.0, listed: false })),
            not_quiet_text(Some(&NotQuiet::Unknown)),
            not_quiet_text(Some(&ended(10.0))),
        ];
        for (i, a) in texts.iter().enumerate() {
            assert!(!texts[i + 1..].contains(a) && *a != t("sd_f_spiel_laeuft"), "{a}");
        }
        assert!(texts[1].contains("70") && texts[1].contains('4'), "{}", texts[1]);
        // The reason the count found is what the button says.
        let state = counted_state(&[Outcome::Add("lalt+lshift+b".into())], false, "s");
        lock(&state.report).in_use = vec!["v_0".into()];
        if let Some(counted) = lock(&state.counted).as_mut() {
            counted.quiet = Err(texts[0].clone());
        }
        assert_eq!(state.write_blocked(), Some(texts[0].clone()));
        assert_eq!(state.count_text().1, Some(texts[0].clone()));
    }

    /// A state with the interface on and a counted plan of these outcomes, the game quiet or running.
    fn counted_state(outcomes: &[Outcome], quiet: bool, stamp: &str) -> StreamDeckState {
        let items: Vec<Item> = outcomes
            .iter()
            .enumerate()
            .map(|(n, outcome)| Item { action: format!("v_{n}"), group: "g".into(), outcome: outcome.clone() })
            .collect();
        let names = items.iter().map(|i| i.action.clone()).collect();
        let counted = Counted {
            key: (vec!["v_0".into()], false, stamp.into()),
            items: Ok((items, names)),
            quiet: if quiet { Ok(()) } else { Err("läuft".into()) },
            quiet_at: None,
            moved: 0,
        };
        StreamDeckState { on: true, counted: Arc::new(Mutex::new(Some(counted))), ..StreamDeckState::default() }
    }

    #[test]
    fn missing_keys_are_counted_for_the_bar_with_the_game_running_or_not() {
        let missing = [Outcome::Add("ralt+a".into()), Outcome::Deleted, Outcome::HasKey, Outcome::NoFreeKey];
        assert_eq!(
            counted_state(&missing, true, "1").missing(),
            Some((1, false)),
            "only what VerseKit may put in counts"
        );
        assert_eq!(counted_state(&missing, false, "1").missing(), Some((1, true)), "the bar says to close the game");
        assert_eq!(counted_state(&[Outcome::HasKey], true, "1").missing(), None, "nothing missing: no bar");
        let off = StreamDeckState { on: false, ..counted_state(&missing, true, "1") };
        assert_eq!(off.missing(), None, "the interface off: no bar");
    }

    #[test]
    fn a_game_that_ended_lately_shows_a_line_that_counts_down_and_the_bar_says_it_too() {
        let state = counted_state(&[Outcome::Add("rctrl+a".into())], false, "1");
        lock(&state.report).in_use = vec!["v_0".into()];
        // Running: the line says it without hovering, as the button does.
        assert_eq!(state.wait_line(false), Some("läuft".into()));
        assert_eq!(state.write_blocked(), Some("läuft".into()));
        assert!(!state.counting_down());
        // Ended lately: the line counts down to the time the keys can go in.
        if let Some(counted) = lock(&state.counted).as_mut() {
            counted.quiet_at = Some(Instant::now() + Duration::from_millis(44_500));
        }
        let line = state.wait_line(false).expect("a line");
        assert_eq!(line, tf("sd_f_spiel_beendet_uhr", &[("0", Arg::from("0:45"))]));
        assert_eq!(state.write_blocked(), Some(line.clone()), "the button says the same");
        assert_eq!(state.count_text().1, Some(line.clone()), "and the check button too");
        assert!(state.counting_down());
        let bar = missing_text(versekit_core::language::current(), 1, true, Some(&line));
        assert!(bar.ends_with(&line), "{bar}");
        // Quiet: no line; nothing to put in or take back: no line either.
        assert_eq!(counted_state(&[Outcome::Add("rctrl+a".into())], true, "1").wait_line(true), None);
        assert_eq!(counted_state(&[Outcome::HasKey], false, "1").wait_line(false), None);
        assert!(counted_state(&[Outcome::HasKey], false, "1").wait_line(true).is_some(), "an open preview shows it");
    }

    #[test]
    fn the_old_preview_goes_once_the_game_wrote_the_bindings_and_opens_again_on_the_new_state() {
        let mut state = counted_state(&[Outcome::Add("rctrl+a".into())], false, "vorher");
        state.open_preview_by_itself();
        assert!(state.planning && lock(&state.planned).is_some());
        // The same state: it stays.
        state.drop_stale_preview();
        assert!(state.planning, "unchanged file: the preview stays");
        // The game wrote the file when it ended: the old preview goes and the new one opens.
        *lock(&state.counted) =
            lock(&counted_state(&[Outcome::Add("rctrl+b".into())], true, "nachher").counted).clone();
        state.drop_stale_preview();
        assert!(!state.planning && lock(&state.planned).is_none(), "the old preview is gone");
        state.open_preview_by_itself();
        let planned = lock(&state.planned).clone();
        assert!(
            matches!(planned, Some(Ok((items, _))) if items[0].outcome == Outcome::Add("rctrl+b".into())),
            "the new state"
        );
    }

    #[test]
    fn the_preview_opens_by_itself_while_keys_are_missing_and_stays_closed_once_the_player_closed_it() {
        let mut state = counted_state(&[Outcome::Add("ralt+a".into())], true, "1");
        state.open_preview_by_itself();
        assert!(matches!(lock(&state.planned).as_ref(), Some(Ok((items, _))) if items.len() == 1), "opened at once");
        state.close_preview();
        state.open_preview_by_itself();
        assert!(lock(&state.planned).is_none(), "closed for this state of the keys");
        // The bindings changed (another stamp): it opens again.
        *lock(&state.counted) = lock(&counted_state(&[Outcome::Add("ralt+b".into())], true, "2").counted).clone();
        state.open_preview_by_itself();
        assert!(lock(&state.planned).is_some(), "a new state, the preview again");
        // Nothing missing: nothing opens.
        let mut full = counted_state(&[Outcome::HasKey], true, "1");
        full.open_preview_by_itself();
        assert!(lock(&full.planned).is_none());
    }

    #[test]
    fn the_keys_put_in_are_named_with_the_text_of_the_game_like_the_plan() {
        use versekit_core::language::Lang;
        let profile = versekit_core::controls::Profile::from_xml(
            r#"<ActionMaps><actionmap name="spaceship_targeting" UILabel="@g">
                <action name="v_target_cycle_attacker_fwd" UILabel="@ui_v_target_cycle_attacker_fwd"/>
              </actionmap></ActionMaps>"#,
        )
        .expect("profile");
        let game =
            std::env::temp_dir().join(format!("versekit-eingetragen-namen-{}", versekit_core::testdir::run_tag()));
        let german = game.join("data").join("Localization").join("german_(germany)");
        std::fs::create_dir_all(&german).expect("folder");
        std::fs::write(german.join("global.ini"), "ui_v_target_cycle_attacker_fwd=Angreifer vorwärts\r\n")
            .expect("ini");
        let name_of = action_namer_in(&profile, Some(game.to_string_lossy().into_owned()), Lang::De);
        let actions = vec!["v_target_cycle_attacker_fwd".to_string()];
        let names: Vec<String> = actions.iter().map(|a| name_of(a)).collect();
        let _ = std::fs::remove_dir_all(&game);
        assert_eq!(names, ["Angreifer vorwärts"], "the German text of the game");
        // The line of the record takes these names once they were worked out for its actions.
        let named = (actions.clone(), names.clone());
        assert_eq!(record_line_name(Some(&named), &actions, 0), "Angreifer vorwärts");
        // Until then, or for other actions, the technical name made readable.
        let technical = versekit_core::controls::technical_readable("v_target_cycle_attacker_fwd");
        assert_eq!(record_line_name(None, &actions, 0), technical);
        let other = vec!["v_target_cycle_attacker_back".to_string()];
        assert_eq!(record_line_name(Some(&named), &other, 0), versekit_core::controls::technical_readable(&other[0]));
    }

    #[test]
    fn without_data_the_page_says_the_interface_is_off() {
        let state = StreamDeckState::default();
        assert_eq!(state.status_text(), t("sd_s_aus"));
        let copy = StreamDeckState { copy: true, ..StreamDeckState::default() };
        assert_eq!(copy.status_text(), t("sd_s_kopie"));
    }

    /// An empty data folder of a test of the note about old profiles; `APPDATA` of the Stream Deck program too.
    fn profile_paths(tag: &str) -> Paths {
        let home = std::env::temp_dir().join(format!("versekit-sd-old-{tag}-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).expect("folder");
        let text = home.to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, text.as_str()), ("APPDATA", text.as_str())],
            &text,
        );
        Paths::new(host)
    }

    fn write_profile(home: &std::path::Path, name: &str, device: &str, edition: u32, bound: bool) {
        let folder = home.join("Elgato").join("StreamDeck").join("ProfilesV3").join(format!("{name}.sdProfile"));
        std::fs::create_dir_all(&folder).expect("folder");
        let app = if bound { r#""AppIdentifier":"C:/StarCitizen.exe","# } else { "" };
        let kind = if device == "p" { "Mobile" } else { "PlusXL" };
        let manifest = format!(
            r#"{{{app}"Device":{{"UUID":"{device}"}},"Name":"{name}","PreconfiguredName":"profiles/VerseKit-StreamDeck-{kind}-DE-{edition}"}}"#
        );
        std::fs::write(folder.join("manifest.json"), manifest).expect("manifest");
    }

    fn page_on(paths: &Paths, size: egui::Vec2) -> egui_kittest::Harness<'static, StreamDeckState> {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(size)
            .with_context_setup(crate::install)
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, state: &mut StreamDeckState| {
                    egui::ScrollArea::vertical().show(ui, |ui| show_page(ui, versekit_core::theme::current(), state));
                },
                StreamDeckState::with_paths(paths, false),
            );
        harness.run_steps(3);
        harness
    }

    /// One note says for every device what to keep and what can go; „Verstanden“ takes it away, also while an old
    /// profile is bound to the game, and only further old profiles bring it back.
    #[test]
    fn one_note_says_per_device_what_to_keep_and_what_can_go() {
        use egui_kittest::kittest::Queryable as _;
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        for bound in [true, false] {
            let paths = profile_paths(if bound { "bound" } else { "free" });
            for (name, device, edition, of_game) in [
                ("VerseKit XL alt", "x", 9, bound),
                ("VerseKit XL Kopie", "x", 11, true),
                ("VerseKit Mobil alt", "p", 8, bound),
                ("VerseKit Mobil Kopie", "p", 11, true),
            ] {
                write_profile(
                    std::path::Path::new(&paths.host.var_set("APPDATA").unwrap()),
                    name,
                    device,
                    edition,
                    of_game,
                );
            }
            let mut harness = page_on(&paths, egui::vec2(1000.0, 900.0));
            assert!(harness.query_by_label("Alte VerseKit-Profile löschen").is_some(), "bound {bound}");
            for line in [
                "Stream Deck + XL\nBehalten: „VerseKit XL Kopie“\nKann weg: „VerseKit XL alt“",
                "Stream Deck Mobile\nBehalten: „VerseKit Mobil Kopie“\nKann weg: „VerseKit Mobil alt“",
            ] {
                assert!(harness.query_by_label_contains(line).is_some(), "bound {bound}: {line}");
            }
            harness.get_by_label(&t("sd_s_profil_verstanden")).click();
            harness.run_steps(3);
            assert!(harness.query_by_label_contains("VerseKit XL alt").is_none(), "gone, bound {bound}");
            let mut again = page_on(&paths, egui::vec2(1000.0, 900.0));
            assert!(again.query_by_label_contains("VerseKit XL alt").is_none(), "stays gone, bound {bound}");
            write_profile(
                std::path::Path::new(&paths.host.var_set("APPDATA").unwrap()),
                "VerseKit XL uralt",
                "x",
                7,
                false,
            );
            again = page_on(&paths, egui::vec2(1000.0, 900.0));
            assert!(again.query_by_label_contains("VerseKit XL uralt").is_some(), "another one brings it back");
        }
        versekit_core::language::set_thread_language(versekit_core::language::Choice::Auto);
    }

    /// The page with these devices connected, as the plugin tells them.
    fn page_with(tag: &str, devices: &[(&str, u64)], width: f32) -> egui_kittest::Harness<'static, StreamDeckState> {
        let mut harness = page_on(&profile_paths(tag), egui::vec2(width, 900.0));
        lock(&harness.state().report).devices =
            devices.iter().enumerate().map(|(n, (name, kind))| device(&n.to_string(), name, *kind, None)).collect();
        harness.run_steps(3);
        harness
    }

    fn device(id: &str, name: &str, kind: u64, size: Option<(u64, u64)>) -> streamdeck::DeckDevice {
        streamdeck::DeckDevice { id: id.to_string(), name: name.to_string(), kind: Some(kind), size }
    }

    fn absent(base: &str) -> String {
        let name = tf("sd_s_geraet_art", &[("0", Arg::from(shown(streamdeck::kind_label(base)).as_str()))]);
        tf("sd_s_geraet_fehlt", &[("0", Arg::from(name.as_str()))])
    }

    fn install_on(device: &str) -> String {
        tf("sd_s_profil_installieren_auf", &[("0", Arg::from(device))])
    }

    const THREE: [(&str, u64); 3] = [("Deck am Tisch", 13), ("Mini links", 1), ("Mini rechts", 1)];

    #[test]
    fn without_a_device_every_kind_stands_locked_and_a_click_opens_nothing() {
        use egui_kittest::kittest::NodeT as _;
        use egui_kittest::kittest::Queryable as _;
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let mut harness = page_with("tiles-none", &[], 1000.0);
        for (_, base) in streamdeck::profile_kinds() {
            assert!(harness.get_by_label(&absent(base)).accesskit_node().is_disabled(), "{base}");
            harness.get_by_label(&absent(base)).click();
            harness.run_steps(2);
        }
        assert!(harness.state().message.is_none(), "{:?}", harness.state().message);
        assert!(harness.query_by_label_contains(&t("sd_s_gestrichelt")).is_some());
        versekit_core::language::set_thread_language(versekit_core::language::Choice::Auto);
    }

    #[test]
    fn a_missing_virtual_or_mobile_deck_says_how_it_comes_there() {
        use egui_kittest::kittest::Queryable as _;
        use versekit_core::language::Choice;
        let _language = crate::language_lock();
        for (choice, tag, virtual_word, hints) in [
            (
                Choice::De,
                "hint-de",
                "Stream Deck Virtuell, nicht verbunden",
                [
                    ("Virtual8x4", "„Virtuelles Gerät hinzufügen …“"),
                    ("Mobile", "„Mobilgerät hinzufügen …“"),
                    ("MK2", "Schließ das Gerät an"),
                ],
            ),
            (
                Choice::En,
                "hint-en",
                "Stream Deck Virtual, not connected",
                [
                    ("Virtual8x4", "“Add Virtual Device…”"),
                    ("Mobile", "“Add Mobile Device…”"),
                    ("MK2", "Connect the device"),
                ],
            ),
        ] {
            versekit_core::language::set_thread_language(choice);
            for (kind, hint) in hints {
                let base = format!("VerseKit-StreamDeck-{kind}");
                let base = streamdeck::profile_kinds().find(|k| k.1 == base).expect("kind").1;
                let mut harness = page_with(&format!("{tag}-{kind}"), &[], 1000.0);
                harness.get_by_label(&absent(base)).hover();
                harness.run_steps(8);
                assert!(harness.query_by_label_contains(hint).is_some(), "{tag} {kind}: {hint}");
                if kind == "Virtual8x4" {
                    assert!(harness.query_by_label(virtual_word).is_some(), "{virtual_word}");
                }
            }
            let size = streamdeck::device_label("VerseKit-StreamDeck-Virtual8x4");
            let wanted = if choice == Choice::De { "Virtuell 8×4" } else { "Virtual 8×4" };
            let tiles = device_tiles(&[device("V", "Deck", 11, Some((8, 4)))]);
            assert_eq!(tiles[0].word, wanted, "{size}");
        }
        versekit_core::language::set_thread_language(Choice::Auto);
    }

    #[test]
    fn connected_devices_come_first_and_no_kind_stands_twice() {
        use egui_kittest::kittest::Queryable as _;
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let mut harness = page_with("tiles-three", &THREE, 1000.0);
        let place = |label: String| {
            let rect = harness.get_by_label(&label).rect();
            (rect.min.y.round(), rect.min.x.round())
        };
        let free: Vec<(f32, f32)> = THREE.iter().map(|(name, _)| place(install_on(name))).collect();
        let locked: Vec<(f32, f32)> = streamdeck::profile_kinds()
            .filter(|(kind, _)| ![13, 1].contains(kind))
            .map(|(_, base)| place(absent(base)))
            .collect();
        assert_eq!(locked.len(), 6);
        assert!(free.iter().all(|f| locked.iter().all(|l| f.partial_cmp(l) == Some(std::cmp::Ordering::Less))));
        for base in ["VerseKit-StreamDeck-PlusXL", "VerseKit-StreamDeck-Mini"] {
            assert!(harness.query_by_label(&absent(base)).is_none(), "{base} is connected");
        }
        // A click on a free field does what the row did: here the program says why it cannot open the profile.
        harness.get_by_label(&install_on("Mini links")).click();
        harness.run_steps(2);
        assert!(harness.state().message.is_some());
        versekit_core::language::set_thread_language(versekit_core::language::Choice::Auto);
    }

    #[test]
    fn the_word_on_a_field_is_the_short_name_or_the_own_name_of_two_alike() {
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let words = |devices: &[streamdeck::DeckDevice]| -> Vec<String> {
            device_tiles(devices).into_iter().map(|tile| tile.word).collect()
        };
        let three: Vec<streamdeck::DeckDevice> =
            THREE.iter().map(|(name, kind)| device(name, name, *kind, None)).collect();
        assert_eq!(
            words(&three),
            ["+ XL", "Mini links", "Mini rechts", "MK.2", "XL", "Mobile", "+", "Neo", "Virtuell"]
        );
        // Two decks of one kind in two sizes get two profiles: each field names its size, and the kind stands once.
        let sizes = [device("a", "Handy", 3, Some((3, 2))), device("b", "Tablet", 3, Some((8, 4)))];
        assert_eq!(words(&sizes), ["Mobile 3×2", "Mobile", "MK.2", "Mini", "XL", "+", "Neo", "+ XL", "Virtuell"]);
        // A small one alone: its kind does not stand locked besides.
        let small = [device("a", "Handy", 3, Some((3, 2)))];
        assert_eq!(words(&small), ["Mobile 3×2", "MK.2", "Mini", "XL", "+", "Neo", "+ XL", "Virtuell"]);
        let tiles = device_tiles(&[device("v", "Rand", 11, Some((5, 4)))]);
        assert_eq!((tiles[0].base, tiles[0].word.as_str()), ("VerseKit-StreamDeck-Virtual5x3", "Virtuell 5×3"));
        versekit_core::language::set_thread_language(versekit_core::language::Choice::Auto);
    }

    #[test]
    fn the_fields_wrap_uncut_in_the_narrowest_window_and_take_no_more_room_than_two_rows() {
        use egui_kittest::kittest::Queryable as _;
        let _language = crate::language_lock();
        let narrow = crate::base_size().x;
        for language in [versekit_core::language::Choice::De, versekit_core::language::Choice::En] {
            versekit_core::language::set_thread_language(language);
            for width in [narrow, 1000.0] {
                let harness = page_with("tiles-room", &THREE[..2], width);
                let tiles: Vec<egui::Rect> = [install_on("Deck am Tisch"), install_on("Mini links")]
                    .into_iter()
                    .chain(
                        streamdeck::profile_kinds()
                            .filter(|(kind, _)| ![13, 1].contains(kind))
                            .map(|(_, base)| absent(base)),
                    )
                    .map(|label| harness.get_by_label(&label).rect())
                    .collect();
                for (n, a) in tiles.iter().enumerate() {
                    assert!(a.min.x >= 0.0 && a.max.x <= width, "{width}: {a:?}");
                    assert!(tiles[n + 1..].iter().all(|b| !a.shrink(1.0).intersects(*b)), "{width}: {a:?}");
                }
                // The area below „Einrichten“ is at most as high as the two rows of two devices were.
                let top = |key: &str| {
                    harness.get_all_by_label(&t(key)).map(|node| node.rect().min.y).fold(f32::MAX, f32::min)
                };
                let pitch = top("sd_s_status") - top("sd_s_seite_auto");
                let area = top("sd_s_tasten_anzeigen") - top("sd_s_einrichten");
                assert!(area <= 3.0 * pitch + 1.0, "{width}: area {area}, row {pitch}");
            }
        }
        versekit_core::language::set_thread_language(versekit_core::language::Choice::Auto);
    }
}
