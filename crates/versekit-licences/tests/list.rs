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

//! The list of the libraries fits the state of the repository, has no gaps, and names no licence that does not go
//! with GPL-3.0; the setup and the AppImage carry it.

use std::path::{Path, PathBuf};

use versekit_licences::{FILE, LIBRARIES, PROBLEMS, TARGET, TEXT};

#[path = "../src/collect.rs"]
mod collect;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("root of the repository").to_path_buf()
}

fn cargo() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn rustc() -> PathBuf {
    PathBuf::from(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}")).replace("\r\n", "\n")
}

/// The line of a library in the list.
fn line<'a>(name: &str) -> &'a str {
    TEXT.lines().find(|line| line.starts_with(&format!("{name} ")) && line.contains(" | ")).unwrap_or_default()
}

#[test]
fn the_list_in_the_program_fits_the_state_of_the_repository() {
    let fresh = collect::collect(&cargo(), &rustc(), &root(), TARGET);
    assert_eq!(fresh.problems, Vec::<String>::new());
    assert_eq!(fresh.libraries.len(), LIBRARIES);
    assert!(collect::written(&fresh, TARGET) == TEXT, "the list is not that of this state");
    assert!(PROBLEMS.is_empty(), "{PROBLEMS:?}");
}

/// Every library `cargo tree` names stands in the list with its version, its licence and a text that exists.
#[test]
fn every_linked_library_stands_in_the_list_with_a_text() {
    let linked = collect::linked(&cargo(), &root(), TARGET).expect("cargo tree");
    assert!(linked.len() > 200, "{} libraries", linked.len());
    for (name, version, licence) in linked {
        let head = format!("{name} {version} | {licence} | Text ");
        let found = TEXT.lines().find_map(|line| line.strip_prefix(&head));
        let numbers = found.unwrap_or_else(|| panic!("{name} {version} is not in the list"));
        assert!(!numbers.is_empty(), "{name} {version} has no text");
        for number in numbers.split(", ") {
            assert!(TEXT.contains(&format!("\nText {number}\n")), "{name}: text {number} is missing");
        }
    }
}

#[test]
fn the_changed_copy_of_winit_and_the_standard_library_are_named() {
    let winit = line("winit");
    assert!(winit.contains("Apache-2.0"), "{winit}");
    let after = TEXT.split_once(winit).expect("winit").1;
    let note = after.lines().take(3).collect::<Vec<_>>().join(" ");
    assert!(note.contains("geänderte Kopie") && note.contains("changed copy"), "{note}");
    assert!(line("Rust standard library").contains("MIT OR Apache-2.0"));
    assert!(line("hashbrown").contains(" | "), "a library inside the standard library or of the program");
    for (name, holder) in [("egui", "Emil Ernerfeldt"), ("accesskit", "The AccessKit Authors"), ("p4kx-archive", "")] {
        assert!(!line(name).is_empty() && TEXT.contains(holder), "{name}");
    }
}

/// The runtime of the AppImage stands in the list for Linux only, with all its parts and their texts, in the version
/// the AppImage is packed with.
#[test]
fn the_runtime_of_the_appimage_is_listed_for_linux_only() {
    let mut runtime = collect::Collected::default();
    collect::appimage_runtime(&mut runtime, &mut std::collections::BTreeMap::new(), &root());
    assert_eq!(runtime.problems, Vec::<String>::new());
    let names: Vec<&str> = runtime.libraries.iter().map(|library| library.name.as_str()).collect();
    assert_eq!(names, ["type2-runtime", "libfuse", "squashfuse", "zstd", "zlib", "mimalloc", "musl"]);
    let packed = format!("RUNTIME_VERSION='{}'", collect::RUNTIME[0].version);
    assert!(read("packaging/appimage.sh").contains(&packed), "the AppImage is packed with another runtime");
    let list = collect::written(&runtime, "x86_64-unknown-linux-gnu");
    for holder in [
        "Simon Peter",
        "GNU LESSER GENERAL PUBLIC LICENSE",
        "Dave Vasilevsky",
        "Meta Platforms",
        "Jean-loup Gailly",
        "Daan Leijen",
        "Rich Felker",
    ] {
        assert!(list.contains(holder), "{holder}");
    }
    for part in &collect::RUNTIME {
        let head = format!("{} {} | {} | Text ", part.name, part.version, part.licence);
        assert_eq!(TEXT.contains(&head), TARGET.contains("linux"), "{}", part.name);
    }
}

/// The licences `deny.toml` allows: for every library, and for single ones.
fn allowed() -> (Vec<String>, Vec<(String, Vec<String>)>) {
    let text = read("deny.toml");
    let words = |part: &str| part.split('"').skip(1).step_by(2).map(str::to_string).collect::<Vec<_>>();
    let after = |text: &str, start: &str| {
        let list = text.split_once(start).unwrap_or_default().1;
        words(list.split(']').next().unwrap_or_default())
    };
    let single = text.split("[[licenses.exceptions]]").skip(1).map(|part| {
        let name = part.split_once("crate = ").unwrap_or_default().1;
        (words(name).first().cloned().unwrap_or_default(), after(part, "allow = ["))
    });
    (after(&text, "\nallow = ["), single.collect())
}

/// Is a licence expression met by the allowed ones? One side of an `OR` has to be, every part of an `AND`.
fn met(expression: &str, allowed: &dyn Fn(&str) -> bool) -> bool {
    let sides = |sign: &str| -> Vec<String> {
        let mut depth = 0;
        let mut out = vec![String::new()];
        for word in expression.replace('(', "( ").replace(')', " )").replace('/', " OR ").split_whitespace() {
            depth += i32::from(word == "(");
            depth -= i32::from(word == ")");
            if word == sign && depth == 0 {
                out.push(String::new());
            } else if let Some(last) = out.last_mut() {
                last.push_str(word);
                last.push(' ');
            }
        }
        out.iter().map(|side| side.trim().to_string()).collect()
    };
    let (any, all) = (sides("OR"), sides("AND"));
    if any.len() > 1 {
        return any.iter().any(|side| met(side, allowed));
    }
    if all.len() > 1 {
        return all.iter().all(|side| met(side, allowed));
    }
    match expression.trim().strip_prefix('(').and_then(|inner| inner.strip_suffix(')')) {
        Some(inner) => met(inner, allowed),
        None => allowed(expression.trim()),
    }
}

#[test]
fn every_licence_goes_with_gpl_3() {
    let (every, single) = allowed();
    assert!(every.iter().any(|l| l == "MIT") && single.iter().any(|(name, _)| name == "option-ext"), "{every:?}");
    // Section 3 of the LGPL 2.1 allows the GPL, version 2 or later; no package of cargo, so not in deny.toml.
    let fuse = |name: &str, licence: &str| name == "libfuse" && licence == "LGPL-2.1-only";
    let known = |name: &str, licence: &str| {
        fuse(name, licence)
            || every.iter().any(|l| l == licence)
            || single.iter().any(|(whose, own)| whose == name && own.iter().any(|l| l == licence))
    };
    let mut seen = 0;
    let bad: Vec<&str> = TEXT
        .lines()
        .take_while(|line| !line.starts_with("===="))
        .filter(|line| {
            let mut parts = line.split(" | ");
            let (Some(package), Some(licence), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
                return false;
            };
            seen += 1;
            let name = package.rsplit_once(' ').unwrap_or_default().0;
            !met(licence, &|one| known(name, one))
        })
        .collect();
    assert_eq!(seen, LIBRARIES);
    assert!(bad.is_empty(), "not allowed in deny.toml: {bad:#?}");
    for part in &collect::RUNTIME {
        assert!(met(part.licence, &|one| known(part.name, one)), "{}", part.name);
    }
    assert!(met("(MIT OR GPL-2.0-only) AND ISC", &|l| l == "MIT" || l == "ISC"));
    assert!(!met("MIT AND GPL-2.0-only", &|l| l == "MIT"));
}

/// The setup and the AppImage take the list along, and the release makes it before.
#[test]
fn the_setup_and_the_appimage_carry_the_list() {
    assert!(read("packaging/installer.iss").contains(FILE), "installer.iss");
    let script = read("packaging/appimage.sh");
    let pack = script.split_once("\npack() {").expect("pack").1;
    assert!(script.contains(FILE) && pack.contains("    add_licences "), "appimage.sh");
    assert!(script.contains("-p versekit-licences -- "), "appimage.sh makes no list");
    for workflow in ["release.yml", "beta.yml"] {
        let text = read(&format!(".github/workflows/{workflow}"));
        let made = text.find("-p versekit-licences -- ").unwrap_or_else(|| panic!("{workflow} makes no list"));
        assert!(made < text.find("packaging\\installer.iss").unwrap_or_default(), "{workflow}: made before the setup");
    }
}
