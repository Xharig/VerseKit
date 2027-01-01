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

//! The plan of the loadout sync: the equipments of the hangar against the loadouts of the Basetool.
//! Pure functions, no file and no request; [`loadout_area`](crate::basetool::loadout_area) does those.
//!
//! What is compared is the *content* of a loadout: paint and the slots the Basetool offers, in a form
//! both sides can be put into. A slot with the factory part (and not built) is the same as no slot, so
//! it is never reset over there only because the hangar does not keep it. Three states are compared:
//! here, there, and what both held after the last sync. Only one side changed: that side is taken over.
//! Both changed: the member is asked. Nothing is overwritten without a question.
//!
//! The mark "active" is never sent and never taken.
//!
//! A quality belongs to an ingredient. The Basetool names it by its position in the recipe, and a game patch may
//! change the order. So qualities are compared by the name of the ingredient, and only while the game here and the
//! Basetool have the same build ([`Builds`]). The build of a loadout alone proves nothing: any save lifts it for all
//! its slots, also for those left as they were. What a position meant is therefore kept from the first time it could
//! be read ([`Origin`]); it holds through later patches as long as the slot over there is not changed. Where an
//! ingredient moved since, the slot over there may also have been meant for the new recipe: the member is asked.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value as Json, json};

use crate::equipment::{Acquisition, BASE_QUALITY, Equipment, Placed, Slot, port_path};
use crate::recipe_position::{Position, RecipeSlot};
use crate::text::sha1_hex;

/// The longest name the Basetool takes.
pub const MAX_NAME: usize = 60;
/// The most loadouts of one ship.
pub const MAX_PER_SHIP: usize = 10;
/// The most operations of one change set.
pub const MAX_OPS: usize = 100;
/// The most slot, reset and assignment changes of one change set.
pub const MAX_CHANGES: usize = 2000;
/// The key of an equipment in the hangar that holds its identifier towards the Basetool.
pub const ID_KEY: &str = "abgleichId";

/// The number of a game build: what stands behind the last dot of `4.10.2-live.12913470`.
pub fn build_number(build: &str) -> Option<u64> {
    build.trim().rsplit_once('.').and_then(|(_, number)| number.parse().ok())
}

/// The game builds of the two sides, as numbers; `None` where one is not known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Builds {
    /// The build the recipes here were read from.
    pub here: Option<u64>,
    /// The newest build the Basetool names.
    pub there: Option<u64>,
}

impl Builds {
    /// `catalog` is the build of the catalog. Its entries keep the build of the last changed row, so a loadout that
    /// was saved later may name a newer one.
    pub fn new(here: Option<&str>, catalog: Option<u64>, loadouts: impl Iterator<Item = Option<u64>>) -> Builds {
        Builds { here: here.and_then(build_number), there: loadouts.chain([catalog]).flatten().max() }
    }

    /// Whether both sides are known to have the same recipes.
    pub fn same(self) -> bool {
        self.here.is_some() && self.here == self.there
    }

    /// Why no quality can be compared at all.
    fn bar(self) -> Option<Why> {
        match (self.here, self.same()) {
            (None, _) => Some(Why::NoRecipe),
            (_, false) => Some(Why::Build),
            _ => None,
        }
    }
}

/// Why the quality of a slot is neither sent nor taken over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Without the game files (or the recipe in them) nothing is known about the ingredients.
    NoRecipe,
    /// The game here and the Basetool have different builds, or one of them names none.
    Build,
    /// The ingredient is gone from the recipe, or it is not known which one the value is for.
    Ingredient,
    /// The slot over there was written at another build and was never read at that one.
    Old,
    /// The ingredients moved in the recipe since the slot over there was read: the member is asked which reading counts.
    Moved,
}

impl Why {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoRecipe => "unplaced",
            Self::Build => "build",
            Self::Ingredient => "ingredient",
            Self::Old => "old",
            Self::Moved => "moved",
        }
    }
}

/// What is remembered about a slot over there with qualities: what its positions stand for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    /// Stands for the slot as it came; another one is another entry.
    pub mark: String,
    /// The build of the loadout when the slot was first seen like this.
    pub build: Option<u64>,
    /// The ingredient at each position with a quality; empty while it could not be read.
    pub names: Vec<(Position, String)>,
}

/// The recipe slots of a blueprint, from the game files. `None` where there are none.
pub type Recipes<'a> = dyn Fn(&str) -> Option<Vec<RecipeSlot>> + 'a;

/// One port of a ship type or of a part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Port {
    /// The path in the spelling of the game (for a part: the name of the port).
    pub path: String,
    /// The factory part, lower case; empty where the port is empty.
    pub factory: String,
    /// Whether the Basetool takes an entry on it (it names a `slotKind`).
    pub offered: bool,
}

/// What the loadout sync needs of the catalog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    /// Game GUID (lower case) → Basetool id of the part.
    pub items: BTreeMap<String, String>,
    /// Basetool id → game GUID.
    pub guids: BTreeMap<String, String>,
    /// Game GUID of a part → its own ports by name (lower case).
    pub item_ports: BTreeMap<String, BTreeMap<String, Port>>,
    /// Basetool id of a ship type → the ports of its default loadout by path (lower case).
    pub types: BTreeMap<String, BTreeMap<String, Port>>,
    /// The number of the newest game build the entries name.
    pub build: Option<u64>,
}

/// The quality of one ingredient.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Quality {
    /// Where the ingredient stands in the recipe as it is now.
    pub at: Vec<Position>,
    /// Its name; empty as long as it is not known.
    pub name: String,
    pub value: u16,
}

impl Catalog {
    /// The path as the Basetool writes it, where the port is offered; `parts` are the parts (GUID) the
    /// loadout puts at other ports, by path in lower case.
    pub fn offered(&self, type_bt: &str, path: &str, parts: &BTreeMap<String, String>) -> Option<String> {
        let path = port_path(path);
        let own = self.types.get(type_bt)?;
        // The part above a nested port decides which ports there are.
        let above = path.match_indices('/').map(|(at, _)| &path[..at]).rev().find(|p| parts.contains_key(*p));
        match above {
            None => own.get(&path).filter(|port| port.offered).map(|port| port.path.clone()),
            Some(above) => {
                let spelled = self.offered(type_bt, above, parts).or_else(|| own.get(above).map(|p| p.path.clone()))?;
                let rest = &path[above.len() + 1..];
                let mut part = parts.get(above)?.to_lowercase();
                let mut spelled = spelled;
                let mut segments = rest.split('/').peekable();
                while let Some(segment) = segments.next() {
                    let port = self.item_ports.get(&part)?.get(segment)?;
                    spelled = format!("{spelled}/{}", port.path);
                    if segments.peek().is_some() {
                        part.clone_from(&port.factory);
                    } else if !port.offered {
                        return None;
                    }
                }
                Some(spelled)
            }
        }
    }

    /// The factory part at a port: from the part above it, else from the ship type.
    pub fn factory(&self, type_bt: &str, path: &str, parts: &BTreeMap<String, String>) -> String {
        let path = port_path(path);
        let above = path.match_indices('/').map(|(at, _)| &path[..at]).rev().find(|p| parts.contains_key(*p));
        let Some(above) = above else {
            return self.types.get(type_bt).and_then(|t| t.get(&path)).map(|p| p.factory.clone()).unwrap_or_default();
        };
        let mut part = parts.get(above).map(|p| p.to_lowercase()).unwrap_or_default();
        for segment in path[above.len() + 1..].split('/') {
            part =
                self.item_ports.get(&part).and_then(|p| p.get(segment)).map(|p| p.factory.clone()).unwrap_or_default();
        }
        part
    }
}

/// A slot in the form both sides are compared in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The path as the Basetool writes it.
    pub path: String,
    /// The game GUID of the part, lower case; empty: the slot stays empty.
    pub guid: String,
    pub acquisition: Acquisition,
    pub blueprint: Option<String>,
    /// The qualities, without those of 500.
    pub qualities: Vec<Quality>,
}

/// The content of a loadout.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Content {
    /// The paint (game GUID), `None` for the factory paint.
    pub paint: Option<String>,
    /// The slots by path in lower case.
    pub parts: BTreeMap<String, Part>,
}

impl Content {
    /// The content without what `left` could not say: neither side is judged by it, so it is never asked
    /// about, never written and never taken over.
    pub fn seen_by(&self, left: &LeftOut) -> Content {
        let mut out = self.clone();
        out.parts.retain(|path, _| !left.hides(path));
        if left.hides("paint") {
            out.paint = None;
        }
        out
    }

    /// A short value for every slot and for the paint, kept as the state after a sync.
    fn slot_marks(&self) -> BTreeMap<String, String> {
        let mut out: BTreeMap<String, String> = self
            .parts
            .iter()
            .map(|(path, p)| {
                let one = Content { paint: None, parts: BTreeMap::from([(path.clone(), p.clone())]) };
                (path.clone(), one.mark())
            })
            .collect();
        if let Some(paint) = &self.paint {
            out.insert("paint".to_string(), sha1_hex(paint.as_bytes()));
        }
        out
    }

    /// A short value that stands for the content.
    pub fn mark(&self) -> String {
        let parts: Vec<Json> = self
            .parts
            .iter()
            .map(|(path, p)| {
                // By the ingredient: one that only stands elsewhere now is no change.
                let mut qualities: Vec<(String, u16)> = p
                    .qualities
                    .iter()
                    .map(|q| match q.name.is_empty() {
                        true => (positions_json(&q.at).to_string(), q.value),
                        false => (q.name.clone(), q.value),
                    })
                    .collect();
                qualities.sort();
                json!([path, p.guid, p.acquisition.as_str(), p.blueprint, qualities])
            })
            .collect();
        sha1_hex(json!([self.paint, parts]).to_string().as_bytes())
    }
}

/// What the content of an equipment could not say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    /// Slots the Basetool does not offer (batteries, avionics, ...): they stay here.
    pub local_only: Vec<String>,
    /// Slots with a quality that cannot be compared, on either side: the slot stays as it is on both.
    pub unplaced: BTreeMap<String, Why>,
    /// Parts the catalog does not know.
    pub unknown: Vec<String>,
    /// Slots whose recipe offers a choice between ingredients: the part is compared, its qualities stay here.
    pub choice: Vec<String>,
}

fn positions_json(at: &[Position]) -> Json {
    at.iter().map(Position::to_json).collect()
}

impl LeftOut {
    /// The slots (and `paint`) the two sides cannot be compared in.
    fn hidden(&self) -> impl Iterator<Item = &String> {
        self.local_only.iter().chain(self.unplaced.keys()).chain(&self.unknown)
    }

    fn hides(&self, path: &str) -> bool {
        self.hidden().any(|p| p == path)
    }

    /// With the slots over there that cannot be compared.
    fn with(&self, there: &Remote) -> LeftOut {
        let mut out = self.clone();
        for (path, why) in &there.unplaced {
            out.unplaced.entry(path.clone()).or_insert(*why);
        }
        out
    }

    /// The mark of a content as a member sees it: with what was left out of the comparison.
    pub fn shown_mark(&self, content: &Content) -> String {
        let hidden: BTreeSet<&String> = self.hidden().collect();
        sha1_hex(json!([content.mark(), hidden]).to_string().as_bytes())
    }
}

fn ordered(mut qualities: Vec<Quality>) -> Vec<Quality> {
    qualities.sort();
    qualities
}

/// The qualities of a slot of the hangar at the places their ingredients have now. `Err` with the reason when that
/// is not sure for all of them; `Ok(None)` where the recipe offers a choice.
fn qualities_here(slot: &Slot, recipes: &Recipes, builds: Builds) -> Result<Option<Vec<Quality>>, Why> {
    if slot.acquisition != Acquisition::Crafted || !slot.has_quality() {
        return Ok(Some(Vec::new()));
    }
    if let Some(why) = builds.bar() {
        return Err(why);
    }
    let recipe = recipes(slot.blueprint_guid.as_deref().unwrap_or(&slot.item_guid)).ok_or(Why::NoRecipe)?;
    if recipe.iter().any(|r| r.choice) {
        return Ok(None);
    }
    let assigned = slot.assigned(&recipe);
    if !assigned.unsure.is_empty() {
        return Err(Why::Ingredient);
    }
    let placed = assigned.sure.into_iter().map(|(index, value)| {
        let RecipeSlot { name, positions, .. } = &recipe[index];
        match positions.is_empty() {
            true => Err(Why::NoRecipe),
            false => Ok(Quality { at: positions.clone(), name: name.clone(), value }),
        }
    });
    placed.collect::<Result<Vec<Quality>, Why>>().map(|all| Some(ordered(all)))
}

/// The qualities of a slot of the hangar as they are stored, to tell one state from another.
fn qualities_stored(slot: &Slot) -> Vec<Quality> {
    let named = slot.quality.iter().map(|(name, value)| Quality { at: Vec::new(), name: name.clone(), value: *value });
    let nameless = slot.placed.iter().filter(|p| p.name.is_none());
    let nameless = nameless.map(|p| Quality { at: vec![p.position.clone()], name: String::new(), value: p.quality });
    ordered(named.chain(nameless).collect())
}

/// The content of an equipment of the hangar for a ship of the type `type_bt`.
pub fn local_content(
    equipment: &Equipment,
    type_bt: &str,
    catalog: &Catalog,
    recipes: &Recipes,
    builds: Builds,
) -> (Content, LeftOut) {
    let parts: BTreeMap<String, String> =
        equipment.slots.iter().map(|s| (s.port_path.clone(), s.item_guid.to_lowercase())).collect();
    let mut content =
        Content { paint: equipment.paint_item_guid.as_ref().map(|p| p.to_lowercase()), ..Content::default() };
    let mut left = LeftOut::default();
    if content.paint.as_ref().is_some_and(|p| !catalog.items.contains_key(p)) {
        left.unknown.push("paint".to_string());
        content.paint = None;
    }
    for slot in &equipment.slots {
        let Some(path) = catalog.offered(type_bt, &slot.port_path, &parts) else {
            left.local_only.push(slot.port_path.clone());
            continue;
        };
        let guid = slot.item_guid.to_lowercase();
        if !guid.is_empty() && !catalog.items.contains_key(&guid) {
            left.unknown.push(slot.port_path.clone());
            continue;
        }
        if guid == catalog.factory(type_bt, &slot.port_path, &parts) && slot.acquisition != Acquisition::Crafted {
            continue;
        }
        let qualities = match qualities_here(slot, recipes, builds) {
            Ok(Some(qualities)) => qualities,
            Ok(None) => {
                left.choice.push(slot.port_path.clone());
                Vec::new()
            }
            Err(why) => {
                left.unplaced.insert(slot.port_path.clone(), why);
                qualities_stored(slot)
            }
        };
        content.parts.insert(
            slot.port_path.clone(),
            Part {
                path,
                guid,
                acquisition: slot.acquisition,
                blueprint: slot.blueprint_guid.as_ref().map(|b| b.to_lowercase()),
                qualities,
            },
        );
    }
    (content, left)
}

/// A loadout of the Basetool as far as the sync reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remote {
    pub id: String,
    pub external_id: String,
    /// Empty for a loadout of a loaner.
    pub ship_id: String,
    pub name: String,
    pub version: i64,
    pub slots_version: i64,
    pub dormant: bool,
    pub content: Content,
    /// Parts the catalog does not know: such a loadout is neither taken over nor written.
    pub unknown: Vec<String>,
    /// The number of the build the loadout was last saved at.
    pub build: Option<u64>,
    /// Slots whose qualities cannot be told ([`Remote::understand`]).
    pub unplaced: BTreeMap<String, Why>,
    /// The qualities of the slots with moved ingredients as they were read before, at the places of today.
    pub remembered: BTreeMap<String, Vec<Quality>>,
    /// The slots in `unplaced` as the recipe of today reads them, where it can.
    pub today: BTreeMap<String, Reading>,
    /// Slots that are the same on both sides by a reading the member confirmed, but stand over there in an earlier form.
    rewrite: BTreeSet<String>,
    /// Slots that cannot be told but take part in the comparison, because the value here was set anew.
    open: BTreeSet<String>,
    /// What the positions of these slots stand for from now on, by the answer of the member.
    reread: BTreeMap<String, Vec<(Position, String)>>,
}

/// The qualities of a slot over there by one recipe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub names: Vec<(Position, String)>,
    pub qualities: Vec<Quality>,
}

/// What the positions of a slot over there stand for, by the recipe as it is now: each position belongs to one
/// ingredient whose name no other has, and an ingredient with several positions has one value at all of them.
fn names_now(part: &Part, recipe: &[RecipeSlot]) -> Option<Vec<(Position, String)>> {
    let given: BTreeMap<&Position, u16> =
        part.qualities.iter().flat_map(|q| q.at.iter().map(|at| (at, q.value))).collect();
    let mut out = Vec::new();
    for (at, value) in &given {
        let slot = recipe.iter().find(|slot| slot.positions.contains(at))?;
        if slot.shared || slot.name.is_empty() || !slot.positions.iter().all(|p| given.get(p) == Some(value)) {
            return None;
        }
        out.push(((*at).clone(), slot.name.clone()));
    }
    Some(out)
}

/// The qualities of a slot over there, whose positions stand for `names`, at the places the ingredients have now;
/// `None` when one of them is gone or no longer the only one of its name.
fn moved(part: &Part, names: &[(Position, String)], recipe: &[RecipeSlot]) -> Option<Vec<Quality>> {
    let mut out: BTreeMap<&str, Quality> = BTreeMap::new();
    for quality in &part.qualities {
        for at in &quality.at {
            let (_, name) = names.iter().find(|(had, _)| had == at)?;
            let slot = recipe.iter().find(|slot| slot.name == *name && !slot.shared && !slot.positions.is_empty())?;
            let now = Quality { at: slot.positions.clone(), name: name.clone(), value: quality.value };
            out.insert(name.as_str(), now);
        }
    }
    Some(ordered(out.into_values().collect()))
}

/// The positions with their values, as they go over the line.
fn line_form(qualities: &[Quality]) -> BTreeSet<(&Position, u16)> {
    qualities.iter().flat_map(|q| q.at.iter().map(|at| (at, q.value))).collect()
}

impl Remote {
    /// Puts the names of the ingredients to the qualities, where it is sure what the positions stand for, and moves
    /// them to the places of today. `seen` is what was remembered of this loadout; it is brought up to date.
    pub fn understand(&mut self, seen: &mut BTreeMap<String, Origin>, recipes: &Recipes, builds: Builds) {
        let mut now = BTreeMap::new();
        for (path, part) in self.content.parts.iter_mut().filter(|(_, part)| !part.qualities.is_empty()) {
            let one = Content { paint: None, parts: BTreeMap::from([(path.clone(), part.clone())]) };
            let mark = one.mark();
            let had = seen.remove(path).filter(|origin| origin.mark == mark);
            let mut origin = had.unwrap_or(Origin { mark, build: self.build, names: Vec::new() });
            let recipe = || recipes(part.blueprint.as_deref().unwrap_or(&part.guid)).ok_or(Why::NoRecipe);
            let read = match builds.bar().map_or_else(recipe, Err) {
                Err(why) => Err(why),
                Ok(recipe) if recipe.iter().any(|slot| slot.choice) => Ok(Vec::new()),
                Ok(recipe) => {
                    let today = names_now(part, &recipe)
                        .and_then(|names| moved(part, &names, &recipe).map(|qualities| Reading { names, qualities }));
                    let fresh = self.build == builds.here && origin.build == builds.here;
                    if let Some(today) = today.as_ref().filter(|_| origin.names.is_empty() && fresh) {
                        origin.names.clone_from(&today.names);
                    }
                    let read = match (origin.names.is_empty(), fresh) {
                        (true, false) => Err(Why::Old),
                        (true, true) => Err(Why::Ingredient),
                        (false, _) => moved(part, &origin.names, &recipe).ok_or(Why::Ingredient),
                    };
                    let read = match read {
                        Ok(qualities) if line_form(&qualities) != line_form(&part.qualities) => {
                            self.remembered.insert(path.clone(), qualities);
                            Err(Why::Moved)
                        }
                        other => other,
                    };
                    if let Some(today) = today.filter(|_| read.is_err()) {
                        self.today.insert(path.clone(), today);
                    }
                    read
                }
            };
            match read {
                Ok(qualities) => part.qualities = qualities,
                Err(why) => {
                    self.unplaced.insert(path.clone(), why);
                }
            }
            now.insert(path.clone(), origin);
        }
        *seen = now;
    }
}

fn text(value: &Json, key: &str) -> String {
    value[key].as_str().unwrap_or("").to_string()
}

fn acquisition(word: &str) -> Acquisition {
    Acquisition::parse(&word.to_lowercase())
}

/// The number of the build a loadout of the feed was last saved at.
pub fn saved_at(value: &Json) -> Option<u64> {
    value["build"].as_str().and_then(build_number)
}

/// Reads a loadout of the feed. `None` without an id. What its qualities are for is still open
/// ([`Remote::understand`]).
pub fn remote(value: &Json, type_bt: &str, catalog: &Catalog) -> Option<Remote> {
    let id = text(value, "loadoutId");
    if id.is_empty() {
        return None;
    }
    let mut out = Remote {
        id,
        external_id: text(value, "externalId"),
        ship_id: text(value, "shipId"),
        name: text(value, "name"),
        version: value["version"].as_i64().unwrap_or(0),
        slots_version: value["slotsVersion"].as_i64().unwrap_or(0),
        dormant: value["dormant"].as_bool().unwrap_or(false),
        build: saved_at(value),
        ..Remote::default()
    };
    if let Some(bt) = value["paint"]["itemBt"].as_str().filter(|b| !b.is_empty()) {
        match catalog.guids.get(bt) {
            Some(guid) => out.content.paint = Some(guid.clone()),
            None => out.unknown.push("paint".to_string()),
        }
    }
    let slots = value["slots"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut parts = BTreeMap::new();
    for slot in slots {
        let path = text(slot, "slot");
        let guid = match slot["itemBt"].as_str().filter(|b| !b.is_empty()) {
            None => String::new(),
            Some(bt) => match catalog.guids.get(bt) {
                Some(guid) => guid.clone(),
                None => {
                    out.unknown.push(port_path(&path));
                    continue;
                }
            },
        };
        parts.insert(port_path(&path), guid);
    }
    for slot in slots {
        let path = text(slot, "slot");
        let Some(guid) = parts.get(&port_path(&path)).cloned() else { continue };
        let got = acquisition(&text(slot, "acquisition"));
        if guid == catalog.factory(type_bt, &path, &parts) && got != Acquisition::Crafted {
            continue;
        }
        let mut qualities = Vec::new();
        for entry in slot["qualities"].as_array().map(Vec::as_slice).unwrap_or_default() {
            let quality = entry["quality"].as_u64().and_then(|q| u16::try_from(q).ok()).unwrap_or(BASE_QUALITY);
            if let Some(at) = Position::from_json(&entry["position"])
                && quality != BASE_QUALITY
            {
                qualities.push(Quality { at: vec![at], name: String::new(), value: quality });
            }
        }
        out.content.parts.insert(
            port_path(&path),
            Part {
                path,
                guid,
                acquisition: got,
                blueprint: slot["blueprintGuid"].as_str().filter(|b| !b.is_empty()).map(str::to_lowercase),
                qualities: ordered(qualities),
            },
        );
    }
    Some(out)
}

/// Puts the content of the Basetool into an equipment of the hangar. What the Basetool does not offer or what
/// cannot be told of it stays, and so does a slot that is the same on both sides; the mark "active", the power block and the name are not touched.
pub fn take_content(
    target: &Equipment,
    there: &Remote,
    type_bt: &str,
    catalog: &Catalog,
    recipes: &Recipes,
    builds: Builds,
) -> Equipment {
    let content = &there.content;
    let (before, left) = local_content(target, type_bt, catalog, recipes, builds);
    let left = left.with(there);
    let mut out = target.clone();
    // Offered slots here that the other side does not name hold the factory part again.
    out.slots.retain(|s| {
        left.hides(&s.port_path) || !before.parts.contains_key(&s.port_path) || content.parts.contains_key(&s.port_path)
    });
    let new = |path: &str, part: &Part| !left.hides(path) && before.parts.get(path) != Some(part);
    for (path, part) in content.parts.iter().filter(|(path, part)| new(path, part)) {
        let had = target.slot(path).filter(|s| s.item_guid.to_lowercase() == part.guid);
        let mut slot = Slot::new(path, &part.guid, part.acquisition);
        slot.blueprint_guid = part.blueprint.clone();
        slot.corrected = had.and_then(|s| s.corrected.clone());
        for quality in &part.qualities {
            slot.quality.insert(quality.name.clone(), quality.value);
            slot.placed.extend(quality.at.iter().map(|at| Placed {
                position: at.clone(),
                quality: quality.value,
                name: Some(quality.name.clone()),
            }));
        }
        out.put(slot);
    }
    if !left.hides("paint") {
        out.paint_item_guid.clone_from(&content.paint);
    }
    out
}

/// An equipment of the hangar as the sync sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    /// The identifier towards the Basetool.
    pub id: String,
    /// The identifier of the hangar entry.
    pub ship: String,
    /// The name of the ship, for the questions.
    pub ship_name: String,
    pub ship_id: String,
    pub type_bt: String,
    pub name: String,
    pub content: Content,
    pub left: LeftOut,
}

/// What both sides held after the last sync.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Base {
    pub loadout_id: String,
    pub ship: String,
    /// The name here and the name over there; a first link takes them as equal in any case of letters.
    pub name: String,
    pub name_there: String,
    /// Per slot and for `paint` what both sides held; where they never were compared, `?` with what stood here
    /// (`-`: the factory part). A path that is not named held the factory part.
    pub slots: BTreeMap<String, String>,
    /// The marks name the ingredients. Without it those of slots with a quality say nothing.
    pub named: bool,
    /// The link stands but no common state: every difference is asked about.
    pub open: bool,
    /// What is on its way to the Basetool: common state as soon as it shows over there.
    pub sending: Option<Expected>,
    /// What is on its way into the hangar: common state as soon as it shows here.
    pub taking: Option<Expected>,
}

/// What one side is about to get from the other, stored before anything is changed, so a pass that ends midway
/// leaves no doubt which side changed since.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expected {
    /// The new name, where the name goes over.
    pub name: Option<String>,
    /// The slots as [`Base::slots`] holds them, where they go over.
    pub slots: Option<BTreeMap<String, String>>,
}

/// What the mark of a slot begins with that was never compared; behind it stands what the slot held here.
const NEVER: &str = "?";

fn never(here: Option<&String>) -> String {
    format!("{NEVER}{}", here.map_or("-", String::as_str))
}

impl Base {
    /// The common state with what arrived of a transfer whose pass did not get to store it.
    fn arrived(&self, here: (&str, &Content), there: (&str, &Content)) -> Base {
        let mut out = self.clone();
        for (expected, (name, content)) in [(&self.sending, there), (&self.taking, here)] {
            let Some(expected) = expected else { continue };
            if expected.name.as_deref() == Some(name) {
                out.name = name.to_string();
                out.name_there = name.to_string();
            }
            let Some(slots) = &expected.slots else { continue };
            let marks = content.slot_marks();
            for path in self.slots.keys().chain(slots.keys()) {
                let new = slots.get(path);
                if new == self.slots.get(path) || new != marks.get(path) {
                    continue;
                }
                match new {
                    Some(mark) => out.slots.insert(path.clone(), mark.clone()),
                    None => out.slots.remove(path),
                };
            }
        }
        out
    }

    /// `(changed here, changed over there)`, from the slots the two sides differ in.
    fn changed(&self, here: &Content, there: &Content) -> (bool, bool) {
        let (here, there) = (here.slot_marks(), there.slot_marks());
        let mut out = (false, false);
        for path in here.keys().chain(there.keys()) {
            let (h, t) = (here.get(path), there.get(path));
            if h == t {
                continue;
            }
            let had = self.slots.get(path);
            if self.open || had.is_some_and(|m| m.starts_with(NEVER)) {
                return (true, true);
            }
            out.0 |= h != had;
            out.1 |= t != had;
        }
        out
    }
}

/// What the member decided about one loadout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The one here counts.
    Mine,
    /// The one of the Basetool counts.
    Theirs,
    /// Delete it on the other side too.
    Remove,
    /// Keep it on this side only.
    Keep,
    /// Make it anew over there, although it was removed there.
    Again,
}

impl Answer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Theirs => "theirs",
            Self::Remove => "remove",
            Self::Keep => "keep",
            Self::Again => "again",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        [Self::Mine, Self::Theirs, Self::Remove, Self::Keep, Self::Again].into_iter().find(|a| a.as_str() == word)
    }
}

/// A question the sync cannot answer itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Both sides changed, or a first link found them different.
    Differs,
    /// Removed in the Basetool.
    RemovedThere,
    /// Removed here.
    RemovedHere,
    /// The Basetool says it was removed over there before (`REMOVED_ELSEWHERE`).
    RemovedElsewhere,
    /// Ingredients moved in the recipe: which qualities count.
    Moved,
}

impl Ask {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Differs => "differs",
            Self::RemovedThere => "removed_there",
            Self::RemovedHere => "removed_here",
            Self::RemovedElsewhere => "removed_elsewhere",
            Self::Moved => "moved",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        [Self::Differs, Self::RemovedThere, Self::RemovedHere, Self::RemovedElsewhere, Self::Moved]
            .into_iter()
            .find(|a| a.as_str() == word)
    }
}

/// What both sides held when a question was asked; an answer counts only while that still holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub here_name: String,
    pub here_mark: String,
    pub there_name: String,
    pub there_mark: String,
}

/// One side of a loadout as `(name, mark of the content)`.
type Side<'a> = Option<(&'a str, &'a str)>;

impl Seen {
    fn of(here: Side, there: Side) -> Seen {
        let text = |side: Side| side.map_or_else(Default::default, |(n, m)| (n.to_string(), m.to_string()));
        let ((here_name, here_mark), (there_name, there_mark)) = (text(here), text(there));
        Seen { here_name, here_mark, there_name, there_mark }
    }

    /// Nothing here changed since, and over there nothing but what arrived from here.
    fn holds(&self, here: Side, there: Side) -> bool {
        let here_holds = match here {
            Some((name, mark)) => name == self.here_name && mark == self.here_mark,
            None => self.here_mark.is_empty(),
        };
        here_holds
            && there.is_none_or(|(name, mark)| {
                (name == self.there_name || here.is_some_and(|(n, _)| n == name))
                    && (mark == self.there_mark || here.is_some_and(|(_, m)| m == mark))
            })
    }
}

/// One open question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: String,
    pub ask: Ask,
    pub ship: String,
    pub name: String,
    pub seen: Seen,
    /// The qualities the question is about.
    pub details: Vec<Detail>,
    /// Whether "the one of the Basetool counts" is possible.
    pub theirs: bool,
}

/// The quality of one ingredient on both sides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub slot: String,
    pub ingredient: String,
    pub here: u16,
    /// `None` where the recipe of today does not read the slot over there.
    pub there: Option<u16>,
}

/// The ingredients of a slot whose qualities differ.
fn details(slot: &str, here: &[Quality], there: Option<&[Quality]>) -> Vec<Detail> {
    let value = |all: &[Quality], name: &str| all.iter().find(|q| q.name == name).map_or(BASE_QUALITY, |q| q.value);
    let names: BTreeSet<&str> = here.iter().chain(there.unwrap_or_default()).map(|q| q.name.as_str()).collect();
    let line = |name: &str| Detail {
        slot: slot.to_string(),
        ingredient: name.to_string(),
        here: value(here, name),
        there: there.map(|there| value(there, name)),
    };
    names.into_iter().map(line).filter(|d| d.there != Some(d.here)).collect()
}

/// Why a loadout is not sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Skip {
    /// The name is longer than [`MAX_NAME`].
    NameTooLong,
    /// Another loadout of the ship has the name, in any case of letters.
    NameTwice,
    /// The ship has [`MAX_PER_SHIP`] loadouts.
    TooMany,
    /// The ship's type carries no loadouts at present.
    Dormant,
    /// A part is not in the catalog.
    UnknownPart,
}

impl Skip {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NameTooLong => "name_too_long",
            Self::NameTwice => "name_twice",
            Self::TooMany => "too_many",
            Self::Dormant => "dormant",
            Self::UnknownPart => "unknown_part",
        }
    }
}

/// An operation for the Basetool.
#[derive(Clone, Debug, PartialEq)]
pub struct Op {
    /// The identifier of the equipment here.
    pub id: String,
    pub op: Json,
    /// The number of slot and reset changes in it.
    pub changes: usize,
}

/// A change of the hangar.
#[derive(Clone, Debug, PartialEq)]
pub enum Take {
    /// A loadout that is not here yet.
    New { id: String, ship: String, remote: Remote },
    /// The content and the name of the Basetool for an equipment that is here.
    Over { id: String, ship: String, remote: Remote },
    /// An equipment goes, after the member agreed.
    Remove { id: String, ship: String },
}

/// The plan of one pass.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Links, to be sent before everything else.
    pub link: Vec<Op>,
    pub create: Vec<Op>,
    pub write: Vec<Op>,
    pub take: Vec<Take>,
    pub questions: Vec<Question>,
    pub skipped: Vec<(String, String, Skip)>,
    /// The state after the sync where nothing has to be done.
    pub settled: BTreeMap<String, Base>,
    /// States that are forgotten.
    pub forget: BTreeSet<String>,
    /// Answers that have an operation or a change here still to come.
    pub answered: BTreeSet<String>,
    /// What the member keeps on one side only: the identifier here and the loadout over there.
    pub kept: Vec<(String, Option<String>)>,
    /// The common states to store before anything is changed, with what each side is about to get.
    pub expected: BTreeMap<String, Base>,
    /// The common states of the loadouts that were compared, with what arrived since they were stored.
    pub compared: BTreeMap<String, Base>,
    /// What was left out of the comparison with the loadout over there, by the identifier here.
    pub left: BTreeMap<String, LeftOut>,
    /// What positions over there stand for by an answer of the member, by loadout and slot.
    pub reread: BTreeMap<String, BTreeMap<String, Vec<(Position, String)>>>,
}

/// What the plan is made from.
#[derive(Clone, Debug, Default)]
pub struct Input<'a> {
    pub local: &'a [Local],
    pub remote: &'a [Remote],
    pub base: BTreeMap<String, Base>,
    pub answers: BTreeMap<String, (Answer, Seen)>,
    /// The identifiers of all equipments in the hangar, also of ships that are not linked.
    pub present: BTreeSet<String>,
    /// Equipments the member keeps here only.
    pub kept_here: BTreeSet<String>,
    /// Loadouts over there the member keeps there only.
    pub kept_there: BTreeSet<String>,
    /// The linked ships: identifier of the hangar entry → `shipId`.
    pub ships: BTreeMap<String, String>,
    /// Equipments the Basetool refused as removed over there before: only made anew with a yes.
    pub elsewhere: BTreeSet<String>,
}

fn slot_json(part: &Part, catalog: &Catalog) -> Json {
    let mut out = serde_json::Map::new();
    out.insert("slot".into(), json!(part.path));
    if let Some(bt) = catalog.items.get(&part.guid) {
        out.insert("itemBt".into(), json!(bt));
    }
    out.insert("acquisition".into(), json!(part.acquisition.as_str().to_uppercase()));
    if let Some(blueprint) = &part.blueprint
        && part.acquisition == Acquisition::Crafted
    {
        out.insert("blueprintGuid".into(), json!(blueprint));
        if !part.qualities.is_empty() {
            let entry = |(at, value): (&Position, u16)| json!({"position": at.to_json(), "quality": value});
            let qualities: Vec<Json> = line_form(&part.qualities).into_iter().map(entry).collect();
            out.insert("qualities".into(), Json::Array(qualities));
        }
    }
    Json::Object(out)
}

/// The slot changes that turn `remote` into `here`: entries to set and paths to reset. A slot whose quality
/// cannot be placed is left as it is over there; one in an earlier form is set anew.
fn slot_changes(here: &Content, remote: &Remote, left: &LeftOut, catalog: &Catalog) -> (Vec<Json>, Vec<String>) {
    let there = &remote.content;
    let kept = |path: &str| left.hides(path);
    let set = here
        .parts
        .iter()
        .filter(|(path, part)| !kept(path) && (there.parts.get(*path) != Some(part) || remote.rewrite.contains(*path)))
        .map(|(_, part)| slot_json(part, catalog))
        .collect();
    let reset = there
        .parts
        .iter()
        .filter(|(path, _)| !kept(path) && !here.parts.contains_key(*path))
        .map(|(_, part)| part.path.clone())
        .collect();
    (set, reset)
}

fn paint_json(paint: Option<&str>, catalog: &Catalog) -> Json {
    json!({"itemBt": paint.and_then(|p| catalog.items.get(p))})
}

fn create_op(local: &Local, catalog: &Catalog, over: bool) -> Op {
    let slots: Vec<Json> = local
        .content
        .parts
        .iter()
        .filter(|(path, _)| !local.left.unplaced.contains_key(*path))
        .map(|(_, part)| slot_json(part, catalog))
        .collect();
    let changes = slots.len();
    let mut op = json!({"op": "create", "externalId": local.id, "shipId": local.ship_id, "name": local.name});
    if !slots.is_empty() {
        op["slots"] = Json::Array(slots);
    }
    if local.content.paint.is_some() {
        op["paint"] = paint_json(local.content.paint.as_deref(), catalog);
    }
    if over {
        op["override"] = json!(true);
    }
    Op { id: local.id.clone(), op, changes }
}

fn write_ops(local: &Local, there: &Remote, catalog: &Catalog, name: bool, content: bool) -> Vec<Op> {
    let mut out = Vec::new();
    if name && local.name != there.name {
        let op = json!({"op": "update", "loadoutId": there.id, "version": there.version, "name": local.name});
        out.push(Op { id: local.id.clone(), op, changes: 0 });
    }
    if content {
        let (set, reset) = slot_changes(&local.content, there, &local.left, catalog);
        let paint = local.content.paint != there.content.paint && !local.left.unknown.iter().any(|p| p == "paint");
        if !set.is_empty() || !reset.is_empty() || paint {
            let changes = set.len() + reset.len();
            let mut op = json!({"op": "slots", "loadoutId": there.id, "slotsVersion": there.slots_version});
            if !set.is_empty() {
                op["slots"] = Json::Array(set);
            }
            if !reset.is_empty() {
                op["resetSlots"] = json!(reset);
            }
            if paint {
                op["paint"] = paint_json(local.content.paint.as_deref(), catalog);
            }
            out.push(Op { id: local.id.clone(), op, changes });
        }
    }
    out
}

/// The state of a loadout both sides agree on. `content` is what was compared; a slot that was left out keeps
/// the state it had before.
fn base_of(loadout_id: &str, local: &Local, name_there: &str, content: &Content, before: Option<&Base>) -> Base {
    let mut slots = content.slot_marks();
    let here = local.content.slot_marks();
    let before = before.filter(|b| !b.open);
    for path in local.left.hidden() {
        match before {
            Some(b) => {
                if let Some(had) = b.slots.get(path) {
                    slots.insert(path.clone(), had.clone());
                }
            }
            None => {
                slots.insert(path.clone(), never(here.get(path)));
            }
        }
    }
    Base {
        loadout_id: loadout_id.to_string(),
        ship: local.ship.clone(),
        name: local.name.clone(),
        name_there: name_there.to_string(),
        slots,
        named: true,
        ..Base::default()
    }
}

/// A linked pair as the plan compares it: what cannot be told is left out on both sides, what the member decided
/// about moved ingredients is applied.
struct Judged {
    local: Local,
    there: Remote,
    base: Option<Base>,
    /// The question about moved ingredients that is still open.
    question: Option<Question>,
    /// The answer to it holds.
    answered: bool,
}

fn judge(local: &Local, there: &Remote, base: Option<&Base>, answer: Option<&(Answer, Seen)>) -> Judged {
    let (mut there, mut base) = (there.clone(), base.cloned());
    let here = local.content.slot_marks();
    if let Some(base) = base.as_mut().filter(|b| !b.named) {
        let quality = |content: &Content, path: &str| content.parts.get(path).is_some_and(|p| !p.qualities.is_empty());
        let paths: BTreeSet<&String> = local.content.parts.keys().chain(there.content.parts.keys()).collect();
        for path in paths.into_iter().filter(|p| quality(&local.content, p) || quality(&there.content, p)) {
            base.slots.insert(path.clone(), never(here.get(path)));
        }
        base.named = true;
    }
    // Set anew here since: a clear value, so the slot is compared again. What stands over there cannot be told, so
    // that is a conflict the member decides.
    let set_anew = |path: &String| {
        let known = base.as_ref().filter(|b| !b.open);
        known.is_some_and(|b| match b.slots.get(path) {
            Some(had) if had.starts_with(NEVER) => *had != never(here.get(path)) && had != NEVER,
            had => had != here.get(path),
        })
    };
    let anew: Vec<String> = there
        .unplaced
        .iter()
        .filter(|(path, why)| matches!(why, Why::Old | Why::Ingredient) && !local.left.hides(path) && set_anew(path))
        .map(|(path, _)| path.clone())
        .collect();
    for path in anew {
        there.unplaced.remove(&path);
        there.open.insert(path);
    }
    let moved: Vec<String> = there.remembered.keys().filter(|path| !local.left.hides(path)).cloned().collect();
    let (mut question, mut answered) = (None, false);
    if !moved.is_empty() {
        let raw = there.content.slot_marks();
        let sum = |marks: &BTreeMap<String, String>| {
            let of_moved: Vec<(&String, Option<&String>)> = moved.iter().map(|path| (path, marks.get(path))).collect();
            sha1_hex(json!(["moved", of_moved]).to_string().as_bytes())
        };
        let seen = Seen { here_mark: sum(&here), there_mark: sum(&raw), ..Seen::default() };
        let theirs = moved.iter().all(|path| there.today.contains_key(path));
        let answer = answer.filter(|(_, about)| *about == seen).map(|(answer, _)| *answer);
        answered = matches!(answer, Some(Answer::Mine)) || (theirs && answer == Some(Answer::Theirs));
        if answered {
            let mine = answer == Some(Answer::Mine);
            for path in &moved {
                there.unplaced.remove(path);
                let today = there.today.get(path).cloned().unwrap_or_default();
                let remembered = there.remembered.get(path).cloned().unwrap_or_default();
                if let Some(part) = there.content.parts.get_mut(path) {
                    part.qualities = if mine { remembered } else { today.qualities };
                }
                if mine {
                    there.rewrite.insert(path.clone());
                } else {
                    there.reread.insert(path.clone(), today.names);
                }
            }
            // Only the side the member chose has changed.
            let counts = if mine { there.content.slot_marks() } else { here.clone() };
            if let Some(base) = &mut base {
                for path in &moved {
                    match counts.get(path) {
                        Some(mark) => base.slots.insert(path.clone(), mark.clone()),
                        None => base.slots.remove(path),
                    };
                }
            }
        } else {
            let lines = moved.iter().flat_map(|path| {
                let own = local.content.parts.get(path).map(|p| p.qualities.as_slice()).unwrap_or_default();
                details(path, own, there.today.get(path).map(|today| today.qualities.as_slice()))
            });
            question = Some(Question {
                id: local.id.clone(),
                ask: Ask::Moved,
                ship: local.ship.clone(),
                name: local.name.clone(),
                seen,
                details: lines.collect(),
                theirs,
            });
        }
    }
    let local = Local { left: local.left.with(&there), ..local.clone() };
    Judged { local, there, base, question, answered }
}

/// The equipments that must not be sent, with the reason. Of equal names the first stays. `taken`: names
/// `(ship, name in lower case)` over there of loadouts that belong to no equipment here.
fn unfit(
    local: &[Local],
    remote: &[Remote],
    linked: &BTreeSet<String>,
    taken: &BTreeSet<(String, String)>,
) -> BTreeMap<String, Skip> {
    let mut out = BTreeMap::new();
    let mut names: BTreeSet<(String, String)> = BTreeSet::new();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in remote {
        *count.entry(entry.ship_id.as_str()).or_default() += 1;
    }
    for entry in local {
        let name = (entry.ship.clone(), entry.name.to_lowercase());
        if (!linked.contains(&entry.id) && taken.contains(&name)) || !names.insert(name) {
            out.insert(entry.id.clone(), Skip::NameTwice);
        } else if entry.name.chars().count() > MAX_NAME {
            out.insert(entry.id.clone(), Skip::NameTooLong);
        } else if !linked.contains(&entry.id) {
            let had = count.entry(entry.ship_id.as_str()).or_default();
            if *had >= MAX_PER_SHIP {
                out.insert(entry.id.clone(), Skip::TooMany);
            } else {
                *had += 1;
            }
        }
    }
    out
}

/// The qualities of the slots that are compared although they cannot be told over there.
fn open_details(local: &Local, there: &Remote) -> Vec<Detail> {
    let of = |path: &String| {
        let own = local.content.parts.get(path).map(|p| p.qualities.as_slice()).unwrap_or_default();
        details(path, own, there.today.get(path).map(|today| today.qualities.as_slice()))
    };
    there.open.iter().flat_map(of).collect()
}

/// The plan of one pass.
pub fn plan(input: &Input, catalog: &Catalog) -> Plan {
    let mut out = Plan::default();
    let by_external: BTreeMap<&str, &Remote> =
        input.remote.iter().filter(|r| !r.external_id.is_empty()).map(|r| (r.external_id.as_str(), r)).collect();
    let by_id: BTreeMap<&str, &Remote> = input.remote.iter().map(|r| (r.id.as_str(), r)).collect();
    let ship_of: BTreeMap<&str, &str> = input.ships.iter().map(|(ext, id)| (id.as_str(), ext.as_str())).collect();
    let mut used: BTreeSet<&str> = BTreeSet::new();
    // The loadout each equipment belongs to: by identifier, by the last state, then by ship and name.
    let mut pairs: Vec<(&Local, Option<&Remote>, bool)> = Vec::new();
    for local in input.local {
        let found = by_external
            .get(local.id.as_str())
            .or_else(|| input.base.get(&local.id).and_then(|b| by_id.get(b.loadout_id.as_str())))
            .copied();
        if let Some(there) = found {
            used.insert(there.id.as_str());
        }
        pairs.push((local, found, false));
    }
    for (local, found, by_name) in &mut pairs {
        if found.is_some() || input.base.contains_key(&local.id) || input.kept_here.contains(&local.id) {
            continue;
        }
        let same = input.remote.iter().find(|r| {
            r.ship_id == local.ship_id
                && !used.contains(r.id.as_str())
                // One that belongs to another equipment, or that the member keeps over there, is no match.
                && !input.kept_there.contains(&r.id)
                && !input.base.values().any(|b| b.loadout_id == r.id)
                && r.name.to_lowercase() == local.name.to_lowercase()
        });
        if let Some(there) = same {
            used.insert(there.id.as_str());
            (*found, *by_name) = (Some(there), true);
        }
    }
    let linked: BTreeSet<String> =
        pairs.iter().filter(|(_, found, _)| found.is_some()).map(|(l, _, _)| l.id.clone()).collect();
    let taken: BTreeSet<(String, String)> = input
        .remote
        .iter()
        .filter(|r| !used.contains(r.id.as_str()))
        .filter_map(|r| Some(((*ship_of.get(r.ship_id.as_str())?).to_string(), r.name.to_lowercase())))
        .collect();
    let skip = unfit(input.local, input.remote, &linked, &taken);
    let mut valid: BTreeSet<String> = BTreeSet::new();
    let mut moved: Vec<Question> = Vec::new();

    for (local, found, by_name) in pairs {
        let judged = found.map(|there| judge(local, there, input.base.get(&local.id), input.answers.get(&local.id)));
        let local = judged.as_ref().map_or(local, |j| &j.local);
        let found = judged.as_ref().map(|j| &j.there);
        if let Some(judged) = &judged {
            out.left.insert(local.id.clone(), local.left.clone());
            if judged.answered {
                valid.insert(local.id.clone());
            }
        }
        let content = local.content.seen_by(&local.left);
        let here_mark = local.left.shown_mark(&content);
        let there_mark =
            found.map(|there| local.left.shown_mark(&there.content.seen_by(&local.left))).unwrap_or_default();
        let here: Side = Some((local.name.as_str(), here_mark.as_str()));
        let over_there: Side = found.map(|there| (there.name.as_str(), there_mark.as_str()));
        let answer = input.answers.get(&local.id).filter(|(_, seen)| seen.holds(here, over_there)).map(|(a, _)| *a);
        if answer.is_some() {
            valid.insert(local.id.clone());
        }
        let base = match &judged {
            Some(judged) => judged.base.as_ref(),
            None => input.base.get(&local.id),
        };
        let question = |ask| Question {
            id: local.id.clone(),
            ask,
            ship: local.ship.clone(),
            name: local.name.clone(),
            seen: Seen::of(here, over_there),
            details: found.map(|there| open_details(local, there)).unwrap_or_default(),
            theirs: true,
        };
        let skipped = |why| (local.ship.clone(), local.name.clone(), why);
        if let Some(why) = skip.get(&local.id) {
            out.skipped.push(skipped(*why));
            continue;
        }
        if input.kept_here.contains(&local.id) {
            continue;
        }
        let Some(there) = found else {
            let again = input.elsewhere.contains(&local.id);
            if answer == Some(Answer::Keep) && (again || base.is_some()) {
                out.kept.push((local.id.clone(), base.map(|b| b.loadout_id.clone())));
                continue;
            }
            if again && answer != Some(Answer::Again) {
                out.questions.push(question(Ask::RemovedElsewhere));
                continue;
            }
            match (base, answer) {
                (Some(_), Some(Answer::Remove)) => {
                    out.take.push(Take::Remove { id: local.id.clone(), ship: local.ship.clone() });
                    out.forget.insert(local.id.clone());
                }
                (Some(_), Some(Answer::Again)) => out.create.push(create_op(local, catalog, again)),
                (Some(_), _) => out.questions.push(question(Ask::RemovedThere)),
                (None, _) => out.create.push(create_op(local, catalog, again)),
            }
            continue;
        };
        if there.dormant {
            out.skipped.push(skipped(Skip::Dormant));
        }
        if there.external_id != local.id {
            let op = json!({"op": "link", "externalId": local.id, "loadoutId": there.id});
            out.link.push(Op { id: local.id.clone(), op, changes: 0 });
        }
        if there.dormant {
            continue;
        }
        if !there.unknown.is_empty() {
            out.skipped.push(skipped(Skip::UnknownPart));
            continue;
        }
        moved.extend(judged.as_ref().and_then(|j| j.question.clone()));
        let there_content = there.content.seen_by(&local.left);
        let same_content = content == there_content;
        let arrived = base.map(|b| b.arrived((&local.name, &content), (&there.name, &there_content)));
        if let Some(arrived) = &arrived {
            out.compared.insert(local.id.clone(), arrived.clone());
        }
        let base = arrived.as_ref();
        let same_name = local.name == there.name
            || match base {
                Some(b) => b.name == local.name && b.name_there == there.name,
                None => local.name.to_lowercase() == there.name.to_lowercase(),
            };
        if same_content && same_name {
            let settled = base_of(&there.id, local, &there.name, &there_content, base);
            out.settled.insert(local.id.clone(), settled);
            if !there.rewrite.is_empty() {
                out.write.extend(write_ops(local, there, catalog, false, true));
            }
            if !there.reread.is_empty() {
                out.reread.insert(there.id.clone(), there.reread.clone());
            }
            continue;
        }
        // Without a last state both sides count as changed.
        let base = base.filter(|_| !by_name);
        let (content_here, content_there) = base.map_or((true, true), |b| b.changed(&content, &there_content));
        let changed_here = |name: bool| match name {
            true => base.is_none_or(|b| b.name != local.name),
            false => content_here,
        };
        let changed_there = |name: bool| match name {
            true => base.is_none_or(|b| b.name_there != there.name),
            false => content_there,
        };
        let differs = (!same_name && changed_here(true) && changed_there(true))
            || (!same_content && changed_here(false) && changed_there(false));
        let (mine, theirs) = match (differs, answer) {
            (true, Some(Answer::Mine)) => ([!same_name, !same_content], false),
            (true, Some(Answer::Theirs)) => ([false, false], true),
            (true, _) => {
                out.questions.push(question(Ask::Differs));
                continue;
            }
            (false, _) => {
                let mine = [!same_name && changed_here(true), !same_content && changed_here(false)];
                let theirs = (!same_name && !mine[0]) || (!same_content && !mine[1]);
                (mine, theirs)
            }
        };
        // One side per pass: what is taken over is written into the hangar first.
        if theirs && mine == [false, false] {
            if let Some(base) = base {
                let new = base_of(&there.id, local, &there.name, &there_content, Some(base));
                let taking = Some(Expected { name: Some(there.name.clone()), slots: Some(new.slots) });
                out.expected.insert(local.id.clone(), Base { taking, ..base.clone() });
            }
            let mut remote = there.clone();
            for path in &there.open {
                match (remote.today.get(path).cloned(), remote.content.parts.get_mut(path)) {
                    // The member decided for what the Basetool shows, and it shows the recipe of today.
                    (Some(today), Some(part)) => {
                        part.qualities = today.qualities;
                        remote.reread.insert(path.clone(), today.names);
                    }
                    _ => {
                        remote.unplaced.insert(path.clone(), Why::Ingredient);
                    }
                }
            }
            if !remote.reread.is_empty() {
                out.reread.insert(remote.id.clone(), remote.reread.clone());
            }
            out.take.push(Take::Over { id: local.id.clone(), ship: local.ship.clone(), remote });
            continue;
        }
        if let Some(base) = base {
            let new = base_of(&there.id, local, &local.name, &content, Some(base));
            let name = mine[0].then(|| local.name.clone());
            let sending = Some(Expected { name, slots: mine[1].then_some(new.slots) });
            out.expected.insert(local.id.clone(), Base { sending, ..base.clone() });
        }
        out.write.extend(write_ops(local, there, catalog, mine[0], mine[1]));
    }

    // One question about a loadout at a time.
    moved.retain(|q| !out.questions.iter().any(|open| open.id == q.id));
    out.questions.append(&mut moved);

    // Loadouts over there that no equipment here belongs to.
    for there in input.remote {
        if used.contains(there.id.as_str()) || input.kept_there.contains(&there.id) {
            continue;
        }
        let gone = input.base.iter().find(|(_, b)| b.loadout_id == there.id);
        if let Some((id, base)) = gone {
            // Only an equipment that is really gone counts as removed: one whose ship is not in the list
            // at present stays as it is.
            if input.present.contains(id) {
                continue;
            }
            // The versions, not the content: a change the catalog cannot read counts too.
            let mark = format!("{}:{}", there.version, there.slots_version);
            let over_there: Side = Some((there.name.as_str(), mark.as_str()));
            let answer = input.answers.get(id).filter(|(_, seen)| seen.holds(None, over_there)).map(|(a, _)| *a);
            if answer.is_some() {
                valid.insert(id.clone());
            }
            match answer {
                Some(Answer::Remove) => {
                    let op = json!({"op": "delete", "loadoutId": there.id, "version": there.version,
                        "slotsVersion": there.slots_version});
                    out.write.push(Op { id: id.clone(), op, changes: 1 });
                }
                Some(Answer::Keep) => out.kept.push((id.clone(), Some(there.id.clone()))),
                Some(Answer::Theirs) => {
                    let slots = Some(there.content.slot_marks());
                    let taking = Some(Expected { name: Some(there.name.clone()), slots });
                    out.expected.insert(id.clone(), Base { taking, ..base.clone() });
                    out.take.push(Take::New { id: id.clone(), ship: base.ship.clone(), remote: there.clone() });
                }
                _ => out.questions.push(Question {
                    id: id.clone(),
                    ask: Ask::RemovedHere,
                    ship: base.ship.clone(),
                    name: there.name.clone(),
                    seen: Seen::of(None, over_there),
                    details: Vec::new(),
                    theirs: true,
                }),
            }
            continue;
        }
        // Loaners and ships that are not in the hangar stay where they are.
        let Some(ship) = ship_of.get(there.ship_id.as_str()) else { continue };
        if there.dormant || !there.unknown.is_empty() {
            let why = if there.dormant { Skip::Dormant } else { Skip::UnknownPart };
            out.skipped.push((ship.to_string(), there.name.clone(), why));
            continue;
        }
        let id = if there.external_id.is_empty() { new_id(&there.id) } else { there.external_id.clone() };
        if there.external_id.is_empty() {
            let op = json!({"op": "link", "externalId": id, "loadoutId": there.id});
            out.link.push(Op { id: id.clone(), op, changes: 0 });
        }
        out.take.push(Take::New { id, ship: ship.to_string(), remote: there.clone() });
    }
    // States of equipments that are gone on both sides.
    for (id, base) in &input.base {
        if !input.present.contains(id)
            && !input.local.iter().any(|l| l.id == *id)
            && !by_id.contains_key(base.loadout_id.as_str())
        {
            out.forget.insert(id.clone());
        }
    }
    out.answered = out
        .link
        .iter()
        .chain(&out.create)
        .chain(&out.write)
        .map(|op| op.id.clone())
        .chain(out.take.iter().map(|t| match t {
            Take::New { id, .. } | Take::Over { id, .. } | Take::Remove { id, .. } => id.clone(),
        }))
        .filter(|id| valid.contains(id))
        .collect();
    out
}

/// A new identifier towards the Basetool, from what it stands for.
pub fn new_id(seed: &str) -> String {
    format!("vka-{}", &sha1_hex(seed.as_bytes())[..24])
}

/// The change sets of the operations: at most [`MAX_OPS`] operations and [`MAX_CHANGES`] changes each, the
/// order kept. Each is `(change set, identifiers)`.
pub fn change_sets(ops: &[Op]) -> Vec<(Json, Vec<String>)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < ops.len() {
        let mut end = at;
        let mut changes = 0;
        while end < ops.len() && end - at < MAX_OPS && (end == at || changes + ops[end].changes <= MAX_CHANGES) {
            changes += ops[end].changes;
            end += 1;
        }
        let set: Vec<Json> = ops[at..end].iter().map(|o| o.op.clone()).collect();
        out.push((json!({"ops": set}), ops[at..end].iter().map(|o| o.id.clone()).collect()));
        at = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_is_compared_by_its_number() {
        assert_eq!(build_number("4.10.2-live.12913470"), Some(12_913_470));
        assert_eq!(build_number("4.3.0-LIVE.10452200"), Some(10_452_200));
        assert_eq!((build_number(""), build_number("4.10"), build_number("4.10.x")), (None, Some(10), None));
        let builds = |here, catalog, loadout| Builds::new(here, catalog, [loadout].into_iter());
        assert!(builds(Some("4.10.2-live.7"), Some(7), Some(3)).same());
        assert!(builds(Some("4.10.2-live.7"), Some(3), Some(7)).same(), "a loadout names a newer build");
        assert!(!builds(Some("4.10.2-live.7"), Some(8), Some(7)).same());
        assert!(!builds(None, None, None).same() && !builds(None, Some(7), None).same());
        assert!(!builds(Some("4.10.2-live.7"), None, None).same());
    }

    fn op(n: usize, changes: usize) -> Op {
        Op { id: n.to_string(), op: json!({ "op": "slots" }), changes }
    }

    fn sizes(ops: &[Op]) -> Vec<usize> {
        change_sets(ops).iter().map(|(_, ids)| ids.len()).collect()
    }

    #[test]
    fn a_change_set_holds_at_most_100_operations_and_2000_changes() {
        assert_eq!(sizes(&(0..201).map(|n| op(n, 0)).collect::<Vec<_>>()), [100, 100, 1]);
        assert_eq!(sizes(&[op(0, 1500), op(1, 500), op(2, 1)]), [2, 1]);
        assert_eq!(sizes(&[op(0, 1500), op(1, 501)]), [1, 1]);
        // One operation beyond the limit still goes alone, the Basetool says what it thinks of it.
        assert_eq!(sizes(&[op(0, 2001), op(1, 1)]), [1, 1]);
        assert!(sizes(&[]).is_empty());
    }
}
