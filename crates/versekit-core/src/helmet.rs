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

//! Whether the player wears the helmet, from the lines of the Game.log, and the reminder to put it back on.
//!
//! The log names every item that comes to a port of the player: `<AttachmentReceived> Player[…] Attachment[id, class,
//! number] … Port[…]`. A helmet that is worn sits at `Armor_Helmet`. Taken off, it goes to a hand and then to the
//! hook at the belt (`helmethook_attach`); put on, it goes from the hand back to `Armor_Helmet`. A new body (spawn,
//! respawn) and the corpse of the own body make the state unknown until the next line about a helmet.

use std::sync::LazyLock;

use regex::Regex;

use crate::language::{self, Lang};
use crate::logtime::{seconds, time_of};
use crate::paths::Paths;

/// The settings of the reminder.
pub mod keys {
    /// The reminder on or off.
    pub const ON: &str = "overlay_warnung_helm";
    /// Seconds the helmet is off before the line comes.
    pub const AFTER: &str = "overlay_warnung_helm_nach";
    /// A sound when the line comes.
    pub const SOUND: &str = "overlay_warnung_helm_ton";
}

/// The reminder without a setting: on, after ten seconds, without a sound.
pub const ON_DEFAULT: bool = true;
pub const AFTER_DEFAULT: i64 = 10;
/// The seconds a setting may ask for.
pub const AFTER_RANGE: (i64, i64) = (10, 600);
pub const SOUND_DEFAULT: bool = false;

/// The Lucide symbol of the line.
pub const ICON: &str = "hard-hat";

/// The port of a helmet that is worn.
const WORN_PORT: &str = "Armor_Helmet";
/// The port of the body: a new body is a spawn.
const BODY_PORT: &str = "Body_ItemPort";
/// The mark of the lines that can say something about the helmet.
const ATTACHMENT_MARK: &str = "<AttachmentReceived>";
const CORPSE_MARK: &str = "CSCActorCorpseUtils";

static ATTACHMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<AttachmentReceived> Player\[([^\]]*)\] Attachment\[([^,\]]*), [^,\]]*, (\d+)\].*?Port\[([^\]]*)\]")
        .expect("fester Ausdruck")
});
static CORPSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"CSCActorCorpseUtils.*?Item '[^' ]*?_(\d+) - .*?Port Name 'Body_ItemPort'").expect("fester Ausdruck")
});

/// The settings of the reminder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reminder {
    pub on: bool,
    /// Seconds the helmet is off before the line comes.
    pub after: i64,
    /// A sound when the line comes, once each time.
    pub sound: bool,
}

impl Default for Reminder {
    fn default() -> Reminder {
        Reminder { on: ON_DEFAULT, after: AFTER_DEFAULT, sound: SOUND_DEFAULT }
    }
}

impl Reminder {
    pub fn read(paths: &Paths) -> Reminder {
        Reminder {
            on: paths.setting_bool(keys::ON, ON_DEFAULT),
            after: paths.setting_int(keys::AFTER, AFTER_DEFAULT, Some(AFTER_RANGE.0), Some(AFTER_RANGE.1)),
            sound: paths.setting_bool(keys::SOUND, SOUND_DEFAULT),
        }
    }
}

/// What the log says about the helmet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Worn {
    /// Nothing known: no line yet, or a new body without a helmet line after it.
    #[default]
    Unknown,
    On,
    /// Taken off at this moment (seconds, UTC).
    Off {
        since: i64,
    },
}

impl Worn {
    /// The seconds until the reminder is due at `now`: zero when it is due, `None` while the helmet is on, unknown or
    /// the reminder is off.
    pub fn due_in(self, reminder: &Reminder, now: i64) -> Option<i64> {
        match self {
            Worn::Off { since } if reminder.on => Some((since + reminder.after - now).max(0)),
            _ => None,
        }
    }
}

/// The state of the helmet, taken line by line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Helmet {
    /// The item that sat at the helmet port last.
    item: Option<String>,
    /// The number of the own body last brought.
    body: Option<String>,
    worn: Worn,
    /// The weapons carried, read from the same lines.
    weapons: crate::weapons::Weapons,
}

impl Helmet {
    pub fn worn(&self) -> Worn {
        self.worn
    }

    /// The classes of the weapons carried, the one in the hand first.
    pub fn weapons(&self) -> Vec<String> {
        self.weapons.carried()
    }

    /// Takes the lines of `text`; only lines of the player `own` count (every player without a name). `now` stands
    /// for the moment of a line without a stamp. Gives whether the state changed.
    pub fn take(&mut self, text: &str, own: Option<&str>, now: i64) -> bool {
        self.weapons.take(text, own);
        if !text.contains(ATTACHMENT_MARK) && !text.contains(CORPSE_MARK) {
            return false;
        }
        let before = self.worn;
        for line in text.split(['\n', '\r']) {
            self.line(line, own, now);
        }
        self.worn != before
    }

    fn line(&mut self, line: &str, own: Option<&str>, now: i64) {
        if let Some(c) = ATTACHMENT.captures(line) {
            if own.is_some_and(|own| !own.eq_ignore_ascii_case(&c[1])) {
                return;
            }
            let (item, port) = (&c[2], &c[4]);
            if port == BODY_PORT {
                self.body = Some(c[3].to_string());
                self.item = None;
                self.worn = Worn::Unknown;
            } else if port == WORN_PORT {
                self.item = Some(item.to_string());
                self.worn = Worn::On;
            } else if self.item.as_deref() == Some(item) && self.worn == Worn::On {
                let since = seconds(time_of(line)).filter(|s| *s != 0).unwrap_or(now);
                self.worn = Worn::Off { since };
            }
        } else if let Some(c) = CORPSE.captures(line)
            && self.body.as_deref() == Some(&c[1])
        {
            self.item = None;
            self.worn = Worn::Unknown;
        }
    }
}

/// The line of the overlay in `lang`.
pub fn text_in(lang: Lang) -> String {
    language::t_in(lang, "ov_warn_helm")
}

#[cfg(test)]
mod tests;
