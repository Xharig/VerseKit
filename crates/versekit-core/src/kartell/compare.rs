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

//! The own hangar against the hangar of the website, without the network. The preview of the page and the sync both
//! work on the one [`Comparison`] made here, and every number the page shows is counted by it.
//!
//! **Per ship type first.** The own hangar keeps one entry per type with its pieces, the website one entry per type
//! and way of acquiring. What counts is how many ships of the type each side has: the same ship as a pledge here and
//! without a way of acquiring there is one ship, not two.
//!
//! **Never removed without a question.** A side that has fewer ships of a type than both agreed on last time lost
//! them; that is a question to the member. Without an agreed number the side with fewer is filled up.
//!
//! **Never guessed.** A ship that fits no ship of the website, or several, is listed and left alone, and so is every
//! type it might be.

use std::collections::{BTreeMap, BTreeSet};

use crate::hangar::{self, field_text};
use crate::jsonio::Map;
use crate::kartell::data::{Acquisition, MOST, ShipType, WebEntry};
use crate::kartell::state::Agreed;
use crate::text::py_strip;

/// An entry of the own hangar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnShip {
    /// Its place among [`hangar::ships`].
    pub index: usize,
    pub name: String,
    pub maker: String,
    /// The internal name of the game data, where an import gave it.
    pub game_class: String,
    pub count: u32,
    pub acquisition: Acquisition,
    /// Whether it may go to the website: not a ship known from the Basetool only, and not a vehicle that comes with
    /// another ship.
    pub sent: bool,
}

/// The own ships as the sync sees them. Purchase data and equipment are not part of it.
pub fn own_ships(data: &Map) -> Vec<OwnShip> {
    let mut out = Vec::new();
    for (index, entry) in hangar::ships(data).into_iter().enumerate() {
        let name = py_strip(field_text(entry, "name")).to_string();
        if name.is_empty() {
            continue;
        }
        let maker = py_strip(field_text(entry, "hersteller"));
        let maker = if maker.is_empty() { py_strip(field_text(entry, "hkurz")) } else { maker };
        let origin = field_text(entry, "herkunft");
        out.push(OwnShip {
            index,
            name,
            maker: maker.to_string(),
            game_class: py_strip(field_text(entry, "kurz")).to_string(),
            count: u32::try_from(hangar::piece_count(entry)).unwrap_or(MOST).min(MOST),
            acquisition: match origin {
                hangar::PLEDGE => Acquisition::Pledge,
                hangar::INGAME => Acquisition::InGame,
                _ => Acquisition::Unknown,
            },
            sent: !matches!(origin, hangar::BASETOOL | hangar::CATALOG),
        });
    }
    out
}

/// The ship types of the website an own ship may be: one is a match, several are not. The internal name counts
/// first unless name and maker fit other types only, then the type it was matched to before, then name and maker.
fn candidates(ship: &OwnShip, types: &[ShipType], agreed: &BTreeMap<String, Agreed>) -> Vec<usize> {
    let only = |hits: Vec<usize>, narrower: &dyn Fn(&ShipType) -> bool| {
        let narrow: Vec<usize> = hits.iter().copied().filter(|i| narrower(&types[*i])).collect();
        if hits.len() > 1 && narrow.len() == 1 { narrow } else { hits }
    };
    let by_name = |t: &ShipType| hangar::same_type_name(&ship.name, &ship.maker, &t.name, &t.maker);
    let same_words = |t: &ShipType| hangar::slim(&ship.name) == hangar::slim(&t.name);
    if !ship.game_class.is_empty() {
        let by_class: Vec<usize> = types
            .iter()
            .enumerate()
            .filter(|(_, t)| t.game_class.eq_ignore_ascii_case(&ship.game_class))
            .map(|(i, _)| i)
            .collect();
        // Some exports give a variant the internal name of its plain sister (`ARGO_ATLS` for the ATLS GEO): a name
        // that fits other types only counts more than the internal name.
        let named = |t: &ShipType| !by_class.is_empty() && by_name(t);
        let by_other_name: Vec<usize> = types.iter().enumerate().filter(|(_, t)| named(t)).map(|(i, _)| i).collect();
        if !by_other_name.is_empty() && !by_other_name.iter().any(|i| by_class.contains(i)) {
            return only(by_other_name, &same_words);
        }
        if !by_class.is_empty() {
            return only(by_class, &by_name);
        }
    }
    let was = |t: &ShipType| {
        let own = agreed.get(&t.id).and_then(|a| a.own.as_ref());
        own.is_some_and(|(name, maker)| *name == ship.name && *maker == ship.maker)
    };
    if let [before] = types.iter().enumerate().filter(|(_, t)| was(t)).map(|(i, _)| i).collect::<Vec<_>>()[..] {
        return vec![before];
    }
    only(types.iter().enumerate().filter(|(_, t)| by_name(t)).map(|(i, _)| i).collect(), &same_words)
}

/// What is to be done for a ship type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Both sides have the same.
    Equal,
    /// The own hangar gets this many more.
    ToOwn(u32),
    /// The website gets this many more.
    ToWeb(u32),
    /// The own hangar lost ships since the last sync: the website is to follow only when the member says so.
    AskWeb,
    /// The website lost ships since the last sync: the own hangar is to follow only when the member says so.
    AskOwn,
    /// A ship here that never goes out ([`OwnShip::sent`]); the website does not have it.
    StaysHere,
    /// The member keeps the type out of the sync.
    LeftOut,
    /// The website does not take the ship.
    Refused,
}

/// What to do with `own` ships here and `web` ships there, when both had `agreed` last time.
pub fn step(own: u32, web: u32, agreed: Option<u32>) -> Step {
    let lost = |now: u32| agreed.is_some_and(|before| now < before);
    match own.cmp(&web) {
        std::cmp::Ordering::Equal => Step::Equal,
        std::cmp::Ordering::Less if lost(own) => Step::AskWeb,
        std::cmp::Ordering::Less => Step::ToOwn(web - own),
        std::cmp::Ordering::Greater if lost(web) => Step::AskOwn,
        std::cmp::Ordering::Greater => Step::ToWeb(own - web),
    }
}

/// One ship type of the website that stands in either hangar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub type_id: String,
    pub name: String,
    pub maker: String,
    pub own: Option<OwnShip>,
    /// The entries over there without the loaners.
    pub web: Vec<WebEntry>,
    pub step: Step,
}

impl Row {
    pub fn own_count(&self) -> u32 {
        self.own.as_ref().map_or(0, |o| o.count)
    }

    pub fn web_count(&self) -> u32 {
        web_total(&self.web)
    }

    /// The entries over there by their marks and versions.
    pub fn versions(&self) -> Vec<(String, i64)> {
        let mut all: Vec<_> = self.web.iter().map(|e| (e.id.clone(), e.version)).collect();
        all.sort();
        all
    }
}

fn web_total(entries: &[WebEntry]) -> u32 {
    entries.iter().map(|e| e.count).sum::<u32>().min(MOST)
}

/// Why an own ship is not compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmatched {
    /// The website knows no such ship.
    None,
    /// Several ships of the website fit.
    Several,
    /// Another own entry is the same ship of the website.
    Double,
}

/// Both hangars side by side ([module](self)).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// By name.
    pub rows: Vec<Row>,
    /// Own ships that are left alone.
    pub own_unmatched: Vec<(OwnShip, Unmatched)>,
    /// Entries of the website whose ship type its own list does not name.
    pub web_unmatched: Vec<WebEntry>,
    /// Ship types without a row because own ships could not be matched to them.
    pub left_alone: BTreeSet<String>,
}

/// How many ships and types a list of the page holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    pub types: usize,
    pub ships: u32,
}

/// The lists of the page, each made of rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// What the own hangar gets.
    ToOwn,
    /// What the website gets.
    ToWeb,
    /// What waits for an answer of the member.
    Questions,
    Equal,
    /// What stays in the own hangar because it never goes out.
    StaysHere,
    /// What the member keeps out of the sync.
    LeftOut,
    /// What the website does not take.
    Refused,
}

impl Row {
    /// The list the row stands in, and how many ships it adds there.
    pub fn group(&self) -> (Group, u32) {
        match self.step {
            Step::ToOwn(count) => (Group::ToOwn, count),
            Step::ToWeb(count) => (Group::ToWeb, count),
            Step::AskOwn | Step::AskWeb => (Group::Questions, self.own_count().abs_diff(self.web_count())),
            Step::Equal => (Group::Equal, self.web_count()),
            Step::StaysHere => (Group::StaysHere, self.own_count()),
            Step::LeftOut => (Group::LeftOut, self.own_count().max(self.web_count())),
            Step::Refused => (Group::Refused, self.own_count()),
        }
    }
}

impl Comparison {
    /// Marks what is kept out of the sync by the member (`left_out`) or by the website (`refused`), by ship type.
    pub fn set_aside(&mut self, left_out: &BTreeSet<String>, refused: &BTreeSet<String>) {
        for row in &mut self.rows {
            if left_out.contains(&row.type_id) {
                row.step = Step::LeftOut;
            } else if refused.contains(&row.type_id) && matches!(row.step, Step::ToWeb(_)) {
                row.step = Step::Refused;
            }
        }
    }

    /// The rows of a list with the ships each adds.
    pub fn listed(&self, group: Group) -> Vec<(&Row, u32)> {
        self.rows
            .iter()
            .map(|row| (row, row.group()))
            .filter(|(_, g)| g.0 == group)
            .map(|(row, g)| (row, g.1))
            .collect()
    }

    /// How much [`Comparison::listed`] holds.
    pub fn counted(&self, group: Group) -> Counted {
        let found = self.listed(group);
        Counted { types: found.len(), ships: found.iter().map(|(_, ships)| ships).sum() }
    }

    /// Whether `other` shows the same ships in the same numbers on both sides with the same to be done. Marks and
    /// versions of the entries over there and the order of the own hangar do not count.
    pub fn shows_the_same(&self, other: &Comparison) -> bool {
        let entries = |web: &[WebEntry]| {
            let mut all: Vec<_> =
                web.iter().map(|e| (e.ship_type.clone(), format!("{:?}", e.acquisition), e.count)).collect();
            all.sort();
            all
        };
        let ship = |own: &OwnShip| (own.name.clone(), own.maker.clone(), own.count, own.acquisition, own.sent);
        let rows = |all: &Comparison| {
            let row = |r: &Row| (r.type_id.clone(), r.name.clone(), r.own.as_ref().map(ship), entries(&r.web), r.step);
            all.rows.iter().map(row).collect::<Vec<_>>()
        };
        let alone = |all: &Comparison| {
            let mut own: Vec<_> = all.own_unmatched.iter().map(|(s, why)| (ship(s), *why)).collect();
            own.sort_by(|a, b| (&a.0.0, &a.0.1, a.0.2).cmp(&(&b.0.0, &b.0.1, b.0.2)));
            (own, entries(&all.web_unmatched))
        };
        rows(self) == rows(other) && alone(self) == alone(other)
    }

    /// How many ships would go when every open question were answered with "remove": in the own hangar and on the
    /// website.
    pub fn removals(&self) -> (u32, u32) {
        let of = |step| self.listed(Group::Questions).iter().filter(|(r, _)| r.step == step).map(|(_, n)| n).sum();
        (of(Step::AskOwn), of(Step::AskWeb))
    }

    /// What is left alone because it could not be matched, of both sides.
    pub fn unmatched(&self) -> Counted {
        let own = self.own_unmatched.iter().map(|(ship, _)| ship.count);
        let web = self.web_unmatched.iter().map(|entry| entry.count);
        let found: Vec<u32> = own.chain(web).collect();
        Counted { types: found.len(), ships: found.iter().sum() }
    }
}

/// Compares `own` with the entries `web`, whose types are named by `types`; `agreed` is what both had last time.
pub fn compare(own: &[OwnShip], web: &[WebEntry], types: &[ShipType], agreed: &BTreeMap<String, Agreed>) -> Comparison {
    let mut out = Comparison::default();
    // Which own ships may be which type; a type an unclear ship might be is left alone on both sides.
    let mut matched: BTreeMap<usize, Vec<&OwnShip>> = BTreeMap::new();
    let mut unclear: BTreeSet<usize> = BTreeSet::new();
    for ship in own {
        match candidates(ship, types, agreed)[..] {
            [] if ship.sent => out.own_unmatched.push((ship.clone(), Unmatched::None)),
            [] => {}
            [one] => matched.entry(one).or_default().push(ship),
            ref several => {
                unclear.extend(several);
                if ship.sent {
                    out.own_unmatched.push((ship.clone(), Unmatched::Several));
                }
            }
        }
    }
    for (index, kind) in types.iter().enumerate() {
        let entries: Vec<WebEntry> = web.iter().filter(|e| e.ship_type == kind.id && !e.loaner).cloned().collect();
        let here = matched.get(&index).map(Vec::as_slice).unwrap_or_default();
        let own_going: Vec<&OwnShip> = here.iter().copied().filter(|s| s.sent).collect();
        if unclear.contains(&index) || own_going.len() > 1 {
            let why = if own_going.len() > 1 { Unmatched::Double } else { Unmatched::Several };
            out.left_alone.insert(kind.id.clone());
            out.own_unmatched.extend(own_going.into_iter().map(|ship| (ship.clone(), why)));
            continue;
        }
        let there = web_total(&entries);
        let (ship, step) = match (own_going.first(), here.first()) {
            (Some(ship), _) => (Some(*ship), step(ship.count, there, agreed.get(&kind.id).map(|a| a.count))),
            // Known from the Basetool only, or part of another ship: it is there, so nothing comes in.
            (None, Some(ship)) => (Some(*ship), if there > 0 { Step::Equal } else { Step::StaysHere }),
            (None, None) => (None, step(0, there, agreed.get(&kind.id).map(|a| a.count))),
        };
        if ship.is_none() && entries.is_empty() {
            continue;
        }
        out.rows.push(Row {
            type_id: kind.id.clone(),
            name: kind.name.clone(),
            maker: kind.maker.clone(),
            own: ship.cloned(),
            web: entries,
            step,
        });
    }
    out.web_unmatched =
        web.iter().filter(|e| !e.loaner && !types.iter().any(|t| t.id == e.ship_type)).cloned().collect();
    out.rows.sort_by_cached_key(|row| (row.name.to_lowercase(), row.type_id.clone()));
    out.own_unmatched.sort_by_cached_key(|(ship, _)| ship.name.to_lowercase());
    out
}

#[cfg(test)]
mod tests;
