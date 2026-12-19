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

//! The thread that keeps the book while the program runs: it reads the stream like every other reader of the
//! telemetry (only `127.0.0.1`, only the stream, nothing switched in the game, nothing sent), looks at the values
//! once a second and saves the book. Without a server, or with the telemetry turned off in VerseKit, it does
//! nothing and writes nothing.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::causes;
use super::record::{Recorder, Sample};
use super::{load, save};
use crate::paths::Paths;
use crate::telemetry::{self, Link, Reader, State};

/// The time between two looks.
const LOOK: Duration = Duration::from_secs(1);
/// The longest time a change that is not urgent waits for a save, in seconds.
const SAVE_EVERY: u64 = 30;
/// The time between two looks into the logs for the cause of a death, in seconds.
const RESOLVE_EVERY: i64 = 30;

/// What a look did to the connection of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    Began,
    Ended,
}

/// One look: the state of the stream goes into the recorder at `at`.
pub fn step(recorder: &mut Recorder, state: &State, link: Link, at: i64, now: Instant) -> Step {
    let reading = link == Link::Reading && state.messages() > 0;
    if !reading {
        if recorder.is_live() {
            recorder.end();
            return Step::Ended;
        }
        return Step::Nothing;
    }
    let began = !recorder.is_live();
    if began {
        recorder.begin(at);
    }
    recorder.observe(&Sample::of(state, now), at);
    if began { Step::Began } else { Step::Nothing }
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
}

/// What every look also gets: the balance the stream shows (`None` while it shows none) and the time.
pub type Balance = Box<dyn FnMut(Option<i64>, i64) + Send>;

/// Starts the thread on the data folder of `paths`; it lives as long as the program. `balance` hears every look.
pub fn spawn(paths: Paths, balance: Balance) {
    let paths = Arc::new(paths);
    let guard = crate::writeguard::state();
    let _ = std::thread::Builder::new().name("telemetriebuch".into()).spawn(move || {
        crate::writeguard::adopt(&guard);
        run(&paths, balance);
    });
}

fn run(paths: &Arc<Paths>, mut balance: Balance) {
    let own = Arc::clone(paths);
    let reader =
        Reader::start(telemetry::passphrase_of(Paths::new(own.host.clone())), move || telemetry::enabled(&own), || {});
    let mut recorder = Recorder::new(load(paths));
    // Deaths the last run left open: the logs are complete by now.
    if causes::resolve(&mut recorder.book, paths, unix_now(), true) {
        save(paths, &recorder.book);
    }
    let mut saved = Instant::now();
    let mut resolved = unix_now();
    loop {
        std::thread::sleep(LOOK);
        let (state, link) = reader.snapshot();
        let at = unix_now();
        let reading = link == Link::Reading && state.messages() > 0;
        balance(reading.then(|| Sample::of(&state, Instant::now()).balance).flatten(), at);
        let step = step(&mut recorder, &state, link, at, Instant::now());
        let ended = step == Step::Ended;
        let (dirty, urgent) = recorder.take_dirty();
        let mut changed = false;
        if ended || at - resolved >= RESOLVE_EVERY {
            resolved = at;
            changed = causes::resolve(&mut recorder.book, paths, at, ended);
        }
        if urgent || changed || ended || (dirty && saved.elapsed().as_secs() >= SAVE_EVERY) {
            save(paths, &recorder.book);
            saved = Instant::now();
        } else if dirty {
            // Not saved yet: the next look must find it again.
            recorder.mark_dirty();
        }
    }
}
