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

use super::*;
use crate::testdir;

const SHIPPED: &str = SHIPPED_TEMPLATES;
const PICTURES: &str = include_str!("../../tests/data/signatur-pruefbilder.json");

fn shipped() -> Templates {
    let mut known = Templates::default();
    known.add_text(SHIPPED);
    known
}

/// The same templates for both grey images.
fn both(known: &Templates) -> ByVariant<Templates> {
    ByVariant::both(known.clone())
}

/// The possible values the pictures need: the numbers of their keys and some others of the same length.
fn values() -> Vec<u64> {
    let mut values: Vec<u64> = pictures().iter().map(|(n, _)| *n).collect();
    values.extend([4_000, 8_000, 12_680, 16_980, 17_200, 2_010, 3_100, 19_375]);
    values.sort();
    values.dedup();
    values
}

mod golem3440;
mod gray;
mod own_files;
mod own_quality;
mod sc50_hud;

/// The crops of a test file by their keys.
fn images_of(text: &str) -> Vec<(String, Gray)> {
    let file = jsonio::loads(text).unwrap();
    let Some(Value::Object(images)) = file.get("bilder") else { panic!("bilder") };
    images
        .iter()
        .map(|(key, raster)| {
            let Value::Array(rows) = raster else { panic!("rows") };
            let h = rows.len();
            let mut data = Vec::new();
            let mut w = 0;
            for row in rows {
                let Value::Array(row) = row else { panic!("row") };
                w = row.len();
                for v in row {
                    let Value::Int(v) = v else { panic!("int") };
                    data.push(v.parse::<u8>().unwrap());
                }
            }
            (key.clone(), Gray::new(w, h, data))
        })
        .collect()
}

/// The number a key of a test file stands for (`16,000#s1` is 16000).
fn number_of(key: &str) -> u64 {
    key.split('#').next().unwrap().chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap()
}

/// Real crops around the scan signature (green channel) with their right number: small and large type.
fn pictures() -> Vec<(u64, Gray)> {
    images_of(PICTURES).into_iter().map(|(key, raster)| (number_of(&key), raster)).collect()
}

/// BGRA bytes of a larger frame: noise ground, the crop in the green channel and blue and red as bright as can be
/// (so that the brightest channel would read it wrongly).
fn frame_of(raster: &Gray) -> (Vec<u8>, i32, i32) {
    let (fw, fh) = (320.max(raster.w + 120), 160.max(raster.h + 80));
    let mut raw = vec![0u8; fw * fh * 4];
    for y in 0..fh {
        for x in 0..fw {
            let g = (x * 31 + y * 17) % 37;
            let i = (y * fw + x) * 4;
            raw[i..i + 4].copy_from_slice(&[((g * 5 + 90) % 256) as u8, g as u8, ((g * 3 + 120) % 256) as u8, 255]);
        }
    }
    for ry in 0..raster.h {
        for rx in 0..raster.w {
            let v = raster.data[ry * raster.w + rx];
            let i = ((40 + ry) * fw + 60 + rx) * 4;
            raw[i] = v.saturating_add(60);
            raw[i + 1] = v;
            raw[i + 2] = 255;
        }
    }
    (raw, fw as i32, fh as i32)
}

#[test]
fn the_shipped_templates_cover_all_ten_digits() {
    let known = shipped();
    assert_eq!(known.learned_digits(), 10);
    assert!(!known.is_empty());
}

#[test]
fn the_grey_image_is_the_green_channel_and_the_outline_keeps_the_hole_of_a_zero_open() {
    // A zero of a white stroke with an orange-red outline two points wide, framed by black.
    let (frame_w, frame_h, left, top) = (20usize, 17usize, 4usize, 2usize);
    let ring: Vec<(usize, usize)> = (2..7usize)
        .flat_map(|x| (2..11usize).map(move |y| (x, y)))
        .filter(|&(x, y)| x == 2 || x == 6 || y == 2 || y == 10)
        .collect();
    let mut raw = vec![0u8; frame_w * frame_h * 4];
    let mut set = |x: usize, y: usize, bgra: [u8; 4]| {
        let at = ((top + y) * frame_w + left + x) * 4;
        raw[at..at + 4].copy_from_slice(&bgra);
    };
    for &(rx, ry) in &ring {
        for dy in -2i32..=2 {
            for dx in -2i32..=2 {
                set((rx as i32 + dx) as usize, (ry as i32 + dy) as usize, [0, 70, 255, 255]);
            }
        }
    }
    for &(x, y) in &ring {
        set(x, y, [255, 255, 255, 255]);
    }
    let holes_in = |g: &Gray| -> Option<usize> {
        let bright: Vec<(i32, i32)> = (0..g.h as i32)
            .flat_map(|y| (0..g.w as i32).map(move |x| (x, y)))
            .filter(|&(x, y)| g.at(x, y) > 128)
            .collect();
        let min = |f: fn(&(i32, i32)) -> i32| bright.iter().map(f).min();
        let max = |f: fn(&(i32, i32)) -> i32| bright.iter().map(f).max();
        let boxr = [min(|p| p.0)?, min(|p| p.1)?, max(|p| p.0)?, max(|p| p.1)?];
        Some(holes(&normalize(g, boxr, 128)).0)
    };
    // The trap: in the brightest channel the zero has no opening.
    let brightest: Vec<u8> = raw.chunks(4).map(|p| p[0].max(p[1]).max(p[2])).collect();
    assert_eq!(holes_in(&Gray::new(frame_w, frame_h, brightest)), Some(0));

    let whole = to_gray(&raw, frame_w as i32, frame_h as i32, Variant::Green);
    assert_eq!(holes_in(&whole), Some(1));
    let crop = gray_crop(&raw, frame_w as i32, (left as i32, top as i32, 9, 13), Variant::Green);
    assert_eq!(holes_in(&crop), Some(1));
    for y in 0..13usize {
        for x in 0..9usize {
            assert_eq!(crop.data[y * 9 + x], whole.data[(top + y) * frame_w + left + x]);
        }
    }
    assert_eq!(whole.at((left + 2) as i32, (top + 2) as i32), 255);
    assert!(whole.at((left + 4) as i32, (top + 5) as i32) < 128);
    assert_eq!(whole.at(0, 0), 0);
    assert_eq!((whole.w, whole.h, crop.w, crop.h), (frame_w, frame_h, 9, 13));
}

#[test]
fn otsu_splits_two_levels_and_gives_128_for_nothing() {
    let mut counts = [0u64; 256];
    assert_eq!(otsu(&counts), 128);
    counts[20] = 900;
    counts[200] = 100;
    assert!((20..200).contains(&(otsu(&counts) as i32)));
}

#[test]
fn thresholds_stay_between_8_and_245_and_are_sorted_without_repeats() {
    let mut data = vec![30u8; 40 * 20];
    for v in data.iter_mut().take(60) {
        *v = 250;
    }
    for v in data.iter_mut().skip(60).take(80) {
        *v = 180;
    }
    let levels = thresholds(&Gray::new(40, 20, data));
    assert!(levels.windows(2).all(|p| p[0] < p[1]));
    assert!(levels.iter().all(|&v| (8..=245).contains(&v)));
    assert!(levels.len() >= 3);
}

#[test]
fn components_join_over_the_corner_and_drop_single_points() {
    // A diagonal stroke is one area; a single bright point and a flat dash are noise.
    let mut g = Gray::new(20, 12, vec![0; 240]);
    let mut set = |x: usize, y: usize| g.data[y * 20 + x] = 255;
    for i in 0..5 {
        set(2 + i, 1 + i);
    }
    set(3, 1);
    set(10, 3);
    for x in 14..19 {
        set(x, 8);
    }
    let boxes = components(&g, 100);
    assert_eq!(boxes, vec![[2, 1, 6, 5]]);
}

#[test]
fn a_fraction_of_half_rounds_to_the_even_part_count_like_python() {
    // Widths 25 and single 10: 2.5 parts is 2 (round half to even), not 3.
    let g = Gray::new(60, 14, vec![255; 60 * 14]);
    let boxes: Vec<Box4> = vec![[0, 0, 9, 13], [12, 0, 36, 13], [40, 0, 49, 13]];
    let cut = split_merged(&boxes, Some((&g, 100)));
    assert_eq!(cut.len(), 4);
    assert_eq!(cut.iter().filter(|b| b[0] >= 12 && b[2] <= 36).count(), 2);
}

#[test]
fn fill_stretches_a_pattern_over_the_grid_and_leaves_an_empty_one() {
    let empty = [0u8; CELLS];
    assert_eq!(fill(&empty), empty);
    let mut small = [0u8; CELLS];
    for y in 5..9 {
        for x in 6..9 {
            small[y * NORM_W + x] = 1;
        }
    }
    assert!(fill(&small).iter().all(|&v| v == 1));
}

#[test]
fn the_holes_of_digits_come_out_as_the_rules_for_teaching_say() {
    let known = shipped();
    for digit in "0123456789".chars() {
        let examples = &known.digits.iter().find(|(d, _)| *d == digit).unwrap().1;
        let fitting = examples.iter().filter(|e| plausible_template(digit, &e.pattern)).count();
        assert!(fitting * 10 >= examples.len() * 8, "digit {digit}: {fitting} of {}", examples.len());
    }
    // A zero is no six: the hole lies in the middle, not low.
    let zero = &known.digits.iter().find(|(d, _)| *d == '0').unwrap().1[0].pattern;
    assert!(plausible_template('0', zero));
    assert!(!plausible_template('6', zero));
    assert!(!plausible_template('x', zero));
}

/// A digit drawn over the whole grid: a frame three points wide, plus what `more` inks.
fn drawn_digit(more: impl Fn(usize, usize) -> bool, open: impl Fn(usize, usize) -> bool) -> Pattern {
    let mut pattern = [0u8; CELLS];
    for y in 0..NORM_H {
        for x in 0..NORM_W {
            let frame = !(3..NORM_W - 3).contains(&x) || !(3..NORM_H - 3).contains(&y);
            pattern[y * NORM_W + x] = u8::from((frame || more(x, y)) && !open(x, y));
        }
    }
    pattern
}

#[test]
fn a_slashed_zero_counts_as_a_zero_and_an_eight_or_a_six_does_not() {
    let never = |_: usize, _: usize| false;
    // The slash runs from the lower left to the upper right and leaves a hole above it and one below.
    let slashed = drawn_digit(|x, y| (x as f64 - (3.0 + (20 - y as i32) as f64 * 9.0 / 17.0)).abs() <= 1.5, never);
    let eight = drawn_digit(|_, y| (11..13).contains(&y), never);
    // The six: open on the right above its middle bar.
    let six = drawn_digit(|_, y| (11..13).contains(&y), |x, y| x >= NORM_W - 3 && (3..11).contains(&y));

    assert_eq!(holes(&slashed).0, 2);
    assert!(slashed_zero(&slashed));
    assert!(plausible_template('0', &slashed));
    assert!(!plausible_template('8', &slashed));
    assert!(!plausible_template('6', &slashed));

    assert_eq!(holes(&eight).0, 2);
    assert!(!slashed_zero(&eight));
    assert!(plausible_template('8', &eight));
    assert!(!plausible_template('0', &eight));

    assert_eq!(holes(&six).0, 1);
    assert!(!slashed_zero(&six));
    assert!(plausible_template('6', &six));
    assert!(!plausible_template('0', &six));
}

#[test]
fn the_hud_zero_with_its_slash_is_read_with_the_shipped_templates() {
    let known = shipped();
    let values = [10_665, 10_865, 18_665, 10_605, 7_110, 7_118, 7_140, 25_530, 25_538, 26_530, 25_580];
    let crops = images_of(include_str!("../../tests/data/signatur-nullen.json"));
    assert_eq!(crops.len(), 3);
    for (key, raster) in crops {
        assert_eq!(read(&raster, &known, &values).value, Some(number_of(&key)), "{key}");
    }
}

#[test]
fn a_six_shut_like_an_eight_is_not_read_as_an_eight() {
    // The 6 of this crop has two holes one above the other; by its points it looks more like a 6 than like an 8.
    let known = shipped();
    let crops = images_of(include_str!("../../../../tools/pruefdaten/signatur-windows-klein.json"));
    let raster = &crops.iter().find(|(key, _)| key == "16,960#s4").unwrap().1;
    assert_ne!(read(raster, &known, &[16_960, 16_980]).value, Some(16_980));
}

#[test]
fn a_small_closed_area_under_the_limit_is_no_hole() {
    // A block of 8 by 10 points with a hole of 2 points: below `MIN_HOLE` points, so no hole.
    let mut pattern = [0u8; CELLS];
    for y in 4..14 {
        for x in 4..12 {
            pattern[y * NORM_W + x] = 1;
        }
    }
    pattern[8 * NORM_W + 7] = 0;
    pattern[8 * NORM_W + 8] = 0;
    assert_eq!(holes(&pattern), (0, None));
}

#[test]
fn real_crops_of_both_type_sizes_are_read_with_their_right_number() {
    let known = shipped();
    let values = values();
    let all = pictures();
    assert!(all.len() >= 8);
    for (number, crop) in &all {
        let reading = read(crop, &known, &values);
        assert_eq!(reading.value, Some(*number), "{reading:?}");
        assert_eq!(reading.reason, None);
        assert!(reading.distance < 0.34 && reading.threshold.is_some() && reading.digits.len() >= 3);
    }
}

#[test]
fn the_search_finds_the_crop_again_inside_a_larger_frame() {
    let known = shipped();
    let values = values();
    // The search takes nests up to 40 points high and 320 wide: a crop of large type is not found in a frame;
    // what is found is read right.
    let mut found_again = 0;
    for (number, crop) in pictures() {
        let (raw, width, height) = frame_of(&crop);
        let found = search(&raw, width, height, &both(&known), &values, 12);
        if found.reading.value.is_none() {
            continue;
        }
        assert_eq!(found.reading.value, Some(number), "{:?}", found.reading);
        let (left, top, w, h) = found.boxr.expect("box");
        assert!(left <= 60 + crop.w as i32 && left + w >= 60 && top <= 40 + crop.h as i32 && top + h >= 40);
        assert!(found.image.is_some());
        found_again += 1;
    }
    assert!(found_again >= 4, "{found_again}");
}

#[test]
fn without_templates_the_reason_is_not_taught_and_without_values_no_values() {
    let (number, crop) = pictures().remove(0);
    let (raw, width, height) = frame_of(&crop);
    let found = search(&raw, width, height, &ByVariant::default(), &[number], 12);
    assert_eq!(found.reading.value, None);
    assert_eq!(found.reading.reason, Some(Reason::NotTaught));
    assert!(!found.reading.digits.is_empty());
    let found = search(&raw, width, height, &both(&shipped()), &[], 12);
    assert_eq!(found.reading.reason, Some(Reason::NoValues));
}

#[test]
fn a_number_that_matches_no_possible_value_stays_silent_as_unsure() {
    // 2,000 read against values that are all far from it in every digit.
    let (_, crop) = pictures().remove(0);
    let reading = read(&crop, &shipped(), &[9_999, 7_777, 5_555]);
    assert_eq!(reading.value, None);
    assert_eq!(reading.reason, Some(Reason::Unsure));
}

#[test]
fn an_empty_crop_and_a_blank_frame_say_no_text() {
    let known = shipped();
    assert_eq!(read(&Gray::default(), &known, &[1000]).reason, Some(Reason::NoText));
    let blank = Gray::new(60, 30, vec![40; 1800]);
    let reading = read(&blank, &known, &[1000]);
    assert_eq!((reading.value, reading.reason), (None, Some(Reason::NoText)));
}

#[test]
fn only_the_pill_nest_is_a_candidate_not_an_empty_frame() {
    let (_, crop) = pictures().remove(0);
    let (raw, width, height) = frame_of(&crop);
    assert!(!pill_candidates(&raw, width, height).is_empty());
    assert!(pill_candidates(&vec![0u8; 100 * 100 * 4], 100, 100).is_empty());
    assert!(pill_candidates(&[], 0, 0).is_empty());
}

#[test]
fn possible_values_are_every_signature_times_every_chunk_count_and_the_base_signatures() {
    let data = jsonio::loads(
        r#"{"format": 1, "elemente": {"g1": {"name": "Quantainium", "scanSignature": 3170, "rarity": "legendary"}}}"#,
    )
    .unwrap();
    let mining = MiningData::of(&data);
    let values = possible_values(&mining);
    assert!(values.contains(&3170) && values.contains(&6340) && !values.contains(&9510));
    assert!(values.contains(&4000) && values.contains(&28_000) && values.contains(&30_000));
    assert!(values.windows(2).all(|p| p[0] < p[1]));
}

/// The distances of one character: the digits named, every other digit far away.
fn column(near: &[(char, f64)]) -> Column {
    ('0'..='9').map(|d| (d, near.iter().find(|(c, _)| *c == d).map_or(0.9, |(_, x)| *x))).collect()
}

/// Four characters `1`, `7`, `0` sure and a last one of the distances given.
fn table_of_1_7_0(last: &[(char, f64)]) -> Vec<Column> {
    vec![column(&[('1', 0.02)]), column(&[('7', 0.02)]), column(&[('0', 0.02)]), column(last)]
}

#[test]
fn a_free_reading_that_does_not_end_in_0_or_5_gets_the_nearer_of_the_two_by_the_distances() {
    // The last character is a sure 3, the table says 0 is nearer (numerically 5 would be).
    let table = table_of_1_7_0(&[('3', 0.03), ('0', 0.10), ('5', 0.20)]);
    assert_eq!(free_reading(&table), Some(1703));
    assert_eq!(match_table(&table, &[1700]).0, Some(1700));
    // A sure 2 with 5 nearer by the table (numerically 0 would be): the sister is 1705, the value that fits.
    let table = table_of_1_7_0(&[('2', 0.03), ('5', 0.10), ('0', 0.20)]);
    assert_eq!(free_reading(&table), Some(1702));
    assert_eq!(match_table(&table, &[1700, 1705]).0, Some(1705));
}

#[test]
fn a_free_reading_that_ends_in_0_or_5_still_beats_the_snapped_value() {
    // `1,700` is no possible value, every digit is sure: it is shown, not snapped to `7,200`.
    let table = vec![
        column(&[('1', 0.02), ('7', 0.1)]),
        column(&[('7', 0.02), ('2', 0.1)]),
        column(&[('0', 0.02)]),
        column(&[('0', 0.02)]),
    ];
    assert_eq!(match_table(&table, &[7200]).0, Some(1700));
}

#[test]
fn a_free_reading_outside_the_list_is_shown_only_when_the_snapped_value_fits_closely() {
    // Right reading of the pictures: the snapped value is 0.065 off. Wrong reading: 0.148 off.
    let table_off_by = |gap: f64| {
        vec![
            column(&[('1', 0.02), ('7', gap)]),
            column(&[('7', 0.02), ('2', gap)]),
            column(&[('0', 0.02)]),
            column(&[('0', 0.02)]),
        ]
    };
    let near = table_off_by(0.12);
    let far = table_off_by(0.22);
    let (_, near_distance) = match_table(&near, &[7200]);
    let (_, far_distance) = match_table(&far, &[7200]);
    assert!(near_distance <= FREE_OUTSIDE_MAX && far_distance > FREE_OUTSIDE_MAX, "{near_distance} {far_distance}");
    assert_eq!(match_table(&near, &[7200]).0, Some(1700), "close: shown");
    assert_eq!(match_table(&far, &[7200]).0, None, "far: silent");
    // A free reading the list holds is not held to the limit.
    assert_eq!(match_table(&far, &[7200, 1700]).0, Some(1700));
}

#[test]
fn the_ending_rule_is_off_when_a_possible_value_does_not_end_in_0_or_5() {
    let table = table_of_1_7_0(&[('3', 0.03), ('0', 0.10), ('2', 0.20)]);
    assert_eq!(match_table(&table, &[1700, 1702]).0, Some(1703));
    assert_eq!(match_table(&table, &[1700, 1705]).0, Some(1700));
}

#[test]
fn teaching_stores_the_digits_and_the_image_and_says_what_was_new() {
    let known = shipped();
    let folder = testdir::fresh("signatur-anlernen");
    let own = folder.join("eigene.json").to_string_lossy().into_owned();
    let samples_folder = folder.join("bilder").to_string_lossy().into_owned();
    let (number, crop) = pictures().remove(0);
    let typed = number.to_string();

    assert_eq!(learn(&crop, "1", &known, &own, &samples_folder), Err("anlernen_leer"));
    assert_eq!(learn(&crop, "12345", &known, &own, &samples_folder), Err("anlernen_anzahl"));
    let tally = learn(&crop, &typed, &known, &own, &samples_folder).expect("taught");
    assert_eq!(tally.found, typed.len());
    assert_eq!(tally.new + tally.known + tally.unclear.len(), typed.len());
    assert!(tally.unclear.is_empty(), "{tally:?}");

    let taught = templates(SHIPPED, &own);
    assert!(taught.learned_digits() >= 10);
    let names = samples(&samples_folder);
    assert_eq!(names.len(), 1);
    assert!(names[0].starts_with(&format!("{typed}_")) && names[0].ends_with(".png"));
    let png = fs::read(format!("{samples_folder}/{}", names[0])).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");

    // A wrong typed number: a 6 typed over the first digit is not stored.
    let wrong = format!("6{}", &typed[1..]);
    let tally = learn(&crop, &wrong, &known, &own, &samples_folder).expect("taught");
    assert_eq!(tally.unclear, vec![1]);
}

#[test]
fn a_file_of_taught_digits_that_cannot_be_read_is_kept_and_nothing_is_taught() {
    let known = shipped();
    let folder = testdir::fresh("signatur-unlesbar");
    let own = folder.join("eigene.json").to_string_lossy().into_owned();
    let samples_folder = folder.join("bilder").to_string_lossy().into_owned();
    let (number, crop) = pictures().remove(0);
    let typed = number.to_string();
    // Broken JSON, a JSON that is no object, and a folder in the place of the file.
    for (name, content) in [("kaputt", Some("{kaputt")), ("liste", Some("[1, 2]")), ("ordner", None)] {
        let _ = fs::remove_dir_all(&own);
        let _ = fs::remove_file(&own);
        match content {
            Some(text) => fs::write(&own, text).unwrap(),
            None => fs::create_dir_all(&own).unwrap(),
        }
        assert_eq!(learn(&crop, &typed, &known, &own, &samples_folder), Err("anlernen_lesen"), "{name}");
        match content {
            Some(text) => assert_eq!(fs::read_to_string(&own).unwrap(), text, "{name}: the file stays"),
            None => assert!(std::path::Path::new(&own).is_dir(), "{name}"),
        }
        assert!(samples(&samples_folder).is_empty(), "{name}: no sample image of a teaching that did not happen");
    }
    // A file that is not there starts empty, as before.
    let _ = fs::remove_dir_all(&own);
    assert!(learn(&crop, &typed, &known, &own, &samples_folder).is_ok());
}

#[test]
fn the_archive_holds_the_images_and_the_own_templates_under_the_name_of_the_reporter() {
    let known = shipped();
    let folder = testdir::fresh("signatur-archiv");
    let files = OwnFiles::in_folder(|name| folder.join(name).to_string_lossy().into_owned());
    let samples_folder = folder.join("bilder").to_string_lossy().into_owned();
    let refinery_folder = folder.join("raffinerie-bilder").to_string_lossy().into_owned();
    assert!(sample_archive("Max", &samples_folder, &files, &refinery_folder).is_none());
    // A kept picture of the refinery scanner alone is enough for an archive.
    std::fs::create_dir_all(&refinery_folder).unwrap();
    std::fs::write(format!("{refinery_folder}/raffinerie_20261030-010203-004_tabelle.png"), b"\x89PNG").unwrap();
    let only = sample_archive("", &samples_folder, &files, &refinery_folder).expect("archive of the refinery");
    let names: Vec<String> = crate::zip::entries(&only).unwrap().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["raffinerie/raffinerie_20261030-010203-004_tabelle.png"]);
    let (number, crop) = pictures().remove(0);
    for own in [&files.shared, &files.by_variant.green, &files.by_variant.bright] {
        learn(&crop, &number.to_string(), &known, own, &samples_folder).expect("taught");
    }
    let bytes = sample_archive("Max/Mü:ller ", &samples_folder, &files, &refinery_folder).expect("archive");
    let entries = crate::zip::entries(&bytes).unwrap();
    let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    assert!(names.iter().any(|n| n.starts_with(&format!("Max_Mü_ller/bilder/{number}_"))), "{names:?}");
    assert!(names.contains(&"Max_Mü_ller/raffinerie/raffinerie_20261030-010203-004_tabelle.png"), "{names:?}");
    for name in [OWN_TEMPLATE_FILE, OWN_GREEN_FILE, OWN_BRIGHT_FILE] {
        assert!(names.contains(&format!("Max_Mü_ller/{name}").as_str()), "{name} in {names:?}");
    }
    assert_eq!(ARCHIVE_NAME, "scan-bilder.zip", "the name of the file says nothing about the player");
}

#[test]
fn an_archive_with_little_room_takes_the_newest_images() {
    let folder = testdir::fresh("signatur-archiv-platz");
    let files = OwnFiles::in_folder(|name| folder.join(name).to_string_lossy().into_owned());
    let samples_folder = folder.join("bilder").to_string_lossy().into_owned();
    std::fs::create_dir_all(&samples_folder).unwrap();
    let start = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    for (at, name) in ["1000_alt.png", "2000_mittel.png", "3000_neu.png"].iter().enumerate() {
        let path = format!("{samples_folder}/{name}");
        std::fs::write(&path, vec![0u8; 1000]).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(start + std::time::Duration::from_secs(at as u64 * 60)).unwrap();
    }
    let names = |room| -> Option<Vec<String>> {
        let bytes = sample_archive_within("", &samples_folder, &files, "nirgends", room)?;
        Some(crate::zip::entries(&bytes).unwrap().into_iter().map(|e| e.name).collect())
    };
    assert_eq!(names(2600).unwrap(), ["bilder/2000_mittel.png", "bilder/3000_neu.png"]);
    assert_eq!(names(usize::MAX).unwrap().len(), 3);
    assert_eq!(names(1000), None, "no place for a single image: no archive, the report goes without");
}

/// The crop of a distance (23.4Gm) as the teaching window showed it: not a signature.
fn distance() -> Gray {
    let file = jsonio::loads(include_str!("../../tests/data/signatur-entfernung.json")).unwrap();
    let Some(Value::Object(images)) = file.get("bilder") else { panic!("bilder") };
    let Value::Array(rows) = &images[0].1 else { panic!("rows") };
    let (mut data, mut w) = (Vec::new(), 0);
    for row in rows {
        let Value::Array(row) = row else { panic!("row") };
        w = row.len();
        data.extend(row.iter().map(|v| if let Value::Int(v) = v { v.parse::<u8>().unwrap() } else { 0 }));
    }
    Gray::new(w, rows.len(), data)
}

#[test]
fn a_number_with_a_unit_is_no_signature_and_gives_no_row_of_digits_to_teach_from() {
    let known = shipped();
    // Every value the digits of such a picture could snap to is there; none may be read.
    let values: Vec<u64> = (1000..30000).step_by(5).collect();
    let crop = distance();
    let reading = read(&crop, &known, &values);
    assert_eq!(reading.value, None, "{reading:?}");
    assert!(reading.digits.is_empty(), "a distance offers no digits for teaching: {reading:?}");
    // The same in a larger frame through the search of the pill.
    let (raw, width, height) = frame_of(&crop);
    let found = search(&raw, width, height, &both(&known), &values, 12);
    assert_eq!(found.reading.value, None);
    assert!(found.reading.digits.is_empty(), "{:?} {:?}", found.reading, found.boxr);
}

/// A made-up picture: dark ground, bright filled boxes (left, top, right, bottom).
fn drawn(w: usize, h: usize, boxes: &[Box4]) -> Gray {
    let mut data = vec![20u8; w * h];
    for b in boxes {
        for y in b[1]..=b[3] {
            for x in b[0]..=b[2] {
                data[y as usize * w + x as usize] = 230;
            }
        }
    }
    Gray::new(w, h, data)
}

fn reading_of_digits(digits: Vec<Box4>) -> Reading {
    Reading { value: None, reason: Some(Reason::Unsure), distance: 1.0, digits, threshold: Some(128) }
}

#[test]
fn every_real_signature_crop_with_digits_carries_the_location_symbol() {
    let (known, values) = (shipped(), values());
    let mut checked = 0;
    for (number, crop) in pictures() {
        let reading = read(&crop, &known, &values);
        if reading.digits.is_empty() {
            continue;
        }
        checked += 1;
        assert!(has_locator(&crop, &reading), "{number}: {reading:?}");
    }
    assert!(checked >= 5, "{checked} crops with digits");
}

#[test]
fn a_real_crop_without_its_location_symbol_is_no_signature_box() {
    let (known, values) = (shipped(), values());
    let (_, crop) = pictures().into_iter().find(|(n, _)| *n == 14_160).expect("crop");
    let reading = read(&crop, &known, &values);
    let first = reading.digits.iter().map(|d| d[0]).min().expect("digits") as usize;
    assert!(has_locator(&crop, &reading));
    let mut bare = crop.clone();
    for y in 0..bare.h {
        for x in 0..first.saturating_sub(1) {
            bare.data[y * bare.w + x] = 28;
        }
    }
    assert!(!has_locator(&bare, &reading));
}

#[test]
fn words_of_letters_and_a_label_beside_a_row_are_no_signature_box() {
    let digits: Vec<Box4> = (0..5).map(|i| [60 + i * 8, 12, 64 + i * 8, 21]).collect();
    let reading = reading_of_digits(digits.clone());
    let mut boxes = digits.clone();
    // Three letters of the height of a digit, a gap, then the row: a word before the row.
    boxes.extend([[6, 12, 13, 21], [16, 12, 23, 21], [26, 12, 33, 21]]);
    assert!(!has_locator(&drawn(120, 34, &boxes), &reading), "letters");
    // A single letter does not make a symbol either.
    let mut one = digits.clone();
    one.push([46, 12, 53, 21]);
    assert!(!has_locator(&drawn(120, 34, &one), &reading), "one letter");
    // Nothing left of the row at all.
    assert!(!has_locator(&drawn(120, 34, &digits), &reading), "nothing");
    // A figure taller than a digit close to the row is the symbol.
    let mut symbol = digits;
    symbol.push([40, 8, 53, 24]);
    assert!(has_locator(&drawn(120, 34, &symbol), &reading), "symbol");
    // The same figure far from the row is not part of the box.
    let mut far = symbol.clone();
    far[5] = [2, 8, 15, 24];
    assert!(!has_locator(&drawn(120, 34, &far), &reading), "far away");
}

#[test]
fn a_row_of_digits_led_by_a_bar_instead_of_the_symbol_is_no_signature_box() {
    let (known, values) = (shipped(), values());
    let (_, mut crop) = pictures().into_iter().find(|(n, _)| *n == 14_160).expect("crop");
    for y in 0..crop.h {
        for x in 0..45 {
            crop.data[y * crop.w + x] = if (39..42).contains(&x) && (9..22).contains(&y) { 255 } else { 28 };
        }
    }
    // The row is found (a bar is not of the height of a digit), but the box has no location symbol.
    let reading = read(&crop, &known, &values);
    assert!(!reading.digits.is_empty(), "{reading:?}");
    assert!(!has_locator(&crop, &reading), "{reading:?}");
}

#[test]
fn a_reading_without_digits_or_threshold_has_no_symbol() {
    let raster = drawn(40, 20, &[[5, 5, 20, 15]]);
    assert!(!has_locator(&raster, &Reading { digits: Vec::new(), ..reading_of_digits(Vec::new()) }));
    assert!(!has_locator(&raster, &Reading { threshold: None, ..reading_of_digits(vec![[25, 5, 30, 14]]) }));
}

/// Every crop of the test sets with the number its key names: (set, key, number, crop).
fn keyed_crops() -> Vec<(&'static str, String, u64, Gray)> {
    let sets: [(&str, &str); 5] = [
        ("pruefbilder", PICTURES),
        ("nullen", include_str!("../../tests/data/signatur-nullen.json")),
        ("klein", include_str!("../../../../tools/pruefdaten/signatur-windows-klein.json")),
        ("gross", include_str!("../../../../tools/pruefdaten/signatur-windows-gross.json")),
        ("eingesandt", include_str!("../../../../tools/pruefdaten/signatur-eingesandt.json")),
    ];
    let mut all = Vec::new();
    for (name, text) in sets {
        for (key, raster) in images_of(text) {
            all.push((name, key.clone(), number_of(&key), raster));
        }
    }
    all
}

#[test]
fn no_crop_of_the_test_sets_is_read_wrong_with_the_numbers_of_all_keys_as_possible_values() {
    let known = shipped();
    let all = keyed_crops();
    assert_eq!(all.len(), 108);
    let mut values: Vec<u64> = all.iter().map(|c| c.2).collect();
    values.extend([4_000, 8_000, 12_680, 16_980, 17_200, 2_010, 3_100, 19_375]);
    values.sort();
    values.dedup();
    assert!(values.iter().all(|v| v.is_multiple_of(5)), "the ending rule is on");
    let (mut right, mut wrong) = (0, Vec::new());
    for (set, key, number, crop) in &all {
        match read(crop, &known, &values).value {
            Some(value) if value == *number => right += 1,
            Some(value) => wrong.push(format!("{set}/{key} read {value}")),
            None => {}
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(right >= 91, "{right}");
}

/// (right, none, wrong list) over all crops with the given templates.
fn measure(known: &Templates) -> (usize, usize, Vec<String>) {
    let all = keyed_crops();
    let mut values: Vec<u64> = all.iter().map(|c| c.2).collect();
    values.extend([4_000, 8_000, 12_680, 16_980, 17_200, 2_010, 3_100, 19_375]);
    values.sort();
    values.dedup();
    let (mut right, mut none, mut wrong) = (0, 0, Vec::new());
    for (set, key, number, crop) in &all {
        match read(crop, known, &values).value {
            Some(value) if value == *number => right += 1,
            Some(value) => wrong.push(format!("{set}/{key} read {value}")),
            None => none += 1,
        }
    }
    (right, none, wrong)
}

#[test]
fn derived_templates_keep_all_crops_free_of_wrong_readings_and_lose_no_right_one() {
    let (right, none, wrong) = measure(&shipped());
    let mut enriched = shipped();
    enriched.add_derived();
    let (right2, none2, wrong2) = measure(&enriched);
    eprintln!("MEASURE plain: right {right} none {none} wrong {}", wrong.len());
    eprintln!("MEASURE derived: right {right2} none {none2} wrong {} {wrong2:?}", wrong2.len());
    assert!(wrong.is_empty() && wrong2.is_empty(), "{wrong:?} {wrong2:?}");
    assert!(right2 >= right, "{right2} < {right}");
}

#[test]
fn derived_patterns_differ_from_the_original_and_are_plausible_for_the_digit() {
    let known = shipped();
    let mut total = 0;
    for (digit, examples) in &known.digits {
        for example in examples.iter().take(3) {
            let variants = derived_patterns(*digit, &example.pattern);
            for (i, v) in variants.iter().enumerate() {
                assert_ne!(*v, example.pattern);
                assert!(plausible_template(*digit, v));
                assert!(!variants[..i].contains(v));
            }
            total += variants.len();
        }
    }
    assert!(total > 0);
    assert!(derived_patterns('1', &[0u8; CELLS]).is_empty());
}

#[test]
fn teaching_stores_derived_variants_apart_from_the_taught_ones_within_their_own_limit() {
    let known = shipped();
    let folder = testdir::fresh("signatur-abgeleitet");
    let own = folder.join("eigene.json").to_string_lossy().into_owned();
    let samples_folder = folder.join("bilder").to_string_lossy().into_owned();
    let all = pictures();
    for (number, crop) in all.iter().take(20) {
        learn(crop, &number.to_string(), &known, &own, &samples_folder).expect("taught");
    }
    let file = jsonio::read_json(&own).unwrap();
    let Some(Value::Object(taught)) = file.get("ziffern") else { panic!("ziffern") };
    let Some(Value::Object(derived)) = file.get("abgeleitet") else { panic!("abgeleitet") };
    assert!(!derived.is_empty());
    for (digit, list) in derived {
        let Value::Array(list) = list else { panic!("list") };
        assert!(list.len() <= MAX_DERIVED_PER_DIGIT, "digit {digit}");
        let Some((_, Value::Array(own_list))) = taught.iter().find(|(k, _)| k == digit) else { panic!("{digit}") };
        assert!(own_list.len() <= MAX_OWN_PER_DIGIT);
        assert!(list.iter().all(|v| !own_list.contains(v)), "derived equals a taught one");
    }
    let loaded = templates(SHIPPED, &own);
    let count = |t: &Templates| t.digest().iter().map(|d| d.1).sum::<usize>();
    assert!(count(&loaded) > count(&shipped()));
}

// ------------------------------------------------------------ bright ground

/// The frame of the report of 10.11.2026 (Drake Golem, 3840 × 2160): 273 × 117 points of RGB, the pill "16,780"
/// under the middle screen of the cockpit right above a bright planet (`tests/data/signatur-golem-4k.HERKUNFT.txt`).
const GOLEM: &[u8] = include_bytes!("../../tests/data/signatur-golem-4k.rgb");
const GOLEM_SIZE: (i32, i32) = (273, 117);
/// Where the pill stands in it: left, top, right, bottom.
const GOLEM_PILL: (i32, i32, i32, i32) = (78, 67, 187, 86);

/// The frame of the report as BGRA bytes, as the grab gives them.
fn golem_frame() -> Vec<u8> {
    GOLEM.as_chunks::<3>().0.iter().flat_map(|p| [p[2], p[1], p[0], 255]).collect()
}

fn golem_values() -> Vec<u64> {
    let mut values = values();
    values.push(16_780);
    values.sort();
    values
}

/// The report of 10.11.2026: the scanner never read a digit. In the frame from his settings the pill stands right
/// above a bright planet in haze; from the lower edge of the digits on every point of the whole width is as bright
/// in the green channel as they are. The first look finds no nest at the pill (its cells join the haze into one
/// far too high); the second look leaves the bright ground out and reads the number.
#[test]
fn the_pill_right_above_a_bright_planet_is_found_and_read() {
    let raw = golem_frame();
    let (w, h) = GOLEM_SIZE;
    assert_eq!(raw.len(), (w * h * 4) as usize);
    let on_pill = |(x, y, bw, bh): (i32, i32, i32, i32)| {
        let (left, top, right, bottom) = GOLEM_PILL;
        x < right && x + bw > left && y < bottom && y + bh > top
    };
    // The cause: the first look has no box on the pill.
    assert!(!pill_candidates(&raw, w, h).into_iter().any(on_pill), "{:?}", pill_candidates(&raw, w, h));
    assert!(pill_candidates_without_ground(&raw, w, h).into_iter().any(on_pill));
    let found = search(&raw, w, h, &both(&shipped()), &golem_values(), 12);
    assert_eq!(found.reading.value, Some(16_780), "{:?}", found.reading);
    assert!(found.boxr.is_some_and(on_pill), "{:?}", found.boxr);
}

/// What the search reads above the bright planet can also be taught, and is a picture with a pill: before, the
/// search read it with the bright ground left out and teaching did not, so the picture offered could not be taught
/// ("could not be split into digits").
#[test]
fn the_pill_right_above_a_bright_planet_can_be_taught_too() {
    let raw = golem_frame();
    let (w, h) = GOLEM_SIZE;
    let known = both(&shipped());
    let found = search(&raw, w, h, &known, &golem_values(), 12);
    assert_eq!(found.reading.value, Some(16_780));
    let rasters: Vec<&Gray> = VARIANTS.into_iter().filter_map(|v| found.images.get(v).as_ref()).collect();
    assert!(has_pill(&rasters), "offered for teaching");
    let folder = testdir::fresh("golem-heller-grund-anlernen");
    let files = OwnFiles::in_folder(|name| folder.join(name).to_string_lossy().into_owned());
    let samples = folder.join("bilder").to_string_lossy().into_owned();
    let taught = learn_variants(&found.images, "16,780", found.variant, &known, &files, &samples);
    assert!(taught.as_ref().is_ok_and(|t| t.found == 5), "{taught:?}");
}

/// BGRA bytes of a larger frame as [`frame_of`], with a band of bright ground (a planet in haze: red 230, green
/// 200, blue 115) over the whole width, 25 points high, starting `gap` points under the lowest digit point.
fn frame_with_ground(raster: &Gray, gap: i32) -> (Vec<u8>, i32, i32) {
    let (mut raw, width, height) = frame_of(raster);
    let bottom = (0..raster.h).rev().find(|&y| (0..raster.w).any(|x| raster.data[y * raster.w + x] >= 165)).unwrap();
    let start = 40 + bottom as i32 + 1 + gap;
    for y in start.max(0)..(start + 25).min(height) {
        for x in 0..width {
            let at = ((y * width + x) * 4) as usize;
            raw[at..at + 4].copy_from_slice(&[115, 200, 230, 255]);
        }
    }
    (raw, width, height)
}

/// The real crops with bright ground right under their digits: read as often as without it, never wrong. Before
/// the second look a band within 8 points under the digits took the reading of most of them.
#[test]
fn bright_ground_right_under_the_digits_neither_hides_the_pill_nor_gives_a_wrong_number() {
    let known = both(&shipped());
    let values = values();
    let mut plain = 0;
    for (number, crop) in pictures() {
        let (raw, width, height) = frame_of(&crop);
        plain += usize::from(search(&raw, width, height, &known, &values, 12).reading.value == Some(number));
    }
    for gap in [0, 2, 4, 6, 8, 12] {
        let mut read = 0;
        for (number, crop) in pictures() {
            let (raw, width, height) = frame_with_ground(&crop, gap);
            let value = search(&raw, width, height, &known, &values, 12).reading.value;
            assert!(value.is_none_or(|v| v == number), "gap {gap}: {number} read as {value:?}");
            read += usize::from(value == Some(number));
        }
        assert!(read >= plain, "gap {gap}: {read} of {} against {plain} without ground", pictures().len());
    }
}

/// Bright ground and no signature: nothing is read, although the second look has candidates to read there. A heap
/// of short strokes without the shape of a number right above a planet (in the first look it melts into the planet,
/// in the second it is a candidate), and the frame of the report with the pill painted over in the colour of its
/// ground (the heading and distance on the screen above stay candidates).
#[test]
fn bright_ground_without_a_signature_reads_nothing() {
    let known = both(&shipped());
    let values = golem_values();
    let (mut strokes, width, height) = frame_of(&Gray::new(120, 40, vec![0; 4800]));
    let set = |raw: &mut [u8], x: i32, y: i32, bgra: [u8; 4]| {
        let at = ((y * width + x) * 4) as usize;
        raw[at..at + 4].copy_from_slice(&bgra);
    };
    for y in 90..height {
        for x in 0..width {
            set(&mut strokes, x, y, [115, 200, 230, 255]);
        }
    }
    // Four strokes of ten points, six rows each, the lowest four points above the planet.
    for stroke in 0..4 {
        for row in 0..6 {
            for x in 0..10 {
                set(&mut strokes, 120 + stroke * 14 + x, 70 + row * 3 + stroke % 2, [210, 220, 200, 255]);
            }
        }
    }
    let on_strokes = |b: &(i32, i32, i32, i32)| b.0 < 176 && b.0 + b.2 > 120 && b.1 < 87 && b.1 + b.3 > 70;
    assert!(!pill_candidates(&strokes, width, height).iter().any(on_strokes), "the first look: one with the planet");
    assert!(pill_candidates_without_ground(&strokes, width, height).iter().any(on_strokes), "the second: a candidate");
    assert!(candidates_in(&strokes, width, height, None).1, "the second look is due");
    let found = search(&strokes, width, height, &known, &values, 12);
    assert_eq!(found.reading.value, None, "strokes above a planet: {:?}", found.reading);
    let mut golem = golem_frame();
    let (w, _) = GOLEM_SIZE;
    let (left, top, right, bottom) = GOLEM_PILL;
    for y in top..bottom {
        for x in left..right {
            let at = ((y * w + x) * 4) as usize;
            // The ground of the pill: dark orange, as between its digits.
            golem[at..at + 4].copy_from_slice(&[32, 105, 185, 255]);
        }
    }
    let left_over = pill_candidates_without_ground(&golem, w, GOLEM_SIZE.1);
    assert!(!left_over.is_empty(), "candidates stay for the second look");
    assert!(candidates_in(&golem, w, GOLEM_SIZE.1, None).1, "the second look is due");
    let found = search(&golem, w, GOLEM_SIZE.1, &known, &values, 12);
    assert_eq!(
        found.reading.value, None,
        "the frame of the report without its pill: {:?} in {left_over:?}",
        found.reading
    );
}

/// A planet that covers only a part of the width under the digits: never a wrong number, and the pill is read about
/// as often as without a planet (at most one crop fewer; with the planet under three quarters of the width right at
/// the digits, every one). The first look alone read 3 to 6 of the 8 there, against 7 without a planet.
#[test]
fn a_planet_under_part_of_the_row_gives_no_wrong_number_and_is_read_about_as_often() {
    let known = both(&shipped());
    let values = values();
    let mut plain = 0;
    for (number, crop) in pictures() {
        let (raw, width, height) = frame_of(&crop);
        plain += usize::from(search(&raw, width, height, &known, &values, 12).reading.value == Some(number));
    }
    for share in [0.25, 0.5, 0.75] {
        for gap in [0, 4] {
            let mut read = 0;
            for (number, crop) in pictures() {
                let (mut raw, width, height) = frame_with_ground(&crop, gap);
                // Take the planet back on the right: only the left `share` of the width keeps it.
                let keep = (f64::from(width) * share) as i32;
                let (plain, _, _) = frame_of(&crop);
                for y in 0..height {
                    for x in keep..width {
                        let at = ((y * width + x) * 4) as usize;
                        raw[at..at + 4].copy_from_slice(&plain[at..at + 4]);
                    }
                }
                let value = search(&raw, width, height, &known, &values, 12).reading.value;
                assert!(value.is_none_or(|v| v == number), "share {share}, gap {gap}: {number} read as {value:?}");
                read += usize::from(value == Some(number));
            }
            assert!(read + 1 >= plain, "share {share}, gap {gap}: {read} against {plain} without a planet");
            if share == 0.75 && gap == 0 {
                assert!(read >= plain, "three quarters at the digits: {read} against {plain}");
            }
        }
    }
}

/// The second look is due only where the first met bright ground: never in a beat with neither pill nor planet,
/// so such a beat costs what it did before. The frame of the report has it; the noise frames of the crops do not.
#[test]
fn only_bright_ground_makes_the_search_look_a_second_time() {
    let (_, ground) = candidates_in(&golem_frame(), GOLEM_SIZE.0, GOLEM_SIZE.1, None);
    assert!(ground, "the planet of the report");
    for (number, crop) in pictures() {
        let (raw, width, height) = frame_of(&crop);
        assert!(!candidates_in(&raw, width, height, None).1, "{number}: no bright ground in the noise frame");
        let (raw, width, height) = frame_with_ground(&crop, 4);
        assert!(candidates_in(&raw, width, height, None).1, "{number}: the band is bright ground");
    }
}

/// The second look never touches a value the first one read: a pill that was read stays read the same way.
#[test]
fn the_second_look_leaves_every_reading_of_the_first_as_it_was() {
    let known = both(&shipped());
    let values = values();
    for (_, crop) in pictures() {
        let (raw, width, height) = frame_of(&crop);
        let boxes: Vec<_> = pill_candidates(&raw, width, height).into_iter().take(12).collect();
        let first = look(&raw, width, &boxes, &known, &values, false);
        if first.reading.value.is_some() {
            assert_eq!(search(&raw, width, height, &known, &values, 12), first);
        }
    }
}

/// Four scan images of a player (a Windows screen of 3840 x 2160 at 150 %): the pill stands right above bright ground.
const BRIGHT_GROUND_PICTURES: &str = include_str!("../../tests/data/signatur-heller-grund.json");

fn bright_ground_pictures() -> Vec<(u64, Gray)> {
    images_of(BRIGHT_GROUND_PICTURES).into_iter().map(|(key, raster)| (number_of(&key), raster)).collect()
}

/// The possible values of the other tests and the four numbers of these images.
fn bright_ground_values() -> Vec<u64> {
    let mut values = values();
    values.extend(bright_ground_pictures().iter().map(|(n, _)| *n));
    values.sort();
    values.dedup();
    values
}

/// BGRA bytes of the area the player drew on the model of the screen (466, 339, 71, 54 per mille of 3840 x 2160, so
/// 272 x 117 points), the crop `dx`, `dy` points off its usual place and its edge points carried on as ground: the
/// stripes of the cockpit screen and the bright ground under the pill run on across the whole area.
fn drawn_area(crop: &Gray, dx: i32, dy: i32) -> (Vec<u8>, i32, i32) {
    let (width, height) = (272i32, 117i32);
    let mut raw = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let (cx, cy) = (x - (60 + dx), y - (54 + dy));
            let v = crop.at(cx.clamp(0, crop.w as i32 - 1), cy.clamp(0, crop.h as i32 - 1));
            let at = ((y * width + x) * 4) as usize;
            raw[at..at + 4].copy_from_slice(&[v, v, v, 255]);
        }
    }
    (raw, width, height)
}

#[test]
fn the_four_scan_images_of_the_player_are_read_by_the_shipped_digits_in_both_grey_images() {
    let known = shipped();
    let values = bright_ground_values();
    let pictures = bright_ground_pictures();
    assert_eq!(pictures.len(), 4);
    for (number, crop) in pictures {
        for ground in [false, true] {
            let reading = read_in(&crop, &known, &values, ground, &[]);
            assert_eq!(reading.value, Some(number), "ground {ground}: {reading:?}");
        }
    }
}

/// The report of 12.11.2026 (scan "now works more often but not always"). The crop reads, the pill is not found:
/// with the bright ground left out the lowest rows of the digits go too, and where the grid of cells (8 points)
/// falls on the pill, the cells of the digits lie three apart; with a reach of two cells the nest falls into
/// pieces (`6,740` at 205 of 2673 places measured, the pieces `7 4 0` alone without the location symbol).
#[test]
fn a_pill_right_above_bright_ground_is_found_wherever_the_grid_of_cells_falls_on_it() {
    let known = both(&shipped());
    let values = bright_ground_values();
    let mut missed = Vec::new();
    for (number, crop) in bright_ground_pictures() {
        for dx in [-40, -24, -8, 0, 8, 24, 40] {
            for dy in [-16, -8, -3, 0, 3, 8, 16] {
                let (raw, width, height) = drawn_area(&crop, dx, dy);
                let value = search(&raw, width, height, &known, &values, 12).reading.value;
                assert!(value.is_none_or(|v| v == number), "{number} at ({dx}, {dy}) read as {value:?}");
                if value.is_none() {
                    missed.push((number, dx, dy));
                }
            }
        }
    }
    assert!(missed.is_empty(), "not found: {missed:?}");
}

/// The wider reach of the second look must not make the first look read anything else: where the first look has a
/// reading, the search gives it unchanged.
#[test]
fn the_wider_reach_of_the_second_look_leaves_the_first_look_as_it_was() {
    let known = both(&shipped());
    let values = bright_ground_values();
    for (_, crop) in bright_ground_pictures() {
        for (dx, dy) in [(-20, 0), (20, 0), (0, 10), (0, -10)] {
            let (raw, width, height) = drawn_area(&crop, dx, dy);
            let boxes: Vec<_> = pill_candidates(&raw, width, height).into_iter().take(12).collect();
            let first = look(&raw, width, &boxes, &known, &values, false);
            if first.reading.value.is_some() {
                assert_eq!(search(&raw, width, height, &known, &values, 12), first);
            }
        }
    }
}
