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

//! All ships of the game from the stored data files, as `ships.py` and
//! `erkul.py` read them: the UEX ship list (`schiffe.json`: names, concept)
//! and the slots from erkul.games (`erkul-schiffe.json`). Nothing is
//! fetched here; a missing file or one of another format counts as empty.
//!
//! ⚠ Matching a hangar ship to erkul (`ErkulShips::slot_count`) goes by
//! code, then by name, then word by word (`erkul.ident`). Accents are taken
//! off like Python's NFKD for Latin letters (`FOLD`); other compatibility
//! forms (full-width letters, superscript digits) stay as they are.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use crate::hangar::{ShipNames, get, text, truthy};
use crate::jsonio::{self, Map, Value, py_eq};

pub const UEX_FILE: &str = "schiffe.json";
const UEX_FORMAT: i64 = 5;
pub const ERKUL_FILE: &str = "erkul-schiffe.json";
const ERKUL_FORMAT: i64 = 4;

/// The root object of a stored file when its `format` is `format`.
pub(crate) fn stored(path: &str, format: i64) -> Map {
    match jsonio::read_json(path) {
        Ok(Value::Object(root)) if py_eq(get(&root, "format"), Some(&Value::int(format))) => root,
        _ => Map::new(),
    }
}

// ------------------------------------------------------------ UEX

/// One ship of the UEX list.
#[derive(Clone, Debug, Default)]
pub struct UexShip {
    pub name: String,
    /// `anbau`: a module, not a ship of its own.
    addon: bool,
    /// `konzept`: not in the game yet, as UEX says.
    concept: bool,
}

/// The UEX ship list (`ships.load`).
#[derive(Clone, Debug, Default)]
pub struct UexShips {
    ships: Vec<UexShip>,
    names: ShipNames,
}

impl UexShips {
    pub fn load(path: &str) -> UexShips {
        let root = stored(path, UEX_FORMAT);
        let ships: Vec<UexShip> = match get(&root, "schiffe") {
            Some(Value::Object(items)) => items
                .iter()
                .filter_map(|(_, s)| s.as_object())
                .map(|s| UexShip {
                    name: text(s, "name").to_string(),
                    addon: truthy(get(s, "anbau")),
                    concept: truthy(get(s, "konzept")),
                })
                .collect(),
            _ => Vec::new(),
        };
        let names = ShipNames(ships.iter().map(|s| s.name.clone()).collect());
        UexShips { ships, names }
    }

    /// The names, for reading exports without a maker.
    pub fn names(&self) -> &ShipNames {
        &self.names
    }

    /// `ships.all_names`: every ship and vehicle, also without cargo, by
    /// name without case.
    pub fn all_names(&self) -> Vec<String> {
        let mut names: Vec<String> =
            self.ships.iter().filter(|s| !s.name.is_empty() && !s.addon).map(|s| s.name.clone()).collect();
        names.sort_by_key(|n| n.to_lowercase());
        names
    }

    /// The names for a field to pick a ship from: `all_names` with each name once, without regard to case or
    /// outer spaces. UEX lists a few ships twice under one name (the Sabre Raven EX under two ids); a list to
    /// choose from shows such a name only once.
    pub fn choice_names(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        self.all_names().into_iter().filter(|n| seen.insert(n.trim().to_lowercase())).collect()
    }

    fn find(&self, name: &str) -> Option<&UexShip> {
        self.names.position(name).or_else(|| self.position_without_marks(name)).map(|i| &self.ships[i])
    }

    /// As [`ShipNames::position`] with the marks of the letters left off (`Hyün` finds `Hyūn`): the whole name, else
    /// the one name that ends in the words asked for.
    fn position_without_marks(&self, name: &str) -> Option<usize> {
        let plain = |text: &str| text.trim().chars().map(plain_letter).collect::<String>();
        let wanted = plain(name);
        if wanted.is_empty() {
            return None;
        }
        let names: Vec<String> = self.ships.iter().map(|s| plain(&s.name)).collect();
        let one = |hits: Vec<usize>| (hits.len() == 1).then(|| hits[0]);
        if let Some(hit) = names.iter().position(|n| *n == wanted) {
            return Some(hit);
        }
        let ending = format!(" {wanted}");
        one((0..names.len()).filter(|&i| names[i].ends_with(&ending)).collect())
    }

    /// `ships.knows`: does UEX list a ship of this name?
    pub fn knows(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    /// The name as UEX writes it, for a name `knows` accepts.
    pub fn name_of(&self, name: &str) -> Option<&str> {
        self.find(name).map(|s| s.name.as_str())
    }

    /// The name of the list whose words go on after the name asked for (`Anvil C8R Pisces Rescue` for `C8R Pisces`),
    /// where `name_of` finds none: for the price in the hover over a ship. `None` where none or several go on.
    pub fn name_continuing(&self, name: &str) -> Option<&str> {
        self.names.continuing(name)
    }

    /// `ships.manufacturer`: the part of the UEX name before the name asked for (`Mirai` for `Fury LX`,
    /// `Aegis Dynamics` for `Sabre`), or `""`. UEX writes the maker into the name, the player does not.
    pub fn manufacturer(&self, name: &str) -> String {
        let Some(full) = self.name_of(name) else { return String::new() };
        let (full, wanted) = (crate::text::py_strip(full), crate::text::py_strip(name));
        if !full.to_lowercase().ends_with(&format!(" {}", wanted.to_lowercase())) {
            return String::new();
        }
        let keep = full.chars().count().saturating_sub(wanted.chars().count());
        crate::text::py_strip(&full.chars().take(keep).collect::<String>()).to_string()
    }

    /// `ships.is_concept`: a concept by UEX, not in the game yet.
    pub fn is_concept(&self, name: &str) -> bool {
        self.find(name).is_some_and(|s| s.concept)
    }

    /// [`UexShips::with_game_ships`] for the ships of the game data `game`: a ship the slots of which a listed name
    /// finds ([`ErkulShips::entry`], by code, name and words) is listed already, whatever the spelling.
    #[must_use]
    pub fn with_ships_of(self, game: &ErkulShips) -> UexShips {
        let found: HashSet<usize> = self
            .ships
            .iter()
            .filter_map(|s| game.ident(ShipId { name: &s.name, maker: "", short: "", maker_short: "" }))
            .collect();
        let names: Vec<String> = game
            .names()
            .into_iter()
            .enumerate()
            .filter(|(at, _)| !found.contains(at) && ownable_class(&game.code_of(*at)))
            .map(|(_, name)| name)
            .collect();
        self.with_game_ships(&names)
    }

    /// The list with the ships of the game data added that UEX does not know yet (`names`, as the game data write
    /// them: maker and name). A ship counts as known where the letters of its name stand in the name of a ship of
    /// the list or the other way round (`Aegis Dynamics Sabre Raven` for `Sabre Raven`), so a ship UEX lists under
    /// another spelling is not added twice.
    #[must_use]
    pub fn with_game_ships(mut self, names: &[String]) -> UexShips {
        let mut listed: Vec<String> = self.ships.iter().map(|s| erkul_slim(&s.name)).collect();
        for name in names {
            let own = erkul_slim(name);
            if own.is_empty() || listed.iter().any(|l| l.contains(&own) || (l.len() >= 5 && own.contains(l.as_str()))) {
                continue;
            }
            listed.push(own);
            self.ships.push(UexShip { name: name.trim().to_string(), addon: false, concept: false });
        }
        self.names = ShipNames(self.ships.iter().map(|s| s.name.clone()).collect());
        self
    }
}

/// The names the RSI store shows for the ship of a stored entry (`shop`).
fn shop_names(entry: &Map) -> Vec<&str> {
    match get(entry, "shop") {
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).collect(),
        _ => Vec::new(),
    }
}

/// A ship name of the game data without the maker written twice: the game writes the maker's full name before a
/// ship name that begins with the maker's brand (`Gatac Manufacture Gatac Hyun`, `Roberts Space Industries RSI
/// Polaris`, `Consolidated Outland C.O. Nomad`). The brand is the first word of the maker or its initials; what
/// begins with it is the name. A name without such a repeat stays.
pub fn maker_once(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let plain = |word: &str| word.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    for at in 1..words.len() {
        let brand = plain(words[at]);
        let initials: String = words[..at].iter().filter_map(|w| plain(w).chars().next()).collect();
        if !brand.is_empty() && (brand == plain(words[0]) || (initials.len() >= 2 && brand == initials)) {
            return words[at..].join(" ");
        }
    }
    words.join(" ")
}

// ------------------------------------------------------------ erkul

/// Latin letters with marks → the letters NFKD leaves after the marks are
/// dropped; per group the replacement first, then the letters it replaces.
const FOLD: &str = "AÀÁÂÃÄÅĀĂĄǍǞǠǺȀȂȦ CÇĆĈĊČ DĎ DZǄǱ Dzǅǲ EÈÉÊËĒĔĖĘĚȄȆȨ GĜĞĠĢǦǴ HĤȞ IÌÍÎÏĨĪĬĮİǏȈȊ IJĲ JĴ KĶǨ \
                    LĹĻĽ LJǇ Ljǈ NÑŃŅŇǸ NJǊ Njǋ OÒÓÔÕÖŌŎŐƠǑǪǬȌȎȪȬȮȰ RŔŖŘȐȒ SŚŜŞŠȘ TŢŤȚ UÙÚÛÜŨŪŬŮŰŲƯǓǕǗǙǛȔȖ WŴ YÝŶŸȲ \
                    ZŹŻŽ aàáâãäåāăąǎǟǡǻȁȃȧ cçćĉċč dď dzǆǳ eèéêëēĕėęěȅȇȩ gĝğġģǧǵ hĥȟ iìíîïĩīĭįǐȉȋ ijĳ jĵǰ kķǩ \
                    lĺļľ ljǉ nñńņňǹ njǌ oòóôõöōŏőơǒǫǭȍȏȫȭȯȱ rŕŗřȑȓ sśŝşšſș tţťț uùúûüũūŭůűųưǔǖǘǚǜȕȗ wŵ yýÿŷȳ zźżž";

fn fold_table() -> &'static HashMap<char, &'static str> {
    static TABLE: OnceLock<HashMap<char, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = HashMap::new();
        for group in FOLD.split_whitespace() {
            let cut = group.find(|c: char| !c.is_ascii()).unwrap_or(group.len());
            let (to, from) = group.split_at(cut);
            table.extend(from.chars().map(|c| (c, to)));
        }
        table
    })
}

/// `unicodedata.normalize('NFKD', …)` without the combining marks, then
/// lower case.
fn without_accents(text_: &str) -> String {
    if text_.is_ascii() {
        return text_.to_ascii_lowercase();
    }
    let table = fold_table();
    let mut out = String::new();
    for c in text_.chars() {
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        match table.get(&c) {
            Some(to) => out.push_str(to),
            None => out.push(c),
        }
    }
    out.to_lowercase()
}

/// Whether a class of the game's player ships is one a player can own. The game data already mark the ships of
/// the computer apart; what is left are classes that are copies of a ship for a purpose of the game: the unmanned
/// ones of missions, the one of the tutorial, the indestructible one, templates and test copies. Editions, rewards
/// and the game's own `_GS` classes (the Hammerhead is one) stay.
pub fn ownable_class(class: &str) -> bool {
    let words: Vec<String> = class.to_ascii_lowercase().split('_').map(str::to_string).collect();
    !words
        .iter()
        .any(|w| matches!(w.as_str(), "unmanned" | "tutorial" | "indestructible" | "template" | "test" | "ai" | "npc"))
}

/// One letter in lower case without its mark (`Ü`, `ū` and `ü` become `u`), one for one, so that places in a text
/// stay; a letter that unfolds into two stays as it is.
pub fn plain_letter(c: char) -> char {
    let low = c.to_lowercase().next().unwrap_or(c);
    match fold_table().get(&c).or_else(|| fold_table().get(&low)) {
        Some(to) if to.len() == 1 => to.chars().next().map_or(low, |t| t.to_ascii_lowercase()),
        _ => low,
    }
}

/// `erkul._slim`: letters and digits only, accents taken off.
fn erkul_slim(text_: &str) -> String {
    without_accents(text_).chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

const ROMAN: [(&str, &str); 5] = [("i", "1"), ("ii", "2"), ("iii", "3"), ("iv", "4"), ("v", "5")];

fn roman(word: &str) -> Option<&'static str> {
    ROMAN.iter().find(|(r, _)| *r == word).map(|(_, n)| *n)
}

/// `erkul._words`: the words of a name, `Mk II` as `mk2`.
fn words(text_: &str) -> Vec<String> {
    let t = without_accents(text_).replace(['.', '-'], "");
    let mut out: Vec<String> = Vec::new();
    for word in t.split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit())).filter(|w| !w.is_empty()) {
        if let Some(number) = word.strip_prefix("mk")
            && !number.is_empty()
            && (number.chars().all(|c| "ivx".contains(c)) || number.chars().all(|c| c.is_ascii_digit()))
        {
            out.push(format!("mk{}", roman(number).unwrap_or(number)));
            continue;
        }
        if let Some(n) = roman(word)
            && out.last().is_some_and(|w| w == "mk")
        {
            if let Some(last) = out.last_mut() {
                *last = format!("mk{n}");
            }
            continue;
        }
        out.push(word.to_string());
    }
    out
}

/// `erkul._is_abbrev`: are the letters of `short` in `long`, in order, with
/// the same first letter? Only for short codes.
fn is_abbrev(short: &str, long: &str) -> bool {
    if short.is_empty() || long.is_empty() || short.len() > 5 || short.len() >= long.len() {
        return false;
    }
    if short.as_bytes()[0] != long.as_bytes()[0] {
        return false;
    }
    let short = short.as_bytes();
    let mut at = 0;
    for &c in long.as_bytes() {
        if at < short.len() && c == short[at] {
            at += 1;
        }
    }
    at == short.len()
}

/// A word of one or two letters behind the maker in a code: the mark of a variant (`ES`, `CL`, `MR`, `LX`, `M`).
fn is_variant_mark(word: &str) -> bool {
    word.len() <= 2 && word.bytes().all(|b| b.is_ascii_lowercase())
}

/// Is the word at `at` the end of a word the name has written together (`f7c` and `m` of `F7C-M`)?
fn splits_a_word(own: &[String], at: usize, wanted: &HashSet<String>) -> bool {
    at > 0 && wanted.contains(&format!("{}{}", own[at - 1], own[at]))
}

/// `erkul._matches_wordwise`: does `wanted` cover every word of this erkul
/// code? The score, `0` when not.
fn matches_wordwise(own: &[String], wanted: &HashSet<String>, chain: &str) -> i64 {
    let mut without_maker = false;
    let mut score = 0;
    // A word of the code after the maker that the name has as it stands. Without one the code only resembles the
    // name: `aegs_idris_m` fits `RSI Constellation Mk IV Andromeda` by the first letters of `mk4`, `m` and an
    // abbreviation of `industries`, and is a ship of its own (cargo, size and slots of the Idris for an Andromeda).
    let mut named = own.len() == 1;
    for (at, word) in own.iter().enumerate() {
        if word == GAME_SUFFIX && at > 0 {
            // The mark of a ship the game ships under its game-mode name (`rsi_constellation_andromeda_gs`): the
            // name of the ship has no word for it.
            continue;
        }
        if wanted.contains(word) {
            score += 3;
            named |= at > 0;
        } else if at > 0 && is_variant_mark(word) && !splits_a_word(own, at, wanted) {
            // The mark of a variant of the family (`es`, `cl`, `mr` of `rsi_zeus_es`): another variant is another
            // ship, whatever letters the maker's name and the words of the ship happen to have.
            return 0;
        } else if wanted.iter().any(|g| g.starts_with(word.as_str())) {
            score += 2;
        } else if wanted.iter().any(|g| is_abbrev(word, g)) || (!chain.is_empty() && chain.contains(word.as_str())) {
            // A code without a vowel inside (`aegs`), or words erkul writes together (`alphawolf`).
            score += 1;
        } else if at == 0 && own.len() > 1 && word.len() <= 5 {
            without_maker = true;
        } else {
            return 0;
        }
    }
    if (without_maker && score < 3) || !named {
        return 0;
    }
    score
}

/// The word `GS` at the end of a code: the game's own name for a ship of a mode of play (`AEGS_Hammerhead_GS`,
/// `RSI_Constellation_Andromeda_GS`); the pledge name has no word for it.
const GAME_SUFFIX: &str = "gs";

/// `erkul.MANUAL_MAP`: names no rule finds.
const MANUAL_MAP: [(&str, &str); 6] = [
    ("aegishammerhead", "aegs_hammerhead_gs"),
    ("aegishammerheadbestinshowedition", "aegs_hammerhead_gs"),
    ("aegisidrisp", "aegs_idris_p"),
    ("aegisidrism", "aegs_idris_m"),
    ("aopoasantokyai", "xnaa_santokyai"),
    ("rsiursa", "rsi_ursa_rover"),
];

/// One original erkul code for the word-by-word search: the code, the
/// stored entry it stands for, and its words.
#[derive(Clone, Debug)]
struct Code {
    code: String,
    index: usize,
    words: Vec<String>,
}

/// The slots from erkul.games as stored (`erkul.load`).
#[derive(Clone, Debug, Default)]
pub struct ErkulShips {
    version: String,
    /// Slim key → stored entry.
    ships: Vec<(String, Map)>,
    /// Slim key → place in `ships`.
    keys: HashMap<String, usize>,
    /// The original codes (`id`), as a dict of them keeps them.
    codes: Vec<Code>,
    /// Slim maker name → erkul's code.
    makers: Vec<(String, String)>,
    /// The slim keys of the ships a [`ErkulShips::merged`] list has from erkul alone, the game data lacking them.
    fallback: std::collections::HashSet<String>,
}

/// Which hangar ship: name, maker, ship code and maker code.
#[derive(Clone, Copy, Debug)]
pub struct ShipId<'a> {
    pub name: &'a str,
    pub maker: &'a str,
    pub short: &'a str,
    pub maker_short: &'a str,
}

impl ErkulShips {
    pub fn load(path: &str) -> ErkulShips {
        let root = stored(path, ERKUL_FORMAT);
        let ships = match get(&root, "schiffe") {
            Some(Value::Object(items)) => {
                items.iter().filter_map(|(k, v)| v.as_object().map(|m| (k.clone(), m.clone()))).collect()
            }
            _ => Vec::new(),
        };
        let makers = match get(&root, "hersteller") {
            Some(Value::Object(items)) => {
                items.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect()
            }
            _ => Vec::new(),
        };
        let version = text(&root, "spielversion").to_string();
        ErkulShips::from_parts(version, ships, makers)
    }

    /// The slots of the game data, with erkul's where the game data have nothing: a ship the game data lack comes
    /// from erkul whole; a slot of the game data without what fits (`passt`) or without a size takes them from
    /// erkul's slot of the same path, where erkul knows the ship. The ports right on a ship are such slots:
    /// p4kx gives them no kind and size yet.
    pub fn merged(game: ErkulShips, erkul: ErkulShips) -> ErkulShips {
        if game.is_empty() {
            let mut erkul = erkul;
            erkul.fallback = erkul.keys.keys().cloned().collect();
            return erkul;
        }
        let ErkulShips { version, ships: mut own, makers: mut own_makers, .. } = game;
        for (key, entry) in &mut own {
            let Some(&at) = erkul.keys.get(key) else { continue };
            let theirs: Vec<&Map> = match get(&erkul.ships[at].1, "slots") {
                Some(Value::Array(items)) => items.iter().filter_map(Value::as_object).collect(),
                _ => Vec::new(),
            };
            let Some((_, Value::Array(slots))) = entry.iter_mut().find(|(k, _)| k == "slots") else { continue };
            for slot in slots.iter_mut() {
                let Value::Object(fields) = slot else { continue };
                let path = text(fields, "pfad").to_lowercase();
                let Some(other) = theirs.iter().find(|s| text(s, "pfad").to_lowercase() == path) else { continue };
                for field in ["passt", "groesse"] {
                    let missing = !matches!(get(fields, field), Some(v) if !matches!(v, Value::Null));
                    if missing && let Some(value) = get(other, field).filter(|v| !matches!(v, Value::Null)) {
                        jsonio::map_set(fields, field, value.clone());
                    }
                }
            }
        }
        let known: std::collections::HashSet<String> = own.iter().map(|(k, _)| k.clone()).collect();
        let added: Vec<(String, Map)> = erkul.ships.into_iter().filter(|(k, _)| !known.contains(k)).collect();
        let fallback = added.iter().map(|(k, _)| k.clone()).collect();
        own.extend(added);
        for (name, code) in erkul.makers {
            if !own_makers.iter().any(|(k, _)| *k == name) {
                own_makers.push((name, code));
            }
        }
        let version = if version.is_empty() { erkul.version } else { version };
        ErkulShips { fallback, ..ErkulShips::from_parts(version, own, own_makers) }
    }

    /// Whether the slots of this ship come from erkul because the game data lack the ship.
    pub fn from_fallback(&self, id: ShipId) -> bool {
        self.ident(id).is_some_and(|at| self.fallback.contains(&self.ships[at].0))
    }

    /// Whether any ship of the list comes from the game data.
    pub fn has_game_data(&self) -> bool {
        self.fallback.len() < self.keys.len()
    }

    fn from_parts(version: String, ships: Vec<(String, Map)>, makers: Vec<(String, String)>) -> ErkulShips {
        let mut keys = HashMap::new();
        for (i, (key, _)) in ships.iter().enumerate() {
            keys.entry(key.clone()).or_insert(i);
        }
        // `dict((id or key, key) …)`: a code seen again keeps its place, takes the later entry.
        let mut codes: Vec<Code> = Vec::new();
        let mut place: HashMap<String, usize> = HashMap::new();
        for (i, (key, entry)) in ships.iter().enumerate() {
            let code = if truthy(get(entry, "id")) { text(entry, "id").to_string() } else { key.clone() };
            match place.get(&code) {
                Some(&at) => codes[at].index = i,
                None => {
                    place.insert(code.clone(), codes.len());
                    codes.push(Code { words: words(&code), code, index: i });
                }
            }
        }
        ErkulShips { version, ships, keys, codes, makers, fallback: std::collections::HashSet::new() }
    }

    /// The names of the ships as the file writes them (`name`: maker and name, the maker once, [`maker_once`]), a
    /// ship without one by its code.
    pub fn names(&self) -> Vec<String> {
        self.ships
            .iter()
            .map(|(key, entry)| {
                let name = text(entry, "name");
                if name.is_empty() { key.clone() } else { maker_once(name) }
            })
            .collect()
    }

    /// The class name (`id`) of the ship at `at` of [`ErkulShips::names`], else its key.
    fn code_of(&self, at: usize) -> String {
        self.ships.get(at).map_or_else(String::new, |(key, entry)| {
            let id = text(entry, "id");
            if id.is_empty() { key.clone() } else { id.to_string() }
        })
    }

    /// The stored entry of a ship (`erkul.load()['schiffe'][ident]`), `None` when erkul does not know it.
    pub fn entry(&self, id: ShipId) -> Option<&Map> {
        Some(&self.ships[self.ident(id)?].1)
    }

    /// The entry of the ship whose class name is the one of the plainer sister with `class_suffix` after it, for a
    /// listed name that ends in a variant word: `Argo MPUV` + `1t` is `ARGO_MPUV_1T`, whatever name the game gives it.
    pub fn entry_by_class_suffix(&self, base_name: &str, class_suffix: &str) -> Option<&Map> {
        let wanted = format!("{}{class_suffix}", erkul_slim(base_name));
        self.ships.iter().map(|(_, entry)| entry).find(|entry| erkul_slim(text(entry, "id")) == wanted)
    }

    /// `erkul.knows`: is there slot data for this ship at all?
    pub fn knows(&self, id: ShipId) -> bool {
        self.ident(id).is_some()
    }

    /// `erkul.game_version`: the game version of the stored slots, or `""`.
    pub fn game_version(&self) -> &str {
        &self.version
    }

    pub fn is_empty(&self) -> bool {
        self.ships.is_empty()
    }

    /// `erkul.candidates`: every spelling erkul could list the ship under.
    fn candidates(id: ShipId, maker_short: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for attempt in [
            id.short.to_string(),
            format!("{maker_short} {}", id.name),
            id.name.to_string(),
            format!("{} {}", id.maker, id.name),
        ] {
            let slimmed = erkul_slim(&attempt);
            if !slimmed.is_empty() && !out.contains(&slimmed) {
                out.push(slimmed);
            }
        }
        out
    }

    /// `erkul.ident`: the stored key of a ship, or `None`.
    fn ident(&self, id: ShipId) -> Option<usize> {
        let maker_short = if id.maker_short.is_empty() {
            let maker = erkul_slim(id.maker);
            self.makers.iter().find(|(k, _)| *k == maker).map_or("", |(_, v)| v.as_str())
        } else {
            id.maker_short
        };
        for slimmed in Self::candidates(id, maker_short) {
            if let Some(&i) = self.keys.get(&slimmed) {
                return Some(i);
            }
        }
        // Word by word against the original codes (`id`).
        search_wordwise(&self.codes, id.name, id.maker, maker_short).map(|c| c.index).or_else(|| self.ident_by_name(id))
    }

    /// The ship whose own name in the file is the one asked for, with or without the maker: an edition or a reward
    /// variant has a code no name leads to, but it is listed under the name the game gives it.
    fn ident_by_name(&self, id: ShipId) -> Option<usize> {
        let wanted = [erkul_slim(id.name), erkul_slim(&format!("{} {}", id.maker, id.name))];
        if wanted[0].is_empty() {
            return None;
        }
        let by_name = self.ships.iter().position(|(_, entry)| {
            let name = text(entry, "name");
            !name.is_empty() && [erkul_slim(name), erkul_slim(&maker_once(name))].iter().any(|own| wanted.contains(own))
        });
        by_name.or_else(|| self.ident_by_shop(&wanted))
    }

    /// The ship the RSI store lists under one of the slim spellings asked for (`shop` of the entry): the pledge of a
    /// ship carries the name of the store, which the game gives another name. `None` where two ships are listed
    /// under it (editions share a store name).
    fn ident_by_shop(&self, wanted: &[String; 2]) -> Option<usize> {
        let mut found = self.ships.iter().enumerate().filter(|(_, (_, entry))| {
            shop_names(entry)
                .iter()
                .any(|name| [erkul_slim(name), erkul_slim(&maker_once(name))].iter().any(|own| wanted.contains(own)))
        });
        let first = found.next()?.0;
        found.next().is_none().then_some(first)
    }

    /// The names the RSI store shows for the ship of an entry, as the game data list them.
    pub fn shop_names(entry: &Map) -> Vec<&str> {
        shop_names(entry)
    }

    /// `erkul.slot_counts` summed: the number of slots, `None` when erkul
    /// does not know the ship.
    pub fn slot_count(&self, id: ShipId) -> Option<i64> {
        let entry = &self.ships[self.ident(id)?].1;
        match get(entry, "plaetze") {
            Some(Value::Array(slots)) if !slots.is_empty() => {
                Some(slots.iter().filter_map(Value::as_object).map(|p| crate::hangar::field_int(p, "anzahl")).sum())
            }
            _ => None,
        }
    }
}

/// The code of erkul's index (`blobs[].id`) that names this ship, word by word as `erkul._search_wordwise`
/// finds it for the salvage page; `None` where none fits or two fit equally.
pub fn erkul_code(codes: &[String], name: &str, maker: &str) -> Option<String> {
    let listing: Vec<Code> =
        codes.iter().enumerate().map(|(index, code)| Code { words: words(code), code: code.clone(), index }).collect();
    search_wordwise(&listing, name, maker, "").map(|c| c.code.clone())
}

/// `erkul._slim` for the pages: the comparable key of a ship name.
pub fn slim_name(name: &str) -> String {
    erkul_slim(name)
}

/// `erkul.candidates`: every slim spelling erkul could list the ship under, the best first.
pub fn erkul_candidates(id: ShipId) -> Vec<String> {
    ErkulShips::candidates(id, id.maker_short)
}

/// `erkul._search_wordwise` over the original codes of erkul's index: the one that names this ship, `None`
/// where none fits or two fit equally.
pub fn erkul_code_wordwise(codes: &[String], name: &str, maker: &str, maker_short: &str) -> Option<String> {
    let listing: Vec<Code> =
        codes.iter().enumerate().map(|(index, code)| Code { words: words(code), code: code.clone(), index }).collect();
    search_wordwise(&listing, name, maker, maker_short).map(|c| c.code.clone())
}

/// The format of the stored slots (`erkul.FORMAT`).
pub const ERKUL_FILE_FORMAT: i64 = ERKUL_FORMAT;

/// `erkul._search_wordwise`: the best word-by-word match, `None` on a tie.
fn search_wordwise<'a>(listing: &'a [Code], name: &str, maker: &str, maker_short: &str) -> Option<&'a Code> {
    let slim_name = erkul_slim(name);
    if let Some((_, manual)) = MANUAL_MAP.iter().find(|(k, _)| *k == slim_name)
        && let Some(hit) = listing.iter().find(|c| c.code == *manual)
    {
        return Some(hit);
    }
    let joined: Vec<&str> = [maker_short, maker, name].into_iter().filter(|x| !x.is_empty()).collect();
    let seq = words(&joined.join(" "));
    let wanted: HashSet<String> = seq.iter().cloned().collect();
    if wanted.is_empty() {
        return None;
    }
    let chain = seq.concat();
    let scored: Vec<(i64, &Code)> = listing.iter().map(|c| (matches_wordwise(&c.words, &wanted, &chain), c)).collect();
    let top = scored.iter().map(|(s, _)| *s).max().filter(|s| *s > 0)?;
    let best: Vec<&Code> = scored.iter().filter(|(s, _)| *s == top).map(|(_, c)| *c).collect();
    match best.as_slice() {
        [code] => Some(*code),
        // The ship and its `_GS` twin read alike: the plain one is the ship of the name.
        many => {
            let mut plain = many.iter().filter(|c| !c.words.iter().any(|w| w == GAME_SUFFIX));
            match (plain.next(), plain.next()) {
                (Some(code), None) => Some(*code),
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_accents() {
        assert_eq!(words("F7C-M Super Hornet Mk II"), vec!["f7cm", "super", "hornet", "mk2"]);
        assert_eq!(words("anvl_hornet_f7cm_mk2"), vec!["anvl", "hornet", "f7cm", "mk2"]);
        assert_eq!(erkul_slim("San tok.Yāi"), "santokyai");
        assert!(is_abbrev("aegs", "aegis"));
        assert!(!is_abbrev("pir", "xpirate"));
    }

    fn erkul(keys: &[(&str, &str, i64)]) -> ErkulShips {
        let ships = keys
            .iter()
            .map(|(key, id, n)| {
                let slot = vec![("anzahl".to_string(), Value::int(*n))];
                let entry = vec![
                    ("id".to_string(), Value::str(*id)),
                    ("plaetze".to_string(), Value::Array(vec![Value::Object(slot)])),
                ];
                (key.to_string(), entry)
            })
            .collect();
        ErkulShips::from_parts("4.10".into(), ships, vec![("anvilaerospace".into(), "anvl".into())])
    }

    fn uex(names: &[&str]) -> UexShips {
        let ships: Vec<UexShip> = names.iter().map(|n| UexShip { name: n.to_string(), ..UexShip::default() }).collect();
        let list = ShipNames(ships.iter().map(|s| s.name.clone()).collect());
        UexShips { ships, names: list }
    }

    #[test]
    fn a_ship_of_the_game_data_that_uex_does_not_know_is_added_and_one_it_knows_is_not() {
        let list = uex(&["Sabre Raven", "Origin 600i Explorer", "X1"]);
        let game = vec![
            "Gatac Hyün".to_string(),
            "Aegis Dynamics Sabre Raven".to_string(),
            "Origin 600i Explorer".to_string(),
            "Xian Nox".to_string(),
            "  ".to_string(),
        ];
        let added = list.with_game_ships(&game);
        assert_eq!(added.all_names(), ["Gatac Hyün", "Origin 600i Explorer", "Sabre Raven", "X1", "Xian Nox"]);
        assert!(added.knows("Gatac Hyün") && added.knows("Hyün"), "to be picked and found by its short name");
        assert_eq!(added.manufacturer("Hyün"), "Gatac");
        assert!(!added.is_concept("Gatac Hyün"));
        // Without ships of the game data the list stays as it was.
        assert_eq!(uex(&["A B"]).with_game_ships(&[]).all_names(), ["A B"]);
    }

    #[test]
    fn a_ship_whose_slots_a_listed_name_finds_is_not_added_under_the_name_of_the_game() {
        let entry =
            |name: &str, id: &str| vec![("name".to_string(), Value::str(name)), ("id".to_string(), Value::str(id))];
        let ships = vec![
            ("aegssabreraven".to_string(), entry("Aegis Dynamics Sabre Raven", "aegs_sabre_raven")),
            ("gatahyun".to_string(), entry("Gatac Hyün", "gata_hyun")),
        ];
        let game = ErkulShips::from_parts("5".into(), ships, Vec::new());
        let added = uex(&["Aegis Sabre Raven"]).with_ships_of(&game);
        assert_eq!(added.all_names(), ["Aegis Sabre Raven", "Gatac Hyün"]);
    }

    #[test]
    fn the_maker_written_twice_in_a_name_of_the_game_stands_once() {
        for (game, shown) in [
            ("Gatac Manufacture Gatac Hyun", "Gatac Hyun"),
            ("Anvil Aerospace Anvil C8R Pisces Rescue", "Anvil C8R Pisces Rescue"),
            ("Roberts Space Industries RSI Polaris", "RSI Polaris"),
            ("Musashi Industrial & Starflight Concern MISC Starfarer", "MISC Starfarer"),
            ("Consolidated Outland C.O. Nomad", "C.O. Nomad"),
            ("Drake Interplanetary Cutlass Black PYAM Exec", "Drake Interplanetary Cutlass Black PYAM Exec"),
            ("Gatac Manufacture Syulen", "Gatac Manufacture Syulen"),
            ("Mole", "Mole"),
        ] {
            assert_eq!(maker_once(game), shown, "{game}");
        }
    }

    #[test]
    fn copies_of_ships_for_a_purpose_of_the_game_are_not_offered() {
        for class in [
            "MISC_Hull_C_Unmanned",
            "ANVL_C8_Pisces_Tutorial",
            "ANVL_Valkyrie_Indestructible",
            "X_Template",
            "AEGS_Gladius_AI",
        ] {
            assert!(!ownable_class(class), "{class}");
        }
        for class in
            ["AEGS_Hammerhead_GS", "AEGS_Reclaimer_Showdown", "GAMA_Hyun", "ARGO_RAFT_Collector_Indust", "AIR_Ship"]
        {
            assert!(ownable_class(class), "{class}");
        }
        let entry =
            |name: &str, id: &str| vec![("name".to_string(), Value::str(name)), ("id".to_string(), Value::str(id))];
        let game = ErkulShips::from_parts(
            "5".into(),
            vec![
                ("a".to_string(), entry("MISC Hull C", "MISC_Hull_C_Unmanned")),
                ("b".to_string(), entry("Gatac Hyūn", "GAMA_Hyun")),
            ],
            Vec::new(),
        );
        assert_eq!(uex(&[]).with_ships_of(&game).all_names(), ["Gatac Hyūn"]);
    }

    #[test]
    fn an_edition_is_found_by_the_name_the_game_gives_it() {
        let entry = |name: &str, id: &str, n: i64| {
            vec![
                ("name".to_string(), Value::str(name)),
                ("id".to_string(), Value::str(id)),
                ("plaetze".to_string(), Value::Array(vec![Value::Object(vec![("anzahl".to_string(), Value::int(n))])])),
            ]
        };
        let game = ErkulShips::from_parts(
            "5".into(),
            vec![
                (
                    "drakcutlassblackshipshowdown".to_string(),
                    entry(
                        "Drake Interplanetary Drake Cutlass 2949 Best In Show Edition",
                        "DRAK_Cutlass_Black_ShipShowdown",
                        46,
                    ),
                ),
                (
                    "anvlhornetf7mk2collectormod".to_string(),
                    entry("Anvil Aerospace Anvil F7 Hornet Mk Wikelo", "ANVL_Hornet_F7_Mk2_Collector_Mod", 42),
                ),
            ],
            Vec::new(),
        );
        let count = |name| game.slot_count(ShipId { name, maker: "", short: "", maker_short: "" });
        assert_eq!(count("Drake Cutlass 2949 Best In Show Edition"), Some(46));
        assert_eq!(count("Anvil F7 Hornet Mk Wikelo"), Some(42));
        assert_eq!(count("Anvil F7 Hornet Mk"), None);
    }

    /// A pledge carries the name of the RSI store, which the game does not use for the ship: `shop` finds it, and
    /// the name of the game still wins where both would fit.
    #[test]
    fn a_pledge_is_found_by_the_name_of_the_rsi_store() {
        let entry = |name: &str, id: &str, shop: &[&str]| {
            vec![
                ("name".to_string(), Value::str(name)),
                ("id".to_string(), Value::str(id)),
                ("shop".to_string(), Value::Array(shop.iter().map(|s| Value::str(*s)).collect())),
            ]
        };
        let game = ErkulShips::from_parts(
            "5".into(),
            vec![
                (
                    "aegsretaliatorbase".to_string(),
                    entry("Aegis Retaliator Bomber", "AEGS_Retaliator", &["Retaliator Base"]),
                ),
                ("anvlcarrack".to_string(), entry("Anvil Carrack", "ANVL_Carrack", &[])),
                ("anvlvalkyrie".to_string(), entry("Anvil Valkyrie", "ANVL_Valkyrie", &["Liberator Twin", "Carrack"])),
                ("rsiedition1".to_string(), entry("RSI Zephyr Alpha", "RSI_Zephyr_A", &["Zephyr Pack"])),
                ("rsiedition2".to_string(), entry("RSI Zephyr Beta", "RSI_Zephyr_B", &["Zephyr Pack"])),
            ],
            Vec::new(),
        );
        let found = |name| {
            game.entry(ShipId { name, maker: "", short: "", maker_short: "" }).map(|e| text(e, "id").to_string())
        };
        assert_eq!(found("Retaliator Base").as_deref(), Some("AEGS_Retaliator"), "by the name of the store");
        assert_eq!(found("Aegis Retaliator Base").as_deref(), Some("AEGS_Retaliator"), "with the maker");
        assert_eq!(found("Carrack").as_deref(), Some("ANVL_Carrack"), "the name of the game wins over a store name");
        assert_eq!(found("Liberator Twin").as_deref(), Some("ANVL_Valkyrie"), "a store name beside a game name");
        assert_eq!(found("Zephyr Pack"), None, "two ships under one store name are not guessed");
        assert_eq!(found("Zeus Explorer"), None, "a name neither lists");
    }

    #[test]
    fn a_name_typed_with_other_marks_finds_the_listed_ship() {
        let list = uex(&["Gatac Hyūn", "Gatac Syulen"]);
        for typed in ["Hyün", "hyun", "Gatac Hyün", "Gatac Hyūn", "Hyūn"] {
            assert_eq!(list.name_of(typed), Some("Gatac Hyūn"), "{typed}");
        }
        assert_eq!(list.name_of("Hyen"), None);
        assert_eq!(list.manufacturer("Gatac Hyūn"), "");
    }

    #[test]
    fn the_names_of_the_stored_ships_come_with_their_maker() {
        let entry = |name: &str| vec![("name".to_string(), Value::str(name))];
        let ships = vec![("gatachyun".to_string(), entry("Gatac Hyün")), ("nameless".to_string(), Vec::new())];
        let stored = ErkulShips::from_parts("5".into(), ships, Vec::new());
        assert_eq!(stored.names(), ["Gatac Hyün", "nameless"]);
    }

    #[test]
    fn slots_by_code_name_and_words() {
        let e = erkul(&[
            ("anvlarrow", "anvl_arrow", 7),
            ("drakironcladassault", "drak_ironclad_assault", 9),
            ("anvlhornetf7cmmk2", "anvl_hornet_f7cm_mk2", 11),
            ("anvlhornetf7cmk2", "anvl_hornet_f7c_mk2", 10),
        ]);
        let id = |name, maker, short, maker_short| ShipId { name, maker, short, maker_short };
        assert_eq!(e.slot_count(id("Arrow", "Anvil Aerospace", "", "")), Some(7));
        assert_eq!(e.slot_count(id("Ironclad Assault", "Drake Interplanetary", "", "")), Some(9));
        assert_eq!(e.slot_count(id("F7C-M Super Hornet Mk II", "", "ANVL_F7C_M_Super_Hornet_Mk_I", "ANVL")), Some(11));
        assert_eq!(e.slot_count(id("Galaxy", "RSI", "", "")), None);
    }

    /// The codes of LIVE 4.10.3 that were mixed up: the Idris-M took the Andromeda, the Aquila and every Aurora Mk I
    /// by the first letter of `mk4`, `m` and an abbreviation of `industries` (cargo 1,326 SCU and 243 × 127 × 57.5 m
    /// on a Constellation); the slots of the Idris were the Andromeda's too. Each code has its own number of slots.
    fn constellations() -> ErkulShips {
        erkul(&[
            ("aegsidrism", "AEGS_Idris_M", 1),
            ("aegsidrisp", "AEGS_Idris_P", 2),
            ("rsiconstellationandromedags", "RSI_Constellation_Andromeda_GS", 3),
            ("rsiconstellationaquilags", "RSI_Constellation_Aquila_GS", 4),
            ("rsiconstellationtaurus", "RSI_Constellation_Taurus", 5),
            ("rsiconstellationtaurusgs", "RSI_Constellation_Taurus_GS", 6),
            ("rsiconstellationtaurusgsmilitary", "RSI_Constellation_Taurus_GS_Military", 7),
            ("rsiconstellationphoenix", "RSI_Constellation_Phoenix", 8),
        ])
    }

    #[test]
    fn a_name_finds_the_ship_it_means_and_not_one_that_only_resembles_it() {
        let e = constellations();
        let rsi = |name| ShipId { name, maker: "Roberts Space Industries", short: "", maker_short: "RSI" };
        // The hangar name of the pledge says Mk IV and the code ends in `_GS`: the Andromeda and the Aquila.
        assert_eq!(e.slot_count(rsi("Constellation Mk IV Andromeda")), Some(3));
        assert_eq!(e.slot_count(rsi("Constellation Mk IV Aquila")), Some(4));
        let by_code = ShipId {
            name: "Constellation Mk IV Andromeda",
            maker: "Roberts Space Industries",
            short: "RSI_Constellation_Mk_IV_Andromeda",
            maker_short: "RSI",
        };
        assert_eq!(e.slot_count(by_code), Some(3));
        // Counter-check: a name with nothing of any code but letters that fit the Idris is no Idris.
        assert_eq!(e.slot_count(rsi("Aurora Mk I LX")), None);
        assert_eq!(e.slot_count(rsi("Constellation Mk IV Zenith")), None);
        // The Idris still finds its own, by the maker's spelling and by its words alone.
        let aegis = |name| ShipId { name, maker: "Aegis Dynamics", short: "", maker_short: "AEGS" };
        assert_eq!(e.slot_count(aegis("Idris-M")), Some(1));
        assert_eq!(e.slot_count(aegis("Idris M")), Some(1));
        assert_eq!(e.slot_count(aegis("Idris P")), Some(2));
    }

    /// The Zeus Mk II comes in three variants. `es` is in `industries`: the letters of the maker's name must not
    /// make `RSI_Zeus_ES` the ship of a `Zeus Mk II MR`.
    #[test]
    fn a_variant_of_a_family_is_the_ship_asked_for_and_no_other() {
        let rsi = |name| ShipId { name, maker: "Roberts Space Industries", short: "", maker_short: "RSI" };
        let both = erkul(&[("a", "RSI_Zeus_ES", 1), ("b", "RSI_Zeus_CL", 2)]);
        assert_eq!(both.slot_count(rsi("Zeus Mk II ES")), Some(1));
        assert_eq!(both.slot_count(rsi("Zeus Mk II CL")), Some(2));
        // The variant erkul does not list is not found; it does not take one of the others.
        assert_eq!(both.slot_count(rsi("Zeus Mk II MR")), None);
        let all = erkul(&[("a", "RSI_Zeus_ES", 1), ("b", "RSI_Zeus_CL", 2), ("c", "RSI_Zeus_MR", 3)]);
        assert_eq!(all.slot_count(rsi("Zeus Mk II MR")), Some(3));
        assert_eq!(all.slot_count(rsi("Zeus Mk II ES")), Some(1));
        // The same by the codes of erkul's index, as the fetch asks.
        let codes: Vec<String> = ["RSI_Zeus_ES", "RSI_Zeus_CL"].iter().map(|c| c.to_string()).collect();
        let code = |name| erkul_code_wordwise(&codes, name, "Roberts Space Industries", "RSI");
        assert_eq!(code("Zeus Mk II CL").as_deref(), Some("RSI_Zeus_CL"));
        assert_eq!(code("Zeus Mk II MR"), None);
        // A mark that the name has written together with the word before it still counts.
        let hornet = erkul(&[("a", "ANVL_Hornet_F7C_R", 4), ("b", "ANVL_Hornet_F7C_M", 5)]);
        let anvil = |name| ShipId { name, maker: "Anvil Aerospace", short: "", maker_short: "ANVL" };
        assert_eq!(hornet.slot_count(anvil("F7C-R Hornet Mk I")), Some(4));
        assert_eq!(hornet.slot_count(anvil("F7C-M Hornet Mk I")), Some(5));
    }

    /// The codes of erkul's index on 13.11.2026 (LIVE 4.10.3), as the fetch reads them: the hangar names of the
    /// Constellation family find their code, `Mk IV` is no word of any of them.
    #[test]
    fn the_constellations_find_their_codes_in_the_index_of_erkul() {
        let codes: Vec<String> = [
            "rsi_constellation_andromeda_gs",
            "rsi_constellation_aquila_gs",
            "rsi_constellation_mk5_centaurus",
            "rsi_constellation_phoenix_gs",
            "rsi_constellation_taurus_gs",
            "aegs_idris_m",
            "aegs_idris_p",
            "rsi_zeus_cl",
            "rsi_zeus_es",
        ]
        .iter()
        .map(|c| c.to_string())
        .collect();
        let code = |name| erkul_code_wordwise(&codes, name, "Roberts Space Industries", "RSI");
        let andromeda = Some("rsi_constellation_andromeda_gs");
        assert_eq!(code("Constellation Mk IV Andromeda").as_deref(), andromeda);
        assert_eq!(code("Constellation Andromeda").as_deref(), andromeda);
        assert_eq!(code("Constellation Mk IV Aquila").as_deref(), Some("rsi_constellation_aquila_gs"));
        assert_eq!(code("Constellation Mk IV Phoenix").as_deref(), Some("rsi_constellation_phoenix_gs"));
        assert_eq!(code("Constellation Mk V Centaurus").as_deref(), Some("rsi_constellation_mk5_centaurus"));
        // Counter-check: a name that is none of them takes none.
        assert_eq!(code("Constellation Mk IV Zenith"), None);
    }

    #[test]
    fn a_ship_and_its_gs_twin_that_read_alike_are_told_apart_by_the_plain_one() {
        let e = constellations();
        let rsi = |name| ShipId { name, maker: "Roberts Space Industries", short: "", maker_short: "RSI" };
        // `Mk IV` is no word of the codes: the plain Taurus and the `_GS` Taurus fit equally, the plain one is meant.
        assert_eq!(e.slot_count(rsi("Constellation Mk IV Taurus")), Some(5));
        // Counter-check: where no plain code is left, or two plain ones fit equally, it stays a tie, as before.
        let twins = erkul(&[("a", "RSI_Constellation_Taurus_GS", 1), ("b", "rsi_constellation_taurus_gs", 2)]);
        assert_eq!(twins.slot_count(rsi("Constellation Mk IV Taurus")), None);
        let plain = erkul(&[("a", "RSI_Constellation_Taurus", 1), ("b", "rsi_constellation_taurus", 2)]);
        assert_eq!(plain.slot_count(rsi("Constellation Mk IV Taurus")), None);
    }

    #[test]
    fn uex_names_concept_and_addons() {
        let ships = UexShips {
            ships: vec![
                UexShip { name: "RSI Galaxy".into(), addon: false, concept: true },
                UexShip { name: "RSI Galaxy Cargo Module".into(), addon: true, concept: false },
                UexShip { name: "aegis Gladius".into(), addon: false, concept: false },
            ],
            names: ShipNames(vec!["RSI Galaxy".into(), "RSI Galaxy Cargo Module".into(), "aegis Gladius".into()]),
        };
        assert!(ships.is_concept("Galaxy"));
        assert!(ships.knows("gladius"));
        assert_eq!(ships.all_names(), vec!["aegis Gladius".to_string(), "RSI Galaxy".to_string()]);
    }

    #[test]
    fn the_slots_of_the_game_data_come_first_and_erkul_fills_only_what_they_lack() {
        let ships = |text: &str| -> Vec<(String, Map)> {
            match jsonio::loads(text) {
                Ok(Value::Object(root)) => {
                    root.into_iter().filter_map(|(k, v)| v.as_object().cloned().map(|m| (k, m))).collect()
                }
                _ => panic!("ships"),
            }
        };
        let game = ErkulShips::from_parts(
            "game".into(),
            ships(
                r#"{"anvlarrow": {"name": "Anvil Arrow", "slots": [
                    {"pfad": "hardpoint_power_plant", "art": "PowerPlant", "groesse": null, "werk": {"ref": "pp", "name": "PP"}},
                    {"pfad": "hardpoint_weapon_left/hardpoint_class_2", "art": "WeaponGun", "groesse": 3,
                     "passt": {"typen": [["WeaponGun", []]], "min": 3, "max": 3, "porttags": [], "verlangt": []}}]}}"#,
            ),
            vec![("anvilaerospace".into(), "anvl".into())],
        );
        let erkul = ErkulShips::from_parts(
            "erkul".into(),
            ships(
                r#"{"anvlarrow": {"name": "Anvil Arrow", "slots": [
                    {"pfad": "HARDPOINT_POWER_PLANT", "art": "PowerPlant", "groesse": 1,
                     "passt": {"typen": [["PowerPlant", []]], "min": 1, "max": 1, "porttags": [], "verlangt": []}},
                    {"pfad": "hardpoint_weapon_left/hardpoint_class_2", "art": "WeaponGun", "groesse": 2,
                     "passt": {"typen": [["WeaponGun", []]], "min": 2, "max": 2, "porttags": [], "verlangt": []}},
                    {"pfad": "hardpoint_only_erkul", "art": "Cooler", "groesse": 1}]},
                   "aegsgladius": {"name": "Aegis Gladius", "slots": [{"pfad": "hardpoint_cooler", "art": "Cooler", "groesse": 1}]}}"#,
            ),
            vec![("aegisdynamics".into(), "aegs".into())],
        );
        let merged = ErkulShips::merged(game, erkul);
        assert_eq!(merged.game_version(), "game");
        let id = |name, short| ShipId { name, maker: "", short, maker_short: "" };
        let arrow = merged.entry(id("Arrow", "ANVL_Arrow")).expect("the game data's Arrow");
        let slots = match get(arrow, "slots") {
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_object).cloned().collect::<Vec<_>>(),
            _ => panic!("slots"),
        };
        assert_eq!(slots.len(), 2, "a slot erkul alone has does not come in: the game data hold");
        // The top port without kind and size takes erkul's of the same path (case does not matter).
        assert_eq!(get(&slots[0], "groesse"), Some(&Value::int(1)));
        assert!(get(&slots[0], "passt").is_some());
        // What the game data say stays theirs.
        assert_eq!(get(&slots[1], "groesse"), Some(&Value::int(3)));
        // A ship only erkul knows comes from erkul, and erkul's makers come along.
        assert!(merged.knows(id("Gladius", "AEGS_Gladius")));
        assert!(merged.knows(ShipId { name: "Gladius", maker: "Aegis Dynamics", short: "", maker_short: "" }));
        // Only the ship the game data lack counts as erkul's fallback, whatever was filled into the other.
        assert!(merged.from_fallback(id("Gladius", "AEGS_Gladius")));
        assert!(!merged.from_fallback(id("Arrow", "ANVL_Arrow")));
        assert!(!merged.from_fallback(id("Nobody", "")), "an unknown ship has no slots at all");
        assert!(merged.has_game_data());
        // Counter-check: without game data it is erkul alone, every ship of it a fallback.
        let erkul_only = ErkulShips::merged(
            ErkulShips::default(),
            ErkulShips::from_parts("e".into(), ships(r#"{"x": {"slots": []}}"#), vec![]),
        );
        assert_eq!(erkul_only.game_version(), "e");
        assert!(erkul_only.from_fallback(id("", "x")));
        assert!(!erkul_only.has_game_data());
    }

    #[test]
    fn the_pledge_name_that_is_the_start_of_a_uex_name_finds_it_where_it_is_the_only_one() {
        let named = |names: &[&str]| UexShips {
            ships: names.iter().map(|n| UexShip { name: n.to_string(), addon: false, concept: false }).collect(),
            names: ShipNames(names.iter().map(|n| n.to_string()).collect()),
        };
        let ships = named(&[
            "Anvil C8 Pisces",
            "Anvil C8R Pisces Rescue",
            "Anvil C8X Pisces Expedition",
            "Drake Cutlass Black",
            "Drake Cutlass Red",
            "Aegis Gladius",
            "Aegis Gladius Valiant",
        ]);
        // `name_of` does not find it (no name ends with it), the words of the pledge are the middle of one name.
        assert_eq!(ships.name_of("C8R Pisces"), None);
        assert_eq!(ships.name_continuing("C8R Pisces"), Some("Anvil C8R Pisces Rescue"));
        // Counter-check: the name of two ships, a part of a word and a name without a hit find none.
        assert_eq!(ships.name_continuing("Cutlass"), None);
        assert_eq!(ships.name_continuing("Pisces"), None);
        assert_eq!(ships.name_continuing("Pisc"), None, "a part of a word is no word");
        assert_eq!(ships.name_continuing("C8"), Some("Anvil C8 Pisces"), "C8 is a word of one name only, not of C8R");
        assert_eq!(ships.name_continuing("Carrack"), None);
        assert_eq!(ships.name_continuing(""), None);
    }

    #[test]
    fn a_ship_that_uex_lists_twice_under_one_name_is_offered_once() {
        let named = |names: &[&str]| UexShips {
            ships: names.iter().map(|n| UexShip { name: n.to_string(), addon: false, concept: false }).collect(),
            names: ShipNames(names.iter().map(|n| n.to_string()).collect()),
        };
        let ships = named(&["Aegis Sabre Raven EX", "Aegis Sabre", "aegis sabre raven ex ", "Aegis Sabre Raven EX"]);
        // The list as UEX gives it keeps every entry: the comparison with Python reads it like that.
        assert_eq!(ships.all_names().len(), 4);
        assert_eq!(ships.choice_names(), vec!["Aegis Sabre".to_string(), "Aegis Sabre Raven EX".to_string()]);
        // Names that only start alike stay apart.
        let ships = named(&["Aegis Sabre", "Aegis Sabre Comet", "Aegis Sabre Firebird"]);
        assert_eq!(ships.choice_names().len(), 3);
    }
}
