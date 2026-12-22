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

//! The one note that asks for a star on GitHub: when it is due, and that it was shown. Nothing is sent
//! anywhere; all of it stands in the settings of this computer.
//!
//! The clock starts the first time the question is asked, not with the oldest log: otherwise a player with
//! old logs would see the note minutes after installing.

use crate::jsonio::Value;
use crate::paths::Paths;
use crate::playtime;

/// The switch of the settings (default on).
pub const SETTING: &str = "stern_hinweis";
/// When the clock started (seconds since 1970).
pub const SINCE: &str = "stern_hinweis_seit";
/// Set once the note stood on the screen.
pub const SHOWN: &str = "stern_hinweis_gezeigt";
/// Where the button leads.
pub const ADDRESS: &str = "https://github.com/Xharig/VerseKit";
/// Days of use after which the note is due.
pub const DAYS: i64 = 14;
/// Hours played since the clock started after which the note is due.
pub const PLAY_HOURS: i64 = 10;

/// Is the note due at `now` (seconds since 1970)? Starts the clock where it does not run yet.
pub fn due(paths: &Paths, now: i64) -> bool {
    let (due, start) = look(paths, now);
    if let Some(start) = start {
        paths.set_setting(SINCE, Value::int(start));
    }
    due
}

/// [`due`] without waiting for the write lock: the start of the clock is written by the thread of the late writes
/// ([`crate::late_write`]).
pub fn due_late(paths: &Paths, now: i64) -> bool {
    let (due, start) = look(paths, now);
    if let Some(start) = start {
        let paths = paths.working_copy();
        crate::late_write::run(move || {
            paths.set_setting(SINCE, Value::int(start));
        });
    }
    due
}

/// Whether the note is due, and the start of the clock when it has to be written down.
fn look(paths: &Paths, now: i64) -> (bool, Option<i64>) {
    if !paths.setting_bool(SETTING, true) || paths.setting_bool(SHOWN, false) {
        return (false, None);
    }
    let since = paths.setting_int(SINCE, 0, None, None);
    // No start yet, or one in the future (a changed clock): count from now.
    if since <= 0 || since > now {
        return (false, Some(now));
    }
    (now - since >= DAYS * 86_400 || played_since(&playtime::spans(paths), since) >= PLAY_HOURS * 3600, None)
}

/// Writes down that the note was seen: it never comes again. `false` when that could not be stored.
pub fn shown(paths: &Paths) -> bool {
    paths.set_setting(SHOWN, Value::Bool(true))
}

/// [`shown`] without waiting for the write lock: the thread of the late writes does it, and the end of the program
/// waits for it ([`crate::late_write::finish`]).
pub fn shown_late(paths: &Paths) {
    let paths = paths.working_copy();
    crate::late_write::run(move || {
        shown(&paths);
    });
}

/// The seconds played after `since`; overlapping sessions count once.
fn played_since(spans: &[(i64, i64)], since: i64) -> i64 {
    let after: Vec<(i64, i64)> =
        spans.iter().map(|(from, to)| ((*from).max(since), *to)).filter(|(from, to)| to > from).collect();
    playtime::merge_spans(&after).iter().map(|(from, to)| to - from).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::Host;
    use crate::pypath::Flavor;

    const NOW: i64 = 1_700_000_000;
    const HOUR: i64 = 3600;

    fn data(name: &str) -> (std::path::PathBuf, Paths) {
        let dir = std::env::temp_dir().join(format!("versekit-stern-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        let home = dir.to_string_lossy().replace('\\', "/");
        let host = Host::new(Flavor::Posix, &[("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str())], &home);
        (dir, Paths::new(host))
    }

    fn played(paths: &Paths, from: i64, to: i64) {
        let session = Value::Object(vec![("von".into(), Value::int(from)), ("bis".into(), Value::int(to))]);
        let mut book = playtime::load(paths);
        crate::jsonio::map_set(&mut book, "sitzungen", Value::Array(vec![session]));
        assert!(playtime::save(paths, &mut book));
    }

    #[test]
    fn the_clock_starts_at_the_first_look_and_two_weeks_make_the_note_due() {
        let (dir, paths) = data("tage");
        assert!(!due(&paths, NOW), "never at the first look");
        assert_eq!(paths.setting_int(SINCE, 0, None, None), NOW);
        assert!(!due(&paths, NOW + DAYS * 86_400 - 1));
        assert!(due(&paths, NOW + DAYS * 86_400));
        assert!(shown(&paths));
        assert!(!due(&paths, NOW + 100 * 86_400), "once");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_switched_off_note_is_never_due_and_a_start_in_the_future_starts_again() {
        let (dir, paths) = data("aus");
        assert!(!due(&paths, NOW));
        assert!(paths.set_setting(SETTING, Value::Bool(false)));
        assert!(!due(&paths, NOW + 100 * 86_400));
        assert!(paths.set_setting(SETTING, Value::Bool(true)));
        assert!(!due(&paths, NOW - 100), "the clock was set back");
        assert_eq!(paths.setting_int(SINCE, 0, None, None), NOW - 100);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_play_after_the_start_of_the_clock_counts_and_overlaps_count_once() {
        // Before the start: nothing; across it: the part after.
        assert_eq!(played_since(&[(NOW - 20 * HOUR, NOW - 10 * HOUR)], NOW), 0);
        assert_eq!(played_since(&[(NOW - 5 * HOUR, NOW + 2 * HOUR)], NOW), 2 * HOUR);
        assert_eq!(played_since(&[(NOW, NOW + 6 * HOUR), (NOW + 4 * HOUR, NOW + 10 * HOUR)], NOW), 10 * HOUR);
    }

    #[test]
    fn ten_hours_played_make_the_note_due_before_the_two_weeks() {
        let (dir, paths) = data("stunden");
        assert!(!due(&paths, NOW));
        played(&paths, NOW + 10, NOW + 10 + 9 * HOUR);
        assert!(!due(&paths, NOW + 86_400), "nine hours are not enough");
        played(&paths, NOW + 10, NOW + 10 + 10 * HOUR);
        assert!(due(&paths, NOW + 86_400));
        let _ = std::fs::remove_dir_all(dir);
    }
}
