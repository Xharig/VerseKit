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

//! The words are built the way the text recognition gives them (text and frame in pixels); the digits are drawn
//! in a small font of their own with a slashed zero.

use super::digits::{Cell, Digits, Gray, classify, glyphs, learn_into, read_cell};
use super::*;
use crate::jsonio;

const MATERIALS: [&str; 9] = [
    "Agricium",
    "Aslarite",
    "Feynmaline",
    "Heart of the Woods",
    "Janalite",
    "Ouratite",
    "Stileron",
    "Taranite",
    "Titanium",
];

fn index_of(extra: &[&str]) -> Index {
    let names: Vec<String> = MATERIALS.iter().chain(extra).map(|s| s.to_string()).collect();
    Index::new(&names, |_| false)
}

fn word(t: &str, x: f64, y: f64) -> Word {
    Word::new(t, x, y, 8.0 * t.chars().count() as f64, 12.0)
}

fn sized(t: &str, x: f64, y: f64, w: f64, h: f64) -> Word {
    Word::new(t, x, y, w, h)
}

/// A row of a made-up table: name, quality, yield, to do.
type Row<'a> = (&'a str, Option<Int>, Option<Int>, Option<Int>);

/// A refinery table as the recognition reads it; `None` leaves a cell out.
fn table(values: &[Row]) -> Vec<Word> {
    let mut words = vec![
        word("GEWONNENE", 10.0, 10.0),
        word("MATERIALIEN", 90.0, 10.0),
        sized("(CSCU)", 190.0, 10.0, 40.0, 12.0),
        sized("OUALITåT", 222.0, 10.0, 48.0, 12.0),
        sized("AUSBEUTE", 284.0, 10.0, 55.0, 12.0),
        sized("ZU", 363.0, 10.0, 13.0, 12.0),
        sized("FERTIG", 400.0, 10.0, 36.0, 12.0),
    ];
    for (i, (name, quality, amount, to_do)) in values.iter().enumerate() {
        let y = 50.0 + i as f64 * 40.0;
        let mut x = 20.0;
        for part in name.split(' ') {
            words.push(word(part, x, y));
            x += 8.0 * part.len() as f64 + 6.0;
        }
        for (value, column) in [(quality, 240.0), (amount, 305.0), (to_do, 364.0)] {
            if let Some(value) = value {
                words.push(sized(&value.to_string(), column, y + 1.0, 18.0, 10.0));
            }
        }
    }
    words.push(word("VERBLEIBENDE", 10.0, 400.0));
    words.push(word("ZEIT", 110.0, 400.0));
    words.push(word("57m", 300.0, 400.0));
    words.push(word("AUSBEUTE", 10.0, 360.0));
    words.push(word("3.73", 300.0, 360.0));
    words
}

/// The words of a picture of 5120 × 1440 with the terminal in the middle: at the left the profile of the station
/// (materials with the heads MATERIAL and AUSBEUTE at the heights of the rows of the table), right of it the yield
/// table with its heads, two rows and the row of the sum.
fn wide_screen(with_quality: bool) -> Vec<Word> {
    let mut words = vec![
        sized("MATERIAL", 1620.0, 520.0, 60.0, 9.0),
        sized("AUSBEUTE", 1860.0, 520.0, 55.0, 9.0),
        sized("Iron", 1650.0, 560.0, 30.0, 9.0),
        sized("(Ore)", 1685.0, 560.0, 35.0, 9.0),
        sized("+8%", 1880.0, 560.0, 25.0, 9.0),
        sized("Torite", 1650.0, 625.0, 40.0, 9.0),
        sized("(Ore)", 1695.0, 625.0, 35.0, 9.0),
        sized("+1%", 1880.0, 625.0, 25.0, 9.0),
        sized("GEWONNENE", 2000.0, 560.0, 60.0, 9.0),
        sized("MATERIALIEN", 2065.0, 560.0, 70.0, 9.0),
        sized("(CSCU)", 2140.0, 560.0, 40.0, 9.0),
        sized("AUSBEUTE", 2285.0, 560.0, 55.0, 9.0),
        sized("ZU", 2360.0, 556.0, 13.0, 9.0),
        sized("FERTIG", 2405.0, 561.0, 36.0, 9.0),
        sized("GOLD", 2030.0, 600.0, 40.0, 12.0),
        sized("553", 2235.0, 602.0, 18.0, 9.0),
        sized("122", 2295.0, 602.0, 18.0, 9.0),
        sized("122", 2350.0, 602.0, 18.0, 9.0),
        sized("TUNGSTEN", 2030.0, 650.0, 70.0, 12.0),
        sized("531", 2235.0, 652.0, 18.0, 9.0),
        sized("234", 2295.0, 652.0, 18.0, 9.0),
        sized("AUSBEUTE", 2005.0, 990.0, 60.0, 12.0),
        sized("12.76", 2270.0, 985.0, 60.0, 22.0),
        sized("cSCU", 2335.0, 982.0, 25.0, 9.0),
    ];
    if with_quality {
        words.push(sized("OUAUTiT", 2220.0, 560.0, 45.0, 9.0));
    }
    words
}

/// Two job cards side by side, each with heads, rows and sum.
fn two_cards() -> Vec<Word> {
    let mut words = wide_screen(true);
    for w in wide_screen(true) {
        if w.x < 1990.0 {
            continue;
        }
        let t = match w.t.as_str() {
            "GOLD" => "OURATITE",
            "TUNGSTEN" => "AGRICIUM",
            "12.76" => "7.33",
            other => other,
        };
        words.push(Word { t: t.to_string(), x: w.x + 620.0, ..w });
    }
    words
}

fn inside(area: Area, words: &[Word]) -> Vec<Word> {
    let (x, y, w, h) = (area.0 as f64, area.1 as f64, area.2 as f64, area.3 as f64);
    words.iter().filter(|o| x <= o.x && o.x + o.w <= x + w && y <= o.y && o.y + o.h <= y + h).cloned().collect()
}

fn found(rows: &[(&str, Int, Int)]) -> Vec<(String, Option<Int>, Option<Int>)> {
    rows.iter().map(|(m, q, a)| (m.to_string(), Some(*q), Some(*a))).collect()
}

#[test]
fn misread_names_find_their_material_and_headings_find_none() {
    let index = index_of(&[]);
    assert_eq!(match_material("OURATlTE", &index).as_deref(), Some("Ouratite"));
    assert_eq!(match_material("AGRICIIJM", &index).as_deref(), Some("Agricium"));
    assert_eq!(match_material("TITANIUM", &index).as_deref(), Some("Titanium"));
    assert_eq!(match_material("VERBLEIBENDE ZEIT", &index), None);
    assert_eq!(match_material("AUSBEUTE", &index), None);
    assert_eq!(match_material("xx", &index), None);
}

#[test]
fn numbers_swap_lookalikes_only_beside_a_real_digit() {
    assert_eq!(number("4B0", false), Some(480));
    assert_eq!(number("1.459", false), Some(1459));
    assert_eq!(number("1.234.567", false), Some(1_234_567));
    assert_eq!(number("12.76", false), None);
    assert_eq!(number("see", false), None);
    assert_eq!(number("57m", false), None);
    assert_eq!(number("sos", false), None);
    assert_eq!(number("sos", true), Some(505));
    assert_eq!(number("GOLD", true), None);
    assert_eq!(number(" 66:", false), Some(66));
}

#[test]
fn one_reading_gives_the_rows_and_a_missing_yield_stays_empty() {
    let index = index_of(&[]);
    let reading = table(&[
        ("TITANIUM", Some(516), Some(66), Some(66)),
        ("OURATlTE", Some(310), Some(421), Some(421)),
        ("HEART OF THE WOODS", Some(500), Some(12), Some(12)),
        ("ASLARITE", Some(287), None, Some(658)),
    ]);
    let read: Vec<_> =
        parse_rows(&rows(&reading), &index).into_iter().map(|r| (r.material, r.quality, r.amount)).collect();
    assert_eq!(
        read,
        vec![
            ("Titanium".to_string(), Some(516), Some(66)),
            ("Ouratite".to_string(), Some(310), Some(421)),
            ("Heart of the Woods".to_string(), Some(500), Some(12)),
            ("Aslarite".to_string(), Some(287), None),
        ]
    );
}

#[test]
fn a_value_counts_when_two_readings_read_it_alike_and_none_other_differs() {
    let index = index_of(&[]);
    let passes = vec![
        table(&[
            ("TITANIUM", Some(516), Some(66), Some(66)),
            ("OURATITE", Some(523), Some(41), Some(42)),
            ("STILERON", Some(330), Some(43), Some(44)),
            ("ASLARITE", Some(287), None, Some(658)),
            ("TARANITE", Some(525), Some(4), Some(5)),
        ]),
        table(&[
            ("TITANIUM", Some(516), Some(66), Some(66)),
            ("OURATITE", None, Some(41), Some(42)),
            ("STILERON", Some(338), Some(43), Some(44)),
            ("ASLARITE", Some(287), None, Some(658)),
            ("TARANITE", None, Some(4), Some(5)),
        ]),
        table(&[
            ("TITANIUM", Some(516), Some(66), Some(66)),
            ("OURATITE", Some(523), Some(41), Some(42)),
            ("STILERON", Some(33), Some(43), Some(44)),
            ("ASLARITE", None, None, Some(658)),
            ("TARANITE", None, Some(4), Some(5)),
        ]),
    ];
    let merged = merge_passes(&passes, &index, None, &Checks::default(), false);
    assert_eq!(merged.found, found(&[("Titanium", 516, 66), ("Ouratite", 523, 41)]));
    assert_eq!(merged.unsure, vec!["Stileron", "Aslarite", "Taranite"]);
    assert_eq!(as_text(&merged.found, &index), "Titanium 516 66 cSCU\nOuratite 523 41 cSCU");
    // Counter-check: with one vote as the limit the single reading of the quality of Taranite would stand.
    let one = merge_passes(&passes, &index, Some(1), &Checks::default(), false);
    assert!(one.found.contains(&("Taranite".to_string(), Some(525), Some(4))));

    let dispute = vec![
        table(&[("OURATITE", Some(523), Some(41), Some(42))]),
        table(&[("OURATITE", Some(523), Some(41), Some(42))]),
        table(&[("OURATITE", Some(23), Some(41), Some(42))]),
    ];
    let merged = merge_passes(&dispute, &index, None, &Checks::default(), false);
    assert!(merged.found.is_empty());
    assert_eq!(merged.unsure, vec!["Ouratite"]);

    let unknown = vec![vec![word("BANANE", 20.0, 50.0), word("500", 240.0, 50.0)]];
    assert_eq!(merge_passes(&unknown, &index, None, &Checks::default(), false), Merged::default());
}

#[test]
fn the_heads_keep_the_column_to_do_out_of_the_yield() {
    let index = index_of(&[]);
    let with_heads = table(&[("ASLARITE", Some(287), None, Some(658))]);
    let without: Vec<Word> = with_heads.iter().filter(|w| w.y != 10.0).cloned().collect();
    assert_eq!(parse_rows(&rows(&with_heads), &index)[0].amount, None);
    assert_eq!(parse_rows(&rows(&without), &index)[0].amount, Some(658));
}

#[test]
fn a_zero_or_eight_counts_only_when_confirmed() {
    let index = index_of(&["Savrilium"]);
    let reading = table(&[("SAVRILIUM", Some(905), Some(183), Some(183)), ("TITANIUM", Some(516), Some(66), Some(66))]);
    let passes = vec![reading; 4];
    let merged = merge_passes(&passes, &index, None, &Checks::default(), false);
    assert_eq!(merged.found, found(&[("Titanium", 516, 66)]));
    assert_eq!(merged.unsure, vec!["Savrilium"]);
    let yes = Checks { confirm: Some(Box::new(|_, _, _| Checked::Yes)), reread: None };
    assert!(merge_passes(&passes, &index, None, &yes, false).found.contains(&(
        "Savrilium".to_string(),
        Some(905),
        Some(183)
    )));

    let gold_index = Index::new(&["Gold".to_string()], |_| false);
    let gold = vec![
        sized("Gold", 0.0, 0.0, 40.0, 10.0),
        sized("588", 100.0, 0.0, 30.0, 10.0),
        sized("122", 200.0, 0.0, 30.0, 10.0),
    ];
    let two = vec![gold.clone(), gold];
    for (answer, expected) in [
        (Checked::Value(508), found(&[("Gold", 508, 122)])),
        (Checked::Yes, found(&[("Gold", 588, 122)])),
        (Checked::No, Vec::new()),
    ] {
        let checks = Checks { confirm: Some(Box::new(move |_, _, _| answer)), reread: None };
        assert_eq!(merge_passes(&two, &gold_index, None, &checks, false).found, expected, "{answer:?}");
    }
    let no = Checks { confirm: Some(Box::new(|_, _, _| Checked::No)), reread: None };
    let guessed = merge_passes(&two, &gold_index, None, &no, true);
    assert_eq!(guessed.found, found(&[("Gold", 588, 122)]));
    assert_eq!(guessed.unsure, vec!["Gold"]);
}

/// Levski, 24.11.: the yield `98` was read `90` by one reading and `98` by three; the look at the learned patterns
/// said 90. Readings that disagree on a 0 or an 8 leave the cell unsure, whatever the patterns say.
#[test]
fn readings_split_on_a_zero_or_eight_leave_the_cell_to_the_player() {
    assert!(split_on_confusable(&[Some(90), Some(98), Some(98), None]));
    assert!(split_on_confusable(&[Some(608), Some(688)]));
    assert!(!split_on_confusable(&[Some(98), Some(98), None]), "agreeing readings");
    assert!(!split_on_confusable(&[Some(84), Some(584)]), "a lost digit is no dispute on 0 and 8");
    assert!(!split_on_confusable(&[Some(91), Some(98)]), "1 and 8 are no pair");

    let index = Index::new(&["Lindinium".to_string()], |_| false);
    let reading = |amount: Int| table(&[("LINDINIUM", Some(305), Some(amount), Some(amount))]);
    let passes = vec![reading(90), reading(98), reading(98), reading(98)];
    let says_ninety = Checks { confirm: None, reread: Some(Box::new(|_, column| (column == 1).then_some(90))) };
    let merged = merge_passes(&passes, &index, None, &says_ninety, true);
    assert_eq!(merged.unsure, vec!["Lindinium"], "asked, not decided by the patterns");
    assert_ne!(merged.found[0].2, Some(90), "{:?}", merged.found);
    // Readings that agree still let the learned patterns read a cell anew.
    let agreeing = vec![reading(98), reading(98)];
    let lost = Checks {
        confirm: Some(Box::new(|_, _, _| Checked::No)),
        reread: Some(Box::new(|_, column| Some(if column == 0 { 305 } else { 98 }))),
    };
    assert_eq!(merge_passes(&agreeing, &index, None, &lost, false).found, found(&[("Lindinium", 305, 98)]));
}

#[test]
fn loose_readings_end_the_name_and_give_way_to_real_digits() {
    let index = Index::new(&["Lindinium".to_string()], |_| false);
    let loose = vec![
        sized("Lindinium", 0.0, 0.0, 60.0, 10.0),
        sized("sos", 100.0, 0.0, 30.0, 10.0),
        sized("371", 200.0, 0.0, 30.0, 10.0),
    ];
    let real = vec![
        sized("Lindinium", 0.0, 0.0, 60.0, 10.0),
        sized("305", 100.0, 0.0, 30.0, 10.0),
        sized("tus", 200.0, 0.0, 30.0, 10.0),
    ];
    let row = material_rows(std::slice::from_ref(&loose), &index);
    assert_eq!(row.len(), 1);
    assert_eq!(row[0].loose_numbers[0].1, 505);
    let merged =
        merge_passes(&[loose.clone(), loose, real.clone(), real.clone()], &index, None, &Checks::default(), true);
    assert_eq!(merged.found, found(&[("Lindinium", 305, 371)]));
    let merged = merge_passes(&[real.clone(), real], &index, None, &Checks::default(), true);
    assert_eq!(as_text(&merged.found, &index), "Lindinium 305 ? cSCU");
}

#[test]
fn goods_in_pieces_get_no_unit() {
    let index = Index::new(&["Hadanite".to_string(), "Gold".to_string()], |name| name == "Hadanite");
    let rows = vec![("Hadanite".to_string(), Some(800), Some(3)), ("Gold".to_string(), None, Some(12))];
    assert_eq!(as_text(&rows, &index), "Hadanite 800 3\nGold ? 12 cSCU");
}

#[test]
fn the_tiles_cover_a_wide_screen_below_the_limit_of_the_recognition() {
    let jobs = search_jobs(5120, 1440);
    let covered = (0..5120).step_by(64).all(|x| {
        (0..1440).step_by(64).all(|y| {
            jobs.iter().any(|j| j.area.0 <= x && x < j.area.0 + j.area.2 && j.area.1 <= y && y < j.area.1 + j.area.3)
        })
    });
    assert!(covered);
    assert!(jobs.iter().all(|j| (j.area.2.max(j.area.3) as f64) * j.scale <= OCR_LIMIT && j.scale >= 2.5));
    assert_eq!(search_jobs(800, 600)[0].scale, 4.0);
}

#[test]
fn the_part_of_the_table_leaves_the_profile_of_the_station_out() {
    let index = index_of(&["Gold", "Tungsten", "Iron", "Torite"]);
    let words = wide_screen(true);
    let area = find_table(&words, 5120, 1440).expect("table");
    assert!(1915 < area.0 && area.0 <= 2000 && area.1 <= 560, "{area:?}");
    assert!(900 < area.1 + area.3 && area.1 + area.3 <= 990 && area.0 + area.2 >= 2441, "{area:?}");
    let doubled = merge_words(&[words[..20].to_vec(), words[10..].to_vec()]);
    assert_eq!(doubled.len(), words.len());
    assert_eq!(find_table(&doubled, 5120, 1440), Some(area));
    let within = inside(area, &words);
    let merged = merge_passes(&[within.clone(), within], &index, None, &Checks::default(), false);
    assert_eq!(merged.found, found(&[("Gold", 553, 122), ("Tungsten", 531, 234)]));
    assert!(merged.unsure.is_empty());
    // Counter-checks: without the part Torite of the profile would stand as unsure; without the head of the
    // quality the head of the profile is no anchor.
    assert!(
        merge_passes(&[words.clone(), words], &index, None, &Checks::default(), false)
            .unsure
            .contains(&"Torite".to_string())
    );
    assert_eq!(find_table(&wide_screen(false), 5120, 1440), None);
    assert!(find_table(&table(&[]), 5120, 1440).is_some());
    assert_eq!(find_table(&[word("HANGAR", 10.0, 10.0)], 5120, 1440), None);
}

#[test]
fn two_cards_side_by_side_are_two_tables_with_their_own_sums() {
    let tables = find_tables(&two_cards(), 5120, 1440);
    assert_eq!(tables.len(), 2);
    assert!(tables[0].area.0 + tables[0].area.2 <= tables[1].area.0 + 1);
    assert_eq!(tables.iter().map(|t| t.total.as_str()).collect::<Vec<_>>(), ["12.76", "7.33"]);
    assert_eq!(find_tables(&wide_screen(true), 5120, 1440).len(), 1);
}

/// Heads read beyond knowing in small letters (a running job seen from afar): `ONNENE MATERLUEN (CSCU) w.UTiT
/// AWBEUTE zu FERTIG`. The table is found by the head of the yielded materials and the yield, and it reaches left
/// over the names of the materials. The profile of the station (`MATERIAL … AUSBEUTE`) stays no table.
#[test]
fn a_table_with_misread_heads_is_found_by_the_heads_around_the_quality() {
    let heads = |quality: &str| {
        vec![
            sized("ONNENE", 486.0, 244.0, 40.0, 9.0),
            sized("MATERLUEN", 531.0, 244.0, 60.0, 9.0),
            sized("(CSCU)", 603.0, 244.0, 30.0, 9.0),
            sized(quality, 683.0, 244.0, 30.0, 10.0),
            sized("AWBEUTE", 738.0, 244.0, 40.0, 9.0),
            sized("zu", 817.0, 239.0, 12.0, 9.0),
            sized("FERTIG", 864.0, 244.0, 30.0, 9.0),
            sized("IRON", 510.0, 278.0, 30.0, 13.0),
            sized("874", 697.0, 280.0, 20.0, 10.0),
            sized("31", 759.0, 280.0, 12.0, 10.0),
        ]
    };
    let tables = find_tables(&heads("w.UTiT"), 1012, 1131);
    assert_eq!(tables.len(), 1, "found");
    assert!(tables[0].area.0 <= 510, "reaches over the names: {:?}", tables[0].area);
    // Without a head of the yielded materials (the profile of the station) there is no table.
    let profile = vec![
        sized("MATERIAL", 117.0, 203.0, 50.0, 9.0),
        sized("x", 250.0, 203.0, 8.0, 9.0),
        sized("AtSBEUTE", 367.0, 203.0, 45.0, 9.0),
    ];
    assert!(find_tables(&profile, 1012, 1131).is_empty(), "the profile is no table");
}

/// Setting a job up at Levski on 5120×1440: `AUSGEWÄHLTE MATERIALIEN` is read as two words, only the second is a
/// head, and the names below begin left of it. The table must reach over them, else `TUNGSTEN` is read `NGSTEN`.
#[test]
fn the_table_begins_at_the_first_word_of_its_row_of_heads() {
    let words = vec![
        sized("AUSGEWÄHLTE", 1934.0, 621.0, 74.0, 9.0),
        sized("MATERIALIEN", 2014.0, 621.0, 70.0, 9.0),
        sized("QUALITÄT", 2150.0, 621.0, 46.0, 9.0),
        sized("ANZ.", 2224.0, 621.0, 20.0, 9.0),
        sized("AUSBEUTE", 2272.0, 621.0, 48.0, 9.0),
        sized("LINDINIUM", 1978.0, 655.0, 90.0, 16.0),
        sized("305", 2163.0, 658.0, 20.0, 10.0),
        sized("TUNGSTEN", 1976.0, 769.0, 86.0, 16.0),
        sized("363", 2163.0, 772.0, 20.0, 10.0),
    ];
    let tables = find_tables(&words, 5120, 1440);
    assert_eq!(tables.len(), 1, "found");
    assert!(tables[0].area.0 <= 1934, "reaches over the names: {:?}", tables[0].area);
}

/// The card as the German terminal shows it: the head of the yield cut to `AUSBEU`; with `amount` the head `ANZ.`
/// between quality and yield, as while setting a job up, with a number of its own in each row.
fn cut_heads(amount: bool) -> Vec<Word> {
    let mut words: Vec<Word> = wide_screen(true)
        .into_iter()
        .map(|w| if w.t == "AUSBEUTE" && w.x > 2200.0 { Word { t: "AUSBEU".into(), ..w } } else { w })
        .collect();
    if amount {
        for w in &mut words {
            if w.x >= 2280.0 && w.y < 900.0 {
                w.x += 60.0;
            }
        }
        words.push(sized("ANZ.", 2280.0, 560.0, 25.0, 9.0));
        words.push(sized("1212", 2280.0, 602.0, 24.0, 9.0));
        words.push(sized("424", 2280.0, 652.0, 18.0, 9.0));
    }
    words
}

#[test]
fn the_german_head_cut_to_ausbeu_still_finds_the_table_and_its_lines() {
    let index = index_of(&["Gold", "Tungsten", "Iron", "Torite"]);
    for amount in [false, true] {
        let words = cut_heads(amount);
        assert_eq!(find_tables(&words, 5120, 1440).len(), 1, "amount column: {amount}");
        let mut ocr = FakeOcr { words, calls: 0 };
        let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
        // The number below `ANZ.` slips neither into the quality nor into the yield.
        assert_eq!(
            jobs.iter().map(|j| j.text.as_str()).collect::<Vec<_>>(),
            ["Gold 553 122 cSCU\nTungsten 531 234 cSCU"]
        );
    }
}

#[test]
fn the_symbol_and_raw_in_front_of_a_name_and_a_doubled_label_are_no_hindrance() {
    let index = index_of(&["Ouratite", "Iron"]);
    assert_eq!(match_material("e RAW OURATITE", &index).as_deref(), Some("Ouratite"));
    assert_eq!(match_material("e IRON", &index).as_deref(), Some("Iron"));
    let words = [
        sized("VERBLEIBENDE", 100.0, 500.0, 90.0, 12.0),
        sized("LEIBENDE", 150.0, 500.0, 60.0, 12.0),
        sized("ZEIT", 200.0, 500.0, 30.0, 12.0),
        sized("3h", 300.0, 500.0, 20.0, 12.0),
        sized("Om", 330.0, 500.0, 20.0, 12.0),
    ];
    assert_eq!(remaining_seconds(&words, (90, 0, 300, 600)), Some(3 * 3600));
}

#[test]
fn a_head_missed_in_one_reading_leaves_its_numbers_in_their_own_column() {
    // A running job: QUALITÄT, AUSBEU, ZU, FERTIG; this reading missed the head ZU and the yield of the first row.
    let index = index_of(&["Iron"]);
    let table = rows(&[
        sized("(CSCQßALlTäAUSBEU", 1210.0, 100.0, 152.0, 12.0),
        sized("FERTIG", 1430.0, 100.0, 36.0, 12.0),
        sized("IRON", 1080.0, 140.0, 30.0, 12.0),
        sized("664", 1265.0, 140.0, 18.0, 12.0),
        sized("301", 1381.0, 140.0, 18.0, 12.0),
        sized("251", 1439.0, 140.0, 18.0, 12.0),
        sized("IRON", 1080.0, 180.0, 30.0, 12.0),
        sized("907", 1265.0, 180.0, 18.0, 12.0),
        sized("192", 1323.0, 180.0, 18.0, 12.0),
        sized("105", 1381.0, 180.0, 18.0, 12.0),
        sized("87", 1442.0, 180.0, 12.0, 12.0),
    ]);
    let parsed = parse_rows(&table, &index);
    assert_eq!(
        parsed.iter().map(|r| (r.quality, r.amount)).collect::<Vec<_>>(),
        [(Some(664), None), (Some(907), Some(192))]
    );
}

#[test]
fn heads_read_into_one_word_are_cut_apart_and_the_table_is_found() {
    // As the recognition read the German terminal: `(CSCU)`, `QUALITÄT` and `AUSBEU` in one word, Q as W, I as l.
    let words: Vec<Word> = wide_screen(true)
        .into_iter()
        .filter(|w| !(w.t == "(CSCU)" || w.t == "OUAUTiT" || (w.t == "AUSBEUTE" && w.x > 2200.0 && w.y < 900.0)))
        .chain([sized("(CSCWALlTäAUSBEU", 2140.0, 560.0, 200.0, 9.0)])
        .collect();
    let split =
        split_heads(&[sized("(CSCWALlTäAUSBEU", 2140.0, 560.0, 200.0, 9.0), sized("AUSBEUTE", 0.0, 0.0, 50.0, 9.0)]);
    assert_eq!(split.iter().map(|w| w.t.as_str()).collect::<Vec<_>>(), ["(CSCWALlTä", "AUSBEU", "AUSBEUTE"]);
    assert_eq!(find_tables(&words, 5120, 1440).len(), 1);
    let index = index_of(&["Gold", "Tungsten", "Iron", "Torite"]);
    let mut ocr = FakeOcr { words, calls: 0 };
    let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
    assert_eq!(jobs.iter().map(|j| j.text.as_str()).collect::<Vec<_>>(), ["Gold 553 122 cSCU\nTungsten 531 234 cSCU"]);
}

#[test]
fn a_job_read_before_and_after_scrolling_is_one_list_and_another_job_is_none() {
    let first = "Iron 664 551 cSCU\nIron 710 98 cSCU\nQuantainium 344 70 cSCU\nLaranite 698 106 cSCU";
    let second = "Iron 710 98 cSCU\nQuantainium 344 70 cSCU\nLaranite 698 106 cSCU\nTungsten 530 35 cSCU";
    let joined = join_scrolled(first, second).expect("the same job");
    assert_eq!(joined.text, format!("{first}\nTungsten 530 35 cSCU"));
    assert_eq!(joined.added, 1);
    // Read twice without scrolling: nothing comes twice.
    assert_eq!(join_scrolled(first, first), Some(Joined { text: first.to_string(), added: 0, replaced: 0 }));
    // Two equal lines in the new reading stay two.
    let twice = join_scrolled("Iron 664 551 cSCU", "Iron 664 551 cSCU\nIron 664 551 cSCU").expect("same");
    assert_eq!(twice.text, "Iron 664 551 cSCU\nIron 664 551 cSCU");
    // No line in common, or an empty field: another job, it replaces.
    assert_eq!(join_scrolled(first, "Gold 553 122 cSCU"), None);
    assert_eq!(join_scrolled("", second), None);
}

/// The sum under the table only as the terminal writes it: a number with or without its unit. A number the
/// recognition broke (`36.gæcu` for `36.93cSCU`) gives no sum rather than a wrong one.
#[test]
fn the_sum_is_read_whole_or_not_at_all() {
    assert_eq!(total_of("12.76").as_deref(), Some("12.76"));
    assert_eq!(total_of("230").as_deref(), Some("230"));
    assert_eq!(total_of("36.93cSCU").as_deref(), Some("36.93"));
    assert_eq!(total_of("36,93").as_deref(), Some("36.93"));
    assert_eq!(total_of("4.5SCU").as_deref(), Some("4.5"));
    assert_eq!(total_of("36.gæcu"), None);
    assert_eq!(total_of("3g.93"), None);
    assert_eq!(total_of("cSCU"), None);
}

/// Levski, 22.11.2026: the same card read twice, the second time with the quality of Borase read; the line of
/// Borase was added a second time instead of filling the `?`. Lines are matched by material and quality: a `?`
/// takes the value read, the same materials in the same order are the same list, and only a material the field
/// has not got is added.
#[test]
fn a_job_read_again_fills_its_unread_values_instead_of_adding_lines() {
    let before = "Bexalite 302 181 cSCU\nBexalite 632 16 cSCU\nGold 553 10 cSCU\nBorase ? 21 cSCU";
    let again = "Bexalite 302 181 cSCU\nBexalite 632 ? cSCU\nGold 553 10 cSCU\nBorase 584 21 cSCU";
    let joined = join_scrolled(before, again).expect("the same job");
    assert_eq!(joined.text, "Bexalite 302 181 cSCU\nBexalite 632 16 cSCU\nGold 553 10 cSCU\nBorase 584 21 cSCU");
    assert_eq!((joined.added, joined.replaced), (0, 0));
    // The same materials in the same order with a value read otherwise: the newer reading stands, and it is said.
    let other = "Bexalite 302 181 cSCU\nBexalite 632 16 cSCU\nGold 553 10 cSCU\nBorase 84 21 cSCU";
    let joined = join_scrolled(other, again).expect("the same list");
    assert_eq!(joined.text, "Bexalite 302 181 cSCU\nBexalite 632 16 cSCU\nGold 553 10 cSCU\nBorase 584 21 cSCU");
    assert_eq!((joined.added, joined.replaced), (0, 1));
    // Scrolled on: only the material the field has not got joins.
    let scrolled = join_scrolled(before, "Gold 553 10 cSCU\nBorase 584 21 cSCU\nTin 120 7 cSCU").expect("scrolled");
    assert_eq!(
        scrolled.text,
        "Bexalite 302 181 cSCU\nBexalite 632 16 cSCU\nGold 553 10 cSCU\nBorase 584 21 cSCU\nTin 120 7 cSCU"
    );
    assert_eq!((scrolled.added, scrolled.replaced), (1, 0));
}

/// The text recognition of the tests: the words of `words` that lie wholly in the part of each job.
struct FakeOcr {
    words: Vec<Word>,
    calls: usize,
}

impl Ocr for FakeOcr {
    fn read(&mut self, jobs: &[Job]) -> Result<Vec<Vec<Word>>, ScanError> {
        self.calls += 1;
        Ok(jobs.iter().map(|j| inside(j.area, &self.words)).collect())
    }
}

#[test]
fn a_picture_with_two_cards_gives_two_jobs_and_keeps_what_was_unsure() {
    let index = index_of(&["Gold", "Tungsten", "Iron", "Torite"]);
    let mut ocr = FakeOcr { words: two_cards(), calls: 0 };
    let (jobs, kept) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
    assert_eq!(
        jobs.iter().map(|j| j.text.as_str()).collect::<Vec<_>>(),
        ["Gold 553 122 cSCU\nTungsten 531 234 cSCU", "Ouratite 553 122 cSCU\nAgricium 531 234 cSCU"]
    );
    assert_eq!(jobs[1].materials, ["Ouratite", "Agricium"]);
    assert_eq!(jobs[1].total, "7.33");
    assert!(!kept);
    assert_eq!(ocr.calls, 3);

    let mut asked = Vec::new();
    let mut keep = |what: Keep| {
        asked.push(what);
        true
    };
    let mut nothing = FakeOcr { words: vec![word("HANGAR", 10.0, 10.0)], calls: 0 };
    let read = read_image((5120, 1440), None, &mut nothing, &index, &Digits::default(), Some(&mut keep)).expect("read");
    assert_eq!(read, (Vec::new(), true));
    let mut unsure = FakeOcr { words: wide_screen(true).into_iter().filter(|w| w.t != "234").collect(), calls: 0 };
    let (jobs, kept) =
        read_image((5120, 1440), None, &mut unsure, &index, &Digits::default(), Some(&mut keep)).expect("read");
    assert!(kept);
    assert_eq!(jobs[0].unsure, ["Tungsten"]);
    let mut sure = FakeOcr { words: wide_screen(true), calls: 0 };
    let (_, kept) =
        read_image((5120, 1440), None, &mut sure, &index, &Digits::default(), Some(&mut keep)).expect("read");
    assert!(!kept);
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0], Keep::Picture);
    assert!(matches!(asked[1], Keep::Table(_)));
}

/// Levski, 22.11.2026: the terminal stood on the screen, but its table was not read (covered by the notice).
/// The reading says so: a job without lines that is marked covered; a picture without the terminal gives none.
#[test]
fn a_terminal_seen_without_a_table_is_said_to_be_covered() {
    let index = index_of(&["Gold"]);
    let terminal = vec![
        sized("LEVSKI", 1500.0, 200.0, 80.0, 14.0),
        sized("RAFFINERIEZENTRUM", 2000.0, 200.0, 240.0, 20.0),
        sized("ARBEITSAUFTRAG", 1900.0, 270.0, 90.0, 9.0),
        sized("GOLD", 1910.0, 400.0, 40.0, 9.0),
    ];
    let mut ocr = FakeOcr { words: terminal, calls: 0 };
    let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
    assert_eq!(jobs.len(), 1, "{jobs:?}");
    assert!(jobs[0].covered && jobs[0].text.is_empty() && jobs[0].materials.is_empty());
    let mut hangar = FakeOcr { words: vec![word("HANGAR", 10.0, 10.0)], calls: 0 };
    let (jobs, _) = read_image((5120, 1440), None, &mut hangar, &index, &Digits::default(), None).expect("read");
    assert!(jobs.is_empty());
    // A table read is never covered.
    let mut sure = FakeOcr { words: wide_screen(true), calls: 0 };
    let (jobs, _) =
        read_image((5120, 1440), None, &mut sure, &index_of(&["Gold", "Tungsten"]), &Digits::default(), None)
            .expect("read");
    assert!(!jobs[0].covered);
}

#[test]
fn the_state_of_a_card_comes_from_the_words_over_its_table() {
    let words = vec![
        sized("ABGESCHLOSSEN", 120.0, 150.0, 120.0, 12.0),
        sized("WIRD", 520.0, 150.0, 40.0, 12.0),
        sized("VERARBEITET", 565.0, 150.0, 100.0, 12.0),
        sized("FERTIG", 700.0, 230.0, 50.0, 12.0),
    ];
    assert_eq!(job_state(&words, (100, 200, 300, 400)), State::Done);
    assert_eq!(job_state(&words, (500, 200, 300, 400)), State::Running);
    assert_eq!(job_state(&[sized("Completed", 520.0, 150.0, 90.0, 12.0)], (500, 200, 300, 400)), State::Done);
    assert_eq!(job_state(&words, (900, 200, 100, 100)), State::Unknown);
}

#[test]
fn the_time_left_is_read_with_misread_digits_put_right() {
    let card = table(&[("TITANIUM", Some(516), Some(66), Some(66))]);
    assert_eq!(remaining_seconds(&card, (0, 0, 500, 500)), Some(57 * 60));
    let words = vec![
        word("VERBLEIBENDE", 10.0, 100.0),
        word("ZEIT", 110.0, 100.0),
        word("43m", 200.0, 100.0),
        word("57s", 240.0, 100.0),
        word("Ih", 600.0, 100.0),
        word("3m", 640.0, 100.0),
    ];
    assert_eq!(remaining_seconds(&words, (0, 0, 400, 400)), Some(43 * 60 + 57));
    assert_eq!(remaining_seconds(&words, (500, 0, 400, 400)), Some(3780));
    assert_eq!(remaining_seconds(&[word("GOLD", 10.0, 10.0)], (0, 0, 400, 400)), None);
    assert_eq!(
        remaining_seconds(&[word("2d", 10.0, 10.0), word("4H", 40.0, 10.0)], (0, 0, 400, 400)),
        Some(2 * 86400 + 4 * 3600)
    );
}

// ------------------------------------------------------------ digits

/// The digits of the test font, 5 × 7: the zero carries a slash.
fn shape(digit: char) -> [&'static str; 7] {
    match digit {
        '0' => [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."],
        '1' => ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
        '2' => [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
        '3' => ["####.", "....#", "....#", ".###.", "....#", "....#", "####."],
        '4' => ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
        '5' => ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
        '6' => [".###.", "#....", "#....", "####.", "#...#", "#...#", ".###."],
        '7' => ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."],
        '8' => [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
        _ => [".###.", "#...#", "#...#", ".####", "....#", "....#", ".###."],
    }
}

/// A cell with `text` drawn bright on dark, 4 pixels per dot, one empty dot between the digits.
fn drawn(text: &str) -> Gray {
    let scale = 4;
    let width = (text.len() * 6 + 2) * scale;
    let height = 9 * scale;
    let mut gray = vec![32u8; width * height];
    for (i, digit) in text.chars().enumerate() {
        for (row, line) in shape(digit).iter().enumerate() {
            for (col, dot) in line.chars().enumerate() {
                if dot != '#' {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = (1 + i * 6 + col) * scale + dx;
                        let y = (1 + row) * scale + dy;
                        gray[y * width + x] = 240;
                    }
                }
            }
        }
    }
    Gray { width, height, gray }
}

fn cell(material: &str, read: &str, text: &str) -> Cell {
    Cell { material: material.into(), column: 0, read: read.into(), crop: drawn(text) }
}

#[test]
fn zero_and_eight_are_learned_from_typed_values_and_told_apart() {
    let mut learned = Digits::default();
    let cells = [cell("Gold", "888", "808"), cell("Iron", "888", "800")];
    let typed = [("Gold".to_string(), Some(808.0), Some(1.0)), ("Iron".to_string(), Some(800.0), Some(1.0))];
    assert_eq!(learn_into(&mut learned, &cells, &typed), 6);
    assert_eq!(learned.get("0").len(), 3);
    assert_eq!(learned.get("8").len(), 3);
    let read: String =
        glyphs(Some(&drawn("0880")), Some(4)).iter().map(|v| classify(v, &learned).unwrap_or('?')).collect();
    assert_eq!(read, "0880");
    // Without patterns of both digits nothing is assigned.
    let mut only_eights = Digits::default();
    learn_into(&mut only_eights, &[cell("Gold", "888", "888")], &[("Gold".to_string(), Some(888.0), None)]);
    assert_eq!(classify(&glyphs(Some(&drawn("0")), Some(1))[0], &only_eights), None);
}

/// Digits as the shipped file would hold them, learned from drawn cells.
fn drawn_digits() -> Digits {
    let mut digits = Digits::default();
    let cells = [cell("Gold", "888", "808"), cell("Iron", "888", "800")];
    let typed = [("Gold".to_string(), Some(808.0), Some(1.0)), ("Iron".to_string(), Some(800.0), Some(1.0))];
    learn_into(&mut digits, &cells, &typed);
    digits
}

/// The digit a drawn `0` or `8` is told as, `?` where the digits do not decide.
fn told(text: &str, digits: &Digits) -> String {
    glyphs(Some(&drawn(text)), Some(text.len())).iter().map(|v| classify(v, digits).unwrap_or('?')).collect()
}

#[test]
fn the_shipped_digits_hold_every_digit_and_decide_a_zero_and_an_eight_for_a_new_player() {
    let shipped = Digits::shipped();
    for digit in "0123456789".chars() {
        assert!(shipped.get(&digit.to_string()).len() >= digits::DIGIT_MIN, "{digit}");
    }
    // A player with no file of his own: the shipped digits stand in his place.
    let nothing = Digits::default().completed_by(Digits::shipped());
    assert_eq!(nothing, *Digits::shipped());
    // Without them a new player has nothing that tells 0 from 8; with digits of the kind they tell it.
    let like_shipped = drawn_digits();
    assert_eq!(told("0880", &Digits::default()), "????");
    assert_eq!(told("0880", &Digits::default().completed_by(&like_shipped)), "0880");
}

#[test]
fn a_player_without_a_file_reads_with_the_shipped_digits_and_what_he_teaches_stays_his() {
    let root = std::env::temp_dir().join(format!("versekit-ziffern-{}", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("home")).expect("folder");
    let home = root.join("home").to_string_lossy().into_owned();
    let host = crate::paths::Host::new(
        crate::pypath::Flavor::native(),
        &[(crate::envvars::ENV_HOME, home.as_str())],
        &root.to_string_lossy(),
    );
    let paths = crate::paths::Paths::new(host);
    assert!(Digits::load(&paths).is_empty(), "the player has no digits of his own");
    assert!(Digits::shipped().count() >= 10 * digits::DIGIT_MIN, "the shipped digits are there");
    assert_eq!(Digits::load_all(&paths).count(), Digits::shipped().count(), "he reads with the shipped ones");
    // What he teaches is saved alone: the shipped digits never land in his file.
    let typed = [("Gold".to_string(), Some(808.0), Some(1.0)), ("Iron".to_string(), Some(800.0), Some(1.0))];
    assert_eq!(digits::learn(&paths, &[cell("Gold", "888", "808"), cell("Iron", "888", "800")], &typed), 6);
    assert_eq!(Digits::load(&paths).count(), 6);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_player_s_own_digits_win_over_the_shipped_ones() {
    let shipped = drawn_digits();
    // A player whose 0 and 8 are the other way round (a made-up fault of his typing): his digits stand alone and
    // tell the drawn digits as he taught them.
    let mut value = shipped.to_value();
    if let jsonio::Value::Object(top) = &mut value
        && let Some((_, jsonio::Value::Object(digits))) = top.iter_mut().find(|(k, _)| k == "ziffern")
    {
        let eight = digits.iter().find(|(k, _)| k == "8").map(|(_, v)| v.clone()).expect("eights");
        let zero = digits.iter().find(|(k, _)| k == "0").map(|(_, v)| v.clone()).expect("zeros");
        for (digit, patterns) in digits.iter_mut() {
            match digit.as_str() {
                "0" => *patterns = eight.clone(),
                "8" => *patterns = zero.clone(),
                _ => {}
            }
        }
    }
    let own = Digits::from_value(&value);
    assert_eq!(told("08", &shipped), "08");
    assert_eq!(told("08", &own.clone().completed_by(&shipped)), "80", "his own digits are not outvoted");
    assert_eq!(own.clone().completed_by(&shipped).get("0"), own.get("0"));
    // A digit he has too few patterns of is completed by the shipped ones.
    let mut thin = Digits::default();
    thin.add("0", vec![1.0, 0.0]);
    let thin = thin.completed_by(&shipped);
    assert_eq!(thin.get("0").len(), 1 + shipped.get("0").len());
}

#[test]
fn a_whole_cell_is_read_from_learned_digits_and_an_unknown_digit_is_not_guessed() {
    let mut learned = Digits::default();
    for text in ["1234", "5678", "9012", "3456", "7890"] {
        let typed = [("Gold".to_string(), Some(text.parse::<f64>().unwrap_or(0.0)), Some(1.0))];
        learn_into(&mut learned, &[cell("Gold", text, text)], &typed);
    }
    assert_eq!(read_cell(&drawn("3051"), &learned, ""), Some(3051));
    let without_three = Digits::from_value(&{
        let mut value = learned.to_value();
        if let jsonio::Value::Object(top) = &mut value
            && let Some((_, jsonio::Value::Object(digits))) = top.iter_mut().find(|(k, _)| k == "ziffern")
        {
            digits.retain(|(k, _)| k != "3");
        }
        value
    });
    assert_eq!(read_cell(&drawn("3051"), &without_three, ""), None);
    let ones = Digits::from_value(
        &jsonio::loads(&format!(
            r#"{{"ziffern": {{"1": {}}}}}"#,
            jsonio::dumps(learned.to_value().get("ziffern").and_then(|z| z.get("1")).expect("ones"), None, false)
        ))
        .expect("json"),
    );
    assert_eq!(read_cell(&drawn("3"), &ones, ""), None);
    let cells = [cell("Gold", "888", "808"), cell("Iron", "888", "800")];
    assert_eq!(learn_into(&mut learned.clone(), &cells, &[("Gold".to_string(), Some(12.0), Some(1.0))]), 0);
    assert_eq!(
        learn_into(
            &mut learned.clone(),
            &cells,
            &[("Gold".to_string(), Some(123.0), Some(1.0)), ("Gold".to_string(), Some(456.0), Some(1.0))]
        ),
        0
    );
}

#[test]
fn at_most_forty_patterns_stay_per_digit() {
    let mut learned = Digits::default();
    for _ in 0..45 {
        learned.add("7", vec![1.0]);
    }
    assert_eq!(learned.get("7").len(), digits::DIGIT_KEEP);
}

/// A picture of the tests: one grey value per pixel, enlarged by taking the nearest pixel.
struct GrayPicture {
    width: i64,
    height: i64,
    gray: Vec<u8>,
}

impl Picture for GrayPicture {
    fn size(&self) -> (i64, i64) {
        (self.width, self.height)
    }

    fn scaled(&self, area: Area, scale: f64, _mode: Mode) -> Option<(usize, usize, Vec<u8>)> {
        let tw = ((area.2 as f64 * scale) as usize).max(1);
        let th = ((area.3 as f64 * scale) as usize).max(1);
        let mut out = Vec::with_capacity(tw * th * 4);
        for y in 0..th {
            for x in 0..tw {
                let sx = area.0 as usize + (x * area.2 as usize) / tw;
                let sy = area.1 as usize + (y * area.3 as usize) / th;
                let g = self.gray[sy * self.width as usize + sx];
                out.extend_from_slice(&[g, g, g, 255]);
            }
        }
        Some((tw, th, out))
    }
}

#[test]
fn a_confusable_value_is_confirmed_at_the_learned_digits_of_the_picture() {
    let index = Index::new(&["Gold".to_string()], |_| false);
    // The picture: the quality cell of the row Gold shows 508, the recognition reads 588 in every reading.
    let digits_cell = drawn("508");
    let (width, height) = (400usize, 60usize);
    let mut gray = vec![32u8; width * height];
    for y in 0..digits_cell.height {
        for x in 0..digits_cell.width {
            gray[(10 + y) * width + 100 + x] = digits_cell.gray[y * digits_cell.width + x];
        }
    }
    let picture = GrayPicture { width: width as i64, height: height as i64, gray };
    let words = vec![
        sized("Gold", 0.0, 10.0, 40.0, digits_cell.height as f64),
        sized("588", 100.0, 10.0, digits_cell.width as f64, digits_cell.height as f64),
        sized("122", 250.0, 10.0, 30.0, digits_cell.height as f64),
    ];
    let mut learned = Digits::default();
    let typed = [("Gold".to_string(), Some(808.0), None), ("Iron".to_string(), Some(800.0), None)];
    learn_into(&mut learned, &[cell("Gold", "888", "808"), cell("Iron", "888", "800")], &typed);
    for text in ["1234", "5678", "9012"] {
        learn_into(&mut learned, &[cell("Gold", text, text)], &[("Gold".to_string(), text.parse().ok(), None)]);
    }
    let passes = vec![words.clone(), words];
    let checks = Checks {
        confirm: Some(confirmer(&picture, &passes, &learned, &index, None)),
        reread: Some(rereader(&picture, &passes, &learned, &index, None)),
    };
    let merged = merge_passes(&passes, &index, None, &checks, false);
    assert_eq!(merged.found, found(&[("Gold", 508, 122)]));
    // Counter-check: without learned digits the value stays unsure.
    let none = Digits::default();
    let checks = Checks { confirm: Some(confirmer(&picture, &passes, &none, &index, None)), reread: None };
    assert!(merge_passes(&passes, &index, None, &checks, false).found.is_empty());
}

/// Digits of every kind learned from drawn cells.
fn every_digit() -> Digits {
    let mut learned = Digits::default();
    let typed = [("Gold".to_string(), Some(808.0), None), ("Iron".to_string(), Some(800.0), None)];
    learn_into(&mut learned, &[cell("Gold", "888", "808"), cell("Iron", "888", "800")], &typed);
    for text in ["1234", "5678", "9012", "3456", "7890"] {
        learn_into(&mut learned, &[cell("Gold", text, text)], &[("Gold".to_string(), text.parse().ok(), None)]);
    }
    learned
}

/// Levski, 22.11.2026: the terminal shows Borase at 584, every reading read only `84` (the frame of the word left
/// the 5 out), and the check at the learned digits looked at the frame of the word alone, so `84` stood as sure.
/// The cell is read over the width of its column: the 5 belongs to it.
#[test]
fn a_digit_outside_the_frame_of_the_word_is_read_over_the_width_of_the_column() {
    let index = Index::new(&["Borase".to_string()], |_| false);
    let quality = drawn("584");
    let h = quality.height as f64;
    let (width, height) = (400usize, 100usize);
    let mut gray = vec![32u8; width * height];
    for y in 0..quality.height {
        for x in 0..quality.width {
            gray[(50 + y) * width + 100 + x] = quality.gray[y * quality.width + x];
        }
    }
    let picture = GrayPicture { width: width as i64, height: height as i64, gray };
    // One digit of the test font is 24 pixels wide: the word `84` begins where the 8 does.
    let words = vec![
        sized("UALITAT", 110.0, 0.0, 60.0, h),
        sized("AUSBEUTE", 235.0, 0.0, 60.0, h),
        sized("Borase", 0.0, 50.0, 40.0, h),
        sized("84", 124.0, 50.0, quality.width as f64 - 24.0, h),
        sized("21", 255.0, 50.0, 30.0, h),
    ];
    let learned = every_digit();
    let passes = vec![words.clone(), words.clone(), words.clone(), words];
    let checks = Checks {
        confirm: Some(confirmer(&picture, &passes, &learned, &index, None)),
        reread: Some(rereader(&picture, &passes, &learned, &index, None)),
    };
    let merged = merge_passes(&passes, &index, None, &checks, true);
    assert_eq!(merged.found, found(&[("Borase", 584, 21)]), "never 84 as sure");
    assert!(merged.unsure.is_empty(), "{merged:?}");
}

/// A quality with fewer places than a quality can plausibly have (`53` of 553: the first digit lost) is never
/// sure, also where no 0 or 8 asks for a check; not even as the guess of an unsure row.
#[test]
fn a_quality_too_short_to_be_plausible_stays_unsure() {
    let index = index_of(&["Gold", "Bexalite"]);
    let reading = table(&[("BEXALITE", Some(312), Some(171), None), ("GOLD", Some(53), Some(17), None)]);
    let passes = vec![reading.clone(), reading.clone(), reading];
    let merged = merge_passes(&passes, &index, None, &Checks::default(), true);
    assert_eq!(merged.unsure, vec!["Gold"]);
    assert_eq!(as_text(&merged.found, &index), "Bexalite 312 171 cSCU\nGold ? 17 cSCU");
    assert!(!plausible_quality(53) && !plausible_quality(1001) && plausible_quality(302) && plausible_quality(1000));
}

#[test]
fn a_cell_no_reading_gave_a_number_in_is_read_at_its_place_from_the_learned_digits() {
    let index = Index::new(&["Gold".to_string()], |_| false);
    let (quality, amount) = (drawn("508"), drawn("122"));
    let h = quality.height as f64;
    let (width, height) = (400usize, 100usize);
    let mut gray = vec![32u8; width * height];
    for (cell, left) in [(&quality, 100usize), (&amount, 250usize)] {
        for y in 0..cell.height {
            for x in 0..cell.width {
                gray[(50 + y) * width + left + x] = cell.gray[y * cell.width + x];
            }
        }
    }
    let picture = GrayPicture { width: width as i64, height: height as i64, gray };
    // The heads give the columns; the row reads the quality, but no reading gave a number at the yield.
    let words = vec![
        sized("UALITAT", 110.0, 0.0, 60.0, h),
        sized("AUSBEUTE", 260.0, 0.0, 60.0, h),
        sized("Gold", 0.0, 50.0, 40.0, h),
        sized("508", 100.0, 50.0, quality.width as f64, h),
    ];
    let mut learned = Digits::default();
    let typed = [("Gold".to_string(), Some(808.0), None), ("Iron".to_string(), Some(800.0), None)];
    learn_into(&mut learned, &[cell("Gold", "888", "808"), cell("Iron", "888", "800")], &typed);
    for text in ["1234", "5678", "9012"] {
        learn_into(&mut learned, &[cell("Gold", text, text)], &[("Gold".to_string(), text.parse().ok(), None)]);
    }
    let passes = vec![words.clone(), words.clone()];
    fn checks<'a>(picture: &'a GrayPicture, passes: &'a [Vec<Word>], learned: &'a Digits, index: &Index) -> Checks<'a> {
        Checks {
            confirm: Some(confirmer(picture, passes, learned, index, None)),
            reread: Some(rereader(picture, passes, learned, index, None)),
        }
    }
    let merged = merge_passes(&passes, &index, None, &checks(&picture, &passes, &learned, &index), false);
    assert_eq!(merged.found, found(&[("Gold", 508, 122)]), "the yield is read where it stands");
    // Counter-check: an empty place stays empty, and without learned digits nothing is read.
    let blank = GrayPicture { width: width as i64, height: height as i64, gray: vec![32u8; width * height] };
    assert!(merge_passes(&passes, &index, None, &checks(&blank, &passes, &learned, &index), false).found.is_empty());
    let none = Digits::default();
    assert!(merge_passes(&passes, &index, None, &checks(&picture, &passes, &none, &index), false).found.is_empty());
}

/// Storage locations as the list of places writes them.
fn places(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

const PLACES: [&str; 5] =
    ["Area18", "ARC-L1 Wide Forest Station", "HUR-L1 Green Glade Station", "Levski", "Seraphim Station"];

/// The top of the terminal as the recognition reads it: the small system line, the name of the station in big
/// letters (`name`, one word per entry), the head of the profile under it and the list of materials below.
fn terminal_top(name: &[&str], profile: &str) -> Vec<Word> {
    let mut words = vec![sized("//", 1000.0, 300.0, 12.0, 9.0), sized("RAFFINERIESYSTEM", 1016.0, 300.0, 110.0, 9.0)];
    let mut x = 1000.0;
    for part in name {
        let w = 16.0 * part.chars().count() as f64;
        words.push(sized(part, x, 318.0, w, 22.0));
        x += w + 12.0;
    }
    // The heading of the job card on the right stands in the same row.
    words.push(sized("RAFFINERIEAUFTRÄGE", 1450.0, 320.0, 150.0, 18.0));
    words.push(sized("STATION", 1000.0, 356.0, 50.0, 12.0));
    words.push(sized(profile, 1056.0, 356.0, 50.0, 12.0));
    words.push(sized("//", 1000.0, 380.0, 12.0, 9.0));
    words.push(sized("MATERIALSPEZIALISIERUNGEN", 1016.0, 380.0, 170.0, 9.0));
    words.push(sized("LEVSKI", 1000.0, 400.0, 40.0, 9.0));
    words
}

#[test]
fn the_name_over_the_station_profile_is_the_place_from_the_list() {
    let list = places(&PLACES);
    let top = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL");
    assert_eq!(station(&top, &list).as_deref(), Some("ARC-L1 Wide Forest Station"));
    // The English terminal, letters misread and words cut otherwise: still the same place, as the list writes it.
    let misread = terminal_top(&["arc-Ll", "WlDE F0REST", "STATI0N"], "PROFILE");
    assert_eq!(station(&misread, &list).as_deref(), Some("ARC-L1 Wide Forest Station"));
    let joined = terminal_top(&["ARC-L1WIDEFOREST", "STATION"], "PR0FIL");
    assert_eq!(station(&joined, &list).as_deref(), Some("ARC-L1 Wide Forest Station"), "PR0FIL still holds PROFI");
    // A row below the head (the list of materials names Levski) and the row of the head count not.
    assert_eq!(station(&terminal_top(&["SERAPHIM", "STATION"], "PROFIL"), &list).as_deref(), Some("Seraphim Station"));
}

#[test]
fn without_a_sure_hit_there_is_no_station() {
    let list = places(&PLACES);
    // No head of the profile read: the name alone is not enough.
    let no_head: Vec<Word> = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL")
        .into_iter()
        .filter(|w| w.t != "PROFIL")
        .collect();
    assert_eq!(station(&no_head, &list), None);
    // A station the list does not know, part of a name, or a misread letter that is no lookalike.
    assert_eq!(station(&terminal_top(&["CRU-L1", "AMBITIOUS", "DREAM", "STATION"], "PROFIL"), &list), None);
    assert_eq!(station(&terminal_top(&["WIDE", "FOREST", "STATION"], "PROFIL"), &list), None);
    assert_eq!(station(&terminal_top(&["ARC-L1", "WIDE", "FOREXT", "STATION"], "PROFIL"), &list), None);
    // Two places in big letters above the head: not sure.
    let mut two = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL");
    two.push(sized("LEVSKI", 1000.0, 270.0, 96.0, 22.0));
    assert_eq!(station(&two, &list), None);
    // Two heads with another place over each: not sure either.
    let mut twice = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL");
    twice.extend(terminal_top(&["SERAPHIM", "STATION"], "PROFILE").into_iter().map(|w| Word { y: w.y + 500.0, ..w }));
    assert_eq!(station(&twice, &list), None);
    // The same row far above the head counts not: ten heights of the head at most.
    let far: Vec<Word> = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL")
        .into_iter()
        .map(|w| if w.y == 318.0 { Word { y: 200.0, ..w } } else { w })
        .collect();
    assert_eq!(station(&far, &list), None);
    // Without a list of places nothing is read; a short name in the list hits nothing by chance.
    assert_eq!(station(&terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL"), &[]), None);
    assert_eq!(station(&terminal_top(&["ARC", "L1"], "PROFIL"), &places(&["ARC"])), None);
}

#[test]
fn only_the_biggest_writing_above_the_head_is_the_name() {
    let list = places(&PLACES);
    // A place in a small line over the name: the name in big letters wins.
    let mut small = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL");
    small.push(sized("LEVSKI", 1000.0, 285.0, 40.0, 9.0));
    assert_eq!(station(&small, &list).as_deref(), Some("ARC-L1 Wide Forest Station"));
    // The station is not in the list: the small line does not stand in for it.
    let mut unknown = terminal_top(&["CRU-L1", "AMBITIOUS", "DREAM", "STATION"], "PROFIL");
    unknown.push(sized("LEVSKI", 1000.0, 285.0, 40.0, 9.0));
    assert_eq!(station(&unknown, &list), None);
}

#[test]
fn a_spot_read_twice_and_stray_strokes_still_give_the_name() {
    let list = places(&PLACES);
    // The recognition gave one spot of the name in two spellings, the wrong one first, and the head twice.
    let mut doubled = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL");
    let wide = doubled.iter().position(|w| w.t == "WIDE").expect("WIDE");
    doubled.insert(wide, Word { t: "WIOE".into(), ..doubled[wide].clone() });
    doubled.push(sized("pROFlL", 1056.0, 356.0, 50.0, 12.0));
    assert_eq!(station(&doubled, &list).as_deref(), Some("ARC-L1 Wide Forest Station"));
    // A stroke standing alone or a mark at the end of a word is no letter.
    let strokes = terminal_top(&["ARC-L1", "|", "WIDE", "FOREST", "STATION!"], "PROFIL");
    assert_eq!(station(&strokes, &list).as_deref(), Some("ARC-L1 Wide Forest Station"));
    // A 5 read as S, a | at the front of a word as I.
    let lagrange = places(&["CRU-L5 Wide Station"]);
    assert_eq!(
        station(&terminal_top(&["CRU-LS", "W|DE", "STATI0N"], "PROFIL"), &lagrange).as_deref(),
        Some("CRU-L5 Wide Station")
    );
}

#[test]
fn a_name_inside_a_longer_one_of_the_same_row_counts_not() {
    let list = places(&["ARC-L1 Wide Forest Station", "Wide Forest Station"]);
    let top = terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL");
    assert_eq!(station(&top, &list).as_deref(), Some("ARC-L1 Wide Forest Station"));
    // Two names spelled alike by the lookalikes are not sure either.
    let alike = places(&["ARC-L1 Wide Forest Station", "ARC-LI Wide Forest Station"]);
    assert_eq!(station(&top, &alike), None);
}

#[test]
fn every_job_of_a_reading_carries_the_station_above_it() {
    let words: Vec<Word> =
        two_cards().into_iter().chain(terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL")).collect();
    let index = index_of(&["Gold", "Tungsten", "Iron", "Torite"]).with_places(&places(&PLACES));
    let mut ocr = FakeOcr { words: words.clone(), calls: 0 };
    let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
    assert_eq!(jobs.len(), 2);
    assert!(jobs.iter().all(|j| j.station == "ARC-L1 Wide Forest Station"), "{jobs:?}");
    assert_eq!(jobs[0].text, "Gold 553 122 cSCU\nTungsten 531 234 cSCU", "the lines stay as they were");
    // Counter-check: an index without places reads no station.
    let mut ocr = FakeOcr { words, calls: 0 };
    let (jobs, _) = read_image(
        (5120, 1440),
        None,
        &mut ocr,
        &index_of(&["Gold", "Tungsten", "Iron", "Torite"]),
        &Digits::default(),
        None,
    )
    .expect("read");
    assert!(jobs.iter().all(|j| j.station.is_empty()));
}

/// A row of the set-up card: name, quality, quantity and yield (`None`: the cell shows `--`).
type SetupRow<'a> = (&'a str, Int, Int, Option<Int>);

/// The set-up card of the English terminal as the recognition reads it: the heads `QUALITY QTY <yield> REFINE`
/// (`heads` false leaves the row of heads out), then one row per entry.
fn setup_card(yield_head: &str, heads: bool, values: &[SetupRow]) -> Vec<Word> {
    let mut words = Vec::new();
    if heads {
        words.extend([
            sized("MATERIALS", 1000.0, 400.0, 60.0, 9.0),
            sized("SELECTED", 1065.0, 400.0, 55.0, 9.0),
            sized("QUALITY", 1180.0, 400.0, 45.0, 9.0),
            sized("QTY", 1250.0, 400.0, 22.0, 9.0),
            sized(yield_head, 1300.0, 400.0, 35.0, 9.0),
            sized("REFINE", 1360.0, 400.0, 40.0, 9.0),
        ]);
    }
    for (i, (name, quality, quantity, yield_)) in values.iter().enumerate() {
        let y = 440.0 + i as f64 * 40.0;
        words.push(sized(name, 1030.0, y, 70.0, 12.0));
        words.push(sized("(ORE)", 1105.0, y, 35.0, 12.0));
        words.push(sized(&quality.to_string(), 1190.0, y + 2.0, 18.0, 9.0));
        words.push(sized(&quantity.to_string(), 1252.0, y + 2.0, 24.0, 9.0));
        match yield_ {
            Some(value) => words.push(sized(&value.to_string(), 1308.0, y + 2.0, 18.0, 9.0)),
            None => words.push(sized("--", 1312.0, y + 2.0, 10.0, 9.0)),
        }
    }
    words
}

const SETUP: [SetupRow; 3] =
    [("TUNGSTEN", 363, 947, Some(452)), ("IRON", 664, 246, Some(115)), ("GOLD", 553, 42, None)];

#[test]
fn an_english_head_of_the_yield_read_with_wrong_letters_still_finds_the_table() {
    let index = index_of(&["Gold", "Tungsten", "Iron"]);
    for head in ["YIELD", "YIELO", "YtELD", "YlELD", "Y1ELD", "YiELD"] {
        let words = setup_card(head, true, &SETUP);
        assert_eq!(find_tables(&words, 5120, 1440).len(), 1, "{head}");
        let mut ocr = FakeOcr { words, calls: 0 };
        let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
        assert_eq!(
            jobs.iter().map(|j| j.text.as_str()).collect::<Vec<_>>(),
            ["Tungsten 363 452 cSCU\nIron 664 115 cSCU\nGold 553 ? cSCU"],
            "{head}: the quantity stays out of the yield"
        );
    }
    // The head of the processing card names the yield left of the quality (`MATERIALS YIELDED`): that is no column
    // of the yield.
    let processing = rows(&[
        sized("MATERIALS", 1000.0, 400.0, 60.0, 9.0),
        sized("YIELDED", 1065.0, 400.0, 50.0, 9.0),
        sized("(CSCU)", 1120.0, 400.0, 40.0, 9.0),
        sized("QUALITY", 1180.0, 400.0, 45.0, 9.0),
        sized("YIELD", 1250.0, 400.0, 35.0, 9.0),
        sized("TO", 1300.0, 400.0, 14.0, 9.0),
        sized("DO", 1316.0, 400.0, 14.0, 9.0),
        sized("DONE", 1350.0, 400.0, 30.0, 9.0),
    ]);
    let heads = header_columns(&processing).expect("heads");
    assert_eq!(heads[..2], [1202.5, 1267.5]);
    // Counter-check: neither the German heads nor words of the screen that are no head become a yield.
    assert_eq!(find_tables(&cut_heads(true), 5120, 1440).len(), 1);
    for other in ["FIELD", "SHIELD", "YELLOW"] {
        assert!(find_tables(&setup_card(other, true, &SETUP), 5120, 1440).is_empty(), "{other}");
    }
}

#[test]
fn a_head_read_in_one_reading_holds_for_the_readings_without_it() {
    let index = index_of(&["Gold", "Tungsten", "Iron"]);
    let with_heads = setup_card("YIELD", true, &SETUP);
    let without = setup_card("YIELD", false, &SETUP);
    let passes = vec![with_heads, without.clone(), without.clone(), without];
    let merged = merge_passes(&passes, &index, None, &Checks::default(), true);
    assert_eq!(
        merged.found,
        vec![
            ("Tungsten".to_string(), Some(363), Some(452)),
            ("Iron".to_string(), Some(664), Some(115)),
            ("Gold".to_string(), Some(553), None),
        ]
    );
    // Only Gold, whose yield shows `--`, stays unsure; without guessing it stays out.
    assert_eq!(merged.unsure, ["Gold"]);
    let sure = merge_passes(&passes, &index, None, &Checks::default(), false);
    assert_eq!(sure.found, found(&[("Tungsten", 363, 452), ("Iron", 664, 115)]));
}

#[test]
fn a_reading_with_the_head_of_the_yield_wins_over_one_that_only_read_the_quantity() {
    let index = index_of(&["Gold", "Tungsten", "Iron"]);
    // The first reading missed the head of the yield and takes the head right of the quantity (REFINE) for it.
    let quantity_only: Vec<Word> = setup_card("YIELD", true, &SETUP).into_iter().filter(|w| w.t != "YIELD").collect();
    let with_heads = setup_card("YIELD", true, &SETUP);
    let without = setup_card("YIELD", false, &SETUP);
    let passes = vec![quantity_only, with_heads, without.clone(), without];
    let merged = merge_passes(&passes, &index, None, &Checks::default(), false);
    assert_eq!(merged.found, found(&[("Tungsten", 363, 452), ("Iron", 664, 115)]));
    assert_eq!(merged.unsure, ["Gold"]);
}

#[test]
fn heads_of_another_reading_are_taken_over_only_where_quality_and_yield_agree() {
    // The same table: the head of the quantity the first reading lost comes over.
    let mut heads = vec![100.0, 200.0, 300.0];
    add_missed_heads(&mut heads, &[101.0, 199.0, 150.0, 300.0]);
    assert_eq!(heads, [100.0, 200.0, 300.0, 150.0], "150 is a column of its own, 300 is there already");
    // Another part of the picture (its yield head lies far off) or another quality head: nothing comes over.
    let mut elsewhere = vec![100.0, 200.0];
    add_missed_heads(&mut elsewhere, &[100.0, 320.0, 400.0]);
    assert_eq!(elsewhere, [100.0, 200.0]);
    let mut shifted = vec![100.0, 200.0];
    add_missed_heads(&mut shifted, &[160.0, 200.0, 400.0]);
    assert_eq!(shifted, [100.0, 200.0]);
    // Too few heads on either side: nothing to compare, nothing changes.
    let mut few = vec![100.0];
    add_missed_heads(&mut few, &[100.0, 200.0, 400.0]);
    assert_eq!(few, [100.0]);
}

#[test]
fn a_reading_that_lost_the_head_of_the_quantity_does_not_give_its_numbers_to_the_yield() {
    let index = index_of(&["Gold", "Tungsten", "Iron"]);
    // The head of the quantity (`QTY`) is read in the first reading only; the others keep the head of the yield and
    // would take the numbers of the quantity, which lie nearer to the yield than to the quality, for the yield.
    let full = setup_card("YIELD", true, &SETUP);
    let lost: Vec<Word> = full.iter().filter(|w| w.t != "QTY").cloned().collect();
    // The reading with all heads is not the first: the richest heads count, not the first that name the yield.
    let passes = vec![lost.clone(), full.clone(), lost.clone(), lost.clone()];
    let merged = merge_passes(&passes, &index, None, &Checks::default(), true);
    assert_eq!(
        merged.found,
        vec![
            ("Tungsten".to_string(), Some(363), Some(452)),
            ("Iron".to_string(), Some(664), Some(115)),
            ("Gold".to_string(), Some(553), None),
        ]
    );
    // The columns: the quantity stays a column of its own, so its numbers fall into no slot of the yield.
    let heads = shared_heads(&passes, None).expect("heads");
    let columns = table_columns_with(&rows(&lost), &material_rows(&rows(&lost), &index), Some(&heads));
    assert_eq!(columns.len(), 4, "{columns:?}");
}

/// A recognition whose search over the whole picture reads `search` and whose readings of a table read `parts`.
struct SearchAndParts {
    search: Vec<Word>,
    parts: Vec<Word>,
    calls: usize,
}

impl Ocr for SearchAndParts {
    fn read(&mut self, jobs: &[Job]) -> Result<Vec<Vec<Word>>, ScanError> {
        self.calls += 1;
        let words = if self.calls == 1 { &self.search } else { &self.parts };
        Ok(jobs.iter().map(|j| inside(j.area, words)).collect())
    }
}

#[test]
fn heads_only_the_search_read_hold_for_the_readings_of_the_table() {
    let index = index_of(&["Gold", "Tungsten", "Iron"]);
    let mut ocr = SearchAndParts {
        search: setup_card("YIELD", true, &SETUP),
        parts: setup_card("YIELD", false, &SETUP),
        calls: 0,
    };
    let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
    assert_eq!(ocr.calls, 2);
    assert_eq!(
        jobs.iter().map(|j| j.text.as_str()).collect::<Vec<_>>(),
        ["Tungsten 363 452 cSCU\nIron 664 115 cSCU\nGold 553 ? cSCU"]
    );
}

#[test]
fn three_columns_of_numbers_without_heads_give_no_yield() {
    let index = index_of(&["Gold", "Tungsten", "Iron"]);
    // Quality, quantity and yield, or quality, yield and to do: without heads the second column is not sure.
    let without = setup_card("YIELD", false, &SETUP);
    let parsed = parse_rows(&rows(&without), &index);
    assert_eq!(
        parsed.iter().map(|r| (r.quality, r.amount)).collect::<Vec<_>>(),
        [(Some(363), None), (Some(664), None), (Some(553), None)]
    );
    // A head of the quantity with a head of the yield the reading cannot name: the head right of the quantity is
    // the yield.
    let unnamed = setup_card("Y|EL0", true, &SETUP);
    let parsed = parse_rows(&rows(&unnamed), &index);
    assert_eq!(parsed.iter().map(|r| r.amount).collect::<Vec<_>>(), [Some(452), Some(115), None]);
    let german: Vec<Word> = setup_card("XX", true, &SETUP)
        .into_iter()
        .map(|w| if w.t == "QTY" { Word { t: "ANZ.".into(), ..w } } else { w })
        .collect();
    assert_eq!(parse_rows(&rows(&german), &index)[0].amount, Some(452));
}

#[test]
fn a_slashed_zero_is_a_zero() {
    assert_eq!(number("53ø", false), Some(530));
    assert_eq!(number("1Ø4", false), Some(104));
    assert_eq!(number("øø", true), Some(0));
    assert_eq!(number("ø", false), None);
    // The symbol in front of a name read as Ø is no number and no part of the name.
    let index = index_of(&["Tungsten"]);
    let row = rows(&[
        sized("Ø", 1000.0, 440.0, 9.0, 12.0),
        sized("TUNGSTEN", 1030.0, 440.0, 70.0, 12.0),
        sized("53ø", 1190.0, 442.0, 18.0, 9.0),
        sized("1431", 1252.0, 442.0, 24.0, 9.0),
    ]);
    let found = material_rows(&row, &index);
    assert_eq!(found[0].material, "Tungsten");
    assert_eq!(found[0].numbers.iter().map(|(_, v)| *v).collect::<Vec<_>>(), [530, 1431]);
}

#[test]
fn a_zero_read_as_e_and_an_eight_read_as_a_leading_zero_are_put_right() {
    // The slashed zero read as `e`, an 8 read as a zero in front: no value of the terminal begins with 0.
    assert_eq!(number("33e", false), Some(330));
    assert_eq!(number("074", false), Some(874));
    assert_eq!(number("e74", false), Some(874));
    // A single zero stays; without a real digit `e` is no digit, and a name with `e` ends no name.
    assert_eq!(number("0", false), Some(0));
    assert_eq!(number("see", true), None);
    assert_eq!(number("ee", true), None);
    // The value put right counts only when confirmed, as every 0 and 8.
    assert!(needs_confirm(number("074", false)));
    // Only a 0 the recognition read as a digit is an 8: a letter in front stays the stroke or frame it was.
    assert_eq!(number("O122", false), Some(122));
    assert_eq!(number("Q553", false), Some(553));
    assert_eq!(number("D553", false), Some(553));
    assert_eq!(number("Ø553", false), Some(553));
    assert_eq!(number("0553", false), Some(8553));
}

#[test]
fn a_name_cut_short_is_the_one_material_it_begins() {
    let index = index_of(&["Hephaestanite", "Tungsten", "Taraxium"]);
    assert_eq!(match_material("HEPH (RAW)", &index).as_deref(), Some("Hephaestanite"));
    assert_eq!(match_material("e HEPH [RAW]", &index).as_deref(), Some("Hephaestanite"));
    assert_eq!(match_material("TUNGS", &index).as_deref(), Some("Tungsten"));
    // Two materials begin so, or too few letters: none.
    assert_eq!(match_material("TARA", &index), None);
    assert_eq!(match_material("HEP", &index), None);
    assert_eq!(match_material("INERT MATERIALS", &index), None);
    assert_eq!(match_material("TOTAL COST", &index), None);
    // A further word longer than the kind is no part of a name cut short; the kind is.
    assert_eq!(match_material("TUNGS MATERIALS", &index), None);
    assert_eq!(match_material("TUNGS ORE", &index).as_deref(), Some("Tungsten"));
}

#[test]
fn a_name_read_with_mistaken_characters_is_its_material_when_one_leads_clearly() {
    let ores = [
        "Agricium",
        "Aluminum",
        "Beryl",
        "Bexalite",
        "Borase",
        "Copper",
        "Corundum",
        "Gold",
        "Hephaestanite",
        "Iron",
        "Laranite",
        "Quantainium",
        "Quartz",
        "Taranite",
        "Tin",
        "Titanium",
        "Tungsten",
    ];
    let index = index_of(&ores);
    // Letters and digits the recognition mistakes for one another, and `rn` read for `m`.
    assert_eq!(match_material("lR0N", &index).as_deref(), Some("Iron"));
    assert_eq!(match_material("e lR0N", &index).as_deref(), Some("Iron"));
    assert_eq!(match_material("T1N", &index).as_deref(), Some("Tin"));
    assert_eq!(match_material("CORUNDURN", &index).as_deref(), Some("Corundum"));
    assert_eq!(match_material("C0RUNDURN", &index).as_deref(), Some("Corundum"));
    assert_eq!(match_material("TlTAN1UM", &index).as_deref(), Some("Titanium"));
    assert_eq!(match_material("8ERYL", &index).as_deref(), Some("Beryl"));
    // More than 15 % wrong after that: none, not a guess.
    assert_eq!(match_material("lR0NXX", &index), None);
    assert_eq!(match_material("T1", &index), None);
    // What is no material stays none.
    for text in ["INERT MATERIALS", "TOTAL COST", "VERBLEIBENDE ZEIT", "AUSBEUTE", "QUAL1TAT", "MENGE", "5CU", "xx"] {
        assert_eq!(match_material(text, &index), None, "{text}");
    }
}

#[test]
fn a_name_that_is_two_materials_with_their_lookalikes_made_the_same_is_none() {
    // Two materials that only a mistakable character tells apart: the reading leaves the line empty.
    let index = index_of(&["Boron", "8oron", "Iron"]);
    assert_eq!(match_material("B0R0N", &index), None);
    // Two materials equally near: none either.
    let index = index_of(&["Larinite", "Laranite"]);
    assert_eq!(match_material("LAR4N1TE", &index), None);
    // One clearly nearer is taken.
    assert_eq!(match_material("LAR1N1TX", &index).as_deref(), Some("Larinite"));
}

#[test]
fn the_station_is_read_also_when_no_table_was_found() {
    let index = index_of(&["Gold"]).with_places(&places(&PLACES));
    let mut ocr = FakeOcr { words: terminal_top(&["ARC-L1", "WIDE", "FOREST", "STATION"], "PROFIL"), calls: 0 };
    let (jobs, _) = read_image((5120, 1440), None, &mut ocr, &index, &Digits::default(), None).expect("read");
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].station, "ARC-L1 Wide Forest Station");
    assert!(jobs[0].text.is_empty() && jobs[0].materials.is_empty() && jobs[0].state == State::Unknown);
    // Without a station and without a table there is no job.
    let mut nothing = FakeOcr { words: vec![word("HANGAR", 10.0, 10.0)], calls: 0 };
    assert!(read_image((5120, 1440), None, &mut nothing, &index, &Digits::default(), None).expect("read").0.is_empty());
}
