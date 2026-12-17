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

//! The own bindings of one binding file against another place: what is missing in the file of a channel, what stands
//! on other keys there, and what the game has dropped altogether, with the way to put it back.
//!
//! ⚠ A patch may drop the own bindings of the file (5.0 moved the doors and ports to `seat_general` and the PTU file
//! held none of them, neither in the old group nor in the new one) or change them. The place to take them from is the
//! file of another channel (LIVE, before its patch) or the copy VerseKit kept of the bindings of the channel. What is
//! put back goes into the `actionmap` the factory setting of the target names for the action, whichever it stood in
//! before; the kinds of device (keyboard, stick, mouse, pad) stay what they were. A key another action holds in the
//! target is shown as a conflict and not written over. The file gets a copy first ([`joysticks_write::commit`]) and
//! is written only while the game is quiet.

use std::collections::BTreeSet;

use crate::controls::Profile;
use crate::jsonio::{self, Value};
use crate::joysticks::bindings_from_text;
use crate::joysticks_write::{self, Done, Failure, bind_action_text};
use crate::paths::Paths;

/// The file with what was kept of the bindings of the channels, in the data folder.
pub const KEEP_FILE: &str = "steuerung_sicherung.json";
/// The format of that file.
pub const KEEP_FORMAT: i64 = 2;

/// The lines of one action in one `actionmap`: each with its device (`kb1_lalt+o`, `js2_button10`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub action: String,
    pub group: String,
    pub lines: Vec<String>,
}

/// The input of a line without its device (`lalt+o`); empty for a binding the player emptied.
fn input_of(line: &str) -> &str {
    joysticks_write::prefix_pattern().captures(line).map_or("", |hit| &line[hit.get(0).map_or(0, |m| m.end())..])
}

/// The device of a line (`kb1`).
fn device_of(line: &str) -> Option<String> {
    joysticks_write::prefix_pattern().captures(line).map(|hit| format!("{}{}", &hit[1], &hit[2]))
}

/// The kind of device of a line (`kb`).
fn kind_of(line: &str) -> Option<String> {
    joysticks_write::prefix_pattern().captures(line).map(|hit| hit[1].to_string())
}

/// Every own binding of a binding file as it stands: per action and `actionmap` the lines with an input. A binding the
/// player emptied has nothing to put back and is left out.
pub fn own_of_text(text: &str) -> Vec<Held> {
    let mut out: Vec<Held> = Vec::new();
    for (device, list) in bindings_from_text(text) {
        for binding in list.into_iter().filter(|b| !b.input.trim().is_empty()) {
            let line = format!("{device}_{}", binding.input);
            match out.iter_mut().find(|h| h.action == binding.action && h.group == binding.section) {
                Some(held) => {
                    if !held.lines.contains(&line) {
                        held.lines.push(line);
                    }
                }
                None => out.push(Held { action: binding.action, group: binding.section, lines: vec![line] }),
            }
        }
    }
    out
}

/// How the lines of an action differ from the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The target holds no line of this kind of device for the action.
    Missing,
    /// The target holds another line of this kind of device.
    Different,
    /// The same input stands on another number of the same kind of device (two sticks that changed places).
    Renumbered,
    /// The game has no such action any more: there is nothing to put it on.
    Gone,
}

/// One action whose own lines are not (all) in the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub action: String,
    /// The `actionmap` the lines go into: the one the factory setting of the target names.
    pub to: String,
    pub kind: Kind,
    /// The lines to put back (the ones the target does not hold as they are).
    pub wanted: Vec<String>,
    /// What the target holds of the action now (in the group it is read from).
    pub now: Vec<String>,
    /// Lines of `wanted` the target holds for another action: (line, that action).
    pub conflicts: Vec<(String, String)>,
}

impl Gap {
    /// Whether the line can be put back without a question: nothing else holds its key.
    pub fn free(&self) -> bool {
        self.conflicts.is_empty()
    }

    /// Whether a click can put this back at all.
    pub fn restorable(&self) -> bool {
        self.kind != Kind::Gone && !self.wanted.is_empty()
    }

    /// Whether it counts as a lost binding ([`Kind::Missing`], [`Kind::Different`]).
    pub fn lost(&self) -> bool {
        matches!(self.kind, Kind::Missing | Kind::Different)
    }
}

/// The gaps of `target` against `source`, in the order of the source.
pub fn diff(source: &[Held], target: &[Held], profile: &Profile) -> Vec<Gap> {
    let mut out: Vec<Gap> = Vec::new();
    for held in source {
        if held.lines.is_empty() {
            continue;
        }
        let known = profile.homes.contains_key(&held.action);
        let to = profile.home_for(&held.action, &held.group);
        let have: Vec<&String> =
            target.iter().filter(|t| t.action == held.action && t.group == to).flat_map(|t| &t.lines).collect();
        let mut wanted = Vec::new();
        let mut now: Vec<String> = Vec::new();
        let mut kind = Kind::Missing;
        let mut renumbered = true;
        for line in &held.lines {
            if have.contains(&line) {
                continue;
            }
            let (Some(k), input) = (kind_of(line), input_of(line)) else { continue };
            let same_kind: Vec<&&String> = have.iter().filter(|h| kind_of(h).as_deref() == Some(k.as_str())).collect();
            let moved_number = same_kind.iter().any(|h| input_of(h) == input);
            if moved_number {
                // The same key stands there on another device number; the other one stays as it is.
                renumbered &= true;
            } else {
                renumbered = false;
                if !same_kind.is_empty() {
                    kind = Kind::Different;
                    for h in &same_kind {
                        if !now.contains(h) {
                            now.push((**h).clone());
                        }
                    }
                }
            }
            wanted.push(line.clone());
        }
        if wanted.is_empty() {
            continue;
        }
        if renumbered {
            kind = Kind::Renumbered;
        }
        if !known && !profile.is_empty() {
            kind = Kind::Gone;
        }
        let conflicts = wanted
            .iter()
            .filter_map(|line| {
                target
                    .iter()
                    .filter(|t| t.action != held.action)
                    .find(|t| t.lines.iter().any(|other| other == line))
                    .map(|t| (line.clone(), t.action.clone()))
            })
            .collect();
        let now = if now.is_empty() { have.iter().map(|h| (*h).clone()).collect() } else { now };
        out.push(Gap { action: held.action.clone(), to, kind, wanted, now, conflicts });
    }
    out
}

/// How many lines the gaps would put back (the lost ones).
pub fn count(gaps: &[Gap]) -> usize {
    gaps.iter().filter(|g| g.lost() && g.restorable()).map(|g| g.wanted.len()).sum()
}

/// The text with the lines of `gaps` written into the `actionmap` each names: a line of the same kind of device the
/// action holds there is replaced, a line whose key another action holds is left out. Gives the new text and how many
/// lines were written.
///
/// # Errors
///
/// The failures of [`bind_action_text`].
pub fn restore_text(text: &str, gaps: &[&Gap]) -> Result<(String, usize), Failure> {
    let mut out = text.to_string();
    let mut written = 0;
    for gap in gaps.iter().filter(|g| g.restorable()) {
        for line in &gap.wanted {
            if gap.conflicts.iter().any(|(held, _)| held == line) {
                continue;
            }
            let (Some(device), input) = (device_of(line), input_of(line)) else { continue };
            out = bind_action_text(&out, &gap.action, &gap.to, &device, input)?;
            written += 1;
        }
    }
    Ok((out, written))
}

/// The gaps of the binding file of the channel (of `file` or `folder`, else the newest of the followed channel)
/// against `source`, without writing.
///
/// # Errors
///
/// [`Failure::NoFile`] and the failures of reading.
pub fn plan(
    paths: &Paths,
    profile: &Profile,
    source: &[Held],
    file: Option<&str>,
    folder: Option<&str>,
) -> Result<Vec<Gap>, Failure> {
    if profile.is_empty() {
        return Err(Failure::Nothing);
    }
    let read = joysticks_write::open(paths, file, folder)?;
    Ok(diff(source, &own_of_text(&read.text), profile))
}

/// [`restore_text`] written to the file, with a copy first; gives how many lines were written.
///
/// # Errors
///
/// [`Failure::Same`] where nothing would change; the failures of reading and writing (among them that the game is
/// not quiet).
pub fn restore(
    paths: &Paths,
    gaps: &[&Gap],
    file: Option<&str>,
    folder: Option<&str>,
) -> Result<(Done, usize), Failure> {
    let read = joysticks_write::open(paths, file, folder)?;
    let (new, written) = restore_text(&read.text, gaps)?;
    if written == 0 {
        return Err(Failure::Same);
    }
    let done = joysticks_write::commit(paths, &read, &new, written)?;
    Ok((done, written))
}

// ------------------------------------------------------------------- the copy

/// What VerseKit kept of the own bindings of one channel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub channel: String,
    /// What the archive of the channel and its file were like at the last keeping: nothing is read again while it holds.
    pub mark: String,
    pub stamp: String,
    /// The bindings as the file held them at the last look.
    pub now: Vec<Held>,
    /// The bindings of the look before the archive of the channel was another one (the patch): kept, never thinned.
    pub before: Vec<Held>,
}

fn text_list(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn held_list(value: Option<&Value>) -> Vec<Held> {
    match value {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| {
                Some(Held {
                    action: item.get("aktion")?.as_str()?.to_string(),
                    group: item.get("gruppe")?.as_str()?.to_string(),
                    lines: text_list(item.get("linien")),
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn held_value(list: &[Held]) -> Value {
    Value::Array(
        list.iter()
            .map(|h| {
                Value::Object(vec![
                    ("aktion".into(), Value::str(h.action.as_str())),
                    ("gruppe".into(), Value::str(h.group.as_str())),
                    ("linien".into(), Value::Array(h.lines.iter().map(|l| Value::str(l.as_str())).collect())),
                ])
            })
            .collect(),
    )
}

/// Everything kept, one entry per channel.
pub fn kept(paths: &Paths) -> Vec<Kept> {
    let Some(Value::Object(channels)) = jsonio::load_json(&paths.app_file(KEEP_FILE), None, "steuerung_sicherung.load")
        .and_then(|value| value.get("kanaele").cloned())
    else {
        return Vec::new();
    };
    channels
        .iter()
        .map(|(channel, entry)| Kept {
            channel: channel.clone(),
            mark: entry.get("marke").and_then(Value::as_str).unwrap_or("").to_string(),
            stamp: entry.get("stand").and_then(Value::as_str).unwrap_or("").to_string(),
            now: held_list(entry.get("jetzt")),
            before: held_list(entry.get("davor")),
        })
        .collect()
}

/// `into` with the lines of `more` added where they are not in it yet.
fn merged(into: &mut Vec<Held>, more: &[Held]) {
    for item in more {
        match into.iter_mut().find(|h| h.action == item.action && h.group == item.group) {
            Some(there) => {
                for line in &item.lines {
                    if !there.lines.contains(line) {
                        there.lines.push(line.clone());
                    }
                }
            }
            None => into.push(item.clone()),
        }
    }
}

/// Keeps the bindings the file of `channel` holds now. Where the archive of the channel is another one than at the
/// last keeping (a patch), what was kept before moves to what stays kept from before the patch: that is merged, never
/// thinned. Returns whether the file was written.
pub fn remember(paths: &Paths, channel: &str, mark: &str, stamp: &str, own: Vec<Held>) -> bool {
    let mut all = kept(paths);
    let index = match all.iter().position(|k| k.channel == channel) {
        Some(i) => i,
        None => {
            all.push(Kept { channel: channel.to_string(), ..Kept::default() });
            all.len() - 1
        }
    };
    let entry = &mut all[index];
    if !entry.mark.is_empty() && entry.mark != mark {
        let old = std::mem::take(&mut entry.now);
        merged(&mut entry.before, &old);
    }
    entry.mark = mark.to_string();
    entry.stamp = stamp.to_string();
    entry.now = own;
    let channels = all
        .iter()
        .map(|k| {
            (
                k.channel.clone(),
                Value::Object(vec![
                    ("marke".into(), Value::str(k.mark.as_str())),
                    ("stand".into(), Value::str(k.stamp.as_str())),
                    ("jetzt".into(), held_value(&k.now)),
                    ("davor".into(), held_value(&k.before)),
                ]),
            )
        })
        .collect();
    let value = Value::Object(vec![
        ("format".into(), Value::int(KEEP_FORMAT)),
        ("kanaele".into(), Value::Object(channels)),
    ]);
    jsonio::save_json(&paths.app_file(KEEP_FILE), &value, 2, false).is_ok()
}

// ----------------------------------------------------------------- the look

/// What the factory settings of the installed channels say, as the look needs them.
pub struct Factory<'a> {
    /// The factory setting of the channel the game of these paths follows.
    pub own: &'a Profile,
    /// A short text that changes when the archive of a channel is another one (cheap, no reading of the archive).
    pub mark: &'a dyn Fn(&str) -> String,
}

/// A place the missing bindings can be taken from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Source {
    /// The channel, or the channel whose copy it is.
    pub channel: String,
    /// Whether it is the copy VerseKit kept and not the file of the channel.
    pub copy: bool,
    pub gaps: Vec<Gap>,
}

impl Source {
    /// Whether every lost line `other` would put back is put back by this one too.
    fn covers(&self, other: &Source) -> bool {
        other.gaps.iter().filter(|g| g.lost()).all(|want| {
            self.gaps.iter().any(|have| {
                have.action == want.action && have.to == want.to && want.wanted.iter().all(|l| have.wanted.contains(l))
            })
        })
    }

    /// How many lines are lost here.
    pub fn lost(&self) -> usize {
        count(&self.gaps)
    }
}

fn read_text(file: &str) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    Some(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

/// How the file looked at the keeping: its length and the second it was written.
fn stamp_of(file: &str) -> String {
    let meta = std::fs::metadata(file).ok();
    let seconds = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    format!("{}:{seconds}", meta.map_or(0, |m| m.len()))
}

/// Keeps the bindings of every installed channel ([`remember`]) where its file or archive is another one than at
/// the last keeping.
fn remember_all(paths: &Paths, channels: &[(String, String)], factory: &Factory<'_>) {
    let known = kept(paths);
    for (name, folder) in channels {
        let Some(file) = crate::joysticks::actionmaps_path(paths, Some(folder)) else { continue };
        let (stamp, mark) = (stamp_of(&file), (factory.mark)(folder));
        if known.iter().any(|k| k.channel == *name && k.stamp == stamp && k.mark == mark) {
            continue;
        }
        let Some(text) = read_text(&file) else { continue };
        // A file that cannot be read as bindings is not kept over a good copy.
        if joysticks_write::open(paths, Some(&file), None).is_err() {
            continue;
        }
        remember(paths, name, &mark, &stamp, own_of_text(&text));
    }
}

/// What can be put back into the file of the channel of these paths and from where: the other installed channels and
/// the copies VerseKit kept (what the channels held before their last patch, and what an uninstalled channel held); a
/// place whose lost lines another one puts back too is left out. Keeps the bindings of the channels on the way.
pub fn find(paths: &Paths, factory: &Factory<'_>) -> Vec<Source> {
    let profile = factory.own;
    if profile.is_empty() || crate::joysticks::actionmaps_path(paths, None).is_none() {
        return Vec::new();
    }
    let own_folder = paths.game_folder().unwrap_or_default();
    let channels: Vec<(String, String)> =
        paths.installed_channels().into_iter().filter(|(_, _, installed)| *installed).map(|(n, f, _)| (n, f)).collect();
    remember_all(paths, &channels, factory);
    let Ok(read) = joysticks_write::open(paths, None, None) else { return Vec::new() };
    let target = own_of_text(&read.text);
    let mut out: Vec<Source> = Vec::new();
    let mut add = |channel: &str, copy: bool, source: &[Held]| {
        let gaps = diff(source, &target, profile);
        let found = Source { channel: channel.to_string(), copy, gaps };
        if found.lost() > 0 && !out.iter().any(|known| known.covers(&found)) {
            out.push(found);
        }
    };
    for (name, folder) in channels.iter().filter(|(_, f)| *f != own_folder) {
        if let Some(text) = crate::joysticks::actionmaps_path(paths, Some(folder)).and_then(|file| read_text(&file)) {
            add(name, false, &own_of_text(&text));
        }
    }
    for entry in kept(paths) {
        add(&entry.channel, true, &entry.before);
        if !channels.iter().any(|(n, _)| *n == entry.channel) {
            add(&entry.channel, true, &entry.now);
        }
    }
    out
}

/// The names of the actions of the gaps, for a list.
pub fn actions_of(gaps: &[Gap]) -> BTreeSet<&str> {
    gaps.iter().map(|g| g.action.as_str()).collect()
}

#[cfg(test)]
mod tests;
