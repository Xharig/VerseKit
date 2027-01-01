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

//! Whom a contract credits reputation, of which kind, and where it plays:
//! the stored table of `reputation.py` (`auftragsruf.json`) and the lines
//! it gives for a contract text.
//!
//! Whom a contract credits comes from the player's `Data.p4k`
//! (`versekit_gamedata::contract_reputation`), with scmdb's contract file
//! (`versekit_gamedata::contract_info`) as fallback and cross-check; where it
//! plays comes from scmdb's file. Only the result is stored, bound to the
//! game version.

use crate::errors;
use crate::jsonio::{self, Map, Value};
use crate::paths::Paths;

pub const CACHE_FILE: &str = "auftragsruf.json";
/// From 2 with regions, from 3 with the terms of every contract (`angaben`), from 4 written by a build that keeps the
/// tiers of every title (`stufen`), from 5 with the ranks nobody can reach any more (`rang_weg`), from 6 with the
/// enemies of every title (`gegner`), from 7 with the reputation scales (`leitern`) and the contracts without a personal
/// cooldown (`ohne_warte`), from 8 with the names of the scales (`leiternamen`), from 9 with the places the contracts
/// are taken at (`annahme`); a table of format 1 or of a higher format than this one counts as empty, one of format 2
/// to 8 counts until the catalog is built anew ([`behind_file`]).
pub const FORMAT: i64 = 9;
/// The oldest format that is still read.
const OLDEST_FORMAT: i64 = 2;

/// Whether the table at `file` was written in another format than [`FORMAT`], by an older version whose table is still
/// read or by a newer one whose table is not: the catalog that writes it is built anew. False for a missing or
/// unreadable file and for one of a format older than the oldest read.
pub fn behind_file(file: &str) -> bool {
    let Ok(data) = jsonio::read_json(file) else { return false };
    match data.get("format") {
        Some(Value::Int(text)) => text.parse::<i64>().is_ok_and(|format| format >= OLDEST_FORMAT && format != FORMAT),
        _ => false,
    }
}

/// `reputation._key`: scmdb writes the key with `@` and in other case.
pub fn key(raw: &str) -> String {
    raw.trim_start_matches('@').to_lowercase()
}

/// The stored table (`{'version', 'auftraege', 'regionen', 'datenfehler', 'angaben', 'angaben_quelle'}`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub version: String,
    pub contracts: Map,
    pub regions: Map,
    /// Where the contracts of each title are taken, by title key, written like a region. Empty where the table comes
    /// from scmdb's file or was stored before the places were kept. Only the contract finder reads it.
    pub accept: Map,
    pub fingerprint: String,
    /// The terms of every contract by title key (see [`super::terms`]).
    pub terms: Map,
    /// Where the terms come from: [`TERMS_FROM_GAME`] or [`TERMS_FROM_SCMDB`].
    pub terms_source: String,
    /// The amounts each title gives its reputation in, by title key: see [`tiers_of`]. Empty where the table comes
    /// from scmdb's file or was stored before the amounts were kept.
    pub tiers: Map,
    /// The enemies each title expects, by title key: see [`crate::contract_enemies`]. Only the contract finder reads
    /// it. Empty where the table comes from scmdb's file or was stored before the enemies were kept.
    pub enemies: Map,
    /// The reputation scales the ranks are on, by their id: `[name, reputation]` in the order of the game.
    pub ladders: Map,
    /// The English names of these scales, by their id; a scale the game does not name is missing.
    pub ladder_names: Map,
}

/// The terms come from the player's game data.
pub const TERMS_FROM_GAME: &str = "spieldaten";
/// The terms come from scmdb's file.
pub const TERMS_FROM_SCMDB: &str = "scmdb";

/// `reputation.load`.
pub fn load(paths: &Paths) -> Table {
    let Ok(data) = jsonio::read_json(&paths.app_file(CACHE_FILE)) else { return Table::default() };
    let format = match data.get("format") {
        Some(Value::Int(text)) => text.parse().unwrap_or(0),
        _ => 0,
    };
    if !(OLDEST_FORMAT..=FORMAT).contains(&format) {
        return Table::default();
    }
    let Some(Value::Object(contracts)) = data.get("auftraege") else { return Table::default() };
    Table {
        version: data.get("version").and_then(Value::as_str).unwrap_or("").to_string(),
        contracts: contracts.clone(),
        regions: data.get("regionen").and_then(Value::as_object).cloned().unwrap_or_default(),
        accept: data.get("annahme").and_then(Value::as_object).cloned().unwrap_or_default(),
        fingerprint: data.get("datenfehler").and_then(Value::as_str).unwrap_or("").to_string(),
        terms: data.get("angaben").and_then(Value::as_object).cloned().unwrap_or_default(),
        terms_source: data.get("angaben_quelle").and_then(Value::as_str).unwrap_or("").to_string(),
        tiers: data.get("stufen").and_then(Value::as_object).cloned().unwrap_or_default(),
        enemies: data.get(crate::contract_enemies::TABLE_FIELD).and_then(Value::as_object).cloned().unwrap_or_default(),
        ladders: data.get("leitern").and_then(Value::as_object).cloned().unwrap_or_default(),
        ladder_names: data.get("leiternamen").and_then(Value::as_object).cloned().unwrap_or_default(),
    }
}

/// `reputation.save`: keys in the order 4.12 writes them.
pub fn save(paths: &Paths, table: &Table) -> bool {
    let mut data: Map = vec![
        ("format".into(), Value::int(FORMAT)),
        ("version".into(), Value::str(&table.version)),
        ("auftraege".into(), Value::Object(table.contracts.clone())),
        ("regionen".into(), Value::Object(table.regions.clone())),
        ("datenfehler".into(), Value::str(&table.fingerprint)),
        ("angaben".into(), Value::Object(table.terms.clone())),
        ("angaben_quelle".into(), Value::str(&table.terms_source)),
    ];
    // Written only where there are some: a table without them is the file 4.12 and the parity checks know.
    if !table.accept.is_empty() {
        data.push(("annahme".into(), Value::Object(table.accept.clone())));
    }
    if !table.tiers.is_empty() {
        data.push(("stufen".into(), Value::Object(table.tiers.clone())));
    }
    if !table.enemies.is_empty() {
        data.push((crate::contract_enemies::TABLE_FIELD.into(), Value::Object(table.enemies.clone())));
    }
    if !table.ladders.is_empty() {
        data.push(("leitern".into(), Value::Object(table.ladders.clone())));
    }
    if !table.ladder_names.is_empty() {
        data.push(("leiternamen".into(), Value::Object(table.ladder_names.clone())));
    }
    let text = jsonio::dumps(&Value::Object(data), None, false);
    match jsonio::write_text_atomic(&paths.app_file(CACHE_FILE), &text, jsonio::Newline::Keep) {
        Ok(()) => true,
        Err(error) => {
            errors::record("reputation.save", &error);
            false
        }
    }
}

/// The rows of the contracts that share a title, joined: `contracts` holds, per contract, the key of its title and its
/// rows (`{wer, was, wieviel}`, maybe `datenfehler`). One row per party and kind in the order they first occur (a
/// contract that names the same party and kind twice keeps two rows); its amount is the one every contract gives, or
/// `[least, most]` when they differ. A row only stands where every contract of the title gives it: one that some
/// contracts give and others not tells nothing sure of the title. A title without rows is left out.
pub fn merge_parties(contracts: &[(String, Vec<Map>)]) -> Map {
    joined(contracts)
        .into_iter()
        .filter_map(|(title, rows)| {
            let rows: Vec<Value> = rows
                .into_iter()
                .map(|(who, what, _, amounts, error)| {
                    let mut row: Map = vec![
                        ("wer".into(), Value::Str(who)),
                        ("was".into(), Value::Str(what)),
                        ("wieviel".into(), span(&amounts)),
                    ];
                    if let Some(error) = error {
                        row.push(("datenfehler".into(), error));
                    }
                    Value::Object(row)
                })
                .collect();
            (!rows.is_empty()).then_some((title, Value::Array(rows)))
        })
        .collect()
}

/// The amounts a title gives its reputation in, by title: of the first row every contract of the title gives that has
/// an amount, the amounts that are known, each once, the least first (`[200, 400, 800]` for contracts that give 200,
/// 400 and 800, `[200]` where all give the same). An amount nobody knows is left out, and a title none of whose rows
/// has one is left out. The rows are those of [`merge_parties`]; the table keeps this beside them (`stufen`), since
/// their amount holds only the least and the most.
pub fn tiers_of(contracts: &[(String, Vec<Map>)]) -> Map {
    let number = |value: &Value| match value {
        Value::Int(text) => text.parse::<f64>().ok(),
        Value::Float(x) => Some(*x),
        _ => None,
    };
    joined(contracts)
        .into_iter()
        .filter_map(|(title, rows)| {
            let mut known: Vec<Value> = Vec::new();
            for (_, _, _, amounts, _) in rows {
                for amount in amounts.into_iter().filter(|amount| number(amount).is_some()) {
                    if !known.contains(&amount) {
                        known.push(amount);
                    }
                }
                if !known.is_empty() {
                    break;
                }
            }
            known.sort_by(|a, b| number(a).partial_cmp(&number(b)).unwrap_or(std::cmp::Ordering::Equal));
            (!known.is_empty()).then_some((title, Value::Array(known)))
        })
        .collect()
}

/// A row of a title as [`joined`] holds it: party, kind, which of its rows of that party and kind, the amount each
/// contract gives, and the fault of the data it carries.
type Row = (String, String, usize, Vec<Value>, Option<Value>);

/// The rows of every title with a row, every one that all contracts of the title give ([`merge_parties`]).
fn joined(contracts: &[(String, Vec<Map>)]) -> Vec<(String, Vec<Row>)> {
    // Per title: the contracts it has, and its rows.
    let mut out: Vec<(String, usize, Vec<Row>)> = Vec::new();
    for (title, rows) in contracts.iter().filter(|(title, _)| !title.is_empty()) {
        let at = match out.iter().position(|(known, _, _)| known == title) {
            Some(at) => at,
            None => {
                out.push((title.clone(), 0, Vec::new()));
                out.len() - 1
            }
        };
        out[at].1 += 1;
        let merged = &mut out[at].2;
        let mut seen: Vec<(String, String)> = Vec::new();
        for row in rows {
            let field = |name: &str| row.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
            let text = |name: &str| field(name).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            let (who, what) = (text("wer"), text("was"));
            let Some(amount) = field("wieviel") else { continue };
            let nth = seen.iter().filter(|(w, k)| *w == who && *k == what).count();
            seen.push((who.clone(), what.clone()));
            match merged.iter_mut().find(|(w, k, n, _, _)| *w == who && *k == what && *n == nth) {
                Some((_, _, _, amounts, error)) => {
                    amounts.push(amount);
                    if error.is_none() {
                        *error = field("datenfehler");
                    }
                }
                None => merged.push((who, what, nth, vec![amount], field("datenfehler"))),
            }
        }
    }
    out.into_iter()
        .filter_map(|(title, contracts, rows)| {
            let rows: Vec<Row> = rows.into_iter().filter(|(_, _, _, amounts, _)| amounts.len() == contracts).collect();
            (!rows.is_empty()).then_some((title, rows))
        })
        .collect()
}

/// One amount when all are the same, else `[least, most]`; `null` (the amount is not known) when any of them is: a
/// span over an amount nobody knows would state something the data do not.
fn span(amounts: &[Value]) -> Value {
    if amounts.iter().any(|amount| matches!(amount, Value::Null)) {
        return Value::Null;
    }
    let as_number = |v: &Value| match v {
        Value::Int(text) => text.parse::<f64>().ok(),
        Value::Float(x) => Some(*x),
        _ => None,
    };
    if amounts.windows(2).all(|pair| pair[0] == pair[1]) {
        return amounts.first().cloned().unwrap_or(Value::Null);
    }
    let by_size = |a: &&Value, b: &&Value| {
        as_number(a)
            .unwrap_or(f64::NAN)
            .partial_cmp(&as_number(b).unwrap_or(f64::NAN))
            .unwrap_or(std::cmp::Ordering::Equal)
    };
    let least = amounts.iter().min_by(by_size).cloned().unwrap_or(Value::Null);
    let most = amounts.iter().max_by(by_size).cloned().unwrap_or(Value::Null);
    Value::Array(vec![least, most])
}

/// An amount as the line shows it, with its sign: `+50`, `-50`, or `+50–200` and `-50–200` for a span.
fn amount_text(value: Option<&Value>) -> String {
    let signed = |text: String| if text.starts_with('-') { text } else { format!("+{text}") };
    match value {
        Some(Value::Array(pair)) if pair.len() == 2 => {
            signed(format!("{}–{}", super::texts::py_str(&pair[0]), super::texts::py_str(&pair[1])))
        }
        Some(value) => signed(super::texts::py_str(value)),
        None => "None".into(),
    }
}

/// `reputation.same_build`: does `4.10.1-live.12660092` belong to `4.10.1`?
pub fn same_build(full: &str, game_version: &str) -> bool {
    !full.is_empty()
        && !game_version.is_empty()
        && (full == game_version || full.starts_with(&format!("{game_version}-")))
}

fn lookup<'a>(map: &'a Map, raw_key: &str) -> Option<&'a Value> {
    let wanted = key(raw_key);
    map.iter().find(|(k, _)| *k == wanted).map(|(_, v)| v)
}

/// `reputation.line`: `# Ruf: Headhunters +50 Standing`, or empty. A gain whose amount is not known (`null`) says
/// `unknown` in place of the amount in brackets: `# Ruf: Headhunters Standing (Menge unbekannt)`.
pub fn line(table: &Table, raw_key: &str, word: &str, unknown: &str) -> String {
    let mut parts = Vec::new();
    if let Some(Value::Array(entries)) = lookup(&table.contracts, raw_key) {
        for entry in entries {
            let text =
                |name: &str| crate::text::py_strip(entry.get(name).and_then(Value::as_str).unwrap_or("")).to_string();
            let (who, what) = (text("wer"), text("was"));
            if matches!(entry.get("wieviel"), Some(Value::Null)) {
                let named =
                    [who.as_str(), what.as_str()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>();
                if !named.is_empty() {
                    parts.push(format!("{} ({unknown})", named.join(" ")));
                }
                continue;
            }
            let amount = amount_text(entry.get("wieviel"));
            match (who.is_empty(), what.is_empty()) {
                (false, false) => parts.push(format!("{who} {amount} {what}")),
                (false, true) => parts.push(format!("{who} {amount}")),
                (true, false) => parts.push(format!("{amount} {what}")),
                (true, true) => {}
            }
        }
    }
    if parts.is_empty() { String::new() } else { format!("# {word}: {}", parts.join(", ")) }
}

/// The most amounts the title addition names one by one; a title with more says only the least and the most
/// (`+100–2400`), so that the list of contracts in the game does not cut it off.
pub const MOST_TIERS: usize = 4;

/// The reputation tiers of a title as its mark says them: `+200/400/800` (the sign only where it changes), `+100–2400`
/// above [`MOST_TIERS`] amounts, or empty where the table knows none. A table without the tiers of the title (scmdb's,
/// or one an older version wrote) gives the amount of its first row that has one: `+200`, or `+200–800` for a span.
pub fn tiers_text(table: &Table, raw_key: &str) -> String {
    let Some(Value::Array(amounts)) = lookup(&table.tiers, raw_key) else { return tiers_from_rows(table, raw_key) };
    let texts: Vec<String> = amounts.iter().map(super::texts::py_str).collect();
    match texts.as_slice() {
        [] => String::new(),
        [first, .., last] if texts.len() > MOST_TIERS => said_tiers(&[first, last], "–"),
        all => said_tiers(&all.iter().collect::<Vec<_>>(), "/"),
    }
}

/// [`tiers_text`] from the rows of a title: the amount of the first row that has one.
fn tiers_from_rows(table: &Table, raw_key: &str) -> String {
    let Some(Value::Array(entries)) = lookup(&table.contracts, raw_key) else { return String::new() };
    let number = |value: &Value| matches!(value, Value::Int(_) | Value::Float(_)).then(|| super::texts::py_str(value));
    for entry in entries {
        match entry.get("wieviel") {
            Some(Value::Array(pair)) if pair.len() == 2 => {
                if let (Some(least), Some(most)) = (number(&pair[0]), number(&pair[1])) {
                    return said_tiers(&[&least, &most], "–");
                }
            }
            Some(value) => {
                if let Some(amount) = number(value) {
                    return said_tiers(&[&amount], "/");
                }
            }
            None => {}
        }
    }
    String::new()
}

/// The reputation reward of a contract of the catalog (`ruf`, the gain of its easiest variant) as [`tiers_text`] says
/// it (`+100`); empty for a missing or zero amount.
pub fn gain_text(gain: Option<&Value>) -> String {
    match gain.filter(|v| matches!(v, Value::Int(_) | Value::Float(_))).and_then(|v| super::texts::py_int(Some(v))) {
        Some(amount) if amount != 0 => said_tiers(&[&amount.to_string()], "/"),
        _ => String::new(),
    }
}

/// Amounts joined by `joiner`, each with its sign where it changes.
fn said_tiers(shown: &[&String], joiner: &str) -> String {
    let mut out = String::new();
    let mut before: Option<bool> = None;
    for text in shown {
        let negative = text.starts_with('-');
        if before.is_some() {
            out.push_str(joiner);
        }
        if before != Some(negative) {
            out.push(if negative { '-' } else { '+' });
        }
        out.push_str(text.trim_start_matches('-'));
        before = Some(negative);
    }
    out
}

/// `reputation.region_line`: `# Region: Pyro (Bloom)`, or empty.
pub fn region_line(table: &Table, raw_key: &str, word: &str) -> String {
    match lookup(&table.regions, raw_key).and_then(Value::as_str).filter(|t| !t.is_empty()) {
        Some(text) => format!("# {word}: {text}"),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(json: &str) -> Vec<Map> {
        match jsonio::loads(json).unwrap() {
            Value::Array(list) => list.into_iter().filter_map(|v| v.as_object().cloned()).collect(),
            _ => panic!("a list"),
        }
    }

    /// The variants of a title in any order give the same rows: one per party and kind, a span where they differ.
    #[test]
    fn the_variants_of_a_title_are_joined_whatever_their_order() {
        let a = rows(
            r#"[{"wer": "HH", "was": "Standing", "wieviel": 75}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
        );
        let b = rows(
            r#"[{"wer": "HH", "was": "Affinity", "wieviel": 200}, {"wer": "HH", "was": "Standing", "wieviel": 75}]"#,
        );
        let c = rows(
            r#"[{"wer": "HH", "was": "Standing", "wieviel": 75}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
        );
        let one = merge_parties(&[
            ("t".into(), a.clone()),
            ("t".into(), b.clone()),
            ("t".into(), c.clone()),
            ("e".into(), vec![]),
        ]);
        let other = merge_parties(&[("t".into(), c), ("t".into(), b), ("t".into(), a)]);
        let text = |map: &Map| jsonio::dumps(&Value::Object(map.clone()), None, true);
        assert_eq!(text(&one), text(&other));
        assert_eq!(
            jsonio::dumps(&Value::Object(one.clone()), None, false),
            r#"{"t": [{"wer": "HH", "was": "Standing", "wieviel": 75}, {"wer": "HH", "was": "Affinity", "wieviel": [50, 200]}]}"#
        );
        let table = Table { contracts: one, ..Table::default() };
        assert_eq!(line(&table, "T", "Ruf", "?"), "# Ruf: HH +75 Standing, HH +50–200 Affinity");
    }

    /// A row that some contracts of a title give and others not stands for none of them; a title left without rows
    /// is left out.
    #[test]
    fn a_row_not_every_contract_gives_is_left_out() {
        let both = rows(
            r#"[{"wer": "HH", "was": "Standing", "wieviel": 75}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
        );
        let one = rows(r#"[{"wer": "HH", "was": "Standing", "wieviel": 100}]"#);
        let merged =
            merge_parties(&[("t".into(), both.clone()), ("t".into(), one), ("n".into(), both), ("n".into(), vec![])]);
        assert_eq!(
            jsonio::dumps(&Value::Object(merged), None, false),
            r#"{"t": [{"wer": "HH", "was": "Standing", "wieviel": [75, 100]}]}"#
        );
    }

    /// A loss of reputation keeps its sign.
    #[test]
    fn a_loss_shows_with_its_sign() {
        let table = Table {
            contracts: merge_parties(&[(
                "t".into(),
                rows(
                    r#"[{"wer": "CFP", "was": "Standing", "wieviel": -50}, {"wer": "HH", "was": "Standing", "wieviel": 100}]"#,
                ),
            )]),
            ..Table::default()
        };
        assert_eq!(line(&table, "t", "Ruf", "?"), "# Ruf: CFP -50 Standing, HH +100 Standing");
        let span = Table {
            contracts: merge_parties(&[
                ("s".into(), rows(r#"[{"wer": "CFP", "was": "Standing", "wieviel": -50}]"#)),
                ("s".into(), rows(r#"[{"wer": "CFP", "was": "Standing", "wieviel": 20}]"#)),
            ]),
            ..Table::default()
        };
        assert_eq!(line(&span, "s", "Ruf", "?"), "# Ruf: CFP -50–20 Standing");
    }

    /// A gain without a known amount stays in the line and says so; in a title whose contracts differ in knowing
    /// the amount it is unknown as a whole, and the amounts that are known are left as they are.
    #[test]
    fn an_amount_that_is_not_known_is_said_and_not_left_out() {
        let table = Table {
            contracts: merge_parties(&[
                (
                    "u".into(),
                    rows(
                        r#"[{"wer": "Shubin", "was": "Standing", "wieviel": null}, {"wer": "HH", "was": "Standing", "wieviel": 5}]"#,
                    ),
                ),
                ("m".into(), rows(r#"[{"wer": "Shubin", "was": "Standing", "wieviel": 50}]"#)),
                ("m".into(), rows(r#"[{"wer": "Shubin", "was": "Standing", "wieviel": null}]"#)),
                ("w".into(), rows(r#"[{"wer": "", "was": "Rep", "wieviel": null}]"#)),
            ]),
            ..Table::default()
        };
        assert_eq!(
            line(&table, "u", "Ruf", "Menge unbekannt"),
            "# Ruf: Shubin Standing (Menge unbekannt), HH +5 Standing"
        );
        assert_eq!(line(&table, "m", "Ruf", "Menge unbekannt"), "# Ruf: Shubin Standing (Menge unbekannt)");
        assert_eq!(line(&table, "w", "Ruf", "amount unknown"), "# Ruf: Rep (amount unknown)");
    }

    /// The tiers of a title are the amounts of the first row every contract gives: each once, the least first; an
    /// amount nobody knows is left out, and so is a title none of whose rows has one.
    #[test]
    fn the_tiers_of_a_title_are_its_known_amounts_each_once_and_in_order() {
        let tiers = tiers_of(&[
            (
                "t".into(),
                rows(
                    r#"[{"wer": "HH", "was": "Standing", "wieviel": 800}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
                ),
            ),
            (
                "t".into(),
                rows(
                    r#"[{"wer": "HH", "was": "Standing", "wieviel": 200}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
                ),
            ),
            (
                "t".into(),
                rows(
                    r#"[{"wer": "HH", "was": "Standing", "wieviel": 400}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
                ),
            ),
            (
                "t".into(),
                rows(
                    r#"[{"wer": "HH", "was": "Standing", "wieviel": 200}, {"wer": "HH", "was": "Affinity", "wieviel": 50}]"#,
                ),
            ),
            (
                "u".into(),
                rows(
                    r#"[{"wer": "Shubin", "was": "Standing", "wieviel": null}, {"wer": "HH", "was": "Standing", "wieviel": 5}]"#,
                ),
            ),
            ("n".into(), rows(r#"[{"wer": "Shubin", "was": "Standing", "wieviel": null}]"#)),
            ("n".into(), rows(r#"[{"wer": "Shubin", "was": "Standing", "wieviel": null}]"#)),
            ("m".into(), rows(r#"[{"wer": "CFP", "was": "Standing", "wieviel": -50}]"#)),
            ("m".into(), rows(r#"[{"wer": "CFP", "was": "Standing", "wieviel": 20}]"#)),
        ]);
        assert_eq!(
            jsonio::dumps(&Value::Object(tiers), None, false),
            r#"{"t": [200, 400, 800], "u": [5], "m": [-50, 20]}"#,
            "the first row with an amount, the loss before the gain; a title nobody knows an amount of is left out"
        );
    }

    /// The addition says the tiers short: the sign only where it changes, and above four amounts only the least and
    /// the most, so that the list of contracts in the game does not cut it off.
    #[test]
    fn the_tiers_are_said_short() {
        let table = Table {
            tiers: jsonio::loads(
                r#"{"a": [200, 400, 800], "b": [50], "c": [-50], "d": [-50, 20], "e": [100, 200, 300, 400], "f": [100, 200, 300, 400, 2400],
                    "g": [-400, -100, 2400]}"#,
            )
            .unwrap()
            .as_object()
            .unwrap()
            .clone(),
            ..Table::default()
        };
        let say = |key: &str| tiers_text(&table, key);
        assert_eq!(say("a"), "+200/400/800");
        assert_eq!(say("@A"), "+200/400/800", "by the key of the table");
        assert_eq!(say("b"), "+50");
        assert_eq!(say("c"), "-50");
        assert_eq!(say("d"), "-50/+20");
        assert_eq!(say("e"), "+100/200/300/400");
        assert_eq!(say("f"), "+100–2400");
        assert_eq!(say("g"), "-400/100/+2400");
        assert_eq!(say("none"), "");
    }

    /// A title the tiers do not name takes the amount of its first row that has one, a span as least and most.
    #[test]
    fn without_tiers_the_rows_give_the_amount() {
        let table = Table {
            contracts: jsonio::loads(
                r#"{"a": [{"wer": "X", "was": "Standing", "wieviel": null}, {"wer": "Y", "was": "Standing", "wieviel": 200}],
                    "b": [{"wer": "X", "was": "Standing", "wieviel": [100, 400]}], "c": [{"wer": "X", "was": "Standing", "wieviel": -50}],
                    "d": [{"wer": "X", "was": "Standing", "wieviel": null}]}"#,
            )
            .unwrap()
            .as_object()
            .unwrap()
            .clone(),
            tiers: jsonio::loads(r#"{"c": [-50, 20]}"#).unwrap().as_object().unwrap().clone(),
            ..Table::default()
        };
        assert_eq!(tiers_text(&table, "a"), "+200");
        assert_eq!(tiers_text(&table, "b"), "+100–400");
        assert_eq!(tiers_text(&table, "c"), "-50/+20", "the tiers lead over the rows");
        assert_eq!(tiers_text(&table, "d"), "");
        assert_eq!(tiers_text(&table, "none"), "");
    }

    /// A table of an older format that is still read and one of a newer format count as behind; one of this format, a
    /// missing one, one older than the oldest read and a broken one do not.
    #[test]
    fn a_table_of_another_format_counts_as_behind() {
        let dir = std::env::temp_dir().join(format!("versekit-ruf-format-{}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(CACHE_FILE);
        let file_text = file.to_string_lossy().into_owned();
        let with = |format: &str| {
            std::fs::write(&file, format!(r#"{{"format": {format}, "version": "x", "auftraege": {{}}}}"#)).unwrap();
            behind_file(&file_text)
        };
        assert!(with("2") && with("3") && with("4") && with("5") && with("6") && with("7") && with("8"));
        assert!(with(&(FORMAT + 1).to_string()), "written by a newer version");
        assert!(!with(&FORMAT.to_string()));
        assert!(!with("1"), "counted as empty");
        std::fs::write(&file, "{kaputt").unwrap();
        assert!(!behind_file(&file_text));
        std::fs::remove_file(&file).unwrap();
        assert!(!behind_file(&file_text));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Where the contracts are taken is stored and read back; a table of the format before is read without it, so the
    /// finder has its contracts until the catalog is built anew.
    #[test]
    fn the_places_of_taking_are_stored_and_a_table_without_them_is_still_read() {
        let dir = std::env::temp_dir().join(format!("versekit-ruf-annahme-{}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.to_string_lossy().into_owned();
        let host = crate::paths::Host::new(
            crate::pypath::Flavor::native(),
            &[(crate::envvars::ENV_HOME, text.as_str())],
            &text,
        );
        let paths = Paths::new(host);
        let file = paths.app_file(CACHE_FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().unwrap()).unwrap();
        let table = Table {
            version: "x".into(),
            accept: jsonio::loads(r#"{"a": "Pyro (Bloom)"}"#).unwrap().as_object().unwrap().clone(),
            ..Table::default()
        };
        assert!(save(&paths, &table));
        assert_eq!(load(&paths).accept, table.accept);
        let old = r#"{"format": 8, "version": "x", "auftraege": {"a": []}, "regionen": {"a": "Pyro"}}"#;
        std::fs::write(&file, old).unwrap();
        let read = load(&paths);
        assert!(read.accept.is_empty() && !read.regions.is_empty() && behind_file(&file));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The enemies stay beside the rows in the stored table and are read back, apart from the terms (which the game's
    /// text file is written from); a table without them is the old file.
    #[test]
    fn the_enemies_are_stored_beside_the_rows_and_not_among_the_terms() {
        let dir = std::env::temp_dir().join(format!("versekit-ruf-gegner-{}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).unwrap();
        let host = crate::paths::Host::new(
            crate::pypath::Flavor::Posix,
            &[("HOME", dir.to_str().unwrap()), ("VERSEKIT_HOME", dir.to_str().unwrap())],
            dir.to_str().unwrap(),
        );
        let paths = Paths::new(host);
        let enemies =
            crate::contract_enemies::Entry::Spread { factions: vec!["Criminal".into()], waves: (1, 2), ships: (3, 4) };
        let with = Table {
            version: "5.13.0".into(),
            enemies: vec![("t".into(), crate::contract_enemies::entry_value(&enemies))],
            ..Table::default()
        };
        assert!(save(&paths, &with));
        assert_eq!(load(&paths), with);
        let text = std::fs::read_to_string(paths.app_file(CACHE_FILE)).unwrap();
        assert!(text.contains("\"gegner\"") && !text.contains("\"angaben\": {\"t\""), "{text}");
        let without = Table { enemies: Map::new(), ..with };
        assert!(save(&paths, &without));
        assert!(!std::fs::read_to_string(paths.app_file(CACHE_FILE)).unwrap().contains("gegner"));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The tiers stay beside the rows in the stored table and are read back; a table without them is the old file.
    #[test]
    fn the_tiers_are_stored_beside_the_rows() {
        let dir = std::env::temp_dir().join(format!("versekit-ruf-stufen-{}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).unwrap();
        let host = crate::paths::Host::new(
            crate::pypath::Flavor::Posix,
            &[("HOME", dir.to_str().unwrap()), ("VERSEKIT_HOME", dir.to_str().unwrap())],
            dir.to_str().unwrap(),
        );
        let paths = Paths::new(host);
        let with = Table {
            version: "5.10.0".into(),
            contracts: jsonio::loads(r#"{"t": [{"wer": "HH", "was": "Standing", "wieviel": [200, 800]}]}"#)
                .unwrap()
                .as_object()
                .unwrap()
                .clone(),
            tiers: jsonio::loads(r#"{"t": [200, 400, 800]}"#).unwrap().as_object().unwrap().clone(),
            ..Table::default()
        };
        assert!(save(&paths, &with));
        assert_eq!(load(&paths), with);
        let without = Table { tiers: Map::new(), ..with };
        assert!(save(&paths, &without));
        let text = std::fs::read_to_string(paths.app_file(CACHE_FILE)).unwrap();
        assert!(!text.contains("stufen"), "an empty list is not written: {text}");
        assert_eq!(load(&paths), without);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lines_from_the_table() {
        let table = Table {
            contracts: jsonio::loads(
                r#"{"k_title": [{"wer": "Headhunters", "was": "Standing", "wieviel": 50}, {"wer": "", "was": "Rep", "wieviel": 5}]}"#,
            )
            .unwrap()
            .as_object()
            .unwrap()
            .clone(),
            regions: vec![("k_title".into(), Value::str("Pyro (Bloom)"))],
            ..Table::default()
        };
        assert_eq!(line(&table, "@K_Title", "Ruf", "?"), "# Ruf: Headhunters +50 Standing, +5 Rep");
        assert_eq!(region_line(&table, "K_TITLE", "Region"), "# Region: Pyro (Bloom)");
        assert_eq!(line(&table, "other", "Ruf", "?"), "");
        assert!(same_build("4.10.1-live.1", "4.10.1"));
        assert!(!same_build("4.10.10-live.1", "4.10.1"));
    }
}
