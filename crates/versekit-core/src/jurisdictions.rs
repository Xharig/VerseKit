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

//! Jurisdictions the player entered, from the Game.log in every game language: the HUD tells the entry as a
//! notification, `Added notification "<text>: "`, the way the armistice zones and the injuries come.
//!
//! The text is translated and carries the name of the jurisdiction, also translated. Both have language-neutral
//! keys in the `global.ini` of the game: the template `hud_law_EnteredJurisdiction` (with `%ls` for the name) and
//! the names `Jurisdictions_Name_001` and on. The template is cut at `%ls`, the name in between is looked up by the
//! names of every language, and what is kept is the number of the key (`"005"`), so a count does not depend on the
//! language of the client. A name no key has is kept as the text the log gave.
//!
//! The templates are taken from the unpacked `global.ini` files of the installation, then from the bundled table
//! of the wordings seen in the game files and in game logs.
//!
//! ⚠ Nothing here reads the log: the reader of the log hands over the lines it reads anyway.

use std::fs;
use std::path::Path;

use crate::injuries::NOTIFICATION;
use crate::phrases::Sources;
use crate::text::{decode_ignore, lines_universal, py_strip};

/// The key of the template "Entered %ls Jurisdiction" in the `global.ini`.
pub const KEY_ENTERED: &str = "hud_law_EnteredJurisdiction";
/// The start of the keys of the names in the `global.ini`; the number of the jurisdiction follows.
pub const NAME_KEY: &str = "Jurisdictions_Name_";
/// Where the name stands in a template.
const SLOT: &str = "%ls";

/// The names of the jurisdictions by their number (1 to 9) in the English game files.
pub const NAMES_EN: [&str; 9] = [
    "UEE",
    "Crusader Industries",
    "Hurston Dynamics",
    "ArcCorp",
    "microTech",
    "Autonomous",
    "People's Alliance",
    "Klescher Rehabilitation",
    "Ungoverned",
];
/// The same in the German game files.
pub const NAMES_DE: [&str; 9] = [
    "UEE",
    "Crusader Industries",
    "Hurston Dynamics",
    "ArcCorp",
    "microTech",
    "Autonom",
    "People's Alliance",
    "Klescher Rehabilitation",
    "Unverwaltet",
];

/// The wordings seen, for when no `global.ini` of the installation holds them: the English and the German ones of
/// the game files and the one of the community translation found in game logs of June 2026.
pub const TABLE: [&str; 3] =
    ["Entered %ls Jurisdiction", "%ls-Zuständigkeitsbereich betreten", "Rechtsgebiet von %ls betreten"];

/// The key a stored count carries for the jurisdiction with this number (1 to 9): `"001"`.
pub fn number_key(number: usize) -> String {
    format!("{number:03}")
}

/// The number (1 to 9) a stored key stands for, or `None` for a name kept as the log gave it.
pub fn number_of(key: &str) -> Option<usize> {
    let number: usize = key.parse().ok()?;
    (1..=NAMES_EN.len()).contains(&number).then_some(number)
}

/// A template cut at its slot: what stands before the name and what after it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Template {
    before: String,
    after: String,
}

impl Template {
    /// The template of a text with a slot in it; `None` without one.
    fn of(text: &str) -> Option<Template> {
        let text = py_strip(text).trim_end_matches(':').trim_end().to_string();
        let (before, after) = text.split_once(SLOT)?;
        // A text that is only the slot says nothing about the notes it would fit.
        if before.trim().is_empty() && after.trim().is_empty() {
            return None;
        }
        Some(Template { before: before.to_string(), after: after.to_string() })
    }

    /// The name between the two parts of the template in `text`, or `None` when `text` is not told by it.
    fn name_in<'a>(&self, text: &'a str) -> Option<&'a str> {
        let rest = text.strip_prefix(self.before.as_str())?.strip_suffix(self.after.as_str())?;
        let name = rest.trim();
        (!name.is_empty()).then_some(name)
    }
}

/// The templates of the entry notice and the names of the jurisdictions in every language known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Phrases {
    templates: Vec<Template>,
    /// Lower-case name → number key.
    names: Vec<(String, String)>,
}

impl Phrases {
    /// The bundled table only.
    pub fn table() -> Phrases {
        Phrases::from_parts(Vec::new(), Vec::new())
    }

    /// The templates and names of the `global.ini` files of `sources`, then the table.
    pub fn of(sources: &Sources) -> Phrases {
        let (mut templates, mut names) = (Vec::new(), Vec::new());
        for file in sources.ini_files() {
            let (found_templates, found_names) = from_ini(&file);
            templates.extend(found_templates);
            names.extend(found_names);
        }
        Phrases::from_parts(templates, names)
    }

    fn from_parts(mut texts: Vec<String>, mut names: Vec<(usize, String)>) -> Phrases {
        texts.extend(TABLE.iter().map(|text| (*text).to_string()));
        let mut templates: Vec<Template> = Vec::new();
        for template in texts.iter().filter_map(|text| Template::of(text)) {
            if !templates.contains(&template) {
                templates.push(template);
            }
        }
        for list in [NAMES_EN, NAMES_DE] {
            names.extend(list.iter().enumerate().map(|(at, name)| (at + 1, (*name).to_string())));
        }
        let mut keyed: Vec<(String, String)> = Vec::new();
        for (number, name) in names {
            let entry = (py_strip(&name).to_lowercase(), number_key(number));
            if !entry.0.is_empty() && !keyed.contains(&entry) {
                keyed.push(entry);
            }
        }
        Phrases { templates, names: keyed }
    }

    /// The jurisdiction the line tells of: the number key (`"005"`) of the name in a notification of the entry, the
    /// name as the log gave it when no key has it, `None` for a line of anything else.
    pub fn entered(&self, line: &str) -> Option<String> {
        let (_, after) = line.split_once(NOTIFICATION)?;
        let text = after.split('"').next().unwrap_or("").trim().trim_end_matches(':').trim_end();
        let name = self.templates.iter().find_map(|template| template.name_in(text))?;
        let lower = name.to_lowercase();
        let known = self.names.iter().find(|(known, _)| *known == lower).map(|(_, key)| key.clone());
        Some(known.unwrap_or_else(|| name.to_string()))
    }
}

/// The templates (texts with a slot) and the names (number, text) of one `global.ini`; a key with `,P` behind its
/// name counts too.
pub fn from_ini(path: &Path) -> (Vec<String>, Vec<(usize, String)>) {
    let Ok(bytes) = fs::read(path) else { return (Vec::new(), Vec::new()) };
    let text = decode_ignore(&bytes);
    let (mut templates, mut names) = (Vec::new(), Vec::new());
    for line in lines_universal(text.trim_start_matches('\u{feff}')) {
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.split(',').next().unwrap_or("").trim();
        if key.eq_ignore_ascii_case(KEY_ENTERED) {
            templates.push(value.to_string());
        } else if key.len() > NAME_KEY.len()
            && key.is_char_boundary(NAME_KEY.len())
            && key[..NAME_KEY.len()].eq_ignore_ascii_case(NAME_KEY)
            && let Some(number) = number_of(&key[NAME_KEY.len()..])
        {
            names.push((number, value.to_string()));
        }
    }
    (templates, names)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A notice as the game writes it, with a made-up queue.
    fn notice(text: &str) -> String {
        format!(
            "<2026-06-09T12:33:53.187Z> [Notice] <SHUDEvent_OnNotification> Added notification \"{text}: \" [4] to \
             queue. New queue size: 3, MissionId: [00000000-0000-0000-0000-000000000000], ObjectiveId: [] \
             [Team_CoreGameplayFeatures][Missions][Comms]"
        )
    }

    #[test]
    fn the_entry_is_told_in_every_wording_by_the_number_of_the_name() {
        let phrases = Phrases::table();
        for text in [
            "Rechtsgebiet von microTech betreten",
            "Entered microTech Jurisdiction",
            "microTech-Zuständigkeitsbereich betreten",
            "Entered MICROTECH Jurisdiction",
        ] {
            assert_eq!(phrases.entered(&notice(text)), Some("005".to_string()), "{text}");
        }
        assert_eq!(phrases.entered(&notice("Entered Ungoverned Jurisdiction")), Some("009".to_string()));
        assert_eq!(phrases.entered(&notice("Rechtsgebiet von Unverwaltet betreten")), Some("009".to_string()));
        assert_eq!(phrases.entered(&notice("Entered Autonom Jurisdiction")), Some("006".to_string()), "German name");
    }

    #[test]
    fn a_name_no_key_has_is_kept_as_the_log_gave_it() {
        let phrases = Phrases::table();
        assert_eq!(phrases.entered(&notice("Entered Somewhere New Jurisdiction")), Some("Somewhere New".to_string()));
    }

    #[test]
    fn other_notices_and_other_lines_tell_nothing() {
        let phrases = Phrases::table();
        for text in [
            "Betrete Waffenstillstandszone - Kampf verboten",
            "Entered Monitored Space",
            "Entered  Jurisdiction",
            "Bauplan erhalten: Helm",
        ] {
            assert_eq!(phrases.entered(&notice(text)), None, "{text}");
        }
        // The line that follows a notice and a mention outside a notification do not count.
        assert_eq!(
            phrases.entered("<2026-06-09T12:33:53.188Z>    \"Rechtsgebiet von microTech betreten: \" [4]"),
            None
        );
        assert_eq!(phrases.entered("<Debug> Rechtsgebiet von microTech betreten"), None);
        assert_eq!(phrases.entered(""), None);
    }

    #[test]
    fn the_template_and_names_of_a_global_ini_come_by_their_keys_in_any_language() {
        let dir = crate::testdir::fresh("rechtsgebiete-ini");
        let folder = dir.join("Localization").join("french_(france)");
        fs::create_dir_all(&folder).unwrap();
        let ini = "\u{feff}hud_law_EnteredJurisdiction,P=Juridiction %ls : entrée\n\
                   Jurisdictions_Name_005,P=microTech\n\
                   Jurisdictions_Name_009,P=Non gouverné\n\
                   Jurisdictions_Name_077,P=Hors liste\n\
                   autre_cle=Juridiction %ls\n";
        fs::write(folder.join("global.ini"), ini).unwrap();
        let sources = Sources { phrases_file: None, localization_folder: Some(dir.join("Localization")) };
        let phrases = Phrases::of(&sources);
        assert_eq!(phrases.entered(&notice("Juridiction Non gouverné : entrée")), Some("009".to_string()));
        assert_eq!(phrases.entered(&notice("Juridiction microTech : entrée")), Some("005".to_string()));
        assert_eq!(phrases.entered(&notice("Juridiction Hors liste : entrée")), Some("Hors liste".to_string()));
        assert_eq!(
            phrases.entered(&notice("Entered microTech Jurisdiction")),
            Some("005".to_string()),
            "the table stays"
        );
        // Counter check: without the file the French wording is not known.
        assert_eq!(Phrases::table().entered(&notice("Juridiction microTech : entrée")), None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_text_that_is_only_the_slot_is_no_template() {
        assert!(Template::of("%ls").is_none());
        assert!(Template::of(" %ls: ").is_none());
        assert!(Template::of("Entered %ls Jurisdiction").is_some());
    }

    #[test]
    fn the_keys_of_the_numbers_read_back() {
        assert_eq!(number_key(5), "005");
        assert_eq!(number_of("005"), Some(5));
        assert_eq!(number_of("010"), None);
        assert_eq!(number_of("000"), None);
        assert_eq!(number_of("Somewhere New"), None);
    }
}
