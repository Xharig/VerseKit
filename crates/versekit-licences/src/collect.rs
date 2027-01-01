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

//! The list of the open-source libraries inside the program files that are shipped, with their licence texts.
//!
//! Which ones they are says `cargo tree` for the packages of the program files and the target of the build, without
//! what only runs while building (build scripts, macros); where their files lie says `cargo metadata`. The standard
//! library of Rust and the libraries inside it come from the files that come with the compiler. Used by the build
//! script, and by the test that compares the list in the program with the state of the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The packages whose program files are shipped, on every system and on Windows only (they come with the setup).
const SHIPPED: [&str; 1] = ["versekit-app"];
const SHIPPED_ON_WINDOWS: [&str; 2] = ["versekit-streamdeck", "versekit-touchportal"];

/// The licence texts of the packages that are published without one, by the start of their names: the files, from the
/// root of the repository. They are the texts of the source repositories of those packages.
const TEXTS_OF_PACKAGES: [(&str, &[&str]); 9] = [
    ("accesskit", &["crates/versekit-licences/texts/accesskit-NOTICE.txt", APACHE]),
    ("clipboard-win", &["crates/versekit-licences/texts/BSL-1.0.txt"]),
    ("ecolor", &[EGUI, APACHE]),
    ("eframe", &[EGUI, APACHE]),
    ("egui", &[EGUI, APACHE]),
    ("emath", &[EGUI, APACHE]),
    ("epaint", &[EGUI, APACHE]),
    ("profiling", &["crates/versekit-licences/texts/profiling-MIT.txt", APACHE]),
    ("spirv", &[APACHE]),
];
const EGUI: &str = "crates/versekit-licences/texts/egui-MIT.txt";
const APACHE: &str = "crates/versekit-licences/texts/Apache-2.0.txt";

/// A part of the runtime of the AppImage, the program in front of the packed files (`RUNTIME_VERSION` in
/// `packaging/appimage.sh`).
pub struct RuntimePart {
    pub name: &'static str,
    pub version: &'static str,
    pub licence: &'static str,
    /// Where its source code of that version is.
    source: &'static str,
    note: &'static str,
    /// Its texts, from the folder [`RUNTIME_TEXTS`].
    texts: &'static [&'static str],
}

const RUNTIME_TEXTS: &str = "crates/versekit-licences/texts/appimage";
const IN_RUNTIME: &str = "Im Startprogramm des AppImage. Text aus diesem Quellcode, ohne E-Mail-Adressen / in the \
                          runtime of the AppImage. Text from this source code, without e-mail addresses";
const IN_RUNTIME_ALPINE: &str = "Im Startprogramm des AppImage, Fassung laut Alpine 3.21. Text aus diesem Quellcode / in \
                                 the runtime of the AppImage, version as in Alpine 3.21. Text from this source code";
const IN_RUNTIME_FUSE: &str = "Im Startprogramm des AppImage, geändert mit patches/libfuse/mount.c.diff aus dessen \
                               Quellcode / in the runtime of the AppImage, changed with patches/libfuse/mount.c.diff \
                               from its source code";

/// The runtime and the libraries linked into it (`LIBS` in its `src/runtime/Makefile`, and the C library).
pub const RUNTIME: [RuntimePart; 7] = [
    RuntimePart {
        name: "type2-runtime",
        version: "20251108",
        licence: "MIT",
        source: "https://github.com/AppImage/type2-runtime/tree/20251108",
        note: IN_RUNTIME,
        texts: &["type2-runtime.txt", "type2-runtime-source.txt"],
    },
    RuntimePart {
        name: "libfuse",
        version: "3.15.0",
        licence: "LGPL-2.1-only",
        source: "https://github.com/libfuse/libfuse/tree/fuse-3.15.0",
        note: IN_RUNTIME_FUSE,
        texts: &["libfuse.txt", "LGPL-2.1.txt"],
    },
    RuntimePart {
        name: "squashfuse",
        version: "0.5.2",
        licence: "BSD-2-Clause",
        source: "https://github.com/vasi/squashfuse/tree/0.5.2",
        note: IN_RUNTIME,
        texts: &["squashfuse.txt"],
    },
    RuntimePart {
        name: "zstd",
        version: "1.5.6",
        licence: "BSD-3-Clause",
        source: "https://github.com/facebook/zstd/tree/v1.5.6",
        note: IN_RUNTIME,
        texts: &["zstd.txt"],
    },
    RuntimePart {
        name: "zlib",
        version: "1.3.1",
        licence: "Zlib",
        source: "https://github.com/madler/zlib/tree/v1.3.1",
        note: IN_RUNTIME,
        texts: &["zlib.txt"],
    },
    RuntimePart {
        name: "mimalloc",
        version: "2.1.7",
        licence: "MIT",
        source: "https://github.com/microsoft/mimalloc/tree/v2.1.7",
        note: IN_RUNTIME_ALPINE,
        texts: &["mimalloc.txt"],
    },
    RuntimePart {
        name: "musl",
        version: "1.2.5",
        licence: "MIT",
        source: "https://musl.libc.org/releases/musl-1.2.5.tar.gz",
        note: IN_RUNTIME_ALPINE,
        texts: &["musl.txt"],
    },
];

/// The longest line of the list; a longer line of a licence text is broken at a blank.
const WIDTH: usize = 100;

/// One library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    pub name: String,
    pub version: String,
    pub licence: String,
    pub source: String,
    /// What else is to be said about it.
    pub note: &'static str,
    /// Its texts, as places in [`Collected::texts`].
    pub texts: Vec<usize>,
}

/// The libraries with their texts, each text once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collected {
    pub libraries: Vec<Library>,
    pub texts: Vec<String>,
    /// What is missing; the list may only be shipped without any.
    pub problems: Vec<String>,
}

impl Collected {
    /// The place of a text; one that differs only in blanks and line ends counts as the same.
    fn text(&mut self, seen: &mut BTreeMap<String, usize>, text: &str) -> usize {
        let key: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        *seen.entry(key).or_insert_with(|| {
            self.texts.push(tidy(text));
            self.texts.len() - 1
        })
    }
}

/// A text with plain line ends, without blanks at the ends of lines, its long lines broken.
fn tidy(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in text.replace("\r\n", "\n").replace(['\u{feff}', '\u{c}'], "").trim_matches('\n').lines() {
        let mut rest = line.trim_end();
        while rest.chars().count() > WIDTH {
            let end = rest.char_indices().nth(WIDTH).map_or(rest.len(), |(at, _)| at);
            let Some(blank) = rest[..end].rfind(' ').filter(|at| !rest[..*at].trim().is_empty()) else { break };
            out.push(rest[..blank].trim_end().to_string());
            rest = rest[blank..].trim_start();
        }
        out.push(rest.to_string());
    }
    out.join("\n").trim_end().to_string()
}

fn run(command: &mut Command) -> Result<String, String> {
    let shown = format!("{command:?}");
    let output = command.output().map_err(|error| format!("{shown}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{shown}: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The packages inside the shipped program files for `target`, as (name, version, licence), from `cargo tree`.
pub fn linked(cargo: &Path, root: &Path, target: &str) -> Result<BTreeSet<(String, String, String)>, String> {
    let mut command = Command::new(cargo);
    command.current_dir(root).args(["tree", "--locked", "--edges", "normal,no-proc-macro", "--prefix", "none"]);
    command.args(["--format", "{p}|{l}", "--target", target]);
    let windows = target.contains("windows");
    for package in SHIPPED.iter().chain(SHIPPED_ON_WINDOWS.iter().filter(|_| windows)) {
        command.args(["--package", package]);
    }
    let mut found = BTreeSet::new();
    for line in run(&mut command)?.lines() {
        let Some((package, licence)) = line.trim_end_matches(" (*)").split_once('|') else { continue };
        let mut words = package.split(' ');
        let (Some(name), Some(version)) = (words.next(), words.next()) else { continue };
        if !name.starts_with("versekit") {
            let version = version.trim_start_matches('v');
            found.insert((name.to_string(), version.to_string(), licence.trim().to_string()));
        }
    }
    if found.is_empty() { Err("cargo tree names no package".to_string()) } else { Ok(found) }
}

/// Whether a file holds a licence text, by its name.
fn is_licence_file(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let starts = ["license", "licence", "copying", "copyright", "notice", "unlicense", "third-party-notices"];
    let other = [".rs", ".json", ".toml", ".sh", ".py", ".html"];
    path.is_file() && starts.iter().any(|s| name.starts_with(s)) && !other.iter().any(|e| name.ends_with(e))
}

fn entries(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> =
        std::fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok).map(|entry| entry.path()).collect();
    found.sort();
    found
}

/// The licence files of a package: beside its manifest, in a folder of licences, and those of the fonts it brings.
fn licence_files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for path in entries(folder) {
        let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if is_licence_file(&path) {
            found.push(path);
        } else if path.is_dir() && name.starts_with("licen") {
            found.extend(entries(&path).into_iter().filter(|p| p.is_file()));
        } else if path.is_dir() && name == "fonts" {
            found.extend(entries(&path).into_iter().filter(|p| p.extension().is_some_and(|e| e == "txt")));
        }
    }
    found
}

/// The text of a licence file. The notices of a repository of several packages end where its own list of libraries
/// begins: those that are linked stand in this list themselves.
fn read_text(path: &Path) -> Option<String> {
    let text = String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned();
    let notices = path.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with("third-party"));
    let text = match text.find("<!-- GENERATED BELOW THIS LINE -->") {
        Some(end) if notices => text[..end].to_string(),
        _ => text,
    };
    (!text.trim().is_empty()).then_some(text)
}

/// The libraries of the program files for `target` with their licence texts. `root` is the root of the repository.
pub fn collect(cargo: &Path, rustc: &Path, root: &Path, target: &str) -> Collected {
    let mut out = Collected::default();
    if let Err(problem) = gather(&mut out, cargo, rustc, root, target) {
        out.problems.push(problem);
    }
    out
}

fn gather(out: &mut Collected, cargo: &Path, rustc: &Path, root: &Path, target: &str) -> Result<(), String> {
    let mut seen = BTreeMap::new();
    let linked = linked(cargo, root, target)?;
    let mut command = Command::new(cargo);
    command.current_dir(root).args(["metadata", "--locked", "--format-version", "1", "--filter-platform", target]);
    let metadata: Value = serde_json::from_str(&run(&mut command)?).map_err(|error| error.to_string())?;
    let word = |package: &Value, key: &str| package[key].as_str().unwrap_or_default().to_string();
    let packages: BTreeMap<(String, String), &Value> = metadata["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|package| ((word(package, "name"), word(package, "version")), package))
        .collect();
    standard_library(out, &mut seen, rustc, target)?;
    for (name, version, licence) in linked {
        let Some(package) = packages.get(&(name.clone(), version.clone())) else {
            out.problems.push(format!("{name} {version}: cargo metadata does not name it"));
            continue;
        };
        let manifest = PathBuf::from(word(package, "manifest_path"));
        let folder = manifest.parent().unwrap_or(root).to_path_buf();
        let mut files = licence_files(&folder);
        if let Some(named) = package["license_file"].as_str() {
            files.push(folder.join(named));
        }
        // A package of a git repository of several packages: the files at the root of that repository.
        if files.is_empty() && word(package, "source").starts_with("git+") {
            files = folder.ancestors().skip(1).take(4).map(licence_files).find(|f| !f.is_empty()).unwrap_or_default();
        }
        // The fonts of a package bring texts of their own; the text of the package itself may still be missing.
        let own = files.iter().any(|file| !file.parent().is_some_and(|p| p.ends_with("fonts")));
        if !own && let Some((_, texts)) = TEXTS_OF_PACKAGES.iter().find(|(start, _)| name.starts_with(start)) {
            files.extend(texts.iter().map(|text| root.join(text)));
        }
        let mut texts: Vec<usize> = Vec::new();
        for text in files.iter().filter_map(|file| read_text(file)) {
            let at = out.text(&mut seen, &text);
            if !texts.contains(&at) {
                texts.push(at);
            }
        }
        if texts.is_empty() {
            out.problems.push(format!("{name} {version} ({licence}): no licence text"));
        }
        if licence.is_empty() {
            out.problems.push(format!("{name} {version}: names no licence"));
        }
        let changed = folder.starts_with(root) || package["source"].is_null();
        let repository = word(package, "repository");
        let source = if repository.is_empty() { format!("https://crates.io/crates/{name}") } else { repository };
        let note = if changed {
            "geänderte Kopie, Änderungen im Quellcode von VerseKit unter vendor / changed copy, changes in the source code of VerseKit under vendor"
        } else {
            ""
        };
        out.libraries.push(Library { name, version, licence, source, note, texts });
    }
    if target.contains("linux") {
        appimage_runtime(out, &mut seen, root);
    }
    Ok(())
}

/// The parts of the runtime of the AppImage ([`RUNTIME`]) with their texts.
pub fn appimage_runtime(out: &mut Collected, seen: &mut BTreeMap<String, usize>, root: &Path) {
    for part in &RUNTIME {
        let mut texts = Vec::new();
        for name in part.texts {
            match read_text(&root.join(RUNTIME_TEXTS).join(name)) {
                Some(text) => texts.push(out.text(seen, &text)),
                None => out.problems.push(format!("{} {}: no text {name}", part.name, part.version)),
            }
        }
        out.libraries.push(Library {
            name: part.name.to_string(),
            version: part.version.to_string(),
            licence: part.licence.to_string(),
            source: part.source.to_string(),
            note: part.note,
            texts,
        });
    }
}

/// The standard library of Rust and the libraries inside it, from the files beside the compiler `rustc`.
fn standard_library(
    out: &mut Collected,
    seen: &mut BTreeMap<String, usize>,
    rustc: &Path,
    target: &str,
) -> Result<(), String> {
    let sysroot = PathBuf::from(run(Command::new(rustc).args(["--print", "sysroot"]))?.trim());
    let version = run(Command::new(rustc).arg("--version"))?;
    let version = version.split(' ').nth(1).unwrap_or_default().to_string();
    let docs = sysroot.join("share").join("doc").join("rust");
    let notices = docs.join("COPYRIGHT-library.html");
    let html = std::fs::read_to_string(&notices).map_err(|error| format!("{}: {error}", notices.display()))?;
    let (own, others) = html.split_once("id=\"out-of-tree-dependencies\"").ok_or("COPYRIGHT-library.html: unknown")?;
    let own = own.split_once("id=\"in-tree-files\">").map_or(own, |(_, after)| after);
    let mut texts = vec![out.text(seen, &without_marks(own))];
    for name in ["MIT", "Apache-2.0", "LLVM-exception", "Unicode-3.0", "BSD-2-Clause"] {
        let file = docs.join("licenses").join(format!("{name}.txt"));
        match read_text(&file) {
            Some(text) => texts.push(out.text(seen, &text)),
            None => out.problems.push(format!("Rust standard library: no text of {name}")),
        }
    }
    let source = "https://github.com/rust-lang/rust".to_string();
    let name = "Rust standard library".to_string();
    let licence = "MIT OR Apache-2.0".to_string();
    out.libraries.push(Library { name, version, licence, source, note: "", texts });

    // The libraries that come compiled with the standard library for the target.
    let compiled: BTreeSet<String> = entries(&sysroot.join("lib").join("rustlib").join(target).join("lib"))
        .iter()
        .filter_map(|path| path.file_name()?.to_str()?.strip_suffix(".rlib")?.strip_prefix("lib")?.rsplit_once('-'))
        .map(|(name, _)| name.to_string())
        .collect();
    if compiled.is_empty() {
        return Err(format!("no standard library for {target}"));
    }
    for part in others.split("<h3>").skip(1) {
        let (head, body) = part.split_once("</h3>").unwrap_or((part, ""));
        let head = head.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
        // The version begins at the first hyphen with a digit after it.
        let Some(cut) = head
            .match_indices('-')
            .map(|(at, _)| at)
            .find(|at| head[at + 1..].starts_with(|c: char| c.is_ascii_digit()))
        else {
            continue;
        };
        let (name, version) = (&head[..cut], &head[cut + 1..]);
        if !compiled.contains(&name.replace('-', "_")) {
            continue;
        }
        let field = |label: &str| {
            let after = body.split_once(&format!("<b>{label}:</b>"))?.1;
            Some(without_marks(after.split_once("</p>")?.0).trim().to_string())
        };
        let mut texts: Vec<usize> = Vec::new();
        for text in body.split("<pre>").skip(1).filter_map(|text| text.split_once("</pre>")) {
            let at = out.text(seen, &unescaped(text.0));
            if !texts.contains(&at) {
                texts.push(at);
            }
        }
        if texts.is_empty() {
            out.problems.push(format!("{name} {version} (Rust standard library): no licence text"));
        }
        out.libraries.push(Library {
            name: name.to_string(),
            version: version.to_string(),
            licence: field("License").unwrap_or_default(),
            source: format!("https://crates.io/crates/{name}"),
            note: "Teil der Rust-Standardbibliothek / part of the Rust standard library",
            texts,
        });
    }
    Ok(())
}

/// The text of a piece of HTML, one line for each line that holds something.
fn without_marks(html: &str) -> String {
    let mut out = String::new();
    let mut mark = false;
    for letter in html.chars() {
        match letter {
            '<' => mark = true,
            '>' if mark => mark = false,
            _ if !mark => out.push(letter),
            _ => {}
        }
    }
    unescaped(&out).lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n")
}

/// A text of HTML with its written-out signs (`&#60;`, `&lt;`) as they are meant.
fn unescaped(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let sign = rest.find(';').filter(|end| *end <= 8).and_then(|end| {
            let name = &rest[1..end];
            let code = match name.strip_prefix('#') {
                Some(hex) if hex.starts_with(['x', 'X']) => u32::from_str_radix(&hex[1..], 16).ok()?,
                Some(number) => number.parse().ok()?,
                None => match name {
                    "amp" => 38,
                    "lt" => 60,
                    "gt" => 62,
                    "quot" => 34,
                    "apos" => 39,
                    "nbsp" => 32,
                    _ => return None,
                },
            };
            Some((char::from_u32(code)?, end + 1))
        });
        match sign {
            Some((letter, len)) => {
                out.push(letter);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The list as the file that is shipped.
pub fn written(collected: &Collected, target: &str) -> String {
    let mut out = String::from(
        "VerseKit: Lizenzen der verwendeten freien Bibliotheken\n\
         VerseKit: licences of the open-source libraries it uses\n\n\
         VerseKit selbst steht unter der GNU General Public License, Version 3 (GPL-3.0-only).\n\
         In den Programmdateien stecken die folgenden freien Bibliotheken. Hinter jeder steht ihre Lizenz und\n\
         die Nummer ihrer Texte weiter unten. Der Quellcode jeder Bibliothek liegt unter der genannten Adresse.\n\n\
         VerseKit itself is under the GNU General Public License, version 3 (GPL-3.0-only).\n\
         The program files contain the following open-source libraries. After each stand its licence and the\n\
         numbers of its texts further down. The source code of each library is at the address given.\n\n",
    );
    let _ = writeln!(out, "Ziel / target: {target}\nBibliotheken / libraries: {}\n", collected.libraries.len());
    for library in &collected.libraries {
        let numbers: Vec<String> = library.texts.iter().map(|at| (at + 1).to_string()).collect();
        let Library { name, version, licence, source, note, .. } = library;
        let _ = writeln!(out, "{name} {version} | {licence} | Text {}", numbers.join(", "));
        let _ = writeln!(out, "    {source}");
        if !note.is_empty() {
            let _ = writeln!(out, "    {note}");
        }
    }
    for (at, text) in collected.texts.iter().enumerate() {
        let users: Vec<&str> =
            collected.libraries.iter().filter(|l| l.texts.contains(&at)).map(|l| l.name.as_str()).collect();
        let rule = "=".repeat(WIDTH);
        let _ = writeln!(out, "\n{rule}\nText {}\n{}\n{rule}\n\n{text}", at + 1, tidy(&users.join(", ")));
    }
    out
}
