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

//! The game actions of the plugin: those of `streamdeck-plugin/spielaktionen.json`, with their names in English and
//! German (the short names of the Stream Deck profiles) and their group in Touch Portal.

use serde_json::Value;
use versekit_core::language::Lang;
use versekit_core::streamdeck::{short_name, written};

const SOURCE: &str = include_str!("../../../streamdeck-plugin/spielaktionen.json");

/// Names where the short names have none, or the same one twice in a group: (action, German, English).
const OWN_NAMES: [(&str, &str, &str); 9] = [
    ("v_space_brake", "Raumbremse", "Space brake"),
    ("emote_taunt", "Verspotten", "Taunt"),
    ("emote_threaten", "Drohen", "Threaten"),
    ("toggleAttachHelmet", "Helm auf/ab", "Helmet on/off"),
    ("toggleEquipHelmet", "Helm ausrüsten", "Equip helmet"),
    ("v_target_cycle_all_fwd", "Nächstes Ziel (alle)", "Next target (all)"),
    ("v_toggle_scan_mode", "Scanmodus", "Scan mode"),
    ("v_unlock_all_ports", "Alle Anschlüsse entsperren", "Unlock all ports"),
    ("weapon_change_firemode", "Feuermodus", "Fire mode"),
];

/// A group of actions in Touch Portal: a sub category. The documentation names no translation for these, so they are
/// English.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Doors,
    Power,
    Flight,
    Targeting,
    Weapons,
    Turret,
    Industry,
    Character,
    Emotes,
}

impl Group {
    pub const ALL: [Group; 9] = [
        Group::Doors,
        Group::Power,
        Group::Flight,
        Group::Targeting,
        Group::Weapons,
        Group::Turret,
        Group::Industry,
        Group::Character,
        Group::Emotes,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Group::Doors => "doors",
            Group::Power => "power",
            Group::Flight => "flight",
            Group::Targeting => "targeting",
            Group::Weapons => "weapons",
            Group::Turret => "turret",
            Group::Industry => "industry",
            Group::Character => "character",
            Group::Emotes => "emotes",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Group::Doors => "Doors & ports",
            Group::Power => "Power & engineering",
            Group::Flight => "Flight & navigation",
            Group::Targeting => "Targeting & scanning",
            Group::Weapons => "Weapons & defence",
            Group::Turret => "Turret",
            Group::Industry => "Mining & salvage",
            Group::Character => "On foot & interaction",
            Group::Emotes => "Emotes",
        }
    }
}

/// The group of `action`; `style` is its „colour symbol“ of `spielaktionen.json`.
fn group_of(action: &str, style: &str) -> Group {
    let starts = |list: &[&str]| list.iter().any(|p| action.starts_with(p));
    let colour = style.split(' ').next().unwrap_or("");
    if starts(&["emote_"]) {
        Group::Emotes
    } else if starts(&["turret_"]) {
        Group::Turret
    } else if starts(&["v_toggle_all_", "v_unlock_all_"]) {
        Group::Doors
    } else if starts(&["v_power_", "v_engineering_", "v_flightready"]) {
        Group::Power
    } else if colour == "pink" || starts(&["v_cycle_industrial"]) {
        Group::Industry
    } else if starts(&["v_target_", "v_invoke_ping", "v_toggle_scan", "v_inc_scan", "v_dec_scan"]) {
        Group::Targeting
    } else if colour == "rot" || starts(&["v_weapon_", "v_toggle_guns", "v_toggle_missile", "weapon_"]) {
        Group::Weapons
    } else if starts(&["v_"]) {
        Group::Flight
    } else {
        Group::Character
    }
}

/// One game action of the plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameAction {
    /// The name in the `actionmaps.xml`, as VerseKit takes it.
    pub id: String,
    pub german: String,
    pub english: String,
    pub group: Group,
}

fn name_of(action: &str, lang: Lang) -> Option<String> {
    if let Some((_, german, english)) = OWN_NAMES.iter().find(|(id, _, _)| *id == action) {
        return Some((if lang == Lang::En { english } else { german }).to_string());
    }
    short_name(action, lang).map(|short| written(short, lang))
}

/// Every action of `spielaktionen.json`. An action without a name keeps its technical one, which a check refuses.
pub fn all() -> Vec<GameAction> {
    let source: Value = serde_json::from_str(SOURCE).expect("spielaktionen.json");
    let actions = source["aktionen"].as_object().expect("spielaktionen.json: aktionen");
    actions
        .iter()
        .map(|(id, style)| GameAction {
            id: id.clone(),
            german: name_of(id, Lang::De).unwrap_or_else(|| id.clone()),
            english: name_of(id, Lang::En).unwrap_or_else(|| id.clone()),
            group: group_of(id, style.as_str().unwrap_or("")),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_name_of_its_own_in_its_group() {
        let all = all();
        assert!(all.len() > 100, "{}", all.len());
        let mut seen = std::collections::HashSet::new();
        for action in &all {
            assert!(action.german != action.id && action.english != action.id, "no name: {}", action.id);
            assert!(seen.insert((action.group.id(), action.german.clone())), "twice: {} {}", action.id, action.german);
            assert!(seen.insert((action.group.id(), format!("en {}", action.english))), "twice: {}", action.id);
        }
        for group in Group::ALL {
            assert!(all.iter().any(|a| a.group == group), "empty group {}", group.id());
        }
    }

    #[test]
    fn the_groups_hold_what_their_names_say() {
        let all = all();
        let group = |id: &str| all.iter().find(|a| a.id == id).map(|a| a.group);
        assert_eq!(group("v_toggle_all_doors"), Some(Group::Doors));
        assert_eq!(group("v_power_toggle"), Some(Group::Power));
        assert_eq!(group("v_toggle_landing_system"), Some(Group::Flight));
        assert_eq!(group("v_toggle_mining_laser_type"), Some(Group::Industry));
        assert_eq!(group("reload"), Some(Group::Weapons));
        assert_eq!(group("mobiglas"), Some(Group::Character));
    }
}
