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

//! Works out the plan of the Stream Deck keys on real data, applies it in memory only and checks every action of the
//! deck afterwards: the key the deck sends, whether it is safe, and which other action of the same group answers to
//! it too. Writes nothing but the report.
//!
//! Run with `cargo test -p versekit-gamedata --release --test deck_keys_real -- --ignored --nocapture` and
//! `VERSEKIT_DECK_ACTIONS` (a file with one action name per line), `VERSEKIT_DECK_MAPS` (an `actionmaps.xml`),
//! `VERSEKIT_DECK_P4K` (a `Data.p4k`) and `VERSEKIT_DECK_REPORT` (the file the report goes to).

#[path = "../src/test_needs.rs"]
mod needs;

use versekit_core::controls::{self, Profile, Source, View};
use versekit_core::game_binding::{self, How};
use versekit_core::joysticks::bindings_from_text;
use versekit_core::joysticks_write;
use versekit_core::streamdeck_fill::{self, Outcome};
use versekit_gamedata::GameData;
use versekit_gamedata::control_profile::profile_xml;

/// The values of the variables a test needs, checked before it starts.
fn var(name: &str) -> String {
    std::env::var(name).expect("checked by `have`")
}

/// Whether every variable is set.
fn have(names: &[&str]) -> bool {
    names.iter().all(|name| needs::var(name).is_some())
}

/// The other actions of the same group that answer to `input` on the keyboard, factory or own.
fn others_on(all: &controls::Devices, action: &str, group: &str, input: &str, profile: &Profile) -> Vec<String> {
    controls::conflicts(all, action, "kb1", input)
        .into_iter()
        .chain(controls::conflicts(all, action, "mo1", input))
        .filter(|e| profile.groups.get(e.action.as_str()).map(String::as_str) == Some(group))
        .map(|e| format!("{}{}", e.action, if e.source == Source::Mine { " (eigen)" } else { "" }))
        .collect()
}

#[test]
#[ignore = "reads the real game and bindings"]
fn every_key_of_the_deck_is_safe_and_its_own_after_the_plan() {
    if !have(&["VERSEKIT_DECK_ACTIONS", "VERSEKIT_DECK_MAPS", "VERSEKIT_DECK_P4K", "VERSEKIT_DECK_REPORT"]) {
        return;
    }
    let names: Vec<String> = std::fs::read_to_string(var("VERSEKIT_DECK_ACTIONS"))
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let maps = std::fs::read_to_string(var("VERSEKIT_DECK_MAPS")).unwrap();
    let game = GameData::open_file(var("VERSEKIT_DECK_P4K")).unwrap();
    let profile = Profile::from_xml(&profile_xml(&game).unwrap()).unwrap();
    let own = bindings_from_text(&maps);
    let items = streamdeck_fill::plan(&names, &own, &profile, &[], false);
    let (adds, dropped, _) = streamdeck_fill::writing_of(&items);
    let mice: Vec<(String, String, String)> = items
        .iter()
        .filter_map(|i| match &i.outcome {
            Outcome::Move { mouse, .. } => Some((i.action.clone(), i.group.clone(), mouse.clone())),
            _ => None,
        })
        .collect();
    let after_text = joysticks_write::fill_text(&maps, &adds, &mice, &dropped).unwrap();
    let mut moved: Vec<String> = mice.iter().map(|(_, _, m)| m.clone()).collect();
    moved.extend(joysticks_write::mouse_inputs(&dropped));
    let after = bindings_from_text(&after_text);
    let all = controls::view(View::All, &after, &profile);
    let mut out = String::from("aktion|plan|taste_danach|quelle|sicher|auch_auf_der_taste\n");
    let mut problems = 0;
    for (name, item) in names.iter().zip(&items) {
        let plan = match &item.outcome {
            Outcome::Add(k) => format!("neu {k}"),
            Outcome::Relocate { from, key, .. } => format!("umziehen {from} -> {key}"),
            Outcome::Restore { from, factory, .. } => format!("werk {from} -> {factory}"),
            Outcome::HasKey => "hat".into(),
            other => format!("{other:?}"),
        };
        let resolved = game_binding::resolve(name, &after, &profile);
        let (key, safe, others) = match &resolved.how {
            How::Keyboard { input, .. } => {
                let safe = !streamdeck_fill::unsafe_input(&all, input);
                let (_, plain) = game_binding::qualified(name, &profile);
                (input.clone(), safe, others_on(&all, plain, &resolved.group, input, &profile))
            }
            other => (format!("({})", other.word()), false, Vec::new()),
        };
        // A key the player bound stays as it is, safe or not: it is no problem of the plan.
        let stays = matches!(item.outcome, Outcome::Kept(_) | Outcome::Suggest { .. });
        if !safe && !stays {
            problems += 1;
        }
        // The player's own mouse button stays; the deck presses it.
        let on_mouse = matches!(&resolved.how, How::Keyboard { keys, .. } if keys.last().is_some_and(|k| k.is_mouse()));
        let source = match (resolved.own, on_mouse) {
            (true, true) => "eigen (Maus)",
            (true, false) => "eigen",
            (false, _) => "werk",
        };
        out.push_str(&format!(
            "{name}|{plan}|{key}|{source}|{}|{}\n",
            if safe {
                "ja"
            } else if stays {
                "eigen, bleibt"
            } else {
                "NEIN"
            },
            others.join(", ")
        ));
    }
    out.push_str(&format!("\nnicht sicher oder nicht sendbar: {problems}\n"));
    out.push_str(&format!(
        "andere Geraetezeilen unberuehrt: {:?}\n",
        joysticks_write_check(&maps, &after_text, &moved)
    ));
    let untouched = joysticks_write_check(&maps, &after_text, &moved);
    std::fs::write(var("VERSEKIT_DECK_REPORT"), out).unwrap();
    assert_eq!(problems, 0, "every key of the deck is safe and can be sent after the plan");
    assert!(untouched, "no stick, pad or other mouse line changed");
}

/// Writes the factory keys of the game actions of the deck the plugin brings (`streamdeck-plugin/werkstasten.json`):
/// each action with a safe key or mouse button of the factory setting, and how the game takes it. Needs
/// `VERSEKIT_DECK_ACTIONS`, `VERSEKIT_DECK_P4K` and `VERSEKIT_DECK_FACTORY` (the file written).
///
/// The plugin presses these keys without knowing the channel of the game: with `VERSEKIT_DECK_P4K_ALSO` (the
/// `Data.p4k` of the other channel) each timing is one both channels take ([`controls::Timing::for_both`]), so that a
/// mode key 5.0 taps and LIVE presses is tapped. The keys come from `VERSEKIT_DECK_P4K` alone.
#[test]
#[ignore = "reads the real game"]
fn the_factory_keys_of_the_deck_are_written_for_the_plugin() {
    if !have(&["VERSEKIT_DECK_ACTIONS", "VERSEKIT_DECK_P4K", "VERSEKIT_DECK_FACTORY"]) {
        return;
    }
    let names: Vec<String> = std::fs::read_to_string(var("VERSEKIT_DECK_ACTIONS"))
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let game = GameData::open_file(var("VERSEKIT_DECK_P4K")).unwrap();
    let profile = Profile::from_xml(&profile_xml(&game).unwrap()).unwrap();
    let also = std::env::var("VERSEKIT_DECK_P4K_ALSO")
        .ok()
        .map(|file| Profile::from_xml(&profile_xml(&GameData::open_file(file).unwrap()).unwrap()).unwrap());
    let all = controls::view(View::All, &[], &profile);
    let mut entries = serde_json::Map::new();
    for name in &names {
        let resolved = game_binding::resolve(name, &[], &profile);
        let How::Keyboard { input, .. } = &resolved.how else { continue };
        if streamdeck_fill::unsafe_input(&all, input) {
            continue;
        }
        let own = profile.timing_of(name);
        let timing = also.as_ref().map_or(own, |other| own.for_both(other.timing_of(name))).word();
        entries.insert(name.clone(), serde_json::json!({"eingabe": input, "halten": timing}));
    }
    let value = serde_json::json!({
        "hinweis": "Werksbelegung der Spielaktionen der VerseKit-Profile, aus der defaultProfile.xml des Spiels (tests/deck_keys_real.rs); „halten“ gilt für beide Kanäle (LIVE und PTU). Das Plugin drückt sie, solange es von VerseKit noch keine Tabelle bekam.",
        "fassung": 1,
        "sprache": "de",
        "von_versekit": false,
        "aktionen": entries,
    });
    std::fs::write(var("VERSEKIT_DECK_FACTORY"), serde_json::to_string_pretty(&value).unwrap() + "\n").unwrap();
}

/// What the card of missing bindings offers on a copy of the player's files: the bar of the deck took a key of his in
/// an older version (`VERSEKIT_DECK_RECORD`, the record), his remembered state (`VERSEKIT_DECK_MEMORY`) still holds it.
/// Reads copies only; needs `VERSEKIT_DECK_MAPS` (the file of now), `VERSEKIT_DECK_P4K` and `VERSEKIT_DECK_ACTIONS`.
#[test]
#[ignore = "reads the real game and bindings"]
fn the_key_an_older_bar_took_is_offered_back_on_the_card_and_the_bar_leaves_it() {
    use versekit_core::joysticks_carry as carry;
    if !have(&[
        "VERSEKIT_DECK_RECORD",
        "VERSEKIT_DECK_MEMORY",
        "VERSEKIT_DECK_MAPS",
        "VERSEKIT_DECK_P4K",
        "VERSEKIT_DECK_ACTIONS",
        "VERSEKIT_DECK_REPORT",
    ]) {
        return;
    }
    let home = std::env::temp_dir().join(format!("versekit-deck-real-{}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let home_text = home.to_string_lossy().replace('\\', "/");
    let vars = [("VERSEKIT_HOME", home_text.as_str()), ("HOME", home_text.as_str())];
    let paths = versekit_core::paths::Paths::new(versekit_core::paths::Host::new(
        versekit_core::pypath::Flavor::native(),
        &vars,
        &home_text,
    ));
    std::fs::create_dir_all(std::path::Path::new(&paths.app_file(streamdeck_fill::RECORD_FILE)).parent().unwrap())
        .unwrap();
    std::fs::copy(var("VERSEKIT_DECK_RECORD"), paths.app_file(streamdeck_fill::RECORD_FILE)).unwrap();
    std::fs::copy(var("VERSEKIT_DECK_MEMORY"), paths.app_file(versekit_core::joysticks_memory::FILE)).unwrap();
    let game = GameData::open_file(var("VERSEKIT_DECK_P4K")).unwrap();
    let profile = Profile::from_xml(&profile_xml(&game).unwrap()).unwrap();
    let now_text = std::fs::read_to_string(var("VERSEKIT_DECK_MAPS")).unwrap();
    // The file as the older bar left it: his line of the ammunition taken out.
    let taken = joysticks_write::fill_text(&now_text, &[], &[], &[("ammoRepool".into(), "kb1_lshift+r".into())])
        .expect("the older writing");
    let target = carry::own_of_text(&taken);
    let deck = streamdeck_fill::deck_changed(&paths);
    let mut report = format!("deck_changed: {deck:?}\n");
    let mut offered = Vec::new();
    for channel in versekit_core::joysticks_memory::channels(&paths) {
        let Some(kept) = &channel.remembered else { continue };
        for gap in carry::diff(&kept.held, &target, &profile) {
            let shown = gap.lost() && gap.restorable() && !deck.contains(&gap.action);
            report.push_str(&format!(
                "{} {} lost={} shown={shown} wanted={:?}\n",
                channel.name,
                gap.action,
                gap.lost(),
                gap.wanted
            ));
            if shown {
                offered.push(gap.action.clone());
            }
        }
    }
    std::fs::write(var("VERSEKIT_DECK_REPORT"), report).unwrap();
    let _ = std::fs::remove_dir_all(&home);
    assert!(offered.iter().any(|a| a == "ammoRepool"), "the card offers his key back: {offered:?}");
    let own = bindings_from_text(&now_text);
    let names: Vec<String> = std::fs::read_to_string(var("VERSEKIT_DECK_ACTIONS"))
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let items = streamdeck_fill::plan(&names, &own, &profile, &[], false);
    assert!(items.iter().all(|i| !matches!(i.outcome, Outcome::Restore { .. })), "the bar takes no key");
    // And on the file with his key in it: the bar leaves it.
    let ammo = names.iter().position(|n| n == "ammoRepool").expect("ammoRepool on the deck");
    assert_eq!(items[ammo].outcome, Outcome::HasKey, "{:?}", items[ammo]);
}

/// Whether the writing left every stick, pad and mouse line but the allowed mouse lines as they were.
fn joysticks_write_check(old: &str, new: &str, mice: &[String]) -> bool {
    let lines = |text: &str| joysticks_write::other_device_lines(text);
    let (mut before, mut after) = (lines(old), lines(new));
    before.retain(|line| match after.iter().position(|l| l == line) {
        Some(at) => {
            after.remove(at);
            false
        }
        None => true,
    });
    before
        .iter()
        .chain(after.iter())
        .all(|line| mice.iter().any(|m| line.eq_ignore_ascii_case(&format!("<rebind input=\"mo1_{m}\"/>"))))
}
