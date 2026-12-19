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

//! The contracts that ended in the running game session, with the second they ended and how.
//!
//! Fed with the text of the running Game.log (the whole log at the start, then each new section), it ties the end
//! of a mission to the title it was accepted under over the mission id, the way the mission log does: an end whose
//! id was never accepted in the text gives nothing, and an end that stands for an objective only is no end. The
//! outcome comes from the `CompletionType` of the silent end; a contract whose only report is the notice counts as
//! completed, as it does in the mission log.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::contracts::{Kind, Patterns, TEXT_MARKERS, events_from_text};
use crate::logtime::{candidate_lines, time_of};
use crate::mission_log::clean;
use crate::mission_scan::{END_KIND, state_for};

/// The lines that can say a contract was accepted or ended.
static MARKERS: LazyLock<Regex> = LazyLock::new(|| {
    let escaped: Vec<String> = TEXT_MARKERS.iter().map(|m| regex::escape(m)).collect();
    Regex::new(&escaped.join("|")).expect("built from escaped parts")
});

/// One contract that ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// The mission id of the log.
    pub id: String,
    /// The displayed title without our marks.
    pub title: String,
    /// When it ended, `YYYY-MM-DDThh:mm:ss` (UTC, as the log stamps it).
    pub until: String,
    /// The state as the mission log names it ([`crate::mission_log::COMPLETED`] and the others).
    pub state: &'static str,
}

/// The contracts that ended in the text read so far, in the order of their ends.
#[derive(Default)]
pub struct EndedTracker {
    /// Mission id → the title it was accepted under.
    titles: HashMap<String, String>,
    /// Mission id → the outcome its silent end reported.
    outcomes: HashMap<String, &'static str>,
    ids: HashSet<String>,
    ended: Vec<Ended>,
}

impl EndedTracker {
    /// The contracts that ended, oldest first.
    pub fn ended(&self) -> &[Ended] {
        &self.ended
    }

    /// Reads a text of the log; true when the list of ended contracts changed. Reading a text twice changes nothing
    /// the second time.
    pub fn absorb(&mut self, text: &str, patterns: &Patterns) -> bool {
        let mut changed = false;
        for line in candidate_lines(text, &MARKERS) {
            if line.contains("<EndMission>")
                && let Some(c) = END_KIND.captures(line)
            {
                let outcome = state_for(&c[2]);
                if let Some(done) = self.ended.iter_mut().find(|e| e.id == c[1]) {
                    changed |= std::mem::replace(&mut done.state, outcome) != outcome;
                } else {
                    self.outcomes.insert(c[1].to_string(), outcome);
                }
            }
            let when = time_of(line);
            for event in events_from_text(line, patterns) {
                match event.kind {
                    Kind::Accept if !event.mission_id.is_empty() => {
                        self.titles.insert(event.mission_id, clean(&event.title));
                    }
                    Kind::End if event.objective_id.is_empty() && !when.is_empty() => {
                        let id = event.mission_id;
                        let Some(title) = self.titles.get(&id).filter(|t| !t.is_empty()) else { continue };
                        if id.is_empty() || !self.ids.insert(id.clone()) {
                            continue;
                        }
                        let state = self.outcomes.get(&id).copied().unwrap_or_else(|| state_for(""));
                        self.ended.push(Ended { id, title: title.clone(), until: when.to_string(), state });
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        changed
    }

    /// Forgets everything read.
    pub fn clear(&mut self) {
        *self = EndedTracker::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission_log::{ABORTED, COMPLETED, FAILED};

    const ID_A: &str = "11111111-aaaa-bbbb-cccc-000000000001";
    const ID_B: &str = "22222222-aaaa-bbbb-cccc-000000000002";

    fn patterns() -> Patterns {
        Patterns::of(
            &["Contract Accepted".to_string()],
            &["Contract Complete".to_string(), "Contract Failed".to_string()],
        )
    }

    fn accepted(time: &str, title: &str, id: &str) -> String {
        format!(
            "<{time}.000Z> [Notice] <SHUDEvent_OnNotification> Added notification \"Contract Accepted: {title}: \" [1] to queue. New queue size: 1, MissionId: [{id}], ObjectiveId: []\n"
        )
    }

    fn ended_notice(time: &str, title: &str, id: &str) -> String {
        format!(
            "<{time}.000Z> [Notice] <SHUDEvent_OnNotification> Added notification \"Contract Complete: {title}: \" [1] to queue. New queue size: 1, MissionId: [{id}], ObjectiveId: []\n"
        )
    }

    fn end_mission(time: &str, id: &str, kind: &str) -> String {
        format!(
            "<{time}.000Z> [Notice] <EndMission> Ending mission MissionId[{id}] Player[Xharig] CompletionType[{kind}]\n"
        )
    }

    #[test]
    fn an_end_gives_the_title_of_its_acceptance_with_the_second_and_the_outcome() {
        let mut tracker = EndedTracker::default();
        let text = [
            accepted("2026-11-26T09:00:00", "Silent Strike", ID_A),
            end_mission("2026-11-26T10:00:05", ID_A, "Fail"),
            ended_notice("2026-11-26T10:00:05", "Silent Strike", ID_A),
        ]
        .concat();
        assert!(tracker.absorb(&text, &patterns()));
        assert_eq!(
            tracker.ended(),
            [Ended {
                id: ID_A.into(),
                title: "Silent Strike".into(),
                until: "2026-11-26T10:00:05".into(),
                state: FAILED
            }]
        );
    }

    #[test]
    fn the_outcomes_complete_and_abandon_and_a_notice_alone_are_told_apart() {
        let mut tracker = EndedTracker::default();
        let text = [
            accepted("2026-11-26T09:00:00", "One", ID_A),
            accepted("2026-11-26T09:00:01", "Two", ID_B),
            end_mission("2026-11-26T10:00:00", ID_A, "Abandon"),
            ended_notice("2026-11-26T10:00:01", "Two", ID_B),
        ]
        .concat();
        tracker.absorb(&text, &patterns());
        let states: Vec<(&str, &str)> = tracker.ended().iter().map(|e| (e.title.as_str(), e.state)).collect();
        assert_eq!(states, [("One", ABORTED), ("Two", COMPLETED)]);
    }

    #[test]
    fn the_silent_end_after_the_notice_corrects_the_outcome_and_a_second_reading_changes_nothing() {
        let mut tracker = EndedTracker::default();
        tracker.absorb(&accepted("2026-11-26T09:00:00", "One", ID_A), &patterns());
        assert!(tracker.absorb(&ended_notice("2026-11-26T10:00:00", "One", ID_A), &patterns()));
        assert_eq!(tracker.ended()[0].state, COMPLETED);
        assert!(tracker.absorb(&end_mission("2026-11-26T10:00:00", ID_A, "Fail"), &patterns()));
        assert_eq!(tracker.ended()[0].state, FAILED);
        let again =
            [ended_notice("2026-11-26T10:00:00", "One", ID_A), end_mission("2026-11-26T10:00:00", ID_A, "Fail")]
                .concat();
        assert!(!tracker.absorb(&again, &patterns()));
        assert_eq!(tracker.ended().len(), 1);
    }

    #[test]
    fn an_end_of_an_unknown_mission_or_of_an_objective_gives_nothing() {
        let mut tracker = EndedTracker::default();
        tracker.absorb(&accepted("2026-11-26T09:00:00", "One", ID_A), &patterns());
        let objective = format!(
            "<2026-11-26T10:00:00.000Z> [Notice] <SHUDEvent_OnNotification> Added notification \"Contract Complete: One: \" [1] to queue. New queue size: 1, MissionId: [{ID_A}], ObjectiveId: [99999999-aaaa]\n"
        );
        let text = [objective, ended_notice("2026-11-26T10:00:00", "Never Accepted", ID_B)].concat();
        assert!(!tracker.absorb(&text, &patterns()));
        assert!(tracker.ended().is_empty());
    }

    #[test]
    fn clearing_forgets_the_acceptances_too() {
        let mut tracker = EndedTracker::default();
        tracker.absorb(&accepted("2026-11-26T09:00:00", "One", ID_A), &patterns());
        tracker.clear();
        assert!(!tracker.absorb(&ended_notice("2026-11-26T10:00:00", "One", ID_A), &patterns()));
    }
}
