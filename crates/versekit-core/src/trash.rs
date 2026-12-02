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

//! Moves a file or a folder to the recycle bin of the system, so it can be brought back: Windows through the shell,
//! Linux into the trash of the desktop (freedesktop.org), macOS into `~/.Trash`. Nothing is deleted for good.

use std::io;

/// Moves `path` (a file or a folder) to the recycle bin.
///
/// # Errors
///
/// Where the path is not there or the system did not take it.
pub fn to_trash(path: &str) -> io::Result<()> {
    if std::fs::symlink_metadata(path).is_err() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "nothing to move"));
    }
    system::to_trash(path)
}

#[cfg(windows)]
mod system {
    use std::io;

    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW, SHFileOperationW,
    };

    pub(super) fn to_trash(path: &str) -> io::Result<()> {
        // The shell takes a list of paths ended by two zeros, with backslashes.
        let mut from: Vec<u16> = path.replace('/', "\\").encode_utf16().collect();
        from.extend([0, 0]);
        let mut operation = SHFILEOPSTRUCTW {
            hwnd: std::ptr::null_mut(),
            wFunc: FO_DELETE,
            pFrom: from.as_ptr(),
            pTo: std::ptr::null(),
            fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
            fAnyOperationsAborted: 0,
            hNameMappings: std::ptr::null_mut(),
            lpszProgressTitle: std::ptr::null(),
        };
        // SAFETY: `from` lives during the call and ends with two zeros; no window, no dialog.
        let result = unsafe { SHFileOperationW(&raw mut operation) };
        if result != 0 || operation.fAnyOperationsAborted != 0 {
            return Err(io::Error::other(format!("SHFileOperationW {result:#x}")));
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod system {
    use std::io;
    use std::path::{Path, PathBuf};

    /// The folder of the trash: `~/.Trash` on macOS, `$XDG_DATA_HOME/Trash` (or `~/.local/share/Trash`) elsewhere.
    fn trash_root() -> io::Result<PathBuf> {
        let home = std::env::var_os("HOME").map(PathBuf::from).ok_or_else(|| io::Error::other("no home"))?;
        if cfg!(target_os = "macos") {
            return Ok(home.join(".Trash"));
        }
        let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".local/share"));
        Ok(data.join("Trash"))
    }

    pub(super) fn to_trash(path: &str) -> io::Result<()> {
        let source = std::fs::canonicalize(path)?;
        let root = trash_root()?;
        let files = if cfg!(target_os = "macos") { root.clone() } else { root.join("files") };
        std::fs::create_dir_all(&files)?;
        let name = source.file_name().map_or_else(|| "versekit".into(), |n| n.to_string_lossy().into_owned());
        // A free name: the trash may hold one of the same name already.
        let mut target = files.join(&name);
        let mut number = 1;
        while target.exists() {
            number += 1;
            target = files.join(format!("{name}.{number}"));
        }
        if !cfg!(target_os = "macos") {
            let info = root.join("info");
            std::fs::create_dir_all(&info)?;
            let file = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let text = format!("[Trash Info]\nPath={}\nDeletionDate={}\n", encoded(&source), deletion_date());
            std::fs::write(info.join(format!("{file}.trashinfo")), text)?;
        }
        std::fs::rename(&source, &target)
    }

    /// The path as the trash info writes it: every byte outside the plain ones as `%XX`.
    fn encoded(path: &Path) -> String {
        let mut out = String::new();
        for byte in path.to_string_lossy().bytes() {
            if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) {
                out.push(char::from(byte));
            } else {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
        out
    }

    /// The time of now as the trash info writes it (`YYYY-MM-DDThh:mm:ss`, local time).
    fn deletion_date() -> String {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| i64::try_from(since.as_secs()).unwrap_or(0));
        crate::formats::local_time(seconds)
            .map_or_else(String::new, |time| crate::formats::strftime("%Y-%m-%dT%H:%M:%S", &time))
    }
}
