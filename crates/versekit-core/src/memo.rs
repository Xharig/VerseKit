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

//! The memo pages ("Notizen", new in v5): free text the player jots down,
//! one memo per page, kept in `notizen.json` in the data folder as
//! `{"format": 1, "zettel": [{"text", "bearbeitet", "formatierung"?, "id"?, "ueber_spiel"?, "lage"?, "art"?,
//! "punkte"?: [{"text", "erledigt"}]}]}`.
//!
//! A memo shows either its text or a list with ticks ([`Kind`]); both stay in the file whatever it shows, so that
//! switching loses nothing. A memo that never was a list is written without these fields, as before.
//!
//! A memo is named by its first line that holds something. The list keeps
//! its order (a new memo stands on top), so that it does not jump while one
//! types; "last edited" is told by the time each memo carries. The look of
//! the text (bold, lists, …) stands beside the plain text, see [`format`];
//! a memo without one is written exactly as before.
//!
//! A memo can also stand over the game, in a small window of the overlay. It then gets an id that stays, so that
//! the main window and the overlay (two programs on the same file) find the same memo; where its window stood is
//! kept with it. A memo that never stood over the game is written without these fields, as before. Only the main
//! window adds and removes memos; the overlay changes the text, the look, the place and "over the game" of the memos
//! it shows. Every change reads the file anew and writes it at once ([`update`]).

pub mod format;
pub mod markdown;
pub mod table;

use std::sync::Mutex;

use crate::jsonio::{self, Map, Value};
use crate::overlay::Rect;
use crate::paths::Paths;
use format::Formatting;

/// The key of the look in a memo's entry.
const LOOK_KEY: &str = "formatierung";

/// The file of the memos (in the folder `Intern`).
pub const FILE: &str = "notizen.json";
/// The format written.
const FORMAT: i64 = 1;
/// The size of a memo's window over the game the first time, in screen pixels, and the least size it may get.
pub const FIRST_SIZE: (i32, i32) = (300, 240);
pub const MIN_SIZE: (i32, i32) = (170, 120);

/// The opacity steps of a memo's window over the game, in percent, from opaque down.
pub const OPACITY_STEPS: [u8; 5] = [100, 85, 70, 55, 40];

/// The most points of the list of one memo.
pub const MAX_POINTS: usize = 200;
/// The most letters of one point.
pub const MAX_POINT: usize = 400;

/// What a memo shows: its text or its list with ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Text,
    List,
}

impl Kind {
    /// How the file names it.
    pub fn saved(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::List => "liste",
        }
    }

    /// The kind a file names; text for a name it does not know.
    pub fn from_saved(name: &str) -> Kind {
        if name == "liste" { Kind::List } else { Kind::Text }
    }

    /// The other kind.
    pub fn other(self) -> Kind {
        match self {
            Kind::Text => Kind::List,
            Kind::List => Kind::Text,
        }
    }
}

/// One point of a list: one line of text and whether it is ticked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub text: String,
    pub done: bool,
}

/// One writer of the file at a time (inside this program; the other program is kept out by [`jsonio::lock_saves`]).
static LOCK: Mutex<()> = Mutex::new(());

/// The colour of the paper of a memo's window over the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    #[default]
    Yellow,
    Green,
    Blue,
    Pink,
    Orange,
    Violet,
}

impl Color {
    pub const ALL: [Color; 6] = [Color::Yellow, Color::Green, Color::Blue, Color::Pink, Color::Orange, Color::Violet];

    /// How the file names it.
    pub fn saved(self) -> &'static str {
        match self {
            Color::Yellow => "gelb",
            Color::Green => "gruen",
            Color::Blue => "blau",
            Color::Pink => "rosa",
            Color::Orange => "orange",
            Color::Violet => "lila",
        }
    }

    /// The colour a file names; yellow for a name it does not know.
    pub fn from_saved(name: &str) -> Color {
        Color::ALL.into_iter().find(|c| c.saved() == name).unwrap_or_default()
    }

    /// The paper as red, green, blue; light, so that the dark ink on it reads ([`INK`]).
    pub fn paper(self) -> [u8; 3] {
        match self {
            Color::Yellow => [0xFF, 0xF1, 0x76],
            Color::Green => [0xC5, 0xE8, 0x9A],
            Color::Blue => [0xA9, 0xD6, 0xF5],
            Color::Pink => [0xF8, 0xBB, 0xD0],
            Color::Orange => [0xFF, 0xCC, 0x80],
            Color::Violet => [0xD1, 0xC4, 0xF2],
        }
    }

    /// The next colour in the order of [`Color::ALL`], round about.
    pub fn next(self) -> Color {
        let at = Color::ALL.iter().position(|c| *c == self).unwrap_or(0);
        Color::ALL[(at + 1) % Color::ALL.len()]
    }
}

/// The ink on every paper: dark, whatever the paper.
pub const INK: [u8; 3] = [0x1F, 0x23, 0x28];

/// The next opacity step below `now` ([`OPACITY_STEPS`]), round about to opaque.
pub fn next_opacity(now: u8) -> u8 {
    OPACITY_STEPS.into_iter().find(|step| *step < now).unwrap_or(OPACITY_STEPS[0])
}

/// One memo: its text, when it was last changed (seconds since 1970), and the look of its text; its id (0 while it
/// has none), whether it stands over the game, where its window stood there, its paper and how opaque the window is
/// (in percent); whether it shows its text or its list, and the points of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memo {
    pub text: String,
    pub edited: i64,
    pub look: Formatting,
    pub id: u64,
    pub over_game: bool,
    pub place: Option<Rect>,
    pub color: Color,
    pub opacity: u8,
    pub kind: Kind,
    pub points: Vec<Point>,
}

impl Default for Memo {
    fn default() -> Self {
        Memo {
            text: String::new(),
            edited: 0,
            look: Formatting::default(),
            id: 0,
            over_game: false,
            place: None,
            color: Color::default(),
            opacity: OPACITY_STEPS[0],
            kind: Kind::Text,
            points: Vec::new(),
        }
    }
}

impl Memo {
    /// Sets the text and stamps it as edited at `now`; false where nothing changed. The look follows the change
    /// (see [`Formatting::follow_edit`]), with where the cursor stands after it and the styles of new letters where
    /// they were chosen before typing.
    pub fn edit(&mut self, text: &str, cursor: Option<usize>, typing: Option<u8>, now: i64) -> bool {
        if self.text == text {
            return false;
        }
        self.look.follow_edit(&self.text, text, cursor, typing);
        self.text = text.to_string();
        self.edited = now;
        true
    }

    /// Sets the text and the look together (a change of a table) and stamps it as edited at `now`; false where
    /// nothing changed.
    pub fn rebuild(&mut self, text: String, look: Formatting, now: i64) -> bool {
        if self.text == text && self.look == look {
            return false;
        }
        (self.text, self.look, self.edited) = (text, look, now);
        true
    }

    /// Sets the look and stamps it as edited at `now`; false where nothing changed.
    pub fn set_look(&mut self, look: Formatting, now: i64) -> bool {
        if self.look == look {
            return false;
        }
        self.look = look;
        self.edited = now;
        true
    }

    /// Shows the text or the list and stamps it as edited at `now`; false where it showed that already.
    pub fn set_kind(&mut self, kind: Kind, now: i64) -> bool {
        if self.kind == kind {
            return false;
        }
        self.kind = kind;
        self.edited = now;
        true
    }

    /// Sets the points of the list and stamps it as edited at `now`; false where nothing changed. A point is one
    /// line (a line break becomes a blank) and the limits hold.
    pub fn set_points(&mut self, mut points: Vec<Point>, now: i64) -> bool {
        points.truncate(MAX_POINTS);
        for point in &mut points {
            if point.text.contains(['\n', '\r']) {
                point.text = point.text.replace(['\n', '\r'], " ");
            }
            if point.text.chars().count() > MAX_POINT {
                point.text = point.text.chars().take(MAX_POINT).collect();
            }
        }
        if self.points == points {
            return false;
        }
        self.points = points;
        self.edited = now;
        true
    }

    /// The points not ticked yet.
    pub fn open_points(&self) -> usize {
        self.points.iter().filter(|p| !p.done).count()
    }

    /// Takes over what the overlay may change: text, look, time, "over the game", place, paper, opacity, the kind
    /// and the points.
    pub fn take_shown_part(&mut self, from: &Memo) {
        self.text.clone_from(&from.text);
        self.look = from.look.clone();
        self.edited = from.edited;
        self.over_game = from.over_game;
        self.place = from.place;
        self.color = from.color;
        self.opacity = from.opacity;
        self.kind = from.kind;
        self.points.clone_from(&from.points);
    }

    /// The name of the memo: the first line of its text that holds something, without the blanks around it; for a
    /// memo that shows its list the first point that holds something first. The one where the other has none;
    /// empty for a memo without anything written.
    pub fn title(&self) -> &str {
        let text = self.text.lines().map(str::trim).find(|line| !line.is_empty());
        let point = self.points.iter().map(|p| p.text.trim()).find(|line| !line.is_empty());
        match self.kind {
            Kind::Text => text.or(point),
            Kind::List => point.or(text),
        }
        .unwrap_or("")
    }

    /// The `most` lines after the title that hold something, without the blanks around them: of the text, or of the
    /// points where the memo shows its list.
    pub fn following(&self, most: usize) -> Vec<&str> {
        let lines: Box<dyn Iterator<Item = &str>> = match self.kind {
            Kind::Text => Box::new(self.text.lines()),
            Kind::List => Box::new(self.points.iter().map(|p| p.text.as_str())),
        };
        lines.map(str::trim).filter(|line| !line.is_empty()).skip(1).take(most).collect()
    }
}

/// All memos, the top one first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memos {
    pub items: Vec<Memo>,
}

impl Memos {
    /// An empty memo on top, edited at `now`. Returns its place.
    pub fn add(&mut self, now: i64) -> usize {
        self.items.insert(0, Memo { edited: now, ..Memo::default() });
        0
    }

    /// The memo at `at` and removes it from the list.
    pub fn remove(&mut self, at: usize) -> Option<Memo> {
        (at < self.items.len()).then(|| self.items.remove(at))
    }

    /// A memo back at the place where it stood (at the end where the list got shorter).
    pub fn restore(&mut self, at: usize, memo: Memo) -> usize {
        let at = at.min(self.items.len());
        self.items.insert(at, memo);
        at
    }

    /// Sets the text of the memo at `at` and stamps it as edited at `now`; false where nothing changed. The
    /// look follows the change (see [`Formatting::follow_edit`]).
    pub fn set_text(&mut self, at: usize, text: &str, now: i64) -> bool {
        self.edit(at, text, None, None, now)
    }

    /// [`Memos::set_text`] with where the cursor stands after the change and the styles of new letters
    /// where they were chosen before typing.
    pub fn edit(&mut self, at: usize, text: &str, cursor: Option<usize>, typing: Option<u8>, now: i64) -> bool {
        self.items.get_mut(at).is_some_and(|memo| memo.edit(text, cursor, typing, now))
    }

    /// Sets the text and the look of the memo at `at` together (a change of a table) and stamps it as edited
    /// at `now`; false where nothing changed.
    pub fn rebuild(&mut self, at: usize, text: String, look: Formatting, now: i64) -> bool {
        self.items.get_mut(at).is_some_and(|memo| memo.rebuild(text, look, now))
    }

    /// Sets the look of the memo at `at` and stamps it as edited at `now`; false where nothing changed.
    pub fn set_look(&mut self, at: usize, look: Formatting, now: i64) -> bool {
        self.items.get_mut(at).is_some_and(|memo| memo.set_look(look, now))
    }

    /// The memo edited last; the upper one where two share the time.
    pub fn latest(&self) -> Option<&Memo> {
        self.items.iter().reduce(|best, memo| if memo.edited > best.edited { memo } else { best })
    }

    /// The id of the memo at `at`, given to it now where it has none (one more than the highest so far, so that the
    /// id of a deleted memo is not given again at once); `None` for no such memo.
    pub fn ensure_id(&mut self, at: usize) -> Option<u64> {
        let next = self.items.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        let memo = self.items.get_mut(at)?;
        if memo.id == 0 {
            memo.id = next;
        }
        Some(memo.id)
    }

    /// The memo with the id `id` (never one without an id).
    pub fn by_id(&self, id: u64) -> Option<&Memo> {
        self.items.iter().find(|m| id != 0 && m.id == id)
    }

    pub fn by_id_mut(&mut self, id: u64) -> Option<&mut Memo> {
        self.items.iter_mut().find(|m| id != 0 && m.id == id)
    }

    /// The memos that stand over the game.
    pub fn over_game(&self) -> impl Iterator<Item = &Memo> {
        self.items.iter().filter(|m| m.id != 0 && m.over_game)
    }

    /// Takes over from `file` what the overlay may have changed in the memos with an id, except in the ones `keep`
    /// names (changed here and not written yet).
    pub fn take_from_file(&mut self, file: &Memos, keep: impl Fn(u64) -> bool) {
        for memo in self.items.iter_mut().filter(|m| m.id != 0 && !keep(m.id)) {
            if let Some(there) = file.by_id(memo.id) {
                memo.take_shown_part(there);
            }
        }
    }
}

/// Where the `index`-th window over the game without a place first stands on the work area `work`: stepped down and
/// to the right from the upper left, so that windows opened one after the other do not lie on each other.
pub fn first_place(index: usize, work: Rect) -> Rect {
    let step = i32::try_from(index % 8).unwrap_or(0) * 32;
    let (w, h) = (FIRST_SIZE.0.min(work.w.max(MIN_SIZE.0)), FIRST_SIZE.1.min(work.h.max(MIN_SIZE.1)));
    let x = (work.x + 96 + step).min(work.right() - w).max(work.x);
    let y = (work.y + 128 + step).min(work.bottom() - h).max(work.y);
    Rect::new(x, y, w, h)
}

/// Where a window let go at the point (`x`, `y`) of the screen stands: its head under the pointer, in the size it had
/// (`before`) or the first size.
pub fn dropped_at(x: i32, y: i32, before: Option<Rect>) -> Rect {
    let (w, h) = before.map_or(FIRST_SIZE, |r| (r.w.max(MIN_SIZE.0), r.h.max(MIN_SIZE.1)));
    Rect::new(x - w / 2, y - 12, w, h)
}

fn field<'a>(map: &'a Map, key: &str) -> Option<&'a Value> {
    map.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn whole(value: Option<&Value>) -> Option<i64> {
    match value {
        Some(Value::Int(n)) => n.parse().ok(),
        // A number written as a fraction counts to the whole.
        Some(Value::Float(f)) if f.is_finite() => Some(*f as i64),
        _ => None,
    }
}

fn read_place(value: Option<&Value>) -> Option<Rect> {
    let map = value?.as_object()?;
    let get = |key: &str| whole(field(map, key)).and_then(|n| i32::try_from(n).ok());
    let (x, y, w, h) = (get("x")?, get("y")?, get("b")?, get("h")?);
    Some(Rect::new(x, y, w.max(MIN_SIZE.0), h.max(MIN_SIZE.1)))
}

/// The points of a list in the file: an entry that is no object goes, what is missing is empty, a point is one line
/// and the limits hold.
fn read_points(value: Option<&Value>) -> Vec<Point> {
    let Some(Value::Array(list)) = value else { return Vec::new() };
    list.iter()
        .filter_map(Value::as_object)
        .take(MAX_POINTS)
        .map(|point| Point {
            text: field(point, "text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .replace(['\n', '\r'], " ")
                .chars()
                .take(MAX_POINT)
                .collect(),
            done: matches!(field(point, "erledigt"), Some(Value::Bool(true))),
        })
        .collect()
}

/// The memos in the file; none without one or with one that cannot be read.
pub fn load(paths: &Paths) -> Memos {
    jsonio::read_json(&paths.app_file(FILE)).map(from_value).unwrap_or_default()
}

/// Like [`load`], but a file that cannot be read now (locked by another program, no access) is an error and not
/// "no memos": whoever writes on it would otherwise replace all the memos. A file whose content is damaged is kept
/// beside the memos as `notizen.json.defekt` and counts as empty.
fn load_checked(paths: &Paths) -> std::io::Result<Memos> {
    let target = paths.app_file(FILE);
    match jsonio::read_json(&target) {
        Ok(value) => Ok(from_value(value)),
        Err(jsonio::ReadError::NotFound) => Ok(Memos::default()),
        Err(jsonio::ReadError::Os(error)) => Err(error),
        Err(damaged) => {
            let _ = std::fs::copy(&target, format!("{target}.defekt"));
            crate::errors::record("memo.damaged", &damaged);
            Ok(Memos::default())
        }
    }
}

fn from_value(value: Value) -> Memos {
    let Value::Object(data) = value else { return Memos::default() };
    let Some(Value::Array(list)) = field(&data, "zettel") else { return Memos::default() };
    let mut items: Vec<Memo> = list
        .iter()
        .filter_map(Value::as_object)
        .map(|entry| {
            let text = field(entry, "text").and_then(Value::as_str).unwrap_or("").to_string();
            Memo {
                look: Formatting::from_value(field(entry, LOOK_KEY), &text),
                text,
                edited: match field(entry, "bearbeitet") {
                    Some(Value::Int(n)) => n.parse().unwrap_or(0),
                    // A time written as a fraction counts to the second.
                    Some(Value::Float(f)) => *f as i64,
                    _ => 0,
                },
                id: whole(field(entry, "id")).and_then(|n| u64::try_from(n).ok()).unwrap_or(0),
                over_game: matches!(field(entry, "ueber_spiel"), Some(Value::Bool(true))),
                place: read_place(field(entry, "lage")),
                color: Color::from_saved(field(entry, "farbe").and_then(Value::as_str).unwrap_or("")),
                opacity: whole(field(entry, "deckkraft"))
                    .and_then(|n| u8::try_from(n.clamp(0, 100)).ok())
                    .map_or(OPACITY_STEPS[0], |n| n.max(OPACITY_STEPS[OPACITY_STEPS.len() - 1])),
                kind: Kind::from_saved(field(entry, "art").and_then(Value::as_str).unwrap_or("")),
                points: read_points(field(entry, "punkte")),
            }
        })
        .collect();
    // An id a memo above has already is no id: the second one is a memo of its own.
    for at in 0..items.len() {
        let id = items[at].id;
        if id != 0 && items[..at].iter().any(|m| m.id == id) {
            items[at].id = 0;
            items[at].over_game = false;
        }
    }
    Memos { items }
}

fn write_value(memo: &Memo) -> Value {
    let mut entry: Map =
        vec![("text".into(), Value::str(memo.text.as_str())), ("bearbeitet".into(), Value::int(memo.edited))];
    if let Some(look) = memo.look.to_value(&memo.text) {
        entry.push((LOOK_KEY.into(), look));
    }
    if memo.id != 0 {
        entry.push(("id".into(), Value::int(i64::try_from(memo.id).unwrap_or(i64::MAX))));
    }
    if memo.over_game {
        entry.push(("ueber_spiel".into(), Value::Bool(true)));
    }
    if memo.color != Color::default() {
        entry.push(("farbe".into(), Value::str(memo.color.saved())));
    }
    if memo.opacity != OPACITY_STEPS[0] {
        entry.push(("deckkraft".into(), Value::int(i64::from(memo.opacity))));
    }
    if memo.kind != Kind::Text {
        entry.push(("art".into(), Value::str(memo.kind.saved())));
    }
    if !memo.points.is_empty() {
        let points = memo
            .points
            .iter()
            .map(|p| {
                Value::Object(vec![
                    ("text".into(), Value::str(p.text.as_str())),
                    ("erledigt".into(), Value::Bool(p.done)),
                ])
            })
            .collect();
        entry.push(("punkte".into(), Value::Array(points)));
    }
    if let Some(place) = memo.place {
        entry.push((
            "lage".into(),
            Value::Object(vec![
                ("x".into(), Value::int(i64::from(place.x))),
                ("y".into(), Value::int(i64::from(place.y))),
                ("b".into(), Value::int(i64::from(place.w))),
                ("h".into(), Value::int(i64::from(place.h))),
            ]),
        ));
    }
    Value::Object(entry)
}

/// Writes the memos, whole and at once.
///
/// # Errors
///
/// When the file cannot be written.
pub fn save(paths: &Paths, memos: &Memos) -> std::io::Result<()> {
    let _guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let _saves = jsonio::lock_saves();
    write(paths, memos)
}

fn write(paths: &Paths, memos: &Memos) -> std::io::Result<()> {
    let list = memos.items.iter().map(write_value).collect();
    let data = Value::Object(vec![("format".into(), Value::int(FORMAT)), ("zettel".into(), Value::Array(list))]);
    let target = paths.app_file(FILE);
    let folder = paths.host.flavor.dirname(&target);
    if !folder.is_empty() {
        jsonio::make_dirs(&folder)?;
    }
    jsonio::write_text_atomic(&target, &jsonio::dumps(&data, Some(1), false), jsonio::Newline::Keep)
}

/// Reads the file anew, lets `change` change it and writes it again where something changed; the result of
/// `change`. The other program's change since the last look stays, as far as `change` keeps it.
///
/// # Errors
///
/// When the file cannot be read now or cannot be written.
pub fn update<R>(paths: &Paths, change: impl FnOnce(&mut Memos) -> R) -> std::io::Result<R> {
    let _guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // The other program (main window or overlay) must not read and write between our reading and writing.
    let _saves = jsonio::lock_saves();
    let before = load_checked(paths)?;
    let mut after = before.clone();
    let result = change(&mut after);
    if after != before {
        write(paths, &after)?;
    }
    Ok(result)
}

/// The file of the sticky notes of a test version before the memos could stand over the game.
const OLD_STICKIES: &str = "haftzettel.json";

/// Takes the notes of an old sticky-note file over as memos on top of the list, once: the file is renamed to
/// `haftzettel.json.uebernommen` afterwards. A note's text stays its text, the points of its list follow as points
/// (ticked ones struck through). Notes without anything written in them go. The number of memos taken over.
pub fn take_over_old_stickies(paths: &Paths) -> usize {
    let source = paths.app_file(OLD_STICKIES);
    let Ok(value) = jsonio::read_json(&source) else { return 0 };
    let now = crate::export::now_unix();
    let mut taken = Vec::new();
    if let Value::Object(data) = value
        && let Some(Value::Array(list)) = field(&data, "zettel")
    {
        for entry in list.iter().filter_map(Value::as_object) {
            if let Some(memo) = old_sticky(entry, now) {
                taken.push(memo);
            }
        }
    }
    let count = taken.len();
    let written = update(paths, |memos| {
        for memo in taken.into_iter().rev() {
            memos.items.insert(0, memo);
        }
    });
    match written {
        Ok(()) => {
            if let Err(error) = std::fs::rename(&source, format!("{source}.uebernommen")) {
                crate::errors::record("memo.old_stickies", &error);
            }
            count
        }
        Err(error) => {
            crate::errors::record("memo.old_stickies", &error);
            0
        }
    }
}

/// One note of the old file as a memo; `None` where nothing is written in it.
fn old_sticky(entry: &Map, now: i64) -> Option<Memo> {
    let text = field(entry, "text").and_then(Value::as_str).unwrap_or("").trim_end().to_string();
    let points: Vec<(String, bool)> = match field(entry, "punkte") {
        Some(Value::Array(list)) => list
            .iter()
            .filter_map(Value::as_object)
            .map(|p| {
                let line = field(p, "text").and_then(Value::as_str).unwrap_or("").replace(['\n', '\r'], " ");
                (line.trim().to_string(), matches!(field(p, "erledigt"), Some(Value::Bool(true))))
            })
            .filter(|(line, _)| !line.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    if text.trim().is_empty() && points.is_empty() {
        return None;
    }
    let mut whole_text = text.clone();
    let first_point_line = if text.is_empty() { 0 } else { text.lines().count() };
    let mut struck = Vec::new();
    for (line, done) in &points {
        if !whole_text.is_empty() {
            whole_text.push('\n');
        }
        let start = whole_text.chars().count();
        whole_text.push_str(line);
        if *done {
            struck.push(start..whole_text.chars().count());
        }
    }
    let mut look = Formatting::default();
    if !points.is_empty() {
        look.set_lines(first_point_line..first_point_line + points.len(), format::LineKind::Bullet);
    }
    for range in struck {
        look.set_style(range, format::STRIKE, true);
    }
    let color = Color::from_saved(field(entry, "farbe").and_then(Value::as_str).unwrap_or(""));
    Some(Memo { text: whole_text, edited: now, look, color, ..Memo::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths_in(name: &str) -> (Paths, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("versekit-notizen-{}-{name}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let home = dir.to_string_lossy().into_owned();
        let vars = [(crate::envvars::ENV_HOME, home.as_str()), (crate::envvars::ENV_NO_NET, "1")];
        (Paths::new(crate::paths::Host::new(crate::pypath::Flavor::native(), &vars, &home)), dir)
    }

    #[test]
    fn a_memo_is_named_by_its_first_line_with_something_in_it() {
        let memo =
            Memo { text: "\n  \n  Titanium holen  \n\nLorville\nArea18\r\n".into(), edited: 0, ..Default::default() };
        assert_eq!(memo.title(), "Titanium holen");
        assert_eq!(memo.following(5), ["Lorville", "Area18"]);
        assert_eq!(memo.following(1), ["Lorville"]);
        let empty = Memo { text: " \n\n ".into(), edited: 0, ..Default::default() };
        assert_eq!((empty.title(), empty.following(3).len()), ("", 0));
    }

    #[test]
    fn a_new_memo_stands_on_top_and_a_deleted_one_comes_back_to_its_place() {
        let mut memos = Memos::default();
        let first = memos.add(10);
        memos.set_text(first, "eins", 11);
        let second = memos.add(20);
        memos.set_text(second, "zwei", 21);
        memos.add(30);
        memos.set_text(0, "drei", 31);
        let texts = |memos: &Memos| memos.items.iter().map(|m| m.text.clone()).collect::<Vec<_>>();
        assert_eq!(texts(&memos), ["drei", "zwei", "eins"]);
        let gone = memos.remove(1).unwrap();
        assert_eq!(texts(&memos), ["drei", "eins"]);
        assert_eq!(memos.restore(1, gone), 1);
        assert_eq!(texts(&memos), ["drei", "zwei", "eins"]);
        assert!(memos.remove(7).is_none());
        assert_eq!(memos.restore(9, Memo::default()), 3, "at the end where the list got shorter");
    }

    #[test]
    fn the_time_changes_with_the_text_only() {
        let mut memos = Memos::default();
        memos.add(10);
        assert!(memos.set_text(0, "a", 20));
        assert!(!memos.set_text(0, "a", 99), "the same text is no edit");
        assert!(!memos.set_text(5, "a", 99), "no such memo");
        assert_eq!(memos.items[0].edited, 20);
    }

    #[test]
    fn the_latest_is_the_one_edited_last_and_the_upper_one_on_a_tie() {
        let mut memos = Memos::default();
        assert!(memos.latest().is_none());
        for (text, edited) in [("alt", 5), ("neu", 50), ("auch neu", 50)] {
            memos.items.push(Memo { text: text.into(), edited, ..Default::default() });
        }
        assert_eq!(memos.latest().map(|m| m.text.as_str()), Some("neu"));
    }

    #[test]
    fn the_memos_are_kept_in_their_file_and_a_broken_file_reads_as_none() {
        let (paths, dir) = paths_in("datei");
        assert_eq!(load(&paths), Memos::default());
        let mut memos = Memos::default();
        memos.add(100);
        memos.set_text(0, "Größe prüfen\n\"Quoten\" und \\ und 🚀\n", 200);
        memos.add(300);
        save(&paths, &memos).unwrap();
        assert_eq!(load(&paths), memos);
        std::fs::write(paths.app_file(FILE), "{ not json").unwrap();
        assert_eq!(load(&paths), Memos::default());
        std::fs::write(
            paths.app_file(FILE),
            r#"{"format": 1, "zettel": [{"text": "a", "bearbeitet": 2.9}, 7, {"bearbeitet": 4}, {"text": 5}]}"#,
        )
        .unwrap();
        let read = load(&paths);
        assert_eq!(
            read.items.iter().map(|m| (m.text.as_str(), m.edited)).collect::<Vec<_>>(),
            [("a", 2), ("", 4), ("", 0)],
            "an entry that is no object goes, a missing field is empty"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file as 5.1.0 writes it opens with every memo, its text unchanged and no look, and is written again
    /// byte for byte the same.
    #[test]
    fn a_file_of_the_version_before_the_look_opens_unchanged_and_is_written_the_same() {
        let (paths, dir) = paths_in("alt");
        let old = "{\n \"format\": 1,\n \"zettel\": [\n  {\n   \"text\": \"Titanium holen\\nLorville\\n- kein Punkt\",\n   \"bearbeitet\": 1762300000\n  },\n  {\n   \"text\": \"**nicht fett**\",\n   \"bearbeitet\": 1762300100\n  }\n ]\n}";
        std::fs::create_dir_all(std::path::Path::new(&paths.app_file(FILE)).parent().unwrap()).unwrap();
        std::fs::write(paths.app_file(FILE), old).unwrap();
        let memos = load(&paths);
        assert_eq!(memos.items.len(), 2);
        assert_eq!(memos.items[0].text, "Titanium holen\nLorville\n- kein Punkt");
        assert_eq!(memos.items[1].text, "**nicht fett**", "signs in the text stay signs");
        assert!(memos.items.iter().all(|m| m.look.is_plain()));
        save(&paths, &memos).unwrap();
        assert_eq!(std::fs::read_to_string(paths.app_file(FILE)).unwrap(), old);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A memo with a look keeps its text plain in the file (as the version before reads it) and the look
    /// beside it, and reads back the same.
    #[test]
    fn the_look_is_kept_beside_the_plain_text() {
        let (paths, dir) = paths_in("aussehen");
        let mut memos = Memos::default();
        memos.add(1);
        memos.set_text(0, "Einkauf\nTitanium\nGold", 2);
        let mut look = memos.items[0].look.clone();
        look.set_style(8..16, format::BOLD, true);
        look.set_lines(1..3, format::LineKind::Bullet);
        assert!(memos.set_look(0, look.clone(), 3));
        assert!(!memos.set_look(0, look, 4), "the same look is no edit");
        assert_eq!(memos.items[0].edited, 3);
        save(&paths, &memos).unwrap();
        let Ok(Value::Object(data)) = jsonio::read_json(&paths.app_file(FILE)) else { panic!("written") };
        let Some(Value::Array(list)) = field(&data, "zettel") else { panic!("memos") };
        let entry = list[0].as_object().unwrap();
        assert_eq!(field(entry, "text").and_then(Value::as_str), Some("Einkauf\nTitanium\nGold"));
        assert!(field(entry, LOOK_KEY).is_some());
        assert_eq!(load(&paths), memos);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A memo over the game keeps its id, the switch and its place in the file; one that never stood there is
    /// written without them, and a second memo with an id that stands above already loses it.
    #[test]
    fn id_over_the_game_and_place_are_kept_and_only_where_they_are_set() {
        let (paths, dir) = paths_in("ueber-spiel");
        let mut memos = Memos::default();
        memos.add(1);
        memos.set_text(0, "nur Seite", 2);
        memos.add(3);
        memos.set_text(0, "über dem Spiel", 4);
        assert_eq!(memos.ensure_id(0), Some(1));
        assert_eq!(memos.ensure_id(0), Some(1), "an id stays");
        assert_eq!(memos.ensure_id(7), None);
        memos.items[0].over_game = true;
        memos.items[0].place = Some(Rect::new(-1900, 40, 320, 260));
        save(&paths, &memos).unwrap();
        let text = std::fs::read_to_string(paths.app_file(FILE)).unwrap();
        assert_eq!(text.matches("\"id\"").count(), 1, "{text}");
        assert_eq!(text.matches("ueber_spiel").count(), 1, "{text}");
        assert_eq!(load(&paths), memos);
        assert_eq!(load(&paths).over_game().map(|m| m.id).collect::<Vec<_>>(), [1]);
        std::fs::write(
            paths.app_file(FILE),
            r#"{"zettel": [{"text": "a", "id": 4, "ueber_spiel": true, "lage": {"x": 5, "y": 6, "b": 10, "h": 10}},
            {"text": "b", "id": 4, "ueber_spiel": true}, {"text": "c", "lage": {"x": 1}}]}"#,
        )
        .unwrap();
        let read = load(&paths);
        assert_eq!(
            read.items.iter().map(|m| (m.id, m.over_game)).collect::<Vec<_>>(),
            [(4, true), (0, false), (0, false)]
        );
        assert_eq!(read.items[0].place, Some(Rect::new(5, 6, MIN_SIZE.0, MIN_SIZE.1)), "never smaller than the least");
        assert_eq!(read.items[2].place, None, "a place with parts missing is no place");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Paper and opacity are kept only where they differ from yellow and opaque; an opacity below the least step
    /// is the least step, the steps go down and round about.
    #[test]
    fn paper_and_opacity_are_kept_and_the_steps_go_round() {
        let (paths, dir) = paths_in("papier");
        let mut memos = Memos::default();
        memos.add(1);
        memos.add(2);
        memos.items[0].color = Color::Blue;
        memos.items[0].opacity = 55;
        save(&paths, &memos).unwrap();
        let text = std::fs::read_to_string(paths.app_file(FILE)).unwrap();
        assert_eq!((text.matches("farbe").count(), text.matches("deckkraft").count()), (1, 1), "{text}");
        assert_eq!(load(&paths), memos);
        std::fs::write(paths.app_file(FILE), r#"{"zettel": [{"text": "a", "deckkraft": 3, "farbe": "türkis"}]}"#)
            .unwrap();
        let read = load(&paths);
        assert_eq!((read.items[0].opacity, read.items[0].color), (40, Color::Yellow));
        assert_eq!([100, 85, 70, 55, 40].map(next_opacity), [85, 70, 55, 40, 100]);
        assert_eq!(Color::Violet.next(), Color::Yellow);
        for color in Color::ALL {
            assert_eq!(Color::from_saved(color.saved()), color);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The ink on every paper reads: a contrast of at least 7 (AAA) between the dark ink and each paper.
    #[test]
    fn the_ink_reads_on_every_paper() {
        fn lum(c: [u8; 3]) -> f64 {
            let f = |v: u8| {
                let v = f64::from(v) / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
        }
        for color in Color::ALL {
            let (a, b) = (lum(color.paper()), lum(INK));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(ratio >= 7.0, "{color:?}: {ratio:.2}");
        }
    }

    /// The overlay changes a memo while the main window holds its own copy: the main window takes the change over
    /// unless it changed the same memo itself, and an update keeps what the other side wrote.
    #[test]
    fn the_part_the_overlay_changed_is_taken_over_unless_it_was_changed_here() {
        let (paths, dir) = paths_in("zwei-seiten");
        let mut mine = Memos::default();
        for text in ["eins", "zwei"] {
            mine.add(1);
            mine.set_text(0, text, 1);
            mine.ensure_id(0);
        }
        save(&paths, &mine).unwrap();
        let (two, one) = (mine.items[0].id, mine.items[1].id);
        update(&paths, |file| {
            let memo = file.by_id_mut(two).unwrap();
            memo.edit("zwei vom Overlay", None, None, 5);
            memo.place = Some(Rect::new(10, 10, 300, 200));
            file.by_id_mut(one).unwrap().over_game = true;
        })
        .unwrap();
        mine.by_id_mut(one).unwrap().edit("eins hier getippt", None, None, 6);
        mine.take_from_file(&load(&paths), |id| id == one);
        assert_eq!(mine.by_id(two).unwrap().text, "zwei vom Overlay");
        assert_eq!(mine.by_id(two).unwrap().place, Some(Rect::new(10, 10, 300, 200)));
        assert_eq!(mine.by_id(one).unwrap().text, "eins hier getippt", "changed here: stays");
        assert!(!mine.by_id(one).unwrap().over_game, "the whole memo stays as it is here");
        // Nothing changed: nothing is written.
        let stamp = std::fs::metadata(paths.app_file(FILE)).unwrap().modified().unwrap();
        update(&paths, |_| ()).unwrap();
        assert_eq!(std::fs::metadata(paths.app_file(FILE)).unwrap().modified().unwrap(), stamp);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file that cannot be read now is not written over; a damaged one is kept beside before it is replaced.
    #[test]
    fn a_file_that_cannot_be_read_is_not_replaced_and_a_damaged_one_is_kept() {
        let (paths, dir) = paths_in("unlesbar");
        let target = paths.app_file(FILE);
        std::fs::create_dir_all(&target).unwrap();
        assert!(update(&paths, |memos| memos.add(1)).is_err(), "nothing is written over what cannot be read");
        std::fs::remove_dir_all(&target).unwrap();
        std::fs::write(&target, "{\"zettel\": [kaputt").unwrap();
        update(&paths, |memos| memos.add(1)).unwrap();
        assert_eq!(std::fs::read_to_string(format!("{target}.defekt")).unwrap(), "{\"zettel\": [kaputt");
        assert_eq!(load(&paths).items.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_window_let_go_stands_with_its_head_under_the_pointer_and_first_places_step_down() {
        assert_eq!(dropped_at(1000, 500, None), Rect::new(1000 - FIRST_SIZE.0 / 2, 488, FIRST_SIZE.0, FIRST_SIZE.1));
        assert_eq!(dropped_at(0, 0, Some(Rect::new(9, 9, 400, 50))), Rect::new(-200, -12, 400, MIN_SIZE.1));
        let work = Rect::new(0, 0, 1920, 1040);
        let (a, b) = (first_place(0, work), first_place(1, work));
        assert_eq!((b.x - a.x, b.y - a.y), (32, 32));
        assert_eq!(first_place(8, work), a, "after eight it begins again");
        let small = Rect::new(0, 0, 300, 200);
        assert!(small.holds(first_place(3, small)));
    }

    /// The notes of an old sticky-note file become memos on top, once: text first, then the points as a bulleted
    /// list with the ticked ones struck through; empty notes go.
    #[test]
    fn old_sticky_notes_are_taken_over_once_as_memos() {
        let (paths, dir) = paths_in("haftzettel");
        assert_eq!(take_over_old_stickies(&paths), 0, "no old file: nothing");
        let mut memos = Memos::default();
        memos.add(1);
        memos.set_text(0, "schon da", 1);
        save(&paths, &memos).unwrap();
        std::fs::write(
            paths.app_file(OLD_STICKIES),
            r#"{"format": 1, "zettel": [
            {"id": 1, "farbe": "blau", "art": "text", "text": "Einkauf\n", "punkte": [{"text": "Titanium", "erledigt": true}, {"text": "Gold", "erledigt": false}, {"text": " "}]},
            {"id": 2, "text": "  ", "punkte": []},
            {"id": 3, "art": "liste", "text": "", "punkte": [{"text": "Erz"}]}]}"#,
        )
        .unwrap();
        assert_eq!(take_over_old_stickies(&paths), 2);
        let read = load(&paths);
        assert_eq!(
            read.items.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(),
            ["Einkauf\nTitanium\nGold", "Erz", "schon da"]
        );
        let first = &read.items[0].look;
        assert_eq!(
            (0..3).map(|l| first.line_kind(l)).collect::<Vec<_>>(),
            [format::LineKind::Plain, format::LineKind::Bullet, format::LineKind::Bullet]
        );
        assert!(first.all_have(8..16, format::STRIKE), "the ticked point is struck through");
        assert_eq!(first.style_at(17) & format::STRIKE, 0);
        assert_eq!(read.items[1].look.line_kind(0), format::LineKind::Bullet);
        assert_eq!((read.items[0].color, read.items[1].color), (Color::Blue, Color::Yellow), "the paper comes along");
        assert!(!std::path::Path::new(&paths.app_file(OLD_STICKIES)).exists(), "renamed");
        assert!(std::path::Path::new(&format!("{}.uebernommen", paths.app_file(OLD_STICKIES))).exists());
        assert_eq!(take_over_old_stickies(&paths), 0, "only once");
        assert_eq!(load(&paths).items.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A memo that shows its list keeps the kind and the points with their ticks in the file, beside its text; one
    /// that never was a list is written without them, and a file without them reads as text without points.
    #[test]
    fn kind_and_points_are_kept_beside_the_text_and_only_where_they_are_set() {
        let (paths, dir) = paths_in("liste");
        let mut memos = Memos::default();
        memos.add(1);
        memos.set_text(0, "nur Text", 2);
        memos.add(3);
        let memo = &mut memos.items[0];
        memo.edit("Einkauf", None, None, 3);
        assert!(memo.set_kind(Kind::List, 4));
        assert!(!memo.set_kind(Kind::List, 9), "the same kind is no edit");
        let points = vec![
            Point { text: "Titanium".into(), done: true },
            Point { text: "Gold\nund \"Erz\" \\ 🚀".into(), done: false },
        ];
        assert!(memo.set_points(points, 5));
        assert_eq!(memo.points[1].text, "Gold und \"Erz\" \\ 🚀", "a point is one line");
        assert!(!memo.set_points(memo.points.clone(), 9), "the same points are no edit");
        assert_eq!((memo.edited, memo.open_points(), memo.title()), (5, 1, "Titanium"));
        memo.set_kind(Kind::Text, 6);
        assert_eq!(memo.title(), "Einkauf", "as text the text names it; the points stay");
        memo.set_kind(Kind::List, 7);
        assert_eq!(memo.following(3), ["Gold und \"Erz\" \\ 🚀"], "a list goes on with its points");
        save(&paths, &memos).unwrap();
        let text = std::fs::read_to_string(paths.app_file(FILE)).unwrap();
        assert_eq!((text.matches("\"art\"").count(), text.matches("punkte").count()), (1, 1), "{text}");
        assert_eq!(load(&paths), memos);
        std::fs::write(
            paths.app_file(FILE),
            r#"{"zettel": [{"text": "alt"}, {"text": "", "art": "liste", "punkte": [{"text": "a", "erledigt": true}, 5, {"erledigt": "ja"}]}]}"#,
        )
        .unwrap();
        let read = load(&paths);
        assert_eq!((read.items[0].kind, read.items[0].points.len()), (Kind::Text, 0), "an old memo is text");
        assert_eq!(read.items[1].kind, Kind::List);
        assert_eq!(read.items[1].points, [Point { text: "a".into(), done: true }, Point::default()]);
        assert_eq!(Kind::from_saved("irgendwas"), Kind::Text);
        assert_eq!(Kind::Text.other(), Kind::List);
        let mut long = Memo::default();
        long.set_points(vec![Point { text: "x".repeat(MAX_POINT + 9), done: false }; MAX_POINTS + 3], 1);
        assert_eq!((long.points.len(), long.points[0].text.chars().count()), (MAX_POINTS, MAX_POINT));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The overlay ticks a point while the main window holds its own copy: the main window takes the tick over.
    #[test]
    fn a_tick_set_over_the_game_reaches_the_other_side() {
        let mut page = Memos::default();
        page.add(1);
        page.ensure_id(0);
        page.items[0].set_points(vec![Point { text: "Erz".into(), done: false }], 1);
        let mut overlay = page.clone();
        let id = page.items[0].id;
        let mut ticked = overlay.items[0].points.clone();
        ticked[0].done = true;
        overlay.by_id_mut(id).unwrap().set_points(ticked, 2);
        overlay.by_id_mut(id).unwrap().set_kind(Kind::List, 2);
        page.take_from_file(&overlay, |_| false);
        assert!(page.items[0].points[0].done);
        assert_eq!(page.items[0].kind, Kind::List);
    }

    #[test]
    fn a_locked_folder_is_an_error_and_leaves_no_file() {
        let (paths, dir) = paths_in("gesperrt");
        crate::writeguard::deny(true);
        let written = save(&paths, &Memos { items: vec![Memo { text: "x".into(), edited: 1, ..Default::default() }] });
        crate::writeguard::deny(false);
        assert!(written.is_err());
        assert!(!std::path::Path::new(&paths.app_file(FILE)).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
