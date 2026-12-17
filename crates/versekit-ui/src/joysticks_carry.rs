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
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;

use crate::joysticks_list::Names;
use crate::joysticks_page::{GAP, block_title, small};
use crate::key_map_page::action_name;
use crate::settings::Said;
use crate::widgets::{self, ButtonKind};

/// How often the files are looked at again, in seconds.
const EVERY: f64 = 15.0;
/// How many actions the list names before it says how many more there are.
const SHOWN: usize = 8;

/// What the block keeps.
#[derive(Default)]
pub struct CarryState {
    found: Vec<Source>,
    /// What the memory says about the channel; `None` before the first look.
    memory: Option<Found>,
    looked: bool,
    remind: bool,
    job: Option<Receiver<Look>>,
    looked_at: Option<f64>,
    /// The rows the player took the tick off: (place, action).
    off: std::collections::BTreeSet<(usize, String)>,
    /// The changed factory keys the player ticked to keep the old key of.
    keep: std::collections::BTreeSet<String>,
    /// The last change this block made, as long as it can be taken back.
    undo: Option<memory::Undo>,
}

/// What the player asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CarryAct {
    /// Carry over what the place with this number holds.
    Carry(usize),
    /// Keep the state of the file as it is now (asked first where one is kept already).
    Remember,
    /// Put the ticked old factory keys back as own bindings.
    KeepOld,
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
}

/// The places the missing bindings can be taken from and what the memory says, as the game of `paths` has them. The
/// lines of the remembered state that are lost are one more place.
pub fn look(paths: &Paths) -> Look {
    let mut sources = versekit_gamedata::control_profile::carry_sources(paths);
    let memory = versekit_gamedata::control_profile::memory_look(paths);
    if let Some(found) = &memory
        && let Some((stamp, compare)) = &found.remembered
    {
        let place = tf("s_bm_quelle", &[("0", Arg::from(stamp.as_str()))]);
        let source = Source { channel: place, copy: false, gaps: compare.gaps.clone() };
        if source.lost() > 0 {
            sources.push(source);
        }
    }
    Look { sources, memory, remind: paths.setting_bool(crate::joysticks_remind::SETTING, true) }
}

impl CarryState {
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
        let chosen: Vec<&carry::Gap> =
            source.gaps.iter().filter(|gap| self.is_on(index, gap)).collect();
        let said = match carry::restore(paths, &chosen, None, None) {
            Ok((done, written)) => {
                self.undo = memory::Undo::after(paths, &done, None, None);
                let backup = done.backup.unwrap_or_default();
                Said::note(tf("s_bc_fertig", &[("0", Arg::from(written)), ("1", Arg::from(backup.as_str()))]))
            }
            Err(failure) => failed(paths, &failure),
        };
        self.off.clear();
        self.invalidate();
        said
    }

    /// Keeps the state the file has now as the remembered one.
    pub fn remember(&mut self, paths: &Paths) -> Said {
        let said = match memory::own_now(paths) {
            Ok(own) => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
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

    /// The keys of the keyboard the player should look at, for the keyboard map: lost, changed or moved by the game.
    pub fn marks(&self) -> Vec<(String, Mark)> {
        let mut out = Vec::new();
        for source in &self.found {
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

    /// Whether the row of an action of the place `index` is ticked: every row that can be put back without a
    /// question, unless the player took the tick off.
    fn is_on(&self, index: usize, gap: &carry::Gap) -> bool {
        gap.lost() && gap.restorable() && gap.free() && !self.off.contains(&(index, gap.action.clone()))
    }

    /// How many lines the ticked rows of the place `index` put back.
    fn chosen(&self, index: usize) -> usize {
        self.found
            .get(index)
            .map_or(0, |source| source.gaps.iter().filter(|gap| self.is_on(index, gap)).map(|gap| gap.wanted.len()).sum())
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

/// The name of a place for the sentence: the channel, or the copy of it.
fn place(source: &Source) -> String {
    if source.copy { tf("s_bc_quelle_sicherung", &[("0", Arg::from(source.channel.as_str()))]) } else { source.channel.clone() }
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
            ui.add(egui::Label::new(tf("s_bm_seit", &[("0", Arg::from(stamp.as_str()))])).wrap());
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
    egui::ScrollArea::vertical().id_salt("standardtasten").max_height(260.0).min_scrolled_height(260.0).show(ui, |ui| {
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
    });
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

/// The lines of one action as the list says them: `v_toggle_all_doors: kb1_lalt+o, js2_button10 → seat_general`,
/// with what the file holds now where it differs, or what stands in the way.
fn line_of(gap: &carry::Gap) -> String {
    let mut line = tf(
        "s_bc_zeile",
        &[
            ("0", Arg::from(gap.action.as_str())),
            ("1", Arg::from(gap.wanted.join(", ").as_str())),
            ("2", Arg::from(gap.to.as_str())),
        ],
    );
    if gap.kind == carry::Kind::Different && !gap.now.is_empty() {
        line.push_str(&format!(" ({})", tf("s_bc_jetzt", &[("0", Arg::from(gap.now.join(", ").as_str()))])));
    }
    if let Some((_, other)) = gap.conflicts.first() {
        line.push_str(&format!(" ({})", tf("s_bc_konflikt", &[("0", Arg::from(other.as_str()))])));
    }
    line
}

/// The rows of a place: the lost ones that can be put back.
fn rows(source: &Source) -> Vec<&carry::Gap> {
    source.gaps.iter().filter(|gap| gap.lost() && gap.restorable()).collect()
}

/// Draws the block (nothing while there is nothing to carry over); gives what the player clicked. `quiet` is the
/// reason nothing may be written into the game now.
pub(crate) fn show(ui: &mut Ui, scheme: &Scheme, state: &mut CarryState, quiet: Option<&str>) -> Option<CarryAct> {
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
    let mut act = None;
    block_title(ui, scheme, &t("s_bc_titel"));
    for index in 0..state.found.len() {
        if index > 0 {
            ui.add_space(GAP);
        }
        let source = state.found[index].clone();
        let sentence = tf("s_bc_fehlen", &[("0", Arg::from(source.lost())), ("1", Arg::from(place(&source).as_str()))]);
        ui.add(egui::Label::new(sentence).wrap());
        ui.add_space(GAP / 2.0);
        let rows = rows(&source);
        for gap in rows.iter().take(SHOWN) {
            let mut on = state.is_on(index, gap);
            let changed = ui.add_enabled(gap.free(), egui::Checkbox::new(&mut on, line_of(gap))).changed();
            if changed {
                let key = (index, gap.action.clone());
                if on {
                    state.off.remove(&key);
                } else {
                    state.off.insert(key);
                }
            }
        }
        if rows.len() > SHOWN {
            small(ui, scheme, &tf("s_bc_mehr", &[("0", Arg::from(rows.len() - SHOWN))]));
        }
        ui.add_space(GAP / 2.0);
        let label = tf("s_bc_gewaehlt", &[("0", Arg::from(state.chosen(index)))]);
        let button = widgets::Button::new(&label, ButtonKind::Strong, scheme).icon("copy").blocked(quiet);
        if ui.add(button).on_hover_text(t("s_bc_hilfe")).clicked() && state.chosen(index) > 0 {
            act = Some(CarryAct::Carry(index));
        }
        if let Some(reason) = quiet {
            small(ui, scheme, reason);
        }
    }
    undo_button(ui, scheme, state, quiet).or(act)
}

#[cfg(test)]
mod tests;
