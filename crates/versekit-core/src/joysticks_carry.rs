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

use crate::controls::{self, Profile};
use crate::joysticks::{self, bindings_from_text};
use crate::joysticks_write::{self, Done, Failure, bind_action_text};
use crate::jsonio::{self, Value};
use crate::language::{Arg, tf};
use crate::paths::Paths;

/// The file with what was kept of the bindings of the channels, in the data folder.
pub const KEEP_FILE: &str = "steuerung_sicherung.json";
/// The format of that file.
pub const KEEP_FORMAT: i64 = 2;

/// The lines of one action in one `actionmap`: each with its device (`kb1_lalt+o`, `js2_button10`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub action: String,
    pub group: String,
    pub lines: Vec<String>,
    /// The attributes besides the input that lines carry (`activationMode="press"`): (line, attributes).
    pub extras: Vec<(String, Vec<(String, String)>)>,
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
    let extras = crate::joysticks_extra::of_text(text);
    for (device, list) in bindings_from_text(text) {
        for binding in list.into_iter().filter(|b| !b.input.trim().is_empty()) {
            let line = format!("{device}_{}", binding.input);
            let attrs = extras.get(&(binding.action.clone(), line.to_ascii_lowercase())).cloned();
            let at = match out.iter().position(|h| h.action == binding.action && h.group == binding.section) {
                Some(at) => at,
                None => {
                    out.push(Held { action: binding.action, group: binding.section, ..Held::default() });
                    out.len() - 1
                }
            };
            let held = &mut out[at];
            if !held.lines.contains(&line) {
                held.lines.push(line.clone());
            }
            if let Some(attrs) = attrs
                && !held.extras.iter().any(|(l, _)| *l == line)
            {
                held.extras.push((line, attrs));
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
    /// Lines of `wanted` the target holds for another action as it is now: (line, that action). What the same
    /// writing moves away is not looked at here; [`resolve`] does.
    pub conflicts: Vec<(String, String)>,
    /// Other lines of the same kind of device the source held for the action (in another group of the source that
    /// the game folded into the same group): the target holds one line of a kind only, so they are not offered.
    pub spare: Vec<String>,
    /// The attributes besides the input the source held on lines of `wanted` (`activationMode="press"`).
    pub extras: Vec<(String, Vec<(String, String)>)>,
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

/// How far down the list of preferences a group of the source stands: the ship groups first, since a line the game
/// folded together from several groups is taken from the group of the ship.
fn group_rank(group: &str) -> u8 {
    u8::from(!group.starts_with("spaceship"))
}

/// The gaps of `target` against `source`, in the order of the source.
///
/// ⚠ Source lines of one action that the game folds into one group now (5.0: the port locks stood in
/// `spaceship_general` and in `vehicle_general`, now both belong to `seat_general`) are one wish: the target holds one
/// line of a kind of device per action, so the action counts as there as soon as the target holds any of them. Else
/// the line of the ship group is wanted and the others are kept as [`Gap::spare`].
pub fn diff(source: &[Held], target: &[Held], profile: &Profile) -> Vec<Gap> {
    // One entry per action and group it goes into, in the order the source names them.
    let mut order: Vec<(&str, String)> = Vec::new();
    for held in source.iter().filter(|held| !held.lines.is_empty()) {
        let key = (held.action.as_str(), profile.home_for(&held.action, &held.group));
        if !order.contains(&key) {
            order.push(key);
        }
    }
    let mut out: Vec<Gap> = Vec::new();
    for (action, to) in order {
        let mut helds: Vec<&Held> = source
            .iter()
            .filter(|held| {
                held.action == action && !held.lines.is_empty() && profile.home_for(&held.action, &held.group) == to
            })
            .collect();
        helds.sort_by_key(|held| group_rank(&held.group));
        let mut lines: Vec<&String> = Vec::new();
        for line in helds.iter().flat_map(|held| &held.lines) {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        let known = profile.homes.contains_key(action);
        let have: Vec<&String> =
            target.iter().filter(|t| t.action == action && t.group == to).flat_map(|t| &t.lines).collect();
        let mut wanted = Vec::new();
        let mut spare: Vec<String> = Vec::new();
        let mut now: Vec<String> = Vec::new();
        let mut kind = Kind::Missing;
        let mut renumbered = true;
        let mut kinds: Vec<String> = Vec::new();
        for line in &lines {
            if let Some(k) = kind_of(line)
                && !kinds.contains(&k)
            {
                kinds.push(k);
            }
        }
        for k in kinds {
            let alternatives: Vec<&&String> =
                lines.iter().filter(|l| kind_of(l).as_deref() == Some(k.as_str())).collect();
            if alternatives.iter().any(|line| have.contains(*line)) {
                continue;
            }
            let same_kind: Vec<&&String> = have.iter().filter(|h| kind_of(h).as_deref() == Some(k.as_str())).collect();
            // The same key on another device number: the other number stays as it is.
            let moved = alternatives.iter().find(|line| same_kind.iter().any(|h| input_of(h) == input_of(line)));
            let chosen = moved.copied().unwrap_or(alternatives[0]);
            if moved.is_none() {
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
            wanted.push((*chosen).clone());
            spare.extend(alternatives.iter().filter(|line| ****line != **chosen).map(|line| (**line).clone()));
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
        let conflicts: Vec<(String, String)> = wanted
            .iter()
            .filter_map(|line| {
                target
                    .iter()
                    .filter(|t| t.action != action)
                    .find(|t| t.lines.iter().any(|other| other == line))
                    .map(|t| (line.clone(), t.action.clone()))
            })
            .collect();
        // A key that now carries the counterpart of the same function (`v_set_x` for `v_toggle_x`) is a swap the
        // player made: it is no loss and not offered.
        if !conflicts.is_empty()
            && conflicts.len() == wanted.len()
            && conflicts.iter().all(|(_, holder): &(String, String)| counterpart(action, holder))
        {
            continue;
        }
        let now = if now.is_empty() { have.iter().map(|h| (*h).clone()).collect() } else { now };
        let extras = helds.iter().flat_map(|held| &held.extras).filter(|(line, _)| wanted.contains(line)).fold(
            Vec::new(),
            |mut all: Vec<(String, Vec<(String, String)>)>, item| {
                if !all.iter().any(|(line, _)| *line == item.0) {
                    all.push(item.clone());
                }
                all
            },
        );
        out.push(Gap { action: action.to_string(), to, kind, wanted, now, conflicts, spare, extras });
    }
    out
}

/// Whether two actions are the two ways to the same function: `v_set_guns_mode` and `v_toggle_guns_mode`.
pub fn counterpart(one: &str, other: &str) -> bool {
    let split = |name: &str| {
        name.strip_prefix("v_set_")
            .map(|stem| ("set", stem.to_string()))
            .or_else(|| name.strip_prefix("v_toggle_").map(|stem| ("toggle", stem.to_string())))
    };
    matches!((split(one), split(other)), (Some((a, x)), Some((b, y))) if a != b && x == y)
}

/// Writes one line that another action holds: beside the holder's (`replace` off, both actions share the key) or
/// instead of it (`replace` on, the holder loses the line). A copy of the file is made first.
///
/// # Errors
///
/// The failures of reading and writing (among them that the game is not quiet).
pub fn put_shared(
    paths: &Paths,
    action: &str,
    group: &str,
    line: &str,
    holder: &str,
    replace: bool,
    extras: &[(String, Vec<(String, String)>)],
) -> Result<Done, Failure> {
    let read = joysticks_write::open(paths, None, None)?;
    let mut text = read.text.clone();
    if replace {
        text = joysticks_write::unbind_lines_text(&text, &[(holder.to_string(), line.to_string())])?.0;
    }
    let (Some(device), input) = (device_of(line), input_of(line)) else { return Err(Failure::Nothing) };
    text = bind_action_text(&text, action, group, &device, input)?;
    if let Some((_, attrs)) = extras.iter().find(|(l, _)| l == line) {
        text = crate::joysticks_extra::put_text(&text, action, group, line, attrs);
    }
    joysticks_write::commit(paths, &read, &text, 1)
}

/// What writing a choice of gaps would do to a target.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolution {
    /// The lines that get written: (index of the gap, line).
    pub applied: Vec<(usize, String)>,
    /// The lines that stay out because another action holds their key after the writing: (index of the gap, line,
    /// the action that holds it).
    pub blocked: Vec<(usize, String, String)>,
}

impl Resolution {
    /// Whether the line of the gap is written.
    pub fn writes(&self, gap: usize, line: &str) -> bool {
        self.applied.iter().any(|(g, l)| *g == gap && l == line)
    }
}

/// What writing the lines of `gaps` into `target` does: a line replaces the lines of its kind of device that the
/// action holds in its group; a key is never given to two actions, so a line whose key another action still holds
/// **after** the writing stays out (one that the same writing moves away does not count). A line two chosen gaps
/// both want stays out of both, and so does anything doubtful: it remains a conflict.
pub fn resolve(target: &[Held], gaps: &[&Gap]) -> Resolution {
    struct Wish<'a> {
        gap: usize,
        action: &'a str,
        to: &'a str,
        kind: String,
        line: &'a str,
        on: bool,
        holder: String,
    }
    let mut wishes: Vec<Wish<'_>> = Vec::new();
    for (index, gap) in gaps.iter().enumerate().filter(|(_, gap)| gap.restorable()) {
        for line in &gap.wanted {
            if let Some(kind) = kind_of(line) {
                wishes.push(Wish {
                    gap: index,
                    action: &gap.action,
                    to: &gap.to,
                    kind,
                    line,
                    on: true,
                    holder: String::new(),
                });
            }
        }
    }
    loop {
        // What is held after the writing: the lines of the target that no wish replaces, and the wishes.
        let mut after: Vec<(&str, &str)> = Vec::new();
        for held in target {
            for line in &held.lines {
                let replaced = wishes.iter().any(|w| {
                    w.on && w.action == held.action
                        && w.to == held.group
                        && kind_of(line).as_deref() == Some(w.kind.as_str())
                });
                if !replaced {
                    after.push((&held.action, line));
                }
            }
        }
        after.extend(wishes.iter().filter(|w| w.on).map(|w| (w.action, w.line)));
        let mut changed = false;
        for wish in wishes.iter_mut().filter(|wish| wish.on) {
            let (action, line) = (wish.action, wish.line);
            let other = after.iter().find(|(held_by, held)| *held_by != action && *held == line).map(|(by, _)| *by);
            if let Some(by) = other {
                wish.holder = by.to_string();
                wish.on = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut out = Resolution::default();
    for wish in &wishes {
        if wish.on {
            out.applied.push((wish.gap, wish.line.to_string()));
        } else {
            out.blocked.push((wish.gap, wish.line.to_string(), wish.holder.clone()));
        }
    }
    out
}

/// How many lines the gaps would put back (the lost ones).
pub fn count(gaps: &[Gap]) -> usize {
    gaps.iter().filter(|g| g.lost() && g.restorable()).map(|g| g.wanted.len()).sum()
}

/// The text with the lines of `gaps` written into the `actionmap` each names: a line of the same kind of device the
/// action holds there is replaced, a line whose key another action holds after the writing is left out ([`resolve`]).
/// Gives the new text and how many lines were written.
///
/// # Errors
///
/// The failures of [`bind_action_text`].
pub fn restore_text(text: &str, gaps: &[&Gap]) -> Result<(String, usize), Failure> {
    let mut out = text.to_string();
    let mut written = 0;
    let resolution = resolve(&own_of_text(text), gaps);
    for (index, gap) in gaps.iter().enumerate().filter(|(_, g)| g.restorable()) {
        for line in gap.wanted.iter().filter(|line| resolution.writes(index, line)) {
            let (Some(device), input) = (device_of(line), input_of(line)) else { continue };
            out = bind_action_text(&out, &gap.action, &gap.to, &device, input)?;
            if let Some((_, attrs)) = gap.extras.iter().find(|(l, _)| l == line) {
                out = crate::joysticks_extra::put_text(&out, &gap.action, &gap.to, line, attrs);
            }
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
                    extras: extras_list(item.get("zusatz")),
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The attributes of lines as kept: a state of an older version has none, which reads as no attribute.
fn extras_list(value: Option<&Value>) -> Vec<(String, Vec<(String, String)>)> {
    let Some(Value::Array(items)) = value else { return Vec::new() };
    items
        .iter()
        .filter_map(|item| {
            let line = item.get("linie")?.as_str()?.to_string();
            let attrs: Vec<(String, String)> = match item.get("attribute") {
                Some(Value::Array(list)) => list
                    .iter()
                    .filter_map(|a| Some((a.get("name")?.as_str()?.to_string(), a.get("wert")?.as_str()?.to_string())))
                    .collect(),
                _ => Vec::new(),
            };
            (!attrs.is_empty()).then_some((line, attrs))
        })
        .collect()
}

pub(crate) fn held_value(list: &[Held]) -> Value {
    Value::Array(
        list.iter()
            .map(|h| {
                let mut entry = vec![
                    ("aktion".into(), Value::str(h.action.as_str())),
                    ("gruppe".into(), Value::str(h.group.as_str())),
                    ("linien".into(), Value::Array(h.lines.iter().map(|l| Value::str(l.as_str())).collect())),
                ];
                // Only where a line carries one: the file of a state without any stays as it was.
                if !h.extras.is_empty() {
                    let items = h.extras.iter().map(|(line, attrs)| {
                        Value::Object(vec![
                            ("linie".into(), Value::str(line.as_str())),
                            (
                                "attribute".into(),
                                Value::Array(
                                    attrs
                                        .iter()
                                        .map(|(n, v)| {
                                            Value::Object(vec![
                                                ("name".into(), Value::str(n.as_str())),
                                                ("wert".into(), Value::str(v.as_str())),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    });
                    entry.push(("zusatz".into(), Value::Array(items.collect())));
                }
                Value::Object(entry)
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

/// How many lines of sticks and pads (`js…`, `gp…`) the list holds.
fn stick_lines(list: &[Held]) -> usize {
    list.iter().flat_map(|h| h.lines.iter()).filter(|line| line.starts_with("js") || line.starts_with("gp")).count()
}

/// Has the new state far fewer stick lines than the one kept (less than half, of at least four)?
pub(crate) fn shrank_a_lot(kept: &[Held], new: &[Held]) -> bool {
    let (before, after) = (stick_lines(kept), stick_lines(new));
    before >= 4 && after * 2 < before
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
                for extra in &item.extras {
                    if !there.extras.iter().any(|(line, _)| *line == extra.0) {
                        there.extras.push(extra.clone());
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
    } else if shrank_a_lot(&entry.now, &own) {
        // ⚠ A file that lost most of its stick lines is no state to keep over the one that has them: whoever lost
        // them (a launcher, a reset, a faulty writing) gets them back from what stays kept.
        return false;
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
    let value =
        Value::Object(vec![("format".into(), Value::int(KEEP_FORMAT)), ("kanaele".into(), Value::Object(channels))]);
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

/// What a place is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Origin {
    /// The binding file of another installed channel.
    #[default]
    Channel,
    /// The copy VerseKit kept of the bindings of a channel (before its last patch, or of one that is not installed).
    Copy,
    /// The state the player had VerseKit remember, with the date it was kept.
    Remembered(String),
}

/// A place the missing bindings can be taken from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Source {
    /// The channel, or the channel whose copy it is.
    pub channel: String,
    pub origin: Origin,
    /// Whether it belongs to the channel of the file that is written (its remembered state, its copy): only these
    /// count as missing bindings. What another channel holds is a place to choose, never a loss.
    pub own: bool,
    pub gaps: Vec<Gap>,
    /// The own bindings the file holds now: what the gaps are measured against and [`resolve`] works on.
    pub target: std::sync::Arc<[Held]>,
    /// The actions the keys put in for the Stream Deck touched (the bar of the deck wrote them): their gaps are no loss
    /// of the player's, they are offered apart ([`Source::by_deck`]).
    pub deck: Vec<String>,
}

/// Places with the same lost lines are one place: the first of them stays, the places are in order of
/// [`Source::rank`].
pub fn arrange(mut sources: Vec<Source>) -> Vec<Source> {
    sources.sort_by_key(Source::rank);
    let mut out: Vec<Source> = Vec::new();
    for source in sources {
        if (source.lost() > 0 || !source.by_deck().is_empty()) && !out.iter().any(|known| known.covers(&source)) {
            out.push(source);
        }
    }
    out
}

/// A line of a binding as the list "Belegung je Aktion" says it: `kb1_rctrl+8` is "Strg rechts + 8", `js2_button10`
/// "Knopf 10 (Stick 2)".
pub fn readable(line: &str) -> String {
    let kind = controls::device_kind(line);
    let input = controls::input_readable(input_of(line), kind);
    match (kind, device_of(line)) {
        (Some(joysticks::Kind::Joystick), Some(device)) => {
            tf("s_bc_stick", &[("0", Arg::from(input.as_str())), ("1", Arg::from(device.trim_start_matches("js")))])
        }
        (Some(joysticks::Kind::Gamepad), Some(device)) => {
            tf("s_bc_pad", &[("0", Arg::from(input.as_str())), ("1", Arg::from(device.trim_start_matches("gp")))])
        }
        _ => input,
    }
}

impl Source {
    /// How far to the front the place stands: the remembered state, then the copy of this channel, then the rest.
    pub fn rank(&self) -> u8 {
        match (&self.origin, self.own) {
            (Origin::Remembered(_), _) => 0,
            (_, true) => 1,
            _ => 2,
        }
    }

    /// Whether every lost line `other` would put back is put back by this one too.
    fn covers(&self, other: &Source) -> bool {
        other.gaps.iter().filter(|g| g.lost()).all(|want| {
            self.gaps.iter().any(|have| {
                have.action == want.action && have.to == want.to && want.wanted.iter().all(|l| have.wanted.contains(l))
            })
        })
    }

    /// How many lines are lost here, not counting the actions the deck touched.
    pub fn lost(&self) -> usize {
        self.gaps
            .iter()
            .filter(|g| g.lost() && g.restorable() && !self.deck.contains(&g.action))
            .map(|g| g.wanted.len())
            .sum()
    }

    /// The lost lines of the actions the deck touched: not counted as lost, but they can be put back on a click.
    pub fn by_deck(&self) -> Vec<&Gap> {
        self.gaps.iter().filter(|g| g.lost() && g.restorable() && self.deck.contains(&g.action)).collect()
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
    let target: std::sync::Arc<[Held]> = own_of_text(&read.text).into();
    let own_name = crate::joysticks_memory::channel_name(paths);
    let mut out: Vec<Source> = Vec::new();
    let deck = crate::streamdeck_fill::deck_changed(paths);
    let mut add = |channel: &str, origin: Origin, source: &[Held]| {
        let own = origin != Origin::Channel && channel == own_name;
        let gaps = diff(source, &target, profile);
        let deck = deck.clone();
        out.push(Source {
            channel: channel.to_string(),
            origin,
            own,
            gaps,
            target: std::sync::Arc::clone(&target),
            deck,
        });
    };
    for (name, folder) in channels.iter().filter(|(_, f)| *f != own_folder) {
        if let Some(text) = crate::joysticks::actionmaps_path(paths, Some(folder)).and_then(|file| read_text(&file)) {
            add(name, Origin::Channel, &own_of_text(&text));
        }
    }
    for entry in kept(paths) {
        add(&entry.channel, Origin::Copy, &entry.before);
        if !channels.iter().any(|(n, _)| *n == entry.channel) {
            add(&entry.channel, Origin::Copy, &entry.now);
        }
    }
    arrange(out)
}

/// The names of the actions of the gaps, for a list.
pub fn actions_of(gaps: &[Gap]) -> BTreeSet<&str> {
    gaps.iter().map(|g| g.action.as_str()).collect()
}

#[cfg(test)]
mod tests;
