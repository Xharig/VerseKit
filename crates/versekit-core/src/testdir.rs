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

//! Names of the throwaway folders of the checks. The process number alone is
//! not enough: Windows hands numbers out again soon, and a folder an earlier
//! run left behind would then hold its files. The tag of a run adds the time
//! the run started, so a folder of this run is never one of an earlier run;
//! within the run it stays the same, as the process number did.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// `<process number>-<start of the run>`, the same for the whole run. The first call also arranges that the
/// folders of this run in the temporary folder go when the process ends ([`sweep_run`]), passed or failed.
pub fn run_tag() -> String {
    static TAG: OnceLock<String> = OnceLock::new();
    TAG.get_or_init(|| {
        let started = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_micros());
        let tag = format!("{}-{:x}", std::process::id(), started % 0x1_0000_0000_0000);
        sweep_at_exit(&tag);
        tag
    })
    .clone()
}

/// The tag of this run, for the sweep at the end of the process.
static SWEEP_TAG: OnceLock<String> = OnceLock::new();

unsafe extern "C" {
    /// Registers a function to run when the process ends (C runtime).
    fn atexit(callback: extern "C" fn()) -> i32;
}

extern "C" fn sweep_own_run() {
    if let Some(tag) = SWEEP_TAG.get() {
        sweep_run(&std::env::temp_dir(), tag);
    }
}

fn sweep_at_exit(tag: &str) {
    if SWEEP_TAG.set(tag.to_string()).is_ok() {
        // SAFETY: `sweep_own_run` is a plain function that stays valid for the whole run.
        let _ = unsafe { atexit(sweep_own_run) };
    }
}

/// Whether `name` is a folder name of the run `tag`: it begins with `versekit-` and holds the tag between dashes
/// (or at its end).
fn is_of_run(name: &str, tag: &str) -> bool {
    name.starts_with("versekit-") && (name.contains(&format!("-{tag}-")) || name.ends_with(&format!("-{tag}")))
}

/// Removes the folders directly in `base` whose names begin with `versekit-` and carry the tag of the run `tag`.
/// Nothing deeper is looked at, and a link (a junction or a symbolic link) is taken off, never followed. Returns
/// how many were removed.
pub fn sweep_run(base: &std::path::Path, tag: &str) -> usize {
    let Ok(entries) = std::fs::read_dir(base) else { return 0 };
    let mut removed = 0;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        if !is_of_run(&name.to_string_lossy(), tag) {
            continue;
        }
        let path = entry.path();
        let Ok(kind) = std::fs::symlink_metadata(&path) else { continue };
        let gone = if kind.file_type().is_symlink() || is_junction(&kind) {
            // Only the link itself goes; a junction is removed as a folder, which does not touch its target.
            std::fs::remove_dir(&path).or_else(|_| std::fs::remove_file(&path)).is_ok()
        } else if kind.is_dir() {
            std::fs::remove_dir_all(&path).is_ok()
        } else {
            std::fs::remove_file(&path).is_ok()
        };
        removed += usize::from(gone);
    }
    removed
}

/// Whether the entry is a junction (Windows reparse point that is no symbolic link).
fn is_junction(kind: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        kind.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        let _ = kind;
        false
    }
}

/// A new, empty folder `versekit-<name>-<run tag>-<number>` in the temporary
/// folder: a folder of its own for every call, emptied first. The caller
/// removes it; [`Dir`] does that on its own.
pub fn fresh(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("versekit-{name}-{}-{number}", run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Panics where a check is about to make a folder outside the temporary folder (a `/home/x` taken as the home of
/// a Windows host makes `<drive>:\home\x`). Called by `jsonio::make_dirs` in the tests of this crate. A relative
/// path is left alone; it lies under the working folder of the check.
pub fn assert_inside_temp(path: &str) {
    let key = |text: &str| text.replace('\\', "/").trim_end_matches('/').to_lowercase();
    let (given, temp) = (key(path), key(&std::env::temp_dir().to_string_lossy()));
    let absolute = given.starts_with('/') || given.as_bytes().get(1) == Some(&b':');
    assert!(
        !absolute || given == temp || given.starts_with(&format!("{temp}/")),
        "a check makes a folder outside the temporary folder: {path} (temporary: {temp})"
    );
}

/// A link to a folder that needs no rights: a junction under Windows, a symbolic link elsewhere. `link` is the
/// new name, `target` the folder it leads to.
pub fn link_folder(link: &std::path::Path, target: &std::path::Path) {
    #[cfg(windows)]
    {
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            // mklink takes backslashes only: a slash would read as a switch.
            .arg(link.to_string_lossy().replace('/', "\\"))
            .arg(target.to_string_lossy().replace('/', "\\"))
            .stdout(std::process::Stdio::null())
            .status()
            .expect("cmd runs");
        assert!(status.success(), "junction made");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).expect("link made");
}

/// Sets the time of change of `path` to now without writing into it. The writing of a file can be held for a second
/// and more (a virus scanner looks at it as it is closed), so a check of "just written" that needs the time of
/// change close to now sets it right before it looks; only the attributes are opened, which nobody scans.
pub fn freshen(path: &std::path::Path) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_WRITE_ATTRIBUTES alone.
        options.access_mode(0x100);
    }
    #[cfg(not(windows))]
    options.write(true);
    options.open(path)?.set_modified(SystemTime::now())
}

/// A folder of [`fresh`] that is removed when the value goes.
pub struct Dir(PathBuf);

impl Dir {
    pub fn new(name: &str) -> Dir {
        Dir(fresh(name))
    }

    pub fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The `AppData\Local` folder of a made-up player below `home`, where the game keeps its settings: in the home
/// folder on Windows, in the Wine prefix `.wine` elsewhere.
pub fn local_appdata(home: &str) -> String {
    if cfg!(windows) {
        format!("{home}/AppData/Local")
    } else {
        format!("{home}/.wine/drive_c/users/spieler/AppData/Local")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sweep_takes_the_folders_of_the_run_and_nothing_else() {
        let base = Dir::new("kehren");
        let make = |name: &str| {
            let folder = base.path().join(name);
            std::fs::create_dir_all(folder.join("tief")).unwrap();
            std::fs::write(folder.join("tief").join("x"), "x").unwrap();
            folder
        };
        let tag = "4711-abc";
        let (mine, mine_end, other_run, no_prefix, in_name) = (
            make("versekit-a-4711-abc-0"),
            make("versekit-b-4711-abc"),
            make("versekit-c-4712-abc-0"),
            make("fremd-4711-abc-0"),
            make("versekit-d-14711-abc-0"),
        );
        // A link to a folder with a file: the link goes, the target and its file stay.
        let target = make("ziel");
        let link = base.path().join("versekit-e-4711-abc-9");
        link_folder(&link, &target);
        let deep = make("versekit-f-4711-abc-1").join("versekit-g-4711-abc-2");
        std::fs::create_dir_all(&deep).unwrap();
        assert_eq!(sweep_run(base.path(), tag), 4);
        assert!(!mine.exists() && !mine_end.exists() && !link.exists());
        assert!(other_run.exists() && no_prefix.exists() && in_name.exists(), "other runs and names stay");
        assert!(target.join("tief").join("x").exists(), "the target of a link is never followed");
        assert_eq!(sweep_run(&base.path().join("gibt-es-nicht"), tag), 0);
    }

    #[test]
    fn a_folder_outside_the_temporary_folder_is_refused() {
        let inside = std::env::temp_dir().join("a").join("b");
        assert_inside_temp(&inside.to_string_lossy());
        assert_inside_temp("relative/folder");
        for outside in ["/home/spieler/VerseKit", "/home/x", "E:\\Games", "C:\\Users\\x\\VerseKit"] {
            assert!(std::panic::catch_unwind(|| assert_inside_temp(outside)).is_err(), "{outside}");
        }
    }

    #[test]
    fn a_folder_is_new_empty_and_goes_with_its_value() {
        assert_eq!(run_tag(), run_tag(), "the same within a run");
        // The second part is the start of the run: within the last hour, as the process number
        // alone would never tell an earlier run apart.
        let started =
            run_tag().strip_prefix(&format!("{}-", std::process::id())).map(str::to_string).expect("pid first");
        let started = u128::from_str_radix(&started, 16).expect("hex");
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_micros() % 0x1_0000_0000_0000;
        assert!(now.wrapping_sub(started) % 0x1_0000_0000_0000 < 3_600_000_000, "{started} against {now}");
        let first = Dir::new("testordner");
        let second = Dir::new("testordner");
        assert_ne!(first.path(), second.path(), "a folder of its own for every call");
        std::fs::write(first.path().join("x"), "x").unwrap();
        let kept = first.path().to_path_buf();
        drop(first);
        assert!(!kept.exists(), "removed with its value");
        assert!(second.path().is_dir() && std::fs::read_dir(second.path()).unwrap().next().is_none());
    }
}
