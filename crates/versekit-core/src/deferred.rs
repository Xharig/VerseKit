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

//! Big read-only structures (thousands of patterns, whole language files) that must never be freed one piece at a
//! time on the thread that draws the window.
//!
//! [`Deferred`] holds such a value. When it goes, the value is handed to a thread of its own that frees it, or, once
//! [`begin_shutdown`] was called, it is left to the operating system, which takes the whole memory of the process
//! back at once. Only data that nothing has to write may be held this way: a value that writes in its `drop` (a file,
//! a lock) has to go the ordinary way, before [`begin_shutdown`].

use std::any::Any;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Set once the program ends: values that go from then on are not freed at all.
static SHUTDOWN: AtomicBool = AtomicBool::new(false);
/// Values handed to the freeing thread and not freed yet.
static PENDING: AtomicUsize = AtomicUsize::new(0);
/// The way to the freeing thread; `None` when it could not be started.
static CHUTE: OnceLock<Option<Mutex<Way>>> = OnceLock::new();

/// The sending end of the way to the freeing thread.
type Way = Sender<Box<dyn Any + Send>>;

thread_local! {
    /// True on the freeing thread itself: what goes there is freed on the spot.
    static ON_THE_CHUTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn chute() -> Option<&'static Mutex<Way>> {
    CHUTE
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Box<dyn Any + Send>>();
            let started = std::thread::Builder::new().name("deferred-drop".into()).spawn(move || {
                ON_THE_CHUTE.with(|c| c.set(true));
                while let Ok(value) = rx.recv() {
                    drop(value);
                    PENDING.fetch_sub(1, Ordering::SeqCst);
                }
            });
            started.ok().map(|_| Mutex::new(tx))
        })
        .as_ref()
}

/// Set by measurements: values are freed on the spot, as a plain value would be.
static INLINE: AtomicBool = AtomicBool::new(false);

/// For measurements and their counter test only: with `on` a [`Deferred`] frees its value on the thread that drops
/// it.
#[doc(hidden)]
pub fn free_inline(on: bool) {
    INLINE.store(on, Ordering::SeqCst);
}

/// Frees `value` away from the calling thread, or not at all during the shutdown.
fn dispose(value: Box<dyn Any + Send>) {
    if INLINE.load(Ordering::SeqCst) {
        drop(value);
        return;
    }
    if SHUTDOWN.load(Ordering::SeqCst) {
        std::mem::forget(value);
        return;
    }
    if ON_THE_CHUTE.with(|c| c.get()) {
        drop(value);
        return;
    }
    let Some(chute) = chute() else {
        std::mem::forget(value);
        return;
    };
    PENDING.fetch_add(1, Ordering::SeqCst);
    let sent = chute.lock().unwrap_or_else(|e| e.into_inner()).send(value);
    if let Err(back) = sent {
        PENDING.fetch_sub(1, Ordering::SeqCst);
        std::mem::forget(back.0);
    }
}

/// From now on a [`Deferred`] that goes is left alone. Called after everything the program writes at its end is
/// written.
pub fn begin_shutdown() {
    SHUTDOWN.store(true, Ordering::SeqCst);
}

/// For tests only: values go the ordinary way again.
#[doc(hidden)]
pub fn end_shutdown() {
    SHUTDOWN.store(false, Ordering::SeqCst);
}

/// Waits until the freeing thread has freed everything handed to it, at most `limit`; true when nothing is left.
pub fn settle(limit: Duration) -> bool {
    let start = Instant::now();
    while PENDING.load(Ordering::SeqCst) > 0 {
        if start.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// A value that is freed on a thread of its own (or not at all at the end of the program).
pub struct Deferred<T: Send + 'static>(Option<T>);

impl<T: Send + 'static> Deferred<T> {
    pub fn new(value: T) -> Deferred<T> {
        Deferred(Some(value))
    }
}

impl<T: Send + 'static> Deref for Deferred<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_ref().expect("a deferred value is there until it goes")
    }
}

impl<T: Send + 'static> DerefMut for Deferred<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("a deferred value is there until it goes")
    }
}

impl<T: Send + Default + 'static> Default for Deferred<T> {
    fn default() -> Deferred<T> {
        Deferred::new(T::default())
    }
}

impl<T: Send + 'static> Drop for Deferred<T> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            dispose(Box::new(value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Remembers on which thread it was freed.
    struct Mark(Arc<Mutex<Option<String>>>);
    impl Drop for Mark {
        fn drop(&mut self) {
            *self.0.lock().unwrap() = Some(std::thread::current().name().unwrap_or("").to_string());
        }
    }

    #[test]
    fn a_deferred_value_is_freed_on_the_thread_of_its_own() {
        let seen = Arc::new(Mutex::new(None));
        drop(Deferred::new(Mark(Arc::clone(&seen))));
        assert!(settle(Duration::from_secs(5)));
        assert_eq!(seen.lock().unwrap().as_deref(), Some("deferred-drop"));
    }
}
