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

//! Only throwaway folders: a Linux-style home with a data folder and a LIVE folder under it.

use super::*;
use crate::paths::{ENV_INSTALL_DIR, Host};
use crate::pypath::Flavor;

struct World {
    home: String,
    paths: Paths,
    live: String,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

fn world(name: &str) -> World {
    let home = crate::testdir::fresh(&format!("backupauto-{name}")).to_string_lossy().replace('\\', "/");
    let data = format!("{home}/daten");
    let live = format!("{home}/StarCitizen/LIVE");
    for folder in [&data, &live] {
        std::fs::create_dir_all(folder).expect("folder");
    }
    std::fs::write(format!("{data}/bestand.json"), "{}").expect("own data");
    // A log of two hours ago: the game folder is known and the game is quiet.
    std::fs::write(format!("{live}/Game.log"), "x").expect("log");
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    std::fs::File::options()
        .write(true)
        .open(format!("{live}/Game.log"))
        .and_then(|f| f.set_modified(at))
        .expect("age");
    let vars = [
        ("VERSEKIT_HOME", data.as_str()),
        ("HOME", home.as_str()),
        (game_start::ENV_NO_PROCESS, "1"),
        (ENV_INSTALL_DIR, live.as_str()),
    ];
    let paths = Paths::new(Host::new(Flavor::Posix, &vars, &home));
    assert_eq!(paths.game_folder().as_deref(), Some(live.as_str()));
    World { home, paths, live }
}

fn touch(folder: &str, name: &str) {
    std::fs::create_dir_all(folder).expect("folder");
    std::fs::write(Path::new(folder).join(name), "x").expect("file");
}

/// The last backup is the newest of the one by hand and the ones written by themselves, of whatever trigger.
#[test]
fn the_latest_backup_is_the_newest_by_hand_or_by_itself() {
    let w = world("latest");
    assert_eq!(latest(&w.paths), None);
    let by_hand = Value::str("2026-11-08 20:36:00");
    assert!(w.paths.set_setting(backup::LAST_SETTING, by_hand));
    let at = |text: &str| local_stamp(text).expect("time");
    assert_eq!(latest(&w.paths), Some((at("2026-11-08 20:36:00"), None)));
    touch(&folder(&w.paths), "auto-2026-11-01-080000-start-5.4.0.zip");
    assert_eq!(latest(&w.paths), Some((at("2026-11-08 20:36:00"), None)), "an older one of its own counts not");
    touch(&folder(&w.paths), "auto-2026-12-20-231500-spielende-5.13.0-beta.zip");
    assert_eq!(latest(&w.paths), Some((at("2026-12-20 23:15:00"), Some(Trigger::GameEnd))));
    touch(&folder(&w.paths), "auto-2026-12-21-045700-schreiben-5.13.0.zip");
    touch(&folder(&w.paths), "auto-2026-12-22-000000-start-5.13.0.zip.teil");
    assert_eq!(latest(&w.paths), Some((at("2026-12-21 04:57:00"), Some(Trigger::Write))));
    assert!(w.paths.set_setting(backup::LAST_SETTING, Value::str("2026-12-21 05:00:00")));
    assert_eq!(latest(&w.paths), Some((at("2026-12-21 05:00:00"), None)));
}

/// Only the newest stay; the newest stays even where nothing should; a file of another form is never touched.
#[test]
fn the_oldest_go_the_newest_always_stays_and_nothing_foreign_is_removed() {
    let w = world("aufraeumen");
    let folder = folder(&w.paths);
    let own = [
        "auto-2026-11-01-080000-start-5.4.0.zip",
        "auto-2026-11-02-080000-spielende-5.4.0.zip",
        "auto-2026-11-03-080000-start-5.4.0.zip",
        "auto-2026-11-04-080000-start-5.4.0.zip",
    ];
    for name in own {
        touch(&folder, name);
    }
    let foreign = ["meine-sicherung.zip", "auto-2026-10-01-080000-start-5.4.0.zip.txt", "auto-alt.zip"];
    for name in foreign {
        touch(&folder, name);
    }
    assert_eq!(prune(&folder, 2), [own[0], own[1]]);
    assert_eq!(list(&folder), [own[2], own[3]]);
    assert_eq!(prune(&folder, 0), [own[2]], "keep 0 is keep 1");
    assert_eq!(list(&folder), [own[3]], "the newest stays");
    assert!(prune(&folder, 0).is_empty());
    for name in foreign {
        assert!(Path::new(&folder).join(name).is_file(), "{name} stays");
    }
}

/// A backup written by itself holds the data and the files of the game, is a backup of this program, is cut to the
/// number set, and is not written where it is switched off.
#[test]
fn a_backup_written_by_itself_holds_the_game_files_and_keeps_the_number_set() {
    let w = world("schreiben");
    std::fs::create_dir_all(format!("{}/USER/Client/0/Profiles/default", w.live)).expect("folder");
    std::fs::write(format!("{}/USER/Client/0/Profiles/default/actionmaps.xml", w.live), "<ActionMaps/>")
        .expect("binding");
    std::fs::write(format!("{}/user.cfg", w.live), "sys_maxfps = 90\n").expect("cfg");
    let folder = folder(&w.paths);
    touch(&folder, "auto-2020-01-01-000000-start-5.0.0.zip");
    touch(&folder, "auto-2020-01-02-000000-start-5.0.0.zip");
    touch(&folder, "auto-2020-01-03-000000-start-5.0.0.zip");
    assert!(set_keep(&w.paths, 2));
    assert_eq!(keep(&w.paths), 2);
    assert_eq!(list(&folder).len(), 3, "setting the number removes nothing by itself");

    let written = write(&w.paths, "5.4.0", Trigger::GameEnd).expect("written").expect("switched on");
    let name = Path::new(&written).file_name().expect("name").to_string_lossy().into_owned();
    assert!(is_own(&name) && name.contains("-spielende-5.4.0"), "{name}");
    assert!(backup::check(&written).is_some(), "a backup of this program");
    let data = std::fs::read(&written).expect("archive");
    let names: Vec<String> = crate::zip::entries(&data).expect("zip").into_iter().map(|e| e.name).collect();
    assert!(names.contains(&"bestand.json".to_string()), "{names:?}");
    assert!(names.contains(&format!("{}LIVE/user.cfg", backup_game::CHANNELS_PREFIX)), "{names:?}");
    assert!(names.contains(&format!("{}LIVE/actionmaps.xml", backup_game::CHANNELS_PREFIX)), "{names:?}");
    assert_eq!(list(&folder), ["auto-2020-01-03-000000-start-5.0.0.zip".to_string(), name], "cut to two");
    // It is no backup the player made: the time of the last backup stays.
    assert!(backup::last_written(&w.paths).is_empty());

    assert!(set_enabled(&w.paths, Trigger::GameEnd, false));
    assert_eq!(write(&w.paths, "5.4.0", Trigger::GameEnd), Ok(None));
    assert!(enabled(&w.paths, Trigger::Start), "the other one stays on");
}

/// Right before a game file is written a full backup lies in the data folder: one for a run of writings, cut apart
/// from the daily ones, and it never counts as the backup of the day.
#[test]
fn a_full_backup_is_made_before_a_writing_once_for_a_run_and_is_cut_apart_from_the_daily_ones() {
    let w = world("vor-schreiben");
    let folder = folder(&w.paths);
    before_write(&w.paths);
    assert!(wait_for_packing_of(&w.paths, Duration::from_secs(60)));
    let made = list(&folder);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(made[0].contains("-schreiben-"), "{made:?}");
    assert!(backup::check(&Path::new(&folder).join(&made[0]).to_string_lossy()).is_some(), "a backup of this program");
    before_write(&w.paths);
    assert_eq!(list(&folder).len(), 1, "a run of writings makes one");
    assert!(due_at_start(&w.paths), "it is not the backup of the day");
    // Cut apart: many before-writing backups never push a daily one out, and the daily ones never push theirs out.
    for day in 1..=8 {
        touch(&folder, &format!("auto-2026-11-{day:02}-080000-schreiben-5.4.0.zip"));
    }
    touch(&folder, "auto-2026-11-01-070000-start-5.4.0.zip");
    touch(&folder, "auto-2026-11-02-070000-start-5.4.0.zip");
    prune(&folder, 2);
    let left = list(&folder);
    assert_eq!(left.iter().filter(|n| n.contains("-schreiben-")).count(), KEEP_WRITE, "{left:?}");
    assert_eq!(left.iter().filter(|n| n.contains("-start-")).count(), 2, "{left:?}");
    // Switched off: none.
    assert!(set_enabled(&w.paths, Trigger::Write, false));
    let count = list(&folder).len();
    std::fs::remove_file(
        Path::new(&folder).join(list(&folder).iter().rfind(|n| n.contains("-schreiben-")).expect("one")),
    )
    .expect("remove");
    before_write(&w.paths);
    assert!(wait_for_packing_of(&w.paths, Duration::from_secs(60)));
    assert_eq!(list(&folder).len(), count - 1, "switched off: nothing made");
}

/// A backup written by itself that fails is kept for the window once, with its reason; one that works is not.
#[test]
fn a_failed_backup_is_kept_for_the_window_once() {
    let w = world("fehlschlag");
    let _ = take_failure();
    attempt(&w.paths, "5.4.0", Trigger::GameEnd);
    assert_eq!(take_failure(), None, "written: nothing to say");
    // A file where the folder of the backups belongs: nothing can be written there.
    let folder = folder(&w.paths);
    std::fs::remove_dir_all(&folder).expect("folder");
    std::fs::write(&folder, "kein Ordner").expect("file");
    attempt(&w.paths, "5.4.0", Trigger::GameEnd);
    assert!(take_failure().is_some_and(|why| !why.is_empty()), "the reason is kept");
    assert_eq!(take_failure(), None, "said once");
}

/// The number set is held within its limits.
#[test]
fn the_number_to_keep_is_held_within_its_limits() {
    let w = world("grenzen");
    assert_eq!(keep(&w.paths), usize::try_from(KEEP_DEFAULT).expect("number"));
    set_keep(&w.paths, 0);
    assert_eq!(keep(&w.paths), 1);
    set_keep(&w.paths, 1000);
    assert_eq!(keep(&w.paths), usize::try_from(KEEP_MAX).expect("number"));
}

/// The start makes one backup a day: due while there is none of today, not after it, not when switched off.
#[test]
fn the_start_makes_one_backup_a_day() {
    let w = world("start");
    assert!(due_at_start(&w.paths));
    // One of an earlier day does not count.
    touch(&folder(&w.paths), "auto-2020-01-01-000000-start-5.0.0.zip");
    assert!(due_at_start(&w.paths));
    write(&w.paths, "5.4.0", Trigger::Start).expect("written");
    assert!(!due_at_start(&w.paths), "today has one");
    let w = world("start-aus");
    set_enabled(&w.paths, Trigger::Start, false);
    assert!(!due_at_start(&w.paths));
}

/// The end of the game is seen once, after it was seen running; a state nobody can tell changes nothing.
#[test]
fn the_end_of_the_game_is_seen_once_after_it_ran() {
    let mut watch = GameWatch::default();
    assert!(!watch.step(RunState::Idle), "quiet from the start: no end");
    assert!(!watch.step(RunState::Running));
    assert!(!watch.step(RunState::Unknown), "unknown is no end");
    assert!(!watch.step(RunState::Running));
    assert!(watch.step(RunState::Idle), "the end");
    assert!(!watch.step(RunState::Idle), "only once");
}

/// Removing the own data takes the backups written by themselves along, by the form of their names.
#[test]
fn the_removal_of_the_own_data_knows_the_folder_and_its_names() {
    let (folder, pattern) =
        crate::data_removal::INNER_FOLDERS.iter().find(|(name, _)| *name == FOLDER).expect("the folder is known");
    assert_eq!(*folder, FOLDER);
    let pattern = Regex::new(pattern).expect("pattern");
    assert!(pattern.is_match("auto-2026-11-19-081500-start-5.4.0.zip"));
    assert!(pattern.is_match("auto-2026-11-19-081500-spielende-5.4.0.zip.teil"));
    assert!(!pattern.is_match("meine-sicherung.zip"));
    // Every trigger by the word the code gives it, finished and half written.
    for trigger in Trigger::ALL {
        for end in [".zip", ".zip.teil"] {
            let name = format!("auto-2026-11-19-081500-{}-5.4.0{end}", trigger.word());
            assert!(pattern.is_match(&name), "the removal does not know {name}");
        }
    }
    // A new trigger fails to compile here until it is in `Trigger::ALL`, too.
    let known = match Trigger::Start {
        Trigger::Start | Trigger::GameEnd | Trigger::Write => 3,
    };
    assert_eq!(Trigger::ALL.len(), known, "`Trigger::ALL` lacks a trigger");
}

/// Holds the packing of the backups of this world back until the guard goes (the thread waits, the call returns).
struct HoldPacking(String);

impl HoldPacking {
    fn new(w: &World) -> Self {
        let folder = folder(&w.paths);
        HELD_BACK.lock().expect("lock").push(folder.clone());
        Self(folder)
    }
}

impl Drop for HoldPacking {
    fn drop(&mut self) {
        HELD_BACK.lock().unwrap_or_else(std::sync::PoisonError::into_inner).retain(|at| at != &self.0);
    }
}

/// The text of a file in the backup `name` of the folder of this world.
fn entry_text(w: &World, name: &str, entry: &str) -> Option<String> {
    let data = std::fs::read(Path::new(&folder(&w.paths)).join(name)).expect("backup");
    let found = crate::zip::entries(&data).expect("zip").into_iter().find(|e| e.name == entry)?;
    Some(String::from_utf8_lossy(&crate::zip::read(&data, &found).expect("content")).into_owned())
}

/// The backup before a writing holds the state BEFORE it, though the packing starts only after the writing; the call
/// comes back while the packing still hangs, and the lock of the game files is free for it.
#[test]
fn the_backup_before_a_writing_holds_the_state_before_it_and_the_call_does_not_wait_for_the_packing() {
    let w = world("im-hintergrund");
    std::fs::write(format!("{}/user.cfg", w.live), "old").expect("cfg");
    let hold = HoldPacking::new(&w);
    let folder = folder(&w.paths);
    // The lock of the game files is held by the caller, as in every writing: the packing must not need it.
    let lock = crate::injection::game_file_lock();
    let began = std::time::Instant::now();
    before_write(&w.paths);
    assert!(began.elapsed() < Duration::from_secs(5), "the call does not wait");
    assert!(packing(&folder), "the packing is still hanging");
    assert!(list(&folder).is_empty(), "and nothing is there yet");
    // The writing.
    std::fs::write(format!("{}/user.cfg", w.live), "new").expect("written");
    std::fs::write(format!("{}/bestand.json", w.paths.app_folder()), "{\"neu\":1}").expect("written");
    // A second writing meanwhile makes no second backup, the first state counts for both.
    before_write(&w.paths);
    drop(hold);
    assert!(wait_for_packing_of(&w.paths, Duration::from_secs(60)), "the packing needs no lock of the game files");
    drop(lock);
    let made = list(&folder);
    assert_eq!(made.len(), 1, "{made:?}");
    let user_cfg = format!("{}LIVE/user.cfg", backup_game::CHANNELS_PREFIX);
    assert_eq!(entry_text(&w, &made[0], &user_cfg).as_deref(), Some("old"), "the controls as they were");
    assert_eq!(entry_text(&w, &made[0], "bestand.json").as_deref(), Some("{}"), "the own data as it was");
    assert!(backup::check(&Path::new(&folder).join(&made[0]).to_string_lossy()).is_some(), "a backup of this program");
}

/// A packing that broke off leaves a `.teil` file: it is no backup, and the next backup clears it away.
#[test]
fn a_packing_that_broke_off_is_no_backup_and_is_cleared_away() {
    let w = world("abgebrochen");
    let folder = folder(&w.paths);
    touch(&folder, "auto-2026-01-01-080000-schreiben-5.4.0.zip.teil");
    assert!(list(&folder).is_empty(), "a half file is no backup");
    assert!(!is_own("auto-2026-01-01-080000-schreiben-5.4.0.zip.teil"));
    touch(&folder, "meine-notiz.teil");
    before_write(&w.paths);
    assert!(wait_for_packing_of(&w.paths, Duration::from_secs(60)));
    let left: Vec<String> = std::fs::read_dir(&folder)
        .expect("folder")
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".teil"))
        .collect();
    assert_eq!(left, ["meine-notiz.teil"], "only what is none of the program's goes on lying there");
    assert_eq!(list(&folder).len(), 1);
}

/// What is held is the small files; a big one is left to the packing (and the copy beside the file).
#[test]
fn only_files_below_the_limit_are_held_in_memory() {
    let w = world("grenze");
    let big = format!("{}/user.cfg", w.live);
    std::fs::write(&big, vec![b'x'; (9 << 20) + 1]).expect("big");
    let small = format!("{}/USER/Client/0/Profiles/default/actionmaps.xml", w.live);
    std::fs::create_dir_all(Path::new(&small).parent().expect("parent")).expect("folder");
    std::fs::write(&small, "<ActionMaps/>").expect("small");
    let bindings = backup_game::bindings_all(&w.paths);
    let full_of = |tail: &str| {
        bindings.iter().map(|b| b.full.clone()).find(|full| full.replace('\\', "/").ends_with(tail)).expect(tail)
    };
    let (big, small) = (full_of("LIVE/user.cfg"), full_of("default/actionmaps.xml"));
    let held = backup::hold(&w.paths, &bindings);
    assert!(held.holds(&small), "the small one is held");
    assert!(!held.holds(&big), "the big one is not");
}
