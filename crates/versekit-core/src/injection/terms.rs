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

//! The terms of a contract the notes name for every contract: cooldowns, buy-in, whether it can be shared and taken
//! again. One [`Terms`] per contract of the game data; [`summarize`] joins the contracts of one title into the table
//! part `angaben` of `auftragsruf.json`, [`lines`] writes an entry of it.
//!
//! An entry holds a number as a number when every contract of the title that states it states the same, as
//! `[min, max]` when they differ; a contract without it adds no 0. A yes or no only when they all agree. A cooldown of
//! 0 is no cooldown.

use super::extra_rank::{self, ExtraRank};
use super::reputation::key;
use super::texts::{Words, group_digits};
use crate::jsonio::{Map, Value};

/// What the game data state of one contract.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Terms {
    /// The personal cooldown in minutes, `None` when the contract has none.
    pub cooldown: Option<i64>,
    /// How far the personal cooldown may vary either way, in minutes.
    pub cooldown_spread: Option<i64>,
    /// The cooldown after abandoning it, in minutes.
    pub abandoned: Option<i64>,
    /// How far that cooldown may vary either way, in minutes.
    pub abandoned_spread: Option<i64>,
    /// What it costs to take it (aUEC).
    pub buy_in: Option<i64>,
    pub shareable: Option<bool>,
    /// Whether it can be taken again after abandoning it, and after failing it.
    pub again_abandoned: Option<bool>,
    pub again_failed: Option<bool>,
    /// The text key of its description.
    pub description: Option<String>,
    /// The lowest and the highest rank that get it: name and the reputation it starts at.
    pub lowest: Option<(String, i64)>,
    pub highest: Option<(String, i64)>,
    /// The payout in aUEC where the game data state it as a fixed amount; `None` for a payout the game computes.
    pub reward: Option<i64>,
    /// The payout in aUEC scmdb's file lists for the contract (`rewardUEC`): a base value of a payout the game may
    /// compute, no fixed amount.
    pub reward_base: Option<i64>,
    /// The English name of the faction that gives the contract, where the game data name one.
    pub giver: Option<String>,
    /// The English name of a rank the contract asks for that is on no reputation scale any more: nobody can get it.
    pub rank_gone: Option<String>,
    /// Whether the game data switch the personal cooldown on (`hasPersonalCooldown`); `None` where they do not say.
    pub personal: Option<bool>,
    /// The reputation scale of its ranks, by the id of the scale in lower case.
    pub ladder: Option<String>,
    /// Ranks asked for on top of the lowest one, with a guild or on another scale.
    pub also: Vec<ExtraRank>,
}

/// The field of an entry with the number of titles the starter contracts of the title open.
pub const STARTER: &str = "start";

/// The field of an entry that is `true` where the game data switch the personal cooldown of every contract of the
/// title off: it has none, which is not the same as none being known.
pub const NO_COOLDOWN: &str = "ohne_warte";

/// The field of an entry with the reputation scale the ranks of every contract of the title are on.
pub const LADDER: &str = "leiter";

/// `raw` as the name of a rank a player can read: `None` for an empty one and for the record name the game data give a
/// rank without a name of its own.
pub fn rank_name(raw: &str) -> Option<&str> {
    (!raw.is_empty() && !raw.starts_with("ReputationStanding_")).then_some(raw)
}

/// A rank without a name, by the reputation it starts at.
pub fn unnamed_rank(reputation: i128, words: &Words) -> String {
    if reputation < 0 {
        words.rep_below.to_string()
    } else {
        words.rep_from.replace("{n}", &group_digits(reputation, words.separator))
    }
}

/// A rank as a page shows it: by its name, else by the reputation it starts at; `None` where neither is known.
pub fn rank_label(raw: &str, reputation: Option<i64>) -> Option<String> {
    if let Some(name) = rank_name(raw) {
        return Some(name.to_string());
    }
    let game_language = match crate::language::current() {
        crate::language::Lang::De => "german_(germany)",
        crate::language::Lang::En => "english",
    };
    reputation.map(|points| unnamed_rank(i128::from(points), &super::texts::words_for(game_language, true)))
}

/// How long until a contract can be taken again and whether it can, as an entry states it. The lines of the notes and
/// the contract finder both read it from here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Waits {
    /// The personal cooldown in minutes, `low` to `high`.
    pub cooldown: Option<(i64, i64)>,
    pub cooldown_spread: Option<i64>,
    /// The game data switch the personal cooldown off.
    pub none: bool,
    /// The cooldown after abandoning it, in minutes.
    pub abandoned: Option<(i64, i64)>,
    pub abandoned_spread: Option<i64>,
    /// Whether it can be taken again after abandoning it, and after failing it.
    pub again_abandoned: Option<bool>,
    pub again_failed: Option<bool>,
}

impl Waits {
    /// The waits of an entry of the table part `angaben`.
    pub fn of(entry: &Map) -> Waits {
        let span = |name: &str| {
            let numbers: Vec<i64> = match get(entry, name)? {
                Value::Array(list) if !list.is_empty() => {
                    list.iter().map(|v| number(v).and_then(|n| i64::try_from(n).ok())).collect::<Option<_>>()?
                }
                other => vec![i64::try_from(number(other)?).ok()?],
            };
            Some((numbers.iter().copied().min()?, numbers.iter().copied().max()?))
        };
        let spread = |name: &str| get(entry, name).and_then(number).and_then(|n| i64::try_from(n).ok());
        Waits {
            cooldown: span("warte"),
            cooldown_spread: spread("warte_streuung"),
            none: flag(entry, NO_COOLDOWN) == Some(true),
            abandoned: span("warte_abbruch"),
            abandoned_spread: spread("warte_abbruch_streuung"),
            again_abandoned: flag(entry, "wieder_abbruch"),
            again_failed: flag(entry, "wieder_fehlschlag"),
        }
    }

    /// `45 minutes (±5)`.
    fn time(span: (i64, i64), spread: Option<i64>, words: &Words) -> String {
        let digits = |n: i64| group_digits(i128::from(n), words.separator);
        let (low, high) = span;
        let amount = if low == high { digits(high) } else { format!("{}–{}", digits(low), digits(high)) };
        let unit = if low == 1 && high == 1 { words.minute } else { words.minutes };
        let spread = spread.map_or_else(String::new, |s| format!(" (±{})", digits(s)));
        format!("{amount} {unit}{spread}")
    }

    /// `Cooldown: 45 minutes`, where there is a personal cooldown.
    pub fn cooldown_line(&self, words: &Words) -> Option<String> {
        self.cooldown.map(|span| format!("{}: {}", words.cooldown, Self::time(span, self.cooldown_spread, words)))
    }

    /// `Cooldown after abandoning: 1 minute (±1)`.
    pub fn abandoned_line(&self, words: &Words) -> Option<String> {
        self.abandoned
            .map(|span| format!("{}: {}", words.cooldown_abandoned, Self::time(span, self.abandoned_spread, words)))
    }

    /// `Again: after abandoning No, after failing No`.
    pub fn again_line(&self, words: &Words) -> Option<String> {
        let again: Vec<String> =
            [(words.after_abandoning, self.again_abandoned), (words.after_failing, self.again_failed)]
                .into_iter()
                .filter_map(|(when, value)| {
                    value.map(|yes| format!("{when} {}", if yes { words.yes } else { words.no }))
                })
                .collect();
        (!again.is_empty()).then(|| format!("{}: {}", words.again, again.join(", ")))
    }
}

/// The field of an entry with the faction that gives every contract of the title.
pub const GIVER: &str = "auftraggeber";

/// The field of an entry with the lowest payout scmdb lists for the title, where the game data state no fixed one.
pub const REWARD_BASE: &str = "belohnung_ca";

/// The field of an entry with the rank no player can reach any more, where that is so for every contract of the title.
pub const RANK_GONE: &str = "rang_weg";

/// `own` (the terms of the game data by title key) with the base payouts of `theirs` (the terms of scmdb's file):
/// an entry of `own` that has no `belohnung` and no `belohnung_ca` gets the `belohnung_ca` of the same title in
/// `theirs`. Nothing else of `theirs` is taken, and no entry is added: a title the game data have no terms for stays
/// without.
pub fn with_base_rewards(own: Map, theirs: &Map) -> Map {
    own.into_iter()
        .map(|(title, value)| {
            let Value::Object(mut entry) = value else { return (title, value) };
            let has = |entry: &Map, name: &str| entry.iter().any(|(k, _)| k == name);
            if !has(&entry, "belohnung")
                && !has(&entry, REWARD_BASE)
                && let Some(Value::Object(other)) = theirs.iter().find(|(k, _)| *k == title).map(|(_, v)| v)
                && let Some((_, base)) = other.iter().find(|(k, _)| k == REWARD_BASE)
            {
                entry.push((REWARD_BASE.to_string(), base.clone()));
            }
            (title, Value::Object(entry))
        })
        .collect()
}

/// The entries of `contracts` (title key as the game data name it, terms) by title key without `@` in lower case, in
/// the order the titles first occur; every title has one, an empty one when nothing is known of it.
pub fn summarize(contracts: &[(String, Terms)]) -> Map {
    let mut grouped: Vec<(String, Vec<&Terms>)> = Vec::new();
    for (title, terms) in contracts {
        let title = key(title);
        if title.is_empty() {
            continue;
        }
        match grouped.iter_mut().find(|(known, _)| *known == title) {
            Some((_, list)) => list.push(terms),
            None => grouped.push((title, vec![terms])),
        }
    }
    grouped.into_iter().map(|(title, list)| (title, Value::Object(entry_of(&list)))).collect()
}

fn entry_of(list: &[&Terms]) -> Map {
    let mut entry = Map::new();
    // The rank of the easiest variant, and the highest rank any variant still takes.
    let lowest = list.iter().filter_map(|t| t.lowest.as_ref()).min_by_key(|(_, rep)| *rep);
    let highest = list.iter().filter_map(|t| t.highest.as_ref()).max_by_key(|(_, rep)| *rep);
    for ((rank_name, rep_name), found) in [(("rang", "rep"), lowest), (("rang_max", "rep_max"), highest)] {
        if let Some((rank, rep)) = found {
            entry.push((rank_name.to_string(), Value::str(rank)));
            entry.push((rep_name.to_string(), Value::int(*rep)));
        }
    }
    // A rank asked beside goes with the lowest rank of its variant: known ones are those of all variants that can be
    // had at the lowest rank shown; an unknown condition of any variant stands.
    let needs = |t: &&Terms| t.lowest.as_ref().map_or(0, |(_, rep)| *rep);
    let least = lowest.map_or(0, |(_, rep)| *rep);
    let easiest: Vec<&[ExtraRank]> = list.iter().filter(|t| needs(t) <= least).map(|t| t.also.as_slice()).collect();
    let mut also = extra_rank::common(&easiest);
    for unknown in list.iter().flat_map(|t| &t.also).filter(|extra| extra.unknown) {
        if !also.contains(unknown) {
            also.push(unknown.clone());
        }
    }
    if !also.is_empty() {
        entry.push((extra_rank::FIELD.to_string(), extra_rank::write(&also)));
    }
    let numbers = [
        ("warte", list.iter().map(|t| t.cooldown).collect::<Vec<_>>()),
        ("warte_abbruch", list.iter().map(|t| t.abandoned).collect()),
        ("buyin", list.iter().map(|t| t.buy_in).collect()),
    ];
    for (name, values) in numbers {
        // Only the variants that state the value: one without it is no 0 in the span.
        let values: Vec<i64> = values.into_iter().flatten().filter(|v| *v > 0).collect();
        let (Some(&low), Some(&high)) = (values.iter().min(), values.iter().max()) else { continue };
        let value = if low == high { Value::int(high) } else { Value::Array(vec![Value::int(low), Value::int(high)]) };
        entry.push((name.to_string(), value));
        // The largest spread of the variants that have this cooldown at all.
        let spread = match name {
            "warte" => list.iter().filter(|t| t.cooldown.unwrap_or(0) > 0).filter_map(|t| t.cooldown_spread).max(),
            "warte_abbruch" => {
                list.iter().filter(|t| t.abandoned.unwrap_or(0) > 0).filter_map(|t| t.abandoned_spread).max()
            }
            _ => None,
        };
        if let Some(spread) = spread.filter(|s| *s > 0) {
            entry.push((format!("{name}_streuung"), Value::int(spread)));
        }
    }
    // The payout only where every contract of the title states a fixed one: a computed one has no amount.
    let rewards: Option<Vec<i64>> = list.iter().map(|t| t.reward).collect();
    if let Some(rewards) = rewards.filter(|r| !r.is_empty()) {
        let (low, high) = (rewards.iter().min().copied().unwrap_or(0), rewards.iter().max().copied().unwrap_or(0));
        let value = if low == high { Value::int(high) } else { Value::Array(vec![Value::int(low), Value::int(high)]) };
        entry.push(("belohnung".to_string(), value));
    }
    // The base value of scmdb only where every contract of the title lists one: its lowest, which the title pays at
    // least (the game may compute more).
    let bases: Option<Vec<i64>> = list.iter().map(|t| t.reward_base.filter(|b| *b > 0)).collect();
    if let Some(low) = bases.and_then(|b| b.into_iter().min()) {
        entry.push((REWARD_BASE.to_string(), Value::int(low)));
    }
    let flags = [
        ("teilbar", list.iter().map(|t| t.shareable).collect::<Vec<_>>()),
        ("wieder_abbruch", list.iter().map(|t| t.again_abandoned).collect()),
        ("wieder_fehlschlag", list.iter().map(|t| t.again_failed).collect()),
    ];
    for (name, values) in flags {
        if let Some(Some(first)) = values.first()
            && values.iter().all(|v| *v == Some(*first))
        {
            entry.push((name.to_string(), Value::Bool(*first)));
        }
    }
    // Only where every contract of the title asks for such a rank: with one open way the title can still be had.
    if let Some(first) = list.first().and_then(|t| t.rank_gone.as_deref())
        && list.iter().all(|t| t.rank_gone.is_some())
    {
        entry.push((RANK_GONE.to_string(), Value::str(first)));
    }
    // The giver only where every contract of the title names the same one.
    if let Some(Some(first)) = list.first().map(|t| t.giver.as_deref())
        && list.iter().all(|t| t.giver.as_deref() == Some(first))
    {
        entry.push((GIVER.to_string(), Value::str(first)));
    }
    if list.iter().all(|t| t.personal == Some(false)) {
        entry.push((NO_COOLDOWN.to_string(), Value::Bool(true)));
    }
    if let Some(Some(first)) = list.first().map(|t| t.ladder.as_deref())
        && list.iter().all(|t| t.ladder.as_deref() == Some(first))
    {
        entry.push((LADDER.to_string(), Value::str(first)));
    }
    let mut texts: Vec<Value> = Vec::new();
    for text in list.iter().filter_map(|t| t.description.as_deref()).map(key).filter(|t| !t.is_empty()) {
        if !texts.iter().any(|known| known.as_str() == Some(text.as_str())) {
            texts.push(Value::Str(text));
        }
    }
    texts.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    if !texts.is_empty() {
        entry.push(("texte".to_string(), Value::Array(texts)));
    }
    entry
}

fn number(value: &Value) -> Option<i128> {
    super::texts::py_int(Some(value))
}

/// `45` or `30–45`, with the digit groups of the language.
fn amount(value: &Value, words: &Words) -> Option<String> {
    match value {
        Value::Array(list) if !list.is_empty() => {
            let all: Option<Vec<i128>> = list.iter().map(number).collect();
            let all = all?;
            let (low, high) = (all.iter().copied().min()?, all.iter().copied().max()?);
            Some(if low == high {
                group_digits(low, words.separator)
            } else {
                format!("{}–{}", group_digits(low, words.separator), group_digits(high, words.separator))
            })
        }
        other => number(other).map(|n| group_digits(n, words.separator)),
    }
}

fn get<'a>(entry: &'a Map, name: &str) -> Option<&'a Value> {
    entry.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn flag(entry: &Map, name: &str) -> Option<bool> {
    match get(entry, name) {
        Some(Value::Bool(value)) => Some(*value),
        _ => None,
    }
}

/// The payout an entry states: a fixed one as it is, a span `[min, max]` and the base value of scmdb (`belohnung_ca`)
/// as their lowest amount behind "ca."; `None` where it states none.
fn payout(entry: &Map, words: &Words) -> Option<String> {
    let digits = |n: i128| group_digits(n, words.separator);
    let about = |n: i128| format!("{} {}", words.approx, digits(n));
    match get(entry, "belohnung") {
        Some(Value::Array(pair)) if pair.len() == 2 => {
            let (a, b) = (number(&pair[0])?, number(&pair[1])?);
            Some(about(a.min(b)))
        }
        Some(other) => number(other).filter(|n| *n > 0).map(digits),
        None => get(entry, REWARD_BASE).and_then(number).filter(|n| *n > 0).map(about),
    }
}

/// The payout line of an entry that states only a base value (`belohnung_ca`, no `belohnung`), for a blueprint
/// block whose contract states no payout of its own; empty otherwise.
pub fn base_payout(entry: &Map, words: &Words) -> Vec<String> {
    if get(entry, "belohnung").is_some() {
        return Vec::new();
    }
    payout(entry, words).map(|text| format!("# {}: {text} aUEC", words.payout)).into_iter().collect()
}

/// The lines of an entry, each `# …` (the ranks marked like in the blueprint block). `skip_known` leaves out the
/// ranks, the cooldown and whether it can be shared, which the blueprint block names already. The lowest rank is
/// named only when it needs reputation.
pub fn lines(entry: &Map, words: &Words, skip_known: bool) -> Vec<String> {
    let mut out = Vec::new();
    let yes_no = |value: bool| if value { words.yes } else { words.no };
    let rank = |name_field: &str, rep_field: &str, label: &str, needs_some: bool| {
        let rank = get(entry, name_field).and_then(Value::as_str).filter(|r| !r.is_empty())?;
        let rep = get(entry, rep_field).and_then(number)?;
        (!needs_some || rep > 0).then(|| match rank_name(rank) {
            Some(rank) => format!("<EM4># {label}: {rank} ({} XP)</EM4>", group_digits(rep, words.separator)),
            None => format!("<EM4># {label}: {}</EM4>", unnamed_rank(rep, words)),
        })
    };
    if !skip_known {
        out.extend(rank("rang", "rep", words.rep_min, true));
        out.extend(rank("rang_max", "rep_max", words.rep_max, false));
    }
    // Also in a blueprint block, whose lines name the contract's own rank only.
    out.extend(extra_rank::read(get(entry, extra_rank::FIELD)).iter().map(|extra| extra.line(words)));
    // Also in a blueprint block, which names ranks but not that one of them is gone.
    if let Some(gone) = get(entry, RANK_GONE).and_then(Value::as_str).filter(|r| !r.is_empty()) {
        out.push(match rank_name(gone) {
            Some(gone) => format!("<EM4># {}: {gone}</EM4>", words.rank_gone),
            None => format!("<EM4># {}</EM4>", words.rank_gone),
        });
    }
    let waits = Waits::of(entry);
    if !skip_known && let Some(line) = waits.cooldown_line(words) {
        out.push(format!("# {line}"));
    }
    if let Some(line) = waits.abandoned_line(words) {
        out.push(format!("# {line}"));
    }
    if !skip_known && let Some(text) = payout(entry, words) {
        out.push(format!("# {}: {text} aUEC", words.payout));
    }
    if let Some(text) = get(entry, "buyin").and_then(|v| amount(v, words)) {
        out.push(format!("# {}: {text} aUEC", words.buy_in));
    }
    if !skip_known && let Some(value) = flag(entry, "teilbar") {
        out.push(format!("# {}: {}", words.shareable, yes_no(value)));
    }
    if let Some(line) = waits.again_line(words) {
        out.push(format!("# {line}"));
    }
    out
}

/// The entry of a title key (with or without `@`, in any case).
pub fn entry_for<'a>(table: &'a Map, title: &str) -> Option<&'a Map> {
    let wanted = key(title);
    table.iter().find(|(k, _)| *k == wanted).and_then(|(_, v)| v.as_object())
}

/// Description key (lower case) → every title key whose entry names it, in the order of the table.
pub fn by_description(table: &Map) -> std::collections::HashMap<String, Vec<String>> {
    let mut found: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for (title, entry) in table {
        if let Some(Value::Array(texts)) = entry.as_object().and_then(|e| get(e, "texte")) {
            for text in texts.iter().filter_map(Value::as_str) {
                found.entry(text.to_string()).or_default().push(title.clone());
            }
        }
    }
    found
}

/// What `of` gives for every title of `titles` when it gives the same for all, else the empty value: a description
/// several titles share tells only what holds for each of them.
pub fn agreed<T: PartialEq + Default>(titles: &[String], of: impl Fn(&str) -> T) -> T {
    let Some((first, rest)) = titles.split_first() else { return T::default() };
    let value = of(first);
    if rest.iter().all(|title| of(title) == value) { value } else { T::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::injection::texts::words_for;
    use crate::jsonio;

    fn terms(cooldown: Option<i64>, buy_in: Option<i64>, shareable: Option<bool>, text: &str) -> Terms {
        Terms {
            cooldown,
            cooldown_spread: None,
            abandoned: Some(1),
            abandoned_spread: None,
            buy_in,
            shareable,
            again_abandoned: Some(true),
            again_failed: Some(false),
            description: Some(text.to_string()),
            lowest: None,
            highest: None,
            reward: None,
            reward_base: None,
            giver: None,
            rank_gone: None,
            personal: None,
            ladder: None,
            also: Vec::new(),
        }
    }

    /// The block of a contract names a rank asked for beside its own after that one, also in a blueprint block, in the
    /// language of the game.
    #[test]
    fn an_extra_rank_is_a_line_of_the_block() {
        let extra = ExtraRank {
            who: "Interstellar Transport Guild".into(),
            rank: "Sr. Contractor".into(),
            reputation: 2_600,
            ..ExtraRank::default()
        };
        let needs = Terms { lowest: Some(("Junior".into(), 500)), also: vec![extra], ..Terms::default() };
        let table = summarize(&[("t".into(), needs)]);
        let entry = entry_for(&table, "t").unwrap();
        let german = words_for("german_(germany)", true);
        let english = words_for("english", true);
        let second = "<EM4># Zusätzlich nötig: Interstellar Transport Guild: Sr. Contractor (2.600 Ruf)</EM4>";
        assert_eq!(lines(entry, &german, false), ["<EM4># Min. Reputation: Junior (500 XP)</EM4>", second]);
        assert_eq!(lines(entry, &german, true), [second]);
        assert_eq!(
            lines(entry, &english, true),
            ["<EM4># Also needed: Interstellar Transport Guild: Sr. Contractor (2,600 reputation)</EM4>"]
        );
    }

    /// Of the variants of a title a rank asked beside goes with the lowest rank shown; an unknown condition of any
    /// variant stands.
    #[test]
    fn the_rank_beside_goes_with_the_lowest_rank_shown() {
        let extra = |rank: &str, unknown: bool| ExtraRank {
            who: "Guild".into(),
            rank: rank.into(),
            reputation: 100,
            unknown,
            ..ExtraRank::default()
        };
        let variant =
            |rank: i64, also: Vec<ExtraRank>| Terms { lowest: Some(("R".into(), rank)), also, ..Terms::default() };
        let also = |table: &Map| {
            let entry = entry_for(table, "t").cloned().unwrap_or_default();
            extra_rank::read(get(&entry, extra_rank::FIELD))
        };
        let easiest_asks = summarize(&[
            ("t".into(), variant(500, vec![extra("Junior", false)])),
            ("t".into(), variant(900, Vec::new())),
        ]);
        assert_eq!(also(&easiest_asks), [extra("Junior", false)], "the variant shown asks for it");
        let easiest_free = summarize(&[
            ("t".into(), variant(500, Vec::new())),
            ("t".into(), variant(900, vec![extra("Junior", false), extra("Odd", true)])),
        ]);
        assert_eq!(also(&easiest_free), [extra("Odd", true)]);
    }

    /// The giver stands only where every contract of the title names the same one.
    /// A title carries the removed rank only where every contract of it asks for one; the notes say so, also in a
    /// blueprint block.
    #[test]
    fn a_title_is_out_of_reach_only_where_every_contract_asks_for_a_removed_rank() {
        let gone = |rank: Option<&str>| Terms { rank_gone: rank.map(str::to_string), ..Terms::default() };
        let table = summarize(&[
            ("all".into(), gone(Some("Head Contractor"))),
            ("all".into(), gone(Some("Elite Contractor"))),
            ("one_open".into(), gone(Some("Head Contractor"))),
            ("one_open".into(), gone(None)),
        ]);
        let entry = |title: &str| entry_for(&table, title).cloned().unwrap_or_default();
        assert_eq!(get(&entry("all"), RANK_GONE), Some(&Value::str("Head Contractor")));
        assert_eq!(get(&entry("one_open"), RANK_GONE), None);
        for skip_known in [false, true] {
            let found = lines(&entry("all"), &super::super::texts::GERMAN, skip_known);
            assert_eq!(found, ["<EM4># Rang nicht erreichbar: Head Contractor</EM4>"], "{skip_known}");
        }
    }

    #[test]
    fn the_giver_stands_only_where_every_contract_names_the_same() {
        let given = |giver: Option<&str>| Terms { giver: giver.map(str::to_string), ..Terms::default() };
        let table = summarize(&[
            ("one".into(), given(Some("Headhunters"))),
            ("same".into(), given(Some("Bit Zeros"))),
            ("same".into(), given(Some("Bit Zeros"))),
            ("two".into(), given(Some("Bit Zeros"))),
            ("two".into(), given(Some("Dead Saints"))),
            ("part".into(), given(Some("Bit Zeros"))),
            ("part".into(), given(None)),
            ("none".into(), given(None)),
        ]);
        let giver = |title: &str| {
            entry_for(&table, title).and_then(|e| get(e, GIVER)).and_then(Value::as_str).map(str::to_string)
        };
        assert_eq!(giver("one").as_deref(), Some("Headhunters"));
        assert_eq!(giver("same").as_deref(), Some("Bit Zeros"));
        assert_eq!(giver("two"), None, "two givers name none");
        assert_eq!(giver("part"), None, "a contract without a giver leaves the title without one");
        assert_eq!(giver("none"), None);
    }

    /// A variant without a cooldown adds no 0 to the span of those that have one.
    #[test]
    fn a_missing_value_is_no_zero_in_the_span() {
        let table = summarize(&[
            ("t".into(), Terms { cooldown: Some(45), buy_in: Some(500), ..Terms::default() }),
            ("t".into(), Terms { cooldown: None, buy_in: Some(900), ..Terms::default() }),
        ]);
        assert_eq!(
            jsonio::dumps(&Value::Object(entry_for(&table, "t").unwrap().clone()), None, false),
            r#"{"warte": 45, "buyin": [500, 900]}"#
        );
    }

    /// The cooldown as a list (`[15, 30]`, one entry, several) reads as a span of least to most in the block.
    #[test]
    fn a_cooldown_stated_as_a_list_is_told_as_a_span() {
        let de = words_for("german_(germany)", true);
        let cooldown_line = |text: &str| {
            let value = jsonio::loads(text).expect("json");
            lines(value.as_object().expect("object"), &de, false).into_iter().find(|l| l.contains("Minut"))
        };
        assert!(cooldown_line(r#"{"warte": [15, 30]}"#).is_some_and(|l| l.contains("15–30")), "pair");
        assert!(cooldown_line(r#"{"warte": [20]}"#).is_some_and(|l| l.contains("20") && !l.contains('–')), "one entry");
        assert!(cooldown_line(r#"{"warte": [30, 15, 45]}"#).is_some_and(|l| l.contains("15–45")), "three entries");
    }

    /// The block of a contract without blueprints names the payout: a fixed one plain, a base value of scmdb or a span
    /// behind "ca."; no payout, no line; the blueprint block (`skip_known`) leaves it to its own `uec` line.
    #[test]
    fn the_payout_line_is_plain_where_fixed_and_approximate_where_it_is_only_a_guide() {
        let entry = |text: &str| {
            let value = jsonio::loads(text).expect("json");
            value.as_object().cloned().expect("object")
        };
        let de = words_for("german_(germany)", true);
        let en = words_for("english", true);
        let line = |text: &str, words: &Words, skip: bool| {
            lines(&entry(text), words, skip).into_iter().find(|l| l.contains("aUEC") && !l.contains("uy-in"))
        };
        assert_eq!(line(r#"{"belohnung": 134500}"#, &de, false).as_deref(), Some("# Belohnung: 134.500 aUEC"));
        assert_eq!(line(r#"{"belohnung_ca": 34000}"#, &de, false).as_deref(), Some("# Belohnung: ca. 34.000 aUEC"));
        assert_eq!(line(r#"{"belohnung_ca": 34000}"#, &en, false).as_deref(), Some("# Payout: approx. 34,000 aUEC"));
        assert_eq!(line(r#"{"belohnung": [1000, 3000]}"#, &de, false).as_deref(), Some("# Belohnung: ca. 1.000 aUEC"));
        assert_eq!(
            line(r#"{"belohnung": 5000, "belohnung_ca": 100}"#, &de, false).as_deref(),
            Some("# Belohnung: 5.000 aUEC")
        );
        assert_eq!(line(r#"{"warte": 15}"#, &de, false), None, "no payout, no line");
        assert_eq!(line(r#"{"belohnung_ca": 34000}"#, &de, true), None, "the blueprint block has its own line");
    }

    /// A fixed payout stands in the entry; a title with a computed one, or with both, has none.
    #[test]
    fn the_payout_stands_only_where_it_is_fixed() {
        let paid = |reward: Option<i64>| Terms { reward, ..Terms::default() };
        let table = summarize(&[
            ("fixed".into(), paid(Some(134_500))),
            ("computed".into(), paid(None)),
            ("mixed".into(), paid(Some(40_000))),
            ("mixed".into(), paid(None)),
            ("tiers".into(), paid(Some(1_000))),
            ("tiers".into(), paid(Some(3_000))),
        ]);
        let reward = |title: &str| {
            entry_for(&table, title).and_then(|e| e.iter().find(|(k, _)| k == "belohnung")).map(|(_, v)| v.clone())
        };
        assert_eq!(reward("fixed"), Some(Value::int(134_500)));
        assert_eq!(reward("computed"), None);
        assert_eq!(reward("mixed"), None);
        assert_eq!(reward("tiers"), Some(Value::Array(vec![Value::int(1_000), Value::int(3_000)])));
    }

    /// The base payout of scmdb is the lowest of the variants and stands only where every variant lists one; the
    /// game data's entry takes it only where it has no payout of its own.
    #[test]
    fn the_base_payout_of_scmdb_is_the_lowest_and_joins_only_an_entry_without_a_payout() {
        let base = |reward_base: Option<i64>| Terms { reward_base, ..Terms::default() };
        let theirs = summarize(&[
            ("spread".into(), base(Some(34_000))),
            ("spread".into(), base(Some(37_750))),
            ("gap".into(), base(Some(5_000))),
            ("gap".into(), base(None)),
            ("fixed".into(), base(Some(9_000))),
            ("only_theirs".into(), base(Some(1_000))),
        ]);
        let own = summarize(&[
            ("spread".into(), Terms { cooldown: Some(15), ..Terms::default() }),
            ("gap".into(), Terms { cooldown: Some(15), ..Terms::default() }),
            ("fixed".into(), Terms { reward: Some(100), ..Terms::default() }),
            ("computed".into(), Terms { cooldown: Some(15), ..Terms::default() }),
        ]);
        let joined = with_base_rewards(own, &theirs);
        let field = |title: &str, name: &str| {
            entry_for(&joined, title).and_then(|e| e.iter().find(|(k, _)| k == name)).map(|(_, v)| v.clone())
        };
        assert_eq!(field("spread", REWARD_BASE), Some(Value::int(34_000)), "the lowest of the variants");
        assert_eq!(field("gap", REWARD_BASE), None, "a variant without a base value leaves none");
        assert_eq!(field("fixed", REWARD_BASE), None, "a fixed payout needs no base value");
        assert_eq!(field("fixed", "belohnung"), Some(Value::int(100)));
        assert_eq!(field("computed", REWARD_BASE), None, "scmdb lists nothing for it");
        assert!(entry_for(&joined, "only_theirs").is_none(), "no entry is added for a title the game data lack");
    }

    #[test]
    fn the_ranks_are_the_lowest_and_the_highest_of_the_variants() {
        let tier = |low: i64, high: i64| Terms {
            lowest: Some((format!("R{low}"), low)),
            highest: Some((format!("R{high}"), high)),
            ..Terms::default()
        };
        let table =
            summarize(&[("t".into(), tier(800, 5000)), ("t".into(), tier(0, 95250)), ("t".into(), tier(2200, 9000))]);
        let entry = entry_for(&table, "t").unwrap();
        assert_eq!(
            jsonio::dumps(&Value::Object(entry.clone()), None, false),
            r#"{"rang": "R0", "rep": 0, "rang_max": "R95250", "rep_max": 95250}"#
        );
        // A lowest rank without reputation is not named; the blueprint block names both itself.
        assert_eq!(
            lines(entry, &words_for("german_(germany)", true), false),
            ["<EM4># Max. Reputation: R95250 (95.250 XP)</EM4>"]
        );
        assert!(lines(entry, &words_for("english", true), true).is_empty());
        let needs = summarize(&[("n".into(), tier(800, 5000))]);
        assert_eq!(
            lines(entry_for(&needs, "n").unwrap(), &words_for("english", true), false),
            ["<EM4># Min. reputation: R800 (800 XP)</EM4>", "<EM4># Max. reputation: R5000 (5,000 XP)</EM4>"]
        );
    }

    #[test]
    fn the_contracts_of_a_title_are_one_entry() {
        let table = summarize(&[
            (
                "@TestGang_Raid_E_title_001".into(),
                terms(Some(45), Some(13500), Some(false), "@TestGang_Raid_E_desc_001"),
            ),
            ("other_title".into(), terms(Some(30), None, Some(true), "other_desc")),
            ("other_title".into(), terms(Some(45), None, Some(false), "other_desc_002")),
            ("".into(), terms(Some(5), None, None, "x")),
            ("nothing_title".into(), Terms::default()),
        ]);
        assert_eq!(
            jsonio::dumps(&Value::Object(table.clone()), None, false),
            concat!(
                r#"{"testgang_raid_e_title_001": {"warte": 45, "warte_abbruch": 1, "buyin": 13500, "teilbar": false, "#,
                r#""wieder_abbruch": true, "wieder_fehlschlag": false, "texte": ["testgang_raid_e_desc_001"]}, "#,
                r#""other_title": {"warte": [30, 45], "warte_abbruch": 1, "wieder_abbruch": true, "wieder_fehlschlag": false, "#,
                r#""texte": ["other_desc", "other_desc_002"]}, "nothing_title": {}}"#
            )
        );
        assert_eq!(by_description(&table).get("other_desc_002"), Some(&vec!["other_title".to_string()]));
        assert!(entry_for(&table, "@TESTGANG_RAID_E_TITLE_001").is_some());
    }

    /// A cooldown after abandoning that spans variants stands as a span with its spread; a title whose variants
    /// state no "can be taken again after abandoning" names only the flag it has.
    #[test]
    fn a_span_for_the_cooldown_after_abandoning_and_a_missing_flag() {
        let variant = |abandoned: i64| Terms {
            abandoned: Some(abandoned),
            abandoned_spread: Some(1),
            again_abandoned: None,
            again_failed: Some(false),
            ..Terms::default()
        };
        let table = summarize(&[("t".into(), variant(1)), ("t".into(), variant(60))]);
        let entry = entry_for(&table, "t").unwrap();
        assert_eq!(
            jsonio::dumps(&Value::Object(entry.clone()), None, false),
            r#"{"warte_abbruch": [1, 60], "warte_abbruch_streuung": 1, "wieder_fehlschlag": false}"#
        );
        assert_eq!(
            lines(entry, &words_for("english", true), false),
            ["# Cooldown after abandoning: 1–60 minutes (±1)", "# Can be taken again: after failing No"]
        );
        assert_eq!(
            lines(entry, &words_for("german_(germany)", true), false),
            ["# Wartezeit nach Abbruch: 1–60 Minuten (±1)", "# Wieder annehmbar: nach Fehlschlag Nein"]
        );
    }

    #[test]
    fn the_lines_in_both_languages() {
        let table = summarize(&[("t_title".into(), terms(Some(45), Some(13500), Some(false), "t_desc"))]);
        let entry = entry_for(&table, "t_title").unwrap();
        assert_eq!(
            lines(entry, &words_for("german_(germany)", true), false),
            [
                "# Wartezeit: 45 Minuten",
                "# Wartezeit nach Abbruch: 1 Minute",
                "# Einsatz (Buy-in): 13.500 aUEC",
                "# Mission teilbar: Nein",
                "# Wieder annehmbar: nach Abbruch Ja, nach Fehlschlag Nein",
            ]
        );
        assert_eq!(
            lines(entry, &words_for("english", true), true),
            [
                "# Cooldown after abandoning: 1 minute",
                "# Stake (buy-in): 13,500 aUEC",
                "# Can be taken again: after abandoning Yes, after failing No",
            ]
        );
        let range = summarize(&[
            ("r_title".into(), terms(Some(30), Some(1000), None, "r")),
            ("r_title".into(), terms(Some(1500), Some(2000), None, "r")),
        ]);
        assert_eq!(
            lines(entry_for(&range, "r_title").unwrap(), &words_for("english", true), false)[..2],
            ["# Cooldown: 30–1,500 minutes", "# Cooldown after abandoning: 1 minute",]
        );
    }
}
