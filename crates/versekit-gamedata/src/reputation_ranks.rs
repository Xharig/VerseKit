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

//! From which reputation a rank begins, read from the reputation scopes and standings of the p4kx catalog
//! (`reputationScopes`, `reputationStandings`): text key of the rank's name → `minReputation`, for
//! `versekit_core::injection::ranks`.
//!
//! A scope counts whole or not at all: every standing of it that has a name with an English text, ordered by
//! threshold, and no two with the same threshold. Standings that are on no scale do not count.
//!
//! The menu shows one text for every rank of one name. Where the scales give a name one threshold, it is that one.
//! Where they give several, only the scales the contracts use count ([`crate::contract_reputation::used_scales`]):
//! one threshold among them stands alone, one of the contractors' scale and another of their guild's stand both, and
//! anything else gives no number.

use std::collections::{BTreeSet, HashMap};

use serde::Deserialize;
use versekit_core::injection::ranks::Threshold;

/// The record path part that selects the reputation scopes, standings and contexts.
pub(crate) const REPUTATION_RECORDS: &str = "libs/foundry/records/reputation/";

/// `versekit_core::injection::ranks::refresh` with the archive `versekit_core::paths` finds: read only when the
/// stored thresholds do not fit `game_version`, and not while the game runs (the old ones stay until the next
/// time); a failed reading goes to the error log and keeps the old ones.
pub fn refresh(paths: &versekit_core::paths::Paths, game_version: &str) -> usize {
    // The thresholds are read from the archive of the channel followed now and kept with it.
    let paths = &paths.holding_channel();
    versekit_core::injection::ranks::refresh(paths, game_version, &|| {
        if !versekit_core::archive_lock::may_read(paths) {
            return None;
        }
        let file = paths.archive_file()?;
        let read = crate::GameData::open_file(&file).and_then(|game| game.rank_thresholds(&game.contract_catalog()?));
        read.inspect_err(|error| versekit_core::errors::record("rank_thresholds.archive", error)).ok()
    })
}

/// The names of the scales of the contractors and of their guild (`scopeName`), which show the same rank names.
const FACTION_SCALE: &str = "FactionReputation";
const GUILD_SCALE: &str = "Guild";

/// The threshold one scale gives a rank name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place<'a> {
    /// The record id of the scale, in lower case.
    pub scale: &'a str,
    /// The `scopeName` of the scale.
    pub name: &'a str,
    pub value: i64,
    /// Whether the scale counts whole.
    pub counted: bool,
}

/// Why a rank name gets no number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Without {
    /// Only scales that do not count whole have the name.
    Uncounted,
    /// The scales give several thresholds and no contract uses one of those that count.
    Unused,
    /// The used scales give several thresholds that are not one of the contractors and one of their guild.
    Disputed,
}

/// The one threshold of a name from the scales that have it (`places`); `used` are the ids of the scales the
/// contracts use.
///
/// # Errors
///
/// The reason why the name gets no number.
pub fn decide(places: &[Place<'_>], used: &BTreeSet<String>) -> Result<Threshold, Without> {
    if !places.iter().any(|place| place.counted) {
        return Err(Without::Uncounted);
    }
    let values = |places: &[&Place<'_>]| places.iter().map(|place| place.value).collect::<BTreeSet<i64>>();
    let single = |values: BTreeSet<i64>| values.first().copied().filter(|_| values.len() == 1);
    if let Some(value) = single(values(&places.iter().collect::<Vec<_>>())) {
        return Ok(Threshold::One(value));
    }
    let of_used: Vec<&Place<'_>> = places.iter().filter(|place| used.contains(place.scale)).collect();
    if !of_used.iter().any(|place| place.counted) {
        return Err(Without::Unused);
    }
    if let Some(value) = single(values(&of_used)) {
        return Ok(Threshold::One(value));
    }
    let on = |name: &str| single(values(&of_used.iter().copied().filter(|p| p.name == name).collect::<Vec<_>>()));
    match (on(FACTION_SCALE), on(GUILD_SCALE)) {
        (Some(faction), Some(guild)) if of_used.iter().all(|p| p.name == FACTION_SCALE || p.name == GUILD_SCALE) => {
            Ok(Threshold::FactionGuild(faction, guild))
        }
        _ => Err(Without::Disputed),
    }
}

/// One rank of one scale that has a name with an English text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rank {
    pub key: String,
    pub english: String,
    /// The record id of the scale, in lower case.
    pub scale: String,
    /// The `scopeName` of the scale.
    pub scale_name: String,
    /// The record name of the scale.
    pub scale_record: String,
    pub value: i64,
    pub counted: bool,
}

/// The ranks of all scales, in the order of the scales and their thresholds.
///
/// # Errors
///
/// When the bytes are no catalog JSON.
pub fn ranks(catalog: &[u8]) -> Result<Vec<Rank>, serde_json::Error> {
    let catalog: RawCatalog = serde_json::from_slice(catalog)?;
    let standings: HashMap<String, &RawStanding> =
        catalog.reputation_standings.iter().map(|standing| (standing.guid.to_ascii_lowercase(), standing)).collect();
    let mut ranks = Vec::new();
    for scope in &catalog.reputation_scopes {
        let mut named: Vec<(&RawText, String, i64)> = scope
            .standing_guids
            .iter()
            .filter_map(|guid| standings.get(&guid.to_ascii_lowercase()))
            .filter_map(|standing| {
                let text = standing.display_name.as_ref()?;
                Some((text, key_of(text)?, standing.min_reputation?))
            })
            .collect();
        named.sort_by_key(|(_, _, value)| *value);
        let counted = !named.windows(2).any(|pair| pair[1].2 == pair[0].2);
        ranks.extend(named.into_iter().map(|(text, key, value)| Rank {
            key,
            english: text.en.clone().unwrap_or_default(),
            scale: scope.guid.to_ascii_lowercase(),
            scale_name: scope.scope_name.clone().unwrap_or_default(),
            scale_record: scope.class_name.clone().unwrap_or_default(),
            value,
            counted,
        }));
    }
    Ok(ranks)
}

/// The places of the name of `key` in `ranks`.
pub fn places<'a>(ranks: &'a [Rank], key: &str) -> Vec<Place<'a>> {
    ranks
        .iter()
        .filter(|rank| rank.key.eq_ignore_ascii_case(key))
        .map(|rank| Place { scale: &rank.scale, name: &rank.scale_name, value: rank.value, counted: rank.counted })
        .collect()
}

/// Text key (without `@`) → threshold, in the order of the scopes and their standings; `used` are the ids (lower
/// case) of the scales the contracts use.
///
/// # Errors
///
/// When the bytes are no catalog JSON.
pub fn thresholds(catalog: &[u8], used: &BTreeSet<String>) -> Result<Vec<(String, Threshold)>, serde_json::Error> {
    let ranks = ranks(catalog)?;
    let mut found: Vec<(String, Threshold)> = Vec::new();
    for rank in ranks.iter().filter(|rank| rank.counted) {
        if found.iter().any(|(known, _)| known.eq_ignore_ascii_case(&rank.key)) {
            continue;
        }
        if let Ok(threshold) = decide(&places(&ranks, &rank.key), used) {
            found.push((rank.key.clone(), threshold));
        }
    }
    Ok(found)
}

/// The text key of a game text that has an English text, without the leading `@`.
fn key_of(text: &RawText) -> Option<String> {
    text.en.as_deref().filter(|en| !en.trim().is_empty())?;
    let key = text.key.as_deref()?.trim_start_matches('@');
    (!key.is_empty()).then(|| key.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    #[serde(default)]
    reputation_scopes: Vec<RawScope>,
    #[serde(default)]
    reputation_standings: Vec<RawStanding>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawScope {
    #[serde(default)]
    guid: String,
    #[serde(default)]
    scope_name: Option<String>,
    #[serde(default)]
    class_name: Option<String>,
    #[serde(default)]
    standing_guids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawStanding {
    guid: String,
    display_name: Option<RawText>,
    min_reputation: Option<i64>,
}

#[derive(Deserialize)]
struct RawText {
    key: Option<String>,
    en: Option<String>,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use versekit_core::injection::ranks::Threshold;

    use super::thresholds;

    fn standing(guid: &str, key: &str, en: Option<&str>, min: i64) -> String {
        let en = en.map_or_else(|| "null".to_string(), |en| format!("\"{en}\""));
        format!(
            r#"{{"guid": "{guid}", "displayName": {{"key": "@{key}", "en": {en}, "de": null}}, "minReputation": {min}}}"#
        )
    }

    /// The scales `(id, scopeName, standings)`.
    fn catalog(scopes: &[(&str, &str, &[&str])], standings: &[String]) -> Vec<u8> {
        let scopes: Vec<String> = scopes
            .iter()
            .map(|(id, name, guids)| {
                format!(
                    r#"{{"guid": "{id}", "scopeName": "{name}", "standingGuids": [{}]}}"#,
                    guids.iter().map(|g| format!("\"{g}\"")).collect::<Vec<_>>().join(",")
                )
            })
            .collect();
        format!(r#"{{"reputationScopes": [{}], "reputationStandings": [{}]}}"#, scopes.join(","), standings.join(","))
            .into_bytes()
    }

    fn used(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| (*id).to_string()).collect()
    }

    fn one(key: &str, value: i64) -> (String, Threshold) {
        (key.to_string(), Threshold::One(value))
    }

    #[test]
    fn a_scope_counts_whole_and_rising_and_a_disputed_key_is_left_out() {
        let standings = [
            standing("a0", "Barter_Rank0", Some("Nothing"), 0),
            standing("a1", "Barter_Rank1", Some("Armour"), 340),
            // A placeholder without English text does not count.
            standing("a2", "Barter_Placeholder", None, 50),
            standing("b0", "Tech_Rank0", Some("Rookie"), 0),
            standing("b1", "Tech_Rank1", Some("Pro"), 0),
            standing("c0", "Shared_Rank1", Some("Member"), 800),
            standing("d0", "shared_rank1", Some("Member"), 900),
            standing("e0", "Same_Rank1", Some("Same"), 5),
        ];
        // Scope a is stored from the top down, as Wikelo's is.
        let table = thresholds(
            &catalog(
                &[
                    ("a", "Barter", &["a1", "a2", "missing", "a0"]),
                    ("b", "Tech", &["b0", "b1"]),
                    ("c", "Shared", &["c0", "e0"]),
                    ("d", "Other", &["d0"]),
                    ("e", "Same", &["e0"]),
                ],
                &standings,
            ),
            &used(&[]),
        )
        .unwrap();
        assert_eq!(table, [one("Barter_Rank0", 0), one("Barter_Rank1", 340), one("Same_Rank1", 5)]);
    }

    #[test]
    fn a_scope_with_two_equal_thresholds_gives_nothing() {
        let standings = [standing("a0", "R0", Some("x"), 10), standing("a1", "R1", Some("y"), 10)];
        assert!(thresholds(&catalog(&[("a", "A", &["a0", "a1"])], &standings), &used(&["a"])).unwrap().is_empty());
    }

    /// The contractors' scale and their guild's share their rank names; a standing on no scale has no say.
    #[test]
    fn a_shared_name_counts_only_the_used_scales() {
        let standings = [
            standing("f1", "Contractor_Rank1", Some("Jr. Contractor"), 350),
            standing("f2", "Contractor_Rank6", Some("Elite Contractor"), 21_150),
            standing("g1", "Contractor_Rank1", Some("Jr. Contractor"), 650),
            standing("off", "Contractor_Rank6", Some("Elite Contractor"), 18_461),
            standing("h1", "Gun_Rank1", Some("Rank I"), 1),
            standing("m1", "Gun_Rank1", Some("Rank I"), 5),
            standing("t1", "Gun_Rank1", Some("Rank I"), 9),
        ];
        let data = catalog(
            &[
                ("faction", "FactionReputation", &["f1", "f2"]),
                ("guild", "Guild", &["g1"]),
                ("hunters", "Headhunters", &["h1"]),
                ("muscle", "HiredMuscle", &["m1"]),
                ("theft", "Theft", &["t1"]),
            ],
            &standings,
        );
        let table = |scales: &[&str]| thresholds(&data, &used(scales)).unwrap();
        let elite = one("Contractor_Rank6", 21_150);
        assert_eq!(
            table(&["faction", "guild", "hunters"]),
            [("Contractor_Rank1".to_string(), Threshold::FactionGuild(350, 650)), elite.clone(), one("Gun_Rank1", 1)]
        );
        assert_eq!(table(&["guild"]), [one("Contractor_Rank1", 650), elite.clone()]);
        let alone = std::slice::from_ref(&elite);
        assert_eq!(table(&[]), alone, "without a used scale nothing is told of a shared name");
        assert_eq!(table(&["hunters", "muscle"]), alone, "two used scales of other kinds give no number");
        assert_eq!(table(&["faction", "guild", "hunters", "muscle"]).len(), 2);
    }
}
