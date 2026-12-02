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

//! How full the stock at a place is, from the lines the game writes while an item is dragged in the inventory
//! (`<OnDragInventoryItemModifyTarget>`).
//!
//! ⚠ The line holds two blocks, `Source[…]` and `Target[…]`, each with `Capacity[…] UsedCapacity[…]` in
//! millionths of an SCU. Only a block of a place (`<player>:Location:<number>`) counts; the blocks of a container,
//! of the client (`ClientOnly`) and `INVALID` (capacity 0 or -1) say nothing about a place. `UsedCapacity` is the
//! whole stock of the place as the game counts it (armour and pledge items too), taken before the drag is
//! dropped, so the last line of a place is the state at the last drag, not after the last drop.
//!
//! ⚠ The capacity is never fixed in the program: it is read from every line and can change with a patch.
//! ⚠ The player number in front of `Location` is read to find the place and is never kept.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use super::Endpoint;
use super::names::Places;
use crate::jsonio::{Map, Value};
use crate::paths::Paths;

/// The words of a drag line that name the part it is worth reading.
pub(super) const MARK: &str = "<OnDragInventoryItemModifyTarget>";

/// Millionths of an SCU in one SCU: the unit of the log.
const MICRO: f64 = 1_000_000.0;

/// From this share of the capacity on a place counts as nearly full.
pub const NEARLY_FULL: f64 = 0.9;

static BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:Source|Target)\[([^\]]*)\] Capacity\[(-?\d+)\] UsedCapacity\[(-?\d+(?:\.\d+)?)\]").expect("pattern")
});

/// The stock of a place at one drag, in millionths of an SCU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fill {
    /// Seconds since 1970 (UTC), the stamp of the line.
    pub time: i64,
    /// The number of the place.
    pub place: String,
    pub capacity: i64,
    pub used: i64,
}

/// The places a drag line names with their capacity and fill; a place named at both ends is one.
pub(super) fn fills_in(line: &str, time: i64) -> Vec<Fill> {
    let mut found: Vec<Fill> = Vec::new();
    for c in BLOCK.captures_iter(line) {
        let Endpoint::Location(place) = Endpoint::parse(&c[1]) else { continue };
        let Ok(capacity) = c[2].parse::<i64>() else { continue };
        let Some(used) = c[3].parse::<f64>().ok().filter(|u| u.is_finite() && *u >= 0.0 && *u < 9.0e15) else {
            continue;
        };
        if capacity <= 0 || found.iter().any(|f| f.place == place) {
            continue;
        }
        found.push(Fill { time, place, capacity, used: used.round() as i64 });
    }
    found
}

impl Fill {
    /// The entry of the journal: `zeit`, `ort` (the number), `kapazitaet` and `belegt` in millionths of an SCU.
    pub fn to_value(&self) -> Value {
        Value::Object(vec![
            ("zeit".into(), Value::int(self.time)),
            ("ort".into(), Value::str(&self.place)),
            ("kapazitaet".into(), Value::int(self.capacity)),
            ("belegt".into(), Value::int(self.used)),
        ])
    }

    /// The fill of an entry of the journal; `None` when a field is missing or out of range.
    pub fn from_value(value: &Value) -> Option<Fill> {
        let number = |key: &str| match value.get(key)? {
            Value::Int(text) => text.parse::<i64>().ok(),
            _ => None,
        };
        let place = value.get("ort")?.as_str()?.to_string();
        let (capacity, used) = (number("kapazitaet")?, number("belegt")?);
        if place.is_empty() || capacity <= 0 || used < 0 {
            return None;
        }
        Some(Fill { time: number("zeit")?, place, capacity, used })
    }
}

/// How full a place is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Fine,
    Nearly,
    Full,
}

/// A place with what the log last said about its stock, in SCU.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceFill {
    /// The number of the place in the log.
    pub place: String,
    /// The readable name; `None` while the log has not named the place.
    pub name: Option<String>,
    /// Seconds since 1970 (UTC) of the line.
    pub time: i64,
    pub capacity: f64,
    pub used: f64,
}

impl PlaceFill {
    fn of(fill: &Fill, name: Option<String>) -> PlaceFill {
        PlaceFill {
            place: fill.place.clone(),
            name,
            time: fill.time,
            capacity: fill.capacity as f64 / MICRO,
            used: fill.used as f64 / MICRO,
        }
    }

    /// The share of the capacity that is used (1.0 is full).
    pub fn share(&self) -> f64 {
        if self.capacity > 0.0 { self.used / self.capacity } else { 0.0 }
    }

    pub fn level(&self) -> Level {
        let share = self.share();
        if share >= 1.0 {
            Level::Full
        } else if share >= NEARLY_FULL {
            Level::Nearly
        } else {
            Level::Fine
        }
    }
}

/// The newest fill of every place in the journal (`data` as [`super::load`] returns it).
pub fn latest(data: &Map) -> Vec<Fill> {
    let Some(Value::Object(sessions)) = crate::mission_log::get(data, "sitzungen") else { return Vec::new() };
    let mut newest: HashMap<String, Fill> = HashMap::new();
    for (_, entry) in sessions {
        let Some(Value::Array(items)) = entry.get("fuellstaende") else { continue };
        for fill in items.iter().filter_map(Fill::from_value) {
            match newest.get(&fill.place) {
                Some(known) if known.time >= fill.time => {}
                _ => {
                    newest.insert(fill.place.clone(), fill);
                }
            }
        }
    }
    let mut all: Vec<Fill> = newest.into_values().collect();
    all.sort_by(|a, b| a.place.cmp(&b.place));
    all
}

/// The places of the journal with their names as the stock lists them, fullest first.
pub fn places(paths: &Paths, data: &Map) -> Vec<PlaceFill> {
    places_named(&Places::load(paths), data)
}

/// [`places`] with the names of `names` already loaded.
pub fn places_named(names: &Places, data: &Map) -> Vec<PlaceFill> {
    let mut all: Vec<PlaceFill> = latest(data)
        .iter()
        .map(|fill| PlaceFill::of(fill, names.place(&fill.place).name().map(str::to_string)))
        .collect();
    all.sort_by(|a, b| b.share().total_cmp(&a.share()).then_with(|| a.place.cmp(&b.place)));
    all
}

/// The capacity the newest line of the log names, for a place the log has not named yet: the game gives every place
/// the same one.
pub fn newest_capacity(fills: &[PlaceFill]) -> Option<f64> {
    fills.iter().max_by_key(|f| f.time).map(|f| f.capacity)
}

/// The place of the list that `name` (as the stock writes a place) means: the same name without regard to case, or
/// else the only place whose name contains it or is contained in it.
pub fn find<'a>(fills: &'a [PlaceFill], name: &str) -> Option<&'a PlaceFill> {
    let wanted = crate::text::py_strip(name).to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    let named = |f: &'a PlaceFill| f.name.as_deref().map(|n| crate::text::py_strip(n).to_lowercase());
    if let Some(exact) = fills.iter().find(|f| named(f).is_some_and(|n| n == wanted)) {
        return Some(exact);
    }
    let close: Vec<&PlaceFill> = fills
        .iter()
        .filter(|f| named(f).is_some_and(|n| n.len() >= 4 && (n.contains(&wanted) || wanted.contains(&n))))
        .collect();
    match close.as_slice() {
        [one] => Some(one),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Event, FORMAT, parse_text};
    use super::*;
    use crate::jsonio::map_set;

    const PTU: &str = include_str!("../../tests/data/lager-fuellstand/ptu-ortsinventar.log");

    fn fills(text: &str) -> Vec<Fill> {
        parse_text(text, None)
            .into_iter()
            .filter_map(|e| match e {
                Event::Fill(fill) => Some(fill),
                _ => None,
            })
            .collect()
    }

    fn drag(source: &str, target: &str) -> String {
        let block = |what: &str, end: &str, capacity: &str, used: &str| {
            format!(
                "{what}[{end}] Capacity[{capacity}] UsedCapacity[{used}] MovedCapacity[0.000000] CapacityAfter[{used}] CapacityAfterPerc[0.5]"
            )
        };
        let side = |what: &str, text: &str| match text.split_once('=') {
            Some((end, numbers)) => {
                let (capacity, used) = numbers.split_once('/').expect("capacity/used");
                block(what, end, capacity, used)
            }
            None => block(what, text, "0", "0.000000"),
        };
        format!(
            "<2026-12-01T10:00:00.000Z> [Notice] <OnDragInventoryItemModifyTarget> {} | {} [Team_CoreGameplayFeatures][Inventory]\n",
            side("Source", source),
            side("Target", target)
        )
    }

    #[test]
    fn the_real_lines_of_the_ptu_give_the_newest_fill_of_every_place_and_nothing_of_a_container() {
        let found = fills(PTU);
        let list: Vec<(&str, i64, i64)> = found.iter().map(|f| (f.place.as_str(), f.capacity, f.used)).collect();
        assert_eq!(list, [("1105811199", 5_000_000_000, 423_623_361), ("3058615591", 5_000_000_000, 2_429_754_298)]);
        assert_eq!(found[0].time, crate::logtime::seconds("2026-08-07T16:58:59").expect("stamp"));
    }

    #[test]
    fn a_capacity_of_ten_thousand_scu_is_read_as_it_stands() {
        let text = drag("INVALID", "1:Location:42=10000000000/7420000000.000000");
        let found = fills(&text);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].capacity, found[0].used), (10_000_000_000, 7_420_000_000));
        let place = PlaceFill::of(&found[0], None);
        assert_eq!((place.capacity, place.used), (10_000.0, 7_420.0));
        assert_eq!(place.level(), Level::Fine);
    }

    #[test]
    fn a_place_at_both_ends_is_one_and_the_blocks_of_nowhere_and_of_containers_are_left_out() {
        let both = fills(&drag("1:Location:7=5000000000/100000000.000000", "1:Location:7=5000000000/100000000.000000"));
        assert_eq!(both.len(), 1);
        let none = [
            drag("INVALID", "INVALID"),
            drag("0:ClientOnly:1=202000/0.000000", "1:Container:9=202000/100.000000"),
            drag("1:Location:7=-1/0.000000", "INVALID"),
            drag("1:Location:7=5000000000/-5.000000", "INVALID"),
        ]
        .concat();
        assert!(fills(&none).is_empty());
    }

    #[test]
    fn the_later_line_of_a_place_replaces_the_earlier_one_and_other_places_stay() {
        let text = [
            drag("1:Location:7=5000000000/100000000.000000", "INVALID"),
            drag("1:Location:8=5000000000/200000000.000000", "INVALID"),
            drag("INVALID", "1:Location:7=5000000000/300000000.000000"),
        ]
        .concat();
        let found = fills(&text);
        let list: Vec<(&str, i64)> = found.iter().map(|f| (f.place.as_str(), f.used)).collect();
        assert_eq!(list, [("7", 300_000_000), ("8", 200_000_000)]);
    }

    #[test]
    fn nothing_that_names_the_player_goes_into_the_journal() {
        let log = format!("{PTU}{}", drag("INVALID", "424242:Location:3058615591=10000000000/7420000000.000000"));
        let entry = super::super::read_log_text(&log, None).expect("session");
        let text = crate::jsonio::dumps(&Value::Object(entry), None, false);
        assert!(!text.contains("424242"), "{text}");
        assert!(text.contains("fuellstaende") && text.contains("3058615591"));
    }

    #[test]
    fn the_journal_keeps_the_newest_fill_of_a_place_over_all_sessions() {
        let entry = |from: &str, lines: String| super::super::read_log_text(&format!("<{from}> x\n{lines}"), None);
        let old = entry("2026-12-01T09:00:00.000Z", drag("1:Location:7=5000000000/100000000.000000", "INVALID"));
        let new = entry(
            "2026-12-01T11:00:00.000Z",
            drag("INVALID", "1:Location:7=10000000000/7420000000.000000").replace("T10:00", "T11:30"),
        );
        let mut sessions: Map = Vec::new();
        for (key, entry) in [("1", old), ("2", new)] {
            map_set(&mut sessions, key, Value::Object(entry.expect("session")));
        }
        let mut data: Map = vec![("format".into(), Value::int(FORMAT))];
        map_set(&mut data, "sitzungen", Value::Object(sessions));
        let newest = latest(&data);
        assert_eq!(newest.len(), 1);
        assert_eq!((newest[0].capacity, newest[0].used), (10_000_000_000, 7_420_000_000));
    }

    #[test]
    fn a_log_read_by_the_journal_gives_the_places_with_their_names_and_the_capacity_of_the_log() {
        use crate::logsource::LogSource;
        use crate::paths::Host;
        use crate::pypath::Flavor;
        let dir = crate::testdir::Dir::new("lagerfuellstand");
        let root = dir.path().to_str().expect("path").to_string();
        let home = format!("{root}/home");
        std::fs::create_dir_all(&home).expect("folder");
        let paths = Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, home.as_str())], &root));
        std::fs::write(paths.app_file(crate::location::LEARNED_FILE), r#"{"orte": {"1105811199": "Stanton2_Orison"}}"#)
            .expect("file");
        std::fs::write(paths.app_file(crate::location::NAMES_FILE), r#"{"orte": {"stanton2_orison": "Orison"}}"#)
            .expect("file");
        let log = format!("{root}/Game.log");
        let text = format!(
            "{PTU}{}",
            drag("INVALID", "1:Location:1105811199=10000000000/7420000000.000000").replace("2026-12-01", "2026-12-02")
        );
        std::fs::write(&log, text).expect("file");
        let src = LogSource::new(&paths, LogSource::sources_of(&paths));
        assert_eq!(super::super::catch_up(&src, std::slice::from_ref(&log)), 1);
        let found = places(&paths, &super::super::load(&paths));
        let list: Vec<(Option<&str>, f64, f64)> =
            found.iter().map(|p| (p.name.as_deref(), p.capacity, p.used)).collect();
        assert_eq!(list, [(Some("Orison"), 10_000.0, 7_420.0), (None, 5_000.0, 2_429.754298)]);
        assert_eq!(found[0].level(), Level::Fine);
        assert_eq!(newest_capacity(&found), Some(10_000.0));
    }

    fn place(name: Option<&str>, capacity: f64, used: f64) -> PlaceFill {
        PlaceFill { place: "1".into(), name: name.map(str::to_string), time: 1, capacity, used }
    }

    #[test]
    fn the_levels_follow_the_share() {
        assert_eq!(place(None, 10_000.0, 8_999.0).level(), Level::Fine);
        assert_eq!(place(None, 10_000.0, 9_000.0).level(), Level::Nearly);
        assert_eq!(place(None, 10_000.0, 10_000.0).level(), Level::Full);
        assert_eq!(place(None, 10_000.0, 10_500.0).level(), Level::Full);
    }

    #[test]
    fn a_name_of_the_stock_finds_its_place_by_the_same_name_or_by_the_only_close_one() {
        let list = [place(Some("Orison"), 10_000.0, 1.0), place(Some("Port Tressler"), 10_000.0, 2.0)];
        assert_eq!(find(&list, " orison ").map(|f| f.used), Some(1.0));
        assert_eq!(find(&list, "Tressler").map(|f| f.used), Some(2.0));
        assert_eq!(find(&list, "Area18"), None);
        assert_eq!(find(&list, ""), None);
        let twins = [place(Some("Port Olisar"), 1.0, 1.0), place(Some("Olisar Gate"), 1.0, 1.0)];
        assert_eq!(find(&twins, "Olisar"), None, "two close ones are none");
    }
}
