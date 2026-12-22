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

//! The self-test after a build of the game: what the readers made of it ([`Stand`]) against the stand before, and the
//! guards of the lists ([`crate::list_guard`]). What stands out goes to the error log and into `selbsttest.json` of
//! the data folder, from which the window shows it until the player has seen it; a build with nothing to say leaves
//! no notice.
//!
//! The readers that are no part of a stand keep files of their own; [`watch`] remembers how many entries their lists
//! had ([`WATCHED`]) and says when one comes back with far fewer.

use crate::jsonio::{self, Value};
use crate::language::{Arg, t, tf};
use crate::list_guard::{self, Triggered};
use crate::paths::Paths;
use crate::stands::{self, AREA_FORMS, Area, Leaf, Stand};

/// The file of the data folder with the findings of the last test.
pub const FILE: &str = "selbsttest.json";

/// The file with what [`watch`] remembers and found.
pub const WATCH_FILE: &str = "selbsttest-dateien.json";

/// The files of the readers outside the stands: the file, the text key of its name and its lists (`""`: the entries
/// of the file itself).
pub const WATCHED: [(&str, &str, &[&str]); 13] = [
    ("orte-namen.json", "s_stest_l_ortsnamen", &["orte"]),
    (crate::places::GAME_FILE, "s_stest_l_lagerorte", &["orte"]),
    ("waren-namen.json", "s_stest_l_warennamen", &["waren", "lagerbar"]),
    ("waren-guete.json", "s_stest_l_warenguete", &["waren"]),
    ("fundorte-spieldaten.json", "s_stest_l_fundorte", &["orte", "mischungen", "erze"]),
    ("spiel-bergbau.json", "s_stest_l_bergbau", &["koepfe", "module", "gadgets"]),
    ("signaturen-spieldaten.json", "s_stest_l_signaturen", &["steine"]),
    ("raffinerie-verfahren-spieldaten.json", "s_stest_l_verfahren", &["verfahren"]),
    ("namen-original.json", "s_stest_l_originalnamen", &[""]),
    ("orte-original.json", "s_stest_l_originalorte", &[""]),
    ("titel-original.json", "s_stest_l_originaltitel", &["titel", "woerter"]),
    ("kurzzeichen-original.json", "s_stest_l_kurzzeichen", &[""]),
    ("aktionsnamen.json", "s_stest_l_aktionen", &["etiketten", "standard", "gruppen", "karten", "halten"]),
];

/// Lists of gaps: fewer entries are good news.
const GAPS: [&str; 2] = ["katalog.namen_fehlen", "werte.failed"];

/// A list smaller than this before says nothing by shrinking.
const SMALLEST_LIST: usize = 5;
/// A field is looked at only in lists of at least this many entries.
const SMALLEST_FOR_FIELDS: usize = 10;

/// The list whose entries of clothing are not counted: the game took the changeable slots off clothing.
const PARTS_LIST: &str = "teile.teile";
/// The field of an entry of [`PARTS_LIST`] with its type.
const PART_TYPE_FIELD: &str = "typ";
/// Types starting with this are clothing.
const CLOTHING_PREFIX: &str = "Char_";

/// How many entries of `area` count for the size of the list `list`: all, but in [`PARTS_LIST`] not the clothing.
fn counted(list: &str, area: &Area) -> usize {
    if list != PARTS_LIST {
        return area.entries.len();
    }
    area.entries
        .values()
        .filter(
            |entry| !matches!(entry.get(PART_TYPE_FIELD), Some(Leaf::Text(kind)) if kind.starts_with(CLOTHING_PREFIX)),
        )
        .count()
}

/// One thing that stands out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    /// A list with nothing, or less than two thirds of the entries it had.
    Fewer { list: String, now: usize, before: usize },
    /// A field that nearly every entry had and that is now empty in many.
    Empty { list: String, field: String, filled: usize, entries: usize },
    /// More lists than before could not be read.
    Unread { count: i64 },
    /// A structure of the game data the readers need is gone.
    Gone { structure: String },
    /// A guard kept the list it had.
    Guard { list: String, now: usize, before: usize },
}

/// The name a player knows a list by, with the name of the list behind it.
fn list_name(list: &str) -> String {
    let key = match list.split('.').next().unwrap_or_default() {
        "katalog" => "s_stest_l_katalog",
        "werte" => "s_stest_l_werte",
        "schiffe" => "s_stest_l_schiffe",
        "teile" => "s_stest_l_teile",
        "auftragsruf" => "s_stest_l_auftraege",
        "rufstufen" => "s_stest_l_rufstufen",
        "wikelo" => "s_stest_l_wikelo",
        "texte" => "s_stest_l_texte",
        "technik" => "s_stest_l_technik",
        other => match WATCHED.iter().find(|(file, ..)| file.strip_suffix(".json") == Some(other)) {
            Some((_, key, _)) => key,
            None => return list.to_string(),
        },
    };
    format!("{} ({list})", t(key))
}

fn count(n: usize) -> Arg {
    Arg::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

impl Finding {
    /// Which list and why, in the language of the program.
    pub fn text(&self) -> String {
        match self {
            Finding::Fewer { list, now, before } => tf(
                "s_stest_weniger",
                &[("name", Arg::Text(list_name(list))), ("neu", count(*now)), ("alt", count(*before))],
            ),
            Finding::Empty { list, field, filled, entries } => tf(
                "s_stest_leer",
                &[
                    ("name", Arg::Text(list_name(list))),
                    ("feld", Arg::Text(field.clone())),
                    ("gefuellt", count(*filled)),
                    ("alle", count(*entries)),
                ],
            ),
            Finding::Unread { count } => tf("s_stest_ungelesen", &[("zahl", Arg::Int(*count))]),
            Finding::Gone { structure } => tf("s_stest_struktur", &[("name", Arg::Text(structure.clone()))]),
            Finding::Guard { list, now, before } => tf(
                "s_stest_waechter",
                &[("name", Arg::Text(list.clone())), ("neu", count(*now)), ("alt", count(*before))],
            ),
        }
    }
}

/// The top field of a path of an entry (`a.b[0]` is `a`).
fn top(path: &str) -> &str {
    path.split(['.', '[']).next().unwrap_or(path)
}

/// In how many entries of `area` the field holds something.
fn filled(area: &Area, field: &str) -> usize {
    area.entries
        .values()
        .filter(|entry| {
            entry.iter().any(|(path, leaf)| {
                top(path) == field
                    && match leaf {
                        Leaf::Null => false,
                        Leaf::Text(text) => !matches!(text.as_str(), "" | "[]" | "{}"),
                        _ => true,
                    }
            })
        })
        .count()
}

/// The fields of `area` that were filled in nine of ten entries before and now in less than two thirds of that share.
fn emptied(list: &str, before: &Area, now: &Area, found: &mut Vec<Finding>) {
    let (old, new) = (before.entries.len(), now.entries.len());
    if old < SMALLEST_FOR_FIELDS || new < SMALLEST_FOR_FIELDS {
        return;
    }
    let mut fields: Vec<&str> = before.entries.values().flat_map(|entry| entry.keys().map(|path| top(path))).collect();
    fields.sort_unstable();
    fields.dedup();
    for field in fields {
        let had = filled(before, field);
        if had * 10 < old * 9 {
            continue;
        }
        let has = filled(now, field);
        // has / new < 2/3 * had / old
        if has.saturating_mul(3).saturating_mul(old) < had.saturating_mul(2).saturating_mul(new) {
            found.push(Finding::Empty { list: list.to_string(), field: field.to_string(), filled: has, entries: new });
        }
    }
}

/// What stands out in `new` against `previous` (the stand of the build before, `None` for the first one), with the
/// guards that refused a list.
pub fn check(previous: Option<&Stand>, new: &Stand, guards: &[Triggered]) -> Vec<Finding> {
    let mut found = Vec::new();
    if let Some(previous) = previous {
        let failed = |stand: &Stand| stand.probe.get(stands::PROBE_FAILED).copied().unwrap_or_default();
        if failed(new) > failed(previous) {
            found.push(Finding::Unread { count: failed(new) });
        }
        for (list, before) in previous.areas.iter().filter(|(list, _)| !GAPS.contains(&list.as_str())) {
            let now = new.areas.get(list);
            let entries = now.map_or(0, |area| counted(list, area));
            if list == AREA_FORMS {
                for structure in before.entries.keys() {
                    if now.is_some_and(|area| !area.entries.contains_key(structure)) {
                        found.push(Finding::Gone { structure: structure.clone() });
                    }
                }
                continue;
            }
            let old = counted(list, before);
            if old >= SMALLEST_LIST && list_guard::too_few(entries, old) {
                found.push(Finding::Fewer { list: list.clone(), now: entries, before: old });
            } else if let Some(now) = now
                // The kept caches hold what scmdb filled in: their fields say nothing about a reading of the archive.
                && previous.reader != stands::READER_CACHES
            {
                emptied(list, before, now, &mut found);
            }
        }
    }
    for guard in guards {
        let finding = Finding::Guard { list: guard.name.clone(), now: guard.new, before: guard.before };
        if !found.contains(&finding) {
            found.push(finding);
        }
    }
    found
}

/// The findings of the last test that the player has not seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub build: String,
    /// One line per finding, in the language the program had at the test.
    pub lines: Vec<String>,
}

fn write(paths: &Paths, build: &str, lines: &[String], seen: bool) {
    let data = Value::Object(vec![
        ("build".into(), Value::str(build)),
        ("zeilen".into(), Value::Array(lines.iter().map(Value::str).collect())),
        ("gesehen".into(), Value::Bool(seen)),
        ("programm".into(), Value::str(crate::edition::VERSION)),
    ]);
    let file = paths.app_file(FILE);
    if let Err(error) = jsonio::write_text_atomic(&file, &jsonio::dumps(&data, Some(1), false), jsonio::Newline::Keep) {
        crate::errors::record("selftest.save", &error);
    }
}

fn stored(paths: &Paths) -> Option<(Report, bool)> {
    let data = jsonio::read_json(&paths.app_file(FILE)).ok()?;
    let build = data.get("build")?.as_str()?.to_string();
    let Some(Value::Array(lines)) = data.get("zeilen") else { return None };
    let lines = lines.iter().filter_map(|line| line.as_str().map(str::to_string)).collect();
    Some((Report { build, lines }, matches!(data.get("gesehen"), Some(Value::Bool(true)))))
}

/// Was the stored test made by this version of the program?
fn stored_by_this_program(paths: &Paths) -> bool {
    jsonio::read_json(&paths.app_file(FILE))
        .ok()
        .and_then(|data| data.get("programm").and_then(Value::as_str).map(|v| v == crate::edition::VERSION))
        .unwrap_or(false)
}

/// The notice to show: the findings of the last test and of the watched files, as far as there are some that were
/// not seen. The build is empty where only watched files stand out.
pub fn notice(paths: &Paths) -> Option<Report> {
    // ⚠ A finding was worked out by the counting of the program that made it. After an update it is not shown any
    // more (it may be one the new counting does not make, like the clothing in the parts list): the next stand is
    // tested again. A finding stored without the version of the program is one of an older one.
    let mut report = stored(paths)
        .filter(|(_, seen)| !seen)
        .filter(|_| stored_by_this_program(paths))
        .map_or_else(|| Report { build: String::new(), lines: Vec::new() }, |(report, _)| report);
    let watched = remembered(paths);
    if !watched.seen {
        report.lines.extend(watched.lines);
    }
    Some(report).filter(|report| !report.lines.is_empty())
}

/// The player has seen the notice.
pub fn seen(paths: &Paths) {
    if let Some((report, _)) = stored(paths) {
        write(paths, &report.build, &report.lines, true);
    }
    let mut watched = remembered(paths);
    if !watched.lines.is_empty() {
        watched.seen = true;
        watched.write(paths);
    }
}

/// The entries of each list of a file.
type Counts = Vec<(String, usize)>;

/// What [`WATCH_FILE`] holds.
#[derive(Default)]
struct Watched {
    /// Per file: its stamp when it was counted last and the entries of its lists.
    files: Vec<(String, String, Counts)>,
    lines: Vec<String>,
    seen: bool,
}

fn remembered(paths: &Paths) -> Watched {
    let Ok(data) = jsonio::read_json(&paths.app_file(WATCH_FILE)) else { return Watched::default() };
    let number = |value: &Value| match value {
        Value::Int(text) => text.parse::<usize>().ok(),
        _ => None,
    };
    let files = data.get("dateien").and_then(Value::as_object).map_or_else(Vec::new, |files| {
        files
            .iter()
            .map(|(file, entry)| {
                let stamp = entry.get("stempel").and_then(Value::as_str).unwrap_or_default().to_string();
                let lists = entry.get("listen").and_then(Value::as_object).map_or_else(Vec::new, |lists| {
                    lists.iter().filter_map(|(name, count)| Some((name.clone(), number(count)?))).collect()
                });
                (file.clone(), stamp, lists)
            })
            .collect()
    });
    let lines = match data.get("zeilen") {
        Some(Value::Array(lines)) => lines.iter().filter_map(|line| line.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    };
    Watched { files, lines, seen: matches!(data.get("gesehen"), Some(Value::Bool(true))) }
}

impl Watched {
    fn write(&self, paths: &Paths) {
        let files = self
            .files
            .iter()
            .map(|(file, stamp, lists)| {
                let lists = lists.iter().map(|(name, n)| (name.clone(), Value::int(*n as i64))).collect();
                let entry = vec![("stempel".into(), Value::str(stamp)), ("listen".into(), Value::Object(lists))];
                (file.clone(), Value::Object(entry))
            })
            .collect();
        let data = Value::Object(vec![
            ("dateien".into(), Value::Object(files)),
            ("zeilen".into(), Value::Array(self.lines.iter().map(Value::str).collect())),
            ("gesehen".into(), Value::Bool(self.seen)),
        ]);
        let file = paths.app_file(WATCH_FILE);
        if let Err(error) =
            jsonio::write_text_atomic(&file, &jsonio::dumps(&data, Some(1), false), jsonio::Newline::Keep)
        {
            crate::errors::record("selftest.save", &error);
        }
    }
}

/// Size and time of writing of a file, as text; `None` where there is none.
fn stamp_of(file: &str) -> Option<String> {
    let meta = std::fs::metadata(file).ok()?;
    let written = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(format!("{}-{}", meta.len(), written.as_nanos()))
}

/// Counts the lists of every file of [`WATCHED`] that was written since it was counted last. A list with far fewer
/// entries than remembered is said (error log and notice) and its old count stays; a file that is not there or cannot
/// be read changes nothing. What was found.
pub fn watch(paths: &Paths) -> Vec<Finding> {
    let mut watched = remembered(paths);
    let (mut found, mut changed) = (Vec::new(), false);
    for (file, _, lists) in WATCHED {
        let path = paths.app_file(file);
        let Some(stamp) = stamp_of(&path) else { continue };
        let at = watched.files.iter().position(|(name, ..)| name == file);
        if at.is_some_and(|at| watched.files[at].1 == stamp) {
            continue;
        }
        let Ok(data) = jsonio::read_json(&path) else { continue };
        let mut counts = at.map(|at| watched.files[at].2.clone()).unwrap_or_default();
        for list in lists {
            let value = if list.is_empty() { Some(&data) } else { data.get(list) };
            let now = match value {
                Some(Value::Object(map)) => map.len(),
                Some(Value::Array(items)) => items.len(),
                _ => 0,
            };
            match counts.iter_mut().find(|(name, _)| name == list) {
                Some((_, before)) if *before >= SMALLEST_LIST && list_guard::too_few(now, *before) => {
                    let name = file.strip_suffix(".json").unwrap_or(file);
                    let list = if list.is_empty() { name.to_string() } else { format!("{name}.{list}") };
                    found.push(Finding::Fewer { list, now, before: *before });
                }
                Some((_, before)) => *before = now,
                None => counts.push((list.to_string(), now)),
            }
        }
        match at {
            Some(at) => watched.files[at] = (file.to_string(), stamp, counts),
            None => watched.files.push((file.to_string(), stamp, counts)),
        }
        changed = true;
    }
    if !found.is_empty() {
        watched.lines = found.iter().map(Finding::text).collect();
        watched.seen = false;
        for line in &watched.lines {
            crate::errors::record("selftest", line);
        }
    }
    if changed {
        watched.write(paths);
    }
    found
}

/// Tests `new` ([`check`]), writes each finding to the error log and keeps them as the notice; without findings an
/// older notice goes.
pub fn run(paths: &Paths, previous: Option<&Stand>, new: &Stand, guards: &[Triggered]) -> Vec<Finding> {
    let found = check(previous, new, guards);
    let lines: Vec<String> = found.iter().map(Finding::text).collect();
    for line in &lines {
        crate::errors::record("selftest", &format!("{}: {line}", new.build));
    }
    if !lines.is_empty() || stored(paths).is_some() {
        write(paths, &new.build, &lines, false);
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A stand with one list of `entries` entries; the first `named` of them have a name.
    fn stand(build: &str, entries: usize, named: usize) -> Stand {
        let mut stand = Stand::new("LIVE", build, "2026-12-16", "archiv-4");
        let list = (0..entries)
            .map(|i| {
                let name = if i < named { format!("ship {i}") } else { String::new() };
                (format!("k{i}"), BTreeMap::from([("name".to_string(), Leaf::Text(name))]))
            })
            .collect();
        stand.areas.insert("schiffe.ships".into(), Area { entries: list });
        stand
    }

    #[test]
    fn a_list_that_shrinks_or_loses_a_field_stands_out_and_nothing_else_does() {
        let before = stand("1", 30, 30);
        let fewer = |now| Finding::Fewer { list: "schiffe.ships".into(), now, before: 30 };
        assert_eq!(check(Some(&before), &stand("2", 30, 30), &[]), []);
        assert_eq!(check(Some(&before), &stand("2", 28, 27), &[]), [], "a patch may take a few");
        assert_eq!(check(Some(&before), &stand("2", 19, 19), &[]), [fewer(19)]);
        assert_eq!(
            check(Some(&before), &stand("2", 30, 12), &[]),
            [Finding::Empty { list: "schiffe.ships".into(), field: "name".into(), filled: 12, entries: 30 }]
        );
        let mut gone = stand("2", 30, 30);
        gone.areas.clear();
        gone.probe.insert(stands::PROBE_FAILED.into(), 1);
        assert_eq!(check(Some(&before), &gone, &[]), [Finding::Unread { count: 1 }, fewer(0)]);
        assert_eq!(check(None, &stand("2", 1, 0), &[]), [], "the first stand has nothing to compare with");
        // A list of gaps that shrinks is good news.
        let mut gaps = stand("1", 30, 30);
        let list = gaps.areas.remove("schiffe.ships").unwrap();
        gaps.areas.insert("katalog.namen_fehlen".into(), list);
        assert_eq!(check(Some(&gaps), &stand("2", 30, 30), &[]), []);
        let guard = Triggered { label: "values.item_traits".into(), name: "item traits".into(), new: 0, before: 9 };
        assert_eq!(
            check(None, &stand("2", 30, 30), &[guard]),
            [Finding::Guard { list: "item traits".into(), now: 0, before: 9 }]
        );
    }

    /// A stand with a parts list of `ship_parts` ship parts and `clothing` pieces of clothing.
    fn parts_stand(build: &str, ship_parts: usize, clothing: usize) -> Stand {
        let mut stand = Stand::new("LIVE", build, "2026-12-16", "archiv-4");
        let entry = |kind: String| BTreeMap::from([(PART_TYPE_FIELD.to_string(), Leaf::Text(kind))]);
        let mut list = BTreeMap::new();
        for i in 0..ship_parts {
            list.insert(format!("p{i}"), entry("Cooler".into()));
        }
        for i in 0..clothing {
            list.insert(format!("c{i}"), entry("Char_Clothing_Torso_1".into()));
        }
        stand.areas.insert(PARTS_LIST.into(), Area { entries: list });
        stand
    }

    #[test]
    fn clothing_leaving_the_parts_list_says_nothing_but_lost_ship_parts_do() {
        let before = parts_stand("1", 2000, 1500);
        assert_eq!(check(Some(&before), &parts_stand("2", 2000, 0), &[]), []);
        assert_eq!(
            check(Some(&before), &parts_stand("2", 1000, 1500), &[]),
            [Finding::Fewer { list: PARTS_LIST.into(), now: 1000, before: 2000 }],
            "the numbers leave the clothing out"
        );
    }

    /// The thresholds on real stands: `VERSEKIT_SELFTEST_DATA` names a copy of a data folder with stands. Each stand
    /// against the one before of its channel must say nothing; with the largest list halved it must name that list.
    /// Prints numbers only.
    #[test]
    #[ignore = "needs a copy of a real data folder"]
    fn real_stands_say_nothing_and_a_halved_list_stands_out() {
        use crate::paths::Host;
        use crate::pypath::Flavor;
        let root = std::env::var("VERSEKIT_SELFTEST_DATA").expect("VERSEKIT_SELFTEST_DATA");
        let paths = Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, root.as_str())], &root));
        // By channel, the newest first.
        let infos = stands::list(&paths);
        let (mut pairs, mut wrong) = (0, Vec::new());
        for pair in infos.windows(2).filter(|pair| pair[0].channel == pair[1].channel) {
            let load = |i: usize| stands::load(&paths, &pair[i].channel, &pair[i].build).expect("a stand");
            let (before, now) = (load(1), load(0));
            pairs += 1;
            let found = check(Some(&before), &now, &[]);
            let entries: usize = now.areas.values().map(|a| a.entries.len()).sum();
            println!(
                "{} {} -> {}: {} lists, {entries} entries, {} findings",
                now.channel,
                before.build,
                now.build,
                now.areas.len(),
                found.len()
            );
            wrong.extend(found);
            // Each list halved on its own.
            let (mut caught, mut small, mut missed) = (0, Vec::new(), Vec::new());
            let lists =
                now.areas.iter().filter(|(name, _)| name.as_str() != AREA_FORMS && !GAPS.contains(&name.as_str()));
            for (name, area) in lists {
                let half = area.entries.len() / 2;
                if before.areas.get(name).is_none_or(|a| a.entries.len() < SMALLEST_LIST) {
                    small.push(format!("{name} ({})", area.entries.len()));
                    continue;
                }
                let mut halved = now.clone();
                halved.areas.get_mut(name).unwrap().entries = area.entries.clone().into_iter().take(half).collect();
                let found = check(Some(&before), &halved, &[]);
                if found.iter().any(|f| matches!(f, Finding::Fewer { list, .. } if list == name)) {
                    caught += 1;
                    println!("  halved {name}: {} -> {half}: said", area.entries.len());
                } else {
                    missed.push(name.clone());
                }
            }
            println!("  {caught} halved lists said, too small to say: {small:?}, missed: {missed:?}");
            assert!(missed.is_empty());
        }
        assert!(pairs > 0, "no two stands of one channel");
        assert_eq!(wrong, [], "no finding between real stands");
    }

    fn folder_paths(root: &str) -> Paths {
        use crate::paths::Host;
        use crate::pypath::Flavor;
        Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, root)], root))
    }

    /// A finding of the test of an older version is not shown after the update, one of this version is.
    #[test]
    fn a_stored_finding_of_an_older_version_is_not_shown_after_the_update() {
        let dir = std::env::temp_dir().join(format!("versekit-selbsttest-version-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let paths = folder_paths(&dir.to_string_lossy());
        let lines = vec!["Schiffsteile (teile.teile): nur 2594 statt 3951 Einträge.".to_string()];
        write(&paths, "5.0.0-live.1", &lines, false);
        let report = notice(&paths).expect("a finding of this version");
        assert_eq!(report.lines, lines);
        // The same file as an older version wrote it: no version, and another version.
        let file = paths.app_file(FILE);
        let text = std::fs::read_to_string(&file).unwrap();
        let version = crate::edition::VERSION;
        std::fs::write(&file, text.replace(version, "5.11.0")).unwrap();
        assert_eq!(notice(&paths), None, "written by another version");
        std::fs::write(&file, text.replace(&format!("\"programm\": \"{version}\""), "\"x\": 1")).unwrap();
        assert_eq!(notice(&paths), None, "written before the version was kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_watched_file_with_far_fewer_entries_stands_out_once() {
        let dir = std::env::temp_dir().join(format!("versekit-selbsttest-dateien-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let paths = folder_paths(&dir.to_string_lossy());
        let write = |places: usize| {
            let entries: Vec<String> = (0..places).map(|i| format!("\"o{i}\": \"Ort {i}\"")).collect();
            std::fs::write(paths.app_file("orte-namen.json"), format!("{{\"orte\": {{{}}}}}", entries.join(", ")))
                .unwrap();
        };
        write(30);
        assert_eq!(watch(&paths), [], "the first look only remembers");
        write(28);
        assert_eq!(watch(&paths), []);
        write(9);
        let fewer = Finding::Fewer { list: "orte-namen.orte".into(), now: 9, before: 28 };
        assert_eq!(watch(&paths), [fewer]);
        assert_eq!(watch(&paths), [], "the same file is not counted again");
        let report = notice(&paths).expect("a notice");
        assert!(report.lines[0].contains("orte-namen.orte"), "{:?}", report.lines);
        seen(&paths);
        assert_eq!(notice(&paths), None);
        write(27);
        assert_eq!(watch(&paths), [], "back to a full list");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The watched files of a real data folder (`VERSEKIT_SELFTEST_INTERN` names a copy of its files, which this test
    /// writes into): two looks say nothing, each list halved is said. Prints numbers only.
    #[test]
    #[ignore = "needs a copy of a real data folder"]
    fn real_watched_files_say_nothing_and_halved_lists_stand_out() {
        let root = std::env::var("VERSEKIT_SELFTEST_INTERN").expect("VERSEKIT_SELFTEST_INTERN");
        let paths = folder_paths(&root);
        let _ = std::fs::remove_file(paths.app_file(WATCH_FILE));
        assert_eq!(watch(&paths), []);
        assert_eq!(watch(&paths), []);
        let counted = remembered(&paths);
        assert_eq!(counted.files.len(), WATCHED.len(), "every watched file is there");
        for (file, _, lists) in &counted.files {
            println!("{file}: {lists:?}");
        }
        for (file, _, lists) in WATCHED {
            let path = paths.app_file(file);
            let original = std::fs::read(&path).unwrap();
            for list in lists {
                let mut data = jsonio::read_json(&path).unwrap();
                let target = match (&mut data, list.is_empty()) {
                    (value, true) => value,
                    (Value::Object(map), false) => &mut map.iter_mut().find(|(k, _)| k == list).unwrap().1,
                    _ => panic!("{file}"),
                };
                let before = match target {
                    Value::Object(map) => {
                        let n = map.len();
                        map.truncate(n / 2);
                        n
                    }
                    Value::Array(items) => {
                        let n = items.len();
                        items.truncate(n / 2);
                        n
                    }
                    _ => 0,
                };
                std::fs::write(&path, jsonio::dumps(&data, None, false)).unwrap();
                let found = watch(&paths);
                println!("  halved {file} {list}: {before} -> {}: {}", before / 2, found.len());
                assert_eq!(found.len(), usize::from(before >= SMALLEST_LIST), "{file} {list}");
                std::fs::write(&path, &original).unwrap();
                assert_eq!(watch(&paths), [], "{file} whole again");
            }
        }
    }

    #[test]
    fn the_notice_stands_until_it_is_seen_and_goes_with_a_good_build() {
        use crate::paths::Host;
        use crate::pypath::Flavor;
        let dir = std::env::temp_dir().join(format!("versekit-selbsttest-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, root.as_str())], &root));
        let before = stand("1", 30, 30);

        run(&paths, Some(&before), &stand("2", 30, 30), &[]);
        assert_eq!(notice(&paths), None);
        assert!(!std::path::Path::new(&paths.app_file(FILE)).exists(), "nothing to say, nothing written");

        run(&paths, Some(&before), &stand("3", 3, 3), &[]);
        let report = notice(&paths).expect("a notice");
        assert_eq!(report.build, "3");
        assert_eq!(report.lines.len(), 1);
        let line = &report.lines[0];
        assert!(line.contains("schiffe.ships") && line.contains('3') && line.contains("30"), "{line}");
        seen(&paths);
        assert_eq!(notice(&paths), None);

        run(&paths, Some(&before), &stand("4", 3, 3), &[]);
        assert!(notice(&paths).is_some(), "a new test, a new notice");
        run(&paths, Some(&before), &stand("5", 30, 30), &[]);
        assert_eq!(notice(&paths), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
