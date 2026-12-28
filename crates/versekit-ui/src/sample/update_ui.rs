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

//! Updating from the window on the user's own data, without a screen: the button in the head, the bar, the
//! question, the progress, the page „Update & Über“ and the page „Was ist neu“. Everything runs against a made-up
//! net and a throwaway folder; no file of the program is replaced and no helper is started.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{Event, Pos2};
use versekit_core::language::{Arg, t, tf};
use versekit_core::net::{FetchError, Net};
use versekit_core::paths::Paths;
use versekit_core::update_flow::Env;
use versekit_core::update_swap::Started;
use versekit_core::updater::{self, Asset, Cache, Release};

use super::controls::tests::Bench;
use super::docking::tests::draw;
use super::real_data::{host_in, real_page};

const BASE: &str = "https://github.com/Xharig/VerseKit/releases/download";
const IMAGE: &str = "VerseKit-x86_64.AppImage";

fn asset(version: &str, name: &str) -> Asset {
    Asset { name: name.into(), url: format!("{BASE}/{version}/{name}"), size: None }
}

fn release(version: &str, prerelease: bool) -> Release {
    Release {
        version: version.into(),
        date: "2026-11-20".into(),
        time: "2026-11-20T09:00:00Z".into(),
        prerelease,
        assets: vec![asset(version, IMAGE), asset(version, updater::CHECKSUM_FILE)],
        ..Release::default()
    }
}

fn write_cache(dir: &Path, releases: Vec<Release>) {
    let paths = Paths::new(host_in(dir, &[]));
    updater::cache_write(&paths, &Cache { checked: updater::now(), releases }).unwrap();
}

fn sha(bytes: &[u8]) -> String {
    // A file of its own for every call: checks of this run work side by side, and two of them sum contents of the
    // same length (one removed the file of the other before it was read).
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("versekit-sum-{}-{number}", versekit_core::testdir::run_tag()));
    std::fs::write(&file, bytes).unwrap();
    let sum = updater::checksum_of(&file).unwrap();
    let _ = std::fs::remove_file(file);
    sum
}

/// GitHub with the release `version`: its AppImage and the checksums.
fn github(version: &str, content: &[u8]) -> versekit_core::net::Fake {
    versekit_core::net::Fake::default()
        .with(
            &format!("{BASE}/{version}/{}", updater::CHECKSUM_FILE),
            format!("{}  {IMAGE}\n", sha(content)).into_bytes(),
        )
        .with(&format!("{BASE}/{version}/{IMAGE}"), content.to_vec())
}

/// A net that stops in the middle of the download until the test lets it go.
struct Stalled {
    inner: versekit_core::net::Fake,
    gate: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl Net for Stalled {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        self.inner.get(url)
    }

    fn head(&self, url: &str) -> Result<versekit_core::net::Headers, FetchError> {
        self.inner.head(url)
    }

    fn download(
        &self,
        url: &str,
        out: &mut dyn std::io::Write,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<u64, FetchError> {
        let body = self.inner.get(url)?;
        let (half, total) = (body.len() / 2, body.len() as u64);
        let wrote = |e: std::io::Error| FetchError::Failed(e.to_string());
        out.write_all(&body[..half]).map_err(wrote)?;
        progress(half as u64, Some(total));
        let _ = self.gate.lock().unwrap().recv_timeout(Duration::from_secs(30));
        out.write_all(&body[half..]).map_err(wrote)?;
        progress(total, Some(total));
        Ok(total)
    }
}

struct Lives;

impl Started for Lives {
    fn ended(&mut self) -> Option<i32> {
        None
    }
}

/// An AppImage of the throwaway folder, and the environment that fetches into it.
fn env_in(dir: &Path, net: Arc<dyn Net>, game: bool) -> (Env, PathBuf) {
    let image = dir.join(IMAGE);
    std::fs::write(&image, b"alt").unwrap();
    let env = Env {
        net: net.clone(),
        download_net: net,
        own_version: "5.0.0".into(),
        appimage: Some(image.to_string_lossy().into_owned()),
        program: image.clone(),
        temp: dir.to_path_buf(),
        start: Arc::new(|_| Ok(Box::new(Lives) as Box<dyn Started>)),
        game_running: Arc::new(move || game),
        alive_wait: Duration::from_millis(200),
    };
    (env, image)
}

/// A window on real data with `releases` remembered and the environment `env` (made by `make`).
fn window(name: &str, releases: Vec<Release>, settings: &str, make: impl FnOnce(&Path) -> Env) -> (Bench, PathBuf) {
    let (mut page, dir) = real_page(name, settings, &[]);
    write_cache(&dir, releases);
    page.use_updates(make(&dir));
    (Bench::new(page), dir)
}

fn offline_window(name: &str, releases: Vec<Release>) -> (Bench, PathBuf) {
    window(name, releases, "", |dir| env_in(dir, Arc::new(github("v5.0.1", b"neu")), false).0)
}

fn shows(texts: &[(String, Pos2)], part: &str) -> bool {
    texts.iter().any(|(text, _)| text.contains(part))
}

/// Frames until `done` says yes.
fn pump(bench: &mut Bench, mut done: impl FnMut(&mut Bench, &[(String, Pos2)]) -> bool) -> Vec<(String, Pos2)> {
    let mut texts = bench.settle();
    crate::wait_for(|| {
        if done(bench, &texts) {
            return true;
        }
        texts = bench.settle();
        false
    });
    texts
}

fn escape() -> Event {
    Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn the_button_in_the_head_is_grey_until_a_newer_version_is_known_and_asks_the_list_once_a_minute() {
    let _language = crate::language_lock();
    let (mut bench, dir) = offline_window("update-kopf", Vec::new());
    bench.time = Some(1.0);
    let grey = bench.settle();
    assert!(shows(&grey, &t("hf_update")) && !shows(&grey, &tf("hf_update_da", &[("0", Arg::from("5.0.1"))])));
    assert!(!shows(&grey, &tf("s_ul_da", &[("version", Arg::from("5.0.1"))])), "no bar without a version");
    // A newer version appears in the remembered list: the button does not look before a minute has passed.
    write_cache(&dir, vec![release("v5.0.1", false)]);
    bench.time = Some(30.0);
    assert!(!shows(&bench.settle(), &tf("hf_update_da", &[("0", Arg::from("5.0.1"))])), "not yet");
    bench.time = Some(62.0);
    let green = bench.settle();
    assert!(shows(&green, &tf("hf_update_da", &[("0", Arg::from("5.0.1"))])), "the number is on the button");
    assert!(shows(&green, &tf("s_ul_da", &[("version", Arg::from("5.0.1"))])), "and in the bar");
    // The way of the button leads to the page, as the list of 20.10. says.
    bench.click(&tf("hf_update_da", &[("0", Arg::from("5.0.1"))]));
    assert_eq!(bench.page.page_key(), "hf_ueber");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_test_version_is_only_offered_to_those_who_run_one_or_ask_for_them() {
    let _language = crate::language_lock();
    let releases = vec![release("v5.0.1-rc1", true)];
    let (mut bench, dir) = offline_window("update-kanal", releases.clone());
    let texts = bench.settle();
    assert!(!shows(&texts, &tf("hf_update_da", &[("0", Arg::from("5.0.1-rc1"))])), "the stable channel sees none");
    let (mut asking, dir2) = window("update-kanal-an", releases, "{\"vorabversionen\": true}", |dir| {
        env_in(dir, Arc::new(github("v5.0.1-rc1", b"neu")), false).0
    });
    assert!(
        shows(&asking.settle(), &tf("hf_update_da", &[("0", Arg::from("5.0.1-rc1"))])),
        "the setting asks for them"
    );
    let _ = (std::fs::remove_dir_all(dir), std::fs::remove_dir_all(dir2));
}

#[test]
fn the_bar_asks_before_it_installs_and_escape_and_a_click_beside_do_nothing() {
    let _language = crate::language_lock();
    let net = Arc::new(github("v5.0.1", b"neu"));
    let (mut bench, dir) =
        window("update-frage", vec![release("v5.0.1", false)], "", |dir| env_in(dir, net.clone(), false).0);
    let title = tf("hf_update_titel", &[("0", Arg::from("5.0.1"))]);
    bench.click(&t("s_ul_jetzt"));
    let texts = bench.settle();
    assert!(shows(&texts, &title), "the question has its title");
    assert!(shows(&texts, &tf("hf_update_frage", &[("0", Arg::from("5.0.1"))])));
    assert!(shows(&texts, &t("hf_update_jetzt")) && shows(&texts, &t("hf_update_spaeter")));
    assert!(
        !shows(&texts, &t("hf_update_frage_danach")) && !shows(&texts, &t("hf_update_danach")),
        "no game, no „after“"
    );
    assert!(net.asked().is_empty(), "nothing is fetched before the answer");
    bench.frame(vec![escape()]);
    assert!(shows(&bench.settle(), &title), "Escape does not close it");
    bench.click_at(Pos2::new(5.0, 5.0));
    assert!(shows(&bench.settle(), &title), "a click beside it does not close it");
    assert!(net.asked().is_empty() && !bench.page.updates.is_busy(), "and nothing was chosen");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn with_the_game_running_the_question_offers_the_other_way_after_the_game_and_installs_nothing_for_it() {
    let _language = crate::language_lock();
    let net = Arc::new(github("v5.0.1", b"neu"));
    let (mut bench, dir) =
        window("update-spiel", vec![release("v5.0.1", false)], "", |dir| env_in(dir, net.clone(), true).0);
    bench.click(&t("s_ul_jetzt"));
    let texts = bench.settle();
    assert!(shows(&texts, &tf("hf_update_frage_spiel", &[("0", Arg::from("5.0.1"))])));
    assert!(shows(&texts, &t("hf_update_frage_danach")), "it says what „after the game“ does");
    assert!(shows(&texts, &t("hf_update_danach")) && !shows(&texts, &t("hf_update_spaeter")));
    bench.click(&t("hf_update_danach"));
    assert_eq!(bench.notice(), Some(tf("hf_update_danach_ok", &[("0", Arg::from("5.0.1"))])));
    assert!(!shows(&bench.settle(), &t("hf_update_danach")), "the question is gone");
    assert!(net.asked().is_empty() && !bench.page.updates.is_busy(), "it installs nothing now");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn later_closes_the_question_without_a_word_and_without_fetching() {
    let _language = crate::language_lock();
    let net = Arc::new(github("v5.0.1", b"neu"));
    let (mut bench, dir) =
        window("update-spaeter", vec![release("v5.0.1", false)], "", |dir| env_in(dir, net.clone(), false).0);
    bench.click(&t("s_ul_jetzt"));
    bench.click(&t("hf_update_spaeter"));
    assert!(!shows(&bench.settle(), &t("hf_update_spaeter")));
    assert_eq!(bench.notice(), None);
    assert!(net.asked().is_empty() && !bench.page.updates.is_busy());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn install_now_fetches_shows_the_progress_and_ends_the_window_when_the_new_file_lives() {
    let _language = crate::language_lock();
    let (open, gate) = std::sync::mpsc::channel();
    // Forty bytes: half of them are exactly fifty percent.
    let stalled: Arc<dyn Net> = Arc::new(Stalled {
        inner: github("v5.0.1", b"0123456789012345678901234567890123456789"),
        gate: Mutex::new(gate),
    });
    let mut image = PathBuf::new();
    let (mut bench, dir) = window("update-jetzt", vec![release("v5.0.1", false)], "", |dir| {
        let (env, path) = env_in(dir, stalled.clone(), false);
        image = path;
        env
    });
    bench.click(&t("s_ul_jetzt"));
    bench.click(&t("hf_update_jetzt"));
    // Half of it is there: the foot bar says so, and the buttons that fetch wait.
    let half = "50 %".to_string();
    let texts = pump(&mut bench, |_, texts| shows(texts, &half));
    assert!(shows(&texts, &half), "the real percentage stands in the foot bar");
    assert!(shows(&texts, &tf("s_ub_holen_laeuft", &[("0", Arg::from("5.0.1"))])), "with the version it fetches");
    assert!(bench.page.updates.is_busy());
    assert!(!bench.page.take_update_quit(), "the window does not end before the file is in");
    // A second click on the bar only says that one is under way.
    bench.click(&t("s_ul_jetzt"));
    assert!(!shows(&bench.settle(), &t("hf_update_titel").replace("{0}", "")), "no second question");
    open.send(()).unwrap();
    pump(&mut bench, |bench, _| bench.page.update_quit);
    assert!(bench.page.take_update_quit(), "the program is to end");
    assert_eq!(std::fs::read(&image).unwrap(), b"0123456789012345678901234567890123456789");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_build_of_the_source_is_told_to_use_git_pull_and_asked_nothing() {
    let _language = crate::language_lock();
    let (mut bench, dir) = window("update-quelle", vec![release("v5.0.1", false)], "", |dir| {
        let mut env = env_in(dir, Arc::new(github("v5.0.1", b"neu")), false).0;
        env.own_version = "5.0.0-dev".into();
        env.appimage = None;
        env
    });
    // The clock of the window stands still: the line stays six seconds of it, and on a loaded computer the frames of
    // the click take longer than that.
    bench.time = Some(1000.0);
    bench.click(&t("s_ul_jetzt"));
    assert_eq!(bench.notice(), Some(t("update_quellcode")));
    assert_eq!(bench.page.page_key(), "hf_ueber");
    let texts = bench.settle();
    assert!(!shows(&texts, &t("hf_update_jetzt")), "no question");
    // The boxes name the newest version and offer no way „back“ to it from a build that is ahead of it.
    assert!(shows(&texts, &tf("s_ub_neueste_quellcode", &[("0", Arg::from("5.0.1"))])), "{texts:?}");
    assert!(!shows(&texts, &tf("s_ub_holen_zurueck", &[("0", Arg::from("5.0.1"))])), "no way back from the source");
    let _ = std::fs::remove_dir_all(dir);
}

/// „Get latest version“ with the newest version running: greyed out, saying why on hover, and a click fetches
/// nothing. With a newer one known it fetches.
#[test]
fn the_button_for_the_latest_version_is_grey_when_it_runs_and_says_why() {
    let _language = crate::language_lock();
    let releases = vec![release("v5.0.1", false)];
    let net = Arc::new(github("v5.0.1", b"neu"));
    let (mut same, dir) = window("update-sofort-gleich", releases.clone(), "", |dir| {
        let mut env = env_in(dir, net.clone(), false).0;
        env.own_version = "5.0.1".into();
        env
    });
    same.page.go_to("hf_ueber");
    same.settle();
    let texts = hover_texts(&mut same, &t("s_up_sofort"), &t("s_up_sofort_aktuell"));
    assert!(shows(&texts, &t("s_up_sofort_aktuell")), "on hover it says why: {texts:?}");
    same.click(&t("s_up_sofort"));
    std::thread::sleep(Duration::from_millis(400));
    same.settle();
    assert!(!same.page.updates.is_busy() && !same.page.update_quit);
    assert!(
        net.asked().iter().all(|url| !url.ends_with(".AppImage") && !url.ends_with("SHA256SUMS.txt")),
        "the running version is not fetched again: {:?}",
        net.asked()
    );
    // An older version runs: the button fetches.
    let newer = Arc::new(github("v5.0.1", b"neu"));
    let (mut older, dir2) = window("update-sofort-neuer", releases, "", |dir| env_in(dir, newer.clone(), false).0);
    older.page.go_to("hf_ueber");
    older.settle();
    older.click(&t("s_up_sofort"));
    pump(&mut older, |bench, _| bench.page.update_quit);
    assert!(older.page.take_update_quit(), "a newer version is fetched");
    let _ = (std::fs::remove_dir_all(dir), std::fs::remove_dir_all(dir2));
}

/// The hover text of the button `label` after the pointer rested on it. The clock of the bench stays set to the
/// last step; set it back to `None` when the window should count its own time again.
fn hover_texts(bench: &mut Bench, label: &str, wanted: &str) -> Vec<(String, Pos2)> {
    let button = bench.named(label);
    assert_eq!(button.len(), 1, "{label} is there once");
    // The pointer comes once and rests; the frames step the clock past the tooltip delay.
    // The clock only runs forward: it stays where the steps left it.
    let base = bench.time.unwrap_or(1000.0);
    bench.time = Some(base);
    let mut texts = bench.frame(vec![Event::PointerMoved(button[0].center())]);
    for step in 1..=40 {
        bench.time = Some(base + f64::from(step) * 0.1);
        texts = bench.frame(Vec::new());
        if shows(&texts, wanted) {
            break;
        }
    }
    texts
}

/// A download failed a moment ago (in this or another process): every button that fetches waits half a minute,
/// says why and how long on hover, and a click fetches nothing.
#[test]
fn after_a_failed_download_a_click_waits_half_a_minute_and_says_so() {
    let _language = crate::language_lock();
    let releases = vec![release("v5.0.1", false), release("v5.1.0-rc1", true)];
    let net = Arc::new(github("v5.0.1", b"neu"));
    let (mut bench, dir) = window("update-warten", releases, "", |dir| env_in(dir, net.clone(), false).0);
    let paths = Paths::new(host_in(&dir, &[]));
    // The half minute runs on the clock of the computer: the failure is set anew right before each look, so a busy
    // computer does not use it up.
    let fail = || versekit_core::update_run::remember_download_failure(&paths, "v5.0.1", updater::now(), false);
    fail();
    bench.page.go_to("hf_ueber");
    bench.settle();
    let waiting = t("s_up_warte");
    let start = waiting.split("{0}").next().unwrap_or_default().to_string();
    for label in [t("s_up_sofort"), tf("s_ub_holen", &[("0", Arg::from("5.0.1"))])] {
        let mut texts = Vec::new();
        let said = crate::wait_for(|| {
            fail();
            texts = hover_texts(&mut bench, &label, &start);
            shows(&texts, &start)
        });
        assert!(said, "{label} says why: {texts:?}");
    }
    fail();
    bench.click(&t("s_up_sofort"));
    std::thread::sleep(Duration::from_millis(400));
    bench.settle();
    assert!(!bench.page.updates.is_busy() && !bench.page.update_quit);
    let fetched = |net: &versekit_core::net::Fake| {
        net.asked().iter().any(|url| url.ends_with("SHA256SUMS.txt") || url.ends_with(".AppImage"))
    };
    assert!(!fetched(&net), "nothing fetched: {:?}", net.asked());
    // Half a minute later the click fetches again; the window counts its own time from where the steps left it.
    versekit_core::update_run::clear_download_failures(&paths);
    bench.time = None;
    bench.settle();
    bench.click(&tf("s_ub_holen", &[("0", Arg::from("5.0.1"))]));
    pump(&mut bench, |bench, _| bench.page.update_quit);
    assert!(bench.page.take_update_quit(), "the click fetched: {:?}", net.asked());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_click_on_a_box_chooses_the_channel_and_says_so_and_the_button_in_it_fetches() {
    let _language = crate::language_lock();
    let net = Arc::new(github("v5.0.1", b"new file"));
    let releases = vec![release("v5.0.1", false), release("v5.1.0-rc1", true)];
    let (mut bench, dir) = window("update-kanalwahl", releases, "", |dir| env_in(dir, net.clone(), false).0);
    bench.page.go_to("hf_ueber");
    assert!(!bench.page.update_test);
    bench.click(&t("s_ub_test"));
    assert!(bench.page.update_test, "the test channel is chosen");
    assert_eq!(bench.notice(), Some(format!("{}: {}", t("e_vorab"), t("e_an"))));
    bench.click(&t("s_ub_fertig"));
    assert!(!bench.page.update_test);
    assert_eq!(bench.notice(), Some(format!("{}: {}", t("e_vorab"), t("e_aus"))));
    assert!(!bench.page.updates.is_busy(), "choosing fetches nothing");
    bench.click(&tf("s_ub_holen", &[("0", Arg::from("5.0.1"))]));
    pump(&mut bench, |bench, _| bench.page.update_quit);
    assert!(bench.page.take_update_quit(), "the button in the box fetched at once");
    let _ = std::fs::remove_dir_all(dir);
}

/// The box „Betatester“: chosen, it shows the field of the code and says that a code is missing; a code is stored
/// with only its first four characters shown; leaving the stage deletes it. Without a beta release nothing of a
/// beta is offered.
#[test]
fn the_beta_box_takes_a_code_and_leaving_the_stage_deletes_it() {
    let _language = crate::language_lock();
    let net = Arc::new(github("v5.0.1", b"new file"));
    let releases = vec![release("v5.0.1", false)];
    let (mut bench, dir) = window("update-beta", releases, "", |dir| env_in(dir, net.clone(), false).0);
    let paths = Paths::new(host_in(&dir, &[]));
    bench.page.go_to("hf_ueber");
    let texts = bench.settle();
    assert!(shows(&texts, &t("s_ub_beta")), "the third box is there");
    assert!(!shows(&texts, &t("s_ub_beta_pruefen")), "the field only on the stage");
    bench.click(&t("s_ub_beta"));
    assert!(bench.page.update_beta && bench.page.update_test, "the beta stage counts test versions too");
    assert_eq!(bench.notice(), Some(format!("{}: {}", t("e_beta"), t("e_an"))));
    let texts = bench.settle();
    assert!(shows(&texts, &t("s_ub_beta_pruefen")) && shows(&texts, &t("s_ub_beta_ohne_code")), "{texts:?}");
    assert!(versekit_core::beta::on(&paths), "the stage is written");
    // A code in the wrong form is not stored.
    bench.page.updates.check_code(&egui::Context::default(), &paths, "ABCD-EFGH");
    assert_eq!(versekit_core::beta::stored_code(&paths), None);
    assert!(shows(&bench.settle(), &t("s_ub_beta_form")));
    // A code in the right form is stored and shown only by its first four characters; no beta round is known.
    bench.page.updates.check_code(&egui::Context::default(), &paths, "qx4m k7qm 2xra 9fhd w3tb");
    let texts = pump(&mut bench, |bench, _| !bench.page.updates.checking_code());
    let texts = if shows(&texts, &t("s_ub_beta_keine")) { texts } else { bench.settle() };
    assert!(versekit_core::beta::stored_code(&paths).is_some());
    assert!(shows(&texts, "QX4M-••••") && !shows(&texts, "K7QM"), "{texts:?}");
    assert!(shows(&texts, &t("s_ub_beta_keine")), "{texts:?}");
    assert!(!net.asked().iter().any(|url| url.contains("vkkey") || url.contains("vkbeta")), "{:?}", net.asked());
    // Back to stable: the code is gone, and so are what was found out with it and the remembered betas.
    let left = |name: &str| std::path::PathBuf::from(paths.app_file(name));
    for name in [versekit_core::beta::STATE_FILE, versekit_core::beta::CACHE] {
        std::fs::create_dir_all(left(name).parent().unwrap()).unwrap();
        std::fs::write(left(name), "{}").unwrap();
    }
    bench.click(&t("s_ub_fertig"));
    bench.settle();
    assert!(!bench.page.update_beta && !bench.page.update_test);
    assert!(!versekit_core::beta::on(&paths));
    assert_eq!(versekit_core::beta::stored_code(&paths), None, "leaving the stage deletes the code");
    assert!(!left(versekit_core::beta::STATE_FILE).exists(), "and the state of the code");
    assert!(!left(versekit_core::beta::CACHE).exists(), "and the remembered betas");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_boxes_stand_side_by_side_in_a_wide_window_and_one_below_the_other_in_a_narrow_one() {
    let _language = crate::language_lock();
    let (mut page, dir) = real_page("update-breite", "", &[]);
    write_cache(&dir, vec![release("v5.0.1", false)]);
    page.go_to("hf_ueber");
    let place = |texts: &[(String, Pos2)], text: &str| {
        texts.iter().find(|(t, _)| t == text).map(|(_, at)| *at).unwrap_or_else(|| panic!("{text} is not drawn"))
    };
    let (stable, test) = (t("s_ub_fertig"), t("s_ub_test"));
    let wide = draw(&mut page, 1500.0, 1000.0).1;
    let (a, b) = (place(&wide, &stable), place(&wide, &test));
    assert!((a.y - b.y).abs() < 3.0 && b.x > a.x + 100.0, "side by side: {a:?} {b:?}");
    let narrow = draw(&mut page, 800.0, 1000.0).1;
    let (a, b) = (place(&narrow, &stable), place(&narrow, &test));
    assert!(b.y > a.y + 40.0 && (a.x - b.x).abs() < 3.0, "one below the other: {a:?} {b:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_card_names_the_version_what_is_known_and_the_folder() {
    let _language = crate::language_lock();
    let (mut bench, dir) = offline_window("update-karte", Vec::new());
    bench.page.go_to("hf_ueber");
    let texts = bench.settle();
    for key in ["hf_titel", "s_ub_bekannt", "s_ub_davon", "b_ordner", "s_up_sofort", "s_up_sofort_h", "s_ub_kanal"] {
        assert!(shows(&texts, &t(key)), "{key}");
    }
    assert!(shows(&texts, "5.0.0"), "the version");
    let folder = Paths::new(host_in(&dir, &[])).app_folder();
    assert!(shows(&texts, &folder[..folder.len().min(20)]), "the folder");
    assert!(!shows(&texts, &t("s_ub_nachsehen")), "the button for looking is gone: the page looks by itself");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_page_looks_at_github_once_and_a_failed_look_is_never_up_to_date() {
    let _language = crate::language_lock();
    use versekit_core::envvars::ENV_NO_NET;
    // The net answers nothing: the look fails and the page says so, and never that all is up to date.
    let (mut page, dir) = real_page("update-blick-fehler", "", &[(ENV_NO_NET, "0")]);
    page.use_updates(env_in(&dir, Arc::new(versekit_core::net::Fake::default()), false).0);
    page.go_to("hf_ueber");
    let mut bench = Bench::new(page);
    bench.time = Some(1.0);
    let texts = pump(&mut bench, |_, texts| shows(texts, &t("s_ub_sucht_fehler")));
    assert!(shows(&texts, &t("s_ub_sucht_fehler")), "the failed look is told");
    assert!(!shows(&texts, &t("aktuelle_fassung")) && !shows(&texts, &t("s_ub_aktuell")));
    // With `VERSEKIT_NO_NET` the look is not made at all: no failure is told either.
    let (mut offline, dir2) = offline_window("update-blick-offline", Vec::new());
    offline.page.go_to("hf_ueber");
    offline.time = Some(1.0);
    assert!(!shows(&offline.settle(), &t("s_ub_sucht_fehler")));
    for dir in [dir, dir2] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn the_open_page_fills_its_boxes_from_the_look_and_repeats_it_every_five_minutes() {
    let _language = crate::language_lock();
    use versekit_core::envvars::ENV_NO_NET;
    let list = r#"[{"tag_name":"v5.0.1","published_at":"2026-11-20T09:00:00Z","prerelease":false,"assets":[]}]"#;
    let fake = Arc::new(versekit_core::net::Fake::default().with(updater::API, list.as_bytes().to_vec()));
    let (mut page, dir) = real_page("update-blick-kaesten", "", &[(ENV_NO_NET, "0")]);
    page.use_updates(env_in(&dir, fake.clone(), false).0);
    page.go_to("hf_ueber");
    let mut bench = Bench::new(page);
    let asked = |fake: &versekit_core::net::Fake| fake.asked().iter().filter(|u| u.as_str() == updater::API).count();
    bench.time = Some(1.0);
    let label = tf("s_ub_holen", &[("0", Arg::from("5.0.1"))]);
    pump(&mut bench, |_, texts| shows(texts, &label));
    assert!(shows(&bench.settle(), &label), "the boxes show what the look found");
    assert_eq!(asked(&fake), 1, "one look when the page opens");
    bench.time = Some(120.0);
    bench.settle();
    assert_eq!(asked(&fake), 1, "none within five minutes");
    bench.time = Some(310.0);
    pump(&mut bench, |_, _| asked(&fake) == 2);
    assert_eq!(asked(&fake), 2, "the next one after five minutes");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_look_tells_a_failure_and_the_hourly_limit_in_their_own_sentences() {
    let _language = crate::language_lock();
    use crate::update_page::Look;
    assert_eq!(Look { fetched: Some(true), rate_limited: false }.note(), None);
    assert_eq!(Look { fetched: None, rate_limited: false }.note(), None);
    let failed = Look { fetched: Some(false), rate_limited: false }.note();
    let limited = Look { fetched: Some(false), rate_limited: true }.note();
    assert_eq!(failed, Some(t("s_ub_sucht_fehler")));
    assert_eq!(limited, Some(t("s_ub_grenze")));
    assert_ne!(failed, limited);
}

/// ⚠ The backup before the update cannot be made: the player is asked whether to update without it. Escape and a
/// click beside the question do nothing, "do not update" installs nothing, and only "update anyway" goes on.
#[test]
fn a_backup_that_could_not_be_made_asks_the_player_and_without_an_answer_nothing_is_installed() {
    let _language = crate::language_lock();
    let mut image = PathBuf::new();
    let (mut bench, dir) = window("update-ohne-sicherung", vec![release("v5.0.1", false)], "", |dir| {
        let (env, path) = env_in(dir, Arc::new(github("v5.0.1", b"neu")), false);
        image = path;
        env
    });
    // A file where the folder of the backups belongs (the data folder is this folder, flat).
    std::fs::write(dir.join(versekit_core::backup::BEFORE_UPDATE_FOLDER), b"im Weg").unwrap();
    let title = t("up_sicherung_titel");
    bench.click(&t("s_ul_jetzt"));
    bench.click(&t("hf_update_jetzt"));
    let texts = pump(&mut bench, |_, texts| shows(texts, &title));
    assert!(shows(&texts, &title), "the player is asked");
    assert!(shows(&texts, &t("up_sicherung_trotzdem")) && shows(&texts, &t("up_sicherung_abbruch")));
    assert_eq!(std::fs::read(&image).unwrap(), b"alt", "nothing was installed");
    assert!(!bench.page.updates.is_busy());

    bench.frame(vec![escape()]);
    assert!(shows(&bench.settle(), &title), "Escape does not close it");
    bench.click_at(Pos2::new(5.0, 5.0));
    assert!(shows(&bench.settle(), &title), "a click beside it does not close it");
    assert!(!bench.page.update_quit && !bench.page.take_update_quit(), "no answer, no update");
    assert_eq!(std::fs::read(&image).unwrap(), b"alt");

    // „Do not update“ closes it and installs nothing.
    bench.click(&t("up_sicherung_abbruch"));
    assert!(!shows(&bench.settle(), &title), "the question is gone");
    assert_eq!(std::fs::read(&image).unwrap(), b"alt");
    assert!(!bench.page.updates.is_busy());

    // Asked again, „update anyway“ goes on.
    bench.click(&t("s_ul_jetzt"));
    bench.click(&t("hf_update_jetzt"));
    pump(&mut bench, |_, texts| shows(texts, &title));
    bench.click(&t("up_sicherung_trotzdem"));
    pump(&mut bench, |bench, _| bench.page.update_quit);
    assert!(bench.page.take_update_quit(), "the program is to end");
    assert_eq!(std::fs::read(&image).unwrap(), b"neu");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn what_the_fetch_says_when_it_fails_reaches_the_player() {
    let _language = crate::language_lock();
    // No checksum file on the release: the fetch stops, and the sentence for the player is shown.
    let net = Arc::new(versekit_core::net::Fake::default().with(&format!("{BASE}/v5.0.1/{IMAGE}"), b"neu".to_vec()));
    let (mut bench, dir) =
        window("update-fehler", vec![release("v5.0.1", false)], "", |dir| env_in(dir, net.clone(), false).0);
    bench.click(&t("s_ul_jetzt"));
    bench.click(&t("hf_update_jetzt"));
    pump(&mut bench, |bench, _| bench.notice().is_some());
    let said = bench.notice().expect("the fetch said why it stopped");
    let wrapped = tf("update_fehler", &[("0", Arg::from(t("up_summen_netz")))]);
    assert_eq!(said, wrapped, "the sentence of the failure, in the words of the language file");
    assert!(!bench.page.update_quit);
    let _ = std::fs::remove_dir_all(dir);
}

// ------------------------------------------------------------------ Was ist neu

fn entry(version: &str, text: &str) -> versekit_core::changelog::Entry {
    versekit_core::changelog::Entry {
        version: version.into(),
        date: "2026-10-19".into(),
        text: text.into(),
        built_in: true,
    }
}

const TEXT_ONE: &str = "> The lead of one\n### Added\n- **Bold** new thing with `code`\n### Fixed\n- one bug fixed\n### Changed\n- one thing better";
const TEXT_TWO: &str = "### Added\n- an old thing\n### Fixed\n- an old bug";
const TEXT_ONLY_NEW: &str = "### Added\n- only new here";

fn news_window(name: &str, entries: Vec<versekit_core::changelog::Entry>) -> (Bench, PathBuf) {
    let (mut bench, dir) = offline_window(name, Vec::new());
    bench.page.news.set_entries(entries);
    bench.page.go_to("hf_wasistneu");
    (bench, dir)
}

/// The button "Was ist neu" on the page Update & Über opens the gallery, although the gallery has no row in the
/// menu.
#[test]
fn the_news_button_of_the_about_page_opens_the_gallery() {
    let _language = crate::language_lock();
    let (mut bench, dir) = offline_window("news-knopf", Vec::new());
    bench.page.news.set_entries(vec![entry("v4.2", TEXT_ONE)]);
    bench.page.go_to("hf_ueber");
    let texts = bench.settle();
    assert!(shows(&texts, &t("s_up_sofort")), "the about page is open");
    bench.click(&t("hf_wasistneu"));
    let texts = bench.settle();
    assert_eq!(bench.page.page, "hf_wasistneu", "the gallery is the page now");
    assert!(shows(&texts, &t("s_wn_lead")), "the gallery shows its lead");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn only_the_newest_version_is_open_and_the_head_opens_and_closes_one() {
    let _language = crate::language_lock();
    let (mut bench, dir) =
        news_window("news-offen", vec![entry("v4.2", TEXT_ONE), entry("v4.1", TEXT_TWO), entry("v4.0", TEXT_ONLY_NEW)]);
    let texts = bench.settle();
    assert!(shows(&texts, &t("s_wn_lead")), "the page has its lead");
    for key in ["s_wn_f_alle", "s_wn_f_neu", "s_wn_f_bess", "s_wn_f_fix"] {
        assert!(shows(&texts, &t(key)), "the filter {key}");
    }
    assert!(shows(&texts, "The lead of one"), "the newest version is open and tells what it was about");
    assert!(shows(&texts, "Bold new thing with code"), "the signs of Markdown are gone");
    assert!(!shows(&texts, "an old thing") && !shows(&texts, "only new here"), "the others are closed");
    assert!(shows(&texts, tf("s_wn_aenderungen", &[("0", Arg::from(3_i64))]).trim()), "it counts its changes");
    // A click on the head of the second one opens it, another closes it.
    bench.click("v4.1");
    assert!(shows(&bench.settle(), "an old thing"));
    bench.click("v4.1");
    assert!(!shows(&bench.settle(), "an old thing"));
    // And the newest can be closed by hand.
    bench.click("v4.2");
    assert!(!shows(&bench.settle(), "one bug fixed"), "its points are gone, the first sentence of the lead stays");
    assert!(shows(&bench.settle(), "The lead of one"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_closed_version_shows_its_date_and_the_first_sentence_of_its_lead() {
    let _language = crate::language_lock();
    let two = "> What two was about. And more of it.\n### Added\n- **Named**: a first sentence. And the rest of it.";
    let (mut bench, dir) = news_window("news-datum", vec![entry("v4.2", TEXT_ONE), entry("v4.1", two)]);
    let texts = bench.settle();
    assert!(shows(&texts, "19.10.2026"), "the date in the head: {texts:?}");
    assert!(shows(&texts, "What two was about.") && !shows(&texts, "And more of it"), "{texts:?}");
    assert_eq!(bench.named("v4.1").len(), 1, "a screen reader hears the version only");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_point_shows_its_name_and_first_sentence_and_the_rest_after_a_click() {
    let _language = crate::language_lock();
    let two = "### Added\n- **Named**: a first sentence. And the rest of it.\n- **Short**: one sentence only.";
    let (mut bench, dir) = news_window("news-punkt", vec![entry("v4.1", two)]);
    let texts = bench.settle();
    assert!(shows(&texts, "Named") && shows(&texts, "a first sentence."), "{texts:?}");
    assert!(!shows(&texts, "And the rest of it"), "folded: {texts:?}");
    let card = format!("{}: Named", t("s_wn_f_neu"));
    assert_eq!(bench.named(&card).len(), 1, "a control for a screen reader");
    bench.click("Named");
    assert!(shows(&bench.settle(), "And the rest of it"));
    bench.click("Named");
    assert!(!shows(&bench.settle(), "And the rest of it"));
    // The keyboard opens it too: Tab goes to the card and Enter works like a click.
    let key = |key, pressed| egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let reached = (0..300).any(|_| {
        bench.frame(vec![key(egui::Key::Tab, true), key(egui::Key::Tab, false)]);
        bench.focused_name().as_deref() == Some(card.as_str())
    });
    assert!(reached, "Tab reaches the card");
    bench.frame(vec![key(egui::Key::Enter, true), key(egui::Key::Enter, false)]);
    assert!(shows(&bench.settle(), "And the rest of it"), "Enter opens the focused card");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_newest_version_without_changes_does_not_leave_the_whole_page_closed() {
    let _language = crate::language_lock();
    let (mut bench, dir) = news_window("news-leer-erste", vec![entry("v4.3", "no list here"), entry("v4.2", TEXT_TWO)]);
    let texts = bench.settle();
    assert!(!shows(&texts, "v4.3"), "a version without a change is not listed");
    assert!(shows(&texts, "an old thing"), "the first one that is listed is open");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_filter_opens_every_version_shows_only_its_kind_and_drops_the_versions_without_any() {
    let _language = crate::language_lock();
    let (mut bench, dir) = news_window(
        "news-filter",
        vec![entry("v4.2", TEXT_ONE), entry("v4.1", TEXT_TWO), entry("v4.0", TEXT_ONLY_NEW)],
    );
    bench.click(&t("s_wn_f_fix"));
    let texts = bench.settle();
    assert!(shows(&texts, "one bug fixed") && shows(&texts, "an old bug"), "all versions are open for the filter");
    assert!(!shows(&texts, "new thing") && !shows(&texts, "only new here") && !shows(&texts, "one thing better"));
    assert!(!shows(&texts, "v4.0"), "a version without a fix is not listed");
    assert!(shows(&texts, &t("s_wn_aenderung_eins")), "the count is the filtered one");
    bench.click(&t("s_wn_f_alle"));
    let texts = bench.settle();
    assert!(shows(&texts, "v4.0") && !shows(&texts, "an old bug"), "everything again, only the newest open");
    // No version has a change of the kind: the page says so.
    let (mut empty, dir2) = news_window("news-leer", vec![entry("v4.0", TEXT_ONLY_NEW)]);
    empty.click(&t("s_wn_f_fix"));
    let texts = empty.settle();
    assert!(shows(&texts, &t("s_wn_nichts")) && !shows(&texts, "v4.0"));
    for dir in [dir, dir2] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn at_most_twenty_five_versions_are_listed() {
    let _language = crate::language_lock();
    let many: Vec<_> = (0..40).map(|n| entry(&format!("v3.{}", 100 - n), TEXT_TWO)).collect();
    let (mut long, dir2) = news_window("news-viele", many);
    long.settle();
    assert_eq!(long.page.news.listed(), 25, "exactly the most the page lists, not forty");
    assert_eq!(versekit_core::changelog::MOST_ENTRIES, 25);
    let _ = std::fs::remove_dir_all(dir2);
}

/// The page with made-up changes of every kind, one of them open, in both languages: kept where
/// `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_news_page_in_pictures() {
    use crate::test_picture::{frame, keep};
    use versekit_core::language::{Choice, set_thread_language};
    let _language = crate::language_lock();
    for (lang, word) in [(Choice::De, "de"), (Choice::En, "en")] {
        let mut real = versekit_core::changelog::history(
            if word == "de" { versekit_core::language::Lang::De } else { versekit_core::language::Lang::En },
            &[],
        );
        real.truncate(3);
        let (mut bench, dir) = news_window(&format!("news-bild-{word}"), real);
        set_thread_language(lang);
        for (size, name) in [(egui::vec2(1280.0, 1400.0), "breit"), (egui::vec2(880.0, 900.0), "schmal")] {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let scheme = versekit_core::theme::current();
            let image = frame(&ctx, scheme, size, 1.0, |ui| {
                bench.page.show(ui);
            });
            if let Some(path) = keep(&image, &format!("wasistneu-{word}-{name}.png")) {
                eprintln!("picture: {}", path.display());
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }
    set_thread_language(Choice::De);
}

#[test]
fn a_long_line_breaks_inside_the_window_and_loses_no_word() {
    let _language = crate::language_lock();
    let words: Vec<String> = (0..60).map(|n| format!("word{n}")).collect();
    let line = format!("### Added\n- {}", words.join(" "));
    let (mut page, dir) = real_page("news-umbruch", "", &[]);
    write_cache(&dir, Vec::new());
    page.news.set_entries(vec![entry("v4.2", &line)]);
    page.go_to("hf_wasistneu");
    for width in [1500.0, 700.0] {
        let texts = draw(&mut page, width, 900.0).1;
        let shown: String =
            texts.iter().filter(|(t, _)| t.contains("word")).map(|(t, _)| t.clone()).collect::<Vec<_>>().join(" ");
        for word in &words {
            assert!(shown.contains(word.as_str()), "{word} is lost at {width}");
        }
    }
    // The words are in the drawn texts even when a line is cut short on the screen, so the height tells: sixty
    // words in a narrow window take many lines, and the card grows with them.
    let cards = super::docking::tests::draw_cards(&mut page, 700.0, 900.0);
    let tallest = cards.iter().map(|card| card.height()).fold(0.0_f32, f32::max);
    assert!(tallest > 120.0, "the long line wraps over several rows: card {tallest} high");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn on_real_data_the_page_reads_the_built_in_log_in_the_language_of_the_window() {
    let _language = crate::language_lock();
    let (mut bench, dir) = offline_window("news-echt", Vec::new());
    bench.page.go_to("hf_wasistneu");
    let german = bench.settle();
    assert!(shows(&german, &t("s_wn_lead")));
    // The version of the workspace itself (`v5.2.0`), not its series, is listed; the version of the test build stands
    // for a release the log does not hold yet.
    let series = format!("v{}", env!("CARGO_PKG_VERSION"));
    assert!(shows(&german, &series), "the version of the program is listed: {series}");
    versekit_core::language::set_thread_language(versekit_core::language::Choice::En);
    let english = bench.settle();
    assert!(shows(&english, &t("s_wn_lead")) && shows(&english, &series));
    let first = |lang| {
        let entries = versekit_core::changelog::listed(lang, &[]);
        let points = versekit_core::changelog::points_by_kind(&entries[0].text);
        versekit_core::changelog::clean_row(&points[0].1)
    };
    let (de, en) = (first(versekit_core::language::Lang::De), first(versekit_core::language::Lang::En));
    assert_ne!(de, en, "the two logs differ");
    // The card draws the name and the sentence as two texts, so only the name (up to the colon) is looked for.
    let start = |texts: &[(String, Pos2)], line: &str| {
        let name = line.split(':').next().unwrap_or(line);
        shows(texts, &name.chars().take(25).collect::<String>())
    };
    assert!(start(&english, &en) && !start(&english, &de), "the English log is shown in English");
    versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_overview_says_how_the_update_stands_and_leads_to_the_update_page() {
    let _language = crate::language_lock();
    let button = t("s_fg_update_knopf");
    let offered = tf("s_fg_update_neu", &[("0", Arg::from("5.0.1")), ("1", Arg::from("5.0.0"))]);

    // No list of versions read yet: no row and no button.
    let (mut bench, dir) = offline_window("uebersicht-update", Vec::new());
    bench.page.open_overview();
    bench.time = Some(1.0);
    let texts = bench.settle();
    assert!(!shows(&texts, &offered) && !shows(&texts, &button), "no row without a list: {texts:?}");

    // The newest version is the running one: still no row and no button.
    write_cache(&dir, vec![release("v5.0.0", false)]);
    bench.time = Some(62.0);
    let texts = bench.settle();
    assert!(!shows(&texts, &offered) && !shows(&texts, &button), "no row when up to date: {texts:?}");

    // A newer one is on offer: it is named with the running one.
    write_cache(&dir, vec![release("v5.0.1", false), release("v5.0.0", false)]);
    bench.time = Some(124.0);
    let texts = bench.settle();
    assert!(shows(&texts, &offered) && shows(&texts, &button), "{texts:?}");

    // The button leads to the page that fetches it.
    bench.click(&t("s_fg_update_knopf"));
    assert_eq!(bench.page.page_key(), "hf_ueber");
    let _ = std::fs::remove_dir_all(dir);
}

/// A net that answers the list of releases and writes down every address it was asked for.
struct Recording {
    list: Vec<u8>,
    asked: Mutex<Vec<String>>,
}

impl Recording {
    fn new(list: &str) -> Arc<Recording> {
        Arc::new(Recording { list: list.as_bytes().to_vec(), asked: Mutex::default() })
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Net for Recording {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        self.asked.lock().unwrap().push(url.to_string());
        if url == updater::API { Ok(self.list.clone()) } else { Err(FetchError::Missing) }
    }

    fn head(&self, url: &str) -> Result<versekit_core::net::Headers, FetchError> {
        self.asked.lock().unwrap().push(url.to_string());
        Err(FetchError::Missing)
    }
}

/// The window of a copy of the data reads the list of releases and shows the newer version, but no way leads to a
/// download or an installation: the click in the head, the fetch of the page, the question. Only the list is asked
/// of the net, the net for the files is never asked, the start is never called, the program file stays as it is.
#[test]
fn a_window_that_only_reads_shows_the_list_and_reaches_no_download_or_install() {
    let _language = crate::language_lock();
    let list = format!(
        r#"[{{"tag_name":"v5.9.0","published_at":"2026-12-01T09:00:00Z","prerelease":false,"assets":[
            {{"name":"{IMAGE}","browser_download_url":"{BASE}/v5.9.0/{IMAGE}"}},
            {{"name":"{sums}","browser_download_url":"{BASE}/v5.9.0/{sums}"}}]}}]"#,
        sums = updater::CHECKSUM_FILE
    );
    let (net, files) = (Recording::new(&list), Recording::new(""));
    let started = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (mut page, dir) = real_page("nur-lesen", "", &[(versekit_core::envvars::ENV_NO_NET, "0")]);
    let (mut env, image) = env_in(&dir, net.clone(), false);
    env.download_net = files.clone();
    let counter = started.clone();
    env.start = Arc::new(move |_| {
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(Box::new(Lives) as Box<dyn Started>)
    });
    page.use_reading_updates(env);
    let mut bench = Bench::new(page);
    bench.page.go_to("hf_ueber");
    bench.time = Some(1.0);
    // The list is read and the newer version is known.
    pump(&mut bench, |bench, _| bench.page.updates.newer().is_some());
    assert_eq!(bench.page.updates.newer(), Some("5.9.0"), "the real list shows in the copy");
    // Every way: the button in the head, the fetch of the page, the question and its dialog.
    bench.page.ask_update(1.0);
    assert!(!bench.page.updates.asking(), "no question is asked");
    let paths = Paths::new(bench.page.store.as_ref().expect("real data").paths.host.clone());
    let fetch = versekit_core::update_flow::Fetch { with_prerelease: true, beta: false, without_backup: false };
    assert!(bench.page.updates.start(&paths, fetch).is_err(), "the fetch says why it does not start");
    // Time for anything that would have started in a thread of its own.
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(100));
        bench.settle();
    }
    assert!(!bench.page.updates.is_busy(), "nothing runs");
    assert_eq!(started.load(std::sync::atomic::Ordering::SeqCst), 0, "no program was started");
    assert!(files.asked().is_empty(), "no file was asked for: {:?}", files.asked());
    assert!(net.asked().iter().all(|url| url == updater::API), "only the list is asked: {:?}", net.asked());
    assert_eq!(std::fs::read(&image).unwrap(), b"alt", "the program file stays as it is");
    let _ = std::fs::remove_dir_all(dir);
}
