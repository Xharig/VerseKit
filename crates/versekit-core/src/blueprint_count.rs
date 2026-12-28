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

//! The one way the blueprints of the player are counted. Every place that shows how many blueprints somebody has
//! (overlay, blueprint list, crafting page, Stream Deck, overview, error report) asks here; none counts itself.
//!
//! The number is every entry of the collection. What is special about some of them (a name of several items, no
//! recipe, no catalog entry, no known way) stands beside the number and never changes it.

use crate::account_stock::AccountStock;
use crate::collection;
use crate::jsonio::Map;
use crate::logscan::Identity;

/// The blueprints held and what is special about some of them; each part holds names, sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlueprintCount {
    /// Every blueprint held.
    pub total: usize,
    /// Held names that mean several craftable items.
    pub ambiguous: Vec<String>,
    /// Held blueprints no recipe has.
    pub without_recipe: Vec<String>,
    /// Held blueprints the catalog has no entry for.
    pub without_entry: Vec<String>,
    /// Held blueprints of the catalog with no known way to get them.
    pub without_way: Vec<String>,
}

impl BlueprintCount {
    /// What the number is a part of: the entries of the catalog listed and the held blueprints it has no entry for.
    /// So "all" is "held" and "missing" together.
    pub fn of(&self, catalog_entries: usize) -> usize {
        catalog_entries + self.without_entry.len()
    }
}

/// Whose blueprints a number counts, and how many there are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    /// The handle of another account, which has to stand at the number; `None` for the own one.
    pub account: Option<String>,
    pub total: usize,
}

/// The number for a display: the own collection, or the list of the other account `playing`, named.
pub fn counted(own: &Map, accounts: impl FnOnce() -> AccountStock, playing: Option<&Identity>) -> Counted {
    match playing {
        Some(identity) => {
            let stock = accounts();
            let found = stock.find(identity);
            let handle = found.map(|a| a.handle.clone()).or_else(|| identity.handle.clone());
            Counted { account: Some(handle.unwrap_or_default()), total: found.map_or(0, |a| a.count()) }
        }
        None => Counted { account: None, total: total(own) },
    }
}

/// What the catalog says of a key: whether it has no known way, `None` without an entry.
pub type CatalogWays<'k> = &'k dyn Fn(&str) -> Option<bool>;

/// How many craftable items bear the name of a key.
pub type ItemsByName<'k> = &'k dyn Fn(&str) -> usize;

/// How many blueprints a collection holds.
pub fn total(data: &Map) -> usize {
    collection::count(data)
}

/// Counts the blueprints `held`, as (name key, name). `catalog` tells of a key whether it has no known way, `None`
/// without an entry; `recipes` tells how many craftable items bear the name of a key. A part whose source is not
/// given stays empty.
pub fn count<'a>(
    held: impl IntoIterator<Item = (&'a str, &'a str)>,
    catalog: Option<CatalogWays<'_>>,
    recipes: Option<ItemsByName<'_>>,
) -> BlueprintCount {
    let mut out = BlueprintCount::default();
    for (key, name) in held {
        out.total += 1;
        if let Some(catalog) = catalog {
            match catalog(key) {
                None => out.without_entry.push(name.to_string()),
                Some(true) => out.without_way.push(name.to_string()),
                Some(false) => {}
            }
        }
        if let Some(recipes) = recipes {
            match recipes(key) {
                0 => out.without_recipe.push(name.to_string()),
                1 => {}
                _ => out.ambiguous.push(name.to_string()),
            }
        }
    }
    out.ambiguous.sort();
    out.without_recipe.sort();
    out.without_entry.sort();
    out.without_way.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_counts_and_what_is_special_stands_beside_the_number() {
        let held = [("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")];
        let catalog = |key: &str| (key != "d").then_some(key == "b");
        let recipes = |key: &str| match key {
            "c" => 2,
            "d" => 0,
            _ => 1,
        };
        let found = count(held, Some(&catalog), Some(&recipes));
        assert_eq!(found.total, 4);
        assert_eq!(found.without_way, ["B"]);
        assert_eq!(found.ambiguous, ["C"]);
        assert_eq!(found.without_recipe, ["D"]);
        assert_eq!(found.without_entry, ["D"]);
        assert_eq!(count(held, None, None), BlueprintCount { total: 4, ..BlueprintCount::default() });
    }
}
