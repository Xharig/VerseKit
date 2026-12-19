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

//! Touch Portal as VerseKit sees it: is the program there, and putting the plugin, the icon pack and the ready made
//! pages into its data folder.
//!
//! Touch Portal names no file type to Windows (nothing under `HKCR\.tpp`, `.tpi`, `.tpz2` with version 4.7), so
//! opening a file does not reach it. VerseKit therefore writes what an import writes, into `%APPDATA%\TouchPortal`:
//! `plugins\VerseKit\`, `iconpacks\VerseKit-Icons\`, `pages\<title>.tml` and the pictures of their buttons into
//! `icons\`. Nothing of anybody else is overwritten: everything is looked at before the first file is written. The one
//! change to a page of the player is a button on an empty place of `(main)` ([`MainButton`]).

use std::path::{Path, PathBuf};

use crate::paths::Host;

mod main_page;
pub use main_page::{BACKUP as MAIN_BACKUP, MainButton};

/// The plugin, as `tools/touchportal_paket.ps1` writes it.
pub const PLUGIN_FILE: &str = "VerseKit.tpp";
/// The icon pack.
pub const ICON_FILE: &str = "VerseKit-Icons.tpi";
/// The id of the VerseKit plugin; a page that names it is one of VerseKit.
pub const PLUGIN_ID: &str = "com.xharig.versekit.touchportal";

/// The file of the ready made pages in German or English.
pub fn pages_file(german: bool) -> String {
    format!("VerseKit-Seiten-{}.tpz2", if german { "de" } else { "en" })
}

/// Where Touch Portal is to be had.
pub const WEBSITE: &str = "https://www.touch-portal.com/";

/// Is Touch Portal on this computer: its program under the programs, a running process or its data folder
/// (`%APPDATA%\TouchPortal`, for an installation elsewhere). Windows only.
pub fn installed(host: &Host) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let programs = ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"].iter().filter_map(|name| host.var_set(name));
    let data = host.var_set("APPDATA").map(|folder| Path::new(folder).join("TouchPortal"));
    found(programs.map(Path::new), data.as_deref()) || running()
}

fn found<'a>(programs: impl Iterator<Item = &'a Path>, data: Option<&Path>) -> bool {
    let mut programs = programs;
    programs.any(|folder| folder.join("Touch Portal").join("TouchPortal.exe").is_file())
        || data.is_some_and(Path::is_dir)
}

#[cfg(windows)]
fn running() -> bool {
    crate::streamdeck::running_program("touchportal.exe").is_some()
}

#[cfg(not(windows))]
fn running() -> bool {
    false
}

/// The folder that holds all files; `None` when one of them is missing.
pub fn folder_with_files(folder: &Path) -> Option<PathBuf> {
    let all = [PLUGIN_FILE.to_string(), ICON_FILE.to_string(), pages_file(true), pages_file(false)];
    all.iter().all(|name| folder.join(name).is_file()).then(|| folder.to_path_buf())
}

/// [`folder_with_files`] of the folder of the running program.
pub fn shipped_folder() -> Option<PathBuf> {
    folder_with_files(std::env::current_exe().ok()?.parent()?)
}

/// The data folder of Touch Portal, where it exists (Touch Portal makes it on its first start).
pub fn data_folder(host: &Host) -> Option<PathBuf> {
    let folder = Path::new(host.var_set("APPDATA")?).join("TouchPortal");
    folder.is_dir().then_some(folder)
}

/// What an installation put in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Installed {
    /// The titles of the pages written.
    pub pages: Vec<String>,
    /// Titles of pages of somebody else with the name of one of ours: left as they are.
    pub kept: Vec<String>,
    /// The button „VerseKit“ on `(main)`.
    pub main_button: MainButton,
}

/// Why an installation did not happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// A folder of the same name that is not of VerseKit.
    Foreign(String),
    /// A file of VerseKit could not be read.
    Source(String),
    /// A file could not be written (Touch Portal holds the program of the plugin while it runs).
    Write(String),
}

/// The files of the archive `file` as (path below `target`, content). A name that leads elsewhere is refused.
fn unpack(file: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, Failure> {
    let broken = || Failure::Source(file.display().to_string());
    let data = std::fs::read(file).map_err(|_| broken())?;
    let mut out = Vec::new();
    for entry in crate::zip::entries(&data).map_err(|_| broken())? {
        if entry.name.ends_with('/') {
            continue;
        }
        let path = PathBuf::from(&entry.name);
        if entry.name.contains(['\\', ':']) || !path.components().all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            return Err(broken());
        }
        out.push((path, crate::zip::read(&data, &entry).map_err(|_| broken())?));
    }
    if out.is_empty() {
        return Err(broken());
    }
    Ok(out)
}

/// Is `folder` free for us: not there, empty, or its file `mark` holds `word`.
fn ours(folder: &Path, mark: &str, word: &str) -> Result<(), Failure> {
    let empty = std::fs::read_dir(folder).map_or(!folder.exists(), |mut list| list.next().is_none());
    if empty || std::fs::read_to_string(folder.join(mark)).is_ok_and(|text| text.contains(word)) {
        return Ok(());
    }
    Err(Failure::Foreign(folder.display().to_string()))
}

/// Puts the plugin, the icon pack and the pages of the language from `source` into the data folder `data` of Touch
/// Portal. Files of VerseKit already there are replaced.
///
/// # Errors
///
/// [`Failure`]; with [`Failure::Foreign`] and [`Failure::Source`] nothing was written.
pub fn install(source: &Path, data: &Path, german: bool) -> Result<Installed, Failure> {
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    // The plugin: its archive holds the folder `VerseKit`.
    let plugins = data.join("plugins");
    ours(&plugins.join("VerseKit"), "entry.tp", PLUGIN_ID)?;
    for (path, bytes) in unpack(&source.join(PLUGIN_FILE))? {
        if !path.starts_with("VerseKit") {
            return Err(Failure::Source(PLUGIN_FILE.to_string()));
        }
        files.push((plugins.join(path), bytes));
    }
    // The icon pack lies in a folder named after its file.
    let icons = data.join("iconpacks").join("VerseKit-Icons");
    ours(&icons, "info.txt", "author=Xharig")?;
    files.extend(unpack(&source.join(ICON_FILE))?.into_iter().map(|(path, bytes)| (icons.join(path), bytes)));
    // The pages, and the pictures of their buttons.
    let export = source.join(pages_file(german));
    let broken = || Failure::Source(export.display().to_string());
    let mut done = Installed::default();
    let mut read = Vec::new();
    for (path, bytes) in unpack(&export)? {
        if let Ok(picture) = path.strip_prefix("img") {
            if !picture.to_string_lossy().starts_with("versekit-") {
                return Err(broken());
            }
            files.push((data.join("icons").join(picture), bytes));
        } else if path == Path::new("data.json") {
            let all: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| broken())?;
            for page in all["pages"].as_array().ok_or_else(broken)? {
                let text = page.as_str().ok_or_else(broken)?;
                let value: serde_json::Value = serde_json::from_str(text).map_err(|_| broken())?;
                let title = value["KEY_TITLE"].as_str().ok_or_else(broken)?.to_string();
                if !(title == "VerseKit" || title.starts_with("VerseKit ")) || title.contains(['/', '\\', ':']) {
                    return Err(broken());
                }
                let file = data.join("pages").join(format!("{title}.tml"));
                if file.exists() && !std::fs::read_to_string(&file).is_ok_and(|old| old.contains(PLUGIN_ID)) {
                    done.kept.push(title.clone());
                } else {
                    done.pages.push(title.clone());
                    files.push((file, text.as_bytes().to_vec()));
                }
                read.push(value);
            }
        }
    }
    for (file, bytes) in files {
        // Unchanged files are left alone: the running program of the plugin cannot be written.
        if std::fs::read(&file).is_ok_and(|old| old == bytes) {
            continue;
        }
        let failed = || Failure::Write(file.display().to_string());
        std::fs::create_dir_all(file.parent().ok_or_else(failed)?).map_err(|_| failed())?;
        std::fs::write(&file, bytes).map_err(|_| failed())?;
    }
    // Only to a page of ours: one of the same name of somebody else is left alone.
    if done.pages.iter().any(|title| title == "VerseKit")
        && let Some(button) = main_page::button_of(&read)
    {
        done.main_button = main_page::add(&data.join("pages"), &button)?;
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_portal_is_found_by_its_program_or_its_data() {
        let dir = crate::testdir::Dir::new("touchportal-da");
        let (programs, data) = (dir.path().join("programme"), dir.path().join("daten"));
        let at = |data: &Path| found(std::iter::once(programs.as_path()), Some(data));
        assert!(!at(&data), "nothing there");
        std::fs::create_dir_all(&data).expect("data");
        assert!(at(&data), "its data folder");
        std::fs::remove_dir(&data).expect("remove");
        let program = programs.join("Touch Portal");
        std::fs::create_dir_all(&program).expect("folder");
        std::fs::write(program.join("TouchPortal.exe"), b"x").expect("program");
        assert!(at(&data), "its program");
    }

    #[test]
    fn the_folder_counts_only_with_all_files() {
        let dir = crate::testdir::Dir::new("touchportal-dateien");
        for name in [PLUGIN_FILE.to_string(), ICON_FILE.to_string(), pages_file(true)] {
            std::fs::write(dir.path().join(name), b"x").expect("file");
        }
        assert_eq!(folder_with_files(dir.path()), None, "the English pages are missing");
        std::fs::write(dir.path().join(pages_file(false)), b"x").expect("pages");
        assert_eq!(folder_with_files(dir.path()), Some(dir.path().to_path_buf()));
    }

    fn zip(file: &Path, entries: &[(&str, &str)]) {
        let mut zip = crate::zip::Builder::new((2026, 1, 1, 0, 0, 0));
        for (name, text) in entries {
            zip.add(name, text.as_bytes()).expect("add");
        }
        std::fs::write(file, zip.finish().expect("zip")).expect("write");
    }

    /// A source folder with small archives of the shape of the real ones, and an empty data folder.
    fn setting(name: &str) -> (crate::testdir::Dir, PathBuf, PathBuf) {
        let dir = crate::testdir::Dir::new(name);
        let (source, data) = (dir.path().join("programm"), dir.path().join("TouchPortal"));
        std::fs::create_dir_all(&source).expect("source");
        std::fs::create_dir_all(data.join("pages")).expect("data");
        let entry = format!("{{\"id\": \"{PLUGIN_ID}\"}}");
        zip(&source.join(PLUGIN_FILE), &[("VerseKit/entry.tp", entry.as_str())]);
        zip(&source.join(ICON_FILE), &[("info.txt", "name=VerseKit\nauthor=Xharig\n"), ("v_lights.png", "bild")]);
        let page = |title: &str| serde_json::json!({"KEY_TITLE": title, "kPID": PLUGIN_ID}).to_string();
        let pages = serde_json::json!({"pages": [page("VerseKit Schiff"), page("VerseKit Energie")]}).to_string();
        zip(&source.join(pages_file(true)), &[("data.json", pages.as_str()), ("img/versekit-v_lights.png", "bild")]);
        (dir, source, data)
    }

    #[test]
    fn the_install_writes_what_an_import_writes_and_replaces_its_own() {
        let (_dir, source, data) = setting("touchportal-einrichten");
        std::fs::write(data.join("pages").join("(main).tml"), "fremd").expect("main");
        let done = install(&source, &data, true).expect("installed");
        assert_eq!(done.pages, ["VerseKit Schiff", "VerseKit Energie"]);
        for file in [
            "plugins/VerseKit/entry.tp",
            "iconpacks/VerseKit-Icons/info.txt",
            "iconpacks/VerseKit-Icons/v_lights.png",
            "icons/versekit-v_lights.png",
            "pages/VerseKit Schiff.tml",
        ] {
            assert!(data.join(file).is_file(), "{file}");
        }
        assert_eq!(std::fs::read_to_string(data.join("pages/(main).tml")).expect("main"), "fremd");
        assert_eq!(install(&source, &data, true).expect("again"), done, "an update replaces its own");
    }

    #[test]
    fn nothing_of_somebody_else_is_overwritten() {
        let (_dir, source, data) = setting("touchportal-fremd");
        let page = data.join("pages").join("VerseKit Schiff.tml");
        std::fs::write(&page, "eigene Seite").expect("page");
        let done = install(&source, &data, true).expect("installed");
        assert_eq!(
            (done.kept, done.pages),
            (vec!["VerseKit Schiff".to_string()], vec!["VerseKit Energie".to_string()])
        );
        assert_eq!(std::fs::read_to_string(&page).expect("page"), "eigene Seite");
        let (_dir, source, data) = setting("touchportal-fremdordner");
        let other = data.join("plugins").join("VerseKit");
        std::fs::create_dir_all(&other).expect("folder");
        std::fs::write(other.join("entry.tp"), "{\"id\": \"someone.else\"}").expect("entry");
        assert!(matches!(install(&source, &data, true), Err(Failure::Foreign(_))));
        assert!(!data.join("icons").exists() && !data.join("iconpacks").exists(), "nothing written");
    }

    #[test]
    fn an_archive_that_leads_elsewhere_writes_nothing() {
        let (_dir, source, data) = setting("touchportal-pfad");
        zip(&source.join(ICON_FILE), &[("../draussen.txt", "x")]);
        assert!(matches!(install(&source, &data, true), Err(Failure::Source(_))));
        assert!(!data.join("plugins").exists(), "nothing written");
    }
}
