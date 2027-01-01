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

//! The tab "Joystick-Karte" of the page "Steuerung": the grip of a stick as a picture, a box for each control with a
//! line to its place, in each row what the input does, tinted in the colour of its part of the game. Above it the
//! stick, its grip, the part of the game, whether the factory setting counts, whether free inputs show, a search and
//! the filter "only doubly bound". A click on a row shows at the side what lies on it and leads to the editor. With
//! two grips of both hands and room enough the two maps stand side by side. A control the player presses lights up,
//! a binding a patch took away stands orange in its box, and the map can be saved as one large picture to print.
//! The map only reads ([`versekit_core::stick_map`]).
//!
//! The pictures are illustrations of the grip made with an image generator for the project; the shape of the grip
//! and the brand belong to Virpil, those of the SOL-R 2 to Thrustmaster (see `assets/joystick/QUELLE.txt`). The map
//! of the SOL-R 2 has the grip above and the base below it, both of the same stick; its hat that is sent as a point
//! of view shares its boxes with the buttons it gives otherwise.
//!
//! The MongoosT throttle, the X52 and the X56 come without numbers: the player teaches them in
//! ([`versekit_core::stick_learn`]). While that runs the card shows nothing but the task and the map, and the place
//! asked for blinks.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{self, Receiver};

use egui::text::{LayoutJob, TextWrapping};
use egui::{Pos2, Rect, RichText, Sense, Ui, pos2, vec2};
use versekit_core::controls::{self, Devices, View};
use versekit_core::input_device;
use versekit_core::joysticks::{Assigned, Binding, Kind};
use versekit_core::jsonio::{Map, Value};
use versekit_core::key_map::{self, Scene};
use versekit_core::language::{Arg, SpawnWithLanguage as _, t, tf};
use versekit_core::paths::Paths;
use versekit_core::stick_learn::{self, Answer, Learned, Session};
use versekit_core::stick_map::{self, Area, Bound, Control, Grip, Group, Layout};
use versekit_core::theme::{Color, Scheme};

use crate::file_dialog::{self, Pending};
use crate::joysticks_carry::StickLost;
use crate::joysticks_list::{Freshness, Names};
use crate::key_map_page::action_name;
use crate::stick_map_live::{ENV_NO_STICK_READ, Live};
use crate::stick_map_print::{PrintBox, PrintRow, PrintSheet};
use crate::widgets::{self, ButtonKind};
use crate::{color, control_radius};

/// The setting that keeps the grip on each stick: `{id of the device: word of the grip}`.
pub const GRIP_SETTING: &str = "joystickkarte_griffe";

/// The space between the parts of the tab, in points.
const GAP: f32 = 8.0;
/// The largest a point of the template is drawn, in points of the window.
const MOST_SCALE: f32 = 1.5;
/// The smallest: below it the map keeps this size and scrolls sideways (a row stays as high as its text).
const LEAST_SCALE: f32 = 0.72;
/// The margin and the frame of a card, left and right together, in points.
const CARD_SIDES: f32 = 26.0;
/// The width of the number of a control in a row, in points of the template.
const NUMBER: f32 = 24.0;
/// The width of the coloured bar at the outer end of a row, in points of the window.
const BAR: f32 = 4.0;

/// The least width at which the two switches stand side by side, in points.
const TWO_SWITCHES: f32 = 760.0;
/// The width of the search field, in points.
const SEARCH_WIDTH: f32 = 260.0;

/// The pictures of the grips.
const PICTURE_LEFT: &[u8] = include_bytes!("../assets/joystick/alpha-prime-l.webp");
const PICTURE_RIGHT: &[u8] = include_bytes!("../assets/joystick/alpha-prime-r.webp");
const PICTURE_PEDALS: &[u8] = include_bytes!("../assets/joystick/ace-pedals.webp");
const PICTURE_SOL_LEFT: &[u8] = include_bytes!("../assets/joystick/sol-r2-griff-l.webp");
const PICTURE_SOL_RIGHT: &[u8] = include_bytes!("../assets/joystick/sol-r2-griff-r.webp");
const PICTURE_SOL_BASE: &[u8] = include_bytes!("../assets/joystick/sol-r2-basis.webp");
const PICTURE_T16000M_LEFT: &[u8] = include_bytes!("../assets/joystick/t16000m-l.webp");
const PICTURE_T16000M_RIGHT: &[u8] = include_bytes!("../assets/joystick/t16000m-r.webp");
const PICTURE_TWCS: &[u8] = include_bytes!("../assets/joystick/twcs.webp");
const PICTURE_WARTHOG_STICK: &[u8] = include_bytes!("../assets/joystick/warthog-stick.webp");
const PICTURE_WARTHOG_THROTTLE: &[u8] = include_bytes!("../assets/joystick/warthog-schub.webp");
const PICTURE_GLADIATOR: &[u8] = include_bytes!("../assets/joystick/vkb-gladiator.webp");
const PICTURE_GLADIATOR_LEFT: &[u8] = include_bytes!("../assets/joystick/vkb-gladiator-l.webp");
const PICTURE_MONGOOST: &[u8] = include_bytes!("../assets/joystick/mongoost-schub.webp");
const PICTURE_X52_THROTTLE: &[u8] = include_bytes!("../assets/joystick/x52-schub.webp");
const PICTURE_X52_STICK: &[u8] = include_bytes!("../assets/joystick/x52-stick.webp");
const PICTURE_X56_STICK: &[u8] = include_bytes!("../assets/joystick/x56-stick.webp");
const PICTURE_X56_THROTTLE: &[u8] = include_bytes!("../assets/joystick/x56-schub.webp");
const PICTURE_MONGOOST_SIDE: &[u8] = include_bytes!("../assets/joystick/mongoost-finger.webp");
const PICTURE_X52_SIDE: &[u8] = include_bytes!("../assets/joystick/x52-schub-finger.webp");
/// The number of the pictures.
const PICTURE_COUNT: usize = 20;
/// The picture of each grip, by [`Grip::picture_index`], and the further pictures, by [`Grip::more_pictures`].
const PICTURES: [&[u8]; PICTURE_COUNT] = [
    PICTURE_LEFT,
    PICTURE_RIGHT,
    PICTURE_PEDALS,
    PICTURE_SOL_LEFT,
    PICTURE_SOL_RIGHT,
    PICTURE_SOL_BASE,
    PICTURE_T16000M_LEFT,
    PICTURE_T16000M_RIGHT,
    PICTURE_TWCS,
    PICTURE_WARTHOG_STICK,
    PICTURE_WARTHOG_THROTTLE,
    PICTURE_GLADIATOR,
    PICTURE_GLADIATOR_LEFT,
    PICTURE_MONGOOST,
    PICTURE_X52_THROTTLE,
    PICTURE_X52_STICK,
    PICTURE_X56_STICK,
    PICTURE_X56_THROTTLE,
    PICTURE_MONGOOST_SIDE,
    PICTURE_X52_SIDE,
];

/// The parts of the game the map filters by: all, or one of the situations of the keyboard map.
const FILTERS: [(Option<Scene>, &str, &str, &str); 5] = [
    (None, "alle", "s_jk_alle", "s_jk_alle_h"),
    (Some(Scene::Flight), "fliegen", "s_tk_fliegen", "s_tk_fliegen_h"),
    (Some(Scene::OnFoot), "zu_fuss", "s_tk_zu_fuss", "s_tk_zu_fuss_h"),
    (Some(Scene::Mining), "bergbau", "s_tk_bergbau", "s_tk_bergbau_h"),
    (Some(Scene::Vehicle), "fahrzeug", "s_tk_fahrzeug", "s_tk_fahrzeug_h"),
];

/// Whether only the own bindings count, or the factory setting joined with them.
const SOURCES: [(bool, &str, &str, &str); 2] = [
    (false, "mit_standard", "s_jk_mit_standard", "s_jk_mit_standard_h"),
    (true, "nur_eigene", "s_jk_nur_eigene", "s_jk_nur_eigene_h"),
];

/// The names of the textures of the pictures, in the order of [`PICTURES`].
const PICTURE_NAMES: [&str; PICTURE_COUNT] = [
    "joystickkarte-l",
    "joystickkarte-r",
    "joystickkarte-p",
    "joystickkarte-sol-l",
    "joystickkarte-sol-r",
    "joystickkarte-sol-basis",
    "joystickkarte-t16-l",
    "joystickkarte-t16-r",
    "joystickkarte-twcs",
    "joystickkarte-warthog-stick",
    "joystickkarte-warthog-schub",
    "joystickkarte-gladiator",
    "joystickkarte-gladiator-l",
    "joystickkarte-mongoost-schub",
    "joystickkarte-x52-schub",
    "joystickkarte-x52-stick",
    "joystickkarte-x56-stick",
    "joystickkarte-x56-schub",
    "joystickkarte-mongoost-finger",
    "joystickkarte-x52-schub-finger",
];

/// The colour of a part of the game.
pub fn area_color(area: Area, scheme: &Scheme) -> Color {
    match area {
        Area::Combat => scheme.red,
        Area::Navigation => Color::hex("#22b5c4"),
        Area::Scan => scheme.yellow,
        Area::Mining => versekit_core::theme::WARNING_ORANGE,
        Area::Salvage => Color::hex("#a678e8"),
        Area::OnFoot => scheme.blue,
        Area::Vehicle => Color::hex("#b38a55"),
        Area::General => scheme.sub,
    }
}

/// A stick the map can show: its number in the game, its name and its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stick {
    pub number: i64,
    pub name: String,
    pub id: String,
}

impl Stick {
    /// The key of the stick in [`GRIP_SETTING`]: its id, else its number.
    fn key(&self) -> String {
        if self.id.is_empty() { format!("js{}", self.number) } else { self.id.to_ascii_uppercase() }
    }
}

/// The devices to choose from: every device of the binding file (pedals and throttles too, they show as a list),
/// and without any the first stick of the game. The second answer says whether a stick of Virpil was found.
pub fn sticks(stored: &[Assigned]) -> (Vec<Stick>, bool) {
    let all: Vec<Stick> = stored
        .iter()
        .filter(|device| !device.name.is_empty() || !device.id.is_empty())
        .map(|device| Stick { number: device.number, name: device.name.clone(), id: device.id.clone() })
        .collect();
    let virpil = all.iter().any(|stick| stick_map::is_virpil(&stick.id) && stick_map::is_stick(&stick.name));
    if all.is_empty() {
        return (vec![Stick { number: 1, name: String::new(), id: String::new() }], false);
    }
    (all, virpil)
}

/// The two devices "both" means: the first two that are sticks (not pedals, throttles or panels, by their name).
fn hands(sticks: &[Stick]) -> Option<[&Stick; 2]> {
    let mut hands = sticks.iter().filter(|stick| is_hand(stick));
    Some([hands.next()?, hands.next()?])
}

/// Whether the device is a stick: it has a name that does not name pedals, a throttle or a panel.
fn is_hand(stick: &Stick) -> bool {
    !stick.name.is_empty() && stick_map::is_stick(&stick.name)
}

/// The devices that are no stick (pedals, throttles, panels, devices without a name), in the order of their numbers.
fn others(sticks: &[Stick]) -> Vec<&Stick> {
    sticks.iter().filter(|stick| !is_hand(stick)).collect()
}

/// Whether the device wears the picture of the Virpil ACE Flight Pedals unless the player says otherwise.
fn is_ace(stick: &Stick) -> bool {
    stick_map::is_ace_pedals(&stick.id)
}

/// Whether the device is a pair of pedals of any make.
fn is_pedal_set(stick: &Stick) -> bool {
    is_ace(stick) || stick_map::is_pedals(&stick.name)
}

/// What "all" shows: the sticks (the left grip before the right one), then every other device in the order of its
/// number; `None` where there is no device besides sticks to add (then "both" or one device is all there is).
fn everything(sticks: &[Stick], state: &mut StickMapState, paths: &Paths) -> Option<Vec<Stick>> {
    let rest = others(sticks);
    if rest.is_empty() || sticks.len() < 2 {
        return None;
    }
    let mut hands: Vec<(Stick, Option<Grip>)> = sticks
        .iter()
        .filter(|stick| is_hand(stick))
        .map(|stick| {
            let grip = state.grip_of(paths, stick).0;
            (stick.clone(), grip)
        })
        .collect();
    if let [first, second, ..] = &hands[..]
        && first.1.is_some_and(Grip::is_right_hand)
        && !second.1.is_some_and(Grip::is_right_hand)
    {
        hands.swap(0, 1);
    }
    let mut out: Vec<Stick> = hands.into_iter().map(|(stick, _)| stick).collect();
    out.extend(rest.into_iter().cloned());
    Some(out)
}

/// What the tab shows: everything on one page, the two hands side by side, or one device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// The sticks and the pedals (and the other devices as lists) on one page.
    All,
    Both,
    One(i64),
}

impl Target {
    /// The word the setting keeps.
    fn word(self) -> String {
        match self {
            Target::All => ALL_WORD.to_string(),
            Target::Both => BOTH_WORD.to_string(),
            Target::One(number) => format!("js{number}"),
        }
    }

    fn from_word(word: &str) -> Option<Target> {
        if word == BOTH_WORD {
            return Some(Target::Both);
        }
        if word == ALL_WORD {
            return Some(Target::All);
        }
        word.strip_prefix("js")?.parse().ok().map(Target::One)
    }
}

/// The word of "both" in the setting.
const BOTH_WORD: &str = "beide";
/// The word of "all" in the setting.
const ALL_WORD: &str = "alle";
/// The setting that keeps what the tab shows: `alle`, `beide` or `js<n>`.
pub const TARGET_SETTING: &str = "joystickkarte_geraet";

/// What the joined bindings were made of: the reading of the files, the names, own only.
type BuiltKey = (u64, String, bool);

/// A device being taught in.
struct Teaching {
    stick: Stick,
    grip: Grip,
    session: Session,
    /// The task is brought into view once.
    reveal: bool,
}

/// What the tab keeps.
pub struct StickMapState {
    pub filter: Option<Scene>,
    /// Inputs without a binding show their row.
    pub unbound: bool,
    /// Only the own bindings count (else the factory setting joined with them).
    pub own_only: bool,
    /// Only the inputs with more than one action on the same key show.
    pub doubles_only: bool,
    /// What the search looks for: an action or a button.
    pub search: String,
    /// What the player chose to show; `None` until the setting is read, `Some(None)` where there is no choice yet.
    target: Option<Option<Target>>,
    /// The input chosen on a stick: (number of the stick, `button8`).
    chosen: Option<(i64, &'static str)>,
    /// The input chosen among the further inputs: (number of the stick, `slider2`).
    chosen_extra: Option<(i64, String)>,
    /// The detail is brought into view once (after a click on a row).
    reveal: bool,
    /// The grips the player named, by [`Stick::key`]; read from the settings once. `None` as a value: "another
    /// grip", the stick has no picture and is listed.
    grips: Option<BTreeMap<String, Option<Grip>>>,
    built: Option<(BuiltKey, controls::Devices)>,
    /// The textures of the pictures shown so far.
    pictures: [Option<egui::TextureHandle>; PICTURE_COUNT],
    /// What the player taught in, by [`Stick::key`]; read from the settings once.
    learned: Option<BTreeMap<String, Learned>>,
    teaching: Option<Teaching>,
    /// The device (by [`Stick::key`]) whose numbers the player wants to throw away, until they confirm.
    discarding: Option<String>,
    /// The largest a point of the template is drawn now: smaller while a device is taught in, so that the task and
    /// the whole picture are in view together.
    most_scale: f32,
    /// The rows drawn in the last frame: (input, rect), for the tests.
    drawn: Vec<(&'static str, Rect)>,
    /// The presses of the sticks, while the tab is open.
    live: Live,
    /// The dialog of the file the picture goes to.
    saving: Option<Pending>,
    /// The picture is being made and written.
    job: Option<Receiver<Result<String, String>>>,
    /// What came of the last saving: (failed, words).
    said: Option<(bool, String)>,
}

impl Default for StickMapState {
    fn default() -> Self {
        StickMapState {
            filter: None,
            unbound: true,
            own_only: false,
            doubles_only: false,
            search: String::new(),
            target: None,
            chosen: None,
            chosen_extra: None,
            reveal: false,
            grips: None,
            built: None,
            pictures: std::array::from_fn(|_| None),
            learned: None,
            teaching: None,
            discarding: None,
            most_scale: MOST_SCALE,
            drawn: Vec::new(),
            live: Live::default(),
            saving: None,
            job: None,
            said: None,
        }
    }
}

/// What the player asked for on the tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Open the editor at the action `action`, called `name`.
    Edit { action: String, name: String },
    /// Go to the card "Fehlende Belegungen übernehmen".
    ShowCarry,
    /// Go to the sticks on the first tab, where the two sticks can be swapped.
    SwapSticks,
}

impl StickMapState {
    /// The state of the real program: the sticks are read for the lighting.
    pub fn reading() -> StickMapState {
        StickMapState { live: Live::reading(), ..StickMapState::default() }
    }

    /// The grip on `stick`: the one the player named, else the guess from the name of the base (`false`: not
    /// confirmed yet).
    /// `None` is a stick without a picture: the list of what lies on it. Only a base of Virpil named `LEFT …` or
    /// `RIGHT …` is guessed to wear the grip the map draws; every other stick is listed until the player says so.
    fn grip_of(&mut self, paths: &Paths, stick: &Stick) -> (Option<Grip>, bool) {
        let grips = self.grips.get_or_insert_with(|| read_grips(paths));
        let sol = stick_map::sol_r_grip(&stick.name, &stick.id);
        let known = stick_map::known_grip(&stick.name, &stick.id);
        match grips.get(&stick.key()) {
            Some(grip) => (*grip, true),
            // The placeholder for a game without any device: the map stands as a sample.
            None if stick.id.is_empty() && stick.name.is_empty() => (Some(Grip::default()), false),
            // The pedals of Virpil are known by their id: no guess, the picture is theirs.
            None if is_ace(stick) => (Some(Grip::AcePedals), true),
            // The SOL-R 2 tells its side by its name: nothing to guess, nothing to ask.
            None if sol.is_some() => (sol, true),
            // The TWCS, the Warthog and the Gladiator of each hand have one picture each: told by the name.
            None if known.is_some() => (known, true),
            None => (stick_map::is_virpil(&stick.id).then(|| Grip::guess(&stick.name)).flatten(), false),
        }
    }

    /// What the tab shows now: the choice of the player (kept in the settings), else everything where pedals are
    /// there, else both hands where there are two sticks, else the first device; a device that is gone leaves the
    /// first.
    fn target_of(&mut self, paths: &Paths, sticks: &[Stick]) -> Target {
        let chosen = *self.target.get_or_insert_with(|| {
            let word = paths.settings().into_iter().find(|(key, _)| key == TARGET_SETTING).map(|(_, value)| value);
            match word {
                Some(Value::Str(word)) => Target::from_word(&word),
                _ => None,
            }
        });
        // Without a choice the factory setting is everything where pedals are there, else both hands. Not kept: the
        // devices may come after the first frame.
        let kept = chosen.unwrap_or(if sticks.iter().any(is_pedal_set) { Target::All } else { Target::Both });
        let everything_is_there = sticks.len() >= 2 && !others(sticks).is_empty();
        match kept {
            Target::All if everything_is_there => Target::All,
            Target::All | Target::Both if hands(sticks).is_some() => Target::Both,
            Target::One(number) if sticks.iter().any(|stick| stick.number == number) => kept,
            _ => Target::One(sticks[0].number),
        }
    }

    /// Chooses what the tab shows and keeps the choice.
    fn set_target(&mut self, paths: &Paths, target: Target) {
        self.target = Some(Some(target));
        self.chosen = None;
        self.chosen_extra = None;
        paths.set_setting(TARGET_SETTING, Value::str(target.word()));
    }

    /// Keeps the grip the player named for `stick` (`None`: another grip).
    fn set_grip(&mut self, paths: &Paths, stick: &Stick, grip: Option<Grip>) {
        let grips = self.grips.get_or_insert_with(|| read_grips(paths));
        grips.insert(stick.key(), grip);
        let kept: Map =
            grips.iter().map(|(key, grip)| (key.clone(), Value::str(grip.map_or(OTHER_GRIP, Grip::word)))).collect();
        paths.set_setting(GRIP_SETTING, Value::Object(kept));
    }

    /// The bindings of the files `id` with or without the factory setting of `names`, joined again only when one of
    /// them changed.
    fn devices(&mut self, names: &Names, id: u64, own: &[(String, Vec<Binding>)]) -> &controls::Devices {
        let key = (id, names.key().to_string(), self.own_only);
        if self.built.as_ref().is_none_or(|(known, _)| *known != key) {
            let view = if self.own_only { View::Mine } else { View::All };
            self.built = Some((key, controls::view(view, own, names.profile())));
        }
        &self.built.as_ref().expect("just built").1
    }

    /// The picture at `n` in [`PICTURES`], made into a texture when it is first shown.
    fn picture(&mut self, ctx: &egui::Context, n: usize) -> egui::TextureId {
        self.pictures[n]
            .get_or_insert_with(|| {
                let picture = decode(PICTURES[n])
                    .unwrap_or_else(|_| egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT));
                ctx.load_texture(PICTURE_NAMES[n], picture, egui::TextureOptions::LINEAR)
            })
            .id()
    }

    /// What was taught in on `stick`.
    fn learned_of(&mut self, paths: &Paths, stick: &Stick) -> Learned {
        self.learned.get_or_insert_with(|| stick_learn::read(paths)).get(&stick.key()).cloned().unwrap_or_default()
    }

    /// Keeps what was taught in on `stick` (nothing: the device is forgotten).
    fn keep_learned(&mut self, paths: &Paths, stick: &Stick, learned: Learned) {
        let all = self.learned.get_or_insert_with(|| stick_learn::read(paths));
        all.insert(stick.key(), learned);
        if !stick_learn::write(paths, all) {
            self.said = Some((true, t("s_jk_al_fehler")));
        }
    }

    /// Begins to teach in `stick`: the controls without a number, or the one control `slot` again.
    fn teach(&mut self, paths: &Paths, stick: &Stick, grip: Grip, slot: Option<&str>) {
        let learned = self.learned_of(paths, stick);
        let session = match slot {
            Some(slot) => Session::one(grip.layout(), &learned, slot),
            None => Some(Session::rest(grip.layout(), &learned)),
        };
        if let Some(session) = session {
            self.search.clear();
            self.doubles_only = false;
            self.discarding = None;
            self.teaching = Some(Teaching { stick: stick.clone(), grip, session, reveal: true });
        }
    }

    /// The rows drawn in the last frame.
    #[cfg(test)]
    pub(crate) fn drawn(&self) -> &[(&'static str, Rect)] {
        &self.drawn
    }
}

/// The grips kept in the settings.
fn read_grips(paths: &Paths) -> BTreeMap<String, Option<Grip>> {
    let kept = paths.settings().into_iter().find(|(key, _)| key == GRIP_SETTING).map(|(_, value)| value);
    let Some(Value::Object(kept)) = kept else { return BTreeMap::new() };
    kept.into_iter()
        .filter_map(|(key, value)| match value {
            Value::Str(word) if word == OTHER_GRIP => Some((key, None)),
            Value::Str(word) => Grip::from_word(&word).map(|grip| (key, Some(grip))),
            _ => None,
        })
        .collect()
}

/// The word the setting keeps for "another grip".
const OTHER_GRIP: &str = "other";

/// A picture of WebP as an image for a texture.
fn decode(bytes: &[u8]) -> Result<egui::ColorImage, String> {
    let picture = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).map_err(|e| e.to_string())?;
    let size = [picture.width() as usize, picture.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(size, picture.to_rgba8().as_raw()))
}

/// The widest the card gets: the map at its largest and the card around it.
fn card_most() -> f32 {
    let (l, _, r, _) = stick_map::ALPHA_PRIME_RIGHT.extent();
    (r - l) * MOST_SCALE + CARD_SIDES
}

/// The id of the row of `input` on the stick `number`.
fn row_id(number: i64, input: &str) -> egui::Id {
    egui::Id::unique(("joystickkarte", number, input))
}

/// The name of a control as the detail and the screen reader give it: "Knopf 8 (Hat, oben)"; without the number
/// where it was not taught in.
fn control_name(group: &Group, control: &Control, learned: &Learned) -> String {
    let element = t(group.element.text_key());
    let motion = t(control.motion.text_key());
    if is_open(control, learned) {
        return format!("{element}, {motion}");
    }
    let label = label_of(control, learned);
    tf(
        "s_jk_steuer",
        &[("0", Arg::from(label.as_str())), ("1", Arg::from(element.as_str())), ("2", Arg::from(motion.as_str()))],
    )
}

/// Whether the number of the control has to be taught in and was not.
fn is_open(control: &Control, learned: &Learned) -> bool {
    stick_learn::is_slot(control.input) && !learned.contains_key(control.input)
}

/// The number of a control: the one of the template, or the one taught in.
fn label_of(control: &Control, learned: &Learned) -> String {
    learned.get(control.input).map_or_else(|| control.label.to_string(), |input| extra_label(input))
}

/// The input of the game the control `input` of the template sends: itself, or what was taught in for its slot.
fn sent_by<'a>(input: &'a str, learned: &'a Learned) -> Option<&'a str> {
    if stick_learn::is_slot(input) { learned.get(input).map(String::as_str) } else { Some(input) }
}

/// The modifier keys in front of the control of an input, in words (`rctrl+button8` gives "Strg rechts"); empty
/// without one.
fn modifier_words(input: &str) -> String {
    stick_map::modifiers_of(input)
        .into_iter()
        .map(|key| controls::input_readable(&key, Some(Kind::Keyboard)))
        .collect::<Vec<_>>()
        .join(" + ")
}

/// The data the tab draws from: the names of the game (`None` while they are read), the binding file as read
/// (`id` names that reading), the devices in it and the bindings a patch took away.
pub struct Data<'a> {
    pub names: Option<&'a Names>,
    pub id: u64,
    pub own: &'a [(String, Vec<Binding>)],
    pub stored: &'a [Assigned],
    pub lost: &'a StickLost,
}

/// Draws the tab.
pub fn show(ui: &mut Ui, scheme: &Scheme, state: &mut StickMapState, paths: &Paths, data: &Data) -> Option<Act> {
    widgets::hint(ui, scheme, &t("s_jk_lead"));
    ui.add_space(GAP);
    let mut act = None;
    crate::layout::capped(ui, card_most() * 2.0, |ui| {
        widgets::card(ui, scheme, |ui| {
            ui.set_min_width(ui.available_width());
            act = card(ui, scheme, state, paths, data);
        })
    });
    act
}

/// One map: a stick with its grip and what lies on its inputs.
struct Board {
    stick: Stick,
    /// The grip of the picture; `None`: the stick has none and everything on it is listed.
    grip: Option<Grip>,
    bound: BTreeMap<String, Vec<Bound>>,
    /// The inputs with more than one action on the same key.
    doubles: BTreeSet<&'static str>,
    /// The inputs the search found (`None` without a search).
    hits: Option<BTreeSet<&'static str>>,
    /// The inputs with something on them that the grip has no place for ([`stick_map::extras`]).
    extras: Vec<String>,
    /// The further inputs the search found (`None` without a search).
    extra_hits: Option<BTreeSet<String>>,
    /// The factory setting counts but is not there (not read yet, not readable): an input without an own binding
    /// is not known to be free.
    unknown: bool,
    /// The numbers taught in on the device (empty for a grip whose numbers are known). `bound` and `extras` name the
    /// slots of the template in place of these inputs.
    learned: Learned,
    /// The device is being taught in: every control shows.
    teaching: bool,
}

/// The two hands in the order of the picture: the left grip left of the right one; without grips the order of the
/// numbers.
fn both_hands(state: &mut StickMapState, paths: &Paths, pair: [&Stick; 2]) -> [(Stick, Option<Grip>); 2] {
    let [first, second] = pair;
    let a = state.grip_of(paths, first).0;
    let b = state.grip_of(paths, second).0;
    let mut out = [(first.clone(), a), (second.clone(), b)];
    if a.is_some_and(Grip::is_right_hand) && !b.is_some_and(Grip::is_right_hand) {
        out.reverse();
    }
    out
}

/// The inside of the card: the choices, the map and the detail.
fn card(ui: &mut Ui, scheme: &Scheme, state: &mut StickMapState, paths: &Paths, data: &Data) -> Option<Act> {
    let mut act = None;
    let (sticks, _) = sticks(data.stored);
    if state.teaching.as_ref().is_some_and(|teaching| !sticks.contains(&teaching.stick)) {
        state.teaching = None;
    }
    if state.teaching.is_some() {
        teaching_card(ui, scheme, state, paths, data);
        return None;
    }
    state.most_scale = MOST_SCALE;
    let target = state.target_of(paths, &sticks);
    stick_row(ui, scheme, state, paths, &sticks, target);
    // The sticks the tab shows, each with its grip: one row of the grip for each, named by its device where two
    // are shown.
    let shown_sticks: Vec<Stick> = match target {
        Target::All => everything(&sticks, state, paths).unwrap_or_default(),
        Target::Both => hands(&sticks).map_or_else(Vec::new, |pair| pair.into_iter().cloned().collect()),
        Target::One(number) => sticks.iter().filter(|stick| stick.number == number).cloned().collect(),
    };
    for one in &shown_sticks {
        let (grip, confirmed) = state.grip_of(paths, one);
        let named_by = if target == Target::One(one.number) { None } else { Some(stick_title(one)) };
        // Only the Virpil pedals and the sticks have a choice to make; other pedals, throttles and panels are lists.
        let learned = grip.filter(|grip| grip.is_learned());
        if !is_hand(one) && !is_ace(one) && target == Target::All {
            if let Some(grip) = learned {
                learned_row(ui, scheme, state, paths, one, grip, named_by.as_deref());
            }
            continue;
        }
        let pedals = is_ace(one);
        let label = match (&named_by, pedals) {
            (Some(name), false) => tf("s_jk_griff_von", &[("0", Arg::from(name.as_str()))]),
            (Some(name), true) => tf("s_jk_bild_von", &[("0", Arg::from(name.as_str()))]),
            (None, false) => t("s_jk_griff"),
            (None, true) => t("s_jk_bild"),
        };
        let offered = Grip::offered(&one.name, &one.id);
        if let Some(named) = grip_row(ui, scheme, &label, grip, confirmed, pedals, offered) {
            state.set_grip(paths, one, named);
        }
        if let Some(grip) = learned {
            learned_row(ui, scheme, state, paths, one, grip, named_by.as_deref());
        }
    }
    ui.horizontal_wrapped(|row| {
        choice_inline(row, scheme, "s_jk_bereich", &FILTERS, &mut state.filter);
        row.add_space(GAP);
        choice_inline(row, scheme, "s_jk_quelle", &SOURCES, &mut state.own_only);
    });
    if ui.available_width() >= TWO_SWITCHES {
        ui.columns(2, |columns| {
            widgets::switch_row(&mut columns[0], scheme, &t("s_jk_unbelegte"), &mut state.unbound);
            widgets::switch_row_help(
                &mut columns[1],
                scheme,
                &t("s_jk_doppelt"),
                &t("s_jk_doppelt_h"),
                &mut state.doubles_only,
            );
        });
    } else {
        widgets::switch_row(ui, scheme, &t("s_jk_unbelegte"), &mut state.unbound);
        widgets::switch_row_help(ui, scheme, &t("s_jk_doppelt"), &t("s_jk_doppelt_h"), &mut state.doubles_only);
    }
    let now = read_sticks(ui, state, paths);
    if state.live.available() && sticks.windows(2).any(|pair| pair[0].id == pair[1].id && !pair[0].id.is_empty()) {
        widgets::hint(ui, scheme, &t("s_jk_live_gleich"));
    }
    ui.horizontal_wrapped(|row| {
        let hint = t("s_jk_suche_hint");
        widgets::search_field(row, &mut state.search, &hint, scheme, SEARCH_WIDTH);
        if let Some(next) = actions_row(row, scheme, state, &sticks) {
            act = Some(next);
        }
        if state.live.available() {
            whole_hint(row, &t("s_jk_live"), color(scheme.sub));
        }
    });
    if let Some((failed, words)) = &state.said {
        let tone = if *failed { scheme.red } else { scheme.good };
        widgets::reading(ui, RichText::new(words).small().color(color(tone)));
    }
    ui.add_space(GAP);
    let Some(names) = data.names else {
        widgets::loading(ui, scheme, &t("s_tk_laedt"));
        return act;
    };
    let width = ui.available_width();
    let shown: Vec<(Stick, Option<Grip>)> = match target {
        Target::Both => match hands(&sticks) {
            Some(pair) => both_hands(state, paths, pair).to_vec(),
            None => Vec::new(),
        },
        Target::All | Target::One(_) => shown_sticks
            .iter()
            .map(|one| {
                let grip = state.grip_of(paths, one).0;
                (one.clone(), grip)
            })
            .collect(),
    };
    let merged = with_unknown(data, names);
    let lost = &merged;
    let boards = boards_of(state, paths, names, data, lost, &shown);
    let note = match names.freshness() {
        crate::joysticks_list::Freshness::Waiting => Some("s_jk_standard_spaeter"),
        crate::joysticks_list::Freshness::Old => Some("s_jk_standard_alt"),
        _ if boards.iter().any(|board| board.unknown) => Some("s_jk_standard_fehlt"),
        _ => None,
    };
    if let Some(note) = note {
        widgets::reading(ui, RichText::new(t(note)).color(color(versekit_core::theme::WARNING_ORANGE)));
        ui.add_space(GAP);
    }
    finish_saving(ui, scheme, state, &boards, names, lost);
    if !lost.unknown.is_empty() {
        let on_sticks =
            lost.unknown.iter().filter(|(number, ..)| shown.iter().any(|(s, _)| s.number == *number)).count();
        let words = tf("s_jk_unbekannte", &[("0", Arg::from(lost.unknown.len())), ("1", Arg::from(on_sticks))]);
        widgets::reading(ui, RichText::new(words).color(color(versekit_core::theme::WARNING_ORANGE)));
        ui.add_space(GAP);
    }
    if let Some(next) = lost_banner(ui, scheme, lost, &shown) {
        act = Some(next);
    }
    legend(ui, scheme, &boards);
    search_line(ui, scheme, state, &boards);
    ui.add_space(GAP);
    state.drawn.clear();
    if boards.iter().any(|board| board.grip.is_none()) {
        widgets::hint(ui, scheme, &t("s_jk_ohne_bild"));
    }
    show_maps(ui, scheme, state, &boards, names, lost, width, now);
    extras_block(ui, scheme, state, &boards, names, lost, now);
    ui.add_space(GAP);
    if let Some(next) = detail(ui, scheme, state, paths, &boards, names) {
        act = Some(next);
    }
    act
}

/// Reads what came from the sticks since the last frame, where reading is allowed; gives the time of the frame.
fn read_sticks(ui: &Ui, state: &mut StickMapState, paths: &Paths) -> f64 {
    let now = ui.input(|i| i.time);
    let allowed = paths.host.var(ENV_NO_STICK_READ).is_none()
        && paths.host.var(versekit_core::game_start::ENV_NO_PROCESS).is_none();
    if allowed {
        state.live.poll(ui.ctx(), now);
    }
    now
}

/// The row of a device whose numbers are taught in: how many are, the way to teach in the rest and to throw them
/// away (asked once more before).
fn learned_row(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    paths: &Paths,
    stick: &Stick,
    grip: Grip,
    named_by: Option<&str>,
) {
    let learned = state.learned_of(paths, stick);
    let (done, all) = stick_learn::progress(grip.layout(), &learned);
    let blocked = if input_device::ids_from_ident(&stick.id).is_none() {
        Some(t("s_jk_al_ohne_kennung"))
    } else if !state.live.available() {
        Some(t("s_jk_al_kein_stick"))
    } else {
        None
    };
    ui.horizontal_wrapped(|row| {
        let count = tf("s_jk_al_stand", &[("0", Arg::from(done)), ("1", Arg::from(all))]);
        let words = named_by.map_or_else(|| count.clone(), |name| format!("{name} · {count}"));
        row.label(RichText::new(words).color(color(scheme.sub)));
        if state.discarding.as_ref() == Some(&stick.key()) {
            row.label(RichText::new(t("s_jk_al_verwerfen_frage")).color(color(versekit_core::theme::WARNING_ORANGE)));
            let yes = t("s_jk_al_verwerfen_ja");
            if row.add(widgets::Button::new(&yes, ButtonKind::Danger, scheme).icon("trash-2")).clicked() {
                state.discarding = None;
                state.keep_learned(paths, stick, Learned::new());
            }
            let no = t("s_jk_al_verwerfen_nein");
            if row.add(widgets::Button::new(&no, ButtonKind::Normal, scheme)).clicked() {
                state.discarding = None;
            }
            return;
        }
        if done < all {
            let word = t(if done == 0 { "s_jk_al_start" } else { "s_jk_al_weiter" });
            let kind = if done == 0 { ButtonKind::Strong } else { ButtonKind::Normal };
            let start = widgets::Button::new(&word, kind, scheme).icon("graduation-cap").blocked(blocked.as_deref());
            let mut response = row.add(start);
            if blocked.is_none() {
                response = response.on_hover_text(t("s_jk_al_start_h"));
            }
            if response.clicked() && blocked.is_none() {
                state.teach(paths, stick, grip, None);
            }
        }
        if done > 0 {
            let word = t("s_jk_al_verwerfen");
            let discard = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("trash-2");
            if row.add(discard).on_hover_text(t("s_jk_al_verwerfen_h")).clicked() {
                state.discarding = Some(stick.key());
            }
        } else if let Some(hint) = grip.numbers_hint_key() {
            whole_hint(row, &t(hint), color(scheme.sub));
        }
    });
}

/// The least height left for the task above the map while a device is taught in, in points.
const TASK_HEIGHT: f32 = 190.0;

/// The card while a device is taught in: the task, its buttons and the map with the blinking place.
fn teaching_card(ui: &mut Ui, scheme: &Scheme, state: &mut StickMapState, paths: &Paths, data: &Data) {
    let now = read_sticks(ui, state, paths);
    let Some(mut teaching) = state.teaching.take() else { return };
    let ms = (now * 1000.0) as u64;
    let device = input_device::ids_from_ident(&teaching.stick.id);
    for press in state.live.fresh().iter().filter(|press| Some(press.device) == device) {
        teaching.session.press(&press.input, press.travel, ms);
    }
    teaching.session.tick(ms);
    let mut keep = teaching.session.wanted().is_none();
    let mut leave = false;
    if !keep {
        task(ui, scheme, &mut teaching, state.live.available(), &mut keep, &mut leave);
    }
    ui.add_space(GAP);
    if let Some(names) = data.names {
        let shown = [(teaching.stick.clone(), Some(teaching.grip))];
        let extent = teaching.grip.layout().extent();
        let room = (ui.clip_rect().height() - TASK_HEIGHT) / (extent.3 - extent.1);
        state.most_scale = room.clamp(LEAST_SCALE, MOST_SCALE);
        state.drawn.clear();
        let lost = StickLost::default();
        state.teaching = Some(teaching);
        let boards = boards_of(state, paths, names, data, &lost, &shown);
        let width = ui.available_width();
        show_maps(ui, scheme, state, &boards, names, &lost, width, now);
        teaching = match state.teaching.take() {
            Some(teaching) => teaching,
            None => return,
        };
    } else {
        widgets::loading(ui, scheme, &t("s_tk_laedt"));
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    if keep {
        state.keep_learned(paths, &teaching.stick, teaching.session.learned().clone());
        ui.ctx().request_repaint();
    } else if !leave {
        state.teaching = Some(teaching);
    }
}

/// The task: which control the player should use now, or the question where its number is already taken, and the
/// buttons for it. `keep` ends the teaching and keeps it, `leave` ends it and forgets it.
fn task(ui: &mut Ui, scheme: &Scheme, teaching: &mut Teaching, connected: bool, keep: &mut bool, leave: &mut bool) {
    let Some(control) = teaching.session.wanted() else { return };
    let title = tf("s_jk_al_titel", &[("0", Arg::from(stick_title(&teaching.stick).as_str()))]);
    let head = widgets::card_title(ui, scheme, &title);
    if std::mem::take(&mut teaching.reveal) {
        head.scroll_to_me(Some(egui::Align::TOP));
    }
    let name_of = |slot: &str| {
        teaching
            .grip
            .layout()
            .groups
            .iter()
            .find_map(|group| {
                group.controls.iter().find(|c| c.input == slot).map(|c| control_name(group, c, &Learned::new()))
            })
            .unwrap_or_default()
    };
    let (step, steps) = teaching.session.step();
    let name = name_of(control.input);
    let words =
        tf("s_jk_al_schritt", &[("0", Arg::from(step)), ("1", Arg::from(steps)), ("2", Arg::from(name.as_str()))]);
    widgets::reading(ui, RichText::new(words).strong());
    let twice = teaching.session.twice().cloned();
    if let Some(twice) = &twice {
        let input = controls::input_readable(&twice.input, Some(Kind::Joystick));
        let other = name_of(&twice.slot);
        let words = tf("s_jk_al_doppelt", &[("0", Arg::from(input.as_str())), ("1", Arg::from(other.as_str()))]);
        widgets::reading(ui, RichText::new(words).color(color(versekit_core::theme::WARNING_ORANGE)));
        ui.horizontal_wrapped(|row| {
            for (key, answer) in [
                ("s_jk_al_verschieben", Answer::Move),
                ("s_jk_al_beide", Answer::Both),
                ("s_jk_al_anderer", Answer::Again),
            ] {
                let word = t(key);
                if row.add(widgets::Button::new(&word, ButtonKind::Normal, scheme)).clicked() {
                    teaching.session.answer(answer);
                }
            }
        });
    } else {
        let key = if connected { "s_jk_al_druecke" } else { "s_jk_al_kein_stick" };
        widgets::hint(ui, scheme, &t(key));
    }
    ui.horizontal_wrapped(|row| {
        let button = |row: &mut Ui, key: &str, icon: &str, kind: ButtonKind| {
            let word = t(key);
            let help = t(&format!("{key}_h"));
            row.add(widgets::Button::new(&word, kind, scheme).icon(icon)).on_hover_text(help).clicked()
        };
        if twice.is_none() && button(row, "s_jk_al_ueberspringen", "arrow-right", ButtonKind::Normal) {
            teaching.session.skip();
        }
        if teaching.session.can_go_back() && button(row, "s_jk_al_zurueck", "undo-2", ButtonKind::Normal) {
            teaching.session.back();
        }
        if button(row, "s_jk_al_fertig", "check", ButtonKind::Strong) {
            *keep = true;
        }
        if button(row, "s_jk_al_abbrechen", "x", ButtonKind::Normal) {
            *leave = true;
        }
    });
}

/// The left, top, right and bottom size of the biggest map among `boards`, as its width and height.
fn biggest_extent(boards: &[&Board]) -> (f32, f32) {
    boards
        .iter()
        .filter_map(|board| board.grip.map(|grip| grip.layout().extent()))
        .fold((0.0f32, 0.0f32), |(w, h), (l, t0, r, b)| (w.max(r - l), h.max(b - t0)))
}

/// The maps with a picture: the grips side by side where each gets room for its least size, else one below the
/// other; then the pedals, each below them and in the middle, no larger than the grips so that they fit in one view.
#[allow(clippy::too_many_arguments)]
fn show_maps(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    boards: &[Board],
    names: &Names,
    lost: &StickLost,
    width: f32,
    now: f64,
) {
    let on_pedals = |board: &&Board| board.grip.is_some_and(Grip::is_pedals);
    let sticks: Vec<&Board> = boards.iter().filter(|board| !on_pedals(board)).collect();
    let pedals: Vec<&Board> = boards.iter().filter(on_pedals).collect();
    let extent = biggest_extent(&sticks);
    let most = state.most_scale;
    let mut base = most;
    if extent.0 > 0.0 {
        // Two maps stand side by side where each gets room for its least size, else one below the other.
        let gripped = sticks.iter().filter(|board| board.grip.is_some()).count();
        let side_by_side = gripped == 2 && (width - GAP) / 2.0 >= extent.0 * LEAST_SCALE;
        let each = if side_by_side { (width - GAP) / 2.0 } else { width };
        let scale = (each / extent.0).min(most);
        base = scale;
        // Where the maps are no wider than their halves, the two stand in the middle of the card.
        let (each, pad) = if side_by_side {
            let own = (extent.0 * scale).min(each);
            (own, ((width - own * 2.0 - GAP) / 2.0).max(0.0))
        } else {
            (each, 0.0)
        };
        let rows: Vec<&[&Board]> = if side_by_side { vec![&sticks[..]] } else { sticks.chunks(1).collect() };
        for row in rows {
            if scale >= LEAST_SCALE && pad > 1.0 {
                ui.horizontal_top(|line| {
                    line.spacing_mut().item_spacing.x = 0.0;
                    line.add_space(pad);
                    boards_row(line, scheme, state, row, names, lost, scale, each, now);
                });
            } else if scale >= LEAST_SCALE {
                boards_row(ui, scheme, state, row, names, lost, scale, each, now);
            } else {
                egui::ScrollArea::horizontal().id_salt(("joystickkarte", row[0].stick.number)).show(ui, |ui| {
                    boards_row(ui, scheme, state, row, names, lost, LEAST_SCALE, extent.0 * LEAST_SCALE, now);
                });
            }
            ui.add_space(GAP);
        }
    }
    for one in pedals {
        let (w, _) = biggest_extent(&[one]);
        let scale = (width / w).min(base);
        if scale >= LEAST_SCALE {
            let pad = ((width - w * scale) / 2.0).max(0.0);
            ui.horizontal_top(|row| {
                row.spacing_mut().item_spacing.x = 0.0;
                row.add_space(pad);
                board(row, scheme, state, one, names, lost, scale, now);
            });
        } else {
            egui::ScrollArea::horizontal().id_salt(("joystickkarte", one.stick.number)).show(ui, |ui| {
                board(ui, scheme, state, one, names, lost, LEAST_SCALE, now);
            });
        }
        ui.add_space(GAP);
    }
}

/// The maps of the sticks shown: what lies on each input, which inputs are doubly bound, what the search found.
fn boards_of(
    state: &mut StickMapState,
    paths: &Paths,
    names: &Names,
    data: &Data,
    lost: &StickLost,
    shown: &[(Stick, Option<Grip>)],
) -> Vec<Board> {
    let filter = state.filter;
    let query = state.search.trim().to_lowercase();
    // ⚠ A factory setting of another version of the game is no ground for "free": the version is not the one
    // installed (the game runs, the archive is not read again yet).
    let unknown = !state.own_only && (factory_missing(names) || names.freshness() != Freshness::Current);
    // What is taught in right now counts already.
    let taught: Vec<(Learned, bool)> = shown
        .iter()
        .map(|(stick, grip)| match &state.teaching {
            _ if !grip.is_some_and(Grip::is_learned) => (Learned::new(), false),
            Some(teaching) if teaching.stick == *stick => (teaching.session.learned().clone(), true),
            _ => (state.learned_of(paths, stick), false),
        })
        .collect();
    let devices = state.devices(names, data.id, data.own);
    shown
        .iter()
        .zip(taught)
        .map(|((stick, grip), (learned, teaching))| {
            let mut bound = stick_map::bindings(devices, names.profile(), stick.number, filter);
            // The hat that is a point of view says `hat1_up`, else `button42`: one box for both.
            if let Some(grip) = grip {
                grip.merge_pov(&mut bound);
            }
            stick_learn::to_slots(&mut bound, &learned);
            let layout = grip.map(Grip::layout);
            let doubles = layout.map_or_else(BTreeSet::new, |layout| doubles_of(devices, stick.number, layout, &bound));
            let hits = layout
                .and_then(|layout| (!query.is_empty()).then(|| search_hits(names, layout, &bound, &learned, &query)));
            let missing: Vec<String> = lost
                .lines
                .iter()
                .chain(&lost.unknown)
                .filter(|(number, ..)| *number == stick.number)
                .filter_map(|(_, input, _)| stick_map::control_of(input))
                .map(|input| grip.and_then(|grip| grip.pov_button(&input)).map_or(input, String::from))
                .map(|input| stick_learn::slot_of(&learned, &input).map_or(input.clone(), String::from))
                .collect();
            let extras = stick_map::extras(layout, &bound, &missing);
            let extra_hits = (!query.is_empty()).then(|| {
                extras
                    .iter()
                    .filter(|input| {
                        extra_matches(names, input, bound.get(*input).map_or(&[][..], Vec::as_slice), &query)
                    })
                    .cloned()
                    .collect()
            });
            Board {
                stick: stick.clone(),
                grip: *grip,
                bound,
                doubles,
                hits,
                extras,
                extra_hits,
                unknown,
                learned,
                teaching,
            }
        })
        .collect()
}

/// Whether the factory setting of the game is missing: no profile was read from the archive, so the own bindings
/// are all there is.
fn factory_missing(names: &Names) -> bool {
    names.profile().defaults.is_empty()
}

/// The inputs of the grip with more than one action on the same key of the same stick: what the editor tells
/// before it binds ([`controls::conflicts`]).
fn doubles_of(
    devices: &Devices,
    number: i64,
    layout: &Layout,
    bound: &BTreeMap<String, Vec<Bound>>,
) -> BTreeSet<&'static str> {
    let device = format!("js{number}");
    layout
        .inputs()
        .filter(|control| {
            bound.get(control.input).is_some_and(|on| {
                on.iter().any(|b| !controls::conflicts(devices, &b.action, &device, &b.input).is_empty())
            })
        })
        .map(|control| control.input)
        .collect()
}

/// The inputs that match the search: the number or the name of the control, or an action on it (its name or its
/// technical name), or its part of the game. A figure alone means the number of the button.
fn search_hits(
    names: &Names,
    layout: &Layout,
    bound: &BTreeMap<String, Vec<Bound>>,
    learned: &Learned,
    query: &str,
) -> BTreeSet<&'static str> {
    let figure = query.chars().all(|c| c.is_ascii_digit());
    let mut hits = BTreeSet::new();
    for group in layout.groups {
        for control in group.controls {
            let on = bound.get(control.input).map_or(&[][..], Vec::as_slice);
            let hit = if figure {
                label_of(control, learned).eq_ignore_ascii_case(query)
            } else {
                let mut texts = vec![control_name(group, control, learned)];
                texts.extend(sent_by(control.input, learned).map(String::from));
                for b in on {
                    texts.push(action_name(names, &b.action));
                    texts.push(b.action.clone());
                    texts.push(b.action.replace('_', " "));
                    texts.push(t(b.area.text_key()));
                }
                texts.iter().any(|text| text.to_lowercase().contains(query))
            };
            if hit {
                hits.insert(control.input);
            }
        }
    }
    hits
}

/// Whether a further input matches the search: its name, the word of the input or what lies on it.
fn extra_matches(names: &Names, input: &str, on: &[Bound], query: &str) -> bool {
    let figure = query.chars().all(|c| c.is_ascii_digit());
    if figure {
        return extra_label(input).eq_ignore_ascii_case(query);
    }
    let mut texts = vec![input.to_string(), controls::input_readable(input, Some(Kind::Joystick))];
    for b in on {
        texts.push(action_name(names, &b.action));
        texts.push(b.action.clone());
        texts.push(b.action.replace('_', " "));
        texts.push(t(b.area.text_key()));
    }
    texts.iter().any(|text| text.to_lowercase().contains(query))
}

/// The short sign of a further input in its row: the number of a button, `S2` for `slider2`, `rZ` for `rotz`.
fn extra_label(input: &str) -> String {
    let plain = stick_map::control_of(input).unwrap_or_default();
    if let Some(number) = plain.strip_prefix("button") {
        number.to_string()
    } else if let Some(number) = plain.strip_prefix("slider") {
        format!("S{number}")
    } else if let Some(axis) = plain.strip_prefix("rot") {
        format!("r{}", axis.to_uppercase())
    } else if let Some(hat) = plain.strip_prefix("hat") {
        // `hat1_up` is `H1`: the whole word would run into the name of the input next to it.
        format!("H{}", hat.split('_').next().unwrap_or_default())
    } else {
        plain.to_uppercase()
    }
}

/// The line under the search: how many inputs match.
fn search_line(ui: &mut Ui, scheme: &Scheme, state: &StickMapState, boards: &[Board]) {
    if state.search.trim().is_empty() {
        return;
    }
    let found: usize = boards.iter().filter_map(|b| b.hits.as_ref()).map(BTreeSet::len).sum::<usize>()
        + boards.iter().filter_map(|b| b.extra_hits.as_ref()).map(BTreeSet::len).sum::<usize>();
    let words = if found == 0 { t("s_jk_suche_nichts") } else { tf("s_jk_suche_treffer", &[("0", Arg::from(found))]) };
    widgets::hint(ui, scheme, &words);
}

/// The buttons under the choices: save the map as a picture, and the way to the swapping of the sticks.
fn actions_row(row: &mut Ui, scheme: &Scheme, state: &mut StickMapState, sticks: &[Stick]) -> Option<Act> {
    let mut act = None;
    let busy = state.saving.is_some() || state.job.is_some();
    {
        let word = t("s_jk_speichern");
        let save =
            widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("download").blocked(busy.then_some("…"));
        if row.add(save).on_hover_text(t("s_jk_speichern_h")).clicked() {
            state.said = None;
            state.saving = Some(file_dialog::save_file(
                row.ctx(),
                &t("s_jk_speichern_titel"),
                &[("PNG", &["png"])],
                None,
                "joystick-karte.png",
            ));
        }
        if sticks.len() >= 2 {
            let word = t("s_jk_tauschen");
            let swap = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("arrow-left-right");
            if row.add(swap).on_hover_text(t("s_jk_tauschen_h")).clicked() {
                act = Some(Act::SwapSticks);
            }
        }
    }
    act
}

/// A choice inside a row that goes on: its name and a button for each value, the chosen one filled.
fn choice_inline<T: Copy + PartialEq>(
    row: &mut Ui,
    scheme: &Scheme,
    title: &str,
    all: &[(T, &str, &str, &str)],
    chosen: &mut T,
) {
    row.label(RichText::new(t(title)).color(color(scheme.sub)));
    for (value, _, name, hover) in all {
        let on = *chosen == *value;
        let kind = if on { ButtonKind::Strong } else { ButtonKind::Normal };
        let word = t(name);
        let response = row.add(widgets::Button::new(&word, kind, scheme)).on_hover_text(t(hover));
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &word));
        if response.clicked() && !on {
            *chosen = *value;
        }
    }
}

/// The row of the sticks: one button for each, the chosen one filled.
fn stick_row(ui: &mut Ui, scheme: &Scheme, state: &mut StickMapState, paths: &Paths, sticks: &[Stick], shown: Target) {
    ui.horizontal_wrapped(|row| {
        row.label(RichText::new(t("s_jk_stick")).color(color(scheme.sub)));
        // "All" first where there are devices besides the sticks, then "both" where there are two sticks (named
        // "both sticks" where there is something besides them).
        let everything = sticks.len() >= 2 && !others(sticks).is_empty();
        let both = if everything { t("s_jk_beide_sticks") } else { t("s_jk_beide") };
        let choices = everything
            .then(|| (Target::All, t("s_jk_geraete_alle"), t("s_jk_geraete_alle_h")))
            .into_iter()
            .chain(hands(sticks).map(|_| (Target::Both, both, t("s_jk_beide_h"))))
            .chain(sticks.iter().map(|stick| (Target::One(stick.number), stick_title(stick), t("s_jk_stick_h"))));
        for (target, word, hover) in choices {
            let on = target == shown;
            let kind = if on { ButtonKind::Strong } else { ButtonKind::Normal };
            let response = row.add(widgets::Button::new(&word, kind, scheme)).on_hover_text(hover);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &word));
            if response.clicked() && !on {
                state.set_target(paths, target);
            }
        }
    });
}

/// The name of a stick in its button and in the titles: `js2 · name`.
fn stick_title(stick: &Stick) -> String {
    if stick.name.is_empty() { format!("js{}", stick.number) } else { format!("js{} · {}", stick.number, stick.name) }
}

/// The row of the grips: the one shown filled (`None`: another grip). A click names the grip, also on the one shown
/// while it is only guessed (that confirms the guess). The answer is the grip named (`Some(None)`: another grip).
fn grip_row(
    ui: &mut Ui,
    scheme: &Scheme,
    label: &str,
    shown: Option<Grip>,
    confirmed: bool,
    pedals: bool,
    offered: &[Grip],
) -> Option<Option<Grip>> {
    let mut named = None;
    ui.horizontal_wrapped(|row| {
        row.label(RichText::new(label).color(color(scheme.sub)));
        // The pedals of Virpil have one picture; the way out is the list.
        let choices: Vec<(Option<Grip>, &str, &str)> = if pedals {
            vec![
                (Some(Grip::AcePedals), "s_jk_g_ace_pedals", "s_jk_g_ace_pedals_h"),
                (None, "s_jk_g_pedale_ohne", "s_jk_g_pedale_ohne_h"),
            ]
        } else {
            // A device offers the grips of its own make, any other stick the grips of Virpil.
            offered
                .iter()
                .map(|grip| {
                    let (name, hover) = grip.choice_keys();
                    (Some(*grip), name, hover)
                })
                .chain([(None, "s_jk_g_anderer", "s_jk_g_anderer_h")])
                .collect()
        };
        for (grip, name, hover) in choices {
            let on = grip == shown;
            let kind = if on { ButtonKind::Strong } else { ButtonKind::Normal };
            let word = t(name);
            let help = format!("{} {}", t(hover), t("s_jk_griff_h"));
            let response = row.add(widgets::Button::new(&word, kind, scheme)).on_hover_text(help);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &word));
            if response.clicked() && (!on || !confirmed) {
                named = Some(grip);
            }
        }
        if let Some(shown) = shown
            && !pedals
        {
            whole_hint(row, &t(shown.model_key()), color(scheme.sub));
            // Removable once an owner has confirmed the numbers of a device: its hint key.
            if let Some(hint) = shown.numbers_hint_key().filter(|_| !shown.is_learned()) {
                whole_hint(row, &t(hint), color(scheme.sub));
            }
        }
        if !confirmed && let Some(shown) = shown {
            let side = t(shown.choice_keys().0);
            whole_hint(row, &tf("s_jk_griff_vermutet", &[("0", Arg::from(side.as_str()))]), color(scheme.sub));
        }
    });
    named
}

/// A hint inside a wrapping row that is never broken in the middle of its sentence: where the rest of the line is too
/// short for all of it, it starts the next line (a hint longer than a whole line wraps there as any text does).
fn whole_hint(row: &mut Ui, text: &str, tone: egui::Color32) {
    let words = RichText::new(text).small().color(tone);
    let full = egui::WidgetText::from(words.clone())
        .into_galley(row, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Small)
        .size()
        .x;
    // ⚠ In a wrapping row `available_width` is the whole line; what is left of the current line is
    // `available_size_before_wrap`.
    if row.available_size_before_wrap().x < full && row.cursor().min.x > row.max_rect().min.x + 1.0 {
        row.end_row();
    }
    row.label(words);
}

/// The line about the bindings a patch took away: how many are missing, how many of them on the sticks, and the
/// way to the card that puts them back. The count is the one of that card.
fn lost_banner(ui: &mut Ui, scheme: &Scheme, lost: &StickLost, shown: &[(Stick, Option<Grip>)]) -> Option<Act> {
    if lost.total == 0 {
        return None;
    }
    let on_sticks = lost.lines.iter().filter(|(number, ..)| shown.iter().any(|(s, _)| s.number == *number)).count();
    let words = tf("s_jk_fehlen", &[("0", Arg::from(lost.total)), ("1", Arg::from(on_sticks))]);
    let mut act = None;
    ui.horizontal_wrapped(|row| {
        if let Some(icon) = crate::icons::image("triangle-alert", versekit_core::theme::WARNING_ORANGE, 16.0) {
            row.add(icon);
        }
        row.label(RichText::new(&words).color(color(versekit_core::theme::WARNING_ORANGE)));
        let word = t("s_bc_titel");
        let go = widgets::Button::new(&word, ButtonKind::Normal, scheme);
        if row.add(go).on_hover_text(t("s_jk_fehlen_h")).clicked() {
            act = Some(Act::ShowCarry);
        }
    });
    act
}

/// The colours of the parts of the game that lie on the sticks now, each with its name.
fn legend(ui: &mut Ui, scheme: &Scheme, boards: &[Board]) {
    let areas: Vec<Area> = Area::ALL
        .iter()
        .map(|(area, _)| *area)
        .filter(|area| boards.iter().any(|board| board.bound.values().any(|on| on.iter().any(|b| b.area == *area))))
        .collect();
    if areas.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|row| {
        for area in areas {
            let (dot, _) = row.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            row.painter().rect_filled(dot, 2.0, color(area_color(area, scheme)));
            row.label(RichText::new(t(area.text_key())).small());
            row.add_space(GAP);
        }
    });
}

/// The rows of `group` that show: all, or only those with a binding, or only the doubly bound ones.
fn shown_rows<'a>(state: &StickMapState, group: &'a Group, board: &Board) -> Vec<&'a Control> {
    group
        .controls
        .iter()
        .filter(|control| {
            if board.teaching {
                return true;
            }
            if state.doubles_only {
                return board.doubles.contains(control.input);
            }
            if control.only_bound {
                return board.bound.contains_key(control.input);
            }
            state.unbound || board.bound.contains_key(control.input)
        })
        .collect()
}

/// The maps side by side (or the one map), each `each` points wide.
#[allow(clippy::too_many_arguments)]
fn boards_row(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    boards: &[&Board],
    names: &Names,
    lost: &StickLost,
    scale: f32,
    each: f32,
    now: f64,
) {
    if boards.len() == 1 {
        board(ui, scheme, state, boards[0], names, lost, scale, now);
        return;
    }
    ui.horizontal_top(|row| {
        row.spacing_mut().item_spacing.x = GAP;
        for one in boards.iter().filter(|one| one.grip.is_some()) {
            row.allocate_ui_with_layout(vec2(each, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                board(ui, scheme, state, one, names, lost, scale, now)
            });
        }
    });
}

/// How a row looks besides its words.
struct Look {
    /// The input is lit: the player presses it now.
    lit: bool,
    /// The search left it out.
    dim: bool,
    /// More than one action on the same key.
    double: bool,
    /// The actions a patch took from this input.
    lost: Vec<String>,
}

/// The map: the picture of the grip, then for each control its line and its box, `scale` points to a point of the
/// template.
#[allow(clippy::too_many_arguments)]
fn board(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    board: &Board,
    names: &Names,
    lost: &StickLost,
    scale: f32,
    now: f64,
) {
    let Some(grip) = board.grip else { return };
    let layout = grip.layout();
    let (l, t0, r, b) = layout.extent();
    let (area, _) = ui.allocate_exact_size(vec2((r - l) * scale, (b - t0) * scale), Sense::hover());
    let at = |(x, y): (f32, f32)| -> Pos2 { area.min + vec2((x - l) * scale, (y - t0) * scale) };
    let texture = state.picture(ui.ctx(), grip.picture_index());
    let (pl, pt, pr, pb) = layout.picture;
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let searching = board.hits.is_some();
    let tone = if searching { egui::Color32::WHITE.gamma_multiply(0.7) } else { egui::Color32::WHITE };
    ui.painter().image(texture, Rect::from_min_max(at((pl, pt)), at((pr, pb))), uv, tone);
    for (n, (bl, bt, br, bb)) in grip.more_pictures() {
        let texture = state.picture(ui.ctx(), n);
        ui.painter().image(texture, Rect::from_min_max(at((bl, bt)), at((br, bb))), uv, tone);
    }
    for group in layout.groups {
        let rows = shown_rows(state, group, board);
        if rows.is_empty() {
            continue;
        }
        let hit = |control: &Control| board.hits.as_ref().is_none_or(|hits| hits.contains(control.input));
        let group_hit = rows.iter().any(|control| hit(control));
        let lit = rows.iter().any(|control| is_lit(state, board, control.input, now));
        let (bl, bt, br, bb) = layout.box_of(group, rows.len());
        let end = stick_map::line_end(group.anchor, (bl, bt, br, bb));
        let faint = if group_hit { color(scheme.sub) } else { color(scheme.line) };
        let (stroke, dot) = if lit {
            (egui::Stroke::new(3.0, color(scheme.accent)), 8.0)
        } else if searching && group_hit {
            (egui::Stroke::new(2.0, color(scheme.accent)), 4.5)
        } else {
            (egui::Stroke::new(1.5, faint), 3.5)
        };
        ui.painter().line_segment([at(group.anchor), at(end)], stroke);
        let ring = if lit { color(scheme.accent) } else { color(scheme.fg) };
        let fill = if lit { color(scheme.accent).gamma_multiply(0.45) } else { color(scheme.surface) };
        ui.painter().circle(at(group.anchor), dot, fill, egui::Stroke::new(if lit { 2.5 } else { 1.5 }, ring));
        let frame = Rect::from_min_max(at((bl, bt)), at((br, bb)));
        for (n, control) in rows.iter().enumerate() {
            let top = bt + stick_map::ROW * n as f32;
            let rect = Rect::from_min_max(at((bl, top)), at((br, top + stick_map::ROW)));
            let on = board.bound.get(control.input).map_or(&[][..], Vec::as_slice);
            let look = Look {
                lit: is_lit(state, board, control.input, now),
                dim: !hit(control),
                double: board.doubles.contains(control.input),
                lost: control_lost(lost, board, control.input, names),
            };
            row(ui, scheme, state, board, group, control, rect, on, names, &look, scale);
        }
        ui.painter().rect_stroke(
            frame,
            control_radius(scheme),
            egui::Stroke::new(1.0, color(scheme.line)),
            egui::StrokeKind::Outside,
        );
        // The number of each button of a block stands on the button.
        let small = egui::TextStyle::Small.resolve(ui.style());
        for (mark, control) in group
            .marks
            .iter()
            .filter_map(|mark| rows.iter().find(|control| control.input == mark.input).map(|control| (mark, *control)))
        {
            let on = is_lit(state, board, control.input, now);
            let tone = if on { color(scheme.accent) } else { color(scheme.fg) };
            let number =
                ui.painter().layout_no_wrap(label_of(control, &board.learned), crate::fonts::bold(small.size), tone);
            let pill = Rect::from_center_size(at(mark.at), number.size() + vec2(8.0, 3.0));
            let fill = if on { color(scheme.accent).gamma_multiply(0.45) } else { color(scheme.surface) };
            ui.painter().rect(
                pill,
                pill.height() / 2.0,
                fill,
                egui::Stroke::new(if on { 2.5 } else { 1.5 }, tone),
                egui::StrokeKind::Outside,
            );
            ui.painter().galley(pill.center() - number.size() / 2.0, number, tone);
        }
    }
    if board.teaching {
        asked_places(ui, scheme, state, layout, &at, now);
    }
}

/// How often the place asked for changes its look, in a second.
const BLINKS: f64 = 3.0;

/// The place the player should use now blinks; the place that has the same number already stands orange.
fn asked_places(
    ui: &Ui,
    scheme: &Scheme,
    state: &StickMapState,
    layout: &Layout,
    at: &dyn Fn((f32, f32)) -> Pos2,
    now: f64,
) {
    let place = |slot: &str| {
        layout.groups.iter().find(|group| group.controls.iter().any(|c| c.input == slot)).map(|group| {
            let mark = group.marks.iter().find(|mark| mark.input == slot);
            at(mark.map_or(group.anchor, |mark| mark.at))
        })
    };
    let (wanted, twice) = match &state.teaching {
        Some(teaching) => (teaching.session.wanted(), teaching.session.twice()),
        None => return,
    };
    if let Some(center) = twice.and_then(|twice| place(&twice.slot)) {
        let orange = color(versekit_core::theme::WARNING_ORANGE);
        ui.painter().circle_stroke(center, 15.0, egui::Stroke::new(4.0, orange));
    }
    if let Some(center) = wanted.and_then(|control| place(control.input)) {
        let accent = color(scheme.accent);
        let on = (now * BLINKS) as i64 % 2 == 0;
        let (radius, fill) = if on { (17.0, accent.gamma_multiply(0.55)) } else { (11.0, egui::Color32::TRANSPARENT) };
        // A dark ring under the green one keeps it readable on any part of the picture.
        ui.painter().circle_stroke(center, radius, egui::Stroke::new(7.0, egui::Color32::BLACK.gamma_multiply(0.6)));
        ui.painter().circle(center, radius, fill, egui::Stroke::new(3.5, accent));
    }
}

/// The lost lines of `data` and the own lines of the sticks that the game does not know in the `actionmap` the
/// line stands in (a patch moved the action): they would show as free otherwise, with something lying on them.
fn with_unknown(data: &Data, names: &Names) -> StickLost {
    let mut lost = data.lost.clone();
    let profile = names.profile();
    // A profile of another version of the game cannot say where an action stands now.
    if profile.is_empty() || names.freshness() != Freshness::Current {
        return lost;
    }
    for (device, list) in data.own {
        let Some(number) = device.strip_prefix("js").and_then(|n| n.parse::<i64>().ok()) else { continue };
        for line in list {
            if !line.input.is_empty() && !profile.stands_in(&line.action, &line.section) {
                lost.unknown.push((number, line.input.clone(), line.action.clone()));
            }
        }
    }
    lost
}

/// Marks a name among the lost ones as a line the game does not know in that place.
const UNKNOWN_MARK: char = '\u{1}';

/// The name of a lost line and whether it is one the game does not know here.
fn lost_split(name: &str) -> (&str, bool) {
    match name.strip_prefix(UNKNOWN_MARK) {
        Some(plain) => (plain, true),
        None => (name, false),
    }
}

/// What a lost line says in a hover text or to a screen reader.
fn lost_words(name: &str) -> String {
    let (plain, unknown) = lost_split(name);
    tf(if unknown { "s_jk_unbekannt_hover" } else { "s_tk_verloren" }, &[("0", Arg::from(plain))])
}

/// The actions a patch took from the control `control` of the stick `number`, and after them the own lines on it
/// that the game does not know in that place (marked, see [`UNKNOWN_MARK`]).
fn lost_names(lost: &StickLost, number: i64, control: &str, names: &Names) -> Vec<String> {
    let on = |input: &str| stick_map::control_of(input).as_deref() == Some(control);
    let mut out: Vec<String> = lost
        .lines
        .iter()
        .filter(|(at, input, _)| *at == number && on(input))
        .map(|(.., action)| action_name(names, action))
        .collect();
    out.extend(
        lost.unknown
            .iter()
            .filter(|(at, input, _)| *at == number && on(input))
            .map(|(.., action)| format!("{UNKNOWN_MARK}{}", action_name(names, action))),
    );
    out
}

/// What a patch took from the control `control` of the grip of `board`, also where it stood as a point of view.
fn control_lost(lost: &StickLost, board: &Board, control: &str, names: &Names) -> Vec<String> {
    let Some(control) = sent_by(control, &board.learned) else { return Vec::new() };
    let mut out = lost_names(lost, board.stick.number, control, names);
    if let Some(hat) = board.grip.and_then(|grip| grip.pov_input(control)) {
        out.extend(lost_names(lost, board.stick.number, hat, names));
    }
    out
}

/// Whether the player presses the control `input` of the stick of `board` now: a hat that is a point of view
/// lights as its direction, else as its button.
fn is_lit(state: &StickMapState, board: &Board, input: &str, now: f64) -> bool {
    let id = &board.stick.id;
    let Some(input) = sent_by(input, &board.learned) else { return false };
    state.live.is_lit(id, input, now)
        || board.grip.and_then(|grip| grip.pov_input(input)).is_some_and(|hat| state.live.is_lit(id, hat, now))
}

/// What a row says: the action on it (with the modifier keys in front), "name (+n more)" for several, "free" for
/// none, and the action a patch took where nothing lies now.
fn row_words(on: &[Bound], actions: &[String], lost: &[String], unknown: bool) -> (String, bool) {
    let modifier = on.first().map(|b| modifier_words(&b.input)).filter(|words| !words.is_empty());
    let with_modifier = |name: &str| match &modifier {
        Some(words) => format!("{words} + {name}"),
        None => name.to_string(),
    };
    match actions {
        [] if !lost.is_empty() => {
            let (name, unknown) = lost_split(&lost[0]);
            let key = if unknown { "s_jk_unbekannt_zeile" } else { "s_jk_fehlt_zeile" };
            (tf(key, &[("0", Arg::from(name))]), false)
        }
        [] if unknown => (t("s_jk_unbekannt_kurz"), false),
        [] => (t("s_jk_frei_kurz"), false),
        [one] => (with_modifier(one), true),
        [first, rest @ ..] => (
            tf("s_jk_mehr", &[("0", Arg::from(with_modifier(first).as_str())), ("1", Arg::from(rest.len() as i64))]),
            true,
        ),
    }
}

/// One row of a box: the number of the control, the sign of its motion and what lies on it, tinted in the colour of
/// the part of the game of its first binding. A click shows it in the detail.
#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    board: &Board,
    group: &Group,
    control: &'static Control,
    rect: Rect,
    on: &[Bound],
    names: &Names,
    look: &Look,
    scale: f32,
) {
    let Some(layout) = board.grip.map(Grip::layout) else { return };
    state.drawn.push((control.input, rect));
    let response = ui
        .interact(rect, row_id(board.stick.number, control.input), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let chosen = state.chosen == Some((board.stick.number, control.input));
    let title = control_name(group, control, &board.learned);
    let open = is_open(control, &board.learned);
    let asked = board.teaching
        && state
            .teaching
            .as_ref()
            .and_then(|teaching| teaching.session.wanted())
            .is_some_and(|c| c.input == control.input);
    let actions: Vec<String> = on.iter().map(|b| action_name(names, &b.action)).collect();
    let mut spoken = if asked {
        format!("{title}: {}", t("s_jk_al_jetzt"))
    } else if open {
        format!("{title}: {}", t("s_jk_al_offen"))
    } else if actions.is_empty() {
        let key = if board.unknown { "s_jk_unbekannt" } else { "s_jk_frei" };
        tf(key, &[("0", Arg::from(title.as_str()))])
    } else {
        tf("s_jk_belegt", &[("0", Arg::from(title.as_str())), ("1", Arg::from(actions.join(", ").as_str()))])
    };
    for action in &look.lost {
        spoken.push_str(". ");
        spoken.push_str(&lost_words(action));
    }
    if look.double {
        spoken.push_str(". ");
        spoken.push_str(&t("s_jk_doppelt_zeile"));
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, &spoken));
    let hovered = response.hovered();
    let orange = color(versekit_core::theme::WARNING_ORANGE);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if chosen {
            scheme.selected
        } else if hovered {
            scheme.hover
        } else {
            scheme.field
        };
        painter.rect_filled(rect, 0.0, color(fill));
        let tint = on.first().map(|b| color(area_color(b.area, scheme)));
        if let Some(tint) = tint {
            painter.rect_filled(rect, 0.0, tint.gamma_multiply(0.16));
            let bar = if layout.left_hand {
                Rect::from_min_max(rect.left_top(), pos2(rect.left() + BAR, rect.bottom()))
            } else {
                Rect::from_min_max(pos2(rect.right() - BAR, rect.top()), rect.right_bottom())
            };
            painter.rect_filled(bar, 0.0, tint);
        }
        if look.lit {
            painter.rect_filled(rect, 0.0, color(scheme.accent).gamma_multiply(0.3));
        }
        painter.line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0, color(scheme.line)));
        if chosen || hovered || look.lit || asked {
            let ring = egui::Stroke::new(if chosen || look.lit || asked { 2.0 } else { 1.0 }, color(scheme.accent));
            painter.rect_stroke(rect.shrink(1.5), 0.0, ring, egui::StrokeKind::Inside);
        }
        if !look.lost.is_empty() {
            painter.rect_stroke(rect.shrink(0.5), 0.0, egui::Stroke::new(2.0, orange), egui::StrokeKind::Inside);
        }
        if look.double {
            let corner = if layout.left_hand { rect.right_top() } else { rect.left_top() };
            let sign = if layout.left_hand { -1.0 } else { 1.0 };
            let size = (rect.height() * 0.38).clamp(5.0, 9.0);
            painter.add(egui::Shape::convex_polygon(
                vec![corner, corner + vec2(sign * size, 0.0), corner + vec2(0.0, size)],
                color(scheme.red),
                egui::Stroke::NONE,
            ));
        }
        let number_width = NUMBER * scale;
        let icon_width = (stick_map::LEAD - NUMBER) * scale;
        let (number_rect, icon_rect, text_rect) = if layout.left_hand {
            let number = Rect::from_min_max(pos2(rect.right() - number_width, rect.top()), rect.right_bottom());
            let icon =
                Rect::from_min_max(pos2(number.left() - icon_width, rect.top()), pos2(number.left(), rect.bottom()));
            (
                number,
                icon,
                Rect::from_min_max(pos2(rect.left() + BAR + 3.0, rect.top()), pos2(icon.left() - 2.0, rect.bottom())),
            )
        } else {
            let number = Rect::from_min_max(rect.left_top(), pos2(rect.left() + number_width, rect.bottom()));
            let icon =
                Rect::from_min_max(pos2(number.right(), rect.top()), pos2(number.right() + icon_width, rect.bottom()));
            (
                number,
                icon,
                Rect::from_min_max(pos2(icon.right() + 2.0, rect.top()), pos2(rect.right() - BAR - 3.0, rect.bottom())),
            )
        };
        let small = egui::TextStyle::Small.resolve(ui.style());
        let label = label_of(control, &board.learned);
        let mut number = painter.layout_no_wrap(label.clone(), crate::fonts::bold(small.size), color(scheme.fg));
        // A word that is wider than the cell (`Slider`) is set smaller, with room to the edges like a figure.
        let room = number_rect.width() - 8.0;
        if number.size().x > room && room > 0.0 {
            let size = (small.size * room / number.size().x).max(7.0);
            number = painter.layout_no_wrap(label, crate::fonts::bold(size), color(scheme.fg));
        }
        painter.galley(number_rect.center() - number.size() / 2.0, number, color(scheme.fg));
        let side = (icon_rect.height() - 6.0).clamp(10.0, 16.0);
        if let Some(icon) = crate::icons::image(control.motion.icon(layout.left_hand), scheme.sub, side) {
            icon.paint_at(ui, Rect::from_center_size(icon_rect.center(), vec2(side, side)));
        }
        let (text, strong) = if asked {
            (t("s_jk_al_jetzt"), true)
        } else if open {
            (t("s_jk_al_offen"), false)
        } else {
            row_words(on, &actions, &look.lost, board.unknown)
        };
        let tone = if !look.lost.is_empty() && !strong {
            orange
        } else if strong {
            color(scheme.fg)
        } else {
            color(scheme.sub)
        };
        let mut job = LayoutJob::simple_singleline(text, small, tone);
        job.wrap = TextWrapping::truncate_at_width(text_rect.width().max(10.0));
        let galley = ui.painter().layout_job(job);
        let y = text_rect.center().y - galley.size().y / 2.0;
        ui.painter().galley(pos2(text_rect.left(), y), galley, tone);
        if look.dim {
            ui.painter().rect_filled(rect, 0.0, color(scheme.surface).gamma_multiply(0.62));
        }
    }
    if response.clicked() && !board.teaching {
        state.chosen = Some((board.stick.number, control.input));
        state.chosen_extra = None;
        state.reveal = true;
    }
    widgets::focus_ring(ui, &response, scheme, control_radius(scheme));
    let mut hover = vec![title];
    for (bound, name) in on.iter().zip(&actions) {
        let modifier = modifier_words(&bound.input);
        let tail = if modifier.is_empty() {
            String::new()
        } else {
            format!(" · {}", tf("s_jk_zusatz", &[("0", Arg::from(modifier.as_str()))]))
        };
        hover.push(format!("{name} · {}{tail}", t(bound.area.text_key())));
    }
    for action in &look.lost {
        hover.push(lost_words(action));
    }
    if look.double {
        hover.push(t("s_jk_doppelt_zeile"));
    }
    response.on_hover_text(hover.join("\n"));
}

/// The further inputs under the maps: for each stick that has some, one list with a row for each, so that nothing
/// that lies on a stick is missing from the page.
fn extras_block(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    boards: &[Board],
    names: &Names,
    lost: &StickLost,
    now: f64,
) {
    for board in boards {
        let shown: Vec<&String> = board
            .extras
            .iter()
            .filter(|input| !state.doubles_only || board.bound.get(*input).is_some_and(|on| on.len() > 1))
            .filter(|input| board.extra_hits.as_ref().is_none_or(|hits| hits.contains(*input)))
            .collect();
        if shown.is_empty() {
            continue;
        }
        ui.add_space(GAP);
        // On a stick without a picture the list is all there is: it carries the name of the stick.
        let title = match board.grip {
            None => tf("s_jk_alles_drauf", &[("0", Arg::from(stick_title(&board.stick).as_str()))]),
            Some(_) if boards.len() > 1 => format!("{} · {}", t("s_jk_weitere"), stick_title(&board.stick)),
            Some(_) => t("s_jk_weitere"),
        };
        widgets::card_title(ui, scheme, &title).on_hover_text(t("s_jk_weitere_h"));
        let width = ui.available_width().min(EXTRA_WIDTH);
        for input in shown {
            extra_row(ui, scheme, state, board, input, names, lost, width, now);
        }
    }
}

/// The width of the rows of the further inputs, in points.
const EXTRA_WIDTH: f32 = 720.0;
/// The height of such a row, in points.
const EXTRA_ROW: f32 = 26.0;

/// One further input: its sign, its name and what lies on it, tinted like the boxes of the grip. A click shows it
/// in the detail.
#[allow(clippy::too_many_arguments)]
fn extra_row(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    board: &Board,
    input: &str,
    names: &Names,
    lost: &StickLost,
    width: f32,
    now: f64,
) {
    let on = board.bound.get(input).map_or(&[][..], Vec::as_slice);
    let actions: Vec<String> = on.iter().map(|b| action_name(names, &b.action)).collect();
    let missing = lost_names(lost, board.stick.number, input, names);
    let (words, strong) = row_words(on, &actions, &missing, false);
    let readable = controls::input_readable(input, Some(Kind::Joystick));
    let (rect, response) = ui.allocate_exact_size(vec2(width, EXTRA_ROW), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let chosen = state.chosen_extra.as_ref().is_some_and(|(n, i)| *n == board.stick.number && i == input);
    let lit = state.live.is_lit(&board.stick.id, input, now);
    let spoken =
        tf("s_jk_belegt", &[("0", Arg::from(readable.as_str())), ("1", Arg::from(actions.join(", ").as_str()))]);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, &spoken));
    if response.clicked() {
        state.chosen_extra = Some((board.stick.number, input.to_string()));
        state.chosen = None;
        state.reveal = true;
    }
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if chosen {
            scheme.selected
        } else if response.hovered() {
            scheme.hover
        } else {
            scheme.field
        };
        painter.rect_filled(rect, 0.0, color(fill));
        if let Some(first) = on.first() {
            let tint = color(area_color(first.area, scheme));
            painter.rect_filled(rect, 0.0, tint.gamma_multiply(0.16));
            painter.rect_filled(Rect::from_min_max(rect.left_top(), pos2(rect.left() + BAR, rect.bottom())), 0.0, tint);
        }
        if !missing.is_empty() {
            painter.rect_filled(rect, 0.0, color(versekit_core::theme::WARNING_ORANGE).gamma_multiply(0.14));
        }
        if lit {
            painter.rect_filled(rect, 0.0, color(scheme.accent).gamma_multiply(0.3));
        }
        if chosen || lit || response.hovered() {
            let ring = egui::Stroke::new(if chosen || lit { 2.0 } else { 1.0 }, color(scheme.accent));
            painter.rect_stroke(rect.shrink(1.5), 0.0, ring, egui::StrokeKind::Inside);
        }
        let painter = painter.with_clip_rect(rect);
        painter.line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(1.0, color(scheme.line)));
        let small = egui::TextStyle::Small.resolve(ui.style());
        let label = painter.layout_no_wrap(extra_label(input), crate::fonts::bold(small.size), color(scheme.fg));
        painter.galley(pos2(rect.left() + BAR + 8.0, rect.center().y - label.size().y / 2.0), label, color(scheme.fg));
        let name = painter.layout_no_wrap(readable.clone(), small.clone(), color(scheme.sub));
        painter.galley(pos2(rect.left() + 64.0, rect.center().y - name.size().y / 2.0), name, color(scheme.sub));
        let tone = if strong { color(scheme.fg) } else { color(scheme.sub) };
        let said = painter.layout_no_wrap(words, small, tone);
        painter.galley(pos2(rect.left() + 170.0, rect.center().y - said.size().y / 2.0), said, tone);
    }
}

/// What the input chosen does: each action on it with its part of the game, its group, where it comes from, a
/// sentence for newcomers and the way into the editor.
fn detail(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    paths: &Paths,
    boards: &[Board],
    names: &Names,
) -> Option<Act> {
    // The input chosen: on the grip (with its name there) or among the further inputs.
    let on_grip = state.chosen.and_then(|(number, input)| {
        let board = boards.iter().find(|board| board.stick.number == number)?;
        board.grip?.layout().groups.iter().find_map(|group| {
            group
                .controls
                .iter()
                .find(|c| c.input == input)
                .map(|c| (board, control_name(group, c, &board.learned), c.input))
        })
    });
    let further = state.chosen_extra.as_ref().and_then(|(number, input)| {
        let board = boards.iter().find(|board| board.stick.number == *number)?;
        let key = board.extras.iter().find(|known| *known == input)?;
        Some((board, controls::input_readable(key, Some(Kind::Joystick)), key.as_str()))
    });
    let Some((board, title, input)) = on_grip.or(further) else {
        widgets::hint(ui, scheme, &t("s_jk_waehle"));
        return None;
    };
    let head = widgets::card_title(ui, scheme, &title);
    if std::mem::take(&mut state.reveal) {
        head.scroll_to_me(Some(egui::Align::TOP));
    }
    if stick_learn::is_slot(input)
        && let Some(grip) = board.grip
    {
        let open = !board.learned.contains_key(input);
        let word = t(if open { "s_jk_al_eine" } else { "s_jk_al_neu" });
        let reason = (!state.live.available()).then(|| t("s_jk_al_kein_stick"));
        let again =
            widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("graduation-cap").blocked(reason.as_deref());
        if ui.add(again).clicked() && reason.is_none() {
            state.teach(paths, &board.stick, grip, Some(input));
        }
        if open {
            widgets::hint(ui, scheme, &t("s_jk_al_offen_h"));
            return None;
        }
    }
    let on = board.bound.get(input).map_or(&[][..], Vec::as_slice);
    if on.is_empty() {
        widgets::hint(ui, scheme, &tf("s_tk_nichts", &[("0", Arg::from(title.as_str()))]));
        return None;
    }
    let mut act = None;
    for (n, used) in on.iter().enumerate() {
        if n > 0 {
            ui.add_space(GAP / 2.0);
            ui.separator();
        }
        let name = action_name(names, &used.action);
        widgets::reading(ui, RichText::new(&name).strong().color(color(area_color(used.area, scheme))));
        let group =
            names.group(&used.group).map_or_else(|| controls::technical_readable(&used.group), |l| l.name.clone());
        let source = if used.mine { t("s_tk_eigen") } else { t("s_tk_werk") };
        let mut facts = vec![t(used.area.text_key()), group, source];
        if used.input.contains('+') {
            facts.insert(0, controls::input_readable(&used.input, Some(Kind::Joystick)));
        }
        if board.doubles.contains(input) {
            facts.push(t("s_jk_doppelt_zeile"));
        }
        widgets::reading(ui, RichText::new(facts.join(" · ")).small().color(color(scheme.sub)));
        let explanation = key_map::explanation_key(&used.action);
        let said = match versekit_core::language::text_in(versekit_core::language::current(), &explanation) {
            Some(_) => t(&explanation),
            None => names.label(&used.action).map(|label| controls::one_line(&label.hint)).unwrap_or_default(),
        };
        if !said.is_empty() {
            widgets::reading(ui, said.as_str());
        }
        let edit_word = t("s_tk_editor");
        let edit = widgets::Button::new(&edit_word, ButtonKind::Normal, scheme).icon("pencil");
        if ui.add(edit).on_hover_text(t("s_tk_editor_h")).clicked() {
            act = Some(Act::Edit { action: used.action.clone(), name: name.clone() });
        }
    }
    act
}

// ------------------------------------------------------------------------------ the picture to print

/// The colour of a part of the game on white paper: the colour of the screen, a little darker.
fn ink_of(area: Area, scheme: &Scheme) -> [u8; 3] {
    let [r, g, b, _] = color(area_color(area, scheme)).to_array();
    [r, g, b].map(|c| (f32::from(c) * 0.82) as u8)
}

/// The sheet of one board to print: the map, or for a stick without a picture the list of what lies on it.
fn print_sheet(
    state: &StickMapState,
    scheme: &Scheme,
    board: &Board,
    names: &Names,
    lost: &StickLost,
    title: String,
) -> PrintSheet {
    match board.grip {
        Some(grip) => grip_sheet(state, scheme, board, names, lost, grip.layout(), title),
        None => {
            let width = (stick_map::FIELD + stick_map::LEAD) * 2.0;
            let boxes: Vec<PrintBox> =
                extras_box(state, scheme, board, names, lost, (0.0, width), 0.0, false).into_iter().collect();
            let bottom = boxes.iter().map(|one| one.rect.3).fold(0.0, f32::max);
            PrintSheet {
                title,
                picture: image::RgbaImage::new(1, 1),
                picture_rect: (0.0, 0.0, 0.0, 0.0),
                more: Vec::new(),
                extent: (0.0, 0.0, width, bottom),
                boxes,
            }
        }
    }
}

/// The box of the further inputs of `board` under the map (without a line to the grip): `None` where there are
/// none (or the search found none), else the box at `top` between the sides `across`.
#[allow(clippy::too_many_arguments)]
fn extras_box(
    state: &StickMapState,
    scheme: &Scheme,
    board: &Board,
    names: &Names,
    lost: &StickLost,
    across: (f32, f32),
    top: f32,
    left_hand: bool,
) -> Option<PrintBox> {
    let further: Vec<&String> = board
        .extras
        .iter()
        .filter(|input| !state.doubles_only || board.bound.get(*input).is_some_and(|on| on.len() > 1))
        .filter(|input| board.extra_hits.as_ref().is_none_or(|hits| hits.contains(*input)))
        .collect();
    if further.is_empty() {
        return None;
    }
    let rect = (across.0, top, across.1, top + stick_map::ROW * further.len() as f32);
    let rows = further
        .iter()
        .map(|input| {
            let on = board.bound.get(*input).map_or(&[][..], Vec::as_slice);
            let actions: Vec<String> = on.iter().map(|b| action_name(names, &b.action)).collect();
            let missing = lost_names(lost, board.stick.number, input, names);
            let (words, _) = row_words(on, &actions, &missing, false);
            PrintRow {
                label: extra_label(input),
                motion: controls::input_readable(input, Some(Kind::Joystick)),
                action: words,
                tint: on.first().map(|b| ink_of(b.area, scheme)),
                lost: !missing.is_empty(),
            }
        })
        .collect();
    Some(PrintBox {
        rect,
        anchor: (across.0, top),
        end: (across.0, top),
        rows,
        left_hand,
        plain: true,
        marks: Vec::new(),
    })
}

/// The map of one board with a grip as a sheet to print: the rows as the screen shows them, without the name of
/// the device.
fn grip_sheet(
    state: &StickMapState,
    scheme: &Scheme,
    board: &Board,
    names: &Names,
    lost: &StickLost,
    layout: &'static Layout,
    title: String,
) -> PrintSheet {
    let load = |bytes: &[u8]| {
        image::load_from_memory_with_format(bytes, image::ImageFormat::WebP)
            .map(|p| p.to_rgba8())
            .unwrap_or_else(|_| image::RgbaImage::new(1, 1))
    };
    let picture = load(board.grip.map_or(PICTURE_RIGHT, |grip| PICTURES[grip.picture_index()]));
    let more =
        board.grip.into_iter().flat_map(Grip::more_pictures).map(|(n, rect)| (load(PICTURES[n]), rect)).collect();
    let mut boxes = Vec::new();
    for group in layout.groups {
        let rows = shown_rows(state, group, board);
        if rows.is_empty() {
            continue;
        }
        let rect = layout.box_of(group, rows.len());
        let end = stick_map::line_end(group.anchor, rect);
        let shown = rows.clone();
        let rows = rows
            .iter()
            .map(|control| {
                let on = board.bound.get(control.input).map_or(&[][..], Vec::as_slice);
                let actions: Vec<String> = on.iter().map(|b| action_name(names, &b.action)).collect();
                let missing = control_lost(lost, board, control.input, names);
                let (words, filled) = if is_open(control, &board.learned) {
                    (String::new(), false)
                } else {
                    row_words(on, &actions, &missing, board.unknown)
                };
                let motion = if control.motion == stick_map::Motion::Press {
                    String::new()
                } else {
                    t(control.motion.text_key())
                };
                PrintRow {
                    label: label_of(control, &board.learned),
                    motion,
                    action: if filled || !missing.is_empty() { words } else { String::new() },
                    tint: on.first().map(|b| ink_of(b.area, scheme)),
                    lost: !missing.is_empty(),
                }
            })
            .collect();
        let marks = group
            .marks
            .iter()
            .filter_map(|mark| {
                shown
                    .iter()
                    .find(|control| control.input == mark.input)
                    .map(|control| (mark.at, label_of(control, &board.learned)))
            })
            .collect();
        boxes.push(PrintBox {
            rect,
            anchor: group.anchor,
            end,
            rows,
            left_hand: layout.left_hand,
            plain: false,
            marks,
        });
    }
    let mut extent = layout.extent();
    // The further inputs: one box without a line under the map.
    let width = (stick_map::FIELD + stick_map::LEAD) * 2.0;
    let across = (extent.0, extent.0 + width);
    if let Some(one) = extras_box(state, scheme, board, names, lost, across, extent.3 + 12.0, layout.left_hand) {
        extent.2 = extent.2.max(across.1);
        extent.3 = one.rect.3;
        boxes.push(one);
    }
    PrintSheet { title, picture, picture_rect: layout.picture, more, extent, boxes }
}

/// The title of the sheet of a board: the name of its grip, or the stick where it has no picture.
fn sheet_title(board: &Board) -> String {
    match board.grip {
        Some(grip) => t(grip.name_key()),
        None => stick_title(&board.stick),
    }
}

/// The sheets of the maps shown, and the picture of them written to `path` in a thread of its own.
fn save_picture(
    state: &mut StickMapState,
    scheme: &Scheme,
    boards: &[Board],
    names: &Names,
    lost: &StickLost,
    path: String,
) {
    let sheets: Vec<PrintSheet> =
        boards.iter().map(|board| print_sheet(state, scheme, board, names, lost, sheet_title(board))).collect();
    let heading = t("s_jk_druck_titel");
    let foot = t("s_jk_druck_fuss");
    let (sender, receiver) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("stick-map-print".into()).spawn_with_language(move || {
        let picture = crate::stick_map_print::render(&sheets, &heading, &foot);
        let name =
            std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let done = picture.save(&path).map(|()| name).map_err(|error| error.to_string());
        let _ = sender.send(done);
    });
    if spawned.is_ok() {
        state.job = Some(receiver);
    } else {
        state.said = Some((true, t("s_jk_gespeichert_fehler")));
    }
}

/// Takes the answer of the dialog and of the thread that writes the picture. Called with the maps shown.
fn finish_saving(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut StickMapState,
    boards: &[Board],
    names: &Names,
    lost: &StickLost,
) {
    if let Some(pending) = &state.saving
        && let Some(answer) = pending.take()
    {
        state.saving = None;
        if let Some(path) = answer {
            save_picture(state, scheme, boards, names, lost, path);
        }
    }
    if let Some(job) = &state.job {
        match job.try_recv() {
            Ok(Ok(name)) => {
                state.said = Some((false, tf("s_jk_gespeichert", &[("0", Arg::from(name.as_str()))])));
                state.job = None;
                ui.ctx().request_repaint();
            }
            Ok(Err(error)) => {
                versekit_core::errors::record("stick_map_page.save", &error);
                state.said = Some((true, t("s_jk_gespeichert_fehler")));
                state.job = None;
                ui.ctx().request_repaint();
            }
            Err(mpsc::TryRecvError::Empty) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(150)),
            Err(mpsc::TryRecvError::Disconnected) => state.job = None,
        }
    } else if state.saving.is_some() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::joysticks_list::Freshness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};
    use versekit_core::controls::{Label, Profile};
    use versekit_core::language::Choice;
    use versekit_core::ordered::OrderedMap;

    /// The names of a small game: fire on button 1 and quantum on button 9 of the stick of the factory setting,
    /// mining fire on button 8; a German name for each.
    fn names() -> Names {
        let mut profile = Profile::default();
        let mut labels = OrderedMap::new();
        let actions = [
            ("v_weapon_fire_test", "spaceship_weapons", "button1", "Feuern"),
            ("v_toggle_quantum_mode", "spaceship_quantum", "button9", "Quantenantrieb"),
            ("v_toggle_mining_mode", "spaceship_mining", "button8", "Bergbaumodus"),
        ];
        for (action, map, input, name) in actions {
            profile.labels.set(action, (format!("@ui_{action}"), String::new()));
            profile.groups.set(action, map.to_string());
            profile.homes.insert(action.to_string(), vec![map.to_string()]);
            profile.defaults.set(action, vec![("joystick".to_string(), input.to_string())]);
            labels.set(action, Label { name: name.to_string(), hint: String::new(), real: true });
        }
        Names::fixed(profile, labels, OrderedMap::new())
    }

    struct Bench {
        harness: egui_kittest::Harness<'static, (StickMapState, Option<Act>)>,
        _dir: tempfile_dir::Dir,
    }

    /// A folder of its own for the settings of a test, removed at the end.
    mod tempfile_dir {
        pub struct Dir(pub std::path::PathBuf);
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    impl Bench {
        fn new(width: f32, stored: Vec<Assigned>) -> Bench {
            Bench::with(width, stored, Vec::new(), StickLost::default())
        }

        /// A bench with own bindings and the bindings a patch took away.
        fn with(width: f32, stored: Vec<Assigned>, own: Vec<(String, Vec<Binding>)>, lost: StickLost) -> Bench {
            Bench::with_names(width, stored, own, lost, names())
        }

        /// A bench whose game gave no names and no factory setting (its archive could not be read).
        fn without_factory(width: f32) -> Bench {
            let names = Names::fixed(Profile::default(), OrderedMap::new(), OrderedMap::new());
            Bench::with_names(width, Vec::new(), Vec::new(), StickLost::default(), names)
        }

        fn with_names(
            width: f32,
            stored: Vec<Assigned>,
            own: Vec<(String, Vec<Binding>)>,
            lost: StickLost,
            names: Names,
        ) -> Bench {
            static BENCHES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = BENCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let dir =
                std::env::temp_dir().join(format!("versekit-joystickkarte-{}-{n}", versekit_core::testdir::run_tag()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("folder");
            let home = dir.to_string_lossy().to_string();
            let vars = [("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str()), ("APPDATA", home.as_str())];
            let host = versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &home);
            let paths = Paths::new(host);
            let harness = egui_kittest::Harness::builder()
                .with_size(vec2(width, 1400.0))
                .with_context_setup(crate::install)
                .build_ui_state(
                    move |ui, (state, act): &mut (StickMapState, Option<Act>)| {
                        let scheme = versekit_core::theme::by_id("original").expect("scheme exists");
                        let data = Data { names: Some(&names), id: 1, own: &own, stored: &stored, lost: &lost };
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            if let Some(asked) = show(ui, scheme, state, &paths, &data) {
                                *act = Some(asked);
                            }
                        });
                    },
                    (StickMapState::default(), None),
                );
            Bench { harness, _dir: tempfile_dir::Dir(dir) }
        }

        /// The name the screen reader gives the row of `input` now.
        fn spoken_of(&self, input: &str) -> String {
            let start = title_of(input);
            self.harness
                .query_all_by_role(egui::accesskit::Role::Button)
                .find_map(|node| node.accesskit_node().label().filter(|l| l.starts_with(&format!("{start}:"))))
                .unwrap_or_else(|| panic!("no row {input}"))
        }

        /// Clicks the control named `text` (not a text of the same words, as a name in the legend).
        fn click(&mut self, text: &str) {
            let node = self
                .harness
                .query_all_by_label(text)
                .find(|node| node.accesskit_node().role() != egui::accesskit::Role::Label)
                .unwrap_or_else(|| panic!("no control {text}"));
            node.click();
            self.harness.run();
        }

        fn shows(&self, text: &str) -> bool {
            self.harness.query_all_by_label_contains(text).next().is_some()
        }

        fn rows(&self) -> usize {
            self.harness.state().0.drawn().len()
        }
    }

    /// The name of the control of `input` on the right grip.
    fn title_of(input: &str) -> String {
        let layout = Grip::AlphaPrimeRight.layout();
        layout
            .groups
            .iter()
            .find_map(|g| g.controls.iter().find(|c| c.input == input).map(|c| control_name(g, c, &Learned::new())))
            .expect("a control")
    }

    fn virpil(number: i64, name: &str, id: &str) -> Assigned {
        Assigned { number, name: name.into(), id: id.into() }
    }

    /// Each further device on its own with made-up bindings on every input, in a large and a small window, dark and
    /// light: every picture shows the map, and the pictures are kept where `VERSEKIT_PICTURES` names a folder.
    #[test]
    fn the_maps_of_the_further_devices_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        let _language = crate::language_lock();
        let thrustmaster = "0402044F-0000-0000-0000-504944564944";
        let vkb = "0200231D-0000-0000-0000-504944564944";
        let devices: [(&str, &str, &str, Grip, bool); 9] = [
            ("sol-r2-links", "Sol-R [L] Flightstick", "042A044F-0000-0000-0000-504944564944", Grip::SolRLeft, false),
            ("sol-r2-rechts", "Sol-R [R] Flightstick", "0422044F-0000-0000-0000-504944564944", Grip::SolRRight, false),
            ("t16000m-links", "T.16000M", thrustmaster, Grip::T16000mLeft, true),
            ("t16000m-rechts", "T.16000M", thrustmaster, Grip::T16000mRight, true),
            ("twcs", "TWCS Throttle", "B687044F-0000-0000-0000-504944564944", Grip::Twcs, false),
            (
                "warthog-stick",
                "Joystick - HOTAS Warthog",
                "0402044F-0000-0000-0000-504944564944",
                Grip::WarthogStick,
                false,
            ),
            (
                "warthog-schub",
                "Throttle - HOTAS Warthog",
                "0404044F-0000-0000-0000-504944564944",
                Grip::WarthogThrottle,
                false,
            ),
            ("gladiator", "VKBsim Gladiator NXT EVO R", vkb, Grip::GladiatorRight, false),
            ("gladiator-links", "VKBsim Gladiator NXT EVO L", vkb, Grip::GladiatorLeft, false),
        ];
        let names = names();
        let lost = StickLost::default();
        versekit_core::language::set_thread_language(Choice::De);
        for (device, name, id, grip, named) in devices {
            // Each device has settings of its own: a grip named for one must not reach the next.
            let dir =
                std::env::temp_dir().join(format!("versekit-stick-{device}-{}", versekit_core::testdir::run_tag()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("folder");
            let _clean = tempfile_dir::Dir(dir.clone());
            let home = dir.to_string_lossy().to_string();
            let vars = [("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str()), ("APPDATA", home.as_str())];
            let paths =
                Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &home));
            if named {
                let mut state = StickMapState::default();
                state.set_grip(&paths, &Stick { number: 1, name: name.into(), id: id.into() }, Some(grip));
            }
            let bound: Vec<Binding> = grip
                .layout()
                .inputs()
                .enumerate()
                .map(|(n, control)| Binding {
                    input: control.input.into(),
                    action: if n % 2 == 0 { FIRE } else { QUANTUM }.into(),
                    section: "spaceship_weapons".into(),
                    kind: Kind::Joystick,
                })
                .collect();
            let own = vec![("js1".to_string(), bound)];
            let stored = vec![virpil(1, name, id)];
            for scheme in dark_and_light() {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                for (size_name, size) in [("gross", vec2(1700.0, 1350.0)), ("klein", vec2(820.0, 2000.0))] {
                    let mut state = StickMapState::default();
                    let image = frame(&ctx, scheme, size, 1.0, |ui| {
                        let data = Data { names: Some(&names), id: 1, own: &own, stored: &stored, lost: &lost };
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            show(ui, scheme, &mut state, &paths, &data);
                        });
                    });
                    let ground = *image.get_pixel(0, 0);
                    let differ = image.pixels().filter(|p| p.0[..3] != ground.0[..3]).count();
                    assert!(differ > 50_000, "{device} {} {size_name}: the map is drawn ({differ} pixels)", scheme.id);
                    if let Some(path) = keep(&image, &format!("{device}-de-{}-{size_name}.png", scheme.id)) {
                        eprintln!("picture: {}", path.display());
                    }
                }
            }
        }
    }

    #[test]
    fn a_row_says_what_lies_on_it_and_a_click_leads_to_the_editor() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1200.0, Vec::new());
        bench.harness.run();
        assert!(bench.shows(&t("s_jk_waehle")), "before a click the detail asks for one");
        assert!(bench.spoken_of("button1").contains("Feuern"));
        assert!(bench.spoken_of("button9").contains("Quantenantrieb"));
        assert_eq!(bench.spoken_of("button13"), tf("s_jk_frei", &[("0", Arg::from(title_of("button13").as_str()))]));
        let spoken = bench.spoken_of("button1");
        bench.harness.get_by_label(&spoken).click();
        bench.harness.run();
        assert!(bench.shows(&t("s_jk_b_kampf")), "the part of the game");
        assert!(bench.shows(&t("s_tk_werk")), "the factory setting");
        bench.click(&t("s_tk_editor"));
        assert_eq!(
            bench.harness.state().1,
            Some(Act::Edit { action: "v_weapon_fire_test".into(), name: "Feuern".into() })
        );
    }

    /// Without the factory setting an input with no own binding is not known to be free: a note stands above the
    /// map and the boxes say "?" instead of "free"; with only the own bindings asked for, nothing is missing.
    #[test]
    fn a_missing_factory_setting_shows_a_note_and_no_free_inputs() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::without_factory(1200.0);
        bench.harness.run();
        assert!(bench.shows(&t("s_jk_standard_fehlt")), "the note above the map");
        let spoken = bench.spoken_of("button13");
        assert_eq!(spoken, tf("s_jk_unbekannt", &[("0", Arg::from(title_of("button13").as_str()))]));
        assert!(!spoken.contains(&t("s_jk_frei_kurz")) && !bench.shows(&tf("s_jk_frei", &[("0", Arg::from(""))])));
        bench.click(&t("s_jk_nur_eigene"));
        assert!(!bench.shows(&t("s_jk_standard_fehlt")), "own only: the factory setting is not asked for");
        let mut known = Bench::new(1200.0, Vec::new());
        known.harness.run();
        assert!(!known.shows(&t("s_jk_standard_fehlt")), "with the factory setting there is no note");
    }

    /// While the game runs the map stands there at once, never with "free" and never behind a bar: with nothing
    /// kept the names wait and say so ("?"), with a file of the last reading they come from it and say that.
    #[test]
    fn while_the_game_runs_the_map_stands_with_a_note_and_never_says_free() {
        let _language = crate::language_lock();
        language_de();
        let waiting = |how: Freshness| {
            let names = Names::fixed(Profile::default(), OrderedMap::new(), OrderedMap::new()).with_freshness(how);
            Bench::with_names(1200.0, Vec::new(), Vec::new(), StickLost::default(), names)
        };
        let mut none = waiting(Freshness::Waiting);
        none.harness.run();
        assert!(none.shows(&t("s_jk_standard_spaeter")), "names and factory setting come once the game is closed");
        assert!(!none.shows(&t("s_tk_laedt")), "no endless bar");
        assert!(none.rows() > 0, "the map stands");
        assert_eq!(
            none.spoken_of("button13"),
            tf("s_jk_unbekannt", &[("0", Arg::from(title_of("button13").as_str()))])
        );
        let mut old = Bench::with_names(
            1200.0,
            Vec::new(),
            Vec::new(),
            StickLost::default(),
            Names::fixed(Profile::default(), OrderedMap::new(), OrderedMap::new()).with_freshness(Freshness::Old),
        );
        old.harness.run();
        assert!(old.shows(&t("s_jk_standard_alt")), "the last reading serves and says so");
        assert!(!old.shows(&t("s_jk_standard_spaeter")));
        let mut current = Bench::new(1200.0, Vec::new());
        current.harness.run();
        assert!(!current.shows(&t("s_jk_standard_spaeter")) && !current.shows(&t("s_jk_standard_alt")));
    }

    /// A kept factory setting of another version of the game neither calls a free key free nor an own line unknown
    /// to the game: it names no version it could say that for.
    #[test]
    fn a_kept_profile_of_an_older_version_claims_neither_free_nor_unknown() {
        let _language = crate::language_lock();
        language_de();
        let own = || own_of(&[("button5", QUANTUM, "spaceship_general")]);
        let spoken = |how: Freshness| {
            let mut bench =
                Bench::with_names(1200.0, Vec::new(), own(), StickLost::default(), names().with_freshness(how));
            bench.harness.run();
            (
                bench.spoken_of("button13"),
                bench.shows(&tf("s_jk_unbekannte", &[("0", Arg::from(1usize)), ("1", Arg::from(1usize))])),
            )
        };
        let (old_row, old_banner) = spoken(Freshness::Old);
        assert_eq!(old_row, tf("s_jk_unbekannt", &[("0", Arg::from(title_of("button13").as_str()))]), "not free");
        assert!(!old_banner, "no line is called unknown by a profile of another version");
        let (now_row, now_banner) = spoken(Freshness::Current);
        assert_eq!(now_row, tf("s_jk_frei", &[("0", Arg::from(title_of("button13").as_str()))]), "free now");
        assert!(now_banner, "the current profile does");
    }

    #[test]
    fn the_filters_change_what_shows() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1200.0, Vec::new());
        bench.harness.run();
        let all = bench.rows();
        assert_eq!(all, 36, "every input of the grip has its row");
        bench.click(&t("s_tk_bergbau"));
        assert!(bench.spoken_of("button8").contains("Bergbaumodus"));
        assert!(!bench.spoken_of("button1").contains("Feuern"), "fire is no part of mining");
        bench.click(&t("s_jk_unbelegte"));
        assert_eq!(bench.rows(), 1, "only the mining mode is left");
        bench.click(&t("s_jk_alle"));
        assert_eq!(bench.rows(), 3);
        bench.click(&t("s_jk_nur_eigene"));
        assert_eq!(bench.rows(), 0, "nothing of the factory setting with own bindings only");
    }

    /// The two sticks of a pair of Virpil grips, as a player who has them has them.
    fn a_pair_of_virpil_sticks() -> Vec<Assigned> {
        vec![
            virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
            virpil(2, "LEFT VPC Stick WarBRD-D", "03F33344-0000-0000-0000-504944564944"),
        ]
    }

    /// A hint of the tab stands on one line or on lines of its own, never cut in the middle of its sentence below a
    /// row of buttons: its box is one line high wherever the sentence fits a line at all.
    #[test]
    fn the_hints_beside_the_buttons_keep_their_sentence_whole() {
        let _language = crate::language_lock();
        for choice in [Choice::De, Choice::En] {
            versekit_core::language::set_thread_language(choice);
            let guessed = tf("s_jk_griff_vermutet", &[("0", Arg::from(t("s_jk_g_rechts").as_str()))]);
            let model = t("s_jk_g_modell");
            // The heights of the hints: a sentence cut at the end of a line spans two rows, the row of the buttons
            // (a button is 32 high) and a line of text more.
            let heights_of = |width: f32| -> Vec<Vec<f32>> {
                let mut bench = Bench::new(width, a_pair_of_virpil_sticks());
                bench.harness.run();
                [&guessed, &model]
                    .into_iter()
                    .map(|text| {
                        bench
                            .harness
                            .query_all_by_label_contains(text)
                            .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Label)
                            .map(|node| node.rect().height())
                            .collect()
                    })
                    .collect()
            };
            assert!(heights_of(2400.0).iter().all(|hint| !hint.is_empty()), "{choice:?}: the hints are there");
            // Every few points of width: somewhere the rest of a line is only part of a sentence.
            for width in (760..=1500).step_by(37).map(|w| w as f32).chain([1412.0]) {
                for hint in heights_of(width) {
                    for height in hint {
                        assert!(height < 40.0, "{choice:?} {width}: a hint is cut, it is {height} high");
                    }
                }
            }
        }
    }

    /// Two grips stand side by side on a page of the width a window of 1412 leaves beside the open menu, each map at
    /// a scale where its rows keep their text.
    #[test]
    fn both_grips_stand_side_by_side_where_the_window_is_1412_wide() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1100.0, a_pair_of_virpil_sticks());
        bench.harness.run();
        let rows: Vec<Rect> = bench
            .harness
            .state()
            .0
            .drawn()
            .iter()
            .filter(|(input, _)| *input == "button1")
            .map(|(_, rect)| *rect)
            .collect();
        assert_eq!(rows.len(), 2, "one row of button 1 on each stick");
        assert!((rows[0].min.y - rows[1].min.y).abs() < 1.0, "on one level: {rows:?}");
        assert!((rows[0].min.x - rows[1].min.x).abs() > 300.0, "side by side: {rows:?}");
        let all: Vec<Rect> = bench.harness.state().0.drawn().iter().map(|(_, rect)| *rect).collect();
        assert!(all.iter().all(|rect| rect.max.x <= 1100.0 && rect.min.x >= 0.0), "no row leaves the page");
        assert!(all.iter().all(|rect| rect.height() >= stick_map::ROW * LEAST_SCALE - 0.5), "the rows keep their text");
    }

    #[test]
    fn the_stick_of_virpil_is_found_and_its_grip_guessed_then_kept() {
        let _language = crate::language_lock();
        language_de();
        let stored = vec![
            virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
            virpil(2, "LEFT VPC Stick WarBRD-D", "03F33344-0000-0000-0000-504944564944"),
            virpil(3, "Thrustmaster", "B10A044F-0000-0000-0000-504944564944"),
            virpil(4, "VPC Rudder Pedals", "01F83344-0000-0000-0000-504944564944"),
        ];
        let (found, any) = sticks(&stored);
        assert!(any);
        assert_eq!(found.iter().map(|s| s.number).collect::<Vec<_>>(), [1, 2, 3, 4], "every device, pedals too");
        assert_eq!(hands(&found).map(|pair| pair.map(|s| s.number)), Some([1, 2]), "both: the first two sticks");
        let mut bench = Bench::new(1200.0, stored);
        bench.harness.run();
        let guessed = tf("s_jk_griff_vermutet", &[("0", Arg::from(t("s_jk_g_rechts").as_str()))]);
        assert!(bench.shows(&guessed), "the right base suggests the right grip");
        bench.click("js2 · LEFT VPC Stick WarBRD-D");
        let guessed = tf("s_jk_griff_vermutet", &[("0", Arg::from(t("s_jk_g_links").as_str()))]);
        assert!(bench.shows(&guessed));
        let left =
            bench.harness.state().0.drawn().iter().find(|(i, _)| *i == "button12").map(|(_, r)| *r).expect("row");
        bench.click(&t("s_jk_g_rechts"));
        bench.harness.run();
        let named = tf("s_jk_griff_vermutet", &[("0", Arg::from(t("s_jk_g_rechts").as_str()))]);
        assert!(!bench.shows(&guessed) && !bench.shows(&named), "the grip named is no guess any more");
        bench.harness.state_mut().0.grips = None;
        bench.harness.run();
        assert!(!bench.shows(&named) && !bench.shows(&guessed), "the grip named is read back from the settings");
        let right =
            bench.harness.state().0.drawn().iter().find(|(i, _)| *i == "button12").map(|(_, r)| *r).expect("row");
        assert!(left.center().x < right.center().x - 100.0, "the hat sits on the other side: {left:?} {right:?}");
    }

    #[test]
    fn without_any_device_the_first_stick_stands_as_a_sample_map() {
        let _language = crate::language_lock();
        language_de();
        let (found, any) = sticks(&[]);
        assert!(!any);
        assert_eq!(found[0].number, 1);
        let mut bench = Bench::new(1200.0, Vec::new());
        bench.harness.run();
        assert_eq!(bench.rows(), 36, "the map of the grip stands");
        assert!(!bench.shows(&t("s_jk_ohne_bild")));
    }

    const STICK_OF_ANOTHER_MAKER: &str = "js3 · Thrustmaster Hotas One";

    /// A stick of Virpil with a grip and a stick of another maker next to it, the second with bindings that no
    /// grip of the map knows the places of.
    fn stick_of_another_maker() -> Bench {
        let stored = vec![
            virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
            virpil(3, "Thrustmaster Hotas One", "B10A044F-0000-0000-0000-504944564944"),
        ];
        let lines: Vec<Binding> =
            [("button1", FIRE), ("button2", QUANTUM), ("hat1_up", FIRE), ("x", FIRE), ("slider2", QUANTUM)]
                .iter()
                .map(|(input, action)| Binding {
                    input: (*input).into(),
                    action: (*action).into(),
                    section: "spaceship_weapons".into(),
                    kind: Kind::Joystick,
                })
                .collect();
        Bench::with(1200.0, stored, vec![("js3".to_string(), lines)], StickLost::default())
    }

    /// A stick the map has no grip for shows no picture of a grip with numbers that do not fit it, but a list of
    /// everything that lies on it, under a sentence that says so; the stick of Virpil next to it keeps its map.
    #[test]
    fn a_stick_without_a_picture_shows_a_list_of_everything_on_it_and_never_a_grip() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = stick_of_another_maker();
        bench.harness.run();
        // Both: the map of the stick of Virpil and the list of the other one.
        assert_eq!(bench.rows(), 36, "the stick of Virpil keeps its map");
        assert!(bench.shows(&t("s_jk_ohne_bild")), "the other one is listed");
        bench.click("js1 · RIGHT VPC Stick WarBRD-D");
        assert_eq!(bench.rows(), 36);
        assert!(!bench.shows(&t("s_jk_ohne_bild")));
        bench.click(STICK_OF_ANOTHER_MAKER);
        assert!(bench.shows(&t("s_jk_ohne_bild")), "the sentence above the list");
        assert_eq!(bench.rows(), 0, "no grip is drawn for it");
        for input in ["button1", "button2", "hat1_up", "x", "slider2"] {
            let readable = controls::input_readable(input, Some(Kind::Joystick));
            let found = bench.harness.query_all_by_role(egui::accesskit::Role::Button).any(|node| {
                node.accesskit_node().label().is_some_and(|label| label.starts_with(&format!("{readable}:")))
            });
            assert!(found, "{input} has a row in the list");
        }
        // The grip chosen for it is kept, also for the next reading of the settings.
        bench.click(&t("s_jk_g_rechts"));
        assert_eq!(bench.rows(), 36, "the grip named gives it the map");
        bench.click(&t("s_jk_g_anderer"));
        assert_eq!(bench.rows(), 0);
        bench.harness.state_mut().0.grips = None;
        bench.harness.run();
        assert_eq!(bench.rows(), 0, "another grip is read back from the settings");
        assert!(bench.shows(&t("s_jk_ohne_bild")));
        // The search reaches the list.
        bench.harness.state_mut().0.search = "slider2".into();
        bench.harness.run();
        assert!(bench.shows(&tf("s_jk_suche_treffer", &[("0", Arg::from(1usize))])), "one input found");
    }

    /// Another grip is no guess about Virpil bases either: only `LEFT …` and `RIGHT …` of Virpil are taken for the
    /// grip of the map.
    #[test]
    fn a_base_of_virpil_with_another_name_is_listed_until_a_grip_is_named() {
        let _language = crate::language_lock();
        language_de();
        let stored = vec![virpil(2, "MongoosT-50CM3", "13F43344-0000-0000-0000-504944564944")];
        let mut bench = Bench::with(1200.0, stored, Vec::new(), StickLost::default());
        bench.harness.run();
        assert_eq!(bench.rows(), 0);
        assert!(bench.shows(&t("s_jk_ohne_bild")));
        bench.click(&t("s_jk_g_links"));
        assert_eq!(bench.rows(), 36);
    }

    /// Each place where a line meets the grip lies on the grip: the pixels around it in the picture are not
    /// transparent, and the picture has the size the places were read off.
    /// How far right of the middle the lower body of the grip in `bytes` lies, in pixels: the foot of the grip
    /// leans to the side of the thumb stick.
    fn lean_of(bytes: &[u8]) -> f32 {
        let picture = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).expect("picture").to_rgba8();
        let (width, _) = picture.dimensions();
        let (mut sum, mut count) = (0u64, 0u64);
        for y in (500..900).step_by(2) {
            for x in (0..width).step_by(2) {
                if picture.get_pixel(x, y).0[3] >= 250 {
                    sum += u64::from(x);
                    count += 1;
                }
            }
        }
        sum as f32 / count as f32 - width as f32 / 2.0
    }

    #[test]
    fn the_thumb_stick_sits_right_on_the_left_grip_and_left_on_the_right_one() {
        let thumb = |grip: Grip| {
            let layout = grip.layout();
            let group = layout.groups.iter().find(|g| g.element == stick_map::Element::MiniStick).expect("thumb stick");
            let (pl, _, pr, _) = layout.picture;
            group.anchor.0 - (pl + pr) / 2.0
        };
        assert!(thumb(Grip::AlphaPrimeLeft) > 0.0, "the thumb stick of the left grip sits right of the middle");
        assert!(thumb(Grip::AlphaPrimeRight) < 0.0, "that of the right grip sits left of it");
        assert!(lean_of(PICTURE_LEFT) > 0.0, "the picture named left is the left grip: its foot leans right");
        assert!(lean_of(PICTURE_RIGHT) < 0.0, "the picture named right leans left");
    }

    #[test]
    fn every_place_of_a_line_lies_on_a_solid_part_of_its_picture() {
        let pictures = [
            (Grip::AlphaPrimeLeft, PICTURE_LEFT, stick_map::PICTURE_PIXELS),
            (Grip::AlphaPrimeRight, PICTURE_RIGHT, stick_map::PICTURE_PIXELS),
            (Grip::AcePedals, PICTURE_PEDALS, stick_map::PEDALS_PICTURE_PIXELS),
            (Grip::SolRLeft, PICTURE_SOL_LEFT, stick_map::SOL_GRIP_PIXELS),
            (Grip::SolRRight, PICTURE_SOL_RIGHT, stick_map::SOL_GRIP_PIXELS),
            (Grip::T16000mLeft, PICTURE_T16000M_LEFT, Grip::T16000mLeft.picture_pixels()),
            (Grip::T16000mRight, PICTURE_T16000M_RIGHT, Grip::T16000mRight.picture_pixels()),
            (Grip::Twcs, PICTURE_TWCS, Grip::Twcs.picture_pixels()),
            (Grip::WarthogStick, PICTURE_WARTHOG_STICK, Grip::WarthogStick.picture_pixels()),
            (Grip::WarthogThrottle, PICTURE_WARTHOG_THROTTLE, Grip::WarthogThrottle.picture_pixels()),
            (Grip::GladiatorRight, PICTURE_GLADIATOR, Grip::GladiatorRight.picture_pixels()),
            (Grip::GladiatorLeft, PICTURE_GLADIATOR_LEFT, Grip::GladiatorLeft.picture_pixels()),
            (Grip::MongoostThrottle, PICTURE_MONGOOST, Grip::MongoostThrottle.picture_pixels()),
            (Grip::X52, PICTURE_X52_THROTTLE, Grip::X52.picture_pixels()),
            (Grip::X56Stick, PICTURE_X56_STICK, Grip::X56Stick.picture_pixels()),
            (Grip::X56Throttle, PICTURE_X56_THROTTLE, Grip::X56Throttle.picture_pixels()),
        ];
        assert_eq!(pictures.len(), Grip::ALL.len(), "every grip is looked at");
        let load = |bytes: &[u8]| {
            image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).expect("picture").to_rgba8()
        };
        let further = [
            (PICTURE_SOL_BASE, stick_map::SOL_BASE_PIXELS, "the base of the SOL-R 2"),
            (PICTURE_X52_STICK, stick_map::learned::X52_SECOND_PIC.pixels, "the X52 stick"),
            (PICTURE_MONGOOST_SIDE, stick_map::learned::MONGOOST_SIDE_PIC.pixels, "the finger side of the MongoosT"),
            (PICTURE_X52_SIDE, stick_map::learned::X52_SIDE_PIC.pixels, "the finger side of the X52"),
        ];
        for (bytes, pixels, what) in further {
            assert_eq!(load(bytes).dimensions(), pixels, "{what}");
        }
        for (grip, bytes, pixels) in pictures {
            let layout = grip.layout();
            // Every picture of the grip with its place on the page.
            let mut sheets = vec![(load(bytes), layout.picture)];
            assert_eq!(sheets[0].0.dimensions(), pixels, "{grip:?}");
            sheets.extend(grip.more_pictures().map(|(n, rect)| (load(PICTURES[n]), rect)));
            assert_eq!(
                sheets.len(),
                1 + usize::from(layout.base.is_some()) + usize::from(layout.third.is_some()),
                "{grip:?}: every place for a picture has one"
            );
            let mut used = vec![false; sheets.len()];
            for group in layout.groups {
                // The anchor of a group and the mark of each button of a block.
                for place in std::iter::once(group.anchor).chain(group.marks.iter().map(|mark| mark.at)) {
                    let inside =
                        |(l, t, r, b): (f32, f32, f32, f32)| place.0 > l && place.0 < r && place.1 > t && place.1 < b;
                    // A further picture may lie over the empty margin of the first one, so it is asked first.
                    let on = (1..sheets.len()).find(|n| inside(sheets[*n].1)).unwrap_or(0);
                    let (image, rect) = (&sheets[on].0, sheets[on].1);
                    assert!(inside(rect), "{grip:?}: the place of {:?} lies on no picture", group.element);
                    used[on] = true;
                    let (pl, pt, pr, pb) = rect;
                    let (width, height) = image.dimensions();
                    let x = ((place.0 - pl) / (pr - pl) * width as f32).round() as i32;
                    let y = ((place.1 - pt) / (pb - pt) * height as f32).round() as i32;
                    for (dx, dy) in [(-3, -3), (3, -3), (-3, 3), (3, 3), (0, 0)] {
                        let (px, py) =
                            ((x + dx).clamp(0, width as i32 - 1) as u32, (y + dy).clamp(0, height as i32 - 1) as u32);
                        let alpha = image.get_pixel(px, py).0[3];
                        assert!(
                            alpha >= 250,
                            "{grip:?}: the place of {:?} at {x},{y} is transparent ({alpha})",
                            group.element
                        );
                    }
                }
            }
            assert!(used.iter().all(|used| *used), "{grip:?}: a picture without a single place: {used:?}");
        }
    }

    /// Every grip has its picture at its index in [`PICTURES`], and its picture is the size the layout is made for.
    #[test]
    fn each_grip_has_its_picture_at_its_index_in_the_size_its_layout_expects() {
        assert_eq!(PICTURES.len(), PICTURE_COUNT);
        assert_eq!(PICTURE_NAMES.len(), PICTURE_COUNT);
        for (grip, ..) in Grip::ALL {
            let bytes = PICTURES[grip.picture_index()];
            let picture = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).expect("picture");
            assert_eq!((picture.width(), picture.height()), grip.picture_pixels(), "{grip:?}");
        }
        let names: BTreeSet<&str> = PICTURE_NAMES.iter().copied().collect();
        assert_eq!(names.len(), PICTURE_COUNT, "each texture has a name of its own");
    }

    /// The choices a device is offered: the two sides of a SOL-R 2 or a T.16000M, the one picture of a device known
    /// by its name, the grips of Virpil for the rest.
    #[test]
    fn a_device_is_offered_the_grips_of_its_own_make() {
        let thrustmaster = "0402044F-0000-0000-0000-504944564944";
        let vkb = "0200231D-0000-0000-0000-504944564944";
        let virpil = "81943344-0000-0000-0000-504944564944";
        let saitek = "075C06A3-0000-0000-0000-504944564944";
        let rhino = "A2210738-0000-0000-0000-504944564944";
        let cases: [(&str, &str, &[Grip]); 11] = [
            ("L-VPC Throttle MT-50CM3", virpil, &[Grip::MongoostThrottle]),
            ("Saitek X52 Flight Control System", saitek, &[Grip::X52]),
            ("Saitek Pro Flight X-56 Rhino Throttle", rhino, &[Grip::X56Stick, Grip::X56Throttle]),
            ("T.16000M", thrustmaster, &[Grip::T16000mLeft, Grip::T16000mRight]),
            ("TWCS Throttle", "B687044F-0000-0000-0000-504944564944", &[Grip::Twcs]),
            ("Joystick - HOTAS Warthog", "0402044F-0000-0000-0000-504944564944", &[Grip::WarthogStick]),
            ("Throttle - HOTAS Warthog", "0404044F-0000-0000-0000-504944564944", &[Grip::WarthogThrottle]),
            ("VKBsim Gladiator NXT EVO R", vkb, &[Grip::GladiatorRight]),
            ("VKBsim Gladiator NXT EVO L", vkb, &[Grip::GladiatorLeft]),
            ("VKBsim Gladiator NXT EVO", vkb, &[Grip::AlphaPrimeLeft, Grip::AlphaPrimeRight]),
            ("TWCS Throttle", vkb, &[Grip::AlphaPrimeLeft, Grip::AlphaPrimeRight]),
        ];
        for (name, id, wanted) in cases {
            assert_eq!(Grip::offered(name, id), wanted, "{name} {id}");
        }
    }

    const THROTTLE_ID: &str = "81943344-0000-0000-0000-504944564944";
    const THROTTLE_NAME: &str = "L-VPC Throttle MT-50CM3";
    const THROTTLE_IDS: (u16, u16) = (0x3344, 0x8194);

    /// The presses a test hands to the page in place of a stick.
    #[derive(Clone, Default)]
    struct Feed(std::sync::Arc<std::sync::Mutex<Vec<versekit_core::stick_input::StickPress>>>);

    impl crate::stick_map_live::Source for Feed {
        fn take(&mut self) -> Vec<versekit_core::stick_input::StickPress> {
            std::mem::take(&mut self.0.lock().expect("lock"))
        }

        fn running(&self) -> bool {
            true
        }
    }

    impl Feed {
        fn press(&self, device: (u16, u16), input: &str, travel: u32) {
            self.0.lock().expect("lock").push(versekit_core::stick_input::StickPress {
                device,
                handle: 1,
                input: input.into(),
                travel,
            });
        }
    }

    /// A bench with the MongoosT throttle, fire on button 41 of it, and a feed in place of the device.
    fn throttle_bench() -> (Bench, Feed) {
        let own = vec![(
            "js1".to_string(),
            vec![Binding {
                input: "button41".into(),
                action: FIRE.into(),
                section: "spaceship_weapons".into(),
                kind: Kind::Joystick,
            }],
        )];
        let stored = vec![virpil(1, THROTTLE_NAME, THROTTLE_ID)];
        let mut bench = Bench::with(1400.0, stored, own, StickLost::default());
        let feed = Feed::default();
        let source = feed.clone();
        bench.harness.state_mut().0.live = Live::with_factory(Box::new(move || Some(Box::new(source.clone()))));
        bench.harness.run_steps(3);
        (bench, feed)
    }

    /// Presses `input` on the throttle and lets the page take it.
    fn send(bench: &mut Bench, feed: &Feed, input: &str) {
        feed.press(THROTTLE_IDS, input, 0);
        bench.harness.run_steps(2);
    }

    fn wanted(bench: &Bench) -> Option<&'static str> {
        bench.harness.state().0.teaching.as_ref().and_then(|teaching| teaching.session.wanted()).map(|c| c.input)
    }

    /// The numbers the settings of the bench keep for the throttle, read anew from the file.
    fn kept(bench: &Bench) -> Learned {
        let home = bench._dir.0.to_string_lossy().to_string();
        let vars = [("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str()), ("APPDATA", home.as_str())];
        let paths = Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &home));
        stick_learn::read(&paths).remove(THROTTLE_ID).unwrap_or_default()
    }

    /// The inputs the page lists beside the map of the throttle.
    fn further(bench: &mut Bench) -> Vec<String> {
        bench.harness.run_steps(2);
        let labels: Vec<String> = bench
            .harness
            .query_all_by_role(egui::accesskit::Role::Button)
            .filter_map(|node| node.accesskit_node().label())
            .collect();
        (1..=60)
            .filter(|n| {
                let name = controls::input_readable(&format!("button{n}"), Some(Kind::Joystick));
                labels.iter().any(|label| label.starts_with(&format!("{name}:")))
            })
            .map(|n| format!("button{n}"))
            .collect()
    }

    /// Clicks without waiting for the page to come to rest (it blinks).
    fn tap(bench: &mut Bench, key: &str) {
        let word = t(key);
        bench
            .harness
            .query_all_by_label(&word)
            .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
            .unwrap_or_else(|| panic!("no button {word}"))
            .click();
        bench.harness.run_steps(3);
    }

    #[test]
    fn a_device_without_numbers_shows_none_and_lists_what_lies_on_it() {
        let _language = crate::language_lock();
        language_de();
        let (mut bench, _feed) = throttle_bench();
        let all = Grip::MongoostThrottle.layout().inputs().count();
        assert_eq!(bench.rows(), all, "every control has its row");
        assert!(bench.shows(&tf("s_jk_al_stand", &[("0", Arg::from(0)), ("1", Arg::from(all))])));
        assert!(bench.shows(&t("s_jk_weitere")));
        assert!(further(&mut bench).contains(&"button41".to_string()), "the fire button is a further input");
        assert!(bench.shows(&t("s_jk_al_offen")));
        assert!(!bench.shows(&t("s_jk_al_verwerfen")), "nothing to discard");
        assert!(kept(&bench).is_empty());
    }

    #[test]
    fn a_number_taught_in_stays_and_shows_what_lies_on_it() {
        let _language = crate::language_lock();
        language_de();
        let (mut bench, feed) = throttle_bench();
        tap(&mut bench, "s_jk_al_start");
        let first = Grip::MongoostThrottle.layout().inputs().next().expect("a control").input;
        assert_eq!(wanted(&bench), Some(first));
        feed.press((0x231D, 0x0200), "button7", 0);
        bench.harness.run_steps(2);
        assert_eq!(wanted(&bench), Some(first), "a press of another device does not count");
        while wanted(&bench) != Some("@mt_knopf_rot_druck") {
            tap(&mut bench, "s_jk_al_ueberspringen");
        }
        send(&mut bench, &feed, "button41");
        assert_ne!(wanted(&bench), Some("@mt_knopf_rot_druck"), "the press leads on");
        assert!(kept(&bench).is_empty(), "nothing is kept before the player says so");
        tap(&mut bench, "s_jk_al_fertig");
        assert_eq!(kept(&bench), Learned::from([("@mt_knopf_rot_druck".to_string(), "button41".to_string())]));
        assert!(bench.shows("Feuern"));
        assert!(!further(&mut bench).contains(&"button41".to_string()), "the fire button has its place now");
        let row = bench
            .harness
            .query_all_by_role(egui::accesskit::Role::Button)
            .filter_map(|node| node.accesskit_node().label())
            .find(|label| label.contains("Feuern"))
            .expect("the row");
        assert!(row.contains("41"), "{row}");
        // A press lights the place that was taught in.
        send(&mut bench, &feed, "button41");
        let state = &bench.harness.state().0;
        let now = bench.harness.ctx.input(|i| i.time);
        assert!(state.live.is_lit(THROTTLE_ID, "button41", now));
    }

    #[test]
    fn cancelling_leaves_what_was_there_and_discarding_asks_first() {
        let _language = crate::language_lock();
        language_de();
        let (mut bench, feed) = throttle_bench();
        tap(&mut bench, "s_jk_al_start");
        while wanted(&bench) != Some("@mt_knopf_rot_druck") {
            tap(&mut bench, "s_jk_al_ueberspringen");
        }
        send(&mut bench, &feed, "button41");
        tap(&mut bench, "s_jk_al_fertig");
        let before = kept(&bench);
        assert_eq!(before.len(), 1);
        tap(&mut bench, "s_jk_al_weiter");
        while wanted(&bench) != Some("@mt_kipp5_oben") {
            tap(&mut bench, "s_jk_al_ueberspringen");
        }
        send(&mut bench, &feed, "button5");
        tap(&mut bench, "s_jk_al_abbrechen");
        assert!(wanted(&bench).is_none());
        assert_eq!(kept(&bench), before, "the run given up left nothing");
        assert_eq!(bench.harness.state().0.learned.as_ref().and_then(|all| all.get(THROTTLE_ID)), Some(&before));

        tap(&mut bench, "s_jk_al_verwerfen");
        assert_eq!(kept(&bench), before, "asked first");
        tap(&mut bench, "s_jk_al_verwerfen_nein");
        assert_eq!(kept(&bench), before);
        tap(&mut bench, "s_jk_al_verwerfen");
        tap(&mut bench, "s_jk_al_verwerfen_ja");
        assert!(kept(&bench).is_empty());
        assert!(further(&mut bench).contains(&"button41".to_string()), "the fire button is a further input again");
    }

    #[test]
    fn the_same_button_at_two_places_is_asked_about_on_the_page() {
        let _language = crate::language_lock();
        language_de();
        let (mut bench, feed) = throttle_bench();
        tap(&mut bench, "s_jk_al_start");
        while wanted(&bench) != Some("@mt_kipp5_oben") {
            tap(&mut bench, "s_jk_al_ueberspringen");
        }
        send(&mut bench, &feed, "button41");
        bench.harness.run_steps(12);
        send(&mut bench, &feed, "button41");
        assert_eq!(wanted(&bench), Some("@mt_kipp5_unten"));
        assert!(bench.shows("im Bild orange umrandet"));
        tap(&mut bench, "s_jk_al_beide");
        tap(&mut bench, "s_jk_al_fertig");
        assert_eq!(kept(&bench).values().filter(|input| *input == "button41").count(), 2);
        assert!(!further(&mut bench).contains(&"button41".to_string()));
    }

    #[test]
    fn one_place_is_taught_again_from_its_detail() {
        let _language = crate::language_lock();
        language_de();
        let (mut bench, feed) = throttle_bench();
        let show_it = |bench: &mut Bench| {
            let state = &mut bench.harness.state_mut().0;
            state.chosen = Some((1, "@mt_knopf_rot_druck"));
            state.reveal = true;
            bench.harness.run_steps(30);
        };
        show_it(&mut bench);
        tap(&mut bench, "s_jk_al_eine");
        assert_eq!(wanted(&bench), Some("@mt_knopf_rot_druck"));
        send(&mut bench, &feed, "button9");
        assert!(wanted(&bench).is_none(), "one place, then it is kept");
        assert_eq!(kept(&bench).get("@mt_knopf_rot_druck").map(String::as_str), Some("button9"));
        show_it(&mut bench);
        tap(&mut bench, "s_jk_al_neu");
        send(&mut bench, &feed, "button41");
        assert_eq!(kept(&bench), Learned::from([("@mt_knopf_rot_druck".to_string(), "button41".to_string())]));
    }

    #[test]
    fn without_the_device_nothing_can_be_taught_in() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1400.0, vec![virpil(1, THROTTLE_NAME, THROTTLE_ID)]);
        bench.harness.run_steps(3);
        tap(&mut bench, "s_jk_al_start");
        assert!(wanted(&bench).is_none());
    }

    /// Each device that is taught in: without numbers, with a number on every place and while it is taught in with
    /// the question about a button that is there twice, in a large and a small window, dark and light.
    #[test]
    fn the_maps_of_the_devices_that_are_taught_in_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        let _language = crate::language_lock();
        let devices: [(&str, &str, &str, Grip); 4] = [
            ("mongoost", THROTTLE_NAME, THROTTLE_ID, Grip::MongoostThrottle),
            ("x52", "Saitek X52 Flight Control System", "075C06A3-0000-0000-0000-504944564944", Grip::X52),
            ("x56-stick", "Saitek Pro Flight X-56 Rhino Stick", "22210738-0000-0000-0000-504944564944", Grip::X56Stick),
            (
                "x56-schub",
                "Saitek Pro Flight X-56 Rhino Throttle",
                "A2210738-0000-0000-0000-504944564944",
                Grip::X56Throttle,
            ),
        ];
        let names = names();
        let lost = StickLost::default();
        for ((language, choice), (device, name, id, grip)) in
            [("de", Choice::De), ("en", Choice::En)].into_iter().flat_map(|l| devices.map(|d| (l, d)))
        {
            versekit_core::language::set_thread_language(choice);
            let dir =
                std::env::temp_dir().join(format!("versekit-anlernen-{device}-{}", versekit_core::testdir::run_tag()));
            std::fs::create_dir_all(&dir).expect("folder");
            let _clean = tempfile_dir::Dir(dir.clone());
            let home = dir.to_string_lossy().to_string();
            let vars = [("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str()), ("APPDATA", home.as_str())];
            let paths =
                Paths::new(versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &vars, &home));
            let stick = Stick { number: 1, name: name.into(), id: id.into() };
            let numbers: Learned = grip
                .layout()
                .inputs()
                .enumerate()
                .map(|(n, control)| (control.input.to_string(), format!("button{}", n + 1)))
                .collect();
            let bound: Vec<Binding> = (1..=numbers.len())
                .map(|n| Binding {
                    input: format!("button{n}"),
                    action: if n % 2 == 0 { FIRE } else { QUANTUM }.into(),
                    section: "spaceship_weapons".into(),
                    kind: Kind::Joystick,
                })
                .collect();
            let own = vec![("js1".to_string(), bound)];
            let stored = vec![virpil(1, name, id)];
            for scheme in dark_and_light() {
                for (size_name, size) in [("gross", vec2(1700.0, 1900.0)), ("klein", vec2(820.0, 2300.0))] {
                    for step in ["offen", "fertig", "anlernen", "doppelt"] {
                        let ctx = egui::Context::default();
                        crate::install(&ctx);
                        crate::apply(&ctx, scheme);
                        let mut state = StickMapState {
                            live: Live::with_factory(Box::new(|| Some(Box::new(Feed::default())))),
                            learned: Some(BTreeMap::new()),
                            ..Default::default()
                        };
                        if step == "fertig" {
                            state.learned = Some(BTreeMap::from([(stick.key(), numbers.clone())]));
                        }
                        if step == "anlernen" || step == "doppelt" {
                            state.teach(&paths, &stick, grip, None);
                            let session = &mut state.teaching.as_mut().expect("teaching").session;
                            let mut n = 0;
                            while session
                                .wanted()
                                .is_some_and(|c| !c.input.contains("_kipp") && !c.input.contains("_kleiner"))
                            {
                                n += 1;
                                session.skip();
                            }
                            assert!(n > 0, "{device}");
                            session.back();
                            session.press("button90", 0, 0);
                            session.press("rotx", 60_000, 0);
                            session.tick(1_000);
                            if step == "doppelt" {
                                session.press("button90", 0, 9_000);
                                session.press("rotx", 60_000, 9_000);
                                session.tick(10_000);
                            }
                        }
                        let image = frame(&ctx, scheme, size, 1.0, |ui| {
                            let data = Data { names: Some(&names), id: 1, own: &own, stored: &stored, lost: &lost };
                            egui::ScrollArea::vertical().show(ui, |ui| {
                                show(ui, scheme, &mut state, &paths, &data);
                            });
                        });
                        let ground = *image.get_pixel(0, 0);
                        let differ = image.pixels().filter(|p| p.0[..3] != ground.0[..3]).count();
                        assert!(differ > 50_000, "{device} {step} {} {size_name}: {differ} pixels", scheme.id);
                        if let Some(path) =
                            keep(&image, &format!("{device}-{language}-{step}-{}-{size_name}.png", scheme.id))
                        {
                            eprintln!("picture: {}", path.display());
                        }
                    }
                }
            }
        }
        versekit_core::language::set_thread_language(Choice::De);
    }

    const SOL_LEFT_ID: &str = "042A044F-0000-0000-0000-504944564944";
    const SOL_RIGHT_ID: &str = "0422044F-0000-0000-0000-504944564944";

    /// The two sticks of a SOL-R 2 pair as the game numbers them for a player whose right stick is the first.
    fn a_pair_of_sol_r_sticks() -> Vec<Assigned> {
        vec![virpil(1, "Sol-R [R] Flightstick", SOL_RIGHT_ID), virpil(2, "Sol-R [L] Flightstick", SOL_LEFT_ID)]
    }

    /// The name the screen reader gives the control of `input` on a grip of the SOL-R 2.
    fn sol_title(input: &str) -> String {
        let layout = Grip::SolRRight.layout();
        layout
            .groups
            .iter()
            .find_map(|g| g.controls.iter().find(|c| c.input == input).map(|c| control_name(g, c, &Learned::new())))
            .expect("a control")
    }

    /// What the screen reader says of the row of `input`, on every map shown, in the order of the maps.
    fn sol_says(bench: &Bench, input: &str) -> Vec<String> {
        let start = format!("{}:", sol_title(input));
        bench
            .harness
            .query_all_by_role(egui::accesskit::Role::Button)
            .filter_map(|node| node.accesskit_node().label().filter(|l| l.starts_with(&start)))
            .collect()
    }

    fn lines_of(device: &str, lines: &[(&str, &str)]) -> (String, Vec<Binding>) {
        let lines = lines
            .iter()
            .map(|(input, action)| Binding {
                input: (*input).into(),
                action: (*action).into(),
                section: "spaceship_weapons".into(),
                kind: Kind::Joystick,
            })
            .collect();
        (device.to_string(), lines)
    }

    /// A pair of SOL-R 2 sticks is found by its names and needs no question: each stick has its map with the grip
    /// above the base, 44 buttons and four axes, each button in exactly one box, the left stick before the right.
    #[test]
    fn a_pair_of_sol_r_2_sticks_shows_each_button_from_1_to_44_once_without_asking() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1100.0, a_pair_of_sol_r_sticks());
        bench.harness.run();
        assert!(!bench.shows(&t("s_jk_ohne_bild")), "a SOL-R 2 has a picture, no list");
        assert!(bench.shows(&t("s_jk_g_modell_sol")), "the model is named");
        assert!(bench.shows(&t("s_jk_g_sol_hinweis")), "the numbers are said to be unconfirmed");
        assert!(!bench.shows(&tf("s_jk_griff_vermutet", &[("0", Arg::from(t("s_jk_g_links").as_str()))])), "no guess");
        let rows: Vec<&str> = bench.harness.state().0.drawn().iter().map(|(input, _)| *input).collect();
        assert_eq!(rows.len(), 96, "48 rows on each of the two maps");
        for (map, rows) in rows.chunks(48).enumerate() {
            for n in 1..=44 {
                let wanted = format!("button{n}");
                assert_eq!(rows.iter().filter(|input| **input == wanted).count(), 1, "map {map}: button {n}");
            }
            for axis in ["x", "y", "rotz", "slider1"] {
                assert_eq!(rows.iter().filter(|input| **input == axis).count(), 1, "map {map}: {axis}");
            }
        }
        // The left stick is the second device, and its map stands first.
        let rects: Vec<Rect> = bench.harness.state().0.drawn().iter().map(|(_, rect)| *rect).collect();
        let (first, second) = (&rects[..48], &rects[48..]);
        let left_most = |rows: &[Rect]| rows.iter().map(|rect| rect.min.x).fold(f32::MAX, f32::min);
        assert!(left_most(first) < left_most(second), "two maps side by side, the left one first");
    }

    /// The hat of each stick is a point of view from the factory on and then says `hat1_up`; switched off it says
    /// the buttons 41 to 44 (right stick) or 31 to 34 (left stick). Both land in the same box, on each stick only
    /// its own hat, and no further input lists the point of view.
    #[test]
    fn the_hat_as_a_point_of_view_and_as_buttons_lands_in_one_box() {
        let _language = crate::language_lock();
        language_de();
        let own = vec![
            lines_of("js1", &[("hat1_up", FIRE), ("button44", QUANTUM), ("hat1_right", FIRE), ("button43", QUANTUM)]),
            lines_of("js2", &[("button32", FIRE), ("hat1_left", QUANTUM), ("hat1_down", FIRE)]),
        ];
        let mut bench = Bench::with(1100.0, a_pair_of_sol_r_sticks(), own, StickLost::default());
        bench.harness.run();
        // The maps stand in the order left (js2), right (js1).
        let says = |bench: &Bench, input: &str| sol_says(bench, input);
        let up = says(&bench, "button42");
        assert!(up[0].contains(&t("s_jk_frei_kurz")), "the left stick has nothing on the right hat: {}", up[0]);
        assert!(up[1].contains("Feuern"), "hat1_up on the right stick: {}", up[1]);
        let down = says(&bench, "button44");
        assert!(down[1].contains("Quantenantrieb"), "button44 on the right stick: {}", down[1]);
        let right = says(&bench, "button43");
        assert!(right[1].contains("Feuern") && right[1].contains("Quantenantrieb"), "both ways: {}", right[1]);
        let hat_up = says(&bench, "button32");
        assert!(hat_up[0].contains("Feuern"), "button32 on the left stick: {}", hat_up[0]);
        assert!(hat_up[1].contains(&t("s_jk_frei_kurz")), "the right stick has nothing there: {}", hat_up[1]);
        let hat_left = says(&bench, "button31");
        assert!(hat_left[0].contains("Quantenantrieb"), "hat1_left on the left stick: {}", hat_left[0]);
        assert!(says(&bench, "button34")[0].contains("Feuern"), "hat1_down on the left stick");
        assert!(!bench.shows(&t("s_jk_weitere")), "no input is left for the further inputs");
    }

    /// Gegenprobe of the test above: without the merge a point of view would stand among the further inputs and
    /// leave its box free.
    #[test]
    fn a_grip_without_a_point_of_view_leaves_the_hat_among_the_further_inputs() {
        let _language = crate::language_lock();
        language_de();
        let stored = vec![virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944")];
        let own = vec![lines_of("js1", &[("hat1_up", FIRE)])];
        let mut bench = Bench::with(1100.0, stored, own, StickLost::default());
        bench.harness.run();
        assert!(bench.shows(&t("s_jk_weitere")), "a Virpil grip has no point of view of its own");
    }

    fn sol_board(grip: Grip, id: &str) -> Board {
        Board {
            stick: Stick { number: 1, name: String::new(), id: id.into() },
            grip: Some(grip),
            bound: BTreeMap::new(),
            doubles: BTreeSet::new(),
            hits: None,
            extras: Vec::new(),
            extra_hits: None,
            unknown: false,
            learned: Learned::new(),
            teaching: false,
        }
    }

    /// A press lights the box of its input, also above the button 32: the buttons 33 to 44 and the direction of a
    /// point of view (on the stick whose hat it is, not on the other one).
    #[test]
    fn a_press_lights_buttons_above_32_and_the_point_of_view_of_its_own_hat() {
        let mut state = StickMapState::default();
        let right = sol_board(Grip::SolRRight, SOL_RIGHT_ID);
        let left = sol_board(Grip::SolRLeft, SOL_LEFT_ID);
        for button in ["button33", "button36", "button40", "button44"] {
            state.live.press(SOL_RIGHT_ID, button, 10.0);
            assert!(is_lit(&state, &right, button, 10.5), "{button}");
            assert!(!is_lit(&state, &left, button, 10.5), "{button}: the other stick has its own light");
        }
        state.live.press(SOL_RIGHT_ID, "hat1_up", 10.0);
        assert!(is_lit(&state, &right, "button42", 10.5), "the right hat of the right stick");
        assert!(!is_lit(&state, &right, "button32", 10.5), "not the left hat");
        assert!(!is_lit(&state, &right, "button43", 10.5), "not another direction");
        state.live.press(SOL_LEFT_ID, "hat1_left", 10.0);
        assert!(is_lit(&state, &left, "button31", 10.5), "the left hat of the left stick");
        assert!(!is_lit(&state, &left, "button41", 10.5), "not the right hat");
        assert!(!is_lit(&state, &left, "button31", 10.0 + 60.0), "it goes out");
    }

    /// The sheet to print holds the grip and the base under it, and both stand on the picture.
    #[test]
    fn the_sheet_to_print_holds_the_grip_and_the_base() {
        let _language = crate::language_lock();
        language_de();
        let state = StickMapState::default();
        let scheme = versekit_core::theme::by_id("original").expect("scheme exists");
        let names = names();
        let lost = StickLost::default();
        for grip in [Grip::SolRLeft, Grip::SolRRight] {
            let board = sol_board(grip, SOL_RIGHT_ID);
            let sheet = grip_sheet(&state, scheme, &board, &names, &lost, grip.layout(), "SOL-R 2".into());
            assert_eq!(sheet.picture.dimensions(), stick_map::SOL_GRIP_PIXELS, "{grip:?}");
            let (base, rect) = sheet.more.first().expect("the base");
            assert_eq!(base.dimensions(), stick_map::SOL_BASE_PIXELS);
            assert_eq!(*rect, stick_map::SOL_BASE_PICTURE_RECT);
            assert!(sheet.extent.3 >= rect.3 && sheet.picture_rect.3 < rect.1, "the base lies under the grip");
            // The stick is dark on the white sheet; without the base there is less of it.
            let dark = |sheet: PrintSheet| {
                let picture = crate::stick_map_print::render(&[sheet], "Test", "Test");
                picture.pixels().filter(|p| p.0[0] < 90 && p.0[1] < 90 && p.0[2] < 90).count()
            };
            let with_base = dark(sheet);
            let mut bare = grip_sheet(&state, scheme, &board, &names, &lost, grip.layout(), String::new());
            bare.more.clear();
            let without_base = dark(bare);
            assert!(with_base > 20_000, "{grip:?}: the print shows the stick: {with_base} dark points");
            assert!(without_base + 20_000 < with_base, "{grip:?}: the base adds to the print: {without_base}");
        }
        // The sheet of a grip without a base has none.
        let board = sol_board(Grip::AlphaPrimeRight, "43F43344-0000-0000-0000-504944564944");
        let sheet = grip_sheet(&state, scheme, &board, &names, &lost, Grip::AlphaPrimeRight.layout(), String::new());
        assert!(sheet.more.is_empty());
    }

    /// The pictures of the SOL-R 2 stand out on the white sheet of the print and on the dark card of every scheme.
    #[test]
    fn the_sol_r_2_pictures_stand_out_of_the_card_in_light_and_dark_schemes() {
        let mean_color = |bytes: &[u8]| {
            let picture =
                image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).expect("picture").to_rgba8();
            let (mut sum, mut count) = ([0u64; 3], 0u64);
            for pixel in picture.pixels().filter(|p| p.0[3] >= 250) {
                for (total, channel) in sum.iter_mut().zip(pixel.0) {
                    *total += u64::from(channel);
                }
                count += 1;
            }
            let [r, g, b] = sum.map(|total| (total / count.max(1)) as u8);
            Color::hex(&format!("#{r:02x}{g:02x}{b:02x}"))
        };
        let white = Color::hex("#ffffff");
        let pictures = [("grip left", PICTURE_SOL_LEFT), ("grip right", PICTURE_SOL_RIGHT), ("base", PICTURE_SOL_BASE)];
        // On the white of the print the dark stick stands out strongly.
        for (name, bytes) in pictures {
            let contrast = mean_color(bytes).contrast(white);
            assert!(contrast >= 8.0, "{name}: a contrast of {contrast:.1} to the white sheet");
        }
        // On the dark card of every scheme the picture is lighter than the card by a margin, as the Virpil pictures
        // are: not lost in it.
        for scheme in versekit_core::theme::schemes() {
            let card = scheme.surface;
            for (name, bytes) in pictures {
                let own = mean_color(bytes).contrast(card);
                assert!(own >= 1.15, "{}: {name} has a contrast of {own:.2} to the card", scheme.id);
            }
            for picture in [PICTURE_LEFT, PICTURE_RIGHT] {
                assert!(
                    mean_color(picture).contrast(card) >= 1.15,
                    "{}: the Virpil pictures as the measure",
                    scheme.id
                );
            }
        }
    }

    const ACE_PEDALS_ID: &str = "01F83344-0000-0000-0000-504944564944";

    /// Two sticks of Virpil and the Virpil ACE Flight Pedals, which the game names `VPC Rudder Pedals`.
    fn sticks_and_pedals() -> Vec<Assigned> {
        let mut stored = a_pair_of_virpil_sticks();
        stored.push(virpil(3, "VPC Rudder Pedals", ACE_PEDALS_ID));
        stored
    }

    /// The rows of the pedals, which are drawn after those of the two grips (36 each).
    fn pedal_rows(bench: &Bench) -> Vec<(&'static str, Rect)> {
        bench.harness.state().0.drawn()[72..].to_vec()
    }

    /// With pedals the tab opens on everything: the two grips side by side above, the pedals below them in the middle,
    /// and where the window is too narrow all of them one below the other in this order; no row leaves the page or
    /// lies over another.
    #[test]
    fn everything_shows_the_grips_above_and_the_pedals_below_in_the_middle() {
        let _language = crate::language_lock();
        language_de();
        for width in [420.0, 700.0, 1000.0, 1412.0, 1700.0, 2400.0] {
            let mut bench = Bench::new(width, sticks_and_pedals());
            bench.harness.run();
            assert_eq!(bench.rows(), 75, "{width}: 36 + 36 + the three inputs of the pedals");
            let rows: Vec<(&str, Rect)> = bench.harness.state().0.drawn().to_vec();
            let pedals = pedal_rows(&bench);
            let inputs: Vec<&str> = pedals.iter().map(|(input, _)| *input).collect();
            assert_eq!(inputs, ["slider1", "slider2", "z"], "{width}: left pedal, right pedal, rudder");
            let grips_bottom = rows[..72].iter().map(|(_, r)| r.max.y).fold(0.0, f32::max);
            assert!(pedals.iter().all(|(_, r)| r.min.y > grips_bottom), "{width}: the pedals stand below the grips");
            if width >= 1412.0 {
                let span = |rows: &[(&str, Rect)]| {
                    let left = rows.iter().map(|(_, r)| r.min.x).fold(f32::MAX, f32::min);
                    let right = rows.iter().map(|(_, r)| r.max.x).fold(0.0, f32::max);
                    (left + right) / 2.0
                };
                assert!((span(&rows[..72]) - span(&pedals)).abs() < 8.0, "{width}: the pedals are in the middle");
                let first_grip: Vec<f32> = rows[..36].iter().map(|(_, r)| r.center().x).collect();
                let second_grip: Vec<f32> = rows[36..72].iter().map(|(_, r)| r.center().x).collect();
                let by = |x: &Vec<f32>| x.iter().sum::<f32>() / x.len() as f32;
                assert!(by(&first_grip) < by(&second_grip), "{width}: the left grip is left of the right one");
                let top_of = |rows: &[(&str, Rect)]| rows.iter().map(|(_, r)| r.min.y).fold(f32::MAX, f32::min);
                assert!((top_of(&rows[..36]) - top_of(&rows[36..72])).abs() < 1.0, "{width}: the grips side by side");
            }
            let all: Vec<Rect> = rows.iter().map(|(_, r)| *r).collect();
            if width >= 700.0 {
                for rect in &all {
                    assert!(rect.max.x <= width + 0.5 && rect.min.x >= -0.5, "{width}: {rect:?} leaves the page");
                }
            }
            for (n, a) in all.iter().enumerate() {
                for b in &all[n + 1..] {
                    assert!(a.intersect(*b).area() < 1.0, "{width}: {a:?} over {b:?}");
                }
            }
        }
    }

    /// The choices: everything, both sticks, each device; the last one stays for the next start, and a player who
    /// chose "both" keeps it. Without pedals there is "both" as before.
    #[test]
    fn the_choice_of_what_to_show_is_everything_both_sticks_or_one_device_and_it_is_kept() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1700.0, sticks_and_pedals());
        bench.harness.run();
        assert!(bench.shows(&t("s_jk_beide_sticks")) && !bench.shows(&format!("{}:", t("s_jk_beide"))));
        bench.click(&t("s_jk_beide_sticks"));
        assert_eq!(bench.rows(), 72, "both sticks");
        bench.harness.state_mut().0.target = None;
        bench.harness.run();
        assert_eq!(bench.rows(), 72, "the player who chose both keeps it");
        bench.click("js3 · VPC Rudder Pedals");
        assert_eq!(bench.rows(), 3, "the pedals alone");
        bench.harness.state_mut().0.target = None;
        bench.harness.run();
        assert_eq!(bench.rows(), 3, "the pedals alone are read back");
        // The first button named "all" is that of the devices (the one of the parts of the game comes after it).
        bench.click(&t("s_jk_geraete_alle"));
        assert_eq!(bench.rows(), 75);
        bench.harness.state_mut().0.target = None;
        bench.harness.run();
        assert_eq!(bench.rows(), 75, "everything is read back");
        // Without pedals nothing changes: both is the first choice and is named so.
        let mut plain = Bench::new(1700.0, a_pair_of_virpil_sticks());
        plain.harness.run();
        assert_eq!(plain.rows(), 72);
        assert!(!plain.shows(&t("s_jk_beide_sticks")));
        assert!(plain.harness.query_all_by_label(&t("s_jk_beide")).next().is_some());
    }

    /// Pedals of another make, and other pedals of Virpil, are never drawn with the picture of the ACE pedals: they
    /// are listed where the map of the pedals would stand, and the Virpil pedals can be listed on request.
    #[test]
    fn pedals_without_a_picture_are_listed_and_the_picture_can_be_declined() {
        let _language = crate::language_lock();
        language_de();
        for (name, id) in [
            ("Saitek Pro Flight Rudder Pedals", "0762231D-0000-0000-0000-504944564944"),
            ("VPC Rudder Pedals", "02F83344-0000-0000-0000-504944564944"),
        ] {
            let mut stored = a_pair_of_virpil_sticks();
            stored.push(virpil(3, name, id));
            let mut bench = Bench::new(1700.0, stored);
            bench.harness.run();
            assert_eq!(bench.rows(), 72, "{name}: only the two grips are drawn");
            assert!(bench.shows(&t("s_jk_ohne_bild")), "{name}: listed");
            assert!(!bench.shows(&t("s_jk_g_ace_pedals")), "{name}: no choice of the picture of the ACE pedals");
        }
        let mut bench = Bench::new(1700.0, sticks_and_pedals());
        bench.harness.run();
        assert_eq!(bench.rows(), 75);
        assert!(!bench.shows(&t("s_jk_ohne_bild")));
        bench.click(&t("s_jk_g_pedale_ohne"));
        assert_eq!(bench.rows(), 72, "the pedals are listed");
        assert!(bench.shows(&t("s_jk_ohne_bild")));
        bench.harness.state_mut().0.grips = None;
        bench.harness.run();
        assert_eq!(bench.rows(), 72, "the choice is read back from the settings");
        bench.click(&t("s_jk_g_ace_pedals"));
        assert_eq!(bench.rows(), 75, "and the picture can be taken again");
    }

    /// Search, the filter for doubly bound inputs and the lighting reach the pedals as the grips.
    #[test]
    fn the_search_and_the_filter_for_doubly_bound_inputs_reach_the_pedals() {
        let _language = crate::language_lock();
        language_de();
        let both = |input: &str| {
            [(input, FIRE, "spaceship_weapons"), (input, QUANTUM, "spaceship_quantum")].map(
                |(input, action, section)| Binding {
                    input: input.into(),
                    action: action.into(),
                    section: section.into(),
                    kind: Kind::Joystick,
                },
            )
        };
        let own = vec![("js3".to_string(), both("slider1").to_vec())];
        let mut bench = Bench::with(1700.0, sticks_and_pedals(), own, StickLost::default());
        bench.harness.run();
        assert_eq!(bench.rows(), 75);
        let start = format!("S1 ({}", t("s_jk_e_pedal_links"));
        let spoken = bench
            .harness
            .query_all_by_role(egui::accesskit::Role::Button)
            .find_map(|node| node.accesskit_node().label().filter(|label| label.starts_with(&start)))
            .expect("the row of the left pedal");
        assert!(spoken.contains(&t("s_jk_doppelt_zeile")), "the left pedal is doubly bound: {spoken}");
        bench.click(&t("s_jk_doppelt"));
        assert_eq!(bench.rows(), 1, "only the doubly bound pedal is left");
        assert_eq!(bench.harness.state().0.drawn()[0].0, "slider1");
        bench.click(&t("s_jk_doppelt"));
        bench.harness.state_mut().0.search = "linkes pedal".into();
        bench.harness.run();
        assert!(bench.shows(&tf("s_jk_suche_treffer", &[("0", Arg::from(1usize))])), "the search finds the left pedal");
    }

    /// The picture to save holds the map of the pedals with its three boxes.
    #[test]
    fn the_picture_to_print_holds_the_map_of_the_pedals() {
        let _language = crate::language_lock();
        language_de();
        let names = names();
        let devices = controls::view(View::All, &[], names.profile());
        let board = Board {
            stick: Stick { number: 3, name: "VPC Rudder Pedals".into(), id: ACE_PEDALS_ID.into() },
            grip: Some(Grip::AcePedals),
            bound: stick_map::bindings(&devices, names.profile(), 3, None),
            doubles: BTreeSet::new(),
            hits: None,
            extras: Vec::new(),
            extra_hits: None,
            unknown: false,
            learned: Learned::new(),
            teaching: false,
        };
        let scheme = versekit_core::theme::by_id("original").expect("scheme exists");
        let sheet =
            print_sheet(&StickMapState::default(), scheme, &board, &names, &StickLost::default(), sheet_title(&board));
        assert_eq!(sheet.title, t("s_jk_g_ace_pedals"));
        assert_eq!(sheet.boxes.len(), 3);
        assert_eq!(sheet.picture.dimensions(), stick_map::PEDALS_PICTURE_PIXELS, "the picture of the pedals");
        let labels: Vec<&str> = sheet.boxes.iter().flat_map(|b| b.rows.iter().map(|r| r.label.as_str())).collect();
        assert_eq!(labels, ["S1", "S2", "Z"]);
    }

    /// The map fits the page in both languages: on a page wide enough no row leaves it, on a narrow one the rows keep
    /// their least size; no row lies over another.
    #[test]
    fn the_map_fits_the_page_in_both_languages() {
        let _language = crate::language_lock();
        let (l, _, r, _) = stick_map::ALPHA_PRIME_RIGHT.extent();
        for choice in [Choice::De, Choice::En] {
            versekit_core::language::set_thread_language(choice);
            for width in [420.0, 700.0, 1000.0, 1600.0] {
                let mut bench = Bench::new(width, Vec::new());
                bench.harness.run();
                let rows: Vec<Rect> = bench.harness.state().0.drawn().iter().map(|(_, rect)| *rect).collect();
                assert_eq!(rows.len(), 36, "{width}");
                if width >= (r - l) * LEAST_SCALE + CARD_SIDES + 20.0 {
                    for rect in &rows {
                        assert!(rect.max.x <= width + 0.5 && rect.min.x >= -0.5, "{choice:?} {width}: {rect:?}");
                    }
                } else {
                    let height = rows[0].height();
                    assert!(height >= stick_map::ROW * LEAST_SCALE - 0.5, "{width}: a row of {height}");
                }
                for (n, a) in rows.iter().enumerate() {
                    for b in &rows[n + 1..] {
                        assert!(a.intersect(*b).area() < 1.0, "{width}: {a:?} over {b:?}");
                    }
                }
            }
        }
    }

    /// Own bindings of the first stick: (input, action, group).
    fn own_of(lines: &[(&str, &str, &str)]) -> Vec<(String, Vec<Binding>)> {
        let bindings = lines
            .iter()
            .map(|(input, action, section)| Binding {
                input: (*input).into(),
                action: (*action).into(),
                section: (*section).into(),
                kind: Kind::Joystick,
            })
            .collect();
        vec![("js1".to_string(), bindings)]
    }

    const FIRE: &str = "v_weapon_fire_test";
    const QUANTUM: &str = "v_toggle_quantum_mode";

    fn two_on_one_key() -> Vec<(String, Vec<Binding>)> {
        own_of(&[("button1", FIRE, "spaceship_weapons"), ("button1", QUANTUM, "spaceship_quantum")])
    }

    /// Everything that lies on a stick has a row on the page: on the grip where it has a place, else among the
    /// further inputs under the map, which is also where the detail and the search reach it.
    #[test]
    fn every_bound_input_of_a_stick_has_a_row_on_the_grip_or_among_the_further_inputs() {
        let _language = crate::language_lock();
        language_de();
        let inputs = ["slider1", "slider2", "hat1_up", "rotz", "button33", "button3", "button32", "button8"];
        let own: Vec<(&str, &str, &str)> = inputs.iter().map(|input| (*input, FIRE, "spaceship_weapons")).collect();
        let mut bench = Bench::with(1200.0, Vec::new(), own_of(&own), StickLost::default());
        bench.harness.run();
        let on_grip = |bench: &Bench, input: &str| bench.harness.state().0.drawn().iter().any(|(i, _)| *i == input);
        let among_further = |bench: &Bench, input: &str| {
            let readable = controls::input_readable(input, Some(Kind::Joystick));
            bench
                .harness
                .query_all_by_role(egui::accesskit::Role::Button)
                .any(|node| node.accesskit_node().label().is_some_and(|l| l.starts_with(&format!("{readable}:"))))
        };
        for input in inputs {
            assert!(on_grip(&bench, input) || among_further(&bench, input), "{input} has no row");
        }
        assert!(on_grip(&bench, "slider1") && on_grip(&bench, "button32"), "the lever has its axis and its button");
        for input in ["slider2", "hat1_up", "rotz", "button33", "button3"] {
            assert!(among_further(&bench, input) && !on_grip(&bench, input), "{input} is a further input");
        }
        assert!(bench.shows(&t("s_jk_weitere")), "the box has its title");
        // Without a binding on the button of the lever its row stays away, the axis stays.
        let mut plain = Bench::new(1200.0, Vec::new());
        plain.harness.run();
        assert!(on_grip(&plain, "slider1") && !on_grip(&plain, "button32"));
        assert!(!plain.shows(&t("s_jk_weitere")), "no box without further inputs");
        // The search reaches them, the detail shows them.
        bench.harness.state_mut().0.search = "slider2".into();
        bench.harness.run();
        assert!(among_further(&bench, "slider2") && !among_further(&bench, "hat1_up"), "only what the search found");
        bench.harness.state_mut().0.search = String::new();
        bench.harness.run();
        let spoken = bench
            .harness
            .query_all_by_role(egui::accesskit::Role::Button)
            .find_map(|node| {
                node.accesskit_node()
                    .label()
                    .filter(|l| l.starts_with(&format!("{}:", controls::input_readable("rotz", Some(Kind::Joystick)))))
            })
            .expect("the row of rotz");
        bench.harness.get_by_label(&spoken).click();
        bench.harness.run();
        assert!(bench.shows(&t("s_tk_editor")), "the detail of a further input leads to the editor");
    }

    #[test]
    fn the_filter_for_doubly_bound_inputs_keeps_only_those_inputs() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::with(1200.0, Vec::new(), two_on_one_key(), StickLost::default());
        bench.harness.run();
        assert_eq!(bench.rows(), 36);
        assert!(bench.spoken_of("button1").contains(&t("s_jk_doppelt_zeile")), "the row says it");
        assert!(!bench.spoken_of("button9").contains(&t("s_jk_doppelt_zeile")), "a single binding does not");
        bench.click(&t("s_jk_doppelt"));
        assert_eq!(bench.rows(), 1, "only the doubly bound input is left");
        assert!(bench.harness.state().0.drawn().iter().all(|(input, _)| *input == "button1"));
        bench.click(&t("s_jk_doppelt"));
        assert_eq!(bench.rows(), 36);
    }

    #[test]
    fn nothing_is_doubly_bound_without_two_actions_on_one_key() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::with(
            1200.0,
            Vec::new(),
            own_of(&[("button1", FIRE, "spaceship_weapons"), ("button2", QUANTUM, "spaceship_quantum")]),
            StickLost::default(),
        );
        bench.harness.run();
        bench.click(&t("s_jk_doppelt"));
        assert_eq!(bench.rows(), 0);
    }

    #[test]
    fn the_search_finds_an_action_a_technical_name_and_a_button() {
        let _language = crate::language_lock();
        language_de();
        let names = names();
        let devices = controls::view(View::All, &[], names.profile());
        let bound = stick_map::bindings(&devices, names.profile(), 1, None);
        let layout = Grip::AlphaPrimeRight.layout();
        let hits = |query: &str| search_hits(&names, layout, &bound, &Learned::new(), query);
        assert_eq!(hits("quanten").into_iter().collect::<Vec<_>>(), ["button9"], "by the name of the action");
        assert_eq!(hits("weapon_fire").into_iter().collect::<Vec<_>>(), ["button1"], "by the technical name");
        assert_eq!(hits("9").into_iter().collect::<Vec<_>>(), ["button9"], "a figure is a button");
        assert!(hits("gibtesnicht").is_empty());
    }

    #[test]
    fn typing_in_the_search_fades_the_rest_and_counts_the_matches() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1200.0, Vec::new());
        bench.harness.run();
        bench.harness.state_mut().0.search = "quanten".into();
        bench.harness.run();
        assert!(bench.shows(&tf("s_jk_suche_treffer", &[("0", Arg::from(1usize))])));
        bench.harness.state_mut().0.search = "gibtesnicht".into();
        bench.harness.run();
        assert!(bench.shows(&t("s_jk_suche_nichts")));
    }

    #[test]
    fn a_modifier_key_stands_in_front_of_the_action() {
        let _language = crate::language_lock();
        language_de();
        let plain = Bound {
            action: FIRE.into(),
            input: "button1".into(),
            mine: true,
            group: "spaceship_weapons".into(),
            area: Area::Combat,
        };
        let with = Bound { input: "rctrl+button1".into(), ..plain.clone() };
        let actions = vec!["Feuern".to_string()];
        assert_eq!(row_words(&[plain], &actions, &[], false), ("Feuern".to_string(), true));
        assert_eq!(row_words(&[], &[], &[], true), (t("s_jk_unbekannt_kurz"), false), "nothing known, not free");
        assert_eq!(row_words(&[], &[], &[], false), (t("s_jk_frei_kurz"), false));
        let (text, strong) = row_words(&[with], &actions, &[], false);
        assert!(strong && text.ends_with("+ Feuern") && text.len() > "+ Feuern".len(), "{text}");
        assert!(!modifier_words("rctrl+button1").is_empty() && modifier_words("button1").is_empty());
    }

    #[test]
    fn what_a_patch_took_away_stands_orange_in_its_box_and_leads_to_the_card() {
        let _language = crate::language_lock();
        language_de();
        let lost = StickLost { total: 3, lines: vec![(1, "button13".into(), QUANTUM.into())], ..StickLost::default() };
        let mut bench = Bench::with(1200.0, Vec::new(), Vec::new(), lost);
        bench.harness.run();
        let said = tf("s_jk_fehlen", &[("0", Arg::from(3usize)), ("1", Arg::from(1usize))]);
        assert!(bench.shows(&said), "the count is the one of the card");
        let spoken = bench.spoken_of("button13");
        assert!(spoken.contains(&tf("s_tk_verloren", &[("0", Arg::from("Quantenantrieb"))])), "{spoken}");
        assert!(!bench.spoken_of("button12").contains("Quantenantrieb"), "no other row names it");
        bench.click(&t("s_bc_titel"));
        assert_eq!(bench.harness.state().1, Some(Act::ShowCarry));
    }

    /// A line of the player in an `actionmap` where the game does not have the action (a patch moved it) is no
    /// free key: its place says that something lies on it that the game does not take.
    #[test]
    fn a_line_the_game_does_not_know_in_its_place_stands_orange_and_never_free() {
        let _language = crate::language_lock();
        language_de();
        let said = tf("s_jk_unbekannt_hover", &[("0", Arg::from("Quantenantrieb"))]);
        let banner = tf("s_jk_unbekannte", &[("0", Arg::from(1usize)), ("1", Arg::from(1usize))]);
        let mut bench =
            Bench::with(1200.0, Vec::new(), own_of(&[("button5", QUANTUM, "spaceship_general")]), StickLost::default());
        bench.harness.run();
        assert!(bench.shows(&said), "the row names the action the game does not know there");
        assert!(bench.shows(&banner), "and the line above the maps counts it");
        let mut right =
            Bench::with(1200.0, Vec::new(), own_of(&[("button5", QUANTUM, "spaceship_quantum")]), StickLost::default());
        right.harness.run();
        assert!(!right.shows(&said) && !right.shows(&banner), "a line in its own place is known");
    }

    #[test]
    fn without_lost_bindings_no_line_about_them_shows() {
        let _language = crate::language_lock();
        language_de();
        let mut bench = Bench::new(1200.0, Vec::new());
        bench.harness.run();
        assert!(!bench.shows(&t("s_bc_titel")));
    }

    #[test]
    fn two_grips_of_both_hands_stand_side_by_side_where_there_is_room() {
        let _language = crate::language_lock();
        language_de();
        let stored = || {
            vec![
                virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
                virpil(2, "LEFT VPC Stick WarBRD-D", "03F33344-0000-0000-0000-504944564944"),
            ]
        };
        let mut wide = Bench::new(2400.0, stored());
        wide.harness.run();
        assert_eq!(wide.rows(), 72, "both maps");
        let rows = wide.harness.state().0.drawn().to_vec();
        let (first, second) = rows.split_at(36);
        let right_of = |rows: &[(&'static str, Rect)]| rows.iter().map(|(_, r)| r.center().x).sum::<f32>() / 36.0;
        assert!(right_of(first) < right_of(second), "the left hand stands left");
        // Too narrow for two side by side: one below the other, never silently one only.
        let mut narrow = Bench::new(700.0, stored());
        narrow.harness.run();
        assert_eq!(narrow.rows(), 72, "both maps");
        let rows = narrow.harness.state().0.drawn().to_vec();
        let (first, second) = rows.split_at(36);
        let down_of = |rows: &[(&'static str, Rect)]| rows.iter().map(|(_, r)| r.center().y).sum::<f32>() / 36.0;
        assert!(down_of(first) + 200.0 < down_of(second), "the second map stands below the first");
        // One device shows one map, large, however wide the window is; the choice is kept.
        wide.click("js1 · RIGHT VPC Stick WarBRD-D");
        assert_eq!(wide.rows(), 36, "js1 only");
        wide.harness.state_mut().0.target = None;
        wide.harness.run();
        assert_eq!(wide.rows(), 36, "the choice is read back from the settings");
        wide.click(&t("s_jk_beide"));
        assert_eq!(wide.rows(), 72, "both again");
        // Two grips of one hand stand side by side as well, each with the grip of its device.
        let mut same = Bench::new(
            2400.0,
            vec![
                virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
                virpil(2, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
            ],
        );
        same.harness.run();
        assert_eq!(same.rows(), 72);
        // Each grip row says which device it is for.
        let of = |bench: &Bench, number: i64| {
            bench.shows(&tf(
                "s_jk_griff_von",
                &[("0", Arg::from(format!("js{number} · RIGHT VPC Stick WarBRD-D").as_str()))],
            ))
        };
        assert!(of(&same, 1) && of(&same, 2));
        wide.click(&t("s_jk_tauschen"));
        assert_eq!(wide.harness.state().1, Some(Act::SwapSticks), "the swapping lives on the first tab");
    }

    /// With three devices "both sticks" means the two sticks; pedals of another make show as a device of their own,
    /// as a list.
    #[test]
    fn with_pedals_next_to_two_sticks_both_means_the_sticks_and_the_pedals_are_a_list() {
        let _language = crate::language_lock();
        language_de();
        let stored = vec![
            virpil(1, "RIGHT VPC Stick WarBRD-D", "43F43344-0000-0000-0000-504944564944"),
            virpil(2, "LEFT VPC Stick WarBRD-D", "03F33344-0000-0000-0000-504944564944"),
            virpil(3, "Pedals of another make", "0762231D-0000-0000-0000-504944564944"),
        ];
        let mut bench = Bench::new(2400.0, stored);
        bench.harness.run();
        assert_eq!(bench.rows(), 72, "the two sticks are drawn, the pedals are not");
        assert!(bench.shows(&t("s_jk_ohne_bild")), "the pedals are listed where there is a map");
        bench.click(&t("s_jk_beide_sticks"));
        assert_eq!(bench.rows(), 72, "both means the two sticks");
        assert!(!bench.shows(&t("s_jk_ohne_bild")));
        bench.click("js3 · Pedals of another make");
        assert_eq!(bench.rows(), 0, "pedals of another make are no grip");
        assert!(bench.shows(&t("s_jk_ohne_bild")));
    }

    /// The saved picture holds the words of the rows and no name of a device or a path.
    #[test]
    fn the_picture_to_print_holds_the_rows_and_no_name_of_a_device() {
        let _language = crate::language_lock();
        language_de();
        let names = names();
        let devices = controls::view(View::All, &[], names.profile());
        let bound = stick_map::bindings(&devices, names.profile(), 1, None);
        let board = Board {
            stick: Stick {
                number: 1,
                name: "GEHEIMER STICK".into(),
                id: "43F43344-0000-0000-0000-504944564944".into(),
            },
            grip: Some(Grip::AlphaPrimeRight),
            bound,
            doubles: BTreeSet::new(),
            hits: None,
            extras: Vec::new(),
            extra_hits: None,
            unknown: false,
            learned: Learned::new(),
            teaching: false,
        };
        let state = StickMapState::default();
        let scheme = versekit_core::theme::by_id("original").expect("scheme exists");
        let sheet = print_sheet(&state, scheme, &board, &names, &StickLost::default(), "Titel".into());
        let rows: Vec<&PrintRow> = sheet.boxes.iter().flat_map(|b| b.rows.iter()).collect();
        assert_eq!(rows.len(), 36);
        assert!(rows.iter().any(|r| r.action == "Feuern" && r.label == "1" && r.tint.is_some()));
        let all: String =
            rows.iter().map(|r| format!("{}|{}|{}", r.label, r.motion, r.action)).collect::<Vec<_>>().join(";");
        assert!(!all.contains("GEHEIM") && !sheet.title.contains("GEHEIM") && !all.contains("VerseKit-"), "{all}");
        let picture = crate::stick_map_print::render(&[sheet], "Meine Karte", "Fuß");
        assert!(picture.width() <= crate::stick_map_print::WIDE + 2 && picture.height() > 400);
    }

    #[test]
    fn the_button_saves_the_picture_into_the_file_the_player_chose() {
        let _language = crate::language_lock();
        language_de();
        crate::file_dialog::stand_in::start();
        let mut bench = Bench::new(1200.0, Vec::new());
        bench.harness.run();
        bench.click(&t("s_jk_speichern"));
        assert_eq!(crate::file_dialog::stand_in::stop(), vec!["save"]);
        let file = bench._dir.0.join("karte.png");
        bench.harness.state_mut().0.saving = Some(Pending::answered(Some(file.to_string_lossy().into_owned())));
        // The picture is drawn on another thread: under load it takes longer than a short wait, and a file that
        // exists is not yet a file that is written.
        for _ in 0..1200 {
            bench.harness.run();
            if file.exists() && bench.harness.state().0.job.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        bench.harness.run();
        assert!(bench.harness.state().0.job.is_none(), "the picture is written before it is read");
        let picture = image::open(&file).expect("the picture was written");
        assert!(picture.width() > 800 && picture.height() > 400);
        assert!(bench.shows(&tf("s_jk_gespeichert", &[("0", Arg::from("karte.png"))])), "the player is told");
    }

    fn language_de() {
        versekit_core::language::set_thread_language(Choice::De);
    }
}
