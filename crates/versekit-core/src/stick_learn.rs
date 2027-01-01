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

//! Teaching the stick map the numbers of a device: the picture has a slot for each control
//! ([`crate::stick_map::learned`]), the player presses the control the page points at, and the slot gets the input
//! the device sent. What was taught in is kept for each device by its id.
//!
//! A [`Session`] only computes: the page hands it the presses of that device and draws what it waits for. Nothing is
//! kept before the page keeps it, so giving up leaves everything as it was. No binding of the game is read or
//! written here.

use std::collections::BTreeMap;

use crate::input_device::{Picker, Pressed, Want, is_axis_input};
use crate::jsonio::{Map, Value};
use crate::paths::Paths;
use crate::stick_map::{Bound, Control, Layout, Motion};

/// The setting that keeps what was taught in: `{id of the device: {slot: input}}`.
pub const SETTING: &str = "joystickkarte_angelernt";

/// How long after an answer the same input does not count again: a stick let go moves its axis back, and a switch
/// may bounce.
pub const REST_MS: u64 = 1_500;

/// What was taught in on one device: the input by the slot.
pub type Learned = BTreeMap<String, String>;

/// Whether the text is the slot of a control and not an input of the game.
pub fn is_slot(text: &str) -> bool {
    text.starts_with('@')
}

/// Whether the text is an input a stick can send: `button12`, `hat1_up`, `rotz`.
fn is_input(text: &str) -> bool {
    let number = |rest: &str| !rest.is_empty() && rest.len() <= 3 && rest.chars().all(|c| c.is_ascii_digit());
    if let Some(rest) = text.strip_prefix("button") {
        return number(rest);
    }
    if let Some(rest) = text.strip_prefix("hat") {
        return rest
            .split_once('_')
            .is_some_and(|(hat, way)| number(hat) && matches!(way, "up" | "down" | "left" | "right"));
    }
    is_axis_input(text)
}

/// What the settings keep for every device. A slot or an input that is none is left out.
pub fn read(paths: &Paths) -> BTreeMap<String, Learned> {
    let kept = paths.settings().into_iter().find(|(key, _)| key == SETTING).map(|(_, value)| value);
    let Some(Value::Object(kept)) = kept else { return BTreeMap::new() };
    kept.into_iter()
        .filter_map(|(device, slots)| {
            let Value::Object(slots) = slots else { return None };
            let learned: Learned = slots
                .into_iter()
                .filter_map(|(slot, input)| match input {
                    Value::Str(input) if is_slot(&slot) && is_input(&input) => Some((slot, input)),
                    _ => None,
                })
                .collect();
            (!learned.is_empty()).then_some((device, learned))
        })
        .collect()
}

/// Keeps what was taught in on every device; a device without anything is left out. Whether it worked.
pub fn write(paths: &Paths, all: &BTreeMap<String, Learned>) -> bool {
    let kept: Map = all
        .iter()
        .filter(|(_, learned)| !learned.is_empty())
        .map(|(device, learned)| {
            let slots: Map = learned.iter().map(|(slot, input)| (slot.clone(), Value::str(input.as_str()))).collect();
            (device.clone(), Value::Object(slots))
        })
        .collect();
    paths.set_setting(SETTING, Value::Object(kept))
}

/// How many controls of `layout` were taught in, and how many it has.
pub fn progress(layout: &Layout, learned: &Learned) -> (usize, usize) {
    let done = layout.inputs().filter(|control| learned.contains_key(control.input)).count();
    (done, layout.inputs().count())
}

/// The first slot that has the input `input`.
pub fn slot_of<'a>(learned: &'a Learned, input: &str) -> Option<&'a str> {
    learned.iter().find(|(_, known)| *known == input).map(|(slot, _)| slot.as_str())
}

/// Puts what lies on an input where its slots are. An input taught in at two places shows at both; an input without
/// a slot stays where it is.
pub fn to_slots(bound: &mut BTreeMap<String, Vec<Bound>>, learned: &Learned) {
    let mut moved: BTreeMap<String, Vec<Bound>> = BTreeMap::new();
    for (slot, input) in learned {
        if let Some(on) = bound.get(input) {
            moved.insert(slot.clone(), on.clone());
        }
    }
    for input in learned.values() {
        bound.remove(input);
    }
    bound.extend(moved);
}

/// What a control of this motion sends: a button, an axis, or either (a knob or a wheel may be both).
fn want_of(motion: Motion) -> Want {
    match motion {
        Motion::Horizontal | Motion::Vertical | Motion::Pull | Motion::Tread => Want::Axis,
        Motion::Twist | Motion::TurnLeft | Motion::TurnRight | Motion::WheelUp | Motion::WheelDown => Want::Unknown,
        _ => Want::Button,
    }
}

/// Whether `second` is the way back of `first`: where the first is an axis, it covers both ways.
fn is_way_back(first: Motion, second: Motion) -> bool {
    matches!((first, second), (Motion::TurnLeft, Motion::TurnRight) | (Motion::WheelUp, Motion::WheelDown))
}

/// The question the session asks: the input `input` already lies at `slot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twice {
    pub input: String,
    pub slot: String,
}

/// The answers to [`Twice`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The input belongs here and is taken from the other place.
    Move,
    /// The input belongs to both places.
    Both,
    /// It was the wrong one: wait for another press.
    Again,
}

/// Teaching in, control by control.
#[derive(Debug)]
pub struct Session {
    /// The controls to go through.
    steps: Vec<&'static Control>,
    at: usize,
    learned: Learned,
    /// The state before each step taken: the step and what was taught in then.
    before: Vec<(usize, Learned)>,
    twice: Option<Twice>,
    picker: Picker,
    /// The input taken last and when: it does not count again for [`REST_MS`].
    last: Option<(String, u64)>,
}

impl Session {
    /// Goes through the controls of `layout` that have no input yet.
    pub fn rest(layout: &'static Layout, learned: &Learned) -> Session {
        Session::of(layout.inputs().filter(|control| !learned.contains_key(control.input)).collect(), learned)
    }

    /// Teaches in the one control `slot` again; `None` where the grip has no such control.
    pub fn one(layout: &'static Layout, learned: &Learned, slot: &str) -> Option<Session> {
        let control = layout.inputs().find(|control| control.input == slot)?;
        Some(Session::of(vec![control], learned))
    }

    fn of(steps: Vec<&'static Control>, learned: &Learned) -> Session {
        let picker = Picker::new(steps.first().map_or(Want::Unknown, |control| want_of(control.motion)));
        Session { steps, at: 0, learned: learned.clone(), before: Vec::new(), twice: None, picker, last: None }
    }

    /// The control the session waits for; `None` when it is through.
    pub fn wanted(&self) -> Option<&'static Control> {
        self.steps.get(self.at).copied()
    }

    /// The number of the step (from 1) and how many there are.
    pub fn step(&self) -> (usize, usize) {
        ((self.at + 1).min(self.steps.len()), self.steps.len())
    }

    /// The question that waits for an answer.
    pub fn twice(&self) -> Option<&Twice> {
        self.twice.as_ref()
    }

    /// What is taught in up to now, with what was known before.
    pub fn learned(&self) -> &Learned {
        &self.learned
    }

    /// Whether there is a step to go back to.
    pub fn can_go_back(&self) -> bool {
        !self.before.is_empty()
    }

    /// Takes one press of the device: the input, how far an axis moved, the time in milliseconds.
    pub fn press(&mut self, input: &str, travel: u32, now_ms: u64) {
        if self.twice.is_some() || self.wanted().is_none() || !is_input(input) || self.rests(input, now_ms) {
            return;
        }
        let pressed = Pressed { id: String::new(), input: input.to_string(), name: String::new() };
        if let Some(taken) = self.picker.feed(now_ms, pressed, travel) {
            self.take(taken.input, now_ms);
        }
    }

    /// Lets the time pass: an axis that moved far enough counts once it settled.
    pub fn tick(&mut self, now_ms: u64) {
        if self.twice.is_none()
            && self.wanted().is_some()
            && let Some(taken) = self.picker.settled(now_ms)
        {
            self.take(taken.input, now_ms);
        }
    }

    /// Whether `input` was taken only just now.
    fn rests(&self, input: &str, now_ms: u64) -> bool {
        self.last.as_ref().is_some_and(|(last, at)| last == input && now_ms < at + REST_MS)
    }

    /// Takes `input` for the control the session waits for, or asks where another control has it.
    fn take(&mut self, input: String, now_ms: u64) {
        let Some(control) = self.wanted() else { return };
        self.last = Some((input.clone(), now_ms));
        let other = self.learned.iter().find(|(slot, known)| **known == input && slot.as_str() != control.input);
        match other {
            Some((slot, _)) => self.twice = Some(Twice { input, slot: slot.clone() }),
            None => self.set(control, input),
        }
    }

    fn set(&mut self, control: &'static Control, input: String) {
        self.before.push((self.at, self.learned.clone()));
        self.learned.insert(control.input.to_string(), input.clone());
        self.at += 1;
        if is_axis_input(&input)
            && let Some(next) = self.wanted()
            && is_way_back(control.motion, next.motion)
        {
            self.learned.insert(next.input.to_string(), input);
            self.at += 1;
        }
        self.wait_anew();
    }

    fn wait_anew(&mut self) {
        self.twice = None;
        self.picker = Picker::new(self.wanted().map_or(Want::Unknown, |control| want_of(control.motion)));
    }

    /// Answers the question of [`Session::twice`].
    pub fn answer(&mut self, answer: Answer) {
        let (Some(twice), Some(control)) = (self.twice.take(), self.wanted()) else { return };
        match answer {
            Answer::Again => self.wait_anew(),
            Answer::Both => self.set(control, twice.input),
            Answer::Move => {
                let at = self.at;
                let before = self.learned.clone();
                self.learned.retain(|_, known| *known != twice.input);
                self.set(control, twice.input);
                // Going back brings the other place back too.
                if let Some(last) = self.before.last_mut() {
                    *last = (at, before);
                }
            }
        }
    }

    /// Leaves the control as it is and goes on.
    pub fn skip(&mut self) {
        if self.wanted().is_some() {
            self.before.push((self.at, self.learned.clone()));
            self.at += 1;
            self.wait_anew();
        }
    }

    /// Goes back one step and takes back what it did.
    pub fn back(&mut self) {
        if let Some((at, learned)) = self.before.pop() {
            self.at = at;
            self.learned = learned;
            self.last = None;
            self.wait_anew();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stick_map::{Area, Grip};

    fn layout() -> &'static Layout {
        Grip::MongoostThrottle.layout()
    }

    /// The slot of the control the session waits for.
    fn at(session: &Session) -> &'static str {
        session.wanted().expect("a step").input
    }

    /// A session over the switches T5 and T6 (four buttons), whatever else the device has.
    fn switches() -> Session {
        let steps: Vec<&'static Control> = layout()
            .inputs()
            .filter(|c| c.input.starts_with("@mt_kipp5_") || c.input.starts_with("@mt_kipp6_"))
            .collect();
        assert_eq!(steps.len(), 4);
        Session::of(steps, &Learned::new())
    }

    fn bench(tag: &str) -> (Paths, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("versekit-anlernen-{tag}-{}", crate::testdir::run_tag()));
        std::fs::create_dir_all(&dir).expect("folder");
        let home = dir.to_string_lossy().to_string();
        let vars = [("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str()), ("APPDATA", home.as_str())];
        (Paths::new(crate::paths::Host::new(crate::pypath::Flavor::native(), &vars, &home)), dir)
    }

    #[test]
    fn each_press_goes_to_the_control_the_page_points_at() {
        let mut session = switches();
        let mut now = 1_000;
        for (slot, button) in [
            ("@mt_kipp5_oben", "button41"),
            ("@mt_kipp5_unten", "button7"),
            ("@mt_kipp6_oben", "button3"),
            ("@mt_kipp6_unten", "button99"),
        ] {
            assert_eq!(at(&session), slot);
            session.press(button, 0, now);
            assert_eq!(session.learned().get(slot).map(String::as_str), Some(button));
            now += 100;
        }
        assert!(session.wanted().is_none(), "through");
        session.press("button5", 0, now);
        assert_eq!(session.learned().len(), 4, "nothing more is taken");
        assert_eq!(session.step(), (4, 4));
    }

    #[test]
    fn skipping_leaves_the_control_and_going_back_takes_the_last_step_back() {
        let mut session = switches();
        session.skip();
        assert_eq!(at(&session), "@mt_kipp5_unten");
        assert!(session.learned().is_empty());
        session.press("button2", 0, 1_000);
        assert_eq!(at(&session), "@mt_kipp6_oben");
        session.back();
        assert_eq!(at(&session), "@mt_kipp5_unten");
        assert!(session.learned().is_empty(), "what the step taught is gone");
        session.press("button2", 0, 1_001);
        assert_eq!(session.learned().len(), 1, "the same button counts again after going back");
        session.back();
        session.back();
        assert_eq!(at(&session), "@mt_kipp5_oben");
        assert!(!session.can_go_back());
    }

    #[test]
    fn the_same_button_at_a_second_place_is_asked_about() {
        let teach = |answer: Answer| {
            let mut session = switches();
            session.press("button5", 0, 1_000);
            session.press("button5", 0, 1_000 + REST_MS);
            let twice = session.twice().cloned().expect("asked");
            assert_eq!(twice, Twice { input: "button5".into(), slot: "@mt_kipp5_oben".into() });
            session.press("button6", 0, 1_010 + REST_MS);
            assert_eq!(session.learned().len(), 1, "nothing is taken while the question stands");
            session.answer(answer);
            assert!(session.twice().is_none());
            session
        };
        let moved = teach(Answer::Move);
        assert_eq!(moved.learned().get("@mt_kipp5_oben"), None);
        assert_eq!(moved.learned().get("@mt_kipp5_unten").map(String::as_str), Some("button5"));
        assert_eq!(at(&moved), "@mt_kipp6_oben");
        let both = teach(Answer::Both);
        assert_eq!(both.learned().values().filter(|input| *input == "button5").count(), 2);
        let mut again = teach(Answer::Again);
        assert_eq!(at(&again), "@mt_kipp5_unten");
        assert_eq!(again.learned().len(), 1);
        again.press("button6", 0, 9_000);
        assert_eq!(again.learned().get("@mt_kipp5_unten").map(String::as_str), Some("button6"));

        let mut back = teach(Answer::Move);
        back.back();
        assert_eq!(at(&back), "@mt_kipp5_unten");
        assert_eq!(
            back.learned().get("@mt_kipp5_oben").map(String::as_str),
            Some("button5"),
            "the other place is back"
        );
    }

    #[test]
    fn a_bouncing_switch_is_not_asked_about() {
        let mut session = switches();
        session.press("button5", 0, 1_000);
        session.press("button5", 0, 1_040);
        assert!(session.twice().is_none());
        assert_eq!(session.learned().len(), 1);
    }

    #[test]
    fn a_lever_takes_an_axis_that_moved_far_and_no_button() {
        let mut session = Session::one(layout(), &Learned::new(), "@mt_hebel_achse").expect("the lever");
        session.press("button5", 0, 1_000);
        session.press("x", 12_000, 1_000);
        session.press("slider2", 40_000, 1_050);
        session.tick(1_100);
        assert!(session.learned().is_empty(), "the axis has to settle");
        session.tick(1_400);
        assert_eq!(session.learned().get("@mt_hebel_achse").map(String::as_str), Some("slider2"));
        let mut near = Session::one(layout(), &Learned::new(), "@mt_hebel_achse").expect("the lever");
        near.press("x", 12_000, 1_000);
        near.tick(5_000);
        assert!(near.learned().is_empty(), "a shaking axis is none");
    }

    #[test]
    fn a_button_takes_no_axis() {
        let mut session = switches();
        session.press("x", 60_000, 1_000);
        session.tick(5_000);
        assert!(session.learned().is_empty());
    }

    #[test]
    fn an_axis_let_go_does_not_count_for_the_next_control() {
        let layout = Grip::X56Stick.layout();
        let steps: Vec<&'static Control> = layout.inputs().filter(|c| c.input.starts_with("@x56s_achsen_")).collect();
        let mut session = Session::of(steps, &Learned::new());
        session.press("x", 40_000, 1_000);
        session.tick(1_300);
        assert_eq!(at(&session), "@x56s_achsen_laengs");
        session.press("x", 40_000, 1_500);
        session.tick(1_900);
        assert!(session.twice().is_none() && session.learned().len() == 1, "the stick only went back");
    }

    #[test]
    fn a_knob_that_is_an_axis_needs_one_turn_and_one_that_is_two_buttons_two() {
        let knob = || {
            let steps: Vec<&'static Control> =
                layout().inputs().filter(|c| c.input.starts_with("@mt_regler1_")).collect();
            Session::of(steps, &Learned::new())
        };
        let mut axis = knob();
        axis.press("rotx", 40_000, 1_000);
        axis.tick(1_300);
        assert_eq!(at(&axis), "@mt_regler1_druck", "the way back is the same axis");
        assert_eq!(axis.learned().get("@mt_regler1_rechts").map(String::as_str), Some("rotx"), "and has its number");
        let mut buttons = knob();
        buttons.press("button20", 0, 1_000);
        assert_eq!(at(&buttons), "@mt_regler1_rechts");
    }

    #[test]
    fn only_what_is_missing_is_asked_for_and_one_place_can_be_taught_again() {
        let mut learned = Learned::new();
        let all = progress(layout(), &learned).1;
        learned.insert("@mt_kipp5_oben".into(), "button1".into());
        assert_eq!(progress(layout(), &learned), (1, all));
        let session = Session::rest(layout(), &learned);
        assert_eq!(session.step(), (1, all - 1));
        assert!(session.steps.iter().all(|control| control.input != "@mt_kipp5_oben"));
        let mut one = Session::one(layout(), &learned, "@mt_kipp5_oben").expect("the switch");
        one.press("button1", 0, 1_000);
        assert!(one.twice().is_none(), "its own number is no second place");
        assert!(one.wanted().is_none());
        let mut one = Session::one(layout(), &learned, "@mt_kipp5_oben").expect("the switch");
        one.press("button2", 0, 1_000);
        assert_eq!(one.learned().get("@mt_kipp5_oben").map(String::as_str), Some("button2"));
        assert!(Session::one(layout(), &learned, "@x52_kipp1_oben").is_none());
    }

    #[test]
    fn what_was_taught_in_is_kept_for_each_device_and_broken_lines_are_left_out() {
        let (paths, dir) = bench("merken");
        assert!(read(&paths).is_empty());
        let mut all = BTreeMap::new();
        all.insert("A".to_string(), Learned::from([("@mt_kipp5_oben".to_string(), "button1".to_string())]));
        all.insert("B".to_string(), Learned::from([("@mt_kipp5_oben".to_string(), "hat1_up".to_string())]));
        all.insert("C".to_string(), Learned::new());
        assert!(write(&paths, &all));
        all.remove("C");
        assert_eq!(read(&paths), all, "each device has its own numbers");
        let broken: Map = [
            ("@mt_kipp5_oben", Value::str("button")),
            ("@mt_kipp5_unten", Value::str("rctrl+button3")),
            ("button4", Value::str("button4")),
            ("@mt_kipp6_oben", Value::Bool(true)),
            ("@mt_kipp6_unten", Value::str("button8")),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect();
        let kept: Map =
            [("A".to_string(), Value::Object(broken)), ("D".to_string(), Value::str("x"))].into_iter().collect();
        paths.set_setting(SETTING, Value::Object(kept));
        let only = Learned::from([("@mt_kipp6_unten".to_string(), "button8".to_string())]);
        assert_eq!(read(&paths), BTreeMap::from([("A".to_string(), only)]));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn what_lies_on_an_input_moves_to_its_places_and_the_rest_stays() {
        let on = |action: &str| {
            vec![Bound {
                action: action.into(),
                input: "button5".into(),
                mine: true,
                area: Area::General,
                group: String::new(),
            }]
        };
        let mut bound = BTreeMap::from([("button5".to_string(), on("a")), ("button6".to_string(), on("b"))]);
        let learned = Learned::from([
            ("@a".to_string(), "button5".to_string()),
            ("@b".to_string(), "button5".to_string()),
            ("@c".to_string(), "button9".to_string()),
        ]);
        to_slots(&mut bound, &learned);
        let keys: Vec<&str> = bound.keys().map(String::as_str).collect();
        assert_eq!(keys, ["@a", "@b", "button6"]);
        assert_eq!(slot_of(&learned, "button5"), Some("@a"));
        assert_eq!(slot_of(&learned, "button6"), None);
    }
}
