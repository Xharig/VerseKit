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

//! Where an ingredient stands in the recipe of a blueprint, as the loadout schema of the Basetool addresses it
//! (`recipePosition`): the tier, the root cost and the option indices from there down, all counted from 0. Together
//! with the blueprint it is what the quality of a built part belongs to.

use serde_json::{Value as Json, json};

/// The position of one cost line in the recipe of a blueprint.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Position {
    /// The tier, counted from 0.
    pub tier: u32,
    /// The index of an optional root cost; `None` for the mandatory cost.
    pub optional: Option<u32>,
    /// The option indices from the root down, in the stored order of each selection.
    pub options: Vec<u32>,
}

impl Position {
    /// The mandatory cost of a tier.
    pub fn mandatory(tier: u32) -> Self {
        Self { tier, optional: None, options: Vec::new() }
    }

    /// The option `index` of the selection at this position.
    pub fn child(&self, index: u32) -> Self {
        let mut options = self.options.clone();
        options.push(index);
        Self { options, ..*self }
    }

    /// The form of the schema: `{"tierIndex", "slotPath": [{"type", "index"}]}`, the mandatory step without an
    /// index.
    pub fn to_json(&self) -> Json {
        let root = match self.optional {
            Some(index) => json!({"type": "optional", "index": index}),
            None => json!({"type": "mandatory"}),
        };
        let path: Vec<Json> =
            std::iter::once(root).chain(self.options.iter().map(|i| json!({"type": "option", "index": i}))).collect();
        json!({"tierIndex": self.tier, "slotPath": path})
    }

    /// Reads the form of [`Position::to_json`]; `None` for anything else.
    pub fn from_json(value: &Json) -> Option<Self> {
        let number = |value: &Json| value.as_u64().and_then(|n| u32::try_from(n).ok());
        let tier = number(&value["tierIndex"])?;
        let mut steps = value["slotPath"].as_array()?.iter();
        let first = steps.next()?;
        let optional = match first["type"].as_str()? {
            "mandatory" if first.get("index").is_none() => None,
            "optional" => Some(number(&first["index"])?),
            _ => return None,
        };
        let options = steps
            .map(|step| (step["type"].as_str() == Some("option")).then(|| number(&step["index"])).flatten())
            .collect::<Option<Vec<u32>>>()?;
        Some(Self { tier, optional, options })
    }
}

/// One slot of a recipe a quality is set for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecipeSlot {
    /// The English name of the slot.
    pub name: String,
    /// The positions of the recipe the quality of this slot belongs to, the first one is read; empty where the
    /// source does not give the recipe tree, then the name is all there is.
    pub positions: Vec<Position>,
    /// Another slot of the recipe has the same name.
    pub shared: bool,
    /// The recipe offers a choice between several ingredients at this slot.
    pub choice: bool,
}

impl From<&str> for RecipeSlot {
    fn from(name: &str) -> Self {
        Self { name: name.to_string(), ..Self::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The form is the one of the schema: the mandatory step has no index, an optional and an option step have one,
    /// all from 0; and it is read back.
    #[test]
    fn a_position_is_written_as_the_schema_has_it() {
        let mandatory = Position::mandatory(0).child(1);
        assert_eq!(
            mandatory.to_json(),
            json!({"tierIndex": 0, "slotPath": [{"type": "mandatory"}, {"type": "option", "index": 1}]})
        );
        let optional = Position { tier: 1, optional: Some(0), options: vec![2, 0] };
        assert_eq!(
            optional.to_json(),
            json!({"tierIndex": 1, "slotPath": [{"type": "optional", "index": 0},
                {"type": "option", "index": 2}, {"type": "option", "index": 0}]})
        );
        for position in [mandatory, optional, Position::mandatory(0)] {
            assert_eq!(Position::from_json(&position.to_json()), Some(position));
        }
        for broken in [
            json!({"slotPath": [{"type": "mandatory"}]}),
            json!({"tierIndex": 0, "slotPath": []}),
            json!({"tierIndex": 0, "slotPath": [{"type": "option", "index": 0}]}),
            json!({"tierIndex": 0, "slotPath": [{"type": "mandatory", "index": 0}]}),
            json!({"tierIndex": 0, "slotPath": [{"type": "optional"}]}),
            json!({"tierIndex": 0, "slotPath": [{"type": "mandatory"}, {"type": "mandatory"}]}),
        ] {
            assert_eq!(Position::from_json(&broken), None, "{broken}");
        }
    }
}
