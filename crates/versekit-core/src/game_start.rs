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

//! Starting the game: where the starter is (`paths.game_starter`), how the entered
//! command is split (`_start_command`), the start itself (`start_game`) and the
//! MangoHud switch (`mangohud.py`).
//!
//! ⚠ The start goes through [`Spawner`]: the self-checks and the tests put a
//! [`Recorder`] in its place, so no launcher and no game is ever started by them.
//!
//! The start programs of 4.12 (`start_programs`: a program that replaces the RSI
//! Launcher or runs with it) are not part of this module; they belong to the
//! package for the settings of the game.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::language::t;
use crate::paths::{Paths, is_file};
use crate::pypath::Flavor;

/// The setting with the own start command (Lutris, Heroic, Flatpak or a script).
pub const STARTER_SETTING: &str = "spielstarter";

/// The setting that switches MangoHud on for the start (Linux only).
pub const MANGOHUD_SETTING: &str = "mangohud";

/// The name of the script the LUG Helper puts into the Wine prefix.
const LINUX_SCRIPT: &str = "sc-launch.sh";

/// Where the package manager puts the Vulkan layer of MangoHud.
const LAYER_DIRS: [&str; 6] = [
    "/usr/share/vulkan/implicit_layer.d",
    "/usr/local/share/vulkan/implicit_layer.d",
    "/etc/vulkan/implicit_layer.d",
    "/etc/xdg/vulkan/implicit_layer.d",
    "~/.local/share/vulkan/implicit_layer.d",
    "~/.config/vulkan/implicit_layer.d",
];

/// What the game is started with, or `None`: the entered command, else the launcher
/// of Windows or the script of the LUG Helper.
///
/// A start command entered by hand counts even when no such file exists (it may be a
/// command with arguments). Nothing found: no button, a button that does nothing is
/// worse than none.
pub fn game_starter(paths: &Paths) -> Option<String> {
    // `Paths::setting` already strips the text and gives nothing for an empty one, as 4.12 does.
    if let Some(custom) = paths.setting(STARTER_SETTING) {
        return Some(custom);
    }
    let f = paths.host.flavor;
    let game = paths.game_folder();
    if f == Flavor::Windows {
        let mut places: Vec<String> = Vec::new();
        // Next to the game folder first: …\Roberts Space Industries\StarCitizen\LIVE is the game,
        // …\Roberts Space Industries\RSI Launcher the launcher. Fixed places miss other drives.
        if let Some(game) = &game {
            let rsi = f.dirname(&f.dirname(game));
            places.push(f.join_all(&rsi, &["RSI Launcher", "RSI Launcher.exe"]));
            places.push(f.join_all(&f.dirname(&rsi), &["RSI Launcher", "RSI Launcher.exe"]));
        }
        // What Windows knows beats every list.
        if let Some(found) = paths.launcher_from_registry() {
            places.push(found);
        }
        for name in ["LOCALAPPDATA", "PROGRAMFILES", "PROGRAMW6432"] {
            let Some(root) = paths.host.var(name).filter(|r| !r.is_empty()) else { continue };
            places.push(f.join_all(root, &["Programs", "RSI Launcher", "RSI Launcher.exe"]));
            places.push(f.join_all(root, &["RSI Launcher", "RSI Launcher.exe"]));
            places.push(f.join_all(root, &["Roberts Space Industries", "RSI Launcher", "RSI Launcher.exe"]));
        }
        return places.into_iter().find(|p| is_file(p));
    }
    // The LUG Helper starts nothing itself: the script it makes in the prefix does. The prefix lies
    // above `drive_c`, so the way goes from the game folder up to it.
    let mut places: Vec<String> = Vec::new();
    if let Some(game) = &game {
        let mut path = absolute(game);
        loop {
            let parent = f.dirname(&path);
            if parent == path {
                break;
            }
            if f.basename(&path).to_lowercase() == "drive_c" {
                places.push(f.join(&parent, LINUX_SCRIPT));
                break;
            }
            path = parent;
        }
    }
    // The usual place of the LUG Helper, in case the game folder is not known (yet).
    places.push(f.join_all(&paths.host.home(), &["Games", "star-citizen", LINUX_SCRIPT]));
    // No fall back to the helper itself: it would be found, the button would show, and do nothing.
    places.into_iter().find(|p| is_file(p) && is_executable(p))
}

/// `os.path.abspath` of an existing or planned path: made absolute against the working folder.
fn absolute(path: &str) -> String {
    if Path::new(path).is_absolute() {
        return path.to_string();
    }
    std::env::current_dir().map_or_else(|_| path.to_string(), |dir| dir.join(path).to_string_lossy().into_owned())
}

#[cfg(unix)]
fn is_executable(path: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(_path: &str) -> bool {
    true
}

/// The list `Command` needs from the entered text.
///
/// ⚠ A start command is not always a file name: `flatpak run org.starcitizen-lug.Helper` or
/// `lutris rungame/star-citizen` are commands with arguments, split as a shell would split them
/// (with quotes for paths with blanks). A file that exists is NOT split, or
/// `/home/me/My Games/sc-launch.sh` would fall into three parts.
pub fn start_command(starter: &str, flavor: Flavor) -> Vec<String> {
    if Path::new(starter).exists() {
        return vec![starter.to_string()];
    }
    match shlex_split(starter, flavor != Flavor::Windows) {
        Some(parts) if !parts.is_empty() => parts,
        // An unpaired quote or the like: the text stays one piece.
        _ => vec![starter.to_string()],
    }
}

/// Python's `shlex.split(text, posix=posix)` (without comments). `None` for a quote that is not closed
/// or an escape at the end (Python raises `ValueError`).
///
/// ⚠ Without `posix` (Windows) the quotes stay in the pieces and a piece that begins with a quote ends
/// at the closing one, as in Python.
pub fn shlex_split(text: &str, posix: bool) -> Option<Vec<String>> {
    #[derive(PartialEq)]
    enum State {
        Between,
        Word,
        Single,
        Double,
    }
    let blank = |c: char| matches!(c, ' ' | '\t' | '\r' | '\n');
    let mut out = Vec::new();
    let mut token = String::new();
    let mut state = State::Between;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match state {
            State::Between | State::Word => {
                if blank(c) {
                    if state == State::Word {
                        out.push(std::mem::take(&mut token));
                    }
                    state = State::Between;
                } else if c == '\'' || c == '"' {
                    if posix {
                        // An empty pair of quotes still makes a piece: the state is a word.
                        state = if c == '\'' { State::Single } else { State::Double };
                    } else if state == State::Between {
                        token.push(c);
                        state = if c == '\'' { State::Single } else { State::Double };
                    } else {
                        token.push(c);
                    }
                } else if c == '\\' && posix {
                    token.push(chars.next()?);
                    state = State::Word;
                } else {
                    token.push(c);
                    state = State::Word;
                }
            }
            State::Single | State::Double => {
                let closing = if state == State::Single { '\'' } else { '"' };
                if c == closing {
                    if posix {
                        state = State::Word;
                    } else {
                        // Without posix the piece ends at the closing quote.
                        token.push(c);
                        out.push(std::mem::take(&mut token));
                        state = State::Between;
                    }
                } else if c == '\\' && posix && state == State::Double {
                    let next = chars.next()?;
                    if next != '"' && next != '\\' {
                        token.push('\\');
                    }
                    token.push(next);
                } else {
                    token.push(c);
                }
            }
        }
    }
    match state {
        State::Single | State::Double => return None,
        State::Word => out.push(token),
        State::Between => {}
    }
    Some(out)
}

/// One started process, as the recorder writes it down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    pub command: Vec<String>,
    /// Variables put on top of the inherited environment.
    pub env: Vec<(String, String)>,
}

/// What starts a process: the real one, or a recorder that starts nothing.
pub trait Spawner: Send + Sync {
    /// Starts `command` detached from this program (it must not hang on the game and must not take
    /// the game down with it when this program ends).
    fn spawn(&self, command: &[String], env: &[(String, String)]) -> Result<(), String>;

    /// Starts a program of the player (start programs) in `cwd` and keeps its handle: it is ended
    /// again when the game ends, if the player asked for that.
    ///
    /// A spawner that knows no programs of the player says so (the default).
    fn spawn_program(&self, _command: &[String], _cwd: Option<&str>) -> Result<Box<dyn Running>, String> {
        Err("no programs".to_string())
    }

    /// [`Spawner::spawn_program`] with the way the window opens. A spawner that cannot say how a window
    /// opens starts it as it is (the default).
    fn spawn_program_shown(
        &self,
        command: &[String],
        cwd: Option<&str>,
        _show: crate::start_programs::Show,
    ) -> Result<Box<dyn Running>, String> {
        self.spawn_program(command, cwd)
    }
}

/// A program started by [`Spawner::spawn_program`].
pub trait Running: Send {
    /// Does it run still?
    fn is_running(&mut self) -> bool;
    /// Asks it to end.
    fn terminate(&mut self);
}

struct Child(std::process::Child);

impl Running for Child {
    fn is_running(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }

    /// Where the system knows it (Linux, macOS), a request to end first (`SIGTERM`, like `terminate()` of
    /// 4.12), so that a program can save what it holds; it is made to end after three seconds. Windows
    /// has no such request for a program without a window of its own: it is ended at once.
    fn terminate(&mut self) {
        #[cfg(unix)]
        {
            if let Ok(pid) = i32::try_from(self.0.id()) {
                // SAFETY: `kill` with a process id of a child we still hold and a plain signal number.
                unsafe { libc::kill(pid, libc::SIGTERM) };
                for _ in 0..30 {
                    if !matches!(self.0.try_wait(), Ok(None)) {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            }
        }
        let _ = self.0.kill();
        // Collected, so that it does not stay behind as a zombie.
        let _ = self.0.wait();
    }
}

/// What a recorder saw of a program of the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartedProgram {
    pub command: Vec<String>,
    pub cwd: Option<String>,
    /// How the window was asked to open.
    pub show: crate::start_programs::Show,
}

/// The handle the recorder hands out: it counts how often the program was asked to end.
struct Recorded(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl Running for Recorded {
    fn is_running(&mut self) -> bool {
        true
    }

    fn terminate(&mut self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The real start.
pub struct System;

impl Spawner for System {
    fn spawn(&self, command: &[String], env: &[(String, String)]) -> Result<(), String> {
        let (program, args) = command.split_first().ok_or_else(|| "empty command".to_string())?;
        let mut run = std::process::Command::new(program);
        run.args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        for (name, value) in env {
            run.env(name, value);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            run.creation_flags(DETACHED_PROCESS);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // Its own group, away from this program (4.12: a new session).
            run.process_group(0);
        }
        run.spawn().map(|_| ()).map_err(|e| e.to_string())
    }

    fn spawn_program(&self, command: &[String], cwd: Option<&str>) -> Result<Box<dyn Running>, String> {
        let (program, args) = command.split_first().ok_or_else(|| "empty command".to_string())?;
        let mut run = std::process::Command::new(program);
        run.args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        if let Some(cwd) = cwd.filter(|c| !c.is_empty()) {
            run.current_dir(cwd);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            run.creation_flags(DETACHED_PROCESS);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            run.process_group(0);
        }
        run.spawn().map(|child| Box::new(Child(child)) as Box<dyn Running>).map_err(|e| e.to_string())
    }

    fn spawn_program_shown(
        &self,
        command: &[String],
        cwd: Option<&str>,
        show: crate::start_programs::Show,
    ) -> Result<Box<dyn Running>, String> {
        #[cfg(windows)]
        if show != crate::start_programs::Show::Normal {
            return shown::spawn(command, cwd, show);
        }
        let _ = show;
        self.spawn_program(command, cwd)
    }
}

/// The start of a program with a show command for its first window (Windows only: the standard library has no
/// way to set it).
#[cfg(windows)]
mod shown {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DETACHED_PROCESS, GetExitCodeProcess, PROCESS_INFORMATION, STARTF_USESHOWWINDOW, STARTUPINFOW,
        TerminateProcess,
    };

    use super::Running;
    use crate::start_programs::Show;

    const STILL_ACTIVE: u32 = 259;
    const SW_HIDE: u16 = 0;
    const SW_SHOWMAXIMIZED: u16 = 3;
    const SW_SHOWMINNOACTIVE: u16 = 7;

    /// The handle of a started process.
    struct Process(HANDLE);

    // SAFETY: a process handle may be used and closed from any thread.
    unsafe impl Send for Process {}

    impl Running for Process {
        fn is_running(&mut self) -> bool {
            let mut code = 0u32;
            // SAFETY: the handle is ours and open until `drop`.
            unsafe { GetExitCodeProcess(self.0, &mut code) != 0 && code == STILL_ACTIVE }
        }

        fn terminate(&mut self) {
            // SAFETY: the handle is ours and open until `drop`.
            unsafe { TerminateProcess(self.0, 1) };
        }
    }

    impl Drop for Process {
        fn drop(&mut self) {
            // SAFETY: closed once, here.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// One argument as the command line of Windows wants it (quotes and backslashes before quotes).
    fn quoted(arg: &str) -> String {
        if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
            return arg.to_string();
        }
        let mut out = String::from("\"");
        let mut slashes = 0usize;
        for c in arg.chars() {
            match c {
                '\\' => slashes += 1,
                '"' => {
                    out.push_str(&"\\".repeat(slashes * 2 + 1));
                    out.push('"');
                    slashes = 0;
                }
                _ => {
                    out.push_str(&"\\".repeat(slashes));
                    out.push(c);
                    slashes = 0;
                }
            }
        }
        out.push_str(&"\\".repeat(slashes * 2));
        out.push('"');
        out
    }

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub(super) fn spawn(command: &[String], cwd: Option<&str>, show: Show) -> Result<Box<dyn Running>, String> {
        if command.is_empty() {
            return Err("empty command".to_string());
        }
        let mut line = wide(&command.iter().map(|a| quoted(a)).collect::<Vec<_>>().join(" "));
        let folder = cwd.filter(|c| !c.is_empty()).map(wide);
        // SAFETY: plain data, all zero is a valid start state.
        let mut info: STARTUPINFOW = unsafe { std::mem::zeroed() };
        info.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        info.dwFlags = STARTF_USESHOWWINDOW;
        info.wShowWindow = match show {
            Show::Hidden => SW_HIDE,
            Show::Maximized => SW_SHOWMAXIMIZED,
            _ => SW_SHOWMINNOACTIVE,
        };
        // SAFETY: plain data, filled by the call.
        let mut made: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: `line` is a writable, zero-ended text; the folder is zero-ended or null; the structures live
        // through the call.
        let ok = unsafe {
            CreateProcessW(
                std::ptr::null(),
                line.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                DETACHED_PROCESS,
                std::ptr::null(),
                folder.as_ref().map_or(std::ptr::null(), |f| f.as_ptr()),
                &info,
                &mut made,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        // SAFETY: the thread handle is ours and not needed.
        unsafe { CloseHandle(made.hThread) };
        Ok(Box::new(Process(made.hProcess)))
    }

    #[cfg(test)]
    mod tests {
        use super::quoted;
        use crate::game_start::{Spawner, System};
        use crate::start_programs::Show;

        /// A console program started hidden runs without a window and ends by itself; one asked to end is gone.
        #[test]
        fn a_hidden_start_gives_a_handle_that_follows_the_process() {
            let cmd = std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".into());
            let quick = [cmd.clone(), "/c".into(), "exit".into(), "0".into()];
            let mut done = System.spawn_program_shown(&quick, None, Show::Hidden).expect("started");
            let mut waited = 0;
            while done.is_running() && waited < 100 {
                std::thread::sleep(std::time::Duration::from_millis(50));
                waited += 1;
            }
            assert!(!done.is_running(), "ended by itself");
            let slow = [cmd, "/c".into(), "ping".into(), "-n".into(), "30".into(), "127.0.0.1".into()];
            let mut long = System.spawn_program_shown(&slow, None, Show::Minimized).expect("started");
            assert!(long.is_running());
            long.terminate();
            let mut waited = 0;
            while long.is_running() && waited < 100 {
                std::thread::sleep(std::time::Duration::from_millis(50));
                waited += 1;
            }
            assert!(!long.is_running(), "ended on request");
        }

        #[test]
        fn arguments_are_quoted_as_the_command_line_of_windows_wants() {
            assert_eq!(quoted("plain"), "plain");
            assert_eq!(quoted("a b"), "\"a b\"");
            assert_eq!(quoted(""), "\"\"");
            assert_eq!(quoted("say \"x\""), "\"say \\\"x\\\"\"");
            assert_eq!(quoted("C:\\dir with\\"), "\"C:\\dir with\\\\\"");
        }
    }
}

/// The self-check's and the tests' stand-in: starts nothing, writes down what would have started.
#[derive(Default)]
pub struct Recorder {
    pub started: Mutex<Vec<Started>>,
    /// The programs of the player (start programs) that would have started.
    pub programs: Mutex<Vec<StartedProgram>>,
    /// How often one of them was asked to end.
    pub ended: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Recorder {
    pub fn calls(&self) -> Vec<Started> {
        self.started.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn program_calls(&self) -> Vec<StartedProgram> {
        self.programs.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Spawner for Recorder {
    fn spawn(&self, command: &[String], env: &[(String, String)]) -> Result<(), String> {
        self.started
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(Started { command: command.to_vec(), env: env.to_vec() });
        Ok(())
    }

    fn spawn_program(&self, command: &[String], cwd: Option<&str>) -> Result<Box<dyn Running>, String> {
        self.spawn_program_shown(command, cwd, crate::start_programs::Show::Normal)
    }

    fn spawn_program_shown(
        &self,
        command: &[String],
        cwd: Option<&str>,
        show: crate::start_programs::Show,
    ) -> Result<Box<dyn Running>, String> {
        self.programs.lock().unwrap_or_else(|e| e.into_inner()).push(StartedProgram {
            command: command.to_vec(),
            cwd: cwd.map(str::to_string),
            show,
        });
        Ok(Box::new(Recorded(self.ended.clone())))
    }
}

/// Is there a way to start the game: a starter, or a start program that takes the place of the RSI Launcher
/// (4.12: `_has_starter` of the main window)? The button, the rocket and the entry of the menu depend on it.
pub fn can_start(paths: &Paths) -> bool {
    game_starter(paths).is_some() || crate::start_programs::replacement(paths).is_some()
}

/// Starts Star Citizen. `Err(reason)` says why not (shown through `s_sp_start_nein`).
///
/// A start program that replaces the RSI Launcher takes its place (and nothing else starts); otherwise the
/// starter is run and the start programs that run with the launcher follow.
///
/// ⚠ A failure of the MangoHud part never stops the start: it goes without.
///
/// Right before, the language line of every channel whose translation VerseKit keeps is put back where another
/// program changed it (`game_texts::check_game_languages`): the game reads it when it starts.
pub fn start_game(paths: &Paths, spawner: &std::sync::Arc<dyn Spawner>) -> Result<(), String> {
    crate::game_texts::check_game_languages(paths);
    if let Some(instead) = crate::start_programs::replacement(paths) {
        return crate::start_programs::launch(&instead, spawner.clone(), paths.host.flavor, false)
            .map_err(|error| error.reason());
    }
    let Some(starter) = game_starter(paths) else { return Err(t("s_sp_kein_starter")) };
    let possible = mangohud_possible(paths);
    let env = mangohud_env(possible, possible && mangohud_wanted(paths), possible && mangohud_installed(paths));
    spawner.spawn(&start_command(&starter, paths.host.flavor), &env)?;
    crate::start_programs::on_launcher(paths, spawner);
    Ok(())
}

/// The variables MangoHud needs for the start: `MANGOHUD=1` only when it is possible, wanted and installed.
///
/// ⚠ Only `MANGOHUD=1`, never `MANGOHUD_CONFIG`: with that set MangoHud no longer reads the player's own file.
pub fn mangohud_env(possible: bool, wanted: bool, installed: bool) -> Vec<(String, String)> {
    if possible && wanted && installed { vec![("MANGOHUD".to_string(), "1".to_string())] } else { Vec::new() }
}

/// What is known about the game running, for everything that deletes or writes in files of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    /// The Game.log was written a moment ago.
    Running,
    /// The Game.log is old: the game does not run.
    Idle,
    /// There is no Game.log to ask (no game folder known): nobody can say.
    Unknown,
}

impl RunState {
    /// Nothing is deleted or written unless the game certainly does not run: unknown counts as running
    /// (decided by the main session, 2026-10-22; 4.12 said "in doubt yes" in the text and the opposite in the code).
    pub fn blocks_writing(self) -> bool {
        self != RunState::Idle
    }
}

/// A made-up machine of a test that must not look at the real process list sets this variable.
pub const ENV_NO_PROCESS: &str = "VERSEKIT_NO_PROCESS";

/// The file name of the game's program, in lower case.
pub const GAME_EXE: &str = "starcitizen.exe";

/// The file name of the program the RSI Launcher starts, which starts the game's program, in lower case.
pub const STARTER_EXE: &str = "starcitizen_launcher.exe";

/// The switch with which the RSI Launcher starts the game's program for the shader run after a patch, in lower case.
const SHADER_RUN_SWITCH: &str = "-psocachegen";

/// Is this command line the shader run of the game's program and not the game?
pub fn is_shader_run(command_line: &str) -> bool {
    command_line.to_lowercase().contains(SHADER_RUN_SWITCH)
}

/// Does the process of the program `exe` count as the game? Only `StarCitizen.exe` and the starter
/// `StarCitizen_Launcher.exe` can, and not as the shader run. `command_line` is asked for only when the name fits; a command line that cannot be read (`None`) does not
/// clear the process: in doubt it is the game.
pub fn counts_as_game(exe: &str, command_line: impl FnOnce() -> Option<String>) -> bool {
    counts_as_program(exe, GAME_EXE, command_line)
}

/// [`counts_as_game`] for the program file named `wanted` (in lower case): the checks look for a stand-in of their
/// own name, so that no other program on the computer takes their stand-in for the game.
pub fn counts_as_program(exe: &str, wanted: &str, command_line: impl FnOnce() -> Option<String>) -> bool {
    seen_as_program(exe, wanted, command_line).is_some_and(|seen| seen != Seen::ShaderRun)
}

/// What a process of the game's program is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// The game: its command line was read and has no shader switch.
    Game,
    /// The shader run of the launcher (`-PSOCacheGen`).
    ShaderRun,
    /// Its command line cannot be read (another user, a protected process): the game or the shader run.
    Unsure,
}

/// What the process of the program `exe` is; `None` for any program but `StarCitizen.exe` (its command line is then
/// not asked for).
pub fn seen_as(exe: &str, command_line: impl FnOnce() -> Option<String>) -> Option<Seen> {
    seen_as_program(exe, GAME_EXE, command_line)
}

/// [`seen_as`] for the program file named `wanted` (in lower case), as [`counts_as_program`].
fn seen_as_program(exe: &str, wanted: &str, command_line: impl FnOnce() -> Option<String>) -> Option<Seen> {
    // The starter of the game counts as the game from the moment the RSI Launcher starts it: it is there about three
    // seconds before `StarCitizen.exe` and stays as long as the game (the launcher waits for it and takes its exit
    // code), while the RSI Launcher alone is no sign of a game.
    let fits = exe.eq_ignore_ascii_case(wanted) || (wanted == GAME_EXE && exe.eq_ignore_ascii_case(STARTER_EXE));
    if !fits {
        return None;
    }
    Some(match command_line() {
        Some(line) if is_shader_run(&line) => Seen::ShaderRun,
        Some(_) => Seen::Game,
        None => Seen::Unsure,
    })
}

/// The most telling of the processes of the game's program: the game before one that cannot be read, that before
/// the shader run; `None` for none at all.
#[cfg(any(windows, test))]
fn most_telling(found: impl IntoIterator<Item = Seen>) -> Option<Seen> {
    found.into_iter().min_by_key(|seen| match seen {
        Seen::Game => 0,
        Seen::Unsure => 1,
        Seen::ShaderRun => 2,
    })
}

/// Does a command line of a process under Wine (its pieces joined by blanks) name the game and not the shader run?
pub fn counts_as_wine_game(command_line: &str) -> bool {
    counts_as_wine_program(command_line, GAME_EXE)
}

/// [`counts_as_wine_game`] for the program file named `wanted` (in lower case).
fn counts_as_wine_program(command_line: &str, wanted: &str) -> bool {
    command_line.to_lowercase().contains(wanted) && !is_shader_run(command_line)
}

thread_local! {
    static PROCESS_LISTS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Called wherever the process list of the system is walked: it can take seconds on a busy computer.
pub(crate) fn note_process_list() {
    PROCESS_LISTS.with(|count| count.set(count.get() + 1));
}

/// How often this thread has walked the process list; a test of a window asserts that drawing never does.
pub fn process_lists_asked_here() -> u64 {
    PROCESS_LISTS.with(std::cell::Cell::get)
}

/// Is the game in the process list? The shader run (`StarCitizen.exe -PSOCacheGen`) is not the game; a process of
/// the game's program whose command line cannot be read is (in doubt it runs, for every writer). `None` when the
/// list cannot be read (and on systems where this program does not know how to read it).
pub fn game_process() -> Option<bool> {
    program_process(GAME_EXE)
}

/// [`game_process`] for the program file named `wanted` (in lower case).
fn program_process(wanted: &str) -> Option<bool> {
    program_process_seen(wanted).map(|seen| seen.is_some_and(|seen| seen != Seen::ShaderRun))
}

/// What the process list holds of the game's program ([`most_telling`]): `Some(None)` when nothing, `None` when the
/// list cannot be read.
pub fn game_process_seen() -> Option<Option<Seen>> {
    program_process_seen(GAME_EXE)
}

/// [`game_process_seen`] for the program file named `wanted` (in lower case).
fn program_process_seen(wanted: &str) -> Option<Option<Seen>> {
    note_process_list();
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
        };
        // SAFETY: a snapshot handle that is closed below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        // SAFETY: an all-zero entry is a valid empty one; its size is set as the call wants.
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = Vec::new();
        // SAFETY: `entry` carries its size; the snapshot is valid until closed.
        let mut more = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
        while more {
            let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
            if let Some(seen) = seen_as_program(&name, wanted, || windows_command_line(entry.th32ProcessID)) {
                found.push(seen);
                if seen == Seen::Game {
                    break;
                }
            }
            // SAFETY: as above.
            more = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
        }
        // SAFETY: the handle from above, closed once.
        unsafe { CloseHandle(snapshot) };
        Some(most_telling(found))
    }
    #[cfg(target_os = "linux")]
    {
        // The game runs under Wine: its processes carry `StarCitizen.exe` in their command line, which can always
        // be read here; a process without it is no game.
        let entries = std::fs::read_dir("/proc").ok()?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            if let Ok(line) = std::fs::read(entry.path().join("cmdline"))
                && counts_as_wine_program(&String::from_utf8_lossy(&line).replace('\0', " "), wanted)
            {
                return Some(Some(Seen::Game));
            }
        }
        Some(None)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = wanted;
        None
    }
}

/// The command line of the process `pid`, read from the process itself with the least rights (so a process of
/// another user is mostly readable too); `None` when it cannot be read.
#[cfg(windows)]
fn windows_command_line(pid: u32) -> Option<String> {
    use windows_sys::Wdk::System::Threading::{NtQueryInformationProcess, ProcessCommandLineInformation};
    use windows_sys::Win32::Foundation::{
        CloseHandle, STATUS_BUFFER_OVERFLOW, STATUS_BUFFER_TOO_SMALL, STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: a handle with the least rights that is closed below.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    // The answer is a `UNICODE_STRING` followed by the characters it points to; units of eight bytes keep it aligned.
    let mut units = vec![0u64; 4096];
    let mut text = None;
    for _ in 0..2 {
        let mut needed = 0u32;
        // SAFETY: the buffer is as large as stated and lives during the call.
        let status = unsafe {
            NtQueryInformationProcess(
                handle,
                ProcessCommandLineInformation,
                units.as_mut_ptr().cast(),
                (units.len() * 8) as u32,
                &raw mut needed,
            )
        };
        if status == 0 {
            // SAFETY: the system filled the buffer with a `UNICODE_STRING` whose characters lie in the same buffer.
            let string = unsafe { &*units.as_ptr().cast::<UNICODE_STRING>() };
            let characters = usize::from(string.Length) / 2;
            if !string.Buffer.is_null() && characters > 0 {
                // SAFETY: `Buffer` points into `units` and holds `Length` bytes.
                let wide = unsafe { std::slice::from_raw_parts(string.Buffer, characters) };
                text = Some(String::from_utf16_lossy(wide));
            }
            break;
        }
        if ![STATUS_INFO_LENGTH_MISMATCH, STATUS_BUFFER_OVERFLOW, STATUS_BUFFER_TOO_SMALL].contains(&status) {
            break;
        }
        // The call said how large the answer is; one more try with that size.
        units = vec![0u64; (needed as usize).div_ceil(8).max(1)];
    }
    // SAFETY: the handle from above, closed once.
    unsafe { CloseHandle(handle) };
    text
}

/// Seconds since a Game.log was written, or `None` without one.
fn age_of(path: &str) -> Option<f64> {
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
    age_since(std::time::SystemTime::now(), modified)
}

/// How long ago `modified` was at `now`, in seconds. ⚠ A time more than two seconds ahead (a clock set wrong, a file
/// copied from another computer) says nothing: it would count as written just now for ever.
fn age_since(now: std::time::SystemTime, modified: std::time::SystemTime) -> Option<f64> {
    match now.duration_since(modified) {
        Ok(age) => Some(age.as_secs_f64()),
        Err(ahead) if ahead.duration().as_secs_f64() <= 2.0 => Some(0.0),
        Err(_) => None,
    }
}

/// Why the files of the game must not be written now.
#[derive(Clone, Debug, PartialEq)]
pub enum NotQuiet {
    /// `StarCitizen.exe` is in the process list.
    Process,
    /// A Game.log was written `age` seconds ago; `listed`: the process list says the game is not there.
    LogFresh { age: f64, listed: bool },
    /// The process list cannot be read and there is no Game.log.
    Unknown,
}

impl NotQuiet {
    /// Whole seconds until a fresh log counts as quiet; `None` for the other reasons.
    pub fn seconds_left(&self) -> Option<u64> {
        match self {
            NotQuiet::LogFresh { age, listed } => Some((quiet_after(*listed) - age).max(0.0).ceil() as u64),
            _ => None,
        }
    }

    /// Whole minutes until a fresh log counts as quiet, only where that takes a minute or more (the process list
    /// could not be read: [`mission_log::GAME_IDLE_SEC`]); `None` for the other reasons and under a minute.
    pub fn minutes_left(&self) -> Option<u64> {
        self.seconds_left().filter(|seconds| *seconds >= 60).map(|seconds| seconds.div_ceil(60))
    }
}

/// How long a game log must lie still before the game counts as ended: [`overlay::EXIT_QUIET_SECONDS`] where the
/// process list says the game is gone (`listed`, the same time as the foot bar), [`mission_log::GAME_IDLE_SEC`] where
/// the list cannot be read and the log is all there is to go by.
pub fn quiet_after(listed: bool) -> f64 {
    if listed { crate::overlay::EXIT_QUIET_SECONDS } else { crate::mission_log::GAME_IDLE_SEC }
}

/// Why the game counts as running, from the answer of the process list and the ages of the logs; `None` when it is
/// quiet. In the process list, or a log written lately in any channel: it runs. Not in the list and no fresh log
/// (written within [`quiet_after`]): quiet, also without any log. Without the list a log that lies quiet is the
/// word, and no log at all is nothing to go by.
pub fn not_quiet_with(process: Option<bool>, ages: &[f64]) -> Option<NotQuiet> {
    if process == Some(true) {
        return Some(NotQuiet::Process);
    }
    let youngest = ages.iter().copied().fold(f64::INFINITY, f64::min);
    if youngest < quiet_after(process == Some(false)) {
        return Some(NotQuiet::LogFresh { age: youngest, listed: process == Some(false) });
    }
    (process.is_none() && ages.is_empty()).then_some(NotQuiet::Unknown)
}

/// Why the files of the game must not be written now ([`not_quiet_with`]); `None` when they may.
pub fn not_quiet(paths: &Paths) -> Option<NotQuiet> {
    let process = if paths.host.var(ENV_NO_PROCESS).is_some() { None } else { game_process() };
    not_quiet_seen(paths, process)
}

/// [`not_quiet`] with the answer of the process list given: a display that asked beside its window.
pub fn not_quiet_seen(paths: &Paths, process: Option<bool>) -> Option<NotQuiet> {
    not_quiet_with(process, &log_ages(paths))
}

/// What a reason why the game is not quiet says about it running.
pub fn state_from(reason: Option<&NotQuiet>) -> RunState {
    match reason {
        None => RunState::Idle,
        Some(NotQuiet::Unknown) => RunState::Unknown,
        Some(_) => RunState::Running,
    }
}

/// Does the game run? The process list first, then the Game.log of **every** channel that is installed
/// (the game may run in another channel than the folder the program reads), none of them written in the last
/// `mission_log::GAME_IDLE_SEC`. Deleting asks this, and an error costs there: whatever cannot be told counts as
/// running (`Unknown`).
pub fn run_state(paths: &Paths) -> RunState {
    let process = if paths.host.var(ENV_NO_PROCESS).is_some() { None } else { game_process() };
    run_state_with(paths, process)
}

/// Does the game run, for a reader of the game files (the values of the Data.p4k read again after a patch)? As
/// [`run_state`], with one difference: a process of the game's program whose command line cannot be read
/// ([`Seen::Unsure`], it may be the shader run the launcher starts after every patch) does not count by itself; the
/// Game.log decides, as when the list cannot be read. Writers keep [`run_state`]: for them it runs (rule of
/// 2026-10-22).
pub fn read_state(paths: &Paths) -> RunState {
    let seen = if paths.host.var(ENV_NO_PROCESS).is_some() { None } else { game_process_seen() };
    read_state_with(paths, seen)
}

/// [`read_state`] with the answer of the process list given (the tests give it).
pub fn read_state_with(paths: &Paths, seen: Option<Option<Seen>>) -> RunState {
    let process = match seen {
        None | Some(Some(Seen::Unsure)) => None,
        Some(Some(Seen::Game)) => Some(true),
        Some(Some(Seen::ShaderRun) | None) => Some(false),
    };
    run_state_with(paths, process)
}

/// The ages of the Game.log of the folder the program reads and of every installed channel, in seconds.
fn log_ages(paths: &Paths) -> Vec<f64> {
    let mut ages: Vec<f64> = paths.game_log(None).and_then(|log| age_of(&log)).into_iter().collect();
    for (_, folder, _) in paths.installed_channels() {
        ages.extend(paths.game_log(Some(&folder)).and_then(|log| age_of(&log)));
    }
    ages
}

/// The game ended lately: not in the process list, but a Game.log written less than [`quiet_after`] ago. Gives the
/// whole seconds until it counts as quiet ([`run_state`]); `None` while it runs or is quiet already, or where the
/// process list cannot tell.
pub fn ended_lately(paths: &Paths) -> Option<u64> {
    let process = if paths.host.var(ENV_NO_PROCESS).is_some() { None } else { game_process() };
    seconds_until_quiet(process, &log_ages(paths))
}

/// [`ended_lately`] with the answer of the process list and the ages of the logs given.
pub fn seconds_until_quiet(process: Option<bool>, ages: &[f64]) -> Option<u64> {
    match not_quiet_with(process, ages) {
        Some(reason @ NotQuiet::LogFresh { listed: true, .. }) => reason.seconds_left(),
        _ => None,
    }
}

/// [`run_state`] with the answer of the process list given (the tests give it).
pub fn run_state_with(paths: &Paths, process: Option<bool>) -> RunState {
    state_from(not_quiet_seen(paths, process).as_ref())
}

// The channels of the game whose content is under a non-disclosure agreement.
use crate::paths::UNDER_AGREEMENT;

/// The name of the channel under an agreement (`EPTU`, `TECH-PREVIEW`) the game folder is, or `None` for LIVE,
/// HOTFIX, PTU and everything else (PTU is public). The folder is named like its channel.
///
/// The hint is asked for by the community (greluc): whoever reads data of such a channel must know that nothing of
/// it may be shared.
pub fn test_channel(folder: &str) -> Option<String> {
    let name = folder.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next()?.to_uppercase();
    UNDER_AGREEMENT.contains(&name.as_str()).then_some(name)
}

/// What a window knows about starting the game, looked up in a thread of its own and renewed now and
/// then: the lookup touches the file system (and on Windows the registry), and a drawing thread
/// must not wait for that.
#[derive(Default)]
pub struct Look {
    found: std::sync::Arc<Mutex<Found>>,
    busy: std::sync::Arc<std::sync::atomic::AtomicBool>,
    last: Option<std::time::Instant>,
}

/// The result of one lookup.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// A way to start the game is there ([`game_starter`]).
    pub starter: bool,
    /// MangoHud is set up on this system ([`mangohud_installed`]).
    pub mangohud: bool,
    /// The first lookup is done.
    pub looked: bool,
}

/// How long a result of [`Look`] stands before the next lookup.
pub const LOOK_EVERY: std::time::Duration = std::time::Duration::from_secs(20);

impl Look {
    /// The last result; starts a new lookup when the last is older than [`LOOK_EVERY`] (or `renew`)
    /// and none is running. Never waits.
    pub fn poll(&mut self, paths: &Paths, renew: bool) -> Found {
        use std::sync::atomic::Ordering;
        let stale = renew || self.last.is_none_or(|at| at.elapsed() >= LOOK_EVERY);
        if stale && !self.busy.swap(true, Ordering::AcqRel) {
            self.last = Some(std::time::Instant::now());
            let (found, busy, copy) = (self.found.clone(), self.busy.clone(), paths.working_copy());
            std::thread::spawn(move || {
                let now = Found { starter: can_start(&copy), mangohud: mangohud_installed(&copy), looked: true };
                *found.lock().unwrap_or_else(|e| e.into_inner()) = now;
                busy.store(false, Ordering::Release);
            });
        }
        self.found.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// Does MangoHud run on this system at all? Only on Linux.
pub fn mangohud_possible(paths: &Paths) -> bool {
    cfg!(target_os = "linux") && paths.host.flavor != Flavor::Windows
}

/// Did the player switch it on?
pub fn mangohud_wanted(paths: &Paths) -> bool {
    paths.setting_bool(MANGOHUD_SETTING, false)
}

/// Is MangoHud set up on this system: a layer file in one of the folders, or the program `mangohud` on the path.
pub fn mangohud_installed(paths: &Paths) -> bool {
    if !mangohud_possible(paths) {
        return false;
    }
    let folders: Vec<PathBuf> = LAYER_DIRS.iter().map(|d| PathBuf::from(paths.host.expanduser(d))).collect();
    let path = paths.host.var("PATH").unwrap_or_default().to_string();
    layer_in(&folders) || on_path("mangohud", &path)
}

/// Is there a file `*ango*ud*.json` in one of the folders?
pub fn layer_in(folders: &[PathBuf]) -> bool {
    let matches = |name: &str| {
        name.find("ango")
            .and_then(|at| name[at + 4..].find("ud").map(|to| &name[at + 4 + to + 2..]))
            .is_some_and(|rest| rest.ends_with(".json"))
    };
    folders.iter().any(|dir| {
        std::fs::read_dir(dir).is_ok_and(|entries| entries.flatten().any(|e| matches(&e.file_name().to_string_lossy())))
    })
}

/// `shutil.which`: the program in one of the folders of the path (separated as the system does).
pub fn on_path(program: &str, path: &str) -> bool {
    std::env::split_paths(path).any(|dir| {
        let candidate = dir.join(program);
        let text = candidate.to_string_lossy();
        is_file(&text) && is_executable(&text)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reason_the_game_counts_as_running_is_told_and_a_log_from_the_future_says_nothing() {
        assert_eq!(not_quiet_with(Some(true), &[]), Some(NotQuiet::Process));
        assert_eq!(not_quiet_with(Some(false), &[20.0]), Some(NotQuiet::LogFresh { age: 20.0, listed: true }));
        assert_eq!(not_quiet_with(None, &[30.0]), Some(NotQuiet::LogFresh { age: 30.0, listed: false }));
        assert_eq!(not_quiet_with(None, &[]), Some(NotQuiet::Unknown));
        // The process list says the game is not there: no log is no reason to wait.
        assert_eq!(not_quiet_with(Some(false), &[]), None);
        assert_eq!(not_quiet_with(Some(false), &[400.0]), None);
        assert_eq!(not_quiet_with(None, &[400.0]), None);
        // The game is gone from the process list: the log must lie still for 30 s only (the foot bar's time), where
        // the list cannot be read it takes five minutes; a process in the list blocks whatever the log says.
        assert_eq!(not_quiet_with(Some(false), &[29.0]), Some(NotQuiet::LogFresh { age: 29.0, listed: true }));
        assert_eq!(not_quiet_with(Some(false), &[31.0]), None);
        assert_eq!(not_quiet_with(None, &[299.0]), Some(NotQuiet::LogFresh { age: 299.0, listed: false }));
        assert_eq!(not_quiet_with(None, &[301.0]), None);
        assert_eq!(not_quiet_with(Some(true), &[4000.0]), Some(NotQuiet::Process));
        assert_eq!(not_quiet_with(None, &[]), Some(NotQuiet::Unknown), "no list and no log: it counts as running");
        // A log written an hour ahead of the clock is no fresh log; a second ahead is.
        let (now, s) = (std::time::SystemTime::now(), std::time::Duration::from_secs);
        assert_eq!(age_since(now, now + s(3600)), None);
        assert_eq!(age_since(now, now + s(1)), Some(0.0));
        assert_eq!(age_since(now + s(90), now), Some(90.0));
        assert_eq!(NotQuiet::LogFresh { age: 30.0, listed: false }.minutes_left(), Some(5));
        // Under a minute there is no minute to name.
        assert_eq!(NotQuiet::LogFresh { age: 10.0, listed: true }.minutes_left(), None);
        assert_eq!(NotQuiet::LogFresh { age: 200.0, listed: false }.minutes_left(), Some(2), "100 s left");
        assert_eq!(NotQuiet::LogFresh { age: 250.0, listed: false }.minutes_left(), None, "50 s left");
    }

    #[test]
    fn a_game_ended_lately_says_how_many_seconds_are_left_until_it_counts_as_quiet() {
        // Not in the process list, the log written 10 s ago: 20 s left.
        assert_eq!(seconds_until_quiet(Some(false), &[10.0, 4000.0]), Some(20));
        assert_eq!(seconds_until_quiet(Some(false), &[29.5]), Some(1));
        assert_eq!(seconds_until_quiet(Some(false), &[30.0]), None, "quiet already");
        assert_eq!(seconds_until_quiet(Some(false), &[250.0]), None, "the five minutes are gone");
        assert_eq!(seconds_until_quiet(Some(false), &[]), None, "no log");
        assert_eq!(seconds_until_quiet(Some(true), &[10.0]), None, "it runs");
        assert_eq!(seconds_until_quiet(None, &[10.0]), None, "the list cannot tell");
    }
    use crate::jsonio::Value;
    use crate::paths::{ENV_INSTALL_DIR, Host};

    fn scratch(name: &str) -> String {
        let dir = std::env::temp_dir().join(format!("versekit-start-{}-{name}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        dir.to_string_lossy().into_owned()
    }

    fn touch(path: &str, text: &str) {
        std::fs::create_dir_all(Path::new(path).parent().expect("parent")).expect("folder");
        std::fs::write(path, text).expect("file");
    }

    /// A script the system may run (on Windows every file counts).
    fn script(path: &str) {
        touch(path, "#!/bin/sh\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).expect("mode");
        }
    }

    /// The paths of a Linux user: `vars` besides HOME.
    fn linux(home: &str, vars: &[(&str, &str)]) -> Paths {
        let mut all = vec![("HOME", home)];
        all.extend_from_slice(vars);
        Paths::new(Host::new(Flavor::Posix, &all, home))
    }

    fn split(text: &str, posix: bool) -> Option<Vec<String>> {
        shlex_split(text, posix)
    }

    fn pieces(parts: &[&str]) -> Option<Vec<String>> {
        Some(parts.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn a_command_is_split_as_a_shell_does() {
        assert_eq!(
            split("flatpak run org.starcitizen-lug.Helper", true),
            pieces(&["flatpak", "run", "org.starcitizen-lug.Helper"])
        );
        assert_eq!(split("lutris rungame/star-citizen", true), pieces(&["lutris", "rungame/star-citizen"]));
        // Quotes keep a path with blanks together and are gone from the piece.
        assert_eq!(
            split("'/home/me/My Games/sc-launch.sh' --go", true),
            pieces(&["/home/me/My Games/sc-launch.sh", "--go"])
        );
        assert_eq!(split("run \"a b\" c\\ d", true), pieces(&["run", "a b", "c d"]));
        // Inside double quotes a backslash escapes only a quote and itself.
        assert_eq!(split(r#""a\"b" "c\nd""#, true), pieces(&["a\"b", "c\\nd"]));
        // An empty pair of quotes is an empty piece.
        assert_eq!(split("a '' b", true), pieces(&["a", "", "b"]));
        assert_eq!(split("", true), pieces(&[]));
        assert_eq!(split("   ", true), pieces(&[]));
    }

    #[test]
    fn a_quote_that_is_not_closed_or_an_escape_at_the_end_is_an_error() {
        assert_eq!(split("run 'a b", true), None);
        assert_eq!(split("run \"a b", true), None);
        assert_eq!(split("run a\\", true), None);
        assert_eq!(split("run \"a\\", true), None);
        assert_eq!(split("run 'a b", false), None);
    }

    #[test]
    fn without_posix_the_quotes_stay_and_a_quoted_piece_ends_at_its_closing_quote() {
        // The way Windows gets it from Python: the backslashes are no escapes, the quotes stay in the piece.
        assert_eq!(split(r#""C:\Program Files\x.exe" --a"#, false), pieces(&[r#""C:\Program Files\x.exe""#, "--a"]));
        assert_eq!(split(r#""a"b"#, false), pieces(&[r#""a""#, "b"]));
        // A quote inside a word is an ordinary character.
        assert_eq!(split("it's fine", false), pieces(&["it's", "fine"]));
        assert_eq!(split(r"C:\x\y.exe /a", false), pieces(&[r"C:\x\y.exe", "/a"]));
    }

    #[test]
    fn a_file_that_exists_is_not_split_and_an_unsplittable_text_stays_whole() {
        let dir = std::env::temp_dir().join(format!("versekit-start-{}-split", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).expect("folder");
        let script = dir.join("My Games sc-launch.sh");
        std::fs::write(&script, "x").expect("file");
        let text = script.to_string_lossy().into_owned();
        assert_eq!(start_command(&text, Flavor::Posix), vec![text.clone()]);
        assert_eq!(
            start_command("lutris rungame/x", Flavor::Posix),
            vec!["lutris".to_string(), "rungame/x".to_string()]
        );
        assert_eq!(start_command("run 'a", Flavor::Posix), vec!["run 'a".to_string()]);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The prefix of the LUG Helper with the game in it; the script lies next to `drive_c`.
    fn prefix(home: &str, folder: &str) -> (String, String) {
        let root = format!("{home}/{folder}");
        let live = format!("{root}/drive_c/Program Files/Roberts Space Industries/StarCitizen/LIVE");
        touch(&format!("{live}/Game.log"), "x");
        (root, live)
    }

    #[test]
    fn on_linux_the_script_next_to_drive_c_is_found_from_the_game_folder() {
        let home = scratch("linux-game");
        let (root, live) = prefix(&home, "anywhere/prefix");
        script(&format!("{root}/{LINUX_SCRIPT}"));
        let paths = linux(&home, &[(ENV_INSTALL_DIR, &live)]);
        assert_eq!(game_starter(&paths), Some(format!("{root}/{LINUX_SCRIPT}")), "wherever the prefix lies");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn on_linux_the_usual_place_is_the_fall_back_and_the_helper_itself_is_none() {
        let home = scratch("linux-usual");
        // No game known, only the helper: no starter, no button.
        script(&format!("{home}/bin/lug-helper"));
        let paths = linux(&home, &[]);
        assert_eq!(game_starter(&paths), None);
        script(&format!("{home}/Games/star-citizen/{LINUX_SCRIPT}"));
        assert_eq!(game_starter(&paths), Some(format!("{home}/Games/star-citizen/{LINUX_SCRIPT}")));
        let _ = std::fs::remove_dir_all(home);
    }

    #[cfg(unix)]
    #[test]
    fn on_linux_a_script_that_cannot_run_is_no_starter() {
        let home = scratch("linux-mode");
        touch(&format!("{home}/Games/star-citizen/{LINUX_SCRIPT}"), "x");
        assert_eq!(game_starter(&linux(&home, &[])), None);
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn a_command_entered_by_hand_beats_everything_found() {
        let home = scratch("custom");
        script(&format!("{home}/Games/star-citizen/{LINUX_SCRIPT}"));
        let paths = linux(&home, &[]);
        assert!(paths.set_setting(STARTER_SETTING, Value::str("  lutris rungame/star-citizen  ")));
        assert_eq!(game_starter(&paths), Some("lutris rungame/star-citizen".to_string()), "trimmed, no file needed");
        // Emptied again: the way that was found counts again.
        assert!(paths.set_setting(STARTER_SETTING, Value::str("")));
        assert_eq!(game_starter(&paths), Some(format!("{home}/Games/star-citizen/{LINUX_SCRIPT}")));
        let _ = std::fs::remove_dir_all(home);
    }

    #[cfg(windows)]
    #[test]
    fn on_windows_the_launcher_next_to_the_game_folder_comes_before_the_fixed_places() {
        let base = scratch("win");
        let rsi = format!("{base}\\Roberts Space Industries");
        touch(&format!("{rsi}\\StarCitizen\\LIVE\\Game.log"), "x");
        let fixed = format!("{base}\\local");
        touch(&format!("{fixed}\\Programs\\RSI Launcher\\RSI Launcher.exe"), "x");
        let live = format!("{rsi}\\StarCitizen\\LIVE");
        let host = |vars: &[(&str, &str)]| {
            let mut all = vec![(ENV_INSTALL_DIR, live.as_str()), ("LOCALAPPDATA", fixed.as_str())];
            all.extend_from_slice(vars);
            let mut host = Host::new(Flavor::Windows, &all, &base);
            host.registry = false;
            Paths::new(host)
        };
        // Only the fixed place has a launcher: found there.
        assert_eq!(game_starter(&host(&[])), Some(format!("{fixed}\\Programs\\RSI Launcher\\RSI Launcher.exe")));
        // Next to the game folder one is found first.
        touch(&format!("{rsi}\\RSI Launcher\\RSI Launcher.exe"), "x");
        assert_eq!(game_starter(&host(&[])), Some(format!("{rsi}\\RSI Launcher\\RSI Launcher.exe")));
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn nothing_found_is_a_reason_and_nothing_started() {
        let home = scratch("none");
        let recorder = std::sync::Arc::new(Recorder::default());
        let spawner: std::sync::Arc<dyn Spawner> = recorder.clone();
        let paths = linux(&home, &[]);
        assert_eq!(start_game(&paths, &spawner), Err(t("s_sp_kein_starter")));
        assert!(recorder.calls().is_empty(), "nothing was started");
        let _ = std::fs::remove_dir_all(home);
    }

    /// Right before the start the language line of the chosen translation goes back where another program (a
    /// launcher) changed it: the game reads it when it starts.
    #[test]
    fn the_start_puts_the_language_line_of_the_translation_back_first() {
        let home = scratch("sprache");
        let live = format!("{home}/StarCitizen/LIVE");
        touch(&format!("{live}/Game.log"), "");
        touch(&format!("{live}/data/Localization/german_(germany)/global.ini"), "Bounty_title_001=Kopfgeld\n");
        touch(&format!("{live}/user.cfg"), "g_language = english\n");
        let data = format!("{home}/data");
        std::fs::create_dir_all(&data).expect("folder");
        let paths = linux(&home, &[("VERSEKIT_HOME", data.as_str()), (ENV_INSTALL_DIR, live.as_str())]);
        crate::translation::note_set(&paths, "dymerz_de", Some("v1"), Some("german_(germany)"), None);
        assert!(paths.set_setting(crate::game_ini::SETTING_SOURCE, Value::str("dymerz_de")));
        assert!(paths.set_setting(STARTER_SETTING, Value::str("lutris rungame/star-citizen")));
        let recorder = std::sync::Arc::new(Recorder::default());
        let spawner: std::sync::Arc<dyn Spawner> = recorder.clone();
        assert_eq!(start_game(&paths, &spawner), Ok(()));
        let cfg = std::fs::read_to_string(format!("{live}/user.cfg")).expect("user.cfg");
        assert!(cfg.contains("g_language = german_(germany)") && !cfg.contains("g_language = english"), "{cfg}");
        assert_eq!(recorder.calls().len(), 1, "and the game started");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn the_start_hands_the_split_command_to_the_spawner() {
        let home = scratch("start");
        let recorder = std::sync::Arc::new(Recorder::default());
        let spawner: std::sync::Arc<dyn Spawner> = recorder.clone();
        let paths = linux(&home, &[]);
        assert!(paths.set_setting(STARTER_SETTING, Value::str("lutris rungame/star-citizen")));
        assert_eq!(start_game(&paths, &spawner), Ok(()));
        assert_eq!(
            recorder.calls(),
            [Started { command: vec!["lutris".into(), "rungame/star-citizen".into()], env: Vec::new() }]
        );
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn start_programs_go_with_the_launcher_or_take_its_place() {
        use crate::start_programs::{self, Entry, When};
        let home = scratch("programme");
        let recorder = std::sync::Arc::new(Recorder::default());
        let spawner: std::sync::Arc<dyn Spawner> = recorder.clone();
        let paths = linux(&home, &[]);
        let tool = format!("{home}/tool.exe");
        std::fs::write(&tool, "x").expect("file");
        let entry = |when| Entry { name: "Tool".into(), file: tool.clone(), when, ..Entry::default() };
        // Nothing found, but a program that replaces the launcher: there is a way to start, and it is that program.
        assert!(!can_start(&paths));
        assert!(start_programs::save(&paths, &[entry(When::Replaces)]));
        assert!(can_start(&paths));
        assert_eq!(start_game(&paths, &spawner), Ok(()));
        assert!(recorder.calls().is_empty(), "the launcher itself is not started");
        assert_eq!(recorder.program_calls().len(), 1);
        // A program with the launcher follows the launcher.
        assert!(paths.set_setting(STARTER_SETTING, Value::str("lutris rungame/x")));
        assert!(start_programs::save(&paths, &[entry(When::Launcher)]));
        assert_eq!(start_game(&paths, &spawner), Ok(()));
        // The program follows on a thread of its own: waited for, at most 30 s (a loaded computer is slow).
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while recorder.program_calls().len() < 2 && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(recorder.calls().len(), 1, "the launcher started");
        assert_eq!(recorder.program_calls().len(), 2, "and the program with it");
        // A program that replaces the launcher whose file is gone: the reason is the file.
        std::fs::remove_file(&tool).expect("remove");
        assert!(start_programs::save(&paths, &[entry(When::Replaces)]));
        let reason = start_game(&paths, &spawner).expect_err("the file is gone");
        assert!(reason.contains(&tool) && !reason.contains('—'), "the reason names the file: {reason}");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn a_spawner_that_fails_gives_its_reason_back() {
        struct Broken;
        impl Spawner for Broken {
            fn spawn(&self, _: &[String], _: &[(String, String)]) -> Result<(), String> {
                Err("kaputt".into())
            }
        }
        let home = scratch("broken");
        let paths = linux(&home, &[]);
        assert!(paths.set_setting(STARTER_SETTING, Value::str("x")));
        let broken: std::sync::Arc<dyn Spawner> = std::sync::Arc::new(Broken);
        assert_eq!(start_game(&paths, &broken), Err("kaputt".to_string()));
        let _ = std::fs::remove_dir_all(home);
    }

    /// Polls until the lookup has run (a thread of its own), at most 30 s (a loaded computer is slow).
    fn looked(look: &mut Look, paths: &Paths, renew: bool, wanted: bool) -> Found {
        let mut found = look.poll(paths, renew);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !(found.looked && found.starter == wanted) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(10));
            found = look.poll(paths, false);
        }
        found
    }

    #[test]
    fn the_look_finds_the_way_in_a_thread_of_its_own_and_renews_on_demand() {
        let home = scratch("look");
        let paths = linux(&home, &[]);
        let mut look = Look::default();
        // The first call never waits for the lookup: nothing is known yet.
        assert_eq!(look.poll(&paths, false), Found::default());
        let found = looked(&mut look, &paths, false, false);
        assert!(found.looked && !found.starter, "no way yet: {found:?}");
        // An own command is entered: not seen before the lookup is renewed (it is run every twenty seconds).
        assert!(paths.set_setting(STARTER_SETTING, Value::str("lutris rungame/x")));
        assert!(!look.poll(&paths, false).starter, "a result stands until it is renewed");
        assert!(looked(&mut look, &paths, true, true).starter, "renewed: the command counts");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn mangohud_comes_with_the_start_only_when_possible_wanted_and_installed() {
        let on = vec![("MANGOHUD".to_string(), "1".to_string())];
        for possible in [false, true] {
            for wanted in [false, true] {
                for installed in [false, true] {
                    let expected = if possible && wanted && installed { on.clone() } else { Vec::new() };
                    assert_eq!(mangohud_env(possible, wanted, installed), expected, "{possible} {wanted} {installed}");
                }
            }
        }
    }

    #[test]
    fn unknown_counts_as_running_for_everything_that_writes_in_the_files_of_the_game() {
        let home = scratch("laeuft");
        let game = format!("{home}/StarCitizen/LIVE");
        touch(&format!("{game}/Game.log"), "x");
        let paths = linux(&home, &[(ENV_INSTALL_DIR, game.as_str()), (ENV_NO_PROCESS, "1")]);
        // A Game.log written a moment ago: the game runs.
        assert_eq!(run_state(&paths), RunState::Running);
        // An old one: it does not.
        age(&format!("{game}/Game.log"), 3600);
        assert_eq!(run_state(&paths), RunState::Idle);
        assert!(!run_state(&paths).blocks_writing());
        // No game folder: nobody can say, so nothing is written.
        let nothing = scratch("laeuft-nichts");
        let none = linux(&nothing, &[(ENV_NO_PROCESS, "1")]);
        assert_eq!(run_state(&none), RunState::Unknown);
        assert!(RunState::Unknown.blocks_writing() && RunState::Running.blocks_writing());
        let _ = std::fs::remove_dir_all(home);
        let _ = std::fs::remove_dir_all(nothing);
    }

    fn age(path: &str, seconds: u64) {
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
        std::fs::File::options().write(true).open(path).and_then(|f| f.set_modified(old)).expect("age");
    }

    #[test]
    fn the_process_list_and_every_channel_decide_before_anything_is_deleted() {
        let home = scratch("laeuft-prozess");
        let live = format!("{home}/StarCitizen/LIVE");
        let ptu = format!("{home}/StarCitizen/PTU");
        touch(&format!("{live}/Game.log"), "x");
        touch(&format!("{ptu}/Game.log"), "x");
        age(&format!("{live}/Game.log"), 3600);
        let paths = linux(&home, &[(ENV_INSTALL_DIR, live.as_str()), (ENV_NO_PROCESS, "1")]);
        // The folder that is read lies quiet, the game is played in the other channel: it runs.
        assert_eq!(run_state_with(&paths, None), RunState::Running, "a fresh log of another channel counts");
        age(&format!("{ptu}/Game.log"), 3600);
        assert_eq!(run_state_with(&paths, None), RunState::Idle, "all quiet");
        // The process list is the word where there is one.
        assert_eq!(run_state_with(&paths, Some(true)), RunState::Running, "in the list, whatever the logs say");
        assert_eq!(run_state_with(&paths, Some(false)), RunState::Idle);
        // No log at all: the list says it does not run, or nobody can say.
        let nothing = scratch("laeuft-prozess-leer");
        let none = linux(&nothing, &[(ENV_NO_PROCESS, "1")]);
        assert_eq!(run_state_with(&none, Some(false)), RunState::Idle);
        assert_eq!(run_state_with(&none, Some(true)), RunState::Running);
        assert_eq!(run_state_with(&none, None), RunState::Unknown);
        let _ = std::fs::remove_dir_all(home);
        let _ = std::fs::remove_dir_all(nothing);
    }

    #[test]
    fn a_game_process_that_cannot_be_read_holds_writing_but_reading_goes_by_the_log() {
        let home = scratch("laeuft-unsicher");
        let live = format!("{home}/StarCitizen/LIVE");
        touch(&format!("{live}/Game.log"), "x");
        age(&format!("{live}/Game.log"), 3600);
        let paths = linux(&home, &[(ENV_INSTALL_DIR, live.as_str()), (ENV_NO_PROCESS, "1")]);
        // StarCitizen.exe with a command line that cannot be read (maybe the shader run after a patch), the log
        // lies quiet: writers wait (in doubt it runs), the reader of the game files does not.
        let unsure = Some(Some(Seen::Unsure));
        assert_eq!(run_state_with(&paths, game_from(unsure)), RunState::Running, "for writing it runs");
        assert_eq!(read_state_with(&paths, unsure), RunState::Idle, "for reading the quiet log decides");
        // A fresh log: it runs for both.
        age(&format!("{live}/Game.log"), 0);
        assert_eq!(read_state_with(&paths, unsure), RunState::Running);
        age(&format!("{live}/Game.log"), 3600);
        // Counter-checks: the game read as the game runs for both; the shader run and nothing do not.
        assert_eq!(read_state_with(&paths, Some(Some(Seen::Game))), RunState::Running);
        assert_eq!(read_state_with(&paths, Some(Some(Seen::ShaderRun))), RunState::Idle);
        assert_eq!(read_state_with(&paths, Some(None)), RunState::Idle);
        // No log at all and a process that cannot be read: nobody can say, the reader waits too.
        let nothing = scratch("laeuft-unsicher-leer");
        let none = linux(&nothing, &[(ENV_NO_PROCESS, "1")]);
        assert_eq!(read_state_with(&none, unsure), RunState::Unknown);
        let _ = std::fs::remove_dir_all(home);
        let _ = std::fs::remove_dir_all(nothing);
    }

    /// What [`game_process`] makes of an answer of [`game_process_seen`].
    fn game_from(seen: Option<Option<Seen>>) -> Option<bool> {
        seen.map(|seen| seen.is_some_and(|seen| seen != Seen::ShaderRun))
    }

    #[test]
    fn a_process_of_the_game_is_seen_as_the_game_the_shader_run_or_unsure_and_the_game_tells_most() {
        let line = |text: &'static str| move || Some(text.to_string());
        assert_eq!(seen_as("StarCitizen.exe", line("StarCitizen.exe -nosplash")), Some(Seen::Game));
        assert_eq!(seen_as("starcitizen.exe", line("StarCitizen.exe -PSOCacheGen")), Some(Seen::ShaderRun));
        assert_eq!(seen_as("StarCitizen.exe", || None), Some(Seen::Unsure));
        assert_eq!(seen_as("RSI Launcher.exe", never_asked), None, "the open launcher alone is no game");
        // The starter the launcher starts is the game from its first second, before `StarCitizen.exe` is there.
        assert_eq!(
            seen_as("StarCitizen_Launcher.exe", line("StarCitizen_Launcher.exe -no_login_dialog")),
            Some(Seen::Game)
        );
        assert_eq!(seen_as("starcitizen_launcher.exe", || None), Some(Seen::Unsure));
        assert!(counts_as_game("StarCitizen_Launcher.exe", line("StarCitizen_Launcher.exe -envtag PUB")));
        assert!(!counts_as_game("RSI Launcher.exe", never_asked));
        assert!(!counts_as_game("StarCitizenService.exe", never_asked));
        // A stand-in of a check of its own name does not take the starter for itself.
        assert!(!counts_as_program("StarCitizen_Launcher.exe", "probe.exe", never_asked));
        // Several processes: the game before one that cannot be read, that before the shader run.
        assert_eq!(most_telling([Seen::ShaderRun, Seen::Unsure, Seen::Game]), Some(Seen::Game));
        assert_eq!(most_telling([Seen::ShaderRun, Seen::Unsure]), Some(Seen::Unsure));
        assert_eq!(most_telling([Seen::ShaderRun]), Some(Seen::ShaderRun));
        assert_eq!(most_telling([]), None);
        // game_process keeps its answer: a process that cannot be read counts for every writer.
        assert_eq!(game_from(Some(Some(Seen::Unsure))), Some(true));
        assert_eq!(game_from(Some(Some(Seen::ShaderRun))), Some(false));
    }

    /// When a command line cannot be read: a process of another account (the system process, number 4) is closed to
    /// this one; its own process is open. No program is started under the name of the game.
    #[cfg(windows)]
    #[test]
    fn the_command_line_of_a_process_of_another_account_cannot_be_read() {
        assert_eq!(windows_command_line(4), None, "the system process");
        let own = windows_command_line(std::process::id()).expect("its own process");
        assert!(!own.is_empty());
    }

    #[test]
    fn the_test_channels_are_known_by_the_name_of_their_folder() {
        // The two channels under an agreement are known to the test build only; PTU is public and says nothing.
        let secret = |name: &'static str| crate::edition::IS_TEST_BUILD.then_some(name);
        for (folder, channel) in [
            ("C:\\Games\\Roberts Space Industries\\StarCitizen\\PTU", None),
            ("/home/me/Games/star-citizen/drive_c/RSI/StarCitizen/eptu/", secret("EPTU")),
            ("D:\\RSI\\StarCitizen\\TECH-PREVIEW", secret("TECH-PREVIEW")),
            ("C:\\RSI\\StarCitizen\\LIVE", None),
            ("C:\\RSI\\StarCitizen\\HOTFIX", None),
            ("C:\\RSI\\PTU\\StarCitizen", None),
            ("", None),
        ] {
            assert_eq!(test_channel(folder).as_deref(), channel, "{folder}");
        }
    }

    #[test]
    fn the_layer_file_of_mangohud_is_found_by_its_name() {
        let dir = std::env::temp_dir().join(format!("versekit-start-{}-layer", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).expect("folder");
        assert!(!layer_in(std::slice::from_ref(&dir)), "an empty folder has none");
        std::fs::write(dir.join("other.json"), "x").expect("file");
        std::fs::write(dir.join("MangoHud.x86_64.txt"), "x").expect("file");
        assert!(!layer_in(std::slice::from_ref(&dir)), "neither the wrong name nor the wrong ending");
        std::fs::write(dir.join("MangoHud.x86_64.json"), "x").expect("file");
        assert!(layer_in(std::slice::from_ref(&dir)));
        assert!(!layer_in(&[dir.join("not-there")]));
        let _ = std::fs::remove_dir_all(dir);
    }

    fn never_asked() -> Option<String> {
        panic!("the command line is asked for only when the name fits");
    }

    #[test]
    fn the_game_counts_and_the_shader_run_of_the_launcher_does_not() {
        let line = |text: &'static str| move || Some(text.to_string());
        // The game: with no switch, with other switches, in any case of the name.
        assert!(counts_as_game("StarCitizen.exe", line(r#""C:\RSI\StarCitizen\LIVE\Bin64\StarCitizen.exe""#)));
        assert!(counts_as_game("starcitizen.exe", line("StarCitizen.exe -no_login_dialog -nosplash")));
        assert!(counts_as_game("STARCITIZEN.EXE", line("StarCitizen.exe")));
        // The shader run after a patch: the same program with the switch, whatever the case or the place.
        assert!(!counts_as_game("StarCitizen.exe", line("StarCitizen.exe -PSOCacheGen")));
        assert!(!counts_as_game("StarCitizen.exe", line("StarCitizen.exe -psocachegen -nosplash")));
        assert!(!counts_as_game("starcitizen.exe", line(r#""C:\RSI\Bin64\StarCitizen.exe" -nosplash -PSOCACHEGEN"#)));
        // A command line that cannot be read does not clear the process: in doubt it is the game.
        assert!(counts_as_game("StarCitizen.exe", || None));
        // The launcher and every other program never count, and their command line is not even asked for.
        assert!(!counts_as_game("RSI Launcher.exe", never_asked));
        assert!(!counts_as_game("notepad.exe", never_asked));
    }

    #[test]
    fn under_wine_the_command_line_decides_too() {
        assert!(counts_as_wine_game("Z:\\games\\StarCitizen\\LIVE\\Bin64\\StarCitizen.exe -nosplash"));
        assert!(counts_as_wine_game("wine C:\\StarCitizen.exe"));
        assert!(!counts_as_wine_game("C:\\windows\\system32\\wineboot.exe"));
        assert!(!counts_as_wine_game("wine Z:\\Bin64\\StarCitizen.exe -PSOCacheGen"));
        assert!(!counts_as_wine_game("wine z:\\bin64\\starcitizen.exe -psocachegen -nosplash"));
        assert!(!counts_as_wine_game("wine RSI Launcher.exe"));
    }

    /// A copy of the command interpreter under the name of the game, started with `tail` as its command line.
    /// The name of the stand-in of the game the checks start. Never the name of the game: every program on the
    /// computer that looks for the game (the running VerseKit, the brakes of other runs) would take it for the game.
    ///
    /// ⚠ Each check has a name of its own, and so has each run of the checks: the list of processes is the one of the
    /// whole computer, and a stand-in of the game that another check or another run starts at the same moment must
    /// not count for this check.
    fn stand_in(check: &str) -> String {
        format!("vk-test-game-{check}-{}.exe", std::process::id())
    }

    #[test]
    fn no_check_starts_a_process_named_like_the_game() {
        let name = stand_in("name");
        assert!(!name.eq_ignore_ascii_case(GAME_EXE), "the stand-in is named like the game");
        assert!(!counts_as_game(&name, || None), "the program counts the stand-in as the game");
    }

    #[cfg(windows)]
    fn fake_game(exe_name: &str, folder: &str, tail: &str) -> (std::process::Child, std::path::PathBuf) {
        use std::os::windows::process::CommandExt;
        let dir = std::env::temp_dir().join(format!("versekit-start-{}-{folder}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        let exe = dir.join(exe_name);
        let system = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        std::fs::copy(Path::new(&system).join("System32").join("cmd.exe"), &exe).expect("copy");
        let child = std::process::Command::new(&exe).raw_arg(tail).spawn().expect("start");
        (child, dir)
    }

    #[cfg(windows)]
    #[test]
    fn the_command_line_of_a_running_process_is_read_and_decides() {
        let waits = "/c ping -n 20 127.0.0.1 >nul & rem";
        let own = stand_in("befehlszeile");
        let (mut shader, shader_dir) = fake_game(&own, "shader", &format!("{waits} -PSOCacheGen"));
        let (mut game, game_dir) = fake_game(&own, "spiel", &format!("{waits} -nosplash"));
        let shader_line = windows_command_line(shader.id()).expect("readable");
        let game_line = windows_command_line(game.id()).expect("readable");
        let shader_counts = counts_as_program(&own, &own, || windows_command_line(shader.id()));
        let game_counts = counts_as_program(&own, &own, || windows_command_line(game.id()));
        let _ = shader.kill();
        let _ = game.kill();
        let _ = shader.wait();
        let _ = game.wait();
        let _ = std::fs::remove_dir_all(shader_dir);
        let _ = std::fs::remove_dir_all(game_dir);
        assert!(shader_line.contains("-PSOCacheGen"), "{shader_line}");
        assert!(game_line.contains("-nosplash"), "{game_line}");
        assert!(!shader_counts, "the shader run does not count");
        assert!(game_counts, "the game does");
    }

    #[cfg(windows)]
    #[test]
    fn the_process_list_holds_a_game_but_not_a_shader_run() {
        let waits = "/c ping -n 20 127.0.0.1 >nul & rem";
        // The list is searched for the stand-in, under its own name: the same way as for the game.
        let own = stand_in("liste");
        let before = program_process(&own);
        // The game of another check, started at this moment, as it happens in a busy run: it does not count here.
        let other = stand_in("befehlszeile");
        let (mut fremd, fremd_dir) = fake_game(&other, "liste-fremd", &format!("{waits} -nosplash"));
        let (mut shader, shader_dir) = fake_game(&own, "liste-shader", &format!("{waits} -PSOCacheGen"));
        let with_shader = program_process(&own);
        let (mut game, game_dir) = fake_game(&own, "liste-spiel", &format!("{waits} -nosplash"));
        let with_game = program_process(&own);
        let _ = shader.kill();
        let _ = game.kill();
        let _ = fremd.kill();
        let _ = shader.wait();
        let _ = game.wait();
        let _ = fremd.wait();
        let _ = std::fs::remove_dir_all(shader_dir);
        let _ = std::fs::remove_dir_all(game_dir);
        let _ = std::fs::remove_dir_all(fremd_dir);
        assert_eq!(with_game, Some(true), "a process named like the game");
        if before == Some(false) {
            assert_eq!(with_shader, Some(false), "the shader run is not the game");
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_process_that_cannot_be_asked_counts_as_the_game() {
        // No process has this number, so there is nothing to open.
        assert_eq!(windows_command_line(0xFFFF_FFF0), None);
        assert!(counts_as_game("StarCitizen.exe", || windows_command_line(0xFFFF_FFF0)));
    }
}
