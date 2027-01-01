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

//! One reading of everything the readers of this crate ask the selective queries of p4kx for, from one session of
//! the archive: the DataForge is read and parsed once, and every query shares the parsed view.
//!
//! Every query is asked for in its values-only form: no field origins and no dependency assessment. What that leaves
//! open is compared with the checked visit once per state of the archive (`slot_check`).
//!
//! The parts run side by side, each with results of its own:
//! - one thread reads the contract summaries;
//! - one thread reads the mission location templates and the reputation (all of it, and the ranks alone), and then the
//!   item definitions;
//! - one thread reads the ship sources and the manufacturers (and the item definitions when no contracts are read);
//! - the calling thread resolves the loadouts of all owners, ships and items, in a pool of [`LOADOUT_WORKERS`]
//!   workers that work up to [`LOADOUT_WINDOW`] owners ahead and hand them over in their order.
//!
//! The ships, items and loadouts are put together once every part has ended. A [`Generation`] is made only when every
//! part ended well, the loadouts and the items cover what they should ([`check_coverage`]) and the archive is still
//! the file it was when the reading began; anything else, a cancellation included, is an error and gives no part of
//! the reading, so that whoever keeps the results keeps the ones before.

use std::fmt;
use std::num::NonZeroUsize;
use std::sync::Mutex;

use p4kx_export::catalog_queries::equipment::{LoadoutOwnerSelection, SlotValueOwner, SlotValueSummary};
use p4kx_export::catalog_queries::{CatalogRecordSelection, ParsedCatalogQueries, ReputationSelection};
use p4kx_extraction::CancelToken;
use serde_json::Value;

use crate::catalog_v3::{self, Failure, ItemCounts};
use crate::error::Cause;
use crate::{Error, GameData};

/// How many owners the loadout visit resolves ahead of the one it hands over.
pub const LOADOUT_WINDOW: usize = 32;

/// How many workers resolve the loadouts.
pub const LOADOUT_WORKERS: usize = 8;

/// Which parts a reading takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wanted {
    /// The contract summaries, the mission location templates and the reputation.
    pub contracts: bool,
    /// The ship sources, the item definitions, the loadouts and the manufacturers (the catalog of the slots).
    pub slots: bool,
}

impl Wanted {
    /// Every part.
    pub const ALL: Wanted = Wanted { contracts: true, slots: true };
    /// The contracts, the places and the reputation.
    pub const CONTRACTS: Wanted = Wanted { contracts: true, slots: false };
    /// The catalog of the slots.
    pub const SLOTS: Wanted = Wanted { contracts: false, slots: true };
}

/// What the visits of the equipment went through.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Owners of loadouts visited, and how many of them have a loadout.
    pub loadout_owners: usize,
    pub loadout_rows: usize,
    /// Records of owners whose body could not be read, in the visit of the loadouts and of the items.
    pub unreadable_loadouts: usize,
    pub unreadable_items: usize,
    /// Items visited and the rows they gave.
    pub item_owners: usize,
    pub item_rows: usize,
}

/// The results of one reading, each in the form its reader gives it; a part not wanted is `None`.
#[derive(Default)]
pub struct Generation {
    pub(crate) contracts: Option<Vec<u8>>,
    pub(crate) locations: Option<Vec<u8>>,
    pub(crate) reputation: Option<Vec<u8>>,
    pub(crate) ranks: Option<Vec<u8>>,
    /// The catalog of the slots; taken by the first reader that needs it.
    pub(crate) slots: Mutex<Option<Value>>,
    /// What the visits of the equipment went through (all zero without the slots).
    pub coverage: Coverage,
}

impl Generation {
    /// Which parts the reading holds; the slots count until a reader took them.
    pub fn holds(&self) -> Wanted {
        let slots = self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some();
        Wanted { contracts: self.contracts.is_some(), slots }
    }

    /// The catalog of the slots, taken: a second ask finds none.
    pub(crate) fn take_slots(&self) -> Option<Value> {
        self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }
}

impl fmt::Debug for Generation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let size = |part: &Option<Vec<u8>>| part.as_ref().map(Vec::len);
        f.debug_struct("Generation")
            .field("contracts", &size(&self.contracts))
            .field("locations", &size(&self.locations))
            .field("reputation", &size(&self.reputation))
            .field("ranks", &size(&self.ranks))
            .field("coverage", &self.coverage)
            .finish_non_exhaustive()
    }
}

/// What one part of the reading gives.
type Part<T> = Result<T, Error>;

/// The places and the reputation of a reading: the location templates, all reputation and the ranks.
type PlacesAndReputation = (Vec<u8>, Vec<u8>, Vec<u8>);

/// The ship sources with their store names and the manufacturers.
type ShipsAndMakers = ((Vec<Value>, Vec<Value>), Vec<Value>);

/// The item definitions and what their visit went through.
type Items = (Vec<Value>, ItemCounts);

/// Reads the parts `wanted` of the archive of `game` side by side (see the module) and gives them as one generation.
///
/// # Errors
///
/// [`Error::Encrypted`] for an encrypted DataForge; [`Error::Cancelled`] when `cancel` was cancelled;
/// [`Error::ArchiveChanged`] when the archive changed while it was read; [`Error::Contracts`],
/// [`Error::Reputation`] or [`Error::Slots`] when a query fails or its rows cannot be read, or the coverage of the
/// equipment falls short.
pub(crate) fn read(game: &GameData, wanted: Wanted, cancel: Option<&CancelToken>) -> Result<Generation, Error> {
    let stamp = crate::list::file_stamp(game.archive_path());
    let outcome = read_parts(game, wanted, cancel);
    if cancel.is_some_and(CancelToken::is_cancelled) {
        return Err(Error::Cancelled);
    }
    let generation = outcome?;
    if crate::list::file_stamp(game.archive_path()) != stamp {
        return Err(Error::ArchiveChanged);
    }
    Ok(generation)
}

/// A pool of [`LOADOUT_WORKERS`] threads for a visit of the loadouts.
pub(crate) fn loadout_pool() -> Result<rayon::ThreadPool, Error> {
    rayon::ThreadPoolBuilder::new()
        .num_threads(LOADOUT_WORKERS)
        .thread_name(|at| format!("loadouts-{at}"))
        .build()
        .map_err(|source| Error::Slots { source: Box::new(source) })
}

fn read_parts(game: &GameData, wanted: Wanted, cancel: Option<&CancelToken>) -> Result<Generation, Error> {
    let session = game.query_session_with(cancel)?;
    let parsed = session.parsed(cancel).map_err(|source| Error::Contracts { source: Box::new(source) })?;
    let parsed = &parsed;
    let pool = loadout_pool()?;
    let (contracts, places, equipment, loadouts) = std::thread::scope(|scope| {
        let contracts =
            wanted.contracts.then(|| spawn(scope, "queries-contracts", move || Ok(read_contracts(parsed, cancel))));
        let items_after_places = wanted.slots;
        let places = wanted.contracts.then(|| {
            spawn(scope, "queries-places", move || {
                let part = read_places(parsed, cancel);
                Ok((part, items_after_places.then(|| read_items(parsed, cancel))))
            })
        });
        let items_with_ships = !wanted.contracts;
        let equipment = wanted.slots.then(|| {
            spawn(scope, "queries-equipment", move || {
                let ships = read_ships_and_makers(parsed, cancel)?;
                Ok((ships, items_with_ships.then(|| read_items(parsed, cancel))))
            })
        });
        // The loadouts on this thread: p4kx hands every owner over on the thread that visits.
        let loadouts = wanted.slots.then(|| pool.install(|| read_loadouts(parsed, cancel)));
        (contracts.map(join), places.map(join), equipment.map(join), loadouts)
    });
    let mut generation = Generation::default();
    if let Some(contracts) = contracts {
        generation.contracts = Some(contracts??);
    }
    let mut items = None;
    if let Some(places) = places {
        let (places, read) = places?;
        items = read;
        let (locations, reputation, ranks) = places?;
        generation.locations = Some(locations);
        generation.reputation = Some(reputation);
        generation.ranks = Some(ranks);
    }
    if let (Some(equipment), Some(loadouts)) = (equipment, loadouts) {
        let (((ships, slugs), makers), read) = equipment?;
        let (items, items_visited) =
            items.or(read).unwrap_or_else(|| Err(slots_failed("the item definitions were not read")))?;
        let (loadouts, loadouts_visited) = loadouts?;
        generation.coverage = check_coverage(&ships, &items_visited, &loadouts_visited)?;
        report_unreadable(&generation.coverage);
        let catalog = catalog_v3::slot_catalog_of(ships, items, loadouts, makers, game.archive.build(), slugs);
        generation.slots = Mutex::new(Some(catalog));
    }
    Ok(generation)
}

/// Starts `work` on a thread of the scope named `name`; a thread that cannot be started is a part that failed.
fn spawn<'scope, T: Send + 'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    name: &str,
    work: impl FnOnce() -> Part<T> + Send + 'scope,
) -> Result<std::thread::ScopedJoinHandle<'scope, Part<T>>, Error> {
    std::thread::Builder::new()
        .name(name.to_string())
        .spawn_scoped(scope, work)
        .map_err(|source| Error::Slots { source: Box::new(source) })
}

/// What a started part gave; a part that panicked failed.
fn join<T>(started: Result<std::thread::ScopedJoinHandle<'_, Part<T>>, Error>) -> Part<T> {
    started?
        .join()
        .unwrap_or_else(|_| Err(Error::Slots { source: "a part of the reading of the game data panicked".into() }))
}

fn contracts_failed(source: impl Into<Cause>) -> Error {
    Error::Contracts { source: source.into() }
}

fn reputation_failed(source: impl Into<Cause>) -> Error {
    Error::Reputation { source: source.into() }
}

fn slots_failed(source: impl Into<Cause>) -> Error {
    Error::Slots { source: source.into() }
}

/// The contract summaries as a catalog of format 2 (`catalog_v3::contract_summary_catalog`); none at all is a
/// failure.
fn read_contracts(parsed: &ParsedCatalogQueries<'_>, cancel: Option<&CancelToken>) -> Part<Vec<u8>> {
    parsed
        .values_only()
        .with_contract_summaries_and_ship_spawns(CatalogRecordSelection::All, cancel, |view| {
            let summaries = view.summaries();
            if summaries.rows.is_empty() {
                return Err(contracts_failed("the archive gave no contract summaries"));
            }
            catalog_v3::contract_summary_catalog_of(
                view.rows(),
                &summaries.game_texts,
                &summaries.public_names,
                &summaries.location_queries,
                view.ship_spawns(),
            )
            .map_err(contracts_failed)
        })
        .map_err(contracts_failed)?
}

/// The mission location templates, all reputation and the ranks alone, each as a catalog of format 2.
fn read_places(parsed: &ParsedCatalogQueries<'_>, cancel: Option<&CancelToken>) -> Part<PlacesAndReputation> {
    let locations = parsed
        .values_only()
        .with_mission_location_templates(CatalogRecordSelection::All, cancel, |values| {
            catalog_v3::location_catalog_of(&values.rows, &values.game_texts)
        })
        .map_err(contracts_failed)?
        .map_err(contracts_failed)?;
    let reputation = |selection| {
        parsed
            .values_only()
            .with_reputation(selection, cancel, |found| {
                catalog_v3::reputation_catalog_of(
                    found.faction_reputations.as_ref().map(|family| family.rows.as_slice()),
                    found.scopes.as_ref().map(|family| family.rows.as_slice()),
                    found.standings.as_ref().map(|family| family.rows.as_slice()),
                    &found.game_texts,
                    &found.public_names,
                )
            })
            .map_err(reputation_failed)?
            .map_err(reputation_failed)
    };
    Ok((locations, reputation(ReputationSelection::all())?, reputation(ReputationSelection::ranks())?))
}

/// The ship sources and the manufacturers.
fn read_ships_and_makers(parsed: &ParsedCatalogQueries<'_>, cancel: Option<&CancelToken>) -> Part<ShipsAndMakers> {
    let ships = catalog_v3::light_ship_and_slug_rows(parsed, cancel).map_err(slots_failed)?;
    let makers = catalog_v3::light_maker_rows(parsed, cancel).map_err(slots_failed)?;
    Ok((ships, makers))
}

/// The item definitions.
fn read_items(parsed: &ParsedCatalogQueries<'_>, cancel: Option<&CancelToken>) -> Part<Items> {
    catalog_v3::compact_item_rows(parsed, cancel).map_err(slots_failed)
}

/// The pruned loadouts of all owners, in the order p4kx hands them over, resolved by the workers of the pool this
/// runs in.
fn read_loadouts(
    parsed: &ParsedCatalogQueries<'_>,
    cancel: Option<&CancelToken>,
) -> Part<(Vec<Value>, SlotValueSummary)> {
    let mut loadouts = Vec::new();
    let visited = visit_values(parsed, cancel, |owner| {
        loadouts.extend(catalog_v3::compact_loadout_of(owner.entity_guid, owner.slots));
        Ok(())
    })?;
    Ok((loadouts, visited))
}

/// The values-only visit of the resolved slots of all owners.
pub(crate) fn visit_values(
    parsed: &ParsedCatalogQueries<'_>,
    cancel: Option<&CancelToken>,
    visit: impl FnMut(&SlotValueOwner<'_>) -> Result<(), Failure>,
) -> Result<SlotValueSummary, Error> {
    parsed
        .values_only()
        .visit_slot_owners_with_parallel_survey::<Failure>(
            LoadoutOwnerSelection::Records(CatalogRecordSelection::All),
            loadout_window(),
            cancel,
            visit,
        )
        .map_err(slots_failed)
}

/// [`LOADOUT_WINDOW`] as p4kx takes it.
pub(crate) fn loadout_window() -> NonZeroUsize {
    NonZeroUsize::new(LOADOUT_WINDOW).unwrap_or(NonZeroUsize::MIN)
}

/// Notes in the error log the records of owners the visits could not read: their slots are missing.
fn report_unreadable(coverage: &Coverage) {
    let (loadouts, items) = (coverage.unreadable_loadouts, coverage.unreadable_items);
    if loadouts > 0 || items > 0 {
        let found = format!("unreadable records: {loadouts} in the loadouts, {items} in the items");
        versekit_core::errors::record("p4kx.unreadable", &found);
    }
}

/// What the visits of the equipment went through, when it is enough to keep: ships were found, the items and the
/// loadouts are in the archive, each visit gave rows, and the loadouts miss no record they were asked for. A
/// loadout whose dependencies stayed partly unresolved is kept.
///
/// # Errors
///
/// [`Error::Slots`] naming what falls short.
pub(crate) fn check_coverage(
    ships: &[Value],
    items: &ItemCounts,
    loadouts: &SlotValueSummary,
) -> Result<Coverage, Error> {
    let coverage = Coverage {
        loadout_owners: loadouts.owner_count,
        loadout_rows: loadouts.row_count,
        unreadable_loadouts: loadouts.selection.unreadable_bodies.len(),
        unreadable_items: items.unreadable,
        item_owners: items.owners,
        item_rows: items.rows,
    };
    let short = if ships.is_empty() {
        Some("no ships")
    } else if !items.available || coverage.item_rows == 0 {
        Some("no item definitions")
    } else if coverage.loadout_rows == 0 {
        Some("no loadouts")
    } else if !loadouts.missing_record_indices.is_empty() {
        Some("loadouts of records the archive does not hold")
    } else {
        None
    };
    match short {
        Some(what) => Err(slots_failed(format!("the equipment of the game data falls short: {what} ({coverage:?})"))),
        None => Ok(coverage),
    }
}

#[cfg(test)]
mod tests;
