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

//! The symbols of the game itself, from Cloud Imperium Games (`tools/symbol-vorlagen-cig/`, with their licence in
//! `LICENSE.md` beside them): the one set beside Lucide the telemetry values and the Stream Deck use.
//!
//! The files stand there as CIG ships them. Here they are made white in one colour, so that they can be tinted like
//! the Lucide symbols: every fill becomes white, and the opacity a part carries in its id (`id="opacity:20"`, which
//! the drawing tool of CIG reads) becomes an attribute a renderer understands.
//!
//! The shield of the CrimeStat is put together from two files, as the game draws it: the outline, and inside it the
//! stars of the level or, at level 0, the tick.

use std::sync::OnceLock;

use regex::Regex;

/// The licence of the files, kept with them.
pub const LICENCE: &str = include_str!("../../../tools/symbol-vorlagen-cig/LICENSE.md");

macro_rules! files {
    ($($name:literal => $file:literal),* $(,)?) => {
        /// The files of CIG, by the name VerseKit gives them.
        const FILES: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("../../../tools/symbol-vorlagen-cig/", $file)))),*
        ];
    };
}

files!(
    "cig-armistice" => "armistice__icon_common_minimap_armistice_zone.svg",
    "cig-shield" => "crimestat__PU_Status_Widget_crime_shield_outline.svg",
    "cig-stars-1" => "crimestat__PU_Status_Widget_crime_shield_1_star.svg",
    "cig-stars-2" => "crimestat__PU_Status_Widget_crime_shield_2_star.svg",
    "cig-stars-3" => "crimestat__PU_Status_Widget_crime_shield_3_star.svg",
    "cig-stars-4" => "crimestat__PU_Status_Widget_crime_shield_4_star.svg",
    "cig-stars-5" => "crimestat__PU_Status_Widget_crime_shield_5_star.svg",
    "cig-tick" => "crimestat__PU_Status_Widget_crime_shield_tick_neutral.svg",
    "cig-uee" => "crimestat__icon_common_status_widget_crime_uee.svg",
    "cig-advocacy" => "crimestat__icon_common_status_widget_crime_advocacy.svg",
    "cig-countermeasures" => "countermeasures__Engineering_Icon_ItemCountermeasure.svg",
    "cig-location" => "location__icon_common_location_pin.svg",
    "cig-quantum" => "quantum_drive__Engineering_Icon_ItemQuantumDrive.svg",
    "cig-health" => "vitals.health__HealthIcon.svg",
    "cig-hunger" => "vitals.hunger__Starvation.svg",
    "cig-oxygen" => "vitals.oxygen__O2Tank.svg",
    "cig-thirst" => "vitals.thirst__Dehydration.svg",
    "cig-suffocation" => "vitals.suffocation__icon_common_status_widget_suffocating.svg",
    "cig-temperature" => "vitals.temperature__TempBodyIcon.svg",
    "cig-radiation" => "radiation__icon_common_radiation.svg",
);

/// The shield of the CrimeStat by level: 0 with the tick, 1 to 5 with that many stars.
pub const CRIMESTAT: [&str; 6] =
    ["cig-crimestat-0", "cig-crimestat-1", "cig-crimestat-2", "cig-crimestat-3", "cig-crimestat-4", "cig-crimestat-5"];

/// The parts the shields are made of: they are no symbol of their own.
const PARTS: [&str; 7] =
    ["cig-shield", "cig-stars-1", "cig-stars-2", "cig-stars-3", "cig-stars-4", "cig-stars-5", "cig-tick"];

/// The shield of a CrimeStat level; a level outside 0 to 5 is held to the nearest end.
pub fn crimestat(level: i64) -> &'static str {
    CRIMESTAT[usize::try_from(level.clamp(0, 5)).unwrap_or(0)]
}

/// The level of a shield of the CrimeStat by its name; `None` for any other name.
pub fn crimestat_level(name: &str) -> Option<i64> {
    CRIMESTAT.iter().position(|known| *known == name).and_then(|at| i64::try_from(at).ok())
}

/// A symbol of the set as the inside of a square 24 wide, the way the Stream Deck draws its symbols: fitted and
/// centred, filled in `currentColor`, without lines.
pub fn body_24(name: &str) -> Option<String> {
    let svg = svg(name)?;
    let view: Vec<f32> = svg
        .split("viewBox=\"")
        .nth(1)?
        .split('"')
        .next()?
        .split([' ', ','])
        .filter_map(|part| part.parse().ok())
        .collect();
    let [left, top, width, height] = view[..] else { return None };
    let scale = 24.0 / width.max(height);
    let (x, y) = ((24.0 - width * scale) / 2.0 - left * scale, (24.0 - height * scale) / 2.0 - top * scale);
    let painted = inside(&svg).replace("#FFFFFF", "currentColor");
    Some(format!(
        r#"<g transform="translate({x} {y}) scale({scale})" stroke="none" fill="currentColor">{}</g>"#,
        painted.trim()
    ))
}

/// Every symbol of the set, the shields included, without the parts.
pub fn names() -> impl Iterator<Item = &'static str> {
    FILES.iter().map(|(name, _)| *name).filter(|name| !PARTS.contains(name)).chain(CRIMESTAT)
}

/// Is this a name of the set?
pub fn is_cig(name: &str) -> bool {
    names().any(|known| known == name)
}

fn file(name: &str) -> Option<&'static str> {
    FILES.iter().find(|(known, _)| *known == name).map(|(_, svg)| *svg)
}

/// What stands between the opening `<svg …>` and the closing `</svg>`.
fn inside(svg: &str) -> &str {
    let start = svg.find("<svg").and_then(|at| svg[at..].find('>').map(|end| at + end + 1)).unwrap_or(0);
    let end = svg.rfind("</svg>").unwrap_or(svg.len());
    svg.get(start..end).unwrap_or("")
}

/// The SVG in one colour, white, ready to be tinted: every fill white, the opacity of a part from its id.
pub fn white(svg: &str) -> String {
    static FILL: OnceLock<Regex> = OnceLock::new();
    static OPACITY: OnceLock<Regex> = OnceLock::new();
    let fill =
        FILL.get_or_init(|| Regex::new(r#"(fill\s*[=:]\s*["']?)(?:#[0-9A-Fa-f]{3,8}|currentColor)"#).expect("pattern"));
    let opacity = OPACITY.get_or_init(|| Regex::new(r#"id="opacity:(\d{1,3})"#).expect("pattern"));
    let filled = fill.replace_all(svg, "${1}#FFFFFF");
    let made = opacity
        .replace_all(&filled, |hit: &regex::Captures| {
            let share = hit[1].parse::<u32>().unwrap_or(100).min(100);
            format!("opacity=\"{}\" id=\"opacity:{}", f64::from(share) / 100.0, &hit[1])
        })
        .into_owned();
    // A part without a fill of its own is drawn black: the whole symbol gets white as the fill its parts take.
    match made.find("<svg") {
        Some(at) => format!("{}<svg fill=\"#FFFFFF\"{}", &made[..at], &made[at + 4..]),
        None => made,
    }
}

/// The white SVG of a file of the set by its file name in [`FILES`], the parts of the shields included; `None` for a
/// name it does not have.
pub fn part(name: &str) -> Option<String> {
    file(name).map(white)
}

/// The white SVG of a symbol of the set; `None` for a name it does not have.
pub fn svg(name: &str) -> Option<String> {
    if let Some(at) = CRIMESTAT.iter().position(|known| *known == name) {
        let shield = file("cig-shield")?;
        let mark = if at == 0 { file("cig-tick")? } else { file(&format!("cig-stars-{at}"))? };
        let end = shield.rfind("</svg>")?;
        return Some(white(&format!("{}{}{}", &shield[..end], inside(mark), &shield[end..])));
    }
    if PARTS.contains(&name) {
        return None;
    }
    file(name).map(white)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_symbol_is_white_and_parses() {
        let names: Vec<&str> = names().collect();
        assert_eq!(names.len(), 13 + 6, "13 files of their own and 6 shields");
        let colours = Regex::new(r#"fill\s*[=:]\s*["']?#([0-9A-Fa-f]{3,8})"#).expect("pattern");
        for name in names {
            let svg = svg(name).unwrap_or_else(|| panic!("{name}"));
            assert!(svg.contains("<svg") && svg.trim_end().ends_with("</svg>"), "{name}");
            let found: Vec<String> = colours.captures_iter(&svg).map(|hit| hit[1].to_string()).collect();
            assert!(!found.is_empty(), "{name}: the fills are found");
            assert!(found.iter().all(|colour| colour == "FFFFFF"), "{name}: every fill white: {found:?}");
            assert!(
                roxmltree::Document::parse_with_options(
                    &svg,
                    roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }
                )
                .is_ok(),
                "{name} parses"
            );
        }
    }

    #[test]
    fn the_shield_has_as_many_stars_as_the_level_and_the_tick_at_zero() {
        let stars = |svg: &str| svg.matches("<polygon").count();
        let outline = svg("cig-crimestat-0").expect("level 0");
        assert!(outline.contains("M89.1,7.9") && outline.contains("M76.4,124.5"), "the outline and the tick");
        assert_eq!(stars(&outline), 0);
        for level in 1..=5 {
            let shield = svg(crimestat(level)).expect("shield");
            assert!(shield.contains("M89.1,7.9"), "level {level}: the outline");
            assert_eq!(stars(&shield), usize::try_from(level).unwrap_or(0), "level {level}");
            assert!(!shield.contains("M76.4,124.5"), "no tick from level 1 on");
        }
        assert_eq!(crimestat(-2), "cig-crimestat-0");
        assert_eq!(crimestat(9), "cig-crimestat-5");
        assert_eq!(svg("cig-stars-3"), None, "a part is no symbol");
        assert_eq!(svg("wallet"), None);
    }

    #[test]
    fn the_colours_become_white_and_the_opacity_of_an_id_an_attribute() {
        let made = white(
            r##"<svg><path fill="#1E1E1E"/><g style="fill:#BEE7FA"/><circle id="opacity:20" fill="#FFF"/></svg>"##,
        );
        assert_eq!(
            made,
            r##"<svg fill="#FFFFFF"><path fill="#FFFFFF"/><g style="fill:#FFFFFF"/><circle opacity="0.2" id="opacity:20" fill="#FFFFFF"/></svg>"##
        );
        let bare = svg("cig-countermeasures").expect("countermeasures");
        assert!(bare.contains("<svg fill=\"#FFFFFF\""), "parts without a fill of their own are white too");
        assert!(svg("cig-uee").expect("uee").contains("opacity=\"0.2\""), "the circle behind the emblem stays faint");
        assert!(
            svg("cig-health").expect("health").contains("#FFFFFF")
                && !svg("cig-health").expect("health").contains("1E1E1E")
        );
    }

    #[test]
    fn a_symbol_fits_the_square_of_the_stream_deck_and_takes_its_colour() {
        for name in names() {
            let body = body_24(name).unwrap_or_else(|| panic!("{name}"));
            assert!(body.starts_with("<g transform=\"translate(") && body.ends_with("</g>"), "{name}");
            assert!(!body.contains("<svg") && !body.contains("<!--") && !body.contains("#FFFFFF"), "{name}");
            assert!(body.contains("currentColor"), "{name}");
        }
        // The shield, 178.1 × 219.5: as high as the square, in the middle across.
        let shield = body_24("cig-crimestat-2").expect("shield");
        let scale = 24.0 / 219.5_f32;
        assert!(shield.contains(&format!("scale({scale})")), "{shield}");
        assert!(shield.contains(&format!("translate({} 0)", (24.0 - 178.1 * scale) / 2.0)), "{shield}");
        assert_eq!(body_24("cig-stars-2"), None);
        assert_eq!(crimestat_level("cig-crimestat-4"), Some(4));
        assert_eq!(crimestat_level("cig-uee"), None);
    }

    #[test]
    fn the_licence_of_cig_is_kept_with_the_files() {
        assert!(LICENCE.starts_with("Copyright (c) Cloud Imperium Games."));
        assert!(LICENCE.contains("You keep this notice with the files."));
    }
}
