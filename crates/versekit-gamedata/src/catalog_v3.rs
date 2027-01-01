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

//! The rows of the selective queries of p4kx (catalog format 3) in the plain form the readers of this crate take:
//! every value without its source wrapper, numbers as JSON numbers, and texts as `{"key", "en"}`.
//!
//! Format 3 wraps every value as `{"state", "value", "sourceUsesRefs", ..}` (or, with markers only, as
//! `{"state", "value", "containsEncryptedSource"}`; the value counts where the state is `present`), states 64-bit
//! integers as
//! `{"type": "int64", "value": "3000"}` and floats as `{"rawBits", "finite"}`, and names a text by a reference
//! (`"text:18:@RepStanding_Rank2"`) into the text rows of the result.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::{Map, Value};

/// Every row of `rows` serialized and made plain, one at a time, so the wrapped form of all rows is never held at once.
pub(crate) fn plain_rows<T: Serialize>(rows: &[T]) -> Result<Vec<Value>, serde_json::Error> {
    rows.iter().map(|row| serde_json::to_value(row).map(plain)).collect()
}

/// The states p4kx gives a sourced value (`SourceValueState`); only `present` carries a value.
const SOURCE_STATES: [&str; 6] = ["present", "absent", "null", "unreadable", "unsupported", "invalid"];

/// Whether `map` is a source wrapper of format 3: a `state` of [`SOURCE_STATES`] and a `value`, with or without the
/// references of its source (`sourceUsesRefs`) or the marker of encrypted sources (`containsEncryptedSource`).
fn is_source_wrapper(map: &Map<String, Value>) -> bool {
    map.contains_key("value")
        && map.get("state").and_then(Value::as_str).is_some_and(|state| SOURCE_STATES.contains(&state))
}

/// The keys a stored float can have.
const FLOAT_KEYS: [&str; 3] = ["type", "rawBits", "finite"];

/// A 32-bit number widened to 64 bits shows its binary noise (25.700000762939453): the shortest text of the 32-bit
/// number is the value the data state (25.7).
fn single_width(number: f64) -> Value {
    #[allow(clippy::cast_possible_truncation)]
    let narrow = number as f32;
    narrow.to_string().parse::<f64>().map_or(Value::Null, Value::from)
}

/// `value` without the source wrappers of format 3: the value of a wrapper whose state is `present` (also `false`,
/// `0` and empty ones), `null` for any other state.
pub(crate) fn plain(value: Value) -> Value {
    match value {
        Value::Object(mut map) => {
            if is_source_wrapper(&map) {
                let present = map.get("state").and_then(Value::as_str) == Some("present");
                return map.remove("value").filter(|_| present).map_or(Value::Null, plain);
            }
            if map.len() == 2 && map.contains_key("type") && map.contains_key("value") {
                let number = map.remove("value").unwrap_or(Value::Null);
                return match number {
                    Value::String(text) => text
                        .parse::<i64>()
                        .map(Value::from)
                        .or_else(|_| text.parse::<u64>().map(Value::from))
                        .or_else(|_| text.parse::<f64>().map(Value::from))
                        .unwrap_or(Value::String(text)),
                    other => plain(other),
                };
            }
            // A stored float: `{"rawBits", "finite"}`, with or without its width as `type`.
            if map.contains_key("rawBits")
                && map.contains_key("finite")
                && map.keys().all(|key| FLOAT_KEYS.contains(&key.as_str()))
            {
                let single = map.get("type").and_then(Value::as_str) == Some("f32");
                let finite = map.remove("finite").map_or(Value::Null, plain);
                return match finite.as_f64() {
                    Some(number) if single => single_width(number),
                    _ => finite,
                };
            }
            Value::Object(map.into_iter().map(|(key, value)| (key, plain(value))).collect())
        }
        Value::Array(list) => Value::Array(list.into_iter().map(plain).collect()),
        other => other,
    }
}

/// The texts of a query result by their reference: the text key and its English text, if any.
#[derive(Debug, Default)]
pub(crate) struct Texts(HashMap<String, (String, Option<String>)>);

impl Texts {
    /// From the serialized text rows of a result (`game_texts`, `public_names`).
    pub(crate) fn read<T: Serialize>(rows: &[T]) -> Result<Self, serde_json::Error> {
        let mut texts = HashMap::new();
        for row in plain_rows(rows)? {
            let (Some(id), Some(key)) = (row.get("id").and_then(Value::as_str), row.get("key").and_then(Value::as_str))
            else {
                continue;
            };
            let english = row
                .pointer("/translations/en/displayText")
                .or_else(|| row.pointer("/translations/en/sourceText"))
                .and_then(Value::as_str)
                .map(str::to_string);
            texts.insert(id.to_string(), (key.to_string(), english));
        }
        Ok(Self(texts))
    }

    /// The texts of several text row lists of one result, in one table.
    pub(crate) fn add<T: Serialize>(&mut self, rows: &[T]) -> Result<(), serde_json::Error> {
        self.0.extend(Self::read(rows)?.0);
        Ok(())
    }

    /// `value` with every text reference it holds, at any depth, in the form of format 2 (see [`Texts::text`]).
    pub(crate) fn resolve(&self, value: Value) -> Value {
        match value {
            Value::String(id) if (id.starts_with("text:") || id.starts_with("name:")) && self.0.contains_key(&id) => {
                self.text(&Value::String(id))
            }
            Value::Object(map) => {
                Value::Object(map.into_iter().map(|(key, value)| (key, self.resolve(value))).collect())
            }
            Value::Array(list) => Value::Array(list.into_iter().map(|value| self.resolve(value)).collect()),
            other => other,
        }
    }

    /// The text `reference` names in the form of format 2 (`{"key", "en"}`); `null` for an unknown reference.
    pub(crate) fn text(&self, reference: &Value) -> Value {
        let Some((key, english)) = reference.as_str().and_then(|id| self.0.get(id)) else {
            return Value::Null;
        };
        let mut text = Map::new();
        text.insert("key".into(), Value::from(key.as_str()));
        text.insert("en".into(), english.as_deref().map_or(Value::Null, Value::from));
        Value::Object(text)
    }
}

/// Every row of `rows` made plain with its texts resolved.
pub(crate) fn rows_with_texts<T: Serialize>(rows: &[T], texts: &Texts) -> Result<Vec<Value>, serde_json::Error> {
    rows.iter().map(|row| serde_json::to_value(row).map(|row| texts.resolve(plain(row)))).collect()
}

/// [`reputation_catalog_of`] for a checked reputation query.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn reputation_catalog(
    snapshot: &p4kx_export::catalog_queries::ReputationSnapshot<'_>,
) -> Result<Vec<u8>, serde_json::Error> {
    reputation_catalog_of(
        snapshot.faction_reputations.as_ref().map(|family| family.rows.as_slice()),
        snapshot.scopes.as_ref().map(|family| family.rows.as_slice()),
        snapshot.standings.as_ref().map(|family| family.rows.as_slice()),
        &snapshot.game_texts,
        &snapshot.public_names,
    )
}

/// The reputation definitions of a reputation query as a catalog of format 2: `factionReputations`,
/// `reputationScopes` (each also with the GUIDs of its standings in their order, `standingGuids`) and
/// `reputationStandings`, every text as `{"key", "en"}`.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn reputation_catalog_of<F: Serialize, S: Serialize, T: Serialize, G: Serialize, P: Serialize>(
    factions: Option<&[F]>,
    scopes: Option<&[S]>,
    standings: Option<&[T]>,
    game_texts: &[G],
    public_names: &[P],
) -> Result<Vec<u8>, serde_json::Error> {
    let mut texts = Texts::read(game_texts)?;
    texts.add(public_names)?;
    let mut catalog = Map::new();
    if let Some(factions) = factions {
        catalog.insert("factionReputations".into(), Value::Array(rows_with_texts(factions, &texts)?));
    }
    if let Some(scopes) = scopes {
        let mut rows = rows_with_texts(scopes, &texts)?;
        for scope in &mut rows {
            let guids: Vec<Value> = scope
                .pointer("/standingMap/standings")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|link| link.get("guid").cloned())
                .collect();
            if let Value::Object(map) = scope {
                map.insert("standingGuids".into(), Value::Array(guids));
            }
        }
        catalog.insert("reputationScopes".into(), Value::Array(rows));
    }
    if let Some(standings) = standings {
        catalog.insert("reputationStandings".into(), Value::Array(rows_with_texts(standings, &texts)?));
    }
    serde_json::to_vec(&Value::Object(catalog))
}

/// The contracts of a contract query as a catalog of format 2: `contracts` (each row with its `title` and
/// `description` as `{"key", "en"}`, taken from the titles of the same contract) and `contractLocationQueries`.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn contract_catalog(
    snapshot: &p4kx_export::catalog_queries::ContractSnapshot<'_>,
) -> Result<Vec<u8>, serde_json::Error> {
    let mut texts = Texts::read(&snapshot.game_texts)?;
    texts.add(&snapshot.public_names)?;
    // The titles name the contract they belong to by its source (`contract`), the rows by `source`.
    let mut titles: HashMap<String, (Value, Value)> = HashMap::new();
    for title in plain_rows(&snapshot.mission_titles)? {
        let Some(source) = title.get("contract").map(Value::to_string) else { continue };
        let text = |field: &str| title.get(field).map_or(Value::Null, projected_text);
        titles.entry(source).or_insert_with(|| (text("title"), text("description")));
    }
    let mut rows = rows_with_texts(&snapshot.rows, &texts)?;
    for row in &mut rows {
        numeric_amounts(row);
        let named = row.get("source").map(Value::to_string).and_then(|source| titles.get(&source)).cloned();
        if let (Some((title, description)), Value::Object(map)) = (named, row) {
            map.entry("title").or_insert(title);
            map.entry("description").or_insert(description);
        }
    }
    let queries = plain_rows(&snapshot.location_queries)?;
    let mut catalog = Map::new();
    catalog.insert("contracts".into(), Value::Array(rows));
    catalog.insert("contractLocationQueries".into(), Value::Array(queries));
    serde_json::to_vec(&Value::Object(catalog))
}

/// [`contract_summary_catalog_of`] for a checked summary query.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn contract_summary_catalog(
    view: &p4kx_export::catalog_queries::ContractSummariesWithShipSpawns<'_>,
) -> Result<Vec<u8>, serde_json::Error> {
    let summaries = view.summaries();
    contract_summary_catalog_of(
        view.rows(),
        &summaries.game_texts,
        &summaries.public_names,
        &summaries.location_queries,
        view.ship_spawns(),
    )
}

/// The contract summaries of a summary query as a catalog of format 2, in the same form as [`contract_catalog`]:
/// `contracts` (each row with its `title` and `description` as `{"key", "en"}` and its `shipSpawns`),
/// `contractLocationQueries` and `contractShipSpawns`.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn contract_summary_catalog_of<'r, C, L, G, P, Q, S>(
    summaries: impl Iterator<Item = (&'r C, &'r [L])>,
    game_texts: &[G],
    public_names: &[P],
    location_queries: &[Q],
    ship_spawns: &[S],
) -> Result<Vec<u8>, serde_json::Error>
where
    C: Serialize + 'r,
    L: Serialize + 'r,
    G: Serialize,
    P: Serialize,
    Q: Serialize,
    S: Serialize,
{
    let mut texts = Texts::read(game_texts)?;
    texts.add(public_names)?;
    let mut rows = Vec::new();
    for (summary, links) in summaries {
        let mut row = plain(serde_json::to_value(summary)?);
        // The title and the description name their key as a reference (`text:52:@Key`) beside their English text:
        // taken out before the references are resolved, so that the key stays the key.
        let (title, description) = match &mut row {
            Value::Object(map) => (map.remove("title"), map.remove("description")),
            _ => (None, None),
        };
        let mut row = texts.resolve(row);
        numeric_amounts(&mut row);
        if let Value::Object(map) = &mut row {
            map.insert("title".into(), title.as_ref().map_or(Value::Null, projected_text));
            map.insert("description".into(), description.as_ref().map_or(Value::Null, projected_text));
            map.insert("shipSpawns".into(), Value::Array(plain_rows(links)?));
        }
        rows.push(row);
    }
    let queries = plain_rows(location_queries)?;
    let mut catalog = Map::new();
    catalog.insert("contracts".into(), Value::Array(rows));
    catalog.insert("contractLocationQueries".into(), Value::Array(queries));
    catalog.insert("contractShipSpawns".into(), Value::Array(plain_rows(ship_spawns)?));
    serde_json::to_vec(&Value::Object(catalog))
}

/// [`location_catalog_of`] for a checked template query.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn location_catalog(
    snapshot: &p4kx_export::catalog_queries::MissionLocationTemplateSnapshot<'_>,
) -> Result<Vec<u8>, serde_json::Error> {
    location_catalog_of(&snapshot.rows, &snapshot.game_texts)
}

/// The mission location templates of a template query as a catalog of format 2 (`missionLocationTemplates`), each
/// tag (`tags`, `producesTags`, `consumesTags`) as its path, or the GUID it names when that tag is missing; a tag
/// with neither is left out.
///
/// # Errors
///
/// When a row cannot be serialized.
pub(crate) fn location_catalog_of<R: Serialize, G: Serialize>(
    templates: &[R],
    game_texts: &[G],
) -> Result<Vec<u8>, serde_json::Error> {
    let texts = Texts::read(game_texts)?;
    let mut rows = rows_with_texts(templates, &texts)?;
    for row in &mut rows {
        for pointer in [
            "/tags",
            "/producesTags/positiveTags",
            "/producesTags/negativeTags",
            "/consumesTags/positiveTags",
            "/consumesTags/negativeTags",
        ] {
            // A tag with neither a path nor a GUID names nothing a query could search for: left out.
            if let Some(Value::Array(tags)) = row.pointer_mut(pointer) {
                *tags = tags.iter().filter_map(|tag| tag_name(tag).map(Value::String)).collect();
            }
        }
    }
    let mut catalog = Map::new();
    catalog.insert("missionLocationTemplates".into(), Value::Array(rows));
    serde_json::to_vec(&Value::Object(catalog))
}

/// Every `amount` in `value`, at any depth, that format 3 states as the text of a whole number, as that number
/// (format 2 has numbers there, e.g. `reputationGains[].amount`).
fn numeric_amounts(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map.iter_mut() {
                if key == "amount"
                    && let Some(number) = inner.as_str().and_then(|text| text.parse::<i64>().ok())
                {
                    *inner = Value::from(number);
                } else {
                    numeric_amounts(inner);
                }
            }
        }
        Value::Array(list) => list.iter_mut().for_each(numeric_amounts),
        _ => {}
    }
}

/// The equipment the ship slots are read from (`ship_slots::Catalogs`) as one catalog of format 2: `ships` (the
/// catalog rows of the ship sources), `items` (each item definition with the type, subtype, size, grade, tags,
/// manufacturer and name of its attachment component), `loadouts` (the resolved loadouts, each port with what
/// `ship_slots` reads), `manufacturers` (each with its name) and `source.build`.
///
/// # Errors
///
/// When p4kx cannot read one of the datasets, or a row cannot be serialized.
pub(crate) fn slot_catalog(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    build: Option<&p4kx_archive::Build>,
) -> Result<Value, Failure> {
    use p4kx_export::catalog_queries::CatalogRecordSelection::All;
    let (ships, slugs) = ship_and_slug_rows(parsed, None)?;
    let (items, _visited) = item_rows(parsed, None)?;
    // One owner at a time: only the pruned port tree of each is kept, never the full rows of all.
    let mut loadouts = Vec::new();
    let _visited = parsed.visit_loadouts::<Failure>(All, None, |owner| {
        loadouts.extend(loadout_of(owner)?);
        Ok(())
    })?;
    let makers = maker_rows(parsed, None)?;
    Ok(slot_catalog_of(ships, items, loadouts, makers, build, slugs))
}

/// The error of a reading of the equipment: of p4kx or of the serialization of a row.
pub(crate) type Failure = Box<dyn std::error::Error + Send + Sync>;

/// The ship sources of the catalog in the form of format 2 ([`ship_of`]), only those of the ships and the ground
/// vehicles ([`ship_record`]), and the curated store names of the ships, mapped by p4kx against all physical ships.
///
/// # Errors
///
/// When p4kx cannot read the ship sources, or a row cannot be serialized.
pub(crate) fn ship_and_slug_rows(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    cancel: Option<&p4kx_extraction::CancelToken>,
) -> Result<(Vec<Value>, Vec<Value>), Failure> {
    Ok(parsed.with_ship_sources_and_store_slugs(
        cancel,
        |snapshot, slugs, _summary| -> Result<(Vec<Value>, Vec<Value>), serde_json::Error> {
            let mut texts = Texts::read(snapshot.public_names())?;
            texts.add(snapshot.game_texts())?;
            let ships: Vec<Value> = snapshot.rows().iter().map(|row| ship_of(row, &texts)).collect::<Result<_, _>>()?;
            Ok((ships.into_iter().filter(ship_record).collect(), plain_rows(slugs)?))
        },
    )??)
}

/// [`ship_and_slug_rows`] from the values-only query: no field origins and no dependency assessment.
pub(crate) fn light_ship_and_slug_rows(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    cancel: Option<&p4kx_extraction::CancelToken>,
) -> Result<(Vec<Value>, Vec<Value>), Failure> {
    Ok(parsed.values_only().with_ship_sources_and_store_slugs(
        cancel,
        |values, slugs, _summary| -> Result<(Vec<Value>, Vec<Value>), serde_json::Error> {
            let mut texts = Texts::read(&values.public_names)?;
            texts.add(&values.game_texts)?;
            let ships: Vec<Value> =
                values.rows.iter().map(|row| light_ship_of(row, &texts)).collect::<Result<_, _>>()?;
            Ok((ships.into_iter().filter(ship_record).collect(), plain_rows(slugs)?))
        },
    )??)
}

/// How much a visit of the item definitions went through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ItemCounts {
    /// Whether the archive declares the family of the items.
    pub(crate) available: bool,
    pub(crate) owners: usize,
    pub(crate) rows: usize,
    /// Records of owners whose body could not be read.
    pub(crate) unreadable: usize,
}

/// Every item definition of the archive in the slim form of format 2 ([`item_of`]), one item at a time, and what
/// the visit says about the items it went through.
///
/// # Errors
///
/// When p4kx cannot read the item definitions, or a row cannot be serialized.
pub(crate) fn item_rows(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    cancel: Option<&p4kx_extraction::CancelToken>,
) -> Result<(Vec<Value>, ItemCounts), Failure> {
    use p4kx_export::catalog_queries::CatalogRecordSelection::All;
    let mut items = Vec::new();
    let visited = parsed.visit_item_definitions::<Failure>(
        p4kx_export::catalog_queries::equipment::ItemDefinitionSelection::Records(All),
        cancel,
        |_index, snapshot| {
            let mut texts = Texts::read(snapshot.public_names())?;
            texts.add(snapshot.game_texts())?;
            items.extend(rows_with_texts(snapshot.rows(), &texts)?.iter().map(item_of));
            Ok(())
        },
    )?;
    let counts = ItemCounts {
        available: matches!(visited.availability(), p4kx_export::catalog_queries::DatasetAvailability::Available),
        owners: visited.owner_count(),
        rows: visited.row_count(),
        unreadable: visited.coverage().unreadable_bodies.len(),
    };
    Ok((items, counts))
}

/// The manufacturers of the archive, each with its name ([`maker_of`]).
///
/// # Errors
///
/// When p4kx cannot read the manufacturers, or a row cannot be serialized.
pub(crate) fn maker_rows(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    cancel: Option<&p4kx_extraction::CancelToken>,
) -> Result<Vec<Value>, Failure> {
    use p4kx_export::catalog_queries::CatalogRecordSelection::All;
    Ok(parsed.with_manufacturers(All, cancel, |snapshot| -> Result<Vec<Value>, serde_json::Error> {
        let mut texts = Texts::read(&snapshot.public_names)?;
        texts.add(&snapshot.game_texts)?;
        Ok(rows_with_texts(&snapshot.rows, &texts)?.into_iter().map(maker_of).collect())
    })??)
}

/// [`maker_rows`] from the values-only query of the names.
pub(crate) fn light_maker_rows(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    cancel: Option<&p4kx_extraction::CancelToken>,
) -> Result<Vec<Value>, Failure> {
    use p4kx_export::catalog_queries::CatalogRecordSelection::All;
    Ok(parsed
        .values_only()
        .with_manufacturer_names(All, cancel, |values| named_makers(&values.rows, &values.public_names))??)
}

/// Each manufacturer with its GUID and its full name.
fn named_makers<P: Serialize>(
    makers: &[p4kx_export::catalog_queries::ManufacturerName],
    public_names: &[P],
) -> Result<Vec<Value>, serde_json::Error> {
    let texts = Texts::read(public_names)?;
    makers
        .iter()
        .map(|maker| {
            let name = texts.resolve(plain(serde_json::to_value(&maker.name)?));
            Ok(serde_json::json!({"guid": maker.guid.to_string(), "name": name}))
        })
        .collect()
}

/// [`item_rows`] from the values-only part index.
pub(crate) fn compact_item_rows(
    parsed: &p4kx_export::catalog_queries::ParsedCatalogQueries<'_>,
    cancel: Option<&p4kx_extraction::CancelToken>,
) -> Result<(Vec<Value>, ItemCounts), Failure> {
    use p4kx_export::catalog_queries::CatalogRecordSelection::All;
    let mut items = Vec::new();
    let visited = parsed.values_only().visit_part_index::<Failure>(
        p4kx_export::catalog_queries::equipment::ItemDefinitionSelection::Records(All),
        cancel,
        |_index, part| {
            let name = match part.name {
                Some(name) => {
                    let row = plain(serde_json::to_value(name)?);
                    let english = row
                        .pointer("/translations/en/displayText")
                        .or_else(|| row.pointer("/translations/en/sourceText"))
                        .cloned()
                        .unwrap_or(Value::Null);
                    serde_json::json!({"key": row.get("key").cloned().unwrap_or(Value::Null), "en": english})
                }
                None => Value::Null,
            };
            let number = |value| -> Result<Value, serde_json::Error> { Ok(plain(serde_json::to_value(value)?)) };
            let tags: Vec<&str> = part.tags.map(|text| text.split_whitespace().collect()).unwrap_or_default();
            items.push(serde_json::json!({
                "guid": part.guid.to_string(),
                "className": part.class_name,
                "name": name,
                "type": part.item_type,
                "subType": part.item_subtype,
                "size": number(part.size)?,
                "grade": number(part.grade)?,
                "tags": tags,
            }));
            Ok(())
        },
    )?;
    let counts = ItemCounts {
        available: matches!(visited.availability, p4kx_export::catalog_queries::DatasetAvailability::Available),
        owners: visited.owner_count,
        rows: items.len(),
        unreadable: visited.selection.unreadable_bodies.len(),
    };
    Ok((items, counts))
}

/// The port tree of one owner of the compact slot visit, in the form of [`port_tree`].
pub(crate) fn compact_loadout_of(
    entity_guid: p4kx_extraction::Guid,
    slots: Option<&[p4kx_export::catalog_queries::slot_owner::Slot<'_>]>,
) -> Option<Value> {
    let slots = slots?;
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); slots.len()];
    let mut roots = Vec::new();
    for (index, slot) in slots.iter().enumerate() {
        match slot.parent {
            Some(parent) => children[parent].push(index),
            None => roots.push(index),
        }
    }
    fn port(
        index: usize,
        slots: &[p4kx_export::catalog_queries::slot_owner::Slot<'_>],
        children: &[Vec<usize>],
    ) -> Value {
        let slot = &slots[index];
        let types: Vec<Value> =
            slot.types().map(|kind| serde_json::json!({"type": kind.item_type, "subTypes": kind.sub_types})).collect();
        let ports: Vec<Value> = children[index].iter().map(|below| port(*below, slots, children)).collect();
        serde_json::json!({
            "name": slot.name,
            "minSize": slot.min_size,
            "maxSize": slot.max_size,
            "types": types,
            "flags": slot.flags,
            "portTags": slot.port_tags,
            "requiredTags": slot.required_tags,
            "itemGuid": slot.item_guid.map(|guid| guid.to_string()),
            "itemClassName": slot.item_class_name,
            "dockedVehicle": slot.docked_vehicle,
            "ports": ports,
        })
    }
    let ports: Vec<Value> = roots.iter().map(|root| port(*root, slots, &children)).collect();
    Some(serde_json::json!({"entityGuid": entity_guid.to_string(), "ports": ports}))
}

/// The pruned port tree of one owner of a loadout visit ([`port_tree`]); `None` for an owner whose loadout could not
/// be resolved, which the full read leaves out as well.
///
/// # Errors
///
/// When the row cannot be serialized.
pub(crate) fn loadout_of(
    owner: &p4kx_export::catalog_queries::equipment::LoadoutOwnerSnapshot,
) -> Result<Option<Value>, serde_json::Error> {
    owner.row.as_ref().map(|row| serde_json::to_value(row).map(|row| port_tree(plain(row)))).transpose()
}

/// The ships, items, loadouts (in the order of the visit) and manufacturers as one catalog of format 2, with the
/// build of the archive as `source.build`.
pub(crate) fn slot_catalog_of(
    ships: Vec<Value>,
    items: Vec<Value>,
    loadouts: Vec<Value>,
    makers: Vec<Value>,
    build: Option<&p4kx_archive::Build>,
    slugs: Vec<Value>,
) -> Value {
    let mut catalog = Map::new();
    catalog.insert("shipStoreSlugs".into(), Value::Array(slugs));
    catalog.insert("ships".into(), Value::Array(ships));
    catalog.insert("items".into(), Value::Array(items));
    catalog.insert("loadouts".into(), Value::Array(loadouts));
    catalog.insert("manufacturers".into(), Value::Array(makers));
    let mut stated = Map::new();
    if let Some(build) = build {
        stated.insert("branch".into(), Value::from(build.branch()));
        stated.insert("changeNumber".into(), Value::from(build.change_number()));
    }
    let mut source = Map::new();
    source.insert("build".into(), Value::Object(stated));
    catalog.insert("source".into(), Value::Object(source));
    Value::Object(catalog)
}

/// A ship source of format 3 in the form of format 2: GUID and class name of its record, name, manufacturer (of the
/// vehicle, else of its attachment definition), playability and the cargo of ordinary freight (`null` when unknown,
/// without the storage of workbenches, fabricators and mining).
fn ship_of(
    ship: &p4kx_export::catalog_queries::equipment::ShipSource<'_>,
    texts: &Texts,
) -> Result<Value, serde_json::Error> {
    ship_row(
        ShipParts {
            header: serde_json::to_value(ship.source())?,
            vehicle_manufacturer: serde_json::to_value(ship.vehicle_manufacturer())?,
            attachment_manufacturer: serde_json::to_value(ship.attachment_manufacturer())?,
            insurance: serde_json::to_value(ship.insurance())?,
            name: serde_json::to_value(ship.name())?,
            playability: serde_json::to_value(ship.playability())?,
            freight_scu: serde_json::to_value(ship.cargo().by_use().freight_scu())?,
            grids_with_issue: serde_json::to_value(ship.cargo().grids_with_issue())?,
        },
        texts,
    )
}

/// [`ship_of`] for a ship of the values-only query.
fn light_ship_of(
    ship: &p4kx_export::catalog_queries::ship_source_values::ShipSourceValue<'_>,
    texts: &Texts,
) -> Result<Value, serde_json::Error> {
    ship_row(
        ShipParts {
            header: serde_json::to_value(&ship.source)?,
            vehicle_manufacturer: serde_json::to_value(&ship.vehicle_manufacturer)?,
            attachment_manufacturer: serde_json::to_value(&ship.attachment_manufacturer)?,
            insurance: serde_json::to_value(&ship.insurance)?,
            name: serde_json::to_value(&ship.name)?,
            playability: serde_json::to_value(ship.playability)?,
            freight_scu: serde_json::to_value(ship.cargo.freight_scu)?,
            grids_with_issue: serde_json::to_value(ship.cargo.grids_with_issue)?,
        },
        texts,
    )
}

/// The serialized fields of one ship, still wrapped as p4kx gives them.
struct ShipParts {
    header: Value,
    vehicle_manufacturer: Value,
    attachment_manufacturer: Value,
    insurance: Value,
    name: Value,
    playability: Value,
    freight_scu: Value,
    grids_with_issue: Value,
}

fn ship_row(ship: ShipParts, texts: &Texts) -> Result<Value, serde_json::Error> {
    let header = plain(ship.header);
    let maker = |value: Value| maker_guid(plain(value).get("manufacturer").unwrap_or(&Value::Null));
    let manufacturer = maker(ship.vehicle_manufacturer).or(maker(ship.attachment_manufacturer));
    let mut row = Map::new();
    row.insert("guid".into(), header.get("guid").cloned().unwrap_or(Value::Null));
    let insurance = plain(ship.insurance);
    row.insert("insurance".into(), insurance.get("shipInsuranceParams").cloned().unwrap_or(Value::Null));
    row.insert("className".into(), header.get("className").cloned().unwrap_or(Value::Null));
    row.insert("name".into(), texts.resolve(plain(ship.name)));
    row.insert("manufacturerGuid".into(), manufacturer.unwrap_or(Value::Null));
    row.insert("playability".into(), plain(ship.playability));
    row.insert("cargoScu".into(), plain(ship.freight_scu));
    row.insert("cargoGridsWithIssue".into(), plain(ship.grids_with_issue));
    row.insert("recordPath".into(), header.get("recordPath").cloned().unwrap_or(Value::Null));
    Ok(Value::Object(row))
}

/// Whether a ship of the ship sources is one the catalogs of format 2 held: a record of the ships or of the ground
/// vehicles (the ship sources also hold the ATLS, an actor).
fn ship_record(ship: &Value) -> bool {
    ship.get("recordPath")
        .and_then(Value::as_str)
        .is_some_and(|path| ["entities/spaceships", "entities/groundvehicles"].iter().any(|part| path.contains(part)))
}

/// The GUID a manufacturer reference of format 3 names (`{"kind", "value"}`, the value a GUID or a link with one).
fn maker_guid(reference: &Value) -> Option<Value> {
    match reference.get("value").unwrap_or(reference) {
        Value::String(guid) => Some(Value::from(guid.as_str())),
        Value::Object(link) => link.get("guid").filter(|guid| guid.is_string()).cloned(),
        _ => None,
    }
}

/// An item definition of format 3 (plain, texts resolved) in the form of format 2: GUID, class name, name, and the
/// type, subtype, size, grade, tags and manufacturer of its attachment component (`null` without one).
fn item_of(row: &Value) -> Value {
    let attachment = row
        .get("components")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|component| component.get("kind").and_then(Value::as_str) == Some("attachment"))
        .and_then(|component| component.get("value"));
    let field = |name: &str| attachment.and_then(|value| value.get(name)).cloned().unwrap_or(Value::Null);
    let tags: Vec<Value> = attachment
        .and_then(|value| value.get("tags"))
        .and_then(Value::as_str)
        .map(|text| text.split_whitespace().map(Value::from).collect())
        .unwrap_or_default();
    let maker = attachment.and_then(|value| value.get("manufacturer")).and_then(maker_guid);
    let mut item = Map::new();
    item.insert("guid".into(), row.get("guid").cloned().unwrap_or(Value::Null));
    item.insert("className".into(), row.get("className").cloned().unwrap_or(Value::Null));
    item.insert(
        "name".into(),
        attachment.and_then(|value| value.pointer("/localization/name")).cloned().unwrap_or(Value::Null),
    );
    item.insert("type".into(), field("itemType"));
    item.insert("subType".into(), field("itemSubtype"));
    item.insert("size".into(), field("size"));
    item.insert("grade".into(), field("grade"));
    item.insert("tags".into(), Value::Array(tags));
    item.insert("manufacturerGuid".into(), maker.unwrap_or(Value::Null));
    Value::Object(item)
}

/// A resolved loadout of format 3 (plain) with only what `ship_slots` reads: the owner and, at every port, its name,
/// sizes, types, flags, tags, factory part and whether a vehicle docks there.
fn port_tree(mut row: Value) -> Value {
    const KEPT: [&str; 11] = [
        "name",
        "minSize",
        "maxSize",
        "types",
        "flags",
        "portTags",
        "requiredTags",
        "itemGuid",
        "itemClassName",
        "dockedVehicle",
        "ports",
    ];
    fn prune(port: &mut Value) {
        if let Value::Object(map) = port {
            map.retain(|key, _| KEPT.contains(&key.as_str()));
            if let Some(Value::Array(below)) = map.get_mut("ports") {
                below.iter_mut().for_each(prune);
            }
        }
    }
    if let Value::Object(map) = &mut row {
        map.retain(|key, _| ["entityGuid", "entityKind", "ports"].contains(&key.as_str()));
        if let Some(Value::Array(ports)) = map.get_mut("ports") {
            ports.iter_mut().for_each(prune);
        }
    }
    row
}

/// A manufacturer of format 3 (plain, texts resolved) with its name (`localization.name`) where format 2 has it.
fn maker_of(mut row: Value) -> Value {
    let name = row.pointer("/localization/name").cloned().unwrap_or(Value::Null);
    if let Value::Object(map) = &mut row {
        map.remove("localization");
        map.insert("name".into(), name);
    }
    row
}

/// The path of a tag of format 3 (`{"path", "danglingGuid"}`), or the GUID it names when the tag is missing.
fn tag_name(tag: &Value) -> Option<String> {
    let text = |field: &str| tag.get(field).and_then(Value::as_str).filter(|text| !text.is_empty()).map(str::to_string);
    text("path").or_else(|| text("danglingGuid"))
}

/// A title or description of a contract (`{"key": "text:52:@Key", "translations": {"en": ..}}`) in the form of
/// format 2 (`{"key": "@Key", "en": ..}`); `null` without a key.
fn projected_text(value: &Value) -> Value {
    let Some(reference) = value.get("key").and_then(Value::as_str) else { return Value::Null };
    // A reference is `text:<length>:<key>`; the key itself may hold colons.
    let key = reference.strip_prefix("text:").and_then(|rest| rest.split_once(':')).map_or(reference, |(_, key)| key);
    let english = value.pointer("/translations/en").and_then(Value::as_str);
    let mut text = Map::new();
    text.insert("key".into(), Value::from(key));
    text.insert("en".into(), english.map_or(Value::Null, Value::from));
    Value::Object(text)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Texts, numeric_amounts, plain, projected_text, tag_name};

    #[test]
    fn amounts_stated_as_text_become_numbers() {
        let mut value = json!({"reputationGains": [{"amount": "100", "name": "100"}], "fixed": {"amount": "x"}});
        numeric_amounts(&mut value);
        assert_eq!(value, json!({"reputationGains": [{"amount": 100, "name": "100"}], "fixed": {"amount": "x"}}));
    }

    #[test]
    fn a_tag_is_its_path_or_the_guid_it_names() {
        assert_eq!(
            tag_name(&json!({"path": "Missions.Outpost", "danglingGuid": null})).as_deref(),
            Some("Missions.Outpost")
        );
        assert_eq!(tag_name(&json!({"path": null, "danglingGuid": "a-b"})).as_deref(), Some("a-b"));
        assert_eq!(tag_name(&json!("plain")), None);
        assert_eq!(tag_name(&json!({"path": null, "danglingGuid": null})), None);
    }

    #[test]
    fn a_title_becomes_key_and_english() {
        let title = json!({"key": "text:9:@T:Title", "translations": {"en": "Title"}, "itemTokens": {}});
        assert_eq!(projected_text(&title), json!({"key": "@T:Title", "en": "Title"}));
        assert_eq!(projected_text(&json!({"key": "text:2:@T", "translations": {}})), json!({"key": "@T", "en": null}));
        assert_eq!(projected_text(&json!({"translations": {}})), json!(null));
    }

    #[test]
    fn text_references_are_resolved_at_any_depth() {
        let rows = [json!({"id": "text:4:@Rank", "key": "@Rank", "translations": {"en": {"displayText": "Rank"}}})];
        let texts = Texts::read(&rows).unwrap();
        let value = json!({"a": "text:4:@Rank", "b": [{"c": "text:4:@Rank"}], "d": "text:9:@Other", "e": "plain"});
        assert_eq!(
            texts.resolve(value),
            json!({"a": {"key": "@Rank", "en": "Rank"}, "b": [{"c": {"key": "@Rank", "en": "Rank"}}],
                   "d": "text:9:@Other", "e": "plain"})
        );
    }

    #[test]
    fn wrapped_values_numbers_and_floats_become_plain() {
        let wrapped = json!({
            "guid": {"state": "present", "value": "a-b", "sourceUsesRefs": [], "containsEncryptedSource": false},
            "minReputation": {"state": "present", "value": {"type": "int64", "value": "3000"}, "sourceUsesRefs": []},
            "drift": {"state": "present", "value": {"rawBits": "00000000", "finite": 1.5}, "sourceUsesRefs": []},
            "gone": {"state": "absent", "value": null, "sourceUsesRefs": []},
            "list": [{"state": "present", "value": "x", "sourceUsesRefs": []}],
            "nested": {"type": "kept", "other": 1}
        });
        assert_eq!(
            plain(wrapped),
            json!({"guid": "a-b", "minReputation": 3000, "drift": 1.5, "gone": null, "list": ["x"],
                   "nested": {"type": "kept", "other": 1}})
        );
    }

    /// The wait times and the fee of an insurance come as floats or integers of a stated width.
    #[test]
    fn a_float_of_a_stated_width_becomes_its_number() {
        let stored = json!({
            "single": {"type": "f32", "rawBits": "41cd999a", "finite": f64::from(25.7_f32)},
            "double": {"type": "f64", "rawBits": "4039b33333333333", "finite": 25.7},
            "fee": {"type": "int32", "value": 18000},
            "none": {"type": "f32", "rawBits": "7fc00000", "finite": null},
            "other": {"rawBits": "00000000", "finite": 1.0, "name": "kept"}
        });
        assert_eq!(
            plain(stored),
            json!({"single": 25.7, "double": 25.7, "fee": 18000, "none": null,
                   "other": {"rawBits": "00000000", "finite": 1.0, "name": "kept"}})
        );
    }

    #[test]
    fn wrappers_with_markers_only_become_plain_too() {
        let wrapped = json!({
            "guid": {"state": "present", "value": "a-b", "containsEncryptedSource": false},
            "minReputation": {"state": "present", "value": {"type": "int64", "value": "3000"}, "containsEncryptedSource": false},
            "gone": {"state": "absent", "value": null, "containsEncryptedSource": false},
            "kept": {"state": "on", "value": 1}
        });
        assert_eq!(
            plain(wrapped),
            json!({"guid": "a-b", "minReputation": 3000, "gone": null, "kept": {"state": "on", "value": 1}})
        );
    }

    #[test]
    fn a_present_value_is_read_without_its_source_references() {
        let wrapped = json!({
            "off": {"state": "present", "value": false},
            "none": {"state": "present", "value": 0},
            "empty": {"state": "present", "value": []},
            "marked": {"state": "present", "value": false, "containsEncryptedSource": false},
            "gone": {"state": "absent", "value": null},
            "unread": {"state": "unreadable", "value": null},
            "kept": {"state": "on", "value": 1}
        });
        assert_eq!(
            plain(wrapped),
            json!({"off": false, "none": 0, "empty": [], "marked": false, "gone": null, "unread": null,
                   "kept": {"state": "on", "value": 1}})
        );
    }

    #[test]
    fn a_text_reference_becomes_key_and_english() {
        let rows = [
            json!({"id": "text:4:@Rank", "key": "@Rank", "translations": {"en": {"sourceText": "R", "displayText": "Rank"}}}),
            json!({"id": "text:5:@None", "key": "@None", "translations": {}}),
        ];
        let texts = Texts::read(&rows).unwrap();
        assert_eq!(texts.text(&json!("text:4:@Rank")), json!({"key": "@Rank", "en": "Rank"}));
        assert_eq!(texts.text(&json!("text:5:@None")), json!({"key": "@None", "en": null}));
        assert_eq!(texts.text(&json!("text:9:@Missing")), json!(null));
    }
}
