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

//! The variable of the user's environment that makes Star Citizen serve its telemetry under Windows:
//! `GRPC_CLIENT_SERVER_ENABLED=true`. The game takes it over from the RSI Launcher, which takes it from the
//! environment of the user when it starts; the switch "Spieltelemetrie lesen" writes it there and takes it out.
//!
//! Rules: VerseKit only writes `true` and only where the variable is missing; another value stays as it is and is
//! told. It takes the variable out only when the player switches the telemetry off and the value is `true`. On
//! Linux and macOS nothing is written: there the switch only decides about the reading.

use std::sync::Arc;

use crate::jsonio::Value;
use crate::paths::{Host, Paths};

/// The name of the variable.
pub const NAME: &str = "GRPC_CLIENT_SERVER_ENABLED";
/// The value that switches the telemetry of the game on.
pub const VALUE: &str = "true";
/// The setting with the time (Unix seconds) VerseKit wrote the variable; 0 or missing when it did not.
pub const SETTING_SINCE: &str = "spieltelemetrie_variable_seit";

/// When the programs that pass the environment on to the game started (Unix seconds), of those that run now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Started {
    /// The RSI Launcher, the earliest of its processes.
    pub launcher: Option<f64>,
    /// The game (`StarCitizen.exe`), the earliest of its processes.
    pub game: Option<f64>,
}

impl Started {
    /// The earliest start of both, `None` when neither runs.
    pub fn earliest(self) -> Option<f64> {
        match (self.launcher, self.game) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
}

/// Where the variable lives and what runs on this computer; in the tests a stand-in.
pub trait Environment: Send + Sync {
    /// Whether this system has such a variable for the game (Windows only).
    fn possible(&self) -> bool;
    /// The value of the variable of the user, `None` when it is missing.
    fn get(&self) -> Option<String>;
    /// Writes the variable of the user with `value`.
    fn put(&self, value: &str) -> Result<(), String>;
    /// Takes the variable of the user out.
    fn remove(&self) -> Result<(), String>;
    /// Tells the running programs that the environment changed, so that programs started after it take it over.
    fn announce(&self);
    /// When the launcher and the game that run now started.
    fn started(&self) -> Started;
    /// Whether the game serves the telemetry now (something answers on its port).
    fn served(&self) -> bool;
}

/// The environment of the system this program runs on.
pub fn real() -> Arc<dyn Environment> {
    #[cfg(windows)]
    {
        Arc::new(system::System)
    }
    #[cfg(not(windows))]
    {
        Arc::new(Absent)
    }
}

/// The environment for the data of `host`: the real one only on the player's own data on the system itself; for a
/// copy of the data (`--daten`), a data folder named from outside and a test machine, one that writes nothing.
pub fn for_host(host: &Host) -> Arc<dyn Environment> {
    let own = host.registry
        && host.copy.is_none()
        && host.var_set(crate::envvars::ENV_HOME).is_none()
        && host.var_set(crate::paths::ENV_TEST_MACHINE).is_none();
    if own { real() } else { Arc::new(Absent) }
}

/// No variable for the game: Linux, macOS, copies of the data, the tests.
pub struct Absent;

impl Environment for Absent {
    fn possible(&self) -> bool {
        false
    }
    fn get(&self) -> Option<String> {
        None
    }
    fn put(&self, _value: &str) -> Result<(), String> {
        Ok(())
    }
    fn remove(&self) -> Result<(), String> {
        Ok(())
    }
    fn announce(&self) {}
    fn started(&self) -> Started {
        Started::default()
    }
    fn served(&self) -> bool {
        false
    }
}

/// Whether a value switches the telemetry on as VerseKit writes it.
pub fn is_on(value: &str) -> bool {
    value.trim().eq_ignore_ascii_case(VALUE)
}

/// What a change of the switch, or the look at the start, did to the variable.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Nothing to do: the variable already stands as the switch wants it, or the system has none.
    Kept,
    /// Written now. `running`: the launcher or the game ran already; the game gets it after the next start of the
    /// launcher.
    Set { running: bool },
    /// Taken out now.
    Removed,
    /// Another value stands there; VerseKit leaves it as it is.
    Foreign(String),
    /// The system refused the change.
    Failed(String),
}

/// The variable after the switch was turned by the player: on writes it where it is missing, off takes out `true`.
pub fn switch(paths: &Paths, env: &dyn Environment, on: bool) -> Outcome {
    align(paths, env, on, true)
}

/// The variable at the start of VerseKit: with the switch on it is written where it is missing; with the switch off
/// it is left alone.
pub fn at_start(paths: &Paths, env: &dyn Environment) -> Outcome {
    align(paths, env, super::enabled(paths), false)
}

fn align(paths: &Paths, env: &dyn Environment, on: bool, by_hand: bool) -> Outcome {
    if !env.possible() {
        return Outcome::Kept;
    }
    match (on, env.get()) {
        (true, None) => match env.put(VALUE) {
            Ok(()) => {
                paths.set_setting(SETTING_SINCE, Value::int(now() as i64));
                env.announce();
                Outcome::Set { running: env.started().earliest().is_some() }
            }
            Err(error) => Outcome::Failed(error),
        },
        (true, Some(value)) if is_on(&value) => Outcome::Kept,
        (true, Some(value)) => Outcome::Foreign(value),
        (false, None) => {
            forget(paths);
            Outcome::Kept
        }
        (false, Some(value)) if is_on(&value) && by_hand => match env.remove() {
            Ok(()) => {
                forget(paths);
                env.announce();
                Outcome::Removed
            }
            Err(error) => Outcome::Failed(error),
        },
        (false, Some(value)) if by_hand && !is_on(&value) => Outcome::Foreign(value),
        (false, Some(_)) => Outcome::Kept,
    }
}

fn forget(paths: &Paths) {
    if since(paths).is_some() {
        paths.set_setting(SETTING_SINCE, Value::int(0));
    }
}

/// When VerseKit wrote the variable (Unix seconds), `None` when it did not.
pub fn since(paths: &Paths) -> Option<f64> {
    let at = paths.setting_int(SETTING_SINCE, 0, Some(0), None);
    (at > 0).then_some(at as f64)
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

/// What the page tells under the switch.
#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    /// Nothing to tell.
    Nothing,
    /// Another value stands in the variable; the game serves no telemetry with it.
    Foreign(String),
    /// The launcher or the game ran before VerseKit wrote the variable: it works after the next start of the launcher.
    AfterRestart,
    /// The game runs and everything is set, but no telemetry comes: how to start the launcher anew.
    HowToRestart,
}

/// What the system looked like at one look.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// The value of the variable.
    pub value: Option<String>,
    /// When the launcher and the game started.
    pub started: Started,
    /// Whether the telemetry is served.
    pub served: bool,
}

impl Look {
    /// Looks at the system now.
    pub fn take(env: &dyn Environment) -> Look {
        if !env.possible() {
            return Look::default();
        }
        Look { value: env.get(), started: env.started(), served: env.served() }
    }
}

/// The hint for the switch `on`, the look at the system and the time VerseKit wrote the variable.
pub fn hint(on: bool, look: &Look, since: Option<f64>) -> Hint {
    let Some(value) = look.value.as_deref() else { return Hint::Nothing };
    if !on {
        return Hint::Nothing;
    }
    if !is_on(value) {
        return Hint::Foreign(value.to_string());
    }
    if look.served {
        return Hint::Nothing;
    }
    if let (Some(at), Some(first)) = (since, look.started.earliest())
        && first < at
    {
        return Hint::AfterRestart;
    }
    if look.started.game.is_some() { Hint::HowToRestart } else { Hint::Nothing }
}

/// The program files that pass the environment on to the game, in lower case.
#[cfg(windows)]
const LAUNCHER: &str = "rsi launcher.exe";
#[cfg(windows)]
const GAME: &str = "starcitizen.exe";

#[cfg(windows)]
pub(crate) use system::process_start;

#[cfg(windows)]
mod system {
    use super::{Environment, GAME, LAUNCHER, NAME, Started};
    use crate::autostart::windows as registry;

    /// The key of the user's environment.
    const KEY: &str = "Environment";
    /// How long a program may take to take the news of the changed environment.
    const ANNOUNCE_WAIT_MS: u32 = 2000;

    pub struct System;

    impl Environment for System {
        fn possible(&self) -> bool {
            true
        }
        fn get(&self) -> Option<String> {
            registry::get(KEY, NAME)
        }
        fn put(&self, value: &str) -> Result<(), String> {
            registry::put(KEY, NAME, value)
        }
        fn remove(&self) -> Result<(), String> {
            registry::remove(KEY, NAME)
        }
        fn announce(&self) {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
            };
            let what = crate::jsonio::wide(KEY);
            let mut result = 0usize;
            // SAFETY: `what` is a zero-ended wide string that lives through the call; hung programs are skipped.
            unsafe {
                SendMessageTimeoutW(
                    HWND_BROADCAST,
                    WM_SETTINGCHANGE,
                    0,
                    what.as_ptr() as isize,
                    SMTO_ABORTIFHUNG,
                    ANNOUNCE_WAIT_MS,
                    &mut result,
                );
            }
        }
        fn started(&self) -> Started {
            let mut started = Started::default();
            for process in crate::edition::running_processes().unwrap_or_default() {
                let name = process.name.to_lowercase();
                let slot = match name.as_str() {
                    LAUNCHER => &mut started.launcher,
                    GAME => &mut started.game,
                    _ => continue,
                };
                if let Some(at) = start_of(process.pid) {
                    *slot = Some(slot.map_or(at, |was: f64| was.min(at)));
                }
            }
            started
        }
        fn served(&self) -> bool {
            std::net::TcpStream::connect_timeout(&crate::telemetry::ADDRESS, std::time::Duration::from_millis(300))
                .is_ok()
        }
    }

    /// When the process `pid` started, in whole seconds since 1970.
    pub(crate) fn process_start(pid: u32) -> Option<u64> {
        start_of(pid).map(|at| at as u64)
    }

    /// When the process `pid` started (Unix seconds).
    fn start_of(pid: u32) -> Option<f64> {
        use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
        use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
        // Seconds between 1601-01-01 (the start of FILETIME) and 1970-01-01.
        const EPOCH_GAP: f64 = 11_644_473_600.0;
        // SAFETY: only asks for the times; the handle is closed below.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return None;
        }
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        // SAFETY: four FILETIME values to write into; the handle is open.
        let ok = unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) } != 0;
        // SAFETY: the handle from above, closed once.
        unsafe { CloseHandle(handle) };
        let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
        (ok && ticks > 0).then_some(ticks as f64 / 1e7 - EPOCH_GAP)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// A stand-in for the environment that keeps the variable in memory and counts what was done.
    #[derive(Default)]
    pub struct Memory {
        value: Mutex<Option<String>>,
        refuse: bool,
        announced: Mutex<u32>,
        started: Started,
        served: bool,
    }

    impl Memory {
        fn with(value: Option<&str>) -> Memory {
            Memory { value: Mutex::new(value.map(String::from)), ..Memory::default() }
        }
        fn value(&self) -> Option<String> {
            self.value.lock().unwrap().clone()
        }
        fn announced(&self) -> u32 {
            *self.announced.lock().unwrap()
        }
    }

    impl Environment for Memory {
        fn possible(&self) -> bool {
            true
        }
        fn get(&self) -> Option<String> {
            self.value()
        }
        fn put(&self, value: &str) -> Result<(), String> {
            if self.refuse {
                return Err("registry 5".into());
            }
            *self.value.lock().unwrap() = Some(value.to_string());
            Ok(())
        }
        fn remove(&self) -> Result<(), String> {
            if self.refuse {
                return Err("registry 5".into());
            }
            *self.value.lock().unwrap() = None;
            Ok(())
        }
        fn announce(&self) {
            *self.announced.lock().unwrap() += 1;
        }
        fn started(&self) -> Started {
            self.started
        }
        fn served(&self) -> bool {
            self.served
        }
    }

    struct Folder {
        paths: Paths,
        root: std::path::PathBuf,
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn folder(name: &str) -> Folder {
        let root =
            std::env::temp_dir().join(format!("versekit-telemetrie-variable-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let text = root.to_string_lossy().into_owned();
        let mut host = crate::paths::Host::current().contained(&text);
        // A data folder named from outside would be one folder for all tests, with one switch for all of them.
        host.remove_var(crate::envvars::ENV_HOME);
        Folder { paths: Paths::new(host), root }
    }

    #[test]
    fn switching_on_writes_true_where_it_is_missing_and_tells_the_programs() {
        let f = folder("an");
        let env = Memory::with(None);
        assert_eq!(switch(&f.paths, &env, true), Outcome::Set { running: false });
        assert_eq!(env.value().as_deref(), Some("true"));
        assert_eq!(env.announced(), 1);
        assert!(since(&f.paths).is_some(), "the time it was written is kept");
        // Again: nothing more to do.
        assert_eq!(switch(&f.paths, &env, true), Outcome::Kept);
        assert_eq!(env.announced(), 1);
    }

    #[test]
    fn a_running_launcher_or_game_is_told_with_the_write() {
        let f = folder("laeuft");
        let env = Memory { started: Started { launcher: Some(10.0), game: None }, ..Memory::with(None) };
        assert_eq!(switch(&f.paths, &env, true), Outcome::Set { running: true });
    }

    #[test]
    fn another_value_is_never_written_over_nor_taken_out_but_told() {
        let f = folder("fremd");
        for value in ["false", "1", ""] {
            let env = Memory::with(Some(value));
            assert_eq!(switch(&f.paths, &env, true), Outcome::Foreign(value.to_string()));
            assert_eq!(switch(&f.paths, &env, false), Outcome::Foreign(value.to_string()));
            assert_eq!(at_start(&f.paths, &env), Outcome::Foreign(value.to_string()), "on by default");
            assert_eq!(env.value().as_deref(), Some(value), "{value}: left as it was");
            assert_eq!(env.announced(), 0);
        }
    }

    #[test]
    fn switching_off_takes_out_true_only() {
        let f = folder("aus");
        for value in ["true", " TRUE "] {
            let env = Memory::with(Some(value));
            assert_eq!(switch(&f.paths, &env, false), Outcome::Removed, "{value}");
            assert_eq!(env.value(), None);
            assert_eq!(env.announced(), 1);
        }
        let env = Memory::with(None);
        assert_eq!(switch(&f.paths, &env, false), Outcome::Kept);
        assert_eq!(env.announced(), 0);
    }

    #[test]
    fn switching_off_forgets_the_time_it_was_written() {
        let f = folder("vergessen");
        let env = Memory::with(None);
        switch(&f.paths, &env, true);
        switch(&f.paths, &env, false);
        assert_eq!(since(&f.paths), None);
    }

    #[test]
    fn the_start_writes_the_missing_variable_when_the_switch_is_on_which_it_is_by_default() {
        let f = folder("start");
        let env = Memory::with(None);
        assert_eq!(at_start(&f.paths, &env), Outcome::Set { running: false });
        assert_eq!(env.value().as_deref(), Some("true"));
    }

    #[test]
    fn the_start_with_the_switch_off_leaves_the_variable_alone() {
        let f = folder("start-aus");
        f.paths.set_setting(crate::telemetry::SETTING, Value::Bool(false));
        for value in [Some("true"), None, Some("false")] {
            let env = Memory::with(value);
            assert_eq!(at_start(&f.paths, &env), Outcome::Kept);
            assert_eq!(env.value().as_deref(), value);
        }
    }

    #[test]
    fn a_refused_write_is_a_failure_and_keeps_no_time() {
        let f = folder("verweigert");
        let env = Memory { refuse: true, ..Memory::with(None) };
        assert!(matches!(switch(&f.paths, &env, true), Outcome::Failed(_)));
        assert_eq!(since(&f.paths), None);
        let env = Memory { refuse: true, ..Memory::with(Some("true")) };
        assert!(matches!(switch(&f.paths, &env, false), Outcome::Failed(_)));
    }

    #[test]
    fn a_system_without_the_variable_writes_nothing() {
        let f = folder("ohne");
        assert_eq!(switch(&f.paths, &Absent, true), Outcome::Kept);
        assert_eq!(at_start(&f.paths, &Absent), Outcome::Kept);
        assert_eq!(since(&f.paths), None);
        assert_eq!(Look::take(&Absent), Look::default());
    }

    #[test]
    fn a_copy_a_named_data_folder_and_a_test_machine_get_no_real_environment() {
        let mut copy = crate::paths::Host::current();
        copy.copy = Some("C:/kopie".into());
        assert!(!for_host(&copy).possible());
        let mut named = crate::paths::Host::current();
        named.set_var(crate::envvars::ENV_HOME, "C:/daten");
        assert!(!for_host(&named).possible());
        let mut test = crate::paths::Host::current();
        test.set_var(crate::paths::ENV_TEST_MACHINE, "C:/test");
        assert!(!for_host(&test).possible());
        let mut no_registry = crate::paths::Host::current();
        no_registry.registry = false;
        assert!(!for_host(&no_registry).possible());
    }

    fn look(value: Option<&str>, launcher: Option<f64>, game: Option<f64>, served: bool) -> Look {
        Look { value: value.map(String::from), started: Started { launcher, game }, served }
    }

    #[test]
    fn the_hint_tells_what_to_do_and_nothing_when_all_is_well() {
        let at = Some(100.0);
        // Served: nothing to tell.
        assert_eq!(hint(true, &look(Some("true"), Some(50.0), Some(60.0), true), at), Hint::Nothing);
        // Launcher started before the write: works after its next start.
        assert_eq!(hint(true, &look(Some("true"), Some(50.0), None, false), at), Hint::AfterRestart);
        assert_eq!(hint(true, &look(Some("true"), None, Some(50.0), false), at), Hint::AfterRestart);
        // Started after the write, game runs, nothing served: how to restart.
        assert_eq!(hint(true, &look(Some("true"), Some(150.0), Some(160.0), false), at), Hint::HowToRestart);
        // Set by the player before, game runs, nothing served: how to restart.
        assert_eq!(hint(true, &look(Some("true"), Some(150.0), Some(160.0), false), None), Hint::HowToRestart);
        // Only the launcher, started after: the game is not there yet.
        assert_eq!(hint(true, &look(Some("true"), Some(150.0), None, false), at), Hint::Nothing);
        // Another value.
        assert_eq!(hint(true, &look(Some("0"), None, None, false), at), Hint::Foreign("0".into()));
        // Switched off, or no variable on this system: nothing.
        assert_eq!(hint(false, &look(Some("0"), Some(50.0), Some(60.0), false), at), Hint::Nothing);
        assert_eq!(hint(true, &look(None, Some(50.0), Some(60.0), false), at), Hint::Nothing);
    }
}
