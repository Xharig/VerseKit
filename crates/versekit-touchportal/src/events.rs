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

//! The „On Event“ blocks of the buttons: a button changes its look when a state of the plugin changes (the tab „On
//! Event“ of the button in Touch Portal). The title of a button does not resolve `${value:…}` by itself in Touch
//! Portal 4.7; the block does, in the action „Change title to“.
//!
//! The form is that of the premade buttons Touch Portal 4.7 brings itself (`pmc\premade_buttons.json`): a block
//! `ON_STATE_CHANGE` (`KEY_STATE_ID`, `KEY_STATE`, `KEY_IS_NOT_EQUAL`) is followed by the actions that belong to it,
//! here one `CHANGE_BUTTON_VISUALS_ACTION` (title, colours). The key that names the picture of „Change icon to“ is in
//! none of them, so no block changes the picture yet.

use serde_json::{Value, json};

use crate::live;

/// The colours of the premade buttons of Touch Portal for „on“ and „off“ (ARGB as a signed number): the start and the
/// end of the gradient of the background.
const GREEN: (i64, i64) = (-11_698_099, -15_053_542);
const RED: (i64, i64) = (-1_684_147, -5_039_590);
const GREY: (i64, i64) = (-10_066_330, -6_710_887);

/// What a button shows for one value of a state.
struct Look {
    /// The value of the state it reacts to.
    value: &'static str,
    /// The word in the title (German, English).
    word: (&'static str, &'static str),
    colours: (i64, i64),
}

/// The buttons that show a switch: (game action, state of [`live::FLAGS`]).
const SWITCHES: [(&str, &str); 7] = [
    ("v_toggle_all_doors", "flag.doors"),
    ("v_toggle_all_doorlocks", "flag.doorlock"),
    ("v_lights", "flag.light"),
    ("v_power_toggle_weapons", "flag.power.weapons"),
    ("v_power_toggle_shields", "flag.power.shieldgen"),
    ("v_power_toggle_thrusters", "flag.power.engines"),
    ("v_flightready", "flag.power.plants"),
];

/// The state a game action shows, if it does.
pub fn state_of(action: &str) -> Option<&'static str> {
    SWITCHES.iter().find(|(a, _)| *a == action).map(|(_, state)| *state)
}

/// The two looks of a switch: the word of the first value, then that of the second.
fn looks(state: &str) -> [Look; 2] {
    let (_, _, first, second) = *live::FLAGS.iter().find(|(name, ..)| *name == state).expect("a known state");
    let words = |word: &str| match word {
        "open" => ("Offen", "Open"),
        "closed" => ("Zu", "Closed"),
        "unlocked" => ("Entriegelt", "Unlocked"),
        "locked" => ("Verriegelt", "Locked"),
        "on" => ("An", "On"),
        _ => ("Aus", "Off"),
    };
    // Open or on is the green one, closed or off the grey; a lock that is shut is the red one.
    let colours = |word: &str| match word {
        "open" | "on" | "unlocked" => GREEN,
        "locked" => RED,
        _ => GREY,
    };
    [
        Look { value: first, word: words(first), colours: colours(first) },
        Look { value: second, word: words(second), colours: colours(second) },
    ]
}

fn when(state: &str, value: &str, not_equal: bool) -> Value {
    json!({
        "KEY_IS_NOT_EQUAL": not_equal,
        "KEY_STATE": value,
        "KEY_STATE_ID": live::id(state),
        "KEY_TYPE": "ON_STATE_CHANGE",
    })
}

/// „Change title to …“ (and the background), as the premade buttons of Touch Portal write it.
fn change(title: &str, colours: Option<(i64, i64)>) -> Value {
    let (start, end) = colours.unwrap_or((0, 0));
    json!({
        "KEY_IS_CHANGE_IS_FULL_ICON": false,
        "KEY_START_COLOR": start,
        "KEY_IS_CHANGE_TITLE": true,
        "KEY_IS_CHANGE_TEXT_COLOR": false,
        "KEY_END_COLOR": end,
        "KEY_IS_CHANGE_ICON": false,
        "kiBD": false,
        "KEY_IS_CHANGE_ALIGN_HOR": false,
        "KEY_IS_CHANGE_IS_ROUNDED": false,
        "kC": false,
        "KEY_TYPE": "CHANGE_BUTTON_VISUALS_ACTION",
        "KEY_TITLE": title,
        "KEY_IS_CHANGE_BG_COLOR": colours.is_some(),
        "KEY_IS_CHANGE_IS_TRANSPARENT": false,
        "KEY_IS_CHANGE_ALIGN_VERT": false,
    })
}

/// „Change icon to …“ as the probe export of Touch Portal 4.7 writes it (a button with the event „When Device
/// Rotates“): the action `SET_ICON_FROM_URL_ACTION`, its source in `kF`. The source is the picture state of the
/// plugin, a PNG as base64.
fn set_icon(picture_state: &str) -> Value {
    json!({"kIEn": true, "kF": format!("${{value:{picture_state}}}"), "KEY_TYPE": "SET_ICON_FROM_URL_ACTION"})
}

/// The blocks of a button that shows a switch: one block per value, with the name of the button and the word, and the
/// picture of the switch where the plugin has one.
pub fn switch(state: &str, name: &str, german: bool) -> Vec<Value> {
    let picture = live::picture_of(state);
    looks(state)
        .into_iter()
        .flat_map(|look| {
            let word = if german { look.word.0 } else { look.word.1 };
            let mut blocks =
                vec![when(state, look.value, false), change(&format!("{name}\n{word}"), Some(look.colours))];
            blocks.extend(picture.as_deref().map(set_icon));
            blocks
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_has_one_block_per_value_and_names_the_state_by_its_full_id() {
        for (action, state) in SWITCHES {
            let blocks = switch(state, "Name", true);
            // Each value: the event, the title and, with a picture of the switch, the icon.
            let picture = live::picture_of(state);
            let each = if picture.is_some() { 3 } else { 2 };
            assert_eq!(blocks.len(), 2 * each, "{action}");
            assert_eq!(blocks[0]["KEY_TYPE"], "ON_STATE_CHANGE");
            assert_eq!(blocks[0]["KEY_STATE_ID"], live::id(state).as_str());
            assert_eq!(blocks[each]["KEY_STATE_ID"], live::id(state).as_str());
            assert_ne!(blocks[0]["KEY_STATE"], blocks[each]["KEY_STATE"], "{action}: two values");
            assert_eq!(blocks[1]["KEY_TYPE"], "CHANGE_BUTTON_VISUALS_ACTION");
            assert!(blocks[1]["KEY_TITLE"].as_str().expect("title").starts_with("Name\n"));
            if let Some(picture) = picture {
                assert_eq!(blocks[2]["KEY_TYPE"], "SET_ICON_FROM_URL_ACTION");
                assert_eq!(blocks[2]["kF"], format!("${{value:{picture}}}").as_str());
            }
        }
    }
}
