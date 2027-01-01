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

//! The decks whose size the player sets: the profile of each size, and the way from one size to another. The plugin
//! runs here on the profiles it ships.

use super::*;
use crate::plugin::AREA_HOLD;
use crate::plugin::sizes::{GOAL_KEPT, SIZE_SETTLED, page_of_key, same_page, size_mark};
use std::collections::BTreeSet;
use versekit_core::streamdeck::PROFILE_SIZES;

fn file_of(source: &str) -> Vec<u8> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    std::fs::read(folder.join(format!("{source}.streamDeckProfile"))).unwrap_or_else(|e| panic!("{source}: {e}"))
}

/// The keys of a page of a profile: their places and settings.
type Keys = Vec<((u64, u64), Value)>;

/// The pages of a profile in their order.
fn pages_of(source: &str) -> Vec<Keys> {
    let file = file_of(source);
    let entries = versekit_core::zip::entries(&file).expect("zip");
    let read = |name: &str| -> Value {
        let entry = entries.iter().find(|e| e.name.eq_ignore_ascii_case(name)).unwrap_or_else(|| panic!("{name}"));
        serde_json::from_slice(&versekit_core::zip::read(&file, entry).expect("entry")).expect("json")
    };
    let top = entries
        .iter()
        .find(|e| e.name.split('/').count() == 2 && e.name.ends_with("manifest.json"))
        .expect("the manifest at the top");
    let folder = top.name.trim_end_matches("manifest.json");
    let head = read(&top.name);
    let ids = head["Pages"]["Pages"].as_array().expect("pages");
    ids.iter()
        .map(|id| {
            let page = read(&format!("{folder}Profiles/{}/manifest.json", id.as_str().expect("id")));
            let keypad = page["Controllers"].as_array().expect("controllers").iter().find(|c| c["Type"] == "Keypad");
            keypad.expect("keys")["Actions"]
                .as_object()
                .expect("places")
                .iter()
                .map(|(place, key)| {
                    let (column, row) = place.split_once(',').expect("place");
                    ((column.parse().expect("column"), row.parse().expect("row")), key["Settings"].clone())
                })
                .collect()
        })
        .collect()
}

/// The plugin with every shipped profile of the decks whose size the player sets, their pages known.
fn with_sizes(global: Value) -> (Plugin, FakeVerse) {
    let mut profiles = Vec::new();
    let mut pages = HashMap::new();
    for (base, _) in PROFILE_SIZES {
        for lang in ["DE", "EN"] {
            let source = format!("{base}-{lang}");
            pages.insert(ed(&source), profile_pages(&file_of(&source)));
            profiles.push(ed(&source));
        }
    }
    let mut plugin = Plugin::new("PLUGIN", profiles);
    plugin.pages = pages;
    plugin.fixed_now = Some(Instant::now());
    let mut verse = FakeVerse::new();
    plugin.poll(&mut verse);
    plugin.on_event(&json!({"event": "didReceiveGlobalSettings", "payload": {"settings": global}}), &mut verse);
    (plugin, verse)
}

fn sized(event: &str, kind: u64, columns: u64, rows: u64) -> Value {
    json!({"event": event, "device": "V",
           "deviceInfo": {"type": kind, "name": "Deck", "size": {"columns": columns, "rows": rows}}})
}

/// The keys that carry the page of the profile `source` appear in place of the ones before, as the Stream Deck
/// program does it at a change of page or profile.
fn show(plugin: &mut Plugin, verse: &mut FakeVerse, source: &str, page: usize) -> Vec<Value> {
    let mut out = Vec::new();
    let before: Vec<String> = plugin.keys.keys().cloned().collect();
    for context in before {
        out.extend(plugin.on_event(&json!({"event": "willDisappear", "context": context, "payload": {}}), verse));
    }
    for (n, (_, mut settings)) in pages_of(source)[page].iter().cloned().enumerate() {
        if !settings["profil"].is_string() {
            continue;
        }
        settings["ausgabe"] = json!(edition_of(source));
        out.extend(plugin.on_event(
            &json!({"event": "willAppear", "action": Action::PageSwitch.uuid(), "context": format!("S{n}"),
                    "device": "V", "payload": {"settings": settings, "controller": "Keypad"}}),
            verse,
        ));
    }
    out
}

/// The edition the plugin brings the profile `source` in.
fn edition_of(source: &str) -> u32 {
    let base = source.rsplit_once('-').map_or(source, |(base, _)| base);
    edition_for(base, PROFILE_EDITION)
}

/// The switches in `out`: the profile without folder and edition, and the page.
fn switches(out: &[Value]) -> Vec<(String, Option<u64>)> {
    events(out, "switchToProfile")
        .iter()
        .map(|e| {
            let profile = e["payload"]["profile"].as_str().unwrap_or("").trim_start_matches("profiles/");
            let name = profile.rsplit_once('-').map_or(profile, |(name, _)| name);
            (name.to_string(), e["payload"]["page"].as_u64())
        })
        .collect()
}

fn wait(plugin: &mut Plugin, time: Duration) {
    plugin.fixed_now = plugin.fixed_now.map(|at| at + time);
}

fn page_named(source: &str, name: &str) -> usize {
    profile_pages(&file_of(source)).iter().position(|n| n == name).unwrap_or_else(|| panic!("{source}: {name}"))
}

const V84: &str = "VerseKit-StreamDeck-Virtual8x4-DE";
const V53: &str = "VerseKit-StreamDeck-Virtual5x3-DE";
const V34: &str = "VerseKit-StreamDeck-Virtual3x4-DE";
const V32: &str = "VerseKit-StreamDeck-Virtual3x2-DE";
const M84: &str = "VerseKit-StreamDeck-Mobile-DE";
const M53: &str = "VerseKit-StreamDeck-Mobile5x3-DE";

/// The profile of the edition before stays on the deck of the player, and its keys name the profile without an
/// edition: its page numbers must not be used on the pages of today.
#[test]
fn a_page_key_of_an_earlier_edition_goes_to_the_start_page() {
    let on_foot = streamdeck::DevicePage::OnFoot.number_in(&profile_pages(&file_of(V84))).expect("on foot") as u64;
    let other = page_named(V84, "Bergbau") as u64;
    assert_ne!(on_foot, other);
    for (edition, wanted) in [(11, on_foot), (12, other), (PROFILE_EDITION, other)] {
        let (mut plugin, mut verse) = with_sizes(json!({}));
        plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
        let settings = json!({"profil": V84, "seite_nr": other, "ausgabe": edition});
        plugin.on_event(
            &json!({"event": "willAppear", "action": Action::PageSwitch.uuid(), "context": "K",
                    "device": "V", "payload": {"settings": settings, "controller": "Keypad"}}),
            &mut verse,
        );
        let out = plugin.on_event(&json!({"event": "keyDown", "context": "K"}), &mut verse);
        assert_eq!(switches(&out), [(V84.to_string(), Some(wanted))], "edition {edition}");
    }
}

#[test]
fn a_deck_gets_the_largest_profile_that_fits_its_size() {
    for (kind, label) in [(3, "Mobile"), (11, "Virtual")] {
        for ((columns, rows), wanted) in [
            ((8, 4), Some("8x4")),
            ((8, 8), Some("8x4")),
            ((7, 4), Some("5x3")),
            ((5, 3), Some("5x3")),
            ((5, 8), Some("5x3")),
            ((4, 4), Some("3x4")),
            ((3, 4), Some("3x4")),
            ((8, 2), Some("3x2")),
            ((3, 3), Some("3x2")),
            ((3, 2), Some("3x2")),
            ((2, 8), None),
            ((8, 1), None),
        ] {
            let (mut plugin, mut verse) = with_sizes(json!({}));
            let out = plugin.on_event(&sized("deviceDidConnect", kind, columns, rows), &mut verse);
            let wanted = wanted.map(|size| {
                let size = if (kind, size) == (3, "8x4") { "" } else { size };
                format!("VerseKit-StreamDeck-{label}{size}-DE")
            });
            let offered: Vec<String> = switches(&out).into_iter().map(|(profile, _)| profile).collect();
            assert_eq!(offered, Vec::from_iter(wanted.clone()), "{label} {columns}×{rows}");
            let hint = verse.commands.contains(&Command::DeviceHint(Some("Deck".into())));
            assert_eq!(hint, wanted.is_none(), "{label} {columns}×{rows}: without a profile VerseKit is told");
        }
    }
    // The English one where VerseKit speaks English.
    let (mut plugin, mut verse) = with_sizes(json!({}));
    verse.set("sprache", json!("en"));
    plugin.poll(&mut verse);
    let out = plugin.on_event(&sized("deviceDidConnect", 11, 5, 3), &mut verse);
    assert_eq!(switches(&out)[0].0, "VerseKit-StreamDeck-Virtual5x3-EN");
}

#[test]
fn a_mobile_that_has_its_profile_is_not_asked_again_and_another_size_is_asked_once() {
    let had = json!({"profil_angeboten": [offer_mark("V", PROFILE_EDITION)], "profil_da": {"V": ed(M84)}});
    // As before the sizes: 8 × 4, and the 8 × 8 a program before 7.0 reports for every Mobile.
    for (columns, rows) in [(8, 4), (8, 8)] {
        let (mut plugin, mut verse) = with_sizes(had.clone());
        let out = plugin.on_event(&sized("deviceDidConnect", 3, columns, rows), &mut verse);
        assert!(switches(&out).is_empty(), "{columns}×{rows}: {out:?}");
    }
    // Its size is another one: the profile for it is offered, once over all starts.
    let (mut plugin, mut verse) = with_sizes(had);
    let out = plugin.on_event(&sized("deviceDidConnect", 3, 5, 3), &mut verse);
    assert_eq!(switches(&out), [(M53.to_string(), None)]);
    let kept = events(&out, "setGlobalSettings")[0]["payload"].clone();
    let (mut plugin, mut verse) = with_sizes(kept);
    for _ in 0..3 {
        let out = plugin.on_event(&sized("deviceDidConnect", 3, 5, 3), &mut verse);
        assert!(switches(&out).is_empty(), "{out:?}");
        wait(&mut plugin, OFFER_PAUSE);
        assert!(switches(&plugin.poll(&mut verse)).is_empty());
    }
}

/// Both sizes were installed: the deck goes to the same page of the other one, after the size stood still.
#[test]
fn another_size_shows_the_same_page_once_the_size_stands_still() {
    let had = json!({
        "profil_angeboten": [offer_mark("V", PROFILE_EDITION),
                             size_mark("V", 11, "VerseKit-StreamDeck-Virtual5x3", PROFILE_EDITION),
                             size_mark("V", 11, "VerseKit-StreamDeck-Virtual3x4", PROFILE_EDITION)],
        "profil_da_groessen": {"V": [ed(V84), ed(V53)]},
    });
    let (mut plugin, mut verse) = with_sizes(had);
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    let mining = page_named(V84, "Bergbau");
    show(&mut plugin, &mut verse, V84, mining);
    // On the way to 5 × 3 the program reports every size between; none of them counts.
    for columns in [7, 6, 5] {
        let out = plugin.on_event(&sized("deviceDidChange", 11, columns, 4), &mut verse);
        assert!(switches(&out).is_empty());
        wait(&mut plugin, SIZE_SETTLED / 2);
        assert!(plugin.busy(), "the plugin wants to be called");
        assert!(switches(&plugin.tick(&mut verse)).is_empty(), "the size still changes");
    }
    plugin.on_event(&sized("deviceDidChange", 11, 5, 3), &mut verse);
    wait(&mut plugin, SIZE_SETTLED);
    let wanted = [(V53.to_string(), Some(page_named(V53, "Bergbau") as u64))];
    assert_eq!(switches(&plugin.tick(&mut verse)), wanted);
    assert!(switches(&plugin.tick(&mut verse)).is_empty(), "once");
    // Its keys come with the page: no further switch, no question.
    let out = show(&mut plugin, &mut verse, V53, page_named(V53, "Bergbau"));
    assert!(switches(&out).is_empty(), "{out:?}");
    assert!(!plugin.sizes_due(), "at rest");
    // A profile that was offered and not installed: the deck keeps what it shows, without a question.
    plugin.on_event(&sized("deviceDidChange", 11, 3, 4), &mut verse);
    wait(&mut plugin, SIZE_SETTLED);
    let out = plugin.tick(&mut verse);
    assert!(switches(&out).is_empty(), "{out:?}");
    assert!(switches(&plugin.poll(&mut verse)).is_empty());
    // And back to the first size.
    plugin.on_event(&sized("deviceDidChange", 11, 8, 4), &mut verse);
    wait(&mut plugin, SIZE_SETTLED);
    assert_eq!(switches(&plugin.tick(&mut verse)), [(V84.to_string(), Some(page_named(V84, "Bergbau") as u64))]);
}

/// A size back where it was before it settled leaves the deck alone.
#[test]
fn a_size_that_comes_back_moves_nothing() {
    let (mut plugin, mut verse) = with_sizes(json!({"profil_da_groessen": {"V": [ed(V84), ed(V53)]}}));
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    show(&mut plugin, &mut verse, V84, 0);
    wait(&mut plugin, OFFER_PAUSE);
    plugin.on_event(&sized("deviceDidChange", 11, 5, 3), &mut verse);
    plugin.on_event(&sized("deviceDidChange", 11, 8, 4), &mut verse);
    wait(&mut plugin, SIZE_SETTLED);
    assert!(switches(&plugin.tick(&mut verse)).is_empty());
    assert!(!plugin.sizes_due(), "done");
}

/// The profile of the new size is not there yet: it is offered with the page, and the deck shows that page once it is
/// installed, also where the program opened it on its first one.
#[test]
fn a_size_not_installed_yet_is_offered_with_the_page_and_opens_on_it() {
    let (mut plugin, mut verse) = with_sizes(json!({}));
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    wait(&mut plugin, OFFER_SETTLED);
    show(&mut plugin, &mut verse, V84, page_named(V84, "Emotes 2"));
    let out = plugin.on_event(&sized("deviceDidChange", 11, 3, 2), &mut verse);
    assert!(switches(&out).is_empty(), "not while the size changes");
    assert!(switches(&plugin.poll(&mut verse)).is_empty());
    wait(&mut plugin, SIZE_SETTLED);
    let pages = profile_pages(&file_of(V32));
    // „Emotes 2“ is a page of the layout of its own, the second page of „Emotes“ is „Emotes (2)“.
    let goal = pages.iter().position(|n| n == "Emotes 2").expect("page");
    assert_eq!(switches(&plugin.tick(&mut verse)), [(V32.to_string(), Some(goal as u64))]);
    assert!(switches(&plugin.tick(&mut verse)).is_empty(), "one question");
    // The player answers after a while; the program shows the first page.
    wait(&mut plugin, Duration::from_secs(40));
    let out = show(&mut plugin, &mut verse, V32, 0);
    assert_eq!(switches(&out), [(V32.to_string(), Some(goal as u64))]);
    let out = show(&mut plugin, &mut verse, V32, goal);
    assert!(switches(&out).is_empty(), "{out:?}");
}

/// A profile seen on the deck and never offered by the plugin: the way to it is one switch, no offer beside it.
#[test]
fn a_profile_seen_but_never_offered_is_switched_to_once() {
    let had = json!({"profil_angeboten": [offer_mark("V", PROFILE_EDITION)],
                     "profil_da_groessen": {"V": [ed(V84), ed(V53)]}});
    let (mut plugin, mut verse) = with_sizes(had);
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    show(&mut plugin, &mut verse, V84, page_named(V84, "Bergbau"));
    plugin.on_event(&sized("deviceDidChange", 11, 5, 3), &mut verse);
    wait(&mut plugin, SIZE_SETTLED);
    let wanted = [(V53.to_string(), Some(page_named(V53, "Bergbau") as u64))];
    assert_eq!(switches(&plugin.tick(&mut verse)), wanted);
    wait(&mut plugin, OFFER_PAUSE);
    assert!(switches(&plugin.poll(&mut verse)).is_empty(), "no second question");
    assert!(!plugin.sizes_due(), "at rest");
}

/// Without VerseKit a new size cannot be offered: the plugin does not wake for it all the time, and the offer comes
/// with VerseKit.
#[test]
fn a_new_size_without_versekit_waits_at_rest_and_is_offered_with_it() {
    let (mut plugin, mut verse) = with_sizes(json!({"profil_angeboten": [offer_mark("V", PROFILE_EDITION)]}));
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    show(&mut plugin, &mut verse, V84, 0);
    plugin.missing = Some(Missing::Unreachable);
    plugin.on_event(&sized("deviceDidChange", 11, 5, 3), &mut verse);
    assert!(plugin.sizes_due(), "the size may still change");
    wait(&mut plugin, SIZE_SETTLED);
    assert!(switches(&plugin.tick(&mut verse)).is_empty());
    assert!(!plugin.sizes_due(), "at rest");
    plugin.missing = None;
    assert!(plugin.sizes_due());
    assert_eq!(switches(&plugin.tick(&mut verse)).len(), 1);
    assert!(!plugin.sizes_due());
}

/// A deck too small for every profile grows: once the size settled, the plugin wakes by itself and offers the profile.
#[test]
fn a_deck_that_grows_to_a_size_with_a_profile_is_offered_it_by_itself() {
    let (mut plugin, mut verse) = with_sizes(json!({}));
    plugin.on_event(&sized("deviceDidConnect", 11, 2, 2), &mut verse);
    let out = plugin.on_event(&sized("deviceDidChange", 11, 5, 3), &mut verse);
    assert!(switches(&out).is_empty(), "the size may still change");
    wait(&mut plugin, SIZE_SETTLED);
    assert!(plugin.busy(), "the plugin wants to be called");
    assert_eq!(switches(&plugin.tick(&mut verse)).iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), [V53]);
    assert!(!plugin.sizes_due(), "at rest");
}

/// The player said no to the profile of the new size and installs it another day: it opens on its own page.
#[test]
fn a_profile_installed_much_later_does_not_jump_to_the_page_of_that_day() {
    for late in [false, true] {
        let (mut plugin, mut verse) = with_sizes(json!({"profil_angeboten": [offer_mark("V", PROFILE_EDITION)]}));
        plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
        show(&mut plugin, &mut verse, V84, page_named(V84, "Emotes"));
        plugin.on_event(&sized("deviceDidChange", 11, 3, 2), &mut verse);
        wait(&mut plugin, SIZE_SETTLED);
        assert_eq!(switches(&plugin.tick(&mut verse)).len(), 1, "the question");
        wait(&mut plugin, if late { GOAL_KEPT + Duration::from_secs(1) } else { GOAL_KEPT });
        let out = show(&mut plugin, &mut verse, V32, 0);
        assert_eq!(switches(&out).is_empty(), late, "{out:?}");
    }
}

/// On a profile of the player a change of the size asks nothing and moves nothing; the way into the profile of the
/// plugin goes to the one that fits.
#[test]
fn a_player_on_an_own_profile_is_left_alone() {
    let had = json!({"profil_angeboten": [offer_mark("V", PROFILE_EDITION)], "profil_da_groessen": {"V": [ed(V84)]}});
    let (mut plugin, mut verse) = with_sizes(had);
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    plugin.on_event(&sized("deviceDidChange", 11, 5, 3), &mut verse);
    wait(&mut plugin, SIZE_SETTLED);
    assert!(switches(&plugin.tick(&mut verse)).is_empty());
    assert!(switches(&plugin.poll(&mut verse)).is_empty());
    assert!(!plugin.sizes_due(), "nothing to do until a profile of the plugin shows");
    // The player opens the profile of the size before: now the one that fits is offered, once.
    show(&mut plugin, &mut verse, V84, 0);
    assert_eq!(switches(&plugin.tick(&mut verse)), [(V53.to_string(), Some(0))]);
}

/// The page keys, the pages the plugin opens by itself and the start of the game stay in the profile the deck shows
/// or go to the one that fits.
#[test]
fn a_page_wish_and_the_start_of_the_game_go_to_the_profile_of_the_size() {
    let had = json!({
        "profil_angeboten": [offer_mark("V", PROFILE_EDITION),
                             size_mark("V", 11, "VerseKit-StreamDeck-Virtual3x4", PROFILE_EDITION)],
        "profil_da": {"V": ed(V84)}, "profil_da_groessen": {"V": [ed(V84), ed(V34)]},
    });
    let (mut plugin, mut verse) = with_sizes(had.clone());
    plugin.on_event(&sized("deviceDidConnect", 11, 3, 4), &mut verse);
    show(&mut plugin, &mut verse, V34, 0);
    verse.set(streamdeck::FIELD_DEVICE_PAGE, json!({"nr": 1, "seite": "bergbau"}));
    let out = plugin.poll(&mut verse);
    assert_eq!(switches(&out), [(V34.to_string(), Some(page_named(V34, "Bergbau") as u64))]);
    // At the start of the game the deck shows the larger profile (the program links it to the game): it goes to the
    // one that fits.
    for shown in [Some(V84), None] {
        let (mut plugin, mut verse) = with_sizes(had.clone());
        plugin.on_event(&sized("deviceDidConnect", 11, 3, 4), &mut verse);
        if let Some(shown) = shown {
            show(&mut plugin, &mut verse, shown, 0);
        }
        let start = json!({"event": "applicationDidLaunch", "payload": {"application": GAME_PROGRAM}});
        plugin.on_event(&start, &mut verse);
        wait(&mut plugin, LAUNCH_WAIT);
        let sent = switches(&plugin.tick(&mut verse));
        assert_eq!(sent.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), [V34], "shown {shown:?}");
    }
}

/// The installed profile of the new size is gone: the program asks once, and the profile still shown stays linked.
#[test]
fn a_profile_removed_by_the_player_is_not_asked_for_at_every_change() {
    let had = json!({
        "profil_angeboten": [offer_mark("V", PROFILE_EDITION),
                             size_mark("V", 11, "VerseKit-StreamDeck-Virtual5x3", PROFILE_EDITION)],
        "profil_da_groessen": {"V": [ed(V84), ed(V53)]},
    });
    let (mut plugin, mut verse) = with_sizes(had);
    plugin.on_event(&sized("deviceDidConnect", 11, 8, 4), &mut verse);
    show(&mut plugin, &mut verse, V84, 0);
    let mut change = |plugin: &mut Plugin, columns, rows| {
        plugin.on_event(&sized("deviceDidChange", 11, columns, rows), &mut verse);
        wait(plugin, SIZE_SETTLED);
        let mut out = plugin.tick(&mut verse);
        wait(plugin, SWITCH_WAIT);
        out.extend(plugin.tick(&mut verse));
        switches(&out).len()
    };
    assert_eq!(change(&mut plugin, 5, 3), 1);
    assert!(plugin.unlinked.is_empty(), "the shown profile stays linked");
    assert_eq!(change(&mut plugin, 8, 4), 0, "it is shown already");
    assert_eq!(change(&mut plugin, 5, 3), 0, "no second question");
}

#[test]
fn every_profile_of_a_size_fits_it_and_names_the_page_each_of_its_pages_is() {
    for (base, (columns, rows)) in PROFILE_SIZES {
        for lang in ["DE", "EN"] {
            let source = format!("{base}-{lang}");
            let pages = pages_of(&source);
            assert_eq!(pages.len(), profile_pages(&file_of(&source)).len());
            let mut widest = (0, 0);
            for (number, keys) in pages.iter().enumerate() {
                for ((column, row), settings) in keys {
                    assert!(*column < columns && *row < rows, "{source} page {number}: {column},{row}");
                    widest = (widest.0.max(column + 1), widest.1.max(row + 1));
                    // Every page key stays in this profile and leads to a page of it.
                    if settings["profil"].is_string() {
                        assert_eq!(settings["profil"], *source, "page {number}");
                        let to = page_of_switch_key(settings).expect("a page");
                        assert!((to as usize) < pages.len(), "{source} page {number}: {to}");
                    }
                }
                let here: BTreeSet<u64> = keys.iter().filter_map(|(_, s)| page_of_key(s)).collect();
                assert_eq!(here, BTreeSet::from([number as u64]), "{source}: the keys name the page they stand on");
            }
            assert_eq!(widest, (columns, rows), "{source} uses the whole size");
        }
    }
}

/// The name of a page without the number of a follow-up page.
fn base_name(name: &str) -> &str {
    name.split(" (").next().unwrap_or(name)
}

#[test]
fn every_page_of_the_layout_is_in_every_size_and_found_from_every_other() {
    for lang in ["DE", "EN"] {
        let all: Vec<(&str, Vec<String>)> =
            PROFILE_SIZES.iter().map(|(base, _)| (*base, profile_pages(&file_of(&format!("{base}-{lang}"))))).collect();
        let is_menu = |name: &str| name.starts_with("Auswahl ") || base_name(name).ends_with(" menu");
        for (from_name, from) in &all {
            for (to_name, to) in &all {
                let mut reached = BTreeSet::new();
                for (at, name) in from.iter().enumerate() {
                    // Only the smallest size has a start page.
                    if name == "Start" && !to.contains(name) {
                        continue;
                    }
                    let page = same_page(from, at, to).unwrap_or_else(|| panic!("{from_name} {name} → {to_name}"));
                    assert_eq!(to[page], base_name(name), "{from_name} {name} → {to_name}: the first page of its kind");
                    if !is_menu(name) && name != "Start" {
                        reached.insert(page);
                    }
                    // There and back again leads to the first page of the same kind.
                    assert_eq!(same_page(to, page, from), same_page(from, at, from), "{from_name} {name}");
                }
                assert_eq!(reached.len(), 23, "{from_name} → {to_name}: every page of the layout");
            }
        }
    }
}

/// Each size has the keys of the device it was made after; the 3 × 4, with an order of its own, has all actions of the
/// 5 × 3.
#[test]
fn every_size_has_the_actions_of_its_model() {
    let actions = |source: &str| -> BTreeSet<String> { profile_game_actions(&file_of(source)).into_iter().collect() };
    for lang in ["DE", "EN"] {
        for kind in ["Mobile", "Virtual"] {
            for (size, model) in [("8x4", "XL"), ("5x3", "MK2"), ("3x4", "MK2"), ("3x2", "Mini")] {
                let size = if (kind, size) == ("Mobile", "8x4") { "" } else { size };
                let made = actions(&format!("VerseKit-StreamDeck-{kind}{size}-{lang}"));
                let wanted = actions(&format!("VerseKit-StreamDeck-{model}-{lang}"));
                let lacking: Vec<&String> = wanted.difference(&made).collect();
                assert!(lacking.is_empty(), "{kind}{size} {lang}: {lacking:?}");
            }
        }
    }
}

/// The keys of page `page` of the profile `source` appear, each named after its place.
fn show_places(plugin: &mut Plugin, verse: &mut FakeVerse, source: &str, page: &Keys) {
    for context in plugin.keys.keys().cloned().collect::<Vec<_>>() {
        plugin.on_event(&json!({"event": "willDisappear", "context": context, "payload": {}}), verse);
    }
    for ((column, row), mut settings) in page.iter().cloned() {
        if !settings["profil"].is_string() {
            continue;
        }
        settings["ausgabe"] = json!(edition_of(source));
        plugin.on_event(
            &json!({"event": "willAppear", "action": Action::PageSwitch.uuid(), "context": format!("{column},{row}"),
                    "device": "V", "payload": {"settings": settings, "controller": "Keypad"}}),
            verse,
        );
    }
}

/// The key at `place` is pressed and held for `held`: the pages the deck was switched to.
fn pressed_for(plugin: &mut Plugin, verse: &mut FakeVerse, place: &str, held: Duration) -> Vec<Option<u64>> {
    let mut out = plugin.on_event(&json!({"event": "keyDown", "context": place, "payload": {}}), verse);
    wait(plugin, held);
    out.extend(plugin.on_event(&json!({"event": "keyUp", "context": place, "payload": {}}), verse));
    switches(&out).into_iter().map(|(_, page)| page).collect()
}

/// No dot of a page key is filled on a selection page, in any shipped profile; on a page of the area one dot is filled,
/// also where the area has more pages than the key draws dots, and the last one only for the last pages.
#[test]
fn the_dots_of_every_shipped_page_key_name_the_page_shown() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../streamdeck-plugin/profiles");
    let plugin = Plugin::new("PLUGIN", Vec::new());
    let (mut profiles, mut selections, mut crowded) = (0, 0, 0);
    for entry in std::fs::read_dir(folder).expect("profiles") {
        let name = entry.expect("entry").file_name().into_string().expect("name");
        let Some(source) = name.strip_suffix(".streamDeckProfile") else { continue };
        profiles += 1;
        for (_, settings) in pages_of(source).into_iter().flatten() {
            let Some(count) = settings["punkte"].as_u64() else { continue };
            let at = settings["punkt"].as_u64().expect("punkt");
            let key = Key {
                action: Action::PageSwitch,
                settings,
                device: "V".into(),
                controller: Controller::Keypad,
                page: None,
            };
            let look = plugin.side_look(&key);
            assert_eq!(u64::from(look.dots), count.min(12), "{source}: {}", key.settings);
            if at >= count {
                selections += 1;
                assert!(look.dot >= look.dots, "{source}: a dot is filled on a selection page: {}", key.settings);
                continue;
            }
            crowded += usize::from(count > 12);
            assert!(look.dot < look.dots, "{source}: no dot is filled: {}", key.settings);
            // The first page fills the first dot and the last page the last one.
            assert_eq!(look.dot == 0, at * 12 < count.max(12), "{source}: page {at} of {count}");
            if at + 1 == count {
                assert_eq!(look.dot + 1, look.dots, "{source}: page {at} of {count}");
            }
            if count <= 12 {
                assert_eq!(u64::from(look.dot), at, "{source}: {}", key.settings);
            }
        }
    }
    assert!(profiles >= 20 && selections > 100 && crowded > 100, "{profiles} {selections} {crowded}");
}

/// Every way through the profiles that choose their pages: from every page every key of an area, short and held, and
/// every key of every selection page. One press switches once, to the page the selection page of the area says.
#[test]
fn every_way_through_the_profiles_with_selection_pages() {
    let areas = [("Flug", "Flight"), ("Arbeit", "Work"), ("Zu Fuß", "On foot"), ("VerseKit", "VerseKit")];
    for base in ["VerseKit-StreamDeck-XL", "VerseKit-StreamDeck-Mobile", "VerseKit-StreamDeck-Virtual8x4"] {
        for lang in ["DE", "EN"] {
            let source = format!("{base}-{lang}");
            let pages = pages_of(&source);
            let kind = if base.ends_with("Mobile") {
                3
            } else if base.ends_with("XL") {
                2
            } else {
                11
            };
            let selections: Vec<usize> = areas
                .iter()
                .map(|(de, en)| {
                    let name = if lang == "DE" { format!("Auswahl {de}") } else { format!("{en} menu") };
                    page_named(&source, &name)
                })
                .collect();
            // The pages of each area in the order of the keys of its selection page, read row by row.
            let ordered: Vec<Vec<u64>> = selections
                .iter()
                .map(|&page| {
                    let mut keys: Vec<((u64, u64), u64)> = pages[page]
                        .iter()
                        .filter(|((column, _), s)| *column > 0 && s["seite_nr"].is_u64())
                        .map(|((column, row), s)| ((*row, *column), s["seite_nr"].as_u64().expect("page")))
                        .collect();
                    keys.sort_unstable();
                    keys.into_iter().map(|(_, to)| to).collect()
                })
                .collect();
            assert_eq!(ordered.iter().map(Vec::len).collect::<Vec<_>>(), [9, 5, 6, 3], "{source}");
            let (mut plugin, mut verse) = with_sizes(json!({}));
            plugin.on_event(&sized("deviceDidConnect", kind, 8, 4), &mut verse);
            for (at, keys) in pages.iter().enumerate() {
                for (area, order) in ordered.iter().enumerate() {
                    let selection = selections[area] as u64;
                    let inside = order.iter().position(|&p| p == at as u64);
                    let wanted = if at as u64 == selection {
                        order[0]
                    } else {
                        inside.map_or(selection, |i| order[(i + 1) % order.len()])
                    };
                    let place = format!("0,{area}");
                    for (held, wanted) in [(Duration::from_millis(100), wanted), (AREA_HOLD, selection)] {
                        show_places(&mut plugin, &mut verse, &source, keys);
                        let got = pressed_for(&mut plugin, &mut verse, &place, held);
                        assert_eq!(got, [Some(wanted)], "{source} page {at} area {area} held {held:?}");
                    }
                    // The dots say which page of the area is shown; on the selection page none is filled.
                    let settings = &keys.iter().find(|(p, _)| *p == (0, area as u64)).expect("area key").1;
                    let shown = if at as u64 == selection { Some(order.len()) } else { inside };
                    assert_eq!(settings["punkt"].as_u64(), shown.map(|n| n as u64), "{source} page {at} area {area}");
                }
            }
            for &page in &selections {
                for ((column, row), settings) in
                    pages[page].iter().filter(|((c, _), s)| *c > 0 && s["seite_nr"].is_u64())
                {
                    show_places(&mut plugin, &mut verse, &source, &pages[page]);
                    let place = format!("{column},{row}");
                    let got = pressed_for(&mut plugin, &mut verse, &place, Duration::from_millis(100));
                    assert_eq!(got, [settings["seite_nr"].as_u64()], "{source} selection {page} key {place}");
                }
            }
        }
    }
}

/// The smaller sizes that choose their pages: the kind of the deck and its columns and rows.
const SMALL: [(&str, u64, u64, u64); 6] = [
    ("VerseKit-StreamDeck-Virtual5x3", 11, 5, 3),
    ("VerseKit-StreamDeck-Virtual3x4", 11, 3, 4),
    ("VerseKit-StreamDeck-Virtual3x2", 11, 3, 2),
    ("VerseKit-StreamDeck-Mobile5x3", 3, 5, 3),
    ("VerseKit-StreamDeck-Mobile3x4", 3, 3, 4),
    ("VerseKit-StreamDeck-Mobile3x2", 3, 3, 2),
];

/// On the small sizes, from every page every key of an area, short and held, and every key of every selection page:
/// the first press opens the selection page of the area, each further one the next page of the area, after the last
/// one the first again; held it leads back to the selection page, and from there, where there is one, to the start page.
#[test]
fn every_way_through_the_small_profiles() {
    for (base, kind, columns, rows) in SMALL {
        for lang in ["DE", "EN"] {
            let source = format!("{base}-{lang}");
            let pages = pages_of(&source);
            let names = profile_pages(&file_of(&source));
            let areas: [&str; 4] = if lang == "DE" {
                ["Flug", "Arbeit", "Zu Fuß", "VerseKit"]
            } else {
                ["Flight", "Work", "On foot", "VerseKit"]
            };
            let start = names.iter().position(|n| n == "Start");
            assert_eq!(start.is_some(), (columns, rows) == (3, 2), "{source}");
            let menus: Vec<Vec<usize>> = areas
                .iter()
                .map(|area| {
                    let menu = if lang == "DE" { format!("Auswahl {area}") } else { format!("{area} menu") };
                    (0..names.len()).filter(|p| base_name(&names[*p]) == menu).collect()
                })
                .collect();
            // A key of the selection pages of an area that leads to a content page names one of its topics; the pages
            // of the area are all pages of its topics, in the order of the profile.
            let menu_of_any = |page: usize| menus.iter().any(|m| m.contains(&page));
            let topic_keys = |page: usize| -> Vec<((u64, u64), usize)> {
                pages[page]
                    .iter()
                    .filter(|(_, s)| s["bereich"] != true && s["profil"].is_string())
                    .filter_map(|(place, s)| Some((*place, usize::try_from(s["seite_nr"].as_u64()?).ok()?)))
                    .collect()
            };
            let rings: Vec<Vec<usize>> = menus
                .iter()
                .map(|menu| {
                    let topics: BTreeSet<&str> = menu
                        .iter()
                        .flat_map(|&page| topic_keys(page))
                        .filter(|(_, to)| !menu_of_any(*to))
                        .map(|(_, to)| names[to].as_str())
                        .collect();
                    (0..names.len()).filter(|p| topics.contains(base_name(&names[*p]))).collect()
                })
                .collect();
            assert!(menus.iter().all(|m| !m.is_empty()), "{source}: {names:?}");
            let mut all: Vec<usize> = rings.iter().flatten().chain(menus.iter().flatten()).copied().collect();
            all.extend(start);
            all.sort_unstable();
            assert_eq!(all, (0..names.len()).collect::<Vec<_>>(), "{source}: every page is of one area");

            let (mut plugin, mut verse) = with_sizes(json!({}));
            plugin.on_event(&sized("deviceDidConnect", kind, columns, rows), &mut verse);
            for (at, keys) in pages.iter().enumerate() {
                // The start page shows the four areas as keys with a symbol, each naming the page it stands on.
                let area_keys: Vec<&((u64, u64), Value)> = keys
                    .iter()
                    .filter(|(_, s)| s["bereich"] == true || (Some(at) == start && s["seite_jetzt"].is_u64()))
                    .collect();
                if Some(at) == start {
                    assert!(area_keys.iter().all(|(_, s)| s["symbol"].is_string() && s["bereich"] != true), "{source}");
                }
                // All four areas are one press away from the selection pages and the start page.
                let wanted_keys = if Some(at) == start {
                    4
                } else if (columns, rows) == (3, 2) {
                    1
                } else if menu_of_any(at) || (columns, rows) == (3, 4) || rings[3].contains(&at) {
                    4
                } else {
                    3
                };
                assert_eq!(area_keys.len(), wanted_keys, "{source} page {at} {}", names[at]);
                for ((column, row), settings) in area_keys {
                    let name = settings["name"].as_str().expect("name");
                    let area = areas.iter().position(|a| *a == name).unwrap_or_else(|| panic!("{source}: {name}"));
                    let (ring, menu) = (&rings[area], &menus[area]);
                    let inside = ring.iter().position(|&p| p == at);
                    let selection = menu[0];
                    let short = if menu.contains(&at) {
                        ring[0]
                    } else {
                        inside.map_or(selection, |i| ring[(i + 1) % ring.len()])
                    };
                    let long = start.filter(|_| menu.contains(&at)).unwrap_or(selection);
                    let place = format!("{column},{row}");
                    for (held, wanted) in [(Duration::from_millis(100), short), (AREA_HOLD, long)] {
                        show_places(&mut plugin, &mut verse, &source, keys);
                        let got = pressed_for(&mut plugin, &mut verse, &place, held);
                        assert_eq!(got, [Some(wanted as u64)], "{source} page {at} area {name} held {held:?}");
                    }
                    if settings["aktiv"] == true {
                        assert_eq!(settings["punkte"].as_u64(), Some(ring.len() as u64), "{source} page {at}");
                        let shown = if menu.contains(&at) { Some(ring.len()) } else { inside };
                        assert_eq!(settings["punkt"].as_u64(), shown.map(|n| n as u64), "{source} page {at}");
                    }
                }
            }
            for (area, menu) in menus.iter().enumerate() {
                for (part, &page) in menu.iter().enumerate() {
                    let further = menu[(part + 1) % menu.len()];
                    for ((column, row), to) in topic_keys(page) {
                        if menu_of_any(to) {
                            assert_eq!(to, further, "{source} {}: the key to the next selection page", names[page]);
                        } else {
                            assert!(rings[area].contains(&to), "{source} {}", names[page]);
                            assert_eq!(names[to], base_name(&names[to]), "{source}: the first page of the topic");
                        }
                        show_places(&mut plugin, &mut verse, &source, &pages[page]);
                        let got = pressed_for(&mut plugin, &mut verse, &format!("{column},{row}"), Duration::ZERO);
                        assert_eq!(got, [Some(to as u64)], "{source} selection {page} key {column},{row}");
                    }
                    assert_eq!(topic_keys(page).iter().any(|(_, to)| menu_of_any(*to)), menu.len() > 1, "{source}");
                }
                // Every page of the area is of a topic on one of its selection pages.
                let listed: BTreeSet<&str> =
                    menu.iter().flat_map(|&p| topic_keys(p)).map(|(_, to)| base_name(&names[to])).collect();
                for &page in &rings[area] {
                    assert!(listed.contains(base_name(&names[page])), "{source}: {} is on no selection", names[page]);
                }
            }
        }
    }
}

/// On 5 × 3 and 3 × 4 keys accept and decline are on every page, on 3 × 2 keys on the start page.
#[test]
fn accept_and_decline_are_in_reach_on_the_small_sizes() {
    for (base, ..) in SMALL {
        for lang in ["DE", "EN"] {
            let source = format!("{base}-{lang}");
            let names = profile_pages(&file_of(&source));
            for (at, keys) in pages_of(&source).iter().enumerate() {
                if base.ends_with("3x2") && names[at] != "Start" {
                    continue;
                }
                for action in ["notification_accept", "notification_decline"] {
                    assert!(keys.iter().any(|(_, s)| s["aktion"] == action), "{source} {}: {action}", names[at]);
                }
            }
        }
    }
}
