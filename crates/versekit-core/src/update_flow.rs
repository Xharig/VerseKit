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

//! Fetching and installing a version, the one way the click in the window and the automatic update share
//! (4.12 `pages._fetch_version` and `_auto_update` of the main module).
//!
//! [`run`] is the sequence for a release that is chosen: file that fits, lock, download with the percentage,
//! installing, the hand-over. [`Runner`] is the same in a thread of its own, for a window that must not freeze
//! while twelve megabytes come in; it first looks which release the channel wants.

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::auto_update::{self, BackupCount, InstallError, Installed, Request};
use crate::language::{Arg, SpawnWithLanguage as _, t, tf};
use crate::net::Net;
use crate::paths::Paths;
use crate::update_swap::{self, Started};
use crate::updater::{self, Packaging, Release};
use crate::{backup, errors, provenance, update_run};

/// Starts the new AppImage with a cleaned environment.
pub type StartFn = dyn Fn(&Path) -> io::Result<Box<dyn Started>> + Send + Sync;

/// Whether the game runs right now.
pub type GameFn = dyn Fn() -> bool + Send + Sync;

/// What the sequence needs from outside, so that a check can stand in for the net, the game and the start.
pub struct Job<'a> {
    pub paths: &'a Paths,
    /// For short questions to GitHub: the build provenance of the fetched file. Shared, because that question runs
    /// in a thread of its own that may outlive its deadline.
    pub net: Arc<dyn Net>,
    /// For the file itself (a longer time limit than the list of releases).
    pub download_net: &'a dyn Net,
    /// The running version.
    pub own_version: &'a str,
    /// The variable `APPIMAGE`.
    pub appimage: Option<&'a str>,
    /// The running program file.
    pub program: &'a Path,
    pub temp: &'a Path,
    pub now: f64,
    /// By itself, without a click: the window opens after the update only if the program has just started.
    pub automatic: bool,
    pub show_window: bool,
    /// The player ended the program: the installer runs without a window and does not start it again. Only the
    /// installer of Windows; anything else installs nothing at this moment.
    pub at_exit: bool,
    /// Looked at again after the download: the game may have started in the meantime.
    pub game_running: &'a dyn Fn() -> bool,
    pub start: &'a dyn Fn(&Path) -> io::Result<Box<dyn Started>>,
    /// How long the new AppImage has to live.
    pub alive_wait: Duration,
    /// The player was told that the backup before the update could not be made and said to update all the same.
    pub without_backup: bool,
}

/// What happens on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The percentage of the download, once per value.
    Progress(u8),
    /// A sentence for the player.
    Say(String),
    /// The backup before the installing begins; its count is read while it runs.
    Backup(Arc<BackupCount>),
}

/// How the sequence ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    /// The installer took over (Windows) or the new AppImage lives (Linux): every window of the program has to
    /// end now.
    Quit,
    /// Nothing was installed; the sentence for the player, if there is one.
    Stopped(Option<String>),
    /// Nothing was installed because the build provenance of the file does not hold or is missing where it must be
    /// there; the sentence for the player, told even after an automatic update.
    Refused(String),
    /// The game started while the file came in; the automatic update waits for its end.
    GameStarted,
    /// A backup is at work (Windows); the automatic update looks again in a moment.
    Postponed,
    /// The backup of one's own data before the update could not be made (the reason): nothing was installed. The
    /// player is asked whether to update without it ([`Job::without_backup`]); without an answer nothing is.
    NoBackup(String),
}

/// The way out while a backup is at work under Windows: the installer would end the program in the middle of
/// it. The automatic update waits, a click is told.
fn backup_first(job: &Job<'_>) -> Done {
    if job.automatic { Done::Postponed } else { Done::Stopped(Some(t("up_sicherung_laeuft"))) }
}

fn said(key: &str, argument: &str) -> String {
    tf(key, &[("0", Arg::from(argument.to_string()))])
}

fn failed(why: &str) -> Done {
    Done::Stopped(Some(said("update_fehler", why)))
}

/// Fetch and install `release`.
///
/// ⚠ The lock comes before the download: two clicks in a row, or a click and the automatic update, would
/// otherwise let two installers go. It is given back on every way out but the hand-over to the installer,
/// which owns it from then on.
pub fn run(job: &Job<'_>, release: &Release, report: &mut dyn FnMut(Event)) -> Done {
    // The clock of the job moves on with the real one: a download takes seconds to minutes.
    let begun = updater::now();
    let now = || job.now + (updater::now() - begun).max(0.0);
    let kind = updater::packaging(job.appimage, job.own_version);
    if kind == Packaging::Source {
        return Done::Stopped(Some(t("update_quellcode")));
    }
    // ⚠ An AppImage exchanged at the end would have to be started to know it lives: the program would come up again.
    if job.at_exit && kind != Packaging::Exe {
        return Done::Stopped(None);
    }
    // A beta release holds only encrypted files: its own choice, its own fetch (the key ring, then the file opened
    // with the stored code); from the plain file on the way is the same.
    let beta = crate::beta::is_beta_tag(&release.version);
    let asset = if beta { crate::beta::matching_asset(release, kind) } else { updater::matching_asset(release, kind) };
    let Some(asset) = asset else {
        // ⚠ Two different situations: a release without any file is still being built (GitHub needs a minute or
        // two for the installer), one with files but none that fits is for fetching by hand.
        let key = if release.assets.is_empty() { "s_ub_wird_gebaut" } else { "selbst_holen" };
        return Done::Stopped(Some(t(key)));
    };
    let name = if beta { crate::beta::plain_name(&asset.name) } else { updater::safe_filename(&asset.name) };
    let Some(name) = name else {
        return Done::Stopped(Some(updater::UpdateError::ForeignFile(asset.name.clone()).message()));
    };
    let backup_at_work = || kind == Packaging::Exe && backup::running(job.paths, updater::now());
    if backup_at_work() {
        return backup_first(job);
    }
    if !update_run::take_lock(job.paths, std::process::id(), job.now) {
        return Done::Stopped(Some(t("up_laeuft_schon")));
    }
    let appimage = updater::own_appimage(job.appimage);
    let program = appimage.clone().unwrap_or_else(|| job.program.to_path_buf());
    let installers = updater::installer_folder(job.paths);
    let target = updater::download_target(&name, kind, appimage.as_deref(), job.temp, &installers);
    // ⚠ The display must not end the download: a progress call that fails is dropped, and not asked again.
    let mut display_broken = false;
    let mut progress = |percent: u8| {
        if !display_broken && catch_unwind(AssertUnwindSafe(|| report(Event::Progress(percent)))).is_err() {
            display_broken = true;
        }
    };
    let fetched = if beta {
        match crate::beta::stored_code(job.paths) {
            Some(code) => crate::beta::download(job.download_net, release, asset, &code, &target, &mut progress),
            None => Err(updater::UpdateError::Beta(crate::beta::Problem::NoCode)),
        }
    } else {
        updater::download(job.download_net, release, asset, &target, &mut progress)
    };
    let downloaded = match fetched {
        Ok(downloaded) => downloaded,
        Err(error) => {
            // The report tells a click from the automatic update by the label and the line in the update log.
            let (label, who) = if job.automatic {
                ("updates.download.auto", "automatic")
            } else {
                ("updates.download.hand", "by hand")
            };
            errors::record(label, &error.message());
            // ⚠ Every process and every new start keeps this pause: the automatic update does not fetch this
            // version again before it is over. The moment is the end of the download, not the start of the round.
            // A download at the end of the program keeps none: its short time limit or the end of Windows cut it
            // off, and the next start should fetch at once.
            let pause = if job.at_exit {
                None
            } else {
                update_run::remember_download_failure(job.paths, &release.version, now(), job.automatic)
            };
            let next = pause.map_or_else(String::new, |pause| {
                format!("; next automatic try in {} min", (pause / 60.0).ceil() as u64)
            });
            update_run::log_line(
                Path::new(&job.paths.app_file(update_run::LOG_FILE)),
                &format!(
                    "Download of {} ({who}) failed - nothing installed: {}{next}",
                    release.version,
                    error.log_text()
                ),
            );
            update_run::release_lock(job.paths);
            return failed(&error.message());
        }
    };
    if let Some(stopped) = check_provenance(job, release, &downloaded, now()) {
        update_run::release_lock(job.paths);
        return stopped;
    }
    // ⚠ Between the download and the installing the game may have started: seconds to minutes pass.
    if job.automatic && (job.game_running)() {
        update_run::release_lock(job.paths);
        return Done::GameStarted;
    }
    if backup_at_work() {
        update_run::release_lock(job.paths);
        return backup_first(job);
    }
    let count = Arc::new(BackupCount::default());
    report(Event::Backup(Arc::clone(&count)));
    let installed = auto_update::install(Request {
        backup: count,
        paths: job.paths,
        downloaded: &downloaded,
        program: &program,
        packaging: kind,
        own_version: job.own_version,
        target_version: &release.version,
        automatic: job.automatic,
        show_window: job.show_window,
        at_exit: job.at_exit,
        temp: job.temp,
        env: std::env::vars().collect(),
        without_backup: job.without_backup,
    });
    match installed {
        Ok(Installed::HandedOver(_)) => {
            report(Event::Say(t("up_wird_eingespielt")));
            Done::Quit
        }
        Ok(Installed::Swapped) => {
            let lives = (job.start)(&program).map_err(|e| e.to_string()).and_then(|mut started| {
                update_swap::alive_after(started.as_mut(), job.alive_wait, Duration::from_millis(150))
                    .map_err(|code| format!("ended with {code}"))
            });
            update_run::release_lock(job.paths);
            match lives {
                Ok(()) => Done::Quit,
                Err(why) => {
                    errors::record("updates.restart", &why);
                    update_swap::roll_back(&program);
                    update_run::remember_failed_version(job.paths, &release.version, job.now);
                    Done::Stopped(Some(t("up_zurueckgerollt")))
                }
            }
        }
        Err(InstallError::NoBackup(reason)) => {
            errors::record("updates.install", &format!("no backup: {reason}"));
            update_run::release_lock(job.paths);
            // ⚠ The same pause as after any other failed automatic update: the question belongs to the player, and
            // the next round must not fetch the file again and ask nothing.
            if job.automatic {
                update_run::remember_failed_version(job.paths, &release.version, job.now);
            }
            Done::NoBackup(reason)
        }
        Err(InstallError::Other(why)) => {
            errors::record("updates.install", &why);
            update_run::release_lock(job.paths);
            // ⚠ Without this an installer a virus scanner stops would be fetched and stopped again every round.
            if job.automatic && kind == Packaging::Exe {
                update_run::remember_failed_version(job.paths, &release.version, job.now);
            }
            failed(&why)
        }
    }
}

/// The first release whose files the release workflow attested (`actions/attest-build-provenance` in `release.yml`).
/// Every beta release is attested.
pub const FIRST_ATTESTED: (u64, u64, u64) = (5, 3, 0);

/// Must the files of the release `version` carry a build provenance? Every beta, and every release from
/// [`FIRST_ATTESTED`] on; older releases were published without one. A tag without a readable version must too.
pub fn provenance_required(version: &str) -> bool {
    let parts = crate::version::parts(version);
    crate::beta::is_beta_tag(version) || parts >= FIRST_ATTESTED || parts == (0, 0, 0)
}

/// What an update does with the build provenance of its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Installed.
    Install,
    /// Not installed: an attestation is there and does not hold, or a release that must have one has none.
    Refuse,
    /// Not installed now: GitHub could not tell, and the release must have one. Tried again later.
    Later,
}

/// The verdict on `outcome` for a release that must (`required`) or need not carry a build provenance. ⚠ An
/// attestation that does not hold stops every release, old or new: only an unchecked or absent one is excused, and
/// only for releases from before the attestations.
pub fn verdict(outcome: &provenance::Outcome, required: bool) -> Verdict {
    use provenance::Outcome;
    match outcome {
        Outcome::Verified => Verdict::Install,
        Outcome::Unverified(_) => Verdict::Refuse,
        Outcome::Missing if required => Verdict::Refuse,
        Outcome::Unreachable(_) if required => Verdict::Later,
        Outcome::Missing | Outcome::Unreachable(_) => Verdict::Install,
    }
}

/// Ask for the build provenance of the fetched file (at most [`provenance::DEADLINE`]), write what came out into the
/// update log and decide ([`verdict`]). `None` lets the update go on; otherwise how it ends. A file that is not
/// installed is removed. A refused automatic update waits [`update_run::FAILED_PAUSE`] before it fetches that version
/// again (not one at the end of the program); one GitHub could not answer for waits like a failed download. A click
/// tries a refused version again at once, an unanswered one after [`update_run::MANUAL_PAUSE`].
fn check_provenance(job: &Job<'_>, release: &Release, downloaded: &updater::Downloaded, now: f64) -> Option<Done> {
    let builder = provenance::Builder::release(&release.version);
    let outcome = provenance::check_within(Arc::clone(&job.net), &downloaded.checksum, &builder, provenance::DEADLINE);
    let verdict = verdict(&outcome, provenance_required(&release.version));
    // ⚠ Like a failed download: the pause of the automatic update and the half minute of a click, none at the end
    // of the program (the next start tries at once).
    let pause = if verdict == Verdict::Later && !job.at_exit {
        update_run::remember_download_failure(job.paths, &release.version, now, job.automatic)
    } else {
        None
    };
    write_provenance(job.paths, &release.version, &builder, &outcome, verdict, pause);
    let shown = || Arg::from(updater::shown_version(&release.version));
    match verdict {
        Verdict::Install => {
            update_run::clear_download_failures(job.paths);
            None
        }
        Verdict::Refuse => {
            update_run::clear_download_failures(job.paths);
            discard(&downloaded.path);
            // ⚠ Not at the end of the program: nobody heard of the refusal there, and the next start must say it.
            if job.automatic && !job.at_exit {
                update_run::remember_failed_version(job.paths, &release.version, job.now);
            }
            Some(Done::Refused(tf("up_herkunft_falsch", &[("0", shown())])))
        }
        Verdict::Later => {
            discard(&downloaded.path);
            // A beta is not on the release page as a file to install by hand.
            let key =
                if crate::beta::is_beta_tag(&release.version) { "up_herkunft_offen_beta" } else { "up_herkunft_offen" };
            Some(Done::Stopped(Some(tf(key, &[("0", shown())]))))
        }
    }
}

/// Removes a fetched file that is not installed.
fn discard(path: &Path) {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => errors::record("updates.provenance.remove", &error),
        _ => {}
    }
}

/// The lines [`check_provenance`] writes for `outcome` of the version `version` and what became of it (`verdict`,
/// the pause of the automatic update in seconds): always one in the update log; one in the error log when the update
/// is refused (an unanswered question and the missing attestation of an old release are expected).
fn write_provenance(
    paths: &Paths,
    version: &str,
    builder: &provenance::Builder,
    outcome: &provenance::Outcome,
    verdict: Verdict,
    pause: Option<f64>,
) {
    let consequence = match (verdict, pause) {
        (Verdict::Install, _) => "update continues".to_string(),
        (Verdict::Refuse, _) | (Verdict::Later, None) => "nothing installed".to_string(),
        (Verdict::Later, Some(pause)) => {
            format!("nothing installed; next automatic try in {} min", (pause / 60.0).ceil() as u64)
        }
    };
    let line = format!("{version}: {} - {consequence}", outcome.log_text(builder));
    if verdict == Verdict::Refuse {
        errors::record("updates.provenance", &line);
    }
    update_run::log_line(Path::new(&paths.app_file(update_run::LOG_FILE)), &line);
}

/// Where the program is, what it runs on and how it is started: everything the thread of a click needs.
#[derive(Clone)]
pub struct Env {
    /// For the list of releases.
    pub net: Arc<dyn Net>,
    /// For the file itself.
    pub download_net: Arc<dyn Net>,
    pub own_version: String,
    pub appimage: Option<String>,
    pub program: PathBuf,
    pub temp: PathBuf,
    pub start: Arc<StartFn>,
    pub game_running: Arc<GameFn>,
    pub alive_wait: Duration,
}

/// What the window shows of an update that is under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    /// Fetching: the version once chosen, the percentage once the file is on its way, the count of the backup
    /// once that has begun.
    Busy {
        version: String,
        percent: Option<u8>,
        backup: Option<Arc<BackupCount>>,
    },
    /// Every window of the program has to end now.
    Quit,
}

#[derive(Default)]
struct Shared {
    state: Option<State>,
    said: Vec<String>,
    /// The fetch that stopped for want of a backup, until the window has asked the player.
    no_backup: Option<NoBackup>,
}

/// A fetch that stopped because the backup before the update could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoBackup {
    /// The version that was to be installed.
    pub version: String,
    /// Why the backup failed.
    pub reason: String,
    /// Whether test versions counted for the fetch (the answer "yes" fetches the same again).
    pub with_prerelease: bool,
    /// Whether the unlocked beta counted for the fetch.
    pub beta: bool,
}

/// The click on a button that fetches: one thread at a time, its state to look at from the window.
#[derive(Clone, Default)]
pub struct Runner {
    shared: Arc<Mutex<Shared>>,
}

impl Runner {
    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn state(&self) -> State {
        self.lock().state.clone().unwrap_or(State::Idle)
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.state(), State::Busy { .. })
    }

    /// The sentences for the player since the last call.
    pub fn take_said(&self) -> Vec<String> {
        std::mem::take(&mut self.lock().said)
    }

    /// The fetch that stopped for want of a backup since the last call: the window asks the player whether to update
    /// without it ([`Runner::start_without_backup`]).
    pub fn take_no_backup(&self) -> Option<NoBackup> {
        self.lock().no_backup.take()
    }

    /// Fetches the newest release of the channel in a thread of its own: first a look at the list (what is
    /// remembered counts while GitHub was asked recently), then the sequence. `false` if a fetch is under way.
    pub fn start(&self, env: &Env, host: crate::paths::Host, with_prerelease: bool) -> bool {
        self.start_fetch(env, host, Fetch { with_prerelease, ..Fetch::default() })
    }

    /// [`Runner::start`] with everything a fetch can be asked for (the beta too).
    pub fn start_fetch(&self, env: &Env, host: crate::paths::Host, fetch: Fetch) -> bool {
        self.start_with(env, host, fetch)
    }

    /// [`Runner::start`] after the player said to update although the backup could not be made.
    pub fn start_without_backup(&self, env: &Env, host: crate::paths::Host, with_prerelease: bool) -> bool {
        self.start_with(env, host, Fetch { with_prerelease, beta: false, without_backup: true })
    }

    /// [`Runner::start_without_backup`] for the fetch the question was about, the beta included.
    pub fn start_again_without_backup(&self, env: &Env, host: crate::paths::Host, asked: &NoBackup) -> bool {
        let fetch = Fetch { with_prerelease: asked.with_prerelease, beta: asked.beta, without_backup: true };
        self.start_with(env, host, fetch)
    }

    fn start_with(&self, env: &Env, host: crate::paths::Host, fetch: Fetch) -> bool {
        {
            let mut shared = self.lock();
            if matches!(shared.state, Some(State::Busy { .. })) {
                return false;
            }
            shared.state = Some(State::Busy { version: String::new(), percent: None, backup: None });
        }
        let (runner, env) = (self.clone(), env.clone());
        let spawned = std::thread::Builder::new().name("update-fetch".into()).spawn_with_language(move || {
            let paths = Paths::new(host);
            let chosen = |version: &str| {
                let version = version.to_string();
                runner.lock().state = Some(State::Busy { version, percent: None, backup: None });
            };
            let done = fetch_newest(&env, &paths, fetch, &mut |event| runner.event(event), &chosen);
            runner.finish(done, fetch);
        });
        if spawned.is_err() {
            self.finish(Done::Stopped(Some(said("update_fehler", "thread"))), fetch);
        }
        true
    }

    fn event(&self, event: Event) {
        let mut shared = self.lock();
        match event {
            Event::Progress(percent) => {
                if let Some(State::Busy { percent: shown, .. }) = &mut shared.state {
                    *shown = Some(percent);
                }
            }
            Event::Say(text) => shared.said.push(text),
            Event::Backup(count) => {
                if let Some(State::Busy { backup, .. }) = &mut shared.state {
                    *backup = Some(count);
                }
            }
        }
    }

    fn finish(&self, done: Done, fetch: Fetch) {
        let mut shared = self.lock();
        shared.state = Some(match done {
            Done::NoBackup(reason) => {
                let version = match &shared.state {
                    Some(State::Busy { version, .. }) => version.clone(),
                    _ => String::new(),
                };
                shared.no_backup =
                    Some(NoBackup { version, reason, with_prerelease: fetch.with_prerelease, beta: fetch.beta });
                State::Idle
            }
            Done::Quit => State::Quit,
            Done::Stopped(text) => {
                shared.said.extend(text);
                State::Idle
            }
            Done::Refused(text) => {
                shared.said.push(text);
                State::Idle
            }
            Done::GameStarted | Done::Postponed => State::Idle,
        });
    }
}

/// What a fetch of the newest version of the channel is asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fetch {
    /// Test versions count too.
    pub with_prerelease: bool,
    /// The beta the stored code opens counts too.
    pub beta: bool,
    /// The player said to update although the backup could not be made.
    pub without_backup: bool,
}

/// Is `release` the running version `own`? ⚠ Only the same version: an older one is the way back from a test
/// version and stays open.
pub fn is_running(release: &Release, own: &str) -> bool {
    same_version(&release.version, own)
}

/// Are `a` and `b` the same version? Without the leading `v`, white space and case: `v5.1.0-RC2` is `5.1.0-rc2`.
pub fn same_version(a: &str, b: &str) -> bool {
    update_run::norm(a) == update_run::norm(b)
}

/// The look at the list and the sequence for the newest release of the channel (4.12 `_fetch_version`): the
/// list is asked for unless it is recent, then the newest of the channel is taken whatever runs, so that from a
/// test version the way back to the finished one stays open. `chosen` hears the version once it is known.
pub fn fetch_newest(
    env: &Env,
    paths: &Paths,
    fetch: Fetch,
    report: &mut dyn FnMut(Event),
    chosen: &dyn Fn(&str),
) -> Done {
    let Fetch { with_prerelease, beta, without_backup } = fetch;
    let now = updater::now();
    // ⚠ Look first, then take: the remembered list can be a day old.
    updater::check(&*env.net, paths, &env.own_version, false, now);
    let choose = || {
        let cache = updater::cache_read(paths);
        let newest = updater::latest(&cache.releases, with_prerelease).cloned();
        // The beta only when it is asked for, the stage is on and the stored code opened its key ring.
        let unlocked = if beta { crate::beta::unlocked(paths) } else { None };
        match (newest, unlocked) {
            (Some(newest), Some(beta)) => {
                Some(if crate::version::is_newer(&beta.version, &newest.version) { beta } else { newest })
            }
            (Some(one), None) | (None, Some(one)) => Some(one),
            (None, None) => None,
        }
    };
    let Some(mut release) = choose() else { return Done::Stopped(Some(t("s_ub_keine_bekannt"))) };
    // ⚠ The files of a release come one after the other: a list remembered in those seconds can hold the release
    // without the file of this computer. GitHub is asked once more before the player is sent to fetch it by hand.
    let kind = updater::packaging(env.appimage.as_deref(), &env.own_version);
    let fits = |release: &Release| {
        if crate::beta::is_beta_tag(&release.version) {
            crate::beta::matching_asset(release, kind).is_some()
        } else {
            updater::matching_asset(release, kind).is_some()
        }
    };
    if kind != Packaging::Source && !fits(&release) {
        updater::check(&*env.net, paths, &env.own_version, true, updater::now());
        if let Some(again) = choose() {
            release = again;
        }
    }
    let release = &release;
    // ⚠ The running version would be installed again for nothing, and an older one would take the place of a newer
    // one: the newest the program knows is not newer than the one that runs.
    if is_running(release, &env.own_version) || !crate::version::is_newer(&release.version, &env.own_version) {
        return Done::Stopped(Some(t("s_up_sofort_aktuell")));
    }
    chosen(&release.version);
    let job = Job {
        paths,
        net: Arc::clone(&env.net),
        download_net: &*env.download_net,
        own_version: &env.own_version,
        appimage: env.appimage.as_deref(),
        program: &env.program,
        temp: &env.temp,
        now,
        automatic: false,
        show_window: false,
        at_exit: false,
        game_running: &*env.game_running,
        start: &*env.start,
        alive_wait: env.alive_wait,
        without_backup,
    };
    run(&job, release, report)
}

#[cfg(test)]
mod tests;
