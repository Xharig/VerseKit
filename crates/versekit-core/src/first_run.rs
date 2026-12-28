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

//! A computer that has nothing of the program yet: nothing is written under Documents before the player has
//! confirmed where the data shall lie.
//!
//! [`hold`] seals the default folder ([`writeguard::seal`], every thread) and keeps the settings written until
//! then in memory. [`confirm`] lifts the seal for the default folder; choosing another folder lifts it too
//! ([`Paths::set_setting`] of the storage folder). Then the settings kept are written where the data lie.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::jsonio::{self, Map, Value};
use crate::paths::Paths;
use crate::{report_facts, writeguard};

/// One default folder held back.
struct Held {
    folder: String,
    sealed: Arc<AtomicBool>,
    settings: Map,
}

/// Whether anything was ever held in this process: the settings are read very often.
static ANY: AtomicBool = AtomicBool::new(false);
static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());

fn all() -> MutexGuard<'static, Vec<Held>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `with` on the entry of these paths, while their folder is held.
fn entry<T>(paths: &Paths, with: impl FnOnce(&mut Held) -> T) -> Option<T> {
    if !ANY.load(Ordering::Relaxed) {
        return None;
    }
    // A copy that looks at another folder reads what lies there, not what is kept for this computer.
    if paths.looks_elsewhere() {
        return None;
    }
    let folder = paths.default_folder();
    all().iter_mut().find(|h| h.folder == folder && h.sealed.load(Ordering::Relaxed)).map(with)
}

/// Is there no folder, or an empty one? A folder that cannot be read counts as one with something in it.
fn nothing_in(folder: &str) -> bool {
    match std::fs::read_dir(folder) {
        Ok(mut entries) => entries.next().is_none(),
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

/// Has this computer nothing of the program yet: no data folder named from outside, no pointer, nothing in the
/// default folder, no data of an older version? Looks only, makes and writes nothing. For a program beside the
/// main one (the Stream Deck plugin): while this is true it must not keep anything in the data folder.
pub fn is_new(paths: &Paths) -> bool {
    if paths.given().data.is_some() || paths.host.var_set(crate::envvars::ENV_HOME).is_some() {
        return false;
    }
    let pointed = [paths.pointer_file(), paths.second_pointer()].iter().any(|p| paths.read_pointer(p).is_some());
    !pointed && nothing_in(&paths.default_folder()) && !paths.has_legacy_data()
}

/// Holds the default folder back on a new computer ([`is_new`]). Writes nothing. True while it is held.
pub fn hold(paths: &Paths) -> bool {
    if held(paths) {
        return true;
    }
    if !is_new(paths) {
        return false;
    }
    let folder = paths.default_folder();
    let sealed = Arc::new(AtomicBool::new(true));
    let away = Arc::clone(&sealed);
    writeguard::seal(&folder, move || away.load(Ordering::Relaxed));
    ANY.store(true, Ordering::Relaxed);
    all().retain(|h| h.folder != folder);
    all().push(Held { folder, sealed, settings: Vec::new() });
    true
}

/// Is the default folder of these paths held back, so that the player has to say first where the data lie?
pub fn held(paths: &Paths) -> bool {
    entry(paths, |_| ()).is_some()
}

/// The settings kept in memory while the folder is held.
pub(crate) fn settings(paths: &Paths) -> Option<Map> {
    entry(paths, |h| h.settings.clone())
}

/// Keeps a setting in memory while the folder is held; false when it is not held.
pub(crate) fn remember(paths: &Paths, name: &str, value: &Value) -> bool {
    entry(paths, |h| jsonio::map_set(&mut h.settings, name, value.clone())).is_some()
}

/// A seal lifted for a try: [`Lifted::end`] says how it went.
pub(crate) struct Lifted {
    sealed: Arc<AtomicBool>,
    settings: Map,
}

/// Lifts the seal of a held folder; `None` when it is not held.
pub(crate) fn lift(paths: &Paths) -> Option<Lifted> {
    entry(paths, |h| {
        h.sealed.store(false, Ordering::Relaxed);
        Lifted { sealed: Arc::clone(&h.sealed), settings: std::mem::take(&mut h.settings) }
    })
}

impl Lifted {
    /// Where it worked (`ok`), the settings kept are written into the data folder now in use; a setting that
    /// folder holds already stays as it is there. Where it did not work, or a setting cannot be written, the
    /// folder is held again with them and the answer is false.
    pub(crate) fn end(self, paths: &Paths, ok: bool) -> bool {
        let written = ok && {
            let there = paths.settings_read().0;
            self.settings
                .iter()
                .filter(|(name, _)| !there.iter().any(|(known, _)| known == name))
                .all(|(name, value)| paths.set_setting(name, value.clone()))
        };
        if !written {
            self.sealed.store(true, Ordering::Relaxed);
            entry(paths, |h| h.settings = self.settings);
        }
        written
    }
}

/// The player confirmed the folder in use: it is tried out, and only then written into. Where nothing can be
/// written it stays held.
///
/// # Errors
///
/// The error of making the folder or of the trial file.
pub fn confirm(paths: &Paths) -> io::Result<()> {
    let Some(lifted) = lift(paths) else {
        return Ok(());
    };
    let tried = report_facts::storage_probe(&paths.app_folder());
    let written = lifted.end(paths, tried.is_ok());
    tried?;
    if written { Ok(()) } else { Err(io::Error::other(crate::language::t("einrichtung_nicht_gespeichert"))) }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::paths::{Host, STORAGE_KEY};
    use crate::pypath::Flavor;

    /// A throwaway computer: a home with an empty Documents folder.
    fn computer(name: &str) -> (Paths, PathBuf, PathBuf) {
        let home = std::env::temp_dir().join(format!("versekit-neu-{}-{name}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&home);
        let documents = home.join("Documents");
        std::fs::create_dir_all(&documents).unwrap();
        (paths_of(&home), home, documents)
    }

    fn paths_of(home: &Path) -> Paths {
        let text = home.to_string_lossy().into_owned();
        let config = home.join("config").to_string_lossy().into_owned();
        Paths::new(Host::new(
            Flavor::native(),
            &[("HOME", &text), ("USERPROFILE", &text), ("APPDATA", &config), ("XDG_CONFIG_HOME", &config)],
            &text,
        ))
    }

    fn entries(folder: &Path) -> Vec<String> {
        let Ok(read) = std::fs::read_dir(folder) else { return Vec::new() };
        read.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn a_new_computer_gets_nothing_under_documents_before_the_folder_is_confirmed() {
        let (paths, home, documents) = computer("nichts");
        assert!(paths.default_folder().starts_with(&*documents.to_string_lossy()), "{}", paths.default_folder());
        assert!(hold(&paths));
        assert!(crate::setup::needed(&paths));
        assert!(paths.set_setting("sprache", Value::str("en")));
        assert_eq!(paths.setting("sprache").as_deref(), Some("en"), "the language is kept in memory");
        paths.app_file("gesehen.json");
        let other = paths_of(&home);
        std::thread::spawn(move || {
            other.set_setting("deckkraft_prozent", Value::int(50));
            let _ = jsonio::make_dirs(&other.app_folder());
        })
        .join()
        .unwrap();
        assert_eq!(entries(&documents), Vec::<String>::new());

        confirm(&paths).unwrap();
        assert!(!held(&paths));
        let written = std::fs::read_to_string(paths.settings_file()).unwrap();
        assert!(written.contains("\"sprache\": \"en\""), "{written}");
        assert!(!hold(&paths_of(&home)), "set up now: nothing is held any more");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn a_folder_that_cannot_be_written_stays_held_and_is_tried_again() {
        let (paths, home, _) = computer("gesperrt");
        assert!(hold(&paths));
        // Something that lets no folder be made there.
        std::fs::write(paths.default_folder(), b"").unwrap();
        assert!(confirm(&paths).is_err());
        assert!(held(&paths), "still held");
        std::fs::remove_file(paths.default_folder()).unwrap();
        confirm(&paths).unwrap();
        assert!(!held(&paths));
        assert!(Path::new(&paths.default_folder()).is_dir());
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn another_folder_outside_documents_leaves_documents_untouched() {
        let (paths, home, documents) = computer("anderswo");
        assert!(hold(&paths));
        paths.set_setting("sprache", Value::str("en"));
        let elsewhere = home.join("Daten").to_string_lossy().into_owned();
        std::fs::create_dir_all(&elsewhere).unwrap();
        assert!(paths.set_setting(STORAGE_KEY, Value::str(&elsewhere)));
        assert!(!held(&paths));
        assert_eq!(entries(&documents), Vec::<String>::new());
        assert_eq!(paths.app_folder(), elsewhere);
        assert_eq!(paths.setting("sprache").as_deref(), Some("en"));
        let next_start = paths_of(&home);
        assert_eq!(next_start.app_folder(), elsewhere, "the pointer in the profile is enough");
        assert_eq!(entries(&documents), Vec::<String>::new(), "and nothing is healed into Documents");
        assert!(!next_start.first_pointer_blocked());
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn an_installation_that_is_there_is_not_held() {
        let (paths, home, _) = computer("bestand");
        paths.set_setting("sprache", Value::str("de"));
        assert!(!hold(&paths_of(&home)));
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn a_folder_with_data_keeps_its_own_settings() {
        let (paths, home, documents) = computer("bestandsordner");
        let elsewhere = home.join("Daten");
        std::fs::create_dir_all(elsewhere.join("Einstellungen")).unwrap();
        std::fs::write(elsewhere.join("Einstellungen").join("einstellungen.json"), "{\"sprache\": \"de\"}").unwrap();
        assert!(hold(&paths));
        paths.set_setting("sprache", Value::str("en"));
        paths.set_setting("signalton", Value::Bool(false));
        assert!(paths.set_setting(STORAGE_KEY, Value::str(elsewhere.to_string_lossy().as_ref())));
        assert_eq!(paths.setting("sprache").as_deref(), Some("de"), "the one of the folder stays");
        assert!(!paths.setting_bool("signalton", true), "what was missing there comes along");
        assert_eq!(entries(&documents), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(home);
    }

    /// Only a first choice stays out of Documents: an installation that lost its default folder gets it back.
    #[test]
    fn an_installation_with_its_data_elsewhere_still_heals_the_pointer() {
        let (paths, home, _) = computer("heilen");
        let elsewhere = home.join("Daten").to_string_lossy().into_owned();
        std::fs::create_dir_all(&elsewhere).unwrap();
        assert!(paths.set_setting(STORAGE_KEY, Value::str(&elsewhere)));
        let _ = std::fs::remove_dir_all(paths.default_folder());
        assert_eq!(paths_of(&home).app_folder(), elsewhere);
        assert!(Path::new(&paths.pointer_file()).is_file(), "healed as before");
        let _ = std::fs::remove_dir_all(home);
    }

    /// What the Stream Deck plugin asks: a question that leaves nothing behind.
    #[test]
    fn asking_whether_the_computer_is_new_makes_nothing() {
        let (paths, home, documents) = computer("frage");
        assert!(is_new(&paths));
        assert!(!held(&paths), "asking holds nothing");
        assert_eq!(entries(&documents), Vec::<String>::new());
        paths.set_setting("sprache", Value::str("de"));
        assert!(!is_new(&paths_of(&home)), "set up");
        let _ = std::fs::remove_dir_all(home);
    }
}
