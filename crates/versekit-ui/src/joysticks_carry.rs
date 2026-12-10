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

use std::sync::mpsc::{self, Receiver};

use egui::Ui;
use versekit_core::joysticks_carry::{self as carry, Source};
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;

use crate::joysticks_page::{GAP, block_title, small};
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
    job: Option<Receiver<Vec<Source>>>,
    looked_at: Option<f64>,
    /// The rows the player took the tick off: (place, action).
    off: std::collections::BTreeSet<(usize, String)>,
}

/// What the player asked for.
pub(crate) enum CarryAct {
    /// Carry over what the place with this number holds.
    Carry(usize),
}

/// The places the missing bindings can be taken from, as the game of `paths` has them.
pub fn look(paths: &Paths) -> Vec<Source> {
    versekit_gamedata::control_profile::carry_sources(paths)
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
                Ok(found) => {
                    self.job = None;
                    self.found = found;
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
                let backup = done.backup.unwrap_or_default();
                Said::note(tf("s_bc_fertig", &[("0", Arg::from(written)), ("1", Arg::from(backup.as_str()))]))
            }
            Err(failure) => {
                let reason = if failure.game_not_quiet() {
                    versekit_core::game_files::check_quiet(paths).err().map_or_else(|| failure.text(), |e| e.reason())
                } else {
                    failure.text()
                };
                Said::fault(tf("s_bc_fehler", &[("0", Arg::from(reason.as_str()))]))
            }
        };
        self.off.clear();
        self.invalidate();
        said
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

    /// Whether there is anything to show.
    pub fn shows(&self) -> bool {
        !self.found.is_empty()
    }
}

/// The name of a place for the sentence: the channel, or the copy of it.
fn place(source: &Source) -> String {
    if source.copy { tf("s_bc_quelle_sicherung", &[("0", Arg::from(source.channel.as_str()))]) } else { source.channel.clone() }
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
    act
}

#[cfg(test)]
mod tests;
