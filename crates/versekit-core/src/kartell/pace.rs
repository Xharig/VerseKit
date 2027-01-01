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

//! How fast requests leave. The website takes 60 requests in a minute and among them 10 changes; before one too many
//! would leave, the thread waits. The limits here lie below those, because a second computer may use the same token.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The most requests in one [`WINDOW`].
pub const MOST: usize = 50;
/// The most changes among them.
pub const MOST_CHANGES: usize = 8;
/// A minute and a little more: a request may take longer on its way than the one after it.
pub const WINDOW: Duration = Duration::from_secs(62);

/// The time and the waiting of a [`Pace`].
pub trait Watch: Send + Sync {
    /// The time since a fixed moment.
    fn now(&self) -> Duration;
    fn sleep(&self, time: Duration);
}

struct System(Instant);

impl Watch for System {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// The requests of the last [`WINDOW`].
pub struct Pace {
    watch: Box<dyn Watch>,
    /// When each left, and whether it was a change; the oldest first.
    sent: Mutex<VecDeque<(Duration, bool)>>,
}

impl Default for Pace {
    fn default() -> Pace {
        Pace::with_watch(Box::new(System(Instant::now())))
    }
}

impl Pace {
    pub fn with_watch(watch: Box<dyn Watch>) -> Pace {
        Pace { watch, sent: Mutex::default() }
    }

    /// Notes a request that leaves now; without room for it nothing is noted and the time to wait comes back.
    fn enter(&self, change: bool) -> Option<Duration> {
        let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
        let now = self.watch.now();
        while sent.front().is_some_and(|(at, _)| *at + WINDOW <= now) {
            sent.pop_front();
        }
        let all = sent.front().filter(|_| sent.len() >= MOST);
        let mut changes = sent.iter().filter(|(_, change)| *change);
        let first_change = changes.next().filter(|_| change && changes.count() + 1 >= MOST_CHANGES);
        let free = all.into_iter().chain(first_change).map(|(at, _)| *at + WINDOW).max();
        if free.is_none() {
            sent.push_back((now, change));
        }
        free.map(|free| free.saturating_sub(now))
    }

    /// Waits until one more request may leave and notes it.
    pub fn wait(&self, change: bool) {
        while let Some(time) = self.enter(change) {
            self.watch.sleep(time);
        }
    }
}
