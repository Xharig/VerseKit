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

//! The block "Missing bindings" of the page "Steuerung": bindings of actions a patch moved to another group that the
//! binding file of this channel does not hold (the doors of 5.0), with the place they can be taken from, the list of
//! what would go in and the button that carries them over. The logic is [`versekit_core::joysticks_carry`]; this
//! part looks in a thread of its own, draws and says what the player asked for.
//!
//! The same look feeds the blocks "Remembered state" and "Changed factory keys"
//! ([`versekit_core::joysticks_memory`]) and the way back after a carry-over.

use std::sync::mpsc::{self, Receiver};

use egui::Ui;
use versekit_core::joysticks_carry::{self as carry, Source};
use versekit_core::joysticks_memory::{self as memory, Changed, Found};
use versekit_core::joysticks_mode as mode;
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;

use crate::joysticks_list::Names;
use crate::joysticks_page::{GAP, LINE_GAP, block_title, small};
use crate::key_map_page::action_name;
use crate::settings::Said;
use crate::widgets::{self, ButtonKind};

/// How often the files are looked at again, in seconds.
const EVERY: f64 = 15.0;
/// How many actions the list names before it says how many more there are.
const SHOWN: usize = 8;

/// The bindings of sticks that are missing after a patch: how many the card "Fehlende Belegungen übernehmen"
/// counts, and which of them lie on a stick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StickLost {
    /// The count of the card (the same number, not a second count).
    pub total: usize,
    /// (number of the stick, input as the game writes it, technical name of the action).
    pub lines: Vec<(i64, String, String)>,
    /// Own lines of the stick the game does not know in the `actionmap` they stand in (same shape as `lines`).
    pub unknown: Vec<(i64, String, String)>,
}

/// What the block keeps.
#[derive(Default)]
pub struct CarryState {
    found: Vec<Source>,
    /// What the memory says about the channel; `None` before the first look.
    memory: Option<Found>,
    looked: bool,
    remind: bool,
    /// The keys of the player's an older version took (nothing once he decided) and what they are measured against.
    taken: Vec<carry::Gap>,
    taken_target: std::sync::Arc<[carry::Held]>,
    modes: Vec<(mode::ModeLine, mode::Behaviour)>,
    job: Option<Receiver<Look>>,
    looked_at: Option<f64>,
    /// The rows the player took the tick off: (key of the place, action).
    off: std::collections::BTreeSet<(String, String)>,
    /// The place the player chose in the list of places (by [`source_key`]); `None` for the one that is preferred.
    picked: Option<String>,
    /// The changed factory keys the player ticked to keep the old key of.
    keep: std::collections::BTreeSet<String>,
    /// The last change this block made, as long as it can be taken back.
    undo: Option<memory::Undo>,
    /// Whether the folded lines are open (the pictures of the examples).
    unfold: bool,
}

/// What the player asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CarryAct {
    /// Carry over what the place with this number holds.
    Carry(usize),
    /// Put back what the keys put in for the deck changed in the place with this number.
    CarryDeck(usize),
    /// Keep the state of the file as it is now (asked first where one is kept already).
    Remember,
    /// Put the ticked old factory keys back as own bindings.
    KeepOld,
    /// Write the line that another action holds: row `at` of the held-back lines of the place `index`, beside the
    /// holder's line (`replace` off) or instead of it (on).
    Share { index: usize, at: usize, replace: bool },
    /// Set the line `at` of the list "Tap or press" to the press (`true`) or back to the factory setting (`false`).
    SetMode { at: usize, press: bool },
    /// Put back the keys an older version took.
    TakenBack,
    /// Leave the keys an older version took as they are, and do not ask again.
    TakenLeave,
    /// Take the last change of these blocks back.
    Undo,
    /// Switch the reminder after a patch.
    Remind(bool),
}

/// What a look finds.
#[derive(Default)]
pub struct Look {
    pub sources: Vec<Source>,
    pub memory: Option<Found>,
    /// Whether the player wants to be reminded after a patch.
    pub remind: bool,
    /// The keys of the player's an older version took, and the own bindings of the file they are measured against.
    pub taken: Vec<carry::Gap>,
    pub taken_target: std::sync::Arc<[carry::Held]>,
    /// The lines worth a look for tap or press.
    pub modes: Vec<(mode::ModeLine, mode::Behaviour)>,
}

/// The places the missing bindings can be taken from and what the memory says, as the game of `paths` has them. The
/// lines of the remembered state that are lost are one more place.
pub fn look(paths: &Paths) -> Look {
    let mut sources = versekit_gamedata::control_profile::carry_sources(paths);
    let memory = versekit_gamedata::control_profile::memory_look(paths);
    if let Some(found) = &memory
        && let Some((stamp, compare)) = &found.remembered
    {
        let source = Source {
            channel: found.channel.clone(),
            origin: carry::Origin::Remembered(stamp.clone()),
            own: true,
            gaps: compare.gaps.clone(),
            target: std::sync::Arc::clone(&compare.target),
            deck: versekit_core::streamdeck_fill::deck_changed(paths),
        };
        if source.lost() > 0 || !source.by_deck().is_empty() {
            sources.push(source);
        }
    }
    let own = memory::own_now(paths).unwrap_or_default();
    Look {
        sources: carry::arrange(sources),
        memory,
        remind: paths.setting_bool(crate::joysticks_remind::SETTING, true),
        taken: versekit_core::streamdeck_fill::taken(paths, &own),
        taken_target: own.into(),
        modes: mode::look(paths, &versekit_gamedata::control_profile::profile(paths)),
    }
}

/// Writes `chosen` of `source` and notes the keyboard lines put back as the player's own choice, which the bar of the
/// deck leaves alone; gives what to say and, where something was written, what takes it back.
fn carry_gaps(paths: &Paths, source: &Source, chosen: &[&carry::Gap]) -> (Said, Option<Option<memory::Undo>>) {
    match carry::restore(paths, chosen, None, None) {
        Ok((done, written)) => {
            let lines: Vec<(String, String)> = carry::resolve(&source.target, chosen)
                .applied
                .iter()
                .map(|(gap, line)| (chosen[*gap].action.clone(), line.clone()))
                .collect();
            versekit_core::streamdeck_fill::choose(paths, &lines);
            let undo = memory::Undo::after(paths, &done, None, None);
            (Said::note(carried_text(written, &done.backup.unwrap_or_default())), Some(undo))
        }
        Err(failure) => (failed(paths, &failure), None),
    }
}

/// The actions whose keyboard lines the card of missing bindings would put back now (the place it shows, without what
/// the deck changed): the bar of the Stream Deck puts no key on them before the player has had his say.
pub fn lost_actions(paths: &Paths) -> Vec<String> {
    let sources = look(paths).sources;
    let mut actions: Vec<String> = sources
        .first()
        .filter(|source| source.own)
        .map(|source| {
            candidates(source)
                .into_iter()
                .filter(|gap| gap.wanted.iter().any(|line| line.starts_with("kb1_")))
                .map(|gap| gap.action.clone())
                .collect()
        })
        .unwrap_or_default();
    actions.sort();
    actions.dedup();
    actions
}

/// What the page says after `written` lines were carried over, with the copy of the old file.
fn carried_text(written: usize, backup: &str) -> String {
    let one = written == 1;
    if backup.is_empty() {
        return tf(if one { "s_bc_fertig_ohne_eins" } else { "s_bc_fertig_ohne" }, &[("0", Arg::from(written))]);
    }
    tf(if one { "s_bc_fertig_eins" } else { "s_bc_fertig" }, &[("0", Arg::from(written)), ("1", Arg::from(backup))])
}

/// What tells one place from another in the list of places.
fn source_key(source: &Source) -> String {
    format!("{}|{}", source.rank(), source.channel)
}

/// The name of a place in the list of places.
fn source_name(source: &Source) -> String {
    match &source.origin {
        carry::Origin::Remembered(stamp) => {
            let shown = versekit_core::formats::stamp_shown(versekit_core::language::current(), stamp);
            tf("s_bc_q_stand", &[("0", Arg::from(shown.as_str()))])
        }
        carry::Origin::Copy => tf("s_bc_q_sicherung", &[("0", Arg::from(source.channel.as_str()))]),
        carry::Origin::Channel => tf("s_bc_q_kanal", &[("0", Arg::from(source.channel.as_str()))]),
    }
}

/// The lines of a place that can be put back at all.
fn candidates(source: &Source) -> Vec<&carry::Gap> {
    source.gaps.iter().filter(|gap| gap.lost() && gap.restorable() && !source.deck.contains(&gap.action)).collect()
}

/// A key or button of a binding line the way the list "Belegung je Aktion" says it ("Strg rechts + 8").
fn plain(lines: &[String]) -> String {
    lines.iter().map(|line| carry::readable(line)).collect::<Vec<_>>().join(", ")
}

impl CarryState {
    /// A block that shows these places and has looked already (the pictures of the examples).
    pub fn with_sources(found: Vec<Source>) -> CarryState {
        CarryState { found, looked: true, ..CarryState::default() }
    }

    /// Opens the folded lines.
    pub fn unfold(&mut self) {
        self.unfold = true;
    }

    /// Reads again at the next look.
    pub fn invalidate(&mut self) {
        self.looked_at = None;
    }

    /// Starts the look in a thread of its own when it is due and takes its answer when it is there.
    pub fn poll(&mut self, ui: &Ui, paths: &Paths) {
        let now = ui.input(|i| i.time);
        if let Some(receiver) = &self.job {
            match receiver.try_recv() {
                Ok(look) => {
                    self.job = None;
                    self.looked = true;
                    self.found = look.sources;
                    self.memory = look.memory;
                    self.remind = look.remind;
                    self.taken = look.taken;
                    self.taken_target = look.taken_target;
                    self.modes = look.modes;
                }
                Err(mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)),
                Err(mpsc::TryRecvError::Disconnected) => self.job = None,
            }
        }
        if self.job.is_none() && self.looked_at.is_none_or(|at| now - at >= EVERY) {
            self.looked_at = Some(now);
            let (sender, receiver) = mpsc::channel();
            let copy = paths.working_copy();
            let guard = versekit_core::writeguard::state();
            let spawned = std::thread::Builder::new().name("joysticks-carry".into()).spawn_with_language(move || {
                // The copy of the bindings is a file of the data folder: written under the guard of this run.
                versekit_core::writeguard::adopt(&guard);
                let _ = sender.send(look(&copy));
            });
            if spawned.is_ok() {
                self.job = Some(receiver);
            }
        }
    }

    /// Carries over what the place `index` holds, with a copy of the file first; tells what came of it.
    pub fn run(&mut self, paths: &Paths, index: usize) -> Said {
        let Some(source) = self.found.get(index) else { return Said::fault(t("s_bc_weg")) };
        let (said, undo) = carry_gaps(paths, source, &self.chosen_gaps(source));
        self.after_carrying(undo);
        said
    }

    /// Writes one held-back line (row `at` of the place `index`) beside the line of its holder or instead of it, as the
    /// player chose it for this row.
    pub fn run_share(&mut self, paths: &Paths, index: usize, at: usize, replace: bool) -> Said {
        let Some(source) = self.found.get(index) else { return Said::fault(t("s_bc_weg")) };
        let all = candidates(source);
        let resolution = carry::resolve(&source.target, &all);
        let Some((gap, line, holder)) =
            resolution.blocked.get(at).map(|(gap, line, holder)| (all[*gap], line.clone(), holder.clone()))
        else {
            return Said::fault(t("s_bc_weg"));
        };
        let (action, group, extras) = (gap.action.clone(), gap.to.clone(), gap.extras.clone());
        let said = match carry::put_shared(paths, &action, &group, &line, &holder, replace, &extras) {
            Ok(done) => {
                versekit_core::streamdeck_fill::choose(paths, &[(action, line)]);
                self.undo = memory::Undo::after(paths, &done, None, None);
                Said::note(carried_text(1, &done.backup.unwrap_or_default()))
            }
            Err(failure) => failed(paths, &failure),
        };
        self.off.clear();
        self.invalidate();
        said
    }

    /// Puts back what the keys put in for the deck changed in the place `index`: the player's own choice then.
    pub fn run_deck(&mut self, paths: &Paths, index: usize) -> Said {
        let Some(source) = self.found.get(index) else { return Said::fault(t("s_bc_weg")) };
        let (said, undo) = carry_gaps(paths, source, &source.by_deck());
        self.after_carrying(undo);
        said
    }

    /// Puts back every key an older version took, with a copy of the file first; the decision is noted, so that the
    /// offer does not come again.
    pub fn run_taken_back(&mut self, paths: &Paths) -> Said {
        let refs: Vec<&carry::Gap> = self.taken.iter().collect();
        let resolution = carry::resolve(&self.taken_target, &refs);
        let lines: Vec<(String, String)> =
            resolution.applied.iter().map(|(gap, line)| (refs[*gap].action.clone(), line.clone())).collect();
        let (said, undo) = match carry::restore(paths, &refs, None, None) {
            Ok((done, written)) => {
                versekit_core::streamdeck_fill::choose(paths, &lines);
                paths.set_setting(
                    versekit_core::streamdeck_fill::TAKEN_DECIDED,
                    versekit_core::jsonio::Value::Bool(true),
                );
                let undo = memory::Undo::after(paths, &done, None, None);
                (Said::note(carried_text(written, &done.backup.unwrap_or_default())), Some(undo))
            }
            Err(failure) => (failed(paths, &failure), None),
        };
        self.taken.clear();
        self.after_carrying(undo);
        said
    }

    /// Leaves the keys an older version took as they are and notes it.
    pub fn leave_taken(&mut self, paths: &Paths) -> Said {
        paths.set_setting(versekit_core::streamdeck_fill::TAKEN_DECIDED, versekit_core::jsonio::Value::Bool(true));
        self.taken.clear();
        self.invalidate();
        Said::note(t("s_bt_gelassen"))
    }

    /// Sets one line of the list "Tap or press" to the press, or back to the factory setting; only this attribute of
    /// this line changes.
    pub fn set_mode(&mut self, paths: &Paths, at: usize, press: bool) -> Said {
        let Some((line, _)) = self.modes.get(at) else { return Said::fault(t("s_bc_weg")) };
        let value = press.then_some(mode::PRESS);
        let said = match mode::set(paths, &line.action, &line.group, &line.line, value) {
            Ok(done) => {
                self.undo = memory::Undo::after(paths, &done, None, None);
                Said::note(tf("s_bz_fertig", &[("0", Arg::from(done.backup.unwrap_or_default().as_str()))]))
            }
            Err(failure) => failed(paths, &failure),
        };
        self.invalidate();
        said
    }

    /// Whether there are lines to show for tap or press.
    pub fn shows_modes(&self) -> bool {
        !self.modes.is_empty()
    }

    /// Whether the keys an older version took are to be offered.
    pub fn shows_taken(&self) -> bool {
        !self.taken.is_empty()
    }

    /// Takes over what takes the writing back (`None` where nothing was written).
    fn after_carrying(&mut self, undo: Option<Option<memory::Undo>>) {
        if let Some(undo) = undo {
            self.undo = undo;
        }
        self.off.clear();
        self.invalidate();
    }

    /// Keeps the state the file has now as the remembered one.
    pub fn remember(&mut self, paths: &Paths) -> Said {
        let said = match memory::own_now(paths) {
            Ok(own) => {
                let now =
                    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
                let stamp = versekit_core::formats::report_date(versekit_core::language::current(), now);
                let name = memory::channel_name(paths);
                if memory::remember(paths, &name, &stamp, own) {
                    Said::note(t("s_bm_gemerkt_ok"))
                } else {
                    Said::fault(t("s_bm_gemerkt_fehler"))
                }
            }
            Err(failure) => failed(paths, &failure),
        };
        self.invalidate();
        said
    }

    /// Switches the reminder after a patch on or off.
    pub fn set_remind(&mut self, paths: &Paths, on: bool) {
        self.remind = on;
        paths.set_setting(crate::joysticks_remind::SETTING, versekit_core::jsonio::Value::Bool(on));
    }

    /// Whether a state is kept already (a new one replaces it).
    pub fn has_remembered(&self) -> bool {
        self.memory.as_ref().is_some_and(|found| found.remembered.is_some())
    }

    /// The changed factory keys that are ticked.
    fn ticked(&self) -> Vec<&Changed> {
        self.memory.as_ref().map_or_else(Vec::new, |found| {
            found.changes.iter().filter(|c| c.keepable() && self.keep.contains(&c.action)).collect()
        })
    }

    /// Writes the ticked old factory keys as own bindings, with a copy of the file first.
    pub fn keep_old(&mut self, paths: &Paths) -> Said {
        let gaps: Vec<carry::Gap> = self.ticked().into_iter().map(Changed::as_gap).collect();
        let refs: Vec<&carry::Gap> = gaps.iter().collect();
        let said = match carry::restore(paths, &refs, None, None) {
            Ok((done, written)) => {
                self.undo = memory::Undo::after(paths, &done, None, None);
                let backup = done.backup.unwrap_or_default();
                Said::note(tf("s_bs_fertig", &[("0", Arg::from(written)), ("1", Arg::from(backup.as_str()))]))
            }
            Err(failure) => failed(paths, &failure),
        };
        self.keep.clear();
        self.invalidate();
        said
    }

    /// Notes what `done` has written, so that it can be taken back here.
    pub fn took(&mut self, paths: &Paths, done: &versekit_core::joysticks_write::Done) {
        self.undo = memory::Undo::after(paths, done, None, None);
    }

    /// Takes the last change back.
    pub fn undo(&mut self, paths: &Paths) -> Said {
        let Some(undo) = self.undo.take() else { return Said::fault(t("s_bc_weg")) };
        let said = match undo.run(paths) {
            Ok(()) => Said::note(t("s_bm_rueck_ok")),
            Err(failure) => {
                // A game that runs is a reason to try again later; a file that changed is the end of it.
                if failure.game_not_quiet() {
                    self.undo = Some(undo);
                }
                failed(paths, &failure)
            }
        };
        self.invalidate();
        said
    }

    /// The bindings of sticks a patch took away, for the stick map: the count of the card that puts them back, and
    /// the lines (number of the stick, input, technical name of the action) that are part of it.
    pub fn stick_lost(&self) -> StickLost {
        let Some(source) = self.current().and_then(|at| self.found.get(at)) else { return StickLost::default() };
        let mut lines = Vec::new();
        for gap in source.gaps.iter().filter(|gap| gap.lost() && gap.restorable()) {
            for line in &gap.wanted {
                if let Some((number, input)) = versekit_core::stick_map::split_line(line) {
                    lines.push((number, input, gap.action.clone()));
                }
            }
        }
        StickLost { total: source.lost(), lines, unknown: Vec::new() }
    }

    /// The keys of the keyboard the player should look at, for the keyboard map: lost, changed or moved by the game.
    pub fn marks(&self) -> Vec<(String, Mark)> {
        let mut out = Vec::new();
        for source in self.found.iter().filter(|source| self.offered_by_itself(source)) {
            for gap in source.gaps.iter().filter(|gap| gap.lost()) {
                for line in gap.wanted.iter().filter_map(|line| line.strip_prefix("kb1_")) {
                    out.push((line.to_string(), Mark::Lost(gap.action.clone())));
                }
            }
        }
        for change in self.memory.iter().flat_map(|found| &found.changes) {
            if let Some(old) = change.old.strip_prefix("kb1_") {
                let now = change.new.strip_prefix("kb1_").unwrap_or("").to_string();
                out.push((old.to_string(), Mark::Moved { action: change.action.clone(), to: now }));
            }
        }
        out.dedup();
        out
    }

    /// The place the card shows: the one the player chose, else the first one where it belongs to this channel
    /// (the remembered state, the copy of this channel). `None` where only other channels have something: the card is
    /// quiet then and the places stay in the list.
    fn current(&self) -> Option<usize> {
        let picked =
            self.picked.as_ref().and_then(|key| self.found.iter().position(|source| source_key(source) == *key));
        picked.or_else(|| self.found.first().filter(|source| self.offered_by_itself(source)).map(|_| 0))
    }

    /// Whether the player had the state of now remembered: what was there then is his decision, so no older place
    /// is offered by itself any more (he can still pick one by hand and sees everything of it).
    fn kept(&self) -> bool {
        self.memory.as_ref().is_some_and(|found| found.remembered.is_some())
    }

    /// Whether a place may show up without the player choosing it: one of this channel, and where a state is
    /// remembered only that one.
    fn offered_by_itself(&self, source: &Source) -> bool {
        source.own && (!self.kept() || matches!(source.origin, carry::Origin::Remembered(_)))
    }

    /// The rows of a place the tick is on for: every row that can be put back, unless the player took the tick off.
    fn chosen_gaps<'a>(&self, source: &'a Source) -> Vec<&'a carry::Gap> {
        let key = source_key(source);
        let all = candidates(source);
        let offered = carry::resolve(&source.target, &all);
        all.iter()
            .enumerate()
            .filter(|(index, gap)| {
                offered.applied.iter().any(|(at, _)| at == index)
                    && !self.off.contains(&(key.clone(), gap.action.clone()))
            })
            .map(|(_, gap)| *gap)
            .collect()
    }

    /// Whether there are lost bindings to show.
    pub fn shows(&self) -> bool {
        !self.found.is_empty()
    }

    /// Whether the first look is still on its way.
    pub fn loading(&self) -> bool {
        !self.looked && self.job.is_some()
    }

    /// Whether the memory has something to say (a factory setting of the game was read).
    pub fn has_memory(&self) -> bool {
        self.memory.is_some()
    }

    /// Whether factory keys changed.
    pub fn has_changes(&self) -> bool {
        self.memory.as_ref().is_some_and(|found| !found.changes.is_empty())
    }
}

/// Why a key of the keyboard map is marked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    /// An own binding of the action stood here and is gone.
    Lost(String),
    /// The factory setting had the action here and has it on `to` now (empty: on no key).
    Moved { action: String, to: String },
}

/// What came of a change that failed, with the reason the game is not quiet where that is it.
fn failed(paths: &Paths, failure: &versekit_core::joysticks_write::Failure) -> Said {
    let reason = if failure.game_not_quiet() {
        versekit_core::game_files::check_quiet(paths).err().map_or_else(|| failure.text(), |e| e.reason())
    } else {
        failure.text()
    };
    Said::fault(tf("s_bc_fehler", &[("0", Arg::from(reason.as_str()))]))
}

/// The way back, under whichever of these blocks is the first on the page.
fn undo_button(ui: &mut Ui, scheme: &Scheme, state: &CarryState, quiet: Option<&str>) -> Option<CarryAct> {
    state.undo.as_ref()?;
    ui.add_space(GAP / 2.0);
    let label = t("s_bm_rueck");
    let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("rotate-ccw").blocked(quiet);
    ui.add(button).on_hover_text(t("s_bm_rueck_h")).clicked().then_some(CarryAct::Undo)
}

/// The block "Remembered state": keep the state of now, and what differs from the kept one.
pub(crate) fn show_memory(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &CarryState,
    names: Option<&Names>,
    quiet: Option<&str>,
) -> Option<CarryAct> {
    let found = state.memory.as_ref()?;
    let mut act = None;
    block_title(ui, scheme, &t("s_bm_titel"));
    match &found.remembered {
        None => {
            ui.add(egui::Label::new(t("s_bm_keiner")).wrap());
        }
        Some((stamp, compare)) => {
            let shown = versekit_core::formats::stamp_shown(versekit_core::language::current(), stamp);
            ui.add(egui::Label::new(tf("s_bm_seit", &[("0", Arg::from(shown.as_str()))])).wrap());
            if compare.same() {
                ui.add(egui::Label::new(t("s_bm_gleich")).wrap());
            } else {
                let lost = compare.gaps.iter().filter(|gap| gap.lost()).count();
                if lost > 0 {
                    ui.add(egui::Label::new(tf("s_bm_anders", &[("0", Arg::from(lost))])).wrap());
                }
                if !compare.added.is_empty() {
                    ui.add(egui::Label::new(tf("s_bm_neu", &[("0", Arg::from(compare.added.len()))])).wrap());
                    for held in compare.added.iter().take(SHOWN) {
                        let line = format!("{}: {}", name_of(names, &held.action), held.lines.join(", "));
                        small(ui, scheme, &line);
                    }
                    if compare.added.len() > SHOWN {
                        small(ui, scheme, &tf("s_bc_mehr", &[("0", Arg::from(compare.added.len() - SHOWN))]));
                    }
                }
            }
        }
    }
    ui.add_space(GAP / 2.0);
    let label = t(if found.remembered.is_some() { "s_bm_neu_merken" } else { "s_bm_merken" });
    let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("copy");
    if ui.add(button).on_hover_text(t("s_bm_merken_h")).clicked() {
        act = Some(CarryAct::Remember);
    }
    ui.add_space(GAP / 2.0);
    let mut remind = state.remind;
    widgets::switch_row_help(ui, scheme, &t("s_be_schalter"), &t("s_be_schalter_h"), &mut remind);
    if remind != state.remind {
        act = Some(CarryAct::Remind(remind));
    }
    if !state.shows() && !state.has_changes() {
        act = undo_button(ui, scheme, state, quiet).or(act);
    }
    act
}

/// The block "Changed factory keys" (nothing while none changed).
pub(crate) fn show_changes(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut CarryState,
    names: Option<&Names>,
    quiet: Option<&str>,
) -> Option<CarryAct> {
    let found = state.memory.as_ref().filter(|found| !found.changes.is_empty())?;
    let (changes, against) = (found.changes.clone(), found.against.clone());
    block_title(ui, scheme, &t("s_bs_titel"));
    let count = [("0", Arg::from(changes.len())), ("1", Arg::from(against.as_str()))];
    let sentence = tf(if against.is_empty() { "s_bs_geaendert" } else { "s_bs_geaendert_gegen" }, &count);
    ui.add(egui::Label::new(sentence).wrap());
    ui.add_space(GAP / 2.0);
    crate::widgets::scroll_area(
        ui,
        scheme,
        egui::ScrollArea::vertical().id_salt("standardtasten").max_height(260.0).min_scrolled_height(260.0),
        |ui| {
            for change in &changes {
                let mut on = change.keepable() && state.keep.contains(&change.action);
                let text = change_line(change, names);
                let response = ui.add_enabled(change.keepable(), egui::Checkbox::new(&mut on, text));
                if response.changed() {
                    if on {
                        state.keep.insert(change.action.clone());
                    } else {
                        state.keep.remove(&change.action);
                    }
                }
            }
        },
    );
    ui.add_space(GAP / 2.0);
    let mut act = None;
    let chosen = state.ticked().len();
    let label = tf("s_bs_behalten", &[("0", Arg::from(chosen))]);
    let button = widgets::Button::new(&label, ButtonKind::Strong, scheme).icon("copy").blocked(quiet);
    if ui.add(button).on_hover_text(t("s_bs_behalten_h")).clicked() && chosen > 0 {
        act = Some(CarryAct::KeepOld);
    }
    if let Some(reason) = quiet {
        small(ui, scheme, reason);
    }
    if !state.shows() {
        act = undo_button(ui, scheme, state, quiet).or(act);
    }
    act
}

fn name_of(names: Option<&Names>, action: &str) -> String {
    names.map_or_else(|| versekit_core::controls::technical_readable(action), |names| action_name(names, action))
}

/// One changed factory key as the list says it, with what stands in the way.
fn change_line(change: &Changed, names: Option<&Names>) -> String {
    let new = if change.new.is_empty() { t("s_bs_keine") } else { change.new.clone() };
    let mut line = tf(
        "s_bs_zeile",
        &[
            ("0", Arg::from(name_of(names, &change.action).as_str())),
            ("1", Arg::from(change.old.as_str())),
            ("2", Arg::from(new.as_str())),
        ],
    );
    if let Some(other) = &change.old_taken {
        let key = if change.old_own { "s_bs_alt_eigen" } else { "s_bs_alt_standard" };
        line.push_str(&format!(" ({})", tf(key, &[("0", Arg::from(name_of(names, other).as_str()))])));
    }
    if let Some(other) = &change.new_taken {
        line.push_str(&format!(" ({})", tf("s_bs_neu_eigen", &[("0", Arg::from(name_of(names, other).as_str()))])));
    }
    line
}

/// From this width the rows are a table with columns; narrower they are stacked.
const WIDE: f32 = 560.0;
/// The room of the arrow between "now" and "then", in points.
const ARROW: f32 = 16.0;
/// The widest the list of places gets, in points.
const CHOICE_WIDTH: f32 = 320.0;

/// One row of the card: an action with what the file holds of it now and what goes in.
struct Row<'a> {
    gap: &'a carry::Gap,
    name: String,
    /// The lines that go in (as the reading says them).
    after: String,
    /// What the file holds of it now, said plainly.
    now: String,
    /// The hover text: the technical name and where the lines go, and what was left out.
    help: String,
}

/// The rows that are ticked and what writing them does.
struct Picked<'a> {
    gaps: Vec<&'a carry::Gap>,
    resolution: carry::Resolution,
}

/// What a place offers: the rows that are open and what is held back.
struct Offer<'a> {
    rows: Vec<Row<'a>>,
    /// How many lines go in when every row is ticked.
    total: usize,
    /// The lines whose key another action holds: (action, line, holder).
    held_back: Vec<(&'a carry::Gap, String, String)>,
    /// Actions the game does not have any more.
    gone: Vec<&'a carry::Gap>,
    /// Actions whose keys stand on a stick of another number.
    renumbered: Vec<&'a carry::Gap>,
    /// Lines of actions the keys put in for the deck changed.
    by_deck: Vec<&'a carry::Gap>,
}

/// The rows of a place, as writing all of them would do.
fn offer<'a>(source: &'a Source, names: Option<&Names>) -> Offer<'a> {
    let all = candidates(source);
    let resolution = carry::resolve(&source.target, &all);
    let mut rows = Vec::new();
    let mut held_back = Vec::new();
    for (index, gap) in all.iter().enumerate() {
        let lines: Vec<String> =
            resolution.applied.iter().filter(|(at, _)| *at == index).map(|(_, line)| line.clone()).collect();
        for (_, line, holder) in resolution.blocked.iter().filter(|(at, _, _)| *at == index) {
            held_back.push((*gap, line.clone(), holder.clone()));
        }
        if lines.is_empty() {
            continue;
        }
        let now =
            if gap.kind == carry::Kind::Different && !gap.now.is_empty() { plain(&gap.now) } else { t("s_bc_leer") };
        let mut help = tf(
            "s_bc_zeile",
            &[
                ("0", Arg::from(gap.action.as_str())),
                ("1", Arg::from(lines.join(", ").as_str())),
                ("2", Arg::from(gap.to.as_str())),
            ],
        );
        if !gap.spare.is_empty() {
            help.push('\n');
            help.push_str(&tf("s_bc_auch", &[("0", Arg::from(plain(&gap.spare).as_str()))]));
        }
        rows.push(Row { gap, name: name_of(names, &gap.action), after: plain(&lines), now, help });
    }
    let gone = source.gaps.iter().filter(|gap| gap.kind == carry::Kind::Gone && !gap.wanted.is_empty()).collect();
    let renumbered = source.gaps.iter().filter(|gap| gap.kind == carry::Kind::Renumbered).collect();
    Offer { rows, total: resolution.applied.len(), held_back, gone, renumbered, by_deck: source.by_deck() }
}

/// The list of places; gives the one the player chose.
fn source_choice(ui: &mut Ui, scheme: &Scheme, state: &CarryState, current: Option<usize>) -> Option<String> {
    let mut chosen = None;
    let caption = t("s_bc_quelle");
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(&caption).color(crate::color(scheme.sub)));
        let selected = current.map_or_else(|| t("s_bc_q_keine"), |index| source_name(&state.found[index]));
        let width = (ui.available_width() - ui.spacing().item_spacing.x).clamp(60.0, CHOICE_WIDTH);
        let combo = egui::ComboBox::from_id_salt("carry-source")
            .selected_text(&selected)
            .width(width)
            .truncate()
            .show_ui(ui, |list| {
                for (index, source) in state.found.iter().enumerate() {
                    if list.selectable_label(current == Some(index), source_name(source)).clicked() {
                        chosen = Some(source_key(source));
                    }
                }
            });
        widgets::name_combo(&combo.response, &caption, &selected);
    });
    chosen
}

/// A line of small text with a hover text.
fn small_hover(ui: &mut Ui, scheme: &Scheme, text: &str, hover: &str) {
    widgets::reading(ui, egui::RichText::new(text).small().color(crate::color(scheme.sub))).on_hover_text(hover);
}

/// A cell of the table: as wide as asked, its content wrapped inside.
fn cell(ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(width);
        content(ui);
    });
}

/// The arrow between "now" and "then".
fn arrow(ui: &mut Ui, scheme: &Scheme) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ARROW, ARROW), egui::Sense::hover());
    if let Some(image) = crate::icons::themed("arrow-right", scheme, versekit_core::theme::IconTint::Normal, ARROW) {
        image.paint_at(ui, rect);
    }
}

/// The widths of the three columns "Action", "Now" and "Then" of a table `width` wide.
fn columns(ui: &Ui, width: f32) -> [f32; 3] {
    let free = (width - ARROW - 3.0 * ui.spacing().item_spacing.x).max(60.0);
    [free * 0.40, free * 0.24, free * 0.36]
}

/// The head of the table.
fn table_head(ui: &mut Ui, scheme: &Scheme, widths: [f32; 3]) {
    let word = |text: String| egui::RichText::new(text).small().color(crate::color(scheme.sub));
    ui.horizontal_top(|ui| {
        cell(ui, widths[0], |ui| {
            ui.label(word(t("s_bc_k_aktion")));
        });
        cell(ui, widths[1], |ui| {
            ui.label(word(t("s_bc_k_jetzt")));
        });
        ui.add_space(ARROW);
        cell(ui, widths[2], |ui| {
            ui.label(word(t("s_bc_k_danach")));
        });
    });
}

/// The rows of a place as a table; gives the rows whose tick the player turned.
fn table(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &CarryState,
    key: &str,
    offered: &Offer<'_>,
    picked: &Picked<'_>,
    names: Option<&Names>,
) -> Vec<(String, bool)> {
    let mut toggles = Vec::new();
    let wide = ui.available_width() >= WIDE;
    let widths = columns(ui, ui.available_width());
    if wide {
        table_head(ui, scheme, widths);
    }
    for row in &offered.rows {
        let mut on = !state.off.contains(&(key.to_string(), row.gap.action.clone()));
        let was = on;
        // A row ticked whose key stays out in the choice made: said at the row.
        let waits = picked.gaps.iter().position(|gap| std::ptr::eq(*gap, row.gap)).and_then(|at| {
            picked.resolution.blocked.iter().find(|(index, _, _)| *index == at).map(|(_, _, holder)| holder.clone())
        });
        let note = waits.map(|holder| tf("s_bc_wartet", &[("0", Arg::from(name_of(names, &holder).as_str()))]));
        if wide {
            ui.horizontal_top(|ui| {
                cell(ui, widths[0], |ui| {
                    ui.add(egui::Checkbox::new(&mut on, &row.name)).on_hover_text(&row.help);
                });
                cell(ui, widths[1], |ui| {
                    ui.add(egui::Label::new(&row.now).wrap());
                });
                arrow(ui, scheme);
                cell(ui, widths[2], |ui| {
                    ui.add(egui::Label::new(&row.after).wrap());
                    if let Some(note) = &note {
                        small(ui, scheme, note);
                    }
                });
            });
        } else {
            ui.add(egui::Checkbox::new(&mut on, &row.name)).on_hover_text(&row.help);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(ui.spacing().icon_width + ui.spacing().item_spacing.x);
                ui.add(egui::Label::new(&row.now).wrap());
                arrow(ui, scheme);
                ui.add(egui::Label::new(&row.after).wrap());
            });
            if let Some(note) = &note {
                small(ui, scheme, note);
            }
        }
        if on != was {
            toggles.push((row.gap.action.clone(), on));
        }
        ui.add_space(LINE_GAP);
    }
    toggles
}

/// A folded line whose title wraps where the window is narrow.
fn fold<'a>(title: &'a str, salt: &'static str, unfold: bool) -> egui::CollapsingHeader<'a> {
    widgets::collapsing(title).id_salt(salt).wrap_mode(egui::TextWrapMode::Wrap).open(unfold.then_some(true))
}

/// The folded line that says how many cannot go in and why; opened it tells what holds each key.
fn held_back_section(
    ui: &mut Ui,
    scheme: &Scheme,
    offered: &Offer<'_>,
    names: Option<&Names>,
    unfold: bool,
    index: usize,
    quiet: Option<&str>,
) -> Option<CarryAct> {
    if offered.held_back.is_empty() {
        return None;
    }
    let count = offered.held_back.len();
    let title = tf(if count == 1 { "s_bc_nicht_eins" } else { "s_bc_nicht" }, &[("0", Arg::from(count))]);
    let mut act = None;
    // Open where nothing else can go in: the player has to act on these rows.
    fold(&title, "carry-held-back", unfold || offered.rows.is_empty()).show(ui, |ui| {
        for (at, (gap, line, holder)) in offered.held_back.iter().enumerate() {
            let text = tf(
                "s_bc_belegt",
                &[
                    ("0", Arg::from(name_of(names, &gap.action).as_str())),
                    ("1", Arg::from(carry::readable(line).as_str())),
                    ("2", Arg::from(name_of(names, holder).as_str())),
                ],
            );
            let hover = tf(
                "s_bc_zeile",
                &[
                    ("0", Arg::from(gap.action.as_str())),
                    ("1", Arg::from(line.as_str())),
                    ("2", Arg::from(gap.to.as_str())),
                ],
            );
            small_hover(ui, scheme, &text, &hover);
            ui.horizontal_wrapped(|ui| {
                let label = t("s_bc_zusaetzlich");
                let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("copy").blocked(quiet);
                if ui.add(button).on_hover_text(t("s_bc_zusaetzlich_h")).clicked() {
                    act = Some(CarryAct::Share { index, at, replace: false });
                }
                let label = t("s_bc_ersetzen");
                let button =
                    widgets::Button::new(&label, ButtonKind::Danger, scheme).icon("arrow-left-right").blocked(quiet);
                if ui.add(button).on_hover_text(t("s_bc_ersetzen_h")).clicked() {
                    act = Some(CarryAct::Share { index, at, replace: true });
                }
            });
        }
    });
    act
}

/// The folded line of the lines the keys put in for the Stream Deck changed; opened it lists them and puts them back.
fn deck_section(
    ui: &mut Ui,
    scheme: &Scheme,
    offered: &Offer<'_>,
    names: Option<&Names>,
    unfold: bool,
    quiet: Option<&str>,
) -> bool {
    if offered.by_deck.is_empty() {
        return false;
    }
    let count = offered.by_deck.len();
    let title = tf(if count == 1 { "s_bc_deck_eins" } else { "s_bc_deck" }, &[("0", Arg::from(count))]);
    let mut clicked = false;
    fold(&title, "carry-deck", unfold).show(ui, |ui| {
        for gap in &offered.by_deck {
            let text = format!("{}: {}", name_of(names, &gap.action), plain(&gap.wanted));
            small_hover(ui, scheme, &text, &gap.action);
        }
        let label = t("s_bc_deck_zurueck");
        let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("rotate-ccw").blocked(quiet);
        clicked = ui.add(button).on_hover_text(t("s_bc_deck_hilfe")).clicked();
    });
    clicked
}

/// How the game takes a line, in words.
fn behaviour_text(how: &mode::Behaviour) -> String {
    match how {
        mode::Behaviour::Tap(ms) => tf("s_bz_antippen", &[("0", Arg::from(*ms))]),
        mode::Behaviour::Press => t("s_bz_druecken"),
        mode::Behaviour::Hold(ms) => tf("s_bz_halten", &[("0", Arg::from(*ms))]),
        mode::Behaviour::Twice => t("s_bz_doppelt"),
        mode::Behaviour::Other(name) => tf("s_bz_anders", &[("0", Arg::from(name.as_str()))]),
    }
}

/// The block "Tap or press": each line of the player's whose factory setting is not the plain press, or that names a
/// mode itself, with how the game takes it, and the buttons that change only this setting of this line. Nothing here
/// is a problem to report: many actions have always been on the tap.
pub(crate) fn show_modes(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &CarryState,
    names: Option<&Names>,
    quiet: Option<&str>,
) -> Option<CarryAct> {
    if state.modes.is_empty() {
        return None;
    }
    block_title(ui, scheme, &t("s_bz_titel"));
    ui.add(egui::Label::new(t("s_bz_text")).wrap());
    ui.add_space(GAP / 2.0);
    let mut act = None;
    // The column of the buttons is as wide as the widest of them, so every button of the list is as wide as the
    // others and they stand under each other at the right.
    let button_width = [("s_bz_auf_druecken", ButtonKind::Normal), ("s_bz_zurueck", ButtonKind::Normal)]
        .iter()
        .map(|(key, kind)| widgets::icon_button_size(ui, scheme, *kind, &t(key)).x)
        .fold(0.0_f32, f32::max)
        .min(ui.available_width() * 0.34)
        .ceil();
    let wide = ui.available_width() >= WIDE;
    let widths = mode_columns(ui, button_width);
    let buttons = |ui: &mut Ui, at: usize, act: &mut Option<CarryAct>| {
        let (line, how) = &state.modes[at];
        if *how != mode::Behaviour::Press {
            let label = t("s_bz_auf_druecken");
            let button = widgets::Button::new(&label, ButtonKind::Normal, scheme)
                .icon("circle-check")
                .wide()
                .wrapping()
                .blocked(quiet);
            if ui.add(button).on_hover_text(t("s_bz_auf_druecken_h")).clicked() {
                *act = Some(CarryAct::SetMode { at, press: true });
            }
        }
        if line.mode.is_some() {
            let label = t("s_bz_zurueck");
            let button = widgets::Button::new(&label, ButtonKind::Normal, scheme)
                .icon("rotate-ccw")
                .wide()
                .wrapping()
                .blocked(quiet);
            if ui.add(button).on_hover_text(t("s_bz_zurueck_h")).clicked() {
                *act = Some(CarryAct::SetMode { at, press: false });
            }
        }
    };
    let row = |ui: &mut Ui, at: usize, act: &mut Option<CarryAct>| {
        let (line, how) = &state.modes[at];
        let name = name_of(names, &line.action);
        let input = carry::readable(&line.line);
        let reaction = behaviour_text(how);
        if wide {
            ui.horizontal_top(|ui| {
                cell(ui, widths[0], |ui| {
                    ui.add(egui::Label::new(&name).wrap()).on_hover_text(&line.action);
                });
                cell(ui, widths[1], |ui| {
                    ui.add(egui::Label::new(&input).wrap());
                });
                cell(ui, widths[2], |ui| {
                    ui.add(egui::Label::new(&reaction).wrap());
                });
                cell(ui, button_width, |ui| buttons(ui, at, act));
            });
        } else {
            ui.add(egui::Label::new(&name).wrap()).on_hover_text(&line.action);
            small(ui, scheme, &format!("{input} · {reaction}"));
            ui.horizontal_wrapped(|ui| buttons(ui, at, act));
        }
        ui.add_space(LINE_GAP);
    };
    let head = |ui: &mut Ui| {
        if !wide {
            return;
        }
        let word = |text: String| egui::RichText::new(text).small().color(crate::color(scheme.sub));
        ui.horizontal_top(|ui| {
            cell(ui, widths[0], |ui| {
                ui.label(word(t("s_bc_k_aktion")));
            });
            cell(ui, widths[1], |ui| {
                ui.label(word(t("s_bz_k_taste")));
            });
            cell(ui, widths[2], |ui| {
                ui.label(word(t("s_bz_k_reaktion")));
            });
        });
    };
    // First the sticks, then the keyboard; within each what 5.0 moved to the tap and what has a value of its own,
    // the rest folded below.
    let mut order: Vec<usize> = (0..state.modes.len().min(MODES_SHOWN)).collect();
    order.sort_by_key(|&at| device_order(&state.modes[at].0.line));
    let (first, rest): (Vec<usize>, Vec<usize>) = order
        .into_iter()
        .partition(|&at| state.modes[at].0.mode.is_some() || mode::tapped_in_5_0(&state.modes[at].0.action));
    if !first.is_empty() {
        small(ui, scheme, &t("s_bz_seit_5"));
        head(ui);
        for at in first {
            row(ui, at, &mut act);
        }
    }
    if !rest.is_empty() {
        let title = tf("s_bz_rest", &[("0", Arg::from(rest.len()))]);
        fold(&title, "carry-modes-rest", false).show(ui, |ui| {
            head(ui);
            for at in rest {
                row(ui, at, &mut act);
            }
        });
    }
    if state.modes.len() > MODES_SHOWN {
        small(ui, scheme, &tf("s_bc_mehr", &[("0", Arg::from(state.modes.len() - MODES_SHOWN))]));
    }
    if let Some(reason) = quiet {
        small(ui, scheme, reason);
    }
    act
}

/// The widths of the columns "Action", "Key or button" and "Reaction" next to a column of buttons `button` wide.
fn mode_columns(ui: &Ui, button: f32) -> [f32; 3] {
    let free = (ui.available_width() - button - 3.0 * ui.spacing().item_spacing.x).max(60.0);
    [free * 0.40, free * 0.30, free * 0.30]
}

/// Where the line of a device stands in the list of the block "Tap or press": sticks, then pads, mouse, keyboard.
fn device_order(line: &str) -> u8 {
    use versekit_core::joysticks::Kind;
    match versekit_core::controls::device_kind(line) {
        Some(Kind::Joystick) => 0,
        Some(Kind::Gamepad) => 1,
        Some(Kind::Mouse) => 2,
        Some(Kind::Keyboard) => 3,
        _ => 4,
    }
}

/// How many lines the block "Tap or press" shows.
const MODES_SHOWN: usize = 40;

/// The block "Keys an older version took": a quiet line with the list, "Put all back" and "Leave as it is". Shown
/// until the player decided, never again after.
pub(crate) fn show_taken(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &CarryState,
    names: Option<&Names>,
    quiet: Option<&str>,
) -> Option<CarryAct> {
    if state.taken.is_empty() {
        return None;
    }
    let refs: Vec<&carry::Gap> = state.taken.iter().collect();
    let resolution = carry::resolve(&state.taken_target, &refs);
    let count = refs.len();
    block_title(ui, scheme, &tf(if count == 1 { "s_bt_titel_eins" } else { "s_bt_titel" }, &[("0", Arg::from(count))]));
    ui.add(egui::Label::new(t("s_bt_text")).wrap());
    ui.add_space(GAP / 2.0);
    for (index, gap) in refs.iter().enumerate().take(SHOWN) {
        let mut text = format!("{}: {}", name_of(names, &gap.action), plain(&gap.wanted));
        if !gap.now.is_empty() {
            text.push_str(&format!(" ({})", tf("s_bc_jetzt", &[("0", Arg::from(plain(&gap.now).as_str()))])));
        }
        if let Some((_, _, holder)) = resolution.blocked.iter().find(|(at, _, _)| *at == index) {
            text.push_str(&format!(" ({})", tf("s_bt_belegt", &[("0", Arg::from(name_of(names, holder).as_str()))])));
        }
        small_hover(ui, scheme, &text, &gap.action);
    }
    if count > SHOWN {
        small(ui, scheme, &tf("s_bc_mehr", &[("0", Arg::from(count - SHOWN))]));
    }
    ui.add_space(GAP / 2.0);
    let mut act = None;
    ui.horizontal_wrapped(|ui| {
        let label = t("s_bt_zurueck");
        let button = widgets::Button::new(&label, ButtonKind::Strong, scheme).icon("rotate-ccw").blocked(quiet);
        if ui.add(button).on_hover_text(t("s_bt_zurueck_h")).clicked() {
            act = Some(CarryAct::TakenBack);
        }
        let label = t("s_bt_lassen");
        let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("circle-check");
        if ui.add(button).on_hover_text(t("s_bt_lassen_h")).clicked() {
            act = Some(CarryAct::TakenLeave);
        }
        if let Some(reason) = quiet {
            small(ui, scheme, reason);
        }
    });
    act
}

/// The folded line of actions the game has dropped, or of keys that moved to a stick of another number.
fn side_section(
    ui: &mut Ui,
    scheme: &Scheme,
    gaps: &[&carry::Gap],
    names: Option<&Names>,
    kind: carry::Kind,
    unfold: bool,
) {
    if gaps.is_empty() {
        return;
    }
    let (one, many, salt) = match kind {
        carry::Kind::Gone => ("s_bc_weg_eins", "s_bc_weggefallen", "carry-gone"),
        _ => ("s_bc_nummer_eins", "s_bc_nummer", "carry-numbers"),
    };
    let title = tf(if gaps.len() == 1 { one } else { many }, &[("0", Arg::from(gaps.len()))]);
    fold(&title, salt, unfold).show(ui, |ui| {
        for gap in gaps {
            let mut text = format!("{}: {}", name_of(names, &gap.action), plain(&gap.wanted));
            if kind == carry::Kind::Renumbered && !gap.now.is_empty() {
                text.push_str(&format!(" ({})", tf("s_bc_jetzt", &[("0", Arg::from(plain(&gap.now).as_str()))])));
            }
            small_hover(ui, scheme, &text, &gap.action);
        }
    });
}

/// Draws the block for a picture; nothing is asked of the page.
pub fn picture(ui: &mut Ui, scheme: &Scheme, state: &mut CarryState, names: Option<&Names>, quiet: Option<&str>) {
    let _ = show(ui, scheme, state, names, quiet);
}

/// Draws the block (nothing while there is nothing to carry over); gives what the player clicked. `quiet` is the
/// reason nothing may be written into the game now.
pub(crate) fn show(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut CarryState,
    names: Option<&Names>,
    quiet: Option<&str>,
) -> Option<CarryAct> {
    if state.loading() {
        ui.horizontal(|ui| {
            ui.spinner();
            small(ui, scheme, &t("s_bm_laden"));
        });
        return None;
    }
    if !state.shows() {
        return None;
    }
    let current = state.current();
    let mut act = None;
    let mut pick = None;
    let mut toggles: Vec<(String, bool)> = Vec::new();
    {
        let view: &CarryState = state;
        block_title(ui, scheme, &t("s_bc_titel"));
        let offered = current.map(|index| offer(&view.found[index], names));
        let gaps = current.map(|index| view.chosen_gaps(&view.found[index])).unwrap_or_default();
        let resolution = current.map(|index| carry::resolve(&view.found[index].target, &gaps)).unwrap_or_default();
        let picked = Picked { gaps, resolution };
        let sentence = match (&offered, current) {
            (Some(offered), _) if offered.rows.is_empty() && !offered.held_back.is_empty() => {
                tf("s_bc_nur_belegt", &[("0", Arg::from(offered.held_back.len()))])
            }
            (Some(offered), _) if offered.rows.is_empty() => t("s_bc_zurueck_keine"),
            (Some(offered), _) => {
                let key = if offered.total == 1 { "s_bc_zurueck_eins" } else { "s_bc_zurueck" };
                tf(key, &[("0", Arg::from(offered.total))])
            }
            (None, _) => t("s_bc_alles_da"),
        };
        if ui.available_width() >= WIDE {
            egui::containers::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    ui.add(egui::Label::new(&sentence).wrap());
                },
                |ui| pick = source_choice(ui, scheme, view, current),
            );
        } else {
            ui.add(egui::Label::new(&sentence).wrap());
            pick = source_choice(ui, scheme, view, current);
        }
        if let (Some(index), Some(offered)) = (current, &offered) {
            let key = source_key(&view.found[index]);
            ui.add_space(GAP / 2.0);
            if !offered.rows.is_empty() {
                toggles = table(ui, scheme, view, &key, offered, &picked, names);
            }
            if let Some(shared) = held_back_section(ui, scheme, offered, names, view.unfold, index, quiet) {
                act = Some(shared);
            }
            side_section(ui, scheme, &offered.gone, names, carry::Kind::Gone, view.unfold);
            side_section(ui, scheme, &offered.renumbered, names, carry::Kind::Renumbered, view.unfold);
            if deck_section(ui, scheme, offered, names, view.unfold, quiet) {
                act = Some(CarryAct::CarryDeck(index));
            }
            ui.add_space(GAP / 2.0);
            let count = picked.resolution.applied.len();
            let label =
                tf(if count == 1 { "s_bc_uebernehmen_eins" } else { "s_bc_uebernehmen" }, &[("0", Arg::from(count))]);
            ui.horizontal_wrapped(|ui| {
                let nothing = t("s_bc_nichts");
                let reason = quiet.or((count == 0).then_some(nothing.as_str()));
                let button = widgets::Button::new(&label, ButtonKind::Strong, scheme).icon("copy").blocked(reason);
                if ui.add(button).on_hover_text(t("s_bc_hilfe")).clicked() && count > 0 {
                    act = Some(CarryAct::Carry(index));
                }
                if let Some(reason) = quiet {
                    small(ui, scheme, reason);
                }
            });
            // The calm way out: the state of now is kept and these keys are not offered any more (the same
            // action as "Remember the current bindings").
            ui.horizontal_wrapped(|ui| {
                let label = t("s_bc_so_lassen");
                let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("circle-check");
                if ui.add(button).on_hover_text(t("s_bc_so_lassen_h")).clicked() {
                    act = Some(CarryAct::Remember);
                }
            });
            if count > 0 {
                small(ui, scheme, &tf("s_bc_so_lassen_haken", &[("0", Arg::from(count))]));
            }
        }
    }
    if let Some(key) = pick {
        state.picked = Some(key);
    }
    if let Some(index) = current {
        let key = source_key(&state.found[index]);
        for (action, on) in toggles {
            if on {
                state.off.remove(&(key.clone(), action));
            } else {
                state.off.insert((key.clone(), action));
            }
        }
    }
    undo_button(ui, scheme, state, quiet).or(act)
}

#[cfg(test)]
mod tests;
