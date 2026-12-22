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

//! What VerseKit remembers about the bindings, beside the copies of [`crate::joysticks_carry`]: the state the player
//! asked to keep and how the file differs from it, what the factory setting of the game said before its last patch,
//! which keys that changed, and that the player was told. Plus the two small ways back: taking the last carry-over
//! back, and moving the lines of one stick number to another.
//!
//! ⚠ The memory is a file of VerseKit's data folder; the game's file is only written over
//! [`crate::joysticks_write`] (a copy first, never while the game runs).

use crate::controls::{Profile, default_bindings};
use crate::joystick_order::{Shift, rewrite_text};
use crate::joysticks_carry::{self as carry, Gap, Held, Kind};
use crate::joysticks_write::{self, Done, Failure};
use crate::jsonio::{self, Value};
use crate::paths::Paths;

/// The file in the data folder.
pub const FILE: &str = "steuerung_gedaechtnis.json";
/// The format of that file.
pub const FORMAT: i64 = 1;

/// The state the player asked to keep.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Remembered {
    /// When it was kept, as the page writes a date.
    pub stamp: String,
    pub held: Vec<Held>,
}

/// What is kept of one channel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Channel {
    pub name: String,
    pub remembered: Option<Remembered>,
    /// The archive the factory setting `factory` was read from.
    pub mark: String,
    /// The factory setting of the game at the last look, and the one before the archive was another one.
    pub factory: Vec<Held>,
    pub before: Vec<Held>,
    /// The archive the player was last told about.
    pub told: String,
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

/// Everything kept.
pub fn channels(paths: &Paths) -> Vec<Channel> {
    let Some(Value::Object(list)) = jsonio::load_json(&paths.app_file(FILE), None, "steuerung_gedaechtnis.load")
        .and_then(|value| value.get("kanaele").cloned())
    else {
        return Vec::new();
    };
    list.iter()
        .map(|(name, entry)| Channel {
            name: name.clone(),
            remembered: entry
                .get("gemerkt")
                .map(|kept| Remembered { stamp: text(kept, "stand"), held: carry::held_list(kept.get("belegung")) }),
            mark: text(entry, "marke"),
            factory: carry::held_list(entry.get("werk")),
            before: carry::held_list(entry.get("werk_davor")),
            told: text(entry, "gemeldet"),
        })
        .collect()
}

/// What is kept of the channel `name`; empty where nothing is.
pub fn channel(paths: &Paths, name: &str) -> Channel {
    channels(paths)
        .into_iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| Channel { name: name.to_string(), ..Channel::default() })
}

/// Writes `entry` in the place of the one of its name. Returns whether the file was written.
fn store(paths: &Paths, entry: Channel) -> bool {
    let mut all = channels(paths);
    match all.iter_mut().find(|c| c.name == entry.name) {
        Some(there) => *there = entry,
        None => all.push(entry),
    }
    let list = all
        .iter()
        .map(|c| {
            let mut fields = vec![
                ("marke".to_string(), Value::str(c.mark.as_str())),
                ("werk".to_string(), carry::held_value(&c.factory)),
                ("werk_davor".to_string(), carry::held_value(&c.before)),
                ("gemeldet".to_string(), Value::str(c.told.as_str())),
            ];
            if let Some(kept) = &c.remembered {
                let value = Value::Object(vec![
                    ("stand".into(), Value::str(kept.stamp.as_str())),
                    ("belegung".into(), carry::held_value(&kept.held)),
                ]);
                fields.push(("gemerkt".to_string(), value));
            }
            (c.name.clone(), Value::Object(fields))
        })
        .collect();
    let value = Value::Object(vec![("format".into(), Value::int(FORMAT)), ("kanaele".into(), Value::Object(list))]);
    jsonio::save_json(&paths.app_file(FILE), &value, 2, false).is_ok()
}

/// Keeps `held` as the state of the channel the player wants to compare with.
pub fn remember(paths: &Paths, name: &str, stamp: &str, held: Vec<Held>) -> bool {
    let mut entry = channel(paths, name);
    entry.remembered = Some(Remembered { stamp: stamp.to_string(), held });
    store(paths, entry)
}

/// The own bindings the file of the channel of these paths holds now.
///
/// # Errors
///
/// [`Failure::NoFile`] and the failures of reading.
pub fn own_now(paths: &Paths) -> Result<Vec<Held>, Failure> {
    Ok(carry::own_of_text(&joysticks_write::open(paths, None, None)?.text))
}

// ------------------------------------------------------------ the memory

/// How the file differs from the remembered state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Compare {
    /// Remembered lines the file does not hold (any more), or holds otherwise.
    pub gaps: Vec<Gap>,
    /// Lines the file holds that were not remembered, for actions that had none of this kind of device then.
    pub added: Vec<Held>,
    /// The own bindings the file holds (what the gaps are measured against).
    pub target: std::sync::Arc<[Held]>,
}

impl Compare {
    /// Whether the file is as it was remembered.
    pub fn same(&self) -> bool {
        self.gaps.is_empty() && self.added.is_empty()
    }
}

fn kind_of(line: &str) -> &str {
    &line[..line.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(0)]
}

/// `now` against the remembered lines `then`.
pub fn compare(then: &[Held], now: &[Held], profile: &Profile) -> Compare {
    let gaps = carry::diff(then, now, profile);
    let added = now
        .iter()
        .filter_map(|held| {
            let lines: Vec<String> = held
                .lines
                .iter()
                .filter(|line| {
                    !then.iter().any(|t| t.action == held.action && t.lines.iter().any(|l| kind_of(l) == kind_of(line)))
                })
                .cloned()
                .collect();
            (!lines.is_empty()).then(|| Held { lines, ..held.clone() })
        })
        .collect();
    Compare { gaps, added, target: now.to_vec().into() }
}

// ------------------------------------------------------ the factory setting

/// The factory setting of `profile` in the shape of the own bindings (only the actions the game names).
pub fn factory_of(profile: &Profile) -> Vec<Held> {
    let mut out: Vec<Held> = Vec::new();
    for (device, entries) in default_bindings(profile) {
        for entry in entries {
            let line = format!("{device}_{}", entry.input);
            match out.iter_mut().find(|h| h.action == entry.action) {
                Some(held) => held.lines.push(line),
                None => {
                    let group = profile.groups.get(&entry.action).cloned().unwrap_or_default();
                    out.push(Held { action: entry.action, group, lines: vec![line], extras: Vec::new() });
                }
            }
        }
    }
    // By name: the order of the setting follows the keys, and a moved key would reorder what is kept.
    out.sort_by(|a, b| a.action.cmp(&b.action));
    out
}

/// Keeps the factory setting of the archive `mark`; where the archive is another one and the setting with it, the one
/// of before stays kept.
pub fn keep_factory(paths: &Paths, name: &str, mark: &str, factory: &[Held]) {
    let mut entry = channel(paths, name);
    if mark.is_empty() || factory.is_empty() || entry.mark == mark {
        return;
    }
    if !entry.factory.is_empty() && entry.factory != factory {
        entry.before = std::mem::take(&mut entry.factory);
    }
    entry.mark = mark.to_string();
    entry.factory = factory.to_vec();
    store(paths, entry);
}

/// A factory key that is another one than before, for an action the player has no own line of this device for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    pub action: String,
    pub group: String,
    /// The line of before (`kb1_f`).
    pub old: String,
    /// The line of now; empty where the action has none of this device any more.
    pub new: String,
    /// The own action that holds the new key too.
    pub new_taken: Option<String>,
    /// The action that holds the old key now: the player's own binding, or the new factory setting.
    pub old_taken: Option<String>,
    /// Whether the one holding the old key is the player's own binding: then it is not written over.
    pub old_own: bool,
}

impl Changed {
    /// Whether the old key can be put back as an own binding.
    pub fn keepable(&self) -> bool {
        !self.old_own
    }

    /// The gap that puts the old key back (see [`carry::restore`]).
    pub fn as_gap(&self) -> Gap {
        Gap {
            action: self.action.clone(),
            to: self.group.clone(),
            kind: Kind::Different,
            wanted: vec![self.old.clone()],
            now: if self.new.is_empty() { Vec::new() } else { vec![self.new.clone()] },
            conflicts: self
                .old_taken
                .iter()
                .filter(|_| self.old_own)
                .map(|other| (self.old.clone(), other.clone()))
                .collect(),
            spare: Vec::new(),
            extras: Vec::new(),
        }
    }
}

/// The factory keys of `then` that are others in `profile`, as far as they reach the player: an action with an own
/// line of the same kind of device (`own`) keeps that line whatever the factory setting says.
pub fn factory_changes(then: &[Held], own: &[Held], profile: &Profile) -> Vec<Changed> {
    let now = factory_of(profile);
    let holder = |list: &[Held], action: &str, line: &str| {
        list.iter().find(|h| h.action != action && h.lines.iter().any(|l| l == line)).map(|h| h.action.clone())
    };
    let mut out = Vec::new();
    for before in then {
        // An action the game has dropped has nothing to put a key on.
        if !profile.homes.contains_key(&before.action) {
            continue;
        }
        let after = now.iter().find(|h| h.action == before.action);
        for old in &before.lines {
            let kind = kind_of(old);
            if after.is_some_and(|h| h.lines.iter().any(|l| l == old)) {
                continue;
            }
            if own.iter().any(|h| h.action == before.action && h.lines.iter().any(|l| kind_of(l) == kind)) {
                continue;
            }
            let new = after.and_then(|h| h.lines.iter().find(|l| kind_of(l) == kind)).cloned().unwrap_or_default();
            let new_taken = holder(own, &before.action, &new);
            let own_old = holder(own, &before.action, old);
            let old_own = own_old.is_some();
            let old_taken = own_old.or_else(|| holder(&now, &before.action, old));
            out.push(Changed {
                action: before.action.clone(),
                group: profile.home_for(&before.action, &before.group),
                old: old.clone(),
                new,
                new_taken,
                old_taken,
                old_own,
            });
        }
    }
    out
}

// ------------------------------------------------------------ the one look

/// What the memory says about the channel the game of these paths follows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub channel: String,
    /// The archive of the channel.
    pub mark: String,
    /// When the remembered state was kept, and how the file differs from it.
    pub remembered: Option<(String, Compare)>,
    pub changes: Vec<Changed>,
    /// The channel the factory setting of before is taken from; empty for this channel before its last patch.
    pub against: String,
}

/// The name of the channel the game of these paths follows.
pub fn channel_name(paths: &Paths) -> String {
    let folder = paths.game_folder().unwrap_or_default();
    paths
        .installed_channels()
        .into_iter()
        .find(|(_, f, _)| *f == folder)
        .map_or_else(|| "LIVE".to_string(), |(name, _, _)| name)
}

/// Looks at the channel of `paths`: keeps the factory setting of its archive (`mark`) and says which factory keys are
/// others than before (before the last patch, else those of LIVE) and how the file differs from the remembered state.
/// `None` without a factory setting.
pub fn look(paths: &Paths, profile: &Profile, mark: &str) -> Option<Found> {
    if profile.is_empty() {
        return None;
    }
    let name = channel_name(paths);
    let own = joysticks_write::open(paths, None, None).ok().map(|read| carry::own_of_text(&read.text));
    keep_factory(paths, &name, mark, &factory_of(profile));
    let entry = channel(paths, &name);
    let (then, against) = if entry.before.is_empty() && name != "LIVE" {
        (channel(paths, "LIVE").factory, "LIVE".to_string())
    } else {
        (entry.before, String::new())
    };
    // Without a file that can be read nothing is known about the own keys: nothing is said about them.
    let changes = own.as_ref().map_or_else(Vec::new, |own| factory_changes(&then, own, profile));
    let remembered =
        entry.remembered.zip(own.as_ref()).map(|(kept, own)| (kept.stamp, compare(&kept.held, own, profile)));
    Some(Found { channel: name, mark: mark.to_string(), remembered, changes, against })
}

// ------------------------------------------------------------ the reminder

/// Whether the player has not yet been told about the archive `mark`.
pub fn untold(paths: &Paths, name: &str, mark: &str) -> bool {
    !mark.is_empty() && channel(paths, name).told != mark
}

/// Remembers that the player was told about the archive `mark`: they are not told again until the next patch.
pub fn told(paths: &Paths, name: &str, mark: &str) -> bool {
    let mut entry = channel(paths, name);
    entry.told = mark.to_string();
    store(paths, entry)
}

// ------------------------------------------------------------ the way back

/// The last change of the binding file, so that it can be taken back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undo {
    path: String,
    /// The file as the change left it: a file changed since is not written over.
    after: Vec<u8>,
    backup: String,
}

impl Undo {
    /// The way back for what `done` has just written; `None` where there was no file to copy.
    pub fn after(paths: &Paths, done: &Done, file: Option<&str>, folder: Option<&str>) -> Option<Undo> {
        let path = file.map(str::to_string).or_else(|| crate::joysticks::actionmaps_path(paths, folder))?;
        let after = std::fs::read(&path).ok()?;
        Some(Undo { path, after, backup: done.backup.clone()? })
    }

    /// Writes the copy of before back (with a copy of what stands there now).
    ///
    /// # Errors
    ///
    /// [`Failure::Changed`] where the file was written since, [`Failure::Unreadable`] where the copy is gone, and the
    /// failures of writing (among them that the game is not quiet).
    pub fn run(&self, paths: &Paths) -> Result<(), Failure> {
        if std::fs::read(&self.path).map_err(|_| Failure::Unreadable)? != self.after {
            return Err(Failure::Changed);
        }
        let before = std::fs::read(&self.backup).map_err(|_| Failure::Unreadable)?;
        crate::game_files::write(paths, &self.path, &before).map_err(Failure::Write)?;
        Ok(())
    }
}

// ------------------------------------------------------------ js numbers

/// The text with the lines of stick number `a` on `b` and those of `b` on `a`. The heads of the sticks stay: curves
/// and dead zones belong to the physical stick. Gives the new text and how many lines moved.
///
/// # Errors
///
/// [`Failure::Nothing`] with the same number twice or no line on either, and the failures of reading.
pub fn swap_numbers_text(text: &str, a: i64, b: i64) -> Result<(String, usize), Failure> {
    if a == b {
        return Err(Failure::Nothing);
    }
    let shift = |from, to| Shift { id: String::new(), name: String::new(), from, to, bindings: 0 };
    let (new, moved) = rewrite_text(text, &[shift(a, b), shift(b, a)])?;
    if moved == 0 {
        return Err(Failure::Nothing);
    }
    Ok((new, moved))
}

/// [`swap_numbers_text`] for the file: with a copy first, and only while the game is quiet.
///
/// # Errors
///
/// [`Failure::NoFile`] and the refusals of [`swap_numbers_text`] and of the writing.
pub fn swap_numbers(paths: &Paths, a: i64, b: i64, file: Option<&str>, folder: Option<&str>) -> Result<Done, Failure> {
    let read = joysticks_write::open(paths, file, folder)?;
    let (new, moved) = swap_numbers_text(&read.text, a, b)?;
    joysticks_write::commit(paths, &read, &new, moved)
}

#[cfg(test)]
mod tests;
