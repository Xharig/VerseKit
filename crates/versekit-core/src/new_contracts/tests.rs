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

//! Every name and number here is made up.

use super::*;
use crate::stands::{Area, Entry};

fn stand(build: &str, contracts: &[(&str, &str)], texts: &[&str]) -> Stand {
    let mut stand = Stand::new("LIVE", build, "2026-01-01", "test");
    let mut put = |area: &str, key: &str| {
        let area: &mut Area = stand.areas.entry(area.to_string()).or_default();
        area.entries.insert(key.to_string(), Entry::new());
    };
    for (area, key) in contracts {
        put(area, key);
    }
    for key in texts {
        put(TEXTS, key);
    }
    stand
}

fn set(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|k| (*k).to_string()).collect()
}

#[test]
fn a_contract_is_new_when_the_tables_and_the_texts_got_it_with_the_build() {
    let old = stand("1.0.0-live.1", &[("auftragsruf.angaben", "kept_title")], &["Kept_Title", "Quiet_Title"]);
    let new = stand(
        "1.1.0-live.2",
        &[
            ("auftragsruf.angaben", "kept_title"),
            // Its title was in the game before: only the reader is new.
            ("auftragsruf.angaben", "quiet_title"),
            // No text holds its title: it cannot be told.
            ("auftragsruf.auftraege", "mute_title"),
            ("auftragsruf.angaben", "fresh_title"),
            ("katalog.missionen", "Fresh_Title"),
            ("auftragsruf.regionen", "region_title"),
        ],
        &["Kept_Title", "Quiet_Title", "Fresh_Title", "Region_Title,P"],
    );
    assert_eq!(between(&old, &new), Some(set(&["fresh_title", "region_title"])));
}

#[test]
fn without_texts_or_contracts_before_nothing_is_said_to_be_new() {
    let new = stand("2.0.0-live.2", &[("auftragsruf.angaben", "fresh_title")], &["Fresh_Title"]);
    let untold = stand("1.0.0-live.1", &[("auftragsruf.angaben", "kept_title")], &[]);
    assert_eq!(between(&untold, &new), None);
    let empty = stand("1.0.0-live.1", &[], &["Other"]);
    assert_eq!(between(&empty, &new), None);
}

#[test]
fn a_key_counts_for_its_first_version_and_only_what_there_is_counts() {
    let history = once(History::from([
        ("4.10.0".to_string(), set(&["one_title"])),
        ("4.9.0".to_string(), set(&["one_title", "two_title"])),
        ("5.0.0".to_string(), set(&["three_title", "gone_title"])),
        ("5.1.0".to_string(), set(&["two_title"])),
    ]));
    let known = ["one_title", "two_title", "three_title"];
    assert_eq!(
        by_version(&history, known),
        [("5.0.0".to_string(), set(&["three_title"])), ("4.9.0".to_string(), set(&["one_title", "two_title"]))]
    );
}

#[test]
fn own_comparisons_of_live_add_to_the_shipped_list_and_others_do_not() {
    let home = std::env::temp_dir().join(format!("versekit-neue-auftraege-{}", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let text = home.to_string_lossy().into_owned();
    let paths = Paths::new(crate::paths::Host::new(
        crate::pypath::Flavor::native(),
        &[(crate::envvars::ENV_HOME, text.as_str())],
        &text,
    ));
    let shipped = shipped();
    let known = shipped["5.0.0"].iter().next().unwrap().clone();
    let write = |name: &str, version: &str, channel: &str, keys: &str| {
        let body = format!(r#"{{"version":"{version}","kanal":"{channel}","quelle":"eigen","{FIELD}":[{keys}]}}"#);
        std::fs::write(home.join(name), body).unwrap();
    };
    // Two builds of one version, one of them naming a shipped contract again.
    write("eigen-9.1.0-live.1.json", "9.1.0-live.1", "LIVE", r#""first_title""#);
    write("eigen-9.1.0-live.2.json", "9.1.0-live.2", "LIVE", &format!(r#""Second_Title","{known}""#));
    write("eigen-9.2.0-ptu.3.json", "9.2.0-ptu.3", "PTU", r#""test_title""#);
    write("eigen-9.3.0-eptu.4.json", "9.3.0-eptu.4", "EPTU", r#""secret_title""#);
    let all = load(&paths);
    assert_eq!(all.keys().map(String::as_str).collect::<Vec<_>>(), ["5.0.0", "9.1.0"]);
    assert_eq!(all["9.1.0"], set(&["first_title", "second_title"]));
    assert_eq!(all["5.0.0"], shipped["5.0.0"]);
    let _ = std::fs::remove_dir_all(home);
}

#[test]
fn the_shipped_list_reads_and_names_live_versions_only() {
    let history = shipped();
    assert_eq!(history.keys().map(String::as_str).collect::<Vec<_>>(), ["5.0.0"]);
    assert_eq!(history["5.0.0"].len(), 207);
    assert!(history["5.0.0"].iter().all(|k| *k == key(k)));
    assert!(!BUNDLED.contains("-ptu") && !BUNDLED.contains("eptu"));
}
