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

//! How the game takes a binding: on a short tap or on the press. The game keeps it as the attribute `activationMode`
//! of the `rebind` in the binding file; without it the factory setting of the action counts ([`Timing`]). This reads
//! the attribute of the lines of the player and changes only this attribute of one line, never its key or button.

use crate::controls::{Profile, Timing};
use crate::joysticks_carry::{Held, own_of_text};
use crate::joysticks_write::{self, Done, Failure, is_element, parse};
use crate::paths::Paths;

/// The value that makes the game take the line on the press.
pub const PRESS: &str = "press";

/// One line of the player's with the mode it names itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeLine {
    pub action: String,
    pub group: String,
    /// The line with its device (`js2_button10`).
    pub line: String,
    /// The `activationMode` of the `rebind`; `None` where it names none (the factory setting of the action counts).
    pub mode: Option<String>,
}

/// The lines of the player's with the `activationMode` each names.
pub fn read(text: &str) -> Vec<ModeLine> {
    let Some(document) = parse(text) else { return Vec::new() };
    let mut out = Vec::new();
    for group in document.descendants().filter(|n| is_element(*n, "actionmap")) {
        let group_name = group.attribute("name").unwrap_or("");
        for action in group.children().filter(|n| is_element(*n, "action")) {
            for rebind in action.children().filter(|n| is_element(*n, "rebind")) {
                let line = rebind.attribute("input").unwrap_or("");
                if line.is_empty() || line.ends_with('_') {
                    continue;
                }
                out.push(ModeLine {
                    action: action.attribute("name").unwrap_or("").to_string(),
                    group: group_name.to_string(),
                    line: line.to_string(),
                    mode: rebind.attribute("activationMode").map(|mode| mode.trim().to_string()),
                });
            }
        }
    }
    out
}

/// How a line is taken, as far as it is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Behaviour {
    /// Only a short tap counts (within so many milliseconds).
    Tap(u32),
    /// The press counts as it goes down.
    Press,
    /// Held for at least so many milliseconds.
    Hold(u32),
    /// Tapped twice.
    Twice,
    /// The line names a mode this program does not know.
    Other(String),
}

/// What the game does with `line` of `action`: its own mode where it names one, else the factory setting.
pub fn behaviour(profile: &Profile, action: &str, line: &ModeLine) -> Behaviour {
    match line.mode.as_deref() {
        Some(PRESS) => Behaviour::Press,
        Some(other) => Behaviour::Other(other.to_string()),
        None => match profile.timing_of(action) {
            Timing::Within(ms) => Behaviour::Tap(ms),
            Timing::AtLeast(ms) => Behaviour::Hold(ms),
            Timing::Twice => Behaviour::Twice,
            Timing::Follow => Behaviour::Press,
        },
    }
}

/// The text with the mode of one line set (`Some`) or removed (`None`: the factory setting counts again). Only this
/// attribute changes; everything else of the text stays byte for byte.
///
/// # Errors
///
/// [`Failure::Unreadable`] where the text is not well formed, [`Failure::Nothing`] where the line is not there.
pub fn set_text(text: &str, action: &str, group: &str, line: &str, mode: Option<&str>) -> Result<String, Failure> {
    let document = parse(text).ok_or(Failure::Unreadable)?;
    let rebind = document
        .descendants()
        .filter(|n| is_element(*n, "actionmap") && n.attribute("name") == Some(group))
        .flat_map(|g| g.children().filter(|n| is_element(*n, "action") && n.attribute("name") == Some(action)))
        .flat_map(|a| a.children().filter(|n| is_element(*n, "rebind") && n.attribute("input") == Some(line)))
        .next()
        .ok_or(Failure::Nothing)?;
    let mut out = text.to_string();
    match (rebind.attribute_node("activationMode"), mode) {
        (Some(attribute), Some(mode)) => {
            out.replace_range(attribute.range(), &format!("activationMode=\"{}\"", joysticks_write::escape(mode)));
        }
        (Some(attribute), None) => {
            let range = attribute.range();
            let start = text[..range.start].trim_end_matches([' ', '\t', '\r', '\n']).len();
            out.replace_range(start..range.end, "");
        }
        (None, Some(mode)) => {
            // After the key, where the game writes it itself.
            let at = rebind
                .attribute_node("input")
                .map_or(rebind.range().start + "<rebind".len(), |input| input.range().end);
            out.insert_str(at, &format!(" activationMode=\"{}\"", joysticks_write::escape(mode)));
        }
        (None, None) => return Err(Failure::Same),
    }
    Ok(out)
}

/// [`set_text`] written to the binding file of the channel, with a copy first.
///
/// # Errors
///
/// The failures of [`set_text`], of reading and of writing (among them that the game is not quiet).
pub fn set(paths: &Paths, action: &str, group: &str, line: &str, mode: Option<&str>) -> Result<Done, Failure> {
    let read = joysticks_write::open(paths, None, None)?;
    let new = set_text(&read.text, action, group, line, mode)?;
    joysticks_write::commit_exact(paths, &read, &new, 1)
}

/// The actions that Star Citizen 5.0 moved from the press to the tap (found by comparing the actions of 4.10.3 with
/// those of 5.0 by name, `seat_general` and `spaceship_general`/`vehicle_general` together: the doors and the port
/// locks changed their `actionmap` on the way).
pub const TAPPED_IN_5_0: [&str; 10] = [
    "v_toggle_mining_mode",
    "v_toggle_salvage_mode",
    "v_toggle_refuel_mode",
    "v_toggle_scan_mode",
    "v_toggle_quantum_mode",
    "v_toggle_missile_mode",
    "v_toggle_guns_mode",
    "v_toggle_flight_mode",
    "v_toggle_all_doors",
    "v_toggle_all_portlocks",
];

/// Whether 5.0 moved the action from the press to the tap.
pub fn tapped_in_5_0(action: &str) -> bool {
    TAPPED_IN_5_0.contains(&action)
}

/// The own lines of the file that are worth showing: those whose factory setting is not the plain press, and those
/// that name a mode themselves.
pub fn shown(text: &str, profile: &Profile) -> Vec<(ModeLine, Behaviour)> {
    let own: Vec<Held> = own_of_text(text);
    read(text)
        .into_iter()
        .filter(|line| own.iter().any(|held| held.action == line.action && held.lines.contains(&line.line)))
        .map(|line| {
            let how = behaviour(profile, &line.action, &line);
            (line, how)
        })
        .filter(|(line, how)| line.mode.is_some() || *how != Behaviour::Press)
        .collect()
}

/// [`shown`] for the binding file of the channel; nothing where it cannot be read.
pub fn look(paths: &Paths, profile: &Profile) -> Vec<(ModeLine, Behaviour)> {
    joysticks_write::open(paths, None, None).map(|read| shown(&read.text, profile)).unwrap_or_default()
}

#[cfg(test)]
mod tests;
