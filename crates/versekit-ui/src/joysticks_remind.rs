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

//! The reminder after a patch: bindings are lost or factory keys changed. Looked at once at the start in a thread of
//! its own, told once per archive of the game, and switched off for good with one button (or on the page
//! "Steuerung"). It only says so; nothing is ever written into the game by it.

use std::sync::mpsc::{self, Receiver};

use versekit_core::joysticks_memory as memory;
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;

use crate::widgets::{self, ButtonKind};

/// The setting that switches the reminder off.
pub const SETTING: &str = "belegung_erinnerung";

/// What there is to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// Lost lines and changed factory keys.
    pub lost: usize,
    pub changed: usize,
    pub channel: String,
    pub mark: String,
}

/// What the player answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Show me the page.
    Look,
    Close,
    /// Never remind again.
    Off,
}

#[derive(Default)]
pub struct Reminder {
    started: bool,
    job: Option<Receiver<Option<Notice>>>,
    open: Option<Notice>,
}

/// What a look at the channel of `paths` would tell the player; `None` while the reminder is off, nothing is lost or
/// changed, or the player was told about this archive already.
fn look(paths: &Paths) -> Option<Notice> {
    if !paths.setting_bool(SETTING, true) {
        return None;
    }
    let found = crate::joysticks_carry::look(paths);
    let memory_found = found.memory?;
    // Another channel is a place to take from, never a loss of this one.
    // Where the player had a state remembered, only what was lost since then counts, not what older copies hold.
    let kept = memory_found.remembered.is_some();
    let by_itself = |source: &&versekit_core::joysticks_carry::Source| {
        source.own && (!kept || matches!(source.origin, versekit_core::joysticks_carry::Origin::Remembered(_)))
    };
    let lost = found.sources.iter().filter(by_itself).map(versekit_core::joysticks_carry::Source::lost).max();
    let lost = lost.unwrap_or(0);
    let changed = memory_found.changes.len();
    let new = lost + changed > 0 && memory::untold(paths, &memory_found.channel, &memory_found.mark);
    new.then_some(Notice { lost, changed, channel: memory_found.channel, mark: memory_found.mark })
}

impl Reminder {
    /// Puts a reminder up without the look (the tests).
    #[cfg(test)]
    pub(crate) fn ask(&mut self, notice: Notice) {
        self.started = true;
        self.open = Some(notice);
    }

    /// Starts the look the first time it is called with a place to look at, and takes its answer.
    pub fn poll(&mut self, paths: &Paths) {
        if !self.started {
            self.started = true;
            let (sender, receiver) = mpsc::channel();
            let copy = paths.working_copy();
            let guard = versekit_core::writeguard::state();
            let spawned = std::thread::Builder::new().name("joysticks-remind".into()).spawn_with_language(move || {
                versekit_core::writeguard::adopt(&guard);
                let _ = sender.send(look(&copy));
            });
            if spawned.is_ok() {
                self.job = Some(receiver);
            }
        }
        if let Some(receiver) = &self.job {
            match receiver.try_recv() {
                Ok(found) => {
                    self.job = None;
                    self.open = found;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.job = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    /// Is the look still on its way? (The window must be drawn again to take its answer.)
    pub fn waiting(&self) -> bool {
        self.job.is_some()
    }

    /// Draws the window while there is something to say; gives the answer, once. Showing it counts as told.
    pub fn show(&mut self, ctx: &egui::Context, scheme: &Scheme, paths: &Paths) -> Option<Answer> {
        let notice = self.open.clone()?;
        let (answer, close) = widgets::dialog(ctx, scheme, "belegung-erinnerung", |ui| {
            widgets::heading(ui, scheme, &t("s_be_titel"));
            if notice.lost > 0 {
                ui.label(tf("s_be_verloren", &[("0", Arg::from(notice.lost))]));
            }
            if notice.changed > 0 {
                ui.label(tf("s_be_geaendert", &[("0", Arg::from(notice.changed))]));
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let mut answer = None;
                let word = t("s_be_ansehen");
                let look = widgets::Button::new(&word, ButtonKind::Strong, scheme).icon("arrow-right");
                if ui.add(look).clicked() {
                    answer = Some(Answer::Look);
                }
                let later_word = t("s_be_spaeter");
                let later = widgets::Button::new(&later_word, ButtonKind::Normal, scheme);
                if ui.add(later).clicked() {
                    answer = Some(Answer::Close);
                }
                let off_word = t("s_be_nicht_mehr");
                let off = widgets::Button::new(&off_word, ButtonKind::Normal, scheme);
                if ui.add(off).on_hover_text(t("s_be_nicht_mehr_h")).clicked() {
                    answer = Some(Answer::Off);
                }
                answer
            })
            .inner
        });
        let answer = answer.or_else(|| close.then_some(Answer::Close));
        if let Some(answer) = answer {
            self.open = None;
            memory::told(paths, &notice.channel, &notice.mark);
            if answer == Answer::Off {
                paths.set_setting(SETTING, versekit_core::jsonio::Value::Bool(false));
            }
        }
        answer
    }
}

#[cfg(test)]
mod tests;
