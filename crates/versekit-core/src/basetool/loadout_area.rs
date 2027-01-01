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

//! The area loadouts of the sync, part of the hangar: it runs after the ships, on the ships that are
//! linked. The plan is in [`loadout_sync`](crate::basetool::loadout_sync).
//!
//! Until the member agreed to the preview of the first sync, nothing is sent and nothing is written into
//! the hangar. Before the hangar is written, a copy of it is kept.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde_json::Value as Json;

use crate::basetool::area_support::{Posted, pull_generic, put_object, send_unless_held, store_busy, take_object};
use crate::basetool::area_support::{text_map, texts};
use crate::basetool::connection::get;
use crate::basetool::error::ApiError;
use crate::basetool::loadout_catalog;
use crate::basetool::loadout_sync::{
    self, Answer, Base, Builds, Catalog, Expected, ID_KEY, Input, Local, Op, Origin, Plan, Remote, Seen, Take, Why,
    new_id, take_content,
};
use crate::basetool::scopes::{
    CATALOG_ITEMS, ROUTE_LOADOUTS, SCOPES_LOADOUTS, SETTING_LOADOUTS, SETTING_SHIPS, Switches,
};
use crate::basetool::ship_sync;
use crate::basetool::sync::{Area, Pass};
use crate::equipment::{self, Equipment, port_path};
use crate::hangar;
use crate::jsonio::{Map, Value, map_set};
use crate::recipe_position::{Position, RecipeSlot};

/// The key of the area in the sync state.
pub const STATE: &str = "loadouts";
/// The route of the feed.
const FEED: &str = "/me/loadouts";
/// What earlier passes may have left in the state and is not kept: the loadouts themselves are read anew
/// in every pass.
const NOT_KEPT: [&str; 4] = ["server", "cursor", "deleted", "rejected"];

/// The recipe slots of a blueprint from the game files.
pub type RecipeHook = Arc<dyn Fn(&str) -> Option<Vec<RecipeSlot>> + Send + Sync>;
/// The game build the recipes were read from (`4.10.2-live.12913470`).
pub type BuildHook = Arc<dyn Fn() -> Option<String> + Send + Sync>;
/// The name of a part for the pages.
pub type NameHook = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// The area.
#[derive(Default)]
pub struct LoadoutArea {
    /// Without it (no game files) qualities are only taken over, never newly placed.
    pub recipes: Option<RecipeHook>,
    /// Without it (or without a build) no quality is sent or taken over.
    pub build: Option<BuildHook>,
    /// Without it the plan of a page shows the GUID of a part.
    pub names: Option<NameHook>,
    /// Runs when the hangar was written with what comes from the Basetool, for a test of what happens then.
    #[doc(hidden)]
    pub after_take: Option<Arc<dyn Fn() + Send + Sync>>,
}

fn as_json(value: &Value) -> Json {
    serde_json::from_str(&crate::jsonio::dumps(value, None, false)).unwrap_or(Json::Null)
}

fn as_value(json: &Json) -> Value {
    crate::jsonio::loads(&json.to_string()).unwrap_or(Value::Null)
}

/// A linked ship.
struct Ship {
    ship_id: String,
    type_bt: String,
    name: String,
}

/// The linked ships of the hangar by identifier, from the state of the ships.
fn ships(state: &Map) -> BTreeMap<String, Ship> {
    let Some(Value::Object(area)) = get(state, "ships") else { return BTreeMap::new() };
    let server = match get(area, "server") {
        Some(Value::Object(server)) => server.as_slice(),
        _ => &[],
    };
    let by_id: BTreeMap<&str, &Value> = server.iter().map(|(id, ship)| (id.as_str(), ship)).collect();
    text_map(area, "links")
        .into_iter()
        .filter_map(|(ext, ship_id)| {
            let ship = by_id.get(ship_id.as_str())?;
            let kind = ship.get("shipType")?;
            let type_bt = kind.get("bt").and_then(Value::as_str)?.to_string();
            let name = ship
                .get("name")
                .and_then(Value::as_str)
                .filter(|n| !n.is_empty())
                .or_else(|| kind.get("name").and_then(Value::as_str))
                .unwrap_or_default()
                .to_string();
            Some((ext, Ship { ship_id, type_bt, name }))
        })
        .collect()
}

/// The factory parts of a ship type as `(path, GUID)`, and the paths in the spelling of the game.
fn factory(catalog: &Catalog, type_bt: &str) -> (Vec<(String, String)>, Vec<String>) {
    let Some(ports) = catalog.types.get(type_bt) else { return Default::default() };
    let stock = ports.values().filter(|p| !p.factory.is_empty()).map(|p| (p.path.clone(), p.factory.clone())).collect();
    (stock, ports.values().map(|p| p.path.clone()).collect())
}

/// The parts a plan is read against here. The Basetool's idea of the factory parts is not that of the game,
/// so no slot of the plan may count as "as delivered" and drop out: every port of the plan stands with no
/// part, which keeps an emptied one too. A corrected factory part the plan does not name stays.
fn own_stock(entry: &Map) -> Vec<(String, String)> {
    let mut out: BTreeMap<String, String> = match get(entry, "belegung") {
        Some(Value::Object(plan)) => plan.iter().map(|(path, _)| (port_path(path), String::new())).collect(),
        _ => BTreeMap::new(),
    };
    for equipment in equipment::read_all(entry, &[]).0.iter().filter(|e| e.active) {
        for slot in equipment.slots.iter().filter(|s| s.corrected.is_some()) {
            out.insert(slot.port_path.clone(), slot.item_guid.clone());
        }
    }
    out.into_iter().collect()
}

/// The identifiers of all equipments stored in the hangar.
fn present(data: &Map) -> BTreeSet<String> {
    hangar::ships(data).iter().flat_map(|entry| equipment::stored_texts(entry, ID_KEY)).collect()
}

/// Identifiers that are not in the hangar any more and may come back to it, for a hangar entry that has
/// none: one from before the first sync.
#[derive(Default)]
struct Lost {
    /// Of a loadout, by ship and name in lower case.
    linked: BTreeMap<(String, String), String>,
    /// Of an equipment the member keeps here only.
    kept: BTreeSet<String>,
    /// The linked ones that came back in this reading.
    found: BTreeSet<String>,
}

/// The equipments of a hangar entry with the identifier each has towards the Basetool. `taken`: identifiers
/// no other equipment may get; a new one is added to it.
fn equipments(entry: &Map, ship: &str, taken: &mut BTreeSet<String>, lost: &mut Lost) -> Vec<(Equipment, String)> {
    let stock = own_stock(entry);
    let stock = stock.as_slice();
    let mut out = equipment::stored_with(entry, ID_KEY);
    if out.is_empty() {
        out = equipment::read_all(entry, stock).0.into_iter().map(|e| (e, String::new())).collect();
    }
    let bare = out.iter().all(|(_, id)| id.is_empty());
    let mut seen = BTreeSet::new();
    for (equipment, id) in &mut out {
        // A copy of an equipment carries the identifier of its original: it gets one of its own.
        if id.is_empty() || !seen.insert(id.clone()) {
            let linked = lost.linked.get(&(ship.to_string(), equipment.name.to_lowercase()));
            if let Some(had) = linked.filter(|had| bare && !seen.contains(*had)) {
                id.clone_from(had);
                seen.insert(id.clone());
                lost.found.insert(id.clone());
                continue;
            }
            let seed = format!("{ship}|{}", equipment.name);
            let mut fresh = new_id(&seed);
            let mut number = 1;
            while taken.contains(&fresh) && !(bare && lost.kept.contains(&fresh) && !seen.contains(&fresh)) {
                number += 1;
                fresh = new_id(&format!("{seed}|{number}"));
            }
            *id = fresh;
            seen.insert(id.clone());
        }
        taken.insert(id.clone());
    }
    out
}

impl LoadoutArea {
    fn recipes(&self, key: &str) -> Option<Vec<RecipeSlot>> {
        self.recipes.as_ref().and_then(|hook| hook(key))
    }

    /// The builds of both sides for one pass.
    fn builds(&self, catalog: &Catalog, server: &BTreeMap<String, Value>) -> Builds {
        let here = self.build.as_ref().and_then(|hook| hook());
        Builds::new(here.as_deref(), catalog.build, server.values().map(|v| loadout_sync::saved_at(&as_json(v))))
    }

    fn name_of(&self, guid: &str) -> String {
        self.names.as_ref().map_or_else(|| guid.to_string(), |hook| hook(guid))
    }

    /// The equipments of all linked ships. A link whose identifier the hangar lost is found again; it has no
    /// common state then.
    fn locals(
        &self,
        data: &Map,
        ships: &BTreeMap<String, Ship>,
        catalog: &Catalog,
        builds: Builds,
        known: &mut State,
    ) -> Vec<Local> {
        let recipes = |key: &str| self.recipes(key);
        let mut taken = known.identifiers();
        taken.extend(present(data));
        let mut lost = known.lost(&present(data));
        let mut out = Vec::new();
        for entry in hangar::ships(data) {
            let ext = ship_sync::external_id(entry);
            let Some(ship) = ships.get(&ext) else { continue };
            // A ship type without a default loadout takes none.
            if !catalog.types.contains_key(&ship.type_bt) {
                continue;
            }
            // The plan of the pages leads for the active equipment: it is what was changed last.
            let mut entry = entry.clone();
            let stock = own_stock(&entry);
            equipment::sync_entry(&mut entry, &stock);
            for (equipment, id) in equipments(&entry, &ext, &mut taken, &mut lost) {
                let (content, left) = loadout_sync::local_content(&equipment, &ship.type_bt, catalog, &recipes, builds);
                out.push(Local {
                    id,
                    ship: ext.clone(),
                    ship_name: ship.name.clone(),
                    ship_id: ship.ship_id.clone(),
                    type_bt: ship.type_bt.clone(),
                    name: equipment.name,
                    content,
                    left,
                });
            }
        }
        for id in &lost.found {
            if let Some(base) = known.base.get_mut(id) {
                base.open = true;
            }
        }
        out
    }

    /// Writes the identifiers into the hangar, so a later rename keeps the link. A copy of the file first.
    /// An error when one of them is not in the hangar afterwards: nothing is sent then.
    fn keep_ids(&self, pass: &Pass<'_>, locals: &[Local]) -> Result<(), ApiError> {
        let path = pass.paths.app_file(hangar::FILE);
        pass.apply_local(|| {
            let _lock = hangar::lock();
            let Some(mut data) = hangar::load_checked(&path) else { return Err(store_busy("hangar unreadable")) };
            let changed = hangar::edit_ships(&mut data, |entries| {
                let mut changed = false;
                for entry in entries.iter_mut() {
                    let ext = ship_sync::external_id(entry);
                    let mine: Vec<&Local> = locals.iter().filter(|l| l.ship == ext).collect();
                    if mine.is_empty() {
                        continue;
                    }
                    // What is stored stays as it is; only a ship with a plan alone gets its equipment.
                    if equipment::stored_with(entry, ID_KEY).is_empty() {
                        let stock = own_stock(entry);
                        changed |= equipment::ensure_stored(entry, &stock);
                    }
                    for local in mine {
                        changed |= equipment::set_stored_text(entry, &local.name, ID_KEY, &local.id);
                    }
                }
                changed
            });
            let written = present(&data);
            if !locals.iter().all(|l| written.contains(&l.id)) {
                return Err(store_busy("an identifier cannot be stored"));
            }
            if changed && !(hangar::backup(&path) && hangar::save(&path, &mut data)) {
                return Err(store_busy("hangar not written"));
            }
            Ok(())
        })
    }

    /// Writes what comes from the Basetool into the hangar, after a copy of the file.
    fn take(
        &self,
        pass: &Pass<'_>,
        takes: &[Take],
        catalog: &Catalog,
        builds: Builds,
        ships: &BTreeMap<String, Ship>,
    ) -> Result<(), ApiError> {
        let path = pass.paths.app_file(hangar::FILE);
        let recipes = |key: &str| self.recipes(key);
        let name_of = |guid: &str| self.name_of(guid);
        pass.apply_local(|| {
            let _lock = hangar::lock();
            let Some(mut data) = hangar::load_checked(&path) else { return Err(store_busy("hangar unreadable")) };
            if !hangar::backup(&path) {
                return Err(store_busy("no copy of the hangar"));
            }
            let taken = present(&data);
            hangar::edit_ships(&mut data, |entries| {
                for take in takes {
                    let (id, ext) = match take {
                        Take::New { id, ship, .. } | Take::Over { id, ship, .. } | Take::Remove { id, ship } => {
                            (id, ship)
                        }
                    };
                    let Some(ship) = ships.get(ext) else { continue };
                    let Some(entry) = entries.iter_mut().find(|e| ship_sync::external_id(e) == *ext) else { continue };
                    let stock = own_stock(entry);
                    // The spelling of the plan first, else that of the catalog.
                    let mut exact: Vec<String> = match get(entry, "belegung") {
                        Some(Value::Object(plan)) => plan.iter().map(|(path, _)| path.clone()).collect(),
                        _ => Vec::new(),
                    };
                    exact.extend(factory(catalog, &ship.type_bt).1);
                    // The equipment as the comparison saw it: with what was last changed in the plan.
                    let mut synced = entry.clone();
                    equipment::sync_entry(&mut synced, &stock);
                    let had = equipments(&synced, ext, &mut taken.clone(), &mut Lost::default())
                        .into_iter()
                        .find(|(_, i)| i == id)
                        .map(|(e, _)| e);
                    match take {
                        Take::New { remote, .. } => {
                            // A plan the pages made stays as it is and stays the active one.
                            if get(entry, "belegung").is_some_and(|p| matches!(p, Value::Object(m) if !m.is_empty())) {
                                equipment::ensure_stored(entry, &stock);
                            }
                            let empty = Equipment { name: remote.name.clone(), ..Equipment::default() };
                            let new = take_content(&empty, remote, &ship.type_bt, catalog, &recipes, builds);
                            equipment::add_stored(entry, &new, ID_KEY, id, &name_of, &exact);
                        }
                        Take::Over { remote, .. } => {
                            equipment::ensure_stored(entry, &stock);
                            let Some(had) = had else { continue };
                            let old = had.name.clone();
                            let mut new = take_content(&had, remote, &ship.type_bt, catalog, &recipes, builds);
                            new.name.clone_from(&remote.name);
                            equipment::replace_stored(entry, &old, &new, &name_of, &exact);
                        }
                        Take::Remove { .. } => {
                            equipment::ensure_stored(entry, &stock);
                            let Some(had) = had else { continue };
                            equipment::drop_stored(entry, &had.name, &stock, &name_of, &exact);
                        }
                    }
                }
            });
            if hangar::save(&path, &mut data) { Ok(()) } else { Err(store_busy("hangar not written")) }
        })
    }

    fn sync(&self, pass: &mut Pass<'_>, sub: &mut Map) -> Result<Map, ApiError> {
        let mut ships = ships(pass.state);
        let catalog = loadout_catalog::fetch(pass.conn, pass.paths)?;
        sub.retain(|(k, _)| !NOT_KEPT.contains(&k.as_str()));
        let mut server = pull_generic(pass.conn, &mut Map::new(), FEED, "loadoutId")?.0;
        let approved = get(sub, "approved") == Some(&Value::Bool(true));
        let path = pass.paths.app_file(hangar::FILE);
        let load = || hangar::load_checked(&path).ok_or_else(|| store_busy("hangar unreadable"));
        let data = load()?;
        // A ship is named as the hangar names it.
        for entry in hangar::ships(&data) {
            if let Some(ship) = ships.get_mut(&ship_sync::external_id(entry)) {
                ship.name = hangar::field_text(entry, "name").to_string();
            }
        }
        let mut input = State::read(sub);
        input.present = present(&data);
        // One answer for the whole pass, so both sides are read the same way.
        let builds = self.builds(&catalog, &server);
        let recipes = |key: &str| self.recipes(key);
        let mut remote = input.remotes(&server, &ships, &catalog, &recipes, builds);
        let mut locals = self.locals(&data, &ships, &catalog, builds, &mut input);
        let mut plan = input.plan(&locals, &remote, &ships, &catalog);
        let mut counts = Map::new();
        // The yes was to a preview: where something changed since, the new one is shown first.
        let shown = preview(&plan, &locals, &remote, &ships);
        let changed = approved && get(sub, "agreed").is_some_and(|agreed| holds_new_lines(&shown, agreed));
        if changed {
            sub.retain(|(k, _)| k != "approved");
            map_set(sub, "preview_changed", Value::Bool(true));
        }
        if !approved || changed {
            sub.retain(|(k, _)| k != "agreed");
            input.write(sub, &plan, &locals, &ships);
            map_set(sub, "preview", shown);
            map_set(&mut counts, "preview", Value::int(1));
            return Ok(counts);
        }
        input.keep(&plan.kept);
        // Stored before the hangar or the Basetool is touched: where the pass ends midway, nothing that was
        // found again or is on its way counts as a change of its own.
        input.store(pass, sub, &plan, &locals, &ships)?;
        self.keep_ids(pass, &locals)?;
        if !plan.reread.is_empty() {
            input.reread(&plan, builds);
            remote = input.remotes(&server, &ships, &catalog, &recipes, builds);
        }

        let taken = plan.take.iter().filter(|t| !matches!(t, Take::Remove { .. })).count();
        let removed_here = plan.take.len() - taken;
        if !plan.take.is_empty() {
            if let Err(error) = self.take(pass, &plan.take, &catalog, builds, &ships) {
                // Nothing came into the hangar: it is not on its way.
                input.base.values_mut().for_each(|base| base.taking = None);
                input.write(sub, &plan, &locals, &ships);
                return Err(error);
            }
            if let Some(hook) = &self.after_take {
                hook();
            }
            input.forget(&plan.forget);
            let data = load()?;
            input.present = present(&data);
            locals = self.locals(&data, &ships, &catalog, builds, &mut input);
            plan = input.plan(&locals, &remote, &ships, &catalog);
            input.store(pass, sub, &plan, &locals, &ships)?;
        }

        // All links of all sets first, then the rest. What frees a name (a rename, a removal) goes before
        // what takes one.
        let mut sets = loadout_sync::change_sets(&plan.link);
        let rest: Vec<_> = plan.write.iter().chain(&plan.create).cloned().collect();
        sets.extend(loadout_sync::change_sets(&rest));
        let sets: Vec<(Value, Vec<String>)> = sets.into_iter().map(|(set, ids)| (as_value(&set), ids)).collect();
        let Posted { failed, applied, paused, waiting, posted, .. } = send_unless_held(pass, ROUTE_LOADOUTS, &sets)?;
        // Only what arrived is counted as done.
        let arrived = |op: &&Op| posted.contains(&op.id) && !failed.iter().any(|(id, _, _)| *id == op.id);
        let done = |ops: &[Op]| ops.iter().filter(arrived).count();
        let removed_there = rest.iter().filter(arrived).filter(|op| op.op["op"] == "delete").count();
        let mut rejected = BTreeSet::new();
        for (id, kind, reason) in &failed {
            let why = if reason.is_empty() { kind.clone() } else { reason.clone() };
            if why == "REMOVED_ELSEWHERE" {
                input.elsewhere.insert(id.clone());
                input.answers.remove(id);
            } else {
                rejected.insert(id.clone());
            }
        }
        if applied > 0 {
            server = pull_generic(pass.conn, &mut Map::new(), FEED, "loadoutId")?.0;
            remote = input.remotes(&server, &ships, &catalog, &recipes, builds);
        }
        // The state after the pass: what is equal now is the new common state.
        let after = input.plan(&locals, &remote, &ships, &catalog);
        input.forget(&after.forget);
        // What was compared is no longer on its way, but for what waits to be sent or confirmed. A loadout this
        // pass could not look at keeps what it had.
        for (id, mut base) in after.compared.clone() {
            base.taking = None;
            if !paused || posted.contains(&id) {
                base.sending = None;
            }
            input.base.insert(id, base);
        }
        input.base.extend(after.settled.clone());
        input.elsewhere.retain(|id| input.present.contains(id));
        // The yes holds until a pass got this far.
        sub.retain(|(k, _)| k != "agreed" && k != "preview" && k != "preview_changed");
        input.write(sub, &after, &locals, &ships);
        for (name, value) in [
            ("linked", done(&plan.link)),
            ("created", done(&plan.create)),
            ("written", done(&plan.write) - removed_there),
            ("taken", taken),
            ("removed", removed_here + removed_there),
            ("questions", after.questions.len()),
            ("skipped", after.skipped.len()),
            ("rejected", rejected.len()),
            ("paused", usize::from(paused)),
            ("waiting", usize::from(waiting.is_some())),
        ] {
            map_set(&mut counts, name, Value::int(value as i64));
        }
        Ok(counts)
    }
}

/// What the area remembers between the passes.
struct State {
    base: BTreeMap<String, Base>,
    answers: BTreeMap<String, (Answer, Seen)>,
    /// Identifiers that had a loadout once: no other equipment gets one of them.
    retired: BTreeSet<String>,
    /// The identifiers in the hangar now; not remembered.
    present: BTreeSet<String>,
    kept_here: BTreeSet<String>,
    kept_there: BTreeSet<String>,
    elsewhere: BTreeSet<String>,
    /// What the positions of the qualities over there stand for, by loadout and slot.
    origins: BTreeMap<String, BTreeMap<String, Origin>>,
}

impl State {
    /// The loadouts over there; the qualities of those on a linked ship belong to ingredients. What is remembered of
    /// loadouts that are gone is dropped.
    fn remotes(
        &mut self,
        server: &BTreeMap<String, Value>,
        ships: &BTreeMap<String, Ship>,
        catalog: &Catalog,
        recipes: &loadout_sync::Recipes<'_>,
        builds: Builds,
    ) -> Vec<Remote> {
        let type_of: BTreeMap<&str, &str> = ships.values().map(|s| (s.ship_id.as_str(), s.type_bt.as_str())).collect();
        self.origins.retain(|id, _| server.contains_key(id));
        server
            .values()
            .filter_map(|v| {
                let json = as_json(v);
                let type_bt = json["shipId"].as_str().and_then(|id| type_of.get(id)).copied().unwrap_or_default();
                let mut remote = loadout_sync::remote(&json, type_bt, catalog)?;
                if !type_bt.is_empty() {
                    let mut seen = self.origins.remove(&remote.id).unwrap_or_default();
                    remote.understand(&mut seen, recipes, builds);
                    if !seen.is_empty() {
                        self.origins.insert(remote.id.clone(), seen);
                    }
                }
                Some(remote)
            })
            .collect()
    }

    /// The member decided what positions over there stand for: by the recipe of the build here.
    fn reread(&mut self, plan: &Plan, builds: Builds) {
        for (id, slots) in &plan.reread {
            for (path, names) in slots {
                if let Some(origin) = self.origins.get_mut(id).and_then(|seen| seen.get_mut(path)) {
                    origin.names.clone_from(names);
                    origin.build = builds.here;
                }
            }
        }
    }

    fn read(sub: &Map) -> State {
        let mut base = BTreeMap::new();
        if let Some(Value::Object(all)) = get(sub, "base") {
            for (id, entry) in all {
                let text = |key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
                base.insert(
                    id.clone(),
                    Base {
                        loadout_id: text("loadout"),
                        ship: text("ship"),
                        name: text("name"),
                        name_there: text("name_there"),
                        slots: match entry.get("slots") {
                            Some(Value::Object(slots)) => slots
                                .iter()
                                .filter_map(|(path, mark)| Some((path.clone(), mark.as_str()?.to_string())))
                                .collect(),
                            _ => BTreeMap::new(),
                        },
                        named: entry.get("named") == Some(&Value::Bool(true)),
                        open: entry.get("open") == Some(&Value::Bool(true)),
                        sending: entry.get("sending").map(read_expected),
                        taking: entry.get("taking").map(read_expected),
                    },
                );
            }
        }
        State {
            base,
            answers: match get(sub, "answers") {
                Some(Value::Object(all)) => {
                    all.iter().filter_map(|(k, v)| Some((k.clone(), read_answer(v)?))).collect()
                }
                _ => BTreeMap::new(),
            },
            retired: texts(sub, "retired").into_iter().collect(),
            present: BTreeSet::new(),
            kept_here: texts(sub, "kept_here").into_iter().collect(),
            kept_there: texts(sub, "kept_there").into_iter().collect(),
            elsewhere: texts(sub, "elsewhere").into_iter().collect(),
            origins: read_origins(sub),
        }
    }

    /// Forgets the states of loadouts that are gone on both sides.
    fn forget(&mut self, gone: &BTreeSet<String>) {
        self.base.retain(|id, _| !gone.contains(id));
        self.retired.extend(gone.iter().cloned());
    }

    /// The identifiers that stand for a loadout already.
    fn identifiers(&self) -> BTreeSet<String> {
        let kept = self.kept_here.iter().chain(&self.retired).chain(&self.elsewhere);
        self.base.keys().chain(kept).cloned().collect()
    }

    /// What the member keeps on one side only, from the answers that still hold.
    fn keep(&mut self, kept: &[(String, Option<String>)]) {
        for (id, there) in kept {
            self.kept_here.insert(id.clone());
            if let Some(there) = there {
                self.kept_there.insert(there.clone());
            }
            self.base.remove(id);
            self.elsewhere.remove(id);
            self.answers.remove(id);
        }
    }

    /// The identifiers a hangar without them may get back.
    fn lost(&self, present: &BTreeSet<String>) -> Lost {
        let linked = self
            .base
            .iter()
            .filter(|(id, _)| !present.contains(*id))
            .map(|(id, b)| ((b.ship.clone(), b.name.to_lowercase()), id.clone()))
            .collect();
        let kept = self.kept_here.iter().chain(&self.elsewhere).filter(|id| !present.contains(*id)).cloned().collect();
        Lost { linked, kept, found: BTreeSet::new() }
    }

    fn plan(&self, locals: &[Local], remote: &[Remote], ships: &BTreeMap<String, Ship>, catalog: &Catalog) -> Plan {
        let input = Input {
            local: locals,
            remote,
            base: self.base.clone(),
            answers: self.answers.clone(),
            present: self.present.clone(),
            kept_here: self.kept_here.clone(),
            kept_there: self.kept_there.clone(),
            // Nothing comes in for a ship whose type the catalog does not carry at present.
            ships: ships
                .iter()
                .filter(|(_, s)| catalog.types.contains_key(&s.type_bt))
                .map(|(ext, s)| (ext.clone(), s.ship_id.clone()))
                .collect(),
            elsewhere: self.elsewhere.clone(),
        };
        loadout_sync::plan(&input, catalog)
    }

    /// Writes the state to disk in the middle of the pass, with what `plan` is about to change.
    fn store(
        &mut self,
        pass: &Pass<'_>,
        sub: &mut Map,
        plan: &Plan,
        locals: &[Local],
        ships: &BTreeMap<String, Ship>,
    ) -> Result<(), ApiError> {
        self.base.extend(plan.expected.clone());
        self.write(sub, plan, locals, ships);
        let mut state = pass.state.clone();
        put_object(&mut state, STATE, sub.clone());
        pass.store(&mut state)
    }

    fn write(&self, sub: &mut Map, plan: &Plan, locals: &[Local], ships: &BTreeMap<String, Ship>) {
        let ship_name = |ext: &str| ships.get(ext).map_or_else(String::new, |s| s.name.clone());
        let base: Map = self
            .base
            .iter()
            .map(|(id, b)| {
                let fields =
                    [("loadout", &b.loadout_id), ("ship", &b.ship), ("name", &b.name), ("name_there", &b.name_there)];
                let mut entry: Map = fields.iter().map(|(k, v)| ((*k).to_string(), Value::str(v.as_str()))).collect();
                let slots = b.slots.iter().map(|(path, mark)| (path.clone(), Value::str(mark.as_str()))).collect();
                map_set(&mut entry, "slots", Value::Object(slots));
                for (key, set) in [("named", b.named), ("open", b.open)] {
                    if set {
                        map_set(&mut entry, key, Value::Bool(true));
                    }
                }
                for (key, expected) in [("sending", &b.sending), ("taking", &b.taking)] {
                    if let Some(expected) = expected {
                        map_set(&mut entry, key, write_expected(expected));
                    }
                }
                (id.clone(), Value::Object(entry))
            })
            .collect();
        map_set(sub, "base", Value::Object(base));
        // An answer stays until what it asks for has arrived, as long as what was asked about is unchanged.
        let answers: Map = self
            .answers
            .iter()
            .filter(|(id, _)| plan.answered.contains(*id))
            .map(|(id, (a, seen))| (id.clone(), write_answer(a.as_str(), seen)))
            .collect();
        map_set(sub, "answers", Value::Object(answers));
        let list = |set: &BTreeSet<String>| Value::Array(set.iter().map(Value::str).collect());
        map_set(sub, "kept_here", list(&self.kept_here));
        map_set(sub, "kept_there", list(&self.kept_there));
        map_set(sub, "elsewhere", list(&self.elsewhere));
        map_set(sub, "retired", list(&self.retired));
        map_set(sub, "origins", write_origins(&self.origins));
        let line = |fields: &[(&str, &str)]| {
            Value::Object(fields.iter().map(|(k, v)| ((*k).to_string(), Value::str(*v))).collect())
        };
        let questions = plan
            .questions
            .iter()
            .map(|q| {
                let mut line = match line(&[
                    ("id", &q.id),
                    ("ask", q.ask.as_str()),
                    ("ship", &ship_name(&q.ship)),
                    ("name", &q.name),
                    ("here_name", &q.seen.here_name),
                    ("here_mark", &q.seen.here_mark),
                    ("there_name", &q.seen.there_name),
                    ("there_mark", &q.seen.there_mark),
                ]) {
                    Value::Object(line) => line,
                    _ => Map::new(),
                };
                if !q.details.is_empty() {
                    map_set(&mut line, "details", Value::Array(q.details.iter().map(write_detail).collect()));
                }
                if !q.theirs {
                    map_set(&mut line, "only_mine", Value::Bool(true));
                }
                Value::Object(line)
            })
            .collect();
        map_set(sub, "questions", Value::Array(questions));
        let skipped = plan
            .skipped
            .iter()
            .map(|(ship, name, why)| line(&[("ship", &ship_name(ship)), ("name", name), ("why", why.as_str())]))
            .collect();
        map_set(sub, "skipped", Value::Array(skipped));
        // What stays as it is on both sides, with the reason.
        let local_only = locals
            .iter()
            .flat_map(|l| {
                let left = plan.left.get(&l.id).unwrap_or(&l.left);
                let ports = left.local_only.iter().map(move |slot| ("local_only", l, slot));
                // Moved ingredients stand as a question.
                let held = left.unplaced.iter().filter(|(_, why)| **why != Why::Moved);
                let qualities = held.map(move |(slot, why)| (why.as_str(), l, slot));
                ports.chain(qualities).chain(left.choice.iter().map(move |slot| ("choice", l, slot)))
            })
            .map(|(why, l, slot)| line(&[("ship", &l.ship_name), ("name", &l.name), ("slot", slot), ("why", why)]))
            .collect();
        map_set(sub, "local_only", Value::Array(local_only));
    }
}

fn write_detail(detail: &loadout_sync::Detail) -> Value {
    let number = |value: Option<u16>| value.map_or(Value::Null, |v| Value::int(i64::from(v)));
    Value::Object(vec![
        ("slot".to_string(), Value::str(detail.slot.as_str())),
        ("ingredient".to_string(), Value::str(detail.ingredient.as_str())),
        ("here".to_string(), number(Some(detail.here))),
        ("there".to_string(), number(detail.there)),
    ])
}

fn write_origins(origins: &BTreeMap<String, BTreeMap<String, Origin>>) -> Value {
    let one = |origin: &Origin| {
        let names: serde_json::Map<String, Json> =
            origin.names.iter().map(|(at, name)| (at.to_json().to_string(), Json::from(name.as_str()))).collect();
        serde_json::json!({"mark": origin.mark, "build": origin.build, "names": names})
    };
    let all: serde_json::Map<String, Json> = origins
        .iter()
        .map(|(id, slots)| (id.clone(), slots.iter().map(|(path, origin)| (path.clone(), one(origin))).collect()))
        .collect();
    as_value(&Json::Object(all))
}

fn read_origins(sub: &Map) -> BTreeMap<String, BTreeMap<String, Origin>> {
    let one = |value: &Json| {
        let names = value["names"].as_object()?.iter().map(|(at, name)| {
            let at = serde_json::from_str(at).ok().and_then(|at| Position::from_json(&at))?;
            Some((at, name.as_str()?.to_string()))
        });
        let names = names.collect::<Option<Vec<_>>>()?;
        Some(Origin { mark: value["mark"].as_str()?.to_string(), build: value["build"].as_u64(), names })
    };
    let Some(Json::Object(all)) = get(sub, "origins").map(as_json) else { return BTreeMap::new() };
    all.into_iter()
        .filter_map(|(id, slots)| {
            let slots = slots.as_object()?.iter().filter_map(|(path, v)| Some((path.clone(), one(v)?))).collect();
            Some((id, slots))
        })
        .collect()
}

fn write_expected(expected: &Expected) -> Value {
    let mut out = Map::new();
    if let Some(name) = &expected.name {
        map_set(&mut out, "name", Value::str(name.as_str()));
    }
    if let Some(slots) = &expected.slots {
        let slots = slots.iter().map(|(path, mark)| (path.clone(), Value::str(mark.as_str()))).collect();
        map_set(&mut out, "slots", Value::Object(slots));
    }
    Value::Object(out)
}

fn read_expected(value: &Value) -> Expected {
    let slots = match value.get("slots") {
        Some(Value::Object(slots)) => {
            Some(slots.iter().filter_map(|(path, mark)| Some((path.clone(), mark.as_str()?.to_string()))).collect())
        }
        _ => None,
    };
    Expected { name: value.get("name").and_then(Value::as_str).map(str::to_string), slots }
}

/// Whether `shown` holds a line that the preview the member agreed to did not; a line with other content is one.
fn holds_new_lines(shown: &Value, agreed: &Value) -> bool {
    match (shown, agreed) {
        (Value::Array(shown), Value::Array(agreed)) => shown.iter().any(|line| !agreed.contains(line)),
        _ => shown != agreed,
    }
}

/// The qualities of a loadout for the preview: slot, ingredient and value, without what is held back.
fn qualities(content: &loadout_sync::Content, held: &BTreeMap<String, Why>) -> Value {
    let parts = content.parts.iter().filter(|(path, _)| !held.contains_key(*path));
    let lines = parts.flat_map(|(path, part)| {
        part.qualities.iter().map(move |q| {
            Value::Object(vec![
                ("slot".to_string(), Value::str(path.as_str())),
                ("ingredient".to_string(), Value::str(q.name.as_str())),
                ("value".to_string(), Value::int(i64::from(q.value))),
            ])
        })
    });
    Value::Array(lines.collect())
}

/// What the first sync would do, for the member to agree to.
fn preview(plan: &Plan, locals: &[Local], remote: &[Remote], ships: &BTreeMap<String, Ship>) -> Value {
    let named = |id: &str| {
        locals.iter().find(|l| l.id == id).map_or_else(Default::default, |l| (l.ship_name.clone(), l.name.clone()))
    };
    let line = |what: &str, ship: &str, name: &str, mark: String, qualities: Value| {
        Value::Object(vec![
            ("what".to_string(), Value::str(what)),
            ("ship".to_string(), Value::str(ship)),
            ("name".to_string(), Value::str(name)),
            ("mark".to_string(), Value::str(mark)),
            ("qualities".to_string(), qualities),
        ])
    };
    let here = |id: &str| locals.iter().find(|l| l.id == id).map(|l| qualities(&l.content, &l.left.unplaced));
    let mark = |id: &str| locals.iter().find(|l| l.id == id).map(|l| l.left.shown_mark(&l.content)).unwrap_or_default();
    let mut out = Vec::new();
    for (what, ops) in [("link", &plan.link), ("create", &plan.create)] {
        for op in ops {
            let (ship, name) = named(&op.id);
            // A link of a loadout that is not here yet stands as taken over below.
            if !name.is_empty() {
                // Of a link what is read over there: that is the side whose places may be read wrongly.
                let there = remote.iter().find(|r| op.op["loadoutId"] == r.id.as_str());
                let shown = there.map(|r| qualities(&r.content, &r.unplaced)).or_else(|| here(&op.id));
                out.push(line(what, &ship, &name, mark(&op.id), shown.unwrap_or(Value::Null)));
            }
        }
    }
    for take in &plan.take {
        if let Take::New { ship, remote, .. } = take {
            let ship = ships.get(ship).map_or_else(String::new, |s| s.name.clone());
            let shown = qualities(&remote.content, &remote.unplaced);
            out.push(line("take", &ship, &remote.name, remote.content.mark(), shown));
        }
    }
    Value::Array(out)
}

/// The member agreed to the preview of the first sync. `shown` is the preview the button stood under: the
/// next pass compares it with what it would do then. A button is applied again by a pass that was running, so
/// it says nothing about a preview that is gone.
pub fn approve(state: &mut Map, shown: &Value) {
    let mut sub = take_object(state, STATE);
    if get(&sub, "preview").is_some() {
        map_set(&mut sub, "approved", Value::Bool(true));
        map_set(&mut sub, "agreed", shown.clone());
    }
    put_object(state, STATE, sub);
}

fn write_answer(word: &str, seen: &Seen) -> Value {
    let fields = [
        ("answer", word),
        ("here_name", &seen.here_name),
        ("here_mark", &seen.here_mark),
        ("there_name", &seen.there_name),
        ("there_mark", &seen.there_mark),
    ];
    Value::Object(fields.iter().map(|(k, v)| ((*k).to_string(), Value::str(*v))).collect())
}

/// What a line of the open questions was asked about.
pub fn seen_of(question: &Value) -> Seen {
    let text = |key: &str| question.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    Seen {
        here_name: text("here_name"),
        here_mark: text("here_mark"),
        there_name: text("there_name"),
        there_mark: text("there_mark"),
    }
}

fn read_answer(value: &Value) -> Option<(Answer, Seen)> {
    let word = value.get("answer").and_then(Value::as_str)?;
    Some((Answer::parse(word)?, seen_of(value)))
}

/// The member's answer to one question. `seen` is what the button stood under: the answer counts only while
/// that still holds.
pub fn answer(state: &mut Map, id: &str, answer: Answer, seen: &Seen) {
    let mut sub = take_object(state, STATE);
    let mut answers = take_object(&mut sub, "answers");
    map_set(&mut answers, id, write_answer(answer.as_str(), seen));
    put_object(&mut sub, "answers", answers);
    put_object(state, STATE, sub);
}

impl Area for LoadoutArea {
    fn name(&self) -> &'static str {
        STATE
    }

    fn runs(&self, ready: &[&'static str], _capabilities: &[String]) -> bool {
        ready.contains(&SETTING_SHIPS)
    }

    fn isolated(&self) -> bool {
        true
    }

    fn run(&mut self, pass: &mut Pass<'_>) -> Result<Map, ApiError> {
        if !pass.paths.on(SETTING_LOADOUTS) {
            return Ok(Map::new());
        }
        if !pass.granted(SCOPES_LOADOUTS) || !pass.granted(&[CATALOG_ITEMS]) {
            return Ok(vec![("no_right".into(), Value::int(1))]);
        }
        if !hangar::file_ok(&pass.paths.app_file(hangar::FILE)) {
            return Ok(vec![("unreadable".into(), Value::int(1))]);
        }
        let mut sub = take_object(pass.state, STATE);
        let result = self.sync(pass, &mut sub);
        put_object(pass.state, STATE, sub);
        result
    }

    fn forget(&mut self) {}
}
