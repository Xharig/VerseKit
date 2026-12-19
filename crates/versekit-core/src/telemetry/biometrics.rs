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

//! The biometrics card of the overview: a figure of the player with the injuries the Game.log tells of, and values
//! of the telemetry left and right of it.
//!
//! The telemetry carries no injuries. The HUD tells of each one as a notification in the Game.log, with the body
//! part and the tier of the medical bed it needs (`Leichte Verletzung erkannt - Linker Arm - Behandlung der Stufe 3
//! erforderlich`). No line tells of a healing, so an injury stands until the player dies or spawns again (the event
//! counters of the telemetry rise), or until the health, having been below full since the injury, is full again:
//! a medical bed heals both at once.
//!
//! Saved as one setting, `telemetrie_biometrie`: `{"an": true, "links": [...], "rechts": [...], "breite_halbe": 4,
//! "hoehe_halbe": 6}` with catalogue keys and the size of the card on the board.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use crate::injuries::{Phrases, Severity};
use crate::jsonio::Value;
use crate::text::decode_ignore;

/// The setting of the card.
pub const SETTING: &str = "telemetrie_biometrie";
/// The small fields in the strip under the figure, always shown, in the order of the game.
pub const STRIP: [&str; 5] = ["gesundheit", "koerpertemperatur", "puls", "sauerstoff", "rausch"];

/// The widths the card can take, in halves of a cell of the board.
pub const WIDTHS: std::ops::RangeInclusive<u8> = 1..=8;
/// The heights the card can take, in halves of a row of the board.
pub const HEIGHTS: std::ops::RangeInclusive<u8> = 1..=8;

/// The card: shown or not, its size on the board, and the large tiles on each side of the figure the card had before
/// it stood on the board (kept as saved).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub on: bool,
    pub left: Vec<String>,
    pub right: Vec<String>,
    /// The width in halves of a cell, within [`WIDTHS`].
    pub width_halves: u8,
    /// The height in halves of a row, within [`HEIGHTS`].
    pub height_halves: u8,
}

impl Default for Card {
    /// Shown, two cells wide and three rows high.
    fn default() -> Card {
        Card { on: true, left: Vec::new(), right: Vec::new(), width_halves: 4, height_halves: 6 }
    }
}

impl Card {
    /// The card as saved; as shipped where nothing usable is saved. Keys not in the catalogue and doubles are left out.
    pub fn of_value(value: Option<&Value>) -> Card {
        let Some(value @ Value::Object(_)) = value else { return Card::default() };
        let mut seen: Vec<String> = Vec::new();
        let mut keys = |name: &str| -> Vec<String> {
            let mut out = Vec::new();
            if let Some(Value::Array(items)) = value.get(name) {
                for key in items.iter().filter_map(Value::as_str) {
                    if super::catalog::entry(key).is_some() && !seen.iter().any(|k| k == key) {
                        seen.push(key.to_string());
                        out.push(key.to_string());
                    }
                }
            }
            out
        };
        let (left, right) = (keys("links"), keys("rechts"));
        let shipped = Card::default();
        let step = |name: &str, range: std::ops::RangeInclusive<u8>, or: u8| match value.get(name) {
            Some(Value::Int(n)) => n.parse::<u8>().ok().filter(|n| range.contains(n)).unwrap_or(or),
            _ => or,
        };
        Card {
            on: !matches!(value.get("an"), Some(Value::Bool(false))),
            left,
            right,
            width_halves: step("breite_halbe", WIDTHS, shipped.width_halves),
            height_halves: step("hoehe_halbe", HEIGHTS, shipped.height_halves),
        }
    }

    /// The card as the settings keep it.
    pub fn read(paths: &crate::paths::Paths) -> Card {
        Card::of_value(paths.settings_value(SETTING).as_ref())
    }

    pub fn to_value(&self) -> Value {
        let list = |keys: &[String]| Value::Array(keys.iter().map(|k| Value::str(k.clone())).collect());
        Value::Object(vec![
            ("an".into(), Value::Bool(self.on)),
            ("links".into(), list(&self.left)),
            ("rechts".into(), list(&self.right)),
            ("breite_halbe".into(), Value::int(i64::from(self.width_halves))),
            ("hoehe_halbe".into(), Value::int(i64::from(self.height_halves))),
        ])
    }

    pub fn contains(&self, key: &str) -> bool {
        self.left.iter().chain(&self.right).any(|k| k == key)
    }

    /// Adds a value to the side with fewer values (the left one when even); `false` when it is there already.
    pub fn show(&mut self, key: &str) -> bool {
        if self.contains(key) || super::catalog::entry(key).is_none() {
            return false;
        }
        let side = if self.right.len() < self.left.len() { &mut self.right } else { &mut self.left };
        side.push(key.to_string());
        true
    }
}

/// A part of the body as the HUD names it, and the two points of the figure that have no name of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Head,
    Neck,
    Chest,
    Belly,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

impl Part {
    pub const ALL: [Part; 8] = [
        Part::Head,
        Part::Neck,
        Part::Chest,
        Part::Belly,
        Part::LeftArm,
        Part::RightArm,
        Part::LeftLeg,
        Part::RightLeg,
    ];

    /// The text key of its name.
    pub fn text_key(self) -> &'static str {
        match self {
            Part::Head => "tm_bio_kopf",
            Part::Neck => "tm_bio_hals",
            Part::Chest => "tm_bio_brust",
            Part::Belly => "tm_bio_bauch",
            Part::LeftArm => "tm_bio_linker_arm",
            Part::RightArm => "tm_bio_rechter_arm",
            Part::LeftLeg => "tm_bio_linkes_bein",
            Part::RightLeg => "tm_bio_rechtes_bein",
        }
    }

    fn index(self) -> usize {
        Part::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }
}

/// The names of the body parts in the notifications: the German ones seen in game logs, the English ones of the
/// game files. The torso of the game is chest and belly of the figure.
const PART_NAMES: [(&str, &[Part]); 18] = [
    ("Kopf", &[Part::Head]),
    ("Hals", &[Part::Neck]),
    ("Oberkörper", &[Part::Chest, Part::Belly]),
    ("Torso", &[Part::Chest, Part::Belly]),
    ("Brust", &[Part::Chest]),
    ("Bauch", &[Part::Belly]),
    ("Linker Arm", &[Part::LeftArm]),
    ("Rechter Arm", &[Part::RightArm]),
    ("Linkes Bein", &[Part::LeftLeg]),
    ("Rechtes Bein", &[Part::RightLeg]),
    ("Head", &[Part::Head]),
    ("Neck", &[Part::Neck]),
    ("Chest", &[Part::Chest]),
    ("Abdomen", &[Part::Belly]),
    ("Left Arm", &[Part::LeftArm]),
    ("Right Arm", &[Part::RightArm]),
    ("Left Leg", &[Part::LeftLeg]),
    ("Right Leg", &[Part::RightLeg]),
];

/// The parts a notification names (the piece after the first ` - `), none for a name not known.
pub fn parts_of(text: &str) -> &'static [Part] {
    let Some(name) = text.split(" - ").nth(1).map(str::trim) else { return &[] };
    PART_NAMES.iter().find(|(known, _)| known.eq_ignore_ascii_case(name)).map_or(&[], |(_, parts)| parts)
}

/// The tier of the medical bed an injury needs: the number in its notification (`Stufe 3`, `Tier 3`), else the one of
/// its severity (minor 3, moderate 2, severe 1).
pub fn tier_of(text: &str, severity: Severity) -> u8 {
    let number = text.split(" - ").skip(2).flat_map(|piece| piece.chars()).find(|c| ('1'..='3').contains(c));
    number.and_then(|c| c.to_digit(10)).map_or(
        match severity {
            Severity::Minor => 3,
            Severity::Moderate => 2,
            Severity::Severe => 1,
        },
        |n| n as u8,
    )
}

/// The full health of the telemetry, with a hair of room for the rounding of the gauge.
const FULL: f64 = 0.995;

/// The mark of the lines that tell a corpse.
const CORPSE_MARK: &str = "CSCActorCorpseUtils";

/// The injuries now, by part: the tier of the bed each needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    tiers: [Option<u8>; 8],
    /// The health was below full since the first injury now standing.
    dipped: bool,
    /// The deaths and spawns the telemetry counted at the last step.
    events: Option<(i64, i64)>,
    /// The number of the own body the Game.log brought last: a new one is a spawn.
    body: Option<String>,
}

impl Body {
    /// The tier the part needs, `None` while it is unhurt.
    pub fn tier(&self, part: Part) -> Option<u8> {
        self.tiers[part.index()]
    }

    /// The highest bed needed (the lowest tier), `None` without an injury.
    pub fn worst(&self) -> Option<u8> {
        self.tiers.iter().flatten().min().copied()
    }

    pub fn any(&self) -> bool {
        self.tiers.iter().any(Option::is_some)
    }

    /// An injury of `part` that needs a bed of `tier`; a worse one stays.
    pub fn hurt(&mut self, part: Part, tier: u8, health: Option<f64>) {
        if !self.any() {
            self.dipped = false;
        }
        let slot = &mut self.tiers[part.index()];
        *slot = Some(slot.map_or(tier, |t| t.min(tier)));
        if health.is_some_and(|h| h < FULL) {
            self.dipped = true;
        }
    }

    /// Takes one line of the Game.log: an injury notification marks its parts; a new own body (a spawn) or the corpse
    /// of the own body (a death) clears every injury. `true` where the injuries changed.
    pub fn take_line(&mut self, phrases: &Phrases, line: &str, health: Option<f64>) -> bool {
        if let Some(number) = crate::play_stats::own_body_in(line, &|_| true) {
            let spawned = self.body.as_ref().is_some_and(|before| *before != number);
            self.body = Some(number);
            if spawned && self.any() {
                self.clear();
                return true;
            }
            return false;
        }
        if line.contains(CORPSE_MARK)
            && line.contains("Body_ItemPort")
            && self.body.as_ref().is_some_and(|own| line.contains(&format!("_{own} ")))
            && self.any()
        {
            self.clear();
            return true;
        }
        let Some((severity, text)) = phrases.notice(line) else { return false };
        let tier = tier_of(text, severity);
        let parts = parts_of(text);
        for part in parts {
            self.hurt(*part, tier, health);
        }
        !parts.is_empty()
    }

    pub fn clear(&mut self) {
        self.tiers = [None; 8];
        self.dipped = false;
    }

    /// One step with the telemetry: the health (0 to 1) and how many deaths and spawns it counted. A death or a spawn
    /// clears every injury, and so does a health full again after it was below full since the injury.
    pub fn step(&mut self, health: Option<f64>, deaths: Option<i64>, spawns: Option<i64>) {
        let counted = (deaths.unwrap_or(0), spawns.unwrap_or(0));
        if let Some((died, spawned)) = self.events
            && (counted.0 > died || counted.1 > spawned)
        {
            self.clear();
        }
        self.events = Some(counted);
        let Some(health) = health else { return };
        if health < FULL {
            self.dipped = self.any();
        } else if self.dipped {
            self.clear();
        }
    }
}

/// Reads the lines the game writes to its Game.log from now on: the first look starts at the end of the file, a file
/// grown shorter (the game started again) is read from its start.
#[derive(Debug)]
pub struct Tail {
    path: PathBuf,
    offset: Option<u64>,
    rest: String,
}

/// The most a look reads at once, so a large jump in the log never stalls the window.
const MOST_AT_ONCE: u64 = 4 * 1024 * 1024;

impl Tail {
    pub fn new(path: impl Into<PathBuf>) -> Tail {
        Tail { path: path.into(), offset: None, rest: String::new() }
    }

    /// The whole lines written since the last look, and whether the file began anew.
    pub fn lines(&mut self) -> (Vec<String>, bool) {
        let Ok(mut file) = File::open(&self.path) else { return (Vec::new(), false) };
        let Ok(len) = file.metadata().map(|m| m.len()) else { return (Vec::new(), false) };
        let Some(offset) = self.offset else {
            self.offset = Some(len);
            return (Vec::new(), false);
        };
        let restarted = len < offset;
        let from = if restarted { 0 } else { offset };
        if restarted {
            self.rest.clear();
        }
        let from = from.max(len.saturating_sub(MOST_AT_ONCE));
        if from >= len || file.seek(SeekFrom::Start(from)).is_err() {
            self.offset = Some(len);
            return (Vec::new(), restarted);
        }
        let mut bytes = Vec::new();
        if file.take(len - from).read_to_end(&mut bytes).is_err() {
            return (Vec::new(), restarted);
        }
        self.offset = Some(from + bytes.len() as u64);
        let text = format!("{}{}", std::mem::take(&mut self.rest), decode_ignore(&bytes));
        let mut lines: Vec<String> = text.split('\n').map(|l| l.trim_end_matches('\r').to_string()).collect();
        self.rest = lines.pop().unwrap_or_default();
        (lines, restarted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str) -> String {
        format!("<2026-11-29T10:00:00.000Z> [Notice] <SHUDEvent_OnNotification> Added notification \"{text} : \" [91]")
    }

    /// A death or a spawn in the Game.log clears every injury, also one that never lowered the health (tier 3) and
    /// also where the telemetry counts no deaths: the corpse of the own body, or a new own body.
    #[test]
    fn a_death_or_a_spawn_in_the_log_clears_the_injuries() {
        let phrases = Phrases::table();
        let body_line = |n: u64| {
            format!(
                "<AttachmentReceived> Player[Spieler] Attachment[b_{n}, body_01_noMagicPocket, {n}] Status[x] Port[Body_ItemPort]"
            )
        };
        let corpse = |n: u64| {
            format!(
                "<Adding non kept item [CSCActorCorpseUtils::P]> Item 'body_01_noMagicPocket_{n} - Class(b)', Port Name 'Body_ItemPort'"
            )
        };
        let injury = line("Leichte Verletzung erkannt - Linker Arm - Behandlung der Stufe 3 erforderlich");
        // A spawn: a new body after the first.
        let mut body = Body::default();
        assert!(!body.take_line(&phrases, &body_line(100), Some(1.0)));
        assert!(body.take_line(&phrases, &injury, Some(1.0)));
        // Counter check: the same body again is no spawn, the injury stays.
        body.take_line(&phrases, &body_line(100), Some(1.0));
        assert_eq!(body.tier(Part::LeftArm), Some(3));
        assert!(body.take_line(&phrases, &body_line(200), Some(1.0)), "a new body clears");
        assert!(!body.any());
        // A death: the corpse of the own body; the corpse of another body clears nothing.
        let mut body = Body::default();
        body.take_line(&phrases, &body_line(300), Some(1.0));
        body.take_line(&phrases, &injury, Some(1.0));
        assert!(!body.take_line(&phrases, &corpse(999), Some(1.0)));
        assert!(body.any(), "another corpse");
        assert!(body.take_line(&phrases, &corpse(300), Some(1.0)), "the own corpse clears");
        assert!(!body.any());
    }

    #[test]
    fn the_notification_names_the_part_and_the_tier_of_the_bed() {
        let phrases = Phrases::table();
        let mut body = Body::default();
        assert!(body.take_line(
            &phrases,
            &line("Leichte Verletzung erkannt - Linker Arm - Behandlung der Stufe 3 erforderlich"),
            Some(0.9)
        ));
        assert_eq!(body.tier(Part::LeftArm), Some(3));
        assert!(body.take_line(
            &phrases,
            &line("Schwere Verletzung erkannt - Oberkörper - Behandlung der Stufe 1 erforderlich"),
            Some(0.5)
        ));
        assert_eq!(
            (body.tier(Part::Chest), body.tier(Part::Belly)),
            (Some(1), Some(1)),
            "the torso is chest and belly"
        );
        assert!(body.take_line(
            &phrases,
            &line("Moderate Injury Detected - Right Leg - Tier 2 Treatment Required"),
            None
        ));
        assert_eq!(body.tier(Part::RightLeg), Some(2));
        assert_eq!(body.worst(), Some(1));
        assert_eq!(body.tier(Part::Head), None);
        // A lighter injury of a part keeps the worse one; another notification marks nothing.
        body.take_line(
            &phrases,
            &line("Leichte Verletzung erkannt - Oberkörper - Behandlung der Stufe 3 erforderlich"),
            None,
        );
        assert_eq!(body.tier(Part::Chest), Some(1));
        assert!(!body.take_line(&phrases, &line("Bauplan erhalten: Helm"), None));
        assert!(
            !body.take_line(&phrases, &line("Leichte Verletzung erkannt - Flügel - Stufe 3"), None),
            "unknown part"
        );
    }

    #[test]
    fn without_a_number_the_severity_gives_the_tier() {
        assert_eq!(tier_of("Severe Injury Detected - Head", Severity::Severe), 1);
        assert_eq!(tier_of("Minor Injury Detected - Head", Severity::Minor), 3);
        assert_eq!(
            tier_of("Leichte Verletzung erkannt - Kopf - Behandlung der Stufe 2 erforderlich", Severity::Minor),
            2
        );
    }

    #[test]
    fn death_spawn_or_a_full_health_again_clear_the_injuries() {
        let mut body = Body::default();
        body.step(Some(0.8), Some(0), Some(0));
        body.hurt(Part::Head, 2, Some(0.8));
        body.step(Some(0.9), Some(0), Some(0));
        assert!(body.any(), "still below full");
        body.step(Some(1.0), Some(0), Some(0));
        assert!(!body.any(), "the bed healed health and injury");

        // An injury at full health stands while the health stays full, and goes with the next death.
        body.hurt(Part::LeftLeg, 3, Some(1.0));
        body.step(Some(1.0), Some(0), Some(0));
        assert!(body.any(), "full health without a dip is no healing");
        body.step(Some(0.0), Some(1), Some(0));
        assert!(!body.any(), "died");

        body.hurt(Part::RightArm, 1, Some(0.4));
        body.step(Some(1.0), Some(1), Some(1));
        assert!(!body.any(), "spawned again");
    }

    #[test]
    fn the_card_keeps_its_sides_and_reads_back_what_it_saved() {
        let card = Card::default();
        assert!(card.on);
        assert!(card.left.is_empty() && card.right.is_empty(), "no large tiles from the start");
        assert_eq!(Card::of_value(Some(&card.to_value())), card);
        assert_eq!((card.width_halves, card.height_halves), (4, 6), "two cells wide, three rows high");
        let chosen = Card {
            on: true,
            left: vec!["puls".into()],
            right: vec!["durst".into()],
            width_halves: 1,
            height_halves: 1,
        };
        assert_eq!(Card::of_value(Some(&chosen.to_value())), chosen);
        assert_eq!(Card::of_value(None), card);
        // A size beyond the steps is the size as shipped.
        let odd = Value::Object(vec![("breite_halbe".into(), Value::int(9)), ("hoehe_halbe".into(), Value::int(0))]);
        assert_eq!((Card::of_value(Some(&odd)).width_halves, Card::of_value(Some(&odd)).height_halves), (4, 6));
        let mut card = Card { on: false, left: vec!["puls".into()], right: Vec::new(), ..Card::default() };
        assert!(card.show("druck") && card.right == ["druck"]);
        assert!(!card.show("puls"), "once only");
        assert!(!card.show("gibt_es_nicht"));
        let broken = Value::Object(vec![
            ("an".into(), Value::Bool(false)),
            ("links".into(), Value::Array(vec![Value::str("puls"), Value::str("gibt_es_nicht"), Value::str("puls")])),
        ]);
        assert_eq!(
            Card::of_value(Some(&broken)),
            Card { on: false, left: vec!["puls".into()], right: Vec::new(), ..Card::default() }
        );
    }

    #[test]
    fn the_tail_starts_at_the_end_reads_whole_lines_and_starts_over_on_a_new_log() {
        let dir = crate::testdir::fresh("biometrie-tail");
        let path = dir.join("Game.log");
        std::fs::write(&path, "alt 1\nalt 2\n").unwrap();
        let mut tail = Tail::new(&path);
        assert_eq!(tail.lines(), (Vec::new(), false), "the first look only takes the end");
        let append = |text: &str| {
            use std::io::Write;
            std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(text.as_bytes()).unwrap();
        };
        append("neu 1\nneu ");
        assert_eq!(tail.lines(), (vec!["neu 1".to_string()], false));
        append("2\r\n");
        assert_eq!(tail.lines(), (vec!["neu 2".to_string()], false));
        std::fs::write(&path, "frisch\n").unwrap();
        assert_eq!(tail.lines(), (vec!["frisch".to_string()], true));
        assert_eq!(Tail::new(dir.join("fehlt.log")).lines(), (Vec::new(), false));
    }
}
