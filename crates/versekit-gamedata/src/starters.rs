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

//! Which contracts are starter contracts: taking none before them, and opening further ones for good.
//!
//! The rule, for the game data and for scmdb's file alike: a contract is a starter contract when it asks for no
//! completed contract itself, grants a tag another contract asks for with a needed count of one, and is either done
//! only once or shut out by its own tag.

use std::collections::{BTreeSet, HashMap};

use versekit_core::injection::reputation::key;
use versekit_core::injection::terms::STARTER;
use versekit_core::jsonio::{Map, Value};

/// What the rule needs of one contract entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gate {
    pub key: String,
    /// The tags of completed contracts it asks for, each with the count needed.
    pub needs: Vec<(String, i64)>,
    /// The tags that shut it out.
    pub bars: Vec<String>,
    /// The tags its completion grants.
    pub grants: Vec<String>,
    /// Whether it can be done only once.
    pub once: bool,
}

/// The starter contracts of `gates`, each with the keys of the other entries it opens. An entry that opens none is
/// left out.
#[must_use]
pub fn starters(gates: &[Gate]) -> HashMap<String, Vec<String>> {
    let mut asking: HashMap<&str, Vec<&str>> = HashMap::new();
    for gate in gates {
        for (tag, count) in &gate.needs {
            if *count <= 1 {
                asking.entry(tag).or_default().push(&gate.key);
            }
        }
    }
    gates
        .iter()
        .filter(|gate| gate.needs.is_empty())
        .filter(|gate| gate.once || gate.grants.iter().any(|tag| gate.bars.contains(tag)))
        .filter_map(|gate| {
            let opened: BTreeSet<&str> = gate
                .grants
                .iter()
                .filter_map(|tag| asking.get(tag.as_str()))
                .flatten()
                .copied()
                .filter(|key| *key != gate.key)
                .collect();
            (!opened.is_empty()).then(|| (gate.key.clone(), opened.into_iter().map(str::to_string).collect()))
        })
        .collect()
}

/// Writes into each entry of the table `terms` how many titles its starter contracts open ([`STARTER`]): the titles of
/// the entries they open, each once and without itself. `titles_of` names the title keys of each entry; a starter
/// among the variants of a title is one of the title.
pub(crate) fn mark(terms: &mut Map, titles_of: &HashMap<String, Vec<String>>, starters: &HashMap<String, Vec<String>>) {
    // A contract without a title key is none the contract finder shows, so it is not counted.
    let titles = |entry: &String| {
        titles_of.get(entry).into_iter().flatten().map(|title| key(title)).filter(|title| !title.is_empty())
    };
    let mut opening: HashMap<String, BTreeSet<String>> = HashMap::new();
    for (entry, opened) in starters {
        let own: BTreeSet<String> = titles(entry).collect();
        let others: Vec<String> = opened.iter().flat_map(&titles).filter(|title| !own.contains(title)).collect();
        for title in own {
            opening.entry(title).or_default().extend(others.iter().cloned());
        }
    }
    for (title, entry) in terms {
        let count = opening.get(title.as_str()).and_then(|others| i64::try_from(others.len()).ok());
        if let (Some(count @ 1..), Value::Object(entry)) = (count, entry) {
            entry.push((STARTER.to_string(), Value::int(count)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(key: &str, needs: &[(&str, i64)], grants: &[&str]) -> Gate {
        let owned = |tags: &[&str]| tags.iter().map(ToString::to_string).collect();
        Gate {
            key: key.into(),
            needs: needs.iter().map(|(tag, count)| ((*tag).to_string(), *count)).collect(),
            bars: Vec::new(),
            grants: owned(grants),
            once: true,
        }
    }

    fn opens(gates: &[Gate], key: &str) -> Vec<String> {
        starters(gates).remove(key).unwrap_or_default()
    }

    /// A title names the other titles its starter contracts open, each once, however many entries lead there.
    #[test]
    fn a_title_counts_the_other_titles_it_opens() {
        let titles_of: HashMap<String, Vec<String>> = [
            ("stanton", vec!["@Trap"]),
            ("pyro", vec!["trap"]),
            ("a", vec!["patrol"]),
            ("b", vec!["patrol", "trap"]),
            ("c", vec!["ambush", ""]),
        ]
        .into_iter()
        .map(|(entry, titles)| (entry.to_string(), titles.into_iter().map(str::to_string).collect()))
        .collect();
        let starters: HashMap<String, Vec<String>> = [("stanton", vec!["a", "b"]), ("pyro", vec!["a", "c"])]
            .into_iter()
            .map(|(entry, opened)| (entry.to_string(), opened.into_iter().map(str::to_string).collect()))
            .collect();
        let entry = || Value::Object(Map::new());
        let mut terms: Map = vec![("trap".to_string(), entry()), ("patrol".to_string(), entry())];
        mark(&mut terms, &titles_of, &starters);
        // "ambush" and "patrol", not the title itself.
        assert_eq!(terms[0].1, Value::Object(vec![(STARTER.to_string(), Value::int(2))]));
        assert_eq!(terms[1].1, entry());
    }

    #[test]
    fn a_contract_done_once_that_opens_another_is_a_starter() {
        let gates = [gate("intro", &[], &["a"]), gate("next", &[("a", 1)], &[])];
        assert_eq!(opens(&gates, "intro"), ["next"]);
        assert_eq!(starters(&gates).len(), 1);
    }

    #[test]
    fn one_that_asks_for_a_completed_contract_itself_is_none() {
        let gates = [gate("chain", &[("z", 1)], &["a"]), gate("next", &[("a", 1)], &[])];
        assert_eq!(opens(&gates, "chain"), Vec::<String>::new());
    }

    #[test]
    fn a_tag_nobody_asks_for_makes_no_starter() {
        let gates = [gate("intro", &[], &["a"]), gate("next", &[("b", 1)], &[])];
        assert!(starters(&gates).is_empty());
    }

    #[test]
    fn a_contract_that_only_opens_itself_is_none() {
        let gates = [gate("loop", &[], &["a"]), Gate { needs: vec![("a".into(), 1)], ..gate("loop", &[], &[]) }];
        assert!(starters(&gates).is_empty());
    }

    #[test]
    fn a_counter_of_many_completions_does_not_count() {
        let gates = [gate("intro", &[], &["a"]), gate("aid", &[("a", 5000)], &[])];
        assert!(starters(&gates).is_empty());
    }

    /// A contract that can be taken again and again is a starter only where its own tag shuts it out.
    #[test]
    fn repeatable_counts_only_when_its_own_tag_shuts_it_out() {
        let again = Gate { once: false, ..gate("intro", &[], &["a"]) };
        let next = gate("next", &[("a", 0)], &[]);
        assert!(starters(&[again.clone(), next.clone()]).is_empty());
        let shut = Gate { bars: vec!["a".into()], ..again };
        assert_eq!(opens(&[shut, next], "intro"), ["next"]);
    }
}
