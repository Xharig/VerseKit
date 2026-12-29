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

//! What a player reads about a game patch: sections of cards, worked out from two kept stands (`stands`). Every
//! count of the page is taken here and nowhere else. The texts are those of the language in use when built.
//!
//! An entry is new when the version before held no record of it and no record carried its name. Where the older
//! stand lists no records ([`AREA_IDS`]), a name known to it counts as having been there.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::change_names::{self, Names};
use crate::language::{Arg, Lang, current, pa_field, t, tf};
use crate::new_contracts;
use crate::patch_changes::{self, Change, Fate};
use crate::stands::{Entry, Leaf, Stand};

/// The area of a stand that lists the records of items and ships (identifiers without dashes).
pub const AREA_IDS: &str = "kennungen";

/// Blue for the better, yellow for the worse, nothing where there is no judgement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Better,
    Worse,
}

/// One line of a card: a label, the value before (struck out by the arrow), the value now and the difference.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub label: String,
    /// A second, smaller line under the label.
    pub note: String,
    pub old: String,
    pub new: String,
    pub delta: String,
    pub tone: Tone,
    /// A long value that wraps beside its label.
    pub wrap: bool,
}

/// One card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    /// The size in front of the title (`S1`), empty without one.
    pub badge: String,
    pub title: String,
    /// The title is the name of one thing (and so a link).
    pub named: bool,
    /// Beside the title, at the right edge.
    pub aside: String,
    pub sub: String,
    pub lines: Vec<Line>,
    /// What the search looks through besides what is shown.
    pub hidden: String,
    /// How many lines stand open before the button for the rest; 0 for all.
    pub shown_lines: usize,
}

/// A change that hits many things alike.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Common {
    /// „65 Schilde“.
    pub head: String,
    pub stat: String,
    pub value: String,
    pub tone: Tone,
    pub names: Vec<String>,
}

/// A list of names under a word („Neu (12)“).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameList {
    pub label: String,
    pub names: Vec<String>,
    /// How many are written out before „und n weitere“.
    pub shown: usize,
}

/// Cards under one heading.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Part {
    pub title: String,
    pub counts: String,
    pub common: Vec<Common>,
    pub names: Vec<NameList>,
    pub cards: Vec<Card>,
    /// How many cards stand open before the button for the rest.
    pub shown: usize,
    /// `shown` counts to the card; else the rows are filled up.
    pub exact: bool,
    /// The part (with those without a title that follow) stands closed under its heading.
    pub folded: bool,
    /// The words of the button that opens the rest.
    pub more: String,
}

/// The sections of the page in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SectionId {
    Items,
    Missions,
    Ships,
    Blueprints,
    Crafting,
    Wikelo,
    Reputation,
}

impl SectionId {
    pub const ALL: [SectionId; 7] = [
        SectionId::Items,
        SectionId::Missions,
        SectionId::Ships,
        SectionId::Blueprints,
        SectionId::Crafting,
        SectionId::Wikelo,
        SectionId::Reputation,
    ];

    pub fn title_key(self) -> &'static str {
        match self {
            SectionId::Items => "s_cv_gegenstaende",
            SectionId::Missions => "s_cv_auftraege",
            SectionId::Ships => "s_cv_schiffe",
            SectionId::Blueprints => "s_cv_bauplaene",
            SectionId::Crafting => "s_cv_herstellung",
            SectionId::Wikelo => "s_cv_wikelo",
            SectionId::Reputation => "s_cv_ruf",
        }
    }

    /// The sections the overview shows.
    pub fn in_overview(self) -> bool {
        matches!(self, SectionId::Items | SectionId::Missions | SectionId::Ships)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub id: SectionId,
    pub title: String,
    pub counts: String,
    /// The number on the button of the section.
    pub total: usize,
    pub parts: Vec<Part>,
}

/// The whole comparison as the page shows it; a section without anything is left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub sections: Vec<Section>,
}

impl View {
    pub fn section(&self, id: SectionId) -> Option<&Section> {
        self.sections.iter().find(|s| s.id == id)
    }
}

// ------------------------------------------------------------------ Words and numbers

fn tr(key: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<(&str, Arg)> = args.iter().map(|(k, v)| (*k, Arg::from(*v))).collect();
    tf(key, &args)
}

fn counted(key: &str, n: usize) -> String {
    tr(key, &[("n", &n.to_string())])
}

/// A number with the separators of the language: whole where it is whole or large, else with two places.
pub fn num(v: f64) -> String {
    let (thousands, point) = match current() {
        Lang::De => ('.', ','),
        Lang::En => (',', '.'),
    };
    let text = if (v - v.round()).abs() > 1e-9 && v.abs() < 1000.0 {
        let text = format!("{v:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        format!("{v:.0}")
    };
    let (sign, text) = match text.strip_prefix('-') {
        Some(rest) => ("−", rest),
        None => ("", text.as_str()),
    };
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let mut out = sign.to_string();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(thousands);
        }
        out.push(c);
    }
    if !part.is_empty() {
        out.push(point);
        out.push_str(part);
    }
    out
}

fn signed(d: f64) -> String {
    format!("{}{}", if d > 0.0 { "+" } else { "−" }, num(d.abs()))
}

fn span(lo: f64, hi: f64) -> String {
    if lo == hi { num(lo) } else { format!("{}–{}", num(lo), num(hi)) }
}

fn number(leaf: Option<&Leaf>) -> Option<f64> {
    match leaf? {
        Leaf::Int(n) => Some(*n as f64),
        Leaf::Num(bits) => Some(f64::from_bits(*bits)),
        _ => None,
    }
}

fn text<'a>(entry: Option<&'a Entry>, path: &str) -> Option<&'a str> {
    match entry?.get(path)? {
        Leaf::Text(s) if !s.is_empty() => Some(s),
        _ => None,
    }
}

/// A game text without tags, markers and mission placeholders.
pub fn clean(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("<EM") {
            // An emphasised part goes with its words: it holds marks for other programs.
            if let Some(end) = rest.find("</EM") {
                rest = rest[end..].split_once('>').map_or("", |(_, after)| after);
                continue;
            }
        }
        if let Some(inner) = rest.strip_prefix("~mission(")
            && let Some((name, after)) = inner.split_once(')')
        {
            out.push_str(&placeholder(name));
            rest = after;
            continue;
        }
        if c == '<'
            && let Some((_, after)) = rest.split_once('>')
        {
            rest = after;
            continue;
        }
        if c == '['
            && let Some((inside, after)) = rest[1..].split_once(']')
        {
            let word = inside.split(['|', ':', ' ']).next().unwrap_or_default();
            if ["TARGET", "SHIP", "LOCATION", "ITEM", "NAME"].iter().any(|w| word.starts_with(w)) {
                out.push_str(&placeholder(word));
                rest = after;
                continue;
            }
            // The addition of the rank thresholds, as VerseKit writes it behind a rank name.
            let rank = crate::injection::ranks::strip_suffix(&format!(" [{inside}]")).is_empty();
            if inside == "PH" || inside == "BP" || rank {
                rest = after;
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    let words = out.split_whitespace().collect::<Vec<_>>().join(" ");
    words.trim_matches(|c| c == ' ' || c == ':' || c == '-').to_string()
}

fn placeholder(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    t(if has(&["ship"]) {
        "s_cv_ph_schiff"
    } else if has(&["location", "destination", "address"]) {
        "s_cv_ph_ort"
    } else if has(&["item", "cargo", "resource", "commodity"]) {
        "s_cv_ph_ware"
    } else {
        "s_cv_ph_name"
    })
}

/// A name that is no name for a player: a key, a placeholder or a test entry of the game files.
fn junk(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    let test = low
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| matches!(w, "test" | "weak" | "dummy" | "template" | "placeholder"));
    let tagged = name
        .strip_prefix('\'')
        .and_then(|r| r.split_once("' "))
        .is_some_and(|(tag, _)| !tag.is_empty() && tag.chars().all(|c| c.is_ascii_uppercase()));
    low.starts_with("item_")
        || low.starts_with("wip_")
        || name.contains("PLACEHOLDER")
        || name.contains("UNINITIALIZED")
        || name.contains("<=")
        || name.trim_matches(|c| "… .-:".contains(c)).is_empty()
        || test
        || tagged
}

/// The first names and how many more.
pub fn short(names: &[String], n: usize) -> String {
    let head = names.iter().take(n).cloned().collect::<Vec<_>>().join(", ");
    if names.len() > n {
        tr("s_cv_und_weitere", &[("liste", &head), ("n", &(names.len() - n).to_string())])
    } else {
        head
    }
}

// ------------------------------------------------------------------ The values

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Plain,
    /// A share of one, shown in percent with the difference in points.
    Share,
    /// The difference as an amount, never in percent.
    Delta,
}

/// A value the page knows: its field, the key of its word, its unit, whether more is better, how it is told.
struct Stat(&'static str, &'static str, &'static str, Option<bool>, Style);

const UP: Option<bool> = Some(true);
const DOWN: Option<bool> = Some(false);

/// In the order of the lines of a card.
const STATS: [Stat; 41] = [
    Stat("dps", "s_cv_w_dps", "", UP, Style::Plain),
    Stat("alpha", "s_cv_w_alpha", "", UP, Style::Plain),
    Stat("tempo", "s_cv_w_tempo", "/min", UP, Style::Plain),
    Stat("reichweite", "s_cv_w_reichweite", "m", UP, Style::Plain),
    Stat("geschwindigkeit", "s_cv_w_geschwindigkeit", "m/s", UP, Style::Plain),
    Stat("hp", "s_cv_w_hp", "HP", UP, Style::Plain),
    Stat("schaden", "s_cv_w_schaden", "", UP, Style::Plain),
    Stat("schild_hp", "s_cv_w_schild_hp", "", UP, Style::Plain),
    Stat("regeneration", "s_cv_w_regeneration", "", UP, Style::Plain),
    Stat("verzoegerung_treffer", "s_cv_w_pause_treffer", "s", DOWN, Style::Plain),
    Stat("verzoegerung_ausfall", "s_cv_w_pause_ausfall", "s", DOWN, Style::Plain),
    Stat("widerstand_physisch", "s_cv_w_wid_physisch", "", UP, Style::Share),
    Stat("widerstand_energie", "s_cv_w_wid_energie", "", UP, Style::Share),
    Stat("widerstand_distortion", "s_cv_w_wid_distortion", "", UP, Style::Share),
    Stat("absorption_physisch", "s_cv_w_abs_physisch", "", UP, Style::Share),
    Stat("absorption_energie", "s_cv_w_abs_energie", "", UP, Style::Share),
    Stat("absorption_distortion", "s_cv_w_abs_distortion", "", UP, Style::Share),
    Stat("temperatur_min", "s_cv_w_kaelte", "°C", DOWN, Style::Delta),
    Stat("temperatur_max", "s_cv_w_hitze", "°C", UP, Style::Delta),
    Stat("strahlung", "s_cv_w_strahlung", "", UP, Style::Plain),
    Stat("fracht", "s_cv_w_fracht", "SCU", UP, Style::Plain),
    Stat("em", "s_cv_w_em", "", DOWN, Style::Plain),
    Stat("ir", "s_cv_w_ir", "", DOWN, Style::Plain),
    Stat("strom", "s_cv_w_strom", "", DOWN, Style::Plain),
    Stat("ruf", "s_cv_w_ruf", "", UP, Style::Plain),
    Stat("masse", "s_cv_w_masse", "kg", None, Style::Plain),
    Stat("precomputed.flight.scm", "s_cv_w_scm", "m/s", UP, Style::Plain),
    Stat("precomputed.flight.max", "s_cv_w_max", "m/s", UP, Style::Plain),
    Stat("precomputed.flight.boostForward", "s_cv_w_boost_vor", "m/s", UP, Style::Plain),
    Stat("precomputed.flight.boostBackward", "s_cv_w_boost_zurueck", "m/s", UP, Style::Plain),
    Stat("precomputed.flight.pitch", "s_cv_w_nicken", "°/s", UP, Style::Plain),
    Stat("precomputed.flight.yaw", "s_cv_w_gieren", "°/s", UP, Style::Plain),
    Stat("precomputed.flight.roll", "s_cv_w_rollen", "°/s", UP, Style::Plain),
    Stat("precomputed.flight.boostedPitch", "s_cv_w_nicken_boost", "°/s", UP, Style::Plain),
    Stat("precomputed.flight.boostedYaw", "s_cv_w_gieren_boost", "°/s", UP, Style::Plain),
    Stat("precomputed.flight.boostedRoll", "s_cv_w_rollen_boost", "°/s", UP, Style::Plain),
    Stat("precomputed.thrust.main", "s_cv_w_schub", "", UP, Style::Plain),
    Stat("precomputed.thrust.retro", "s_cv_w_bremsschub", "", UP, Style::Plain),
    Stat("precomputed.thrust.maneuver", "s_cv_w_manoever", "", UP, Style::Plain),
    Stat("kuehlleistung", "s_cv_w_kuehlleistung", "", UP, Style::Plain),
    Stat("leistung", "s_cv_w_leistung", "", UP, Style::Plain),
];

fn stat(field: &str) -> Option<(usize, &'static Stat)> {
    STATS.iter().enumerate().find(|(_, s)| s.0 == field)
}

fn with_unit(v: f64, s: &Stat) -> String {
    if s.4 == Style::Share {
        format!("{} %", num(v * 100.0))
    } else if s.2.is_empty() {
        num(v)
    } else {
        format!("{} {}", num(v), s.2)
    }
}

fn better(up: Option<bool>, old: f64, new: f64) -> Tone {
    match up {
        None => Tone::Neutral,
        Some(up) if (new > old) == up => Tone::Better,
        Some(_) => Tone::Worse,
    }
}

/// The line of a changed value. No percentage from a start of 0 or 1.
fn change_line(s: &Stat, old: f64, new: f64) -> Line {
    let delta = match s.4 {
        Style::Share => tr("s_cv_punkte", &[("n", &signed((new - old) * 100.0))]),
        Style::Delta => with_sign_unit(new - old, s),
        Style::Plain if old == 0.0 || old == 1.0 => with_sign_unit(new - old, s),
        Style::Plain => {
            let share = (new - old) / old.abs() * 100.0;
            let shown = if share.abs() >= 1.0 { share.round() } else { share };
            format!("{}{} %", if share >= 0.0 { "+" } else { "−" }, num(shown.abs()))
        }
    };
    Line {
        label: t(s.1),
        old: with_unit(old, s),
        new: with_unit(new, s),
        delta,
        tone: better(s.3, old, new),
        ..Line::default()
    }
}

fn with_sign_unit(d: f64, s: &Stat) -> String {
    if s.2.is_empty() { signed(d) } else { format!("{} {}", signed(d), s.2) }
}

// ------------------------------------------------------------------ The stands

type Table<'a> = BTreeMap<String, &'a Entry>;

/// An area of a stand with its keys in lower case.
fn table<'a>(stand: &'a Stand, area: &str) -> Table<'a> {
    stand
        .areas
        .get(area)
        .map(|a| a.entries.iter().map(|(k, v)| (k.to_ascii_lowercase(), v)).collect())
        .unwrap_or_default()
}

fn key_of(raw: &str) -> String {
    raw.split(',').next().unwrap_or_default().trim().trim_start_matches('@').to_ascii_lowercase()
}

struct Ctx<'a> {
    old: &'a Stand,
    new: &'a Stand,
    names: &'a Names,
}

impl Ctx<'_> {
    /// The readable name of a text key; `None` where the texts do not know it or it is no name.
    fn named(&self, key: &str) -> Option<String> {
        let name = clean(self.names.resolve(key)?);
        (!junk(&name)).then_some(name)
    }

    /// The name of a text key or of a name already readable; empty where neither is one.
    fn any_name(&self, raw: &str) -> String {
        if let Some(found) = self.names.resolve(raw) {
            return clean(found);
        }
        let raw = clean(raw);
        if raw.starts_with('@') || change_names::is_raw("a.b", &raw) { String::new() } else { raw }
    }
}

// ------------------------------------------------------------------ Items

const ARTS: [(&str, &str, &str); 6] = [
    ("schild", "s_cv_schilde", "s_cv_n_schilde"),
    ("schiffswaffe", "s_cv_schiffswaffen", "s_cv_n_schiffswaffen"),
    ("rakete", "s_cv_raketen", "s_cv_n_raketen"),
    ("handwaffe", "s_cv_handwaffen", "s_cv_n_handwaffen"),
    ("ruestung", "s_cv_ruestungen", "s_cv_n_ruestungen"),
    ("", "s_cv_sonstiges", "s_cv_n_sonstiges"),
];

fn art_at(entry: &Entry) -> usize {
    let art = text(Some(entry), "art").unwrap_or_default();
    ARTS.iter().position(|a| a.0 == art).unwrap_or(ARTS.len() - 1)
}

/// The changes of one thing: (order of the value, old, new).
type Changes = Vec<(usize, f64, f64)>;

#[derive(Default)]
struct Art {
    /// (name, size) → changed values.
    changed: BTreeMap<(String, Option<i64>), Changes>,
    /// Name → values it has now and had none of before.
    first: BTreeMap<String, Vec<(usize, f64)>>,
    new: BTreeSet<String>,
    gone: BTreeSet<String>,
}

fn size_of(item: Option<&Entry>, key: &str) -> Option<i64> {
    if let Some(size) = number(item.and_then(|e| e.get("size"))) {
        return Some(size as i64);
    }
    // „…_S02_…“ in the key of the name.
    key.to_ascii_uppercase().split('_').find_map(|part| {
        let digits = part.strip_prefix('S')?;
        (!digits.is_empty() && digits.len() <= 2).then(|| digits.parse().ok()).flatten()
    })
}

fn gather_items(cx: &Ctx) -> Vec<Art> {
    let (old_items, new_items) = (table(cx.old, "werte.items"), table(cx.new, "werte.items"));
    let (old, new) = (table(cx.old, "katalog.werte"), table(cx.new, "katalog.werte"));
    let (old_ids, new_ids) = (table(cx.old, AREA_IDS), table(cx.new, AREA_IDS));
    let name_key = |e: &Entry| key_of(text(Some(e), "name").unwrap_or_default());
    let name_of = |key: &str, e: &Entry| {
        let found = cx.any_name(&name_key(e));
        if found.is_empty() {
            let item = new_items.get(key).or_else(|| old_items.get(key)).copied();
            clean(text(item, "name").unwrap_or_default())
        } else {
            found
        }
    };
    let valued: HashSet<String> = old.iter().map(|(k, e)| name_of(k, e)).collect();
    let mut old_names = valued.clone();
    old_names.extend(old_items.values().map(|e| clean(text(Some(e), "name").unwrap_or_default())));
    let now_names: HashSet<String> = new.iter().map(|(k, e)| name_of(k, e)).collect();
    let old_texts: HashSet<String> =
        ["texte.en", "texte.de"].iter().flat_map(|a| table(cx.old, a).into_keys()).map(|k| key_of(&k)).collect();
    let plain = |id: &str| id.replace('-', "");

    let mut arts: Vec<Art> = ARTS.iter().map(|_| Art::default()).collect();
    for (key, now) in &new {
        let name = name_of(key, now);
        if junk(&name) {
            continue;
        }
        let at = art_at(now);
        let Some(before) = old.get(key) else {
            // Without a list of records the older stand is asked for the name.
            let had = if old_ids.is_empty() {
                old_names.contains(&name) || old_texts.contains(&name_key(now))
            } else {
                old_ids.contains_key(&plain(key))
            };
            if had {
                if !valued.contains(&name) {
                    let mut values: Vec<(usize, f64)> = now
                        .iter()
                        .filter_map(|(path, leaf)| {
                            let (order, _) = stat(path.strip_prefix("w.")?)?;
                            let v = number(Some(leaf)).filter(|v| *v != 0.0)?;
                            Some((order, v))
                        })
                        .collect();
                    values.sort_by_key(|v| v.0);
                    if !values.is_empty() {
                        arts[at].first.entry(name).or_insert(values);
                    }
                }
            } else if !old_names.contains(&name) {
                arts[at].new.insert(name);
            }
            continue;
        };
        let mut changes: Changes = now
            .iter()
            .filter_map(|(path, leaf)| {
                let (order, _) = stat(path.strip_prefix("w.")?)?;
                let (o, n) = (number(before.get(path))?, number(Some(leaf))?);
                ((o - n).abs() > 1e-6).then_some((order, o, n))
            })
            .collect();
        if changes.is_empty() {
            continue;
        }
        changes.sort_by_key(|c| c.0);
        let size = if ARTS[at].0 == "ruestung" {
            None
        } else {
            size_of(new_items.get(key).or_else(|| old_items.get(key)).copied(), &name_key(now))
        };
        arts[at].changed.entry((name, size)).or_insert(changes);
    }
    for (key, before) in &old {
        if new.contains_key(key) || (!new_ids.is_empty() && new_ids.contains_key(&plain(key))) {
            continue;
        }
        let name = name_of(key, before);
        if !junk(&name) && !now_names.contains(&name) {
            arts[art_at(before)].gone.insert(name);
        }
    }
    arts
}

/// A shared change: value, kind of difference, rounded old and new.
type SharedKey = (usize, u8, i64, i64);
/// Things by name and size.
type Things = BTreeSet<(String, Option<i64>)>;
/// Changes as bits, to group what changed alike.
type SameChange = Vec<(usize, u64, u64)>;
/// Values as bits, and as numbers.
type SameValues = Vec<(usize, u64)>;
type Values = Vec<(usize, f64)>;
type ShipChanges = Vec<(usize, f64, f64)>;

/// The changes that hit at least four things alike, the widest first.
fn common_of(art: &Art, word: &str) -> Vec<Common> {
    // (value, kind of difference, rounded old, rounded new) → the things.
    let mut groups: BTreeMap<SharedKey, Things> = BTreeMap::new();
    let milli = |v: f64| (v * 1000.0).round() as i64;
    for (key, changes) in &art.changed {
        for &(order, o, n) in changes {
            let sig = match STATS[order].4 {
                Style::Share => (order, 0, milli(o), milli(n)),
                Style::Delta => (order, 1, 0, milli(n - o)),
                Style::Plain if o == 0.0 || o == 1.0 => (order, 1, 0, milli(n - o)),
                Style::Plain => (order, 2, 0, ((n - o) / o.abs() * 100.0).round() as i64),
            };
            groups.entry(sig).or_default().insert(key.clone());
        }
    }
    let mut groups: Vec<_> = groups.into_iter().filter(|(_, keys)| keys.len() >= 4).collect();
    groups.sort_by(|a, b| {
        let name = |order: usize| STATS[order].0;
        b.1.len().cmp(&a.1.len()).then_with(|| name(a.0.0).cmp(name(b.0.0))).then(a.0.cmp(&b.0))
    });
    groups
        .into_iter()
        .take(8)
        .map(|((order, kind, a, b), keys)| {
            let s = &STATS[order];
            let (a, b) = (a as f64 / 1000.0, b as f64);
            let (value, up) = match kind {
                0 => (format!("{} % → {} %", num(a * 100.0), num(b / 10.0)), b / 1000.0 > a),
                1 => (with_sign_unit(b / 1000.0, s), b > 0.0),
                _ => (format!("{} %", signed(b)), b > 0.0),
            };
            let tone = match s.3 {
                None => Tone::Neutral,
                Some(more) if up == more => Tone::Better,
                Some(_) => Tone::Worse,
            };
            // Things of one name and two sizes are told apart.
            let names = keys
                .iter()
                .map(|(name, size)| match size {
                    Some(size) if keys.iter().filter(|k| k.0 == *name).count() > 1 => format!("{name} S{size}"),
                    _ => name.clone(),
                })
                .collect();
            Common { head: tr(word, &[("n", &keys.len().to_string())]), stat: t(s.1), value, tone, names }
        })
        .collect()
}

/// „Jetzt mit Kälte-, Hitze- und Strahlenschutz“.
fn came_in(values: &[(usize, f64)]) -> String {
    let fields: Vec<&str> = values.iter().map(|(order, _)| STATS[*order].0).collect();
    let guards: Vec<String> =
        [("temperatur_min", "s_cv_kaelte"), ("temperatur_max", "s_cv_hitze"), ("strahlung", "s_cv_strahlen")]
            .iter()
            .filter(|(field, _)| fields.contains(field))
            .map(|(_, key)| t(key))
            .collect();
    let and = t("s_cv_und");
    let join = |parts: &[String], glue: &str| match parts {
        [head @ .., last] if !head.is_empty() => format!("{} {and} {last}", head.join(glue)),
        _ => parts.join(glue),
    };
    let mut parts = Vec::new();
    if !guards.is_empty() {
        let list = join(&guards.iter().map(|g| tr("s_cv_wortteil", &[("w", g)])).collect::<Vec<_>>(), ", ");
        parts.push(tr("s_cv_schutz", &[("liste", list.trim_end_matches('-'))]));
    }
    if fields.iter().any(|f| f.starts_with("widerstand")) {
        parts.push(t("s_cv_widerstaenden"));
    }
    parts.extend(
        values
            .iter()
            .map(|(order, _)| &STATS[*order])
            .filter(|s| !["temperatur", "strahlung", "widerstand"].iter().any(|p| s.0.starts_with(p)))
            .map(|s| t(s.1)),
    );
    tr("s_cv_jetzt_mit", &[("liste", &join(&parts, ", "))])
}

fn named_list(key: &str, names: impl IntoIterator<Item = String>, shown: usize) -> Option<NameList> {
    let names: Vec<String> = names.into_iter().collect();
    (!names.is_empty()).then(|| NameList { label: counted(key, names.len()), names, shown })
}

fn change_lines(changes: &[(usize, f64, f64)]) -> Vec<Line> {
    changes.iter().map(|&(order, o, n)| change_line(&STATS[order], o, n)).collect()
}

/// Cards for armor: parts with the same change share one.
fn armour_cards(art: &Art) -> Vec<Card> {
    let mut groups: BTreeMap<SameChange, (Changes, Vec<String>)> = BTreeMap::new();
    for ((name, _), changes) in &art.changed {
        let sig = changes.iter().map(|c| (c.0, c.1.to_bits(), c.2.to_bits())).collect();
        groups.entry(sig).or_insert_with(|| (changes.clone(), Vec::new())).1.push(name.clone());
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.1.cmp(&b.1)));
    groups
        .into_iter()
        .map(|(changes, names)| {
            let one = names.len() == 1;
            Card {
                title: if one { names[0].clone() } else { counted("s_cv_ruestungsteile", names.len()) },
                named: one,
                sub: if one { String::new() } else { short(&names, 3) },
                lines: change_lines(&changes),
                hidden: names.join(" "),
                ..Card::default()
            }
        })
        .collect()
}

/// The cards of the things that have values for the first time: one for each set of equal values.
fn first_cards(art: &Art, armour: bool) -> (Vec<NameList>, Vec<Card>) {
    let mut groups: BTreeMap<SameValues, (Values, Vec<String>)> = BTreeMap::new();
    for (name, values) in &art.first {
        let sig = values.iter().map(|v| (v.0, v.1.to_bits())).collect();
        groups.entry(sig).or_insert_with(|| (values.clone(), Vec::new())).1.push(name.clone());
    }
    let mut labels: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (values, names) in groups.values() {
        labels.entry(came_in(values)).or_default().extend(names.iter().cloned());
    }
    let mut labels: Vec<_> = labels.into_iter().collect();
    labels.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    let lists = labels
        .into_iter()
        .map(|(label, mut names)| {
            names.sort();
            NameList { label: tr("s_cv_wort_zahl", &[("w", &label), ("n", &names.len().to_string())]), names, shown: 6 }
        })
        .collect();
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.1.cmp(&b.1)));
    let cards = groups
        .into_iter()
        .map(|(values, names)| {
            let one = names.len() == 1;
            let word = if armour { "s_cv_ruestungsteile" } else { "s_cv_n_gegenstaende" };
            let came = came_in(&values);
            Card {
                title: if one { names[0].clone() } else { counted(word, names.len()) },
                named: one,
                sub: if one { came } else { format!("{came}: {}", short(&names, 3)) },
                lines: values
                    .iter()
                    .map(|&(order, v)| Line {
                        label: t(STATS[order].1),
                        new: with_unit(v, &STATS[order]),
                        ..Line::default()
                    })
                    .collect(),
                hidden: names.join(" "),
                ..Card::default()
            }
        })
        .collect();
    (lists, cards)
}

fn head_counts(parts: &[(&str, usize)]) -> String {
    parts.iter().filter(|p| p.1 > 0).map(|p| counted(p.0, p.1)).collect::<Vec<_>>().join(", ")
}

fn items_section(cx: &Ctx) -> Section {
    let mut parts = Vec::new();
    let (mut changed_all, mut new_all, mut gone_all) = (0, 0, 0);
    for (art, (id, title, word)) in gather_items(cx).iter().zip(ARTS) {
        let changed = art.changed.len() + art.first.len();
        if changed == 0 && art.new.is_empty() && art.gone.is_empty() {
            continue;
        }
        changed_all += changed;
        new_all += art.new.len();
        gone_all += art.gone.len();
        let armour = id == "ruestung";
        let cards: Vec<Card> = if armour {
            armour_cards(art)
        } else {
            art.changed
                .iter()
                .collect::<Vec<_>>()
                .into_iter()
                .fold(BTreeMap::new(), |mut sorted, ((name, size), changes)| {
                    sorted.insert((size.unwrap_or(99), name.clone()), (*size, changes));
                    sorted
                })
                .into_iter()
                .map(|((_, name), (size, changes))| Card {
                    badge: size.map_or_else(String::new, |s| format!("S{s}")),
                    title: name,
                    named: true,
                    lines: change_lines(changes),
                    ..Card::default()
                })
                .collect()
        };
        let counts = head_counts(&[
            ("s_cv_geaendert_n", changed),
            ("s_cv_neu_n", art.new.len()),
            ("s_cv_entfallen_n", art.gone.len()),
        ]);
        let mut names: Vec<NameList> = Vec::new();
        names.extend(named_list("s_cv_neu_liste", art.new.iter().cloned(), 8));
        names.extend(named_list("s_cv_entfaellt_liste", art.gone.iter().cloned(), 8));
        let (lists, first) = first_cards(art, armour);
        let folded = !matches!(id, "schild" | "schiffswaffe" | "ruestung");
        let more = if armour { "s_cv_mehr_gruppen" } else { "s_cv_mehr_gegenstaende" };
        // Under the heading: the shared changes, what has values for the first time, what is new or gone, the cards.
        let head = Part { title: t(title), counts, common: common_of(art, word), folded, ..Part::default() };
        let rest = Part { names, cards, shown: 4, more: more.to_string(), ..Part::default() };
        if first.is_empty() {
            parts.push(Part { names: rest.names, cards: rest.cards, shown: 4, more: rest.more, ..head });
        } else {
            let more = "s_cv_mehr_gruppen".to_string();
            parts.push(Part { names: lists, cards: first, shown: 4, more, ..head });
            parts.push(rest);
        }
    }
    Section {
        id: SectionId::Items,
        title: t(SectionId::Items.title_key()),
        counts: head_counts(&[
            ("s_cv_geaendert_n", changed_all),
            ("s_cv_neu_n", new_all),
            ("s_cv_entfallen_n", gone_all),
        ]),
        total: changed_all + new_all + gone_all,
        parts,
    }
}

// ------------------------------------------------------------------ Missions

struct Contracts<'a> {
    list: Table<'a>,
    facts: Table<'a>,
}

impl<'a> Contracts<'a> {
    fn of(stand: &'a Stand) -> Self {
        Contracts { list: table(stand, "katalog.missionen"), facts: table(stand, "auftragsruf.angaben") }
    }

    fn keys(&self) -> BTreeSet<&String> {
        self.list.keys().chain(self.facts.keys()).collect()
    }

    fn giver(&self, cx: &Ctx, key: &str) -> String {
        let raw = text(self.facts.get(key).copied(), "auftraggeber")
            .or_else(|| text(self.list.get(key).copied(), "fraktion"))
            .unwrap_or_default();
        let name = cx.any_name(raw);
        if name.is_empty() { t("s_cv_geber_unbekannt") } else { name }
    }

    /// The reputation needed and the name of its rank.
    fn need(&self, cx: &Ctx, key: &str) -> Option<(f64, String)> {
        [self.facts.get(key), self.list.get(key)].into_iter().flatten().find_map(|e| {
            let rank = cx.any_name(text(Some(e), "rang")?);
            (!rank.is_empty()).then(|| (number(e.get("rep")).unwrap_or(0.0), rank))
        })
    }

    fn blueprints(&self, cx: &Ctx, key: &str) -> BTreeSet<String> {
        self.list
            .get(key)
            .into_iter()
            .flat_map(|e| e.iter())
            .filter(|(path, _)| path.starts_with("bp["))
            .filter_map(|(_, leaf)| match leaf {
                Leaf::Text(name) if !name.contains("Metamaterial") => Some(cx.any_name(name)),
                _ => None,
            })
            .filter(|name| !name.is_empty())
            .collect()
    }

    fn buy_in(&self, key: &str) -> Vec<f64> {
        ["buyin", "buyin[0]", "buyin[1]"]
            .iter()
            .filter_map(|p| number(self.facts.get(key).and_then(|e| e.get(*p))))
            .collect()
    }
}

fn need_text(need: &(f64, String)) -> String {
    if need.0 > 1.0 { format!("{} ({})", num(need.0), need.1) } else { need.1.clone() }
}

#[derive(Default)]
struct Title {
    variants: usize,
    blueprints: BTreeSet<String>,
    needs: Vec<(f64, String)>,
    buy_in: Vec<f64>,
}

fn need_line(needs: &[(f64, String)]) -> String {
    match needs {
        [one] if one.0 > 1.0 => tr("s_cv_ab_ruf", &[("w", &need_text(one))]),
        [one] => tr("s_cv_ab_rang", &[("w", &one.1)]),
        _ => {
            let lo = needs.iter().map(|n| n.0).fold(f64::MAX, f64::min);
            let hi = needs.iter().map(|n| n.0).fold(f64::MIN, f64::max);
            let ranks = counted("s_cv_raenge", needs.len());
            if hi > 1.0 { tr("s_cv_ab_ruf", &[("w", &format!("{} ({ranks})", span(lo, hi)))]) } else { ranks }
        }
    }
}

/// The contracts of one side only, by client; titles of the other side are variants and left out.
fn contract_cards(
    cx: &Ctx,
    side: &Contracts,
    keys: &[&String],
    skip: &HashSet<String>,
    word: &str,
    count_contracts: bool,
) -> (Vec<Card>, usize) {
    let mut givers: BTreeMap<String, BTreeMap<String, Title>> = BTreeMap::new();
    for key in keys {
        let Some(title) = cx.named(key) else { continue };
        if skip.contains(&title) {
            continue;
        }
        let entry = givers.entry(side.giver(cx, key)).or_default().entry(title).or_default();
        entry.variants += 1;
        entry.blueprints.extend(side.blueprints(cx, key));
        entry.buy_in.extend(side.buy_in(key));
        if let Some(need) = side.need(cx, key)
            && !entry.needs.contains(&need)
        {
            entry.needs.push(need);
        }
    }
    let total = givers.values().map(BTreeMap::len).sum();
    let unknown = t("s_cv_geber_unbekannt");
    let mut givers: Vec<_> = givers.into_iter().collect();
    givers.sort_by(|a, b| {
        (a.0 == unknown).cmp(&(b.0 == unknown)).then(b.1.len().cmp(&a.1.len())).then_with(|| a.0.cmp(&b.0))
    });
    let cards = givers
        .into_iter()
        .map(|(giver, titles)| {
            let n = if count_contracts { titles.values().map(|x| x.variants).sum() } else { titles.len() };
            let sub = tr(word, &[("n", &n.to_string())]);
            let hidden = titles.keys().cloned().collect::<Vec<_>>().join(" ");
            let lines = titles
                .into_iter()
                .map(|(title, x)| {
                    let mut info = Vec::new();
                    if !x.needs.is_empty() {
                        info.push(need_line(&x.needs));
                    }
                    if !x.buy_in.is_empty() {
                        let lo = x.buy_in.iter().copied().fold(f64::MAX, f64::min);
                        let hi = x.buy_in.iter().copied().fold(f64::MIN, f64::max);
                        info.push(tr("s_cv_einsatz", &[("w", &span(lo, hi))]));
                    }
                    if x.variants > 1 {
                        info.push(counted("s_cv_varianten", x.variants));
                    }
                    match x.blueprints.len() {
                        0 => {}
                        1 => info.push(t("s_cv_bauplan_eins")),
                        n => info.push(counted("s_cv_bauplan_viele", n)),
                    }
                    Line { label: title, note: info.join(" · "), ..Line::default() }
                })
                .collect();
            Card { title: giver, sub, lines, hidden, ..Card::default() }
        })
        .collect();
    (cards, total)
}

fn missions_section(cx: &Ctx) -> Section {
    let (a, b) = (Contracts::of(cx.old), Contracts::of(cx.new));
    let (ka, kb) = (a.keys(), b.keys());
    let titles = |keys: &BTreeSet<&String>| -> HashSet<String> { keys.iter().filter_map(|k| cx.named(k)).collect() };

    // Contracts with the same title and the same change are one card.
    type Gate = Option<((u64, String), (u64, String))>;
    let mut groups: BTreeMap<(String, Vec<String>, Vec<String>, Gate), usize> = BTreeMap::new();
    for key in ka.intersection(&kb) {
        let (before, now) = (a.blueprints(cx, key), b.blueprints(cx, key));
        let plus: Vec<String> = now.difference(&before).cloned().collect();
        let minus: Vec<String> = before.difference(&now).cloned().collect();
        // A new name of the entry rank changes nothing for the player.
        let gate = match (a.need(cx, key), b.need(cx, key)) {
            (Some(was), Some(is)) if was.1 != is.1 && !(was.0 <= 1.0 && is.0 <= 1.0) => {
                Some(((was.0.to_bits(), was.1), (is.0.to_bits(), is.1)))
            }
            _ => None,
        };
        if plus.is_empty() && minus.is_empty() && gate.is_none() {
            continue;
        }
        if let Some(title) = cx.named(key) {
            *groups.entry((title, plus, minus, gate)).or_default() += 1;
        }
    }
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by(|x, y| {
        let quiet = |k: &(String, Vec<String>, Vec<String>, Gate)| k.2.is_empty() && k.3.is_none();
        quiet(&x.0).cmp(&quiet(&y.0)).then_with(|| x.0.0.cmp(&y.0.0))
    });
    let changed: Vec<Card> = groups
        .into_iter()
        .map(|((title, plus, minus, gate), n)| {
            let mut lines = Vec::new();
            if let Some(((was_rep, was_rank), (is_rep, is_rank))) = gate {
                let was = (f64::from_bits(was_rep), was_rank);
                let is = (f64::from_bits(is_rep), is_rank);
                let tone = if is.0 < was.0 { Tone::Better } else { Tone::Worse };
                lines.push(Line { label: t("s_cv_vorher_ab"), old: need_text(&was), wrap: true, ..Line::default() });
                lines.push(Line {
                    label: t("s_cv_jetzt_ab"),
                    new: need_text(&is),
                    tone,
                    wrap: true,
                    ..Line::default()
                });
            }
            for (key, names, tone) in
                [("s_cv_bauplan_neu", &plus, Tone::Better), ("s_cv_bauplan_weg", &minus, Tone::Worse)]
            {
                if !names.is_empty() {
                    lines.push(Line { label: t(key), new: short(names, 4), tone, wrap: true, ..Line::default() });
                }
            }
            let hidden = plus.iter().chain(&minus).cloned().collect::<Vec<_>>().join(" ");
            let sub = if n > 1 { counted("s_cv_varianten", n) } else { String::new() };
            Card { title, sub, lines, hidden, ..Card::default() }
        })
        .collect();

    // Where the texts tell which contracts are new, the section shows those and counts them as contracts, as every
    // other count of new contracts does; else every contract only the new tables name, counted by title.
    let proven = new_contracts::between(cx.old, cx.new);
    let only_new: Vec<&String> = match &proven {
        Some(new) => kb.iter().copied().filter(|k| new.contains(&new_contracts::key(k))).collect(),
        None => kb.difference(&ka).copied().collect(),
    };
    let only_old: Vec<&String> = ka.difference(&kb).copied().collect();
    let skip_new = if proven.is_some() { HashSet::new() } else { titles(&ka) };
    let (added, added_titles) = contract_cards(cx, &b, &only_new, &skip_new, "s_cv_neu_n", proven.is_some());
    let (gone, gone_n) = contract_cards(cx, &a, &only_old, &titles(&kb), "s_cv_entfallen_n", false);
    let added_n = proven.as_ref().map_or(added_titles, BTreeSet::len);
    let changed_n = changed.len();
    let mut parts = Vec::new();
    if changed_n > 0 {
        parts.push(Part {
            title: t("s_cv_geaendert"),
            counts: changed_n.to_string(),
            cards: changed,
            shown: 6,
            more: "s_cv_mehr_auftraege".into(),
            ..Part::default()
        });
    }
    if added_n > 0 {
        parts.push(Part {
            title: t("s_cv_neu"),
            counts: counted("s_cv_titel_nach_geber", added_titles),
            cards: added,
            shown: 3,
            more: "s_cv_mehr_geber".into(),
            ..Part::default()
        });
    }
    if gone_n > 0 {
        parts.push(Part {
            title: t("s_cv_entfallen"),
            counts: gone_n.to_string(),
            cards: gone,
            folded: true,
            ..Part::default()
        });
    }
    Section {
        id: SectionId::Missions,
        title: t(SectionId::Missions.title_key()),
        counts: head_counts(&[("s_cv_geaendert_n", changed_n), ("s_cv_neu_n", added_n), ("s_cv_entfallen_n", gone_n)]),
        total: changed_n + added_n + gone_n,
        parts,
    }
}

// ------------------------------------------------------------------ Ships

const MAKERS: [&str; 17] = [
    "Aegis Dynamics",
    "Anvil Aerospace",
    "Argo Astronautics",
    "Drake Interplanetary",
    "Origin Jumpworks",
    "Roberts Space Industries",
    "Musashi Industrial & Starflight Concern",
    "Crusader Industries",
    "Consolidated Outland",
    "Greycat Industrial",
    "Tumbril Land Systems",
    "Gatac Manufacture",
    "Kruger Intergalactic",
    "Esperia",
    "Aopoa",
    "Mirai",
    "Banu",
];
const BRANDS: [&str; 11] =
    ["Anvil ", "Aegis ", "Argo ", "Drake ", "Origin ", "RSI ", "Crusader ", "MISC ", "CNOU ", "Greycat ", "Tumbril "];

fn ship_name(entry: &Entry) -> String {
    let full = text(Some(entry), "name").unwrap_or_default();
    MAKERS.iter().find_map(|m| full.strip_prefix(m)?.strip_prefix(' ')).unwrap_or(full).to_string()
}

/// The distinct sets of changes of each ship name: records that changed alike are one. A ship's cargo belongs to
/// each set of its flight values; differing cargo values stand on their own.
fn ship_variants(
    flight: BTreeMap<String, BTreeMap<&String, ShipChanges>>,
    holds: BTreeMap<String, ShipChanges>,
) -> BTreeMap<String, BTreeMap<SameChange, ShipChanges>> {
    let bits = |changes: &[(usize, f64, f64)]| -> SameChange {
        changes.iter().map(|c| (c.0, c.1.to_bits(), c.2.to_bits())).collect()
    };
    let mut ships: BTreeMap<String, BTreeMap<SameChange, ShipChanges>> = BTreeMap::new();
    for (name, records) in flight {
        for mut changes in records.into_values() {
            changes.sort_by_key(|c| c.0);
            ships.entry(name.clone()).or_default().insert(bits(&changes), changes);
        }
    }
    for (name, mut values) in holds {
        values.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
        values.dedup();
        let variants = ships.entry(name).or_default();
        if values.len() == 1 && !variants.is_empty() {
            *variants = std::mem::take(variants)
                .into_values()
                .map(|mut changes| {
                    changes.push(values[0]);
                    changes.sort_by_key(|c| c.0);
                    (bits(&changes), changes)
                })
                .collect();
        } else {
            for value in values {
                variants.insert(bits(&[value]), vec![value]);
            }
        }
    }
    ships
}

fn ships_section(cx: &Ctx) -> Section {
    let (sa, sb) = (table(cx.old, "schiffe.schiffe"), table(cx.new, "schiffe.schiffe"));
    let (ta, tb) = (table(cx.old, "technik.schiffe"), table(cx.new, "technik.schiffe"));
    // Ship name → record → its flight values; records of one name may differ.
    let mut flight: BTreeMap<String, BTreeMap<&String, ShipChanges>> = BTreeMap::new();
    for (key, o) in &ta {
        let Some(n) = tb.get(key) else { continue };
        for (order, s) in STATS.iter().enumerate().filter(|(_, s)| s.0.starts_with("precomputed.")) {
            if let (Some(was), Some(is)) = (number(o.get(s.0)), number(n.get(s.0)))
                && was != 0.0
                && ((was - is) / was).abs() > 0.001
            {
                flight.entry(ship_name(n)).or_default().entry(key).or_default().push((order, was, is));
            }
        }
    }
    let cargo = stat("fracht").map_or(0, |s| s.0);
    let mut holds: BTreeMap<String, Vec<(usize, f64, f64)>> = BTreeMap::new();
    for (key, o) in &sa {
        let Some(n) = sb.get(key) else { continue };
        if let (Some(was), Some(is)) = (number(o.get("werte.fracht")), number(n.get("werte.fracht")))
            && was != is
            && !n.contains_key("werte.erz")
            && !n.contains_key("werte.fracht_module")
        {
            holds.entry(ship_name(n)).or_default().push((cargo, was, is));
        }
    }
    let unbranded = |name: &str| BRANDS.iter().find_map(|b| name.strip_prefix(b)).unwrap_or(name).to_string();

    let old_names: HashSet<String> = sa.values().map(|e| ship_name(e)).collect();
    let now_names: HashSet<String> = sb.values().map(|e| ship_name(e)).collect();
    let (mut renamed, mut own_name) = (BTreeSet::new(), BTreeSet::new());
    for (key, o) in &sa {
        let Some(n) = sb.get(key) else { continue };
        let (was, is) = (ship_name(o), ship_name(n));
        if was != is {
            // A variant that only got a name of its own beside the ship it still is.
            if is.starts_with(&format!("{was} Wikelo")) && now_names.contains(&was) {
                own_name.insert(is);
            } else {
                renamed.insert(format!("{was} → {is}"));
            }
        }
    }
    let new: BTreeSet<String> = sb
        .iter()
        .filter(|(k, _)| !sa.contains_key(*k))
        .map(|(_, e)| ship_name(e))
        .filter(|n| !old_names.contains(n))
        .collect();
    let gone: BTreeSet<String> = sa
        .iter()
        .filter(|(k, _)| !sb.contains_key(*k))
        .map(|(_, e)| ship_name(e))
        .filter(|n| !now_names.contains(n))
        .collect();

    let mut changed_n = 0;
    let mut groups: BTreeMap<SameChange, (ShipChanges, Vec<String>)> = BTreeMap::new();
    for (name, variants) in ship_variants(flight, holds) {
        for (sig, changes) in variants {
            changed_n += 1;
            groups.entry(sig).or_insert_with(|| (changes, Vec::new())).1.push(unbranded(&name));
        }
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.1.cmp(&b.1)));
    let cards: Vec<Card> = groups
        .into_iter()
        .map(|(changes, names)| {
            let one = names.len() == 1;
            Card {
                title: if one { names[0].clone() } else { counted("s_cv_schiffe_gleich", names.len()) },
                named: one,
                sub: if one { String::new() } else { names.join(", ") },
                lines: change_lines(&changes),
                hidden: names.join(" "),
                ..Card::default()
            }
        })
        .collect();
    let mut names = Vec::new();
    names.extend(named_list("s_cv_neu_liste", new.iter().cloned(), 12));
    names.extend(named_list("s_cv_entfaellt_liste", gone.iter().cloned(), 12));
    names.extend(named_list("s_cv_umbenannt_liste", renamed.iter().cloned(), renamed.len()));
    names.extend(named_list("s_cv_variantenname_liste", own_name.iter().cloned(), own_name.len()));
    Section {
        id: SectionId::Ships,
        title: t(SectionId::Ships.title_key()),
        counts: head_counts(&[
            ("s_cv_geaendert_n", changed_n),
            ("s_cv_neu_n", new.len()),
            ("s_cv_entfallen_n", gone.len()),
            ("s_cv_umbenannt_n", renamed.len()),
            ("s_cv_variantenname_n", own_name.len()),
        ]),
        total: changed_n + new.len() + gone.len() + renamed.len() + own_name.len(),
        parts: vec![Part { names, cards, shown: 4, more: "s_cv_mehr_gruppen".into(), ..Part::default() }],
    }
}

// ------------------------------------------------------------------ Blueprints

fn blueprint_kind(kind: &str) -> &'static str {
    match kind {
        "WeaponPersonal" => "s_cv_bp_waffen",
        "WeaponAttachment" => "s_cv_bp_aufsaetze",
        "Gadget" => "s_cv_bp_geraete",
        k if k.starts_with("Char_Armor") => "s_cv_bp_ruestung",
        _ => "s_cv_sonstiges",
    }
}

fn blueprints_section(cx: &Ctx) -> Section {
    let (old, new) = (table(cx.old, "katalog.bauplaene"), table(cx.new, "katalog.bauplaene"));
    let mut kinds: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (key, e) in new.iter().filter(|(k, _)| !old.contains_key(*k)) {
        let name = cx.any_name(text(Some(e), "n").unwrap_or(key));
        if name.is_empty() {
            continue;
        }
        let sources: BTreeSet<&str> =
            e.keys().filter(|p| p.starts_with("q[")).filter_map(|p| p.split(']').next()).collect();
        let mut source = cx.any_name(text(Some(e), "q[0].auftrag").unwrap_or_default());
        if source.is_empty() {
            source = t("s_cv_bezug_fehlt");
        } else {
            let faction = cx.any_name(text(Some(e), "q[0].fraktion").unwrap_or_default());
            if !faction.is_empty() {
                source = format!("{source} · {faction}");
            }
            if sources.len() > 1 {
                source = format!("{source} (+{})", sources.len() - 1);
            }
        }
        let kind = t(blueprint_kind(text(Some(e), "a").unwrap_or_default()));
        kinds.entry(kind).or_default().insert(name, source);
    }
    let total = kinds.values().map(BTreeMap::len).sum();
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    let cards: Vec<Card> = kinds
        .into_iter()
        .map(|(kind, plans)| Card {
            title: kind,
            aside: counted("s_cv_neu_n", plans.len()),
            lines: plans.into_iter().map(|(label, note)| Line { label, note, ..Line::default() }).collect(),
            shown_lines: 8,
            ..Card::default()
        })
        .collect();
    Section {
        id: SectionId::Blueprints,
        title: t(SectionId::Blueprints.title_key()),
        counts: counted("s_cv_neu_n", total),
        total,
        parts: vec![Part { shown: cards.len(), cards, ..Part::default() }],
    }
}

// ------------------------------------------------------------------ Crafting

fn materials(cx: &Ctx, e: &Entry) -> Vec<String> {
    let mut seen = BTreeSet::new();
    (0..12)
        .filter_map(|i| {
            let at = format!("tiers[0].slots[{i}].options[0]");
            let material = cx.any_name(text(Some(e), &format!("{at}.material"))?);
            let amount = number(e.get(&format!("{at}.quantity")));
            let quality = number(e.get(&format!("{at}.min_quality"))).filter(|q| *q != 0.0);
            let mut out = amount.map_or_else(|| material.clone(), |a| format!("{} × {material}", num(a)));
            if let Some(q) = quality {
                out = tr("s_cv_ab_qualitaet", &[("w", &out), ("n", &num(q))]);
            }
            Some(out)
        })
        .filter(|m| seen.insert(m.clone()))
        .collect()
}

/// Whether two recipes ask for the same, in whatever order.
fn same_materials(a: &[String], b: &[String]) -> bool {
    a.iter().collect::<BTreeSet<_>>() == b.iter().collect::<BTreeSet<_>>()
}

fn seconds(s: f64) -> String {
    let (m, s) = ((s as i64) / 60, (s as i64) % 60);
    let mut out = Vec::new();
    if m > 0 {
        out.push(format!("{m} min"));
    }
    if s > 0 {
        out.push(format!("{s} s"));
    }
    out.join(" ")
}

fn crafting_section(cx: &Ctx) -> Section {
    let (old, new) = (table(cx.old, "werte.recipes"), table(cx.new, "werte.recipes"));
    let (items, values) = (table(cx.new, "werte.items"), table(cx.new, "katalog.werte"));
    let product = |e: &Entry| {
        let id = text(Some(e), "product").unwrap_or_default().to_ascii_lowercase();
        let name = clean(text(items.get(&id).copied(), "name").unwrap_or_default());
        if name.is_empty() { cx.any_name(text(values.get(&id).copied(), "name").unwrap_or_default()) } else { name }
    };
    const TIME: &str = "tiers[0].craft_time_seconds";
    let mut changed = BTreeMap::new();
    let mut added = BTreeMap::new();
    for (key, n) in &new {
        let name = product(n);
        if junk(&name) {
            continue;
        }
        let now = materials(cx, n);
        match old.get(key) {
            None => {
                let sub =
                    number(n.get(TIME)).map_or_else(String::new, |s| tr("s_cv_herstellzeit", &[("w", &seconds(s))]));
                let lines = now.into_iter().map(|label| Line { label, ..Line::default() }).collect();
                added.insert(
                    (name.clone(), key.clone()),
                    Card { title: name, named: true, sub, lines, ..Card::default() },
                );
            }
            Some(o) => {
                let was = materials(cx, o);
                let (before, after) = (number(o.get(TIME)), number(n.get(TIME)));
                let same = same_materials(&was, &now);
                if same && before == after {
                    continue;
                }
                let mut lines = Vec::new();
                if !same {
                    lines.push(Line { label: t("s_cv_vorher"), old: was.join(", "), wrap: true, ..Line::default() });
                    lines.push(Line { label: t("s_cv_jetzt"), new: now.join(", "), wrap: true, ..Line::default() });
                }
                if let (Some(x), Some(y)) = (before, after)
                    && x != y
                {
                    let tone = if y > x { Tone::Worse } else { Tone::Better };
                    lines.push(Line {
                        label: t("s_cv_dauer"),
                        old: seconds(x),
                        new: seconds(y),
                        tone,
                        ..Line::default()
                    });
                }
                changed
                    .insert((name.clone(), key.clone()), Card { title: name, named: true, lines, ..Card::default() });
            }
        }
    }
    let (c, a) = (changed.len(), added.len());
    let mut parts = Vec::new();
    if c > 0 {
        parts.push(Part {
            title: t("s_cv_geaendert"),
            counts: c.to_string(),
            cards: changed.into_values().collect(),
            shown: 6,
            more: "s_cv_mehr_rezepte".into(),
            ..Part::default()
        });
    }
    if a > 0 {
        parts.push(Part {
            title: t("s_cv_neu"),
            counts: a.to_string(),
            cards: added.into_values().collect(),
            shown: 8,
            exact: true,
            more: "s_cv_mehr_rezepte".into(),
            ..Part::default()
        });
    }
    Section {
        id: SectionId::Crafting,
        title: t(SectionId::Crafting.title_key()),
        counts: head_counts(&[("s_cv_geaendert_n", c), ("s_cv_neu_n", a)]),
        total: c + a,
        parts,
    }
}

// ------------------------------------------------------------------ Wikelo

fn things(cx: &Ctx, e: &Entry, list: &str, inner: &str, amount_one: bool) -> Vec<String> {
    (0..20)
        .filter_map(|i| {
            let at = format!("{list}[{i}]{inner}");
            let german = (current() == Lang::De).then(|| text(Some(e), &format!("{at}.name_de"))).flatten();
            let name = cx.any_name(german.or_else(|| text(Some(e), &format!("{at}.name")))?);
            let amount = number(e.get(&format!("{at}.menge"))).unwrap_or(1.0);
            Some(if amount > 1.0 || amount_one { format!("{} × {name}", num(amount)) } else { name })
        })
        .collect()
}

fn wikelo_section(cx: &Ctx) -> Section {
    let (old, new) = (table(cx.old, "wikelo.angebote"), table(cx.new, "wikelo.angebote"));
    let rewards = |e: &Entry| things(cx, e, "belohnung", ".teile[0]", false);
    let wants = |e: &Entry| things(cx, e, "abgaben", "", true);
    let title = |e: &Entry| {
        let names = rewards(e).join(", ");
        if names.is_empty() {
            cx.any_name(text(Some(e), "titel").or_else(|| text(Some(e), "intern")).unwrap_or_default())
        } else {
            names
        }
    };
    let (mut added, mut changed) = (Vec::new(), Vec::new());
    for (key, n) in &new {
        let card = |sub: String, lines: Vec<Line>| Card {
            title: title(n),
            sub,
            lines,
            hidden: wants(n).join(" "),
            ..Card::default()
        };
        match old.get(key) {
            None => {
                let lines = wants(n).into_iter().map(|label| Line { label, ..Line::default() }).collect();
                added.push(card(t("s_cv_verlangt"), lines));
            }
            Some(o) => {
                let (was, now) = (wants(o), wants(n));
                let (had, has) = (rewards(o), rewards(n));
                // A reward that only got the name of its Wikelo variant is the same reward.
                let same = had.len() == has.len()
                    && had.iter().zip(&has).all(|(x, y)| x == y || y.starts_with(&format!("{x} Wikelo")));
                let mut lines = Vec::new();
                for (key, list, other, tone) in
                    [("s_cv_abgabe_neu", &now, &was, Tone::Neutral), ("s_cv_abgabe_weg", &was, &now, Tone::Neutral)]
                {
                    let only: Vec<String> = list.iter().filter(|x| !other.contains(x)).cloned().collect();
                    if !only.is_empty() {
                        lines.push(Line { label: t(key), new: only.join(", "), tone, wrap: true, ..Line::default() });
                    }
                }
                if !same {
                    lines.push(Line { label: t("s_cv_vorher"), old: had.join(", "), wrap: true, ..Line::default() });
                }
                if !lines.is_empty() {
                    changed.push(card(String::new(), lines));
                }
            }
        }
    }
    let gone: BTreeSet<String> = old.iter().filter(|(k, _)| !new.contains_key(*k)).map(|(_, e)| title(e)).collect();
    let gone_n = old.keys().filter(|k| !new.contains_key(*k)).count();
    let (a, c) = (added.len(), changed.len());
    let mut parts = Vec::new();
    if a > 0 {
        parts.push(Part { title: t("s_cv_neu"), counts: a.to_string(), shown: a, cards: added, ..Part::default() });
    }
    if c > 0 {
        parts.push(Part {
            title: t("s_cv_geaendert"),
            counts: c.to_string(),
            shown: c,
            cards: changed,
            ..Part::default()
        });
    }
    if gone_n > 0 {
        let names = named_list("s_cv_entfaellt_liste", gone, 8).into_iter().collect();
        parts.push(Part { names, ..Part::default() });
    }
    Section {
        id: SectionId::Wikelo,
        title: t(SectionId::Wikelo.title_key()),
        counts: head_counts(&[("s_cv_neu_n", a), ("s_cv_geaendert_n", c), ("s_cv_entfallen_n", gone_n)]),
        total: a + c + gone_n,
        parts,
    }
}

// ------------------------------------------------------------------ Reputation

fn reputation_section(cx: &Ctx) -> Section {
    let (old, new) = (table(cx.old, "rufstufen.stufen"), table(cx.new, "rufstufen.stufen"));
    let new_texts: HashSet<String> =
        ["texte.en", "texte.de"].iter().flat_map(|a| table(cx.new, a).into_keys()).map(|k| key_of(&k)).collect();
    let mut ladders: BTreeMap<String, Vec<(i64, i64, String)>> = BTreeMap::new();
    for (key, o) in &old {
        let Some(n) = new.get(key) else { continue };
        let (Some(was), Some(is)) = (number(o.get("")), number(n.get(""))) else { continue };
        if was == is {
            continue;
        }
        let Some(rank) = cx.named(key) else { continue };
        let ladder = if key.contains("bounty") {
            "s_cv_gilde_kopfgeld"
        } else if key.contains("transportguild") {
            "s_cv_gilde_transport"
        } else {
            "s_cv_weitere"
        };
        ladders.entry(t(ladder)).or_default().push((is as i64, was as i64, rank));
    }
    let changed: usize = ladders.values().map(Vec::len).sum();
    let gone: BTreeSet<String> = old
        .keys()
        .filter(|k| !new.contains_key(*k) && !new_texts.contains(&key_of(k)))
        .filter_map(|k| cx.named(k))
        .collect();
    let cards: Vec<Card> = ladders
        .into_iter()
        .map(|(ladder, mut ranks)| {
            ranks.sort();
            Card {
                title: ladder,
                sub: t("s_cv_noetiger_ruf"),
                lines: ranks
                    .into_iter()
                    .map(|(is, was, rank)| Line {
                        label: rank,
                        old: num(was as f64),
                        new: num(is as f64),
                        tone: if is < was { Tone::Better } else { Tone::Worse },
                        ..Line::default()
                    })
                    .collect(),
                ..Card::default()
            }
        })
        .collect();
    let gone_n = gone.len();
    let names = named_list("s_cv_entfaellt_liste", gone, 8).into_iter().collect();
    Section {
        id: SectionId::Reputation,
        title: t(SectionId::Reputation.title_key()),
        counts: head_counts(&[("s_cv_geaendert_n", changed), ("s_cv_entfallen_n", gone_n)]),
        total: changed + gone_n,
        parts: vec![Part { names, shown: cards.len(), cards, ..Part::default() }],
    }
}

/// What `new` changed against `old`, as the page shows it, in the language in use.
pub fn build(old: &Stand, new: &Stand, names: &Names) -> View {
    let cx = Ctx { old, new, names };
    let mut sections = vec![
        items_section(&cx),
        missions_section(&cx),
        ships_section(&cx),
        blueprints_section(&cx),
        crafting_section(&cx),
        wikelo_section(&cx),
        reputation_section(&cx),
    ];
    sections.retain(|s| s.total > 0);
    View { sections }
}

// ------------------------------------------------------------------ Without two stands

/// The section an area of a patch file belongs to; `None` for one the page does not show (controls, leftovers and
/// tables of the reader).
fn section_of(kind: &str) -> Option<SectionId> {
    Some(match patch_changes::area_group(kind)?.as_str() {
        "bauplaene" => SectionId::Blueprints,
        "herstellung" => SectionId::Crafting,
        "auftraege" => SectionId::Missions,
        "wikelo" => SectionId::Wikelo,
        "schiffe" | "ships" | "groundvehicles" => SectionId::Ships,
        "ruf" => SectionId::Reputation,
        "steuerung" | "sonstiges" => return None,
        _ => SectionId::Items,
    })
}

/// The view of a patch of which only the list of changes is kept (erkul's, or an own comparison whose stands are
/// gone): a card for each changed thing, the names of what is new and gone. An entry without a readable name and a
/// change without a readable value are left out.
pub fn from_changes(changes: &[Change], names: Option<&Names>) -> View {
    #[derive(Default)]
    struct Gathered {
        cards: BTreeMap<String, Card>,
        new: BTreeSet<String>,
        gone: BTreeSet<String>,
    }
    let mut sections: BTreeMap<SectionId, Gathered> = BTreeMap::new();
    for change in changes {
        let Some(id) = section_of(&change.kind) else { continue };
        let name = if change_names::is_raw(&change.kind, &change.name) {
            names.and_then(|n| n.resolve(&change.name)).map(clean).unwrap_or_default()
        } else {
            clean(&change.name)
        };
        if name.is_empty() || junk(&name) {
            continue;
        }
        let section = sections.entry(id).or_default();
        match change.fate {
            Fate::New => {
                section.new.insert(name);
            }
            Fate::Gone => {
                section.gone.insert(name);
            }
            Fate::Changed => {
                let lines: Vec<Line> = change
                    .fields
                    .iter()
                    .filter_map(|field| {
                        let label = pa_field(&field.path);
                        // Only erkul's paths are the only name their fields have.
                        if label == field.path && change.kind.contains('.') {
                            return None;
                        }
                        let (old, new) = patch_changes::pair(field.old.as_ref(), field.new.as_ref());
                        if old.contains("item_") || new.contains("item_") || old == new {
                            return None;
                        }
                        let tone = match patch_changes::field_text(field).1 {
                            patch_changes::Tone::Better => Tone::Better,
                            patch_changes::Tone::Worse => Tone::Worse,
                            _ => Tone::Neutral,
                        };
                        let start = field.old.as_ref().map(|v| patch_changes::number_text(Some(v), 4));
                        let delta = if matches!(start.as_deref(), Some("0" | "1")) {
                            String::new()
                        } else {
                            patch_changes::share_text(field.old.as_ref(), field.new.as_ref())
                        };
                        Some(Line { label, old, new, delta, tone, ..Line::default() })
                    })
                    .collect();
                if lines.is_empty() {
                    continue;
                }
                let badge = change
                    .size
                    .as_ref()
                    .map_or_else(String::new, |s| format!("S{}", patch_changes::number_text(Some(s), 4)));
                let card = Card { badge, title: name.clone(), named: true, lines, ..Card::default() };
                section.cards.entry(name).or_insert(card);
            }
        }
    }
    let sections = sections
        .into_iter()
        .map(|(id, g)| {
            let (c, a, r) = (g.cards.len(), g.new.len(), g.gone.len());
            let mut lists = Vec::new();
            lists.extend(named_list("s_cv_neu_liste", g.new, 12));
            lists.extend(named_list("s_cv_entfaellt_liste", g.gone, 12));
            Section {
                id,
                title: t(id.title_key()),
                counts: head_counts(&[("s_cv_geaendert_n", c), ("s_cv_neu_n", a), ("s_cv_entfallen_n", r)]),
                total: c + a + r,
                parts: vec![Part {
                    names: lists,
                    cards: g.cards.into_values().collect(),
                    shown: 6,
                    more: "s_cv_mehr_karten".into(),
                    ..Part::default()
                }],
            }
        })
        .filter(|s| s.total > 0)
        .collect();
    View { sections }
}

#[cfg(test)]
mod tests;
