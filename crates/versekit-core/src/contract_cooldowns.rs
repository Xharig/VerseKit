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

//! When a contract of the mission log can be taken again.
//!
//! The wait after a contract ended is the personal cooldown the game data state per contract (`warte` of a title in
//! the section `angaben` of the reputation table `auftragsruf.json`, in minutes, `warte_streuung` for how far it
//! varies either way). The log names a contract by its displayed title only, so a title leads to the keys of the
//! language files it stands for ([`ContractIndex::candidates`]), and a cooldown is given only where every one of
//! them states one: a key without it gives none, nothing is guessed.
//!
//! Where the keys state different waits, the lowest is taken and the answer is marked approximate
//! ([`Cooldown::approx`]), as it is where the game varies the wait, or where the table comes from scmdb's file, which
//! states no variation. A countdown after a failure needs every key to state that the contract can be taken again after
//! failing it ([`Cooldowns::after`]); a key that says no, or says nothing, gives none.
//!
//! The question the pages ask is [`Cooldowns::available_at`]: the second since 1970 (UTC, the zone of the game log)
//! from which a contract of the log can be taken again, for a contract that ended completed or failed.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::contract_ends::Ended;
use crate::injection::reputation::{CACHE_FILE, TERMS_FROM_GAME, key};
use crate::jsonio::{self, Value};
use crate::language::{Arg, tf};
use crate::logtime;
use crate::mission_log::{self, ContractIndex, Mission};
use crate::paths::Paths;

/// The section of the reputation table with the terms of a contract.
const TERMS: &str = "angaben";
/// The personal cooldown in the terms of a contract, one number or `[least, most]`.
const WAIT: &str = "warte";
/// How far that cooldown varies either way.
const SPREAD: &str = "warte_streuung";
/// The cooldown after abandoning a contract, one number or `[least, most]`.
const WAIT_ABORT: &str = "warte_abbruch";
/// How far that cooldown varies either way.
const SPREAD_ABORT: &str = "warte_abbruch_streuung";
/// Whether the contract can be taken again after failing it.
const AGAIN_FAILED: &str = "wieder_fehlschlag";
/// Which source the terms come from.
const SOURCE: &str = "angaben_quelle";

/// What a title waits after it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cooldown {
    /// The least the keys of the title wait, in minutes (at least 1).
    pub least: i64,
    /// The most they wait, in minutes.
    pub most: i64,
    /// How far the game varies the wait either way, in minutes; 0 where it states none.
    pub spread: i64,
    /// Not sure to the minute: the keys differ, the wait varies, or the source states no variation.
    pub approx: bool,
}

impl Cooldown {
    /// The wait the countdown runs to, in seconds: the least of the keys.
    pub fn seconds(&self) -> i64 {
        self.least * 60
    }
}

/// From when a contract of the log can be taken again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Available {
    /// Seconds since 1970 (UTC).
    pub at: i64,
    pub cooldown: Cooldown,
}

impl Available {
    /// The seconds left at `now` (UTC, seconds since 1970); `None` once the time has come.
    pub fn remaining(&self, now: i64) -> Option<i64> {
        let left = self.at - now;
        (left > 0).then_some(left)
    }
}

/// A contract that ended in this session and waits to be taken again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub title: String,
    /// Seconds since 1970 (UTC) from which it can be taken again.
    pub at: i64,
    /// The wait is not sure to the minute ([`Cooldown::approx`]).
    pub approx: bool,
}

impl Waiting {
    /// The line of the overlay at `now`, "title · available in: 25:00"; `None` once the time has come.
    pub fn line(&self, now: i64) -> Option<String> {
        let left = self.at - now;
        let title = without_emphasis(&self.title);
        (left > 0)
            .then(|| tf("ov_a_wartet", &[("0", Arg::from(title.as_str())), ("1", Arg::from(label(left, self.approx)))]))
    }
}

/// The title without the emphasis tags of the game (`<EM4>`, `</EM4>`); what stands between them stays.
fn without_emphasis(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    let mut rest = title;
    while let Some(start) = rest.find('<') {
        let tag = &rest[start..];
        let end = tag.find('>').map(|e| e + 1);
        let name = end.map(|e| tag[1..e - 1].trim_start_matches('/'));
        match (end, name) {
            (Some(end), Some(name))
                if name.len() > 2 && name.starts_with("EM") && name[2..].bytes().all(|b| b.is_ascii_digit()) =>
            {
                out.push_str(&rest[..start]);
                rest = &tag[end..];
            }
            _ => {
                out.push_str(&rest[..=start]);
                rest = &rest[start + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// One wait of a key: least and most minutes and the spread either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Wait {
    least: i64,
    most: i64,
    spread: i64,
}

/// What one key of the terms states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Terms {
    /// The wait after completing or failing; `None` where the key states only one after abandoning.
    wait: Option<Wait>,
    again_failed: Option<bool>,
    abort: Option<Wait>,
}

/// The cooldowns of the terms and the way from a displayed title to them.
#[derive(Default)]
pub struct Cooldowns {
    /// Every key of the terms (lower case, without `@`), `None` where it states no cooldown.
    by_key: HashMap<String, Option<Terms>>,
    /// Does the source of the terms state how far a wait varies?
    spread_known: bool,
    index: std::sync::Arc<ContractIndex>,
}

/// A whole number of at least 1 minute.
fn minutes_of(value: Option<&Value>) -> Option<i64> {
    match value {
        Some(Value::Int(text)) => text.parse::<i64>().ok().filter(|m| *m > 0),
        Some(Value::Float(x)) if x.is_finite() => Some(x.round() as i64).filter(|m| *m > 0),
        _ => None,
    }
}

/// The wait under `name` with its spread under `spread_name`, where it states one.
fn wait_of(entry: &Value, name: &str, spread_name: &str) -> Option<Wait> {
    let (least, most) = match entry.get(name) {
        // A list of any length (`[15, 30]`, one entry, several): from its least to its most.
        Some(Value::Array(list)) if !list.is_empty() => {
            let all: Option<Vec<i64>> = list.iter().map(|m| minutes_of(Some(m))).collect();
            let all = all?;
            (all.iter().copied().min()?, all.iter().copied().max()?)
        }
        other => {
            let one = minutes_of(other)?;
            (one, one)
        }
    };
    let spread = match entry.get(spread_name) {
        Some(Value::Int(text)) => text.parse::<i64>().ok().filter(|s| *s > 0).unwrap_or(0),
        _ => 0,
    };
    Some(Wait { least, most, spread })
}

fn terms_of(entry: &Value) -> Option<Terms> {
    let wait = wait_of(entry, WAIT, SPREAD);
    let abort = wait_of(entry, WAIT_ABORT, SPREAD_ABORT);
    if wait.is_none() && abort.is_none() {
        return None;
    }
    let again_failed = match entry.get(AGAIN_FAILED) {
        Some(Value::Bool(flag)) => Some(*flag),
        _ => None,
    };
    Some(Terms { wait, again_failed, abort })
}

impl Cooldowns {
    /// From the reputation table of the data folder and the language files of the installation.
    pub fn load(paths: &Paths, ini_files: &[PathBuf]) -> Cooldowns {
        let table = jsonio::read_json(&paths.app_file(CACHE_FILE)).unwrap_or(Value::Null);
        Cooldowns::of(&table, ini_files)
    }

    /// From a parsed reputation table and the given language files. The index over the language files takes
    /// seconds: build this where it does not block a page.
    pub fn of(table: &Value, ini_files: &[PathBuf]) -> Cooldowns {
        let Some(Value::Object(terms)) = table.get(TERMS) else { return Cooldowns::default() };
        let by_key: HashMap<String, Option<Terms>> =
            terms.iter().map(|(title, entry)| (key(title), terms_of(entry))).collect();
        if by_key.values().all(Option::is_none) {
            return Cooldowns::default();
        }
        Cooldowns {
            by_key,
            spread_known: table.get(SOURCE).and_then(Value::as_str) == Some(TERMS_FROM_GAME),
            index: ContractIndex::shared_strict(ini_files),
        }
    }

    /// No contract with a cooldown known?
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    /// The longest wait any key states, in seconds; 0 where none is known. A contract that ended longer ago than
    /// this has no countdown left.
    pub fn longest_seconds(&self) -> i64 {
        let most = |wait: Option<Wait>| wait.map_or(0, |w| w.most);
        self.by_key.values().flatten().map(|t| most(t.wait).max(most(t.abort))).max().unwrap_or(0) * 60
    }

    /// What the contract with this displayed title waits after it ended, where every key it stands for states a
    /// cooldown; `after_failure` for a contract that failed, which waits only where it can be taken again.
    pub fn after(&self, title: &str, after_failure: bool) -> Option<Cooldown> {
        let keys = self.index.candidates(title);
        if keys.is_empty() {
            return None;
        }
        let terms: Vec<Terms> = keys.iter().map(|k| self.by_key.get(k).copied().flatten()).collect::<Option<_>>()?;
        if after_failure && terms.iter().any(|t| t.again_failed != Some(true)) {
            return None;
        }
        let waits: Vec<Wait> = terms.iter().map(|t| t.wait).collect::<Option<_>>()?;
        self.cooldown_of(&waits)
    }

    /// What the contract with this displayed title waits after it was abandoned, where every key it stands for
    /// states a wait for that.
    pub fn after_abort(&self, title: &str) -> Option<Cooldown> {
        let keys = self.index.candidates(title);
        if keys.is_empty() {
            return None;
        }
        let waits: Vec<Wait> =
            keys.iter().map(|k| self.by_key.get(k).copied().flatten().and_then(|t| t.abort)).collect::<Option<_>>()?;
        self.cooldown_of(&waits)
    }

    fn cooldown_of(&self, waits: &[Wait]) -> Option<Cooldown> {
        let least = waits.iter().map(|w| w.least).min()?;
        let most = waits.iter().map(|w| w.most).max()?;
        let spread = waits.iter().map(|w| w.spread).max()?;
        Some(Cooldown { least, most, spread, approx: least != most || spread > 0 || !self.spread_known })
    }

    /// The contracts of this session that cannot be taken again at `now` (UTC, seconds since 1970), by the time they
    /// can, soonest first. A later end of the same title replaces the earlier one, as in the mission log: the wait
    /// starts anew, and a later end without a wait leaves none.
    pub fn waiting(&self, ended: &[Ended], now: i64) -> Vec<Waiting> {
        let mut last: Vec<(&str, Option<Available>)> = Vec::new();
        for end in ended {
            let mission = Mission {
                name: end.title.clone(),
                when: String::new(),
                until: end.until.clone(),
                state: end.state.to_string(),
                goals_done: 0,
                goals_total: 0,
                blueprints: Vec::new(),
                source: String::new(),
                shared: false,
            };
            let available = self.available_at(&mission);
            match last.iter_mut().find(|(title, _)| *title == end.title) {
                Some(slot) => slot.1 = available,
                None => last.push((&end.title, available)),
            }
        }
        let mut waiting: Vec<Waiting> = last
            .into_iter()
            .filter_map(|(title, available)| {
                let available = available.filter(|a| a.remaining(now).is_some())?;
                Some(Waiting { title: title.to_string(), at: available.at, approx: available.cooldown.approx })
            })
            .collect();
        waiting.sort_by_key(|w| w.at);
        waiting
    }

    /// From when the contract of the log can be taken again: its end plus the wait, for a contract that ended
    /// completed, failed or abandoned and states an end; `None` for any other contract or where no wait is known.
    pub fn available_at(&self, mission: &Mission) -> Option<Available> {
        let cooldown = match mission.state.as_str() {
            mission_log::COMPLETED => self.after(&mission.name, false),
            mission_log::FAILED => self.after(&mission.name, true),
            mission_log::ABORTED => self.after_abort(&mission.name),
            _ => return None,
        };
        let ended = logtime::seconds(&mission.until)?;
        let cooldown = cooldown?;
        Some(Available { at: ended + cooldown.seconds(), cooldown })
    }
}

/// The time left as the page shows it: days (0 below a day) and the rest, `mm:ss` below an hour, else `h:mm:ss`
/// (`hh:mm:ss` behind days).
pub fn clock(seconds: i64) -> (i64, String) {
    let seconds = seconds.max(0);
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (hours, minutes, secs) = (rest / 3600, rest % 3600 / 60, rest % 60);
    let text = if days > 0 {
        format!("{hours:02}:{minutes:02}:{secs:02}")
    } else if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    };
    (days, text)
}

/// The line under the state of a contract in the current language: "available in: 25:00", with "approx." where the
/// wait is not sure to the minute, and days in front where it takes a day or more.
pub fn label(remaining: i64, approx: bool) -> String {
    let (days, rest) = clock(remaining);
    let time = if days > 0 { tf("s_al_cd_tage", &[("0", Arg::from(days)), ("1", Arg::from(rest))]) } else { rest };
    tf(if approx { "s_al_cd_ca" } else { "s_al_cd" }, &[("0", Arg::from(time))])
}

/// What the line stands for, one sentence in the current language: the wait the game data state, with its spread.
pub fn explanation(cooldown: &Cooldown) -> String {
    let mut span = if cooldown.least == cooldown.most {
        cooldown.least.to_string()
    } else {
        format!("{}–{}", cooldown.least, cooldown.most)
    };
    if cooldown.spread > 0 {
        span = format!("{span} (±{})", cooldown.spread);
    }
    tf(if cooldown.approx { "s_al_cd_tipp_ca" } else { "s_al_cd_tipp" }, &[("0", Arg::from(span))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ini(tag: &str, lines: &[&str]) -> (crate::testdir::Dir, Vec<PathBuf>) {
        let dir = crate::testdir::Dir::new(tag);
        let file = dir.path().join("global.ini");
        std::fs::write(&file, format!("\u{feff}{}\r\n", lines.join("\r\n"))).unwrap();
        (dir, vec![file])
    }

    fn table(text: &str) -> Value {
        jsonio::loads(text).expect("json")
    }

    fn mission(name: &str, state: &str, until: &str) -> Mission {
        Mission {
            name: name.to_string(),
            when: "2026-11-26T09:00:00".to_string(),
            until: until.to_string(),
            state: state.to_string(),
            goals_done: 0,
            goals_total: 0,
            blueprints: Vec::new(),
            source: String::new(),
            shared: false,
        }
    }

    const LINES: [&str; 9] = [
        "Corpses_Title=Recover Corpses <EM4>[BP]</EM4>",
        "Death_Title=Need a death at Asteroid Base <EM4>[300 REP]</EM4>",
        "Trap_Title_001=Setting a Trap",
        "Trap_Title_002=Setting a Trap",
        "Twin_A_Title=Same Name",
        "Twin_B_Title=Same Name",
        "Silent_Title=Silent Strike",
        "Fresh_Title=Fresh Start",
        "Once_Title=Once Only",
    ];

    fn sample(source: &str) -> (crate::testdir::Dir, Cooldowns) {
        let (dir, files) = ini("cooldowns", &LINES);
        let text = format!(
            r#"{{"format": 3, "angaben_quelle": "{source}", "angaben": {{
                "death_title": {{"warte": 45, "warte_streuung": 10, "warte_abbruch": 15, "wieder_fehlschlag": true}},
                "trap_title_001": {{"warte": 15, "wieder_fehlschlag": true}},
                "trap_title_002": {{"warte": 60, "wieder_fehlschlag": true}},
                "corpses_title": {{"warte_abbruch": 1, "warte_abbruch_streuung": 1, "wieder_abbruch": false}},
                "twin_a_title": {{"warte": 30}},
                "twin_b_title": {{"rang": "Neutral"}},
                "silent_title": {{"warte": 2880, "wieder_fehlschlag": true}},
                "once_title": {{"warte": 20, "wieder_fehlschlag": false}}
            }}}}"#
        );
        (dir, Cooldowns::of(&table(&text), &files))
    }

    #[test]
    fn a_title_waits_what_the_game_data_state_for_it() {
        let (_dir, cooldowns) = sample("spieldaten");
        let silent = cooldowns.after("Silent Strike", false).expect("states a wait");
        assert_eq!((silent.least, silent.most, silent.approx), (2880, 2880, false));
        assert_eq!(silent.seconds(), 172_800);
    }

    #[test]
    fn a_varying_wait_or_differing_variants_are_marked_approximate() {
        let (_dir, cooldowns) = sample("spieldaten");
        let death = cooldowns.after("Need a death at Asteroid Base <EM4>[300 REP]</EM4>", false).unwrap();
        assert_eq!((death.least, death.spread, death.approx), (45, 10, true));
        let trap = cooldowns.after("Setting a Trap", false).unwrap();
        assert_eq!((trap.least, trap.most, trap.approx), (15, 60, true));
    }

    #[test]
    fn a_key_without_a_wait_or_an_unknown_title_gives_none() {
        let (_dir, cooldowns) = sample("spieldaten");
        assert_eq!(cooldowns.after("Same Name", false), None, "one of two keys states none");
        assert_eq!(cooldowns.after("Fresh Start", false), None, "no entry at all");
        assert_eq!(cooldowns.after("No Such Contract", false), None);
    }

    #[test]
    fn a_source_without_variation_is_always_approximate() {
        let (_dir, cooldowns) = sample("scmdb");
        assert!(cooldowns.after("Silent Strike", false).unwrap().approx);
        let (_dir, cooldowns) = sample("spieldaten");
        assert!(!cooldowns.after("Silent Strike", false).unwrap().approx);
    }

    #[test]
    fn available_from_the_end_for_ended_contracts_only() {
        let (_dir, cooldowns) = sample("spieldaten");
        let ended = logtime::seconds("2026-11-26T10:00:00").unwrap();
        let title = "Need a death at Asteroid Base <EM4>[300 REP]</EM4>";
        let done = cooldowns.available_at(&mission(title, "abgeschlossen", "2026-11-26T10:00:00"));
        let done = done.expect("completed");
        assert_eq!(done.at, ended + 45 * 60);
        assert_eq!(done.remaining(ended + 20 * 60), Some(25 * 60));
        assert_eq!(done.remaining(ended + 45 * 60), None, "over at the second");
        assert_eq!(done.remaining(ended + 46 * 60), None);
        let failed = cooldowns.available_at(&mission("Silent Strike", "fehlgeschlagen", "2026-11-26T10:00:00"));
        assert_eq!(failed.map(|a| a.at), Some(ended + 2880 * 60));
        for state in ["laeuft", "abgebrochen", "verfallen", ""] {
            assert_eq!(
                cooldowns.available_at(&mission("Silent Strike", state, "2026-11-26T10:00:00")),
                None,
                "{state}"
            );
        }
        assert_eq!(cooldowns.available_at(&mission("Silent Strike", "abgeschlossen", "")), None, "no end");
    }

    #[test]
    fn a_title_with_only_an_abort_wait_still_waits_after_abandoning_it() {
        let (_dir, cooldowns) = sample("spieldaten");
        let until = "2026-11-26T10:00:00";
        let ended = logtime::seconds(until).unwrap();
        let title = "Recover Corpses <EM4>[BP]</EM4>";
        let dropped = cooldowns.available_at(&mission(title, "abgebrochen", until)).expect("states an abort wait");
        assert_eq!(dropped.at, ended + 60);
        assert_eq!(cooldowns.available_at(&mission(title, "abgeschlossen", until)), None, "no wait after completing");
        assert_eq!(cooldowns.longest_seconds(), 2880 * 60);
    }

    #[test]
    fn an_abandoned_contract_waits_its_own_abort_cooldown() {
        let (_dir, cooldowns) = sample("spieldaten");
        let until = "2026-11-26T10:00:00";
        let ended = logtime::seconds(until).unwrap();
        let title = "Need a death at Asteroid Base <EM4>[300 REP]</EM4>";
        let dropped = cooldowns.available_at(&mission(title, "abgebrochen", until)).expect("states an abort wait");
        assert_eq!(dropped.at, ended + 15 * 60, "the abort wait, not the 45 of a completed run");
        assert_eq!((dropped.cooldown.spread, dropped.cooldown.approx), (0, false));
        // A title without an abort wait shows nothing after abandoning it.
        assert_eq!(cooldowns.available_at(&mission("Silent Strike", "abgebrochen", until)), None);
        let (_dir, files) = ini("cooldowns-abort", &["Spread_Title=Spread Job"]);
        let spread = Cooldowns::of(
            &table(
                r#"{"angaben_quelle": "spieldaten", "angaben": {"spread_title": {"warte": 45, "warte_abbruch": [1, 5], "warte_abbruch_streuung": 2}}}"#,
            ),
            &files,
        );
        let c = spread.after_abort("Spread Job").expect("abort wait");
        assert_eq!((c.least, c.most, c.spread, c.approx), (1, 5, 2, true));
    }

    #[test]
    fn nothing_counts_down_after_failing_a_contract_that_cannot_be_taken_again() {
        let (_dir, cooldowns) = sample("spieldaten");
        let until = "2026-11-26T10:00:00";
        assert!(cooldowns.available_at(&mission("Once Only", "abgeschlossen", until)).is_some());
        assert_eq!(cooldowns.available_at(&mission("Once Only", "fehlgeschlagen", until)), None);
        // A key that states nothing about it gives no countdown after a failure either.
        assert!(cooldowns.available_at(&mission("Same Name", "abgeschlossen", until)).is_none());
        let (_dir, files) = ini("cooldowns-flag", &["Flagless_Title=Flagless"]);
        let bare = Cooldowns::of(&table(r#"{"angaben": {"flagless_title": {"warte": 20}}}"#), &files);
        assert!(bare.available_at(&mission("Flagless", "abgeschlossen", until)).is_some());
        assert_eq!(bare.available_at(&mission("Flagless", "fehlgeschlagen", until)), None);
    }

    /// PTU 5.0 states the wait of a title as a list (`[15, 30]`): the reader keeps reading, the countdown runs to the
    /// least, the display says "about"; a list of one entry, of three and numbers with a fraction do the same.
    #[test]
    fn a_wait_stated_as_a_list_is_read_and_shown_as_a_span() {
        let (_dir, files) = ini(
            "cooldowns-list",
            &["Pair_Title=Pair Job", "Solo_Title=Solo Job", "Trio_Title=Trio Job", "Float_Title=Float Job"],
        );
        let cooldowns = Cooldowns::of(
            &table(
                r#"{"angaben_quelle": "spieldaten", "angaben": {"pair_title": {"warte": [15, 30]},
                "solo_title": {"warte": [20]}, "trio_title": {"warte": [30, 15, 45]}, "float_title": {"warte": [15.0, 30.0]}}}"#,
            ),
            &files,
        );
        let wait = |title: &str| cooldowns.after(title, false).map(|c| (c.least, c.most, c.approx));
        assert_eq!(wait("Pair Job"), Some((15, 30, true)));
        assert_eq!(wait("Solo Job"), Some((20, 20, false)));
        assert_eq!(wait("Trio Job"), Some((15, 45, true)));
        assert_eq!(wait("Float Job"), Some((15, 30, true)));
        assert_eq!(cooldowns.after("Pair Job", false).map(|c| c.seconds()), Some(15 * 60));
        assert_eq!(cooldowns.longest_seconds(), 45 * 60);
    }

    fn ended(title: &str, until: &str, state: &'static str) -> Ended {
        Ended { id: format!("{title}{until}"), title: title.to_string(), until: until.to_string(), state }
    }

    #[test]
    fn only_contracts_that_still_wait_stand_in_the_list_with_the_last_end_of_each_title_soonest_first() {
        let (_dir, cooldowns) = sample("spieldaten");
        let at = |text: &str| logtime::seconds(text).unwrap();
        let list = [
            ended("Silent Strike", "2026-11-26T09:00:00", mission_log::COMPLETED),
            ended("Need a death at Asteroid Base <EM4>[300 REP]</EM4>", "2026-11-26T10:00:00", mission_log::COMPLETED),
            // Over before now: gone.
            ended("Fresh Start", "2026-11-26T08:00:00", mission_log::COMPLETED),
            ended("Setting a Trap", "2026-11-26T08:00:00", mission_log::COMPLETED),
            // Waited once, then ended failed without a way to take it again: no countdown any more.
            ended("Once Only", "2026-11-26T10:20:00", mission_log::COMPLETED),
            ended("Once Only", "2026-11-26T10:25:00", mission_log::FAILED),
            // Not a wait the game states.
            ended("Silent Strike", "2026-11-26T10:05:00", mission_log::EXPIRED),
        ];
        let now = at("2026-11-26T10:30:00");
        let waiting = cooldowns.waiting(&list, now);
        let titles: Vec<&str> = waiting.iter().map(|w| w.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Need a death at Asteroid Base <EM4>[300 REP]</EM4>"],
            "the last end of Silent Strike has no wait"
        );
        assert_eq!(waiting[0].at, at("2026-11-26T10:45:00"));
        assert!(waiting[0].approx, "the wait varies");
        let silent = cooldowns.waiting(&list[..1], now);
        assert_eq!(silent[0].at, at("2026-11-26T09:00:00") + 2880 * 60);
        assert!(!silent[0].approx);
        let both = cooldowns.waiting(&[list[0].clone(), list[1].clone()], now);
        assert_eq!(
            both.iter().map(|w| w.title.as_str()).collect::<Vec<_>>(),
            [list[1].title.as_str(), "Silent Strike"]
        );
        assert!(cooldowns.waiting(&list[1..2], at("2026-11-26T10:45:00")).is_empty(), "over at the second");
        assert!(cooldowns.waiting(&[], now).is_empty());
    }

    #[test]
    fn the_line_of_a_waiting_contract_counts_the_time_left_and_goes_at_zero() {
        crate::language::set_thread_language(crate::language::Choice::De);
        let waiting = Waiting { title: "Silent Strike".into(), at: 10_000, approx: false };
        assert_eq!(waiting.line(10_000 - 25 * 60).as_deref(), Some("Silent Strike · verfügbar in: 25:00"));
        assert_eq!(waiting.line(10_000 - 3723).as_deref(), Some("Silent Strike · verfügbar in: 1:02:03"));
        assert_eq!(waiting.line(10_000 - 1).as_deref(), Some("Silent Strike · verfügbar in: 00:01"));
        assert_eq!(waiting.line(10_000), None);
        assert_eq!(waiting.line(10_001), None);
        let rough = Waiting { approx: true, ..waiting };
        assert_eq!(rough.line(10_000 - 90).as_deref(), Some("Silent Strike · verfügbar in: ca. 01:30"));
        crate::language::set_thread_language(crate::language::Choice::En);
        assert_eq!(rough.line(10_000 - 90).as_deref(), Some("Silent Strike · available in: approx. 01:30"));
        crate::language::set_thread_language(crate::language::Choice::De);
        let marked = Waiting { title: "Need a death <EM4>[300 REP]</EM4> <b>".into(), ..waiting };
        assert_eq!(marked.line(10_000 - 60).as_deref(), Some("Need a death [300 REP] <b> · verfügbar in: 01:00"));
    }

    #[test]
    fn a_table_without_waits_is_empty() {
        let (_dir, files) = ini("cooldowns-leer", &LINES);
        for text in ["null", "{}", r#"{"angaben": {}}"#, r#"{"angaben": {"fresh_title": {"rang": "Neutral"}}}"#] {
            assert!(Cooldowns::of(&table(text), &files).is_empty(), "{text}");
        }
    }

    #[test]
    fn the_clock_reads_minutes_hours_and_days() {
        assert_eq!(clock(25 * 60), (0, "25:00".to_string()));
        assert_eq!(clock(59), (0, "00:59".to_string()));
        assert_eq!(clock(3599), (0, "59:59".to_string()));
        assert_eq!(clock(3600), (0, "1:00:00".to_string()));
        assert_eq!(clock(2 * 3600 + 5 * 60 + 9), (0, "2:05:09".to_string()));
        assert_eq!(clock(86_399), (0, "23:59:59".to_string()));
        assert_eq!(clock(86_400), (1, "00:00:00".to_string()));
        assert_eq!(clock(7 * 86_400), (7, "00:00:00".to_string()));
        assert_eq!(clock(-5), (0, "00:00".to_string()));
    }
}
