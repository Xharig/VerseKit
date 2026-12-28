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

//! What the window knows about the running game, asked beside the window: the process list can take seconds on a
//! busy computer, and no frame waits for it. Every display shows the same last answer. What writes into the game or
//! deletes does not read this: it asks afresh at the click.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use versekit_core::game_start::{self, RunState};
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::paths::Paths;

/// How often the game is looked at while something shows it (seconds).
pub(crate) const GAME_LOOK_SECONDS: f64 = 2.0;

/// An answer read in a thread of its own: at most one reading at a time, the last answer in between.
pub(crate) struct Look<T> {
    inner: Arc<Mutex<Inner<T>>>,
}

struct Inner<T> {
    /// `None` before the first answer.
    found: Option<T>,
    /// The time of the frame the last reading was started at.
    asked_at: Option<f64>,
    busy: bool,
    /// An answer other than the one before arrived and nobody took note yet.
    news: bool,
    /// The window to draw again when an answer arrives.
    wake: Option<egui::Context>,
}

impl<T> Default for Look<T> {
    fn default() -> Self {
        let inner = Inner { found: None, asked_at: None, busy: false, news: false, wake: None };
        Look { inner: Arc::new(Mutex::new(inner)) }
    }
}

impl<T> Clone for Look<T> {
    fn clone(&self) -> Self {
        Look { inner: self.inner.clone() }
    }
}

fn lock<T>(inner: &Mutex<Inner<T>>) -> MutexGuard<'_, Inner<T>> {
    inner.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<T: Clone + PartialEq + Send + 'static> Look<T> {
    /// The last answer, and a new reading by `read` started when the one before is `every` seconds old. `now` is the
    /// time of the frame; `ctx` is drawn again when an answer arrives.
    pub(crate) fn get(
        &self,
        now: f64,
        every: f64,
        ctx: Option<&egui::Context>,
        read: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        let mut inner = lock(&self.inner);
        if let Some(ctx) = ctx {
            inner.wake = Some(ctx.clone());
        }
        let due = !inner.busy && inner.asked_at.is_none_or(|at| !(0.0..every).contains(&(now - at)));
        if due {
            inner.busy = true;
            inner.asked_at = Some(now);
            let shared = self.inner.clone();
            let started = std::thread::Builder::new().name("spiel-blick".into()).spawn_with_language(move || {
                let answer = read();
                let mut inner = lock(&shared);
                inner.busy = false;
                if inner.found.as_ref() != Some(&answer) {
                    inner.news = true;
                    inner.found = Some(answer);
                }
                if let Some(ctx) = &inner.wake {
                    ctx.request_repaint();
                }
            });
            if started.is_err() {
                inner.busy = false;
            }
        }
        inner.found.clone()
    }

    /// The last answer without starting a reading.
    pub(crate) fn last(&self) -> Option<T> {
        lock(&self.inner).found.clone()
    }

    /// Did an answer arrive that differs from the one before? Said once.
    pub(crate) fn take_news(&self) -> bool {
        std::mem::take(&mut lock(&self.inner).news)
    }

    /// The next look reads again, whatever the time (the tests).
    #[cfg(test)]
    pub(crate) fn expire(&self) {
        lock(&self.inner).asked_at = None;
    }

    /// Waits until no reading is under way (the tests).
    #[cfg(test)]
    pub(crate) fn settle(&self) {
        let start = std::time::Instant::now();
        while lock(&self.inner).busy && start.elapsed() < std::time::Duration::from_secs(30) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

/// What a look at the process list and the game logs told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameState {
    /// The process list: `None` when it cannot be read.
    pub(crate) process: Option<bool>,
    /// What the words say (`overlay::game_running`), as the overlay and the foot bar do.
    pub(crate) running: bool,
    /// What the rules for writing into the game say (`game_start::run_state`), for greying a button.
    pub(crate) state: RunState,
    /// Gone from the process list with its log still fresh.
    pub(crate) ended: bool,
}

/// How the process list is asked (a stand-in in tests).
pub(crate) type AskProcess = fn(&Paths) -> Option<bool>;

/// Whether the game is in the process list (`game_start::game_process`); `None` when it cannot be read or a made-up
/// machine of a test asks not to look (`game_start::ENV_NO_PROCESS`).
pub(crate) fn game_process_of(paths: &Paths) -> Option<bool> {
    if paths.host.var(game_start::ENV_NO_PROCESS).is_some() { None } else { game_start::game_process() }
}

/// The one look at the game of a window; its clones share the answer.
#[derive(Clone)]
pub(crate) struct GameLook {
    pub(crate) ask: AskProcess,
    pub(crate) look: Look<GameState>,
}

impl Default for GameLook {
    fn default() -> Self {
        GameLook { ask: game_process_of, look: Look::default() }
    }
}

impl GameLook {
    /// The last state of the game; `None` before the first answer. See [`Look::get`].
    pub(crate) fn get(&self, now: f64, paths: &Paths, ctx: Option<&egui::Context>) -> Option<GameState> {
        let ask = self.ask;
        let own = paths.working_copy();
        self.look.get(now, GAME_LOOK_SECONDS, ctx, move || state_of(&own, ask(&own)))
    }
}

/// The state of the game from the answer of the process list and the game logs.
fn state_of(paths: &Paths, process: Option<bool>) -> GameState {
    let reason = game_start::not_quiet_seen(paths, process);
    GameState {
        process,
        running: versekit_core::overlay::game_running(process, versekit_core::overlay::log_age(paths)),
        state: game_start::state_from(reason.as_ref()),
        ended: matches!(
            versekit_core::game_files::quiet_result(reason),
            Err(versekit_core::game_files::WriteError::GameEnded)
        ),
    }
}
