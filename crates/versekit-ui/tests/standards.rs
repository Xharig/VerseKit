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

//! Fixed standards every page keeps, checked in the source so no page has
//! to be checked by hand. Every scan is a function, and each counter check
//! sends a made-up offence through that same function.

use std::fs;
use std::path::{Path, PathBuf};

fn sources() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .expect("src")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            // Only the program, not its test module (single test helpers stay in).
            let text = fs::read_to_string(&p).expect("Quelltext");
            let program = text.split("#[cfg(test)]\nmod tests").next().unwrap_or_default().to_string();
            (name, program)
        })
        .collect()
}

/// Line number of a byte position.
fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// The arguments of the call whose `(` stands at `open`, split at the
/// commas of its own level.
fn arguments(text: &str, open: usize) -> Vec<&str> {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut start = open + 1;
    let mut parts = Vec::new();
    for (i, c) in text[open..].char_indices().map(|(i, c)| (open + i, c)) {
        match c {
            '"' if text.as_bytes().get(i.wrapping_sub(1)) != Some(&b'\\') => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    parts.push(text[start..i].trim());
                    return parts;
                }
            }
            ',' if depth == 1 => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts
}

/// The text of a string literal argument, without its quotes.
fn literal(argument: &str) -> Option<&str> {
    argument.strip_prefix('"')?.strip_suffix('"')
}

/// The scroll areas allowed a bare upper bound: the sidebar and the page
/// itself (no scrolling page around them) and a fixed-size sample in the
/// element catalog.
const OWN_SCROLLING: [&str; 3] = ["\"navigation\"", "(\"seite\"", "\"liste\""];

/// Every scroll area of `text` with an upper bound but without the same
/// value as lower bound. A scroll area is read from `ScrollArea::` up to
/// its `.show`, so a list built over several statements counts as one;
/// the next scroll area ends it at the latest.
fn bare_lists(file: &str, text: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let mut from = 0;
    while let Some(found) = text[from..].find("ScrollArea::") {
        let start = from + found;
        let rest = &text[start + 1..];
        let next = rest.find("ScrollArea::").map_or(text.len(), |n| start + 1 + n);
        let end = rest.find(".show").map_or(next, |n| (start + 1 + n).min(next));
        let built = &text[start..end];
        from = start + 1;
        if OWN_SCROLLING.iter().any(|id| built.contains(&format!(".id_salt({id}"))) {
            continue;
        }
        let mut at = 0;
        while let Some(max) = built[at..].find(".max_height(") {
            let open = at + max + ".max_height".len();
            let argument = arguments(built, open).first().copied().unwrap_or_default();
            at = open;
            if !built.contains(&format!(".min_scrolled_height({argument})")) {
                findings
                    .push(format!("{file}:{}: max_height({argument}) ohne min_scrolled_height", line_of(text, start)));
            }
        }
    }
    findings
}

/// A list inside a scrolling page sets its height as upper and lower
/// bound: egui otherwise shrinks it to what is left on screen, down to 64
/// points (see `layout::list_room`).
#[test]
fn every_bounded_list_also_has_its_lower_bound() {
    let findings: Vec<String> = sources().iter().flat_map(|(file, text)| bare_lists(file, text)).collect();
    assert!(findings.is_empty(), "Liste ohne Untergrenze:\n{}", findings.join("\n"));
}

#[test]
fn the_list_scan_finds_bare_lists() {
    let one_go = "let a = egui::ScrollArea::vertical().id_salt(\"x\").max_height(room).show(ui, |ui| {});";
    let two_steps = "let mut area = ScrollArea::vertical().id_salt(\"x\");\n\
                     area = area.max_height(room);\n\
                     area.show(ui, |ui| {});";
    let formatted = "ScrollArea::vertical().id_salt(format!(\"x-{n}\")).max_height(room).show(ui, |ui| {});";
    let both_ways = "ScrollArea::both().max_height(h).show(ui, |ui| {});";
    for (name, text) in [("einzeilig", one_go), ("G1", two_steps), ("G2", formatted), ("both", both_ways)] {
        assert_eq!(bare_lists("x.rs", text).len(), 1, "{name} nicht gefunden");
    }
    let kept = "let mut area = ScrollArea::vertical().max_height(room);\n\
                area = area.min_scrolled_height(room);\n\
                area.show(ui, |ui| {});";
    let own = "ScrollArea::vertical().id_salt(\"navigation\").max_height(h).show(ui, |ui| {});";
    assert!(bare_lists("x.rs", kept).is_empty(), "Untergrenze in zwei Schritten übersehen");
    assert!(bare_lists("x.rs", own).is_empty(), "Navigation darf");
}

/// The language keys that say „Auswahl zurücksetzen“ in either language.
fn reset_keys() -> Vec<String> {
    let lang = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("versekit-core").join("lang");
    let texts = |name: &str| fs::read_to_string(lang.join(name)).expect("Sprachdatei");
    let (de, en) = (texts("de.json"), texts("en.json"));
    let value_of = |json: &str, key: &str| {
        let at = json.find(&format!("\"{key}\": \""))? + key.len() + 5;
        json[at..].split('"').next().map(str::to_owned)
    };
    let words = [value_of(&de, "ff_zuruecksetzen"), value_of(&en, "ff_zuruecksetzen")];
    let mut keys = Vec::new();
    for json in [&de, &en] {
        for line in json.lines() {
            let Some((key, value)) = line.trim().split_once("\": \"") else { continue };
            let value = value.trim_end_matches(',').trim_end_matches('"');
            if words.iter().flatten().any(|w| w == value) {
                let key = key.trim_start_matches('"').to_string();
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
    }
    keys
}

/// Every place outside the page head that offers „Auswahl zurücksetzen“:
/// any key with that text, anywhere but the head of `sample.rs` (the block
/// that asks whether the page is narrowed).
fn reset_outside_head(sources: &[(String, String)], keys: &[String]) -> Vec<String> {
    let mut findings = Vec::new();
    for (file, text) in sources {
        for key in keys {
            let mut from = 0;
            while let Some(found) = text[from..].find(&format!("\"{key}\"")) {
                let at = from + found;
                from = at + 1;
                let before = &text[at.saturating_sub(600)..at];
                let in_head = file == "sample.rs" && before.contains("if narrowed {");
                if !in_head {
                    findings.push(format!("{file}:{}: {key}", line_of(text, at)));
                }
            }
        }
    }
    findings
}

/// „Auswahl zurücksetzen“ stands in one place only: at the top right of the
/// page head (`sample.rs`), never inside a page.
#[test]
fn resetting_the_selection_lives_only_in_the_page_head() {
    let keys = reset_keys();
    assert!(keys.contains(&"ff_zuruecksetzen".to_string()), "Schlüssel fehlt: {keys:?}");
    let sources = sources();
    let findings = reset_outside_head(&sources, &keys);
    assert!(findings.is_empty(), "„Auswahl zurücksetzen“ außerhalb der Kopfzeile:\n{}", findings.join("\n"));
    let in_head: usize =
        sources.iter().filter(|(f, _)| f == "sample.rs").map(|(_, t)| t.matches("\"ff_zuruecksetzen\"").count()).sum();
    assert_eq!(in_head, 1, "nicht genau einmal in der Kopfzeile");
}

#[test]
fn the_reset_scan_finds_a_second_place() {
    let keys = vec!["ff_zuruecksetzen".to_string(), "xx_auswahl_weg".to_string()];
    let head = "if narrowed {\n    let word = t(\"ff_zuruecksetzen\");\n}";
    let ok = vec![("sample.rs".to_string(), head.to_string())];
    assert!(reset_outside_head(&ok, &keys).is_empty(), "Kopfzeile selbst gemeldet");
    let in_page = vec![("stock_page.rs".to_string(), "ui.button(t(\"ff_zuruecksetzen\"));".to_string())];
    let other_key = vec![("stock_page.rs".to_string(), "ui.button(t(\"xx_auswahl_weg\"));".to_string())];
    let handed_in = vec![(
        "sample.rs".to_string(),
        "let reset = t(\"ff_zuruecksetzen\");\nstock_page::show(ui, &reset);".to_string(),
    )];
    for (name, sources) in [("Seite", in_page), ("G5 anderer Schlüssel", other_key), ("G5 hineingereicht", handed_in)]
    {
        assert_eq!(reset_outside_head(&sources, &keys).len(), 1, "{name} nicht gefunden");
    }
}

/// Every icon name written into the source: `.icon("…")`, `icon: "…"`,
/// `icons::themed("…")`, `icons::image("…")` and the third argument of
/// `named_icon(…)` / `icon_button(…)`, each with its line.
fn named_icons(file: &str, text: &str) -> Vec<(String, String)> {
    let mut names = Vec::new();
    for call in [".icon(\"", "icon: \"", "icons::themed(\"", "icons::image(\""] {
        let mut from = 0;
        while let Some(found) = text[from..].find(call) {
            let start = from + found + call.len();
            from = start;
            let name = text[start..].split('"').next().unwrap_or_default();
            names.push((format!("{file}:{}", line_of(text, start)), name.to_string()));
        }
    }
    for call in ["named_icon(", "icon_button("] {
        let mut from = 0;
        while let Some(found) = text[from..].find(call) {
            let open = from + found + call.len() - 1;
            from = open + 1;
            // The definition itself names no icon.
            if text[..open].ends_with(&format!("fn {}", &call[..call.len() - 1])) {
                continue;
            }
            if let Some(name) = arguments(text, open).get(2).and_then(|a| literal(a)) {
                names.push((format!("{file}:{}", line_of(text, open)), name.to_string()));
            }
        }
    }
    names
}

fn missing_icons(file: &str, text: &str, known: &[String]) -> Vec<String> {
    named_icons(file, text)
        .into_iter()
        .filter(|(_, name)| !known.iter().any(|k| k == name))
        .map(|(at, name)| format!("{at}: {name}"))
        .collect()
}

fn icon_set() -> Vec<String> {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("tools");
    ["symbol-vorlagen", "symbol-eigene"]
        .iter()
        .flat_map(|set| fs::read_dir(tools.join(set)).expect("Symbolsatz"))
        .filter_map(Result::ok)
        .filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect()
}

/// Every icon a page asks for by name is in the Lucide set of the repo
/// (`tools/symbol-vorlagen/`); a missing one is drawn as nothing.
#[test]
fn every_named_icon_exists() {
    let known = icon_set();
    assert!(!known.is_empty(), "Symbolsatz leer");
    let sources = sources();
    let seen: usize = sources.iter().map(|(f, t)| named_icons(f, t).len()).sum();
    // Far fewer means the scan itself broke.
    assert!(seen >= 40, "Scan findet kaum Symbole: {seen}");
    let findings: Vec<String> = sources.iter().flat_map(|(f, t)| missing_icons(f, t, &known)).collect();
    assert!(findings.is_empty(), "Symbol fehlt im Satz:\n{}", findings.join("\n"));
}

#[test]
fn the_icon_scan_finds_a_wrong_name() {
    let known = vec!["download".to_string(), "pencil".to_string()];
    let offences = [
        ("Knopf", "Button::new(&w, kind, s).icon(\"downlaod\")"),
        ("G3 Feld", "PageAction { icon: \"downlaod\", text: &w, on: false }"),
        ("G4 Hilfsfunktion", "named_icon(ui, scheme, \"pencl\", &t(\"s_x\"))"),
        ("icon_button", "widgets::icon_button(ui, scheme, \"pencl\", \"Ändern\")"),
    ];
    for (name, text) in offences {
        assert_eq!(missing_icons("x.rs", text, &known).len(), 1, "{name} nicht gefunden");
    }
    let fine = "named_icon(ui, scheme, \"pencil\", &t(\"s_x\")); named_icon(ui, scheme, icon, &t(\"s_y\"));";
    assert!(missing_icons("x.rs", fine, &known).is_empty(), "Bedeutung als Symbol gelesen");
    let definition = "fn named_icon(ui: &mut Ui, scheme: &Scheme, icon: &str, meaning: &str) {}";
    assert!(named_icons("x.rs", definition).is_empty(), "Definition als Aufruf gelesen");
}

/// Every `.rs` file of the workspace, tests and examples included.
fn workspace_sources() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push((path.display().to_string(), fs::read_to_string(&path).expect("Quelltext")));
            }
        }
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut out = Vec::new();
    walk(&crates, &mut out);
    out.sort();
    out
}

/// The names of the game channels.
const CHANNEL_NAMES: [&str; 5] = ["\"LIVE\"", "\"HOTFIX\"", "\"PTU\"", "\"EPTU\"", "\"TECH-PREVIEW\""];

/// The places that may write the channels out, each with its reason.
const OWN_CHANNEL_LISTS: [(&str, &str); 4] = [
    // The two channels the player build does not know, whose leftovers it takes back once.
    ("versekit-core/src/game_texts/retired.rs", "RETIRED, die Kanäle, die dieser Bau nicht kennt"),
    // The one list.
    ("versekit-core/src/paths.rs", "CHANNELS, TEST_CHANNELS und FOLLOWS_LIVE"),
    // Folder names to ids, the longer names first so that EPTU is not read as PTU.
    ("versekit-gamedata/src/lib.rs", "Zuordnung Ordnername zu Kennung"),
    // The rows of the menu filter, checked against the one list by a test of their own.
    ("versekit-ui/src/sample.rs", "Zeilen der Tabelle PAGE_SETTINGS"),
];

/// Lists of channels defined outside the one list: a `const` or `static` whose value names two channels or more.
fn own_channel_lists(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for keyword in ["const ", "static "] {
        for (at, _) in text.match_indices(keyword) {
            // The value after `=` up to its `;` (the type before it may hold one: `[&str; 3]`).
            let rest = &text[at..];
            let Some(equals) = rest.find('=') else { continue };
            let value = &rest[equals..];
            let value = &value[..value.find(';').unwrap_or(value.len())];
            if CHANNEL_NAMES.iter().filter(|name| value.contains(*name)).count() >= 2 {
                found.push(format!("{file}:{}", line_of(text, at)));
            }
        }
    }
    found
}

/// Every page and part takes the channels from `paths::CHANNELS`: no second list that could miss a channel.
#[test]
fn the_channels_come_from_one_list() {
    let mut found = Vec::new();
    for (file, text) in workspace_sources() {
        let unix = file.replace('\\', "/");
        let is_test = unix.contains("/tests/") || unix.ends_with("tests.rs") || unix.ends_with("/tests.rs");
        if is_test || OWN_CHANNEL_LISTS.iter().any(|(own, _)| unix.ends_with(own)) {
            continue;
        }
        found.extend(own_channel_lists(&unix, &text));
    }
    assert!(found.is_empty(), "Eigene Kanalliste statt paths::CHANNELS:\n{}", found.join("\n"));
}

#[test]
fn the_channel_scan_finds_a_second_list() {
    let second = "pub const CHANNEL_ROWS: [&str; 3] = [\"LIVE\", \"PTU\", \"TECH-PREVIEW\"];";
    assert_eq!(own_channel_lists("x.rs", second).len(), 1);
    let one = "const CHANNEL_ROWS: [&str; 5] = versekit_core::paths::CHANNELS;\nconst NAME: &str = \"LIVE\";";
    assert!(own_channel_lists("x.rs", one).is_empty(), "the one list or a single name is no list");
}

/// The name of the function that switches the language for the whole program, put together here so
/// this file does not contain it as a call.
fn global_switch() -> String {
    format!("{}language(", "set_")
}

/// The files of `sources` that a `#[cfg(test)] mod name;` line of another file pulls in.
fn declared_test_files(sources: &[(String, String)]) -> Vec<String> {
    let mut found = Vec::new();
    for (file, text) in sources {
        let unix = file.replace('\\', "/");
        let (folder, name) = unix.rsplit_once('/').unwrap_or((".", &unix));
        let stem = name.trim_end_matches(".rs");
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let line = line.trim();
            let Some(declared) = line.strip_prefix("mod ").or_else(|| line.strip_prefix("pub mod ")) else {
                continue;
            };
            let Some(module) = declared.strip_suffix(';') else { continue };
            if at > 0 && lines[at - 1].trim() == "#[cfg(test)]" {
                found.push(format!("{folder}/{module}.rs"));
                found.push(format!("{folder}/{stem}/{module}.rs"));
                found.push(format!("{folder}/{module}/mod.rs"));
            }
        }
    }
    found
}

/// The lines of `text` that belong to a `#[cfg(test)]` item: from the attribute to the closing brace at its indent.
fn test_lines(text: &str) -> Vec<bool> {
    let lines: Vec<&str> = text.lines().collect();
    let mut inside = vec![false; lines.len()];
    let mut at = 0;
    while at < lines.len() {
        if lines[at].trim() != "#[cfg(test)]" {
            at += 1;
            continue;
        }
        let indent = lines[at].len() - lines[at].trim_start().len();
        let mut end = at + 1;
        if !lines.get(end).is_some_and(|l| l.trim_end().ends_with(';')) {
            let closes = |l: &str| l.trim() == "}" && l.len() - l.trim_start().len() == indent;
            while end < lines.len() && !closes(lines[end]) {
                end += 1;
            }
        }
        inside[at..=end.min(lines.len() - 1)].fill(true);
        at = end + 1;
    }
    inside
}

/// Calls of the program-wide language switch in test code: `file:line` of each. Tests that run side by side
/// would switch each other's language; they use `set_thread_language` for their own thread.
fn global_switch_in_tests(file: &str, text: &str, whole_file: bool) -> Vec<String> {
    let needle = global_switch();
    let inside = test_lines(text);
    let mut found = Vec::new();
    for (at, line) in text.lines().enumerate() {
        if !(whole_file || inside[at]) || line.trim_start().starts_with("//") {
            continue;
        }
        for (position, _) in line.match_indices(&needle) {
            let before = line[..position].chars().next_back();
            let is_name = before.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if !is_name && !line[..position].trim_end().ends_with("fn") {
                found.push(format!("{file}:{}", at + 1));
            }
        }
    }
    found
}

/// No test switches the language of the whole program: it would change the texts of every test running at
/// the same time.
#[test]
fn tests_switch_the_language_of_their_thread_only() {
    let sources = workspace_sources();
    let declared = declared_test_files(&sources);
    let mut found = Vec::new();
    for (file, text) in &sources {
        let unix = file.replace('\\', "/");
        let whole_file = unix.contains("/tests/")
            || unix.ends_with("/tests.rs")
            || declared.iter().any(|d| unix.ends_with(d.as_str()));
        found.extend(global_switch_in_tests(&unix, text, whole_file));
    }
    assert!(
        found.is_empty(),
        "Test schaltet die Sprache für alle Threads um, statt set_thread_language:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_language_scan_finds_a_global_switch_in_a_test() {
    let call = format!("language::{}Choice::De);", global_switch());
    let program = format!("fn show() {{\n    {call}\n}}\n");
    assert!(global_switch_in_tests("x.rs", &program, false).is_empty(), "the program may switch the language");
    let test = format!("fn show() {{}}\n\n#[cfg(test)]\nmod tests {{\n    fn one() {{\n        {call}\n    }}\n}}\n");
    assert_eq!(global_switch_in_tests("x.rs", &test, false), ["x.rs:6"]);
    assert_eq!(global_switch_in_tests("tests.rs", &program, true), ["tests.rs:2"], "a file of tests only");
    let own = format!("fn {}Choice) {{}}\n// {call}\nlanguage::set_thread_language(Choice::En);\n", global_switch());
    assert!(global_switch_in_tests("x.rs", &own, true).is_empty(), "definition, comment and thread switch are fine");
}

/// Files whose tests make folders in the temporary folder without the tag of the run, each with its reason.
const OWN_TEMP_NAMES: [(&str, &str); 5] = [
    // The checks of this file name the call they look for.
    ("versekit-ui/tests/standards.rs", "names the call in its scan"),
    // The report folder is meant to stay: the findings are read after the run.
    ("versekit-ui/tests/layout_guard.rs", "report folder read after the run"),
    // One lock file shared by every process that runs graphics checks side by side.
    ("versekit-ui/src/renderer/lost.rs", "lock file shared by processes"),
    // The one place that makes the names and the sweep.
    ("versekit-core/src/testdir.rs", "makes the names and sweeps them"),
    // The crate does not know versekit-core, so it has no run tag to carry.
    ("versekit-orgserver/", "no dependency on versekit-core"),
];

/// Throwaway folders of tests that the sweep at the end of the run cannot find: `file:line` of each
/// `temp_dir().join(…)` in test code whose statement names neither `run_tag` nor `testdir::`. The sweep takes the
/// folders `versekit-…` that carry the tag of the run, passed or failed.
fn unswept_folders(file: &str, text: &str, whole_file: bool) -> Vec<String> {
    if OWN_TEMP_NAMES.iter().any(|(part, _)| file.contains(part)) {
        return Vec::new();
    }
    let inside = test_lines(text);
    let mut found = Vec::new();
    let mut offset = 0;
    for (at, line) in text.split_inclusive('\n').enumerate() {
        let start = offset;
        offset += line.len();
        if !(whole_file || inside[at]) || line.trim_start().starts_with("//") {
            continue;
        }
        for (position, _) in line.match_indices("temp_dir()") {
            let from = start + position;
            if !text[from + "temp_dir()".len()..].trim_start().starts_with(".join(") {
                continue;
            }
            let statement = &text[from..text.len().min(from + 600)];
            let statement = statement.split(';').next().unwrap_or(statement);
            if !statement.contains("run_tag") && !statement.contains("testdir::") {
                found.push(format!("{file}:{}", at + 1));
            }
        }
    }
    found
}

/// Every folder a test makes in the temporary folder carries the tag of the run (`testdir::run_tag`, or comes from
/// `testdir::fresh` / `testdir::Dir`), so that it goes when the process ends and the temporary folder does not fill
/// up with the leftovers of every run.
#[test]
fn throwaway_folders_of_tests_carry_the_tag_of_the_run() {
    let sources = workspace_sources();
    let declared = declared_test_files(&sources);
    let mut found = Vec::new();
    for (file, text) in &sources {
        let unix = file.replace('\\', "/");
        let whole_file = unix.contains("/tests/")
            || unix.ends_with("/tests.rs")
            || declared.iter().any(|d| unix.ends_with(d.as_str()));
        found.extend(unswept_folders(&unix, text, whole_file));
    }
    assert!(
        found.is_empty(),
        "Wegwerf-Ordner ohne run_tag (wird am Ende des Laufs nicht aufgeräumt):\n{}",
        found.join("\n")
    );
}

#[test]
fn the_folder_scan_finds_a_folder_without_the_tag() {
    let bad = "#[cfg(test)]\nmod t {\n    fn one() {\n        let d = std::env::temp_dir().join(format!(\"versekit-x-{}\", std::process::id()));\n    }\n}\n";
    assert_eq!(unswept_folders("x.rs", bad, false), ["x.rs:4"]);
    let good = bad.replace("std::process::id()", "testdir::run_tag()");
    assert!(unswept_folders("x.rs", &good, false).is_empty());
    let two_lines =
        "fn one() {\n    let d = std::env::temp_dir()\n        .join(format!(\"versekit-x-{}\", run_tag()));\n}\n";
    assert!(unswept_folders("tests.rs", two_lines, true).is_empty(), "the statement may span lines");
    assert!(unswept_folders("x.rs", bad.split("#[cfg(test)]").next().unwrap(), false).is_empty());
    assert!(
        unswept_folders("x.rs", "fn p() { std::env::temp_dir(); }\n", false).is_empty(),
        "program code is left alone"
    );
}

/// The first line of every file's licence header keeps its dash.
const HEADER: &str = "// VerseKit — companion for Star Citizen.";

/// The files of `sources` that do not begin with the licence head (GPL-3.0-only, the whole text).
fn without_licence_head(sources: &[(String, String)]) -> Vec<String> {
    const SPDX: &str = "// SPDX-License-Identifier: GPL-3.0-only";
    sources
        .iter()
        .filter(|(_, text)| {
            let head: Vec<&str> = text.lines().take(16).collect();
            head.first().copied() != Some(HEADER)
                || !head.contains(&SPDX)
                || !head.iter().any(|l| l.contains("GNU General Public License"))
        })
        .map(|(file, _)| file.clone())
        .collect()
}

/// Every source file of the workspace, test files included, begins with the licence head.
#[test]
fn every_source_file_begins_with_the_licence_head() {
    let sources = workspace_sources();
    assert!(sources.len() > 100, "only {} files found", sources.len());
    let missing = without_licence_head(&sources);
    assert!(missing.is_empty(), "Quelltext ohne Lizenzkopf:\n{}", missing.join("\n"));
}

#[test]
fn the_licence_scan_finds_a_file_without_the_head() {
    let head = "// VerseKit — companion for Star Citizen.\n// Copyright (C) 2026 Xharig\n//\n// SPDX-License-Identifier: GPL-3.0-only\n//\n// This program is free software: you can redistribute it and/or modify\n// it under the terms of the GNU General Public License as published by\n";
    let files = vec![
        ("ok.rs".to_string(), format!("{head}use x;")),
        ("none.rs".to_string(), "use super::*;\n".to_string()),
        ("other.rs".to_string(), head.replace("GPL-3.0-only", "MIT")),
        ("doc.rs".to_string(), format!("//! The tests.\n{head}")),
    ];
    assert_eq!(without_licence_head(&files), ["none.rs", "other.rs", "doc.rs"]);
}

/// Where a `//` comment starts in `line`, outside string literals.
fn comment_start(line: &str) -> Option<usize> {
    let mut quoted = false;
    let bytes = line.as_bytes();
    for i in 0..bytes.len() {
        match bytes[i] {
            b'"' if i == 0 || bytes[i - 1] != b'\\' => quoted = !quoted,
            b'/' if !quoted && bytes.get(i + 1) == Some(&b'/') => return Some(i),
            _ => {}
        }
    }
    None
}

/// SHA-256 (hex) of the lower-case first names of the author that no comment may carry. Only the hash stands in
/// the code, so the name itself is nowhere in the repository.
const AUTHOR_HASHES: [&str; 1] = ["4007d46292298e83da10d0763d95d5139fe0c157148d0587aa912170414ccba6"];

/// SHA-256 (hex) of the made-up name the self-test uses.
const SAMPLE_HASH: &str = "4ce83d18f18d2a5bcf1c8b8b7f553f176cefa71944c67f7e0c17eaf233faddc1";

/// The SHA-256 of a word in lower case, as lower-case hex.
fn word_hash(word: &str) -> String {
    let digest = versekit_core::basetool::jose::sha256(word.to_lowercase().as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether a word of `text` (a run of letters and digits) is one whose hash is in `hashes`. A longer word that
/// only begins with the name (a company that is named after it, say) is another word.
fn names_a_person(text: &str, hashes: &[&str]) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .any(|word| hashes.contains(&word_hash(word).as_str()))
}

/// Comment lines with a long dash or a person's name whose hash is in `hashes`.
fn comment_findings(file: &str, text: &str, hashes: &[&str]) -> Vec<String> {
    let mut findings = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim() == HEADER {
            continue;
        }
        let Some(at) = comment_start(line) else { continue };
        let comment = &line[at..];
        if comment.contains('—') || names_a_person(comment, hashes) {
            findings.push(format!("{file}:{}: {}", n + 1, comment.trim()));
        }
    }
    findings
}

/// Comments say in plain words what the code does: no long dashes, no
/// names of people.
#[test]
fn comments_read_plain() {
    let findings: Vec<String> =
        workspace_sources().iter().flat_map(|(f, t)| comment_findings(f, t, &AUTHOR_HASHES)).collect();
    assert!(findings.is_empty(), "Kommentar mit „—“ oder Namen:\n{}", findings.join("\n"));
}

/// The scan is tried on a made-up name whose hash is known, so no real name stands in the test data.
#[test]
fn the_comment_scan_finds_dash_and_name() {
    const NAME: &str = "Mustername";
    assert_eq!(word_hash(NAME), SAMPLE_HASH, "the hash of the made-up name");
    let hashes = [SAMPLE_HASH];
    let offences = [
        ("Strich", "let a = 1; // takes the first — or none".to_string()),
        ("Name", format!("/// Shown at the top ({NAME}, 2026-10-21).")),
        ("Name mit s", format!("// {NAME}'s rule, not a setting.")),
        ("Kleinschreibung", format!("// by {}", NAME.to_lowercase())),
    ];
    for (name, text) in &offences {
        assert_eq!(comment_findings("x.rs", text, &hashes).len(), 1, "{name} nicht gefunden");
    }
    let fine = [
        format!("let path = \"{NAME}s Space Industries\"; // the game folder"),
        format!("let name = \"{NAME}\"; // a text, not a comment"),
        "let s = \"a — b\"; // a text, not a comment".to_string(),
        HEADER.to_string(),
    ]
    .join("\n");
    for hashes in [&hashes[..], &AUTHOR_HASHES[..]] {
        let found = comment_findings("x.rs", &fine, hashes);
        assert!(found.is_empty(), "Fehlalarm: {found:?}");
    }
    assert!(!AUTHOR_HASHES.is_empty(), "the list of hashes to keep out is not empty");
}

/// Texts whose wording is set by others and stays as it is, dash included:
/// the notice on fan content, as the fan kit asks for it.
const SET_WORDING: [&str; 1] = ["s_dk_fankit"];

/// The texts of the language file that `sources` use, with the dash.
fn texts_with_dash(json: &str, sources: &[(String, String)]) -> Vec<String> {
    let mut findings = Vec::new();
    for line in json.lines() {
        let Some((key, value)) = line.trim().split_once("\": \"") else { continue };
        let key = key.trim_start_matches('"');
        if SET_WORDING.contains(&key) {
            continue;
        }
        if value.contains('—') && sources.iter().any(|(_, t)| t.contains(&format!("\"{key}\""))) {
            findings.push(format!("{key}: {}", value.trim_end_matches(',').trim_end_matches('"')));
        }
    }
    findings
}

/// The texts v5 shows are short and plain: no long dash, in either language.
#[test]
fn shown_texts_have_no_long_dash() {
    let lang = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("versekit-core").join("lang");
    let sources = workspace_sources();
    let mut findings = Vec::new();
    for name in ["de.json", "en.json"] {
        let json = fs::read_to_string(lang.join(name)).expect("Sprachdatei");
        findings.extend(texts_with_dash(&json, &sources).into_iter().map(|f| format!("{name} {f}")));
    }
    assert!(findings.is_empty(), "Text mit „—“:\n{}", findings.join("\n"));
}

#[test]
fn the_text_scan_finds_a_dash() {
    let json = "{\n  \"s_x\": \"Gelöscht — sofort\",\n  \"s_frei\": \"Alt — unbenutzt\"\n}";
    let sources = vec![("a.rs".to_string(), "t(\"s_x\")".to_string())];
    assert_eq!(texts_with_dash(json, &sources), vec!["s_x: Gelöscht — sofort".to_string()]);
}

/// The version from whose changelog section on no semicolon stands.
const FIRST_VERSION_WITHOUT_SEMICOLON: (u32, u32, u32) = (5, 15, 0);

/// `text` without its HTML entities (`&amp;`, `&#10;`), whose end is no semicolon a reader sees.
fn without_entities(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let name = rest[1..].find(|c: char| !c.is_ascii_alphanumeric() && c != '#').unwrap_or(rest.len() - 1);
        if name > 0 && rest[1 + name..].starts_with(';') {
            rest = &rest[name + 2..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

fn shows_semicolon(text: &str) -> bool {
    without_entities(text).contains(';')
}

/// The values of a language file with a semicolon, on every level, as `key: value`.
fn language_semicolons(json: &str) -> Vec<String> {
    fn walk(value: &serde_json::Value, key: &str, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(text) if shows_semicolon(text) => out.push(format!("{key}: {text}")),
            serde_json::Value::Array(list) => list.iter().for_each(|v| walk(v, key, out)),
            serde_json::Value::Object(map) => map.iter().for_each(|(k, v)| walk(v, k, out)),
            _ => {}
        }
    }
    let mut findings = Vec::new();
    walk(&serde_json::from_str(json).expect("Sprachdatei"), "", &mut findings);
    findings
}

/// The end of the tag that opens at the start of `text`, past quoted `>`.
fn tag_end(text: &str) -> usize {
    let mut quote = None;
    for (i, c) in text.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '>' => return i + 1,
            None => {}
        }
    }
    text.len()
}

/// The shown attributes of a tag with a semicolon.
fn attribute_semicolons(tag: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let mut rest = tag;
    while let Some(at) = rest.find("=\"") {
        let name = rest[..at].rsplit(char::is_whitespace).next().unwrap_or_default();
        let value = &rest[at + 2..];
        let end = value.find('"').unwrap_or(value.len());
        let shown = name.starts_with("data-de")
            || name.starts_with("data-en")
            || ["alt", "title", "aria-label", "placeholder"].contains(&name)
            // the settings of a viewport are no text
            || (name == "content" && !value[..end].contains("width="));
        if shown && shows_semicolon(&value[..end]) {
            findings.push(format!("{name}: {}", &value[..end]));
        }
        rest = &value[end..];
    }
    findings
}

/// What a reader of an HTML page sees with a semicolon: text and shown
/// attributes, without scripts, styles, code and comments.
fn page_semicolons(html: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let open = rest.find('<').unwrap_or(rest.len());
        if shows_semicolon(&rest[..open]) {
            findings.push(format!("Text: {}", rest[..open].trim()));
        }
        rest = &rest[open..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.find("-->").map_or("", |at| &comment[at + 3..]);
            continue;
        }
        let end = tag_end(rest);
        let tag = &rest[..end];
        findings.extend(attribute_semicolons(tag));
        rest = &rest[end..];
        for hidden in ["script", "style", "code", "pre"] {
            let opens = tag.strip_prefix('<').and_then(|t| t.strip_prefix(hidden));
            if opens.is_some_and(|t| t.starts_with(['>', ' ', '\n', '\r'])) {
                let close = format!("</{hidden}");
                rest = rest.find(&close).map_or("", |at| &rest[at..]);
                break;
            }
        }
    }
    findings
}

/// The texts in quotes of a script with a semicolon; comments are no texts.
fn script_semicolons(code: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let mut chars = code.chars().peekable();
    // The last sign outside texts and blanks tells a regular expression from a division.
    let mut before = '\0';
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => while chars.next().is_some_and(|c| c != '\n') {},
            '/' if chars.peek() == Some(&'*') => {
                let mut last = '\0';
                chars.next();
                while chars.next().is_some_and(|c| {
                    !(last == '*' && c == '/') && {
                        last = c;
                        true
                    }
                }) {}
            }
            '/' if "(=,:[!&|?{;\0".contains(before) => {
                let mut in_class = false;
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => _ = chars.next(),
                        '[' => in_class = true,
                        ']' => in_class = false,
                        '/' if !in_class => break,
                        '\n' => break,
                        _ => {}
                    }
                }
                before = '/';
            }
            '"' | '\'' | '`' => {
                let mut text = String::new();
                while let Some(next) = chars.next() {
                    match next {
                        '\\' => text.extend(chars.next()),
                        _ if next == c => break,
                        _ => text.push(next),
                    }
                }
                // markup in a text: only what it shows counts
                let shown = if text.contains('<') { page_semicolons(&text) } else { Vec::new() };
                if !shown.is_empty() || (!text.contains('<') && shows_semicolon(&text)) {
                    findings.push(text);
                }
                before = '"';
            }
            _ if c.is_whitespace() => {}
            _ => before = c,
        }
    }
    findings
}

/// The lines of a Markdown text with a semicolon a reader sees: code, link
/// targets, addresses and HTML tags do not count.
fn markdown_semicolons(text: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut seen = String::new();
        for (i, part) in line.split('`').enumerate() {
            if i % 2 == 0 {
                seen.push_str(part);
            }
        }
        while let Some(at) = seen.find("](").or_else(|| seen.find("http")) {
            let cut = seen[at..].find([')', ' ']).map_or(seen.len(), |end| at + end + 1);
            seen.replace_range(at..cut, " ");
        }
        while let Some(at) = seen.find('<') {
            let end = at + tag_end(&seen[at..]);
            seen.replace_range(at..end, " ");
        }
        if shows_semicolon(&seen) {
            findings.push(line.to_string());
        }
    }
    findings
}

/// The sections of a changelog that are not released or are of a version
/// without semicolons.
fn checked_changelog(text: &str) -> String {
    text.split("\n## ")
        .skip(1)
        .filter(|section| {
            let title = section.lines().next().unwrap_or_default();
            let Some(version) = title.strip_prefix('v') else { return true };
            let mut numbers = version.split(|c: char| !c.is_ascii_digit()).map(|n| n.parse().unwrap_or(0));
            let mut next = || numbers.next().unwrap_or(0);
            (next(), next(), next()) >= FIRST_VERSION_WITHOUT_SEMICOLON
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read_shown(path: &str) -> String {
    fs::read_to_string(repository().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn language_files_have_no_semicolon() {
    let mut findings = Vec::new();
    for name in ["de.json", "en.json"] {
        let json = read_shown(&format!("crates/versekit-core/lang/{name}"));
        findings.extend(language_semicolons(&json).into_iter().map(|f| format!("{name} {f}")));
    }
    assert!(findings.is_empty(), "{} Texte mit Semikolon:\n{}", findings.len(), findings.join("\n"));
}

/// The pages of the website, German and English, and the scripts that write
/// texts into them.
#[test]
fn website_has_no_semicolon() {
    let pages = [
        "",
        "aenderungen/",
        "deine-daten/",
        "fragen/",
        "herunterladen/",
        "rundgang/",
        "streamdeck/",
        "streamdeck/demo/",
        "touchportal/",
    ];
    let mut findings = Vec::new();
    for page in pages {
        for language in ["", "en/"] {
            let path = format!("{language}{page}index.html");
            if repository().join(&path).exists() {
                findings.extend(page_semicolons(&read_shown(&path)).into_iter().map(|f| format!("{path} {f}")));
            } else {
                assert!(language == "en/", "{path} fehlt");
            }
        }
    }
    for path in
        ["assets/seite.js", "assets/teilen.js", "assets/besuch.js", "assets/deck/demo.js", "assets/deck/daten.js"]
    {
        findings.extend(script_semicolons(&read_shown(path)).into_iter().map(|f| format!("{path} {f}")));
    }
    assert!(findings.is_empty(), "{} Texte mit Semikolon:\n{}", findings.len(), findings.join("\n"));
}

#[test]
fn documents_have_no_semicolon() {
    let mut findings = Vec::new();
    let mut check = |path: &str, text: &str| {
        findings.extend(markdown_semicolons(text).into_iter().map(|f| format!("{path}: {f}")));
    };
    for stem in ["README", "PRIVACY", "SECURITY", "MANUAL"] {
        for path in [format!("{stem}.md"), format!("{stem}.en.md")] {
            check(&path, &read_shown(&path));
        }
    }
    for path in ["streamdeck-plugin/zip/LIESMICH.md", "streamdeck-plugin/zip/README.md"] {
        check(path, &read_shown(path));
    }
    for path in ["CHANGELOG.md", "CHANGELOG.en.md"] {
        check(path, &checked_changelog(&read_shown(path)));
    }
    assert!(findings.is_empty(), "{} Zeilen mit Semikolon:\n{}", findings.len(), findings.join("\n"));
}

#[test]
fn the_semicolon_scans_find_what_a_reader_sees() {
    let json = r#"{"texte": {"s_a": "one; two", "s_b": "A &amp; B"}, "feldnamen": {"x": {"y": ["c; d"]}}}"#;
    // keys come back in their sorted order
    assert_eq!(language_semicolons(json), ["y: c; d", "s_a: one; two"]);

    let page = "<!-- a; b --><meta name=\"viewport\" content=\"width=device-width; x\"><style>p{a:b;}</style>\
        <p data-de=\"eins; zwei\" data-en=\"one, two\" style=\"a:b;\">A &amp; B</p><code>x;</code><p>drei; vier</p>";
    assert_eq!(page_semicolons(page), ["data-de: eins; zwei", "Text: drei; vier"]);

    let script = "var a = 1; // no; text\n/* no; text */\nvar r = /[\";]/g;\nvar b = \"yes; text\", c = '<i style=\"a:b;\">ok</i>';";
    assert_eq!(script_semicolons(script), ["yes; text"]);

    let text = "see `a; b` and [x](y;z) at https://a.b/c;d\n```\nlet x;\n```\none; two\nA &amp; B";
    assert_eq!(markdown_semicolons(text), ["one; two"]);

    let changelog = "# Log\n\n## Unreleased\n\na; 1\n\n## v5.15.0 - x\n\nb; 2\n\n## v5.14.0 - y\n\nc; 3\n";
    assert_eq!(markdown_semicolons(&checked_changelog(changelog)), ["a; 1", "b; 2"]);
}

/// The words a value goes by when it is the name of something a page of its own can open.
const NAME_WORDS: [&str; 9] =
    ["name", "ship", "good", "shop", "terminal", "material", "contract", "station", "blueprint"];

/// The names drawn without a link that stay so, as `file\targuments of the call`; each group gives its reason.
const NAMES_WITHOUT_LINK: &str = "tests/names_without_link.txt";

/// `text` without what stands in quotes.
fn without_strings(text: &str) -> String {
    let (mut out, mut quoted, mut escaped) = (String::new(), false, false);
    for c in text.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if !quoted => out.push(c),
            _ => {}
        }
    }
    out
}

/// Whether `code` reads a value called by one of [`NAME_WORDS`]: the whole word, and not the call of a method.
fn reads_a_name(code: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    NAME_WORDS.iter().any(|word| {
        code.match_indices(word).any(|(at, _)| {
            let before = code[..at].chars().next_back();
            let after = code[at + word.len()..].chars().next();
            !before.is_some_and(part) && !after.is_some_and(|c| part(c) || c == '(' || c == ':')
        })
    })
}

/// The words a list of names goes by.
const NAME_LIST_WORDS: [&str; 9] =
    ["names", "ships", "goods", "shops", "terminals", "materials", "contracts", "stations", "blueprints"];

/// Whether `code` glues names into one text: it joins something and reads a name or a list of names.
fn joins_names(code: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    let list = NAME_LIST_WORDS.iter().any(|word| {
        code.match_indices(word).any(|(at, _)| {
            !code[..at].chars().next_back().is_some_and(part) && !code[at + word.len()..].starts_with(part)
        })
    });
    code.contains(".join(") && (list || reads_a_name(code))
}

/// Each `let <value> = …;` of `code`, with its place and whether it glues names into one text.
fn let_values(code: &str) -> Vec<(usize, &str, bool)> {
    code.match_indices("let ")
        .filter_map(|(at, _)| {
            let statement = &code[at + 4..];
            let statement = &statement[..statement.find(';').unwrap_or(statement.len())];
            let (value, made) = statement.split_once('=')?;
            let value = value.trim().trim_start_matches("mut ").split(':').next()?.trim();
            let plain = !value.is_empty() && value.chars().all(|c| c.is_alphanumeric() || c == '_');
            plain.then(|| (at, value, !made.contains('{') && joins_names(&without_strings(made))))
        })
        .collect()
}

/// Whether `code` reads `value` as a whole word.
fn reads_value(code: &str, value: &str) -> bool {
    code.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == value)
}

/// The labels of `text` that draw a name without a link, as `file\targuments`. A name goes through
/// `links::name_link` or `links::name_link_text`; names joined into one text count too, as none of them can
/// be a link there.
fn names_without_link(file: &str, text: &str) -> Vec<String> {
    let code: String =
        text.lines().map(|line| comment_start(line).map_or(line, |at| &line[..at])).collect::<Vec<_>>().join("\n");
    let mut found = Vec::new();
    let values = let_values(&code);
    for call in [".label(", "Label::new("] {
        for (at, _) in code.match_indices(call) {
            let drawn = arguments(&code, at + call.len() - 1).join(", ");
            let bare = without_strings(&drawn);
            // Of the values of one name the last one before the label is the one it draws.
            let glued = |(_, value, _): &&(usize, &str, bool)| {
                let last = values.iter().rev().find(|(place, other, _)| *place < at && other == value);
                last.is_some_and(|(_, _, glued)| *glued) && reads_value(&bare, value)
            };
            let names = reads_a_name(&bare) || joins_names(&bare) || values.iter().any(|v| glued(&v));
            if names && !drawn.contains("name_link") {
                found.push(format!("{file}\t{}", drawn.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

/// A name in the interface leads to its page: a label that draws one either goes through
/// `links::name_link` or stands in [`NAMES_WITHOUT_LINK`] with the reason. An entry the code no longer
/// has must go.
#[test]
fn a_name_in_the_interface_is_a_link() {
    let now: Vec<String> =
        ui_program_sources().iter().flat_map(|(file, text)| names_without_link(file, text)).collect();
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join(NAMES_WITHOUT_LINK);
    let known = same_in_both_entries(&fs::read_to_string(&list).expect("Liste"));
    let new: Vec<&str> = now.iter().filter(|e| !known.contains(e)).map(String::as_str).collect();
    let gone: Vec<&str> = known.iter().filter(|e| !now.contains(e)).map(String::as_str).collect();
    assert!(
        new.is_empty(),
        "Name ohne Link (links::name_link nehmen oder in {NAMES_WITHOUT_LINK} begründen):\n{}",
        new.join("\n")
    );
    assert!(gone.is_empty(), "Nicht mehr im Code, aus {NAMES_WITHOUT_LINK} streichen:\n{}", gone.join("\n"));
}

#[test]
fn the_name_scan_finds_a_name_without_link() {
    for bare in [
        "row.label(&offer.shop);",
        "row.label(RichText::new(&ship.name).strong());",
        "ui.add(egui::Label::new(\n    RichText::new(name),\n));",
        "head.label(widgets::bold(head, ship.ship.clone(), body));",
        "row.label(sub(scheme, names.join(\", \")));",
        "row.label(ships.iter().cloned().collect::<Vec<_>>().join(\" · \"));",
        "let list = blueprints.join(\", \");\nrow.label(sub(scheme, list));",
        "let line: String = rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(\", \");\nui.label(line);",
    ] {
        assert_eq!(names_without_link("x.rs", bare).len(), 1, "nicht gefunden: {bare}");
    }
    for fine in [
        "links::name_link(row, Kind::Shop, &offer.shop);",
        "row.label(t(\"s_wik_name\"));",
        "row.label(sub(scheme, entry.name()));",
        "row.label(shown); // the name",
        "row.label(systems.join(\", \"));",
        "let line = names.join(\", \");\nsave(line);\nlet line = step();\nrow.label(line);",
        "let list = parts.join(\" · \");\nrow.label(list);",
        "row.label(versekit_core::ship::count(n));",
    ] {
        assert!(names_without_link("x.rs", fine).is_empty(), "Fehlalarm: {fine}");
    }
}

/// Every program file of this crate (test modules and test-only files cut off),
/// with its path below `src`.
fn ui_program_sources() -> Vec<(String, String)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let name = path.strip_prefix(base).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                let text = fs::read_to_string(&path).expect("Quelltext");
                let test_only = [
                    "sample/real_data.rs",
                    "sample/blueprint_numbers.rs",
                    "sample/english.rs",
                    "sample/trade_pages.rs",
                    "sample/ship_plan.rs",
                    "sample/update_ui.rs",
                    "sample/control_column.rs",
                    "sample/streamer_mode.rs",
                    "sample/silent_buttons.rs",
                    "sample/card_width.rs",
                    "sample/name_links.rs",
                    "bank_page/tests.rs",
                    "contract_finder_page/tests.rs",
                    "flugbuch_page/tests.rs",
                    "finance_page/tests.rs",
                    "wikelo_page/tests.rs",
                    "mining_page/one_source_tests.rs",
                ];
                if test_only.contains(&name.as_str()) {
                    continue;
                }
                let program = match text.find("mod tests {") {
                    Some(at) => text[..at].rsplit_once("#[cfg(test)]").map_or(&text[..at], |(head, _)| head),
                    None => &text,
                };
                out.push((name, program.to_string()));
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    walk(&src, &src, &mut out);
    out.sort();
    out
}

/// The string literals of a line of code, comments left out.
fn line_literals(line: &str) -> Vec<String> {
    let code = comment_start(line).map_or(line, |at| &line[..at]);
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    let mut escaped = false;
    for c in code.chars() {
        match current.as_mut() {
            Some(text) if escaped => {
                text.push(c);
                escaped = false;
            }
            Some(_) if c == '\\' => escaped = true,
            Some(_) if c == '"' => found.push(current.take().unwrap_or_default()),
            Some(text) => text.push(c),
            None if c == '"' => current = Some(String::new()),
            None => {}
        }
    }
    found
}

/// Whether a literal reads like a text for people: a German letter, or words
/// starting with a capital (format strings, keys and paths do not).
fn reads_as_text(literal: &str) -> bool {
    let german = literal.chars().any(|c| "äöüÄÖÜß".contains(c));
    let words = literal.contains(' ') && literal.chars().next().is_some_and(char::is_uppercase);
    german || words
}

/// Calls that show one of their arguments to people, with the places that
/// argument can have (counted from 0). The text of an icon button or a switch
/// row stands in the call, so it has to come from the language file too.
const SHOWING_CALLS: [(&str, &[usize]); 25] = [
    (".label", &[0]),
    ("Button::new", &[0]),
    ("RichText::new", &[0]),
    (".on_hover_text", &[0]),
    ("collapsing", &[0]),
    ("heading", &[2]),
    ("switch_row", &[2]),
    ("setting_group", &[2]),
    ("loading", &[2]),
    ("external_link", &[2]),
    ("load_failed", &[2, 3]),
    ("sort_head", &[2]),
    ("clearable_field", &[2]),
    ("empty_state", &[3]),
    ("icon_button", &[3]),
    ("radio", &[3]),
    ("saved_hint", &[3]),
    ("checked_field", &[3]),
    ("status_box", &[4, 5]),
    ("notice", &[4]),
    ("text_area", &[1]),
    ("name_combo", &[1]),
    ("text_field", &[1]),
    ("then_some", &[0]),
    ("Some", &[0]),
];

/// Whether `head` ends with the call `name` as a whole word.
fn ends_with_call(head: &str, name: &str) -> bool {
    head.strip_suffix(name)
        .is_some_and(|rest| name.starts_with('.') || !rest.ends_with(|c: char| c.is_alphanumeric() || c == '_'))
}

/// A literal that looks like a word or a sentence to read (not a key, a path or an identifier).
fn looks_shown(literal: &str) -> bool {
    literal.chars().count() >= 3
        && literal.chars().next().is_some_and(char::is_uppercase)
        && !literal.contains(['_', '/'])
        && !literal.contains("::")
}

/// The literals of a line that stand where a call shows its text to people.
fn call_literals(line: &str) -> Vec<String> {
    let code = comment_start(line).map_or(line, |at| &line[..at]);
    let chars: Vec<(usize, char)> = code.char_indices().collect();
    // The open brackets of calls: where the bracket stands, how many commas came after it.
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (at, c) = chars[i];
        match c {
            '(' => open.push((at, 0)),
            ')' => {
                open.pop();
            }
            ',' => {
                if let Some(top) = open.last_mut() {
                    top.1 += 1;
                }
            }
            '"' => {
                let mut literal = String::new();
                i += 1;
                while i < chars.len() && chars[i].1 != '"' {
                    if chars[i].1 == '\\' {
                        i += 1;
                    }
                    if let Some(&(_, c)) = chars.get(i) {
                        literal.push(c);
                    }
                    i += 1;
                }
                if let Some(&(bracket, commas)) = open.last() {
                    let head = &code[..bracket];
                    let shown = SHOWING_CALLS
                        .iter()
                        .any(|(name, places)| ends_with_call(head, name) && places.contains(&commas));
                    if shown && looks_shown(&literal) {
                        found.push(literal);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    found
}

/// Texts for people written into the code instead of the language file, as `file\ttext`:
/// the literals that read like a text, and those that stand where a call shows a text.
fn fixed_texts(file: &str, text: &str) -> Vec<String> {
    let lines = text.lines().filter(|line| !line.trim_start().starts_with("//"));
    let mut found = std::collections::BTreeSet::new();
    for line in lines {
        found.extend(line_literals(line).into_iter().filter(|literal| reads_as_text(literal)));
        found.extend(call_literals(line));
    }
    found.into_iter().map(|literal| format!("{file}\t{literal}")).collect()
}

/// The file of the texts that read the same in both languages, and the reason for each group.
const SAME_IN_BOTH: &str = "tests/same_in_both_languages.txt";

/// The entries of [`SAME_IN_BOTH`]: every line that is not a comment or empty.
fn same_in_both_entries(text: &str) -> Vec<String> {
    text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(str::to_string).collect()
}

/// What is wrong with the file of [`SAME_IN_BOTH`]: a group without a reason on its first line,
/// an entry twice, an entry with spaces around it.
fn same_in_both_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for block in text.split("\n\n") {
        let first = block.lines().next().unwrap_or_default();
        if !first.starts_with('#') && !block.trim().is_empty() {
            problems.push(format!("group without a reason: {first}"));
        }
    }
    let entries = same_in_both_entries(text);
    for (n, entry) in entries.iter().enumerate() {
        if entry.trim() != entry {
            problems.push(format!("spaces around the entry: {entry:?}"));
        }
        if entries[..n].contains(entry) {
            problems.push(format!("entry twice: {entry}"));
        }
    }
    problems
}

fn same_in_both() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAME_IN_BOTH)).expect("Ausnahmeliste")
}

/// The fixed texts still waiting to move into the language file; the list may only shrink.
const FIXED_TEXTS: &str = "tests/fixed_texts.txt";

/// Whether a `file\ttext` entry of the scan is a text that reads the same in both languages.
fn reads_the_same(entry: &str, same: &[String]) -> bool {
    entry.split_once('\t').is_some_and(|(_, text)| same.iter().any(|s| s == text))
}

/// New texts for people come from the language file (`lang/de.json`, `en.json`),
/// never written into the code. The texts that are still in the code stand in
/// `tests/fixed_texts.txt` and leave it when they move; nothing joins it. A text
/// that reads the same in both languages (a name from the game, a path) stands in
/// `tests/same_in_both_languages.txt` with its reason instead.
#[test]
fn shown_texts_come_from_the_language_file() {
    let same = same_in_both_entries(&same_in_both());
    let mut now: Vec<String> = ui_program_sources()
        .iter()
        .flat_map(|(f, t)| fixed_texts(f, t))
        .filter(|entry| !reads_the_same(entry, &same))
        .collect();
    now.sort();
    now.dedup();
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXED_TEXTS);
    if std::env::var_os("VERSEKIT_FIXED_TEXTS_WRITE").is_some() {
        fs::write(&list, now.join("\n") + "\n").expect("Liste schreiben");
        return;
    }
    let known: Vec<String> = fs::read_to_string(&list).expect("Liste").lines().map(str::to_string).collect();
    let new: Vec<&String> = now.iter().filter(|t| !known.contains(t)).collect();
    let gone: Vec<&String> = known.iter().filter(|t| !now.contains(t)).collect();
    assert!(
        new.is_empty(),
        "Neuer fester Text im Code, gehört in lang/de.json und en.json:\n{}",
        new.iter().map(|t| t.as_str()).collect::<Vec<_>>().join("\n")
    );
    assert!(
        gone.is_empty(),
        "Text ist umgezogen, bitte aus {FIXED_TEXTS} streichen:\n{}",
        gone.iter().map(|t| t.as_str()).collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn the_fixed_text_scan_finds_a_written_text() {
    let offences = [
        ("Umlaut", "ui.label(\"Größe ändern\");"),
        ("Satz", "notice(\"Kommt mit dem Bau dieser Seite.\");"),
        ("Knopf", "Button::new(\"Jetzt aktualisieren\", kind, scheme)"),
    ];
    for (name, text) in offences {
        assert_eq!(fixed_texts("x.rs", text).len(), 1, "{name} nicht gefunden");
    }
    let fine = [
        "ui.label(t(\"hf_uebersicht\"));",
        "format!(\"{} %\", volume)",
        "let id = \"navigation\";",
        "// Ein Kommentar mit Größe",
        "let path = \"crates/versekit-core/lang\";",
    ]
    .join("\n");
    assert!(fixed_texts("x.rs", &fine).is_empty(), "Fehlalarm: {:?}", fixed_texts("x.rs", &fine));
}

/// A word without umlaut or space still counts where a call shows it.
#[test]
fn the_fixed_text_scan_finds_a_word_in_a_showing_call() {
    let offences = [
        ("Etikett", "ui.label(\"Schalter\");"),
        ("Knopf", "ui.add(widgets::Button::new(\"Abbrechen\", kind, scheme))"),
        ("Hinweis", "response.on_hover_text(\"Verbergen\");"),
        ("dritte Stelle", "widgets::switch_row(ui, scheme, \"Gespeichert\", &mut on);"),
        ("vierte Stelle", "widgets::icon_button(ui, scheme, \"x\", \"Loesen\");"),
        ("nach einem Aufruf", "foo(a, (b, c)); ui.label(\"Zeigen\");"),
    ];
    for (name, text) in offences {
        assert_eq!(fixed_texts("x.rs", text).len(), 1, "{name} nicht gefunden");
    }
    let fine = [
        "ui.label(t(\"s_x_y\"));",
        "widgets::icon_button(ui, scheme, \"Aaa\", &t(\"s_x\"));",
        "ui.label(\"x\");",
        "let name = lookup(\"Titanium\");",
        "format!(\"{}\", ui.label(\"ab\"))",
        "ui.label(\"s_mu_dialog\");",
        "ui.label(\"crates/foo\");",
    ]
    .join("\n");
    assert!(fixed_texts("x.rs", &fine).is_empty(), "Fehlalarm: {:?}", fixed_texts("x.rs", &fine));
}

/// Every exception has a reason, and no entry stands twice.
#[test]
fn the_texts_that_read_the_same_have_a_reason() {
    let text = same_in_both();
    assert_eq!(same_in_both_problems(&text), Vec::<String>::new());
    assert!(same_in_both_entries(&text).len() > 20, "the file is read wrongly");
}

#[test]
fn the_exception_check_finds_its_defects() {
    let fine = "# header\n\n# reason\nOne\nTwo\n";
    assert!(same_in_both_problems(fine).is_empty());
    let offences = [
        ("ohne Grund", "# header\n\nOne\nTwo\n"),
        ("doppelt", "# header\n\n# reason\nOne\nOne\n"),
        ("Leerzeichen", "# header\n\n# reason\nOne \n"),
    ];
    for (name, text) in offences {
        assert_eq!(same_in_both_problems(text).len(), 1, "{name} nicht gefunden");
    }
}

/// Whether a text of both language files carries `entry`: the own name of a language stands only there.
fn in_both_language_files(entry: &str) -> bool {
    let lang = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("versekit-core").join("lang");
    ["de.json", "en.json"].iter().all(|name| {
        let json = fs::read_to_string(lang.join(name)).expect("Sprachdatei");
        json.lines().any(|line| line.split_once("\": \"").is_some_and(|(_, value)| value.contains(entry)))
    })
}

/// An exception that neither the code nor the language files have any more must go, or the file fills with leftovers.
#[test]
fn every_exception_still_stands_in_the_code() {
    // The interface and the core (the phrases of the game log stand there).
    let core: Vec<(String, String)> = workspace_sources()
        .into_iter()
        .filter(|(path, _)| path.replace('\\', "/").contains("versekit-core/src"))
        .collect();
    assert!(core.len() > 5, "the sources of the core were not found");
    let all: Vec<String> =
        ui_program_sources().iter().chain(core.iter()).flat_map(|(_, t)| t.lines().flat_map(line_literals)).collect();
    let stale: Vec<String> = same_in_both_entries(&same_in_both())
        .into_iter()
        .filter(|e| !all.contains(e) && !in_both_language_files(e))
        .collect();
    assert!(stale.is_empty(), "Ausnahme steht nicht mehr im Code, bitte streichen:\n{}", stale.join("\n"));
}

/// Only the texts with a set wording are let through, and only those.
#[test]
fn the_dash_stays_only_in_texts_with_a_set_wording() {
    let json = "{\n  \"s_dk_fankit\": \"Fankit — specifically\",\n  \"s_dk_anders\": \"Anders — nein\"\n}";
    let sources = vec![("a.rs".to_string(), "t(\"s_dk_fankit\") t(\"s_dk_anders\")".to_string())];
    assert_eq!(texts_with_dash(json, &sources), vec!["s_dk_anders: Anders — nein".to_string()]);
}

/// Words of the call that make a field a search line: the state it edits or the text it asks with.
const SEARCH_WORDS: [&str; 4] = ["search", "such", "filter", "signature"];

/// Every search line of `text` drawn as a plain field: a `clearable_field` over a search text, or a
/// `SuggestField` named after a search without `.searching()`.
fn plain_searches(file: &str, text: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let mut from = 0;
    while let Some(found) = text[from..].find("clearable_field(") {
        let at = from + found;
        from = at + 1;
        if text[..at].ends_with("fn ") {
            continue;
        }
        // The call and the three lines before it: the text it asks with often stands in a variable.
        let first_line = text[..at].rfind('\n').map_or(0, |n| n + 1);
        let lines_before = text[..first_line].lines().rev().take(3).collect::<Vec<_>>().join("\n");
        let call = arguments(text, at + "clearable_field".len()).join(",");
        let context = format!("{lines_before}\n{call}").to_lowercase();
        if SEARCH_WORDS.iter().any(|word| context.contains(word)) {
            findings.push(format!("{file}:{}: clearable_field({call})", line_of(text, at)));
        }
    }
    from = 0;
    while let Some(found) = text[from..].find("SuggestField::new(") {
        let at = from + found;
        from = at + 1;
        let open = at + "SuggestField::new".len();
        let name = arguments(text, open).first().and_then(|a| literal(a)).unwrap_or_default().to_lowercase();
        let built = &text[at..text[at..].find(".show(").map_or(text.len(), |n| at + n)];
        if SEARCH_WORDS.iter().any(|word| name.contains(word)) && !built.contains(".searching()") {
            findings.push(format!("{file}:{}: SuggestField {name} without searching()", line_of(text, at)));
        }
    }
    findings
}

/// Every search line is drawn with `widgets::search_field` (or a `SuggestField` that is `.searching()`), so
/// the green border, the magnifier and the lighter ground stand in one place.
#[test]
fn every_search_line_is_drawn_with_the_search_field() {
    let sources = ui_program_sources();
    let findings: Vec<String> = sources.iter().flat_map(|(f, t)| plain_searches(f, t)).collect();
    assert!(findings.is_empty(), "Suchzeile als einfaches Feld:\n{}", findings.join("\n"));
    let uses: usize = sources.iter().map(|(_, t)| t.matches("search_field(").count()).sum();
    assert!(uses >= 10, "only {uses} search lines found");
}

#[test]
fn the_search_line_scan_finds_a_plain_search() {
    let plain = "widgets::clearable_field(ui, &mut state.search, &t(\"s_x\"), scheme, width);";
    let by_name = "widgets::clearable_field(ui, &mut state.text, &t(\"s_pl_suche\"), scheme, width);";
    let suggest = "widgets::SuggestField::new(\"bergung-suche\", &hint, scheme, &more).width(w).show(ui, t, e);";
    for (name, text) in [("Zustand", plain), ("Text", by_name), ("Vorschlag", suggest)] {
        assert_eq!(plain_searches("x.rs", text).len(), 1, "{name} nicht gefunden");
    }
    let in_a_variable =
        "let hint = t(\"s_ek_vorlage_suche\");\nwidgets::clearable_field(inner, typed, &hint, scheme, width);";
    assert_eq!(plain_searches("x.rs", in_a_variable).len(), 1, "Text in einer Variablen nicht gefunden");
    for fine in [
        "widgets::search_field(ui, &mut state.search, &t(\"s_x\"), scheme, width);",
        "widgets::clearable_field(ui, &mut state.set_name, &t(\"s_pl_satzname\"), scheme, width);",
        "pub fn clearable_field(ui: &mut Ui, text: &mut String, hint: &str, scheme: &Scheme, width: f32) {",
        "widgets::SuggestField::new(\"bergung-suche\", &hint, scheme, &more).searching().show(ui, t, e);",
        "widgets::SuggestField::new(\"hangar-eintragen\", &hint, scheme, &more).show(ui, t, e);",
    ] {
        assert!(plain_searches("x.rs", fine).is_empty(), "Fehlalarm: {fine}: {:?}", plain_searches("x.rs", fine));
    }
}

/// Files that may name a size of text as a number: the sizes themselves (`lib.rs`) and the picture of the game's
/// own screen in the sample, which copies what the game shows.
const OWN_TEXT_SIZES: [&str; 2] = ["lib.rs", "sample/preview.rs"];

/// Every size of text written as a number: `FontId::proportional(13.0)`, `fonts::bold(10.0)`,
/// `RichText::new(…).size(22.0)` and the like, each with its line.
fn literal_text_sizes(file: &str, text: &str) -> Vec<String> {
    let calls = ["FontId::proportional(", "FontId::monospace(", "FontId::new(", "fonts::bold(", ".size("];
    let mut found = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let code = comment_start(line).map_or(line, |at| &line[..at]);
        for call in calls {
            let mut rest = code;
            while let Some(at) = rest.find(call) {
                let after = &rest[at + call.len()..];
                let number = after.trim_start().starts_with(|c: char| c.is_ascii_digit());
                // `.size(` is a size of text only on rich text, not on a spinner or a picture.
                let text_size = call != ".size(" || code.contains("RichText");
                if number && text_size {
                    found.push(format!("{file}:{}: {}", n + 1, line.trim()));
                }
                rest = after;
            }
        }
    }
    found
}

/// Every text takes its size from the few sizes of the interface (`versekit_ui::text_styles`), never a number of
/// its own: a page of its own sizes is what makes the sizes drift apart.
#[test]
fn text_sizes_come_from_the_styles_of_the_interface() {
    let findings: Vec<String> = ui_program_sources()
        .iter()
        .filter(|(f, _)| !OWN_TEXT_SIZES.contains(&f.as_str()))
        .flat_map(|(f, t)| literal_text_sizes(f, t))
        .collect();
    assert!(findings.is_empty(), "Schriftgröße als Zahl:\n{}", findings.join("\n"));
}

#[test]
fn the_text_size_scan_finds_a_number() {
    for size in [
        "let font = egui::FontId::proportional(11.0);",
        "cell.label(RichText::new(count.to_string()).size(22.0).color(c));",
        "let galley = layout(text, crate::fonts::bold(10.0), c);",
    ] {
        assert_eq!(literal_text_sizes("x.rs", size).len(), 1, "nicht gefunden: {size}");
    }
    for fine in [
        "let font = egui::TextStyle::Small.resolve(ui.style());",
        "let spinner = egui::Spinner::new().size(14.0).color(c);",
        "let big = fonts::bold(egui::TextStyle::Heading.resolve(ui.style()).size);",
        "// FontId::proportional(11.0) in a comment",
    ] {
        assert!(literal_text_sizes("x.rs", fine).is_empty(), "Fehlalarm: {fine}");
    }
}

/// What a file that sends something somewhere names: a network client, a socket, an address, the connection to the
/// Basetool or to an org, the usage counters, the error report.
const SENDING_WORDS: [&str; 13] = [
    "reqwest",
    "ureq",
    "TcpStream",
    "UdpSocket",
    "std::net",
    "http://",
    "https://",
    "basetool",
    "org_connect",
    "usage::",
    "crate::report",
    "core::report",
    "orgserver",
];

/// The lines of program code (comments cut off, the test module cut off) that name something that sends.
fn sending_lines(file: &str, text: &str) -> Vec<String> {
    let program = text.split("#[cfg(test)]\nmod tests").next().unwrap_or_default();
    let mut found = Vec::new();
    for (n, line) in program.lines().enumerate() {
        let code = comment_start(line).map_or(line, |at| &line[..at]);
        if SENDING_WORDS.iter().any(|word| code.contains(word)) {
            found.push(format!("{file}:{}: {}", n + 1, line.trim()));
        }
    }
    found
}

/// The flight log stays on the computer: the files that read it, write it, show it and export it name nothing that
/// sends (the export is a file or the clipboard, handed on by the player).
#[test]
fn the_flight_log_sends_nothing() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = [
        "../versekit-core/src/flugbuch.rs",
        "../versekit-core/src/flugbuch/legs.rs",
        "../versekit-core/src/flugbuch_export.rs",
        "src/flugbuch_page.rs",
    ];
    let mut findings = Vec::new();
    for file in files {
        let text = fs::read_to_string(base.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        findings.extend(sending_lines(file, &text));
    }
    assert!(findings.is_empty(), "Das Flugbuch nennt etwas, das sendet:\n{}", findings.join("\n"));
}

#[test]
fn the_sending_scan_finds_a_network_call() {
    for sending in [
        "let client = reqwest::blocking::Client::new();",
        "let stream = std::net::TcpStream::connect(address);",
        "let url = \"https://example.org/upload\";",
        "use versekit_core::usage::count_page;",
    ] {
        assert_eq!(sending_lines("x.rs", sending).len(), 1, "nicht gefunden: {sending}");
    }
    for fine in ["// reqwest only in a comment", "let path = paths.app_file(FILE);", "ui.ctx().copy_text(text);"] {
        assert!(sending_lines("x.rs", fine).is_empty(), "Fehlalarm: {fine}");
    }
}

/// The calls that walk the process list of the system, at once or through the game state.
const ASKS_THE_PROCESS_LIST: [&str; 17] = [
    "game_process",
    "game_process_seen",
    "game_process_of",
    "run_state",
    "not_quiet",
    "check_quiet",
    "just_ended",
    "running_reason",
    "may_read",
    "may_read_installed",
    "may_read_archive",
    "wait_reason",
    "app_run",
    "app_installed",
    "running_processes",
    "processes_of",
    "touchportal::installed",
];

/// Where the window may ask: in a thread of its own, at a click that writes or deletes (there the answer has to be
/// fresh), after a change that failed, or once before the first frame. Nothing that draws a frame.
const MAY_ASK: [(&str, &str, &str); 18] = [
    ("game_look.rs", "game_process_of", "game_process"),
    ("axes_page.rs", "read_look", "check_quiet"),
    ("joysticks_page.rs", "read_look", "check_quiet"),
    ("joysticks_carry.rs", "failed", "check_quiet"),
    ("grafik_page.rs", "store", "run_state"),
    ("grafik_page.rs", "store_side", "run_state"),
    ("grafik_page.rs", "store_side", "just_ended"),
    ("shader_page.rs", "blocked", "run_state"),
    ("shader_page.rs", "blocked", "just_ended"),
    ("setup_wizard.rs", "open_short_if_needed", "run_state"),
    ("streamdeck_page.rs", "game_not_quiet", "not_quiet"),
    ("streamdeck_page.rs", "ask_profiles", "app_run"),
    ("streamdeck_page.rs", "consent_part", "app_installed"),
    ("streamdeck_page.rs", "keep_counting", "check_quiet"),
    ("streamdeck_page.rs", "keep_counting", "not_quiet"),
    ("streamdeck_page.rs", "set_up", "app_installed"),
    ("streamdeck_page.rs", "set_up", "app_run"),
    ("touchportal.rs", "touch_portal_there", "touchportal::installed"),
];

/// The name of the function a line stands in: the nearest `fn` above it.
fn function_of<'a>(lines: &[&'a str], at: usize) -> &'a str {
    lines[..=at]
        .iter()
        .rev()
        .find_map(|line| {
            let line = line.trim_start();
            let rest = line.split_once("fn ").filter(|(head, _)| head.is_empty() || head.ends_with(' '))?.1;
            rest.split(['(', '<']).next()
        })
        .unwrap_or("")
}

/// `(file, function, call)` of every call of `text` that walks the process list, outside its test items.
fn process_list_calls(file: &str, text: &str) -> Vec<(String, String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let tests = test_lines(text);
    let file = file.replace('\\', "/");
    let name = file.rsplit('/').next().unwrap_or(&file).to_string();
    let part = |c: char| c.is_alphanumeric() || c == '_';
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if tests[at] || line.trim_start().starts_with("//") {
            continue;
        }
        let code = &line[..comment_start(line).unwrap_or(line.len())];
        for call in ASKS_THE_PROCESS_LIST {
            let open = format!("{call}(");
            for (from, _) in code.match_indices(&open) {
                let before = &code[..from];
                if before.ends_with(part) || before.ends_with("fn ") {
                    continue;
                }
                found.push((name.clone(), function_of(&lines, at).to_string(), call.to_string()));
            }
        }
    }
    found
}

#[test]
fn nothing_that_draws_asks_the_process_list() {
    let all = workspace_sources();
    let ui: Vec<(String, String)> =
        all.into_iter().filter(|(file, _)| file.replace('\\', "/").contains("versekit-ui/src/")).collect();
    assert!(ui.len() > 50, "the sources of the window are found: {}", ui.len());
    let test_files = declared_test_files(&ui);
    let mut unwanted: Vec<_> = ui
        .iter()
        .filter(|(file, _)| !test_files.contains(&file.replace('\\', "/")))
        .flat_map(|(file, text)| process_list_calls(file, text))
        .filter(|(file, function, call)| !MAY_ASK.contains(&(file.as_str(), function.as_str(), call.as_str())))
        .collect();
    unwanted.sort();
    assert!(
        unwanted.is_empty(),
        "these ask the process list: a frame must not wait for it, use the shared look (`game_look`) {unwanted:#?}"
    );
}

#[test]
fn the_process_list_scan_finds_a_question_of_a_frame() {
    let program = "fn show(ui: &mut Ui) {\n    let running = game_start::game_process();\n}\n";
    let found = process_list_calls("x/sample.rs", program);
    assert_eq!(found, [("sample.rs".to_string(), "show".to_string(), "game_process".to_string())]);
    let comment = "fn show() {\n    // game_start::game_process() would be wrong here\n}\n";
    assert!(process_list_calls("sample.rs", comment).is_empty());
}

/// Every place that opens or folds a group of the menu, by its line. A jump folds only through `fold_after_jump`,
/// which asks the switch of the page General.
const SETS_A_MENU_GROUP: [(&str, &str); 4] = [
    ("sample.rs", "widgets::set_nav_section_open(ctx, &t(group), false);"),
    ("sample.rs", "widgets::set_nav_section_open(ctx, &t(NAV[g].0), true);"),
    ("sample.rs", "widgets::set_nav_section_open(row.ctx(), &t(group), !self.nav_folded);"),
    ("sample.rs", "widgets::set_nav_section_open(&ctx, &t(group), false);"),
];

/// `(file, line)` of every call of `text` that opens or folds a menu group, outside its test items.
fn menu_group_calls(file: &str, text: &str) -> Vec<(String, String)> {
    let tests = test_lines(text);
    let file = file.replace('\\', "/");
    let name = file.rsplit('/').next().unwrap_or(&file).to_string();
    text.lines()
        .enumerate()
        .filter(|(at, line)| {
            let line = line.trim();
            !tests[*at]
                && !line.starts_with("//")
                && line.contains("set_nav_section_open(")
                && !line.contains("fn set_nav_section_open(")
        })
        .map(|(_, line)| (name.clone(), line.trim().to_string()))
        .collect()
}

#[test]
fn a_jump_folds_a_menu_group_only_through_the_switch() {
    let ui: Vec<(String, String)> = workspace_sources()
        .into_iter()
        .filter(|(file, _)| file.replace('\\', "/").contains("versekit-ui/src/"))
        .collect();
    let test_files = declared_test_files(&ui);
    let mut found: Vec<(String, String)> = ui
        .iter()
        .filter(|(file, _)| !test_files.contains(&file.replace('\\', "/")))
        .flat_map(|(file, text)| menu_group_calls(file, text))
        .collect();
    found.sort();
    let mut allowed: Vec<(String, String)> =
        SETS_A_MENU_GROUP.iter().map(|(file, line)| (file.to_string(), line.to_string())).collect();
    allowed.sort();
    assert_eq!(found, allowed, "a jump folds a group with `fold_after_jump`, which asks the switch");
}

#[test]
fn the_menu_group_scan_finds_a_jump_that_folds_by_itself() {
    let program = "fn jump(ctx: &Context) {\n    widgets::set_nav_section_open(ctx, &t(own), false);\n}\n";
    let found = menu_group_calls("x/sample.rs", program);
    assert_eq!(found.len(), 1);
    assert!(!SETS_A_MENU_GROUP.contains(&(found[0].0.as_str(), found[0].1.as_str())));
}
