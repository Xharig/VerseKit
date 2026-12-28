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

//! The actions of VerseKit itself, as the keys of the Stream Deck have them ([`Action`]): the same names (text keys),
//! symbols and commands to VerseKit, and what those keys show as states of Touch Portal.

use serde_json::Value;
use versekit_core::language::{self, Lang};
use versekit_core::streamdeck::{self, Action, Command, State};

use crate::pack::PLUGIN_ID;

/// The page of the contract log (the key of the running contracts of the Stream Deck opens it).
const PAGE_CONTRACT_LOG: &str = "hf_auftragslog";

/// The actions of the Stream Deck that are a tile of Touch Portal too, in the order of the menu.
pub const ACTIONS: [Action; 18] = [
    Action::Overlay,
    Action::Main,
    Action::RefineryScan,
    Action::Blueprint,
    Action::Stock,
    Action::UnitStock,
    Action::Search,
    Action::Picture,
    Action::MiningScanner,
    Action::ClickThrough,
    Action::Sounds,
    Action::BindingsFolder,
    Action::Page,
    Action::Refinery,
    Action::Contested,
    Action::Wallet,
    Action::Objective,
    Action::Ship,
];

/// The actions of the Stream Deck without a tile of their own, and why.
#[cfg(test)]
const LEFT_OUT: [(Action, &str); 21] = [
    (Action::AutoPage, "Touch Portal switches its pages itself"),
    (Action::Colour, "the colour scheme of the Stream Deck keys; Touch Portal has its own colours per button"),
    (Action::CrimeStat, "a display: the state „straftat“ of the telemetry"),
    (Action::Pilot, "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states"),
    (
        Action::ContractCard,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (
        Action::Navigation,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (
        Action::Instruments,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (
        Action::ShipCard,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (
        Action::Performance,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (
        Action::VerseCard,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (
        Action::Vitals,
        "a display with tabs on the touch strip of a Stream Deck +; Touch Portal has the values as states",
    ),
    (Action::StickyNotes, "not asked for yet: the memos over the game are a key of the Stream Deck plugin"),
    (Action::GameAction, "every game action is an action of its own"),
    (Action::Emote, "every emote is an action of its own"),
    (Action::Status, "a display: the state „status“; its page is in „open a page“"),
    (Action::Health, "a display: the state „health“"),
    (Action::Version, "a display: the state „version“"),
    (Action::Telemetry, "a display: every value of the telemetry is a state"),
    (Action::Numbers, "a display of figures of VerseKit; they are no state of Touch Portal yet"),
    (Action::PageSwitch, "Touch Portal switches its pages itself"),
    (Action::OpenProfile, "a profile of the Stream Deck; Touch Portal switches its pages itself"),
];

pub fn action_id(action: Action) -> String {
    format!("{PLUGIN_ID}.vk.{}", action.id())
}

/// The field of the action „open a page“.
pub fn page_data_id() -> String {
    format!("{PLUGIN_ID}.vk.{}.page", Action::Page.id())
}

pub fn group_id() -> String {
    format!("{PLUGIN_ID}.group.versekit")
}

pub fn name(action: Action, lang: Lang) -> String {
    language::t_in(lang, &action.label_key())
}

/// A page as the list of the action offers it. Touch Portal has one list for both languages and stores the word
/// chosen, so the word holds both.
pub fn page_choice(page: &str) -> String {
    let (german, english) = (language::t_in(Lang::De, page), language::t_in(Lang::En, page));
    if german == english { german } else { format!("{german} / {english}") }
}

fn page_of(choice: &str) -> Option<&'static str> {
    streamdeck::PAGES.iter().copied().find(|page| page_choice(page) == choice)
}

/// What VerseKit is asked for a press, as the Stream Deck plugin asks it. `data` is the `data` of the message.
pub fn command(action: Action, data: &Value) -> Option<Command> {
    let page = |page: &str| Some(Command::Page(page.to_string()));
    match action {
        Action::Overlay => Some(Command::Overlay),
        Action::Main => Some(Command::Main),
        Action::RefineryScan => Some(Command::RefineryScan),
        Action::Blueprint => Some(Command::Blueprint),
        Action::Stock => Some(Command::Stock),
        Action::UnitStock => Some(Command::UnitStock),
        Action::Search => Some(Command::Search),
        Action::Picture => Some(Command::Picture),
        Action::MiningScanner => Some(Command::MiningScanner),
        Action::ClickThrough => Some(Command::ClickThrough),
        Action::Sounds => Some(Command::Sounds),
        Action::BindingsFolder => Some(Command::BindingsFolder),
        Action::Refinery => page("hf_bergbau"),
        Action::Contested => page(streamdeck::PAGE_CONTESTED),
        Action::Wallet => page(streamdeck::PAGE_FINANCES),
        Action::Objective => page(PAGE_CONTRACT_LOG),
        Action::Ship => page(streamdeck::PAGE_SHIPS),
        Action::Page => {
            let chosen = data.as_array()?.iter().find(|d| d["id"].as_str() == Some(page_data_id().as_str()))?;
            page(page_of(chosen["value"].as_str()?)?)
        }
        Action::GameAction
        | Action::Emote
        | Action::Status
        | Action::Health
        | Action::Version
        | Action::Telemetry
        | Action::Numbers
        | Action::StickyNotes
        | Action::AutoPage
        | Action::Colour
        | Action::PageSwitch
        | Action::OpenProfile
        | Action::CrimeStat
        | Action::Pilot
        | Action::ContractCard
        | Action::Navigation
        | Action::Instruments
        | Action::ShipCard
        | Action::Performance
        | Action::VerseCard
        | Action::Vitals => None,
    }
}

/// The action of the Touch Portal id `id`.
pub fn from_action_id(id: &str) -> Option<Action> {
    ACTIONS.into_iter().find(|a| action_id(*a) == id)
}

/// The states of what the keys of the Stream Deck show: (name, description).
pub const STATES: [(&str, &str); 13] = [
    ("vk.overlay", "Overlay (on/off)"),
    ("vk.main", "Main window"),
    ("vk.mining_scanner", "Mining scanner (on/off)"),
    ("vk.clickthrough", "Click-through (on/off)"),
    ("vk.sounds", "Sounds (on/off)"),
    ("vk.refinery.jobs", "Refinery: jobs"),
    ("vk.refinery.done", "Refinery: jobs done"),
    ("vk.refinery.next", "Refinery: time to the next job"),
    ("vk.contested", "Executive hangar (open/closed)"),
    ("vk.contested.time", "Executive hangar: time left"),
    ("vk.health", "Health in percent"),
    ("vk.status", "Readiness"),
    ("vk.version", "Version of the plugin"),
];

/// The value of each of [`STATES`], in that order, in the language of VerseKit; `None` where the state says nothing.
pub fn values(state: Option<&State>) -> Vec<Option<String>> {
    let lang = state.map_or(Lang::En, State::language);
    let word = |key: &str| language::t_in(lang, key);
    let on_off = |on: Option<bool>, yes: &str, no: &str| on.map(|on| word(if on { yes } else { no }));
    let switched = |field: &str| {
        let on = state.and_then(|s| s.get(field)).and_then(|v| v["an"].as_bool());
        on_off(on, "sd_z_an", "sd_z_aus")
    };
    let main =
        state.and_then(|s| s.get("hauptfenster")).and_then(Value::as_str).and_then(streamdeck::MainWindow::from_id);
    let main = main.map(|window| {
        word(match window {
            streamdeck::MainWindow::Closed => "sd_z_zu",
            streamdeck::MainWindow::Behind => "sd_z_hinten",
            streamdeck::MainWindow::Front => "sd_z_offen",
        })
    });
    let refinery = state.and_then(|s| s.get("raffinerie"));
    let number = |field: &str| refinery.and_then(|r| r[field].as_u64());
    let contested = state.and_then(|s| s.get("contested"));
    let status = state.and_then(streamdeck::Readiness::of).map(|ready| {
        if !ready.game_runs {
            word("sd_info_kein_spiel")
        } else if ready.log_found == Some(false) {
            word("sd_info_log_fehlt")
        } else if ready.keys_missing == 1 {
            word("sd_info_tasten_1")
        } else if ready.keys_missing > 1 {
            language::tf_in(lang, "sd_info_tasten", &[("0", ready.keys_missing.to_string().into())])
        } else {
            word("sd_info_bereit")
        }
    });
    vec![
        on_off(state.and_then(|s| s.flag("overlay")), "sd_z_an", "sd_z_aus"),
        main,
        switched(Action::MiningScanner.id()),
        switched(Action::ClickThrough.id()),
        switched(Action::Sounds.id()),
        number("anzahl").map(|n| n.to_string()),
        number("fertig").map(|n| n.to_string()),
        number("naechste").map(streamdeck::clock),
        contested.and_then(streamdeck::hangar_phase).map(|phase| word(streamdeck::phase_word(phase))),
        contested.and_then(|c| c["sekunden"].as_u64()).map(streamdeck::clock),
        state.and_then(streamdeck::health_of).map(|p| p.to_string()),
        status,
        // Also without VerseKit, as on the Stream Deck.
        Some(env!("CARGO_PKG_VERSION").to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_action_of_the_stream_deck_has_a_tile_or_a_reason() {
        for action in Action::ALL {
            let tile = ACTIONS.contains(&action);
            let reason = LEFT_OUT.iter().any(|(a, why)| *a == action && !why.is_empty());
            assert!(tile != reason, "{action:?}: exactly one of a tile or a reason to leave it out");
        }
        let chosen = json!([{"id": page_data_id(), "value": page_choice("hf_meinlager")}]);
        for action in ACTIONS {
            let command = command(action, &chosen).unwrap_or_else(|| panic!("{action:?} does nothing"));
            if let Command::Page(page) = command {
                assert!(streamdeck::page_allowed(&page), "{action:?}: {page}");
            }
            for lang in [Lang::De, Lang::En] {
                assert!(!name(action, lang).starts_with("sd_"), "{action:?}: no name");
            }
            assert_eq!(from_action_id(&action_id(action)), Some(action));
        }
    }

    #[test]
    fn every_page_of_the_list_is_found_again_by_its_word() {
        for page in streamdeck::PAGES {
            assert_eq!(page_of(&page_choice(page)), Some(*page), "two pages with one word, or no text");
            assert!(!page_choice(page).contains(page), "{page}: no text");
        }
        assert_eq!(command(Action::Page, &json!([{"id": page_data_id(), "value": ""}])), None);
    }

    #[test]
    fn what_the_keys_show_is_a_state() {
        let text = json!({"version": streamdeck::PROTOCOL, "rev": 1, "sprache": "de", "overlay": true,
            "toene": {"an": false}, "raffinerie": {"anzahl": 2, "fertig": 1, "naechste": 65},
            "contested": {"offen": false, "sekunden": 3725}});
        let state = State::parse(&text.to_string()).expect("state");
        let values = values(Some(&state));
        assert_eq!(values.len(), STATES.len());
        let of = |name: &str| values[STATES.iter().position(|s| s.0 == name).expect(name)].clone();
        assert_eq!(of("vk.overlay"), Some(language::t_in(Lang::De, "sd_z_an")));
        assert_eq!(of("vk.sounds"), Some(language::t_in(Lang::De, "sd_z_aus")));
        assert_eq!(of("vk.refinery.next").as_deref(), Some("01:05"));
        assert_eq!(of("vk.contested.time").as_deref(), Some("1:02:05"));
        // With the phase the resetting hangar is named so, as on the page and the deck.
        let reset = json!({"version": streamdeck::PROTOCOL, "rev": 2, "sprache": "de",
            "contested": {"offen": false, "phase": "reset", "sekunden": 250}});
        let reset = super::values(State::parse(&reset.to_string()).as_ref());
        let at = STATES.iter().position(|s| s.0 == "vk.contested").expect("vk.contested");
        assert_eq!(reset[at].as_deref(), Some("RESET"));
        assert_eq!(of("vk.health"), None);
    }
}
