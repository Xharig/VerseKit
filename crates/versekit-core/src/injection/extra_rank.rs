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

//! A rank a contract asks for beside the one on its own scale: with a guild, or on another scale of the giver. Every
//! display reads it with [`read`] and writes it with [`ExtraRank::text`].

use super::terms::rank_name;
use super::texts::{Words, group_digits, words_for};
use crate::jsonio::{Map, Value};

/// The field of an entry of the catalog file and of the reputation table that lists them.
pub const FIELD: &str = "zweitruf";

/// One rank asked for on top of the lowest rank of a contract.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtraRank {
    /// The English name of the faction or guild the rank is held with.
    pub who: String,
    /// The English name of the reputation scale, only where `who` alone does not tell the two ranks apart.
    pub ladder: String,
    /// The English name of the rank, or the record name of a rank without one.
    pub rank: String,
    /// The reputation the rank starts at, above 0.
    pub reputation: i64,
    /// A condition VerseKit cannot read in full: the display says that another requirement applies, with whatever
    /// of `who`, `rank` and `reputation` could be read.
    pub unknown: bool,
}

impl ExtraRank {
    /// `Interstellar Transport Guild: Sr. Contractor (2.600 Ruf)`, `Headhunters (Standing): …` where the scale is
    /// named, and only the reputation for a rank without a name. For an unknown condition that another requirement
    /// applies, with what is known of it.
    pub fn text(&self, words: &Words) -> String {
        if !self.unknown {
            return self.known_text(words);
        }
        let rank = rank_name(&self.rank).map(str::to_string).unwrap_or_default();
        let parts: Vec<&str> = [self.who.as_str(), rank.as_str()].into_iter().filter(|part| !part.is_empty()).collect();
        if parts.is_empty() {
            words.unknown_requirement.to_string()
        } else {
            format!("{} ({})", words.unknown_requirement, parts.join(": "))
        }
    }

    fn known_text(&self, words: &Words) -> String {
        let points = group_digits(i128::from(self.reputation), words.separator);
        let who = if self.ladder.is_empty() { self.who.clone() } else { format!("{} ({})", self.who, self.ladder) };
        let rank = match rank_name(&self.rank) {
            Some(rank) => format!("{rank} ({})", words.rep_amount.replace("{n}", &points)),
            None => words.rep_from.replace("{n}", &points),
        };
        format!("{who}: {rank}")
    }

    /// The line of a contract in the game texts, marked like the rank it stands under.
    pub fn line(&self, words: &Words) -> String {
        format!("<EM4># {}</EM4>", self.labelled(words))
    }

    /// [`ExtraRank::text`] with its heading; an unknown condition speaks for itself.
    pub fn labelled(&self, words: &Words) -> String {
        if self.unknown { self.text(words) } else { format!("{}: {}", words.also_needed, self.text(words)) }
    }

    /// Whether this is a rank with the same faction or guild on the same scale as `other`.
    fn same_scale(&self, other: &ExtraRank) -> bool {
        self.who == other.who && self.ladder == other.ladder && self.unknown == other.unknown
    }
}

/// The text of every rank of `list` in the language of the window.
pub fn shown(list: &[ExtraRank]) -> Vec<String> {
    let game_language = match crate::language::current() {
        crate::language::Lang::De => "german_(germany)",
        crate::language::Lang::En => "english",
    };
    let words = words_for(game_language, true);
    list.iter().map(|extra| extra.text(&words)).collect()
}

/// What holds for all of several variants of a contract: a rank only where every variant asks for one with that
/// faction on that scale, and then the lowest one asked, in the order of the first variant. An unknown condition of
/// any variant stands too.
pub fn common(variants: &[&[ExtraRank]]) -> Vec<ExtraRank> {
    let Some((first, rest)) = variants.split_first() else { return Vec::new() };
    let mut found: Vec<ExtraRank> = first
        .iter()
        .filter(|extra| !extra.unknown)
        .filter_map(|extra| {
            rest.iter().try_fold(extra.clone(), |least, list| {
                let other = list.iter().find(|other| other.same_scale(extra))?;
                Some(if other.reputation < least.reputation { other.clone() } else { least })
            })
        })
        .collect();
    for unknown in variants.iter().flat_map(|list| list.iter()).filter(|extra| extra.unknown) {
        if !found.contains(unknown) {
            found.push(unknown.clone());
        }
    }
    found
}

/// The entry of a file for `list`.
pub fn write(list: &[ExtraRank]) -> Value {
    Value::Array(
        list.iter()
            .map(|extra| {
                let mut map = Map::new();
                map.push(("wer".into(), Value::str(&extra.who)));
                if !extra.ladder.is_empty() {
                    map.push(("leiter".into(), Value::str(&extra.ladder)));
                }
                map.push(("rang".into(), Value::str(&extra.rank)));
                map.push(("rep".into(), Value::int(extra.reputation)));
                if extra.unknown {
                    map.push(("unbekannt".into(), Value::Bool(true)));
                }
                Value::Object(map)
            })
            .collect(),
    )
}

/// The ranks of an entry written by [`write`]; empty for a missing field, as in a file without it.
pub fn read(value: Option<&Value>) -> Vec<ExtraRank> {
    let Some(Value::Array(list)) = value else { return Vec::new() };
    list.iter()
        .filter_map(|entry| {
            let text = |name: &str| entry.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
            let reputation = match entry.get("rep")? {
                Value::Int(number) => number.parse().ok()?,
                _ => return None,
            };
            let unknown = matches!(entry.get("unbekannt"), Some(Value::Bool(true)));
            let extra = ExtraRank { who: text("wer"), ladder: text("leiter"), rank: text("rang"), reputation, unknown };
            (extra.unknown || (!extra.who.is_empty() && extra.reputation > 0)).then_some(extra)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extra(who: &str, ladder: &str, rank: &str, reputation: i64) -> ExtraRank {
        ExtraRank { who: who.into(), ladder: ladder.into(), rank: rank.into(), reputation, unknown: false }
    }

    /// An unknown condition says so in both languages, with what is known of it, and no variant drops it.
    #[test]
    fn an_unknown_condition_says_so() {
        let german = words_for("german_(germany)", true);
        let english = words_for("english", true);
        let bare = ExtraRank { unknown: true, ..ExtraRank::default() };
        assert_eq!(bare.line(&german), "<EM4># Weitere Bedingung nötig, VerseKit kennt sie noch nicht</EM4>");
        assert_eq!(bare.line(&english), "<EM4># Another requirement applies that VerseKit does not know yet</EM4>");
        let named = ExtraRank { unknown: true, ..extra("Guild", "", "Low", 100) };
        assert_eq!(named.text(&german), "Weitere Bedingung nötig, VerseKit kennt sie noch nicht (Guild: Low)");
        assert_eq!(common(&[&[], std::slice::from_ref(&bare)]), std::slice::from_ref(&bare));
        assert_eq!(read(Some(&write(&[bare.clone(), named.clone()]))), [bare, named]);
    }

    #[test]
    fn the_text_in_both_languages() {
        let guild = extra("Interstellar Transport Guild", "", "Sr. Contractor", 2_600);
        let german = words_for("german_(germany)", true);
        let english = words_for("english", true);
        assert_eq!(guild.text(&german), "Interstellar Transport Guild: Sr. Contractor (2.600 Ruf)");
        assert_eq!(guild.text(&english), "Interstellar Transport Guild: Sr. Contractor (2,600 reputation)");
        let ladder = extra("Headhunters", "Standing", "ReputationStanding_X", 2_600);
        assert_eq!(ladder.text(&german), "Headhunters (Standing): ab 2.600 Ruf");
        assert_eq!(ladder.text(&english), "Headhunters (Standing): from 2,600 reputation");
        assert_eq!(guild.line(&german), format!("<EM4># Zusätzlich nötig: {}</EM4>", guild.text(&german)));
    }

    /// A rank one variant does not ask for is no condition of the contract; of two ranks the lower one is.
    #[test]
    fn only_what_every_variant_asks_for_stands() {
        let a = [extra("Guild", "", "Low", 100), extra("Other", "", "R", 50)];
        let b = [extra("Guild", "", "High", 900)];
        assert_eq!(common(&[&a, &b]), [extra("Guild", "", "Low", 100)]);
        assert_eq!(common(&[&b, &a]), [extra("Guild", "", "Low", 100)]);
        assert_eq!(common(&[&a, &[]]), []);
        assert_eq!(common(&[]), []);
        assert_eq!(common(&[&a]), a);
    }

    #[test]
    fn written_ranks_read_back_the_same() {
        let list = [extra("Guild", "", "Low", 100), extra("Headhunters", "Standing", "Other", 5)];
        assert_eq!(read(Some(&write(&list))), list);
        assert_eq!(read(None), []);
    }
}
