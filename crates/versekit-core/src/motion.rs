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

//! "Bewegung reduzieren": spinners, blinking and fading give way to calm displays.
//!
//! The setting [`SETTING`] holds the choice once the user made one; without it the program follows the system
//! (Windows: "Animationen anzeigen" under Barrierefreiheit › Visuelle Effekte). Switching takes effect at once
//! ([`set_reduced`]); the interface asks [`reduced`] every frame.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::jsonio::{Map, Value};

/// Setting that stores the choice; missing means: as the system says.
pub const SETTING: &str = "bewegung_reduzieren";

/// 0 = not decided yet, 1 = motion, 2 = reduced.
static REDUCED: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// A choice only this thread uses (0 = none, 1 = motion, 2 = reduced), for checks that draw both ways while other
    /// threads go on in theirs.
    static THREAD_REDUCED: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

const fn code(reduced: bool) -> u8 {
    if reduced { 2 } else { 1 }
}

/// Whether the system asks for less motion. Windows: the switch "Animationen anzeigen" is off. Elsewhere, and where
/// the system cannot be asked: no.
#[cfg(windows)]
pub fn system_reduces() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut animations: i32 = 1;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL into the given pointer, which lives for the call.
    let asked =
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animations).cast(), 0) };
    asked != 0 && animations == 0
}

/// Whether the system asks for less motion: not asked off Windows.
#[cfg(not(windows))]
pub fn system_reduces() -> bool {
    false
}

/// The choice stored in `settings`; without one, `system`.
pub fn choice_of(settings: &Map, system: bool) -> bool {
    match settings.iter().find(|(k, _)| k == SETTING).map(|(_, v)| v) {
        Some(Value::Bool(on)) => *on,
        _ => system,
    }
}

/// Whether motion is reduced now. Decided once from the settings and the system.
pub fn reduced() -> bool {
    match THREAD_REDUCED.with(std::cell::Cell::get) {
        1 => return false,
        2 => return true,
        _ => {}
    }
    match REDUCED.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let on = choice_of(&crate::paths::global().settings(), system_reduces());
            REDUCED.store(code(on), Ordering::Relaxed);
            on
        }
    }
}

/// Switches for this run, at once. A thread with a choice of its own (a check, never the program) switches only that.
pub fn set_reduced(on: bool) {
    if THREAD_REDUCED.with(std::cell::Cell::get) != 0 {
        THREAD_REDUCED.with(|c| c.set(code(on)));
    } else {
        REDUCED.store(code(on), Ordering::Relaxed);
    }
}

/// Switches for this thread only; the program and all other threads stay as they are.
pub fn set_thread_reduced(on: bool) {
    THREAD_REDUCED.with(|c| c.set(code(on)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_choice_wins_over_the_system() {
        let with = |v: Value| vec![(SETTING.to_string(), v)];
        assert!(choice_of(&with(Value::Bool(true)), false));
        assert!(!choice_of(&with(Value::Bool(false)), true));
        assert!(choice_of(&Vec::new(), true), "nothing stored: as the system says");
        assert!(!choice_of(&Vec::new(), false));
        assert!(choice_of(&with(Value::str("ja")), true), "anything else: as the system says");
    }

    #[test]
    fn a_choice_of_one_thread_does_not_reach_the_others() {
        set_thread_reduced(true);
        assert!(reduced());
        set_reduced(false);
        assert!(!reduced(), "this thread switches its own");
        std::thread::spawn(|| {
            set_thread_reduced(true);
            assert!(reduced());
        })
        .join()
        .expect("thread");
        assert!(!reduced(), "the other thread changed nothing here");
    }

    /// Asking the system never fails, whatever it answers.
    #[test]
    fn the_system_can_be_asked() {
        let _ = system_reduces();
    }
}
