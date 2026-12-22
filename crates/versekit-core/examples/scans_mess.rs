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

//! Reads the scan pictures of a folder with the scanner and says per picture what it read. Only reads and measures:
//! no template is taken over and the scanner is not changed.
//!
//! `scans_mess <folder> <mining-data.json> [own digits.json …] [--fix <file>=<value> …]`
//!
//! The pictures are grey crops named `<value>_<time>.png`; the value in the name is what stands in the picture
//! (`--fix` names a file whose name is wrong). A run with the digits that come with the program, and, where own
//! digit files are given, a second run with those added.

use std::path::Path;

use versekit_core::mining_data::MiningData;
use versekit_core::signature_scan::{
    ByVariant, Gray, Reading, SHIPPED_TEMPLATES, Templates, possible_values, read, read_variants,
};

/// The pictures set in the pixel font (judged by looking at them); all others are in the usual font.
const PIXEL_FONT: [&str; 11] = [
    "10800_20261208-183458-779.png",
    "10800_20261208-183514-705.png",
    "10800_20261208-183529-011.png",
    "10800_20261208-183618-909.png",
    "10800_20261208-202642-550.png",
    "10800_20261208-202648-743.png",
    "10800_20261210-121206-867.png",
    "2000_20261208-183542-443.png",
    "2000_20261208-183548-113.png",
    "3400_20261209-011949-099.png",
    "6800_20261208-183452-118.png",
];

struct Picture {
    name: String,
    truth: u64,
    gray: Gray,
    pixel: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Right,
    Wrong,
    Silent,
}

fn load(folder: &str, fixes: &[(String, u64)]) -> Vec<Picture> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("folder")
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".png"))
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|name| {
            let from_name = name.split('_').next()?.parse::<u64>().ok()?;
            let truth = fixes.iter().find(|(file, _)| *file == name).map_or(from_name, |(_, value)| *value);
            let image = image::open(Path::new(folder).join(&name)).ok()?.to_luma8();
            let gray = Gray::new(image.width() as usize, image.height() as usize, image.into_raw());
            let pixel = PIXEL_FONT.contains(&name.as_str());
            Some(Picture { name, truth, gray, pixel })
        })
        .collect()
}

fn run(title: &str, reader: &dyn Fn(&Gray, &[u64]) -> Reading, values: &[u64], pictures: &[Picture]) {
    println!("\n=== {title} ===");
    let mut table: Vec<(bool, Verdict, &Picture, Reading)> = Vec::new();
    for picture in pictures {
        let reading = reader(&picture.gray, values);
        let verdict = match reading.value {
            Some(value) if value == picture.truth => Verdict::Right,
            Some(_) => Verdict::Wrong,
            None => Verdict::Silent,
        };
        let possible = values.contains(&picture.truth);
        println!(
            "{:<4} {:<7} {:<34} truth {:>6} {} read {:>8} distance {:.3}{}",
            if picture.pixel { "pix" } else { "std" },
            match verdict {
                Verdict::Right => "right",
                Verdict::Wrong => "WRONG",
                Verdict::Silent => "silent",
            },
            picture.name,
            picture.truth,
            if possible { "(possible)    " } else { "(NOT possible)" },
            reading.value.map_or("—".to_string(), |v| v.to_string()),
            reading.distance,
            reading.reason.map_or(String::new(), |reason| format!(" reason {}", reason.key())),
        );
        table.push((picture.pixel, verdict, picture, reading));
    }
    for (label, pixel) in [("usual font", false), ("pixel font", true)] {
        let of = |verdict: Verdict| table.iter().filter(|row| row.0 == pixel && row.1 == verdict).count();
        let total = table.iter().filter(|row| row.0 == pixel).count();
        let possible = table.iter().filter(|row| row.0 == pixel && values.contains(&row.2.truth)).count();
        println!(
            "{label}: {total} pictures, right {}, wrong {}, silent {}, truth a possible value in {possible}",
            of(Verdict::Right),
            of(Verdict::Wrong),
            of(Verdict::Silent)
        );
    }
    for row in table.iter().filter(|row| row.1 == Verdict::Wrong) {
        println!("WRONG: {} read {:?} instead of {}", row.2.name, row.3.value, row.2.truth);
    }
    // The readings the list does not hold (digits sure, number read freely): how many, how many of them right.
    let outside: Vec<_> = table.iter().filter(|r| r.3.value.is_some_and(|v| !values.contains(&v))).collect();
    let outside_right = outside.iter().filter(|r| r.1 == Verdict::Right).count();
    println!("readings outside the list: {}, of them right {outside_right}", outside.len());
    let silent_possible = table.iter().filter(|r| r.1 == Verdict::Silent && values.contains(&r.2.truth)).count();
    println!("silent although the value is possible: {silent_possible}");
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixes: Vec<(String, u64)> = Vec::new();
    while let Some(at) = args.iter().position(|a| a == "--fix") {
        let spec = args.get(at + 1).cloned().unwrap_or_default();
        args.drain(at..(at + 2).min(args.len()));
        if let Some((file, value)) = spec.split_once('=')
            && let Ok(value) = value.parse()
        {
            fixes.push((file.to_string(), value));
        }
    }
    let [folder, mining, own @ ..] = args.as_slice() else {
        eprintln!("usage: scans_mess <folder> <mining-data.json> [own digits.json …] [--fix <file>=<value> …]");
        std::process::exit(2);
    };
    let values = possible_values(&MiningData::load(mining));
    println!("{} possible values: {values:?}", values.len());
    let pictures = load(folder, &fixes);
    println!("{} pictures", pictures.len());
    let mut shipped = Templates::default();
    shipped.add_text(SHIPPED_TEMPLATES);
    let mut with_own = shipped.clone();
    for file in own {
        with_own.add_file(file);
    }
    // The way of the app: each grey image has its own templates (own files named `…gruen…` / `…hell…`), and the
    // single grey picture of a folder stands in for both grey images.
    let by_variant = |with_own_files: bool| {
        let mut green = shipped.clone();
        let mut bright = shipped.clone();
        if with_own_files {
            for file in own {
                if file.contains("gruen") {
                    green.add_file(file);
                } else if file.contains("hell") {
                    bright.add_file(file);
                }
            }
        }
        ByVariant { green, bright }
    };
    let app_shipped = by_variant(false);
    let app_own = by_variant(true);
    let through_app = |known: &ByVariant<Templates>| {
        let known = known.clone();
        move |gray: &Gray, values: &[u64]| {
            let images = ByVariant { green: Some(gray.clone()), bright: Some(gray.clone()) };
            read_variants(&images, &known, values).reading
        }
    };
    // Second list: the values of the data and the values the pictures show, to see the reading of the digits apart
    // from the question whether the data know the value.
    let mut widened = values.clone();
    widened.extend(pictures.iter().map(|picture| picture.truth));
    widened.sort_unstable();
    widened.dedup();
    for (list_title, list) in [("list of the data", &values), ("list of the data plus the shown values", &widened)] {
        let plain = |known: &Templates| {
            let known = known.clone();
            move |gray: &Gray, values: &[u64]| read(gray, &known, values)
        };
        run(&format!("read, shipped digits only, {list_title}"), &plain(&shipped), list, &pictures);
        run(&format!("read_variants, shipped digits only, {list_title}"), &through_app(&app_shipped), list, &pictures);
        if !own.is_empty() {
            run(&format!("read, shipped and own digits, {list_title}"), &plain(&with_own), list, &pictures);
            run(
                &format!("read_variants, shipped and own digits, {list_title}"),
                &through_app(&app_own),
                list,
                &pictures,
            );
        }
    }
}
