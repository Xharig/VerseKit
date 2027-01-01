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

//! The `defaultProfile.xml` of the game: what the factory setting binds and how the actions are called
//! (`_profile` of `joysticks.py`). It lies in the `Data.p4k` as CryXmlB and is read from there, read only.
//!
//! ⚠ Opening the archive takes noticeably long, and the data change only with a patch of the game: the result is
//! kept in `aktionsnamen.json` in the data folder of the program (the file of 4.12, same shape) and read again
//! only when the archive is another one. The mark of the archive is path, size and time in nanoseconds: the bare
//! time does not suffice, an archive can change without being written (two installations side by side, a
//! backup put back, a copy with the date kept).

use std::path::Path;
use std::time::UNIX_EPOCH;

use versekit_core::controls::Profile;
use versekit_core::errors;
use versekit_core::jsonio::{self, Value};
use versekit_core::paths::Paths;

use crate::{Error, GameData};

/// The entry in the archive.
pub const ENTRY: &str = "Data/Libs/Config/defaultProfile.xml";
/// The file in the data folder of the program.
pub const CACHE_FILE: &str = "aktionsnamen.json";
/// Changes when what is kept changes, or the way the mark is made: older files then count for nothing.
pub const CACHE_VERSION: i64 = 8;

/// The `defaultProfile.xml` of the archive as XML text.
///
/// # Errors
///
/// [`Error::MissingEntry`] when there is none, [`Error::Encrypted`], [`Error::Read`] when it is no CryXml.
pub fn profile_xml(game: &GameData) -> Result<String, Error> {
    let bytes = game.entry_bytes(ENTRY)?;
    let xml = p4kx_cryxml::read(&bytes).map_err(|source| Error::Read {
        entry: ENTRY.to_string(),
        source: std::io::Error::new(std::io::ErrorKind::InvalidData, source.to_string()),
    })?;
    let mut out = Vec::new();
    xml.write_to(&mut out).map_err(|source| Error::Read { entry: ENTRY.to_string(), source })?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The mark of an archive: `path:size:time in nanoseconds`, the path resolved (no `\\?\` in front).
pub fn mark(archive: &Path) -> String {
    let Ok(real) = std::fs::canonicalize(archive) else { return String::new() };
    let Ok(info) = std::fs::metadata(&real) else { return String::new() };
    let nanos = info.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    let text = real.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    format!("{text}:{}:{nanos}", info.len())
}

fn to_value(profile: &Profile, mark: &str) -> Value {
    let labels = profile
        .labels
        .iter()
        .map(|(k, (l, d))| (k.to_string(), Value::Array(vec![Value::str(l.as_str()), Value::str(d.as_str())])))
        .collect();
    let standard = profile
        .defaults
        .iter()
        .map(|(k, fields)| {
            (k.to_string(), Value::Object(fields.iter().map(|(f, i)| (f.clone(), Value::str(i.as_str()))).collect()))
        })
        .collect();
    let groups = profile.groups.iter().map(|(k, g)| (k.to_string(), Value::str(g.as_str()))).collect();
    // The `actionmap`s: without them a name with an `actionmap` before a dot is unknown, and the groups have no name.
    let maps = profile
        .maps
        .iter()
        .map(|(k, (l, c))| (k.to_string(), Value::Array(vec![Value::str(l.as_str()), Value::str(c.as_str())])))
        .collect();
    Value::Object(vec![
        ("fassung".into(), Value::int(CACHE_VERSION)),
        ("stand".into(), Value::str(mark)),
        ("etiketten".into(), Value::Object(labels)),
        ("standard".into(), Value::Object(standard)),
        ("gruppen".into(), Value::Object(groups)),
        // Every `actionmap` an action stands in: a line of the player elsewhere is one the game does not take.
        (
            "heimaten".into(),
            Value::Object(
                profile
                    .homes
                    .iter()
                    .map(|(k, homes)| (k.clone(), Value::Array(homes.iter().map(|h| Value::str(h.as_str())).collect())))
                    .collect(),
            ),
        ),
        ("karten".into(), Value::Object(maps)),
        // How the game takes the key of an action, where it does not simply follow it.
        (
            "halten".into(),
            Value::Object(
                profile.timings.iter().map(|(k, t)| (k.to_string(), Value::str(t.word().as_str()))).collect(),
            ),
        ),
        // The actions the game takes no keyboard line for.
        ("ohne_tastatur".into(), Value::Array(profile.no_keyboard.iter().map(|a| Value::str(a.as_str())).collect())),
    ])
}

/// What a kept file says, if it is of this version and of this archive and holds labels.
fn from_value(value: &Value, mark: &str) -> Option<Profile> {
    from_kept(value, Some(mark))
}

/// What a kept file says: of this version and, with a `mark`, of that archive (without one of any archive: what was
/// read last, for a page that must not wait for the archive).
fn from_kept(value: &Value, mark: Option<&str>) -> Option<Profile> {
    if value.get("fassung") != Some(&Value::int(CACHE_VERSION))
        || mark.is_some_and(|mark| value.get("stand").and_then(Value::as_str) != Some(mark))
    {
        return None;
    }
    let mut profile = Profile::default();
    for (action, pair) in value.get("etiketten")?.as_object()? {
        let Value::Array(pair) = pair else { continue };
        let text = |i: usize| pair.get(i).and_then(Value::as_str).unwrap_or_default().to_string();
        profile.labels.set(action, (text(0), text(1)));
    }
    if profile.labels.is_empty() {
        return None;
    }
    for (action, fields) in value.get("standard")?.as_object()? {
        let Some(fields) = fields.as_object() else { continue };
        let list: Vec<(String, String)> =
            fields.iter().filter_map(|(f, i)| i.as_str().map(|i| (f.clone(), i.to_string()))).collect();
        profile.defaults.set(action, list);
    }
    for (action, group) in value.get("gruppen")?.as_object()? {
        if let Some(group) = group.as_str() {
            profile.groups.set(action, group.to_string());
        }
    }
    for (action, homes) in value.get("heimaten")?.as_object()? {
        let Value::Array(homes) = homes else { continue };
        profile.homes.insert(action.clone(), homes.iter().filter_map(Value::as_str).map(String::from).collect());
    }
    for (map, pair) in value.get("karten")?.as_object()? {
        let Value::Array(pair) = pair else { continue };
        let text = |i: usize| pair.get(i).and_then(Value::as_str).unwrap_or_default().to_string();
        profile.maps.set(map, (text(0), text(1)));
    }
    for (action, word) in value.get("halten")?.as_object()? {
        if let Some(timing) = word.as_str().and_then(versekit_core::controls::Timing::parse) {
            profile.timings.set(action, timing);
        }
    }
    let Some(Value::Array(list)) = value.get("ohne_tastatur") else { return None };
    profile.no_keyboard.extend(list.iter().filter_map(Value::as_str).map(String::from));
    Some(profile)
}

/// The profile of the game of these paths: from the kept file when the archive is the same, else from the
/// archive (and kept). Without an archive, or where it can not be read, an empty profile: the page shows the
/// technical names and only the own changes, worse but not broken.
pub fn profile(paths: &Paths) -> Profile {
    let Some(archive) = paths.archive_file() else { return Profile::default() };
    let mark = mark(Path::new(&archive));
    let cache = paths.app_file(CACHE_FILE);
    if !mark.is_empty()
        && let Some(value) = jsonio::load_json(&cache, None, "control_profile.cache")
        && let Some(kept) = from_value(&value, &mark)
    {
        return kept;
    }
    let _topic = versekit_core::archive_lock::reading_for("controls");
    let loaded = GameData::open_file(&archive).and_then(|game| profile_xml(&game));
    let xml = match loaded {
        Ok(xml) => xml,
        Err(error) => {
            errors::record("control_profile.read", &error);
            return Profile::default();
        }
    };
    let Some(profile) = Profile::from_xml(&xml) else {
        errors::record("control_profile.parse", &"the defaultProfile.xml is not well formed");
        return Profile::default();
    };
    if !mark.is_empty() && !profile.is_empty() {
        let _ = jsonio::save_json(&cache, &to_value(&profile, &mark), 2, false);
    }
    profile
}

/// How current the profile of [`profile_now`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    /// Of the archive as it is now.
    Current,
    /// Of an older archive (the last reading before a patch): the archive is not readable now.
    Old,
    /// None: no archive, or its reading gave nothing.
    Missing,
    /// None yet: the archive is not readable now (the game runs) and nothing was kept; it comes with the closing.
    Waiting,
}

/// The profile for a page that must not wait for the game to close: as [`profile`] where the archive may be read
/// now, else the file kept of the last reading (`Old`, also of an older archive), else an empty one (`Missing`).
pub fn profile_now(paths: &Paths) -> (Profile, Freshness) {
    profile_with(paths, archive_readable(paths))
}

/// Whether the archive of `paths` may be read now (the game is closed and the launcher does not patch it); true
/// without an archive, as there is nothing to wait for.
pub fn archive_readable(paths: &Paths) -> bool {
    paths.archive_file().is_none_or(|archive| {
        let archive = Path::new(&archive);
        versekit_core::archive_lock::may_read_archive(paths, archive)
            && versekit_core::archive_lock::may_read_archive(versekit_core::paths::global(), archive)
    })
}

/// [`profile_now`] for the answer `readable` to whether the archive may be read now.
pub fn profile_with(paths: &Paths, readable: bool) -> (Profile, Freshness) {
    let Some(archive) = paths.archive_file() else { return (Profile::default(), Freshness::Missing) };
    let mark = mark(Path::new(&archive));
    let kept = jsonio::load_json(&paths.app_file(CACHE_FILE), None, "control_profile.cache");
    if !mark.is_empty()
        && let Some(profile) = kept.as_ref().and_then(|value| from_value(value, &mark))
    {
        return (profile, Freshness::Current);
    }
    if readable {
        let profile = profile(paths);
        let freshness = if profile.is_empty() { Freshness::Missing } else { Freshness::Current };
        return (profile, freshness);
    }
    match kept.as_ref().and_then(|value| from_kept(value, None)) {
        Some(profile) => (profile, Freshness::Old),
        None => (Profile::default(), Freshness::Waiting),
    }
}

/// The profile of the game in the channel folder `folder` (another channel than the one of `paths` too): from the
/// kept file when it is of that archive, else read from its archive without keeping it (the kept file stays the one of
/// the channel of `paths`). Empty without a readable archive.
pub fn profile_of_channel(paths: &Paths, folder: &Path) -> Profile {
    let archive = folder.join(versekit_core::paths::ARCHIVE_NAME);
    if !archive.is_file() {
        return Profile::default();
    }
    let mark = mark(&archive);
    if !mark.is_empty()
        && let Some(value) = jsonio::load_json(&paths.app_file(CACHE_FILE), None, "control_profile.cache")
        && let Some(kept) = from_value(&value, &mark)
    {
        return kept;
    }
    let _topic = versekit_core::archive_lock::reading_for("controls");
    match GameData::open_file(&archive).and_then(|game| profile_xml(&game)) {
        Ok(xml) => Profile::from_xml(&xml).unwrap_or_default(),
        Err(error) => {
            errors::record("control_profile.read_channel", &error);
            Profile::default()
        }
    }
}

/// Keeps the factory keys of the Stream Deck plugin ([`versekit_core::streamdeck::GAME_KEYS_FILE`]) current for the
/// archive of `paths`: written anew only when the archive is another one.
pub fn keep_deck_keys(paths: &Paths) {
    let Some(archive) = paths.archive_file() else { return };
    let mark = mark(Path::new(&archive));
    if mark.is_empty() || versekit_core::streamdeck::game_keys_mark(paths).as_deref() == Some(mark.as_str()) {
        return;
    }
    let profile = profile(paths);
    // An archive that could not be read is recorded by [`profile`] already; the file stays.
    if !profile.is_empty() {
        versekit_core::streamdeck::write_game_keys(paths, &profile, &mark);
    }
}

/// Where the bindings of actions a patch moved can be taken from for the channel of `paths` ([`joysticks_carry::find`]),
/// and what is kept of the bindings of the installed channels on the way: a patch may drop them from the file, the
/// copy stays.
///
/// [`joysticks_carry::find`]: versekit_core::joysticks_carry::find
pub fn carry_sources(paths: &Paths) -> Vec<versekit_core::joysticks_carry::Source> {
    let own = profile(paths);
    let archive_mark = |folder: &str| mark(&Path::new(folder).join(versekit_core::paths::ARCHIVE_NAME));
    versekit_core::joysticks_carry::find(
        paths,
        &versekit_core::joysticks_carry::Factory { own: &own, mark: &archive_mark },
    )
}

/// What the memory of the bindings says about the channel of `paths` ([`joysticks_memory::look`]).
///
/// [`joysticks_memory::look`]: versekit_core::joysticks_memory::look
pub fn memory_look(paths: &Paths) -> Option<versekit_core::joysticks_memory::Found> {
    let own = profile(paths);
    let archive = paths.archive_file()?;
    versekit_core::joysticks_memory::look(paths, &own, &mark(Path::new(&archive)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_survives_the_kept_file_and_a_foreign_mark_is_not_taken() {
        let profile = Profile::from_xml(
            r#"<p><ActivationMode name="delayed_press" onPress="1" multiTap="1" pressTriggerThreshold="0.25" releaseTriggerThreshold="-1"/>
               <actionmap name="g"><action name="a" UILabel="@l" UIDescription="@d" keyboard="f" joystick="button1" activationMode="delayed_press"/></actionmap></p>"#,
        )
        .expect("profile");
        let value = to_value(&profile, "mark:1:2");
        let text = jsonio::dumps(&value, Some(2), false);
        let back = from_value(&jsonio::loads(&text).expect("json"), "mark:1:2").expect("kept");
        assert_eq!(
            back.timing_of("a"),
            versekit_core::controls::Timing::AtLeast(250),
            "how the game takes the key comes back"
        );
        // A file of before without it is read anew from the archive.
        let mut old = jsonio::loads(&text).expect("json");
        if let Value::Object(fields) = &mut old {
            fields.retain(|(k, _)| k != "halten");
        }
        assert!(from_value(&old, "mark:1:2").is_none());
        assert_eq!(back.labels.get("a"), Some(&("@l".to_string(), "@d".to_string())));
        assert_eq!(back.defaults.get("a").map(Vec::len), Some(2));
        assert_eq!(back.groups.get("a").map(String::as_str), Some("g"));
        assert_eq!(back.maps.get("g"), profile.maps.get("g"), "the actionmaps come back");
        assert_eq!(back.maps.len(), profile.maps.len());
        assert!(from_value(&value, "other:1:2").is_none(), "another archive");
    }

    /// The archive that may not be read (the game runs) never makes a page wait: the file kept of the last reading
    /// serves, also of an older archive, and without one the profile is empty; the archive is not opened.
    #[test]
    fn a_locked_archive_gives_the_kept_profile_or_none_and_is_not_opened() {
        let dir = versekit_core::testdir::Dir::new("profil-gesperrt");
        let home = dir.path().to_string_lossy().into_owned();
        let paths = Paths::new(versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[("VERSEKIT_HOME", home.as_str())],
            &home,
        ));
        let archive = dir.path().join("Data.p4k");
        std::fs::write(&archive, b"no archive").unwrap();
        paths.set_given_archive(&archive.to_string_lossy(), versekit_core::given::GivenBy::CommandLine);
        let (none, how) = profile_with(&paths, false);
        assert!(none.is_empty() && how == Freshness::Waiting, "nothing kept, locked: empty, no wait");
        let profile = Profile::from_xml(
            r#"<p><actionmap name="g"><action name="a" UILabel="@l" joystick="button1"/></actionmap></p>"#,
        )
        .expect("profile");
        let kept = to_value(&profile, "another:1:2");
        jsonio::save_json(&paths.app_file(CACHE_FILE), &kept, 2, false).expect("kept");
        let (old, how) = profile_with(&paths, false);
        assert_eq!(how, Freshness::Old, "a file of another archive serves while the archive is locked");
        assert_eq!(old.labels.get("a"), Some(&("@l".to_string(), String::new())));
        let mut other_version = kept.clone();
        if let Value::Object(fields) = &mut other_version {
            fields.retain(|(k, _)| k != "fassung");
        }
        jsonio::save_json(&paths.app_file(CACHE_FILE), &other_version, 2, false).expect("kept");
        let (none, how) = profile_with(&paths, false);
        assert!(none.is_empty() && how == Freshness::Waiting, "a file of an old format counts for nothing");
        let current = to_value(&profile, &mark(&archive));
        jsonio::save_json(&paths.app_file(CACHE_FILE), &current, 2, false).expect("kept");
        let (now, how) = profile_with(&paths, false);
        assert!(!now.is_empty() && how == Freshness::Current, "the file of this archive is current");
    }

    #[test]
    fn the_actions_without_a_keyboard_field_are_known_apart_from_those_with_a_blank_one_and_survive_the_kept_file() {
        // As the game writes them (4.10.2): `keyboard=""` takes no keyboard line, `keyboard=" "` does.
        let profile = Profile::from_xml(
            r#"<p><actionmap name="seat_general">
                 <action name="v_toggle_mining_mode" UILabel="@mi" keyboard="" joystick=" "/>
                 <action name="v_set_mining_mode" UILabel="@smi" keyboard=" " joystick=" "/>
                 <action name="v_cycle_industrial_mode" UILabel="@in" keyboard="m"/>
                 <action name="v_without" UILabel="@w"/>
               </actionmap></p>"#,
        )
        .expect("profile");
        assert_eq!(profile.no_keyboard.iter().map(String::as_str).collect::<Vec<_>>(), ["v_toggle_mining_mode"]);
        let text = jsonio::dumps(&to_value(&profile, "mark:1:2"), Some(2), false);
        let back = from_value(&jsonio::loads(&text).expect("json"), "mark:1:2").expect("kept");
        assert_eq!(back.no_keyboard, profile.no_keyboard, "comes back from the kept file");
        // A file of before without the list is read anew from the archive.
        let mut old = jsonio::loads(&text).expect("json");
        if let Value::Object(fields) = &mut old {
            fields.retain(|(k, _)| k != "ohne_tastatur");
        }
        assert!(from_value(&old, "mark:1:2").is_none());
    }

    #[test]
    fn a_name_with_its_actionmap_is_known_from_the_kept_file_too() {
        let profile = Profile::from_xml(
            r#"<p><actionmap name="player" UILabel="@ui_CGFPS" UICategory="@ui_CCFPS"><action name="zoom_in" UILabel="@z" keyboard="ralt+p"/></actionmap></p>"#,
        )
        .expect("profile");
        let text = jsonio::dumps(&to_value(&profile, "mark:1:2"), Some(2), false);
        let back = from_value(&jsonio::loads(&text).expect("json"), "mark:1:2").expect("kept");
        assert_eq!(versekit_core::game_binding::qualified("player.zoom_in", &back), (Some("player"), "zoom_in"));
        assert!(versekit_core::game_binding::known("player.zoom_in", &[], &back));
        assert_eq!(
            back.maps.get("player"),
            Some(&("@ui_CGFPS".to_string(), "@ui_CCFPS".to_string())),
            "the name of the group"
        );
        // A file of before without the actionmaps is read anew from the archive.
        let mut old = jsonio::loads(&text).expect("json");
        if let Value::Object(fields) = &mut old {
            fields.retain(|(k, _)| k != "karten");
        }
        assert!(from_value(&old, "mark:1:2").is_none());
        assert!(from_value(&Value::Null, "mark:1:2").is_none());
    }

    /// Reads (only reads) the `Data.p4k` of the game installed on this computer; run by hand with `--ignored`.
    #[test]
    #[ignore = "reads the Data.p4k of the installed game"]
    fn the_installed_game_gives_a_profile() {
        let Some(folder) = crate::test_needs::game_folder() else { return };
        let game = GameData::open(folder).expect("the game");
        let xml = profile_xml(&game).expect("the entry");
        let profile = Profile::from_xml(&xml).expect("well formed");
        println!(
            "labels {} defaults {} groups {} (4.12 measured 646 named actions, 411 of them unbound)",
            profile.labels.len(),
            profile.defaults.len(),
            profile.groups.len()
        );
        assert!(profile.labels.len() > 300 && !profile.defaults.is_empty() && !profile.groups.is_empty());
        // For the comparison with 4.12 (`tools/parity_belegung_echt.py`): the same shape as its kept file.
        if let Ok(target) = std::env::var("VERSEKIT_PROFILE_OUT") {
            std::fs::write(target, jsonio::dumps(&to_value(&profile, "x"), Some(1), false)).expect("write");
        }
    }

    /// What the stick map takes from a real `actionmaps.xml` (`VERSEKIT_PAARE_AKTIONSKARTEN`) with the profile of
    /// the installed game: one line `js<n>|input|action|actionmap|mine` for each place on a stick and one
    /// `unknown|js<n>|input|action|section` for each line the game does not know in its place, into the file
    /// `VERSEKIT_PAARE_OUT`. Run by hand with `--ignored`; reads only.
    #[test]
    #[ignore = "reads the Data.p4k of the installed game and a real binding file"]
    fn the_map_pairs_of_a_real_binding_file() {
        let (Ok(from), Ok(out)) = (std::env::var("VERSEKIT_PAARE_AKTIONSKARTEN"), std::env::var("VERSEKIT_PAARE_OUT"))
        else {
            return;
        };
        let Some(folder) = crate::test_needs::game_folder() else { return };
        let game = GameData::open(folder).expect("the game");
        let profile = Profile::from_xml(&profile_xml(&game).expect("the entry")).expect("well formed");
        let text = std::fs::read_to_string(from).expect("binding file");
        let own = versekit_core::joysticks::bindings_from_text(&text);
        let devices = versekit_core::controls::view(versekit_core::controls::View::All, &own, &profile);
        let mut lines = Vec::new();
        for number in 1..=3 {
            for (control, on) in versekit_core::stick_map::bindings(&devices, &profile, number, None) {
                for bound in on {
                    lines.push(format!("js{number}|{control}|{}|{}|{}", bound.action, bound.group, bound.mine));
                }
            }
        }
        for (device, list) in &own {
            for line in list {
                if !line.input.is_empty() && !profile.stands_in(&line.action, &line.section) {
                    lines.push(format!("unknown|{device}|{}|{}|{}", line.input, line.action, line.section));
                }
            }
        }
        std::fs::write(out, lines.join("\n")).expect("write");
    }

    #[test]
    fn a_kept_file_of_another_version_is_not_taken() {
        let profile =
            Profile::from_xml(r#"<p><actionmap name="g"><action name="a" UILabel="@l" keyboard="f"/></actionmap></p>"#)
                .expect("profile");
        let mut value = to_value(&profile, "mark:1:2");
        assert!(from_value(&value, "mark:1:2").is_some(), "the same version is taken");
        if let Value::Object(fields) = &mut value {
            for (name, field) in fields.iter_mut() {
                if name == "fassung" {
                    *field = Value::int(CACHE_VERSION - 1);
                }
            }
        }
        assert!(from_value(&value, "mark:1:2").is_none(), "an older version counts for nothing");
    }

    #[test]
    fn a_missing_archive_gives_an_empty_profile() {
        let home = std::env::temp_dir().join(format!("versekit-controlprofile-{}", versekit_core::testdir::run_tag()));
        // A game folder of its own without an archive: the test must not find the installation of this computer.
        let game = home.join("LIVE");
        std::fs::create_dir_all(&game).expect("folder");
        std::fs::write(game.join("Game.log"), "").expect("log");
        let (text, game) = (home.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
        let vars = [
            ("VERSEKIT_HOME", text.as_str()),
            ("HOME", text.as_str()),
            (versekit_core::paths::ENV_INSTALL_DIR, game.as_str()),
        ];
        let paths = Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &text));
        assert!(profile(&paths).is_empty());
        let _ = std::fs::remove_dir_all(home);
    }
}
