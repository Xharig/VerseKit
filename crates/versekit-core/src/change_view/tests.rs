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
use crate::language::{Choice, set_thread_language};

const TEXTS: &str = "item_name_a=Alpha Shield\nitem_name_b=Beta Shield\nitem_name_c=Gamma Shield\n\
item_name_d=Delta Shield\nitem_name_e=Epsilon Vest\nitem_name_f=Zeta Shield\nmission_one=Haul the ~mission(Item)\n\
mission_two=Haul the ~mission(Item)\nrank_low=Trainee\nrank_new=Applicant\nrank_high=Contractor\n";

fn leaf(v: &str) -> Leaf {
    v.parse::<i64>()
        .map(Leaf::Int)
        .ok()
        .or_else(|| v.parse::<f64>().map(Leaf::number).ok())
        .unwrap_or_else(|| Leaf::Text(v.to_string()))
}

type Made<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn stand(areas: &[Made]) -> Stand {
    let mut stand = Stand::new("LIVE", "1.0.0-LIVE.1", "2026-01-01", "test");
    for (area, key, fields) in areas {
        let entry = fields.iter().map(|(k, v)| (k.to_string(), leaf(v))).collect();
        stand.areas.entry(area.to_string()).or_default().entries.insert(key.to_string(), entry);
    }
    stand
}

fn view(old: &Stand, new: &Stand) -> View {
    build(old, new, &Names::parse(TEXTS))
}

fn shield<'a>(key: &'a str, name: &'a str, hp: &'a str) -> [(&'a str, &'a str); 3] {
    let _ = key;
    [("art", "schild"), ("name", name), ("w.schild_hp", hp)]
}

fn all_text(view: &View) -> String {
    format!("{view:?}")
}

fn cards(view: &View, id: SectionId) -> Vec<&Card> {
    view.section(id).map(|s| s.parts.iter().flat_map(|p| p.cards.iter()).collect()).unwrap_or_default()
}

#[test]
fn equal_changes_of_two_things_are_two_cards() {
    let old = stand(&[
        ("katalog.werte", "aa", &shield("aa", "@item_name_a", "100")),
        ("katalog.werte", "bb", &shield("bb", "@item_name_b", "100")),
    ]);
    let new = stand(&[
        ("katalog.werte", "aa", &shield("aa", "@item_name_a", "200")),
        ("katalog.werte", "bb", &shield("bb", "@item_name_b", "200")),
    ]);
    let view = view(&old, &new);
    let titles: Vec<&str> = cards(&view, SectionId::Items).iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, ["Alpha Shield", "Beta Shield"]);
    assert_eq!(view.section(SectionId::Items).unwrap().total, 2);
}

#[test]
fn a_record_that_was_there_is_not_new_and_a_new_one_is() {
    set_thread_language(Choice::De);
    let text = [("h", "1")];
    let old = stand(&[
        (AREA_IDS, "aa", &[]),
        ("texte.en", "item_name_b", &text),
        ("katalog.werte", "zz", &shield("zz", "@item_name_f", "5")),
        (AREA_IDS, "zz", &[]),
    ]);
    let new = stand(&[
        (AREA_IDS, "aa", &[]),
        ("katalog.werte", "zz", &shield("zz", "@item_name_f", "5")),
        // Its record was there, without values: now with values.
        ("katalog.werte", "aa", &shield("aa", "@item_name_a", "100")),
        // A record of its own, though the texts knew the name before: new.
        ("katalog.werte", "bb", &shield("bb", "@item_name_b", "100")),
        // A second record with a name an old one carried: neither new nor changed.
        ("katalog.werte", "yy", &shield("yy", "@item_name_f", "9")),
    ]);
    let view = view(&old, &new);
    let section = view.section(SectionId::Items).unwrap();
    assert_eq!(section.counts, "1 geändert, 1 neu");
    let lists: Vec<(&str, &[String])> =
        section.parts.iter().flat_map(|p| p.names.iter()).map(|l| (l.label.as_str(), l.names.as_slice())).collect();
    assert_eq!(
        lists,
        [
            ("Jetzt mit Schild-HP (1)", ["Alpha Shield".to_string()].as_slice()),
            ("Neu (1)", ["Beta Shield".to_string()].as_slice())
        ]
    );
}

#[test]
fn without_a_list_of_records_a_known_name_is_not_new() {
    set_thread_language(Choice::De);
    let text = [("h", "1")];
    let old = stand(&[("texte.en", "item_name_a", &text)]);
    let new = stand(&[
        ("katalog.werte", "aa", &shield("aa", "@item_name_a", "100")),
        ("katalog.werte", "cc", &shield("cc", "@item_name_c", "100")),
    ]);
    let section = view(&old, &new).section(SectionId::Items).unwrap().clone();
    assert_eq!(section.counts, "1 geändert, 1 neu");
}

#[test]
fn no_percentage_from_a_start_of_nothing_or_one() {
    set_thread_language(Choice::De);
    for (start, delta) in [("0", "+50"), ("1", "+49"), ("2", "+2.400 %")] {
        let old = stand(&[("katalog.werte", "aa", &shield("aa", "@item_name_a", start))]);
        let new = stand(&[("katalog.werte", "aa", &shield("aa", "@item_name_a", "50"))]);
        let view = view(&old, &new);
        assert_eq!(cards(&view, SectionId::Items)[0].lines[0].delta, delta, "from {start}");
    }
}

#[test]
fn a_shared_change_counts_what_it_names() {
    let keys = ["aa", "bb", "cc", "dd", "ff"];
    let names = ["@item_name_a", "@item_name_b", "@item_name_c", "@item_name_d", "@item_name_f"];
    let side = |hp: &str| {
        let mut all = stand(&[]);
        for (key, name) in keys.iter().zip(names) {
            let one = stand(&[("katalog.werte", key, &shield(key, name, hp))]);
            let area = all.areas.entry("katalog.werte".into()).or_default();
            area.entries.extend(one.areas["katalog.werte"].entries.clone());
        }
        all
    };
    let view = view(&side("100"), &side("145"));
    let section = view.section(SectionId::Items).unwrap();
    let common = &section.parts[0].common[0];
    assert!(common.head.starts_with('5'), "{}", common.head);
    assert_eq!(common.names.len(), 5);
    assert_eq!(section.total, cards(&view, SectionId::Items).len());
}

#[test]
fn an_order_changed_in_a_list_is_no_change() {
    let old = stand(&[
        ("werte.items", "p1", &[("name", "Made Up Gun")]),
        (
            "werte.recipes",
            "r1",
            &[
                ("product", "p1"),
                ("tiers[0].slots[0].options[0].material", "Iron"),
                ("tiers[0].slots[1].options[0].material", "Gold"),
            ],
        ),
        ("auftragsruf.angaben", "mission_one", &[("auftraggeber", "Made Up Co")]),
        ("katalog.missionen", "mission_one", &[("bp[0]", "Made Up Gun"), ("bp[1]", "Other Gun")]),
    ]);
    let mut new = old.clone();
    let recipe = new.areas.get_mut("werte.recipes").unwrap().entries.get_mut("r1").unwrap();
    recipe.insert("tiers[0].slots[0].options[0].material".into(), leaf("Gold"));
    recipe.insert("tiers[0].slots[1].options[0].material".into(), leaf("Iron"));
    let mission = new.areas.get_mut("katalog.missionen").unwrap().entries.get_mut("mission_one").unwrap();
    mission.insert("bp[0]".into(), leaf("Other Gun"));
    mission.insert("bp[1]".into(), leaf("Made Up Gun"));
    assert_eq!(view(&old, &new), View::default());
}

#[test]
fn a_new_name_of_the_entry_rank_is_no_change_and_a_higher_rank_is() {
    set_thread_language(Choice::De);
    let side = |rank: &str, rep: &str| {
        stand(&[(
            "auftragsruf.angaben",
            "mission_one",
            &[("rang", rank), ("rep", rep), ("auftraggeber", "Made Up Co")],
        )])
    };
    assert_eq!(view(&side("rank_low", "1"), &side("rank_new", "1")), View::default());
    let view = view(&side("rank_low", "1"), &side("rank_high", "5000"));
    let lines = &cards(&view, SectionId::Missions)[0].lines;
    assert_eq!(lines[1].new, "5.000 (Contractor)");
    assert_eq!(lines[0].old, "Trainee");
}

#[test]
fn a_reward_of_reputation_alone_is_no_change_of_a_contract() {
    let side = |ruf: &str| {
        stand(&[
            ("auftragsruf.angaben", "mission_one", &[("auftraggeber", "Made Up Co")]),
            ("auftragsruf.auftraege", "mission_one", &[("[0].was", "Standing"), ("[0].wieviel", ruf)]),
            ("katalog.missionen", "mission_one", &[("ruf", ruf)]),
        ])
    };
    assert_eq!(view(&side("100"), &side("900")), View::default());
}

#[test]
fn no_identifier_key_or_placeholder_reaches_the_page_in_either_language() {
    let id = "0123456789abcdef0123456789abcdef";
    let dashed = "01234567-89ab-cdef-0123-456789abcdef";
    let old = stand(&[
        ("katalog.werte", dashed, &shield(dashed, "@item_name_a", "100")),
        ("katalog.missionen", "mission_one", &[("fraktion", "@no_text_for_this")]),
        (AREA_IDS, id, &[]),
    ]);
    let new = stand(&[
        ("katalog.werte", dashed, &shield(dashed, "@item_name_a", "200")),
        ("katalog.missionen", "mission_one", &[("bp[0]", "@item_name_e")]),
        ("katalog.missionen", "mission_two", &[("fraktion", "@no_text_for_this")]),
        ("katalog.werte", "unnamed", &shield("unnamed", "@item_name_unknown", "3")),
        (AREA_IDS, id, &[]),
    ]);
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let mut built = view(&old, &new);
        for part in built.sections.iter_mut().flat_map(|s| s.parts.iter_mut()) {
            // The key of the "more" row is no text of the page; it has to lead to one.
            let key = std::mem::take(&mut part.more);
            assert!(key.is_empty() || crate::language::t(&key) != key, "{language:?}: {key} has no text");
        }
        let shown = all_text(&built);
        for forbidden in
            ["0123456789ab", "item_name", "item_Name", "mission_", "no_text", "w.schild", "bp[", "~mission", "s_cv_"]
        {
            assert!(!shown.contains(forbidden), "{language:?}: {forbidden} in {shown}");
        }
    }
}

#[test]
fn the_list_of_records_is_no_part_of_a_comparison() {
    let old = stand(&[(AREA_IDS, "aa", &[])]);
    let new = stand(&[(AREA_IDS, "bb", &[])]);
    let comparison = crate::stand_diff::compare(&old, &new);
    assert!(comparison.rows.is_empty() && comparison.counts.is_empty(), "{comparison:?}");
}

#[test]
fn the_areas_of_a_patch_of_erkul_go_to_their_sections() {
    for (kind, id) in [("ships", SectionId::Ships), ("groundvehicles", SectionId::Ships), ("paints", SectionId::Items)]
    {
        assert_eq!(section_of(kind), Some(id), "{kind}");
    }
    assert_eq!(section_of("aktionsnamen.aktionen"), None);
}

#[test]
fn the_counts_of_a_section_add_up() {
    let old = stand(&[("katalog.werte", "aa", &shield("aa", "@item_name_a", "100"))]);
    let new = stand(&[
        ("katalog.werte", "aa", &shield("aa", "@item_name_a", "200")),
        ("katalog.werte", "cc", &shield("cc", "@item_name_c", "100")),
        ("katalog.bauplaene", "one", &[("n", "Made Up Gun"), ("a", "Gadget")]),
    ]);
    let view = view(&old, &new);
    for section in &view.sections {
        let cards: usize = section.parts.iter().map(|p| p.cards.len()).sum();
        let listed: usize = section.parts.iter().flat_map(|p| p.names.iter()).map(|l| l.names.len()).sum();
        let lines: usize = section.parts.iter().flat_map(|p| p.cards.iter()).map(|c| c.lines.len()).sum();
        let shown = if section.id == SectionId::Blueprints { lines } else { cards + listed };
        assert_eq!(section.total, shown, "{:?}", section.id);
    }
}

/// Flight records of ships: (key, name, top speed before and now).
fn flown(records: &[(&str, &str, &str, &str)]) -> View {
    let (mut old, mut new) = (stand(&[]), stand(&[]));
    for (key, name, was, is) in records {
        for (side, speed) in [(&mut old, was), (&mut new, is)] {
            let entry = [("name", leaf(name)), ("precomputed.flight.scm", leaf(speed))];
            let area = side.areas.entry("technik.schiffe".into()).or_default();
            area.entries.insert((*key).to_string(), entry.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
        }
    }
    view(&old, &new)
}

#[test]
fn ships_of_one_name_with_the_same_change_are_one_ship() {
    let view = flown(&[("f8_a", "Made Ship", "200", "210"), ("f8_a_show", "Made Ship", "200", "210")]);
    let section = view.section(SectionId::Ships).unwrap();
    assert_eq!(section.total, 1);
    let cards = cards(&view, SectionId::Ships);
    assert_eq!((cards.len(), cards[0].lines.len()), (1, 1), "{cards:?}");
}

#[test]
fn ships_of_one_name_with_other_values_both_show() {
    let view = flown(&[("s_one", "Made Ship", "200", "210"), ("s_two", "Made Ship", "200", "190")]);
    assert_eq!(view.section(SectionId::Ships).unwrap().total, 2);
    let cards = cards(&view, SectionId::Ships);
    assert_eq!(cards.len(), 2, "{cards:?}");
    assert!(cards.iter().all(|c| c.title == "Made Ship" && c.lines.len() == 1), "{cards:?}");
}

#[test]
fn flight_and_cargo_of_one_ship_stand_in_one_card() {
    let flight =
        |speed: &str| [("name", "Made Ship"), ("precomputed.flight.scm", speed)].map(|(k, v)| (k, v.to_string()));
    let (mut old, mut new) = (stand(&[]), stand(&[]));
    for (side, speed, cargo) in [(&mut old, "200", "4"), (&mut new, "210", "8")] {
        let area = side.areas.entry("technik.schiffe".into()).or_default();
        area.entries.insert("made_ship".into(), flight(speed).into_iter().map(|(k, v)| (k.into(), leaf(&v))).collect());
        let hold = [("name", leaf("Made Ship")), ("werte.fracht", leaf(cargo))];
        let area = side.areas.entry("schiffe.schiffe".into()).or_default();
        area.entries.insert("madeship".into(), hold.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    }
    let view = view(&old, &new);
    let cards = cards(&view, SectionId::Ships);
    assert_eq!((cards.len(), cards[0].lines.len()), (1, 2), "{cards:?}");
}

#[test]
fn the_contracts_that_went_stand_closed_under_their_heading() {
    let old = stand(&[("auftragsruf.angaben", "mission_one", &[("auftraggeber", "Made Up Co")])]);
    let view = view(&old, &stand(&[]));
    let part = view.section(SectionId::Missions).unwrap().parts.last().unwrap();
    assert!(part.folded && !part.cards.is_empty(), "{part:?}");
}

#[test]
fn the_materials_of_a_recipe_keep_the_order_of_their_slots() {
    let new = stand(&[
        ("werte.items", "p1", &[("name", "Made Up Gun")]),
        (
            "werte.recipes",
            "r1",
            &[
                ("product", "p1"),
                ("tiers[0].slots[0].options[0].material", "Zinc"),
                ("tiers[0].slots[1].options[0].material", "Alum"),
            ],
        ),
    ]);
    let view = view(&stand(&[]), &new);
    let lines: Vec<&str> = cards(&view, SectionId::Crafting)[0].lines.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(lines, ["Zinc", "Alum"]);
}

#[test]
fn an_unfinished_entry_of_the_game_files_is_no_name() {
    assert!(junk("wip_scannableentity_noticeboard"));
    assert!(!junk("Wipeout Cannon"));
}

#[test]
fn texts_lose_their_marks() {
    set_thread_language(Choice::De);
    assert_eq!(clean("<EM4>[BP]</EM4> Clear ~mission(Location|Address) [ab 500] <b>now</b>:"), "Clear ‹Ort› now");
    assert_eq!(clean("Bounty: [TARGET_A]"), "Bounty: ‹Name›");
    assert_eq!(clean("Sr. Contractor [ab 1.650, Gilde 2.600]"), "Sr. Contractor");
    assert_eq!(clean("Sr. Contractor [1,650+, guild 2,600+]"), "Sr. Contractor");
}
