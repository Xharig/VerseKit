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

//! Measures the private memory of the process after each big load, without a window:
//!
//! ```text
//! cargo run --release -p versekit-ui --example speicher_mess -- <copy> [<game channel folder>] [<log folder>]
//! ```
//!
//! `<copy>` is a folder that holds a copy of a data folder as `VerseKit-Daten` (never the data folder itself): every
//! write goes there and only there. The game folder and the logs are only read; the game must be closed.

use std::sync::Arc;
use std::time::{Duration, Instant};

use versekit_core::paths::{Host, Paths};
use versekit_core::{flugbuch, logsource::LogSource, play_stats, stock_journal, writeguard};
use versekit_gamedata::{GameData, Language};

/// The private bytes of this process now and at their peak, in MB.
#[cfg(windows)]
fn memory() -> (f64, f64) {
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut counters: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    let size = u32::try_from(std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>()).expect("small");
    counters.cb = size;
    // SAFETY: the counters are a plain struct of the size given; the handle of the own process needs no closing.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut counters).cast(), size) };
    assert!(ok != 0, "GetProcessMemoryInfo");
    let mb = |bytes: usize| bytes as f64 / 1_048_576.0;
    (mb(counters.PrivateUsage), mb(counters.PeakPagefileUsage))
}

#[cfg(not(windows))]
fn memory() -> (f64, f64) {
    (0.0, 0.0)
}

/// Runs `f` and prints the private memory after it, its peak and the time.
fn step<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let started = Instant::now();
    let value = f();
    let (now, peak) = memory();
    println!("| {name} | {now:.0} | {peak:.0} | {:.1} |", started.elapsed().as_secs_f64());
    value
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let copy = args.first().expect("the folder of the copy").replace('\\', "/");
    let game = args.get(1).cloned();
    let logs = args.get(2).cloned();
    writeguard::deny(true);
    writeguard::allow_under(Some(&copy));
    println!("| Schritt | privat MB | Spitze MB | s |\n|---|---|---|---|");
    step("Start", || ());
    // `VERSEKIT_MESS_ARCHIV=1`: two readings of the archive at the same time (as the catalog and the values), and the
    // values with the DataForge read for them and once more for the readings after them.
    if let (Ok(_), Some(game)) = (std::env::var("VERSEKIT_MESS_ARCHIV"), &game) {
        let first = step("Lesung 1: Data.p4k geöffnet", || GameData::open(game).expect("archive"));
        let second = step("Lesung 2 zugleich: Data.p4k geöffnet", || GameData::open(game).expect("archive"));
        let texts = step("global.ini Englisch", || second.localization(Language::English).expect("texts"));
        let both = step("Spielwerte, danach Game2.dcb noch einmal", || {
            let values = second.values(&texts).expect("values");
            (values, second.dataforge_bytes().expect("dataforge"))
        });
        step("verworfen", || drop((both, texts, first, second)));
        return;
    }
    // `VERSEKIT_MESS_WERTE=alt|neu`: the values and the DataForge for the readings after them, read twice (`alt`) or
    // once (`neu`).
    if let (Ok(mode), Some(game)) = (std::env::var("VERSEKIT_MESS_WERTE"), &game) {
        let data = step("Data.p4k geöffnet", || GameData::open(game).expect("archive"));
        let texts = step("global.ini Englisch", || data.localization(Language::English).expect("texts"));
        let both = step(&format!("Spielwerte + Game2.dcb ({mode})"), || {
            if mode == "alt" {
                (data.values(&texts).expect("values"), data.dataforge_bytes().expect("dataforge"))
            } else {
                data.values_and_dataforge(&texts).expect("values")
            }
        });
        step("verworfen", || drop((both, texts, data)));
        return;
    }
    // `VERSEKIT_MESS_SCHIFFE=alt|neu`: only the slots of the ships as the values reading makes them, with the DataForge
    // bytes kept to the end (`alt`) or let go before the catalogs (`neu`); the peak then belongs to this step alone.
    if let (Ok(mode), Some(game)) = (std::env::var("VERSEKIT_MESS_SCHIFFE"), &game) {
        let data = step("Data.p4k geöffnet (Verzeichnis)", || GameData::open(game).expect("archive"));
        let forge = step("Game2.dcb gelesen (Bytes)", || data.dataforge_bytes().expect("dataforge"));
        let slots = step(&format!("Schiffsplätze + Bergbau ({mode})"), || {
            if mode == "alt" {
                let slots = data.slots_and_mining_with(&forge).expect("slots");
                drop(forge);
                slots
            } else {
                data.slots_and_mining_from(forge).expect("slots")
            }
        });
        step("Ergebnisse verworfen", || drop(slots));
        return;
    }
    let paths = step("Pfade der Kopie", || Paths::for_copy(Host::current(), &copy).expect("a copy"));
    // `VERSEKIT_MESS_ZAHLEN=1`: the figures of the Stream Deck key "Zahlen": three full counts with a new cache each
    // (the catalog is loaded and let go each time), one more with the cache of the last (nothing to read), then a wait;
    // what stays after them is what the key keeps in a running overlay.
    if std::env::var("VERSEKIT_MESS_ZAHLEN").is_ok() {
        // The two parts alone first: the money (the files of the finance page) and the catalog of the blueprints.
        let money = step("Geld: Daten der Finanzseite geladen", || versekit_ui::finance_page::Data::load(&paths));
        step("Geld: verworfen", || drop(money));
        let list = step("Baupläne: Katalog geladen", || {
            versekit_gamedata::list::start_catalog(&paths)
                .catalog
                .map(|catalog| versekit_ui::blueprint_list::ListData::load_with(&paths, catalog))
        });
        step("Baupläne: verworfen", || drop(list));
        let mut cache = versekit_ui::deck_numbers::Cache::default();
        for round in 1..=3 {
            cache = versekit_ui::deck_numbers::Cache::default();
            let figures = step(&format!("Zahlen, volle Zählung {round}"), || cache.figures(&paths, 0));
            if round == 1 {
                println!("{figures}");
            }
        }
        step("Zahlen, nächster Aufruf (Stempel gleich)", || cache.figures(&paths, 1));
        for seconds in [30, 60] {
            std::thread::sleep(Duration::from_secs(seconds));
            step(&format!("  dazu {seconds} s gewartet"), || ());
        }
        return;
    }
    // The threads of the main window may write into the game folder: it must be a stand-in inside the copy.
    let seen = paths.game_folder().unwrap_or_default().replace('\\', "/").to_lowercase();
    assert!(seen.starts_with(&copy.to_lowercase()), "the game folder of the copy lies outside it: {seen}");

    // The main window builds every page state at once; its threads go on after it.
    let page = step("Hauptfenster-Zustand (alle Seiten)", || {
        versekit_ui::sample::SamplePage::with_settings_using(
            paths.working_copy(),
            Arc::new(versekit_gamedata::list::Offline),
        )
    });
    for seconds in [5, 30] {
        std::thread::sleep(Duration::from_secs(seconds));
        step(&format!("  dazu {seconds} s gewartet"), || ());
    }
    step("Hauptfenster-Zustand verworfen", || drop(page));

    if let Some(game) = game {
        let data = step("Data.p4k geöffnet (Verzeichnis)", || GameData::open(&game).expect("archive"));
        let texts = step("global.ini Deutsch + Englisch", || data.localization(Language::German).expect("texts"));
        let contracts = step("Auftragskatalog (JSON)", || data.contract_catalog().expect("contracts"));
        let locations = step("Ortskatalog (JSON)", || data.location_catalog().expect("locations"));
        println!("Auftragskatalog {} MB, Ortskatalog {} MB", contracts.len() / 1_048_576, locations.len() / 1_048_576);
        let forge = step("Game2.dcb gelesen (Bytes)", || data.dataforge_bytes().expect("dataforge"));
        println!("Game2.dcb {} MB", forge.len() / 1_048_576);
        step("Game2.dcb verworfen", || drop(forge));
        let catalog = step("Bauplankatalog + Werte (eine Lesung)", || {
            data.blueprints_and_stats(&texts, &[], &contracts, &locations).expect("catalog")
        });
        let values = step("Spielwerte (zweite Lesung)", || data.values(&texts).expect("values"));
        let slots = step("Schiffsplätze (dritte Lesung)", || data.ship_slots().expect("slots"));
        step("Ergebnisse verworfen", || drop((catalog, values, slots, contracts, locations)));
        step("Texte und Archiv verworfen", || drop((texts, data)));
    }

    if let Some(logs) = logs {
        let mut files: Vec<String> = std::fs::read_dir(&logs)
            .expect("log folder")
            .filter_map(Result::ok)
            .map(|e| e.path().to_string_lossy().replace('\\', "/"))
            .filter(|p| p.ends_with(".log"))
            .collect();
        files.sort();
        let src = LogSource::new(&paths, LogSource::sources_of(&paths));
        step(&format!("Statistik: {} Logs neu gelesen", files.len()), || play_stats::rescan(&src, &files, &|| 0.0));
        step("Flugbuch: alle Logs neu gelesen", || flugbuch::rescan(&src, &files));
        step("Lager-Journal: alle Logs neu gelesen", || stock_journal::rescan(&src, &files));
        step("Flugbuch geladen (Book)", || flugbuch::sessions(&paths).len());
    }
    println!("abgelehnte Schreibversuche: {:?}", writeguard::take_denied());
}
