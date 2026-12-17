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

use std::fs;

use super::*;
use crate::net::{Fake, FetchError};
use crate::paths::Host;
use crate::testdir::Dir;

const BASE: &str = "https://github.com/Xharig/VerseKit/releases/download/v5.0.1";
const IMAGE: &str = "VerseKit-x86_64.AppImage";

fn sha(bytes: &[u8]) -> String {
    let dir = Dir::new("flow-summe");
    let file = dir.path().join("x");
    fs::write(&file, bytes).unwrap();
    updater::checksum_of(&file).unwrap()
}

fn api(published: &str, assets: &str) -> String {
    format!(r#"[{{"tag_name":"v5.0.1","published_at":"{published}","prerelease":false,"assets":[{assets}]}}]"#)
}

fn image_asset() -> String {
    format!(
        r#"{{"name":"{IMAGE}","browser_download_url":"{BASE}/{IMAGE}"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{BASE}/SHA256SUMS.txt"}}"#
    )
}

/// GitHub with the release 5.0.1: its AppImage and the checksums.
fn github(content: &[u8]) -> Fake {
    Fake::default()
        .with(updater::API, api("2026-11-20T09:00:00Z", &image_asset()).into_bytes())
        .with(&format!("{BASE}/SHA256SUMS.txt"), format!("{}  {IMAGE}\n", sha(content)).into_bytes())
        .with(&format!("{BASE}/{IMAGE}"), content.to_vec())
}

fn host_in(dir: &Path) -> Host {
    let text = dir.join("daten").to_string_lossy().into_owned();
    fs::create_dir_all(&text).unwrap();
    Host::new(crate::pypath::Flavor::native(), &[(crate::envvars::ENV_HOME, &text)], &text)
}

struct Ends(u32);

impl Started for Ends {
    fn ended(&mut self) -> Option<i32> {
        if self.0 == 0 {
            return Some(127);
        }
        self.0 -= 1;
        None
    }
}

/// A net that hands the file out in pieces, as a real download does.
struct Pieces(Fake);

impl Net for Pieces {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        self.0.get(url)
    }

    fn head(&self, url: &str) -> Result<crate::net::Headers, FetchError> {
        self.0.head(url)
    }

    fn download(
        &self,
        url: &str,
        out: &mut dyn io::Write,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<u64, FetchError> {
        let body = self.0.get(url)?;
        let total = body.len() as u64;
        let mut written = 0;
        for piece in body.chunks(body.len().div_ceil(8)) {
            out.write_all(piece).map_err(|e| FetchError::Failed(e.to_string()))?;
            written += piece.len() as u64;
            // Twice the same value and then a smaller one: the display must not see either.
            progress(written, Some(total));
            progress(written, Some(total));
        }
        Ok(total)
    }
}

struct Case {
    dir: Dir,
    paths: Paths,
    appimage: PathBuf,
    text: String,
}

fn case(name: &str) -> Case {
    let dir = Dir::new(name);
    let paths = Paths::new(host_in(dir.path()));
    let appimage = dir.path().join(IMAGE);
    fs::write(&appimage, b"alt").unwrap();
    let text = appimage.to_string_lossy().into_owned();
    Case { dir, paths, appimage, text }
}

fn release_of(net: &dyn Net, paths: &Paths) -> Release {
    updater::check(net, paths, "5.0.0", true, auto_update::parse_moment("2026-11-20T10:00:00Z").unwrap())
        .offer
        .expect("a release on offer")
}

fn job<'a>(
    c: &'a Case,
    net: &'a dyn Net,
    start: &'a dyn Fn(&Path) -> io::Result<Box<dyn Started>>,
    game: &'a dyn Fn() -> bool,
) -> Job<'a> {
    Job {
        paths: &c.paths,
        // Answers nothing: only the tests of the build provenance give it a GitHub of its own.
        net: Arc::new(Fake::default()),
        download_net: net,
        own_version: "5.0.0",
        appimage: Some(&c.text),
        program: &c.appimage,
        temp: c.dir.path(),
        now: auto_update::parse_moment("2026-11-20T10:00:00Z").unwrap(),
        automatic: false,
        show_window: false,
        at_exit: false,
        game_running: game,
        start,
        alive_wait: Duration::from_millis(300),
        without_backup: false,
    }
}

fn lives(_: &Path) -> io::Result<Box<dyn Started>> {
    Ok(Box::new(Ends(u32::MAX)))
}

fn never(_: &Path) -> io::Result<Box<dyn Started>> {
    panic!("nothing is started")
}

fn no_game() -> bool {
    false
}

fn run_quiet(job: &Job<'_>, release: &Release) -> (Done, Vec<Event>) {
    let mut events = Vec::new();
    let done = run(job, release, &mut |e| events.push(e));
    (done, events)
}

fn lock_free(c: &Case) -> bool {
    !update_run::lock_held(&c.paths, updater::now())
}

/// ⚠ At the end of the program an AppImage is left as it is: its new version would have to be started to know that
/// it lives, and the program would come up again right after the player ended it. Nothing is fetched, no lock taken.
#[test]
fn at_the_end_of_the_program_an_appimage_is_neither_fetched_nor_exchanged() {
    let c = case("flow-ende-appimage");
    let net = github(b"neu");
    let release = release_of(&net, &c.paths);
    let asked = net.asked().len();
    let ended = Job { at_exit: true, automatic: true, ..job(&c, &net, &never, &no_game) };
    assert_eq!(run_quiet(&ended, &release), (Done::Stopped(None), Vec::new()));
    assert_eq!(net.asked().len(), asked, "nothing fetched");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt", "the old file stays");
    assert!(lock_free(&c));
    // The same job while the program runs exchanges it.
    let running = Job { automatic: true, ..job(&c, &net, &lives, &no_game) };
    assert_eq!(run_quiet(&running, &release).0, Done::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"neu");
}

/// Under Windows a download at the end of the program that fails keeps no pause: the next start fetches at once.
/// The same download while the program runs keeps it.
#[cfg(windows)]
#[test]
fn under_windows_a_failed_download_at_the_end_keeps_no_pause() {
    let c = case("flow-ende-pause");
    let installer = "VerseKit-Setup.exe";
    let assets = format!(
        r#"{{"name":"{installer}","browser_download_url":"{BASE}/{installer}"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{BASE}/SHA256SUMS.txt"}}"#
    );
    // The installer itself does not come.
    let net = Fake::default()
        .with(updater::API, api("2026-11-20T09:00:00Z", &assets).into_bytes())
        .with(&format!("{BASE}/SHA256SUMS.txt"), format!("{}  {installer}\n", sha(b"neu")).into_bytes());
    let release = release_of(&net, &c.paths);
    let program = c.dir.path().join("VerseKit.exe");
    let mut ended = Job { automatic: true, at_exit: true, ..job(&c, &net, &never, &no_game) };
    ended.appimage = None;
    ended.program = &program;
    assert!(matches!(run_quiet(&ended, &release).0, Done::Stopped(Some(_))));
    assert_eq!(update_run::download_pause_left(&c.paths, "v5.0.1", ended.now + 1.0), None, "no pause at the end");
    assert!(lock_free(&c));
    let running = Job { at_exit: false, ..ended };
    let begun = std::time::Instant::now();
    assert!(matches!(run_quiet(&running, &release).0, Done::Stopped(Some(_))));
    // The pause counts from the moment the download failed: the time of the round plus what the run took, which on a
    // loaded computer is more than a second. Asked right after the run.
    let after = running.now + begun.elapsed().as_secs_f64() + 1.0;
    assert!(update_run::download_pause_left(&c.paths, "v5.0.1", after).is_some(), "a pause while it runs");
}

#[cfg(windows)]
#[test]
fn under_windows_no_update_starts_while_a_backup_is_at_work() {
    let c = case("flow-sicherung");
    let installer = "VerseKit-Setup.exe";
    let assets = format!(
        r#"{{"name":"{installer}","browser_download_url":"{BASE}/{installer}"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{BASE}/SHA256SUMS.txt"}}"#
    );
    let net = Fake::default()
        .with(updater::API, api("2026-11-20T09:00:00Z", &assets).into_bytes())
        .with(&format!("{BASE}/SHA256SUMS.txt"), format!("{}  {installer}\n", sha(b"neu")).into_bytes())
        .with(&format!("{BASE}/{installer}"), b"neu".to_vec());
    let release = release_of(&net, &c.paths);
    let program = c.dir.path().join("VerseKit.exe");
    let mut windows_job = job(&c, &net, &never, &no_game);
    windows_job.appimage = None;
    windows_job.program = &program;
    let asked = net.asked().len();
    let mark = crate::backup::RunningMark::begin(&c.paths, updater::now());
    // A click is told, nothing is fetched, the lock stays free.
    let (done, _) = run_quiet(&windows_job, &release);
    assert_eq!(done, Done::Stopped(Some(t("up_sicherung_laeuft"))));
    // The automatic update looks again in a moment.
    windows_job.automatic = true;
    assert_eq!(run_quiet(&windows_job, &release).0, Done::Postponed);
    assert_eq!(net.asked().len(), asked, "nothing fetched while the backup works");
    assert!(lock_free(&c));
    drop(mark);
}

#[test]
fn the_percentage_rises_without_repeating_and_ends_at_a_hundred() {
    let c = case("flow-prozent");
    let net = Pieces(github(b"a file of some length that comes in pieces"));
    let release = release_of(&net, &c.paths);
    let (done, events) = run_quiet(&job(&c, &net, &lives, &no_game), &release);
    assert_eq!(done, Done::Quit);
    let percents: Vec<u8> =
        events.iter().filter_map(|e| if let Event::Progress(p) = e { Some(*p) } else { None }).collect();
    assert!(percents.len() > 3, "{percents:?}");
    assert!(percents.windows(2).all(|w| w[0] < w[1]), "rising, no value twice: {percents:?}");
    assert_eq!(percents.last(), Some(&100));
    // After the download the backup is announced, with a count that is full once the installing is done.
    let counts: Vec<_> = events.iter().filter_map(|e| if let Event::Backup(c) = e { Some(c) } else { None }).collect();
    assert_eq!(counts.len(), 1, "{events:?}");
    let (done, total) = counts[0].files.get();
    assert!(counts[0].over() && total > 0 && done == total, "{done} of {total}");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"a file of some length that comes in pieces");
}

#[test]
fn a_display_that_fails_does_not_end_the_download() {
    let c = case("flow-anzeige");
    let net = Pieces(github(b"a file of some length that comes in pieces"));
    let release = release_of(&net, &c.paths);
    let mut asked = 0;
    let done = run(&job(&c, &net, &lives, &no_game), &release, &mut |event| {
        if matches!(event, Event::Progress(_)) {
            asked += 1;
            panic!("the display broke");
        }
    });
    assert_eq!(done, Done::Quit, "installed all the same");
    assert_eq!(asked, 1, "not asked a second time");
}

#[test]
fn the_lock_is_taken_before_the_download_and_a_second_run_waits() {
    let c = case("flow-sperre");
    let net = github(b"neu");
    let release = release_of(&net, &c.paths);
    let now = auto_update::parse_moment("2026-11-20T10:00:00Z").unwrap();
    assert!(update_run::take_lock(&c.paths, std::process::id(), now), "somebody else is updating");
    let asked = net.asked().len();
    let (done, _) = run_quiet(&job(&c, &net, &never, &no_game), &release);
    assert_eq!(done, Done::Stopped(Some(t("up_laeuft_schon"))));
    assert_eq!(net.asked().len(), asked, "nothing fetched");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
}

#[test]
fn the_lock_is_free_again_after_every_way_out_but_the_hand_over() {
    // Installed.
    let c = case("flow-frei-ok");
    let net = github(b"neu");
    let release = release_of(&net, &c.paths);
    assert_eq!(run_quiet(&job(&c, &net, &lives, &no_game), &release).0, Done::Quit);
    assert!(lock_free(&c), "after the exchange");
    // A file that is not what the checksum says.
    let c = case("flow-frei-falsch");
    let mut bad = github(b"neu");
    for (url, body) in &mut bad.bodies {
        if url.ends_with(".AppImage") {
            *body = b"untergeschoben".to_vec();
        }
    }
    let release = release_of(&bad, &c.paths);
    let (done, _) = run_quiet(&job(&c, &bad, &never, &no_game), &release);
    assert!(matches!(done, Done::Stopped(Some(_))));
    assert!(lock_free(&c), "after a wrong checksum");
    // The game started while the file came in (automatic update only).
    let c = case("flow-frei-spiel");
    let net = github(b"neu");
    let release = release_of(&net, &c.paths);
    let mut automatic = job(&c, &net, &never, &|| true);
    automatic.automatic = true;
    assert_eq!(run_quiet(&automatic, &release).0, Done::GameStarted);
    assert!(lock_free(&c), "after the game started");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt", "nothing exchanged");
    // A click installs even with the game running (the question said so).
    let c = case("flow-klick-im-spiel");
    let release = release_of(&net, &c.paths);
    assert_eq!(run_quiet(&job(&c, &net, &lives, &|| true), &release).0, Done::Quit);
}

#[test]
fn a_build_of_the_source_says_git_pull_and_a_release_without_files_is_still_being_built() {
    let c = case("flow-quellcode");
    let net = github(b"neu");
    let release = release_of(&net, &c.paths);
    let mut source = job(&c, &net, &never, &no_game);
    source.own_version = "5.0.0-dev";
    source.appimage = None;
    let asked = net.asked().len();
    assert_eq!(run_quiet(&source, &release).0, Done::Stopped(Some(t("update_quellcode"))));
    assert_eq!(net.asked().len(), asked, "nothing fetched");
    assert!(lock_free(&c));
    // No file at all: still being built. Files, but none that fits: by hand.
    let none = Release { assets: Vec::new(), ..release.clone() };
    assert_eq!(run_quiet(&job(&c, &net, &never, &no_game), &none).0, Done::Stopped(Some(t("s_ub_wird_gebaut"))));
    let other = Release {
        assets: vec![updater::Asset { name: "notes.txt".into(), url: format!("{BASE}/notes.txt"), size: None }],
        ..release
    };
    assert_eq!(run_quiet(&job(&c, &net, &never, &no_game), &other).0, Done::Stopped(Some(t("selbst_holen"))));
    assert_ne!(t("s_ub_wird_gebaut"), t("selbst_holen"));
}

#[test]
fn each_checksum_problem_has_its_own_sentence_and_no_fragment_stays() {
    let mut sentences = Vec::new();
    for (name, key) in [
        ("flow-summe-fehlt", "up_keine_summen"),
        ("flow-summe-netz", "up_summen_netz"),
        ("flow-summe-fremd", "up_summen_fremd"),
        ("flow-summe-falsch", "up_summe_falsch"),
    ] {
        let c = case(name);
        let good = github(b"neu");
        let release = release_of(&good, &c.paths);
        let mut net = github(b"neu");
        let mut changed = release.clone();
        match key {
            "up_keine_summen" => changed.assets.retain(|a| a.name != updater::CHECKSUM_FILE),
            "up_summen_netz" => net.bodies.retain(|(url, _)| !url.ends_with("SHA256SUMS.txt")),
            "up_summen_fremd" => {
                for asset in &mut changed.assets {
                    if asset.name == updater::CHECKSUM_FILE {
                        asset.url = "https://example.org/SHA256SUMS.txt".into();
                    }
                }
            }
            _ => {
                for (url, body) in &mut net.bodies {
                    if url.ends_with(".AppImage") {
                        *body = b"untergeschoben".to_vec();
                    }
                }
            }
        }
        let (done, _) = run_quiet(&job(&c, &net, &never, &no_game), &changed);
        let Done::Stopped(Some(text)) = done else { panic!("{key}: {done:?}") };
        assert!(text.contains(&t(key)), "{key}: {text}");
        assert!(text.starts_with(&tf("update_fehler", &[("0", Arg::from(String::new()))])), "wrapped: {text}");
        assert_eq!(fs::read(&c.appimage).unwrap(), b"alt", "{key}: the old file stays");
        assert!(!c.dir.path().join(format!(".{IMAGE}.neu")).exists(), "{key}: no fragment");
        assert!(lock_free(&c), "{key}");
        sentences.push(text);
    }
    sentences.sort();
    sentences.dedup();
    assert_eq!(sentences.len(), 4, "four different sentences");
}

/// GitHub that answers the addresses ending in `broken` with a gateway error, as on a day GitHub is disturbed.
struct Gateway {
    inner: Fake,
    broken: &'static str,
}

impl Net for Gateway {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        if url.ends_with(self.broken) {
            let _ = self.inner.get(url);
            return Err(FetchError::Failed("HTTP 504".into()));
        }
        self.inner.get(url)
    }

    fn head(&self, url: &str) -> Result<crate::net::Headers, FetchError> {
        self.inner.head(url)
    }
}

/// A net that takes `wait` for every answer.
struct Slow<N> {
    inner: N,
    wait: Duration,
}

impl<N: Net> Net for Slow<N> {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        std::thread::sleep(self.wait);
        self.inner.get(url)
    }

    fn head(&self, url: &str) -> Result<crate::net::Headers, FetchError> {
        self.inner.head(url)
    }
}

#[test]
fn a_gateway_error_of_github_says_github_is_disturbed_and_not_offline() {
    use crate::language::{Choice, set_thread_language};
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        for broken in ["SHA256SUMS.txt", ".AppImage"] {
            let c = case("flow-504");
            let net = Gateway { inner: github(b"neu"), broken };
            let release = release_of(&net, &c.paths);
            let (done, _) = run_quiet(&job(&c, &net, &never, &no_game), &release);
            let Done::Stopped(Some(text)) = done else { panic!("{broken}: {done:?}") };
            assert!(text.contains(&tf("up_github_gestoert", &[("0", Arg::Int(504))])), "{choice:?} {broken}: {text}");
            assert!(!text.contains(&t("up_summen_netz")), "{choice:?} {broken}: not offline: {text}");
            assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
            assert!(lock_free(&c));
        }
    }
    set_thread_language(Choice::De);
    // Without the net it stays „offline“.
    let c = case("flow-504-netz");
    let mut net = github(b"neu");
    let release = release_of(&net, &c.paths);
    net.bodies.retain(|(url, _)| !url.ends_with("SHA256SUMS.txt"));
    let (done, _) = run_quiet(&job(&c, &net, &never, &no_game), &release);
    assert_eq!(done, Done::Stopped(Some(tf("update_fehler", &[("0", Arg::from(t("up_summen_netz")))]))));
}

#[test]
fn a_failed_download_starts_a_pause_for_every_process_and_writes_the_update_log() {
    let c = case("flow-pause");
    let net = Gateway { inner: github(b"neu"), broken: "SHA256SUMS.txt" };
    let release = release_of(&net, &c.paths);
    let v = release.version.clone();
    // The pause left a minute after `at`; the run may take a moment of real time, so it is a range.
    let left = |at: f64| update_run::download_pause_left(&c.paths, &v, at + 60.0);
    let about = |left: Option<f64>, pause: f64| left.is_some_and(|l| l >= pause - 60.0 && l < pause - 55.0);
    let auto = Job { automatic: true, ..job(&c, &net, &never, &no_game) };
    assert_eq!(left(auto.now), None);
    run_quiet(&auto, &release);
    assert!(about(left(auto.now), update_run::PAUSE_FIRST), "{:?}", left(auto.now));
    // The line the report shows under „Letzter Update-Versuch“.
    let log = fs::read_to_string(c.paths.app_file(update_run::LOG_FILE)).unwrap();
    assert!(
        log.contains(
            "Download of v5.0.1 (automatic) failed - nothing installed: checksums: GitHub answered HTTP 504; \
             next automatic try in 10 min"
        ),
        "{log}"
    );
    // A click waits half a minute, in every process.
    let wait = update_run::manual_wait_left(&c.paths, auto.now + 10.0);
    assert!(
        wait.is_some_and(|w| (update_run::MANUAL_PAUSE - 10.0..update_run::MANUAL_PAUSE - 5.0).contains(&w)),
        "{wait:?}"
    );
    assert_eq!(update_run::manual_wait_left(&c.paths, auto.now + update_run::MANUAL_PAUSE + 5.0), None);
    let lines = crate::report_facts::update_lines(&c.paths, crate::language::Lang::De, c.dir.path());
    assert!(lines.iter().any(|line| line.contains("HTTP 504")), "{lines:?}");
    // A failed click is logged as one and does not double the pause.
    let hand = Job { now: auto.now + 120.0, ..job(&c, &net, &never, &no_game) };
    run_quiet(&hand, &release);
    let log = fs::read_to_string(c.paths.app_file(update_run::LOG_FILE)).unwrap();
    let last = log.lines().last().unwrap_or_default();
    assert!(last.contains("(by hand) failed") && last.ends_with("next automatic try in 10 min"), "{log}");
    assert!(about(left(hand.now), update_run::PAUSE_FIRST), "{:?}", left(hand.now));
    // A second automatic failure doubles the pause; a download that works ends it.
    let later = Job { automatic: true, now: auto.now + update_run::PAUSE_FIRST, ..job(&c, &net, &never, &no_game) };
    run_quiet(&later, &release);
    assert!(about(left(later.now), 2.0 * update_run::PAUSE_FIRST), "{:?}", left(later.now));
    let good = github(b"neu");
    assert_eq!(run_quiet(&job(&c, &good, &lives, &no_game), &release).0, Done::Quit);
    assert_eq!(left(later.now), None);
}

#[test]
fn failed_clicks_alone_name_no_next_automatic_try() {
    let c = case("flow-pause-klicks");
    let net = Gateway { inner: github(b"neu"), broken: "SHA256SUMS.txt" };
    let release = release_of(&net, &c.paths);
    run_quiet(&job(&c, &net, &never, &no_game), &release);
    let log = fs::read_to_string(c.paths.app_file(update_run::LOG_FILE)).unwrap();
    assert!(log.contains("(by hand) failed") && !log.contains("next automatic try"), "{log}");
    let j = job(&c, &net, &never, &no_game);
    assert_eq!(update_run::download_pause_left(&c.paths, &release.version, j.now + 60.0), None);
}

#[test]
fn the_pause_starts_when_the_download_failed_not_when_the_round_began() {
    let c = case("flow-pause-ende");
    let net =
        Slow { inner: Gateway { inner: github(b"neu"), broken: "SHA256SUMS.txt" }, wait: Duration::from_millis(1500) };
    let release = release_of(&net.inner, &c.paths);
    let auto = Job { automatic: true, ..job(&c, &net, &never, &no_game) };
    run_quiet(&auto, &release);
    // The download took at least 1.5 s: the pause counts from its end, so 30 s after the start of the round at least
    // 571.5 s are left. Counted from the start of the round, only 570 s would be left.
    let left = update_run::download_pause_left(&c.paths, &release.version, auto.now + 30.0).unwrap_or_default();
    assert!(left > update_run::PAUSE_FIRST - 29.0, "{left}");
}

#[test]
fn the_newest_version_is_not_fetched_again_when_it_runs() {
    let c = case("flow-schon-neueste");
    let net = Arc::new(github(b"neu"));
    let mut env = env_for(&c, net.clone(), Arc::new(never));
    env.own_version = "5.0.1".into();
    let paths = Paths::new(c.paths.host.clone());
    let fetch = Fetch { with_prerelease: true, ..Fetch::default() };
    let done = fetch_newest(&env, &paths, fetch, &mut |_| {}, &|_| {
        panic!("no version is chosen")
    });
    assert_eq!(done, Done::Stopped(Some(t("s_up_sofort_aktuell"))));
    assert!(net.asked().iter().all(|url| url == updater::API), "only the list is asked: {:?}", net.asked());
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
}

/// A program newer than every release (a test build, a release taken back) gets no older version by „get latest
/// version“: the way back are the buttons of the channels.
#[test]
fn an_older_version_is_not_fetched_as_the_newest() {
    let c = case("flow-neuer-als-alle");
    let net = Arc::new(github(b"neu"));
    let mut env = env_for(&c, net.clone(), Arc::new(never));
    env.own_version = "9.0.0".into();
    let paths = Paths::new(c.paths.host.clone());
    let fetch = Fetch { with_prerelease: true, ..Fetch::default() };
    let done = fetch_newest(&env, &paths, fetch, &mut |_| {}, &|_| {
        panic!("no version is chosen")
    });
    assert_eq!(done, Done::Stopped(Some(t("s_up_sofort_aktuell"))));
    assert!(net.asked().iter().all(|url| url == updater::API), "only the list is asked: {:?}", net.asked());
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
}

#[test]
fn the_same_version_is_found_whatever_case_space_and_v_it_is_written_with() {
    assert!(same_version("v5.1.0-RC2", "5.1.0-rc2"));
    assert!(same_version(" V5.1.0-rc2 ", "v5.1.0-Rc2"));
    assert!(!same_version("v5.1.0-rc2", "5.1.0-rc3"));
    assert!(!same_version("v5.1.0-rc2", "5.1.0"));
}

/// ⚠ The backup before the update could not be made: nothing is installed, the lock is free, the file stays as
/// it is, and the answer is the player's. An automatic update is not tried again at once.
#[test]
fn without_a_backup_nothing_is_installed_and_the_answer_is_the_players() {
    let c = case("flow-ohne-sicherung");
    let net = github(b"neu");
    let release = release_of(&net, &c.paths);
    // A file where the folder of the backups belongs.
    fs::write(c.paths.app_file(crate::backup::BEFORE_UPDATE_FOLDER), b"im Weg").unwrap();

    let j = job(&c, &net, &lives, &no_game);
    let (done, _) = run_quiet(&j, &release);
    assert!(matches!(done, Done::NoBackup(ref reason) if !reason.is_empty()), "{done:?}");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt", "nothing was exchanged");
    assert!(lock_free(&c));
    assert!(!update_run::failed_recently(&c.paths, &release.version, j.now + 60.0), "a click asks again at once");

    let automatic = Job { automatic: true, ..job(&c, &net, &lives, &no_game) };
    assert!(matches!(run_quiet(&automatic, &release).0, Done::NoBackup(_)));
    assert!(update_run::failed_recently(&c.paths, &release.version, j.now + 60.0), "no new try by itself");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");

    let agreed = Job { without_backup: true, ..job(&c, &net, &lives, &no_game) };
    assert_eq!(run_quiet(&agreed, &release).0, Done::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"neu", "the answer of the player lets it go on");
}

/// The same through the thread of a click: the window gets the question, and the answer starts it again.
#[test]
fn the_runner_hands_the_question_to_the_window_and_the_answer_goes_on() {
    let c = case("flow-runner-ohne-sicherung");
    let env = env_for(&c, Arc::new(github(b"neu")), Arc::new(lives));
    fs::write(c.paths.app_file(crate::backup::BEFORE_UPDATE_FOLDER), b"im Weg").unwrap();
    let runner = Runner::default();
    assert!(runner.take_no_backup().is_none());
    assert!(runner.start(&env, c.paths.host.clone(), false));
    assert_eq!(wait_until_idle(&runner), State::Idle);
    let asked = runner.take_no_backup().expect("the question for the player");
    assert_eq!((asked.version.as_str(), asked.with_prerelease), ("v5.0.1", false));
    assert!(!asked.reason.is_empty());
    assert!(runner.take_no_backup().is_none(), "asked once");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");

    assert!(runner.start_without_backup(&env, c.paths.host.clone(), false));
    assert_eq!(wait_until_idle(&runner), State::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"neu");
}

#[test]
fn a_new_appimage_that_dies_goes_back_and_is_remembered_as_failed() {
    let c = case("flow-zurueck");
    let net = github(b"kaputt");
    let release = release_of(&net, &c.paths);
    let dies = |_: &Path| -> io::Result<Box<dyn Started>> { Ok(Box::new(Ends(1))) };
    let j = job(&c, &net, &dies, &no_game);
    let (done, _) = run_quiet(&j, &release);
    assert_eq!(done, Done::Stopped(Some(t("up_zurueckgerollt"))));
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt", "the old version is back");
    assert!(update_run::failed_recently(&c.paths, &release.version, j.now + 60.0));
    assert!(lock_free(&c));
}

fn env_for(c: &Case, net: Arc<dyn Net>, start: Arc<StartFn>) -> Env {
    Env {
        net: net.clone(),
        download_net: net,
        own_version: "5.0.0".into(),
        appimage: Some(c.text.clone()),
        program: c.appimage.clone(),
        temp: c.dir.path().to_path_buf(),
        start,
        game_running: Arc::new(|| false),
        alive_wait: Duration::from_millis(300),
    }
}

/// Waits for the fetch on its thread to end, at most two minutes (a loaded computer is slow; the wait ends with it).
fn wait_until_idle(runner: &Runner) -> State {
    let end = std::time::Instant::now() + Duration::from_secs(120);
    while runner.is_busy() && std::time::Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
    }
    runner.state()
}

#[test]
fn the_runner_fetches_in_its_own_thread_and_asks_the_program_to_end() {
    let c = case("flow-runner");
    let env = env_for(&c, Arc::new(github(b"neu")), Arc::new(lives));
    let runner = Runner::default();
    assert_eq!(runner.state(), State::Idle);
    assert!(runner.start(&env, c.paths.host.clone(), false));
    assert_eq!(wait_until_idle(&runner), State::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"neu");
}

/// A net whose list of releases waits until the test lets it go.
struct Held {
    inner: Fake,
    gate: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl Net for Held {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        if url == updater::API {
            let _ = self.gate.lock().unwrap().recv_timeout(Duration::from_secs(20));
        }
        self.inner.get(url)
    }

    fn head(&self, url: &str) -> Result<crate::net::Headers, FetchError> {
        self.inner.head(url)
    }
}

#[test]
fn a_second_click_while_one_fetch_is_under_way_starts_nothing() {
    let c = case("flow-runner-zwei");
    let (open, gate) = std::sync::mpsc::channel();
    let net: Arc<dyn Net> = Arc::new(Held { inner: github(b"neu"), gate: Mutex::new(gate) });
    let env = env_for(&c, net, Arc::new(lives));
    let runner = Runner::default();
    assert!(runner.start(&env, c.paths.host.clone(), false));
    assert!(runner.is_busy());
    assert!(!runner.start(&env, c.paths.host.clone(), false), "one fetch at a time");
    assert!(runner.is_busy(), "the first goes on");
    open.send(()).unwrap();
    assert_eq!(wait_until_idle(&runner), State::Quit);
}

#[test]
fn the_runner_says_when_no_version_is_known_and_a_test_version_needs_its_channel() {
    let c = case("flow-runner-keine");
    let empty: Arc<dyn Net> = Arc::new(Fake::default().with(updater::API, b"[]".to_vec()));
    let env = env_for(&c, empty, Arc::new(lives));
    let runner = Runner::default();
    runner.start(&env, c.paths.host.clone(), true);
    assert_eq!(wait_until_idle(&runner), State::Idle);
    assert_eq!(runner.take_said(), [t("s_ub_keine_bekannt")]);
    assert!(runner.take_said().is_empty(), "said once");
    // The only release is a test version: the stable channel finds none, the test channel takes it.
    let c = case("flow-runner-vorab");
    let body = api("2026-11-20T09:00:00Z", &image_asset()).replace("\"prerelease\":false", "\"prerelease\":true");
    let net = github(b"neu");
    let net: Arc<dyn Net> = Arc::new(Fake {
        bodies: net
            .bodies
            .into_iter()
            .map(|(u, b)| if u == updater::API { (u, body.clone().into_bytes()) } else { (u, b) })
            .collect(),
        ..Fake::default()
    });
    let env = env_for(&c, net, Arc::new(lives));
    let runner = Runner::default();
    runner.start(&env, c.paths.host.clone(), false);
    assert_eq!(wait_until_idle(&runner), State::Idle);
    assert_eq!(runner.take_said(), [t("s_ub_keine_bekannt")]);
    runner.start(&env, c.paths.host.clone(), true);
    assert_eq!(wait_until_idle(&runner), State::Quit);
}

// ------------------------------------------------------------ build provenance

/// A real attestation of another project (cli/cli), as GitHub delivers it behind `bundle_url`.
const FOREIGN_BUNDLE: &[u8] = include_bytes!("../../tests/data/herkunft-buendel.json.sn");
const BUNDLE_URL: &str = "https://tmaproduction.blob.core.windows.net/attestations/1/2.json.sn?sig=x";
/// The real attestation of the release v5.3.0 of VerseKit (its `bundle`), which names [`ATTESTED_FILE`].
const OWN_BUNDLE: &str = include_str!("../../tests/data/herkunft-versekit-5.3.0.json");
/// `SHA256SUMS.txt` of the release v5.3.0, one of the files its attestation names.
const ATTESTED_FILE: &[u8] = b"78394fa596801e806d3210d7269fc8cab26e82fdba99ed694812a089cec5fa3f  VerseKit-Setup.exe\n\
88452b5a6d33a1a4a334541d7fc3aaf261428d1210051fc386e04f63da27f182  VerseKit-x86_64.AppImage\n";
/// The first release with attestations.
const NEW: &str = "v5.3.0";

/// Where the update asks GitHub for the attestations of a file with `content`.
fn provenance_url(content: &[u8]) -> String {
    provenance_url_of("v5.0.1", content)
}

fn provenance_url_of(tag: &str, content: &[u8]) -> String {
    provenance::Builder::release(tag).api_url(&sha(content))
}

/// [`github`] with the release `tag` in place of 5.0.1.
fn github_tag(tag: &str, content: &[u8]) -> Fake {
    let swap = |text: &str| text.replace("v5.0.1", tag);
    Fake {
        bodies: github(content)
            .bodies
            .into_iter()
            .map(|(url, body)| {
                let body = if url == updater::API { swap(&String::from_utf8_lossy(&body)).into_bytes() } else { body };
                (swap(&url), body)
            })
            .collect(),
        ..Fake::default()
    }
}

/// The answer of GitHub's API with the real attestation of v5.3.0.
fn own_attestation() -> Vec<u8> {
    format!(r#"{{"attestations":[{{"bundle":{OWN_BUNDLE},"bundle_url":null}}]}}"#).into_bytes()
}

/// The fetched file that waits for its installing: gone after a refusal.
fn fragment(c: &Case) -> PathBuf {
    c.dir.path().join(format!(".{IMAGE}.neu"))
}

/// [`run_quiet`] and what it wrote into the error log under `updates.provenance` (in this thread).
fn run_logged(job: &Job<'_>, release: &Release) -> (Done, Vec<String>) {
    let ((done, _), caught) = crate::errors::captured(|| run_quiet(job, release));
    let errors = caught.into_iter().filter(|c| c.label == "updates.provenance").map(|c| c.text).collect();
    (done, errors)
}

/// The update log of a case, as the report shows it under „Letzter Update-Versuch“.
fn report_lines(c: &Case) -> String {
    crate::report_facts::update_lines(&c.paths, crate::language::Lang::De, c.dir.path()).join("\n")
}

/// The job of `job` whose provenance question goes to `net` as well.
fn job_asking<'a>(
    c: &'a Case,
    net: &'a Arc<Fake>,
    start: &'a dyn Fn(&Path) -> io::Result<Box<dyn Started>>,
) -> Job<'a> {
    Job { net: Arc::clone(net) as Arc<dyn Net>, ..job(c, &**net, start, &no_game) }
}

// ⚠ Every test of this part has `provenance` in its name: the checks of the workflows pick them by it.

/// An old release (before the attestations) has none and installs as before.
#[test]
fn an_old_release_without_a_provenance_installs_and_says_so_in_the_report() {
    let c = case("flow-herkunft-ohne");
    let net = Arc::new(github(b"neu"));
    let release = release_of(&*net, &c.paths);
    assert_eq!(run_quiet(&job_asking(&c, &net, &lives), &release).0, Done::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"neu", "installed as before");
    let asked =
        net.asked().iter().filter(|u| u.starts_with(provenance::API_BASE) && u.contains("/attestations/")).count();
    assert_eq!(asked, 1, "one request to the API per update: {:?}", net.asked());
    assert!(net.asked().contains(&provenance_url(b"neu")));
    let lines = report_lines(&c);
    assert!(
        lines.contains("v5.0.1: Build provenance: GitHub has no attestation for this file - update continues"),
        "{lines}"
    );
}

#[test]
fn an_old_release_runs_on_when_github_cannot_tell_the_provenance() {
    let c = case("flow-herkunft-netz");
    let net = Arc::new(github(b"neu").with_rate_limit(&provenance_url(b"neu"), 900));
    let release = release_of(&*net, &c.paths);
    assert_eq!(run_quiet(&job_asking(&c, &net, &lives), &release).0, Done::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"neu");
    let lines = report_lines(&c);
    assert!(
        lines.contains("v5.0.1: Build provenance not checked, GitHub not reachable (rate limit")
            && lines.contains("- update continues"),
        "{lines}"
    );
}

/// ⚠ An attestation that is there and does not hold stops the update, of an old release as of a new one: the
/// running version stays, the fetched file goes, the player is told, the error log has it. An automatic update does
/// not fetch that version again for a day; a click may try again at once.
#[test]
fn a_provenance_of_someone_else_stops_the_update() {
    use crate::language::{Choice, set_thread_language};
    let list = format!(r#"{{"attestations":[{{"bundle_url":"{BUNDLE_URL}","bundle":null}}]}}"#);
    for tag in ["v5.0.1", NEW] {
        let c = case("flow-herkunft-fremd");
        let net = Arc::new(
            github_tag(tag, b"neu")
                .with(&provenance_url_of(tag, b"neu"), list.clone().into_bytes())
                .with(BUNDLE_URL, FOREIGN_BUNDLE.to_vec()),
        );
        let release = release_of(&*net, &c.paths);
        assert_eq!(release.version, tag);
        let click = job_asking(&c, &net, &never);
        let (done, errors) = run_logged(&click, &release);
        let said = tf("up_herkunft_falsch", &[("0", Arg::from(updater::shown_version(tag)))]);
        assert_eq!(done, Done::Refused(said), "{tag}");
        assert_eq!(fs::read(&c.appimage).unwrap(), b"alt", "{tag}: the running version stays");
        assert!(!fragment(&c).exists(), "{tag}: the fetched file is gone");
        assert!(lock_free(&c), "{tag}");
        assert!(!update_run::failed_recently(&c.paths, tag, click.now + 60.0), "{tag}: a click may try again");
        assert_eq!(errors.len(), 1, "{tag}: {errors:?}");
        assert!(errors[0].starts_with(&format!("{tag}: Build provenance NOT verified (")), "{errors:?}");
        assert!(errors[0].ends_with(" - nothing installed"), "{errors:?}");
        let lines = report_lines(&c);
        assert!(lines.contains("Build provenance NOT verified (") && lines.contains("- nothing installed"), "{lines}");
        assert!(!lines.contains("update continues"), "{lines}");
        // By itself: the same, and a day's rest for this version.
        let automatic = Job { automatic: true, ..job_asking(&c, &net, &never) };
        assert!(matches!(run_quiet(&automatic, &release).0, Done::Refused(_)), "{tag}");
        assert!(update_run::failed_recently(&c.paths, tag, automatic.now + 60.0), "{tag}: no new try by itself");
        assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
    }
    // The sentence in both languages.
    set_thread_language(Choice::En);
    let english = tf("up_herkunft_falsch", &[("0", Arg::from("5.3.0".to_string()))]);
    set_thread_language(Choice::De);
    let german = tf("up_herkunft_falsch", &[("0", Arg::from("5.3.0".to_string()))]);
    assert!(english != german && english.contains("5.3.0") && german.contains("5.3.0"), "{english} / {german}");
}

/// A release from the first attested one on must have a provenance: without one it is not installed.
#[test]
fn a_new_release_without_a_provenance_is_refused() {
    let c = case("flow-herkunft-neu-ohne");
    let net = Arc::new(github_tag(NEW, b"neu"));
    let release = release_of(&*net, &c.paths);
    let (done, errors) = run_logged(&job_asking(&c, &net, &never), &release);
    assert!(matches!(done, Done::Refused(_)), "{done:?}");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
    assert!(!fragment(&c).exists());
    assert!(lock_free(&c));
    assert_eq!(
        errors,
        ["v5.3.0: Build provenance: GitHub has no attestation for this file - nothing installed"],
        "the missing attestation of a new release is an error"
    );
}

/// The real attestation of v5.3.0 passes: a release of the workflow installs.
#[test]
fn a_real_provenance_of_versekit_lets_the_new_release_install() {
    let c = case("flow-herkunft-echt");
    let net = Arc::new(github_tag(NEW, ATTESTED_FILE).with(&provenance_url_of(NEW, ATTESTED_FILE), own_attestation()));
    let release = release_of(&*net, &c.paths);
    let (done, errors) = run_logged(&job_asking(&c, &net, &lives), &release);
    assert_eq!(done, Done::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), ATTESTED_FILE, "installed");
    assert!(errors.is_empty(), "{errors:?}");
    let lines = report_lines(&c);
    assert!(
        lines.contains(
            "v5.3.0: Build provenance verified: built by \
             https://github.com/Xharig/VerseKit/.github/workflows/release.yml@refs/tags/v5.3.0 - update continues"
        ),
        "{lines}"
    );
}

/// ⚠ A file attested for another tag does not pass as this release: the real file of v5.3.0 offered as v5.11.0 is
/// refused.
#[test]
fn a_provenance_for_another_tag_does_not_pass_as_a_newer_release() {
    let c = case("flow-herkunft-anderer-tag");
    let tag = "v5.11.0";
    let net = Arc::new(github_tag(tag, ATTESTED_FILE).with(&provenance_url_of(tag, ATTESTED_FILE), own_attestation()));
    let release = release_of(&*net, &c.paths);
    assert_eq!(release.version, tag);
    let (done, errors) = run_logged(&job_asking(&c, &net, &never), &release);
    assert!(matches!(done, Done::Refused(_)), "{done:?}");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
    assert!(errors.iter().any(|e| e.contains("built by another workflow or tag")), "{errors:?}");
}

/// ⚠ GitHub cannot tell the provenance of a new release: nothing is installed without it, but nobody is locked out.
/// The automatic update waits like after a failed download (longer each time, at most an hour), a click says why and
/// may try again after half a minute, and once GitHub answers the update goes through.
#[test]
fn a_new_release_waits_while_github_cannot_tell_the_provenance_and_installs_once_it_can() {
    let c = case("flow-herkunft-neu-netz");
    let url = provenance_url_of(NEW, ATTESTED_FILE);
    let down = Arc::new(github_tag(NEW, ATTESTED_FILE).with(&url, own_attestation()).with_rate_limit(&url, 900));
    let release = release_of(&*down, &c.paths);
    let left = |at: f64| update_run::download_pause_left(&c.paths, NEW, at + 60.0);
    // The run itself takes real time, which the pause counts from: up to half a minute on a loaded computer.
    let about = |left: Option<f64>, pause: f64| left.is_some_and(|l| l >= pause - 60.0 && l < pause - 30.0);
    // A click: told why, nothing installed, no pause for the automatic update.
    let click = job_asking(&c, &down, &never);
    let (done, errors) = run_logged(&click, &release);
    let said = tf("up_herkunft_offen", &[("0", Arg::from(updater::shown_version(NEW)))]);
    assert_eq!(done, Done::Stopped(Some(said)));
    assert!(errors.is_empty(), "no answer is no error: {errors:?}");
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
    assert!(!fragment(&c).exists());
    assert!(lock_free(&c));
    assert_eq!(left(click.now), None);
    assert!(update_run::manual_wait_left(&c.paths, click.now + 10.0).is_some(), "the half minute of a click");
    assert!(!update_run::failed_recently(&c.paths, NEW, click.now + 60.0));
    // By itself: a pause of ten minutes, doubled by the next failure; never the day of a refusal.
    let automatic = Job { automatic: true, ..job_asking(&c, &down, &never) };
    assert!(matches!(run_quiet(&automatic, &release).0, Done::Stopped(Some(_))));
    assert!(about(left(automatic.now), update_run::PAUSE_FIRST), "{:?}", left(automatic.now));
    let later = Job { automatic: true, now: automatic.now + update_run::PAUSE_FIRST, ..job_asking(&c, &down, &never) };
    run_quiet(&later, &release);
    assert!(about(left(later.now), 2.0 * update_run::PAUSE_FIRST), "{:?}", left(later.now));
    assert!(!update_run::failed_recently(&c.paths, NEW, later.now + 60.0));
    let log = fs::read_to_string(c.paths.app_file(update_run::LOG_FILE)).unwrap();
    assert!(
        log.contains("v5.3.0: Build provenance not checked, GitHub not reachable (rate limit")
            && log.contains("- nothing installed; next automatic try in 20 min"),
        "{log}"
    );
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
    // GitHub answers again: the update goes through and the pause is over.
    let up = Arc::new(github_tag(NEW, ATTESTED_FILE).with(&url, own_attestation()));
    let again = Job { automatic: true, now: later.now + 2.0 * update_run::PAUSE_FIRST, ..job_asking(&c, &up, &lives) };
    assert_eq!(run_quiet(&again, &release).0, Done::Quit);
    assert_eq!(fs::read(&c.appimage).unwrap(), ATTESTED_FILE);
    assert_eq!(left(again.now), None);
}

/// The click on its thread: a refusal ends idle with the sentence for the player.
#[test]
fn the_runner_tells_a_refused_provenance() {
    let c = case("flow-herkunft-runner");
    let env = env_for(&c, Arc::new(github_tag(NEW, b"neu")), Arc::new(never));
    let runner = Runner::default();
    assert!(runner.start(&env, c.paths.host.clone(), false));
    assert_eq!(wait_until_idle(&runner), State::Idle);
    assert_eq!(runner.take_said(), [tf("up_herkunft_falsch", &[("0", Arg::from(updater::shown_version(NEW)))])]);
    assert_eq!(fs::read(&c.appimage).unwrap(), b"alt");
}

/// ⚠ At the end of the program nobody hears of a refusal: it keeps no day's rest, so the next start fetches again and
/// tells it. The installer is gone.
#[cfg(windows)]
#[test]
fn under_windows_a_provenance_refused_at_the_end_keeps_no_rest() {
    let c = case("flow-herkunft-ende");
    let installer = "VerseKit-Setup.exe";
    let base = BASE.replace("v5.0.1", NEW);
    let assets = format!(
        r#"{{"name":"{installer}","browser_download_url":"{base}/{installer}"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{base}/SHA256SUMS.txt"}}"#
    );
    let net = Arc::new(
        Fake::default()
            .with(updater::API, api("2026-11-20T09:00:00Z", &assets).replace("v5.0.1", NEW).into_bytes())
            .with(&format!("{base}/SHA256SUMS.txt"), format!("{}  {installer}\n", sha(b"neu")).into_bytes())
            .with(&format!("{base}/{installer}"), b"neu".to_vec()),
    );
    let release = release_of(&*net, &c.paths);
    let program = c.dir.path().join("VerseKit.exe");
    let mut ended = Job { automatic: true, at_exit: true, ..job_asking(&c, &net, &never) };
    ended.appimage = None;
    ended.program = &program;
    assert!(matches!(run_quiet(&ended, &release).0, Done::Refused(_)));
    assert!(!update_run::failed_recently(&c.paths, NEW, ended.now + 60.0), "no day's rest at the end");
    assert!(!updater::installer_folder(&c.paths).join(installer).exists(), "the installer is gone");
    assert!(lock_free(&c));
}

#[test]
fn a_provenance_is_required_from_the_first_attested_release_and_for_every_beta() {
    for (version, required) in [
        ("v4.12.5", false),
        ("v5.2.10", false),
        ("5.2.99", false),
        ("v5.3.0", true),
        ("v5.11.0", true),
        ("v6.0.0", true),
        ("beta-v5.7.0-beta.1", true),
        ("beta-v5.2.0-beta.1", true),
        ("v5.3.0-rc1", true),
        ("5.2.99-rc1", false),
        ("v6", true),
        ("v5.3", true),
        ("", true),
    ] {
        assert_eq!(provenance_required(version), required, "{version}");
    }
}

#[test]
fn the_verdict_on_a_provenance() {
    use provenance::Outcome;
    let why = || "x".to_string();
    for required in [false, true] {
        assert_eq!(verdict(&Outcome::Verified, required), Verdict::Install);
        assert_eq!(verdict(&Outcome::Unverified(why()), required), Verdict::Refuse, "old or new");
    }
    assert_eq!(verdict(&Outcome::Missing, false), Verdict::Install);
    assert_eq!(verdict(&Outcome::Missing, true), Verdict::Refuse);
    assert_eq!(verdict(&Outcome::Unreachable(why()), false), Verdict::Install);
    assert_eq!(verdict(&Outcome::Unreachable(why()), true), Verdict::Later);
}

#[test]
fn only_a_refused_provenance_goes_into_the_error_log() {
    let c = case("flow-herkunft-protokoll");
    let builder = provenance::Builder::release("v9.9.1");
    let ((), caught) = crate::errors::captured(|| {
        write_provenance(&c.paths, "v9.9.1", &builder, &provenance::Outcome::Verified, Verdict::Install, None);
        write_provenance(&c.paths, "v9.9.2", &builder, &provenance::Outcome::Missing, Verdict::Install, None);
        let unreachable = provenance::Outcome::Unreachable("HTTP 504".into());
        write_provenance(&c.paths, "v9.9.3", &builder, &unreachable, Verdict::Later, Some(600.0));
        let unverified = provenance::Outcome::Unverified("built elsewhere".into());
        write_provenance(&c.paths, "v9.9.4", &builder, &unverified, Verdict::Refuse, None);
        write_provenance(&c.paths, "v9.9.5", &builder, &provenance::Outcome::Missing, Verdict::Refuse, None);
    });
    let log = fs::read_to_string(c.paths.app_file(update_run::LOG_FILE)).unwrap();
    assert!(
        log.contains(
            "v9.9.1: Build provenance verified: built by \
             https://github.com/Xharig/VerseKit/.github/workflows/release.yml@refs/tags/v9.9.1 - update continues"
        ),
        "{log}"
    );
    assert!(log.contains("v9.9.2: Build provenance: GitHub has no attestation for this file - update continues"));
    assert!(
        log.contains(
            "v9.9.3: Build provenance not checked, GitHub not reachable (HTTP 504) - nothing installed; \
             next automatic try in 10 min"
        ),
        "{log}"
    );
    let reported: Vec<String> =
        caught.into_iter().filter(|c| c.label == "updates.provenance").map(|c| c.text).collect();
    assert_eq!(
        reported,
        [
            "v9.9.4: Build provenance NOT verified (built elsewhere) - nothing installed",
            "v9.9.5: Build provenance: GitHub has no attestation for this file - nothing installed",
        ],
        "only a refusal is an error"
    );
}
