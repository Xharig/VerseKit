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

//! The line "Gegner: …" of a contract of the finder and the tooltip behind it: the enemies the game data expect, by
//! strength or ship, as the data state them. A model no ship of the data names reads as its cleaned tag, a place
//! with a class only as the class and a place with neither as an enemy of unknown kind.

use std::collections::HashMap;

use versekit_core::contract_enemies::{
    DISTORTION, Enemies, Entry, Mark, Section, Slot, Wave, model_key, model_name, without_variant,
};
use versekit_core::language::{Arg, t, tf};

/// More groups than this and the line gives only the counts; the groups stand in the tooltip.
const FULL_UP_TO: usize = 4;

/// The line and the tooltip of the enemies of a contract.
pub struct EnemyText {
    pub line: String,
    pub tip: String,
}

/// The combat classes of the data in the order of their strength and the text key of each.
const CLASSES: [(&str, &str); 7] = [
    ("VeryEasy", "s_af_stufe_sehr_leicht"),
    ("Easy", "s_af_stufe_leicht"),
    ("Medium", "s_af_stufe_mittel"),
    ("Hard", "s_af_stufe_schwer"),
    ("VeryHard", "s_af_stufe_sehr_schwer"),
    ("Super", "s_af_stufe_super"),
    ("EndGame", "s_af_stufe_endstufe"),
];

/// The roles and classes of ships of the data and the text key of each, the singular's with `_eins`.
const TYPES: [(&str, &str); 12] = [
    ("Archetype:Snub_Fighter", "s_af_typ_beiboot"),
    ("Archetype:Light_Fighter", "s_af_typ_leichte_jaeger"),
    ("Archetype:Medium_Fighter", "s_af_typ_mittlere_jaeger"),
    ("Archetype:Heavy_Fighter", "s_af_typ_schwere_jaeger"),
    ("Archetype:Light_Interceptor", "s_af_typ_leichte_abfangjaeger"),
    ("Archetype:Medium_Interceptor", "s_af_typ_mittlere_abfangjaeger"),
    ("Archetype:Heavy_Interceptor", "s_af_typ_schwere_abfangjaeger"),
    ("Archetype:Medium_Fighter_Bomber", "s_af_typ_jagdbomber"),
    ("Archetype:Gun_Boat", "s_af_typ_kanonenboote"),
    ("ShipClass:Fighter", "s_af_typ_jaeger"),
    ("ShipClass:Gunship", "s_af_typ_gunships"),
    (DISTORTION, "s_af_typ_distortion"),
];

/// Where the roles and classes stand in the list: after the strengths, before the ships.
const FIRST_TYPE: usize = 60;

/// The factions of the data and the text key of each.
const FACTIONS: [(&str, &str); 11] = [
    ("Criminal", "s_af_fraktion_kriminelle"),
    ("Civilians", "s_af_fraktion_zivilisten"),
    ("Vanduul", "s_af_fraktion_vanduul"),
    ("XenoThreat", "s_af_fraktion_xenothreat"),
    ("Ninetails", "s_af_fraktion_ninetails"),
    ("PrivateSecurity", "s_af_fraktion_sicherheit"),
    ("UEE_Navy", "s_af_fraktion_marine"),
    ("Advocacy", "s_af_fraktion_advocacy"),
    ("PeopleAlliance", "s_af_fraktion_volksallianz"),
    ("FrontierFighters", "s_af_fraktion_frontier"),
    ("ShatteredBlade", "s_af_fraktion_shattered"),
];

fn faction_name(tail: &str) -> String {
    match FACTIONS.iter().find(|(known, _)| *known == tail) {
        Some((_, key)) => t(key),
        None => tail.replace('_', " "),
    }
}

/// Where the places without ship and class stand in the list.
const UNKNOWN: usize = 200;

/// The ship of a model: the one of the data that answers to it, else how the model reads ([`model_name`]).
fn ship_name(tail: &str, ships: &HashMap<String, String>) -> String {
    let found = ships.get(&model_key(tail)).or_else(|| ships.get(&model_key(without_variant(tail))));
    found.cloned().unwrap_or_else(|| model_name(tail))
}

/// How a kind of ship is called: a family by its name, a role or class by its text, another one by its tag.
fn kind_label(kind: &str) -> (usize, String) {
    if let Some(at) = TYPES.iter().position(|(known, _)| *known == kind) {
        return (FIRST_TYPE + at, t(TYPES[at].1));
    }
    let (_, tail) = kind.split_once(':').unwrap_or(("", kind));
    (100, model_name(tail))
}

/// How a mark is called and where it stands in the list: classes by strength, then roles, then ships, then "unknown".
fn label(mark: &Mark, ships: &HashMap<String, String>) -> (usize, String) {
    if let Some(tail) = &mark.ship {
        return (100, ship_name(tail, ships));
    }
    if let Some(class) = &mark.class {
        return match CLASSES.iter().position(|(known, _)| known == class) {
            Some(at) => (at, t(CLASSES[at].1)),
            None => (50, class.replace('_', " ")),
        };
    }
    match &mark.kind {
        Some(kind) => kind_label(kind),
        None => (UNKNOWN, t("s_af_stufe_unbekannt")),
    }
}

/// `3` or `1–2`.
fn span(low: i64, high: i64) -> String {
    if low == high { low.to_string() } else { format!("{low}–{high}") }
}

/// What the places of `slots` are, counted: `4 sehr leicht, 3 leicht, 1 Gladius oder Hornet`. Places with a choice are
/// counted by the choice they offer, never added to a ship of it.
fn tally(slots: &[&Slot], ships: &HashMap<String, String>) -> String {
    let mut found: Vec<((usize, String), i64, i64)> = Vec::new();
    for slot in slots {
        let mut names: Vec<(usize, String)> = slot.choices.iter().map(|mark| label(mark, ships)).collect();
        let mut seen = Vec::new();
        names.retain(|name| {
            let new = !seen.contains(&name.1);
            seen.push(name.1.clone());
            new
        });
        let key = match names.as_slice() {
            [one] => one.clone(),
            many => (
                1000,
                many.iter()
                    .map(|name| name.1.as_str())
                    .collect::<Vec<_>>()
                    .join(&format!(" {} ", t("s_af_gegner_oder"))),
            ),
        };
        match found.iter_mut().find(|(known, _, _)| *known == key) {
            Some(entry) => (entry.1, entry.2) = (entry.1 + slot.low, entry.2 + slot.high),
            None => found.push((key, slot.low, slot.high)),
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
        .into_iter()
        .map(|((rank, name), low, high)| {
            let name = match (low, high) {
                (1, 1) if rank == UNKNOWN => t("s_af_stufe_unbekannt_eins"),
                (1, 1) => TYPES.get(rank.wrapping_sub(FIRST_TYPE)).map_or(name, |(_, key)| t(&format!("{key}_eins"))),
                _ => name,
            };
            format!("{} {name}", span(low, high))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn waves_of(section: &Section) -> Vec<&Wave> {
    section.waves.iter().collect()
}

fn slots_of<'a>(waves: &[&'a Wave]) -> Vec<&'a Slot> {
    waves.iter().flat_map(|wave| &wave.slots).collect()
}

fn count_text(key_one: &str, key_many: &str, low: i64, high: i64) -> String {
    let key = if low == high && low == 1 { key_one } else { key_many };
    tf(key, &[("n", Arg::Text(span(low, high)))])
}

fn join(parts: Vec<String>) -> String {
    parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

fn factions_text(factions: &[String]) -> String {
    factions.iter().map(|tail| faction_name(tail)).collect::<Vec<_>>().join(" / ")
}

fn line_of(text: &str) -> String {
    tf("s_af_gegner", &[("text", Arg::Text(text.to_string()))])
}

/// The groups of a section as the tooltip names them, each with what it holds.
fn group_lines(section: &Section, ships: &HashMap<String, String>) -> Vec<String> {
    section
        .waves
        .iter()
        .enumerate()
        .map(|(at, wave)| {
            let name = if wave.name.is_empty() {
                tf("s_af_gegner_gruppe", &[("n", Arg::Int(at as i64 + 1))])
            } else {
                wave.name.clone()
            };
            format!("{name}: {}", tally(&wave.slots.iter().collect::<Vec<_>>(), ships))
        })
        .collect()
}

fn same(enemies: &Enemies, ships: &HashMap<String, String>) -> (String, Vec<String>) {
    let factions = factions_text(&enemies.factions);
    if let [section] = enemies.sections.as_slice() {
        let waves = waves_of(section);
        let wave_count = waves.iter().filter(|wave| wave.is_wave()).count() as i64;
        let waves_text = if wave_count > 1 {
            count_text("s_af_gegner_welle", "s_af_gegner_wellen", wave_count, wave_count)
        } else {
            String::new()
        };
        let head = join(vec![factions, waves_text]);
        let body = if section.waves.len() > FULL_UP_TO {
            let (low, high) = section.ships();
            let counts = tf("s_af_gegner_schiffe", &[("n", Arg::Text(span(low, high)))]);
            return (line_of(&join(vec![head, counts])), group_lines(section, ships));
        } else {
            tally(&slots_of(&waves), ships)
        };
        let text = if head.is_empty() { body } else { format!("{head}: {body}") };
        return (line_of(&text), group_lines(section, ships));
    }
    let low = enemies.sections.iter().map(|section| section.ships().0).min().unwrap_or(0);
    let high = enemies.sections.iter().map(|section| section.ships().1).max().unwrap_or(0);
    let counts = tf("s_af_gegner_schiffe", &[("n", Arg::Text(span(low, high)))]);
    let text = tf("s_af_gegner_abschnitt", &[("text", Arg::Text(join(vec![factions, counts])))]);
    let tip = enemies
        .sections
        .iter()
        .enumerate()
        .flat_map(|(at, section)| {
            std::iter::once(tf("s_af_gegner_abschnitt_n", &[("n", Arg::Int(at as i64 + 1))]))
                .chain(group_lines(section, ships).into_iter().map(|line| format!("  {line}")))
        })
        .collect();
    (line_of(&text), tip)
}

/// The line and the tooltip for `entry`; `ships` names the models (by the tail of their tag in lower case).
pub fn text(entry: &Entry, ships: &HashMap<String, String>) -> EnemyText {
    let (line, groups) = match entry {
        Entry::Same(enemies) => same(enemies, ships),
        Entry::Spread { factions, waves, ships: counts } => {
            let waves_text = if waves.1 > 1 {
                count_text("s_af_gegner_welle", "s_af_gegner_wellen", waves.0, waves.1)
            } else {
                String::new()
            };
            let counts = tf("s_af_gegner_schiffe", &[("n", Arg::Text(span(counts.0, counts.1)))]);
            let text = join(vec![factions_text(factions), waves_text, counts]);
            (line_of(&tf("s_af_gegner_variante", &[("text", Arg::Text(text))])), Vec::new())
        }
    };
    let mut tip = vec![t("s_af_gegner_tipp")];
    tip.extend(groups);
    EnemyText { line, tip: tip.join("\n") }
}

#[cfg(test)]
mod tests {
    use versekit_core::language::{Choice, set_thread_language};

    use super::*;

    fn slot(marks: &[Mark], low: i64, high: i64) -> Slot {
        Slot { choices: marks.to_vec(), low, high }
    }

    fn class(tail: &str) -> Mark {
        Mark::new(None, Some(tail))
    }

    fn wave(name: &str, slots: Vec<Slot>) -> Wave {
        Wave { name: name.into(), slots }
    }

    fn one(waves: Vec<Wave>) -> Entry {
        Entry::Same(Enemies { factions: vec!["Criminal".into()], sections: vec![Section { waves }] })
    }

    fn ships() -> HashMap<String, String> {
        [("gladius", "Gladius"), ("hornet_f7c", "F7C Hornet Mk I")]
            .into_iter()
            .map(|(tail, name)| (model_key(tail), name.to_string()))
            .collect()
    }

    fn line(entry: &Entry) -> String {
        text(entry, &ships()).line
    }

    #[test]
    fn three_waves_read_with_their_strengths_counted_in_both_languages() {
        let entry = one(vec![
            wave("Wave1", vec![slot(&[class("VeryEasy")], 2, 2), slot(&[class("Easy")], 1, 1)]),
            wave("Wave2", vec![slot(&[class("VeryEasy")], 2, 2), slot(&[class("Medium")], 1, 1)]),
            wave("Wave3", vec![slot(&[class("Easy")], 2, 2)]),
        ]);
        set_thread_language(Choice::De);
        assert_eq!(line(&entry), "Gegner: Kriminelle, 3 Wellen: 4 sehr leicht, 3 leicht, 1 mittel");
        set_thread_language(Choice::En);
        assert_eq!(line(&entry), "Enemies: Criminals, 3 waves: 4 very easy, 3 easy, 1 medium");
        set_thread_language(Choice::De);
        let tip = text(&entry, &ships()).tip;
        assert!(tip.contains("Wave1: 2 sehr leicht, 1 leicht") && tip.contains("kann im Spiel abweichen"), "{tip}");
        set_thread_language(Choice::Auto);
    }

    #[test]
    fn a_model_reads_as_its_ship_or_its_cleaned_tag_and_a_place_without_either_as_unknown() {
        let entry = one(vec![wave(
            "",
            vec![
                slot(&[Mark::new(Some("Gladius_Base"), Some("Hard"))], 1, 1),
                slot(&[Mark::new(Some("AEGS_Hammerhead_GS"), Some("Easy"))], 1, 1),
                slot(&[Mark::new(Some("Constellation_Andromeda"), None)], 2, 2),
                slot(&[class("Super")], 1, 1),
                slot(&[Mark::default()], 3, 3),
            ],
        )]);
        set_thread_language(Choice::De);
        assert_eq!(
            line(&entry),
            "Gegner: Kriminelle: 1 extrem schwer, 2 Constellation Andromeda, 1 Gladius, 1 Hammerhead, \
             3 Gegner (Art unbekannt)"
        );
        set_thread_language(Choice::En);
        assert!(line(&entry).ends_with("3 enemies (type unknown)"), "{}", line(&entry));
        let single = one(vec![wave("", vec![slot(&[Mark::default()], 1, 1)])]);
        assert_eq!(line(&single), "Enemies: Criminals: 1 enemy (type unknown)");
        set_thread_language(Choice::Auto);
    }

    #[test]
    fn a_kind_of_ship_reads_as_its_family_or_its_role_in_both_languages() {
        let entry = one(vec![wave(
            "",
            vec![
                slot(&[Mark::of_kind("Series:Gladius")], 2, 2),
                slot(&[Mark::of_kind("Archetype:Heavy_Fighter")], 5, 5),
                slot(&[Mark::of_kind("Archetype:Light_Fighter")], 1, 1),
                slot(&[Mark::of_kind("Distortion")], 2, 2),
            ],
        )]);
        set_thread_language(Choice::De);
        assert_eq!(
            line(&entry),
            "Gegner: Kriminelle: 1 leichter Jäger, 5 schwere Jäger, 2 Schiffe mit Distortion-Waffen, 2 Gladius"
        );
        set_thread_language(Choice::En);
        assert_eq!(
            line(&entry),
            "Enemies: Criminals: 1 light fighter, 5 heavy fighters, 2 ships with distortion weapons, 2 Gladius"
        );
        set_thread_language(Choice::Auto);
    }

    #[test]
    fn alternatives_read_as_or_and_are_not_added_to_the_ships_they_offer() {
        let entry = one(vec![wave(
            "Wave1",
            vec![
                slot(&[Mark::new(Some("Gladius"), None), Mark::new(Some("Hornet_F7C"), None)], 1, 2),
                slot(&[Mark::new(Some("Gladius"), None)], 1, 1),
            ],
        )]);
        set_thread_language(Choice::De);
        assert_eq!(line(&entry), "Gegner: Kriminelle: 1 Gladius, 1–2 Gladius oder F7C Hornet Mk I");
        set_thread_language(Choice::En);
        assert!(line(&entry).ends_with("1 Gladius, 1–2 Gladius or F7C Hornet Mk I"), "{}", line(&entry));
        set_thread_language(Choice::Auto);
    }

    #[test]
    fn groups_that_are_no_waves_are_not_counted_as_waves_and_many_groups_give_the_short_line() {
        let places = vec![slot(&[class("Hard")], 2, 2)];
        let targets = one(vec![wave("Targets", places.clone()), wave("Defenders", places.clone())]);
        set_thread_language(Choice::De);
        assert_eq!(line(&targets), "Gegner: Kriminelle: 4 schwer");
        let many = one((1..=5).map(|n| wave(&format!("Wave {n}"), places.clone())).collect());
        assert_eq!(line(&many), "Gegner: Kriminelle, 5 Wellen, 10 Schiffe");
        assert_eq!(text(&many, &ships()).tip.lines().count(), 6, "the note and the five waves");
        set_thread_language(Choice::Auto);
    }

    #[test]
    fn contracts_that_differ_give_spans_and_sections_are_not_added() {
        set_thread_language(Choice::De);
        let spread = Entry::Spread { factions: vec!["Criminal".into()], waves: (1, 3), ships: (4, 9) };
        assert_eq!(line(&spread), "Gegner: Kriminelle, 1–3 Wellen, 4–9 Schiffe (je nach Variante)");
        let places = |n: i64| vec![wave("Wave1", vec![slot(&[class("Easy")], n, n)])];
        let two = Entry::Same(Enemies {
            factions: vec!["Criminal".into()],
            sections: vec![Section { waves: places(2) }, Section { waves: places(5) }],
        });
        assert_eq!(line(&two), "Gegner: Kriminelle, 2–5 Schiffe (je nach Abschnitt)");
        set_thread_language(Choice::Auto);
    }
}
