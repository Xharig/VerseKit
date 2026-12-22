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

//! Rare small writes of the first frames (a note that was told, a moment that was counted from) that must not make
//! the thread that draws the window wait for the write lock of another process.
//!
//! [`run`] hands the write to a thread of its own and returns at once; [`finish`] at the end of the program waits
//! for the writes still pending, for a limited time, so a quick end loses none of them.

use std::sync::mpsc::{self, Sender};
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// How long the end of the program waits for the writes still pending.
pub const FINISH_WAIT: Duration = Duration::from_secs(2);

type Job = Box<dyn FnOnce() + Send>;

/// A queue of writes and the thread that does them one after the other, in the order they came.
#[derive(Default)]
pub struct Writer {
    sender: Mutex<Option<Sender<Job>>>,
    pending: Mutex<usize>,
    done: Condvar,
}

/// Counts a write as done, also when it panicked.
struct Done<'a>(&'a Writer);

impl Drop for Done<'_> {
    fn drop(&mut self) {
        let mut pending = self.0.pending.lock().unwrap_or_else(PoisonError::into_inner);
        *pending = pending.saturating_sub(1);
        self.0.done.notify_all();
    }
}

impl Writer {
    /// Hands `job` to the thread of the writer and returns at once. Only where no thread can be started the job
    /// runs here.
    pub fn run(&'static self, job: impl FnOnce() + Send + 'static) {
        *self.pending.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        let rejected = {
            let mut sender = self.sender.lock().unwrap_or_else(PoisonError::into_inner);
            if sender.is_none() {
                *sender = self.start();
            }
            match sender.as_ref() {
                Some(way) => way.send(Box::new(job)).err().map(|failed| failed.0),
                None => Some(Box::new(job) as Job),
            }
        };
        if let Some(job) = rejected {
            let _done = Done(self);
            job();
        }
    }

    fn start(&'static self) -> Option<Sender<Job>> {
        let (way, jobs) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("spaet-schreiben".into())
            .spawn(move || {
                while let Ok(job) = jobs.recv() {
                    let _done = Done(self);
                    job();
                }
            })
            .ok()
            .map(|_| way)
    }

    /// Waits until every write handed over so far is done, but no longer than `limit`. `false` when writes are left.
    pub fn finish(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        while *pending > 0 {
            let Some(left) = deadline.checked_duration_since(Instant::now()) else { return false };
            pending = self.done.wait_timeout(pending, left).unwrap_or_else(PoisonError::into_inner).0;
        }
        true
    }
}

static WRITER: OnceLock<Writer> = OnceLock::new();

fn writer() -> &'static Writer {
    WRITER.get_or_init(Writer::default)
}

/// Does `job` on the thread of the late writes, without making the caller wait.
pub fn run(job: impl FnOnce() + Send + 'static) {
    writer().run(job);
}

/// At the end of the program: waits for the late writes still pending, no longer than `limit`.
pub fn finish(limit: Duration) {
    if !writer().finish(limit) {
        crate::trail::step("Spaetes Schreiben: beim Beenden noch offen");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn leaked() -> &'static Writer {
        Box::leak(Box::new(Writer::default()))
    }

    #[test]
    fn a_slow_write_does_not_hold_the_caller_and_the_end_still_waits_for_it() {
        let writer = leaked();
        let written = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&written);
        let started = Instant::now();
        writer.run(move || {
            std::thread::sleep(Duration::from_millis(300));
            flag.store(true, Ordering::SeqCst);
        });
        assert!(started.elapsed() < Duration::from_millis(100), "the caller waited {:?}", started.elapsed());
        assert!(!written.load(Ordering::SeqCst), "not yet written when the caller goes on");
        assert!(writer.finish(Duration::from_secs(5)), "the end waits");
        assert!(written.load(Ordering::SeqCst), "a quick end loses nothing");
    }

    #[test]
    fn the_end_gives_up_after_its_limit_and_says_so() {
        let writer = leaked();
        writer.run(|| std::thread::sleep(Duration::from_millis(400)));
        assert!(!writer.finish(Duration::from_millis(30)));
        assert!(writer.finish(Duration::from_secs(5)));
    }

    /// Holds the write lock of the settings on a thread of its own for `ms` milliseconds.
    fn hold_the_lock(ms: u64) -> std::thread::JoinHandle<()> {
        let (ready, hold) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let _lock = crate::jsonio::lock_saves();
            ready.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(ms));
        });
        hold.recv().unwrap();
        handle
    }

    fn paths_of(dir: &crate::testdir::Dir) -> crate::paths::Paths {
        use crate::paths::{Host, Paths};
        let home = dir.path().to_string_lossy().replace('\\', "/");
        let host = Host::new(
            crate::pypath::Flavor::Posix,
            &[("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str())],
            &home,
        );
        Paths::new(host)
    }

    /// The rare writes of the first frames wait for no lock and are all written when the end comes.
    #[test]
    fn the_rare_writes_of_the_first_frames_do_not_wait_for_the_lock_and_are_not_lost() {
        use crate::jsonio::Value;
        let dir = crate::testdir::Dir::new("spaet-schreiben");
        let paths = paths_of(&dir);
        // A mark of the backup of the first start that the player has not been told about.
        let mut mark = Vec::new();
        crate::jsonio::map_set(&mut mark, "sicherung", Value::str("sicherung.zip"));
        crate::jsonio::save_json(&paths.app_file(crate::first_backup::MARK_FILE), &Value::Object(mark), 2, false)
            .unwrap();
        assert!(crate::first_backup::hint(&paths).is_some());
        // A waiting update: the moment is not kept yet.
        let own = "5.2.4";

        let lock = hold_the_lock(500);
        let started = Instant::now();
        assert!(!crate::star_hint::due_late(&paths, 1_700_000_000), "the clock starts, nothing is due");
        crate::star_hint::shown_late(&paths);
        crate::first_backup::hint_shown_late(&paths);
        let since = crate::auto_update::offered_since_late(&paths, own, true, 1_700_000_000.0);
        assert_eq!(since, Some(1_700_000_000.0));
        assert!(started.elapsed() < Duration::from_millis(250), "the caller waited {:?}", started.elapsed());
        lock.join().unwrap();

        finish(Duration::from_secs(10));
        let fresh = paths_of(&dir);
        assert_eq!(fresh.setting_int(crate::star_hint::SINCE, 0, None, None), 1_700_000_000, "the clock");
        assert!(fresh.setting_bool(crate::star_hint::SHOWN, false), "the card was seen");
        assert!(crate::first_backup::hint(&fresh).is_none(), "the player was told");
        assert_eq!(
            fresh.setting(crate::auto_update::OFFERED_SETTING).as_deref(),
            Some("5.2.4|1700000000"),
            "the moment of the offer"
        );
    }

    #[test]
    fn writes_come_in_the_order_they_were_handed_over() {
        let writer = leaked();
        let seen = Arc::new(Mutex::new(Vec::new()));
        for n in 0..20 {
            let seen = Arc::clone(&seen);
            writer.run(move || seen.lock().unwrap().push(n));
        }
        assert!(writer.finish(Duration::from_secs(5)));
        assert_eq!(*seen.lock().unwrap(), (0..20).collect::<Vec<_>>());
    }
}
