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

//! The page "Flugbuch", the sixth of the group "Statistik": one box per session, the newest open, the older ones
//! closed to their head line. An open box shows the legs of the session (a stay at a place, the way to the next one)
//! and below each leg, indented, what happened in it; the newest stands on top. Five views choose the lines (one of
//! them only the places); the technical ones stand only on request. The export takes the session opened last, in the same order.
//!
//! ⚠ The flight log stays on this computer. The page reads `flugbuch.json` and the contract log, shows them and
//! sends nothing; the export is a file or the clipboard, handed on by the player. The shard stands only in the
//! hover of its line, and covered in streamer mode.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{FontSelection, RichText, Role, Sense, TextStyle, Ui, WidgetInfo, WidgetText, vec2};
use versekit_core::flugbuch::legs::{Leg, Lens, Stretch};
use versekit_core::flugbuch::{self, Book, Data, Event, Item, Kind, Row, Session, Summary, Topic};
use versekit_core::flugbuch_export::{self, Section, What};
use versekit_core::jsonio::Value;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::logsource::LogSource;
use versekit_core::paths::{Host, Paths};
use versekit_core::play_stats;
use versekit_core::theme::{IconTint, Scheme};
use versekit_core::{formats, playtime, shard, streamer, telemetry_book, writeguard};

use crate::book_view;
use crate::layout::GAP;
use crate::widgets::{self, ButtonKind};
use crate::{color, file_dialog, scrolling};

/// How often the open page loads the files again (seconds).
const REFRESH_SECONDS: f64 = 300.0;
/// How high the lines of an open session stand at most; the rest scrolls.
const SESSION_HEIGHT: f32 = 420.0;
/// How many sessions stand at first, and how many more each press of the button below them adds.
const SESSIONS_AT_ONCE: usize = 20;
/// How many lines of the export the preview shows.
const PREVIEW_LINES: usize = 12;
/// The room between the time of day and the symbol of a line.
const TIME_GAP: f32 = 8.0;
const ICON_SIZE: f32 = 16.0;
/// How far the lines of a leg stand in from the leg.
const INDENT: f32 = 24.0;
/// The start of the session of the sample page (seconds since 1970).
const SAMPLE_START: i64 = 1_790_848_800;
/// The setting of the view the page opens with.
pub const SETTING_VIEW: &str = "flugbuch_ansicht";
/// The setting of the switch that shows the technical lines too.
pub const SETTING_TECHNICAL: &str = "flugbuch_technik";
/// The setting of the switch "only the places visited" of before: where it was on and no view is kept yet, the page
/// opens with the travels.
pub const SETTING_ONLY_PLACES: &str = "flugbuch_nur_orte";
/// The setting of the switch that shows only the deaths with someone who destroyed the ship.
pub const SETTING_ONLY_DESTROYED: &str = "flugbuch_nur_zerstoert";

/// What the page shows: the book and what is worked out of it once.
pub struct View {
    book: Book,
    /// The sessions, the newest first.
    briefs: Vec<Brief>,
    /// What the game telemetry recorded: flight time per ship, deaths with their causes.
    telemetry: telemetry_book::Book,
}

struct Brief {
    start: i64,
    summary: Summary,
    ship: Option<String>,
}

impl View {
    fn of(book: Book) -> View {
        let mut briefs: Vec<Brief> = book
            .sessions
            .iter()
            .map(|session| Brief {
                start: session.start,
                summary: book.summary(session),
                ship: book.main_ship(session).map(|class| book.ship_name(&class)),
            })
            .collect();
        briefs.sort_by_key(|brief| std::cmp::Reverse(brief.start));
        View { book, briefs, telemetry: telemetry_book::Book::default() }
    }

    fn with_telemetry(mut self, telemetry: telemetry_book::Book) -> View {
        self.telemetry = telemetry;
        self
    }

    fn session(&self, start: i64) -> Option<&Session> {
        self.book.sessions.iter().find(|s| s.start == start)
    }
}

#[derive(Default)]
struct Shared {
    running: bool,
    view: Option<Arc<View>>,
}

/// What a save of the export waits for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
}

/// The lines of the sessions as shown, for the view, the switch and the search as they were worked out; a session
/// is worked out when it is first needed.
struct Shown {
    key: (Lens, bool, String, Lang, usize),
    sessions: HashMap<i64, Filtered>,
}

/// The lines of one session: what the box shows and what the export carries.
struct Filtered {
    entries: Vec<Entry>,
    sections: Vec<Section>,
    /// How tall each entry stands at the width it was last drawn at.
    metrics: Option<Metrics>,
}

/// The heights of the entries for one width and one size of text: `tops[i]` is where entry `i` starts and
/// `tops[len]` the height of all of them.
struct Metrics {
    key: (i32, i32, i32),
    tops: Vec<f32>,
}

enum Entry {
    /// A leg: where, from when to when, the own jumps.
    Leg { icon: &'static str, text: String },
    /// What happened in the leg above, indented.
    Line { time: String, icon: &'static str, text: String, tip: String },
}

/// The state of the page.
pub struct FlightState {
    /// Where the files are; none on the sample page.
    host: Option<Host>,
    view: Option<Arc<View>>,
    shared: Arc<Mutex<Shared>>,
    started: Option<f64>,
    /// The load under way is the first one: the page shows the saved sessions and says that it reads the logs.
    first_load: bool,
    last_frame: Option<u64>,
    lens: Lens,
    /// The technical lines too: connection, server, shard, loading screens, ships.
    technical: bool,
    /// The starts of the sessions whose box is open.
    open: HashSet<i64>,
    /// Whether the newest session was opened once by itself.
    opened_first: bool,
    /// The session the export takes: the one opened last.
    selected: Option<i64>,
    /// How many sessions stand.
    showing: usize,
    /// The period of the statistics: only its sessions stand; none for all.
    pub(crate) window: Option<versekit_core::finance::Window>,
    /// Only the deaths with someone who destroyed the ship.
    only_destroyed: bool,
    /// The handle whose link was clicked: the window opens the handle search with it.
    handle_jump: Option<String>,
    search: String,
    shown: Option<Shown>,
    dialog: Option<(file_dialog::Pending, Format)>,
    notice: Option<String>,
    /// Everything the page said in the corner, for the tests.
    #[cfg(test)]
    said: Vec<String>,
}

impl FlightState {
    /// The state of the sample page: made-up lines, nothing is read.
    pub fn sample() -> FlightState {
        FlightState {
            host: None,
            view: Some(Arc::new(
                View::of(Book::of_sessions(vec![sample_session()]))
                    .with_telemetry(telemetry_book::sample::book(SAMPLE_START + 4000)),
            )),
            shared: Arc::default(),
            started: None,
            first_load: false,
            last_frame: None,
            lens: Lens::All,
            technical: false,
            open: HashSet::new(),
            opened_first: false,
            selected: None,
            showing: SESSIONS_AT_ONCE,
            window: None,
            only_destroyed: false,
            handle_jump: None,
            search: String::new(),
            shown: None,
            dialog: None,
            notice: None,
            #[cfg(test)]
            said: Vec::new(),
        }
    }

    /// The state for the data folder of `paths`: the first look loads the files in the background.
    pub fn of(paths: &Paths) -> FlightState {
        let kept = paths.setting(SETTING_VIEW).and_then(|name| Lens::from_stored(&name));
        let before = if paths.setting_bool(SETTING_ONLY_PLACES, false) { Lens::Travel } else { Lens::All };
        FlightState {
            host: Some(paths.host.clone()),
            view: None,
            lens: kept.unwrap_or(before),
            technical: paths.setting_bool(SETTING_TECHNICAL, false),
            only_destroyed: paths.setting_bool(SETTING_ONLY_DESTROYED, false),
            ..FlightState::sample()
        }
    }

    /// Keeps a setting of the page; the sample page keeps it only in its state.
    fn keep(&self, setting: &str, value: Value) {
        if let Some(host) = &self.host {
            Paths::new(host.clone()).set_setting(setting, value);
        }
    }

    fn set_lens(&mut self, lens: Lens) {
        self.lens = lens;
        self.keep(SETTING_VIEW, Value::str(lens.stored()));
    }

    fn set_technical(&mut self, on: bool) {
        self.technical = on;
        self.keep(SETTING_TECHNICAL, Value::Bool(on));
    }

    /// Opens or closes the box of a session; the one opened is the one the export takes.
    fn toggle(&mut self, start: i64) {
        if self.open.remove(&start) {
            if self.selected == Some(start) {
                self.selected = self.open.iter().max().copied();
            }
        } else {
            self.open.insert(start);
            self.selected = Some(start);
        }
    }

    /// The handle whose link was clicked since the last look, for the handle search.
    pub fn take_handle_jump(&mut self) -> Option<String> {
        self.handle_jump.take()
    }

    pub fn is_sample(&self) -> bool {
        self.host.is_none()
    }

    fn poll(&mut self) {
        let taken = self.shared.lock().unwrap_or_else(|e| e.into_inner()).view.take();
        if let Some(view) = taken {
            self.view = Some(view);
            self.shown = None;
        }
    }

    fn running(&self) -> bool {
        self.shared.lock().unwrap_or_else(|e| e.into_inner()).running
    }

    /// Loads the files in the background; nothing when a load is on.
    fn start(&mut self, ctx: &egui::Context, now: f64) {
        let Some(host) = self.host.clone() else { return };
        {
            let mut shared = self.shared.lock().unwrap_or_else(|e| e.into_inner());
            if shared.running {
                return;
            }
            shared.running = true;
        }
        self.started = Some(now);
        let first = self.view.is_none();
        self.first_load = first;
        let (shared, ctx, lock) = (Arc::clone(&self.shared), ctx.clone(), writeguard::state());
        language::spawn_with_language(move || {
            writeguard::adopt(&lock);
            let paths = Paths::new(host);
            let view_of = |paths: &Paths| {
                let book = Book::load(paths);
                // The number of a shard is private in streamer mode: it is learned before anything is drawn.
                for event in book.sessions.iter().flat_map(|s| &s.events) {
                    if let Some(id) = &event.data.shard {
                        shard::keep_private(&shard::Shard { id: id.clone() });
                    }
                }
                Arc::new(View::of(book).with_telemetry(telemetry_book::load(paths)))
            };
            // A page opened the first time shows the saved sessions at once: reading the logs can take a while (all
            // of them after a new format).
            if first {
                let view = view_of(&paths);
                shared.lock().unwrap_or_else(|e| e.into_inner()).view = Some(view);
                ctx.request_repaint();
            }
            // Then the logs: the last session still lies in the `Game.log` after the game is closed, and nothing
            // else fills the file while only this page is open.
            let source = LogSource::new(&paths, LogSource::sources_of(&paths));
            flugbuch::catch_up(&source, &play_stats::log_files(&paths));
            let view = view_of(&paths);
            let mut shared = shared.lock().unwrap_or_else(|e| e.into_inner());
            shared.view = Some(view);
            shared.running = false;
            drop(shared);
            ctx.request_repaint();
        });
    }

    /// The window takes what the page said (to show in the corner).
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    /// Waits for the load on, for tests.
    #[cfg(test)]
    pub(crate) fn wait(&mut self) {
        let ended = crate::wait_for(|| {
            self.poll();
            if self.running() {
                return false;
            }
            self.poll();
            true
        });
        assert!(ended, "the load does not end");
    }

    /// The lines of a session for the view, the switch and the search as they are now; worked out once.
    fn filtered(&mut self, view: &View, start: i64, lang: Lang) -> Option<&mut Filtered> {
        let loaded = Arc::as_ptr(self.view.as_ref()?) as usize;
        let key = (self.lens, self.technical, self.search.trim().to_lowercase(), lang, loaded);
        if self.shown.as_ref().is_none_or(|shown| shown.key != key) {
            self.shown = Some(Shown { key, sessions: HashMap::new() });
        }
        let shown = self.shown.as_mut()?;
        let session = view.session(start)?;
        let (lens, technical) = (shown.key.0, shown.key.1);
        let needle = shown.key.2.clone();
        Some(shown.sessions.entry(start).or_insert_with(|| filter(&view.book, session, lens, technical, &needle, lang)))
    }
}

/// A session of the sample page: a short flight with the made-up places and a contract.
fn sample_session() -> Session {
    let at = |seconds: i64| SAMPLE_START + seconds;
    let event = |seconds: i64, kind: Kind, data: Data| Event { at: at(seconds), kind, data };
    let place = |number: &str| Data { place: Some(number.to_string()), ..Data::default() };
    Session {
        start: at(0),
        end: at(3600),
        account: String::new(),
        events: vec![
            event(0, Kind::Start, Data::default()),
            event(60, Kind::Place, place("1")),
            event(600, Kind::Place, place("0")),
            event(660, Kind::Target, Data { target: Some("rs_ext_nyx-castra_jp1".to_string()), ..Data::default() }),
            event(
                900,
                Kind::Jump,
                Data {
                    target: Some("rs_ext_nyx-castra_jp1".to_string()),
                    ship: Some("RSI_Polaris".to_string()),
                    ..Data::default()
                },
            ),
            event(3500, Kind::End, Data::default()),
        ],
    }
}

// ---------------------------------------------------------------------------
// The lines
// ---------------------------------------------------------------------------

fn counted(n: usize, one: &str, many: &str) -> String {
    if n == 1 { t(one) } else { tf(many, &[("n", Arg::from(formats::count(language::current(), n as i64)))]) }
}

/// The line under the date of a session: the places, the contracts, the blueprints and the deaths, then the ship
/// and the own jumps.
fn brief_text(brief: &Brief) -> String {
    let s = &brief.summary;
    let mut parts: Vec<String> = Vec::new();
    if s.visited > 0 {
        parts.push(counted(s.visited, "s_flb_z_orte_eins", "s_flb_z_orte"));
    }
    if s.contracts > 0 {
        let count = |n: usize| Arg::from(formats::count(language::current(), n as i64));
        parts.push(tf("s_flb_z_auftraege", &[("a", count(s.contracts)), ("b", count(s.ended))]));
    }
    if s.finds > 0 {
        parts.push(counted(s.finds, "s_flb_z_bauplan_eins", "s_flb_z_bauplan"));
    }
    if s.deaths > 0 {
        parts.push(counted(s.deaths, "s_flb_z_tod_eins", "s_flb_z_tod"));
    }
    parts.extend(brief.ship.clone());
    if s.jumps > 0 {
        parts.push(counted(s.jumps, "s_flb_z_sprung_eins", "s_flb_z_sprung"));
    }
    if parts.is_empty() { t("s_flb_z_nichts") } else { parts.join(" · ") }
}

/// The symbol of a topic: one meaning, one symbol.
fn topic_icon(topic: Topic) -> &'static str {
    match topic {
        Topic::Session => "circle-play",
        Topic::Place => "map-pin",
        Topic::Target => "route",
        Topic::Jump => "orbit",
        Topic::Contract => "crosshair",
        Topic::Find => "clipboard-list",
        Topic::Death => "circle-x",
        Topic::Injury => "stethoscope",
        Topic::Connection => "circle-alert",
        Topic::Shard => "server",
        Topic::Ship => "plane-takeoff",
        Topic::Loading => "timer",
    }
}

/// The symbol of a line: the one of its topic, but the end and the crash of a session have their own.
fn row_icon(row: &Row) -> &'static str {
    match &row.item {
        Item::Event(Event { kind: Kind::End, .. }) => "door-open",
        Item::Event(Event { kind: Kind::Crash, .. }) => "triangle-alert",
        _ => topic_icon(row.topic()),
    }
}

/// The symbol of a leg.
fn leg_icon(leg: &Leg) -> &'static str {
    match leg.stretch {
        Stretch::Opening => "circle-play",
        Stretch::Stay { .. } => "map-pin",
        Stretch::Travel { .. } => "navigation",
    }
}

fn clock(at: i64) -> String {
    formats::local_time(at).map(|time| formats::strftime_shown("%H:%M:%S", &time)).unwrap_or_default()
}

fn short_clock(at: i64) -> String {
    formats::local_time(at).map(|time| formats::strftime_shown("%H:%M", &time)).unwrap_or_default()
}

/// The sentence of a row, and what stands in its hover.
fn row_text(book: &Book, row: &Row, lang: Lang) -> (String, String) {
    if let Some(line) = flugbuch_export::line_of(book, row, lang) {
        let mut text = flugbuch_export::sentence(&line, lang);
        if let Item::Event(Event { kind: Kind::Target, data, .. }) = &row.item
            && let Some(from) = &data.from
        {
            let to = line.place.clone().unwrap_or_else(|| language::t_in(lang, "s_uv_ort_unbekannt"));
            text = language::tf_in(lang, "s_flb_e_ziel_ab", &[("0", Arg::from(to)), ("1", Arg::from(from.clone()))]);
        }
        let tip = match (&row.item, line.what) {
            (Item::Event(Event { data: Data { shard: Some(id), .. }, .. }), What::ShardChanged) => {
                streamer::scrub(&language::tf_in(lang, "s_flb_e_shard_tip", &[("shard", Arg::from(id.clone()))]))
            }
            _ => text.clone(),
        };
        return (text, tip);
    }
    let text = match &row.item {
        Item::Event(Event { kind: Kind::Ship, data, .. }) => language::tf_in(
            lang,
            "s_flb_e_schiff",
            &[("0", Arg::from(data.ship.as_deref().map(|class| book.ship_name(class)).unwrap_or_default()))],
        ),
        Item::Event(Event { kind: Kind::Loading, data, .. }) => language::tf_in(
            lang,
            "s_flb_e_lade",
            &[("0", Arg::from(data.name.clone().unwrap_or_default())), ("1", Arg::from(data.seconds.unwrap_or(0)))],
        ),
        _ => String::new(),
    };
    (text.clone(), text)
}

/// The line of a leg: where, from when to when, the own jumps, and at a place visited before when that was.
fn leg_text(leg: &Leg, section: &Section, lang: Lang) -> String {
    let span = language::tf_in(
        lang,
        "s_flb_a_spanne",
        &[("0", Arg::from(short_clock(leg.from))), ("1", Arg::from(short_clock(leg.to)))],
    );
    let mut parts = vec![flugbuch_export::section_text(section, lang), span];
    parts.extend(flugbuch_export::jumps_text(section.jumps, lang));
    if let Stretch::Stay { before: Some(before), .. } = leg.stretch {
        let day = |at: i64| formats::local_time(at).map(|time| (time.year, time.month, time.day));
        parts.push(if day(before) == day(leg.from) {
            language::tf_in(lang, "s_flb_o_vorher_um", &[("0", Arg::from(clock(before)))])
        } else {
            language::tf_in(lang, "s_flb_o_vorher_am", &[("0", Arg::from(formats::date_time(lang, before as f64)))])
        });
    }
    parts.join(" · ")
}

/// The lines of a session in a view: each leg, below it the lines of the view that happened in it. With a search,
/// a leg whose own line holds the word keeps all of them, any other only the lines that hold it.
fn filter(book: &Book, session: &Session, lens: Lens, technical: bool, needle: &str, lang: Lang) -> Filtered {
    // One group per leg: the leg and its lines. The groups stand newest first, and so do the lines inside a group;
    // the export keeps the time order.
    let mut groups: Vec<Group> = Vec::new();
    let mut sections = Vec::new();
    // Whether the leg before this one (in the order of the session) is an unknown place that stands as the last
    // group: only then does the next unknown place join it.
    let mut after_unknown = false;
    for leg in book.legs(session) {
        let unknown = matches!(&leg.stretch, Stretch::Stay { at, .. } if at.name.is_none());
        if !lens.shows_leg(&leg.stretch) {
            after_unknown = false;
            continue;
        }
        let mut section = flugbuch_export::section_of(&leg, lang, Vec::new());
        let head = leg_text(&leg, &section, lang);
        let hit = needle.is_empty() || head.to_lowercase().contains(needle);
        let mut lines = Vec::new();
        for row in leg.rows.iter().filter(|row| lens.shows(row.topic(), technical)) {
            let (text, tip) = row_text(book, row, lang);
            if !hit && !text.to_lowercase().contains(needle) {
                continue;
            }
            lines.push(Entry::Line { time: clock(row.at), icon: row_icon(row), text, tip });
            if row.topic().exportable()
                && let Some(line) = flugbuch_export::line_of(book, row, lang)
            {
                section.lines.push(line);
            }
        }
        if lines.is_empty() && !(hit && lens.keeps_quiet_legs()) {
            after_unknown = false;
            continue;
        }
        sections.push(section);
        match groups.last_mut() {
            Some(group) if unknown && after_unknown => {
                group.lines.extend(lines);
                group.run = Some(group.run.map_or((leg.to, 2), |(_, count)| (leg.to, count + 1)));
            }
            _ => groups.push(Group { icon: leg_icon(&leg), head, from: leg.from, lines, run: None }),
        }
        after_unknown = unknown;
    }
    let mut entries = Vec::new();
    for group in groups.into_iter().rev() {
        let text = match group.run {
            Some((to, count)) => language::tf_in(
                lang,
                "s_flb_a_unbekannt_reihe",
                &[
                    ("0", Arg::from(language::t_in(lang, "s_uv_ort_unbekannt"))),
                    ("1", Arg::from(short_clock(group.from))),
                    ("2", Arg::from(short_clock(to))),
                    ("3", Arg::from(count)),
                ],
            ),
            None => group.head,
        };
        entries.push(Entry::Leg { icon: group.icon, text });
        entries.extend(group.lines.into_iter().rev());
    }
    Filtered { entries, sections, metrics: None }
}

/// A leg in the list, or several unknown places that follow each other, with their lines in the order of time.
struct Group {
    icon: &'static str,
    head: String,
    from: i64,
    lines: Vec<Entry>,
    /// Where the last of the joined unknown places ends and how many there are; `None` for a single leg.
    run: Option<(i64, i64)>,
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

fn small(ui: &mut Ui, scheme: &Scheme, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).small().color(color(scheme.sub))).wrap());
}

/// Draws the page. Returns what it wants said in the corner of the window.
pub fn show(ui: &mut Ui, scheme: &Scheme, state: &mut FlightState) -> Option<String> {
    let said = draw(ui, scheme, state);
    #[cfg(test)]
    state.said.extend(said.clone());
    said
}

fn draw(ui: &mut Ui, scheme: &Scheme, state: &mut FlightState) -> Option<String> {
    state.poll();
    state.finish_save();
    let now = ui.input(|i| i.time);
    // Entering the page loads the files; staying on it, every few minutes.
    let frame = ui.ctx().cumulative_frame_nr();
    let entered = state.last_frame.is_none_or(|last| frame > last + 1);
    state.last_frame = Some(frame);
    if !state.is_sample() && (entered || state.started.is_none_or(|at| now - at >= REFRESH_SECONDS)) {
        state.start(ui.ctx(), now);
    }
    if state.running() {
        ui.ctx().request_repaint_after(Duration::from_millis(250));
    } else if !state.is_sample() {
        ui.ctx().request_repaint_after(Duration::from_secs_f64(REFRESH_SECONDS));
    }
    small(ui, scheme, &t("s_flb_lead"));
    ui.add_space(GAP);
    let Some(view) = state.view.clone() else {
        widgets::loading(ui, scheme, &t("s_sa_laedt"));
        return state.take_notice();
    };
    if state.first_load && state.running() {
        widgets::loading(ui, scheme, &t("s_sa_laeuft"));
        ui.add_space(GAP);
    }
    let lang = language::current();
    // The newest session stands open the first time the page shows it.
    if !state.opened_first
        && let Some(newest) = view.briefs.first()
    {
        state.opened_first = true;
        state.open.insert(newest.start);
        state.selected = Some(newest.start);
    }
    let listed = listed_sessions(state, &view, lang);
    let total = listed.len();
    let none_listed = listed.is_empty();
    // The views and the switch scroll with the page, the search stays at the top while the sessions scroll.
    widgets::card(ui, scheme, |ui| controls(ui, scheme, state, &view));
    ui.add_space(4.0);
    scrolling::pinned_head(
        ui,
        scheme,
        "flugbuch",
        scheme.bg,
        state,
        |ui, state| {
            if !view.briefs.is_empty() {
                search(ui, scheme, state);
            }
        },
        |ui, state, ()| {
            if none_listed && !view.briefs.is_empty() {
                ui.add_space(4.0);
                let outside = state.window.is_some_and(|w| !view.briefs.iter().any(|b| w.contains(b.start)));
                small(ui, scheme, &t(if outside { "s_zr_nichts" } else { "s_flb_kein_treffer" }));
            }
            for start in listed.into_iter().take(state.showing) {
                ui.add_space(GAP);
                widgets::card(ui, scheme, |ui| session_box(ui, scheme, state, &view, start, lang));
            }
            if total > state.showing {
                ui.add_space(GAP);
                let more = (total - state.showing).min(SESSIONS_AT_ONCE);
                let text = tf("s_flb_z_mehr", &[("n", Arg::from(more as i64))]);
                let button = widgets::Button::new(&text, ButtonKind::Normal, scheme).icon("chevron-down");
                if ui.add(button).on_hover_text(t("s_flb_z_mehr_tip")).clicked() {
                    state.showing += SESSIONS_AT_ONCE;
                }
            }
        },
    );
    let inside = |start: i64| state.window.is_none_or(|w| w.contains(start));
    let chosen = state
        .selected
        .filter(|start| view.session(*start).is_some() && inside(*start))
        .or_else(|| view.briefs.iter().map(|b| b.start).find(|start| inside(*start)));
    if let Some(start) = chosen {
        ui.add_space(GAP);
        widgets::card(ui, scheme, |ui| export(ui, scheme, state, &view, start, lang));
    }
    if !view.telemetry.ships.is_empty() || !view.telemetry.deaths.is_empty() {
        ui.add_space(GAP);
        let mut only_destroyed = state.only_destroyed;
        let window = state.window;
        let clicked = widgets::card(ui, scheme, |ui| {
            let name = |class: &str| view.book.ship_name(class);
            book_view::flight_section(ui, scheme, &view.telemetry, &name, &mut only_destroyed, window)
        })
        .inner;
        if only_destroyed != state.only_destroyed {
            state.only_destroyed = only_destroyed;
            state.keep(SETTING_ONLY_DESTROYED, Value::Bool(only_destroyed));
        }
        if clicked.is_some() {
            state.handle_jump = clicked;
        }
    }
    state.take_notice()
}

/// The sessions that stand, the newest first: all of them, or with a search the ones with a line that holds it.
fn listed_sessions(state: &mut FlightState, view: &View, lang: Lang) -> Vec<i64> {
    let searching = !state.search.trim().is_empty();
    let mut listed = Vec::new();
    let window = state.window;
    for brief in view.briefs.iter().filter(|b| window.is_none_or(|w| w.contains(b.start))) {
        if !searching || state.filtered(view, brief.start, lang).is_some_and(|f| !f.entries.is_empty()) {
            listed.push(brief.start);
        }
    }
    listed
}

/// The views, the switch of the technical lines and the search.
fn controls(ui: &mut Ui, scheme: &Scheme, state: &mut FlightState, view: &View) {
    widgets::card_title(ui, scheme, &t("s_flb_sitzungen"));
    ui.add_space(4.0);
    if view.briefs.is_empty() {
        widgets::empty_state(ui, scheme, "plane-landing", &t("s_flb_leer"));
        return;
    }
    let names: Vec<String> =
        ["s_flb_l_alles", "s_flb_l_reisen", "s_flb_l_auftraege", "s_flb_l_gefahr"].into_iter().map(t).collect();
    let tabs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut chosen = Lens::ALL.iter().position(|lens| *lens == state.lens).unwrap_or(0);
    if widgets::tab_bar(ui, scheme, &tabs, &mut chosen) {
        state.set_lens(Lens::ALL[chosen]);
    }
    ui.add_space(GAP);
    let mut technical = state.technical;
    if widgets::switch_row_help(ui, scheme, &t("s_flb_technik"), &t("s_flb_technik_tip"), &mut technical).changed() {
        state.set_technical(technical);
    }
}

/// The search through the lines of the sessions.
fn search(ui: &mut Ui, scheme: &Scheme, state: &mut FlightState) {
    let width = ui.available_width().min(420.0);
    widgets::search_field(ui, &mut state.search, &t("s_flb_suche"), scheme, width).on_hover_text(t("s_flb_suche_tip"));
}

/// The head of a session: the date and the length, under it what happened. A click opens or closes the box.
fn session_head(ui: &mut Ui, scheme: &Scheme, open: bool, title: &str, below: &str, name: &str) -> egui::Response {
    let chevron = ICON_SIZE + TIME_GAP;
    let inner = (ui.available_width() - chevron - 12.0).max(1.0);
    let head = WidgetText::from(RichText::new(title).strong().color(color(scheme.fg))).into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        inner,
        FontSelection::Style(TextStyle::Body),
    );
    let foot = WidgetText::from(RichText::new(below).small().color(color(scheme.sub))).into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        inner,
        FontSelection::Style(TextStyle::Small),
    );
    let height = head.size().y + foot.size().y + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, open, name));
    if ui.is_rect_visible(rect) {
        let radius = crate::control_radius(scheme);
        if response.hovered() {
            ui.painter().rect_filled(rect, radius, color(scheme.hover));
        }
        let tint = if response.hovered() { IconTint::Hover } else { IconTint::Normal };
        let icon = if open { "chevron-down" } else { "chevron-right" };
        if let Some(image) = crate::icons::themed(icon, scheme, tint, ICON_SIZE) {
            let top = rect.min.y + 4.0 + (head.size().y - ICON_SIZE).max(0.0) / 2.0;
            image
                .paint_at(ui, egui::Rect::from_min_size(egui::pos2(rect.min.x + 4.0, top), vec2(ICON_SIZE, ICON_SIZE)));
        }
        let left = rect.min.x + 4.0 + chevron;
        let top = rect.min.y + 4.0;
        let below_at = top + head.size().y + 2.0;
        ui.painter().galley(egui::pos2(left, top), head, color(scheme.fg));
        ui.painter().galley(egui::pos2(left, below_at), foot, color(scheme.sub));
    }
    widgets::focus_ring(ui, &response, scheme, crate::control_radius(scheme));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The box of one session: its head, and while open its legs with what happened in them.
fn session_box(ui: &mut Ui, scheme: &Scheme, state: &mut FlightState, view: &View, start: i64, lang: Lang) {
    let Some(brief) = view.briefs.iter().find(|b| b.start == start) else { return };
    let when = formats::date_time(lang, start as f64);
    let end = view.session(start).map_or(start, |s| s.end);
    let title = format!("{when} · {}", playtime::as_text(end - start));
    let below = brief_text(brief);
    let name = tf("s_flb_z_name", &[("when", Arg::from(when)), ("summary", Arg::from(below.clone()))]);
    let open = state.open.contains(&start);
    if session_head(ui, scheme, open, &title, &below, &name).on_hover_text(t("s_flb_z_tip")).clicked() {
        state.toggle(start);
    }
    if !state.open.contains(&start) {
        return;
    }
    ui.add_space(4.0);
    let Some(filtered) = state.filtered(view, start, lang) else { return };
    if filtered.entries.is_empty() {
        small(ui, scheme, &t("s_flb_a_leer"));
        return;
    }
    timeline(ui, scheme, filtered, start);
}

/// The entries of an open session. Only the ones in view are drawn: a long line wraps, so each entry is as tall as
/// its text needs at this width; the heights are worked out once for a width and a size of text.
fn timeline(ui: &mut Ui, scheme: &Scheme, filtered: &mut Filtered, start: i64) {
    let area = egui::ScrollArea::vertical()
        .id_salt(("flight-session", start))
        .auto_shrink([false, true])
        .max_height(SESSION_HEIGHT)
        .min_scrolled_height(SESSION_HEIGHT);
    widgets::scroll_area(ui, scheme, area, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let width = ui.available_width();
        // The width of the time follows the size of the text: the widest clock reading.
        let time_width = widgets::one_line_width(ui, RichText::new("00:00:00").small(), TextStyle::Small) + TIME_GAP;
        let key = (
            width.round() as i32,
            (ui.ctx().pixels_per_point() * 100.0).round() as i32,
            (ui.text_style_height(&TextStyle::Body) * 10.0).round() as i32,
        );
        if filtered.metrics.as_ref().is_none_or(|metrics| metrics.key != key) {
            let mut tops = Vec::with_capacity(filtered.entries.len() + 1);
            let mut top = 0.0;
            for entry in &filtered.entries {
                tops.push(top);
                top += entry_height(ui, entry, width, time_width);
            }
            tops.push(top);
            filtered.metrics = Some(Metrics { key, tops });
        }
        let (Some(metrics), entries) = (&filtered.metrics, &filtered.entries) else { return };
        let tops = &metrics.tops;
        let clip = ui.clip_rect();
        let origin = ui.cursor().min.y;
        let (first, last) = visible_range(tops, entries.len(), clip.min.y - origin, clip.max.y - origin);
        ui.add_space(tops[first]);
        for (entry, at) in entries[first..last].iter().zip(first..) {
            entry_row(ui, scheme, entry, tops[at + 1] - tops[at], time_width);
        }
        ui.add_space(tops[entries.len()] - tops[last]);
    });
}

/// The entries `first..last` that stand between `from` and `to` (measured from the top of the list), with `tops` the
/// top of each of the `count` entries and the end. An empty or turned view (`to` above `from`, as while the list is
/// out of sight) gives an empty range, never one whose end lies before its start.
fn visible_range(tops: &[f32], count: usize, from: f32, to: f32) -> (usize, usize) {
    let count = count.min(tops.len().saturating_sub(1));
    let first = tops.partition_point(|top| *top <= from).saturating_sub(1).min(count);
    let last = (tops.partition_point(|top| *top < to) + 1).min(count).max(first);
    (first, last)
}

/// The room beside the text of an entry: the symbol of a leg; the indent, the time and the symbol of a line.
fn text_offset(entry: &Entry, time_width: f32) -> f32 {
    match entry {
        Entry::Leg { .. } => ICON_SIZE + TIME_GAP,
        Entry::Line { .. } => INDENT + time_width + ICON_SIZE + TIME_GAP,
    }
}

/// How tall an entry stands when its text wraps at the room left beside it.
fn entry_height(ui: &Ui, entry: &Entry, width: f32, time_width: f32) -> f32 {
    let room = (width - text_offset(entry, time_width)).max(1.0);
    let text = match entry {
        Entry::Leg { text, .. } => RichText::new(text).strong(),
        Entry::Line { text, .. } => RichText::new(text),
    };
    widgets::wrapped_height(ui, text, room, TextStyle::Body).max(ICON_SIZE) + 8.0
}

fn entry_row(ui: &mut Ui, scheme: &Scheme, entry: &Entry, height: f32, time_width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let line = ui.text_style_height(&TextStyle::Body).max(ICON_SIZE);
    let top = rect.min.y + 4.0;
    let at = |x: f32, width: f32| egui::Rect::from_min_size(egui::pos2(x, top), vec2(width, line));
    let icon_at =
        |x: f32| egui::Rect::from_min_size(egui::pos2(x, top + (line - ICON_SIZE) / 2.0), vec2(ICON_SIZE, ICON_SIZE));
    let text_x = rect.min.x + text_offset(entry, time_width);
    let text_room =
        egui::Rect::from_min_max(egui::pos2(text_x, top), egui::pos2(rect.max.x.max(text_x + 1.0), rect.max.y));
    let beside = egui::Layout::top_down(egui::Align::Min);
    match entry {
        Entry::Leg { icon, text } => {
            if let Some(image) = crate::icons::themed(icon, scheme, IconTint::Highlight, ICON_SIZE) {
                ui.put(icon_at(rect.min.x), image);
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(text_room).layout(beside), |ui| {
                let label = egui::Label::new(RichText::new(text).strong().color(color(scheme.accent))).wrap();
                ui.add(label.sense(Sense::hover())).on_hover_text(text);
            });
        }
        Entry::Line { time, icon, text, tip } => {
            let clock = egui::Label::new(RichText::new(time).small().color(color(scheme.sub)));
            ui.put(at(rect.min.x + INDENT, time_width - TIME_GAP), clock);
            if let Some(image) = crate::icons::themed(icon, scheme, IconTint::Normal, ICON_SIZE) {
                ui.put(icon_at(rect.min.x + INDENT + time_width), image);
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(text_room).layout(beside), |ui| {
                ui.add(egui::Label::new(text.as_str()).wrap().sense(Sense::hover())).on_hover_text(tip);
            });
        }
    }
}

fn export(ui: &mut Ui, scheme: &Scheme, state: &mut FlightState, view: &View, start: i64, lang: Lang) {
    widgets::card_title(ui, scheme, &t("s_flb_export"));
    ui.add_space(4.0);
    small(ui, scheme, &tf("s_flb_export_welche", &[("0", Arg::from(formats::date_time(lang, start as f64)))]));
    // What the file holds stands in the hover of the line, not in a block of text.
    let hint = egui::Label::new(RichText::new(t("s_flb_export_hinweis")).small().color(color(scheme.sub))).wrap();
    ui.add(hint.sense(Sense::hover())).on_hover_text(t("s_flb_export_inhalt"));
    ui.add_space(GAP);
    let (Some(session), Some(sections)) =
        (view.session(start), state.filtered(view, start, lang).map(|f| f.sections.clone()))
    else {
        return;
    };
    let count = flugbuch_export::line_count(&sections);
    if count == 0 {
        small(ui, scheme, &t("s_flb_export_leer"));
        return;
    }
    let text = flugbuch_export::render_text(&sections, session, lang);
    ui.label(RichText::new(t("s_flb_export_vorschau")).strong());
    // The head line and the empty line between it and the legs do not count as lines.
    let preview: Vec<&str> = text.lines().filter(|line| !line.is_empty()).take(PREVIEW_LINES + 1).collect();
    ui.add(egui::Label::new(RichText::new(preview.join("\n")).monospace().small().color(color(scheme.sub))).wrap());
    let shown = count.min(PREVIEW_LINES);
    small(
        ui,
        scheme,
        &tf("s_flb_export_zeilen", &[("shown", Arg::from(shown as i64)), ("total", Arg::from(count as i64))]),
    );
    ui.add_space(GAP);
    let mut pressed = None;
    let (copy_text, text_text, json_text) =
        (t("s_flb_export_kopieren"), t("s_flb_export_text"), t("s_flb_export_json"));
    ui.horizontal_wrapped(|row| {
        let copy = widgets::Button::new(&copy_text, ButtonKind::Normal, scheme).icon("copy");
        if row.add(copy).on_hover_text(t("s_flb_export_kopieren_tip")).clicked() {
            pressed = Some(None);
        }
        let as_text = widgets::Button::new(&text_text, ButtonKind::Normal, scheme).icon("save");
        if row.add(as_text).on_hover_text(t("s_flb_export_text_tip")).clicked() {
            pressed = Some(Some(Format::Text));
        }
        let as_json = widgets::Button::new(&json_text, ButtonKind::Normal, scheme).icon("save");
        if row.add(as_json).on_hover_text(t("s_flb_export_json_tip")).clicked() {
            pressed = Some(Some(Format::Json));
        }
    });
    match pressed {
        Some(None) => {
            ui.ctx().copy_text(text);
            state.notice = Some(t("s_flb_export_kopiert"));
        }
        Some(Some(format)) => state.ask_save(ui.ctx(), session, format),
        None => {}
    }
}

impl FlightState {
    fn ask_save(&mut self, ctx: &egui::Context, session: &Session, format: Format) {
        let day =
            formats::local_time(session.start).map_or_else(String::new, |time| formats::strftime("%Y-%m-%d", &time));
        let (extension, label) = match format {
            Format::Text => ("txt", "Text"),
            Format::Json => ("json", "JSON"),
        };
        let name = format!("versekit-flugbuch-{day}.{extension}");
        // The sample page writes nothing and opens no dialog: it only says so.
        let Some(host) = &self.host else {
            self.notice = Some(tf("s_flb_export_gespeichert", &[("name", Arg::from(name))]));
            return;
        };
        let paths = Paths::new(host.clone());
        let start = versekit_core::export::FileExports {
            paths: &paths,
            version: versekit_core::edition::VERSION,
            clock: versekit_core::export::now_unix,
        }
        .folder();
        let filters: file_dialog::Filters = &[(label, &[extension])];
        let pending = file_dialog::save_file(ctx, &t("s_flb_export"), filters, Some(&start), &name);
        self.dialog = Some((pending, format));
    }

    /// The answer of the save dialog: writes the file of the session the export takes.
    fn finish_save(&mut self) {
        let Some(answer) = self.dialog.as_ref().and_then(|(pending, _)| pending.take()) else { return };
        let Some((_, format)) = self.dialog.take() else { return };
        // Cancelled: nothing is said.
        let Some(mut target) = answer.filter(|p| !p.is_empty()) else { return };
        let extension = if format == Format::Text { ".txt" } else { ".json" };
        if !target.to_lowercase().ends_with(extension) {
            target.push_str(extension);
        }
        let Some(view) = self.view.clone() else { return };
        let Some(start) = self.selected.or_else(|| view.briefs.first().map(|b| b.start)) else { return };
        let lang = language::current();
        let (Some(session), Some(sections)) =
            (view.session(start), self.filtered(&view, start, lang).map(|f| f.sections.clone()))
        else {
            return;
        };
        let body = match format {
            Format::Text => flugbuch_export::render_text(&sections, session, lang),
            Format::Json => flugbuch_export::render_json(&sections, session),
        };
        self.notice = Some(match std::fs::write(&target, body) {
            Ok(()) => {
                let name = std::path::Path::new(&target)
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                tf("s_flb_export_gespeichert", &[("name", Arg::from(name))])
            }
            Err(_) => t("s_flb_export_fehler"),
        });
    }
}

#[cfg(test)]
mod tests;
