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

//! The channel switch in the window on throwaway game folders: the segments in the head bar, the question below it,
//! the note on the connection pages and the offer to clear the data of a test channel. The process list is never
//! asked; each test hands the looks to the page itself.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use versekit_core::channel_watch::{LIVE, Look};
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;

use super::super::controls::tests::Bench;
use super::super::real_data::{folder, real_page};

/// The name of the test channel of these checks, as its segment reads.
const PTU: &str = "PTU";

/// Game folders with a game, a build and a Game.log of an hour ago.
struct Games(PathBuf);

impl Drop for Games {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Games {
    fn new(name: &str, channels: &[&str]) -> Games {
        let games = Games(folder(&format!("kanal-spiel-{name}")));
        for channel in channels {
            let folder = games.0.join(channel);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("Data.p4k"), "").unwrap();
            games.build(channel, "2000");
            games.played(channel, 3600);
        }
        games
    }

    fn build(&self, channel: &str, number: &str) {
        let text = format!("{{\"Data\": {{\"RequestedP4ChangeNum\": \"{number}\"}}}}");
        std::fs::write(self.0.join(channel).join("build_manifest.id"), text).unwrap();
    }

    /// The Game.log of `channel` was written `ago` seconds ago.
    fn played(&self, channel: &str, ago: u64) {
        let log = self.0.join(channel).join("Game.log");
        let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(log).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(ago)).unwrap();
    }

    /// A window on real data that follows LIVE of these folders.
    fn window(&self, name: &str) -> (Bench, PathBuf) {
        let live = self.0.join("LIVE").to_string_lossy().replace('\\', "/");
        let settings = format!("{{\"spiel_ordner\": \"{live}\"}}");
        let (page, data) = real_page(name, &settings, &[]);
        (Bench::new(page), data)
    }
}

fn paths(bench: &Bench) -> Paths {
    bench.page.store.as_ref().expect("real data").paths.working_copy()
}

/// One look, as the thread of the window takes it.
fn look(bench: &mut Bench, process: bool) {
    let paths = paths(bench);
    let look = Look::of(&paths, Some(process));
    bench.page.channel_switch.take(&paths, look);
}

fn followed(bench: &Bench) -> Option<&'static str> {
    let paths = paths(bench);
    paths.forget_channel_memos();
    paths.test_channel()
}

fn drawn(bench: &mut Bench) -> Vec<String> {
    bench.settle().into_iter().map(|(text, _)| text).collect()
}

/// Whether the head bar, the top of the window, reads `word`.
fn in_head(bench: &mut Bench, word: &str) -> bool {
    bench.settle().iter().any(|(text, at)| text == word && at.y < 60.0)
}

fn channel_arg(channel: &str) -> [(&str, Arg); 1] {
    [("0", Arg::from(channel))]
}

#[test]
fn the_segments_stand_in_the_head_with_two_channels_and_a_click_switches() {
    let _language = crate::language_lock();
    let games = Games::new("segmente", &["LIVE", "PTU"]);
    let (mut bench, data) = games.window("kanal-segmente");
    look(&mut bench, false);
    assert!(in_head(&mut bench, "LIVE") && in_head(&mut bench, "PTU"));
    let mark = tf("kopf_abgleich_aus", &channel_arg("PTU"));
    assert!(!drawn(&mut bench).contains(&mark));
    assert!(!bench.page.stock.files().expect("real files").0.contains("Kanaele"));

    bench.click(PTU);
    assert_eq!(followed(&bench), Some(PTU));
    assert!(drawn(&mut bench).contains(&mark), "the head says that nothing is synced");
    assert!(bench.page.stock.files().expect("real files").0.contains("Kanaele"), "the pages read the data of PTU");

    look(&mut bench, false);
    bench.click(LIVE);
    assert_eq!(followed(&bench), None);
    assert!(!drawn(&mut bench).contains(&mark));
    assert!(!bench.page.stock.files().expect("real files").0.contains("Kanaele"));
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn with_one_channel_there_is_no_switch() {
    let _language = crate::language_lock();
    let games = Games::new("allein", &["LIVE"]);
    let (mut bench, data) = games.window("kanal-allein");
    look(&mut bench, false);
    assert!(!in_head(&mut bench, "LIVE"));
    assert!(bench.named("LIVE").is_empty());
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn a_running_ptu_is_asked_about_and_switches_on_the_click_only() {
    let _language = crate::language_lock();
    let games = Games::new("frage", &["LIVE", "PTU"]);
    let (mut bench, data) = games.window("kanal-frage");
    let question = tf("kw_frage_laeuft", &channel_arg("PTU"));
    look(&mut bench, false);
    assert!(!drawn(&mut bench).contains(&question));
    games.played("PTU", 5);
    look(&mut bench, true);
    look(&mut bench, true);
    assert!(drawn(&mut bench).contains(&question));
    assert_eq!(followed(&bench), None, "asking switches nothing");

    bench.click(&t("kw_umschalten"));
    assert_eq!(followed(&bench), Some(PTU));
    assert!(!drawn(&mut bench).contains(&question));
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn a_dismissed_question_stays_away_for_this_run_of_the_game() {
    let _language = crate::language_lock();
    let games = Games::new("nein", &["LIVE", "PTU"]);
    let (mut bench, data) = games.window("kanal-nein");
    let question = tf("kw_frage_laeuft", &channel_arg("PTU"));
    look(&mut bench, false);
    games.played("PTU", 5);
    look(&mut bench, true);
    look(&mut bench, true);
    bench.click(&t("kw_nicht_fragen"));
    look(&mut bench, true);
    assert!(!drawn(&mut bench).contains(&question));
    assert_eq!(followed(&bench), None);
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn the_connection_pages_say_that_nothing_is_sent_on_a_test_channel() {
    let _language = crate::language_lock();
    let games = Games::new("seiten", &["LIVE", "PTU"]);
    let (mut bench, data) = games.window("kanal-seiten");
    let pages = [
        ("k_basetool_verbindung", "s_btv_testkanal"),
        ("s_os_seite", "s_os_f_testkanal"),
        ("s_kw_seite", "s_kw_f_testkanal"),
    ];
    for channel in ["LIVE", "PTU", "LIVE"] {
        bench.page.switch_channel(channel);
        for (page, note) in pages {
            bench.page.go_to(page);
            assert_eq!(drawn(&mut bench).contains(&t(note)), channel == "PTU", "{page} on {channel}");
        }
    }
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn a_switch_reads_its_pages_away_from_the_window_and_hands_them_over_after() {
    let _language = crate::language_lock();
    let games = Games::new("hintergrund", &["LIVE", "PTU"]);
    let (mut bench, data) = games.window("kanal-hintergrund");
    let (open, gate) = std::sync::mpsc::channel();
    bench.page.channel_by_hand = false;
    bench.page.channel_gate = Some(gate);
    look(&mut bench, false);
    let busy = tf("kw_wechsel_laeuft", &channel_arg("PTU"));

    bench.click(PTU);
    // The game folder is written at once; the pages are still those of LIVE, and the window draws on.
    assert_eq!(followed(&bench), Some(PTU));
    assert_eq!(bench.page.channel_switching(), Some(PTU), "the pages are read in a thread of their own");
    assert!(drawn(&mut bench).contains(&busy), "the foot bar says what happens");
    assert!(!bench.page.stock.files().expect("real files").0.contains("Kanaele"), "nothing is taken over yet");
    // A second switch does not overtake the first.
    bench.page.switch_channel(LIVE);
    assert_eq!(followed(&bench), Some(PTU));

    open.send(()).unwrap();
    assert!(bench.page.wait_for_channel(Duration::from_secs(60)).is_some(), "the pages came");
    assert_eq!(bench.page.channel_switching(), None);
    assert!(bench.page.stock.files().expect("real files").0.contains("Kanaele"), "the pages read the data of PTU");
    assert!(!drawn(&mut bench).contains(&busy));
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn the_blueprint_list_builds_its_catalog_from_the_archive_of_the_channel_switched_to() {
    let _language = crate::language_lock();
    let games = Games::new("katalog", &["LIVE", "PTU"]);
    let (mut bench, data) = games.window("kanal-katalog");
    let channel = |bench: &Bench| {
        let archive = bench.page.blueprints.followed_archive().expect("the list follows the archive");
        archive.parent().and_then(|folder| folder.file_name()).map(|name| name.to_string_lossy().into_owned())
    };
    assert_eq!(channel(&bench).as_deref(), Some(LIVE));
    bench.page.switch_channel("PTU");
    assert_eq!(channel(&bench).as_deref(), Some(PTU));
    bench.page.switch_channel("LIVE");
    assert_eq!(channel(&bench).as_deref(), Some(LIVE));
    let _ = std::fs::remove_dir_all(data);
}

/// The window with the head bar on LIVE, with the question and on PTU, in both languages, at the smallest size the
/// program allows (the same in points at every text size): kept where `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_head_in_pictures() {
    use crate::test_picture::{frame, keep};
    use versekit_core::language::{Choice, set_thread_language};
    let _language = crate::language_lock();
    for (lang, word) in [(Choice::De, "de"), (Choice::En, "en")] {
        let games = Games::new(&format!("bild-{word}"), &["LIVE", "PTU"]);
        let (mut bench, data) = games.window(&format!("kanal-bild-{word}"));
        set_thread_language(lang);
        let (width, height) = versekit_core::font_size::BASE_MIN_SIZE;
        let shot = |bench: &mut Bench, state: &str| {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let scheme = versekit_core::theme::current();
            let image = frame(&ctx, scheme, egui::vec2(width, height), 1.0, |ui| {
                bench.page.show(ui);
            });
            let differ = image.pixels().filter(|p| p.0[..3] != image.get_pixel(0, 0).0[..3]).count();
            assert!(differ > 5_000, "the window is drawn ({differ} pixels)");
            if let Some(path) = keep(&image, &format!("kopf-{word}-{state}.png")) {
                eprintln!("picture: {}", path.display());
            }
        };
        look(&mut bench, false);
        shot(&mut bench, "live");
        games.played("PTU", 5);
        look(&mut bench, true);
        look(&mut bench, true);
        shot(&mut bench, "hinweis");
        bench.page.switch_channel("PTU");
        look(&mut bench, true);
        shot(&mut bench, "ptu");
        let _ = std::fs::remove_dir_all(data);
    }
    set_thread_language(Choice::De);
}

/// How long a switch holds the window, on a copy of real data in the folder `VerseKit` of the home folder that
/// `VERSEKIT_KANAL_MESSUNG` names (never the real one: the switch writes the game folder into its settings). Without
/// the variable the check does nothing.
#[test]
fn the_time_of_a_switch_on_a_copy_of_real_data() {
    use std::time::Instant;
    let Ok(own) = std::env::var("VERSEKIT_KANAL_MESSUNG") else { return };
    let _language = crate::language_lock();
    // Not `host_in`: its data folder variable lays the files flat, the copy has the subfolders of an installation.
    let vars = [
        ("HOME", own.as_str()),
        ("USERPROFILE", own.as_str()),
        ("APPDATA", own.as_str()),
        ("LOCALAPPDATA", own.as_str()),
        (versekit_core::envvars::ENV_NO_NET, "1"),
        (versekit_core::envvars::ENV_BASETOOL_KEYNAME, "versekit-messung"),
    ];
    let host = versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &own).with_drives(&[]);
    let paths = Paths::new(host);
    let channels = versekit_core::channel_watch::installed(&paths);
    assert!(channels.len() >= 2, "two channels are installed: {:?}, {}", paths.game_folder(), paths.settings_file());
    let mut page = super::super::SamplePage::with_settings(paths);
    page.channel_by_hand = false;
    let (width, height) = (1280.0, 820.0);
    super::super::docking::tests::draw(&mut page, width, height);
    for channel in ["PTU", "LIVE", "PTU", "LIVE"] {
        let started = Instant::now();
        page.switch_channel(channel);
        let held = started.elapsed();
        // Frames as the window draws them until the pages are taken over: the longest one is what the player feels.
        let mut longest = std::time::Duration::ZERO;
        let deadline = started + std::time::Duration::from_secs(120);
        loop {
            let frame = Instant::now();
            super::super::docking::tests::draw(&mut page, width, height);
            // Three frames at a time: an upper bound of the longest one.
            longest = longest.max(frame.elapsed());
            if page.channel_switching().is_none() || Instant::now() > deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let ready = started.elapsed();
        let store = page.store.as_ref().expect("real data");
        store.paths.forget_channel_memos();
        assert_eq!(store.paths.test_channel(), (channel != "LIVE").then_some(PTU), "the switch to {channel} took");
        eprintln!(
            "switch to {channel}: click {} ms, longest three frames after it {} ms, pages taken over after {} ms",
            held.as_millis(),
            longest.as_millis(),
            ready.as_millis()
        );
    }
}

/// A text that is missing comes out as its key, and a check that compares with [`t`] would not notice.
#[test]
fn every_text_of_the_switch_is_there_in_both_languages() {
    use versekit_core::language::{Choice, set_thread_language};
    let _language = crate::language_lock();
    let keys = [
        "kopf_abgleich_aus",
        "kopf_abgleich_aus_h",
        "kw_kanal_h",
        "kw_kanal_aktiv_h",
        "kw_kanal_wartet_h",
        "kw_wechsel_laeuft",
        "kw_frage_laeuft",
        "kw_frage_zurueck",
        "kw_umschalten",
        "kw_umschalten_h",
        "kw_zurueck",
        "kw_zurueck_h",
        "kw_nicht_fragen",
        "kw_nicht_fragen_h",
        "kw_daten_titel",
        "kw_daten_text",
        "kw_daten_behalten",
        "kw_daten_behalten_h",
        "kw_daten_weg",
        "kw_daten_weg_h",
        "s_btv_testkanal",
        "s_os_f_testkanal",
        "s_kw_f_testkanal",
        "s_ov_zeige_kanalfrage",
        "s_ov_zeige_kanalfrage_h",
    ];
    for lang in [Choice::De, Choice::En] {
        set_thread_language(lang);
        let missing: Vec<&str> = keys.into_iter().filter(|key| t(key) == *key).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    set_thread_language(Choice::De);
}

/// What the made-up recycle bin was handed.
static TRASHED: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn bin(folder: &str) -> std::io::Result<()> {
    TRASHED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(folder.to_string());
    Ok(())
}

fn trashed() -> Vec<String> {
    std::mem::take(&mut *TRASHED.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}

/// A window that played PTU, left data there and is back on LIVE with the same build.
fn back_from_ptu(games: &Games, name: &str) -> (Bench, PathBuf) {
    let (mut bench, data) = games.window(name);
    bench.page.channel_switch.set_trash(bin);
    bench.page.switch_channel("PTU");
    look(&mut bench, false);
    std::fs::write(paths(&bench).app_file("lagerjournal.json"), "[]").unwrap();
    bench.page.switch_channel("LIVE");
    look(&mut bench, false);
    (bench, data)
}

#[test]
fn the_data_of_the_ptu_go_to_the_recycle_bin_only_on_the_click() {
    let _language = crate::language_lock();
    let title = tf("kw_daten_titel", &channel_arg("PTU"));
    let games = Games::new("weg", &["LIVE", "PTU"]);

    // Kept: nothing is handed on, and the same build is not asked about again.
    let (mut bench, data) = back_from_ptu(&games, "kanal-behalten");
    trashed();
    assert!(drawn(&mut bench).contains(&title));
    bench.click(&t("kw_daten_behalten"));
    look(&mut bench, false);
    assert!(!drawn(&mut bench).contains(&title));
    assert!(trashed().is_empty());
    let _ = std::fs::remove_dir_all(data);

    let (mut bench, data) = back_from_ptu(&games, "kanal-wegraeumen");
    assert!(trashed().is_empty(), "the window alone removes nothing");
    bench.click(&t("kw_daten_weg"));
    let handed = trashed();
    assert_eq!(handed.len(), 1);
    assert!(handed[0].contains("Kanaele") && handed[0].contains("PTU"), "{handed:?}");
    assert!(!drawn(&mut bench).contains(&title));
    let _ = std::fs::remove_dir_all(data);
}
