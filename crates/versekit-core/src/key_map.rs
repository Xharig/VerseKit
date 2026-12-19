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

//! The keyboard map: what each key of the keyboard and each button of the mouse does in one situation of the game
//! (flying, on foot, mining, in a ground vehicle), with no modifier or with Shift, Ctrl or Alt held. The editor
//! answers "which key has this action"; the map answers "what does this key do".
//!
//! The bindings are those of the editor ([`crate::controls::view`] with [`crate::controls::View::All`]): the factory
//! setting of the game joined with the own `actionmaps.xml`. The map only reads; it changes no binding.
//!
//! The places of the keys are those of the game: it names a key by its place on a US keyboard (`y` is the key right
//! of `t`). The caps show the sign of the layout of the system ([`crate::keyboard_layout`]); [`keyboard`] gives the
//! shape: ISO (the tall Enter and the extra key left of `z`, as QWERTZ boards have it) or ANSI.

use std::collections::BTreeMap;

use crate::controls::{Devices, Profile, Source, Timing};
use crate::joysticks::Kind;

/// A situation of the game: which `actionmap`s count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Flight,
    OnFoot,
    Mining,
    Vehicle,
}

impl Scene {
    /// Every scene in its order: the scene, the word the setting keeps, the key of its name and of its hover text.
    pub const ALL: [(Scene, &'static str, &'static str, &'static str); 4] = [
        (Scene::Flight, "fliegen", "s_tk_fliegen", "s_tk_fliegen_h"),
        (Scene::OnFoot, "zu_fuss", "s_tk_zu_fuss", "s_tk_zu_fuss_h"),
        (Scene::Mining, "bergbau", "s_tk_bergbau", "s_tk_bergbau_h"),
        (Scene::Vehicle, "fahrzeug", "s_tk_fahrzeug", "s_tk_fahrzeug_h"),
    ];

    /// The `actionmap`s of the game whose actions the scene shows, in the order of the game file.
    pub fn maps(self) -> &'static [&'static str] {
        match self {
            Scene::Flight => &[
                "seat_general",
                "spaceship_general",
                "spaceship_view",
                "spaceship_movement",
                "spaceship_quantum",
                "spaceship_docking",
                "spaceship_power",
                "spaceship_hud",
                "spaceship_radar",
                "spaceship_scanning",
                "spaceship_targeting",
                "spaceship_targeting_advanced",
                "spaceship_target_hailing",
                "spaceship_weapons",
                "spaceship_missiles",
                "spaceship_defensive",
                "spaceship_auto_weapons",
                "turret_main",
                "turret_movement",
                "turret_advanced",
                "lights_controller",
            ],
            Scene::OnFoot => &["player", "prone", "zero_gravity_eva", "player_choice", "mobiglas"],
            Scene::Mining => &[
                "seat_general",
                "spaceship_mining",
                "spaceship_salvage",
                "tractor_beam",
                "spaceship_scanning",
                "spaceship_radar",
            ],
            Scene::Vehicle => {
                &["seat_general", "vehicle_general", "vehicle_driver", "vehicle_gunner", "lights_controller"]
            }
        }
    }
}

/// Which modifier is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Layer {
    #[default]
    Plain,
    Shift,
    Ctrl,
    Alt,
}

impl Layer {
    /// Every layer in its order: the layer, the word the setting keeps, the key of its name and of its hover text.
    pub const ALL: [(Layer, &'static str, &'static str, &'static str); 4] = [
        (Layer::Plain, "ohne", "s_tk_ebene_ohne", "s_tk_ebene_ohne_h"),
        (Layer::Shift, "shift", "s_tk_ebene_shift", "s_tk_ebene_shift_h"),
        (Layer::Ctrl, "strg", "s_tk_ebene_strg", "s_tk_ebene_strg_h"),
        (Layer::Alt, "alt", "s_tk_ebene_alt", "s_tk_ebene_alt_h"),
    ];

    /// The layer a modifier key of the game opens; `None` for any other key.
    pub fn of_modifier(name: &str) -> Option<Layer> {
        match name {
            "lshift" | "rshift" => Some(Layer::Shift),
            "lctrl" | "rctrl" => Some(Layer::Ctrl),
            "lalt" | "ralt" => Some(Layer::Alt),
            _ => None,
        }
    }
}

/// An action on a key of the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    pub action: String,
    /// The whole input as the game writes it (`lshift+w`).
    pub input: String,
    pub kind: Kind,
    /// The player bound it (else it is the factory setting).
    pub mine: bool,
    /// The `actionmap` of the scene the action stands in.
    pub group: String,
    pub timing: Timing,
}

/// The key of an input and the layer it lies in: `lshift+w` is `w` with Shift; a modifier alone (`lshift`) is that
/// key without one. With two modifiers the first one names the layer. `None` for an empty input.
pub fn split(input: &str) -> Option<(String, Layer)> {
    let parts: Vec<String> =
        input.split('+').map(|part| part.trim().to_ascii_lowercase()).filter(|part| !part.is_empty()).collect();
    let key_at =
        parts.iter().rposition(|part| Layer::of_modifier(part).is_none()).unwrap_or(parts.len().checked_sub(1)?);
    let layer = parts
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != key_at)
        .find_map(|(_, part)| Layer::of_modifier(part))
        .unwrap_or(Layer::Plain);
    Some((parts[key_at].clone(), layer))
}

/// What lies on each key in `scene` and `layer`, by the name of the key (`w`, `mouse1`): the keyboard and mouse
/// lines of `all` whose action stands in an `actionmap` of the scene. An action on the same key twice (it stands in
/// two `actionmap`s) is there once.
pub fn map(all: &Devices, profile: &Profile, scene: Scene, layer: Layer) -> BTreeMap<String, Vec<Use>> {
    let mut out: BTreeMap<String, Vec<Use>> = BTreeMap::new();
    for (device, entries) in all {
        let Some(kind @ (Kind::Keyboard | Kind::Mouse)) = crate::controls::device_kind(device) else { continue };
        for entry in entries {
            let Some(group) = group_in(scene, profile, &entry.action, &entry.section) else { continue };
            let Some((key, on)) = split(&entry.input) else { continue };
            if on != layer {
                continue;
            }
            let uses = out.entry(key).or_default();
            if uses.iter().any(|known| known.action == entry.action) {
                continue;
            }
            uses.push(Use {
                action: entry.action.clone(),
                input: entry.input.clone(),
                kind,
                mine: entry.source == Source::Mine,
                group,
                timing: profile.timing_of(&entry.action),
            });
        }
    }
    out
}

/// The `actionmap` of `scene` the action stands in: where the profile places it, else the section of its line.
pub fn group_in(scene: Scene, profile: &Profile, action: &str, section: &str) -> Option<String> {
    let maps = scene.maps();
    let homes: Vec<&str> = match profile.homes.get(action) {
        Some(homes) if !homes.is_empty() => homes.iter().map(String::as_str).collect(),
        _ => profile.groups.get(action).map(String::as_str).into_iter().chain([section]).collect(),
    };
    homes.into_iter().find(|home| maps.contains(home)).map(str::to_string)
}

/// The key of the text that tells a newcomer what an action does; the language file has it for the actions that
/// need a word more than their name.
pub fn explanation_key(action: &str) -> String {
    format!("s_tk_e_{}", action.to_ascii_lowercase())
}

/// One key cap: the name the game gives the key and its place and size in key widths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cap {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The name of the key left of `z` on an ISO keyboard; the game names none for it, so nothing lies on it.
pub const ISO_KEY: &str = "iso_extra";
/// The scan code of that key.
pub const ISO_SCAN: u16 = 0x56;

/// The scan code of the backslash key of a US keyboard (the key beside the Enter of an ISO one).
const BACKSLASH_SCAN: u16 = 0x2B;

/// Whether the layout `layout` (scan code to sign) is one of an ISO keyboard: the key left of `z` makes a sign of its
/// own. A US layout gives that key the sign of the backslash key; a layout that knows neither counts as ANSI.
pub fn is_iso(layout: impl Fn(u16) -> Option<char>) -> bool {
    match (layout(ISO_SCAN), layout(BACKSLASH_SCAN)) {
        (Some(extra), Some(backslash)) => extra != backslash,
        _ => false,
    }
}

/// A row of keys from `x` on: (name, width).
fn row(out: &mut Vec<Cap>, x: f32, y: f32, keys: &[(&'static str, f32)]) {
    let mut at = x;
    for (name, w) in keys {
        if !name.is_empty() {
            out.push(Cap { name, x: at, y, w: *w, h: 1.0 });
        }
        at += w;
    }
}

/// The width of the keyboard with its blocks (main block, the block of the arrows, the number block), in key widths.
pub const KEYBOARD_WIDTH: f32 = 22.5;
/// Its height, in key widths.
pub const KEYBOARD_HEIGHT: f32 = 6.25;

/// The keys of a full keyboard, ISO (the tall Enter, a key left of `z`) or ANSI. The row of the function keys stands
/// apart from the rest by a quarter key.
pub fn keyboard(iso: bool) -> Vec<Cap> {
    let mut out = Vec::new();
    let top = 1.25;
    row(
        &mut out,
        0.0,
        0.0,
        &[
            ("escape", 1.0),
            ("", 1.0),
            ("f1", 1.0),
            ("f2", 1.0),
            ("f3", 1.0),
            ("f4", 1.0),
            ("", 0.5),
            ("f5", 1.0),
            ("f6", 1.0),
            ("f7", 1.0),
            ("f8", 1.0),
            ("", 0.5),
            ("f9", 1.0),
            ("f10", 1.0),
            ("f11", 1.0),
            ("f12", 1.0),
        ],
    );
    row(&mut out, 15.25, 0.0, &[("print", 1.0), ("scrolllock", 1.0), ("pause", 1.0)]);
    let figures = [
        ("grave", 1.0),
        ("1", 1.0),
        ("2", 1.0),
        ("3", 1.0),
        ("4", 1.0),
        ("5", 1.0),
        ("6", 1.0),
        ("7", 1.0),
        ("8", 1.0),
        ("9", 1.0),
        ("0", 1.0),
        ("minus", 1.0),
        ("equals", 1.0),
        ("backspace", 2.0),
    ];
    row(&mut out, 0.0, top, &figures);
    let letters = [
        ("tab", 1.5),
        ("q", 1.0),
        ("w", 1.0),
        ("e", 1.0),
        ("r", 1.0),
        ("t", 1.0),
        ("y", 1.0),
        ("u", 1.0),
        ("i", 1.0),
        ("o", 1.0),
        ("p", 1.0),
        ("lbracket", 1.0),
        ("rbracket", 1.0),
    ];
    row(&mut out, 0.0, top + 1.0, &letters);
    let home = [
        ("capslock", 1.75),
        ("a", 1.0),
        ("s", 1.0),
        ("d", 1.0),
        ("f", 1.0),
        ("g", 1.0),
        ("h", 1.0),
        ("j", 1.0),
        ("k", 1.0),
        ("l", 1.0),
        ("semicolon", 1.0),
        ("apostrophe", 1.0),
    ];
    row(&mut out, 0.0, top + 2.0, &home);
    if iso {
        // The tall Enter takes the end of the rows of the letters; the backslash moves down beside it.
        out.push(Cap { name: "backslash", x: 12.75, y: top + 2.0, w: 1.0, h: 1.0 });
        out.push(Cap { name: "enter", x: 13.75, y: top + 1.0, w: 1.25, h: 2.0 });
        row(&mut out, 0.0, top + 3.0, &[("lshift", 1.25), (ISO_KEY, 1.0)]);
    } else {
        out.push(Cap { name: "backslash", x: 13.5, y: top + 1.0, w: 1.5, h: 1.0 });
        out.push(Cap { name: "enter", x: 12.75, y: top + 2.0, w: 2.25, h: 1.0 });
        row(&mut out, 0.0, top + 3.0, &[("lshift", 2.25)]);
    }
    row(
        &mut out,
        2.25,
        top + 3.0,
        &[
            ("z", 1.0),
            ("x", 1.0),
            ("c", 1.0),
            ("v", 1.0),
            ("b", 1.0),
            ("n", 1.0),
            ("m", 1.0),
            ("comma", 1.0),
            ("period", 1.0),
            ("slash", 1.0),
            ("rshift", 2.75),
        ],
    );
    row(
        &mut out,
        0.0,
        top + 4.0,
        &[
            ("lctrl", 1.25),
            ("lwin", 1.25),
            ("lalt", 1.25),
            ("space", 6.25),
            ("ralt", 1.25),
            ("rwin", 1.25),
            ("apps", 1.25),
            ("rctrl", 1.25),
        ],
    );
    // The block of the arrows.
    row(&mut out, 15.25, top, &[("insert", 1.0), ("home", 1.0), ("pgup", 1.0)]);
    row(&mut out, 15.25, top + 1.0, &[("delete", 1.0), ("end", 1.0), ("pgdn", 1.0)]);
    out.push(Cap { name: "up", x: 16.25, y: top + 3.0, w: 1.0, h: 1.0 });
    row(&mut out, 15.25, top + 4.0, &[("left", 1.0), ("down", 1.0), ("right", 1.0)]);
    // The number block.
    let pad = 18.5;
    row(&mut out, pad, top, &[("numlock", 1.0), ("np_divide", 1.0), ("np_multiply", 1.0), ("np_subtract", 1.0)]);
    row(&mut out, pad, top + 1.0, &[("np_7", 1.0), ("np_8", 1.0), ("np_9", 1.0)]);
    out.push(Cap { name: "np_add", x: pad + 3.0, y: top + 1.0, w: 1.0, h: 2.0 });
    row(&mut out, pad, top + 2.0, &[("np_4", 1.0), ("np_5", 1.0), ("np_6", 1.0)]);
    row(&mut out, pad, top + 3.0, &[("np_1", 1.0), ("np_2", 1.0), ("np_3", 1.0)]);
    out.push(Cap { name: "np_enter", x: pad + 3.0, y: top + 3.0, w: 1.0, h: 2.0 });
    row(&mut out, pad, top + 4.0, &[("np_0", 2.0), ("np_period", 1.0)]);
    out
}

/// The width and height of the mouse, in key widths.
pub const MOUSE_SIZE: (f32, f32) = (3.0, 5.0);

/// The buttons of the mouse in a box of [`MOUSE_SIZE`]: the two big ones on top, the wheel between them (up, the
/// click, down), the two side buttons at the left edge below.
pub fn mouse() -> Vec<Cap> {
    vec![
        Cap { name: "mouse1", x: 0.0, y: 0.0, w: 1.25, h: 2.0 },
        Cap { name: "mwheel_up", x: 1.25, y: 0.0, w: 0.5, h: 0.65 },
        Cap { name: "mouse3", x: 1.25, y: 0.675, w: 0.5, h: 0.65 },
        Cap { name: "mwheel_down", x: 1.25, y: 1.35, w: 0.5, h: 0.65 },
        Cap { name: "mouse2", x: 1.75, y: 0.0, w: 1.25, h: 2.0 },
        Cap { name: "mouse5", x: 0.0, y: 2.25, w: 0.75, h: 0.9 },
        Cap { name: "mouse4", x: 0.0, y: 3.25, w: 0.75, h: 0.9 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{Entry, View};
    use crate::joysticks::Binding;

    #[test]
    fn an_input_is_split_into_its_key_and_the_layer_of_its_modifier() {
        assert_eq!(split("w"), Some(("w".into(), Layer::Plain)));
        assert_eq!(split("lshift+w"), Some(("w".into(), Layer::Shift)));
        assert_eq!(split("rctrl+f1"), Some(("f1".into(), Layer::Ctrl)));
        assert_eq!(split("f6+lalt"), Some(("f6".into(), Layer::Alt)), "the game writes the key first at times");
        assert_eq!(split("ralt+y"), Some(("y".into(), Layer::Alt)));
        assert_eq!(split("lshift"), Some(("lshift".into(), Layer::Plain)), "a modifier alone is a key of its own");
        assert_eq!(split("lalt+lshift"), Some(("lshift".into(), Layer::Alt)));
        assert_eq!(split("lctrl+lalt+delete"), Some(("delete".into(), Layer::Ctrl)), "the first modifier names it");
        assert_eq!(split(""), None);
        assert_eq!(split("+"), None);
    }

    /// A profile with the actions given as (action, actionmap, keyboard input, mouse input).
    fn profile(actions: &[(&str, &str, &str, &str)]) -> Profile {
        let mut profile = Profile::default();
        for (action, map, keyboard, mouse) in actions {
            profile.labels.set(action, (format!("@ui_{action}"), String::new()));
            profile.groups.set(action, map.to_string());
            profile.homes.entry(action.to_string()).or_default().push(map.to_string());
            let mut fields = Vec::new();
            if !keyboard.is_empty() {
                fields.push(("keyboard".to_string(), keyboard.to_string()));
            }
            if !mouse.is_empty() {
                fields.push(("mouse".to_string(), mouse.to_string()));
            }
            profile.defaults.set(action, fields);
        }
        profile
    }

    fn game() -> Profile {
        let mut profile = profile(&[
            ("v_strafe_forward", "spaceship_movement", "w", ""),
            ("v_toggle_quantum_mode", "spaceship_quantum", "b", ""),
            ("v_ifcs_vector_decoupling_toggle", "spaceship_movement", "c", ""),
            ("v_weapon_fire", "spaceship_weapons", "", "mouse1"),
            ("v_eject", "seat_general", "ralt+y", ""),
            ("forward", "player", "w", ""),
            ("crouch", "player", "lctrl", ""),
            ("v_toggle_mining_mode", "spaceship_mining", "m", ""),
            ("v_horn", "vehicle_driver", "space", ""),
            ("debug_thing", "debug", "k", ""),
        ]);
        profile.timings.set("v_toggle_quantum_mode", Timing::AtLeast(500));
        profile
    }

    fn actions(map: &BTreeMap<String, Vec<Use>>, key: &str) -> Vec<String> {
        map.get(key).map(|uses| uses.iter().map(|u| u.action.clone()).collect()).unwrap_or_default()
    }

    #[test]
    fn each_scene_shows_the_keys_of_its_actionmaps_only() {
        let profile = game();
        let all = crate::controls::view(View::All, &[], &profile);
        let flight = map(&all, &profile, Scene::Flight, Layer::Plain);
        assert_eq!(actions(&flight, "w"), ["v_strafe_forward"], "walking forward is not a key of the cockpit");
        assert_eq!(actions(&flight, "mouse1"), ["v_weapon_fire"], "the mouse counts as well");
        assert_eq!(flight["mouse1"][0].kind, Kind::Mouse);
        assert_eq!(flight["b"][0].timing, Timing::AtLeast(500), "the timing goes with it");
        assert!(!flight.contains_key("m") && !flight.contains_key("space") && !flight.contains_key("k"), "{flight:?}");
        let foot = map(&all, &profile, Scene::OnFoot, Layer::Plain);
        assert_eq!(actions(&foot, "w"), ["forward"]);
        assert_eq!(actions(&foot, "lctrl"), ["crouch"], "a modifier alone is a key without a layer");
        assert_eq!(actions(&map(&all, &profile, Scene::Mining, Layer::Plain), "m"), ["v_toggle_mining_mode"]);
        assert_eq!(actions(&map(&all, &profile, Scene::Vehicle, Layer::Plain), "space"), ["v_horn"]);
        for (scene, ..) in Scene::ALL {
            assert!(!map(&all, &profile, scene, Layer::Plain).contains_key("k"), "an actionmap of no scene: {scene:?}");
        }
    }

    #[test]
    fn a_key_with_a_modifier_lies_in_the_layer_of_that_modifier() {
        let profile = game();
        let all = crate::controls::view(View::All, &[], &profile);
        assert!(!map(&all, &profile, Scene::Flight, Layer::Plain).contains_key("y"));
        let alt = map(&all, &profile, Scene::Flight, Layer::Alt);
        assert_eq!(actions(&alt, "y"), ["v_eject"]);
        assert_eq!(alt["y"][0].input, "ralt+y", "the whole input is kept for the detail");
        assert!(!alt.contains_key("w"), "a plain key is not in a layer: {alt:?}");
        assert!(map(&all, &profile, Scene::Flight, Layer::Shift).is_empty());
    }

    #[test]
    fn an_own_binding_moves_the_action_and_is_marked_as_the_players() {
        let profile = game();
        let line = |input: &str, action: &str, section: &str| Binding {
            input: input.into(),
            action: action.into(),
            section: section.into(),
            kind: Kind::Keyboard,
        };
        let own = vec![(
            "kb1".to_string(),
            vec![
                line("lshift+q", "v_toggle_quantum_mode", "spaceship_quantum"),
                // A deleted binding: the factory key is gone and nothing new shows.
                line("", "v_ifcs_vector_decoupling_toggle", "spaceship_movement"),
            ],
        )];
        let all = crate::controls::view(View::All, &own, &profile);
        let plain = map(&all, &profile, Scene::Flight, Layer::Plain);
        assert!(!plain.contains_key("b"), "the factory key is replaced: {plain:?}");
        assert!(!plain.contains_key("c"), "a deleted binding shows nothing: {plain:?}");
        assert!(!plain["w"][0].mine, "the factory setting is not the player's");
        let shift = map(&all, &profile, Scene::Flight, Layer::Shift);
        assert_eq!(actions(&shift, "q"), ["v_toggle_quantum_mode"]);
        assert!(shift["q"][0].mine);
        assert_eq!(shift["q"][0].group, "spaceship_quantum");
    }

    #[test]
    fn an_action_in_two_actionmaps_of_a_scene_stands_on_its_key_once() {
        let mut profile = game();
        profile.homes.insert("v_eject".into(), vec!["seat_general".into(), "spaceship_general".into()]);
        let all: Devices = vec![(
            "kb1".into(),
            vec![
                entry("ralt+y", "v_eject", "seat_general", Kind::Keyboard, Source::Default),
                entry("ralt+y", "v_eject", "spaceship_general", Kind::Keyboard, Source::Default),
            ],
        )];
        assert_eq!(actions(&map(&all, &profile, Scene::Flight, Layer::Alt), "y"), ["v_eject"]);
    }

    fn entry(input: &str, action: &str, section: &str, kind: Kind, source: Source) -> Entry {
        Entry { input: input.into(), action: action.into(), section: section.into(), kind: Some(kind), source }
    }

    #[test]
    fn sticks_and_pads_are_not_on_the_map() {
        let profile = game();
        let all: Devices =
            vec![("js1".into(), vec![entry("button1", "v_eject", "seat_general", Kind::Joystick, Source::Mine)])];
        assert!(map(&all, &profile, Scene::Flight, Layer::Plain).is_empty());
    }

    #[test]
    fn a_german_or_british_layout_has_the_iso_shape_and_a_us_one_not() {
        let layout = |extra: Option<char>, backslash: Option<char>| {
            move |scan: u16| match scan {
                ISO_SCAN => extra,
                BACKSLASH_SCAN => backslash,
                _ => None,
            }
        };
        assert!(is_iso(layout(Some('<'), Some('#'))), "German");
        assert!(is_iso(layout(Some('\\'), Some('#'))), "British");
        assert!(!is_iso(layout(Some('\\'), Some('\\'))), "US: the extra key repeats the backslash");
        assert!(!is_iso(layout(None, None)), "no layout known");
        assert!(!is_iso(layout(Some('<'), None)));
    }

    #[test]
    fn every_key_the_game_names_has_a_cap_and_no_cap_overlaps_another() {
        for iso in [true, false] {
            let caps = keyboard(iso);
            let names = [
                "escape",
                "f12",
                "grave",
                "backspace",
                "tab",
                "enter",
                "lshift",
                "rshift",
                "space",
                "ralt",
                "up",
                "np_enter",
                "np_0",
                "pause",
            ];
            for name in names {
                assert!(caps.iter().any(|cap| cap.name == name), "{name} (iso {iso})");
            }
            assert_eq!(caps.iter().any(|cap| cap.name == ISO_KEY), iso, "the extra key only on ISO");
            for cap in &caps {
                assert!(cap.x >= 0.0 && cap.x + cap.w <= KEYBOARD_WIDTH + 0.001, "{cap:?}");
                assert!(cap.y >= 0.0 && cap.y + cap.h <= KEYBOARD_HEIGHT + 0.001, "{cap:?}");
            }
            for (n, a) in caps.iter().enumerate() {
                for b in &caps[n + 1..] {
                    let apart = a.x + a.w <= b.x + 0.001
                        || b.x + b.w <= a.x + 0.001
                        || a.y + a.h <= b.y + 0.001
                        || b.y + b.h <= a.y + 0.001;
                    assert!(apart, "{a:?} and {b:?} overlap (iso {iso})");
                }
            }
            let names: Vec<&str> = caps.iter().map(|cap| cap.name).collect();
            let mut unique = names.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), names.len(), "every key once");
        }
        for cap in mouse() {
            assert!(cap.x + cap.w <= MOUSE_SIZE.0 + 0.001 && cap.y + cap.h <= MOUSE_SIZE.1 + 0.001, "{cap:?}");
        }
    }
}
