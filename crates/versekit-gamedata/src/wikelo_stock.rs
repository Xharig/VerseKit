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

//! What the page of the Wikelo offers works out from the offers ([`crate::wikelo`]): what of an offer the own stock
//! covers, the list of offers the player wants to meet (`wikelo-bedarf.json`) with the sum of what they ask for, and
//! what changed in the offers between the last two stands of the game data.
//!
//! - The stock is the raw materials and the goods and items of the stock files; a thing is looked up by the
//!   `paths::name_key` of its English and of its German name. A thing no entry of the stock names is not counted as
//!   zero: it is "not recorded" ([`Have::Unrecorded`]), because the stock cannot tell nothing from not looked at.
//! - A good asked for in SCU is compared with the least quantity (`minSCU`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use versekit_core::jsonio::{self, Value};
use versekit_core::paths::{Paths, name_key};
use versekit_core::stands::{self, Leaf, Stand};
use versekit_core::stock;

use crate::wikelo::{Demand, Offer, Thing};

/// The file of the wanted offers in the data folder.
pub const NEED_FILE: &str = "wikelo-bedarf.json";
/// The layout of [`NEED_FILE`].
pub const NEED_FORMAT: i64 = 1;
/// The area of the offers in a stand.
pub const AREA: &str = "wikelo.angebote";
/// The most one offer can be wanted.
pub const MOST_TIMES: i64 = 99;

// ---------------------------------------------------------------- the stock

/// The amounts of the stock by the key of the name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stock {
    amounts: HashMap<String, f64>,
}

fn number(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Int(text)) => text.parse().unwrap_or(0.0),
        Some(Value::Float(x)) => *x,
        _ => 0.0,
    }
}

impl Stock {
    /// The stock files of the data folder.
    pub fn load(paths: &Paths) -> Stock {
        let raw = stock::load(&paths.app_file(stock::RAW_FILE), "wikelo.rohstoffe");
        let trade = stock::load(&paths.app_file(stock::TRADE_FILE), "wikelo.handelslager");
        Stock::from_entries(&raw, &trade)
    }

    /// The stock of the entries of the raw materials (`material`) and of the goods and items (`ware`).
    pub fn from_entries(raw: &[Value], trade: &[Value]) -> Stock {
        let mut stock = Stock::default();
        for (entries, field) in [(raw, "material"), (trade, "ware")] {
            for entry in entries {
                let Some(name) = entry.get(field).and_then(Value::as_str) else { continue };
                let key = name_key(name);
                if key.is_empty() {
                    continue;
                }
                *stock.amounts.entry(key).or_insert(0.0) += number(entry.get("menge"));
            }
        }
        stock
    }

    /// How much of `thing` the stock holds; `None` when no entry of it names the thing.
    pub fn amount_of(&self, thing: &Thing) -> Option<f64> {
        let mut keys: Vec<String> = [&thing.name.en, &thing.name.de].iter().map(|name| name_key(name)).collect();
        keys.retain(|key| !key.is_empty());
        keys.dedup();
        let mut found = None;
        for key in keys {
            if let Some(amount) = self.amounts.get(&key) {
                found = Some(found.unwrap_or(0.0) + amount);
            }
        }
        found
    }

    /// Whether the stock holds any entry.
    pub fn is_empty(&self) -> bool {
        self.amounts.is_empty()
    }
}

/// What of one thing the stock covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Have {
    /// At least what is asked for; the amount held.
    Enough(f64),
    /// Less than asked for: the amount held and what is missing.
    Short { have: f64, missing: f64 },
    /// No entry of the stock names the thing.
    Unrecorded,
}

/// How much a demand asks for once: the count, or the least quantity in SCU.
pub fn required(demand: &Demand) -> f64 {
    match (demand.amount, demand.scu) {
        (Some(count), _) => count as f64,
        (None, Some((least, _))) => least as f64,
        (None, None) => 0.0,
    }
}

fn cover(amount: Option<f64>, asked: f64) -> Have {
    match amount {
        None => Have::Unrecorded,
        Some(have) if have + 1e-9 >= asked => Have::Enough(have),
        Some(have) => Have::Short { have, missing: asked - have },
    }
}

/// What of `demand`, `times` over, the stock covers.
pub fn have(stock: &Stock, demand: &Demand, times: i64) -> Have {
    cover(stock.amount_of(&demand.thing), required(demand) * times.max(1) as f64)
}

/// Whether the stock meets an offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doable {
    /// Every demand is covered.
    Yes,
    /// Every demand is recorded and none lacks more than half of what it asks.
    Close,
    /// Something recorded lacks more than half.
    No,
    /// Something asked for is not recorded in the stock.
    Unknown,
}

/// Whether the stock meets `offer` once.
pub fn doable(stock: &Stock, offer: &Offer) -> Doable {
    if offer.demands.is_empty() {
        return Doable::Unknown;
    }
    let covers: Vec<Have> = offer.demands.iter().map(|demand| have(stock, demand, 1)).collect();
    if covers.iter().all(|cover| matches!(cover, Have::Enough(_))) {
        Doable::Yes
    } else if covers.contains(&Have::Unrecorded) {
        Doable::Unknown
    } else if covers.iter().zip(&offer.demands).all(|(cover, demand)| match cover {
        Have::Short { have, .. } => have * 2.0 + 1e-9 >= required(demand),
        _ => true,
    }) {
        Doable::Close
    } else {
        Doable::No
    }
}

// ---------------------------------------------------------------- the wanted offers

/// The offers the player wants to meet, each with how often.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Need {
    pub lines: Vec<(String, i64)>,
}

impl Need {
    /// The wanted offers of the data folder; empty without a file or with one of another layout.
    pub fn load(paths: &Paths) -> Need {
        let Ok(root) = jsonio::read_json(&paths.app_file(NEED_FILE)) else { return Need::default() };
        let format = match root.get("format") {
            Some(Value::Int(text)) => text.parse().unwrap_or(0),
            _ => 0,
        };
        let Some(Value::Array(list)) = root.get("bedarf") else { return Need::default() };
        if format != NEED_FORMAT {
            return Need::default();
        }
        let mut need = Need::default();
        for line in list {
            let key = line.get("key").and_then(Value::as_str).unwrap_or_default();
            let times = match line.get("menge") {
                Some(Value::Int(text)) => text.parse().unwrap_or(1),
                _ => 1,
            };
            if !key.is_empty() {
                need.set(key, times);
            }
        }
        need
    }

    /// Keeps the wanted offers; `false` when the file cannot be written.
    pub fn save(&self, paths: &Paths) -> bool {
        let list = self
            .lines
            .iter()
            .map(|(key, times)| {
                Value::Object(vec![("key".into(), Value::str(key)), ("menge".into(), Value::int(*times))])
            })
            .collect();
        let root =
            Value::Object(vec![("format".into(), Value::int(NEED_FORMAT)), ("bedarf".into(), Value::Array(list))]);
        let text = jsonio::dumps(&root, Some(1), false);
        match jsonio::write_text_atomic(&paths.app_file(NEED_FILE), &text, jsonio::Newline::Keep) {
            Ok(()) => true,
            Err(error) => {
                versekit_core::errors::record("wikelo.need", &error);
                false
            }
        }
    }

    /// How often `key` is wanted; 0 when it is not.
    pub fn times(&self, key: &str) -> i64 {
        self.lines.iter().find(|(line, _)| line == key).map_or(0, |(_, times)| *times)
    }

    /// Wants `key` `times` over (clamped to 1 … [`MOST_TIMES`]); a count of 0 or less takes it out.
    pub fn set(&mut self, key: &str, times: i64) {
        if times <= 0 {
            self.lines.retain(|(line, _)| line != key);
            return;
        }
        let times = times.min(MOST_TIMES);
        match self.lines.iter_mut().find(|(line, _)| line == key) {
            Some(line) => line.1 = times,
            None => self.lines.push((key.to_string(), times)),
        }
    }

    /// Wants `key` once more.
    pub fn add(&mut self, key: &str) {
        self.set(key, self.times(key) + 1);
    }

    /// Takes the offers out that the game data no longer hold.
    pub fn keep_only(&mut self, offers: &[Offer]) -> bool {
        let before = self.lines.len();
        self.lines.retain(|(key, _)| offers.iter().any(|offer| &offer.key == key));
        self.lines.len() != before
    }
}

/// What the wanted offers ask for in all, one line per thing.
#[derive(Clone, Debug, PartialEq)]
pub struct Total {
    pub thing: Thing,
    /// The sum of what the wanted offers ask for.
    pub required: f64,
    /// Whether the quantity is in SCU.
    pub scu: bool,
    pub have: Have,
}

/// The sum of the demands of the wanted offers against the stock; things the stock covers last, what is missing
/// most first.
pub fn totals(offers: &[Offer], need: &Need, stock: &Stock) -> Vec<Total> {
    let mut sums: BTreeMap<String, Total> = BTreeMap::new();
    for (key, times) in &need.lines {
        let Some(offer) = offers.iter().find(|offer| &offer.key == key) else { continue };
        for demand in &offer.demands {
            let entry = sums.entry(demand.thing.class.clone()).or_insert_with(|| Total {
                thing: demand.thing.clone(),
                required: 0.0,
                scu: demand.amount.is_none(),
                have: Have::Unrecorded,
            });
            entry.required += required(demand) * (*times).max(1) as f64;
        }
    }
    let mut list: Vec<Total> = sums
        .into_values()
        .map(|mut total| {
            total.have = cover(stock.amount_of(&total.thing), total.required);
            total
        })
        .collect();
    let missing = |total: &Total| match total.have {
        Have::Short { missing, .. } => missing,
        Have::Unrecorded => total.required,
        Have::Enough(_) => -1.0,
    };
    list.sort_by(|a, b| missing(b).total_cmp(&missing(a)).then_with(|| a.thing.name.en.cmp(&b.thing.name.en)));
    list
}

// ---------------------------------------------------------------- what changed

/// One field of an offer that changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub old: Option<String>,
    pub new: Option<String>,
}

/// What changed in the offers between two stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct News {
    /// The builds of the older and of the newer stand.
    pub from: String,
    pub to: String,
    /// The keys of the offers that are new.
    pub new: Vec<String>,
    /// The keys and titles of the offers that are gone.
    pub gone: Vec<(String, String)>,
    /// The keys of the offers that changed, with what changed.
    pub changed: Vec<(String, Vec<Change>)>,
}

impl News {
    /// Whether nothing changed.
    pub fn is_empty(&self) -> bool {
        self.new.is_empty() && self.gone.is_empty() && self.changed.is_empty()
    }
}

/// What changed in the offers between `old` and `new`; `None` when one of the stands holds no offers (it was read
/// before the offers were part of a stand).
pub fn between(old: &Stand, new: &Stand) -> Option<News> {
    let (before, after) = (old.areas.get(AREA)?, new.areas.get(AREA)?);
    let mut news = News { from: old.build.clone(), to: new.build.clone(), ..News::default() };
    for (key, entry) in &after.entries {
        match before.entries.get(key) {
            None => news.new.push(key.clone()),
            Some(was) if was != entry => {
                let paths: BTreeSet<&String> = was.keys().chain(entry.keys()).collect();
                let changes: Vec<Change> = paths
                    .into_iter()
                    .filter(|path| match (was.get(*path), entry.get(*path)) {
                        (Some(a), Some(b)) => !a.same_as(b),
                        _ => true,
                    })
                    .map(|path| Change {
                        path: path.clone(),
                        old: was.get(path).map(Leaf::show),
                        new: entry.get(path).map(Leaf::show),
                    })
                    .collect();
                if !changes.is_empty() {
                    news.changed.push((key.clone(), changes));
                }
            }
            Some(_) => {}
        }
    }
    for (key, entry) in &before.entries {
        if !after.entries.contains_key(key) {
            let title = entry.get("titel").map(Leaf::show).unwrap_or_default();
            news.gone.push((key.clone(), title));
        }
    }
    Some(news)
}

/// What changed in the offers between the last two stands of the channel of the installed game (the channel with two
/// stands that hold offers, where the game folder tells none); `None` where there are not two.
pub fn latest(paths: &Paths) -> Option<News> {
    let listed = stands::list(paths);
    let own = paths
        .archive_file()
        .and_then(|file| {
            let folder = Path::new(&file).parent()?.file_name()?.to_str()?.to_string();
            crate::channel_of(&folder).map(str::to_ascii_uppercase)
        })
        .into_iter();
    let mut channels: Vec<String> = own.collect();
    for info in &listed {
        let channel = info.channel.to_ascii_uppercase();
        if !channels.contains(&channel) {
            channels.push(channel);
        }
    }
    for channel in channels {
        let builds: Vec<&str> = listed
            .iter()
            .filter(|info| info.channel.eq_ignore_ascii_case(&channel))
            .map(|info| info.build.as_str())
            .collect();
        let (Some(new), Some(old)) = (builds.first(), builds.get(1)) else { continue };
        let (Some(new), Some(old)) = (stands::load(paths, &channel, new), stands::load(paths, &channel, old)) else {
            continue;
        };
        if let Some(news) = between(&old, &new) {
            return Some(news);
        }
    }
    None
}

#[cfg(test)]
mod tests;
