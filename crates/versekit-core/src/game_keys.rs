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

//! The keys of the keyboard by the names the game gives them (`lalt`, `k`, `np_5`), with their scan codes, and the
//! keys of an input of the game (`lalt+k`): what a key of the Stream Deck presses when the player presses it.
//!
//! ⚠ The modifiers are separate keys for Windows: `lalt+k` is Left Alt down, K down, K up, Left Alt up. Right
//! Alt, Right Ctrl, the arrows and the block above them are extended keys (`E0`): their scan code alone would
//! be the key of the number block.

use crate::joysticks;
use crate::paths::Paths;

/// One key as `SendInput` takes it: the scan code (set 1) and whether it is an extended key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub scan: u16,
    pub extended: bool,
}

const fn plain(scan: u16) -> Key {
    Key { scan, extended: false }
}

const fn extended(scan: u16) -> Key {
    Key { scan, extended: true }
}

/// The names the game gives the keys of the keyboard, with their scan codes.
const NAMES: &[(&str, Key)] = &[
    ("escape", plain(0x01)),
    ("1", plain(0x02)),
    ("2", plain(0x03)),
    ("3", plain(0x04)),
    ("4", plain(0x05)),
    ("5", plain(0x06)),
    ("6", plain(0x07)),
    ("7", plain(0x08)),
    ("8", plain(0x09)),
    ("9", plain(0x0A)),
    ("0", plain(0x0B)),
    ("minus", plain(0x0C)),
    ("equals", plain(0x0D)),
    ("backspace", plain(0x0E)),
    ("tab", plain(0x0F)),
    ("q", plain(0x10)),
    ("w", plain(0x11)),
    ("e", plain(0x12)),
    ("r", plain(0x13)),
    ("t", plain(0x14)),
    ("y", plain(0x15)),
    ("u", plain(0x16)),
    ("i", plain(0x17)),
    ("o", plain(0x18)),
    ("p", plain(0x19)),
    ("lbracket", plain(0x1A)),
    ("rbracket", plain(0x1B)),
    ("enter", plain(0x1C)),
    ("lctrl", plain(0x1D)),
    ("a", plain(0x1E)),
    ("s", plain(0x1F)),
    ("d", plain(0x20)),
    ("f", plain(0x21)),
    ("g", plain(0x22)),
    ("h", plain(0x23)),
    ("j", plain(0x24)),
    ("k", plain(0x25)),
    ("l", plain(0x26)),
    ("semicolon", plain(0x27)),
    ("apostrophe", plain(0x28)),
    ("grave", plain(0x29)),
    ("lshift", plain(0x2A)),
    ("backslash", plain(0x2B)),
    ("z", plain(0x2C)),
    ("x", plain(0x2D)),
    ("c", plain(0x2E)),
    ("v", plain(0x2F)),
    ("b", plain(0x30)),
    ("n", plain(0x31)),
    ("m", plain(0x32)),
    ("comma", plain(0x33)),
    ("period", plain(0x34)),
    ("slash", plain(0x35)),
    ("rshift", plain(0x36)),
    ("np_multiply", plain(0x37)),
    ("lalt", plain(0x38)),
    ("space", plain(0x39)),
    ("capslock", plain(0x3A)),
    ("f1", plain(0x3B)),
    ("f2", plain(0x3C)),
    ("f3", plain(0x3D)),
    ("f4", plain(0x3E)),
    ("f5", plain(0x3F)),
    ("f6", plain(0x40)),
    ("f7", plain(0x41)),
    ("f8", plain(0x42)),
    ("f9", plain(0x43)),
    ("f10", plain(0x44)),
    ("numlock", plain(0x45)),
    ("scrolllock", plain(0x46)),
    ("np_7", plain(0x47)),
    ("np_8", plain(0x48)),
    ("np_9", plain(0x49)),
    ("np_subtract", plain(0x4A)),
    ("np_4", plain(0x4B)),
    ("np_5", plain(0x4C)),
    ("np_6", plain(0x4D)),
    ("np_add", plain(0x4E)),
    ("np_1", plain(0x4F)),
    ("np_2", plain(0x50)),
    ("np_3", plain(0x51)),
    ("np_0", plain(0x52)),
    ("np_period", plain(0x53)),
    ("f11", plain(0x57)),
    ("f12", plain(0x58)),
    ("np_enter", extended(0x1C)),
    ("rctrl", extended(0x1D)),
    ("np_divide", extended(0x35)),
    ("ralt", extended(0x38)),
    ("home", extended(0x47)),
    ("up", extended(0x48)),
    ("pgup", extended(0x49)),
    ("left", extended(0x4B)),
    ("right", extended(0x4D)),
    ("end", extended(0x4F)),
    ("down", extended(0x50)),
    ("pgdn", extended(0x51)),
    ("insert", extended(0x52)),
    ("delete", extended(0x53)),
];

/// Every key of the keyboard this module has a scan code for, and every mouse button and wheel step of
/// [`MOUSE_KEYS`].
pub fn known_keys() -> impl Iterator<Item = Key> {
    NAMES.iter().map(|(_, key)| *key).chain(MOUSE_KEYS.iter().map(|(_, scan)| plain(*scan)))
}

/// The scan code of a key by the name the game gives it (`lalt`, `k`, `np_5`), in any case.
pub fn key_of(name: &str) -> Option<Key> {
    let name = name.trim().to_ascii_lowercase();
    NAMES.iter().find(|(known, _)| *known == name).map(|(_, key)| *key)
}

/// The name the game gives a key by its scan code (set 1) and the extended flag; `None` for a code not in the table.
pub fn name_of(key: Key) -> Option<&'static str> {
    NAMES.iter().find(|(_, known)| *known == key).map(|(name, _)| *name)
}

/// The keys of a keyboard input of the game (`lalt+k`, `kb1_lalt+k`) in the order they go down: the modifiers
/// first, the key last, also where the game writes the key first (`f6+lalt`). `None` for an empty input or one with
/// a name without a scan code.
pub fn parse(input: &str) -> Option<Vec<Key>> {
    let input = input.trim();
    let input = input.strip_prefix("kb1_").unwrap_or(input);
    if input.is_empty() {
        return None;
    }
    let keys: Option<Vec<Key>> = input.split('+').map(key_of).collect();
    keys.filter(|keys| !keys.is_empty()).map(modifiers_first)
}

/// The modifiers (Shift, Ctrl, Alt) before the other keys, each group in its order.
fn modifiers_first(keys: Vec<Key>) -> Vec<Key> {
    const MODIFIERS: [&str; 6] = ["lshift", "rshift", "lctrl", "rctrl", "lalt", "ralt"];
    let is_modifier = |key: &Key| name_of(*key).is_some_and(|name| MODIFIERS.contains(&name));
    let (mut first, rest): (Vec<Key>, Vec<Key>) = keys.into_iter().partition(is_modifier);
    first.extend(rest);
    first
}

/// The mouse buttons and wheel steps a key of the Stream Deck presses, by the names of the game, as codes no
/// keyboard sends ([`Key::is_mouse`]).
pub const MOUSE_KEYS: [(&str, u16); 7] = [
    ("mouse1", 0xFF01),
    ("mouse2", 0xFF02),
    ("mouse3", 0xFF03),
    ("mouse4", 0xFF04),
    ("mouse5", 0xFF05),
    ("mwheel_up", 0xFF10),
    ("mwheel_down", 0xFF11),
];

impl Key {
    /// Is this a mouse button or a wheel step ([`MOUSE_KEYS`]) and no key of the keyboard?
    pub fn is_mouse(&self) -> bool {
        self.scan >= 0xFF00
    }
}

/// Like [`parse`], with one mouse button or wheel step allowed as the last key (`mouse4`, `lalt+mwheel_up`), also
/// from the mouse line (`mo1_…`): what a key of the Stream Deck can press. Only the Stream Deck sends these.
pub fn parse_with_mouse(input: &str) -> Option<Vec<Key>> {
    let input = input.trim();
    let input = input.strip_prefix("kb1_").or_else(|| input.strip_prefix("mo1_")).unwrap_or(input);
    let parts: Vec<String> = input.split('+').map(|p| p.trim().to_ascii_lowercase()).collect();
    let mouse: Vec<u16> =
        parts.iter().filter_map(|p| MOUSE_KEYS.iter().find(|(n, _)| n == p).map(|(_, code)| *code)).collect();
    match mouse.as_slice() {
        [] => parse(input),
        [code] => {
            let others: Vec<&String> = parts.iter().filter(|p| !MOUSE_KEYS.iter().any(|(n, _)| n == p)).collect();
            let mut keys = Vec::new();
            for other in others {
                keys.push(key_of(other)?);
            }
            let mut keys = modifiers_first(keys);
            keys.push(Key { scan: *code, extended: false });
            Some(keys)
        }
        _ => None,
    }
}

/// A mark of the `actionmaps.xml` of these paths that changes when the file does (path, size, time in
/// nanoseconds); empty where there is none. Cheap: the file is not read.
pub fn stamp(paths: &Paths) -> String {
    let Some(file) = joysticks::actionmaps_path(paths, None) else { return String::new() };
    let Ok(info) = std::fs::metadata(&file) else { return String::new() };
    let nanos = info
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    format!("{file}:{}:{nanos}", info.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LALT: Key = Key { scan: 0x38, extended: false };

    #[test]
    fn an_input_of_the_game_gives_its_keys_with_the_modifiers_first() {
        assert_eq!(parse("kb1_lalt+k"), Some(vec![LALT, plain(0x25)]), "Left Alt, then K");
        assert_eq!(parse("lctrl+lshift+f5"), Some(vec![plain(0x1D), plain(0x2A), plain(0x3F)]));
        assert_eq!(parse("f6+lalt"), Some(vec![LALT, plain(0x40)]), "the game may write the key first");
        assert_eq!(
            parse("ralt+rctrl+delete"),
            Some(vec![extended(0x38), extended(0x1D), extended(0x53)]),
            "the right ones are extended"
        );
        assert_eq!(parse("np_5"), Some(vec![plain(0x4C)]));
        assert_eq!(parse("K"), Some(vec![plain(0x25)]), "any case");
        assert_eq!(parse(""), None);
        assert_eq!(parse("lalt+"), None, "a modifier without a key name after it");
        assert_eq!(parse("lalt+mystery"), None, "a name without a scan code");
        assert_eq!(parse("mouse4"), None, "a mouse button is no key of the keyboard");
    }

    #[test]
    fn a_mouse_button_or_wheel_step_may_end_an_input_of_the_stream_deck() {
        let mouse4 = parse_with_mouse("mo1_mouse4").expect("mouse 4");
        assert_eq!(mouse4.len(), 1);
        assert!(mouse4[0].is_mouse());
        let wheel = parse_with_mouse("lalt+mwheel_up").expect("alt and the wheel");
        assert_eq!(wheel[0], LALT);
        assert!(wheel[1].is_mouse() && !wheel[0].is_mouse());
        assert_eq!(parse_with_mouse("mouse1+mouse2"), None, "only one mouse button");
        assert_eq!(parse_with_mouse("kb1_lalt+k"), parse("lalt+k"));
    }

    #[test]
    fn the_keys_of_signs_go_out_at_the_place_the_game_reads_not_as_a_sign() {
        // The game names a key by its place (DirectInput, US keyboard); the scan code of that place is sent,
        // whatever the layout of the system makes of it.
        let places = [
            ("minus", 0x0C),
            ("equals", 0x0D),
            ("y", 0x15),
            ("lbracket", 0x1A),
            ("rbracket", 0x1B),
            ("semicolon", 0x27),
            ("apostrophe", 0x28),
            ("grave", 0x29),
            ("backslash", 0x2B),
            ("z", 0x2C),
            ("comma", 0x33),
            ("period", 0x34),
            ("slash", 0x35),
        ];
        for (name, scan) in places {
            assert_eq!(key_of(name), Some(plain(scan)), "{name}");
        }
    }

    #[test]
    fn every_name_has_its_own_scan_code() {
        let mut seen = std::collections::BTreeSet::new();
        for &(name, key) in NAMES {
            assert!(seen.insert((key.scan, key.extended)), "{name} twice");
            assert_eq!(key_of(name), Some(key));
            assert_eq!(name_of(key), Some(name));
        }
    }

    #[test]
    fn the_mark_of_the_binding_file_changes_with_the_file() {
        let folder = crate::testdir::Dir::new("tasten-marke");
        let home = folder.path().to_string_lossy().replace('\\', "/");
        let game = format!("{home}/StarCitizen/LIVE");
        let profile = format!("{game}/USER/Client/0/Profiles/default");
        std::fs::create_dir_all(&profile).expect("folder");
        std::fs::write(format!("{game}/Game.log"), "").expect("log");
        let vars = [
            ("VERSEKIT_HOME", home.as_str()),
            ("HOME", home.as_str()),
            ("LOCALAPPDATA", home.as_str()),
            (crate::paths::ENV_INSTALL_DIR, game.as_str()),
            (crate::game_start::ENV_NO_PROCESS, "1"),
        ];
        let paths = Paths::new(crate::paths::Host::new(crate::pypath::Flavor::native(), &vars, &home));
        assert_eq!(stamp(&paths), "", "no file, no mark");
        let file = format!("{profile}/actionmaps.xml");
        std::fs::write(&file, "<ActionMaps/>").expect("file");
        let first = stamp(&paths);
        assert!(first.contains("actionmaps.xml"), "{first}");
        std::fs::write(&file, "<ActionMaps></ActionMaps>").expect("file");
        assert_ne!(stamp(&paths), first, "another size, another mark");
    }
}
