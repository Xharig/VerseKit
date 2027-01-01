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

//! The check of the values-only slot visit ([`crate::query_generation`]). Once per state of the archive the same
//! owners are visited again with the dependency assessment of p4kx and compared: which owners the checked visit
//! calls incomplete although the values-only visit reported nothing about them, and whose port trees differ. The
//! outcome is kept in [`FILE`]; the archive is read without a key.

use std::collections::HashMap;
use std::path::Path;

use p4kx_export::catalog_queries::CatalogRecordSelection;
use p4kx_export::catalog_queries::equipment::LoadoutOwnerSelection;
use serde_json::Value;
use versekit_core::jsonio::{self, Newline, Value as Json};

use crate::catalog_v3::{self, Failure};
use crate::quality_goods::{Keep, archive_stamp};
use crate::query_generation::{loadout_pool, loadout_window, visit_values};
use crate::{Error, GameData};

/// The file of the outcome in the data folder.
pub const FILE: &str = "p4kx-pruefung.json";
/// The version of the layout of [`FILE`].
const FORMAT: i64 = 1;
/// How the archive is read: without a key.
const ACCESS: &str = "ohne_schluessel";
/// How many owners [`FILE`] names at most.
const EXAMPLES: usize = 20;
/// The key of [`FILE`] that counts the failed checks of a state of the archive; a checked state has none.
const FAILURES: &str = "fehlschlaege";
/// How often the check of one state of the archive is tried.
const ATTEMPTS: i64 = 3;

/// What the values-only visit said about one owner.
struct Fast {
    /// Whether it reported a problem.
    marked: bool,
    tree: Option<Value>,
}

/// What the comparison of the two visits counted.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Owners the checked visit went through.
    pub owners: usize,
    /// Owners the values-only visit reported a problem about.
    pub marked: usize,
    /// Owners the checked visit calls incomplete.
    pub incomplete: usize,
    /// Incomplete owners the values-only visit reported nothing about.
    pub missed: usize,
    /// Owners whose port trees differ, or that only one visit gave.
    pub different: usize,
    /// The GUIDs of the first owners that differ.
    pub examples: Vec<String>,
}

impl Tally {
    /// Counts one owner of the checked visit against what the values-only visit said about it.
    fn take(&mut self, fast: Option<Fast>, guid: &str, complete: bool, tree: Option<&Value>) {
        self.owners += 1;
        let marked = fast.as_ref().is_some_and(|fast| fast.marked);
        self.marked += usize::from(marked);
        self.incomplete += usize::from(!complete);
        self.missed += usize::from(!complete && !marked);
        // Only the ports: the checked rows also say what kind of owner they are.
        let ports = |tree: Option<&Value>| tree.and_then(|tree| tree.get("ports")).map(without_empty);
        if fast.is_none_or(|fast| ports(fast.tree.as_ref()) != ports(tree)) {
            self.differs(guid.to_string());
        }
    }

    /// Counts the owners only the values-only visit gave.
    fn left_over(&mut self, left: usize) {
        self.different += left;
    }

    fn differs(&mut self, guid: String) {
        self.different += 1;
        if self.examples.len() < EXAMPLES {
            self.examples.push(guid);
        }
    }
}

/// `value` without the object entries that are `null` or an empty list: the values-only rows give an empty list
/// where the checked rows give `null`.
fn without_empty(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(_, value)| !value.is_null() && value.as_array().is_none_or(|list| !list.is_empty()))
                .map(|(key, value)| (key.clone(), without_empty(value)))
                .collect(),
        ),
        Value::Array(list) => Value::Array(list.iter().map(without_empty).collect()),
        other => other.clone(),
    }
}

/// The text of [`FILE`] for the outcome of the check of an archive with `stamp`.
fn file_text(stamp: &str, tally: &Tally) -> String {
    let count = |n: usize| Json::int(i64::try_from(n).unwrap_or(i64::MAX));
    let data = Json::Object(vec![
        ("format".into(), Json::int(FORMAT)),
        ("stand".into(), Json::str(stamp)),
        ("zugang".into(), Json::str(ACCESS)),
        ("besitzer".into(), count(tally.owners)),
        ("markiert".into(), count(tally.marked)),
        ("unvollstaendig".into(), count(tally.incomplete)),
        ("uebersehen".into(), count(tally.missed)),
        ("abweichend".into(), count(tally.different)),
        ("beispiele".into(), Json::Array(tally.examples.iter().map(Json::str).collect())),
    ]);
    jsonio::dumps(&data, None, false)
}

/// The text of [`FILE`] after the check of an archive with `stamp` failed `failures` times.
fn failure_text(stamp: &str, failures: i64) -> String {
    let data = Json::Object(vec![
        ("format".into(), Json::int(FORMAT)),
        ("stand".into(), Json::str(stamp)),
        ("zugang".into(), Json::str(ACCESS)),
        (FAILURES.into(), Json::int(failures)),
    ]);
    jsonio::dumps(&data, None, false)
}

/// What [`FILE`] says about an archive with `stamp`, read the way it is read now.
#[derive(Debug, PartialEq, Eq)]
enum Noted {
    /// Nothing about it.
    Nothing,
    /// It was checked.
    Checked,
    /// The check failed this many times.
    Failed(i64),
}

fn noted(file: &str, stamp: &str) -> Noted {
    let Ok(read) = jsonio::read_json(file) else { return Noted::Nothing };
    let ours = read.get("stand").and_then(Json::as_str) == Some(stamp)
        && read.get("zugang").and_then(Json::as_str) == Some(ACCESS)
        && read.get("format") == Some(&Json::int(FORMAT));
    match read.get(FAILURES) {
        _ if !ours => Noted::Nothing,
        None => Noted::Checked,
        Some(Json::Int(failures)) => Noted::Failed(failures.parse().unwrap_or(0)),
        Some(_) => Noted::Nothing,
    }
}

/// Runs `check` and writes `file` when it does not belong to the archive at `archive` as it is now. A check that
/// failed is noted there as well and tried [`ATTEMPTS`] times for one state of the archive. The tally is the one of a
/// check that ran and was written.
fn keep_current_with(
    archive: &Path,
    file: &str,
    check: impl FnOnce() -> Result<Tally, Error>,
) -> (Keep, Option<Tally>) {
    let Some(stamp) = archive_stamp(archive) else { return (Keep::NoArchive, None) };
    let failures = match noted(file, &stamp) {
        Noted::Checked => return (Keep::Current, None),
        Noted::Failed(failures) if failures >= ATTEMPTS => return (Keep::Current, None),
        Noted::Failed(failures) => failures,
        Noted::Nothing => 0,
    };
    let tally = match check() {
        Ok(tally) => tally,
        Err(error) => {
            // A note that cannot be written leaves the check due again.
            let _ = jsonio::write_text_atomic(file, &failure_text(&stamp, failures + 1), Newline::Keep);
            return (Keep::Failed(versekit_core::errors::chain_text(&error)), None);
        }
    };
    match jsonio::write_text_atomic(file, &file_text(&stamp, &tally), Newline::Keep) {
        Ok(()) => (Keep::Written, Some(tally)),
        Err(error) if versekit_core::writeguard::refused(&error) => (Keep::Refused, None),
        Err(error) => (Keep::Failed(versekit_core::errors::chain_text(&error)), None),
    }
}

/// Notes in the error log what a check found: port trees that differ, and incomplete owners the values-only visit
/// reported nothing about.
fn report(tally: &Tally) {
    if tally.different > 0 {
        let found = format!("{} of {} loadouts differ from the checked reading", tally.different, tally.owners);
        versekit_core::errors::record("p4kx.check", &found);
    }
    if tally.missed > 0 {
        let found = format!("{} of {} incomplete loadouts carry no mark", tally.missed, tally.incomplete);
        versekit_core::errors::record("p4kx.check", &found);
    }
}

/// Visits the slots of `game` both ways and compares them.
///
/// # Errors
///
/// [`Error::Encrypted`] for an encrypted DataForge, [`Error::Slots`] when a visit fails.
fn compare(game: &GameData) -> Result<Tally, Error> {
    let failed = |source: Failure| Error::Slots { source };
    let session = game.query_session_with(None)?;
    let parsed = session.parsed(None).map_err(|source| failed(Box::new(source)))?;
    let pool = loadout_pool()?;
    pool.install(|| {
        let mut fast = HashMap::new();
        let _visited = visit_values(&parsed, None, |owner| {
            let marked = owner.resolution_error.is_some() || owner.observed_issues.is_some_and(|issues| issues.any());
            let tree = catalog_v3::compact_loadout_of(owner.entity_guid, owner.slots);
            fast.insert(owner.record_index, Fast { marked, tree });
            Ok(())
        })?;
        let mut tally = Tally::default();
        let _visited = parsed
            .visit_loadout_owners_parallel::<Failure>(
                LoadoutOwnerSelection::Records(CatalogRecordSelection::All),
                loadout_window(),
                None,
                |owner| {
                    let tree = catalog_v3::loadout_of(owner)?;
                    tally.take(
                        fast.remove(&owner.record_index),
                        &owner.entity_guid.to_string(),
                        owner.dependencies.is_complete(),
                        tree.as_ref(),
                    );
                    Ok(())
                },
            )
            .map_err(failed)?;
        tally.left_over(fast.len());
        Ok(tally)
    })
}

/// Checks the archive of the data folder of `paths` when its state was not checked yet (after a patch, in the
/// background; it reads the whole game database) and notes what went wrong in the error log: a failed check and what
/// [`report`] names. Without a game nothing happens.
pub fn keep(paths: &versekit_core::paths::Paths) -> Option<Keep> {
    let archive = paths.archive_file()?;
    let _topic = versekit_core::archive_lock::reading_for("signatures");
    let (outcome, tally) = keep_current_with(Path::new(&archive), &paths.app_file(FILE), || {
        compare(&GameData::open_file(Path::new(&archive))?)
    });
    if let Keep::Failed(reason) = &outcome {
        versekit_core::errors::record("p4kx.check", reason);
    }
    if let Some(tally) = tally {
        report(&tally);
    }
    Some(outcome)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn fast(marked: bool, tree: &Value) -> Option<Fast> {
        Some(Fast { marked, tree: Some(tree.clone()) })
    }

    #[test]
    fn an_incomplete_owner_without_a_mark_is_missed_and_another_tree_differs() {
        let tree = json!({"ports": []});
        let mut tally = Tally::default();
        tally.take(fast(false, &tree), "same", true, Some(&json!({"entityKind": "ship", "ports": []})));
        tally.take(fast(true, &tree), "marked", false, Some(&tree));
        assert_eq!((tally.incomplete, tally.missed, tally.different), (1, 0, 0), "a marked gap is not missed");
        tally.take(fast(false, &tree), "silent", false, Some(&tree));
        tally.take(fast(false, &tree), "other", true, Some(&json!({"ports": [1]})));
        tally.take(None, "only-checked", true, Some(&tree));
        tally.left_over(2);
        assert_eq!(
            tally,
            Tally {
                owners: 5,
                marked: 1,
                incomplete: 2,
                missed: 1,
                different: 4,
                examples: vec!["other".to_string(), "only-checked".to_string()],
            }
        );
    }

    #[test]
    fn an_empty_list_and_none_are_the_same_and_a_filled_list_is_not() {
        let checked = json!({"ports": [{"name": "a", "flags": null, "ports": []}]});
        let mut tally = Tally::default();
        let empty = json!({"ports": [{"name": "a", "flags": [], "ports": [], "maxSize": null}]});
        tally.take(fast(false, &empty), "same", true, Some(&checked));
        assert_eq!(tally.different, 0);
        let filled = json!({"ports": [{"name": "a", "flags": ["x"]}]});
        tally.take(fast(false, &filled), "other", true, Some(&checked));
        assert_eq!(tally.different, 1);
    }

    #[test]
    fn what_differs_and_what_was_missed_reach_the_error_log() {
        let logged = |tally: Tally| {
            let ((), caught) = versekit_core::errors::captured(|| report(&tally));
            caught.into_iter().map(|line| line.text).collect::<Vec<_>>()
        };
        assert!(logged(Tally { owners: 9, incomplete: 2, ..Tally::default() }).is_empty());
        let missed = Tally { owners: 9, incomplete: 2, missed: 1, ..Tally::default() };
        assert_eq!(logged(missed), ["1 of 2 incomplete loadouts carry no mark"]);
        let different = Tally { owners: 9, different: 3, ..Tally::default() };
        assert_eq!(logged(different), ["3 of 9 loadouts differ from the checked reading"]);
    }

    #[test]
    fn a_check_that_fails_is_tried_a_few_times_per_state_of_the_archive() {
        let folder = std::env::temp_dir().join(format!("versekit-slot-failed-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&folder).unwrap();
        let archive = folder.join("Data.p4k");
        std::fs::write(&archive, b"one").unwrap();
        let file = folder.join(FILE).to_string_lossy().into_owned();
        let fails = || Err(Error::Slots { source: "no such record".into() });
        for attempt in 0..ATTEMPTS {
            let (outcome, _) = keep_current_with(&archive, &file, fails);
            let Keep::Failed(reason) = outcome else { panic!("attempt {attempt}: {outcome:?}") };
            assert!(reason.ends_with("no such record"), "the cause is named: {reason}");
        }
        assert_eq!(keep_current_with(&archive, &file, || panic!("tried again")).0, Keep::Current);
        // A patch changes the archive: it is checked again, and a check that succeeds is kept.
        std::fs::write(&archive, b"another").unwrap();
        assert_eq!(keep_current_with(&archive, &file, fails).1, None);
        assert_eq!(keep_current_with(&archive, &file, || Ok(Tally::default())).0, Keep::Written);
        assert_eq!(keep_current_with(&archive, &file, || panic!("checked twice")).0, Keep::Current);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_check_runs_once_per_state_of_the_archive() {
        let folder = std::env::temp_dir().join(format!("versekit-slot-check-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&folder).unwrap();
        let archive = folder.join("Data.p4k");
        std::fs::write(&archive, b"one").unwrap();
        let file = folder.join(FILE).to_string_lossy().into_owned();
        let tally = || Ok(Tally { owners: 3, ..Tally::default() });
        assert_eq!(keep_current_with(&archive, &file, tally).0, Keep::Written);
        assert_eq!(keep_current_with(&archive, &file, || panic!("checked twice")).0, Keep::Current);
        // A patch changes the archive: it is checked again.
        std::fs::write(&archive, b"another").unwrap();
        assert_eq!(keep_current_with(&archive, &file, tally).0, Keep::Written);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
