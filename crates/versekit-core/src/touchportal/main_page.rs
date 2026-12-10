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

//! The button „VerseKit“ on the page `(main)` of the player, the way from there to the ready made pages. The page is
//! the player's own: only the bytes of one empty place (`{}`) in the part of the grid it shows are replaced, and the
//! file as it was is kept beside it before the first change.

use std::ops::Range;
use std::path::Path;

use serde_json::Value;

use super::Failure;

/// The copy of `(main).tml` as it was before VerseKit first wrote it.
pub const BACKUP: &str = "(main).tml.versekit-sicherung";
const MAIN: &str = "(main).tml";
/// The file of the page the button opens, as `KEY_PAGE_NAME` writes it.
const TARGET: &str = "\\VerseKit.tml";

/// What happened to `(main)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MainButton {
    /// The button was put there.
    Added,
    /// No place of the page is free; nothing changed.
    NoRoom,
    /// The page is not one VerseKit understands; nothing changed.
    Unreadable,
    /// Nothing to do: no `(main)`, a button to a page of VerseKit is there already, or no page to open was put in.
    #[default]
    Untouched,
}

/// Does `button` open a page of VerseKit?
fn opens_ours(button: &Value) -> bool {
    button["A"].as_array().is_some_and(|actions| {
        actions.iter().any(|a| {
            a["KEY_TYPE"] == "GOTO_PAGE_ACTION"
                && a["KEY_PAGE_NAME"].as_str().is_some_and(|name| name == TARGET || name.starts_with("\\VerseKit "))
        })
    })
}

/// The button of the ready made pages that opens the page „VerseKit“ (their row of page switches holds it): its
/// symbol, title and place of the title are those of the pages.
pub(super) fn button_of(pages: &[Value]) -> Option<Value> {
    let mut button = pages
        .iter()
        .flat_map(|page| page["BUTTONS"].as_array().into_iter().flatten())
        .flat_map(|row| row.as_array().into_iter().flatten())
        .find(|b| b["A"][0]["KEY_PAGE_NAME"] == TARGET)?
        .clone();
    // An id apart from the one on the page it was taken from.
    button["id"] = Value::from("vkitmain00001");
    Some(button)
}

fn space(text: &[u8], mut at: usize) -> usize {
    while text.get(at).is_some_and(u8::is_ascii_whitespace) {
        at += 1;
    }
    at
}

/// The end of the string that begins at `at`.
fn string_end(text: &[u8], at: usize) -> Option<usize> {
    let mut i = at + 1;
    loop {
        match text.get(i)? {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
}

/// The end of the value that begins at `at`, in a text already known to be JSON.
fn value_end(text: &[u8], at: usize) -> Option<usize> {
    let (mut i, mut depth) = (at, 0usize);
    loop {
        match text.get(i) {
            Some(b'"') => i = string_end(text, i)?,
            Some(b'{' | b'[') => {
                depth += 1;
                i += 1;
            }
            Some(b'}' | b']') if depth > 0 => {
                depth -= 1;
                i += 1;
            }
            Some(b',' | b'}' | b']') | None if depth == 0 => return Some(i),
            Some(_) => i += 1,
            None => return None,
        }
        if depth == 0 && matches!(text.get(at), Some(b'{' | b'[' | b'"')) {
            return Some(i);
        }
    }
}

/// The members of the object or array that begins at `at`: (key of an object, range of the value).
fn members(text: &[u8], at: usize) -> Option<Vec<(Option<String>, Range<usize>)>> {
    let object = *text.get(at)? == b'{';
    let mut out = Vec::new();
    let mut i = space(text, at + 1);
    while !matches!(text.get(i)?, b'}' | b']') {
        let mut key = None;
        if object {
            let end = string_end(text, i)?;
            key = serde_json::from_slice::<String>(&text[i..end]).ok();
            // Past the colon.
            i = space(text, space(text, end) + 1);
        }
        let end = value_end(text, i)?;
        out.push((key, i..end));
        i = space(text, end);
        if *text.get(i)? == b',' {
            i = space(text, i + 1);
        }
    }
    Some(out)
}

/// The first empty place the page shows, from the top left, as the range of its `{}`. `Ok(None)`: none is free.
/// A button over several places covers those beside and below it.
fn free_place(text: &[u8], page: &Value) -> Result<Option<Range<usize>>, ()> {
    let size = |key: &str| page[key].as_u64().map(|n| n as usize).ok_or(());
    let (rows, columns) = (size("KEY_ROWS")?, size("KEY_COLUMNS")?);
    let grid = page["BUTTONS"].as_array().ok_or(())?;
    let mut covered = std::collections::HashSet::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, button) in row.as_array().ok_or(())?.iter().enumerate() {
            if button.as_object().ok_or(())?.is_empty() {
                continue;
            }
            let span = |key: &str| button[key].as_u64().unwrap_or(1).clamp(1, 64) as usize;
            for down in 0..span("ROWS") {
                for right in 0..span("COLS") {
                    covered.insert((r + down, c + right));
                }
            }
        }
    }
    let found = (0..rows.min(grid.len()))
        .flat_map(|r| (0..columns).map(move |c| (r, c)))
        .find(|&(r, c)| grid[r].get(c).is_some() && !covered.contains(&(r, c)));
    let Some((row, column)) = found else { return Ok(None) };
    let top = members(text, space(text, 0)).ok_or(())?;
    // The last one counts, as for the reader of the whole page.
    let buttons = top.iter().rev().find(|(key, _)| key.as_deref() == Some("BUTTONS")).ok_or(())?;
    let line = members(text, buttons.1.start).ok_or(())?.get(row).ok_or(())?.1.clone();
    let place = members(text, line.start).ok_or(())?.get(column).ok_or(())?.1.clone();
    Ok(Some(place))
}

/// The page with `button` in its first free place, or why it stays as it is.
fn with_button(text: &[u8], button: &Value) -> Result<Vec<u8>, MainButton> {
    let page: Value = serde_json::from_slice(text).map_err(|_| MainButton::Unreadable)?;
    let all = page["BUTTONS"].as_array().ok_or(MainButton::Unreadable)?;
    if all.iter().filter_map(Value::as_array).flatten().any(opens_ours) {
        return Err(MainButton::Untouched);
    }
    let place = free_place(text, &page).map_err(|()| MainButton::Unreadable)?.ok_or(MainButton::NoRoom)?;
    let mut out = text[..place.start].to_vec();
    out.extend_from_slice(button.to_string().as_bytes());
    out.extend_from_slice(&text[place.end..]);
    Ok(out)
}

/// Puts `button` onto `(main)` in the folder `pages`.
pub(super) fn add(pages: &Path, button: &Value) -> Result<MainButton, Failure> {
    let file = pages.join(MAIN);
    if !file.is_file() {
        return Ok(MainButton::Untouched);
    }
    let Ok(old) = std::fs::read(&file) else { return Ok(MainButton::Unreadable) };
    let new = match with_button(&old, button) {
        Ok(new) => new,
        Err(why) => return Ok(why),
    };
    let failed = |_| Failure::Write(file.display().to_string());
    let backup = pages.join(BACKUP);
    if !backup.exists() {
        std::fs::write(&backup, &old).map_err(failed)?;
    }
    // Written beside it first: the page of the player is never half there.
    let next = pages.join("(main).tml.versekit-neu");
    std::fs::write(&next, new).map_err(failed)?;
    std::fs::rename(&next, &file).map_err(failed)?;
    Ok(MainButton::Added)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn button() -> Value {
        json!({"T": "VerseKit", "TP": 3, "A": [{"KEY_PAGE_NAME": TARGET, "KEY_TYPE": "GOTO_PAGE_ACTION", "kIEn": true}]})
    }

    /// A page of 2 x 3 in a grid of 3 x 4, with an order of keys, spaces and signs no writer of ours would give.
    fn page(first_row: &str, second_row: &str) -> String {
        format!(
            "{{\"KEY_TITLE\":\"(main)\", \"zz\":1.50,\"BUTTONS\":[[{first_row},{{}}],\n [{second_row},{{}}],[{{}},{{}},{{}},{{}}]],\"KEY_COLUMNS\":3,\"KEY_ROWS\":2,\"aa\":\"}}]\\\"{{\"}}"
        )
    }

    const OWN: &str = "{\"T\":\"a } ] \\\" {}\",\"A\":[]}";

    fn folder(name: &str, content: Option<&str>) -> crate::testdir::Dir {
        let dir = crate::testdir::Dir::new(name);
        if let Some(content) = content {
            std::fs::write(dir.path().join(MAIN), content).expect("main");
        }
        dir
    }

    fn read(dir: &crate::testdir::Dir, name: &str) -> String {
        std::fs::read_to_string(dir.path().join(name)).expect(name)
    }

    #[test]
    fn the_first_free_place_takes_the_button_and_every_other_byte_stays() {
        let old = page(&format!("{OWN},{{}},{OWN}"), "{},{},{}");
        let dir = folder("tp-main-frei", Some(&old));
        assert_eq!(add(dir.path(), &button()), Ok(MainButton::Added));
        let expected = page(&format!("{OWN},{},{OWN}", button()), "{},{},{}");
        assert_eq!(read(&dir, MAIN), expected);
        assert_eq!(read(&dir, BACKUP), old);
        // Again: no second button, and the copy of the first time stays.
        assert_eq!(add(dir.path(), &button()), Ok(MainButton::Untouched));
        assert_eq!(read(&dir, MAIN), expected);
        // The player takes it away and sets up again: the copy of the first time is still the one.
        std::fs::write(dir.path().join(MAIN), page("{},{},{}", "{},{},{}")).expect("main");
        assert_eq!(add(dir.path(), &button()), Ok(MainButton::Added));
        assert_eq!(read(&dir, BACKUP), old);
    }

    #[test]
    fn a_page_without_room_stays_as_it_is() {
        let wide = "{\"COLS\":3,\"ROWS\":1,\"A\":[]}";
        // The places beyond the three columns shown are free, and so are those a wide button covers.
        let old = page(&format!("{OWN},{OWN},{OWN}"), &format!("{wide},{{}},{{}}"));
        let dir = folder("tp-main-voll", Some(&old));
        assert_eq!(add(dir.path(), &button()), Ok(MainButton::NoRoom));
        assert_eq!(read(&dir, MAIN), old);
        assert!(!dir.path().join(BACKUP).exists());
    }

    #[test]
    fn a_broken_page_stays_and_a_missing_one_is_not_made() {
        for old in ["{\"BUTTONS\":[[{}", "fremd", "{\"BUTTONS\":[[{}]]}"] {
            let dir = folder("tp-main-kaputt", Some(old));
            assert_eq!(add(dir.path(), &button()), Ok(MainButton::Unreadable), "{old}");
            assert_eq!(read(&dir, MAIN), old);
        }
        let dir = folder("tp-main-fehlt", None);
        assert_eq!(add(dir.path(), &button()), Ok(MainButton::Untouched));
        assert!(!dir.path().join(MAIN).exists());
    }

    #[test]
    fn the_button_is_the_switch_of_the_ready_pages_to_the_page_versekit() {
        let pages = [json!({"BUTTONS": [[{}, {"id": "x", "A": [{"KEY_PAGE_NAME": TARGET}]}]]})];
        assert_eq!(button_of(&pages).expect("button")["id"], "vkitmain00001");
        assert_eq!(button_of(&[json!({"BUTTONS": [[{}]]})]), None);
    }
}
