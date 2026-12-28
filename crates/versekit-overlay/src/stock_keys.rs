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

//! The two hotkeys of the stock scan: the info card under the mouse pointer read and its amount set at the place
//! of the player, into the own stock ([`Target::Own`]) or into the stock of the unit ([`Target::Unit`]), and a
//! notice that names the stock it went to ([`versekit_core::stock_scan_book`]).

use std::sync::mpsc::Sender;

use versekit_core::logsource::LogSource;
use versekit_core::paths::Paths;
use versekit_core::refinery_scan::Reason;
use versekit_core::stock_scan::{self, GameRead};
use versekit_core::stock_scan_book::{self, Outcome, Reading, Run, Target, UnitStock};
use versekit_core::writeguard;

/// A hotkey of the stock scan and the scan it started.
pub type StockKey = crate::refinery::KeyJob<Outcome>;

/// Reads the info card under `pointer` in the window of the game ([`stock_scan::read_game_seen`]) with the names of
/// the stock and the texts of the game of `paths`. Where nothing comes of it, the outcome that says why: the game
/// not in front, the pointer outside it, no language of the text recognition, no card at the pointer. Each goes to
/// the error log with the pointer, the window, the size of the picture and the scaling.
fn read_card(paths: &Paths, target: Target, pointer: (i32, i32)) -> Result<Reading, Box<Outcome>> {
    let context = stock_scan::scan_context(paths);
    let (seen, read) = stock_scan::read_game_seen(pointer, &context.names, context.texts.as_ref());
    let log = |why: &str| versekit_core::errors::record("overlay.lager_hotkey", &format!("{why}: {seen}"));
    // The game behind another window or the pointer beside it is a moment of the player, not a fault: a note.
    let note = |why: &str| versekit_core::errors::note("overlay.lager_hotkey", &format!("{why}: {seen}"));
    match read {
        Ok(GameRead::Card(card)) => {
            let reading = card.reading();
            if reading == Reading::Nothing {
                // No card under the pointer is a miss of the player, not a fault: a note, with the picture of what
                // the search saw kept beside it.
                report_miss(paths, &card, &seen.to_string(), versekit_core::export::now_unix());
            } else if matches!(reading, Reading::Unsure { .. }) {
                note(&question_text(&card));
            }
            Ok(reading)
        }
        Ok(GameRead::NotInFront) => {
            note("spiel nicht im vordergrund");
            Err(Box::new(Outcome::NoGame(target)))
        }
        Ok(GameRead::Outside) => {
            note("zeiger ausserhalb des spiels");
            Err(Box::new(Outcome::Outside(target)))
        }
        Err(error) if error.reason == Reason::NoLanguage => {
            log("keine sprache der texterkennung");
            Err(Box::new(Outcome::NoLanguage(target)))
        }
        Err(error) => {
            log(&error.to_string());
            Err(Box::new(Outcome::Failed(target)))
        }
    }
}

/// How many pictures of misses are kept: the oldest is written over by the next.
const MISS_PICTURES: i64 = 10;

/// The line for the error log about a miss: why nothing was found, and where the picture of the part of the screen
/// around the pointer was kept (a ring of [`MISS_PICTURES`] files in the data folder; it holds the screen as the
/// game showed it, and stays on the computer).
fn miss_text(paths: &Paths, card: &stock_scan::CardOutcome, now: i64) -> String {
    let Some(miss) = &card.miss else { return "keine lagerkarte am zeiger".to_string() };
    let mut text = format!("keine lagerkarte am zeiger ({})", miss.why);
    if let Some(png) = &miss.picture {
        let name = format!("lagerscan_fehlgriff_{}.png", now.rem_euclid(MISS_PICTURES));
        if versekit_core::jsonio::write_new(&paths.app_file(&name), png).is_ok() {
            text.push_str(&format!(", bild {name}"));
        }
    }
    text
}

/// What a card read that became a question looked like, for the error log (a note): the name and the candidates, how
/// sure the reading was, whether an amount was read, where the frame of the card stood and the lines read.
fn question_text(card: &stock_scan::CardOutcome) -> String {
    format!(
        "rueckfrage: name {:?} kandidaten {:?} gewissheit {:?} menge_gelesen {} menge {} rahmen {:?} zeilen {:?}",
        card.name, card.candidates, card.certainty, card.quantity_read, card.quantity, card.frame, card.lines
    )
}

/// Writes the miss into the error log as a note (not an error), with what the screen showed (`seen`).
fn report_miss(paths: &Paths, card: &stock_scan::CardOutcome, seen: &str, now: i64) {
    versekit_core::errors::note("overlay.lager_hotkey", &format!("{}: {seen}", miss_text(paths, card, now)));
}

/// The work of one press, without the thread. The checks that need no screen come first: a scan into the stock
/// of the unit without the setting, and a place that is not known, stop before anything is read.
pub fn scan(paths: &Paths, target: Target, pointer: Option<(i32, i32)>, now: i64) -> Outcome {
    let Some(pointer) = pointer else { return Outcome::NoGame(target) };
    if let Some(stopped) = stock_scan_book::check(paths, target) {
        return stopped;
    }
    let Some((place, place_since)) = stock_scan_book::current_place_since(paths) else {
        return Outcome::NoPlace(target);
    };
    let reading = match read_card(paths, target, pointer) {
        Ok(reading) => reading,
        Err(missed) => return *missed,
    };
    let link = (target == Target::Unit && reading != Reading::Nothing).then(|| {
        let account = LogSource::new(paths, LogSource::sources_of(paths)).own_account(None);
        stock_scan_book::org::OrgLink::system(paths, account, versekit_core::edition::VERSION)
    });
    let unit: Option<&dyn UnitStock> = link.as_ref().and_then(Option::as_ref).map(|l| l as &dyn UnitStock);
    stock_scan_book::run(&Run { paths, target, place: Some(place), place_since, unit, now }, reading)
}

/// One scan in a thread of its own, under the lock of the writes of the overlay. `pointer` is where the mouse stood
/// when the key was pressed.
pub fn start(
    paths: Paths,
    target: Target,
    pointer: Option<(i32, i32)>,
    guard: writeguard::State,
    done: Sender<Outcome>,
    wake: impl Fn() + Send + 'static,
) {
    let refused = done.clone();
    let started = std::thread::Builder::new().name("lager-hotkey".into()).spawn(move || {
        writeguard::adopt(&guard);
        let now = versekit_core::export::now_unix();
        let _ = done.send(scan(&paths, target, pointer, now));
        wake();
    });
    if started.is_err() {
        let _ = refused.send(Outcome::Failed(target));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> Paths {
        Paths::new(versekit_core::paths::Host::current())
    }

    /// A press with no card under the pointer is a note of the error log, never an error (no red "report an error"),
    /// and the picture of the search is kept in a ring of files.
    #[test]
    fn a_miss_is_a_note_with_its_picture_kept_in_a_ring() {
        use versekit_core::stock_scan::{CardOutcome, Miss};
        let root = std::env::temp_dir().join(format!("vk-fehlgriff-{}", versekit_core::testdir::run_tag()));
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host =
            versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy())
                .with_drives(&[]);
        let paths = Paths::for_copy(host, &root.to_string_lossy()).expect("a copy");
        let png = vec![137, 80, 78, 71, 1, 2, 3];
        let card = CardOutcome {
            miss: Some(Miss { why: "keine_karte", picture: Some(png.clone()) }),
            ..CardOutcome::nothing()
        };
        let ((), caught) = versekit_core::errors::captured(|| report_miss(&paths, &card, "zeiger 1,2", 1_800_000_003));
        assert_eq!(caught.len(), 1, "{caught:?}");
        let one = &caught[0];
        assert!(one.note && one.label == "overlay.lager_hotkey", "a note, no error: {one:?}");
        assert!(one.text.contains("keine_karte") && one.text.contains("lagerscan_fehlgriff_3.png"), "{one:?}");
        assert_eq!(std::fs::read(paths.app_file("lagerscan_fehlgriff_3.png")).expect("kept"), png);
        // The next one in the ring: another file; ten seconds later the same file is written over.
        report_miss(&paths, &card, "", 1_800_000_004);
        assert!(std::path::Path::new(&paths.app_file("lagerscan_fehlgriff_4.png")).exists());
        // Without a reason or a picture: still a note, nothing written.
        let plain = CardOutcome::nothing();
        let ((), caught) = versekit_core::errors::captured(|| report_miss(&paths, &plain, "", 1_800_000_005));
        assert!(
            caught.iter().all(|c| c.note)
                && !std::path::Path::new(&paths.app_file("lagerscan_fehlgriff_5.png")).exists()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn without_a_pointer_nothing_is_read() {
        assert_eq!(scan(&paths(), Target::Own, None, 0), Outcome::NoGame(Target::Own));
        assert_eq!(scan(&paths(), Target::Unit, None, 0), Outcome::NoGame(Target::Unit));
    }
}
