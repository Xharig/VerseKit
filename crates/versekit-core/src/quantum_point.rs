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

//! The names of quantum targets the log names only by their number
//! (`Player has selected point 879560529052 as their destination`).
//!
//! ⚠ The same number stands with a name in other lines of the log, and only there:
//! - `Paired with NavPoint: MISSION_QT_Bounty_Beacon_879560529052[879560529052]`, the beacon of a contract,
//!   written before the target is chosen;
//! - `Harvestable Slot Host [location_… (Covalex Central K3LW79)][883735975128]`, a place with the name the game
//!   shows, written after the arrival. A host without a name in brackets is a room inside a place and names no
//!   target.
//!
//! Without such a line the number stays unknown: a guess from the position or the contract would name wrong places.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

/// The words of the lines that pair a number with a name.
pub const MARKS: [&str; 2] = ["Paired with NavPoint: ", "Harvestable Slot Host ["];

/// The key of a target whose number no line of the log names; the pages show it as an unknown place.
pub const UNKNOWN: &str = "?";

static NAVPOINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Paired with NavPoint: ([A-Za-z0-9_]+?)_(\d+)\[(\d+)\]").expect("fixed pattern"));
static HOST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Harvestable Slot Host \[[^\[\]()]*\(([^\[\]()]+)\)\]\[(\d+)\]").expect("fixed pattern")
});

/// Is `raw` a target named only by its number?
pub fn is_number(raw: &str) -> bool {
    !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit())
}

/// The number and the name a line pairs, or `None`.
pub fn name_in(line: &str) -> Option<(String, String)> {
    if let Some(c) = NAVPOINT.captures(line)
        && c[2] == c[3]
    {
        return Some((c[3].to_string(), format!("{}_{}", &c[1], &c[2])));
    }
    let c = HOST.captures(line)?;
    let name = crate::text::py_strip(&c[1]);
    (!name.is_empty()).then(|| (c[2].to_string(), name.to_string()))
}

/// The names learned from the lines of one log, by number.
#[derive(Debug, Default)]
pub struct Names {
    by_number: HashMap<String, String>,
}

impl Names {
    /// Learns the pair a line names; a line without one changes nothing.
    pub fn learn(&mut self, line: &str) {
        if let Some((number, name)) = name_in(line) {
            self.by_number.insert(number, name);
        }
    }

    /// The name of a number, as the log wrote it.
    pub fn get(&self, number: &str) -> Option<&str> {
        self.by_number.get(number).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shortened lines of the PTU 5.0 log (build 13284307); the ship and the marker numbers are left out.
    const BEACON: &str = "<2026-11-30T04:48:06.583Z> [Notice] <CObjectiveMarkerComponent::PairWithMissionNavpoint> \
        MissionObjectiveMarker_1[1] - Paired with NavPoint: MISSION_QT_Bounty_Beacon_879560529052[879560529052] \
        [Team_MissionFeatures][Missions]";
    const PLACE: &str = "<2026-11-30T04:59:03.433Z> [Notice] <InitializeSlotMetadata_Success> Harvestable Slot Host \
        [location_ht_a_logistics_m_hubremote_001 (Covalex Central K3LW79)][883735975128] has sucessfully found \
        metadata for [112] slots. [Team_CGP2][Harvestable]";
    const ROOM: &str = "<2026-11-29T16:00:00.000Z> [Notice] <InitializeSlotMetadata_Success> Harvestable Slot Host \
        [ab_pyro_int_dung_001][962000000001] has sucessfully found metadata for [3] slots.";

    #[test]
    fn a_beacon_and_a_place_with_a_shown_name_pair_their_number_with_a_name() {
        assert_eq!(name_in(BEACON), Some(("879560529052".into(), "MISSION_QT_Bounty_Beacon_879560529052".into())));
        assert_eq!(name_in(PLACE), Some(("883735975128".into(), "Covalex Central K3LW79".into())));
    }

    #[test]
    fn a_room_without_a_shown_name_and_a_beacon_of_another_number_name_nothing() {
        assert_eq!(name_in(ROOM), None);
        assert_eq!(name_in(&BEACON.replace("[879560529052]", "[1]")), None);
        assert_eq!(name_in("Player has selected point 879560529052 as their destination"), None);
    }

    #[test]
    fn the_names_of_a_log_are_kept_by_number() {
        let mut names = Names::default();
        for line in [BEACON, PLACE, ROOM] {
            names.learn(line);
        }
        assert_eq!(names.get("883735975128"), Some("Covalex Central K3LW79"));
        assert_eq!(names.get("962000000001"), None);
        assert!(is_number("879560529052") && !is_number("MISSION_QT_Kaboos_928002819102") && !is_number(""));
    }
}
