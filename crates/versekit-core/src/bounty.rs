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

//! The bounty per kill of a standing contract ("A Call to Arms"): the log names every payment as a notification
//! of its own (`500 aUEC erhalten`), without a contract id and without a total. While such a contract runs,
//! these notifications are counted; the same wording after the end of any contract is its reward and not one.
//!
//! The count holds for one game session. It ends with the contract and with a regular end of the game. A game
//! closed by its window or by a crash keeps the contracts for about a quarter of an hour, so a log that begins
//! within that time carries the count on.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::contracts::{self, Kind, NULL_ID, Patterns};
use crate::logtime::seconds;
use crate::mission_log::clean;
use crate::text::{decode_ignore, lines_universal};

/// The game text of the title of the contract that pays per kill.
const TITLE_KEY: &str = "cdf_openbounty_title_001=";
/// The game text of the notification of a payment; `%i` is the amount.
const REWARD_KEY: &str = "text_UEC_reward_text=";
const TITLE: &str = "A Call to Arms";
/// The notification in German and English: before and after the amount.
const REWARDS: [(&str, &str); 2] = [("", " aUEC erhalten"), ("Awarded ", " aUEC")];
const NOTIFICATION: &str = "Added notification \"";
const LOG_START: &str = "Log started on";
/// The two ways a log says the player left on purpose.
const REGULAR_END: [&str; 2] = ["reason=Quit via console command", "Player requested disconnect"];
/// So long the game keeps the contracts of a player whose game was closed without leaving.
pub const CARRY_SECONDS: i64 = 15 * 60;
/// A payment so soon after the end of a contract is that contract's reward.
const REWARD_SECONDS: i64 = 3;

/// The literal parts of the lines the counter looks at, beside those of the contracts.
pub const TEXT_MARKERS: [&str; 3] = [LOG_START, REGULAR_END[0], REGULAR_END[1]];

/// The wording the counter reads the log with.
#[derive(Clone, Debug)]
pub struct Words {
    patterns: Patterns,
    titles: Vec<String>,
    rewards: Vec<(String, String)>,
}

impl Default for Words {
    fn default() -> Words {
        Words::build(&[])
    }
}

impl Words {
    /// The wording of the language files, with German and English behind it.
    pub fn build(ini_files: &[PathBuf]) -> Words {
        let mut titles = vec![TITLE.to_string()];
        let mut rewards: Vec<(String, String)> = REWARDS.map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
        for path in ini_files {
            let Ok(bytes) = fs::read(path) else { continue };
            for line in lines_universal(&decode_ignore(&bytes)) {
                if let Some(value) = line.strip_prefix(TITLE_KEY) {
                    let title = clean(value);
                    if !title.is_empty() && !titles.contains(&title) {
                        titles.push(title);
                    }
                } else if let Some((before, after)) = line.strip_prefix(REWARD_KEY).and_then(|v| v.split_once("%i")) {
                    let words = (before.trim_start().to_string(), after.trim_end().to_string());
                    // A wording of the amount alone would count every notification that is a number.
                    if !(words.0.is_empty() && words.1.is_empty()) && !rewards.contains(&words) {
                        rewards.push(words);
                    }
                }
            }
        }
        Words { patterns: Patterns::build(ini_files), titles, rewards }
    }

    /// Whether a contract of this title (without our marks) pays per kill.
    pub fn pays_per_kill(&self, title: &str) -> bool {
        self.titles.iter().any(|t| t == title)
    }

    /// The amount of a payment notification in this line, which carries no contract.
    fn amount(&self, line: &str) -> Option<i64> {
        let at = line.find(NOTIFICATION)? + NOTIFICATION.len();
        let end = at + line[at..].find('"')?;
        if contracts::identifiers(line, at).0 != NULL_ID {
            return None;
        }
        let text = line[at..end].trim_end().trim_end_matches(':').trim_end();
        self.rewards.iter().find_map(|(before, after)| {
            let number = text.strip_prefix(before.as_str())?.strip_suffix(after.as_str())?;
            let digits: String = number.chars().filter(|c| !matches!(c, ',' | '.' | '\u{a0}')).collect();
            let all = !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit());
            digits.parse::<i64>().ok().filter(|n| all && *n > 0)
        })
    }
}

/// One payment per kill.
#[derive(Clone, Debug, PartialEq)]
pub struct Award {
    /// Seconds since 1970 (UTC).
    pub time: i64,
    pub amount: i64,
}

/// What a standing contract has brought in this game session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub count: u32,
    pub amount: i64,
}

/// Follows the log, line after line in its order.
#[derive(Clone, Debug, Default)]
pub struct Counter {
    words: Words,
    /// The running contracts that pay per kill: mission id → title.
    open: HashMap<String, String>,
    tally: HashMap<String, Tally>,
    /// The player left on purpose and has not taken such a contract since.
    left_regularly: bool,
    /// The last stamp seen.
    last: Option<i64>,
    /// The time of the last end notice of any contract.
    ended: Option<i64>,
    /// The stamps of the payments counted in this session: a piece of the log read twice counts once.
    seen: HashSet<String>,
}

fn stamp(line: &str) -> Option<i64> {
    let rest = line.strip_prefix('<')?;
    seconds(&rest[..rest.find('>')?])
}

impl Counter {
    pub fn new(words: Words) -> Counter {
        Counter { words, ..Counter::default() }
    }

    pub fn words(&self) -> &Words {
        &self.words
    }

    /// The counts of this session by title.
    pub fn tallies(&self) -> &HashMap<String, Tally> {
        &self.tally
    }

    /// The tally of the contract of this title; `None` when it does not pay per kill.
    pub fn tally(&self, title: &str) -> Option<Tally> {
        self.words.pays_per_kill(title).then(|| self.tally.get(title).copied().unwrap_or_default())
    }

    /// Reads a piece of the log and gives the payments in it.
    pub fn text(&mut self, text: &str) -> Vec<Award> {
        let mut found = Vec::new();
        for line in text.lines() {
            found.extend(self.line(line));
        }
        if let Some(time) = text.lines().rev().find_map(stamp) {
            self.last = Some(time);
        }
        found
    }

    /// Reads one line of the log; a payment per kill comes back.
    pub fn line(&mut self, line: &str) -> Option<Award> {
        if line.contains(LOG_START) {
            let start = stamp(line);
            let carried =
                !self.left_regularly && start.zip(self.last).is_some_and(|(now, then)| now - then <= CARRY_SECONDS);
            if !carried {
                self.tally.clear();
            }
            self.open.clear();
            self.left_regularly = false;
            self.ended = None;
            self.seen.clear();
            self.last = start;
            return None;
        }
        if REGULAR_END.iter().any(|mark| line.contains(mark)) {
            self.tally.clear();
            self.left_regularly = true;
        }
        if !contracts::TEXT_MARKERS.iter().any(|mark| line.contains(mark)) {
            return None;
        }
        let time = stamp(line);
        self.last = time.or(self.last);
        for event in contracts::events_from_text(line, &self.words.patterns) {
            let title = clean(&event.title);
            match event.kind {
                Kind::Left => self.open.clear(),
                Kind::Accept => {
                    if self.words.pays_per_kill(&title) {
                        self.open.insert(event.mission_id, title);
                        self.left_regularly = false;
                    }
                }
                // An objective id: only an objective ended.
                Kind::End if !event.objective_id.is_empty() => {}
                Kind::End => {
                    if !title.is_empty() {
                        self.ended = time;
                    }
                    let id = event.mission_id;
                    let gone = if self.open.contains_key(&id) {
                        self.open.remove(&id)
                    } else if id.is_empty() || id == NULL_ID {
                        let key = self.open.iter().find(|(_, t)| **t == title).map(|(k, _)| k.clone());
                        key.and_then(|k| self.open.remove(&k))
                    } else {
                        None
                    };
                    if let Some(title) = gone.filter(|t| !self.open.values().any(|o| o == t)) {
                        self.tally.remove(&title);
                    }
                }
            }
        }
        // One title is enough: two running at once are paid into the same count.
        let title = self.open.values().min()?.clone();
        let amount = self.words.amount(line)?;
        let time = time?;
        if self.ended.is_some_and(|then| time - then <= REWARD_SECONDS) {
            return None;
        }
        if !self.seen.insert(line.split('>').next()?.to_string()) {
            return None;
        }
        let tally = self.tally.entry(title).or_default();
        tally.count += 1;
        tally.amount += amount;
        Some(Award { time, amount })
    }
}

/// The logs kept beside the running `Game.log` that lead up to it without a longer pause, oldest first: a count
/// may be carried over from them.
pub fn earlier_logs(game_log: &Path, start: i64) -> Vec<PathBuf> {
    let Some(folder) = game_log.parent().map(|p| p.join("logbackups")) else { return Vec::new() };
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let mut kept: Vec<(i64, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("log")))
        .filter_map(|e| {
            let written = e.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            Some((i64::try_from(written.as_secs()).ok()?, e.path()))
        })
        .collect();
    kept.sort();
    let mut chain = Vec::new();
    let mut next = start;
    // Three restarts in a row are plenty.
    for (written, path) in kept.into_iter().rev().take(3) {
        if next - written > CARRY_SECONDS {
            break;
        }
        let Ok(bytes) = fs::read(&path) else { break };
        let first = decode_ignore(&bytes).lines().find_map(stamp);
        chain.push(path);
        let Some(first) = first else { break };
        next = first;
    }
    chain.reverse();
    chain
}

/// The start of a log: the stamp of its first line that says it started.
pub fn log_start(text: &str) -> Option<i64> {
    text.lines().find(|l| l.contains(LOG_START)).and_then(stamp)
}

#[cfg(test)]
mod tests;
