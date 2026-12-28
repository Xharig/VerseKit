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

//! Following another channel of the game in the window: the switch writes the game folder, and what the pages hold
//! from the data of the channel before is read anew in a thread of its own. The window stays usable meanwhile: the
//! foot bar says what happens, the segments wait, and the pages are taken over in one frame once they are read.

use std::sync::mpsc;

use versekit_core::channel_watch;
use versekit_core::language::SpawnWithLanguage as _;
use versekit_core::language::{Arg, tf};
use versekit_core::theme::Scheme;

use super::*;

/// A switch whose pages are read in a thread of their own.
pub(super) struct ChannelJob {
    /// The channel switched to, as the foot bar names it.
    pub(super) channel: String,
    receiver: mpsc::Receiver<ChannelPages>,
    /// The channel was switched again while this one read (by the overlay or on the page of the folders): read
    /// again once this one is taken over.
    again: bool,
}

/// What the pages read from the data of the channel switched to, built away from the window.
pub(super) struct ChannelPages {
    paths: Paths,
    stock: stock_page::StockState,
    crafting: crafting_page::CraftingState,
    farm: farm_page::FarmState,
    mining: mining_page::MiningState,
    salvage: salvage_page::SalvageState,
    shopping: shopping_page::ShoppingState,
    telemetry: crate::telemetry_board::TelemetryBoard,
    finance: finance_page::FinanceState,
    contracts: contract_log::LogData,
    stats: crate::statistics_page::StatsState,
    catalog: Option<blueprint_list::ChannelCatalog>,
    /// The catalog of the goods of the stock of the unit, which the new connection to the Basetool takes.
    org_catalog: versekit_core::stock_data::StockData,
}

impl ChannelPages {
    /// Reads every page from the data of the channel `paths` follow. The catalog of the blueprints is read once for
    /// the storage and the crafting page; the start of a running session is looked up here, so the head bar does not
    /// read the game log in the window.
    fn read(paths: Paths, catalog_supply: Option<std::sync::Arc<dyn versekit_gamedata::list::Supply>>) -> ChannelPages {
        // The settings were written a moment ago: one look for every question of the pages.
        let read = paths.snapshot();
        let _catalog = versekit_core::catalog_cache::load_current_shared(&read);
        let supply = SamplePage::values_supply(&read);
        let contracts = contract_log::LogData::load(&read);
        contracts.rescan(None);
        let _ = versekit_core::playtime::running_span(&read);
        ChannelPages {
            stock: stock_page::StockState::with_files(&read),
            crafting: crafting_page::CraftingState::with_files(&read, supply.clone()),
            farm: farm_page::FarmState::with_files(&read),
            mining: mining_page::MiningState::with_files(&read).with_supply(supply),
            salvage: salvage_page::SalvageState::with_files(&read),
            shopping: shopping_page::ShoppingState::with_files(&read),
            telemetry: crate::telemetry_board::TelemetryBoard::with_files(&read),
            finance: finance_page::FinanceState::of(&read),
            contracts,
            stats: crate::statistics_page::StatsState::of(&read),
            catalog: catalog_supply.map(|supply| blueprint_list::ChannelCatalog::read(&read, supply)),
            org_catalog: versekit_core::stock_data::StockData::load(|name| read.app_file(name)),
            paths,
        }
    }
}

impl SamplePage {
    /// Makes the game folder the one of `channel` and reads the pages anew. What the pages hold back is written to
    /// the data of the channel before, first. While a switch still reads, a click does nothing: it would overtake it.
    pub fn switch_channel(&mut self, channel: &str) {
        if self.channel_job.is_some() {
            return;
        }
        self.write_held_back();
        let switched = self.store.as_ref().is_some_and(|store| channel_watch::switch(&store.paths, channel));
        if switched {
            self.channel_switch.switched(channel);
            self.read_channel_anew();
        }
    }

    /// Whether a switch still reads the pages of the channel switched to.
    pub fn channel_switching(&self) -> Option<&str> {
        self.channel_job.as_ref().map(|job| job.channel.as_str())
    }

    /// The looks at the channels and the offer to clear the data of a test channel, in every frame; the pages of a
    /// switch are taken over once they are read.
    pub(super) fn follow_channel_switch(&mut self, ui: &mut egui::Ui, scheme: &Scheme) {
        self.take_channel_pages(ui.ctx());
        let Some(store) = &self.store else { return };
        let now = ui.input(|i| i.time);
        // Changed by the overlay or on the page of the folders: the pages follow.
        if self.channel_switch.poll(&store.paths, now, ui.ctx()) {
            self.read_channel_anew();
        }
        let Some(store) = &self.store else { return };
        if let Some((text, fault)) = self.channel_switch.cleanup_window(ui.ctx(), scheme, &store.paths) {
            self.pin_fault = fault.then(|| text.clone());
            self.pin_notice = Some((now, text));
        }
    }

    /// The question below the head bar, while there is one and no switch reads.
    pub(super) fn channel_strip(&mut self, ui: &mut egui::Ui, scheme: &Scheme) {
        if self.channel_job.is_some() {
            return;
        }
        let Some(store) = &self.store else { return };
        if let Some(channel_switch::Wish::Switch(channel)) = self.channel_switch.question(ui, scheme, &store.paths) {
            self.switch_channel(&channel);
        }
    }

    /// The text of the foot bar while a switch reads.
    pub(super) fn channel_switch_activity(&self) -> Option<String> {
        self.channel_switching().map(|channel| tf("kw_wechsel_laeuft", &[("0", Arg::from(channel))]))
    }

    /// Everything the pages took from the data of the channel before is read from the one followed now, in a thread
    /// of its own; the connection to the Basetool is made anew once they are taken over, and it sends nothing while a
    /// test channel is followed.
    fn read_channel_anew(&mut self) {
        let Some(store) = &self.store else { return };
        if let Some(job) = &mut self.channel_job {
            job.again = true;
            return;
        }
        store.paths.forget_channel_memos();
        let paths = store.paths.working_copy();
        let channel = paths.test_channel().unwrap_or(channel_watch::LIVE).to_string();
        let supply = self.blueprints.catalog_supply();
        let (sender, receiver) = mpsc::channel();
        let job_paths = paths.working_copy();
        #[cfg(test)]
        let gate = self.channel_gate.take();
        let started = std::thread::Builder::new().name("kanalwechsel".into()).spawn_with_language(move || {
            let pages = ChannelPages::read(job_paths, supply);
            #[cfg(test)]
            if let Some(gate) = gate {
                let _ = gate.recv();
            }
            let _ = sender.send(pages);
        });
        if let Err(error) = started {
            // No thread to be had: read here, the window waits as before.
            versekit_core::errors::record("channel.thread", &error);
            let supply = self.blueprints.catalog_supply();
            self.take_pages(ChannelPages::read(paths, supply));
            return;
        }
        self.channel_job = Some(ChannelJob { channel, receiver, again: false });
        if self.channel_by_hand {
            self.wait_for_pages(None);
        }
    }

    /// Takes over the pages of a switch once they are read; asks for frames while it reads.
    fn take_channel_pages(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.channel_job else { return };
        match job.receiver.try_recv() {
            Ok(pages) => self.finish_switch(pages),
            Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            Err(mpsc::TryRecvError::Disconnected) => {
                // The thread ended without pages: the window keeps them as they were and may switch again.
                versekit_core::errors::record("channel.thread", &"ended without pages");
                self.channel_job = None;
            }
        }
    }

    /// Waits for the pages of a running switch, at most `most` (`None`: as long as it takes), and takes them over.
    /// The time waited, `None` without pages.
    fn wait_for_pages(&mut self, most: Option<std::time::Duration>) -> Option<std::time::Duration> {
        let job = self.channel_job.as_ref()?;
        let started = std::time::Instant::now();
        let pages = match most {
            Some(most) => job.receiver.recv_timeout(most).ok(),
            None => job.receiver.recv().ok(),
        };
        let Some(pages) = pages else {
            self.channel_job = None;
            return None;
        };
        self.finish_switch(pages);
        Some(started.elapsed())
    }

    /// The pages of a switch are taken over; one switched again meanwhile reads at once.
    fn finish_switch(&mut self, pages: ChannelPages) {
        let again = self.channel_job.take().is_some_and(|job| job.again);
        self.take_pages(pages);
        if again {
            self.read_channel_anew();
        }
    }

    /// Puts the pages read for the channel followed now in place of the ones before: only moves, the settings of the
    /// window and the connection, nothing that reads much.
    fn take_pages(&mut self, pages: ChannelPages) {
        let ChannelPages {
            paths,
            stock,
            crafting,
            farm,
            mining,
            salvage,
            shopping,
            telemetry,
            finance,
            contracts,
            stats,
            catalog,
            org_catalog,
        } = pages;
        self.org_catalog_read = Some(org_catalog);
        self.reload_settings();
        self.blueprints.follow_channel_with(catalog, &mut self.blueprint_view);
        self.stock = stock;
        self.crafting = crafting;
        self.farm = farm;
        self.mining = mining;
        self.salvage = salvage;
        self.shopping = shopping;
        self.telemetry = telemetry;
        self.finance = finance;
        // The states of the pages are new: the tabs they were left in come back.
        self.load_page_tabs(&paths.snapshot());
        self.overview = None;
        // The contracts, the statistics and the connection follow with the paths.
        self.use_paths_with(paths, contracts, stats);
    }
}

#[cfg(test)]
impl SamplePage {
    /// Waits until the pages follow the channel switched to; the time waited, `None` when nothing came.
    pub(crate) fn wait_for_channel(&mut self, most: std::time::Duration) -> Option<std::time::Duration> {
        if self.channel_job.is_none() {
            return Some(std::time::Duration::ZERO);
        }
        self.wait_for_pages(Some(most))
    }
}

#[cfg(test)]
mod tests;
