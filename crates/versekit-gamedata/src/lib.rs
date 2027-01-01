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

//! Game data read from the `Data.p4k` of a game channel: the texts of a
//! language and the blueprint catalog with the contracts that award each
//! blueprint.
//!
//! This crate writes nothing. The archive is opened read-only with shared
//! access, so the launcher and the game keep reading and writing it.
//! [`GameData::open_installed`] asks `versekit_core::paths` for the game
//! folder, which reads the settings and may write there itself.

pub mod cart_data;
mod catalog;
mod catalog_v3;
pub mod commodity_names;
pub mod contract_enemies;
mod contract_facts;
pub mod contract_finder;
pub mod contract_info;
pub mod contract_reputation;
pub mod control_profile;
pub mod corrections;
pub mod craft_book;
pub mod cross_check;
pub mod description_stats;
pub mod emotes;
mod error;
pub mod farm;
mod fields;
pub mod game_text;
pub mod item_traits;
mod item_values;
pub mod list;
mod localization;
mod location_targets;
pub mod makers;
pub mod mineables;
mod mining_stats;
pub mod name_needs;
pub mod place_names;
pub mod places;
pub mod product_table;
pub mod quality;
pub mod quality_goods;
pub mod query_generation;
#[cfg(test)]
mod real_names;
mod recipes;
pub mod refining_processes;
pub mod reputation_ranks;
pub mod scmdb;
pub mod scmdb_catalog;
pub mod ship_slots;
pub mod ship_values;
pub mod slot_check;
mod sources;
pub mod stand_read;
mod starters;
pub mod storage_places;
mod tech_values;
#[cfg(test)]
mod test_needs;
pub mod texts_watch;
pub mod value_source;
pub mod values;
mod values_read;
pub mod values_store;
pub mod wikelo;
pub mod wikelo_stock;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use p4kx_archive::{Archive, Entry};
use p4kx_dataforge::DataForge;

pub use catalog::{Blueprint, Catalog, ContractEntry, Item, Manufacturer, Offered, Source, SourceKind, Text};
pub use contract_facts::ContractFacts;
pub use error::Error;
pub use localization::{Language, Localization};
pub use location_targets::LocationTargets;
pub use sources::{ShownKeys, entry_key};

/// The name of the archive in a channel folder.
pub use versekit_core::paths::ARCHIVE_NAME;

/// The DataForge entries, in the order they are tried.
const DATAFORGE_ENTRIES: [&str; 2] = ["Data\\Game2.dcb", "Data\\Game.dcb"];

/// The largest entry that is read into memory.
const MAX_ENTRY_LEN: u64 = 2 << 30;

/// The opened `Data.p4k` of one game channel.
#[derive(Debug)]
pub struct GameData {
    archive: Arc<Archive>,
    /// The results of one side-by-side reading of the queries ([`GameData::prepare`]); the readers of the contracts,
    /// the places, the reputation and the slots take theirs from here, else read on their own.
    generation: std::sync::OnceLock<query_generation::Generation>,
}

/// The archive open right now, by its file, size and time of change: readings that run at the same time (the
/// catalog, the values, the texts) share it instead of holding the directory of the archive (some hundred MB) once
/// each.
///
/// ⚠ Only a weak reference: the archive closes when the last reading lets it go, as before. Kept open longer it would
/// hold the file of the game open (p4kx shares it for reading and writing, not for deleting) and might stand in the
/// way of the launcher.
static OPEN_ARCHIVES: Mutex<Vec<(OpenedFile, Weak<Archive>)>> = Mutex::new(Vec::new());

/// The file of an open archive in the state it was opened in: path, size and time of change.
type OpenedFile = (PathBuf, u64, Option<std::time::SystemTime>);

/// The archive `path`: the one open right now when it is the same file in the same state, else a new one. A patch
/// changes size or time: the file is then opened anew, and the readings of the old state keep theirs.
fn shared_archive(path: &Path) -> Result<Arc<Archive>, Error> {
    let key = std::fs::metadata(path).ok().map(|meta| {
        let file = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        (file, meta.len(), meta.modified().ok())
    });
    // Held while opening: a reading that asks meanwhile waits a moment and takes the same archive.
    let mut open = OPEN_ARCHIVES.lock().unwrap_or_else(PoisonError::into_inner);
    open.retain(|(_, archive)| archive.strong_count() > 0);
    if let Some(key) = &key
        && let Some(archive) = open.iter().filter(|(held, _)| held == key).find_map(|(_, archive)| archive.upgrade())
    {
        return Ok(archive);
    }
    let archive = Arc::new(
        Archive::open(path).map_err(|source| Error::Archive { path: path.to_path_buf(), source: Box::new(source) })?,
    );
    if let Some(key) = key {
        open.push((key, Arc::downgrade(&archive)));
    }
    Ok(archive)
}

impl GameData {
    /// Opens the `Data.p4k` in `channel_folder`, e.g. the `LIVE` folder.
    ///
    /// # Errors
    ///
    /// [`Error::Archive`] when the file is missing or no readable archive.
    pub fn open(channel_folder: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_file(channel_folder.as_ref().join(ARCHIVE_NAME))
    }

    /// Opens the archive file `path`, wherever it lies.
    ///
    /// # Errors
    ///
    /// [`Error::Archive`] when the file is missing or no readable archive.
    pub fn open_file(path: impl AsRef<Path>) -> Result<Self, Error> {
        let paths = versekit_core::paths::global();
        let path = path.as_ref();
        Self::open_file_after(
            path,
            &|| versekit_core::archive_lock::may_read_archive(paths, path),
            versekit_core::archive_lock::POLL,
        )
    }

    /// [`GameData::open_file`] with the lock given: waits, asking `closed` every `poll`, until it says that the game is
    /// closed. A thread of its own reads; this call waits without an error.
    ///
    /// # Errors
    ///
    /// [`Error::Archive`] when the file is missing or no readable archive.
    pub fn open_file_after(
        path: impl AsRef<Path>,
        closed: &dyn Fn() -> bool,
        poll: std::time::Duration,
    ) -> Result<Self, Error> {
        let path = path.as_ref().to_path_buf();
        // A file that is not there is no reading to wait with.
        if path.is_file() {
            versekit_core::archive_lock::wait_with(closed, poll);
        }
        Ok(Self { archive: shared_archive(&path)?, generation: std::sync::OnceLock::new() })
    }

    /// Reads the parts `wanted` of the queries side by side from one session ([`query_generation`]) and keeps them
    /// for the readers of this game data, all of them or none: [`GameData::contract_catalog`],
    /// [`GameData::location_catalog`], [`GameData::contract_reputation`], [`GameData::rank_thresholds`] and the
    /// slots then take theirs from there. Game data that keep a reading already keep that one.
    ///
    /// # Errors
    ///
    /// The errors of the reading ([`Error::Cancelled`], [`Error::ArchiveChanged`], [`Error::Encrypted`],
    /// [`Error::Contracts`], [`Error::Reputation`], [`Error::Slots`]); nothing is kept then, and each reader reads on
    /// its own.
    pub fn prepare(
        &self,
        wanted: query_generation::Wanted,
        cancel: Option<&p4kx_extraction::CancelToken>,
    ) -> Result<&query_generation::Generation, Error> {
        if let Some(kept) = self.generation.get() {
            return Ok(kept);
        }
        let read = query_generation::read(self, wanted, cancel)?;
        Ok(self.generation.get_or_init(|| read))
    }

    /// [`GameData::prepare`] for a reading that goes on without it: a reading that fails is noted under `label`, and
    /// each reader then reads on its own, as before the side-by-side reading. Only a cancellation and a change of the
    /// archive stop the reading.
    ///
    /// # Errors
    ///
    /// [`Error::Cancelled`] and [`Error::ArchiveChanged`].
    pub fn prepare_or_note(
        &self,
        wanted: query_generation::Wanted,
        cancel: Option<&p4kx_extraction::CancelToken>,
        label: &str,
    ) -> Result<(), Error> {
        match self.prepare(wanted, cancel) {
            Ok(_) => Ok(()),
            Err(error @ (Error::Cancelled | Error::ArchiveChanged)) => Err(error),
            Err(error) => {
                versekit_core::errors::note(label, &versekit_core::errors::chain_text(&error));
                Ok(())
            }
        }
    }

    /// The catalog of the slots (ships, items, loadouts, manufacturers) read one owner at a time on this thread, as
    /// before the side-by-side reading: only to compare the two.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] for an encrypted DataForge, [`Error::Slots`] when p4kx cannot read a dataset.
    pub fn slot_catalog_one_at_a_time(&self) -> Result<serde_json::Value, Error> {
        let session = self.query_session().map_err(|error| match error {
            Error::Contracts { source } => Error::Slots { source },
            other => other,
        })?;
        let parsed = session.parsed(None).map_err(|source| Error::Slots { source: Box::new(source) })?;
        catalog_v3::slot_catalog(&parsed, self.archive.build()).map_err(|source| Error::Slots { source })
    }

    /// The catalog of the slots read side by side ([`query_generation::Wanted::SLOTS`]): only to compare it with
    /// [`GameData::slot_catalog_one_at_a_time`].
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::prepare`].
    pub fn slot_catalog_side_by_side(&self) -> Result<serde_json::Value, Error> {
        Ok(query_generation::read(self, query_generation::Wanted::SLOTS, None)?.take_slots().unwrap_or_default())
    }

    /// The reading [`GameData::prepare`] keeps, if any.
    fn prepared(&self) -> Option<&query_generation::Generation> {
        self.generation.get()
    }

    /// Opens the `Data.p4k` `versekit_core::paths` finds: the file given from
    /// outside, else the one in the game folder.
    ///
    /// # Errors
    ///
    /// [`Error::NoGameFolder`] when no game folder is found, otherwise the
    /// errors of [`GameData::open_file`].
    pub fn open_installed() -> Result<Self, Error> {
        let file = versekit_core::paths::global().archive_file().ok_or(Error::NoGameFolder)?;
        Self::open_file(file)
    }

    /// The path of the archive file.
    pub fn archive_path(&self) -> &Path {
        self.archive.path()
    }

    /// The channel folder holding the archive.
    pub fn channel_folder(&self) -> PathBuf {
        self.archive.path().parent().map(Path::to_path_buf).unwrap_or_default()
    }

    /// The game version from the channel's `build_manifest.id`, e.g.
    /// `4.10.197.2878`, or `None` when it is unknown.
    pub fn version(&self) -> Option<&str> {
        self.archive.build().map(p4kx_archive::Build::version)
    }

    /// The branch from the channel's `build_manifest.id`, e.g.
    /// `sc-alpha-4.10.2`, or `None` when it is unknown.
    pub fn branch(&self) -> Option<&str> {
        self.archive.build().map(p4kx_archive::Build::branch)
    }

    /// The language folders of the game: every folder of `Data/Localization` that holds a `global.ini`
    /// (`german` and `french` there only carry fonts), English first, the others in the order of the archive.
    pub fn languages(&self) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for entry in self.archive.entries() {
            if let Some(folder) = localization_folder(entry.path())
                && !found.contains(&folder)
            {
                found.push(folder);
            }
        }
        if let Some(at) = found.iter().position(|folder| folder == "english") {
            found.swap(0, at);
        }
        found
    }

    /// Tells `versekit_core::game_ini` the language folders of this archive, when it is the archive of the game
    /// this run reads (`paths::archive_file`): the list of the game is then the one of the `Data.p4k`, not the
    /// built-in one. Any other archive (a copy, a test) changes nothing. True when the list was taken.
    pub fn learn_languages(&self) -> bool {
        let Some(main) = versekit_core::paths::global().archive_file() else { return false };
        let (main, own) = (Path::new(&main), self.archive.path());
        let same = main == own
            || std::fs::canonicalize(main).ok().zip(std::fs::canonicalize(own).ok()).is_some_and(|(a, b)| a == b);
        same && versekit_core::game_ini::set_game_languages(&self.languages())
    }

    /// The texts of `language`, with English as fallback for keys the
    /// language lacks.
    ///
    /// # Errors
    ///
    /// [`Error::MissingEntry`] when the archive holds no English
    /// `global.ini`, [`Error::Read`] or [`Error::Localization`] when a file
    /// cannot be read. A missing file of another language leaves only the
    /// English texts.
    pub fn localization(&self, language: Language) -> Result<Localization, Error> {
        let english = self.read_entry(Language::English.global_ini_path())?;
        let own = if language == Language::English {
            None
        } else {
            match self.read_entry(language.global_ini_path()) {
                Ok(bytes) => Some(bytes),
                // An encrypted file of the language counts as missing.
                Err(Error::MissingEntry { .. } | Error::Encrypted { .. }) => None,
                Err(error) => return Err(error),
            }
        };
        Localization::from_files(language, &english, own.as_deref())
    }

    /// The blueprint catalog with the contracts that award each blueprint;
    /// names and descriptions are resolved with `texts`.
    ///
    /// # Errors
    ///
    /// [`Error::MissingEntry`] when the archive holds no DataForge,
    /// [`Error::Encrypted`] when it is encrypted, [`Error::Read`] when it
    /// cannot be read and [`Error::DataForge`] when it is no readable
    /// DataForge.
    pub fn blueprints(&self, texts: &Localization) -> Result<Catalog, Error> {
        self.blueprints_corrected(texts, &[])
    }

    /// Like [`GameData::blueprints`], with the known errors of the data
    /// corrected while reading (see [`corrections::CatalogFixes`]); a
    /// correction made for another build than this archive's is held back.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::blueprints`].
    pub fn blueprints_corrected(
        &self,
        texts: &Localization,
        corrections: &[corrections::Correction],
    ) -> Result<Catalog, Error> {
        self.blueprints_with(texts, corrections, &self.contract_catalog()?, &self.location_catalog()?)
    }

    /// [`GameData::blueprints_corrected`] with the catalog of the contract generators and that of the location
    /// templates built already ([`GameData::contract_catalog`], [`GameData::location_catalog`]); `locations` may be
    /// empty, the places the location queries lead to are then left out.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::blueprints_corrected`].
    pub fn blueprints_with(
        &self,
        texts: &Localization,
        corrections: &[corrections::Correction],
        contracts: &[u8],
        locations: &[u8],
    ) -> Result<Catalog, Error> {
        let facts = facts_of(contracts, locations)?;
        let (entry, bytes) = self.read_dataforge()?;
        let forge = DataForge::open(&bytes).map_err(|source| Error::DataForge { entry, source: Box::new(source) })?;
        let fixes = corrections::CatalogFixes::new(corrections, self.scmdb_build().as_deref());
        Ok(catalog::read(&forge, texts, fixes, &facts))
    }

    /// [`GameData::blueprints_with`], the stock values of
    /// [`GameData::description_stats`] and the name keys the English original lacks ([`name_needs`]) from one
    /// reading of the DataForge.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::blueprints_with`].
    pub fn blueprints_and_stats(
        &self,
        texts: &Localization,
        corrections: &[corrections::Correction],
        contracts: &[u8],
        locations: &[u8],
    ) -> Result<(Catalog, versekit_core::jsonio::Map, versekit_core::jsonio::Map), Error> {
        let facts = facts_of(contracts, locations)?;
        let (entry, bytes) = self.read_dataforge()?;
        let forge = DataForge::open(&bytes).map_err(|source| Error::DataForge { entry, source: Box::new(source) })?;
        let fixes = corrections::CatalogFixes::new(corrections, self.scmdb_build().as_deref());
        Ok((
            catalog::read(&forge, texts, fixes, &facts),
            description_stats::read(&forge, texts),
            name_needs::read(&forge, texts),
        ))
    }

    /// The offers of the trader Wikelo ([`wikelo::read_forge`]), named in English and German, with `build` as the
    /// build they stand for.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] or [`Error::DataForge`] when the DataForge cannot be read, [`Error::Localization`] when
    /// the texts cannot.
    pub fn wikelo(&self, build: &str) -> Result<wikelo::Wikelo, Error> {
        let english = self.localization(Language::English)?;
        let german = self.localization(Language::German)?;
        let (entry, bytes) = self.read_dataforge()?;
        let forge = DataForge::open(&bytes).map_err(|source| Error::DataForge { entry, source: Box::new(source) })?;
        Ok(wikelo::read_forge(&forge, build, &english, &german))
    }

    /// What p4kx states for each contract entry of the archive (see
    /// [`ContractFacts`]).
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] when the DataForge is encrypted, [`Error::Contracts`]
    /// when p4kx cannot build its catalog of the contracts.
    pub fn contract_facts(&self) -> Result<ContractFacts, Error> {
        facts_of(&self.contract_catalog()?, &self.location_catalog()?)
    }

    /// The contracts of the archive (the compact contract summaries of p4kx) as a catalog of
    /// format 2 in JSON (`catalog_v3::contract_summary_catalog`), e.g. to keep it for tests.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::contract_facts`].
    pub fn contract_catalog(&self) -> Result<Vec<u8>, Error> {
        if let Some(kept) = self.prepared().and_then(|read| read.contracts.clone()) {
            return Ok(kept);
        }
        let failed = |source: Box<dyn std::error::Error + Send + Sync>| Error::Contracts { source };
        // The selective reading reports no progress: the build that asks is told only when it begins and ends.
        let report = versekit_core::build_progress::reporter();
        report.reading_begins();
        let read = self.query_session().and_then(|session| {
            session
                .parsed(None)
                .map_err(|source| failed(Box::new(source)))?
                .with_contract_summaries_and_ship_spawns(
                    p4kx_export::catalog_queries::CatalogRecordSelection::All,
                    None,
                    |view| catalog_v3::contract_summary_catalog(&view),
                )
                .map_err(|source| failed(Box::new(source)))?
                .map_err(|source| failed(Box::new(source)))
        });
        report.reading_ends();
        read
    }

    /// The contracts of the archive as the full contract query of p4kx gives them, as a catalog of format 2 in JSON
    /// (`catalog_v3::contract_catalog`): only to compare it with [`GameData::contract_catalog`].
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::contract_facts`].
    pub fn full_contract_catalog(&self) -> Result<Vec<u8>, Error> {
        let failed = |source: Box<dyn std::error::Error + Send + Sync>| Error::Contracts { source };
        self.query_session()?
            .with_contracts(p4kx_export::catalog_queries::CatalogRecordSelection::All, None, |snapshot| {
                catalog_v3::contract_catalog(&snapshot)
            })
            .map_err(|source| failed(Box::new(source)))?
            .map_err(|source| failed(Box::new(source)))
    }

    /// The mission location templates of the archive (the places the location queries of the contracts search, the
    /// template query of p4kx) as a catalog of format 2 in JSON (`catalog_v3::location_catalog`).
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::contract_facts`].
    pub fn location_catalog(&self) -> Result<Vec<u8>, Error> {
        if let Some(kept) = self.prepared().and_then(|read| read.locations.clone()) {
            return Ok(kept);
        }
        let failed = |source: Box<dyn std::error::Error + Send + Sync>| Error::Contracts { source };
        self.query_session()?
            .with_mission_location_templates(
                p4kx_export::catalog_queries::CatalogRecordSelection::All,
                None,
                |snapshot| catalog_v3::location_catalog(&snapshot),
            )
            .map_err(|source| failed(Box::new(source)))?
            .map_err(|source| failed(Box::new(source)))
    }

    /// From which reputation each rank begins: text key of the rank's name → threshold (see
    /// [`reputation_ranks::thresholds`]); `contracts` is the catalog of the contract generators
    /// ([`GameData::contract_catalog`]), which says which scales are used.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] when the DataForge is encrypted, [`Error::Reputation`] when p4kx cannot build the
    /// catalog or a JSON cannot be read.
    pub fn rank_thresholds(
        &self,
        contracts: &[u8],
    ) -> Result<Vec<(String, versekit_core::injection::ranks::Threshold)>, Error> {
        let catalog = match self.prepared().and_then(|read| read.ranks.clone()) {
            Some(kept) => kept,
            None => self.reputation_query(p4kx_export::catalog_queries::ReputationSelection::ranks(), |snapshot| {
                catalog_v3::reputation_catalog(&snapshot)
            })?,
        };
        let failed = |source: serde_json::Error| Error::Reputation { source: Box::new(source) };
        let used = contract_reputation::used_scales(
            &serde_json::from_slice(contracts).map_err(failed)?,
            &serde_json::from_slice(&catalog).map_err(failed)?,
        );
        reputation_ranks::thresholds(&catalog, &used).map_err(failed)
    }

    /// The selective reading of p4kx for the archive, with English texts.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] when the DataForge is encrypted, [`Error::Contracts`] when p4kx cannot read it.
    fn query_session(&self) -> Result<p4kx_export::catalog_queries::CatalogQuerySession<'_>, Error> {
        self.query_session_with(None)
    }

    /// [`GameData::query_session`] that stops when `cancel` is cancelled.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::query_session`].
    fn query_session_with(
        &self,
        cancel: Option<&p4kx_extraction::CancelToken>,
    ) -> Result<p4kx_export::catalog_queries::CatalogQuerySession<'_>, Error> {
        if let Some(entry) = DATAFORGE_ENTRIES.iter().find_map(|path| self.find_entry(path))
            && entry.is_encrypted()
        {
            return Err(Error::Encrypted { entry: entry.path().to_string() });
        }
        p4kx_export::catalog_queries::CatalogQuerySession::open(
            &self.archive,
            p4kx_export::catalog_queries::CatalogLanguageSelection::Selected(&[p4kx_localization::Language::English]),
            cancel,
        )
        .map_err(|source| Error::Contracts { source: Box::new(source) })
    }

    /// The reputation definitions `selection` asks for, handed to `read`, which turns them into a catalog of format 2.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] for an encrypted DataForge, [`Error::Reputation`] when p4kx cannot read the definitions or
    /// `read` fails.
    fn reputation_query(
        &self,
        selection: p4kx_export::catalog_queries::ReputationSelection,
        read: impl FnOnce(p4kx_export::catalog_queries::ReputationSnapshot<'_>) -> Result<Vec<u8>, serde_json::Error>,
    ) -> Result<Vec<u8>, Error> {
        let session = self.query_session().map_err(|error| match error {
            Error::Contracts { source } => Error::Reputation { source },
            other => other,
        })?;
        session
            .with_reputation(selection, None, read)
            .map_err(|source| Error::Reputation { source: Box::new(source) })?
            .map_err(|source| Error::Reputation { source: Box::new(source) })
    }

    /// The reputation definitions as the readers of [`contract_reputation`] take them: the faction reputations, the
    /// scopes and the standings in one catalog of format 2.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] when the DataForge is encrypted, [`Error::Reputation`] when p4kx cannot read the
    /// definitions.
    pub fn reputation_catalog(&self) -> Result<Vec<u8>, Error> {
        match self.prepared().and_then(|read| read.reputation.clone()) {
            Some(kept) => Ok(kept),
            None => self.reputation_query(p4kx_export::catalog_queries::ReputationSelection::all(), |snapshot| {
                catalog_v3::reputation_catalog(&snapshot)
            }),
        }
    }

    /// Whom each contract credits reputation and the terms of each, in the form of `auftraege` and `angaben` in
    /// `auftragsruf.json` (see [`contract_reputation::from_catalogs`]); `contracts` is the catalog of the contract
    /// generators ([`GameData::contract_catalog`]), `keys` the keys the entries show ([`Catalog::shown_keys`]),
    /// `offered` where they are offered ([`Catalog::offered`], for the regions, [`contract_reputation::regions`]),
    /// `offered_at` where they are taken ([`Catalog::offered_at`], [`contract_reputation::accept_regions`]),
    /// `corrections` the known errors, `amounts` the amounts of the gains read from the reward records
    /// ([`Catalog::reward_amounts`]), for the gains whose amount the catalog does not have.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] when the DataForge is encrypted, [`Error::Reputation`] when p4kx cannot build a catalog
    /// or its JSON cannot be read.
    pub fn contract_reputation(
        &self,
        contracts: &[u8],
        keys: &std::collections::HashMap<String, ShownKeys>,
        offered: &std::collections::HashMap<String, Offered>,
        offered_at: &std::collections::HashMap<String, Offered>,
        corrections: &[corrections::Correction],
        amounts: &contract_reputation::Amounts,
    ) -> Result<contract_reputation::Contracts, Error> {
        let reputation = self.reputation_catalog()?;
        let build = self.scmdb_build().unwrap_or_default();
        let failed = |source: serde_json::Error| Error::Reputation { source: Box::new(source) };
        let mut read =
            contract_reputation::from_catalogs(contracts, keys, &reputation, &reputation, corrections, &build, amounts)
                .map_err(failed)?;
        let entries: serde_json::Value = serde_json::from_slice(contracts).map_err(failed)?;
        read.regions = contract_reputation::regions(&entries, keys, offered);
        read.accept = contract_reputation::accept_regions(&entries, keys, offered, offered_at);
        Ok(read)
    }

    /// The Basetool catalog of p4kx for the records whose path matches `filter` (a p4kx Filter), as JSON.
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] when the DataForge is encrypted, [`Error::Contracts`] when p4kx cannot build the catalog.
    pub fn catalog_of(&self, filter: &str) -> Result<Vec<u8>, Error> {
        self.catalog_with(Some(filter))
    }

    /// The whole Basetool catalog of p4kx, without a filter, as JSON (about 210 MB, half a minute): the places
    /// where the raw materials lie need the starmap, the provider presets and the mining records together.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::catalog_of`].
    pub fn catalog_all(&self) -> Result<Vec<u8>, Error> {
        self.catalog_with(None)
    }

    fn catalog_with(&self, filter: Option<&str>) -> Result<Vec<u8>, Error> {
        if let Some(entry) = DATAFORGE_ENTRIES.iter().find_map(|path| self.find_entry(path))
            && entry.is_encrypted()
        {
            return Err(Error::Encrypted { entry: entry.path().to_string() });
        }
        contract_facts::catalog_json(&self.archive, filter)
            .map_err(|source| Error::Contracts { source: Box::new(source) })
    }

    /// The slots of the player ships and the parts with slots of the archive, in the form of the stored erkul
    /// files ([`ship_slots::SHIPS_FILE`], [`ship_slots::PARTS_FILE`]): p4kx builds its catalog once per filter of
    /// [`ship_slots::FILTERS`].
    ///
    /// # Errors
    ///
    /// [`Error::Encrypted`] for an encrypted DataForge, [`Error::Slots`] when p4kx cannot build a catalog or its
    /// JSON cannot be read.
    pub fn ship_slots(&self) -> Result<(versekit_core::jsonio::Value, versekit_core::jsonio::Value), Error> {
        let mut catalogs = self.slot_facts(&self.dataforge_bytes()?)?;
        self.add_slot_catalogs(&mut catalogs)?;
        Ok((ship_slots::ships_file(&catalogs), ship_slots::parts_file(&catalogs)))
    }

    /// [`GameData::ship_slots`] with the DataForge bytes read already (`dataforge`): the paints come from there
    /// ([`ship_slots::PaintFacts`]).
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::ship_slots`]; [`Error::DataForge`] when `dataforge` is no readable DataForge.
    pub fn ship_slots_with(
        &self,
        dataforge: &[u8],
    ) -> Result<(versekit_core::jsonio::Value, versekit_core::jsonio::Value), Error> {
        let catalogs = self.slot_catalogs(dataforge)?;
        Ok((ship_slots::ships_file(&catalogs), ship_slots::parts_file(&catalogs)))
    }

    /// [`GameData::ship_slots_with`] and the mining equipment of the parts ([`ship_slots::mining_file`]) from the
    /// same catalogs.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::ship_slots_with`].
    pub fn slots_and_mining_with(
        &self,
        dataforge: &[u8],
    ) -> Result<(versekit_core::jsonio::Value, versekit_core::jsonio::Value, versekit_core::jsonio::Value), Error> {
        let catalogs = self.slot_catalogs(dataforge)?;
        Ok((ship_slots::ships_file(&catalogs), ship_slots::parts_file(&catalogs), ship_slots::mining_file(&catalogs)))
    }

    /// [`GameData::slots_and_mining_with`] that takes the DataForge bytes and lets them go before the catalogs of the
    /// archive are built: the bytes are only needed for the paints and the values, and the catalogs take the most
    /// memory of the whole reading.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::ship_slots_with`].
    pub fn slots_and_mining_from(
        &self,
        dataforge: Vec<u8>,
    ) -> Result<(versekit_core::jsonio::Value, versekit_core::jsonio::Value, versekit_core::jsonio::Value), Error> {
        let mut catalogs = self.slot_facts(&dataforge)?;
        drop(dataforge);
        self.add_slot_catalogs(&mut catalogs)?;
        Ok((ship_slots::ships_file(&catalogs), ship_slots::parts_file(&catalogs), ship_slots::mining_file(&catalogs)))
    }

    fn slot_catalogs(&self, dataforge: &[u8]) -> Result<ship_slots::Catalogs, Error> {
        let mut catalogs = self.slot_facts(dataforge)?;
        self.add_slot_catalogs(&mut catalogs)?;
        Ok(catalogs)
    }

    /// The paints and the values of the ships, the part of the slots the DataForge `dataforge` gives.
    fn slot_facts(&self, dataforge: &[u8]) -> Result<ship_slots::Catalogs, Error> {
        if let Some(entry) = DATAFORGE_ENTRIES.iter().find_map(|path| self.find_entry(path))
            && entry.is_encrypted()
        {
            return Err(Error::Encrypted { entry: entry.path().to_string() });
        }
        let forge = DataForge::open(dataforge)
            .map_err(|source| Error::DataForge { entry: DATAFORGE_ENTRIES[0].to_string(), source: Box::new(source) })?;
        let mut catalogs = ship_slots::Catalogs::default();
        catalogs.paints = ship_slots::PaintFacts::read(&forge);
        catalogs.values = ship_values::ShipValues::read(&forge);
        // The values of the mining equipment, which the catalog rows of the items of p4kx 0.5 do not carry.
        catalogs.pending_stats = mining_stats::read(&forge);
        Ok(catalogs)
    }

    /// Adds the ships, items, loadouts and manufacturers from the equipment queries of one session, as one catalog,
    /// and then the values of the mining equipment [`GameData::slot_facts`] read. The catalog is the one of the
    /// reading [`GameData::prepare`] keeps, else one read side by side for this call alone
    /// ([`query_generation::Wanted::SLOTS`]).
    fn add_slot_catalogs(&self, catalogs: &mut ship_slots::Catalogs) -> Result<(), Error> {
        let catalog = match self.prepared().and_then(query_generation::Generation::take_slots) {
            Some(kept) => kept,
            None => query_generation::read(self, query_generation::Wanted::SLOTS, None)
                .map_err(|error| match error {
                    Error::Contracts { source } => Error::Slots { source },
                    other => other,
                })?
                .take_slots()
                .unwrap_or_default(),
        };
        catalogs.add(&catalog);
        let stats = std::mem::take(&mut catalogs.pending_stats);
        catalogs.set_stats(&stats);
        Ok(())
    }

    /// The game values of the archive: every recipe with the quality
    /// modifiers of its slots, the item each makes, and every ship weapon,
    /// personal weapon and shield with its base values. English names are
    /// taken from `texts`. Nothing is corrected yet; see
    /// [`corrections::apply`].
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::blueprints`].
    pub fn values(&self, texts: &Localization) -> Result<values::GameValues, Error> {
        self.values_and_dataforge(texts).map(|(values, _)| values)
    }

    /// [`GameData::values`] and the DataForge bytes they were read from, for the readings that need them after: the
    /// DataForge is read once.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::values`].
    pub fn values_and_dataforge(&self, texts: &Localization) -> Result<(values::GameValues, Vec<u8>), Error> {
        let (entry, bytes) = self.read_dataforge()?;
        let values = values_from_dataforge(&bytes, texts, self.scmdb_build()).map_err(|source| match source {
            Error::DataForge { source, .. } => Error::DataForge { entry, source },
            other => other,
        })?;
        Ok((values, bytes))
    }

    /// The stock values of every weapon and component the game text shows
    /// under its description ([`description_stats::read`]).
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::blueprints`].
    pub fn description_stats(&self, texts: &Localization) -> Result<versekit_core::jsonio::Map, Error> {
        let (entry, bytes) = self.read_dataforge()?;
        let forge = DataForge::open(&bytes).map_err(|source| Error::DataForge { entry, source: Box::new(source) })?;
        Ok(description_stats::read(&forge, texts))
    }

    /// The build in the form scmdb names its files, e.g.
    /// `4.10.2-live.12913470`: the patch, the channel and the change number;
    /// `None` when the build is unknown. The patch is the one the launcher's
    /// log names for the same channel and change number, else the version of
    /// the branch, which may be an older one than the patch.
    pub fn scmdb_build(&self) -> Option<String> {
        let build = self.archive.build()?;
        let folder = self.channel_folder().file_name()?.to_string_lossy().to_string();
        let channel = channel_of(&folder)?;
        let named = versekit_core::launcher_log::installed_build(
            versekit_core::paths::global(),
            self.archive_path(),
            channel,
            build.change_number(),
        );
        named.or_else(|| scmdb_build(build.branch(), channel, build.change_number()))
    }

    /// The DataForge bytes of the archive, e.g. to keep them for tests.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::blueprints`] for reading the entry.
    pub fn dataforge_bytes(&self) -> Result<Vec<u8>, Error> {
        self.read_dataforge().map(|(_, bytes)| bytes)
    }

    /// The bytes of the English `global.ini`, e.g. to keep them for tests.
    ///
    /// # Errors
    ///
    /// The errors of [`GameData::localization`] for reading the entry.
    pub fn english_ini_bytes(&self) -> Result<Vec<u8>, Error> {
        self.read_entry(Language::English.global_ini_path())
    }

    /// The bytes of an entry of the archive, e.g. the `defaultProfile.xml`.
    ///
    /// # Errors
    ///
    /// [`Error::MissingEntry`], [`Error::Encrypted`], [`Error::TooLarge`] or [`Error::Read`].
    pub fn entry_bytes(&self, path: &str) -> Result<Vec<u8>, Error> {
        self.read_entry(path)
    }

    fn read_dataforge(&self) -> Result<(String, Vec<u8>), Error> {
        for path in DATAFORGE_ENTRIES {
            match self.read_entry(path) {
                Ok(bytes) => return Ok((path.to_string(), bytes)),
                Err(Error::MissingEntry { .. }) => continue,
                Err(error) => return Err(error),
            }
        }
        Err(Error::MissingEntry { entry: DATAFORGE_ENTRIES[0].to_string() })
    }

    fn find_entry(&self, path: &str) -> Option<&Entry> {
        self.archive.entries().iter().find(|entry| same_entry_path(entry.path(), path))
    }

    fn read_entry(&self, path: &str) -> Result<Vec<u8>, Error> {
        let entry = self.find_entry(path).ok_or_else(|| Error::MissingEntry { entry: path.to_string() })?;
        // An encrypted entry is never opened: VerseKit has no key and asks
        // for none (Game2.dcb and global.ini are not encrypted today).
        if entry.is_encrypted() {
            return Err(Error::Encrypted { entry: path.to_string() });
        }
        let size = entry.uncompressed_size();
        if size > MAX_ENTRY_LEN {
            return Err(Error::TooLarge { entry: path.to_string(), size });
        }
        let read_error = |source| Error::Read { entry: path.to_string(), source };
        let mut reader = self.archive.open_entry(entry).map_err(|source| {
            if source.is_key_required() {
                Error::Encrypted { entry: path.to_string() }
            } else {
                Error::Archive { path: self.archive.path().to_path_buf(), source: Box::new(source) }
            }
        })?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(usize::try_from(size).unwrap_or(usize::MAX))
            .map_err(|_| Error::TooLarge { entry: path.to_string(), size })?;
        reader.read_to_end(&mut bytes).map_err(read_error)?;
        Ok(bytes)
    }
}

/// Notes in the error log that the game data of `channel` are encrypted
/// and stay unread; for any other error nothing is noted and `false` is
/// returned. VerseKit keeps the values it read last (or takes scmdb's files,
/// see [`value_source`]) and never asks the user for a key.
pub fn record_encrypted(log: &versekit_core::error_log::ErrorLog<'_>, channel: &str, error: &Error) -> bool {
    let Error::Encrypted { entry } = error else { return false };
    let note = format!("{} ({channel}: {entry})", versekit_core::language::t("s_p3_verschluesselt"));
    log.record("gamedata.encrypted", None, &note)
}

/// The facts of the contracts in the catalog `contracts`, with the templates of the catalog `locations` unless that is
/// empty.
fn facts_of(contracts: &[u8], locations: &[u8]) -> Result<ContractFacts, Error> {
    let failed = |source: serde_json::Error| Error::Contracts { source: Box::new(source) };
    let facts = ContractFacts::from_catalog(contracts).map_err(failed)?;
    if locations.is_empty() { Ok(facts) } else { facts.with_locations(locations).map_err(failed) }
}

/// The blueprint catalog of the DataForge `bytes` (see [`GameData::blueprints`]),
/// e.g. of a copy kept for tests; `facts` are those of the same archive
/// ([`GameData::contract_facts`], or [`ContractFacts::from_catalog`] of the
/// kept [`GameData::contract_catalog`]).
///
/// `corrections` apply to `build` (see [`GameData::blueprints_corrected`]).
///
/// # Errors
///
/// [`Error::DataForge`] when the bytes are no readable DataForge.
pub fn blueprints_from_dataforge(
    bytes: &[u8],
    facts: &ContractFacts,
    texts: &Localization,
    corrections: &[corrections::Correction],
    build: Option<&str>,
) -> Result<Catalog, Error> {
    let forge = DataForge::open(bytes)
        .map_err(|source| Error::DataForge { entry: DATAFORGE_ENTRIES[0].to_string(), source: Box::new(source) })?;
    Ok(catalog::read(&forge, texts, corrections::CatalogFixes::new(corrections, build), facts))
}

/// The game values of the DataForge `bytes` (see [`GameData::values`]).
///
/// # Errors
///
/// [`Error::DataForge`] when the bytes are no readable DataForge.
pub fn values_from_dataforge(
    bytes: &[u8],
    texts: &Localization,
    build: Option<String>,
) -> Result<values::GameValues, Error> {
    let forge = DataForge::open(bytes)
        .map_err(|source| Error::DataForge { entry: DATAFORGE_ENTRIES[0].to_string(), source: Box::new(source) })?;
    let mut values = values_read::read(&forge, texts, build);
    values.crafter_limits = mineables::crafter_limits(&mineables::crafters(&forge));
    Ok(values)
}

/// The game channels, as their folders end and as scmdb names them.
#[cfg(not(feature = "test-build"))]
const CHANNELS: [(&str, &str); 3] = [("PTU", "ptu"), ("HOTFIX", "hotfix"), ("LIVE", "live")];
/// The game channels the test build of the developer knows.
#[cfg(feature = "test-build")]
const CHANNELS: [(&str, &str); 5] =
    [("TECH-PREVIEW", "tech-preview"), ("EPTU", "eptu"), ("PTU", "ptu"), ("HOTFIX", "hotfix"), ("LIVE", "live")];

/// The channel of a channel folder by the end of its name (`LIVE`, also a
/// copy such as `Kopie LIVE`), `None` for any other folder.
fn channel_of(folder: &str) -> Option<&'static str> {
    let upper = folder.trim().to_ascii_uppercase().replace('_', "-");
    CHANNELS
        .iter()
        .find(|(end, _)| {
            upper == *end
                || upper.strip_suffix(end).is_some_and(|rest| rest.ends_with([' ', '-']) && !rest.ends_with("E-"))
        })
        .map(|(_, name)| *name)
}

/// The scmdb build name of a branch such as `sc-alpha-4.10.2`, a channel
/// such as `live` and a change number.
fn scmdb_build(branch: &str, channel: &str, change: &str) -> Option<String> {
    let version = branch.rsplit('-').next().filter(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))?;
    let digits = !change.is_empty() && change.bytes().all(|b| b.is_ascii_digit());
    (digits && !channel.is_empty()).then(|| format!("{version}-{channel}.{change}"))
}

/// The language folder (lower case) a `global.ini` of `Data/Localization/<folder>/` belongs to, `None` for any
/// other entry.
fn localization_folder(path: &str) -> Option<String> {
    const HEAD: &str = "data\\localization\\";
    let head = path.get(..HEAD.len())?;
    if !same_entry_path(head, HEAD) {
        return None;
    }
    let (folder, file) = path[HEAD.len()..].split_once(['\\', '/'])?;
    (!folder.is_empty() && file.eq_ignore_ascii_case("global.ini")).then(|| folder.to_lowercase())
}

/// Compares two entry paths ignoring ASCII case and the kind of separator.
fn same_entry_path(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes().zip(b.bytes()).all(|(x, y)| {
            let x = if x == b'/' { b'\\' } else { x.to_ascii_lowercase() };
            let y = if y == b'/' { b'\\' } else { y.to_ascii_lowercase() };
            x == y
        })
}

#[cfg(test)]
mod tests {
    use super::{channel_of, localization_folder, same_entry_path, scmdb_build};

    #[test]
    fn a_channel_folder_and_its_archive_name_the_same_file() {
        let folder = std::env::temp_dir();
        assert_eq!(crate::test_needs::archive_in(folder.clone()), folder.join("Data.p4k"));
        let file = folder.join("Data.p4k");
        assert_eq!(crate::test_needs::archive_in(file.clone()), file);
        assert_eq!(crate::test_needs::var("VERSEKIT_NEVER_SET"), None);
    }

    #[test]
    fn the_channel_is_read_from_the_end_of_the_folder_name() {
        assert_eq!(channel_of("LIVE"), Some("live"));
        assert_eq!(channel_of("Kopie LIVE"), Some("live"));
        assert_eq!(channel_of("PTU"), Some("ptu"));
        // The two channels under the terms of confidentiality are known to the test build only.
        assert_eq!(channel_of("EPTU"), versekit_core::edition::IS_TEST_BUILD.then_some("eptu"));
        assert_eq!(channel_of("TECH-PREVIEW"), versekit_core::edition::IS_TEST_BUILD.then_some("tech-preview"));
        assert_eq!(channel_of("OLIVE"), None);
        assert_eq!(channel_of("Daten"), None);
    }

    #[test]
    fn the_scmdb_build_is_branch_version_channel_and_change() {
        assert_eq!(scmdb_build("sc-alpha-4.10.2", "live", "12913470").as_deref(), Some("4.10.2-live.12913470"));
        assert_eq!(scmdb_build("sc-alpha-4.11.0", "ptu", "13000000").as_deref(), Some("4.11.0-ptu.13000000"));
        assert_eq!(scmdb_build("sc-alpha-4.10.2", "live", ""), None);
        assert_eq!(scmdb_build("main", "live", "1"), None);
    }

    #[test]
    fn the_archive_is_opened_only_after_the_game_is_closed_and_a_missing_file_does_not_wait() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::{Duration, Instant};

        let dir = std::env::temp_dir().join(format!("versekit-sperre-p4k-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Data.p4k");
        std::fs::write(&file, b"no archive").unwrap();
        let closed = Arc::new(AtomicBool::new(false));
        let reader = {
            let (closed, file) = (Arc::clone(&closed), file.clone());
            std::thread::spawn(move || {
                let started = Instant::now();
                let outcome = super::GameData::open_file_after(
                    &file,
                    &|| closed.load(Ordering::SeqCst),
                    Duration::from_millis(5),
                );
                (outcome.is_err(), started.elapsed())
            })
        };
        let waited = Instant::now();
        while !versekit_core::archive_lock::waiting() && waited.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(versekit_core::archive_lock::waiting(), "the reading waits while the game runs");
        std::thread::sleep(Duration::from_millis(60));
        assert!(!reader.is_finished(), "and does not read");
        closed.store(true, Ordering::SeqCst);
        let (failed, took) = reader.join().expect("the reading ended");
        assert!(failed, "the file is no archive, which is said only now");
        assert!(took >= Duration::from_millis(60), "{took:?}");
        // A file that is not there fails at once, whatever the game does.
        let started = Instant::now();
        let gone = super::GameData::open_file_after(dir.join("none.p4k"), &|| false, Duration::from_millis(5));
        assert!(gone.is_err() && started.elapsed() < Duration::from_secs(2));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_languages_are_the_folders_of_the_archive_that_hold_a_global_ini() {
        use p4kx_testkit::{ArchiveBuilder, TestEntry};
        let dir = std::env::temp_dir().join(format!("versekit-sprachen-p4k-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Data.p4k");
        let text = |path: &str| TestEntry::stored(path, b"a_name=Text\n".to_vec());
        ArchiveBuilder::new()
            .entry(text("Data\\Localization\\german_(germany)\\global.ini"))
            .entry(text("Data\\Localization\\chinese_(traditional)\\global.ini"))
            .entry(text("Data\\Localization\\english\\global.ini"))
            .entry(text("Data\\Localization\\spanish_(latin_america)\\global.ini"))
            // Folders with fonts only, a file of the folder above them and another place: no language.
            .entry(text("Data\\Localization\\german\\HUD_Font_LocFont.swf"))
            .entry(text("Data\\Localization\\global.set"))
            .entry(text("Data\\Localization\\english\\UI\\global.ini"))
            .entry(text("Data\\Other\\french_(france)\\global.ini"))
            .write_to(&file)
            .unwrap();
        let game = super::GameData::open_file_after(&file, &|| true, std::time::Duration::from_millis(5)).unwrap();
        let languages = game.languages();
        assert_eq!(languages[0], "english");
        let mut sorted = languages.clone();
        sorted.sort();
        assert_eq!(sorted, ["chinese_(traditional)", "english", "german_(germany)", "spanish_(latin_america)"]);
        // A copy of an archive is not the archive of the game: the list of the program stays as it is.
        assert!(!game.learn_languages());
        drop(game);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn readings_at_the_same_time_share_the_archive_and_a_closed_or_changed_one_is_opened_anew() {
        use std::sync::Arc;
        use std::time::Duration;

        use p4kx_testkit::{ArchiveBuilder, TestEntry};
        let dir = versekit_core::testdir::Dir::new("geteilt-p4k");
        let file = dir.path().join("Data.p4k");
        let write = |text: &[u8]| {
            ArchiveBuilder::new()
                .entry(TestEntry::stored("Data\\Localization\\english\\global.ini", text.to_vec()))
                .write_to(&file)
                .unwrap();
        };
        let open = || super::GameData::open_file_after(&file, &|| true, Duration::from_millis(5)).unwrap();
        write(b"a_name=Text\n");
        let (first, second) = (open(), open());
        assert!(Arc::ptr_eq(&first.archive, &second.archive), "two readings at once share one archive");
        drop((first, second));
        let alone = open();
        assert_eq!(Arc::strong_count(&alone.archive), 1, "nothing keeps an archive no reading holds");
        let weak = Arc::downgrade(&alone.archive);
        drop(alone);
        assert!(weak.upgrade().is_none(), "the archive closes with the last reading");
        // A patch while a reading holds the old state: the new reading opens the new one.
        let old = open();
        write(b"a_name=A longer text after the patch\n");
        let new = open();
        assert!(!Arc::ptr_eq(&old.archive, &new.archive), "a changed file is opened anew");
        assert_eq!(new.english_ini_bytes().unwrap(), b"a_name=A longer text after the patch\n");
        drop((old, new));
    }

    #[test]
    fn a_global_ini_names_its_language_folder_in_any_spelling() {
        assert_eq!(localization_folder("Data\\Localization\\English\\global.ini").as_deref(), Some("english"));
        let korean = localization_folder("data/localization/korean_(south_korea)/GLOBAL.INI");
        assert_eq!(korean.as_deref(), Some("korean_(south_korea)"));
        assert_eq!(localization_folder("Data\\Localization\\german\\HUD_Font_LocFont.swf"), None);
        assert_eq!(localization_folder("Data\\Localization\\global.ini"), None);
        assert_eq!(localization_folder("Data\\Localization\\\\global.ini"), None);
        assert_eq!(localization_folder("Data\\Loc"), None);
    }

    #[test]
    fn entry_paths_match_ignoring_case_and_separator() {
        assert!(same_entry_path("Data\\Game2.dcb", "data/game2.DCB"));
        assert!(!same_entry_path("Data\\Game2.dcb", "Data\\Game.dcb"));
        assert!(!same_entry_path("Data\\Game2.dcb", "Data\\Game2.dcbx"));
    }
}
