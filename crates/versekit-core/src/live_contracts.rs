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

//! The running contracts of the overlay, like the contract part of the
//! watcher of 4.12 (`_auftraege_beim_start`, `_auftraege_melden`,
//! `_unklar_tick`, `auftrag_wegklicken`) and `contract_hidden.py`.
//!
//! One state, no history: what is open right now, with the line that says how
//! many blueprints it gives, its open objectives and whether it fell silent
//! after a change of server. Everything the thread tells the window comes out
//! as [`Out`] in the order the original put it into its queue.

use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use regex::Regex;

use crate::bounty::{self, Counter, Tally, Words};
use crate::contracts::{
    Event, Kind, MissionKeys, ObjectiveEvent, Objectives, Patterns, Silence, SilenceScan, TEXT_MARKERS,
    contracts_from_text, end_missions, events_from_text, objective_events_from_text, server_change_silence,
    state_from_text, which_ended,
};
use crate::export::now_unix;
use crate::flugbuch;
use crate::helmet::Helmet;
use crate::jsonio::{self, Newline, Value};
use crate::language::tf;
use crate::logread;
use crate::logscan::HandleScan;
use crate::logsource::ContractScan;
use crate::logtime::candidate_lines;
use crate::mission_log::{ContractBlueprints, clean};
use crate::overlay::Message;
use crate::paths::Paths;
use crate::text::decode_ignore;

/// The contracts the player hid by hand, by mission id.
pub const HIDDEN_FILE: &str = "auftraege-ausgeblendet.json";

/// How many ids are kept at most, the newest last.
pub const HIDDEN_KEEP: usize = 300;

/// The mission ids hidden by hand.
pub fn hidden_load(paths: &Paths) -> HashSet<String> {
    let file = paths.app_file(HIDDEN_FILE);
    let valid = |v: &Value| matches!(v, Value::Object(_));
    let data = jsonio::load_json(&file, Some(&valid), "contract_hidden.load");
    ids_of(data.as_ref()).into_iter().filter(|i| !i.is_empty()).collect()
}

/// The entries of `ids` in a file as Python iterates them: a list gives its
/// texts, a text gives its single characters (a file edited by hand).
fn ids_of(data: Option<&Value>) -> Vec<String> {
    ids_values(data).into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect()
}

/// The same, as the values stand there: a list gives its entries (also the ones that are no
/// text), a text its characters, an object its keys.
fn ids_values(data: Option<&Value>) -> Vec<Value> {
    match data.and_then(|d| d.get("ids")) {
        Some(Value::Array(items)) => items.clone(),
        Some(Value::Str(text)) => text.chars().map(|c| Value::Str(c.to_string())).collect(),
        Some(Value::Object(map)) => map.iter().map(|(k, _)| Value::Str(k.clone())).collect(),
        _ => Vec::new(),
    }
}

/// `json.dump` with the default `ensure_ascii`: everything outside ASCII as `\uXXXX`.
fn ascii_only(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

/// Takes mission ids into the list and saves it. True if that worked.
///
/// ⚠ What a hand-edited file holds besides texts stays in the list, as 4.12 writes it back.
pub fn hidden_add(paths: &Paths, ids: &[String]) -> bool {
    let new: Vec<&String> = ids.iter().filter(|i| !i.is_empty()).collect();
    if new.is_empty() {
        return false;
    }
    let file = paths.app_file(HIDDEN_FILE);
    let old = ids_values(jsonio::read_json(&file).ok().as_ref());
    let mut all: Vec<Value> =
        old.into_iter().filter(|v| !v.as_str().is_some_and(|s| new.iter().any(|n| n.as_str() == s))).collect();
    all.extend(new.into_iter().map(|i| Value::str(i.as_str())));
    let keep = all.len().saturating_sub(HIDDEN_KEEP);
    let data =
        Value::Object(vec![("version".into(), Value::int(1)), ("ids".into(), Value::Array(all.split_off(keep)))]);
    let text = ascii_only(&jsonio::dumps(&data, Some(1), false));
    match jsonio::write_text_atomic(&file, &text, Newline::Native) {
        Ok(()) => true,
        Err(e) => {
            crate::errors::record("contract_hidden.add", &e);
            false
        }
    }
}

/// Takes mission ids out of the list again (the player took the hiding back) and saves it.
/// True if they are out of the list afterwards, also when none of them was in it.
///
/// ⚠ Like [`hidden_add`] this keeps whatever else a hand-edited file holds.
pub fn hidden_remove(paths: &Paths, ids: &[String]) -> bool {
    let gone: Vec<&String> = ids.iter().filter(|i| !i.is_empty()).collect();
    if gone.is_empty() {
        return true;
    }
    let file = paths.app_file(HIDDEN_FILE);
    let Ok(data) = jsonio::read_json(&file) else { return true };
    let old = ids_values(Some(&data));
    let all: Vec<Value> =
        old.iter().filter(|v| !v.as_str().is_some_and(|s| gone.iter().any(|g| g.as_str() == s))).cloned().collect();
    if all.len() == old.len() {
        return true;
    }
    let data = Value::Object(vec![("version".into(), Value::int(1)), ("ids".into(), Value::Array(all))]);
    let text = ascii_only(&jsonio::dumps(&data, Some(1), false));
    match jsonio::write_text_atomic(&file, &text, Newline::Native) {
        Ok(()) => true,
        Err(e) => {
            crate::errors::record("contract_hidden.remove", &e);
            false
        }
    }
}

/// Are all these ids hidden? Without an id: no.
pub fn is_hidden(ids: &[String], known: &HashSet<String>) -> bool {
    let ids: Vec<&String> = ids.iter().filter(|i| !i.is_empty()).collect();
    !ids.is_empty() && ids.iter().all(|i| known.contains(*i))
}

/// What one section of the Game.log said about contracts.
#[derive(Clone, Debug, Default)]
pub struct Section {
    /// Accepted, ended and left the world, in the order of the log.
    pub events: Vec<Event>,
    /// The raw messages about objectives.
    pub objectives: Vec<ObjectiveEvent>,
    /// Mission id → the contract of the catalog behind it.
    pub markers: HashMap<String, String>,
}

/// Reads each new section for contract messages; the thread picks the result
/// up through [`SectionScan::taken`].
pub struct SectionScan {
    patterns: Patterns,
    section: Arc<Mutex<Section>>,
}

impl SectionScan {
    pub fn new(patterns: Patterns) -> (SectionScan, Arc<Mutex<Section>>) {
        let section = Arc::new(Mutex::new(Section::default()));
        (SectionScan { patterns, section: Arc::clone(&section) }, section)
    }

    /// The section read so far, taken out of the shared place.
    pub fn taken(section: &Mutex<Section>) -> Section {
        std::mem::take(&mut *section.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

impl ContractScan for SectionScan {
    fn clear(&mut self) {
        *self.section.lock().unwrap_or_else(|e| e.into_inner()) = Section::default();
    }

    fn scan(&mut self, text: &str) {
        let section = Section {
            events: events_from_text(text, &self.patterns),
            objectives: objective_events_from_text(text),
            markers: contracts_from_text(text),
        };
        *self.section.lock().unwrap_or_else(|e| e.into_inner()) = section;
    }
}

/// One running contract as the bar shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The contract (title without our marks).
    pub title: String,
    /// The contract of the catalog behind it, once the log has named it.
    pub contract: Option<String>,
    /// The line: perhaps with the blueprints, else only that it was accepted.
    pub text: Message,
    /// The open objectives, in the order of the log.
    pub goals: Vec<String>,
    /// Objectives done and objectives in all (visible, with a wording); `None` while the log named none.
    pub steps: Option<(usize, usize)>,
    /// Silent since a change of server: grey, with an explanation.
    pub grey: bool,
    /// How many contracts of this title run (at least one): the game lets the same contract run twice, for
    /// example one accepted and one shared.
    pub count: usize,
    /// Every blueprint of the contract is in the collection already (`3/3 · du hast alle`).
    pub complete: bool,
    /// A standing contract that pays per kill, with what it brought this session.
    pub bounty: Option<Tally>,
}

/// What stands behind a running contract in the bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Behind {
    /// Its blueprints, with the open objectives below.
    #[default]
    Blueprints,
    /// The wording of the objective open now.
    Objective,
}

impl Behind {
    pub const ALL: [Behind; 2] = [Behind::Blueprints, Behind::Objective];

    /// The value of the setting [`crate::overlay::keys::BEHIND_CONTRACT`].
    pub fn saved(self) -> &'static str {
        match self {
            Behind::Blueprints => "bauplaene",
            Behind::Objective => "ziel",
        }
    }

    /// The choice a saved value names; anything else is the blueprints.
    pub fn of(saved: Option<&str>) -> Behind {
        Behind::ALL.into_iter().find(|behind| Some(behind.saved()) == saved).unwrap_or_default()
    }

    /// The text key of the choice's name.
    pub fn text_key(self) -> &'static str {
        match self {
            Behind::Blueprints => "ov_a_hinter_bauplaene",
            Behind::Objective => "ov_a_hinter_ziel",
        }
    }
}

impl Line {
    /// The objective open now: the first of the open ones, as the log orders them.
    pub fn current_goal(&self) -> Option<&str> {
        self.goals.first().map(String::as_str)
    }

    /// The text of the line. With [`Behind::Objective`] the title with the current objective, or the title alone
    /// while the game names none or the contract fell silent.
    pub fn shown(&self, behind: Behind) -> String {
        match behind {
            Behind::Blueprints => self.text.render(),
            Behind::Objective => match self.current_goal().filter(|_| !self.grey) {
                Some(goal) => tf("ov_a_zeile_mit", &[("0", self.title.as_str().into()), ("1", goal.into())]),
                None => self.title.clone(),
            },
        }
    }

    /// The objectives that stand in lines of their own below the contract.
    pub fn goals_below(&self, behind: Behind) -> &[String] {
        match behind {
            Behind::Blueprints => &self.goals,
            Behind::Objective => &[],
        }
    }

    /// The open objectives that [`Self::shown`] does not name, counted behind it.
    pub fn further_goals(&self, behind: Behind) -> usize {
        match behind {
            Behind::Objective if !self.grey => self.goals.len().saturating_sub(1),
            _ => 0,
        }
    }
}

/// How many contracts run over all lines of the bar. A standing contract that pays per kill is not one of them.
pub fn running(lines: &[Line]) -> usize {
    count(&open_of(lines))
}

/// The running contracts of the overlay, for the main window: written by the overlay when they change.
pub const OPEN_FILE: &str = "auftraege-laufend.json";

/// One title that runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub title: String,
    /// The contract of the catalog behind it, as [`Line::contract`].
    pub contract: Option<String>,
    /// How often it runs (at least one).
    pub count: usize,
    /// A standing contract that pays per kill: it runs, but is not counted.
    pub bounty: bool,
}

/// What the lines of the bar say runs.
pub fn open_of(lines: &[Line]) -> Vec<Open> {
    lines
        .iter()
        .map(|line| Open {
            title: line.title.clone(),
            contract: line.contract.clone(),
            count: line.count.max(1),
            bounty: line.bounty.is_some(),
        })
        .collect()
}

/// The number of running contracts, the one every display says.
pub fn count(open: &[Open]) -> usize {
    open.iter().filter(|o| !o.bounty).map(|o| o.count).sum()
}

/// How much of the start of a log tells it from the log of the next session.
const HEAD: usize = 256;

/// What the overlay shows as running for the running Game.log: the way of the main window while no overlay runs.
/// The first reading takes the whole log and builds what the language files hold; a later one reads only what the
/// log has got since. Both are far too slow for a drawing thread.
#[derive(Default)]
pub struct OpenReader {
    built: Option<Texts>,
    log: Option<LogAt>,
    live: Live,
}

/// What is built from the language files, and the files it was built from.
struct Texts {
    of: Vec<(PathBuf, u64, Option<SystemTime>)>,
    patterns: Patterns,
    words: Words,
}

/// How far the running log has been read.
struct LogAt {
    path: String,
    head: Vec<u8>,
    read: u64,
}

impl OpenReader {
    /// What runs now; empty without a log.
    pub fn read(&mut self, paths: &Paths) -> Vec<Open> {
        let Some(file) = paths.game_log(None) else {
            self.log = None;
            return Vec::new();
        };
        let ini = crate::mission_log::ini_files(paths);
        let of: Vec<_> = ini
            .iter()
            .map(|path| {
                let meta = std::fs::metadata(path).ok();
                let size = meta.as_ref().map_or(0, std::fs::Metadata::len);
                (path.clone(), size, meta.and_then(|m| m.modified().ok()))
            })
            .collect();
        if self.built.as_ref().is_none_or(|built| built.of != of) {
            self.built = Some(Texts { of, patterns: Patterns::build(&ini), words: Words::build(&ini) });
            self.log = None;
        }
        // The blueprints only shape the text of a line, not what runs.
        let blueprints = ContractBlueprints::default();
        let check = Check { blueprints: &blueprints, has: &|_| false };
        if self.go_on(paths, &file, &check).is_none() {
            self.start(paths, &file, &check);
        }
        open_of(&self.live.stand())
    }

    /// The whole log, as at the start of the overlay.
    fn start(&mut self, paths: &Paths, file: &str, check: &Check) {
        self.live = Live::new();
        self.log = None;
        let Some(built) = &self.built else { return };
        // Taken before the reading: what the game writes meanwhile is read again, never left out.
        let Ok((head, size)) = head_of(file) else { return };
        let Ok(log) = StartLog::read(file) else { return };
        let mut out = Vec::new();
        self.live.count_from(built.words.clone(), file, log.lines());
        self.live.at_start_log(&log, &built.patterns, check, &hidden_load(paths), &mut out);
        self.log = Some(LogAt { path: file.to_string(), head, read: size });
    }

    /// What the log has got since the last reading; `None` where it is another log and all has to be read.
    fn go_on(&mut self, paths: &Paths, file: &str, check: &Check) -> Option<()> {
        let built = self.built.as_ref()?;
        let at = self.log.as_mut().filter(|at| at.path == file)?;
        let (head, size) = head_of(file).ok()?;
        if size < at.read || !head.starts_with(&at.head) {
            return None;
        }
        let mut log = std::fs::File::open(file).ok()?;
        log.seek(SeekFrom::Start(at.read)).ok()?;
        let mut new = Vec::new();
        log.take(size - at.read).read_to_end(&mut new).ok()?;
        // Only whole lines: the rest comes with the next reading.
        let whole = new.iter().rposition(|&b| b == b'\n').map_or(0, |end| end + 1);
        new.truncate(whole);
        at.read += whole as u64;
        let text = decode_ignore(&new);
        let (mut scan, shared) = SectionScan::new(built.patterns.clone());
        scan.scan(&text);
        let mut out = Vec::new();
        self.live.report(paths, &SectionScan::taken(&shared), &text, check, &mut out);
        Some(())
    }
}

/// The first bytes of a log and its size.
fn head_of(file: &str) -> io::Result<(Vec<u8>, u64)> {
    let log = std::fs::File::open(file)?;
    let size = log.metadata()?.len();
    let mut head = Vec::new();
    log.take(HEAD as u64).read_to_end(&mut head)?;
    Ok((head, size))
}

/// Keeps what runs for the main window; reports a failure.
pub fn save_open(paths: &Paths, open: &[Open]) {
    let entry = |o: &Open| {
        Value::Object(vec![
            ("titel".into(), Value::str(o.title.as_str())),
            ("vertrag".into(), Value::str(o.contract.as_deref().unwrap_or_default())),
            ("zahl".into(), Value::int(o.count as i64)),
            ("kopfgeld".into(), Value::Bool(o.bounty)),
        ])
    };
    let data = Value::Object(vec![("auftraege".into(), Value::Array(open.iter().map(entry).collect()))]);
    let text = jsonio::dumps(&data, Some(1), false);
    if let Err(e) = jsonio::write_text_atomic(&paths.app_file(OPEN_FILE), &text, Newline::Native) {
        crate::errors::record("contract_open.save", &e);
    }
}

/// What [`save_open`] kept; `None` without a readable file.
pub fn load_open(paths: &Paths) -> Option<Vec<Open>> {
    let Ok(Value::Object(data)) = jsonio::read_json(&paths.app_file(OPEN_FILE)) else { return None };
    let Some(Value::Array(entries)) = crate::mission_log::get(&data, "auftraege") else { return None };
    let open = |v: &Value| {
        let Value::Object(map) = v else { return None };
        let title = crate::mission_log::get(map, "titel")?.as_str()?.to_string();
        let count = crate::playtime::number(crate::mission_log::get(map, "zahl"))? as usize;
        let bounty = matches!(crate::mission_log::get(map, "kopfgeld"), Some(Value::Bool(true)));
        let contract = crate::mission_log::get(map, "vertrag").and_then(Value::as_str);
        let contract = contract.filter(|id| !id.is_empty()).map(str::to_string);
        Some(Open { title, contract, count, bounty })
    };
    Some(entries.iter().filter_map(open).collect())
}

/// What the thread tells the window.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// The whole state of the bar, not the change: it cannot drift apart.
    Stand(Vec<Line>),
    /// The contract is gone: the hint rows that belong to it go too.
    Gone(String),
    /// A hint row that belongs to the contract.
    Hint { text: Message, contract: String },
}

/// What the check needs: the catalog, and whether a blueprint is already in the collection.
pub struct Check<'a> {
    pub blueprints: &'a ContractBlueprints,
    pub has: &'a dyn Fn(&str) -> bool,
}

/// What the start of the overlay needs of the running Game.log.
trait StartText {
    /// The lines worth a look (it may hold more): the answers of the `*_from_text` functions come from them.
    fn lines(&self) -> &str;
    /// Whether the log holds any text.
    fn is_empty(&self) -> bool;
    /// [`server_change_silence`] for the whole log.
    fn silence(&self, mission_ids: &[String]) -> Silence;
}

/// A log given as one text.
struct WholeText<'a>(&'a str);

impl StartText for WholeText<'_> {
    fn lines(&self) -> &str {
        self.0
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn silence(&self, mission_ids: &[String]) -> Silence {
        server_change_silence(self.0, mission_ids)
    }
}

/// The lines of the running Game.log the start of the overlay keeps: the contract lines, the lines of the
/// objectives and markers, and the joins of the shard. The handle is searched in every piece.
static START_LINES: LazyLock<Regex> = LazyLock::new(|| {
    let literals: Vec<String> = TEXT_MARKERS
        .iter()
        .chain(&[crate::shard::JOIN_MARK])
        .chain(&bounty::TEXT_MARKERS)
        .map(|literal| regex::escape(literal))
        .collect();
    Regex::new(&literals.join("|")).expect("aus maskierten Teilen gebaut")
});

/// The running Game.log for the start of the overlay, read a piece at a time (see [`crate::logread`]): only the
/// lines worth a look stay in memory, whatever the size of the log. The ids of the missions are looked up in the
/// whole file by a second reading ([`server_change_silence`]), and only when something is open. Whether the helmet
/// is worn and the last ship are read along, their lines are not kept.
pub struct StartLog {
    path: String,
    lines: String,
    empty: bool,
    handle: HandleScan,
    helmet: Helmet,
    ship: Option<String>,
}

impl StartLog {
    /// Reads the log. An error is the one of opening or reading the file.
    pub fn read(path: &str) -> io::Result<StartLog> {
        let (mut lines, mut empty, mut handle) = (String::new(), true, HandleScan::default());
        let (mut helmet, now) = (Helmet::default(), now_unix());
        let mut ship = None;
        logread::read_all(path, |bytes| {
            let piece = decode_ignore(bytes);
            empty &= piece.is_empty();
            handle.piece(&piece);
            helmet.take(&piece, handle.handle().as_deref(), now);
            ship = flugbuch::last_ship_in(&piece).or(ship.take());
            for line in candidate_lines(&piece, &START_LINES) {
                lines.push_str(line);
                lines.push('\n');
            }
        })?;
        Ok(StartLog { path: path.to_string(), lines, empty, handle, helmet, ship })
    }

    /// The class of the last ship of the log.
    pub fn ship(&self) -> Option<&str> {
        self.ship.as_deref()
    }

    /// Whether the helmet is worn at the end of the log, from the lines of the logged-in player.
    pub fn helmet(&self) -> &Helmet {
        &self.helmet
    }

    /// The lines worth a look, each ended by `\n`; the joins of the shard stand among them.
    pub fn lines(&self) -> &str {
        &self.lines
    }

    /// The handle the log names as logged in ([`account_from_text`](crate::logscan::account_from_text) of the
    /// whole log); the streamer mode learns it.
    pub fn handle(&self) -> Option<String> {
        self.handle.handle()
    }
}

impl StartText for StartLog {
    fn lines(&self) -> &str {
        &self.lines
    }

    fn is_empty(&self) -> bool {
        self.empty
    }

    fn silence(&self, mission_ids: &[String]) -> Silence {
        let mut scan = SilenceScan::new(mission_ids);
        // A log that cannot be read any more says nothing about the ids: no contract turns grey.
        match logread::read_all(&self.path, |bytes| scan.piece(&decode_ignore(bytes))) {
            Ok(()) => scan.finish(),
            Err(_) => (false, HashSet::new(), HashSet::new()),
        }
    }
}

/// The state of the running contracts.
#[derive(Default)]
pub struct Live {
    /// Seen in this run, against double messages.
    seen: HashSet<String>,
    /// What is running: title → line, in the order of the contracts.
    open: Vec<(String, Message)>,
    /// The only bridge when the end title does not fit the title of the acceptance.
    missions: MissionKeys,
    /// Title → the contract id from the log.
    contract_of: HashMap<String, String>,
    /// What a line was built with (contract id or none): a contract that
    /// arrives later has the line built again.
    line_source: HashMap<String, Option<String>>,
    /// Contracts that stayed silent after a change of server.
    unclear: HashSet<String>,
    /// Set when the game ends: the silent ones go.
    pub clear_unclear: bool,
    objectives: Objectives,
    /// The titles whose blueprints are all in the collection.
    complete: HashSet<String>,
    /// The payments per kill of the standing contracts of this session.
    bounty: Counter,
}

/// The line of a contract the catalog knows: for the bar, for the hint row, and whether every blueprint is had.
struct Built {
    bar: Message,
    hint: Message,
    complete: bool,
}

fn set_open(open: &mut Vec<(String, Message)>, title: &str, line: Message) {
    match open.iter_mut().find(|(t, _)| t == title) {
        Some(slot) => slot.1 = line,
        None => open.push((title.to_string(), line)),
    }
}

impl Live {
    pub fn new() -> Live {
        Live::default()
    }

    /// Is something running?
    pub fn is_empty(&self) -> bool {
        self.open.is_empty()
    }

    /// The titles of what is running, in order.
    pub fn titles(&self) -> Vec<String> {
        self.open.iter().map(|(t, _)| t.clone()).collect()
    }

    /// The one place that gives the state to the outside.
    pub fn stand(&self) -> Vec<Line> {
        let mut first: HashMap<&str, &str> = HashMap::new();
        for (id, title) in self.missions.iter() {
            first.entry(title.as_str()).or_insert(id.as_str());
        }
        self.open
            .iter()
            .map(|(title, text)| Line {
                title: title.clone(),
                contract: self.contract_of.get(title).cloned(),
                text: text.clone(),
                goals: self.objectives.open_for(first.get(title.as_str()).copied()),
                steps: self.objectives.progress_for(first.get(title.as_str()).copied()),
                grey: self.unclear.contains(title),
                count: self.missions.ids_of(title).len().max(1),
                complete: self.complete.contains(title),
                bounty: self.bounty.tally(title),
            })
            .collect()
    }

    fn ids_of(&self, title: &str) -> Vec<String> {
        self.missions.ids_of(title)
    }

    /// The line to a contract: with the blueprints if the catalog knows it.
    ///
    /// ⚠ Unknown: only the title is left. That is no promise, only the name the
    /// game writes into the log. A made-up blueprint figure would be worse than none.
    ///
    /// The bar names the contract alone, its head says it was accepted; the hint row among the finds keeps
    /// „Auftrag angenommen:“, there it is an event among others.
    fn line_for(&self, check: &Check, title: &str, plain: &str) -> Option<Built> {
        let contract = self.contract_of.get(plain).map(String::as_str);
        let (total, missing) = check.blueprints.check(title, check.has, contract)?;
        // ⚠ The fraction is the answer, not the total: „23/54“ says whether
        // there is still something to get.
        let have = total - missing.len();
        let head = tf("auftrag_zeile", &[("0", plain.into())]);
        // ⚠ From two missing on no names are given: a selection without value.
        let tail = match missing.as_slice() {
            [] => tf("auftrag_komplett", &[("0", have.into()), ("1", total.into())]),
            [one] => tf("auftrag_fehlt", &[("0", have.into()), ("1", total.into()), ("2", one.as_str().into())]),
            _ => tf("auftrag_stand", &[("0", have.into()), ("1", total.into())]),
        };
        let with =
            |head: &str| Message::Plain(tf("ov_a_zeile_mit", &[("0", head.into()), ("1", tail.as_str().into())]));
        Some(Built { bar: with(plain), hint: with(&head), complete: missing.is_empty() && total > 0 })
    }

    fn bare_line(plain: &str) -> Message {
        Message::Plain(plain.to_string())
    }

    /// Sets the line of `title` and whether all its blueprints are had.
    fn put(&mut self, title: &str, line: Message, complete: bool) {
        set_open(&mut self.open, title, line);
        if complete {
            self.complete.insert(title.to_string());
        } else {
            self.complete.remove(title);
        }
    }

    /// What is open according to the running Game.log, given as a whole text; the state only, no rows.
    pub fn at_start(
        &mut self,
        text: &str,
        patterns: &Patterns,
        check: &Check,
        hidden: &HashSet<String>,
        out: &mut Vec<Out>,
    ) {
        self.start(&WholeText(text), patterns, check, hidden, out);
    }

    /// [`at_start`](Self::at_start) for the log read a piece at a time: the same state as for the whole text.
    pub fn at_start_log(
        &mut self,
        log: &StartLog,
        patterns: &Patterns,
        check: &Check,
        hidden: &HashSet<String>,
        out: &mut Vec<Out>,
    ) {
        self.start(log, patterns, check, hidden, out);
    }

    fn start(
        &mut self,
        log: &dyn StartText,
        patterns: &Patterns,
        check: &Check,
        hidden: &HashSet<String>,
        out: &mut Vec<Out>,
    ) {
        let text = log.lines();
        self.bounty.text(text);
        let (open, missions) = state_from_text(text, patterns);
        // The ids too: when a contract ends later, the mission id is often the only link.
        for (id, key) in missions.iter() {
            self.missions.insert(id, key);
        }
        let by_mission = contracts_from_text(text);
        for (id, key) in missions.iter() {
            if let Some(contract) = by_mission.get(id) {
                self.contract_of.insert(key.clone(), contract.clone());
            }
        }
        self.objectives.absorb(&objective_events_from_text(text));
        for title in &open {
            let plain = clean(title);
            if plain.is_empty() {
                continue;
            }
            let ids: Vec<String> = missions.ids_of(&plain);
            if is_hidden(&ids, hidden) {
                continue;
            }
            // At the start nothing goes into the list of rows: only the state is set.
            self.seen.insert(plain.clone());
            self.line_source.insert(plain.clone(), self.contract_of.get(&plain).cloned());
            match self.line_for(check, title, &plain) {
                Some(built) => self.put(&plain, built.bar, built.complete),
                None => self.put(&plain, Live::bare_line(&plain), false),
            }
        }
        self.silence_by(!log.is_empty(), &|ids| log.silence(ids), out);
        if !self.open.is_empty() {
            out.push(Out::Stand(self.stand()));
        }
    }

    /// Marks contracts that stayed silent after a change of server and
    /// takes the mark away when one reports again. `text` is the text of the
    /// section when `None`.
    ///
    /// ⚠ A contract without mission id never turns grey.
    pub fn silence(&mut self, text: Option<&str>, section_text: &str, out: &mut Vec<Out>) -> bool {
        let text = text.unwrap_or(section_text);
        self.silence_by(!text.is_empty(), &|ids| server_change_silence(text, ids), out)
    }

    /// [`silence`](Self::silence) with the log given as whether it holds a text and the way to look the mission
    /// ids up in it ([`server_change_silence`]).
    fn silence_by(&mut self, has_text: bool, look_up: &dyn Fn(&[String]) -> Silence, out: &mut Vec<Out>) -> bool {
        let mut changed = false;
        if self.clear_unclear {
            self.clear_unclear = false;
            let mut gone: Vec<String> = self.unclear.iter().cloned().collect();
            gone.sort();
            for title in gone {
                if let Some(at) = self.open.iter().position(|(t, _)| *t == title) {
                    self.open.remove(at);
                    out.push(Out::Gone(title));
                    changed = true;
                }
            }
            self.unclear.clear();
        }
        if has_text && !self.open.is_empty() {
            let mut per_title: HashMap<String, Vec<String>> = HashMap::new();
            for (id, title) in self.missions.iter() {
                per_title.entry(title.clone()).or_default().push(id.clone());
            }
            let all: Vec<String> = per_title.values().flatten().cloned().collect();
            let (changed_server, silent, reported) = look_up(&all);
            for (title, _) in &self.open {
                let ids = per_title.get(title).cloned().unwrap_or_default();
                if ids.is_empty() {
                    continue;
                }
                if changed_server && ids.iter().all(|i| silent.contains(i)) {
                    if self.unclear.insert(title.clone()) {
                        changed = true;
                    }
                } else if self.unclear.contains(title) && ids.iter().any(|i| reported.contains(i)) {
                    self.unclear.remove(title);
                    changed = true;
                }
            }
        }
        let open: HashSet<&String> = self.open.iter().map(|(t, _)| t).collect();
        self.unclear.retain(|t| open.contains(t));
        if changed {
            out.push(Out::Stand(self.stand()));
        }
        changed
    }

    /// Takes a contract out of the display by hand.
    ///
    /// ⚠ The game does not report every loss: a contract is gone through a
    /// fault of the game without an end in the log. The player knows. The
    /// title stays in `seen` so it does not come back with the next section;
    /// the mission ids go into the file so it stays away after a restart.
    pub fn hide(&mut self, paths: &Paths, title: &str, out: &mut Vec<Out>) {
        hidden_add(paths, &self.ids_of(title));
        self.unclear.remove(title);
        if let Some(at) = self.open.iter().position(|(t, _)| t == title) {
            self.open.remove(at);
            out.push(Out::Stand(self.stand()));
        }
        // Also when it was gone from the bar already: the hint row may still stand.
        out.push(Out::Gone(title.to_string()));
    }

    /// Takes the hiding back: the mission ids of the contract leave the file and the title may show again.
    /// The bar is built anew from the log by the caller (`reset`), which finds the contract if it still runs.
    /// False when the ids could not be taken out of the file.
    ///
    /// ⚠ Not in 4.12 (a hidden contract stayed hidden); asked for by the rules of the surface
    /// (a deletion is undone, not asked about).
    pub fn unhide(&mut self, paths: &Paths, title: &str) -> bool {
        let done = hidden_remove(paths, &self.ids_of(title));
        self.seen.remove(title);
        done
    }

    /// For each accepted contract say whether blueprints are in it, and take
    /// the ended ones away. `section_text` is the text of the new section.
    ///
    /// ⚠ Where the catalog does not know the contract, nothing is claimed.
    pub fn report(&mut self, paths: &Paths, section: &Section, section_text: &str, check: &Check, out: &mut Vec<Out>) {
        let before = self.bounty.tallies().clone();
        self.bounty.text(section_text);
        let paid = *self.bounty.tallies() != before;
        self.report_contracts(paths, section, section_text, check, out);
        // A payment changes no contract: the bar is told all the same.
        if paid && !self.open.is_empty() && !out.iter().any(|o| matches!(o, Out::Stand(_))) {
            out.push(Out::Stand(self.stand()));
        }
    }

    /// Starts the count of the payments per kill anew, with the logs that lead up to the running one read first:
    /// a game closed without leaving keeps its contracts for a while.
    pub fn count_from(&mut self, words: Words, game_log: &str, lines: &str) {
        self.bounty = Counter::new(words);
        let Some(start) = bounty::log_start(lines) else { return };
        for path in bounty::earlier_logs(std::path::Path::new(game_log), start) {
            if let Ok(bytes) = std::fs::read(path) {
                self.bounty.text(&decode_ignore(&bytes));
            }
        }
    }

    fn report_contracts(
        &mut self,
        paths: &Paths,
        section: &Section,
        section_text: &str,
        check: &Check,
        out: &mut Vec<Out>,
    ) {
        // First the objectives: they change without the list of contracts moving.
        let goals_new = self.objectives.absorb(&section.objectives);
        if section.events.is_empty() {
            if goals_new && !self.open.is_empty() {
                out.push(Out::Stand(self.stand()));
            }
            self.silence(None, section_text, out);
            return;
        }
        let mut changed = false;
        // ⚠ In the order of the log, not all ends first: what is open at the
        // end of the section is shown; what had an end last is not.
        let mut now_open: Vec<(String, String)> = Vec::new();
        for event in &section.events {
            if event.kind == Kind::Left {
                // Leaving the world clears everything, before any title is looked at.
                now_open.clear();
                self.unclear.clear();
                let all: Vec<String> = self.open.drain(..).map(|(t, _)| t).collect();
                for title in all {
                    out.push(Out::Gone(title.clone()));
                    changed = true;
                    // The same contract shows again when it is accepted again after the next login.
                    self.seen.remove(&title);
                }
                let ids: Vec<String> = self.missions.iter().map(|(i, _)| i.clone()).collect();
                for id in ids {
                    self.objectives.forget(&id);
                    self.missions.remove(&id);
                }
                continue;
            }
            let plain = clean(&event.title);
            if event.kind == Kind::Accept {
                // An acceptance without a title is worthless.
                if plain.is_empty() {
                    continue;
                }
                match now_open.iter_mut().find(|(p, _)| *p == plain) {
                    Some(slot) => slot.1 = event.title.clone(),
                    None => now_open.push((plain.clone(), event.title.clone())),
                }
                if !event.mission_id.is_empty() {
                    // A further contract of a title that runs already raises its count.
                    changed |= self.missions.get(&event.mission_id).is_none();
                    self.missions.insert(&event.mission_id, &plain);
                    if let Some(contract) = section.markers.get(&event.mission_id).filter(|c| !c.is_empty()) {
                        self.contract_of.insert(plain.clone(), contract.clone());
                    }
                }
                continue;
            }
            // An end may be without title, but not without id: nothing is guessed.
            if plain.is_empty() && event.mission_id.is_empty() {
                continue;
            }
            let known: Vec<&str> =
                self.open.iter().map(|(t, _)| t.as_str()).chain(now_open.iter().map(|(t, _)| t.as_str())).collect();
            let gone = which_ended(&plain, &event.mission_id, &event.objective_id, known, self.missions.as_map());
            let Some(gone) = gone else { continue };
            let (title_gone, ids) = end_missions(&gone, &event.mission_id, &mut self.missions);
            for id in ids {
                self.objectives.forget(&id);
            }
            if !title_gone {
                // Another contract of the same title runs on: only its count goes down.
                changed = true;
                continue;
            }
            now_open.retain(|(p, _)| *p != gone);
            self.unclear.remove(&gone);
            if let Some(at) = self.open.iter().position(|(t, _)| *t == gone) {
                self.open.remove(at);
                changed = true;
            }
            out.push(Out::Gone(gone.clone()));
            self.seen.remove(&gone);
        }

        let hidden = if now_open.is_empty() { HashSet::new() } else { hidden_load(paths) };
        for (plain, title) in &now_open {
            if is_hidden(&self.ids_of(plain), &hidden) {
                continue;
            }
            if !self.open.iter().any(|(t, _)| t == plain) {
                // The bare title is no promise; it may lead if the catalog does not know the mission.
                self.put(plain, Live::bare_line(plain), false);
                changed = true;
                crate::usage::count_event("auftrag_erkannt");
                crate::usage::count_setup("erste_erkennung");
            }
            // ⚠ A contract that arrives later has the line built again: the
            // shared message carries the null id and finds none, so the line
            // would stand on the rough figure for ever.
            let source = self.contract_of.get(plain).cloned();
            if self.seen.contains(plain) && self.line_source.get(plain).and_then(Clone::clone) == source {
                continue;
            }
            self.seen.insert(plain.clone());
            self.line_source.insert(plain.clone(), source);
            let Some(built) = self.line_for(check, title, plain) else { continue };
            self.put(plain, built.bar, built.complete);
            changed = true;
            // First the bar, then the hint: the other way round the window knows nothing yet.
            out.push(Out::Stand(self.stand()));
            out.push(Out::Hint { text: built.hint, contract: plain.clone() });
        }
        if changed || goals_new {
            out.push(Out::Stand(self.stand()));
        }
        self.silence(None, section_text, out);
    }

    /// Everything once more from the log: the state is dropped and read again.
    /// Returns the titles that were running before.
    pub fn reset(&mut self) -> Vec<String> {
        let before = self.titles();
        self.open.clear();
        self.missions.clear();
        self.contract_of.clear();
        self.line_source.clear();
        self.unclear.clear();
        self.complete.clear();
        self.objectives = Objectives::default();
        before
    }

    /// After a new reading: what is no longer running is told, and an empty
    /// bar is told too, otherwise an old list would stand.
    pub fn after_reset(&self, before: &[String], out: &mut Vec<Out>) {
        for title in before {
            if !self.open.iter().any(|(t, _)| t == title) {
                out.push(Out::Gone(title.clone()));
            }
        }
        if self.open.is_empty() {
            out.push(Out::Stand(Vec::new()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::{Choice, set_thread_language};

    fn patterns() -> Patterns {
        Patterns::of(&crate::contracts::start_phrases(&[]), &crate::contracts::end_phrases(&[]))
    }

    fn line(phrase: &str, title: &str, mission: &str, objective: &str) -> String {
        format!(
            "<2026-10-01T10:00:00.000Z> [Notice] <SHUDEvent_OnNotification> Added notification \"{phrase}: {title}: \" [1] MissionId: [{mission}], ObjectiveId: [{objective}]\n"
        )
    }

    fn blueprints() -> ContractBlueprints {
        let mut missions = HashMap::new();
        missions.insert("Key_One".to_string(), vec!["A".to_string(), "B".to_string(), "C".to_string()]);
        // One folder for each call: the tests run side by side.
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("versekit-live-ini-{}-{n}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).expect("Ordner");
        let ini = dir.join("global.ini");
        std::fs::write(&ini, "Key_One=Hunt the Target\n").expect("ini");
        let known: HashSet<String> = missions.keys().cloned().collect();
        let index = crate::mission_log::ContractIndex::build(std::slice::from_ref(&ini), &known);
        let _ = std::fs::remove_dir_all(&dir);
        ContractBlueprints { index, missions, definitions: HashMap::new() }
    }

    fn paths(name: &str) -> (Paths, std::path::PathBuf) {
        use crate::pypath::Flavor;
        let dir = std::env::temp_dir().join(format!("versekit-live-{}-{name}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("Ordner");
        let home = dir.to_string_lossy().into_owned();
        let host = crate::paths::Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, home.as_str())], &home);
        (Paths::new(host), dir)
    }

    /// Reading only what is new gives what a reading of the whole log gives; another log starts over.
    #[test]
    fn the_reader_of_the_main_window_goes_on_where_it_stopped() {
        use crate::pypath::Flavor;
        set_thread_language(Choice::De);
        let (_, dir) = paths("weiterlesen");
        let game = dir.join("LIVE");
        std::fs::create_dir_all(&game).expect("Ordner");
        let file = game.join("Game.log");
        let (home, folder) = (dir.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
        let vars = [(crate::envvars::ENV_HOME, home.as_str()), (crate::paths::ENV_INSTALL_DIR, folder.as_str())];
        let paths = Paths::new(crate::paths::Host::new(Flavor::native(), &vars, &home));
        let mut reader = OpenReader::default();
        let mut log = String::new();
        let mut step = |add: &str, expected: usize| {
            log.push_str(add);
            std::fs::write(&file, &log).expect("Log");
            let read = reader.read(&paths);
            assert_eq!(count(&read), expected, "{add:?}");
            assert_eq!(read, OpenReader::default().read(&paths), "as read as a whole: {add:?}");
        };
        step(&line("Auftrag angenommen", "Hunt", "m1", ""), 1);
        step(&line("Auftrag angenommen", "Haul", "m2", ""), 2);
        step(&line("Auftrag abgeschlossen", "Hunt", "m1", ""), 1);
        // A line not yet written to its end waits.
        let next = line("Auftrag angenommen", "Mine", "m3", "");
        let cut = next.find("Mine").expect("title") + 2;
        std::fs::write(&file, format!("{log}{}", &next[..cut])).expect("Log");
        assert_eq!(count(&reader.read(&paths)), 1);
        std::fs::write(&file, format!("{log}{next}")).expect("Log");
        assert_eq!(count(&reader.read(&paths)), 2);
        // The next session writes a new log.
        std::fs::write(&file, "<2026-10-02T10:00:00.000Z> OnClientSpawned\n").expect("Log");
        assert_eq!(count(&reader.read(&paths)), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    fn section_of(text: &str) -> Section {
        let (mut scan, shared) = SectionScan::new(patterns());
        scan.scan(text);
        SectionScan::taken(&shared)
    }

    #[test]
    fn an_accepted_contract_gets_its_line_and_goes_with_its_end() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("annahme");
        let catalog = blueprints();
        let have = |n: &str| n == "A";
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let text = line("Auftrag angenommen", "Hunt the Target", "m1", "");
        let mut out = Vec::new();
        live.report(&paths, &section_of(&text), &text, &check, &mut out);
        let Out::Stand(lines) = &out[0] else { panic!("{out:?}") };
        // The head of the bar says it was accepted: the line names the contract alone.
        assert_eq!(lines[0].text.render(), "Hunt the Target  →  Baupläne 1/3");
        assert!(!lines[0].complete);
        // Among the finds the hint row keeps the event.
        assert!(
            matches!(&out[1], Out::Hint { text, contract } if contract == "Hunt the Target"
                && text.render() == "Auftrag angenommen: Hunt the Target  →  Baupläne 1/3"),
            "{out:?}"
        );
        // The same message again says nothing.
        let mut out = Vec::new();
        live.report(&paths, &section_of(&text), &text, &check, &mut out);
        assert!(out.is_empty(), "{out:?}");
        // The end takes it away and tells the rows.
        let end = line("Auftrag abgeschlossen", "Hunt the Target", "m1", "");
        let mut out = Vec::new();
        live.report(&paths, &section_of(&end), &end, &check, &mut out);
        assert_eq!(out[0], Out::Gone("Hunt the Target".into()));
        assert!(live.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Two contracts of the same title: one line with the count 2, and the end of one leaves the other standing.
    #[test]
    fn two_contracts_of_the_same_title_count_twice_and_end_one_by_one() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("zwillinge");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let text = format!(
            "{}{}{}",
            line("Auftrag angenommen", "Silent Strike", "8bbc", ""),
            line("Auftrag angenommen", "Silent Strike", "fa4a", ""),
            line("Auftrag angenommen", "Ambush Op", "c4d8", ""),
        );
        live.report(&paths, &section_of(&text), &text, &check, &mut Vec::new());
        let lines = live.stand();
        assert_eq!(lines.len(), 2, "one line per title");
        assert_eq!(lines[0].count, 2);
        assert_eq!(running(&lines), 3, "the head counts contracts, not lines");
        // One of the two fails, reported twice (`EndMission` and the message): the line stays with one, nothing
        // tells the rows it is gone.
        let fail = format!(
            "<2026-10-01T10:00:00.000Z> [Notice] <EndMission> Ending mission for player. MissionId[8bbc] Player[X] CompletionType[Fail]\n{}",
            line("Auftrag fehlgeschlagen", "Silent Strike", "8bbc", "")
        );
        let mut out = Vec::new();
        live.report(&paths, &section_of(&fail), &fail, &check, &mut out);
        assert!(!out.iter().any(|o| matches!(o, Out::Gone(_))), "{out:?}");
        let lines = live.stand();
        assert_eq!((lines.len(), lines[0].count, running(&lines)), (2, 1, 2));
        // Its own end takes the second one away.
        let end = line("Auftrag abgeschlossen", "Silent Strike", "fa4a", "");
        let mut out = Vec::new();
        live.report(&paths, &section_of(&end), &end, &check, &mut out);
        assert!(out.contains(&Out::Gone("Silent Strike".into())), "{out:?}");
        assert_eq!(running(&live.stand()), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Contracts of a title that runs already, accepted one after the other: each gives a new state with its count.
    #[test]
    fn a_further_contract_of_a_running_title_raises_the_count_at_once() {
        let (paths, dir) = paths("nacheinander");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let accepted =
            [("Large Supply", "a1"), ("Medium Supply", "b1"), ("Medium Supply", "b2"), ("Large Supply", "a2")];
        for (at, (title, id)) in accepted.into_iter().enumerate() {
            let text = line("Auftrag angenommen", title, id, "");
            let mut out = Vec::new();
            live.report(&paths, &section_of(&text), &text, &check, &mut out);
            let shown = out.iter().rev().find_map(|o| match o {
                Out::Stand(lines) => Some(running(lines)),
                _ => None,
            });
            assert_eq!(shown, Some(at + 1), "after {title} {id}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The main window counts a running contract by the id the overlay knows: it goes through the file.
    #[test]
    fn the_contract_behind_a_line_reaches_the_main_window() {
        let (paths, dir) = paths("vertrag");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let text = format!(
            "<2026-10-01T10:00:00.000Z> CreateMarker missionId [a1] contractDefinitionId[fb3c]\n{}{}",
            line("Auftrag angenommen", "Hunt the Target", "a1", ""),
            line("Auftrag angenommen", "Something Else", "b2", ""),
        );
        live.report(&paths, &section_of(&text), &text, &check, &mut Vec::new());
        save_open(&paths, &open_of(&live.stand()));
        let ids: Vec<Option<String>> = load_open(&paths).expect("file").into_iter().map(|o| o.contract).collect();
        assert_eq!(ids, [Some("fb3c".to_string()), None]);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Behind a contract the blueprints count by its id, so one without a reward shows none; its current objective
    /// stands there all the same.
    #[test]
    fn behind_a_contract_the_id_counts_the_blueprints_and_leaves_the_objective_alone() {
        set_thread_language(Choice::De);
        let mut catalog = blueprints();
        catalog.definitions =
            HashMap::from([("aaaa".to_string(), Vec::new()), ("bbbb".to_string(), vec!["X".into(), "Y".into()])]);
        for (contract, expected) in [("aaaa", "Hunt the Target"), ("bbbb", "Hunt the Target  →  Baupläne 0/2")] {
            let (paths, dir) = paths(contract);
            let have = |_: &str| false;
            let check = Check { blueprints: &catalog, has: &have };
            let mut live = Live::new();
            let text = format!(
                "<2026-10-01T10:00:00.000Z> CreateMarker missionId [a1] contractDefinitionId[{contract}]\n{}",
                line("Auftrag angenommen", "Hunt the Target", "a1", ""),
            );
            live.report(&paths, &section_of(&text), &text, &check, &mut Vec::new());
            let mut shown = live.stand().remove(0);
            shown.goals = vec!["Ziel finden".into()];
            assert_eq!(shown.shown(Behind::Blueprints), expected);
            assert_eq!(shown.shown(Behind::Objective), "Hunt the Target  →  Ziel finden");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn an_unknown_contract_stays_a_bare_title() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("unbekannt");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let text = line("Auftrag angenommen", "Something Else", "m2", "");
        let mut out = Vec::new();
        live.report(&paths, &section_of(&text), &text, &check, &mut out);
        let Some(Out::Stand(lines)) = out.last() else { panic!("{out:?}") };
        assert_eq!(lines[0].text.render(), "Something Else");
        assert!(!lines[0].complete, "nothing known is nothing complete");
        assert!(!out.iter().any(|o| matches!(o, Out::Hint { .. })), "no hint for what the catalog does not know");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A contract whose blueprints are all had is marked complete, in English too, and loses the mark when one
    /// is missing again (a new reading of the collection).
    #[test]
    fn a_contract_with_every_blueprint_had_is_complete() {
        for (choice, said) in [(Choice::De, "Hunt the Target  →  "), (Choice::En, "Hunt the Target  →  ")] {
            set_thread_language(choice);
            let (paths, dir) = paths(&format!("komplett-{choice:?}"));
            let catalog = blueprints();
            let all = |_: &str| true;
            let mut live = Live::new();
            let text = line("Auftrag angenommen", "Hunt the Target", "m1", "");
            live.report(&paths, &section_of(&text), &text, &Check { blueprints: &catalog, has: &all }, &mut Vec::new());
            let lines = live.stand();
            assert!(lines[0].complete, "{lines:?}");
            let shown = lines[0].text.render();
            assert!(shown.starts_with(said) && shown.contains("3/3"), "{shown}");
            // Read anew without one of them: open again.
            let before = live.reset();
            let some = |n: &str| n != "C";
            let check = Check { blueprints: &catalog, has: &some };
            live.at_start(&text, &patterns(), &check, &HashSet::new(), &mut Vec::new());
            live.after_reset(&before, &mut Vec::new());
            assert!(!live.stand()[0].complete, "{:?}", live.stand());
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn a_silent_end_leaving_the_world_and_hiding_by_hand() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("weg");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let text = line("Auftrag angenommen", "Hunt the Target", "m1", "");
        live.report(&paths, &section_of(&text), &text, &check, &mut Vec::new());
        // Hidden by hand: out of the bar, the id in the file, gone for the rows.
        let mut out = Vec::new();
        live.hide(&paths, "Hunt the Target", &mut out);
        assert_eq!(out, [Out::Stand(Vec::new()), Out::Gone("Hunt the Target".into())]);
        assert!(hidden_load(&paths).contains("m1"));
        // Accepted again with the same id: it stays away.
        let mut other = Live::new();
        let mut out = Vec::new();
        other.report(&paths, &section_of(&text), &text, &check, &mut out);
        assert!(other.is_empty(), "{out:?}");
        // Leaving the world clears what is open.
        let again = line("Auftrag angenommen", "Hunt the Target", "m9", "");
        let mut third = Live::new();
        third.report(&paths, &section_of(&again), &again, &check, &mut Vec::new());
        let left = "<2026-10-01T10:00:01.000Z> [CSessionManager::RequestFrontEnd] Started - Reason\n";
        let mut out = Vec::new();
        third.report(&paths, &section_of(left), left, &check, &mut out);
        assert_eq!(out[0], Out::Gone("Hunt the Target".into()));
        assert!(third.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn taking_the_hiding_back_lets_the_contract_show_again() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("zurueck");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let text = line("Auftrag angenommen", "Hunt the Target", "m1", "");
        live.report(&paths, &section_of(&text), &text, &check, &mut Vec::new());
        live.hide(&paths, "Hunt the Target", &mut Vec::new());
        assert!(hidden_load(&paths).contains("m1"));
        // Taken back: the id is out of the file, and a contract accepted with that id shows again.
        assert!(live.unhide(&paths, "Hunt the Target"));
        assert!(!hidden_load(&paths).contains("m1"), "the id is out of the file");
        let mut other = Live::new();
        other.report(&paths, &section_of(&text), &text, &check, &mut Vec::new());
        assert!(!other.is_empty(), "the contract shows again");
        // A title that was never hidden: nothing to do, nothing broken.
        assert!(live.unhide(&paths, "Unknown"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn taking_ids_out_keeps_foreign_entries_and_the_others() {
        let (paths, dir) = paths("fremd-raus");
        let file = paths.app_file(HIDDEN_FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().expect("Ordner")).expect("anlegen");
        std::fs::write(&file, "{\"version\": 1, \"ids\": [\"alt\", 7, \"m1\", \"m2\"]}").expect("schreiben");
        assert!(hidden_remove(&paths, &["m1".to_string(), String::new()]));
        let text = std::fs::read_to_string(&file).expect("lesen");
        assert!(!text.contains("m1"), "{text}");
        assert!(text.contains("\"alt\"") && text.contains('7') && text.contains("\"m2\""), "{text}");
        // Without a file there is nothing to take out, and none is made.
        let _ = std::fs::remove_file(&file);
        assert!(hidden_remove(&paths, &["m1".to_string()]));
        assert!(!std::path::Path::new(&file).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn hiding_keeps_foreign_entries_and_writes_ascii_only() {
        let (paths, dir) = paths("fremd");
        let file = paths.app_file(HIDDEN_FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().expect("Ordner")).expect("anlegen");
        std::fs::write(&file, "{\"version\": 1, \"ids\": [\"alt\", 7]}").expect("schreiben");
        assert!(hidden_add(&paths, &["neu-\u{e4}".to_string()]));
        let text = std::fs::read_to_string(&file).expect("lesen");
        assert!(text.is_ascii(), "the file holds non-ASCII: {text}");
        assert!(text.contains("neu-\\u00e4"), "{text}");
        assert!(text.contains("\"alt\"") && text.contains('7'), "foreign entries lost: {text}");
        let known = hidden_load(&paths);
        assert!(known.contains("alt") && known.contains("neu-\u{e4}"), "{known:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The objectives of the log as the overlay and the Stream Deck get them: without the placeholders the game left,
    /// an objective that is nothing else is left out, and two that read the same stand once.
    #[test]
    fn an_objective_of_the_log_is_shown_without_unfilled_placeholders() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("platzhalter");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let accept = line("Auftrag angenommen", "Hunt the Target", "m1", "");
        live.report(&paths, &section_of(&accept), &accept, &check, &mut Vec::new());
        let mut goals = String::new();
        for (at, wording) in ["Besiegte Wellen: %ls", "%ls", "Besiegte Wellen %ls"].iter().enumerate() {
            goals.push_str(&format!(
                "<2026-10-01T10:00:00.000Z> <ObjectiveUpserted> x mission_id m1 - objective_id 0123abcd-{at} - state MISSION_OBJECTIVE_STATE_INPROGRESS - flags=ShowInLog y\n\
                 <2026-10-01T10:00:01.000Z> Added notification \"Neues Ziel: {wording}: \" [1] MissionId: [m1], ObjectiveId: [0123abcd-{at}]\n"
            ));
        }
        let mut out = Vec::new();
        live.report(&paths, &section_of(&goals), &goals, &check, &mut out);
        let Some(Out::Stand(lines)) = out.last() else { panic!("{out:?}") };
        assert_eq!(lines[0].goals, ["Besiegte Wellen"]);
        assert_eq!(crate::streamdeck::contracts_value(lines)[0]["schritt"], "Besiegte Wellen");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn objectives_and_the_silence_after_a_change_of_server() {
        set_thread_language(Choice::De);
        let (paths, dir) = paths("ziele");
        let catalog = blueprints();
        let have = |_: &str| false;
        let check = Check { blueprints: &catalog, has: &have };
        let mut live = Live::new();
        let accept = line("Auftrag angenommen", "Hunt the Target", "m1", "");
        live.report(&paths, &section_of(&accept), &accept, &check, &mut Vec::new());
        let goal = "<2026-10-01T10:00:00.000Z> <ObjectiveUpserted> x mission_id m1 - objective_id 0123abcd-1 - state MISSION_OBJECTIVE_STATE_INPROGRESS - flags=ShowInLog y\n\
                    <2026-10-01T10:00:01.000Z> Added notification \"Neues Ziel: Fliege los: \" [1] MissionId: [m1], ObjectiveId: [0123abcd-1]\n";
        let mut out = Vec::new();
        live.report(&paths, &section_of(goal), goal, &check, &mut out);
        let Some(Out::Stand(lines)) = out.last() else { panic!("{out:?}") };
        assert_eq!(lines[0].goals, ["Fliege los"]);
        // A change of server and nothing from m1 afterwards: grey.
        let change = "<2026-10-01T10:05:00.000Z> <Change Server Start>\n<2026-10-01T10:05:01.000Z> something else\n";
        let mut out = Vec::new();
        live.report(&paths, &section_of(change), change, &check, &mut out);
        let Some(Out::Stand(lines)) = out.last() else { panic!("{out:?}") };
        assert!(lines[0].grey);
        // It reports again: normal.
        let back = "<2026-10-01T10:06:00.000Z> blah m1 blah\n";
        let mut out = Vec::new();
        live.report(&paths, &section_of(back), back, &check, &mut out);
        let Some(Out::Stand(lines)) = out.last() else { panic!("{out:?}") };
        assert!(!lines[0].grey);
        // The game ends: the grey ones go.
        let mut out = Vec::new();
        live.report(&paths, &section_of(change), change, &check, &mut out);
        live.clear_unclear = true;
        let mut out = Vec::new();
        live.report(&paths, &section_of(""), "", &check, &mut out);
        assert!(live.is_empty(), "{out:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Behind a contract stands either its blueprints or the objective open now, never made up: without a wording of
    /// the game, and while the contract is silent, the title stands alone.
    #[test]
    fn behind_a_contract_stand_its_blueprints_or_the_current_objective() {
        set_thread_language(Choice::De);
        let mut line = Line {
            title: "Rattennest".into(),
            text: Message::Plain("Rattennest  →  Baupläne 1/3".into()),
            goals: vec!["Barge abholen".into(), "Barge abliefern".into(), "Zurückkehren".into()],
            steps: None,
            grey: false,
            count: 1,
            complete: false,
            bounty: None,
            contract: None,
        };
        let (blueprints, objective) = (Behind::Blueprints, Behind::Objective);
        assert_eq!(line.shown(blueprints), "Rattennest  →  Baupläne 1/3");
        assert_eq!(line.goals_below(blueprints).len(), 3);
        assert_eq!(line.further_goals(blueprints), 0);
        assert_eq!(line.shown(objective), "Rattennest  →  Barge abholen");
        assert!(line.goals_below(objective).is_empty(), "the objective stands in the line itself");
        assert_eq!(line.further_goals(objective), 2);
        assert_eq!(line.current_goal(), Some("Barge abholen"));
        line.grey = true;
        assert_eq!((line.shown(objective).as_str(), line.further_goals(objective)), ("Rattennest", 0));
        line.grey = false;
        line.goals.clear();
        assert_eq!((line.shown(objective).as_str(), line.further_goals(objective)), ("Rattennest", 0));
        for behind in Behind::ALL {
            assert_eq!(Behind::of(Some(behind.saved())), behind);
        }
        assert_eq!(Behind::of(None), Behind::Blueprints);
        assert_eq!(Behind::of(Some("beides")), Behind::Blueprints);
    }
}
