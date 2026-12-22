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

//! The enemies the game data expect for a contract: the ships its spawn descriptions name as hostile, by section and
//! wave, each place with the mark the data give it (a ship model, else a combat class, else nothing).
//!
//! [`Enemies`] is what one contract states; [`summarize`] joins the contracts of one title into an [`Entry`] and
//! [`table`] into the part `gegner` of `auftragsruf.json`, which only the contract finder reads (nothing of it reaches
//! the game's text file). The numbers are those of the game data (`concurrentAmount`); how many ships the game really
//! spawns may differ.

use crate::injection::reputation::key;
use crate::jsonio::{Map, Value};

/// The field of `auftragsruf.json` that holds the enemies of every title, by title key.
pub const TABLE_FIELD: &str = "gegner";

/// The endings of a model tag or a ship id that name a variant the player does not tell apart.
const VARIANT_ENDINGS: [&str; 2] = ["_GS", "_Base"];

/// `name` without the endings of [`VARIANT_ENDINGS`] (in any letter case).
pub fn without_variant(mut name: &str) -> &str {
    while let Some(cut) = VARIANT_ENDINGS.iter().find_map(|ending| {
        let at = name.len().checked_sub(ending.len()).filter(|&at| at > 0)?;
        name.get(at..).filter(|end| end.eq_ignore_ascii_case(ending)).map(|_| at)
    }) {
        name = &name[..cut];
    }
    name
}

/// How a model is looked up among the ship names: lower case without underscores (`HullA` and `Hull_A` are one).
pub fn model_key(tail: &str) -> String {
    tail.chars().filter(|&c| c != '_').flat_map(char::to_lowercase).collect()
}

/// How a model reads that no ship of the data names: without a maker's code in front (four capital letters) and
/// without the variant ending, underscores as spaces (`AEGS_Hammerhead_GS` is `Hammerhead`).
pub fn model_name(tail: &str) -> String {
    let name = match tail.split_once('_') {
        Some((code, rest)) if code.len() == 4 && code.bytes().all(|b| b.is_ascii_uppercase()) && !rest.is_empty() => {
            rest
        }
        _ => tail,
    };
    without_variant(name).replace('_', " ")
}

/// What the data say of one enemy ship: its model where one tag names it, its combat class where one tag names it,
/// and where there is neither the kind of ship a tag asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    /// The model tag of the ship (`Ship.Model.<tail>`, the tail), e.g. `Cutlass_Black`.
    pub ship: Option<String>,
    /// The combat class tag (`AI.Ship.CombatClass.<tail>`, the tail), e.g. `VeryEasy`.
    pub class: Option<String>,
    /// The kind of ship of a place without model and class, as `<sort>:<tail>` ([`SERIES`], [`ARCHETYPE`],
    /// [`SHIP_CLASS`]) or [`DISTORTION`].
    pub kind: Option<String>,
}

/// The sort of a kind that names a family of ships (`Ship.Series.<tail>`).
pub const SERIES: &str = "Series";
/// The sort of a kind that names a role and size (`Ship.Archetype.<tail>`).
pub const ARCHETYPE: &str = "Archetype";
/// The sort of a kind that names a class of ships (`AI.ShipClass.<tail>`).
pub const SHIP_CLASS: &str = "ShipClass";
/// The kind of a ship that is to carry distortion weapons.
pub const DISTORTION: &str = "Distortion";

impl Mark {
    /// A mark of a model and a class (either may be missing).
    pub fn new(ship: Option<&str>, class: Option<&str>) -> Mark {
        Mark { ship: ship.map(str::to_string), class: class.map(str::to_string), kind: None }
    }

    /// A mark of a kind of ship only.
    pub fn of_kind(kind: &str) -> Mark {
        Mark { kind: Some(kind.to_string()), ..Mark::default() }
    }

    fn code(&self) -> String {
        let code = format!("{}|{}", self.ship.as_deref().unwrap_or(""), self.class.as_deref().unwrap_or(""));
        match &self.kind {
            Some(kind) => format!("{code}|{kind}"),
            None => code,
        }
    }

    fn from_code(code: &str) -> Option<Mark> {
        let (ship, rest) = code.split_once('|')?;
        let (class, kind) = rest.split_once('|').unwrap_or((rest, ""));
        let some = |part: &str| if part.is_empty() { None } else { Some(part.to_string()) };
        Some(Mark { ship: some(ship), class: some(class), kind: some(kind) })
    }
}

/// One place for an enemy: the game spawns one of the `choices`, `low` to `high` ships of it at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub choices: Vec<Mark>,
    pub low: i64,
    pub high: i64,
}

/// A group of places that spawn together, by the name the data give it (empty without one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wave {
    pub name: String,
    pub slots: Vec<Slot>,
}

impl Wave {
    /// Whether the data call the group a wave (`Wave1`, `First Wave`, `EscortReinforcementsWave02`): other groups
    /// (`Targets`, `InitialEnemies`) are places that spawn together, not a wave that follows another.
    pub fn is_wave(&self) -> bool {
        self.name.to_ascii_lowercase().contains("wave")
    }
}

/// The waves the hostile ships of a contract come in, one after the other. A contract with several sections has
/// alternatives (an escort from or to a landing area): only one is played, so they are never added up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub waves: Vec<Wave>,
}

impl Section {
    /// How many enemy ships the section spawns at least and at most.
    pub fn ships(&self) -> (i64, i64) {
        let slots = self.waves.iter().flat_map(|wave| &wave.slots);
        (slots.clone().map(|slot| slot.low).sum(), slots.map(|slot| slot.high).sum())
    }
}

/// What the data state about the enemies of one contract.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Enemies {
    /// The factions the enemy ships are tagged with (`AI.Faction.<tail>`, the tail), sorted.
    pub factions: Vec<String>,
    /// The sections, each different one once.
    pub sections: Vec<Section>,
}

impl Enemies {
    /// The least and the most waves of a section.
    fn wave_span(&self) -> (i64, i64) {
        let counts = self.sections.iter().map(|section| section.waves.len() as i64);
        (counts.clone().min().unwrap_or(0), counts.max().unwrap_or(0))
    }

    /// The least and the most ships of a section.
    fn ship_span(&self) -> (i64, i64) {
        let spans: Vec<(i64, i64)> = self.sections.iter().map(Section::ships).collect();
        (spans.iter().map(|s| s.0).min().unwrap_or(0), spans.iter().map(|s| s.1).max().unwrap_or(0))
    }
}

/// What a title says of its enemies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// Every contract of the title states the same.
    Same(Enemies),
    /// The contracts of the title state different enemies: only their factions (where all agree) and the spans.
    Spread { factions: Vec<String>, waves: (i64, i64), ships: (i64, i64) },
}

/// The enemies of the contracts of one title joined: `None` where one of them has none that the data state clearly
/// (a span would claim there are none).
pub fn summarize(list: &[Option<Enemies>]) -> Option<Entry> {
    let all: Option<Vec<&Enemies>> = list.iter().map(Option::as_ref).collect();
    let all = all?;
    let first = *all.first()?;
    if all.iter().all(|enemies| *enemies == first) {
        return Some(Entry::Same(first.clone()));
    }
    let span = |spans: Vec<(i64, i64)>| {
        (spans.iter().map(|s| s.0).min().unwrap_or(0), spans.iter().map(|s| s.1).max().unwrap_or(0))
    };
    let factions =
        if all.iter().all(|enemies| enemies.factions == first.factions) { first.factions.clone() } else { Vec::new() };
    Some(Entry::Spread {
        factions,
        waves: span(all.iter().map(|e| e.wave_span()).collect()),
        ships: span(all.iter().map(|e| e.ship_span()).collect()),
    })
}

/// The table part `gegner`: for each title (by key) of `contracts` (title and the enemies of one contract), its entry;
/// a title without one stays out.
pub fn table(contracts: &[(String, Option<Enemies>)]) -> Map {
    let mut grouped: Vec<(String, Vec<Option<Enemies>>)> = Vec::new();
    for (title, enemies) in contracts {
        let title = key(title);
        if title.is_empty() {
            continue;
        }
        match grouped.iter_mut().find(|(known, _)| *known == title) {
            Some((_, list)) => list.push(enemies.clone()),
            None => grouped.push((title, vec![enemies.clone()])),
        }
    }
    grouped.into_iter().filter_map(|(title, list)| Some((title, entry_value(&summarize(&list)?)))).collect()
}

fn texts(list: &[String]) -> Value {
    Value::Array(list.iter().map(Value::str).collect())
}

fn pair(span: (i64, i64)) -> Value {
    Value::Array(vec![Value::int(span.0), Value::int(span.1)])
}

/// An entry as stored.
pub fn entry_value(entry: &Entry) -> Value {
    match entry {
        Entry::Same(enemies) => {
            let sections = enemies.sections.iter().map(|section| {
                let waves = section.waves.iter().map(|wave| {
                    let slots = wave.slots.iter().map(|slot| {
                        Value::Object(vec![
                            (
                                "von".into(),
                                Value::Array(slot.choices.iter().map(|mark| Value::Str(mark.code())).collect()),
                            ),
                            ("min".into(), Value::int(slot.low)),
                            ("max".into(), Value::int(slot.high)),
                        ])
                    });
                    Value::Object(vec![
                        ("name".into(), Value::str(&wave.name)),
                        ("plaetze".into(), Value::Array(slots.collect())),
                    ])
                });
                Value::Object(vec![("wellen".into(), Value::Array(waves.collect()))])
            });
            Value::Object(vec![
                ("fraktionen".into(), texts(&enemies.factions)),
                ("abschnitte".into(), Value::Array(sections.collect())),
            ])
        }
        Entry::Spread { factions, waves, ships } => Value::Object(vec![
            ("fraktionen".into(), texts(factions)),
            ("streut".into(), Value::Bool(true)),
            ("wellen".into(), pair(*waves)),
            ("schiffe".into(), pair(*ships)),
        ]),
    }
}

fn number(value: &Value) -> Option<i64> {
    match value {
        Value::Int(text) => text.parse().ok(),
        _ => None,
    }
}

fn list_of(value: Option<&Value>) -> &[Value] {
    match value {
        Some(Value::Array(items)) => items,
        _ => &[],
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    list_of(value).iter().filter_map(|v| v.as_str().map(str::to_string)).collect()
}

fn span_of(value: Option<&Value>) -> Option<(i64, i64)> {
    match list_of(value) {
        [low, high] => Some((number(low)?, number(high)?)),
        _ => None,
    }
}

/// An entry read back; `None` for one that does not read as such (the part is only a hint, never an error).
pub fn entry_from(value: &Value) -> Option<Entry> {
    let factions = strings(value.get("fraktionen"));
    if matches!(value.get("streut"), Some(Value::Bool(true))) {
        return Some(Entry::Spread {
            factions,
            waves: span_of(value.get("wellen"))?,
            ships: span_of(value.get("schiffe"))?,
        });
    }
    let mut sections = Vec::new();
    for section in list_of(value.get("abschnitte")) {
        let mut waves = Vec::new();
        for wave in list_of(section.get("wellen")) {
            let mut slots = Vec::new();
            for slot in list_of(wave.get("plaetze")) {
                let choices: Option<Vec<Mark>> =
                    list_of(slot.get("von")).iter().map(|c| Mark::from_code(c.as_str()?)).collect();
                let (low, high) = (number(slot.get("min")?)?, number(slot.get("max")?)?);
                slots.push(Slot { choices: choices?, low, high });
            }
            waves.push(Wave { name: wave.get("name").and_then(Value::as_str).unwrap_or("").to_string(), slots });
        }
        sections.push(Section { waves });
    }
    Some(Entry::Same(Enemies { factions, sections }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(choices: &[Mark], low: i64, high: i64) -> Slot {
        Slot { choices: choices.to_vec(), low, high }
    }

    fn enemies(counts: &[i64]) -> Enemies {
        let slots = counts.iter().map(|n| slot(&[Mark::new(None, Some("Easy"))], *n, *n)).collect();
        Enemies {
            factions: vec!["Criminal".into()],
            sections: vec![Section { waves: vec![Wave { name: "Wave1".into(), slots }] }],
        }
    }

    #[test]
    fn an_entry_that_is_stored_reads_back_the_same() {
        let one = Enemies {
            factions: vec!["Criminal".into(), "Vanduul".into()],
            sections: vec![
                Section {
                    waves: vec![
                        Wave {
                            name: "Wave 1".into(),
                            slots: vec![
                                slot(
                                    &[Mark::new(Some("Cutlass_Black"), Some("Hard")), Mark::new(None, Some("Easy"))],
                                    1,
                                    2,
                                ),
                                slot(&[Mark::default()], 3, 3),
                            ],
                        },
                        Wave { name: String::new(), slots: vec![] },
                    ],
                },
                Section { waves: vec![] },
            ],
        };
        for entry in [Entry::Same(one), Entry::Spread { factions: vec![], waves: (1, 3), ships: (4, 9) }] {
            assert_eq!(entry_from(&entry_value(&entry)), Some(entry.clone()));
        }
    }

    #[test]
    fn contracts_of_a_title_that_state_the_same_show_it_and_others_show_a_span() {
        let same = summarize(&[Some(enemies(&[2, 1])), Some(enemies(&[2, 1]))]);
        assert_eq!(same, Some(Entry::Same(enemies(&[2, 1]))));
        let spread = summarize(&[Some(enemies(&[2, 1])), Some(enemies(&[4, 3, 2]))]);
        assert_eq!(spread, Some(Entry::Spread { factions: vec!["Criminal".into()], waves: (1, 1), ships: (3, 9) }));
    }

    #[test]
    fn a_title_with_a_contract_without_clear_enemies_shows_nothing() {
        assert_eq!(summarize(&[Some(enemies(&[1])), None]), None);
        assert_eq!(summarize(&[]), None);
        let rows =
            table(&[("@T1".into(), Some(enemies(&[1]))), ("t1".into(), None), ("t2".into(), Some(enemies(&[2])))]);
        assert_eq!(rows.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["t2"]);
    }
}
