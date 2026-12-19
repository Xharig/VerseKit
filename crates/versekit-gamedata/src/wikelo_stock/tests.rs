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

use versekit_core::paths::Host;
use versekit_core::pypath::Flavor;
use versekit_core::stands::Area;
use versekit_core::testdir::Dir;

use super::*;
use crate::wikelo::Text;

fn thing(class: &str, en: &str, de: &str) -> Thing {
    Thing { class: class.into(), name: Text { en: en.into(), de: de.into() }, path: String::new() }
}

fn items(thing: Thing, amount: i64) -> Demand {
    Demand { thing, amount: Some(amount), scu: None }
}

fn goods(thing: Thing, least: i64) -> Demand {
    Demand { thing, amount: None, scu: Some((least, least + 4)) }
}

fn offer(key: &str, demands: Vec<Demand>) -> Offer {
    Offer { key: key.into(), demands, ..Offer::default() }
}

fn entry(name_field: &str, name: &str, amount: f64) -> Value {
    Value::Object(vec![(name_field.into(), Value::str(name)), ("menge".into(), Value::Float(amount))])
}

fn favor() -> Thing {
    thing("favor", "Wikelo Favor", "Wikelo-Gefallen")
}

fn quantanium() -> Thing {
    thing("quantanium", "Quantainium (Quantanium)", "Quantainium (Quantanium)")
}

#[test]
fn the_stock_is_found_by_the_english_and_the_german_name() {
    let stock = Stock::from_entries(
        &[entry("material", "Quantainium (Quantanium)", 30.0)],
        &[entry("ware", "wikelo-gefallen", 4.0), entry("ware", "Wikelo Favor", 2.0)],
    );
    assert_eq!(stock.amount_of(&favor()), Some(6.0), "both names count, in any case");
    assert_eq!(stock.amount_of(&quantanium()), Some(30.0));
    assert_eq!(stock.amount_of(&thing("x", "Serverblade", "Serverblade")), None, "no entry: not recorded, not zero");
}

#[test]
fn a_demand_is_covered_short_or_not_recorded() {
    let stock = Stock::from_entries(
        &[entry("material", "Quantainium (Quantanium)", 30.0)],
        &[entry("ware", "Wikelo Favor", 12.0)],
    );
    assert_eq!(have(&stock, &items(favor(), 10), 1), Have::Enough(12.0));
    assert_eq!(have(&stock, &items(favor(), 10), 2), Have::Short { have: 12.0, missing: 8.0 }, "twice over");
    assert_eq!(have(&stock, &goods(quantanium(), 24), 1), Have::Enough(30.0), "SCU against the least quantity");
    assert_eq!(have(&stock, &goods(quantanium(), 24), 2), Have::Short { have: 30.0, missing: 18.0 });
    assert_eq!(have(&stock, &items(thing("m", "Medal", "Medaille"), 1), 1), Have::Unrecorded);
}

#[test]
fn an_offer_is_doable_close_not_or_unknown() {
    let stock = Stock::from_entries(&[], &[entry("ware", "Wikelo Favor", 12.0), entry("ware", "Serverblade", 1.0)]);
    let blade = thing("blade", "Serverblade", "Serverblade");
    assert_eq!(doable(&stock, &offer("a", vec![items(favor(), 10), items(blade.clone(), 1)])), Doable::Yes);
    assert_eq!(
        doable(&stock, &offer("b", vec![items(favor(), 20), items(blade.clone(), 1)])),
        Doable::Close,
        "12 of 20"
    );
    assert_eq!(doable(&stock, &offer("c", vec![items(favor(), 50), items(blade, 1)])), Doable::No, "12 of 50");
    let unknown = offer("d", vec![items(favor(), 1), items(thing("m", "Medal", "Medaille"), 1)]);
    assert_eq!(doable(&stock, &unknown), Doable::Unknown, "what is not recorded is not counted as missing");
    assert_eq!(doable(&stock, &offer("e", Vec::new())), Doable::Unknown);
}

#[test]
fn the_wanted_offers_are_summed_by_thing() {
    let stock = Stock::from_entries(&[], &[entry("ware", "Wikelo Favor", 12.0)]);
    let offers = vec![
        offer("a", vec![items(favor(), 10), goods(quantanium(), 24)]),
        offer("b", vec![items(favor(), 5)]),
        offer("unused", vec![items(favor(), 100)]),
    ];
    let mut need = Need::default();
    need.set("a", 2);
    need.add("b");
    let totals = totals(&offers, &need, &stock);
    let favor_total = totals.iter().find(|t| t.thing.class == "favor").expect("favor");
    assert_eq!(favor_total.required, 25.0, "2 x 10 + 1 x 5");
    assert_eq!(favor_total.have, Have::Short { have: 12.0, missing: 13.0 });
    let quantanium_total = totals.iter().find(|t| t.thing.class == "quantanium").expect("quantanium");
    assert_eq!(
        (quantanium_total.required, quantanium_total.scu, quantanium_total.have),
        (48.0, true, Have::Unrecorded)
    );
    assert_eq!(totals.len(), 2, "an offer not wanted adds nothing");
}

#[test]
fn the_wanted_list_takes_counts_and_keeps_its_bounds() {
    let mut need = Need::default();
    need.add("a");
    need.add("a");
    need.set("b", 500);
    assert_eq!((need.times("a"), need.times("b"), need.times("c")), (2, MOST_TIMES, 0));
    need.set("a", 0);
    assert_eq!(need.times("a"), 0, "a count of 0 takes it out");
    let offers = vec![offer("b", Vec::new())];
    need.set("gone", 1);
    assert!(need.keep_only(&offers));
    assert_eq!(need.lines, [("b".to_string(), MOST_TIMES)]);
    assert!(!need.keep_only(&offers));
}

#[test]
fn the_wanted_list_survives_a_round_trip_through_its_file() {
    let dir = Dir::new("wikelo-bedarf");
    let home = dir.path().join("daten").to_string_lossy().into_owned();
    let paths = Paths::new(Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, home.as_str())], &home));
    assert_eq!(Need::load(&paths), Need::default(), "no file: nothing wanted");
    let mut need = Need::default();
    need.set("scorpius", 2);
    need.set("wolf", 1);
    std::fs::create_dir_all(&home).unwrap();
    assert!(need.save(&paths));
    assert_eq!(Need::load(&paths), need);
    std::fs::write(paths.app_file(NEED_FILE), r#"{"format": 9, "bedarf": [{"key": "a", "menge": 3}]}"#).unwrap();
    assert_eq!(Need::load(&paths), Need::default(), "another layout is not read");
}

fn stand(build: &str, entries: &[(&str, &[(&str, Leaf)])]) -> Stand {
    let mut stand = Stand::new("LIVE", build, "2026-12-01", "archiv-7");
    let mut area = Area::default();
    for (key, leaves) in entries {
        area.entries.insert(
            (*key).to_string(),
            leaves.iter().map(|(path, leaf)| ((*path).to_string(), leaf.clone())).collect(),
        );
    }
    stand.areas.insert(AREA.to_string(), area);
    stand
}

#[test]
fn the_news_name_new_gone_and_changed_offers() {
    let text = |s: &str| Leaf::Text(s.into());
    let old = stand(
        "4.10.2",
        &[
            ("kept", &[("titel", text("Kept")), ("abgaben[0].menge", Leaf::Int(5))]),
            ("changed", &[("titel", text("Changed")), ("abgaben[0].menge", Leaf::Int(5))]),
            ("gone", &[("titel", text("Old Offer"))]),
        ],
    );
    let new = stand(
        "4.10.3",
        &[
            ("kept", &[("titel", text("Kept")), ("abgaben[0].menge", Leaf::Int(5))]),
            ("changed", &[("titel", text("Changed")), ("abgaben[0].menge", Leaf::Num(8.0_f64.to_bits()))]),
            ("fresh", &[("titel", text("Fresh"))]),
        ],
    );
    let news = between(&old, &new).expect("both hold offers");
    assert_eq!((news.from.as_str(), news.to.as_str()), ("4.10.2", "4.10.3"));
    assert_eq!(news.new, ["fresh"]);
    assert_eq!(news.gone, [("gone".to_string(), "Old Offer".to_string())]);
    assert_eq!(news.changed.len(), 1);
    assert_eq!(news.changed[0].0, "changed");
    assert_eq!(
        news.changed[0].1,
        [Change { path: "abgaben[0].menge".into(), old: Some("5".into()), new: Some("8".into()) }]
    );
    assert!(between(&new, &new).expect("same").is_empty(), "the same stand: nothing changed");
    let before_offers = Stand::new("LIVE", "4.9", "2026-11-01", "archiv-6");
    assert_eq!(between(&before_offers, &new), None, "a stand without offers cannot be compared");
}

#[test]
fn a_number_that_only_changed_its_writing_is_no_change() {
    let old = stand("a", &[("k", &[("menge", Leaf::Int(60))])]);
    let new = stand("b", &[("k", &[("menge", Leaf::Num(60.0_f64.to_bits()))])]);
    assert!(between(&old, &new).expect("offers").is_empty());
}
