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

use std::sync::Mutex;

use super::*;
use crate::net::{FetchError, Headers};
use crate::paths::Host;
use crate::pypath::Flavor;

/// A made-up GitHub: keeps what was asked and answers with the file or with `404`.
struct Fake {
    asked: Mutex<Vec<String>>,
    there: Mutex<bool>,
}

impl Fake {
    fn new(there: bool) -> Fake {
        Fake { asked: Mutex::new(Vec::new()), there: Mutex::new(there) }
    }

    fn asked(&self) -> usize {
        self.asked.lock().unwrap().len()
    }
}

impl Net for Fake {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        self.asked.lock().unwrap().push(url.to_string());
        if *self.there.lock().unwrap() { Ok(b"{}".to_vec()) } else { Err(FetchError::Missing) }
    }

    fn head(&self, _url: &str) -> Result<Headers, FetchError> {
        unreachable!("the count only gets")
    }
}

fn data(name: &str, vars: &[(&str, &str)]) -> (Paths, crate::testdir::Dir) {
    let dir = crate::testdir::Dir::new(&format!("aktiv-{name}"));
    let text = dir.path().to_string_lossy().into_owned();
    let mut all = vec![("HOME", text.as_str()), ("VERSEKIT_HOME", text.as_str())];
    all.extend_from_slice(vars);
    (Paths::new(Host::new(Flavor::native(), &all, &text)), dir)
}

/// 2027-01-10, `hour`:00 UTC.
fn at(day: u64, hour: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs((20_828 + day) * 86_400 + hour * 3600)
}

fn look(net: &Fake, paths: &Paths, time: SystemTime) -> Counted {
    count(net, paths, "5.15.0", true, &move || time)
}

#[test]
fn the_file_of_the_own_version_is_fetched_once_a_day() {
    let (paths, _dir) = data("einmal", &[]);
    let net = Fake::new(true);
    assert_eq!(look(&net, &paths, at(0, 8)), Counted::Done);
    assert_eq!(
        net.asked.lock().unwrap().as_slice(),
        ["https://github.com/Xharig/VerseKit/releases/download/v5.15.0/aktiv.json"]
    );
    // Later the same day, also by another process that starts on the same data.
    assert_eq!(look(&net, &paths, at(0, 9)), Counted::Already);
    let other = Paths::new(paths.host.clone());
    assert_eq!(look(&net, &other, at(0, 23)), Counted::Already);
    assert_eq!(net.asked(), 1);
    // The next day counts again, also within the hour of the last fetch.
    assert_eq!(look(&net, &paths, at(1, 0)), Counted::Done);
    assert_eq!(net.asked(), 2);
}

#[test]
fn the_next_day_is_not_held_back_by_the_fetch_that_just_worked() {
    let (paths, _dir) = data("mitternacht", &[]);
    let net = Fake::new(true);
    let before = at(1, 0) - Duration::from_secs(60);
    assert_eq!(look(&net, &paths, before), Counted::Done);
    assert_eq!(look(&net, &paths, at(1, 0) + Duration::from_secs(60)), Counted::Done);
}

#[test]
fn a_failed_fetch_keeps_no_day_and_waits_an_hour() {
    let (paths, _dir) = data("fehler", &[]);
    let net = Fake::new(false);
    assert_eq!(look(&net, &paths, at(0, 8)), Counted::Failed);
    assert_eq!(paths.setting(COUNTED_SETTING), None, "a failed fetch keeps no day");
    // Not in a loop, also not across a new start.
    for seconds in [1, 60, 3599] {
        let again = Paths::new(paths.host.clone());
        assert_eq!(look(&net, &again, at(0, 8) + Duration::from_secs(seconds)), Counted::Waiting);
    }
    assert_eq!(net.asked(), 1);
    *net.there.lock().unwrap() = true;
    assert_eq!(look(&net, &paths, at(0, 9)), Counted::Done, "an hour later the next try, the same day");
    assert_eq!(paths.setting(COUNTED_SETTING).as_deref(), Some("2027-01-10"));
}

#[test]
fn a_clock_set_back_does_not_stop_the_counting() {
    let (paths, _dir) = data("uhr", &[]);
    let net = Fake::new(false);
    assert_eq!(look(&net, &paths, at(5, 8)), Counted::Failed);
    assert_eq!(look(&net, &paths, at(0, 8)), Counted::Failed);
    assert_eq!(net.asked(), 2);
}

#[test]
fn the_answer_to_the_usage_report_changes_nothing() {
    let net = Fake::new(true);
    for (name, answer) in [("nein", Some(false)), ("ja", Some(true)), ("ungefragt", None)] {
        let (paths, _dir) = data(name, &[]);
        if let Some(agreed) = answer {
            assert!(usage::answer(&paths, agreed));
        }
        let before = (paths.settings_value(usage::SETTING), paths.settings_value(usage::ASKED_SETTING));
        assert_eq!(look(&net, &paths, at(0, 8)), Counted::Done, "{name}");
        let after = (paths.settings_value(usage::SETTING), paths.settings_value(usage::ASKED_SETTING));
        assert_eq!(after, before, "{name}: the answer is not touched");
    }
    assert_eq!(net.asked(), 3);
}

#[test]
fn no_net_a_build_of_ones_own_and_a_test_version_fetch_nothing() {
    let net = Fake::new(true);
    let (paths, _dir) = data("eigenbau", &[]);
    let clock = || at(0, 8);
    assert_eq!(count(&net, &paths, "5.15.0", false, &clock), Counted::Off, "a build of one's own");
    for version in ["5.15.0-dev", "5.15.0-beta1", ""] {
        assert_eq!(count(&net, &paths, version, true, &clock), Counted::Off, "{version}");
    }
    let (off, _off) = data("ohne-netz", &[("VERSEKIT_NO_NET", "1")]);
    assert_eq!(count(&net, &off, "5.15.0", true, &clock), Counted::Off);
    assert_eq!(net.asked(), 0);
    assert_eq!(paths.setting(TRIED_SETTING), None, "nothing written either");
    // Counter-check: a release candidate is published and counts.
    assert_eq!(count(&net, &paths, "5.15.0-rc1", true, &clock), Counted::Done);
}

#[test]
fn a_copy_of_the_data_fetches_nothing() {
    let dir = crate::testdir::Dir::new("aktiv-kopie");
    std::fs::create_dir_all(dir.path().join(crate::paths::COPY_DATA_FOLDER)).unwrap();
    let text = dir.path().to_string_lossy().into_owned();
    let paths = Paths::for_copy(Host::new(Flavor::native(), &[], &text), &text).expect("a copy");
    let net = Fake::new(true);
    assert_eq!(look(&net, &paths, at(0, 8)), Counted::Off);
    assert_eq!(net.asked(), 0);
}

#[test]
fn the_test_build_is_not_published() {
    // Through a variable: on the constant itself clippy refuses the check.
    let built = std::hint::black_box(OFFICIAL);
    assert!(!built, "only the release workflow sets VERSEKIT_RELEASE");
}
