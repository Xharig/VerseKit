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

//! Waiting for a thread at the end of the program with a limit: a thread that reads the screen or asks the system
//! may hang in a call that never returns, and the program must still end. Only for threads that read; a thread that
//! writes is never given up (see `late_write`).

use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long the program waits for a reading thread at its end.
pub const READER_WAIT: Duration = Duration::from_secs(2);

/// Waits until `handle` is finished, at most `limit`, then joins it. A thread that is still running after the limit is
/// let go (it ends with the process). Gives `true` when it ended in time.
pub fn join_within<T>(handle: JoinHandle<T>, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    while !handle.is_finished() {
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let _ = handle.join();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn a_thread_that_hangs_is_let_go_after_the_limit_and_one_that_ends_is_joined() {
        let (release, held) = mpsc::channel::<()>();
        let hanging = std::thread::spawn(move || {
            let _ = held.recv();
        });
        let start = Instant::now();
        assert!(!join_within(hanging, Duration::from_millis(100)), "it did not end in time");
        assert!(start.elapsed() < Duration::from_secs(2), "waited {:?}", start.elapsed());
        let _ = release.send(());
        let quick = std::thread::spawn(|| 7);
        assert!(join_within(quick, Duration::from_secs(5)));
    }
}
