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

//! The clocks of the background and a whole run, against a stand-in for the
//! net and the archive, in a throwaway game folder.

use std::fs;
use std::sync::Mutex;

use super::*;
use crate::net::Fake;
use crate::paths::Host;
use crate::pypath::Flavor;

pub(super) struct Setup {
    root: String,
    pub(super) paths: Paths,
    live: String,
}

impl Setup {
    pub(super) fn new(name: &str) -> Setup {
        let root = std::env::temp_dir().join(format!("versekit-gametexts-{name}-{}", crate::testdir::run_tag()));
        let _ = fs::remove_dir_all(&root);
        let root = root.to_string_lossy().into_owned();
        let live = format!("{root}/StarCitizen/LIVE");
        let data = format!("{root}/data");
        fs::create_dir_all(format!("{live}/data/Localization/german_(germany)")).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::write(format!("{live}/Game.log"), "").unwrap();
        // A log two hours old and no process list: the game does not run, whatever runs on this machine.
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        fs::File::options().write(true).open(format!("{live}/Game.log")).unwrap().set_modified(old).unwrap();
        let host = Host::new(
            Flavor::Posix,
            &[
                ("HOME", root.as_str()),
                ("VERSEKIT_HOME", &data),
                ("SC_INSTALL_DIR", &live),
                (crate::game_start::ENV_NO_PROCESS, "1"),
            ],
            &root,
        );
        Setup { root, paths: Paths::new(host), live }
    }

    pub(super) fn ini(&self) -> String {
        format!("{}/data/Localization/german_(germany)/global.ini", self.live)
    }

    /// The German translation as set up: file, note, choice, catalog.
    pub(super) fn set_up_german(&self) {
        fs::write(self.ini(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n").unwrap();
        translation::note_set(&self.paths, "dymerz_de", Some("v1"), Some("german_(germany)"), None);
        self.paths.set_setting(game_ini::SETTING_SOURCE, Value::str("dymerz_de"));
        let catalog = r#"{"geholt": "2026-10-22 04:00", "bauplaene": {}, "missionen": {"Bounty_title_001": {"bp": ["Atzkav Sniper Rifle"], "rep": 0, "titel_key": "Bounty_title_001", "text_key": "Bounty_desc_001"}}}"#;
        fs::write(self.paths.app_file(sources::CATALOG_412), catalog).unwrap();
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// An archive whose stamp the test sets; it places a small English file,
/// or keeps a foreign one, and stores `names` as the original names.
#[derive(Default)]
pub(super) struct FakeArchive {
    stamp: Mutex<Option<String>>,
    gaps: usize,
    keep: bool,
    names: Option<&'static str>,
    names_refreshed: Mutex<usize>,
    /// What `prepare_channel` answers, and the contracts its catalog names (written beside the files of the channel).
    channel: Mutex<(Option<ChannelData>, Vec<&'static str>)>,
    /// How often `prepare_channel` ran.
    channels_prepared: Mutex<usize>,
}

impl FakeArchive {
    /// A side channel whose archive gives a catalog of `version` that names the contracts `keys`.
    pub(super) fn with_channel(version: &str, keys: &[&'static str]) -> FakeArchive {
        FakeArchive::default().channel_is(ChannelData::Ready(version.to_string()), keys)
    }

    pub(super) fn channel_is(self, data: ChannelData, keys: &[&'static str]) -> FakeArchive {
        *self.channel.lock().unwrap() = (Some(data), keys.to_vec());
        self
    }

    fn set_channel_keys(&self, keys: &[&'static str]) {
        self.channel.lock().unwrap().1 = keys.to_vec();
    }
}

const ENGLISH: &str = "Bounty_title_001=Bounty\nBounty_desc_001=Catch him.\n";

impl Archive for FakeArchive {
    fn stamp(&self, _: &Paths) -> Option<String> {
        self.stamp.lock().unwrap().clone()
    }
    fn refresh_original(&self, _: &Paths) -> bool {
        false
    }
    fn fill_gaps(&self, _: &Paths, _: &str) -> usize {
        self.gaps
    }
    fn fetch_original(&self, paths: &Paths, root: &str, set_language: bool) -> Result<Placed, String> {
        if self.keep {
            return Ok(Placed { said: "kept".into(), written: false });
        }
        let folder = format!("{root}/data/Localization/english");
        fs::create_dir_all(&folder).unwrap();
        fs::write(format!("{folder}/global.ini"), ENGLISH).unwrap();
        if set_language {
            translation::set_user_cfg(paths, root, "english", None);
        }
        Ok(Placed { said: "1.0 MB".into(), written: true })
    }
    fn refresh_names(&self, paths: &Paths) {
        *self.names_refreshed.lock().unwrap() += 1;
        if let Some(names) = self.names {
            fs::write(paths.app_file(sources::NAMES_FILE), names).unwrap();
        }
    }
    fn prepare_channel(&self, channel: &Paths) -> ChannelData {
        *self.channels_prepared.lock().unwrap() += 1;
        let (data, keys) = self.channel.lock().unwrap().clone();
        let data = data.unwrap_or(ChannelData::Missing);
        if let ChannelData::Ready(version) = &data {
            fs::write(channel.app_file(sources::CATALOG_V5), own_catalog(version, &keys)).unwrap();
        }
        data
    }
}

/// A file written in text mode with `text`, as the system leaves it: on
/// Windows every line break is `\r\n`.
fn native(text: &str) -> String {
    text.replace('\n', if cfg!(windows) { "\r\n" } else { "\n" })
}

fn english_ini(s: &Setup) -> String {
    format!("{}/data/Localization/english/global.ini", s.live)
}

/// An archive that gives recipes of its own.
struct RecipeArchive(&'static str);

impl Archive for RecipeArchive {
    fn stamp(&self, _: &Paths) -> Option<String> {
        None
    }
    fn refresh_original(&self, _: &Paths) -> bool {
        false
    }
    fn fill_gaps(&self, _: &Paths, _: &str) -> usize {
        0
    }
    fn fetch_original(&self, _: &Paths, _: &str, _: bool) -> Result<Placed, String> {
        Err("none".into())
    }
    fn refresh_names(&self, _: &Paths) {}
    fn recipes(&self, _: &Paths) -> Option<Value> {
        jsonio::loads(self.0).ok()
    }
}

/// The recipes the archive gives come before scmdb's recipe file; without them the file stays the source.
#[test]
fn the_recipes_of_the_archive_come_before_the_recipe_file() {
    let s = Setup::new("recipes");
    let file = r#"{"format": 1, "build": "b", "blueprints": [{"guid": "g1", "tag": "BP_CRAFT_A", "productName": "From scmdb", "productEntityClass": "e1", "tiers": []}]}"#;
    fs::write(s.paths.app_file(sources::RECIPES_FILE), file).unwrap();
    let own = r#"{"format": 1, "build": "b", "blueprints": [{"guid": "g1", "tag": "BP_CRAFT_A", "productName": "From the archive", "productEntityClass": "e1", "tiers": [{"craftTimeSeconds": 60, "slots": [{"name": "Frame", "options": []}]}]}]}"#;
    let names = |archive: &dyn Archive| -> Vec<String> {
        prepare(&s.paths, archive, "").items.into_iter().map(|item| item.base).collect()
    };
    assert_eq!(names(&RecipeArchive(own)), ["From the archive"]);
    assert_eq!(prepare(&s.paths, &RecipeArchive(own), "").items[0].first_tier, Some((1, Value::int(60))));
    assert_eq!(names(&NoArchive), ["From scmdb"], "without recipes of the archive the file counts");
    assert_eq!(names(&RecipeArchive(r#"{"format": 1, "blueprints": []}"#)), ["From scmdb"], "none from the archive");
}

#[test]
fn switching_to_the_original_resets_the_old_file_and_writes_the_new_one() {
    let s = Setup::new("switch");
    s.set_up_german();
    apply(&s.paths, &FakeArchive::default(), "");
    assert!(injection::is_applied(&s.ini()));
    let done = switch_source(&s.paths, &Fake::default(), &FakeArchive::default(), ORIGINAL, "", &|_| {}).unwrap();
    assert_eq!(done.fetched, "1.0 MB");
    assert!(done.cleaned.is_some(), "the German file had notes");
    // The old file has its own wording back, the new one carries the notes.
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n");
    assert!(matches!(done.applied, Some(Outcome::Done(_))), "{:?}", done.applied);
    assert!(fs::read_to_string(english_ini(&s)).unwrap().contains("Bounty <EM4>[BP]</EM4>"));
    // The note of the original remembers it, so the background renews it.
    assert!(translation::installed(&s.paths, ORIGINAL, None).is_some());
    assert_eq!(s.paths.setting(game_ini::SETTING_SOURCE).as_deref(), Some(ORIGINAL));
}

#[test]
fn a_kept_foreign_file_is_no_original_and_switched_off_notes_stay_out() {
    let s = Setup::new("kept");
    s.paths.set_setting(SETTING_ON, Value::Bool(false));
    let archive = FakeArchive { keep: true, ..FakeArchive::default() };
    let done = switch_source(&s.paths, &Fake::default(), &archive, ORIGINAL, "", &|_| {}).unwrap();
    assert_eq!(done.fetched, "kept");
    assert_eq!(done.applied, None, "notes are switched off");
    assert!(translation::installed(&s.paths, ORIGINAL, None).is_none(), "a kept file is not noted as ours");
    // Placed by us, but notes off: the file stays without notes.
    let done = switch_source(&s.paths, &Fake::default(), &FakeArchive::default(), ORIGINAL, "", &|_| {}).unwrap();
    assert_eq!(done.applied, None);
    assert_eq!(fs::read_to_string(english_ini(&s)).unwrap(), ENGLISH);
}

#[test]
fn the_original_in_a_side_channel_leaves_the_main_note_alone() {
    let s = Setup::new("side");
    s.set_up_german();
    apply(&s.paths, &FakeArchive::default(), "");
    let note = injection::load_origtext(&s.paths);
    let ptu = format!("{}/StarCitizen/PTU", s.root);
    fs::create_dir_all(&ptu).unwrap();
    let archive = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]);
    let said = switch_side(&s.paths, &Fake::default(), &archive, "PTU", &ptu, ORIGINAL, &|_| {});
    assert!(said.as_deref().is_ok_and(|said| said.starts_with("1.0 MB · ")), "placed with its notes: {said:?}");
    let side = fs::read_to_string(format!("{ptu}/data/Localization/english/global.ini")).unwrap();
    assert!(side.starts_with("Bounty_title_001=Bounty <EM4>[BP]</EM4>\n"), "the PTU file carries the notes: {side}");
    assert_eq!(injection::load_origtext(&s.paths), note, "the note of the main file is untouched");
    assert!(translation::installed(&s.paths, ORIGINAL, Some("PTU")).is_some());
    assert!(translation::installed(&s.paths, ORIGINAL, None).is_none());
    // The main file can still be taken back to its wording.
    remove(&s.paths);
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n");
}

#[test]
fn a_restored_copy_brings_its_original_texts_back() {
    let s = Setup::new("restore");
    s.set_up_german();
    apply(&s.paths, &FakeArchive::default(), "");
    let with_notes = fs::read_to_string(s.ini()).unwrap();
    // A new translation replaces the file with notes, as a fetch does.
    let backup = translation::backup_game_file(&s.paths, &s.ini()).unwrap().unwrap();
    assert!(game_ini::is_file(&format!("{backup}.urtext.json")), "the note travels with the copy");
    fs::write(s.ini(), "Bounty_title_001=Kopfgeld zwei\nBounty_desc_001=Fang ihn jetzt.\n").unwrap();
    injection::discard_origtext_for(&s.paths, &s.ini());
    apply(&s.paths, &FakeArchive::default(), "");
    // Compared as paths: the listing joins with the system's separator, the
    // copy was spelt with the test's.
    let listed: Vec<std::path::PathBuf> = translation::backups_of(&s.ini()).into_iter().map(Into::into).collect();
    assert_eq!(listed, vec![std::path::PathBuf::from(&backup)], "the note is no copy of its own");

    translation::restore_backup(&s.paths, &s.ini(), true).unwrap();
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), with_notes);
    assert!(!injection::load_origtext(&s.paths).is_empty(), "the original texts of the copy are back");
    assert!(!game_ini::is_file(&format!("{backup}.urtext.json")), "used up with the copy");
    // So the notes of the copy come out exactly.
    remove(&s.paths);
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n");
}

#[test]
fn the_original_texts_of_another_file_never_go_into_this_one() {
    let s = Setup::new("otherfile");
    s.set_up_german();
    apply(&s.paths, &FakeArchive::default(), "");
    // The English file comes beside it, the German one with its notes stays.
    let english = english_ini(&s);
    fs::create_dir_all(std::path::Path::new(&english).parent().unwrap()).unwrap();
    fs::write(&english, ENGLISH).unwrap();
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str(ORIGINAL));
    apply(&s.paths, &FakeArchive::default(), "");
    let text = fs::read_to_string(&english).unwrap();
    assert!(text.starts_with("Bounty_title_001=Bounty <EM4>[BP]</EM4>\n"), "{text}");
    assert!(!text.contains("Kopfgeld"), "{text}");
    // A copy put back keeps the note of a file that is still there.
    fs::write(&english, ENGLISH).unwrap();
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str("dymerz_de"));
    apply(&s.paths, &FakeArchive::default(), "");
    let note = injection::load_origtext(&s.paths);
    translation::backup_game_file(&s.paths, &english).unwrap();
    translation::restore_backup(&s.paths, &english, true).unwrap();
    assert_eq!(injection::load_origtext(&s.paths), note, "the German file still needs its note");
}

/// Without an English file beside it the ships the German file lacks come
/// from the original names: a run stores them from the archive first, so
/// the ships of the patch are in the file it writes.
#[test]
fn a_run_stores_the_original_names_before_it_writes() {
    let s = Setup::new("names");
    s.set_up_german();
    let archive =
        FakeArchive { names: Some(r#"{"vehicle_NameRSI_Ursa_Rover": "Ursa Rover"}"#), ..FakeArchive::default() };
    let outcome = apply(&s.paths, &archive, "");
    assert!(matches!(outcome, Outcome::Done(_)), "{outcome:?}");
    assert_eq!(*archive.names_refreshed.lock().unwrap(), 1);
    let text = fs::read_to_string(s.ini()).unwrap();
    assert!(text.ends_with("vehicle_NameRSI_Ursa_Rover=Ursa Rover\n"), "{text}");
}

/// A game folder given from outside is a test copy: an installation in the
/// usual places (here a Wine prefix in the home folder) is not found, and a
/// run that renews the translation of a PTU writes nothing there, though
/// only the real installation has a PTU.
#[test]
fn a_given_game_folder_keeps_the_real_installation_out() {
    let s = Setup::new("given");
    s.set_up_german();
    let real = format!("{}/.wine/drive_c/Program Files/Roberts Space Industries/StarCitizen", s.root);
    for channel in ["LIVE", "PTU"] {
        fs::create_dir_all(format!("{real}/{channel}/data/Localization/german_(germany)")).unwrap();
        fs::write(format!("{real}/{channel}/Data.p4k"), "").unwrap();
        fs::write(format!("{real}/{channel}/Game.log"), "").unwrap();
        fs::write(format!("{real}/{channel}/data/Localization/german_(germany)/global.ini"), "Bounty_title_001=Echt\n")
            .unwrap();
    }
    assert!(s.paths.game_roots().iter().any(|root| real.starts_with(root.as_str())), "the usual places hold it");

    let inside = format!("{}/StarCitizen/", s.root);
    let installed = s.paths.installed_channels();
    assert!(installed.iter().all(|(_, folder, _)| folder.starts_with(&inside)), "{installed:?}");
    assert_eq!(installed.iter().map(|(n, _, _)| n.as_str()).collect::<Vec<_>>(), ["LIVE"]);
    let available = s.paths.available_channels();
    assert!(available.iter().all(|(_, folder, _)| folder.starts_with(&inside)), "{available:?}");

    // The PTU has a translation of its own, and a newer one is out.
    let source = "luftwerft_de";
    translation::note_set(&s.paths, &translation::note_key(source, Some("PTU")), Some("etag:alt"), None, None);
    let url = "https://www.luftwerft.com/download/resources/localizations/PTU/german_(germany)/global.ini";
    // A file the size of a real one: a ship name and many lines.
    let file: String = ["Frontend_PU_Version=Star Citizen\n", "vehicle_NameAEGS_Gladius=Gladius\n"]
        .into_iter()
        .map(String::from)
        .chain((0..5001).map(|i| format!("Text_{i:05}=Zeile {i}\n")))
        .collect();
    let net = Fake::default().with_head(url, &[("etag", "\"neu\"")]).with(url, file);
    // A whole run with the lock on: every write stays in the copy and the data folder.
    crate::writeguard::deny(true);
    crate::writeguard::allow_under(Some(&inside));
    crate::writeguard::allow_also(&format!("{}/data", s.root));
    let job = Job {
        adopt_default: false,
        channels: vec![("PTU".into(), source.into())],
        source: Some("dymerz_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    run(&job, &s.paths, &net, &FakeArchive::default(), "");
    let denied = crate::writeguard::take_denied();
    crate::writeguard::deny(false);
    assert!(denied.is_empty(), "{denied:?}");
    assert_eq!(
        fs::read_to_string(format!("{real}/PTU/data/Localization/german_(germany)/global.ini")).unwrap(),
        "Bounty_title_001=Echt\n"
    );
    assert!(fs::read_to_string(s.ini()).unwrap().contains("Kopfgeld <EM4>[BP]</EM4>"), "the copy got its notes");
}

/// A run on a copy of the data beside the real game: the lock lets nothing into the game folder, the translation
/// is only looked at and said calmly, and what the player reads names neither "being fetched" nor a refused step.
#[test]
fn on_a_copy_of_the_data_the_background_only_looks_and_no_inner_name_reaches_the_player() {
    let s = Setup::new("kopie-gesperrt");
    s.set_up_german();
    let source = "luftwerft_de";
    translation::note_set(&s.paths, source, Some("etag:alt"), Some("german_(germany)"), None);
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str(source));
    let url = "https://www.luftwerft.com/download/resources/localizations/LIVE/german_(germany)/global.ini";
    let file: String = ["Frontend_PU_Version=Star Citizen\n", "vehicle_NameAEGS_Gladius=Gladius\n"]
        .into_iter()
        .map(String::from)
        .chain((0..5001).map(|i| format!("Text_{i:05}=Zeile {i}\n")))
        .collect();
    let net = Fake::default().with_head(url, &[("etag", "\"neu\"")]).with(url, file);
    let before = fs::read_to_string(s.ini()).unwrap();
    crate::writeguard::deny(true);
    crate::writeguard::allow_under(Some(&format!("{}/data", s.root)));
    let job = Job {
        adopt_default: false,
        channels: Vec::new(),
        source: Some(source.into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    run(&job, &s.paths, &net, &FakeArchive::default(), "");
    let applied = apply(&s.paths, &FakeArchive::default(), "");
    let denied = crate::writeguard::take_denied();
    crate::writeguard::deny(false);
    crate::writeguard::allow_under(None);
    assert!(!denied.is_empty(), "the lock was asked");
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), before, "the game file stays as it is");
    let said = match &applied {
        Outcome::WriteFailed(text) | Outcome::ReadFailed(text) => text.clone(),
        other => panic!("{other:?}"),
    };
    assert!(!net.asked().contains(&url.to_string()), "the file itself is not fetched: {:?}", net.asked());
    for lang in [crate::language::Lang::De, crate::language::Lang::En] {
        let state = translation::status_text(&s.paths, source, None, lang, &translation::today());
        let calm = if lang == crate::language::Lang::De {
            "im Testbetrieb nicht eingespielt"
        } else {
            "not placed in test mode"
        };
        assert!(state.contains(calm) && said.contains("VerseKit"), "{state} / {said}");
        assert!(!state.contains("gesperrt") && !state.contains("locked"), "{state}");
        for text in [&state, &said] {
            for inner in ["makedirs", "replace", "copy2", "Schreiben gesperrt", "wird geholt", "being fetched"] {
                assert!(!text.contains(inner), "{inner} in {text}");
            }
        }
    }
}

#[test]
fn the_active_source_is_the_choice_as_it_is() {
    let s = Setup::new("active");
    assert_eq!(active_source(&s.paths), None, "nothing set up");
    s.set_up_german();
    assert_eq!(active_source(&s.paths).as_deref(), Some("dymerz_de"));
    // A chosen source that is not set up is no source, even when another is.
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str("starstrings"));
    assert_eq!(active_source(&s.paths), None);
    // „No translation“ and the original texts are choices of their own.
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str(""));
    assert_eq!(active_source(&s.paths), None);
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str(ORIGINAL));
    assert_eq!(active_source(&s.paths), None);
    // Without any choice the first set up counts.
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::Null);
    assert_eq!(active_source(&s.paths).as_deref(), Some("dymerz_de"));
}

#[test]
fn nothing_set_up_means_hands_off() {
    let s = Setup::new("handsoff");
    let mut upkeep = Upkeep::default();
    assert_eq!(upkeep.tick(&s.paths, &FakeArchive::default(), &BTreeSet::new(), 100.0), None);
}

#[test]
fn switched_off_pushes_the_clock_and_does_nothing() {
    let s = Setup::new("off");
    s.set_up_german();
    s.paths.set_setting(SETTING_AUTO, Value::Bool(false));
    let mut upkeep = Upkeep::default();
    assert_eq!(upkeep.tick(&s.paths, &FakeArchive::default(), &BTreeSet::new(), 100.0), None);
    assert_eq!(upkeep.texts_next, 100.0 + TEXTS_POLL_SECONDS);
}

/// `VERSEKIT_NO_NET` counts as the program was given it, not as the shell of the check has it:
/// set on the made-up computer nothing runs, unset the run is due.
#[test]
fn no_net_of_the_given_environment_stops_the_run() {
    let s = Setup::new("no-net");
    s.set_up_german();
    let mut off = s.paths.host.clone();
    off.set_var("VERSEKIT_NO_NET", "1");
    let offline = Paths::new(off);
    let archive = FakeArchive::default();
    assert_eq!(Upkeep::default().tick(&offline, &archive, &BTreeSet::new(), 1000.0), None);
    assert!(Upkeep::default().tick(&s.paths, &archive, &BTreeSet::new(), 1000.0).is_some(), "without it, due");
}

#[test]
fn start_hour_collection_file_and_game_end() {
    let s = Setup::new("clocks");
    s.set_up_german();
    let archive = FakeArchive::default();
    let owned = BTreeSet::new();
    let mut upkeep = Upkeep::default();
    let job = upkeep.tick(&s.paths, &archive, &owned, 1000.0).expect("due at start");
    assert_eq!(job.source.as_deref(), Some("dymerz_de"));
    assert!(!job.stock_only);
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 1001.0), None, "no second run while one goes on");
    upkeep.finished(&s.paths, false);
    assert_eq!(upkeep.texts_next, 1000.0 + TEXTS_POLL_SECONDS, "every five minutes");
    assert_eq!(upkeep.texts_next, 1300.0);

    // The collection changed: only the boxes, no look at foreign changes.
    s.paths.set_setting(SETTING_STOCK_MARK, Value::str("old"));
    let job = upkeep.tick(&s.paths, &archive, &owned, 1040.0).expect("collection changed");
    assert!(job.stock_only);
    upkeep.finished(&s.paths, false);
    s.paths.set_setting(SETTING_STOCK_MARK, Value::str(stock_mark(&s.paths, &owned)));

    // Another tool rewrites the file.
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 1080.0), None);
    fs::write(s.ini(), "Bounty_title_001=Kopfgeld neu geschrieben\n").unwrap();
    let job = upkeep.tick(&s.paths, &archive, &owned, 1090.0).expect("file rewritten");
    assert!(!job.stock_only);
    upkeep.finished(&s.paths, false);
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 1100.0), None, "the own writing is no foreign one");

    upkeep.game_ended();
    assert!(upkeep.tick(&s.paths, &archive, &owned, 1110.0).is_some(), "after a game session at once");
}

#[test]
fn a_finished_patch_counts_like_the_normal_poll_and_then_every_five_minutes() {
    let s = Setup::new("patch");
    s.set_up_german();
    let archive = FakeArchive::default();
    *archive.stamp.lock().unwrap() = Some("1:1".into());
    let owned = BTreeSet::new();
    let mut upkeep = Upkeep::default();
    upkeep.tick(&s.paths, &archive, &owned, 0.0);
    upkeep.finished(&s.paths, false);
    s.paths.set_setting(SETTING_STOCK_MARK, Value::str(stock_mark(&s.paths, &owned)));
    // First look remembers the stamp.
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 10.0), None);
    assert_eq!(s.paths.setting(P4K_SETTING).as_deref(), Some("1:1"));
    *archive.stamp.lock().unwrap() = Some("2:2".into());
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 20.0), None, "patch running");
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 40.0), None, "still quiet time");
    let job = upkeep.tick(&s.paths, &archive, &owned, 60.0).expect("patch finished");
    assert!(!job.stock_only);
    assert_eq!(upkeep.texts_next, 60.0 + POST_PATCH_POLL_SECONDS);
    assert_eq!(upkeep.texts_next, 360.0, "five minutes after the patch");
    upkeep.finished(&s.paths, true);
    assert_eq!(upkeep.patch_at, 0.0, "the new translation came: back to the normal poll");
}

/// While the launcher's log shows the delta update of LIVE running, the archive standing still for the quiet time is
/// no finished patch, and its stamp is not remembered; the end of the update in the log finishes it.
#[test]
fn a_patch_the_launcher_still_writes_is_not_finished_and_not_remembered() {
    let s = Setup::new("patch-launcher");
    s.set_up_german();
    let log_folder = format!("{}/rsilauncher/logs", s.root);
    fs::create_dir_all(&log_folder).unwrap();
    let install = format!("{}/StarCitizen", s.root).replace('/', "\\\\");
    let start = format!(
        r#"{{ "t":"2026-11-13 13:08:08.524", "[main][info] ": "[PatcherPhase] Starting delta update (SC LIVE 4.10.3-live.2) in {install} (statistics enabled: false)"  }},"#
    );
    let end = format!(
        r#"{{ "t":"2026-11-13 13:16:15.221", "[main][info] ": "[PatcherPhase] Delta update completed (SC LIVE 4.10.3-live.2) in {install}\\LIVE"  }},"#
    );
    let paths = Paths::new(Host::new(
        Flavor::Posix,
        &[
            ("HOME", s.root.as_str()),
            ("VERSEKIT_HOME", &format!("{}/data", s.root)),
            ("SC_INSTALL_DIR", &s.live),
            ("APPDATA", &s.root),
        ],
        &s.root,
    ));
    let archive = FakeArchive::default();
    *archive.stamp.lock().unwrap() = Some("1:1".into());
    let owned = BTreeSet::new();
    let mut upkeep = Upkeep::default();
    upkeep.tick(&paths, &archive, &owned, 0.0);
    upkeep.finished(&paths, false);
    paths.set_setting(SETTING_STOCK_MARK, Value::str(stock_mark(&paths, &owned)));
    assert_eq!(upkeep.tick(&paths, &archive, &owned, 10.0), None);
    // The launcher starts: the structure of the archive is new, its files follow while the stamp may stand still.
    fs::write(format!("{log_folder}/log.log"), &start).unwrap();
    *archive.stamp.lock().unwrap() = Some("2:2".into());
    assert_eq!(upkeep.tick(&paths, &archive, &owned, 20.0), None, "patch running");
    assert_eq!(upkeep.tick(&paths, &archive, &owned, 60.0), None, "quiet, but the launcher still patches");
    assert_eq!(upkeep.tick(&paths, &archive, &owned, 120.0), None, "still");
    assert_eq!(paths.setting(P4K_SETTING).as_deref(), Some("1:1"), "the stamp of the half-written archive is not kept");
    assert_eq!(upkeep.patch_at, 0.0);
    fs::write(format!("{log_folder}/log.log"), format!("{start}\n{end}")).unwrap();
    let job = upkeep.tick(&paths, &archive, &owned, 160.0).expect("patch finished");
    assert!(!job.stock_only);
    assert_eq!(upkeep.patch_at, 160.0);
    assert_eq!(paths.setting(P4K_SETTING).as_deref(), Some("2:2"));
}

#[test]
fn the_translation_is_looked_at_every_five_minutes_in_the_normal_poll_and_after_a_patch() {
    assert_eq!((TEXTS_POLL_SECONDS, POST_PATCH_POLL_SECONDS), (300.0, 300.0));
    let mut upkeep = Upkeep::default();
    assert_eq!(upkeep.texts_interval(0.0), 300.0, "no patch seen");
    upkeep.patch_at = 100.0;
    assert_eq!(upkeep.texts_interval(200.0), 300.0, "inside the window after a patch");
    assert_eq!(upkeep.texts_interval(100.0 + POST_PATCH_WINDOW_SECONDS + 1.0), 300.0, "after the window");
}

#[test]
fn a_run_writes_the_notes_repairs_the_language_and_remembers_the_mark() {
    let s = Setup::new("run");
    s.set_up_german();
    let archive = FakeArchive { gaps: 0, ..FakeArchive::default() };
    let net = Fake::default();
    let job = Job {
        adopt_default: false,
        channels: Vec::new(),
        source: Some("dymerz_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    let ran = run(&job, &s.paths, &net, &archive, "");
    assert!(ran.notices.contains(&Notice::LanguageRepaired("german_(germany)".into())), "{:?}", ran.notices);
    assert!(ran.notices.iter().any(|n| matches!(n, Notice::Applied(_))), "{:?}", ran.notices);
    assert!(fs::read_to_string(s.ini()).unwrap().contains("Kopfgeld <EM4>[BP]</EM4>"));
    assert_eq!(
        fs::read_to_string(format!("{}/user.cfg", s.live)).unwrap(),
        native("g_language = german_(germany)\ng_languageAudio = english\n")
    );
    assert_eq!(s.paths.setting(SETTING_CATALOG).as_deref(), Some("2026-10-22 04:00"));
    assert!(s.paths.setting(SETTING_STOCK_MARK).is_some());
    // A second run finds everything in place and writes nothing.
    let again = run(&job, &s.paths, &net, &archive, "");
    assert!(again.notices.is_empty(), "{:?}", again.notices);
}

#[test]
fn on_a_copy_of_the_data_the_translation_is_only_looked_at_by_the_page_and_the_run() {
    let s = Setup::new("testkopie");
    s.set_up_german();
    s.paths.set_given_data(&format!("{}/data", s.root), crate::given::GivenBy::CommandLine);
    let raw = "https://dl/de.zip".to_string();
    let net = Fake::default()
        .with(
            "https://api.github.com/repos/Dymerz/StarCitizen-Localization/releases/latest",
            r#"{"tag_name": "v2", "published_at": "2026-10-28T09:00:00Z", "assets": [{"name": "german_.germany.zip", "browser_download_url": "https://dl/de.zip", "size": 10}]}"#,
        )
        .with(&raw, "Bounty_title_001=Neu\nvehicle_x=y\n");
    // The button of the page: a calm sentence, no failure, nothing fetched or written into the game.
    crate::language::set_thread_language(crate::language::Choice::De);
    let done = switch_source(&s.paths, &net, &FakeArchive::default(), "dymerz_de", "", &|_| {}).expect("no failure");
    assert_eq!(done.fetched, "Neue Fassung vom 28.10.2026 gibt es, im Testbetrieb nicht eingespielt.");
    assert!(done.cleaned.is_none() && done.applied.is_none());
    // The run in the background: the same look, no download either.
    let job = Job {
        adopt_default: false,
        channels: Vec::new(),
        source: Some("dymerz_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    let ran = run(&job, &s.paths, &net, &FakeArchive::default(), "");
    assert!(!ran.renewed && !ran.notices.iter().any(|n| matches!(n, Notice::TranslationUpdated(_))));
    assert!(!net.asked().contains(&raw), "the file is never fetched: {:?}", net.asked());
    let text = fs::read_to_string(s.ini()).unwrap();
    assert!(text.contains("Kopfgeld") && !text.contains("=Neu"), "the translation is not replaced: {text}");
    assert_eq!(translation::installed(&s.paths, "dymerz_de", None).as_deref(), Some("v1"), "nothing noted as placed");
    let state = translation::status_text(&s.paths, "dymerz_de", None, crate::language::Lang::De, &translation::today());
    assert!(state.contains("im Testbetrieb nicht eingespielt") && !state.contains("gesperrt"), "{state}");
}

#[test]
fn removing_and_status() {
    let s = Setup::new("status");
    s.set_up_german();
    assert!(!status(&s.paths).applied);
    let outcome = apply(&s.paths, &FakeArchive::default(), "");
    assert!(matches!(outcome, Outcome::Done(_)), "{outcome:?}");
    let now = status(&s.paths);
    assert!(now.applied);
    assert_eq!(now.source.as_deref(), Some("dymerz_de"));
    remove(&s.paths);
    assert!(!status(&s.paths).applied);
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n");
}

/// What SCDL writes into the version box of the files it places.
const SCDL_BOX: &str = "Frontend_PU_Version=4.10.3 PTU\\nEnglish, Source: Data.p4k\\n\\nSCDL Version: 2026.1009.13";

impl Setup {
    /// A PTU beside LIVE with its archive and the German translation of Luftwerft placed there once, without
    /// notes; SCDL wrote its English file and the language line into the PTU afterwards.
    fn ptu_with_scdl_leftovers(&self) -> String {
        let ptu = format!("{}/StarCitizen/PTU", self.root);
        for folder in ["german_(germany)", "english"] {
            fs::create_dir_all(format!("{ptu}/data/Localization/{folder}")).unwrap();
        }
        fs::write(format!("{ptu}/Data.p4k"), "").unwrap();
        fs::write(
            format!("{ptu}/data/Localization/german_(germany)/global.ini"),
            "Frontend_PU_Version=Luftwerft PTU\nBounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n",
        )
        .unwrap();
        let key = translation::note_key("luftwerft_de", Some("PTU"));
        translation::note_set(&self.paths, &key, Some("etag:a"), Some("german_(germany)"), None);
        translation::set_channel_source(&self.paths, "PTU", "luftwerft_de");
        fs::write(
            format!("{ptu}/data/Localization/english/global.ini"),
            format!("{SCDL_BOX}\nBounty_title_001=Bounty\n"),
        )
        .unwrap();
        fs::write(format!("{ptu}/user.cfg"), "g_language = english\n").unwrap();
        ptu
    }
}

/// The address of the German file of Luftwerft for a channel.
fn luftwerft_german(channel: &str) -> String {
    format!("https://www.luftwerft.com/download/resources/localizations/{channel}/german_(germany)/global.ini")
}

/// A text file of Luftwerft as large as a real one, with its own version box.
fn luftwerft_file(box_text: &str) -> String {
    [format!("Frontend_PU_Version={box_text}\n"), "vehicle_NameAEGS_Gladius=Gladius\n".to_string()]
        .into_iter()
        .chain(["Bounty_title_001=Kopfgeld\n".to_string(), "Bounty_desc_001=Fang ihn.\n".to_string()])
        .chain((0..5001).map(|i| format!("Text_{i:05}=Zeile {i}\n")))
        .collect()
}

/// PTU gets the chosen translation like LIVE: the run of the background enters its language over the one SCDL
/// left, writes the notes and the menu line into its file and keeps the note of LIVE apart; taking the notes out
/// brings the PTU file back to the letter.
#[test]
fn a_side_channel_gets_its_language_and_the_notes_like_the_main_installation() {
    let s = Setup::new("ptu-wie-live");
    s.set_up_german();
    apply(&s.paths, &FakeArchive::default(), "");
    let live_note = injection::load_origtext(&s.paths);
    let ptu = s.ptu_with_scdl_leftovers();
    let german = format!("{ptu}/data/Localization/german_(germany)/global.ini");
    let before = fs::read_to_string(&german).unwrap();
    let mut upkeep = Upkeep::default();
    let job = upkeep.tick(&s.paths, &FakeArchive::default(), &BTreeSet::new(), 1000.0).expect("due at start");
    assert_eq!(job.channels, [("PTU".to_string(), "luftwerft_de".to_string())]);
    let net = Fake::default().with_head(&luftwerft_german("PTU"), &[("etag", "\"a\"")]);
    let ran = run(&job, &s.paths, &net, &FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]), "");
    assert!(net.asked().contains(&crate::luftwerft_list::LIST_URL.to_string()), "a run looks at the list of languages");
    assert!(ran.notices.contains(&Notice::LanguageRepaired("PTU · german_(germany)".into())), "{:?}", ran.notices);
    let cfg = fs::read_to_string(format!("{ptu}/user.cfg")).unwrap();
    assert!(cfg.contains("g_language = german_(germany)") && !cfg.contains("g_language = english"), "{cfg}");
    let text = fs::read_to_string(&german).unwrap();
    assert!(text.contains("Kopfgeld <EM4>[BP]</EM4>"), "{text}");
    assert!(text.starts_with(&format!("Frontend_PU_Version=Luftwerft PTU\\nVerseKit v{} · ", version())), "{text}");
    assert_eq!(injection::load_origtext(&s.paths), live_note, "the note of LIVE is untouched");
    let note = "injektion-urtext@PTU.json"; // privacy-ok: a file name with the channel after the @, no mail.
    assert!(game_ini::is_file(&s.paths.app_file(note)), "PTU keeps a note of its own");
    // The menu line of the game: the button "Wieder entfernen" takes the notes out of both channels.
    remove(&s.paths);
    assert_eq!(fs::read_to_string(&german).unwrap(), before);
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n");
}

/// "Nicht anfassen" for a channel: the notes of VerseKit leave its text file first, the original wording stands again,
/// and the choice is "nothing".
#[test]
fn leaving_a_channel_alone_takes_the_notes_out_first() {
    let s = Setup::new("ptu-nicht-anfassen");
    s.set_up_german();
    let ptu = s.ptu_with_scdl_leftovers();
    let german = format!("{ptu}/data/Localization/german_(germany)/global.ini");
    let before = fs::read_to_string(&german).unwrap();
    let archive = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]);
    assert!(matches!(apply(&s.paths, &archive, ""), Outcome::Done(_)));
    assert!(fs::read_to_string(&german).unwrap().contains("Kopfgeld <EM4>[BP]</EM4>"));
    let spots = leave_alone(&s.paths, Some("PTU"), &ptu);
    assert!(spots > 0, "the spots that went are counted");
    assert_eq!(fs::read_to_string(&german).unwrap(), before, "the file is as it was before the notes");
    assert!(!injection::is_applied(&german));
    let chosen = translation::channel_sources(&s.paths);
    assert!(chosen.iter().all(|(k, _)| k != "PTU"), "the choice for the channel is gone: {chosen:?}");
    // The main installation was not touched.
    assert!(fs::read_to_string(s.ini()).unwrap().contains("Kopfgeld <EM4>[BP]</EM4>"));
}

/// A channel that was put on "Nicht anfassen" while notes still stood in its file (older versions left them there):
/// "Wieder entfernen" takes them out, too.
#[test]
fn removing_also_reaches_a_channel_left_alone_that_still_holds_notes() {
    let s = Setup::new("ptu-rest");
    s.set_up_german();
    let ptu = s.ptu_with_scdl_leftovers();
    let german = format!("{ptu}/data/Localization/german_(germany)/global.ini");
    let before = fs::read_to_string(&german).unwrap();
    apply(&s.paths, &FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]), "");
    assert!(injection::is_applied(&german));
    translation::set_channel_source(&s.paths, "PTU", "");
    assert!(side_channels(&s.paths, s.paths.game_folder().as_deref()).is_empty(), "the channel is no longer tended");
    remove(&s.paths);
    assert_eq!(fs::read_to_string(&german).unwrap(), before);
    assert!(!injection::is_applied(&german));
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\n");
}

/// The button "Neu einsetzen" writes into the side channels as well, and a source chosen for a side channel brings
/// its notes with it.
#[test]
fn inserting_again_and_choosing_a_source_write_the_notes_into_the_side_channel() {
    let s = Setup::new("ptu-knopf");
    s.set_up_german();
    let ptu = s.ptu_with_scdl_leftovers();
    let german = format!("{ptu}/data/Localization/german_(germany)/global.ini");
    let archive = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]);
    assert!(matches!(apply(&s.paths, &archive, ""), Outcome::Done(_)));
    assert!(fs::read_to_string(&german).unwrap().contains("Kopfgeld <EM4>[BP]</EM4>"));
    remove(&s.paths);
    #[cfg(feature = "test-build")]
    side_channel_takes_a_source_of_its_own(&s, &archive);
}

/// TECH-PREVIEW takes a source of its own: the test version of Luftwerft, the language, the notes. Only the test
/// build works on that channel.
#[cfg(feature = "test-build")]
fn side_channel_takes_a_source_of_its_own(s: &Setup, archive: &FakeArchive) {
    let tech = format!("{}/StarCitizen/TECH-PREVIEW", s.root);
    fs::create_dir_all(format!("{tech}/data")).unwrap();
    fs::write(format!("{tech}/Data.p4k"), "").unwrap();
    let url = luftwerft_german("PTU");
    let net = Fake::default().with_head(&url, &[("etag", "\"tp\"")]).with(&url, luftwerft_file("Luftwerft TP"));
    let said = switch_side(&s.paths, &net, archive, "TECH-PREVIEW", &tech, "luftwerft_de", &|_| {}).expect("placed");
    assert!(said.contains(" · "), "the notes are told with it: {said}");
    let text = fs::read_to_string(format!("{tech}/data/Localization/german_(germany)/global.ini")).unwrap();
    assert!(text.contains("Kopfgeld <EM4>[BP]</EM4>") && text.contains("Luftwerft TP\\nVerseKit v"), "{text}");
    assert!(fs::read_to_string(format!("{tech}/user.cfg")).unwrap().contains("g_language = german_(germany)"));
}

/// SCDL wrote its own file over the chosen translation and set its language: the next run places the chosen file
/// again (the one of SCDL stays as a copy beside it, so "Vorherige Textdatei zurückholen" brings it back), enters
/// the language and writes the notes; a second run finds everything in place.
#[test]
fn a_file_another_program_wrote_over_the_chosen_one_is_placed_again() {
    let s = Setup::new("scdl-live");
    s.set_up_german();
    let url = luftwerft_german("LIVE");
    let net = Fake::default().with_head(&url, &[("etag", "\"v1\"")]).with(&url, luftwerft_file("Luftwerft 4.3"));
    switch_source(&s.paths, &net, &FakeArchive::default(), "luftwerft_de", "", &|_| {}).expect("placed");
    assert!(fs::read_to_string(s.ini()).unwrap().contains("Luftwerft 4.3\\nVerseKit v"));
    let scdl = format!("{}\nBounty_title_001=Kopfgeld von SCDL\n", SCDL_BOX.replace("4.10.3 PTU", "4.3 LIVE"));
    fs::write(s.ini(), &scdl).unwrap();
    fs::write(format!("{}/user.cfg", s.live), "g_language = english\n").unwrap();
    let job = Job {
        adopt_default: false,
        channels: Vec::new(),
        source: Some("luftwerft_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    let ran = run(&job, &s.paths, &net, &FakeArchive::default(), "");
    // Placing the file enters its language as well: no second notice for it.
    assert!(ran.notices.contains(&Notice::FileRestored("german_(germany)".into())), "{:?}", ran.notices);
    let text = fs::read_to_string(s.ini()).unwrap();
    assert!(text.starts_with("Frontend_PU_Version=Luftwerft 4.3\\nVerseKit v") && !text.contains("SCDL"), "{text}");
    assert!(text.contains("Kopfgeld <EM4>[BP]</EM4>"), "{text}");
    let copies = translation::backups_of(&s.ini());
    assert!(
        copies.iter().any(|copy| fs::read_to_string(copy).unwrap() == scdl),
        "the file of SCDL is kept: {copies:?}"
    );
    assert!(fs::read_to_string(format!("{}/user.cfg", s.live)).unwrap().contains("g_language = german_(germany)"));
    let again = run(&job, &s.paths, &net, &FakeArchive::default(), "");
    assert!(!again.notices.iter().any(|n| matches!(n, Notice::FileRestored(_))), "{:?}", again.notices);
}

/// The version box tells the file VerseKit placed from one another program put there: the box noted at placing
/// counts, with or without our menu line; without a noted box only the words of SCDL make a file foreign. A file the
/// player took back counts as placed.
#[test]
fn the_version_box_tells_the_placed_file_from_one_of_another_program() {
    let s = Setup::new("kopf");
    let ini = s.ini();
    let (source, channel) = ("luftwerft_de", None);
    translation::note_set(&s.paths, source, Some("etag:a"), Some("german_(germany)"), None);
    let foreign = |text: &str| {
        fs::write(&ini, text).unwrap();
        translation::replaced_by_other(&s.paths, source, channel, &ini)
    };
    // Placed by an older version, nothing noted.
    assert!(!foreign("Frontend_PU_Version=Luftwerft\\nVerse-Kit v5.0.1 · versekit.xharig.com\nx=y\n"));
    assert!(foreign(&format!("{SCDL_BOX}\nx=y\n")));
    // Noted at placing.
    translation::note_head(&s.paths, source, "\u{feff}Frontend_PU_Version=Luftwerft\nx=y\n".as_bytes());
    assert!(translation::head_noted(&s.paths, source, channel));
    assert!(!foreign("\u{feff}Frontend_PU_Version=Luftwerft\\nVerseKit v5.0.2 · versekit.xharig.com\nx=y\n"));
    assert!(foreign("Frontend_PU_Version=StarStrings 4.3 by MrKraken\nx=y\n"), "a file loaded by hand");
    assert!(foreign("x=y\n"), "a file without the box");
    // The player took the file of SCDL back on purpose.
    fs::write(&ini, format!("{SCDL_BOX}\nx=y\n")).unwrap();
    translation::note_head_of_file(&s.paths, source, &ini);
    assert!(!translation::replaced_by_other(&s.paths, source, channel, &ini));
    // A source whose file has no box: one with a box is another one.
    translation::note_head(&s.paths, source, b"x=y\n");
    assert!(!foreign("x=z\n"));
    assert!(foreign("Frontend_PU_Version=Andere\nx=y\n"));
}

/// The version box as Luftwerft writes it: the build of the game and the stand of its data.
const LUFTWERFT_BOX: &str = "Alpha 4.10: Siege of Orison\\n\\nSC Launch Configurator 4.10.2-live.12913470\\nData Version: \
04.11.2026 13:09\\nhttps://www.luftwerft.com";

/// The line of the page names the stand of the file first, as the source gives it in its version box (day, time,
/// build), then when VerseKit fetched it: a fetch alone is no new version.
#[test]
fn the_state_line_names_the_stand_of_the_file_before_the_fetch() {
    let s = Setup::new("stand");
    s.set_up_german();
    let url = luftwerft_german("LIVE");
    let net = Fake::default().with_head(&url, &[("etag", "\"v1\"")]).with(&url, luftwerft_file(LUFTWERFT_BOX));
    switch_source(&s.paths, &net, &FakeArchive::default(), "luftwerft_de", "", &|_| {}).expect("placed");
    let today = translation::today();
    let de = translation::status_text(&s.paths, "luftwerft_de", None, crate::language::Lang::De, &today);
    assert!(de.starts_with("Stand 04.11.2026 13:09 für 4.10.2-live.12913470 · geholt heute "), "{de}");
    let en = translation::status_text(&s.paths, "luftwerft_de", None, crate::language::Lang::En, &today);
    assert!(en.starts_with("Version of 2026-11-04 13:09 for 4.10.2-live.12913470 · fetched today "), "{en}");
    assert_eq!(translation::build_of("SC 4.10.3-ptu.13093654\\n").as_deref(), Some("4.10.3-ptu.13093654"));
    assert_eq!(translation::data_stand("Data Version: 31.10.2026").as_deref(), Some("2026-10-31"));
    assert_eq!(translation::data_stand("Data Version: 41.10.2026 13:09"), None);
}

/// A file placed by an older version has nothing of its stand noted: the next run takes it from its version box.
#[test]
fn a_run_notes_the_stand_of_a_file_placed_by_an_older_version() {
    let s = Setup::new("stand-alt");
    s.set_up_german();
    fs::write(s.ini(), format!("Frontend_PU_Version={LUFTWERFT_BOX}\nBounty_title_001=Kopfgeld\n")).unwrap();
    translation::note_set(&s.paths, "luftwerft_de", Some("etag:v1"), Some("german_(germany)"), None);
    s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str("luftwerft_de"));
    let job = Job {
        adopt_default: false,
        channels: Vec::new(),
        source: Some("luftwerft_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    run(&job, &s.paths, &Fake::default(), &FakeArchive::default(), "");
    let de = translation::status_text(&s.paths, "luftwerft_de", None, crate::language::Lang::De, &translation::today());
    assert!(de.starts_with("Stand 04.11.2026 13:09 für 4.10.2-live.12913470 · "), "{de}");
}

/// The file watch sees a change of a side channel too: SCDL setting the language of the PTU starts a run.
#[test]
fn a_changed_language_line_of_a_side_channel_starts_a_run() {
    let s = Setup::new("ptu-wache");
    s.set_up_german();
    let ptu = s.ptu_with_scdl_leftovers();
    let archive = FakeArchive::default();
    let owned = BTreeSet::new();
    let mut upkeep = Upkeep::default();
    upkeep.tick(&s.paths, &archive, &owned, 1000.0).expect("due at start");
    upkeep.finished(&s.paths, false);
    s.paths.set_setting(SETTING_STOCK_MARK, Value::str(stock_mark(&s.paths, &owned)));
    assert_eq!(upkeep.tick(&s.paths, &archive, &owned, 1010.0), None);
    fs::write(format!("{ptu}/user.cfg"), "g_language = english\ng_languageAudio = english\n").unwrap();
    let job = upkeep.tick(&s.paths, &archive, &owned, 1020.0).expect("the PTU changed");
    assert!(!job.stock_only && job.channels.iter().any(|(channel, _)| channel == "PTU"), "{job:?}");
}

#[test]
fn a_source_is_confirmed_once() {
    let s = Setup::new("confirm");
    assert!(!confirmed(&s.paths, "dymerz_de"));
    confirm(&s.paths, "dymerz_de");
    confirm(&s.paths, "starstrings");
    confirm(&s.paths, "dymerz_de");
    assert_eq!(s.paths.setting(SETTING_CONFIRMED).as_deref(), Some("dymerz_de,starstrings"));
}

#[test]
fn the_report_line_tells_state_switches_source_and_language() {
    use crate::language::Lang;
    use crate::report_facts::injection_line;
    let s = Setup::new("report");
    assert_eq!(injection_line(&s.paths, Lang::De), "keine gefunden", "no file is no warning");
    s.set_up_german();
    let before = injection_line(&s.paths, Lang::De);
    assert!(before.starts_with("NICHT eingetragen · Auffrischen automatisch · dymerz_de v1 "), "{before}");
    assert!(before.ends_with(" · german_(germany) / Spiel: —"), "{before}");
    apply(&s.paths, &FakeArchive::default(), "");
    s.paths.set_setting(SETTING_ON, Value::Bool(false));
    let after = injection_line(&s.paths, Lang::En);
    assert!(after.starts_with("in place · writing them is switched off · refreshes automatically"), "{after}");
}

/// The reputation and terms of another build than the game's do not go into the text file: after a patch, until the
/// catalog is built anew, the notes name none. Without a known game version they count.
#[test]
fn the_reputation_of_another_build_is_not_written() {
    let s = Setup::new("ruf-build");
    let table = injection::reputation::Table {
        version: "4.10.2-live.12913470".into(),
        contracts: vec![("bounty_title_001".into(), Value::Array(vec![]))],
        terms: vec![("bounty_title_001".into(), Value::Object(vec![("warte".into(), Value::int(45))]))],
        terms_source: injection::reputation::TERMS_FROM_GAME.into(),
        ..injection::reputation::Table::default()
    };
    injection::reputation::save(&s.paths, &table);
    let archive = FakeArchive::default();
    assert_eq!(prepare(&s.paths, &archive, "4.10.2").reputation.terms.len(), 1, "the same build");
    assert_eq!(prepare(&s.paths, &archive, "").reputation.terms.len(), 1, "no known version");
    assert!(prepare(&s.paths, &archive, "4.11.0").reputation.terms.is_empty(), "another build");
}

/// The text file of [`Setup::set_up_german`] with a second contract, which only the catalog of a newer patch names.
pub(super) const TWO_CONTRACTS: &str = "Bounty_title_001=Kopfgeld\nBounty_desc_001=Fang ihn.\nBounty_title_002=Neues Kopfgeld\nBounty_desc_002=Fang sie.\n";

/// A catalog as VerseKit builds it from the game data (`katalog-spieldaten.json`): a version, the stamp of the
/// archive it was read from, no time of fetching, and the contracts `keys` that give a blueprint.
pub(super) fn own_catalog(version: &str, keys: &[&str]) -> String {
    let missions: Vec<String> = keys
        .iter()
        .map(|key| {
            let text = key.replace("title", "desc");
            format!(
                r#""{key}": {{"bp": ["Atzkav Sniper Rifle"], "rep": 0, "titel_key": "{key}", "text_key": "{text}"}}"#
            )
        })
        .collect();
    format!(
        r#"{{"quelle": {{"format": 7, "archiv_stand": "{version}"}}, "version": "{version}", "geholt": "", "bauplaene": {{}}, "missionen": {{{}}}}}"#,
        missions.join(", ")
    )
}

#[test]
fn a_new_catalog_of_the_game_data_has_the_notes_written_anew_with_the_next_run() {
    let s = Setup::new("eigener-katalog-neu");
    s.set_up_german();
    fs::write(s.ini(), TWO_CONTRACTS).unwrap();
    let own = s.paths.app_file(sources::CATALOG_V5);
    fs::write(&own, own_catalog("4.10.2-live.1", &["Bounty_title_001"])).unwrap();
    let (archive, net) = (FakeArchive::default(), Fake::default());
    let job = Job {
        adopt_default: false,
        channels: Vec::new(),
        source: Some("dymerz_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    };
    run(&job, &s.paths, &net, &archive, "");
    let first = fs::read_to_string(s.ini()).unwrap();
    assert!(first.contains("Kopfgeld <EM4>[BP]</EM4>") && !first.contains("Neues Kopfgeld <EM4>"), "{first}");
    assert!(run(&job, &s.paths, &net, &archive, "").notices.is_empty(), "nothing new, nothing written");
    // A patch: the catalog is built anew from the game data and names the new contract.
    fs::write(&own, own_catalog("4.10.3-live.2", &["Bounty_title_001", "Bounty_title_002"])).unwrap();
    let ran = run(&job, &s.paths, &net, &archive, "");
    assert!(ran.notices.iter().any(|n| matches!(n, Notice::Applied(_))), "{:?}", ran.notices);
    let after = fs::read_to_string(s.ini()).unwrap();
    assert!(after.contains("Neues Kopfgeld <EM4>[BP]</EM4>"), "{after}");
    assert!(run(&job, &s.paths, &net, &archive, "").notices.is_empty(), "once");
}

/// The notes of a side channel are written from what its own archive gives: the main installation has the catalog
/// before a patch, the channel the one after it.
impl Setup {
    /// LIVE with the catalog of `main_keys`, and a PTU whose text file names both contracts.
    fn live_and_ptu(&self, main_keys: &[&str]) -> (String, String) {
        fs::write(self.ini(), TWO_CONTRACTS).unwrap();
        fs::write(self.paths.app_file(sources::CATALOG_V5), own_catalog("4.10.3-live.1", main_keys)).unwrap();
        let ptu = self.ptu_with_scdl_leftovers();
        let german = format!("{ptu}/data/Localization/german_(germany)/global.ini");
        fs::write(&german, format!("Frontend_PU_Version=Luftwerft PTU\n{TWO_CONTRACTS}")).unwrap();
        (ptu, german)
    }
}

fn job_with_side() -> Job {
    Job {
        adopt_default: false,
        channels: vec![("PTU".into(), "luftwerft_de".into())],
        source: Some("dymerz_de".into()),
        own_original: false,
        stock_only: false,
        rewrite: false,
    }
}

fn ptu_net() -> Fake {
    Fake::default().with_head(&luftwerft_german("PTU"), &[("etag", "\"a\"")])
}

#[test]
fn a_side_channel_gets_its_notes_from_its_own_data() {
    let s = Setup::new("ptu-eigene-daten");
    s.set_up_german();
    let (_, german) = s.live_and_ptu(&["Bounty_title_001"]);
    let main_catalog = fs::read(s.paths.app_file(sources::CATALOG_V5)).unwrap();
    let archive = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001", "Bounty_title_002"]);
    run(&job_with_side(), &s.paths, &ptu_net(), &archive, "");
    let side = fs::read_to_string(&german).unwrap();
    assert!(side.contains("Neues Kopfgeld <EM4>[BP]</EM4>"), "the channel names its own contract: {side}");
    let main = fs::read_to_string(s.ini()).unwrap();
    assert!(main.contains("Kopfgeld <EM4>[BP]</EM4>") && !main.contains("Neues Kopfgeld <EM4>"), "{main}");
    assert_eq!(fs::read(s.paths.app_file(sources::CATALOG_V5)).unwrap(), main_catalog, "the main catalog stays");
    let own = format!("{}/Kanaele/PTU/{}", s.paths.app_folder(), sources::CATALOG_V5);
    assert!(game_ini::is_file(&own), "the data of the channel lie in its own folder");
    // Another catalog of the channel has its notes written anew with the next run, the main file stays.
    archive.set_channel_keys(&["Bounty_title_001"]);
    run(&job_with_side(), &s.paths, &ptu_net(), &archive, "");
    let again = fs::read_to_string(&german).unwrap();
    assert!(!again.contains("Neues Kopfgeld <EM4>"), "{again}");
    assert_eq!(fs::read_to_string(s.ini()).unwrap(), main);
}

#[test]
fn a_side_channel_without_data_gets_no_notes_and_loses_the_ones_it_has() {
    let s = Setup::new("ptu-ohne-daten");
    s.set_up_german();
    let (_, german) = s.live_and_ptu(&["Bounty_title_001"]);
    let before = fs::read_to_string(&german).unwrap();
    let with = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]);
    run(&job_with_side(), &s.paths, &ptu_net(), &with, "");
    assert!(injection::is_applied(&german), "the notes stand");
    let without = FakeArchive::default();
    let (_, caught) = crate::errors::captured(|| run(&job_with_side(), &s.paths, &ptu_net(), &without, ""));
    assert!(!injection::is_applied(&german), "no notes of a foreign build");
    assert_eq!(fs::read_to_string(&german).unwrap(), before);
    assert!(caught.iter().any(|c| c.label == "watcher.kanaele"), "the log says it: {caught:?}");
    // The button "Neu einsetzen" writes none either.
    let (_, caught) = crate::errors::captured(|| apply(&s.paths, &without, ""));
    assert!(!injection::is_applied(&german));
    assert!(caught.iter().any(|c| c.label == "watcher.kanaele"), "{caught:?}");
}

#[test]
fn a_side_channel_whose_archive_cannot_be_read_now_keeps_its_file_as_it_is() {
    let s = Setup::new("ptu-spaeter");
    s.set_up_german();
    let (_, german) = s.live_and_ptu(&["Bounty_title_001"]);
    run(&job_with_side(), &s.paths, &ptu_net(), &FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]), "");
    let written = fs::read(&german).unwrap();
    let later = FakeArchive::default().channel_is(ChannelData::Later, &[]);
    let job = Job { rewrite: true, ..job_with_side() };
    run(&job, &s.paths, &ptu_net(), &later, "");
    assert_eq!(fs::read(&german).unwrap(), written);
}

/// The main installation does not notice a side channel: same notes, same catalog, whether a channel is there or not.
#[test]
fn the_main_installation_is_the_same_with_and_without_a_side_channel() {
    let build = |name: &str, side: bool| {
        let s = Setup::new(name);
        s.set_up_german();
        let (_, _) = s.live_and_ptu(&["Bounty_title_001"]);
        let archive = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001", "Bounty_title_002"]);
        let job = Job { channels: if side { job_with_side().channels } else { Vec::new() }, ..job_with_side() };
        run(&job, &s.paths, &ptu_net(), &archive, "");
        let result = (
            fs::read(s.ini()).unwrap(),
            fs::read(s.paths.app_file(sources::CATALOG_V5)).unwrap(),
            // The note names its file and the time it was made; what it keeps of the original wording is what counts.
            jsonio::read_json(&s.paths.app_file("injektion-urtext.json"))
                .ok()
                .and_then(|note| note.get("texte").cloned())
                .map(|texts| jsonio::dumps(&texts, None, false).into_bytes()),
        );
        let prepared = *archive.channels_prepared.lock().unwrap();
        (result, prepared)
    };
    let (alone, built_alone) = build("haupt-allein", false);
    let (with_side, built_with) = build("haupt-mit-kanal", true);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    assert_eq!(text(&alone.0), text(&with_side.0), "the main text file is the same");
    assert_eq!(text(&alone.1), text(&with_side.1), "the main catalog is the same");
    assert_eq!(alone.2.as_deref().map(text), with_side.2.as_deref().map(text), "the main note is the same");
    assert_eq!(built_alone, 0, "no side channel, no build for one");
    assert_eq!(built_with, 1);
}

#[test]
fn without_a_side_channel_nothing_is_built_for_one() {
    let s = Setup::new("ptu-keiner");
    s.set_up_german();
    let archive = FakeArchive::with_channel("5.0.0-ptu.1", &["Bounty_title_001"]);
    let job = Job { channels: Vec::new(), ..job_with_side() };
    run(&job, &s.paths, &Fake::default(), &archive, "");
    apply(&s.paths, &archive, "");
    assert_eq!(*archive.channels_prepared.lock().unwrap(), 0);
    assert!(!std::path::Path::new(&format!("{}/Kanaele", s.paths.app_folder())).exists());
}

/// While the game runs, a renewed translation says that it counts only after a restart; with the game off the text is
/// the old one.
#[test]
fn a_translation_renewed_while_the_game_runs_says_to_restart() {
    crate::language::set_thread_language(crate::language::Choice::De);
    let off = updated_notice(false, "5.0".to_string()).text();
    let on = updated_notice(true, "5.0".to_string()).text();
    assert_eq!(off, "Übersetzung aktualisiert (5.0)");
    assert_eq!(on, "Übersetzung aktualisiert (5.0). Gilt erst, wenn du Star Citizen neu startest.");
    let gaps_off = gaps_notice(false, 3).text();
    let gaps_on = gaps_notice(true, 3).text();
    assert!(!gaps_off.contains("neu startest"), "{gaps_off}");
    assert!(gaps_on.starts_with(&gaps_off) && gaps_on.contains("Star Citizen neu startest"), "{gaps_on}");
    crate::language::set_thread_language(crate::language::Choice::En);
    assert!(updated_notice(true, "5.0".to_string()).text().contains("restart Star Citizen"));
    assert!(gaps_notice(true, 3).text().contains("restart Star Citizen"));
}

/// The sentence of the page's button gets the hint only while the game runs (its log is written just now).
#[test]
fn the_hint_of_the_button_follows_the_state_of_the_game() {
    let s = Setup::new("neustart-hinweis");
    crate::language::set_thread_language(crate::language::Choice::De);
    assert_eq!(with_restart_hint(&s.paths, "x".to_string()), "x", "a log two hours old: no hint");
    fs::write(format!("{}/Game.log", s.live), "fresh").unwrap();
    assert_eq!(
        with_restart_hint(&s.paths, "x".to_string()),
        "x · Gilt erst, wenn du Star Citizen neu startest.",
        "a log written just now: the game runs"
    );
}

/// The switches the default brings, and what each holds afterwards.
fn default_switches(paths: &Paths) -> Vec<bool> {
    [
        SETTING_ON,
        injection::SETTING_TITLE_REWARD,
        injection::SETTING_DETAILS,
        item_info::SETTING,
        injection::item_stats::SETTING,
        injection::SETTING_TITLE_REP,
        injection::ranks::SETTING,
    ]
    .map(|key| paths.setting_bool(key, key == injection::SETTING_TITLE_REP || key == injection::ranks::SETTING))
    .to_vec()
}

#[test]
fn a_player_who_never_chose_gets_the_original_texts_with_the_notes_of_the_default() {
    let s = Setup::new("default-new");
    assert!(default_due(&s.paths));
    adopt_default(&s.paths, &Fake::default(), &FakeArchive::default(), "").unwrap();
    assert_eq!(s.paths.setting(game_ini::SETTING_SOURCE).as_deref(), Some(ORIGINAL));
    assert_eq!(default_switches(&s.paths), [true, true, true, true, true, false, false]);
    assert!(translation::installed(&s.paths, ORIGINAL, None).is_some());
    assert!(!default_due(&s.paths), "once");
}

#[test]
fn a_switch_that_holds_a_value_keeps_it_with_the_default() {
    let s = Setup::new("default-kept-switch");
    s.paths.set_setting(injection::ranks::SETTING, Value::Bool(true));
    s.paths.set_setting(injection::SETTING_DETAILS, Value::Bool(false));
    adopt_default(&s.paths, &Fake::default(), &FakeArchive::default(), "").unwrap();
    assert_eq!(default_switches(&s.paths), [true, true, false, true, true, false, true]);
}

#[test]
fn a_chosen_translation_and_the_choice_to_touch_nothing_stay_as_they_are() {
    for chosen in ["", ORIGINAL, "dymerz_de"] {
        let s = Setup::new("default-chosen");
        s.paths.set_setting(game_ini::SETTING_SOURCE, Value::str(chosen));
        let before = s.paths.settings();
        assert!(!default_due(&s.paths), "{chosen:?}");
        assert_eq!(stored_source(&s.paths).as_deref(), Some(chosen));
        let counted = crate::usage::translation_code(stored_source(&s.paths).as_deref());
        assert_eq!(counted, if chosen.is_empty() { "nicht_anfassen" } else { chosen }, "{chosen:?}");
        assert!(adopt_default(&s.paths, &Fake::default(), &FakeArchive::default(), "").is_none());
        assert_eq!(s.paths.settings(), before, "{chosen:?}");
        assert!(!Path::new(&english_ini(&s)).exists());
    }
}

#[test]
fn without_a_game_folder_nothing_is_written_and_the_default_waits() {
    let s = Setup::new("default-no-game");
    fs::remove_dir_all(&s.live).unwrap();
    let before = s.paths.settings();
    assert!(adopt_default(&s.paths, &Fake::default(), &FakeArchive::default(), "").is_none());
    assert_eq!(s.paths.settings(), before);
}

#[test]
fn a_game_set_to_another_language_by_hand_is_left_alone() {
    let s = Setup::new("default-other-language");
    assert!(translation::set_user_cfg(&s.paths, &s.live, "german_(germany)", None));
    assert!(!default_due(&s.paths));
}

#[test]
fn a_default_that_could_not_be_placed_leaves_the_choice_open() {
    let s = Setup::new("default-failed");
    assert!(adopt_default(&s.paths, &Fake::default(), &RecipeArchive("{}"), "").is_none());
    assert_eq!(s.paths.setting(game_ini::SETTING_SOURCE), None);
    assert!(default_due(&s.paths));
}
