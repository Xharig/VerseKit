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

//! The work behind the area "KRT website", in threads of its own: trying a token, reading both
//! hangars and disconnecting. The page draws a [`View`]; it holds no token.
//!
//! Off from the start: nothing is asked of the website before the member pastes a token. Connected, a pass runs at
//! the start, on a button, [`AFTER_CHANGE`] seconds after a change of the own hangar and every [`CADENCE`] seconds.
//! Until the member saw the comparison and started the sync, a pass only reads ([`pass`]).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use crate::basetool::connection::Clock;
use crate::hangar;
use crate::kartell::client::Client;
use crate::kartell::compare::{Comparison, Group};
use crate::kartell::plan::{Answer, Choice};
use crate::kartell::session::Session;
use crate::kartell::site::Access;
use crate::kartell::state::{self, State};
use crate::kartell::{E_FILE, E_GONE, E_LOCKED, E_MEMBER, E_NETWORK, E_RELOGIN, E_SCOPE, KartellError};
use crate::language::SpawnWithLanguage as _;
use crate::paths::Paths;
use crate::writeguard;

/// Seconds between two passes without a reason.
pub const CADENCE: f64 = 1800.0;
/// Seconds from the first change of the own hangar to the pass that takes it along with those after it.
pub const AFTER_CHANGE: f64 = 60.0;
/// The first wait after an error that passes, doubled each time up to [`CADENCE`].
const RETRY: f64 = 60.0;

/// Where a login stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Login {
    /// The website is asked who the token belongs to.
    Checking,
    Failed(KartellError),
}

/// What runs in the background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Reading,
    Disconnecting,
}

/// How the member disconnected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parted {
    /// The token is worthless now.
    Everywhere,
    /// The token is deleted on this computer; the website did not say that it is worthless.
    HereOnly,
}

/// The removals the website wants confirmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removals {
    pub ships: u32,
    /// The marks of their ship types.
    pub types: BTreeSet<String>,
}

/// Everything the page draws.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// Grows with every change.
    pub generation: u64,
    pub access: Access,
    /// `None` until the secret store was asked.
    pub connected: Option<bool>,
    pub login: Option<Login>,
    pub work: Option<Work>,
    /// Why the last work failed.
    pub error: Option<KartellError>,
    /// Set once the member disconnected in this run of the program.
    pub parted: Option<Parted>,
    pub member: String,
    pub connected_at: Option<f64>,
    /// When both hangars were last read.
    pub read_at: Option<f64>,
    pub last_sync: Option<f64>,
    /// Both hangars side by side, as last read.
    pub comparison: Option<Arc<Comparison>>,
    /// The member started the sync; before, the comparison is a preview.
    pub approved: bool,
    /// The member started the sync, and both sides were no longer as in the preview: nothing was changed.
    pub preview_changed: bool,
    /// The connection may change the hangar over there.
    pub may_write: bool,
    pub confirm: Option<Removals>,
    /// The token lies in a plain file.
    pub uses_file: bool,
}

#[derive(Default)]
struct Wishes {
    read: bool,
    disconnect: bool,
    /// When the next pass is due (seconds since 1970).
    next: f64,
    /// When the own hangar was first changed since the last pass.
    changed: Option<f64>,
    /// No pass by itself before this time: the website asked to wait.
    not_before: f64,
    failures: u32,
    /// After an error only a button starts a pass again.
    halted: bool,
}

impl Wishes {
    /// When the next pass by itself is due.
    fn due(&self) -> f64 {
        let change = self.changed.map_or(f64::INFINITY, |at| at + AFTER_CHANGE);
        self.next.min(change).max(self.not_before)
    }
}

struct Engine {
    session: Session,
    paths: Arc<Paths>,
    clock: Clock,
    view: Mutex<View>,
    wishes: Mutex<Wishes>,
    memory: Mutex<pass::Memory>,
    wake: Condvar,
    stop: AtomicBool,
    /// Grows with every login and every "cancel": a login whose number is not the newest stops.
    login_number: AtomicU64,
    /// Held during a pass and disconnecting: never two at once.
    working: Mutex<()>,
    guard: writeguard::State,
}

/// The work behind the page; cheap to clone.
#[derive(Clone)]
pub struct Hub {
    engine: Arc<Engine>,
    /// The last handle that goes ends the worker.
    _life: Arc<Life>,
}

struct Life(Weak<Engine>);

impl Drop for Life {
    fn drop(&mut self) {
        if let Some(engine) = self.0.upgrade() {
            engine.end();
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Engine {
    fn change(&self, edit: impl FnOnce(&mut View)) {
        let mut view = lock(&self.view);
        edit(&mut view);
        view.generation += 1;
    }

    fn end(&self) {
        let _wishes = lock(&self.wishes);
        self.stop.store(true, Ordering::SeqCst);
        self.login_number.fetch_add(1, Ordering::SeqCst);
        self.wake.notify_all();
    }

    fn open(&self) -> bool {
        lock(&self.view).access.open()
    }

    fn state(&self) -> Result<State, KartellError> {
        state::load(&self.paths, self.session.client().site())
    }

    fn keep(&self, state: &State) -> Result<(), KartellError> {
        state::save(&self.paths, self.session.client().site(), state)
    }

    /// Asks the secret store whether this computer is connected and shows it.
    fn look(&self) -> bool {
        let connected = self.session.connected();
        let state = self.state().unwrap_or_default();
        self.change(|view| {
            view.connected = Some(matches!(connected, Ok(true)));
            view.uses_file = self.session.uses_file();
            if let Err(error) = connected {
                view.error = Some(error);
            }
            if view.connected == Some(true) {
                show_state(view, &state);
            }
        });
        matches!(connected, Ok(true))
    }

    /// [`Engine::pass`] with everything shown around it; what failed is noted without a key or an address.
    fn guarded_pass(&self) -> Result<(), KartellError> {
        let _working = lock(&self.working);
        // A change from now on is one for the next pass.
        lock(&self.wishes).changed = None;
        self.change(|view| {
            view.work = Some(Work::Reading);
            view.error = None;
        });
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.pass()))
            .unwrap_or(Err(KartellError::new(crate::kartell::E_ANSWER)));
        if let Err(error) = &result
            && !matches!(error.code, E_NETWORK | E_LOCKED | E_GONE)
        {
            crate::errors::note("kartell.pass", error);
        }
        self.change(|view| {
            view.work = None;
            view.error = result.err();
            if result.is_err_and(|e| matches!(e.code, E_RELOGIN | E_GONE)) {
                view.connected = Some(false);
                view.comparison = None;
                view.confirm = None;
            }
            if result.is_err_and(|e| matches!(e.code, E_SCOPE | E_MEMBER)) {
                view.comparison = None;
            }
        });
        let now = (self.clock)();
        let mut wishes = lock(&self.wishes);
        match result {
            Ok(()) => {
                wishes.failures = 0;
                wishes.next = now + CADENCE;
            }
            Err(error) if error.passing() => {
                let wait = RETRY * f64::from(1u32 << wishes.failures.min(5));
                wishes.failures += 1;
                wishes.next = now + wait.min(CADENCE);
                wishes.not_before = now + error.retry_after.unwrap_or(0) as f64;
            }
            Err(_) => wishes.halted = true,
        }
        result
    }

    fn part(&self) {
        let _working = lock(&self.working);
        self.change(|view| {
            view.work = Some(Work::Disconnecting);
            view.error = None;
        });
        let result = self.session.disconnect();
        if result.is_ok()
            && let Ok(mut state) = self.state()
        {
            state.forget_member();
            let _ = self.keep(&state);
        }
        if result.is_ok() {
            *lock(&self.memory) = pass::Memory::default();
        }
        self.change(|view| {
            view.work = None;
            match result {
                Ok(worth_nothing) => {
                    view.connected = Some(false);
                    view.comparison = None;
                    view.confirm = None;
                    view.approved = false;
                    view.preview_changed = false;
                    view.parted = Some(if worth_nothing { Parted::Everywhere } else { Parted::HereOnly });
                }
                Err(error) => view.error = Some(error),
            }
        });
    }

    /// The worker: waits for a button or the time and does the work.
    fn work(self: Arc<Self>) {
        writeguard::adopt(&self.guard);
        let mut connected = self.look();
        while !self.stop.load(Ordering::SeqCst) {
            let (read, disconnect) = {
                let mut wishes = lock(&self.wishes);
                let now = (self.clock)();
                let due = connected && !wishes.halted && now >= wishes.due();
                if !(due || wishes.read || wishes.disconnect) {
                    let wait =
                        if connected && !wishes.halted { (wishes.due() - now).clamp(0.05, 60.0) } else { 3600.0 };
                    drop(self.wake.wait_timeout(wishes, Duration::from_secs_f64(wait)));
                    continue;
                }
                (due || std::mem::take(&mut wishes.read), std::mem::take(&mut wishes.disconnect))
            };
            if disconnect {
                self.part();
            } else if read {
                let _ = self.guarded_pass();
            }
            connected = lock(&self.view).connected == Some(true);
        }
    }

    fn current(&self, number: u64) -> bool {
        self.login_number.load(Ordering::SeqCst) == number
    }

    /// Tries `token` and keeps it when the website knows it.
    fn login(&self, number: u64, token: &str) -> Result<(), KartellError> {
        self.session.check(token)?;
        let _working = lock(&self.working);
        if !self.current(number) {
            return Err(KartellError::new(E_GONE));
        }
        self.session.take(token)?;
        if !self.current(number) {
            self.session.drop_token(token);
            return Err(KartellError::new(E_GONE));
        }
        Ok(())
    }
}

fn show_state(view: &mut View, state: &State) {
    crate::streamer::learn(&state.member);
    view.member.clone_from(&state.member);
    view.connected_at = state.connected_at;
    view.last_sync = state.last_sync;
    view.approved = state.approved;
}

/// What the work needs from the program.
pub struct Setup {
    pub session: Session,
    pub paths: Arc<Paths>,
    pub access: Access,
    pub clock: Clock,
}

/// The connection of this machine on `paths`: the secrets in `secret_host`'s folder, the address of this build.
pub fn system_session(
    paths: &Paths,
    secret_host: &crate::paths::Host,
    transport: Arc<dyn crate::basetool::http::Transport>,
) -> Session {
    let site = crate::kartell::site::access(paths).site();
    let client = Client::new(transport, site, crate::edition::VERSION).with_channel_gate(paths.sync_gate());
    let secrets = crate::basetool::secrets::SystemSecrets::from_host(secret_host);
    Session::new(client, Arc::new(secrets))
}

impl Hub {
    fn build(setup: Setup) -> Hub {
        let view = View {
            generation: 0,
            access: setup.access,
            connected: None,
            login: None,
            work: None,
            error: None,
            parted: None,
            member: String::new(),
            connected_at: None,
            read_at: None,
            last_sync: None,
            comparison: None,
            approved: false,
            preview_changed: false,
            may_write: false,
            confirm: None,
            uses_file: false,
        };
        let engine = Arc::new(Engine {
            session: setup.session,
            paths: setup.paths,
            clock: setup.clock,
            view: Mutex::new(view),
            wishes: Mutex::default(),
            memory: Mutex::default(),
            wake: Condvar::new(),
            stop: AtomicBool::new(false),
            login_number: AtomicU64::new(0),
            working: Mutex::new(()),
            guard: writeguard::state(),
        });
        Hub { _life: Arc::new(Life(Arc::downgrade(&engine))), engine }
    }

    /// Without a worker: work only through [`Hub::pass_now`], [`Hub::disconnect_now`] (tools, checks).
    pub fn without_worker(setup: Setup) -> Hub {
        Hub::build(setup)
    }

    /// Starts the worker. A program that may not speak to the website has none.
    pub fn start(setup: Setup) -> Hub {
        let hub = Hub::build(setup);
        if hub.engine.open() {
            lock(&SAVED).push((data_folder(&hub.engine.paths), Arc::downgrade(&hub.engine)));
            let engine = hub.engine.clone();
            let _ =
                std::thread::Builder::new().name("kartell-hangar".into()).spawn_with_language(move || engine.work());
        } else {
            hub.engine.change(|view| view.connected = Some(false));
        }
        hub
    }

    /// What the page draws now.
    pub fn view(&self) -> View {
        lock(&self.engine.view).clone()
    }

    /// Whether anything runs in the background.
    pub fn working(&self) -> bool {
        let view = lock(&self.engine.view);
        view.work.is_some() || (view.connected.is_none() && view.access.open()) || view.login == Some(Login::Checking)
    }

    /// Whether a test channel of the game holds everything back.
    pub fn paused(&self) -> bool {
        self.engine.session.client().paused()
    }

    pub fn now(&self) -> f64 {
        (self.engine.clock)()
    }

    /// Tries the token the member pasted and keeps it; a try running before ends.
    pub fn connect(&self, token: &str) {
        if !self.engine.open() {
            self.engine.change(|view| view.login = Some(Login::Failed(KartellError::new(E_LOCKED))));
            return;
        }
        let number = self.engine.login_number.fetch_add(1, Ordering::SeqCst) + 1;
        self.engine.change(|view| {
            view.login = Some(Login::Checking);
            view.parted = None;
            view.error = None;
        });
        let engine = self.engine.clone();
        let token = crate::text::py_strip(token).to_string();
        let spawned = std::thread::Builder::new().name("kartell-anmeldung".into()).spawn_with_language(move || {
            writeguard::adopt(&engine.guard);
            let result = engine.login(number, &token);
            if !engine.current(number) {
                return;
            }
            engine.change(|view| match result {
                Ok(()) => {
                    view.login = None;
                    view.connected = Some(true);
                    view.comparison = None;
                }
                Err(error) => view.login = Some(Login::Failed(error)),
            });
            if result.is_ok() {
                engine.ask(|wishes| {
                    wishes.read = true;
                    wishes.halted = false;
                });
            }
        });
        if spawned.is_err() {
            self.engine.change(|view| view.login = Some(Login::Failed(KartellError::new(E_FILE))));
        }
    }

    /// Ends the try that runs, or forgets how the last one failed.
    pub fn cancel_login(&self) {
        self.engine.login_number.fetch_add(1, Ordering::SeqCst);
        self.engine.change(|view| view.login = None);
    }

    /// Reads both sides again.
    pub fn refresh(&self) {
        self.engine.ask(|wishes| {
            wishes.read = true;
            wishes.halted = false;
        });
    }

    /// Starts the sync with `seen`, the preview the member had in view. Where both sides are no longer like that,
    /// nothing is changed and the new preview is shown ([`View::preview_changed`]).
    pub fn start_sync(&self, seen: &Arc<Comparison>) {
        lock(&self.engine.memory).approve = Some(seen.clone());
        self.engine.change(|view| view.preview_changed = false);
        self.refresh();
    }

    /// Keeps a ship type out of the sync, or takes it in again.
    pub fn leave_out(&self, ship_type: &str, out: bool) {
        lock(&self.engine.memory).leave_out.push((ship_type.to_string(), out));
        self.refresh();
    }

    /// Answers the question about one ship type (`Some`) or about all that are open in `seen`, the comparison the
    /// member had in view, for its numbers.
    pub fn answer(&self, seen: &Comparison, ship_type: Option<&str>, choice: Choice) {
        {
            let mut memory = lock(&self.engine.memory);
            for (row, _) in seen.listed(Group::Questions) {
                if ship_type.is_none_or(|id| id == row.type_id) {
                    memory.answers.insert(row.type_id.clone(), Answer::to(row, choice));
                    if choice == Choice::Keep {
                        memory.asked.remove(&row.type_id);
                        memory.confirmed.remove(&row.type_id);
                    }
                }
            }
        }
        self.refresh();
    }

    /// Answers whether the many removals in `seen` are meant. "No" takes those answers back: the questions are open
    /// again.
    pub fn confirm_removals(&self, seen: &Removals, yes: bool) {
        {
            let mut memory = lock(&self.engine.memory);
            let (asked, later) =
                std::mem::take(&mut memory.asked).into_iter().partition::<BTreeSet<_>, _>(|id| seen.types.contains(id));
            memory.asked = later;
            if yes {
                memory.confirmed.extend(asked);
            } else {
                memory.answers.retain(|id, answer| answer.choice == Choice::Keep || !asked.contains(id));
            }
        }
        self.engine.change(|view| view.confirm = None);
        self.refresh();
    }

    pub fn disconnect(&self) {
        self.engine.ask(|wishes| wishes.disconnect = true);
    }

    /// Asks the secret store right here (without a worker).
    pub fn look_now(&self) -> bool {
        self.engine.look()
    }

    /// One pass right here, waiting for a running one.
    ///
    /// # Errors
    ///
    /// Why it failed.
    pub fn pass_now(&self) -> Result<(), KartellError> {
        self.engine.guarded_pass()
    }

    pub fn disconnect_now(&self) {
        self.engine.part();
    }

    /// Ends the worker after the work it is at, without waiting for it.
    pub fn stop(&self) {
        self.engine.end();
    }
}

/// The running hubs by the folder of their data.
static SAVED: Mutex<Vec<(String, Weak<Engine>)>> = Mutex::new(Vec::new());

fn data_folder(paths: &Paths) -> String {
    crate::pypath::Flavor::native().dirname(&paths.app_file(hangar::FILE))
}

/// Called after a write of the hangar: the next pass follows soon and takes the changes of a minute together. What a
/// pass writes itself does not count.
pub fn store_saved(file: &str) {
    let flavor = crate::pypath::Flavor::native();
    if pass::writes_itself() || flavor.basename(file) != hangar::FILE {
        return;
    }
    let folder = flavor.dirname(file);
    let engines: Vec<Arc<Engine>> = {
        let mut all = lock(&SAVED);
        all.retain(|(_, engine)| engine.strong_count() > 0);
        all.iter().filter(|(own, _)| *own == folder).filter_map(|(_, engine)| engine.upgrade()).collect()
    };
    for engine in engines {
        let now = (engine.clock)();
        engine.ask(|wishes| {
            wishes.changed.get_or_insert(now);
        });
    }
}

impl Engine {
    fn ask(&self, edit: impl FnOnce(&mut Wishes)) {
        edit(&mut lock(&self.wishes));
        self.wake.notify_all();
    }
}

mod pass;
#[cfg(test)]
mod tests;
