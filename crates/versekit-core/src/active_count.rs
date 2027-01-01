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

//! How many installations are active, per version and day: once per UTC day the program fetches the small file
//! [`FILE_NAME`] of the release of **its own** version from GitHub, without signing in, and GitHub counts the
//! fetches. Nothing goes to an own server and nothing is sent along but the usual name `VerseKit/<version>`.
//!
//! Everybody counts, also who said no to the usage report ([`crate::usage`]); that answer is neither read nor
//! changed here. Only published builds fetch ([`OFFICIAL`]); `VERSEKIT_NO_NET`, a test version (`-dev`) and a
//! copy of the data (the test mode) fetch nothing. The day is kept only after a fetch that worked, and after a
//! failed one the next try waits [`RETRY_AFTER`], also across starts. The time of the try is kept in the settings
//! under the write lock the processes share, so two of them never fetch for the same day.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::jsonio::{self, Value};
use crate::net::Net;
use crate::paths::Paths;
use crate::{testmode, updater, usage};

/// The file of a release that is fetched; the release workflow attaches it.
pub const FILE_NAME: &str = "aktiv.json";
/// The UTC day already counted, `YYYY-MM-DD`.
pub const COUNTED_SETTING: &str = "aktiv_gezaehlt";
/// The second (since 1970) of a try that has not worked (yet); empty after one that did.
pub const TRIED_SETTING: &str = "aktiv_versucht";
/// The pause after a try that did not work, and between two looks of the background.
pub const RETRY_AFTER: Duration = Duration::from_secs(3600);
/// Whether this build is a published one: only the release workflow sets `VERSEKIT_RELEASE` while it builds. A
/// build of one's own or a test build has no file at GitHub and would not be an installation to count.
pub const OFFICIAL: bool = matches!(option_env!("VERSEKIT_RELEASE"), Some(mark) if matches!(mark.as_bytes(), b"1"));

/// Where the file of `version` lies.
pub fn url(version: &str) -> String {
    format!("https://github.com/{}/releases/download/v{version}/{FILE_NAME}", updater::REPO)
}

/// Whether this run is counted at all.
pub fn applies(paths: &Paths, version: &str, official: bool) -> bool {
    official && usage::version_ok(version) && !usage::no_net(&paths.host) && !testmode::on_copy(paths)
}

/// What a look did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    /// Not counted at all ([`applies`]).
    Off,
    /// Counted today already.
    Already,
    /// The last try is too recent, here or in another process.
    Waiting,
    Done,
    Failed,
}

/// Fetches the file when today has not been counted yet. `clock` is read under the write lock, so that the times
/// two processes keep are in the order they asked.
pub fn count(net: &dyn Net, paths: &Paths, version: &str, official: bool, clock: &dyn Fn() -> SystemTime) -> Counted {
    if !applies(paths, version, official) {
        return Counted::Off;
    }
    let day = {
        let _saves = jsonio::lock_saves();
        let now = clock();
        let day = usage::today_utc(now);
        if paths.setting(COUNTED_SETTING).as_deref() == Some(day.as_str()) {
            return Counted::Already;
        }
        let second = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let tried = paths.setting(TRIED_SETTING).and_then(|text| text.parse::<u64>().ok());
        // The difference in both directions: a clock set back by more than the pause does not stop the counting.
        if tried.is_some_and(|tried| second.abs_diff(tried) < RETRY_AFTER.as_secs()) {
            return Counted::Waiting;
        }
        // Without the mark nothing is fetched: it is what keeps the next start and the other processes away.
        if !paths.set_setting(TRIED_SETTING, Value::str(second.to_string())) {
            return Counted::Failed;
        }
        day
    };
    if net.get(&url(version)).is_err() {
        return Counted::Failed;
    }
    let _saves = jsonio::lock_saves();
    if paths.set_setting(COUNTED_SETTING, Value::str(day)) {
        paths.set_setting(TRIED_SETTING, Value::str(""));
    }
    Counted::Done
}

/// Counts in the background: at once, then every [`RETRY_AFTER`], so a program that runs past midnight counts the
/// new day too. Nothing starts where nothing would be counted.
pub fn spawn(paths: Paths, version: &str) {
    if !applies(&paths, version, OFFICIAL) {
        return;
    }
    let version = version.to_string();
    let _ = std::thread::Builder::new().name("aktiv".into()).spawn(move || {
        let net = crate::net::Web::new(&format!("VerseKit/{version}"), Duration::from_secs(20), 4096);
        loop {
            count(&net, &paths, &version, OFFICIAL, &SystemTime::now);
            std::thread::sleep(RETRY_AFTER);
        }
    });
}

#[cfg(test)]
mod tests;
