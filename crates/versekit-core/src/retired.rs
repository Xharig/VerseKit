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

//! A feature VerseKit no longer has: the one that pressed a key in the game by itself after a while without input
//! (it was called Anti-AFK). What of it stands on this computer is taken away at the start, without a word: its
//! settings and the file its state stood in. A player who used it gets one note why it is gone.

use crate::jsonio::{self, Value};
use crate::paths::Paths;

/// The settings the feature kept: its wait, whether keys of macro software counted, its shortcut and its switch.
pub const SETTINGS: [&str; 4] = ["anti_afk_sekunden", "anti_afk_makro_tasten", "hotkey_antiafk", "hotkey_antiafk_an"];
/// The file its state stood in (in the data folder).
pub const FILE: &str = "anti-afk.json";
/// Set when a player who used it is found; taken out once the note was shown.
pub const NOTICE: &str = "tastenautomatik_entfernt_melden";

/// Did the file of its state say that it was on or pressed?
fn file_says_used(path: &str) -> bool {
    let Ok(Value::Object(map)) = jsonio::read_json(path) else { return false };
    let get = |key: &str| map.iter().find(|(known, _)| known == key).map(|(_, value)| value);
    let on = matches!(get("an"), Some(Value::Bool(true)));
    let pressed = match get("gesendet") {
        Some(Value::Int(digits)) => digits.parse::<i64>().is_ok_and(|sent| sent > 0),
        Some(Value::Float(sent)) => *sent > 0.0,
        _ => false,
    };
    let since = get("an_seit").is_some_and(|value| !matches!(value, Value::Null));
    on || pressed || since
}

/// Takes the settings and the file away; where the player used the feature, the note is due. Gives whether it was
/// used. Nothing to take away: nothing happens, and nothing is written.
pub fn clean_up(paths: &Paths) -> bool {
    let settings = paths.settings();
    let had_settings = settings.iter().any(|(key, _)| SETTINGS.contains(&key.as_str()));
    let file = paths.app_file(FILE);
    let used = had_settings || file_says_used(&file);
    if had_settings {
        paths.remove_settings(&SETTINGS);
    }
    if std::path::Path::new(&file).exists() {
        let _ = std::fs::remove_file(&file);
    }
    if used {
        paths.set_setting(NOTICE, Value::Bool(true));
    }
    used
}

/// Is the note why it is gone due?
pub fn notice_due(paths: &Paths) -> bool {
    paths.setting_bool(NOTICE, false)
}

/// Writes down that the note was seen: it never comes again.
pub fn notice_shown(paths: &Paths) {
    paths.remove_settings(&[NOTICE]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::Host;
    use crate::pypath::Flavor;

    fn data(name: &str) -> (crate::testdir::Dir, Paths) {
        let dir = crate::testdir::Dir::new(name);
        let home = dir.path().to_string_lossy().replace('\\', "/");
        let host = Host::new(Flavor::Posix, &[("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str())], &home);
        (dir, Paths::new(host))
    }

    #[test]
    fn its_settings_go_quietly_the_others_stay_and_the_note_is_due_once() {
        let (_dir, paths) = data("tastenautomatik-einstellungen");
        assert!(paths.set_setting("sprache", Value::str("en")));
        assert!(paths.set_setting("anti_afk_sekunden", Value::int(120)));
        assert!(paths.set_setting("hotkey_antiafk", Value::str("Alt+F9")));
        assert!(clean_up(&paths), "a player who set it used it");
        let kept = paths.settings();
        for key in SETTINGS {
            assert!(!kept.iter().any(|(known, _)| known == key), "{key} gone");
        }
        assert_eq!(paths.setting("sprache").as_deref(), Some("en"), "the rest stays");
        assert!(notice_due(&paths));
        notice_shown(&paths);
        assert!(!notice_due(&paths), "once");
        assert!(!paths.settings().iter().any(|(key, _)| key == NOTICE), "and nothing of it stays");
        assert!(!clean_up(&paths), "the next start finds nothing");
        assert!(!notice_due(&paths));
    }

    #[test]
    fn the_file_of_its_state_goes_and_says_whether_it_was_used() {
        let (_dir, paths) = data("tastenautomatik-datei");
        let file = paths.app_file(FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().expect("folder")).expect("folder");
        std::fs::write(&file, r#"{"an": false, "gesendet": 0, "an_seit": null}"#).expect("file");
        assert!(!clean_up(&paths), "written by the overlay, never switched on: no note");
        assert!(!std::path::Path::new(&file).exists(), "the file goes all the same");
        assert!(!notice_due(&paths));
        for used in [r#"{"an": true}"#, r#"{"an": false, "gesendet": 3}"#, r#"{"an_seit": 1700000000}"#] {
            std::fs::write(&file, used).expect("file");
            assert!(clean_up(&paths), "{used}");
            assert!(!std::path::Path::new(&file).exists());
            assert!(notice_due(&paths));
            notice_shown(&paths);
        }
        std::fs::write(&file, "not json").expect("file");
        assert!(!clean_up(&paths), "a broken file says nothing");
        assert!(!std::path::Path::new(&file).exists());
    }

    #[test]
    fn nothing_to_take_away_writes_nothing() {
        let (_dir, paths) = data("tastenautomatik-nichts");
        assert!(!clean_up(&paths));
        assert!(!std::path::Path::new(&paths.settings_file()).exists(), "no settings file made for nothing");
    }
}
