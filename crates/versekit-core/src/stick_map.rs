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

//! The stick map: what each button, hat and axis of a joystick does, drawn as a picture of the grip with a box for
//! each control and a line to its place on the grip. This part knows the grips (where each control sits, which
//! input of the game it sends) and works out what lies on each input; the page draws it.
//!
//! The bindings are those of the editor: the own `actionmap.xml` alone, or joined with the factory setting
//! ([`crate::controls::view`]). The map only reads.
//!
//! A grip sits on a base, and the base is what the system reports (`VPC Stick WarBRD-D`), not the grip: the player
//! names the grip once. A Virpil device is told by the vendor number `3344` in its id.
//!
//! The button numbers were checked against the game and the software of Virpil. The place where each line meets the
//! picture was read off the picture of the grip (see `ui/src/stick_map_page.rs` for the test that keeps each place on
//! the grip); all places are in points of a page 842.4 wide and 595.68 high.

use std::collections::BTreeMap;

use crate::controls::{Devices, Profile, Source};
use crate::key_map::Scene;

pub mod learned;

/// The vendor number of Virpil in the id of a device, as the game writes it (`43F43344-…`: product, then vendor).
pub const VIRPIL_VENDOR: &str = "3344";

/// The vendor number in an id of the game (`{43F43344-0000-…}` or `43F43344-0000-…`), in capitals.
pub fn vendor_of(id: &str) -> Option<String> {
    let bare = id.trim().trim_start_matches('{');
    let head = bare.split('-').next()?;
    (head.len() == 8 && head.chars().all(|c| c.is_ascii_hexdigit())).then(|| head[4..].to_ascii_uppercase())
}

/// Whether the id names a device of Virpil.
pub fn is_virpil(id: &str) -> bool {
    vendor_of(id).as_deref() == Some(VIRPIL_VENDOR)
}

/// The product number of the Virpil ACE Flight Pedals in the id of a device.
pub const ACE_PEDALS_PRODUCT: &str = "01F8";

/// The product number in an id of the game (`{01F83344-0000-…}`), in capitals.
pub fn product_of(id: &str) -> Option<String> {
    let bare = id.trim().trim_start_matches('{');
    let head = bare.split('-').next()?;
    (head.len() == 8 && head.chars().all(|c| c.is_ascii_hexdigit())).then(|| head[..4].to_ascii_uppercase())
}

/// Whether the id names the Virpil ACE Flight Pedals: the vendor of Virpil and the product of the pedals. Other
/// pedals, also those of Virpil, are not known to wear this picture.
pub fn is_ace_pedals(id: &str) -> bool {
    is_virpil(id) && product_of(id).as_deref() == Some(ACE_PEDALS_PRODUCT)
}

/// The vendor number of Thrustmaster in the id of a device.
pub const THRUSTMASTER_VENDOR: &str = "044F";

/// The grip of a Thrustmaster SOL-R 2 a device is: the stick tells itself `Sol-R [L] Flightstick` or
/// `Sol-R [R] Flightstick` after the switch under its base, so the side comes from the name and the player is not
/// asked. An id that names another vendor than Thrustmaster is no SOL-R 2; an id without a vendor (a binding file
/// that carries none) is taken by its name.
pub fn sol_r_grip(name: &str, id: &str) -> Option<Grip> {
    if vendor_of(id).is_some_and(|vendor| vendor != THRUSTMASTER_VENDOR) {
        return None;
    }
    let name = name.to_ascii_uppercase();
    if !name.contains("SOL-R") {
        return None;
    }
    match (name.contains("[L]"), name.contains("[R]")) {
        (true, false) => Some(Grip::SolRLeft),
        (false, true) => Some(Grip::SolRRight),
        _ => None,
    }
}

/// Whether the name of a device names pedals (a rudder or foot pedals), whatever the make.
pub fn is_pedals(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    ["RUDDER", "PEDAL"].iter().any(|word| name.contains(word))
}

/// Whether the name of a device names a stick: pedals, a throttle or a panel of buttons carry no grip.
pub fn is_stick(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    !["RUDDER", "PEDAL", "THROTTLE", "PANEL"].iter().any(|word| name.contains(word))
}

/// The width and the height of the page the places are given in, in points.
pub const PAGE: (f32, f32) = (842.4, 595.68);
/// The height of one row of a box, in points of the page.
pub const ROW: f32 = 24.8;
/// The width of the part of a row that holds the name of the action, in points of the page.
pub const FIELD: f32 = 142.0;
/// The width of the part of a row that holds the number and the sign of the control, in points of the page.
pub const LEAD: f32 = 46.0;

/// A grip the map can draw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Grip {
    AlphaPrimeLeft,
    #[default]
    AlphaPrimeRight,
    /// The Virpil ACE Flight Pedals: not a grip but the same kind of map.
    AcePedals,
    /// The Thrustmaster SOL-R 2 stick in left-handed mode: the grip above, the base below it.
    SolRLeft,
    /// The Thrustmaster SOL-R 2 stick in right-handed mode.
    SolRRight,
    /// The Thrustmaster T.16000M with its switch set to the left hand.
    T16000mLeft,
    /// The Thrustmaster T.16000M with its switch set to the right hand.
    T16000mRight,
    /// The Thrustmaster TWCS throttle.
    Twcs,
    /// The stick of the Thrustmaster HOTAS Warthog.
    WarthogStick,
    /// The throttles and the panel of the Thrustmaster HOTAS Warthog.
    WarthogThrottle,
    /// The VKB Gladiator NXT EVO for the right hand.
    GladiatorRight,
    /// The VKB Gladiator NXT EVO for the left hand.
    GladiatorLeft,
    /// The throttle Virpil MongoosT-50CM3; its numbers are taught in, as are those of the devices below.
    MongoostThrottle,
    /// The Logitech X52: the throttle and the stick are one device with two pictures.
    X52,
    /// The stick of the Logitech X56.
    X56Stick,
    /// The throttle of the Logitech X56.
    X56Throttle,
}

/// Which of the pictures of the maps the base of the SOL-R 2 wears (see [`Grip::picture_index`]).
pub const SOL_BASE_PICTURE: usize = 5;
/// Which of the pictures of the maps the stick of the X52 wears.
pub const X52_STICK_PICTURE: usize = 15;
/// Which of the pictures of the maps the finger side of the MongoosT throttle wears.
pub const MONGOOST_SIDE_PICTURE: usize = 18;
/// Which of the pictures of the maps the finger side of the X52 throttle wears.
pub const X52_SIDE_PICTURE: usize = 19;

impl Grip {
    /// Every grip: the grip, the word the setting keeps, the key of its name.
    pub const ALL: [(Grip, &'static str, &'static str); 16] = [
        (Grip::AlphaPrimeLeft, "alpha_prime_l", "s_jk_g_alpha_l"),
        (Grip::AlphaPrimeRight, "alpha_prime_r", "s_jk_g_alpha_r"),
        (Grip::AcePedals, "ace_pedals", "s_jk_g_ace_pedals"),
        (Grip::SolRLeft, "sol_r2_l", "s_jk_g_sol_l"),
        (Grip::SolRRight, "sol_r2_r", "s_jk_g_sol_r"),
        (Grip::T16000mLeft, "t16000m_l", "s_jk_g_t16_l"),
        (Grip::T16000mRight, "t16000m_r", "s_jk_g_t16_r"),
        (Grip::Twcs, "twcs", "s_jk_g_twcs"),
        (Grip::WarthogStick, "warthog_stick", "s_jk_g_warthog_stick"),
        (Grip::WarthogThrottle, "warthog_throttle", "s_jk_g_warthog_throttle"),
        (Grip::GladiatorRight, "gladiator_r", "s_jk_g_gladiator_r"),
        (Grip::GladiatorLeft, "gladiator_l", "s_jk_g_gladiator_l"),
        (Grip::MongoostThrottle, "mongoost_throttle", "s_jk_g_mongoost"),
        (Grip::X52, "x52", "s_jk_g_x52"),
        (Grip::X56Stick, "x56_stick", "s_jk_g_x56_stick"),
        (Grip::X56Throttle, "x56_throttle", "s_jk_g_x56_schub"),
    ];

    /// Whether the map is that of pedals.
    pub fn is_pedals(self) -> bool {
        self == Grip::AcePedals
    }

    /// Whether the map is that of the Virpil Alpha or Alpha Prime.
    pub fn is_alpha(self) -> bool {
        matches!(self, Grip::AlphaPrimeLeft | Grip::AlphaPrimeRight)
    }

    /// Whether the map is that of the Thrustmaster SOL-R 2.
    pub fn is_sol_r(self) -> bool {
        matches!(self, Grip::SolRLeft | Grip::SolRRight)
    }

    /// Whether the numbers of the device are taught in by the player ([`crate::stick_learn`]): its controls carry
    /// slots, not inputs.
    pub fn is_learned(self) -> bool {
        matches!(self, Grip::MongoostThrottle | Grip::X52 | Grip::X56Stick | Grip::X56Throttle)
    }

    /// The picture that lies at [`Layout::base`], by its place among the pictures of the maps.
    pub fn second_picture(self) -> Option<usize> {
        match self {
            Grip::SolRLeft | Grip::SolRRight => Some(SOL_BASE_PICTURE),
            Grip::X52 => Some(X52_STICK_PICTURE),
            Grip::MongoostThrottle => Some(MONGOOST_SIDE_PICTURE),
            _ => None,
        }
    }

    /// The picture that lies at [`Layout::third`], by its place among the pictures of the maps.
    pub fn third_picture(self) -> Option<usize> {
        (self == Grip::X52).then_some(X52_SIDE_PICTURE)
    }

    /// Every picture beside the first: its place among the pictures of the maps and where it lies.
    pub fn more_pictures(self) -> impl Iterator<Item = (usize, (f32, f32, f32, f32))> {
        let layout = self.layout();
        [self.second_picture().zip(layout.base), self.third_picture().zip(layout.third)].into_iter().flatten()
    }

    /// Whether the grip is the one of the right hand (the left grip stands before it where both are shown).
    pub fn is_right_hand(self) -> bool {
        matches!(self, Grip::AlphaPrimeRight | Grip::SolRRight | Grip::T16000mRight | Grip::GladiatorRight)
    }

    /// Whether the map is that of a device besides the Virpil grips, the pedals and the SOL-R 2: one picture each.
    pub fn is_other_picture(self) -> bool {
        matches!(
            self,
            Grip::T16000mLeft
                | Grip::T16000mRight
                | Grip::Twcs
                | Grip::WarthogStick
                | Grip::WarthogThrottle
                | Grip::GladiatorRight
                | Grip::GladiatorLeft
                | Grip::MongoostThrottle
                | Grip::X52
                | Grip::X56Stick
                | Grip::X56Throttle
        )
    }

    /// The size of the picture of the grip in pixels (the base of the SOL-R 2 has [`SOL_BASE_PIXELS`]).
    pub fn picture_pixels(self) -> (u32, u32) {
        match self {
            Grip::AlphaPrimeLeft | Grip::AlphaPrimeRight => PICTURE_PIXELS,
            Grip::AcePedals => PEDALS_PICTURE_PIXELS,
            Grip::SolRLeft | Grip::SolRRight => SOL_GRIP_PIXELS,
            Grip::T16000mLeft => T16000M_LEFT_PIC.pixels,
            Grip::T16000mRight => T16000M_RIGHT_PIC.pixels,
            Grip::Twcs => TWCS_PIC.pixels,
            Grip::WarthogStick => WARTHOG_STICK_PIC.pixels,
            Grip::WarthogThrottle => WARTHOG_THROTTLE_PIC.pixels,
            Grip::GladiatorRight | Grip::GladiatorLeft => GLADIATOR_PIC.pixels,
            Grip::MongoostThrottle => learned::MONGOOST_PIC.pixels,
            Grip::X52 => learned::X52_PIC.pixels,
            Grip::X56Stick => learned::X56_STICK_PIC.pixels,
            Grip::X56Throttle => learned::X56_THROTTLE_PIC.pixels,
        }
    }

    /// Which of the pictures of the maps the grip wears: 0 and 1 the left and the right Alpha, 2 the pedals, 3 and
    /// 4 the left and the right grip of the SOL-R 2 (its base is picture [`SOL_BASE_PICTURE`]), then the T.16000M
    /// for the left hand and for the right hand, the TWCS, the Warthog stick, the Warthog throttle, the Gladiator
    /// for the right hand and for the left hand, the MongoosT throttle, the throttle of the X52 (its stick is picture
    /// [`X52_STICK_PICTURE`]), the stick and the throttle of the X56. Behind them lie the finger sides
    /// ([`MONGOOST_SIDE_PICTURE`], [`X52_SIDE_PICTURE`]).
    pub fn picture_index(self) -> usize {
        match self {
            Grip::AlphaPrimeLeft => 0,
            Grip::AlphaPrimeRight => 1,
            Grip::AcePedals => 2,
            Grip::SolRLeft => 3,
            Grip::SolRRight => 4,
            Grip::T16000mLeft => 6,
            Grip::T16000mRight => 7,
            Grip::Twcs => 8,
            Grip::WarthogStick => 9,
            Grip::WarthogThrottle => 10,
            Grip::GladiatorRight => 11,
            Grip::GladiatorLeft => 12,
            Grip::MongoostThrottle => 13,
            Grip::X52 => 14,
            Grip::X56Stick => 16,
            Grip::X56Throttle => 17,
        }
    }

    /// The words of the choice of this grip: the key of the name on its button and the key of its hover text.
    pub fn choice_keys(self) -> (&'static str, &'static str) {
        match self {
            Grip::AlphaPrimeLeft => ("s_jk_g_links", "s_jk_g_links_h"),
            Grip::AlphaPrimeRight => ("s_jk_g_rechts", "s_jk_g_rechts_h"),
            Grip::SolRLeft => ("s_jk_g_links", "s_jk_g_sol_links_h"),
            Grip::SolRRight => ("s_jk_g_rechts", "s_jk_g_sol_rechts_h"),
            Grip::T16000mLeft => ("s_jk_g_links", "s_jk_g_t16_links_h"),
            Grip::T16000mRight => ("s_jk_g_rechts", "s_jk_g_t16_rechts_h"),
            Grip::AcePedals => ("s_jk_g_ace_pedals", "s_jk_g_ace_pedals_h"),
            Grip::Twcs => ("s_jk_g_twcs", "s_jk_g_twcs_h"),
            Grip::WarthogStick => ("s_jk_g_warthog_stick", "s_jk_g_warthog_stick_h"),
            Grip::WarthogThrottle => ("s_jk_g_warthog_throttle", "s_jk_g_warthog_throttle_h"),
            Grip::GladiatorRight => ("s_jk_g_gladiator_r", "s_jk_g_gladiator_r_h"),
            Grip::GladiatorLeft => ("s_jk_g_gladiator_l", "s_jk_g_gladiator_l_h"),
            Grip::MongoostThrottle => ("s_jk_g_mongoost", "s_jk_g_mongoost_h"),
            Grip::X52 => ("s_jk_g_x52", "s_jk_g_x52_h"),
            Grip::X56Stick => ("s_jk_g_x56_stick", "s_jk_g_x56_stick_h"),
            Grip::X56Throttle => ("s_jk_g_x56_schub", "s_jk_g_x56_schub_h"),
        }
    }

    /// The key of the name of the model the picture shows, said after the choice.
    pub fn model_key(self) -> &'static str {
        match self {
            Grip::SolRLeft | Grip::SolRRight => "s_jk_g_modell_sol",
            Grip::T16000mLeft | Grip::T16000mRight => "s_jk_g_modell_t16",
            Grip::Twcs => "s_jk_g_modell_twcs",
            Grip::WarthogStick => "s_jk_g_modell_warthog_stick",
            Grip::WarthogThrottle => "s_jk_g_modell_warthog_throttle",
            Grip::GladiatorRight | Grip::GladiatorLeft => "s_jk_g_modell_gladiator",
            Grip::MongoostThrottle => "s_jk_g_modell_mongoost",
            Grip::X52 => "s_jk_g_modell_x52",
            Grip::X56Stick | Grip::X56Throttle => "s_jk_g_modell_x56",
            Grip::AlphaPrimeLeft | Grip::AlphaPrimeRight | Grip::AcePedals => "s_jk_g_modell",
        }
    }

    /// The key of the hint that says where the numbers of the picture come from and that no owner confirmed them
    /// yet (`None` for the grips whose numbers an owner checked at the device).
    pub fn numbers_hint_key(self) -> Option<&'static str> {
        match self {
            Grip::SolRLeft | Grip::SolRRight => Some("s_jk_g_sol_hinweis"),
            Grip::GladiatorRight | Grip::GladiatorLeft => Some("s_jk_g_hinweis_vkb"),
            Grip::T16000mLeft | Grip::T16000mRight | Grip::Twcs | Grip::WarthogStick | Grip::WarthogThrottle => {
                Some("s_jk_g_hinweis_handbuch")
            }
            Grip::MongoostThrottle | Grip::X52 | Grip::X56Stick | Grip::X56Throttle => Some("s_jk_g_hinweis_anlernen"),
            Grip::AlphaPrimeLeft | Grip::AlphaPrimeRight | Grip::AcePedals => None,
        }
    }

    /// The table of the hat of the grip that the stick sends as a point of view from the factory on, by button.
    fn pov_table(self) -> Option<&'static [(&'static str, &'static str)]> {
        match self {
            Grip::SolRRight => Some(&SOL_POV_RIGHT),
            Grip::SolRLeft => Some(&SOL_POV_LEFT),
            Grip::WarthogThrottle => Some(&WARTHOG_POV),
            _ => None,
        }
    }

    /// The input the hat of the grip gives where the stick sends it as a point of view (`hat1_up`) in place of
    /// the buttons it gives otherwise (`button42`): by the button, `None` for any other. The SOL-R 2 sends the
    /// hat nearer to its own side as the point of view from the factory on: the right hat of the right stick, the
    /// left hat of the left stick; the hat of the Warthog throttle is one too.
    pub fn pov_input(self, button: &str) -> Option<&'static str> {
        let table = self.pov_table()?;
        table.iter().find(|(known, _)| *known == button).map(|(_, hat)| *hat)
    }

    /// The button a point-of-view input stands for on the grip (`hat1_up` on the right SOL-R 2 is `button42`).
    pub fn pov_button(self, hat: &str) -> Option<&'static str> {
        let table = self.pov_table()?;
        table.iter().find(|(_, known)| *known == hat).map(|(button, _)| *button)
    }

    /// Puts what lies on a point-of-view input where the buttons of the hat are: both ways to write the same
    /// direction land in one box. An action on both stays once.
    pub fn merge_pov(self, bound: &mut BTreeMap<String, Vec<Bound>>) {
        let hats: Vec<String> = bound.keys().filter(|input| self.pov_button(input).is_some()).cloned().collect();
        for hat in hats {
            let (Some(button), Some(moved)) = (self.pov_button(&hat), bound.remove(&hat)) else { continue };
            let on = bound.entry(button.to_string()).or_default();
            for one in moved {
                match on.iter_mut().find(|known| known.action == one.action) {
                    Some(known) => {
                        if rank(one.area) < rank(known.area) {
                            *known = one;
                        }
                    }
                    None => on.push(one),
                }
            }
            on.sort_by_key(|bound| rank(bound.area));
        }
    }

    /// The word the setting keeps.
    pub fn word(self) -> &'static str {
        Grip::ALL.iter().find(|(grip, ..)| *grip == self).map_or("", |(_, word, _)| word)
    }

    /// The grip a word of the setting names.
    pub fn from_word(word: &str) -> Option<Grip> {
        Grip::ALL.iter().find(|(_, known, _)| *known == word).map(|(grip, ..)| *grip)
    }

    /// The key of the name of the grip.
    pub fn name_key(self) -> &'static str {
        Grip::ALL.iter().find(|(grip, ..)| *grip == self).map_or("", |(.., key)| key)
    }

    /// The grip a name of the base suggests: Virpil names the bases of a pair `LEFT …` and `RIGHT …` (or `L-…`,
    /// `R-…`). Only a guess: the player confirms it. A throttle or pedals wear no grip, whatever their name begins
    /// with (`L-VPC Throttle MT-50CM3`).
    pub fn guess(base: &str) -> Option<Grip> {
        if !is_stick(base) {
            return None;
        }
        let name = base.trim().to_ascii_uppercase();
        if name.starts_with("LEFT") || name.starts_with("L-") {
            Some(Grip::AlphaPrimeLeft)
        } else if name.starts_with("RIGHT") || name.starts_with("R-") {
            Some(Grip::AlphaPrimeRight)
        } else {
            None
        }
    }

    /// Where the controls of the grip sit.
    pub fn layout(self) -> &'static Layout {
        match self {
            Grip::AlphaPrimeLeft => &ALPHA_PRIME_LEFT,
            Grip::AlphaPrimeRight => &ALPHA_PRIME_RIGHT,
            Grip::AcePedals => &ACE_PEDALS,
            Grip::SolRLeft => &SOL_R_LEFT,
            Grip::SolRRight => &SOL_R_RIGHT,
            Grip::T16000mLeft => &T16000M_LEFT,
            Grip::T16000mRight => &T16000M_RIGHT,
            Grip::Twcs => &TWCS_LAYOUT,
            Grip::WarthogStick => &WARTHOG_STICK_LAYOUT,
            Grip::WarthogThrottle => &WARTHOG_THROTTLE_LAYOUT,
            Grip::GladiatorRight => &GLADIATOR_LAYOUT,
            Grip::GladiatorLeft => &GLADIATOR_LEFT_LAYOUT,
            Grip::MongoostThrottle => &learned::MONGOOST,
            Grip::X52 => &learned::X52,
            Grip::X56Stick => &learned::X56_STICK,
            Grip::X56Throttle => &learned::X56_THROTTLE,
        }
    }

    /// The grips the player may name for a device: the two sides where a device has two (the SOL-R 2 tells its side
    /// itself and is offered both for a wrong guess, the T.16000M has a switch for the hand), the one picture of a
    /// device known by its name, else the grips of Virpil.
    pub fn offered(name: &str, id: &str) -> &'static [Grip] {
        const SOL: [Grip; 2] = [Grip::SolRLeft, Grip::SolRRight];
        const T16: [Grip; 2] = [Grip::T16000mLeft, Grip::T16000mRight];
        const VIRPIL: [Grip; 2] = [Grip::AlphaPrimeLeft, Grip::AlphaPrimeRight];
        const TWCS: [Grip; 1] = [Grip::Twcs];
        const WARTHOG_STICK: [Grip; 1] = [Grip::WarthogStick];
        const WARTHOG_THROTTLE: [Grip; 1] = [Grip::WarthogThrottle];
        const GLADIATOR: [Grip; 1] = [Grip::GladiatorRight];
        const GLADIATOR_LEFT: [Grip; 1] = [Grip::GladiatorLeft];
        const MONGOOST: [Grip; 1] = [Grip::MongoostThrottle];
        const MONGOOST_OR_ALPHA: [Grip; 3] = [Grip::AlphaPrimeLeft, Grip::AlphaPrimeRight, Grip::MongoostThrottle];
        const X52: [Grip; 1] = [Grip::X52];
        const X56: [Grip; 2] = [Grip::X56Stick, Grip::X56Throttle];
        if sol_r_grip(name, id).is_some() {
            return &SOL;
        }
        if is_t16000m(name, id) {
            return &T16;
        }
        match known_grip(name, id) {
            Some(Grip::Twcs) => &TWCS,
            Some(Grip::WarthogStick) => &WARTHOG_STICK,
            Some(Grip::WarthogThrottle) => &WARTHOG_THROTTLE,
            Some(Grip::GladiatorRight) => &GLADIATOR,
            Some(Grip::GladiatorLeft) => &GLADIATOR_LEFT,
            Some(Grip::MongoostThrottle) => &MONGOOST,
            Some(Grip::X52) => &X52,
            Some(Grip::X56Stick | Grip::X56Throttle) => &X56,
            _ if is_x52(name, id) => &X52,
            _ if is_x56(name, id) => &X56,
            // `MongoosT-50CM3` is the name of a base for a stick and of a throttle.
            _ if is_virpil(id) && is_stick(name) && name.to_ascii_uppercase().contains("MONGOOST") => {
                &MONGOOST_OR_ALPHA
            }
            _ => &VIRPIL,
        }
    }
}

/// The vendor number of VKB in the id of a device.
pub const VKB_VENDOR: &str = "231D";

/// The vendor numbers an X52 or X56 may carry: Saitek, Mad Catz, Logitech.
pub const SAITEK_VENDORS: [&str; 3] = ["06A3", "0738", "046D"];

/// Whether the device is an X52 of Saitek or Logitech, the plain one or the Pro.
fn is_x52(name: &str, id: &str) -> bool {
    SAITEK_VENDORS.iter().any(|vendor| vendor_fits(id, vendor)) && name.to_ascii_uppercase().contains("X52")
}

/// Whether the device is a part of an X56 of Saitek or Logitech (`Saitek Pro Flight X-56 Rhino Stick`).
fn is_x56(name: &str, id: &str) -> bool {
    let name = name.to_ascii_uppercase();
    SAITEK_VENDORS.iter().any(|vendor| vendor_fits(id, vendor)) && (name.contains("X-56") || name.contains("X56"))
}

/// Whether the id is without a vendor (a binding file that carries none) or names `vendor`.
fn vendor_fits(id: &str, vendor: &str) -> bool {
    vendor_of(id).is_none_or(|known| known == vendor)
}

/// Whether the device is a Thrustmaster T.16000M: the stick tells itself `T.16000M`. Its hand cannot be read from
/// the device, the player names it with the switch under the base.
pub fn is_t16000m(name: &str, id: &str) -> bool {
    let name = name.to_ascii_uppercase();
    vendor_fits(id, THRUSTMASTER_VENDOR) && (name.contains("T.16000M") || name.contains("T16000M"))
}

/// The grip of a device that has one picture only and is told by its name: the TWCS throttle, the stick and the
/// throttles of the Warthog (`Joystick - HOTAS Warthog`, `Throttle - HOTAS Warthog`) and the VKB Gladiator, whose
/// hand is in its name (`VKBsim Gladiator NXT EVO R`, `… L`), the throttle MongoosT-50CM3 of Virpil (`L-VPC Throttle
/// MT-50CM3`), the X52 and the two parts of the X56. A device of another vendor than the one the name says, a
/// Gladiator that names no hand, an X52 Pro (its base has other controls) or another throttle of Virpil is none of
/// them.
pub fn known_grip(name: &str, id: &str) -> Option<Grip> {
    let upper = name.to_ascii_uppercase();
    if upper.contains("TWCS") {
        return vendor_fits(id, THRUSTMASTER_VENDOR).then_some(Grip::Twcs);
    }
    if upper.contains("WARTHOG") {
        if !vendor_fits(id, THRUSTMASTER_VENDOR) {
            return None;
        }
        return Some(if upper.contains("THROTTLE") { Grip::WarthogThrottle } else { Grip::WarthogStick });
    }
    if upper.contains("GLADIATOR") && vendor_fits(id, VKB_VENDOR) {
        // The side is a word of its own in the name: `… EVO R`, `… EVO L SCG`.
        let words: Vec<&str> = upper.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        return match (words.contains(&"L"), words.contains(&"R")) {
            (true, false) => Some(Grip::GladiatorLeft),
            (false, true) => Some(Grip::GladiatorRight),
            _ => None,
        };
    }
    if is_virpil(id) && upper.contains("THROTTLE") && upper.contains("50CM3") {
        return Some(Grip::MongoostThrottle);
    }
    if is_x52(name, id) {
        return (!upper.contains("PRO")).then_some(Grip::X52);
    }
    if is_x56(name, id) {
        return match (upper.contains("THROTTLE"), upper.contains("STICK")) {
            (true, false) => Some(Grip::X56Throttle),
            (false, true) => Some(Grip::X56Stick),
            _ => None,
        };
    }
    None
}

/// The buttons of the right hat of the SOL-R 2 and the direction of the point of view each one stands for.
const SOL_POV_RIGHT: [(&str, &str); 4] =
    [("button42", "hat1_up"), ("button44", "hat1_down"), ("button41", "hat1_left"), ("button43", "hat1_right")];
/// The buttons of the left hat of the SOL-R 2 and the direction of the point of view each one stands for.
const SOL_POV_LEFT: [(&str, &str); 4] =
    [("button32", "hat1_up"), ("button34", "hat1_down"), ("button31", "hat1_left"), ("button33", "hat1_right")];

/// The buttons of the hat of the Warthog throttle and the direction of the point of view each one stands for (the
/// hat is one from the factory on; the button 2 is its press).
const WARTHOG_POV: [(&str, &str); 4] =
    [("button3", "hat1_up"), ("button5", "hat1_down"), ("button6", "hat1_left"), ("button4", "hat1_right")];

/// What a control does when it is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Motion {
    Press,
    Up,
    Down,
    Left,
    Right,
    /// An axis left and right.
    Horizontal,
    /// An axis forward and back.
    Vertical,
    /// The grip turned about its own axis.
    Twist,
    /// The first stage of the flip trigger.
    Stage1,
    /// The second stage of the flip trigger.
    Stage2,
    /// The rear trigger in its front position.
    Forward,
    /// The rear trigger in its back position.
    Back,
    /// The wheel turned up.
    WheelUp,
    /// The wheel turned down.
    WheelDown,
    /// A second button of the control.
    Second,
    /// The lever pulled toward the grip.
    Pull,
    /// A foot pedal pressed down.
    Tread,
    /// A knob turned to the left.
    TurnLeft,
    /// A knob turned to the right.
    TurnRight,
    /// The positions of a rotary switch.
    Position1,
    Position2,
    Position3,
    Position4,
    Position5,
}

impl Motion {
    /// The key of the word for the motion.
    pub fn text_key(self) -> &'static str {
        match self {
            Motion::Press => "s_jk_m_druecken",
            Motion::Up => "s_jk_m_oben",
            Motion::Down => "s_jk_m_unten",
            Motion::Left => "s_jk_m_links",
            Motion::Right => "s_jk_m_rechts",
            Motion::Horizontal => "s_jk_m_quer",
            Motion::Vertical => "s_jk_m_laengs",
            Motion::Twist => "s_jk_m_drehen",
            Motion::Stage1 => "s_jk_m_stufe1",
            Motion::Stage2 => "s_jk_m_stufe2",
            Motion::Forward => "s_jk_m_vorn",
            Motion::Back => "s_jk_m_hinten",
            Motion::WheelUp => "s_jk_m_rad_hoch",
            Motion::WheelDown => "s_jk_m_rad_runter",
            Motion::Second => "s_jk_m_zweite",
            Motion::Pull => "s_jk_m_ziehen",
            Motion::Tread => "s_jk_m_treten",
            Motion::TurnLeft => "s_jk_m_drehen_links",
            Motion::TurnRight => "s_jk_m_drehen_rechts",
            Motion::Position1 => "s_jk_m_stellung1",
            Motion::Position2 => "s_jk_m_stellung2",
            Motion::Position3 => "s_jk_m_stellung3",
            Motion::Position4 => "s_jk_m_stellung4",
            Motion::Position5 => "s_jk_m_stellung5",
        }
    }

    /// The Lucide icon of the motion; a trigger points toward the grip, which lies right of a left-hand grip.
    pub fn icon(self, left_hand: bool) -> &'static str {
        match self {
            Motion::Press => "circle-dot",
            Motion::Up => "arrow-up",
            Motion::Down => "arrow-down",
            Motion::Left => "arrow-left",
            Motion::Right => "arrow-right",
            Motion::Horizontal => "move-horizontal",
            Motion::Vertical => "move-vertical",
            Motion::Twist => "rotate-cw",
            Motion::Stage1 if left_hand => "chevron-right",
            Motion::Stage1 => "chevron-left",
            Motion::Stage2 if left_hand => "chevrons-right",
            Motion::Stage2 => "chevrons-left",
            // The front of a left-hand grip points left, that of a right-hand grip right.
            Motion::Forward if left_hand => "arrow-left-to-line",
            Motion::Forward => "arrow-right-to-line",
            Motion::Back if left_hand => "arrow-right-to-line",
            Motion::Back => "arrow-left-to-line",
            Motion::WheelUp => "chevrons-up",
            Motion::WheelDown => "chevrons-down",
            Motion::Second => "circle-dot-dashed",
            // The lever of a left-hand grip lies right of it, the one of a right-hand grip left.
            Motion::Pull if left_hand => "arrow-big-right",
            Motion::Pull => "arrow-big-left",
            Motion::Tread => "chevrons-down",
            Motion::TurnLeft => "rotate-ccw",
            Motion::TurnRight => "rotate-cw",
            Motion::Position1 | Motion::Position2 | Motion::Position3 | Motion::Position4 | Motion::Position5 => {
                "circle-dot"
            }
        }
    }
}

/// The kind of a control on the grip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    Button,
    Hat,
    MiniStick,
    Rocker,
    Wheel,
    /// The flip trigger at the front, two stages (buttons 1 and 2).
    Flap,
    /// The trigger behind the flip trigger, two positions (buttons 4 and 5).
    Rear,
    Lever,
    Axes,
    /// The left foot pedal.
    PedalLeft,
    /// The right foot pedal.
    PedalRight,
    /// The rudder: both pedals against each other.
    Rudder,
    /// A trigger of the SOL-R 2 grip, two inputs whose meaning (two stages or two directions) is not known.
    Trigger,
    /// The short lever at the front of the SOL-R 2 grip, two inputs of the same kind.
    FrontLever,
    /// A toggle switch on the base: the upper and the lower position.
    Toggle,
    /// A rotary knob on the base that is turned and pressed.
    Knob,
    /// The rotary switch on the base with four positions.
    Selector,
    /// The slider on the base.
    Slider,
    /// A throttle lever.
    Throttle,
    /// The control for the little finger: a button or a lever at the foot of the grip.
    Pinkie,
    /// A lever on the base beside the throttles.
    HandLever,
}

impl Element {
    /// The key of the name of the kind.
    pub fn text_key(self) -> &'static str {
        match self {
            Element::Trigger => "s_jk_e_abzug",
            Element::FrontLever => "s_jk_e_hebel_vorn",
            Element::Toggle => "s_jk_e_kippschalter",
            Element::Knob => "s_jk_e_drehknopf",
            Element::Selector => "s_jk_e_drehschalter",
            Element::Slider => "s_jk_e_schieber",
            Element::Throttle => "s_jk_e_schubhebel",
            Element::Pinkie => "s_jk_e_kleiner_finger",
            Element::HandLever => "s_jk_e_handhebel",
            Element::Button => "s_jk_e_knopf",
            Element::Hat => "s_jk_e_hat",
            Element::MiniStick => "s_jk_e_ministick",
            Element::Rocker => "s_jk_e_wippe",
            Element::Wheel => "s_jk_e_rad",
            Element::Flap => "s_jk_e_klappabzug",
            Element::Rear => "s_jk_e_abzug_hinten",
            Element::Lever => "s_jk_e_hebel",
            Element::Axes => "s_jk_e_achsen",
            Element::PedalLeft => "s_jk_e_pedal_links",
            Element::PedalRight => "s_jk_e_pedal_rechts",
            Element::Rudder => "s_jk_e_ruder",
        }
    }
}

/// One input of a control: the input as the game names it (`button8`, `x`) or, where the numbers are taught in, its
/// slot (`@mt_kipp1_oben`), the label of the template, the motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Control {
    pub input: &'static str,
    pub label: &'static str,
    pub motion: Motion,
    /// The row shows only where something lies on the input (a second way to use the same part).
    pub only_bound: bool,
}

/// A control of the grip with its box: where the line meets the grip, the top left corner of the field of the
/// names, the inputs top down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    pub element: Element,
    pub anchor: (f32, f32),
    pub field: (f32, f32),
    pub controls: &'static [Control],
    /// For a block of buttons that are close together: where each one lies, so that its number stands on it. The
    /// line of the group then ends in the middle of the block.
    pub marks: &'static [Mark],
}

impl Group {
    /// The places of the buttons of the group: the marks, or the anchor when the group has none.
    pub fn places(&self) -> Vec<(f32, f32)> {
        if self.marks.is_empty() { vec![self.anchor] } else { self.marks.iter().map(|mark| mark.at).collect() }
    }
}

/// The place of one button of a block, on the page: its input says which control of the group it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub input: &'static str,
    pub at: (f32, f32),
}

/// The controls of a grip and where its picture lies, in points of [`PAGE`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Left, top, right, bottom of the picture.
    pub picture: (f32, f32, f32, f32),
    /// Left, top, right, bottom of a second picture beside or under the first (the base of the SOL-R 2, the stick of
    /// the X52), if there is one ([`Grip::second_picture`]).
    pub base: Option<(f32, f32, f32, f32)>,
    /// Left, top, right, bottom of a third picture (the finger side of the X52 throttle), if there is one
    /// ([`Grip::third_picture`]).
    pub third: Option<(f32, f32, f32, f32)>,
    /// The number and the sign stand right of the name (the boxes of a left-hand grip face the grip that way).
    pub left_hand: bool,
    pub groups: &'static [Group],
}

impl Layout {
    /// Left, top, right, bottom of the box of `group` with `rows` rows.
    pub fn box_of(&self, group: &Group, rows: usize) -> (f32, f32, f32, f32) {
        let (x, y) = group.field;
        let left = if self.left_hand { x } else { x - LEAD };
        (left, y, left + FIELD + LEAD, y + ROW * rows as f32)
    }

    /// Left, top, right, bottom of everything the map draws with all rows shown.
    pub fn extent(&self) -> (f32, f32, f32, f32) {
        let mut out = self.picture;
        for base in [self.base, self.third].into_iter().flatten() {
            out = (out.0.min(base.0), out.1.min(base.1), out.2.max(base.2), out.3.max(base.3));
        }
        for group in self.groups {
            let (l, t, r, b) = self.box_of(group, group.controls.len());
            out = (out.0.min(l), out.1.min(t), out.2.max(r), out.3.max(b));
        }
        out
    }

    /// Every input of the grip.
    pub fn inputs(&self) -> impl Iterator<Item = &'static Control> + '_ {
        self.groups.iter().flat_map(|group| group.controls.iter())
    }
}

/// Where a line from `anchor` meets a box (left, top, right, bottom): the side that faces the anchor, as near to it
/// as the side allows.
pub fn line_end(anchor: (f32, f32), r#box: (f32, f32, f32, f32)) -> (f32, f32) {
    let (left, top, right, bottom) = r#box;
    let (x, y) = anchor;
    if x < left {
        (left, y.clamp(top, bottom))
    } else if x > right {
        (right, y.clamp(top, bottom))
    } else if y < top {
        (x, top)
    } else {
        (x, bottom)
    }
}

const fn c(input: &'static str, label: &'static str, motion: Motion) -> Control {
    Control { input, label, motion, only_bound: false }
}

/// A control whose row shows only where something lies on it.
const fn only_bound(input: &'static str, label: &'static str, motion: Motion) -> Control {
    Control { input, label, motion, only_bound: true }
}

use Motion::*;

const HAT_TOP_R: [Control; 5] = [
    c("button8", "8", Press),
    c("button9", "9", Up),
    c("button12", "12", Right),
    c("button11", "11", Down),
    c("button10", "10", Left),
];
const HAT_TOP_L: [Control; 5] = [
    c("button8", "8", Press),
    c("button9", "9", Up),
    c("button12", "12", Left),
    c("button11", "11", Down),
    c("button10", "10", Right),
];
const HAT_THUMB_R: [Control; 5] = [
    c("button14", "14", Press),
    c("button15", "15", Up),
    c("button18", "18", Right),
    c("button17", "17", Down),
    c("button16", "16", Left),
];
const HAT_THUMB_L: [Control; 5] = [
    c("button14", "14", Press),
    c("button15", "15", Up),
    c("button18", "18", Left),
    c("button17", "17", Down),
    c("button16", "16", Right),
];
const HAT_LOW_R: [Control; 5] = [
    c("button23", "23", Press),
    c("button24", "24", Up),
    c("button27", "27", Right),
    c("button26", "26", Down),
    c("button25", "25", Left),
];
const HAT_LOW_L: [Control; 5] = [
    c("button23", "23", Press),
    c("button24", "24", Up),
    c("button27", "27", Left),
    c("button26", "26", Down),
    c("button25", "25", Right),
];
const TOP: [Control; 1] = [c("button7", "7", Press)];
const MINI_STICK: [Control; 3] = [c("button6", "6", Press), c("rotx", "rX", Horizontal), c("roty", "rY", Vertical)];
const ROCKER: [Control; 3] = [c("button28", "28", Press), c("button29", "29", Up), c("button30", "30", Down)];
const THUMB: [Control; 1] = [c("button13", "13", Press)];
const FLAP: [Control; 2] = [c("button1", "1", Stage1), c("button2", "2", Stage2)];
const WHEEL: [Control; 4] = [
    c("button19", "19", Press),
    c("button20", "20", Second),
    c("button22", "22", WheelDown),
    c("button21", "21", WheelUp),
];
const REAR: [Control; 2] = [c("button4", "4", Forward), c("button5", "5", Back)];
const LEVER_R: [Control; 2] = [c("slider1", "Slider", Pull), only_bound("button32", "32", Press)];
const LEVER_L: [Control; 2] = [c("slider1", "Slider", Pull), only_bound("button32", "32", Press)];
const AXES: [Control; 3] = [c("x", "X", Horizontal), c("y", "Y", Vertical), c("z", "Z", Twist)];
const BASE: [Control; 1] = [c("button31", "31", Press)];

const fn g(element: Element, anchor: (f32, f32), field: (f32, f32), controls: &'static [Control]) -> Group {
    Group { element, anchor, field, controls, marks: &[] }
}

impl Group {
    /// The group with the place of each of its buttons marked on the picture.
    const fn marked(mut self, marks: &'static [Mark]) -> Group {
        self.marks = marks;
        self
    }
}

const fn m(input: &'static str, at: (f32, f32)) -> Mark {
    Mark { input, at }
}

/// Where both pictures lie on the page (left, top, right, bottom), in points: 636 by 1236 pixels, centred.
pub const PICTURE: (f32, f32, f32, f32) = (287.4, 46.0, 555.0, 566.0);

/// The size of both pictures in pixels.
pub const PICTURE_PIXELS: (u32, u32) = (636, 1236);

/// The Alpha Prime for the right hand.
pub const ALPHA_PRIME_RIGHT: Layout = Layout {
    picture: PICTURE,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Button, (411.9, 88.1), (129.0, 74.8), &TOP),
        g(Element::MiniStick, (344.2, 111.2), (129.0, 105.6), &MINI_STICK),
        g(Element::Hat, (445.6, 94.4), (617.0, 32.4), &HAT_TOP_R),
        g(Element::Hat, (396.8, 133.5), (129.0, 186.0), &HAT_THUMB_R),
        g(Element::Rocker, (530.2, 157.5), (617.0, 193.2), &ROCKER),
        g(Element::Button, (438.9, 144.9), (617.0, 162.4), &THUMB),
        g(Element::Rear, (442.7, 247.5), (617.0, 434.4), &REAR),
        g(Element::Hat, (324.4, 221.9), (129.0, 316.0), &HAT_LOW_R),
        g(Element::Wheel, (398.9, 184.8), (617.0, 273.6), &WHEEL),
        g(Element::Flap, (475.9, 226.1), (617.0, 378.8), &FLAP),
        g(Element::Lever, (451.5, 340.5), (617.0, 490.0), &LEVER_R),
        g(Element::Axes, (361.0, 513.0), (129.0, 476.8), &AXES),
        g(Element::Button, (306.3, 412.0), (129.0, 446.0), &BASE),
    ],
};

/// The Alpha Prime for the left hand.
pub const ALPHA_PRIME_LEFT: Layout = Layout {
    picture: PICTURE,
    base: None,
    third: None,
    left_hand: true,
    groups: &[
        g(Element::Button, (438.0, 86.4), (571.0, 74.8), &TOP),
        g(Element::MiniStick, (499.5, 109.9), (571.0, 105.6), &MINI_STICK),
        g(Element::Hat, (396.8, 94.4), (83.0, 32.4), &HAT_TOP_L),
        g(Element::Hat, (447.3, 133.1), (571.0, 186.0), &HAT_THUMB_L),
        g(Element::Rocker, (312.7, 157.5), (83.0, 193.2), &ROCKER),
        g(Element::Button, (409.4, 144.9), (83.0, 162.4), &THUMB),
        g(Element::Rear, (399.7, 247.5), (83.0, 434.4), &REAR),
        g(Element::Hat, (518.0, 221.9), (571.0, 316.0), &HAT_LOW_L),
        g(Element::Wheel, (448.1, 184.8), (83.0, 273.6), &WHEEL),
        g(Element::Flap, (367.3, 227.7), (83.0, 378.8), &FLAP),
        g(Element::Lever, (390.9, 340.5), (83.0, 490.0), &LEVER_L),
        g(Element::Axes, (483.1, 513.0), (571.0, 476.8), &AXES),
        g(Element::Button, (536.1, 412.0), (571.0, 446.0), &BASE),
    ],
};

const PEDAL_LEFT: [Control; 1] = [c("slider1", "S1", Tread)];
const PEDAL_RIGHT: [Control; 1] = [c("slider2", "S2", Tread)];
const RUDDER: [Control; 1] = [c("z", "Z", Horizontal)];

/// Where the picture of the pedals lies on its page (left, top, right, bottom), in points: 864 by 576 pixels.
pub const PEDALS_PICTURE: (f32, f32, f32, f32) = (204.0, 36.0, 564.0, 276.0);

/// The size of the picture of the pedals in pixels.
pub const PEDALS_PICTURE_PIXELS: (u32, u32) = (864, 576);

/// The Virpil ACE Flight Pedals: the left pedal (`slider1`, the one that reads backwards), the right pedal
/// (`slider2`) and the rudder (`z`, both against each other), as the descriptor of the device reports them.
pub const ACE_PEDALS: Layout = Layout {
    picture: PEDALS_PICTURE,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::PedalLeft, (263.3, 97.4), (46.0, 85.0), &PEDAL_LEFT),
        g(Element::PedalRight, (507.0, 97.4), (626.0, 85.0), &PEDAL_RIGHT),
        g(Element::Rudder, (375.1, 125.1), (336.0, 0.0), &RUDDER),
    ],
};

const SOL_HAT_LEFT: [Control; 5] = [
    c("button30", "30", Press),
    c("button32", "32", Up),
    c("button33", "33", Right),
    c("button34", "34", Down),
    c("button31", "31", Left),
];
const SOL_HAT_RIGHT: [Control; 5] = [
    c("button40", "40", Press),
    c("button42", "42", Up),
    c("button43", "43", Right),
    c("button44", "44", Down),
    c("button41", "41", Left),
];
const SOL_THUMB_STICK: [Control; 1] = [c("button29", "29", Press)];
const SOL_ORANGE_LEFT: [Control; 1] = [c("button35", "35", Press)];
const SOL_ORANGE_RIGHT: [Control; 1] = [c("button39", "39", Press)];
const SOL_WHEEL: [Control; 3] =
    [c("button36", "36", Press), c("button37", "37", WheelUp), c("button38", "38", WheelDown)];
/// The two inputs of the trigger and of the short lever: whether each pair is two stages or two directions is not
/// known, so each one is a plain press.
const SOL_TRIGGER: [Control; 2] = [c("button24", "24", Press), c("button25", "25", Press)];
const SOL_FRONT_LEVER: [Control; 2] = [c("button26", "26", Press), c("button27", "27", Press)];
const SOL_FRONT_BUTTON: [Control; 1] = [c("button28", "28", Press)];
/// The axes of the grip; the thumb stick has axes of its own that are not known and stand among the further inputs.
const SOL_AXES: [Control; 3] = [c("x", "X", Horizontal), c("y", "Y", Vertical), c("rotz", "rZ", Twist)];
const SOL_SLIDER: [Control; 1] = [c("slider1", "S1", Vertical)];
const SOL_TOGGLE_1: [Control; 2] = [c("button1", "1", Up), c("button2", "2", Down)];
const SOL_TOGGLE_3: [Control; 2] = [c("button3", "3", Up), c("button4", "4", Down)];
const SOL_TOGGLE_14: [Control; 2] = [c("button14", "14", Up), c("button15", "15", Down)];
const SOL_TOGGLE_12: [Control; 2] = [c("button12", "12", Up), c("button13", "13", Down)];
const SOL_BUTTONS_LEFT: [Control; 4] =
    [c("button5", "5", Press), c("button6", "6", Press), c("button7", "7", Press), c("button8", "8", Press)];
const SOL_BUTTONS_RIGHT: [Control; 4] =
    [c("button17", "17", Press), c("button16", "16", Press), c("button19", "19", Press), c("button18", "18", Press)];
const SOL_KNOB: [Control; 3] = [c("button9", "9", Twist), c("button10", "10", Twist), c("button11", "11", Press)];
const SOL_SELECTOR: [Control; 4] =
    [c("button20", "20", Press), c("button21", "21", Press), c("button22", "22", Press), c("button23", "23", Press)];

/// Where the picture of the grip of the SOL-R 2 lies on its page (left, top, right, bottom), in points: 640 by 960
/// pixels, above the base.
pub const SOL_GRIP_PICTURE: (f32, f32, f32, f32) = (311.2, 20.0, 531.2, 350.0);
/// The size of the picture of the grip of the SOL-R 2 in pixels.
pub const SOL_GRIP_PIXELS: (u32, u32) = (640, 960);
/// Where the picture of the base of the SOL-R 2 lies (left, top, right, bottom), in points: 960 by 640 pixels.
pub const SOL_BASE_PICTURE_RECT: (f32, f32, f32, f32) = (281.2, 390.0, 561.2, 576.7);
/// The size of the picture of the base of the SOL-R 2 in pixels.
pub const SOL_BASE_PIXELS: (u32, u32) = (960, 640);

/// The SOL-R 2 in left-handed mode, the grip above and the base below. The grip is the one of the left hand; its
/// head and its numbers are those of the right-handed mode, only the rests for the hand change the side.
pub const SOL_R_LEFT: Layout = Layout {
    picture: SOL_GRIP_PICTURE,
    base: Some(SOL_BASE_PICTURE_RECT),
    third: None,
    left_hand: false,
    groups: &[
        g(Element::MiniStick, (428.3, 41.1), (129.0, 28.7), &SOL_THUMB_STICK),
        g(Element::Hat, (396.1, 46.9), (129.0, 61.5), &SOL_HAT_LEFT),
        g(Element::Button, (399.7, 77.6), (129.0, 193.5), &SOL_ORANGE_LEFT),
        g(Element::Wheel, (413.9, 105.9), (129.0, 226.3), &SOL_WHEEL),
        g(Element::Axes, (403.6, 293.9), (129.0, 308.7), &SOL_AXES),
        g(Element::Toggle, (334.1, 435.6), (129.0, 410.8), &SOL_TOGGLE_1),
        g(Element::Toggle, (356.9, 435.6), (129.0, 468.4), &SOL_TOGGLE_3),
        g(Element::Button, (343.2, 464.4), (129.0, 526.0), &SOL_BUTTONS_LEFT).marked(&SOL_MARKS_LEFT),
        g(Element::Knob, (341.4, 493.9), (129.0, 633.2), &SOL_KNOB),
        g(Element::Slider, (413.7, 506.7), (129.0, 715.6), &SOL_SLIDER),
        g(Element::Hat, (463.3, 56.5), (617.0, 20.0), &SOL_HAT_RIGHT),
        g(Element::FrontLever, (477.7, 101.6), (617.0, 152.0), &SOL_FRONT_LEVER),
        g(Element::Button, (442.3, 84.0), (617.0, 209.6), &SOL_ORANGE_RIGHT),
        g(Element::Trigger, (451.9, 121.0), (617.0, 242.4), &SOL_TRIGGER),
        g(Element::Button, (429.8, 204.8), (617.0, 300.0), &SOL_FRONT_BUTTON),
        g(Element::Toggle, (509.1, 435.6), (617.0, 410.8), &SOL_TOGGLE_12),
        g(Element::Toggle, (482.6, 435.6), (617.0, 468.4), &SOL_TOGGLE_14),
        g(Element::Button, (498.1, 464.4), (617.0, 526.0), &SOL_BUTTONS_RIGHT).marked(&SOL_MARKS_RIGHT),
        g(Element::Selector, (500.9, 493.9), (617.0, 633.2), &SOL_SELECTOR),
    ],
};

/// The SOL-R 2 in right-handed mode.
pub const SOL_R_RIGHT: Layout = Layout {
    picture: SOL_GRIP_PICTURE,
    base: Some(SOL_BASE_PICTURE_RECT),
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Hat, (380.4, 57.0), (129.0, 20.0), &SOL_HAT_LEFT),
        g(Element::FrontLever, (366.0, 100.6), (129.0, 152.0), &SOL_FRONT_LEVER),
        g(Element::Button, (399.3, 89.8), (129.0, 209.6), &SOL_ORANGE_LEFT),
        g(Element::Trigger, (389.6, 121.0), (129.0, 242.4), &SOL_TRIGGER),
        g(Element::Button, (412.6, 204.8), (129.0, 300.0), &SOL_FRONT_BUTTON),
        g(Element::Toggle, (334.1, 435.6), (129.0, 410.8), &SOL_TOGGLE_1),
        g(Element::Toggle, (356.9, 435.6), (129.0, 468.4), &SOL_TOGGLE_3),
        g(Element::Button, (343.2, 464.4), (129.0, 526.0), &SOL_BUTTONS_LEFT).marked(&SOL_MARKS_LEFT),
        g(Element::Knob, (341.4, 493.9), (129.0, 633.2), &SOL_KNOB),
        g(Element::Slider, (413.7, 506.7), (129.0, 715.6), &SOL_SLIDER),
        g(Element::MiniStick, (409.6, 43.2), (617.0, 30.8), &SOL_THUMB_STICK),
        g(Element::Hat, (442.7, 46.9), (617.0, 63.6), &SOL_HAT_RIGHT),
        g(Element::Button, (442.3, 82.3), (617.0, 195.6), &SOL_ORANGE_RIGHT),
        g(Element::Wheel, (426.1, 109.8), (617.0, 228.4), &SOL_WHEEL),
        g(Element::Axes, (442.3, 296.1), (617.0, 310.8), &SOL_AXES),
        g(Element::Toggle, (509.1, 435.6), (617.0, 410.8), &SOL_TOGGLE_12),
        g(Element::Toggle, (482.6, 435.6), (617.0, 468.4), &SOL_TOGGLE_14),
        g(Element::Button, (498.1, 464.4), (617.0, 526.0), &SOL_BUTTONS_RIGHT).marked(&SOL_MARKS_RIGHT),
        g(Element::Selector, (500.9, 493.9), (617.0, 633.2), &SOL_SELECTOR),
    ],
};

/// A picture on the page: where it lies (left, top, right, bottom, in points) and its size in pixels. `at` turns a
/// place on the picture, in its pixels, into a point of the page.
#[derive(Clone, Copy, Debug)]
pub struct Pic {
    pub rect: (f32, f32, f32, f32),
    pub pixels: (u32, u32),
}

impl Pic {
    /// The point of the page where the pixel (`x`, `y`) of the picture lies.
    pub const fn at(self, x: f32, y: f32) -> (f32, f32) {
        let (left, top, right, bottom) = self.rect;
        (left + x / self.pixels.0 as f32 * (right - left), top + y / self.pixels.1 as f32 * (bottom - top))
    }
}

/// The point of view of the hat of a grip as the game names its directions.
const HAT1: [Control; 4] =
    [c("hat1_up", "H1", Up), c("hat1_right", "H1", Right), c("hat1_down", "H1", Down), c("hat1_left", "H1", Left)];
const PRESS_1: [Control; 1] = [c("button1", "1", Press)];
const PRESS_2: [Control; 1] = [c("button2", "2", Press)];
const PRESS_3: [Control; 1] = [c("button3", "3", Press)];
const PRESS_4: [Control; 1] = [c("button4", "4", Press)];
const PRESS_5: [Control; 1] = [c("button5", "5", Press)];
const PRESS_20: [Control; 1] = [c("button20", "20", Press)];
const PRESS_21: [Control; 1] = [c("button21", "21", Press)];
const PRESS_24: [Control; 1] = [c("button24", "24", Press)];
const PRESS_25: [Control; 1] = [c("button25", "25", Press)];
const PRESS_26: [Control; 1] = [c("button26", "26", Press)];
const HAT_7_10: [Control; 4] =
    [c("button7", "7", Up), c("button8", "8", Right), c("button9", "9", Down), c("button10", "10", Left)];
const HAT_11_14: [Control; 4] =
    [c("button11", "11", Up), c("button12", "12", Right), c("button13", "13", Down), c("button14", "14", Left)];

// The TWCS: 14 buttons, the point of view of the nub, X and Y of the mini stick, the rocker and the wheel as axes.
const TWCS_MINI: [Control; 3] = [c("button6", "6", Press), c("x", "X", Horizontal), c("y", "Y", Vertical)];
const TWCS_ROCKER: [Control; 2] = [c("button4", "4", Press), c("button5", "5", Press)];
const TWCS_ANTENNA: [Control; 1] = [c("slider1", "S1", Twist)];
const TWCS_RUDDER: [Control; 1] = [c("rotz", "rZ", Horizontal)];

// The Warthog stick: buttons 1 to 19, the big hat as the point of view, X and Y.
const WS_TRIGGER: [Control; 2] = [c("button1", "1", Stage1), c("button6", "6", Stage2)];
const WS_CMS: [Control; 5] = [
    c("button19", "19", Press),
    c("button15", "15", Up),
    c("button16", "16", Right),
    c("button17", "17", Down),
    c("button18", "18", Left),
];
const WS_AXES: [Control; 2] = [c("x", "X", Horizontal), c("y", "Y", Vertical)];

// The Warthog throttle: buttons 1 to 32, the hat as the point of view, Z and rZ of the levers and the slider.
const WT_PIN: [Control; 2] = [c("button13", "13", Up), c("button14", "14", Down)];
const WT_LEVER_LEFT: [Control; 1] = [c("rotz", "rZ", Vertical)];
const WT_LEVER_RIGHT: [Control; 1] = [c("z", "Z", Vertical)];
const WT_FLAP: [Control; 2] = [c("button22", "22", Up), c("button23", "23", Down)];
const WT_T27: [Control; 2] = [c("button27", "27", Up), c("button28", "28", Down)];
const WT_HAT: [Control; 5] = [
    c("button2", "2", Press),
    c("button3", "3", Up),
    c("button4", "4", Right),
    c("button5", "5", Down),
    c("button6", "6", Left),
];
const WT_BOAT: [Control; 2] = [c("button7", "7", Up), c("button8", "8", Down)];
const WT_PINKIE: [Control; 2] = [c("button9", "9", Up), c("button10", "10", Down)];
const WT_LOWER: [Control; 2] = [c("button11", "11", Up), c("button12", "12", Down)];
const WT_T31: [Control; 2] = [c("button31", "31", Up), c("button18", "18", Down)];
const WT_T32: [Control; 2] = [c("button32", "32", Up), c("button19", "19", Down)];
const WT_SLIDER: [Control; 1] = [c("slider1", "S1", Vertical)];

// The VKB Gladiator NXT EVO, factory numbering.
const VKB_A3: [Control; 5] = [
    c("button10", "10", Press),
    c("button6", "6", Up),
    c("button7", "7", Right),
    c("button8", "8", Down),
    c("button9", "9", Left),
];
const VKB_A4: [Control; 5] = [
    c("button15", "15", Press),
    c("button11", "11", Up),
    c("button12", "12", Right),
    c("button13", "13", Down),
    c("button14", "14", Left),
];
const VKB_THUMB: [Control; 5] = [
    c("button20", "20", Press),
    c("button16", "16", Up),
    c("button17", "17", Right),
    c("button18", "18", Down),
    c("button19", "19", Left),
];
const VKB_RAPID: [Control; 2] = [c("button21", "21", Press), c("button22", "22", Press)];
const VKB_AXES: [Control; 4] =
    [c("x", "X", Horizontal), c("y", "Y", Vertical), c("rotz", "rZ", Twist), c("slider1", "S1", Vertical)];
const VKB_BASE_BUTTONS: [Control; 3] =
    [c("button27", "F1", Press), c("button28", "F2", Press), c("button29", "F3", Press)];
const VKB_EN1: [Control; 2] = [c("button25", "25", Up), c("button26", "26", Down)];
const VKB_SW1: [Control; 2] = [c("button23", "23", Up), c("button24", "24", Down)];

// The T.16000M: the blocks of six buttons change sides with the switch for the hand.
const T16_LOW: [Control; 6] = [
    c("button5", "5", Press),
    c("button6", "6", Press),
    c("button7", "7", Press),
    c("button8", "8", Press),
    c("button9", "9", Press),
    c("button10", "10", Press),
];
const T16_HIGH: [Control; 6] = [
    c("button11", "11", Press),
    c("button12", "12", Press),
    c("button13", "13", Press),
    c("button14", "14", Press),
    c("button15", "15", Press),
    c("button16", "16", Press),
];
const T16_AXES: [Control; 3] = [c("x", "X", Horizontal), c("y", "Y", Vertical), c("rotz", "rZ", Twist)];
const WS_TRIGGER_VKB: [Control; 2] = [c("button1", "1", Stage1), c("button2", "2", Stage2)];
/// The base of the SOL-R 2 as a picture on the page.
pub const SOL_BASE_PIC: Pic = Pic { rect: SOL_BASE_PICTURE_RECT, pixels: SOL_BASE_PIXELS };
/// The four buttons left and right of the base of the SOL-R 2, each on its own button.
const SOL_MARKS_LEFT: [Mark; 4] = [
    m("button5", SOL_BASE_PIC.at(175.0, 228.0)),
    m("button6", SOL_BASE_PIC.at(258.0, 228.0)),
    m("button7", SOL_BASE_PIC.at(167.0, 283.0)),
    m("button8", SOL_BASE_PIC.at(257.0, 283.0)),
];
const SOL_MARKS_RIGHT: [Mark; 4] = [
    m("button17", SOL_BASE_PIC.at(703.0, 228.0)),
    m("button16", SOL_BASE_PIC.at(788.0, 228.0)),
    m("button19", SOL_BASE_PIC.at(703.0, 283.0)),
    m("button18", SOL_BASE_PIC.at(793.0, 283.0)),
];
/// The three buttons F2, F1 and F3 on the base of the Gladiator, from left to right.
const VKB_MARKS: [Mark; 3] = [
    m("button28", GLADIATOR_PIC.at(432.0, 682.0)),
    m("button27", GLADIATOR_PIC.at(487.0, 655.0)),
    m("button29", GLADIATOR_PIC.at(542.0, 638.0)),
];
/// The same three buttons on the Gladiator for the left hand: F2, F1 and F3 from left to right there too.
const VKB_LEFT_MARKS: [Mark; 3] = [
    m("button28", GLADIATOR_PIC.at(178.0, 638.0)),
    m("button27", GLADIATOR_PIC.at(233.0, 655.0)),
    m("button29", GLADIATOR_PIC.at(288.0, 682.0)),
];
/// The blocks of six buttons of the T.16000M: the round ones on the top row, the flat ones below.
const T16R_HIGH_MARKS: [Mark; 6] = [
    m("button11", T16000M_RIGHT_PIC.at(90.0, 458.0)),
    m("button12", T16000M_RIGHT_PIC.at(131.0, 456.0)),
    m("button13", T16000M_RIGHT_PIC.at(177.0, 456.0)),
    m("button16", T16000M_RIGHT_PIC.at(73.0, 523.0)),
    m("button15", T16000M_RIGHT_PIC.at(116.0, 529.0)),
    m("button14", T16000M_RIGHT_PIC.at(165.0, 537.0)),
];
const T16R_LOW_MARKS: [Mark; 6] = [
    m("button5", T16000M_RIGHT_PIC.at(604.0, 452.0)),
    m("button6", T16000M_RIGHT_PIC.at(565.0, 452.0)),
    m("button7", T16000M_RIGHT_PIC.at(533.0, 462.0)),
    m("button8", T16000M_RIGHT_PIC.at(536.0, 538.0)),
    m("button9", T16000M_RIGHT_PIC.at(584.0, 529.0)),
    m("button10", T16000M_RIGHT_PIC.at(626.0, 523.0)),
];
const T16L_LOW_MARKS: [Mark; 6] = [
    m("button5", T16000M_LEFT_PIC.at(96.0, 452.0)),
    m("button6", T16000M_LEFT_PIC.at(135.0, 452.0)),
    m("button7", T16000M_LEFT_PIC.at(167.0, 462.0)),
    m("button8", T16000M_LEFT_PIC.at(164.0, 538.0)),
    m("button9", T16000M_LEFT_PIC.at(116.0, 529.0)),
    m("button10", T16000M_LEFT_PIC.at(74.0, 523.0)),
];
const T16L_HIGH_MARKS: [Mark; 6] = [
    m("button11", T16000M_LEFT_PIC.at(610.0, 458.0)),
    m("button12", T16000M_LEFT_PIC.at(569.0, 456.0)),
    m("button13", T16000M_LEFT_PIC.at(523.0, 456.0)),
    m("button16", T16000M_LEFT_PIC.at(627.0, 523.0)),
    m("button15", T16000M_LEFT_PIC.at(584.0, 529.0)),
    m("button14", T16000M_LEFT_PIC.at(535.0, 537.0)),
];
/// Where the picture of the twcs lies and how many pixels it has.
pub const TWCS_PIC: Pic = Pic { rect: (256.2, 182.0, 586.2, 409.4), pixels: (1000, 689) };
/// Where the picture of the warthog stick lies and how many pixels it has.
pub const WARTHOG_STICK_PIC: Pic = Pic { rect: (256.2, 50.0, 586.2, 544.5), pixels: (640, 959) };
/// Where the picture of the warthog throttle lies and how many pixels it has.
pub const WARTHOG_THROTTLE_PIC: Pic = Pic { rect: (256.2, 120.0, 586.2, 462.5), pixels: (900, 934) };
/// Where the picture of the gladiator lies and how many pixels it has, the same for both hands.
pub const GLADIATOR_PIC: Pic = Pic { rect: (256.2, 87.0, 586.2, 508.7), pixels: (720, 920) };
/// Where the picture of the t16000m right lies and how many pixels it has.
pub const T16000M_RIGHT_PIC: Pic = Pic { rect: (271.2, 100.0, 571.2, 490.0), pixels: (700, 910) };
/// Where the picture of the t16000m left lies and how many pixels it has.
pub const T16000M_LEFT_PIC: Pic = Pic { rect: (271.2, 100.0, 571.2, 490.0), pixels: (700, 910) };

/// The Thrustmaster TWCS throttle: the thumb side on the left, the top on the right.
pub const TWCS_LAYOUT: Layout = Layout {
    picture: TWCS_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Hat, TWCS_PIC.at(350.4, 79.9), (98.0, 158.8), &HAT1),
        g(Element::Hat, TWCS_PIC.at(299.2, 159.1), (98.0, 266.0), &HAT_7_10),
        g(Element::Hat, TWCS_PIC.at(271.2, 248.1), (98.0, 373.2), &HAT_11_14),
        g(Element::Button, TWCS_PIC.at(264.9, 310.4), (98.0, 480.4), &PRESS_1),
        g(Element::Wheel, TWCS_PIC.at(775.1, 79.9), (640.0, 196.0), &TWCS_ANTENNA),
        g(Element::Button, TWCS_PIC.at(733.0, 143.7), (640.0, 228.8), &PRESS_2),
        g(Element::Button, TWCS_PIC.at(676.9, 156.3), (640.0, 261.6), &PRESS_3),
        g(Element::Rudder, TWCS_PIC.at(789.1, 253.0), (640.0, 294.4), &TWCS_RUDDER),
        g(Element::Rocker, TWCS_PIC.at(623.0, 182.9), (640.0, 327.2), &TWCS_ROCKER),
        g(Element::MiniStick, TWCS_PIC.at(546.6, 196.9), (640.0, 384.8), &TWCS_MINI),
    ],
};

/// The stick of the Thrustmaster HOTAS Warthog.
pub const WARTHOG_STICK_LAYOUT: Layout = Layout {
    picture: WARTHOG_STICK_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Button, WARTHOG_STICK_PIC.at(258.4, 47.8), (98.0, 62.2), &PRESS_2),
        g(Element::Hat, WARTHOG_STICK_PIC.at(283.5, 123.2), (98.0, 95.0), &HAT_7_10),
        g(Element::Trigger, WARTHOG_STICK_PIC.at(245.8, 230.1), (98.0, 202.2), &WS_TRIGGER),
        g(Element::Hat, WARTHOG_STICK_PIC.at(264.7, 263.4), (98.0, 259.8), &WS_CMS),
        g(Element::Pinkie, WARTHOG_STICK_PIC.at(239.5, 406.1), (98.0, 391.8), &PRESS_4),
        g(Element::Button, WARTHOG_STICK_PIC.at(276.0, 454.5), (98.0, 424.6), &PRESS_3),
        g(Element::Hat, WARTHOG_STICK_PIC.at(332.6, 37.1), (640.0, 20.0), &HAT1),
        g(Element::Button, WARTHOG_STICK_PIC.at(388.7, 133.0), (640.0, 127.2), &PRESS_5),
        g(Element::Hat, WARTHOG_STICK_PIC.at(364.0, 132.7), (640.0, 160.0), &HAT_11_14),
        g(Element::Axes, WARTHOG_STICK_PIC.at(327.5, 616.7), (640.0, 343.2), &WS_AXES),
    ],
};

/// The throttles and the panel of the Thrustmaster HOTAS Warthog: the grips of the levers stand at the top, the panel below. Not on the picture are the mouse nub with its press (the button 1), the button 15 and the two idle detents (29 and 30); they stand among the further inputs.
pub const WARTHOG_THROTTLE_LAYOUT: Layout = Layout {
    picture: WARTHOG_THROTTLE_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(160.5, 152.1), (98.0, 151.0), &WT_PIN),
        g(Element::Throttle, WARTHOG_THROTTLE_PIC.at(257.0, 186.8), (98.0, 208.6), &WT_LEVER_LEFT),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(199.9, 428.4), (98.0, 252.3), &WT_FLAP),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(154.4, 574.3), (98.0, 318.2), &PRESS_24),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(248.5, 603.6), (98.0, 351.0), &PRESS_25),
        g(Element::Button, WARTHOG_THROTTLE_PIC.at(352.0, 649.1), (98.0, 383.8), &PRESS_26),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(417.6, 662.3), (98.0, 416.6), &WT_T27),
        g(Element::Hat, WARTHOG_THROTTLE_PIC.at(649.1, 152.1), (640.0, 36.8), &WT_HAT),
        g(Element::Throttle, WARTHOG_THROTTLE_PIC.at(502.5, 213.0), (640.0, 168.8), &WT_LEVER_RIGHT),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(677.7, 226.2), (640.0, 201.6), &WT_BOAT),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(656.1, 296.4), (640.0, 259.2), &WT_PINKIE),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(770.3, 362.0), (640.0, 316.8), &WT_T32),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(671.5, 340.4), (640.0, 374.4), &WT_T31),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(693.9, 441.5), (640.0, 432.0), &PRESS_20),
        g(Element::Toggle, WARTHOG_THROTTLE_PIC.at(638.3, 371.3), (640.0, 464.8), &WT_LOWER),
        g(Element::Slider, WARTHOG_THROTTLE_PIC.at(629.8, 568.1), (640.0, 522.4), &WT_SLIDER),
        g(Element::Button, WARTHOG_THROTTLE_PIC.at(507.1, 578.9), (640.0, 555.2), &PRESS_21),
    ],
};

/// The VKB Gladiator NXT EVO for the right hand, with the factory numbering of the buttons.
pub const GLADIATOR_LAYOUT: Layout = Layout {
    picture: GLADIATOR_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Hat, GLADIATOR_PIC.at(226.1, 93.7), (98.0, 68.8), &HAT1),
        g(Element::Button, GLADIATOR_PIC.at(240.9, 190.2), (98.0, 176.0), &PRESS_3),
        g(Element::Trigger, GLADIATOR_PIC.at(150.8, 248.7), (98.0, 208.8), &VKB_RAPID),
        g(Element::Hat, GLADIATOR_PIC.at(305.8, 145.1), (98.0, 266.4), &VKB_A3),
        g(Element::Trigger, GLADIATOR_PIC.at(212.8, 273.0), (98.0, 398.4), &WS_TRIGGER_VKB),
        g(Element::Hat, GLADIATOR_PIC.at(303.6, 335.3), (98.0, 456.0), &VKB_THUMB),
        g(Element::Hat, GLADIATOR_PIC.at(318.4, 71.9), (640.0, 58.0), &VKB_A4),
        g(Element::Button, GLADIATOR_PIC.at(350.2, 108.5), (640.0, 190.0), &PRESS_4),
        g(Element::Pinkie, GLADIATOR_PIC.at(478.4, 498.8), (640.0, 250.4), &PRESS_5),
        g(Element::Axes, GLADIATOR_PIC.at(366.3, 624.2), (640.0, 283.2), &VKB_AXES),
        g(Element::Button, GLADIATOR_PIC.at(484.7, 654.5), (640.0, 390.4), &VKB_BASE_BUTTONS).marked(&VKB_MARKS),
        g(Element::Toggle, GLADIATOR_PIC.at(603.1, 718.6), (640.0, 472.8), &VKB_EN1),
        g(Element::Toggle, GLADIATOR_PIC.at(486.8, 775.0), (640.0, 530.4), &VKB_SW1),
    ],
};

/// The VKB Gladiator NXT EVO for the left hand: the mirror of the one for the right hand. The numbers stay; on
/// the base the buttons F2, F1, F3 and the wheels Sw1, En1 stand in the same order from left to right on both.
pub const GLADIATOR_LEFT_LAYOUT: Layout = Layout {
    picture: GLADIATOR_PIC.rect,
    base: None,
    third: None,
    left_hand: true,
    groups: &[
        g(Element::Hat, GLADIATOR_PIC.at(493.9, 93.7), (602.4, 68.8), &HAT1),
        g(Element::Button, GLADIATOR_PIC.at(479.1, 190.2), (602.4, 176.0), &PRESS_3),
        g(Element::Trigger, GLADIATOR_PIC.at(569.2, 248.7), (602.4, 208.8), &VKB_RAPID),
        g(Element::Hat, GLADIATOR_PIC.at(414.2, 145.1), (602.4, 266.4), &VKB_A3),
        g(Element::Trigger, GLADIATOR_PIC.at(507.2, 273.0), (602.4, 398.4), &WS_TRIGGER_VKB),
        g(Element::Hat, GLADIATOR_PIC.at(416.4, 335.3), (602.4, 456.0), &VKB_THUMB),
        g(Element::Hat, GLADIATOR_PIC.at(401.6, 71.9), (60.4, 58.0), &VKB_A4),
        g(Element::Button, GLADIATOR_PIC.at(369.8, 108.5), (60.4, 190.0), &PRESS_4),
        g(Element::Pinkie, GLADIATOR_PIC.at(241.6, 498.8), (60.4, 250.4), &PRESS_5),
        g(Element::Axes, GLADIATOR_PIC.at(353.7, 624.2), (60.4, 283.2), &VKB_AXES),
        g(Element::Button, GLADIATOR_PIC.at(235.3, 654.5), (60.4, 390.4), &VKB_BASE_BUTTONS).marked(&VKB_LEFT_MARKS),
        g(Element::Toggle, GLADIATOR_PIC.at(116.9, 718.6), (60.4, 472.8), &VKB_SW1),
        g(Element::Toggle, GLADIATOR_PIC.at(233.2, 775.0), (60.4, 530.4), &VKB_EN1),
    ],
};

/// The Thrustmaster T.16000M with the switch under its base set to the right hand: the buttons 11 to 16 stand on the left block, 5 to 10 on the right one.
pub const T16000M_RIGHT: Layout = Layout {
    picture: T16000M_RIGHT_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Trigger, T16000M_RIGHT_PIC.at(344.1, 24.0), (98.0, 90.8), &PRESS_1),
        g(Element::Button, T16000M_RIGHT_PIC.at(263.2, 104.4), (98.0, 132.3), &PRESS_3),
        g(Element::Button, T16000M_RIGHT_PIC.at(344.1, 208.8), (98.0, 177.1), &PRESS_2),
        g(Element::Button, T16000M_RIGHT_PIC.at(125.7, 492.6), (98.0, 236.7), &T16_HIGH).marked(&T16R_HIGH_MARKS),
        g(Element::Slider, T16000M_RIGHT_PIC.at(348.5, 766.2), (98.0, 416.0), &WT_SLIDER),
        g(Element::Hat, T16000M_RIGHT_PIC.at(342.6, 70.6), (640.0, 80.7), &HAT1),
        g(Element::Button, T16000M_RIGHT_PIC.at(425.7, 104.4), (640.0, 187.9), &PRESS_4),
        g(Element::Button, T16000M_RIGHT_PIC.at(574.3, 500.0), (640.0, 239.9), &T16_LOW).marked(&T16R_LOW_MARKS),
        g(Element::Axes, T16000M_RIGHT_PIC.at(352.9, 582.4), (640.0, 396.7), &T16_AXES),
    ],
};

/// The Thrustmaster T.16000M with the switch under its base set to the left hand: the buttons 5 to 10 stand on the left block, 11 to 16 on the right one.
pub const T16000M_LEFT: Layout = Layout {
    picture: T16000M_LEFT_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Trigger, T16000M_LEFT_PIC.at(355.9, 24.0), (98.0, 90.8), &PRESS_1),
        g(Element::Button, T16000M_LEFT_PIC.at(274.3, 104.4), (98.0, 132.3), &PRESS_3),
        g(Element::Button, T16000M_LEFT_PIC.at(355.9, 208.8), (98.0, 177.1), &PRESS_2),
        g(Element::Button, T16000M_LEFT_PIC.at(125.7, 500.0), (98.0, 239.9), &T16_LOW).marked(&T16L_LOW_MARKS),
        g(Element::Slider, T16000M_LEFT_PIC.at(351.5, 766.2), (98.0, 416.0), &WT_SLIDER),
        g(Element::Hat, T16000M_LEFT_PIC.at(357.4, 70.6), (640.0, 80.7), &HAT1),
        g(Element::Button, T16000M_LEFT_PIC.at(436.8, 104.4), (640.0, 187.9), &PRESS_4),
        g(Element::Button, T16000M_LEFT_PIC.at(574.3, 492.6), (640.0, 236.7), &T16_HIGH).marked(&T16L_HIGH_MARKS),
        g(Element::Axes, T16000M_LEFT_PIC.at(347.1, 582.4), (640.0, 393.5), &T16_AXES),
    ],
};

/// A part of the game a binding belongs to: the colour of its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Area {
    Combat,
    Navigation,
    Scan,
    Mining,
    Salvage,
    OnFoot,
    Vehicle,
    General,
}

impl Area {
    /// Every area in its order: the area and the key of its name.
    pub const ALL: [(Area, &'static str); 8] = [
        (Area::Combat, "s_jk_b_kampf"),
        (Area::Navigation, "s_jk_b_navigation"),
        (Area::Scan, "s_jk_b_scan"),
        (Area::Mining, "s_jk_b_bergbau"),
        (Area::Salvage, "s_jk_b_bergung"),
        (Area::OnFoot, "s_jk_b_zu_fuss"),
        (Area::Vehicle, "s_jk_b_fahrzeug"),
        (Area::General, "s_jk_b_allgemein"),
    ];

    /// The key of the name of the area.
    pub fn text_key(self) -> &'static str {
        Area::ALL.iter().find(|(area, _)| *area == self).map_or("", |(_, key)| key)
    }

    /// The area of an `actionmap` of the game.
    pub fn of_map(map: &str) -> Area {
        match map {
            "spaceship_weapons"
            | "spaceship_missiles"
            | "spaceship_defensive"
            | "spaceship_auto_weapons"
            | "spaceship_targeting"
            | "spaceship_targeting_advanced" => Area::Combat,
            "spaceship_movement" | "spaceship_quantum" | "spaceship_docking" => Area::Navigation,
            "spaceship_scanning" | "spaceship_radar" => Area::Scan,
            "spaceship_mining" => Area::Mining,
            "spaceship_salvage" | "tractor_beam" => Area::Salvage,
            "player" | "prone" | "zero_gravity_eva" | "player_choice" | "mobiglas" => Area::OnFoot,
            _ if map.starts_with("turret") => Area::Combat,
            _ if map.starts_with("vehicle") => Area::Vehicle,
            _ => Area::General,
        }
    }
}

/// An action on an input of the stick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    pub action: String,
    /// The whole input as the game writes it, without the device (`button8`, `rctrl+button8`).
    pub input: String,
    /// The player bound it (else it is the factory setting).
    pub mine: bool,
    /// The `actionmap` the action stands in.
    pub group: String,
    pub area: Area,
}

/// The input of a control in an input of the game: the last part after the modifiers (`rctrl+button8` is
/// `button8`), in small letters.
pub fn control_of(input: &str) -> Option<String> {
    let last = input.rsplit('+').next()?.trim().to_ascii_lowercase();
    (!last.is_empty()).then_some(last)
}

/// The modifier keys in front of the control of an input (`rctrl+button8` gives `rctrl`), in small letters; empty
/// for a plain input.
pub fn modifiers_of(input: &str) -> Vec<String> {
    let mut parts: Vec<&str> = input.split('+').collect();
    parts.pop();
    parts.into_iter().map(|part| part.trim().to_ascii_lowercase()).filter(|part| !part.is_empty()).collect()
}

/// The stick number and the input of a line of the binding file as the carry-over names it (`js2_rctrl+button8`).
pub fn split_line(line: &str) -> Option<(i64, String)> {
    let rest = line.trim().strip_prefix("js")?;
    let (number, input) = rest.split_once('_')?;
    Some((number.parse().ok()?, input.to_ascii_lowercase())).filter(|(_, input): &(i64, String)| !input.is_empty())
}

/// The `actionmap` the action stands in: in `scene` where one is given (where the profile places it, else the
/// section of its line), else for the own line the `actionmap` of the file where the profile has the action in it,
/// else where the action is flown first or the first of the profile, else the section.
fn map_of(scene: Option<Scene>, profile: &Profile, action: &str, section: &str) -> Option<String> {
    match scene {
        Some(scene) => crate::key_map::group_in(scene, profile, action, section),
        None => profile
            .homes
            .get(action)
            .filter(|homes| !homes.is_empty())
            .and_then(|homes| {
                // The `actionmap` of the line where the profile has the action in it (the view of all bindings puts
                // the one a factory binding still counts in there), else where it is flown first.
                if !section.is_empty() && homes.iter().any(|home| home == section) {
                    return Some(section.to_string());
                }
                homes.iter().min_by_key(|home| rank(Area::of_map(home))).cloned()
            })
            .or_else(|| profile.groups.get(action).cloned())
            .or_else(|| (!section.is_empty()).then(|| section.to_string()))
            .or_else(|| Some(String::new())),
    }
}

/// The inputs with something on them that the grip has no place for (`slider2`, `hat1_up`, `button33`), in the order
/// of the game: they would be missing on the map otherwise. Without a grip (`None`: no picture for the stick) every
/// input with something on it. `missing` are inputs a patch took a binding from: they count as well.
pub fn extras(layout: Option<&Layout>, bound: &BTreeMap<String, Vec<Bound>>, missing: &[String]) -> Vec<String> {
    let on_grip = |input: &str| layout.is_some_and(|layout| layout.inputs().any(|c| c.input == input));
    let mut out: Vec<String> =
        bound.iter().filter(|(input, on)| !on.is_empty() && !on_grip(input)).map(|(input, _)| input.clone()).collect();
    for input in missing {
        if !on_grip(input) && !out.contains(input) {
            out.push(input.clone());
        }
    }
    out.sort_by_key(|input| crate::joysticks::sort_key_of(input, Some(crate::joysticks::Kind::Joystick)));
    out
}

/// What lies on each input of the joystick `js<number>`, by the input of the control (`button8`, `x`): the lines of
/// `devices` of that stick whose action stands in an `actionmap` of `scene` (any with `None`). An action on the same
/// input twice is there once.
pub fn bindings(
    devices: &Devices,
    profile: &Profile,
    number: i64,
    scene: Option<Scene>,
) -> BTreeMap<String, Vec<Bound>> {
    let device = format!("js{number}");
    let mut out: BTreeMap<String, Vec<Bound>> = BTreeMap::new();
    for (id, entries) in devices {
        if *id != device {
            continue;
        }
        for entry in entries {
            let Some(control) = control_of(&entry.input) else { continue };
            let mine = entry.source == Source::Mine;
            let Some(group) = map_of(scene, profile, &entry.action, &entry.section) else { continue };
            let bound = Bound {
                action: entry.action.clone(),
                input: entry.input.clone(),
                mine,
                area: Area::of_map(&group),
                group,
            };
            let on = out.entry(control).or_default();
            match on.iter_mut().find(|known| known.action == entry.action) {
                // The same action in another `actionmap` (the yaw stands in the ship, the vehicle and the
                // turrets): it shows once, in the place where it is flown.
                Some(known) => {
                    if rank(bound.area) < rank(known.area) {
                        *known = bound;
                    }
                }
                None => on.push(bound),
            }
        }
    }
    // Flying first, the rest in the order of the entries.
    for on in out.values_mut() {
        on.sort_by_key(|bound| rank(bound.area));
    }
    out
}

/// How early an area shows among several actions on one input: the flight first.
fn rank(area: Area) -> u8 {
    u8::from(area != Area::Navigation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Entry;
    use crate::joysticks::Kind;

    /// Only the product 01F8 of Virpil is the pair of pedals the map has a picture of: other pedals, also those of
    /// Virpil, and every stick stay a list; no name of a base ever guesses the pedals.
    #[test]
    fn only_the_product_of_the_ace_pedals_of_virpil_wears_their_picture() {
        assert!(is_ace_pedals("01F83344-0000-0000-0000-504944564944"));
        assert!(is_ace_pedals("{01f83344-0000-0000-0000-504944564944}"));
        assert!(!is_ace_pedals("02F83344-0000-0000-0000-504944564944"), "another product of Virpil");
        assert!(!is_ace_pedals("01F8231D-0000-0000-0000-504944564944"), "the number of the product, not of Virpil");
        assert!(!is_ace_pedals("43F43344-0000-0000-0000-504944564944"), "a stick of Virpil");
        assert!(!is_ace_pedals("33440000-0000-0000-0000-504944564944") && !is_ace_pedals(""));
        assert_eq!(product_of("{01F83344-0000-0000-0000-504944564944}").as_deref(), Some("01F8"));
        assert!(is_pedals("VPC Rudder Pedals") && is_pedals("Saitek Pro Flight Rudder Pedals"));
        assert!(!is_pedals("RIGHT VPC Stick WarBRD-D") && !is_stick("VPC Rudder Pedals"));
        for name in ["VPC Rudder Pedals", "LEFT Pedals", "RIGHT Rudder", "R-Pedals"] {
            assert_ne!(Grip::guess(name), Some(Grip::AcePedals), "{name}");
        }
        assert_eq!(Grip::from_word(Grip::AcePedals.word()), Some(Grip::AcePedals));
        assert!(Grip::AcePedals.is_pedals() && !Grip::AlphaPrimeLeft.is_pedals());
        let pictures: Vec<usize> = Grip::ALL.iter().map(|(grip, ..)| grip.picture_index()).collect();
        assert_eq!(
            pictures,
            [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17],
            "each grip has a picture of its own"
        );
        assert!(
            pictures.iter().all(|index| ![SOL_BASE_PICTURE, X52_STICK_PICTURE].contains(index)),
            "the base of the SOL-R 2 is picture 5, the stick of the X52 picture 15"
        );
    }

    /// The pedals have three inputs, each with its box; the boxes and the lines stay on the page of the map, the
    /// places lie on the picture, and the left pedal stands left and the right pedal right (the left pedal is the
    /// slider the game reads backwards).
    #[test]
    fn the_map_of_the_pedals_has_a_place_and_a_box_for_each_of_its_three_inputs() {
        let layout = Grip::AcePedals.layout();
        let inputs: Vec<(&str, Element)> =
            layout.groups.iter().flat_map(|group| group.controls.iter().map(|c| (c.input, group.element))).collect();
        assert_eq!(
            inputs,
            [("slider1", Element::PedalLeft), ("slider2", Element::PedalRight), ("z", Element::Rudder)],
            "the left pedal, the right pedal and the rudder"
        );
        let (pl, pt, pr, pb) = layout.picture;
        let (el, et, er, eb) = layout.extent();
        assert!(el <= pl && et <= pt && er >= pr && eb >= pb, "the picture lies inside the extent");
        for group in layout.groups {
            assert!(group.anchor.0 > pl && group.anchor.0 < pr && group.anchor.1 > pt && group.anchor.1 < pb);
            let rect = layout.box_of(group, group.controls.len());
            assert!(rect.0 >= el && rect.2 <= er && rect.1 >= et && rect.3 <= eb, "{:?}", group.element);
        }
        let boxes: Vec<_> = layout.groups.iter().map(|group| layout.box_of(group, 1)).collect();
        for (n, a) in boxes.iter().enumerate() {
            for b in &boxes[n + 1..] {
                assert!(a.2 <= b.0 || b.2 <= a.0 || a.3 <= b.1 || b.3 <= a.1, "{a:?} over {b:?}");
            }
        }
        let (left, right, rudder) = (&layout.groups[0], &layout.groups[1], &layout.groups[2]);
        let middle = (pl + pr) / 2.0;
        assert!(left.anchor.0 < middle && right.anchor.0 > middle, "the left pedal is the left one");
        assert!((rudder.anchor.0 - middle).abs() < 40.0, "the rudder sits in the middle");
        assert!(left.field.0 < pl && right.field.0 > pr, "their boxes stand beside the picture");
        // The words are the ones the player reads.
        let words: Vec<&str> = layout.groups.iter().map(|group| group.element.text_key()).collect();
        assert_eq!(words, ["s_jk_e_pedal_links", "s_jk_e_pedal_rechts", "s_jk_e_ruder"]);
        assert!(layout.inputs().all(|control| crate::axes::AXES.contains(&control.input)), "all are axes of the game");
    }

    #[test]
    fn a_virpil_device_is_told_by_its_vendor() {
        assert!(is_virpil("{43F43344-0000-0000-0000-504944564944}"));
        assert!(is_virpil("03f33344-0000-0000-0000-504944564944"));
        assert!(!is_virpil("{0402231D-0000-0000-0000-504944564944}"), "a VKB");
        assert!(!is_virpil(""));
        assert!(!is_virpil("{33440000-0000-0000-0000-504944564944}"), "the vendor stands second");
        assert!(is_stick("RIGHT VPC Stick WarBRD-D") && is_stick("L-VPC Stick MT-50CM3"));
        assert!(
            !is_stick("VPC Rudder Pedals") && !is_stick("VPC Throttle MT-50CM3") && !is_stick("VPC Control Panel #2")
        );
    }

    #[test]
    fn the_name_of_the_base_suggests_the_hand() {
        assert_eq!(Grip::guess("LEFT VPC Stick WarBRD-D"), Some(Grip::AlphaPrimeLeft));
        assert_eq!(Grip::guess("RIGHT VPC Stick WarBRD-D"), Some(Grip::AlphaPrimeRight));
        assert_eq!(Grip::guess("L-VPC Stick MT-50CM3"), Some(Grip::AlphaPrimeLeft));
        assert_eq!(Grip::guess("VPC Stick WarBRD-D"), None);
        for (grip, word, _) in Grip::ALL {
            assert_eq!(Grip::from_word(word), Some(grip));
        }
    }

    /// The devices whose numbers are taught in: told by name and vendor, never by a guess; no number is claimed.
    #[test]
    fn the_devices_that_are_taught_in_are_told_by_their_names() {
        let virpil = "81943344-0000-0000-0000-504944564944";
        let saitek = "075C06A3-0000-0000-0000-504944564944";
        let mad_catz = "22210738-0000-0000-0000-504944564944";
        for (name, id, grip) in [
            ("L-VPC Throttle MT-50CM3", virpil, Some(Grip::MongoostThrottle)),
            ("VPC MongoosT-50CM3 Throttle", virpil, Some(Grip::MongoostThrottle)),
            ("L-VPC Throttle MT-50CM2", virpil, None),
            ("L-VPC Stick MT-50CM3", virpil, None),
            ("L-VPC Throttle MT-50CM3", mad_catz, None),
            ("Saitek X52 Flight Control System", saitek, Some(Grip::X52)),
            ("Saitek X52 Pro Flight Control System", saitek, None),
            ("X52 Professional H.O.T.A.S.", saitek, None),
            ("Saitek X52 Flight Control System", virpil, None),
            ("Saitek Pro Flight X-56 Rhino Stick", mad_catz, Some(Grip::X56Stick)),
            ("Saitek Pro Flight X-56 Rhino Throttle", mad_catz, Some(Grip::X56Throttle)),
            ("Logitech X56", mad_catz, None),
        ] {
            assert_eq!(known_grip(name, id), grip, "{name} {id}");
        }
        assert_eq!(Grip::guess("L-VPC Throttle MT-50CM2"), None, "a throttle wears no grip");
        assert_eq!(Grip::offered("X52 Professional H.O.T.A.S.", saitek), [Grip::X52]);
        assert_eq!(Grip::offered("Logitech X56", mad_catz), [Grip::X56Stick, Grip::X56Throttle]);
        assert!(Grip::offered("L-VPC MongoosT-50CM3", virpil).contains(&Grip::MongoostThrottle));
        assert!(!Grip::offered("RIGHT VPC Stick WarBRD-D", virpil).contains(&Grip::MongoostThrottle));
    }

    /// A control of a device that is taught in carries a slot of its own and no number; every other one an input.
    #[test]
    fn a_device_that_is_taught_in_claims_no_number() {
        let mut slots = std::collections::BTreeSet::new();
        for (grip, ..) in Grip::ALL {
            for control in grip.layout().inputs() {
                assert_eq!(crate::stick_learn::is_slot(control.input), grip.is_learned(), "{grip:?} {}", control.input);
                if grip.is_learned() {
                    assert_eq!(control.label, learned::NO_NUMBER, "{grip:?} {}", control.input);
                    assert!(slots.insert(control.input), "{grip:?}: {} is there twice", control.input);
                    assert!(!control.only_bound, "{grip:?}: {} shows always", control.input);
                }
            }
            assert_eq!(grip.layout().base.is_some(), grip.second_picture().is_some(), "{grip:?}");
        }
        assert!(slots.len() > 150, "{}", slots.len());
    }

    /// Every place of a device that is taught in lies on one of its pictures and nowhere twice; no box covers another
    /// box or a picture, and no picture covers another.
    #[test]
    fn every_place_of_a_device_that_is_taught_in_lies_on_a_picture_and_nothing_covers_anything() {
        let apart = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
            a.2 <= b.0 + 0.01 || b.2 <= a.0 + 0.01 || a.3 <= b.1 + 0.01 || b.3 <= a.1 + 0.01
        };
        for (grip, ..) in Grip::ALL.into_iter().filter(|(grip, ..)| grip.is_learned()) {
            let layout = grip.layout();
            let mut pictures = vec![layout.picture];
            pictures.extend(grip.more_pictures().map(|(_, rect)| rect));
            for (n, a) in pictures.iter().enumerate() {
                for b in &pictures[n + 1..] {
                    assert!(apart(*a, *b), "{grip:?}: the picture {a:?} covers {b:?}");
                }
            }
            let places: Vec<(f32, f32)> = layout.groups.iter().flat_map(Group::places).collect();
            for (n, place) in places.iter().enumerate() {
                assert!(
                    pictures.iter().any(|p| place.0 > p.0 && place.0 < p.2 && place.1 > p.1 && place.1 < p.3),
                    "{grip:?}: the place {place:?} lies on no picture"
                );
                for other in &places[n + 1..] {
                    let distance = (place.0 - other.0).hypot(place.1 - other.1);
                    assert!(distance > 8.0, "{grip:?}: two places at {place:?} and {other:?}");
                }
            }
            // No line runs through the place of another control.
            for (n, group) in layout.groups.iter().enumerate() {
                let from = group.anchor;
                let to = line_end(from, layout.box_of(group, group.controls.len()));
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                for (m, other) in layout.groups.iter().enumerate().filter(|(m, _)| *m != n) {
                    let at = other.anchor;
                    let along = ((at.0 - from.0) * dx + (at.1 - from.1) * dy) / (dx * dx + dy * dy);
                    let along = along.clamp(0.0, 1.0);
                    let off = (from.0 + dx * along - at.0).hypot(from.1 + dy * along - at.1);
                    assert!(off > 6.0, "{grip:?}: line {n} runs through the place of group {m}");
                }
            }
            let boxes: Vec<_> = layout.groups.iter().map(|group| layout.box_of(group, group.controls.len())).collect();
            for (n, a) in boxes.iter().enumerate() {
                for b in &boxes[n + 1..] {
                    assert!(apart(*a, *b), "{grip:?}: the box {a:?} covers {b:?}");
                }
                for picture in &pictures {
                    assert!(apart(*a, *picture), "{grip:?}: the box {a:?} covers a picture");
                }
            }
        }
    }

    /// The controls follow the sheets of the makers: the end of the right grip of the MongoosT has its seven
    /// controls, its first four switches report one button each, the trigger of
    /// the X52 has two stages and the wheel of its throttle clicks while its hat does not.
    #[test]
    fn the_controls_follow_the_sheets_of_the_makers() {
        let slots = |grip: Grip, start: &str| -> Vec<&'static str> {
            grip.layout().inputs().map(|c| c.input).filter(|input| input.starts_with(start)).collect()
        };
        let mongoost = Grip::MongoostThrottle;
        for (start, count) in [
            ("@mt_rad_oben_", 2),
            ("@mt_rad_hat_", 5),
            ("@mt_hat_oben_", 5),
            ("@mt_hat_unten_", 5),
            ("@mt_taste_links_", 1),
            ("@mt_taste_rechts_", 1),
            ("@mt_knopf_rot_", 1),
            ("@mt_ministick_", 3),
            ("@mt_hat_finger_", 5),
            ("@mt_rad_finger_", 1),
            ("@mt_schalter_", 3),
            ("@mt_taste_rund_", 1),
            ("@mt_kipp1_", 1),
            ("@mt_kipp2_", 1),
            ("@mt_kipp3_", 1),
            ("@mt_kipp4_", 1),
            ("@mt_kipp5_", 2),
            ("@mt_kipp6_", 2),
            ("@mt_kipp7_", 2),
        ] {
            assert_eq!(slots(mongoost, start).len(), count, "{start}");
        }
        assert_eq!(slots(Grip::X52, "@x52_abzug_"), ["@x52_abzug_stufe1", "@x52_abzug_stufe2"]);
        assert_eq!(slots(Grip::X52, "@x52_schub_rad_").len(), 3, "up, down and press");
        assert_eq!(slots(Grip::X52, "@x52_schub_hat_").len(), 4, "no press");
        // The wheel and the hat of the X52 throttle show on its finger side.
        let side = learned::X52_SIDE_PIC.rect;
        for group in Grip::X52.layout().groups {
            let on_side = group.anchor.0 < side.2 && group.anchor.1 > side.1;
            let finger = group.controls[0].input.starts_with("@x52_schub_rad_")
                || group.controls[0].input.starts_with("@x52_schub_hat_");
            assert_eq!(on_side, finger, "{}", group.controls[0].input);
        }
    }

    /// Every grip has each of the 32 buttons and the five axes once, and every box lies on the page.
    #[test]
    fn every_grip_has_each_input_once_and_its_boxes_on_the_page() {
        // The pedals have three axes and no button, the SOL-R 2 has 44 buttons on a taller page: their own tests.
        for (grip, ..) in Grip::ALL.into_iter().filter(|(grip, ..)| grip.is_alpha()) {
            let layout = grip.layout();
            let mut inputs: Vec<&str> = layout.inputs().map(|control| control.input).collect();
            inputs.sort_unstable();
            let before = inputs.len();
            inputs.dedup();
            assert_eq!(before, inputs.len(), "{grip:?}: an input twice");
            let buttons = (1..=32).filter(|n| *n != 3).map(|n| format!("button{n}"));
            for wanted in buttons.chain(["x", "y", "z", "rotx", "roty", "slider1"].map(String::from)) {
                assert!(inputs.contains(&wanted.as_str()), "{grip:?}: {wanted} missing");
            }
            let (l, t, r, b) = layout.extent();
            assert!(l >= 0.0 && t >= 0.0 && r <= PAGE.0 && b <= PAGE.1, "{grip:?}: {:?}", layout.extent());
            for group in layout.groups {
                let (pl, pt, pr, pb) = layout.picture;
                let (x, y) = group.anchor;
                assert!(x > pl && x < pr && y > pt && y < pb, "{grip:?}: the anchor {x},{y} lies off the grip");
            }
        }
    }

    /// The two hands are mirror images: the box of each control of the left grip stands where the mirrored box of the
    /// right one stands, and each anchor lies on the mirrored side of the grip, within a few points of the place
    /// the mirror gives (the two pictures are not exact mirror images).
    #[test]
    fn the_left_grip_mirrors_the_right_one() {
        let (right, left) = (&ALPHA_PRIME_RIGHT, &ALPHA_PRIME_LEFT);
        assert_eq!(right.picture, left.picture, "one place for both pictures");
        let middle = (right.picture.0 + right.picture.2) / 2.0;
        for (r, l) in right.groups.iter().zip(left.groups) {
            assert_eq!(r.controls.len(), l.controls.len());
            let (rl, rt, rr, rb) = right.box_of(r, r.controls.len());
            let (ll, lt, lr, lb) = left.box_of(l, l.controls.len());
            assert!((rl + lr - 2.0 * middle).abs() < 0.6 && (rr + ll - 2.0 * middle).abs() < 0.6, "{:?}", r.element);
            assert!((rt - lt).abs() < 0.6 && (rb - lb).abs() < 0.6, "{:?}", r.element);
            assert!((r.anchor.0 + l.anchor.0 - 2.0 * middle).abs() < 30.0, "{:?} {:?}", r.anchor, l.anchor);
            assert!((r.anchor.1 - l.anchor.1).abs() < 12.0, "{:?} {:?}", r.anchor, l.anchor);
        }
    }

    /// Whether the segments a-b and c-d cross each other.
    fn cross(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> bool {
        let o = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
        o(a, b, c) * o(a, b, d) < 0.0 && o(c, d, a) * o(c, d, b) < 0.0
    }

    /// The first two of the points that lie closer together than `least` points.
    fn two_close(points: &[(f32, f32)], least: f32) -> Option<(usize, usize)> {
        for (n, a) in points.iter().enumerate() {
            for (k, b) in points.iter().enumerate().skip(n + 1) {
                if (a.0 - b.0).hypot(a.1 - b.1) < least {
                    return Some((n, k));
                }
            }
        }
        None
    }

    /// Whether a block of buttons has one mark for each of its buttons, and no mark for anything else.
    fn marks_fit(group: &Group) -> bool {
        let block = group.element == Element::Button && group.controls.len() > 1;
        let each = group.controls.iter().all(|control| group.marks.iter().any(|mark| mark.input == control.input));
        let only = group.marks.iter().all(|mark| group.controls.iter().any(|control| control.input == mark.input));
        only && (!block || (each && group.marks.len() == group.controls.len()))
    }

    /// The check for places that lie on each other can turn red.
    #[test]
    fn the_checks_for_shared_places_and_missing_marks_see_them() {
        assert_eq!(two_close(&[(10.0, 10.0), (200.0, 40.0), (12.0, 11.0)], 6.0), Some((0, 2)));
        assert_eq!(two_close(&[(10.0, 10.0), (200.0, 40.0), (30.0, 11.0)], 6.0), None);
        const CONTROLS: [Control; 2] = [c("button1", "1", Press), c("button2", "2", Press)];
        const ONE: [Mark; 1] = [m("button1", (1.0, 1.0))];
        const BOTH: [Mark; 2] = [m("button1", (1.0, 1.0)), m("button2", (9.0, 1.0))];
        const STRANGE: [Mark; 1] = [m("button9", (1.0, 1.0))];
        assert!(!marks_fit(&g(Element::Button, (5.0, 5.0), (0.0, 0.0), &CONTROLS)));
        assert!(!marks_fit(&g(Element::Button, (5.0, 5.0), (0.0, 0.0), &CONTROLS).marked(&ONE)));
        assert!(!marks_fit(&g(Element::Button, (5.0, 5.0), (0.0, 0.0), &CONTROLS).marked(&STRANGE)));
        assert!(marks_fit(&g(Element::Button, (5.0, 5.0), (0.0, 0.0), &CONTROLS).marked(&BOTH)));
        assert!(marks_fit(&g(Element::Hat, (5.0, 5.0), (0.0, 0.0), &CONTROLS)));
    }

    /// No two buttons stand on the same place of a picture (the four directions of a hat are one place), and every
    /// button of a block of buttons has its own mark.
    #[test]
    fn no_two_buttons_share_a_place_and_each_button_of_a_block_is_marked() {
        for (grip, ..) in Grip::ALL {
            let layout = grip.layout();
            let mut places = Vec::new();
            let mut whose = Vec::new();
            for group in layout.groups {
                assert!(marks_fit(group), "{grip:?}: the marks of {} do not fit its buttons", group.controls[0].input);
                for place in group.places() {
                    places.push(place);
                    whose.push(group.controls[0].input);
                }
            }
            if let Some((n, k)) = two_close(&places, 6.0) {
                panic!("{grip:?}: {} and {} stand on the same place", whose[n], whose[k]);
            }
        }
    }

    /// The check for crossing lines can turn red: two lines that cross are seen, two that run side by side are not.
    #[test]
    fn the_check_for_crossing_lines_sees_a_crossing() {
        assert!(cross((0.0, 0.0), (10.0, 10.0), (0.0, 10.0), (10.0, 0.0)));
        assert!(!cross((0.0, 0.0), (10.0, 0.0), (0.0, 5.0), (10.0, 5.0)));
        // Two boxes of one side stood the wrong way round make their lines cross.
        assert!(cross((100.0, 10.0), (0.0, 40.0), (100.0, 30.0), (0.0, 10.0)));
    }

    /// No line crosses another, and none runs over a box that is not its own: the boxes stand in the order of
    /// their places on each side.
    #[test]
    fn no_line_crosses_another_and_none_runs_over_a_foreign_box() {
        for (grip, ..) in Grip::ALL {
            let layout = grip.layout();
            let lines: Vec<((f32, f32), (f32, f32))> = layout
                .groups
                .iter()
                .map(|g| (g.anchor, line_end(g.anchor, layout.box_of(g, g.controls.len()))))
                .collect();
            for (n, a) in lines.iter().enumerate() {
                for (m, b) in lines.iter().enumerate().skip(n + 1) {
                    assert!(!cross(a.0, a.1, b.0, b.1), "{grip:?}: lines {n} and {m} cross");
                }
                for (m, g) in layout.groups.iter().enumerate().filter(|(m, _)| *m != n) {
                    let (l, t, r, b) = layout.box_of(g, g.controls.len());
                    for step in 1..40 {
                        let f = step as f32 / 40.0;
                        let (x, y) = (a.0.0 + (a.1.0 - a.0.0) * f, a.0.1 + (a.1.1 - a.0.1) * f);
                        assert!(!(x > l && x < r && y > t && y < b), "{grip:?}: line {n} runs over box {m}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_line_meets_the_side_that_faces_the_grip() {
        let r#box = (100.0, 50.0, 200.0, 100.0);
        assert_eq!(line_end((300.0, 70.0), r#box), (200.0, 70.0));
        assert_eq!(line_end((10.0, 300.0), r#box), (100.0, 100.0));
        assert_eq!(line_end((150.0, 300.0), r#box), (150.0, 100.0));
        assert_eq!(line_end((150.0, 0.0), r#box), (150.0, 50.0));
    }

    #[test]
    fn the_areas_follow_the_actionmaps() {
        assert_eq!(Area::of_map("spaceship_weapons"), Area::Combat);
        assert_eq!(Area::of_map("turret_movement"), Area::Combat);
        assert_eq!(Area::of_map("spaceship_quantum"), Area::Navigation);
        assert_eq!(Area::of_map("spaceship_scanning"), Area::Scan);
        assert_eq!(Area::of_map("spaceship_mining"), Area::Mining);
        assert_eq!(Area::of_map("tractor_beam"), Area::Salvage);
        assert_eq!(Area::of_map("zero_gravity_eva"), Area::OnFoot);
        assert_eq!(Area::of_map("vehicle_driver"), Area::Vehicle);
        assert_eq!(Area::of_map("seat_general"), Area::General);
    }

    fn entry(input: &str, action: &str, section: &str, source: Source) -> Entry {
        Entry {
            input: input.into(),
            action: action.into(),
            section: section.into(),
            kind: Some(Kind::Joystick),
            source,
        }
    }

    /// The lever on the base is pulled, on both grips, with an arrow toward the side it lies on.
    #[test]
    fn the_lever_is_pulled() {
        for (grip, ..) in Grip::ALL.into_iter().filter(|(grip, ..)| grip.is_alpha()) {
            let layout = grip.layout();
            let lever: Vec<&Control> =
                layout.groups.iter().filter(|g| g.element == Element::Lever).flat_map(|g| g.controls.iter()).collect();
            assert_eq!(lever.len(), 2, "{grip:?}: the axis and the button");
            assert_eq!((lever[0].input, lever[0].only_bound), ("slider1", false), "{grip:?}: the axis always shows");
            assert_eq!(lever[0].motion, Motion::Pull, "{grip:?}");
            assert_eq!((lever[1].input, lever[1].only_bound), ("button32", true), "{grip:?}: the button only if bound");
        }
        assert_eq!(Motion::Pull.text_key(), "s_jk_m_ziehen");
        assert_ne!(Motion::Pull.icon(true), Motion::Pull.icon(false));
    }

    /// What the grip has no place for is listed apart, in the order of the game, and what it has a place for is not.
    #[test]
    fn the_inputs_without_a_place_on_the_grip_are_listed_apart() {
        let layout = Grip::AlphaPrimeRight.layout();
        let on = |input: &str| {
            vec![Bound { action: "a".into(), input: input.into(), mine: true, area: Area::General, group: "g".into() }]
        };
        let mut bound: BTreeMap<String, Vec<Bound>> = BTreeMap::new();
        for input in ["slider2", "button33", "hat1_up", "slider1", "button3", "rotz", "button8", "button128"] {
            bound.insert(input.to_string(), on(input));
        }
        bound.insert("button40".into(), Vec::new());
        assert_eq!(
            extras(Some(layout), &bound, &[]),
            ["rotz", "slider2", "button3", "button33", "button128", "hat1_up"]
        );
        // Without a grip every input with something on it is listed, a lost one too (once).
        let lost = ["button8".to_string(), "button50".to_string()];
        let all = extras(None, &bound, &lost);
        assert_eq!(all.len(), 9, "{all:?}");
        assert!(all.contains(&"button8".to_string()) && all.contains(&"button50".to_string()));
        assert_eq!(
            extras(Some(layout), &bound, &lost),
            ["rotz", "slider2", "button3", "button33", "button50", "button128", "hat1_up"],
            "a lost input without a place on the grip comes in its order, one with a place does not"
        );
    }

    /// An action the player rebound only for the gamepad keeps its factory binding on the joystick, and one the
    /// player did not touch at all keeps it too.
    #[test]
    fn an_action_rebound_for_the_gamepad_keeps_its_factory_place_on_the_stick() {
        let profile = Profile::from_xml(
            r#"<profile><actionmap name="spaceship_movement">
  <action name="v_pitch" UILabel="@a" joystick="js1_y" gamepad="gp1_thumbly"/>
  <action name="v_yaw" UILabel="@b" joystick="js1_x" gamepad="gp1_thumblx"/>
 </actionmap></profile>"#,
        )
        .expect("profile");
        let own = crate::joysticks::bindings_from_text(
            r#"<ActionMaps><ActionProfiles><actionmap name="spaceship_movement">
  <action name="v_yaw"><rebind input="gp1_thumbrx"/></action>
 </actionmap></ActionProfiles></ActionMaps>"#,
        );
        let devices = crate::controls::view(crate::controls::View::All, &own, &profile);
        let bound = bindings(&devices, &profile, 1, None);
        let on = |input: &str| bound.get(input).map(|on| on.iter().map(|b| b.action.as_str()).collect::<Vec<_>>());
        assert_eq!(on("x"), Some(vec!["v_yaw"]), "rebound for the gamepad only");
        assert_eq!(on("y"), Some(vec!["v_pitch"]), "not touched");
        assert!(bound["x"].iter().all(|b| !b.mine), "it is the factory binding that shows");
    }

    /// The yaw stands in the ship, in the vehicle and in a turret with the same factory input: it shows once on its
    /// input, in the place where it is flown, and the other actions on that input count after it.
    #[test]
    fn the_same_action_in_several_maps_shows_once_where_it_is_flown() {
        let profile = Profile::from_xml(
            r#"<profile>
 <actionmap name="turret_main"><action name="v_yaw" UILabel="@a" joystick="js1_x"/></actionmap>
 <actionmap name="spaceship_movement"><action name="v_yaw" UILabel="@a" joystick="js1_x"/></actionmap>
 <actionmap name="vehicle_driver"><action name="v_yaw" UILabel="@a" joystick="js1_x"/>
   <action name="v_other" UILabel="@o" joystick="js1_x"/></actionmap>
</profile>"#,
        )
        .expect("profile");
        let devices = crate::controls::view(crate::controls::View::All, &[], &profile);
        let bound = bindings(&devices, &profile, 1, None);
        let on: Vec<(&str, &str, Area)> = bound["x"].iter().map(|b| (&*b.action, &*b.group, b.area)).collect();
        assert_eq!(
            on,
            [("v_yaw", "spaceship_movement", Area::Navigation), ("v_other", "vehicle_driver", Area::Vehicle)],
            "once, flown first, the other action behind it"
        );
        // A line of the player stays in the `actionmap` of its file where the profile has the action there.
        let own = crate::joysticks::bindings_from_text(
            r#"<ActionMaps><ActionProfiles><actionmap name="turret_main">
  <action name="v_yaw"><rebind input="js1_z"/></action>
 </actionmap></ActionProfiles></ActionMaps>"#,
        );
        let devices = crate::controls::view(crate::controls::View::All, &own, &profile);
        let z = &bindings(&devices, &profile, 1, None)["z"];
        assert_eq!((z[0].group.as_str(), z[0].area, z[0].mine), ("turret_main", Area::Combat, true));
    }

    /// The yaw stands in the ship and in the vehicle. A line of the player on the gamepad in the ship and one on a
    /// stick in the vehicle leave the factory yaw of the ship on the first stick: a line in one `actionmap` takes
    /// the factory binding of that one only.
    #[test]
    fn a_line_in_one_map_takes_the_factory_binding_of_that_map_only() {
        let profile = Profile::from_xml(
            r#"<profile>
 <actionmap name="spaceship_movement"><action name="v_yaw" UILabel="@y" joystick="js1_x" gamepad="gp1_thumblx"/></actionmap>
 <actionmap name="vehicle_driver"><action name="v_yaw" UILabel="@y" joystick="js1_x" gamepad="gp1_thumblx"/></actionmap>
</profile>"#,
        )
        .expect("profile");
        let own = crate::joysticks::bindings_from_text(
            r#"<ActionMaps><ActionProfiles>
 <actionmap name="spaceship_movement"><action name="v_yaw"><rebind input="gp1_thumbrx"/></action></actionmap>
 <actionmap name="vehicle_driver"><action name="v_yaw"><rebind input="js2_x"/></action></actionmap>
</ActionProfiles></ActionMaps>"#,
        );
        let devices = crate::controls::view(crate::controls::View::All, &own, &profile);
        let first = bindings(&devices, &profile, 1, None);
        let on: Vec<(&str, &str, bool)> = first["x"].iter().map(|b| (&*b.action, &*b.group, b.mine)).collect();
        assert_eq!(on, [("v_yaw", "spaceship_movement", false)], "the factory yaw of the ship stays");
        let second = bindings(&devices, &profile, 2, None);
        assert_eq!(second["x"].iter().map(|b| (&*b.group, b.mine)).collect::<Vec<_>>(), [("vehicle_driver", true)]);
    }

    /// An action with several `rebind`s (the keyboard first, then the stick, or two buttons of one stick) has each
    /// of them on its input: none is lost behind the first.
    #[test]
    fn every_rebind_of_an_action_lands_on_its_input() {
        let profile = Profile::from_xml(
            r#"<profile><actionmap name="seat_general">
  <action name="v_toggle_all_doors" UILabel="@d" keyboard="period"/>
  <action name="v_eject" UILabel="@e" joystick="js1_button9"/>
 </actionmap></profile>"#,
        )
        .expect("profile");
        let own = crate::joysticks::bindings_from_text(
            r#"<ActionMaps><ActionProfiles><actionmap name="seat_general">
  <action name="v_toggle_all_doors" activationMode="press"><rebind input="kb1_period"/><rebind input="js2_button10"/></action>
  <action name="v_eject"><rebind input="js1_button4"/><rebind input="js1_button5"/><rebind input="kb1_x"/></action>
 </actionmap></ActionProfiles></ActionMaps>"#,
        );
        let devices = crate::controls::view(crate::controls::View::All, &own, &profile);
        let doors = bindings(&devices, &profile, 2, None);
        assert_eq!(
            doors["button10"][0].action, "v_toggle_all_doors",
            "the second rebind: the stick after the keyboard"
        );
        let first = bindings(&devices, &profile, 1, None);
        assert_eq!(first["button4"][0].action, "v_eject");
        assert_eq!(first["button5"][0].action, "v_eject", "two buttons of one stick for one action");
        assert!(!first.contains_key("button9"), "the factory button is no longer used: the player moved it");
    }

    #[test]
    fn the_bindings_of_one_stick_land_on_their_inputs() {
        let devices: Devices = vec![
            (
                "js1".into(),
                vec![
                    entry("button8", "v_weapon_fire", "spaceship_weapons", Source::Mine),
                    entry("rctrl+button8", "v_eject", "seat_general", Source::Default),
                    entry("x", "v_strafe_lateral", "spaceship_movement", Source::Default),
                    entry("button9", "v_mining_fire", "spaceship_mining", Source::Mine),
                ],
            ),
            ("js2".into(), vec![entry("button8", "v_quantum", "spaceship_quantum", Source::Mine)]),
        ];
        let profile = Profile::default();
        let all = bindings(&devices, &profile, 1, None);
        let on_eight: Vec<&str> = all["button8"].iter().map(|b| b.action.as_str()).collect();
        assert_eq!(on_eight, ["v_weapon_fire", "v_eject"]);
        assert!(all["button8"][0].mine && !all["button8"][1].mine);
        assert_eq!(all["button8"][0].area, Area::Combat);
        assert_eq!(all["x"][0].area, Area::Navigation);
        assert_eq!(bindings(&devices, &profile, 2, None)["button8"][0].action, "v_quantum");
        let mining = bindings(&devices, &profile, 1, Some(Scene::Mining));
        assert!(mining.contains_key("button9") && !mining.contains_key("x"), "{mining:?}");
        assert!(mining.contains_key("button8"), "the seat stands in the scene of mining as well");
        assert_eq!(mining["button8"].len(), 1, "the weapons are no part of mining");
    }

    #[test]
    fn the_flip_trigger_has_two_stages_and_the_trigger_behind_it_two_places() {
        for layout in [&ALPHA_PRIME_LEFT, &ALPHA_PRIME_RIGHT] {
            let motions = |element: Element| -> Vec<(&str, Motion)> {
                layout
                    .groups
                    .iter()
                    .filter(|group| group.element == element)
                    .flat_map(|group| group.controls.iter().map(|control| (control.input, control.motion)))
                    .collect()
            };
            assert_eq!(motions(Element::Rear), [("button4", Motion::Forward), ("button5", Motion::Back)]);
            assert_eq!(motions(Element::Flap), [("button1", Motion::Stage1), ("button2", Motion::Stage2)]);
        }
        assert_ne!(Motion::Forward.icon(true), Motion::Forward.icon(false), "the front faces the other way");
        assert_eq!(Motion::Forward.icon(true), Motion::Back.icon(false));
        assert_eq!(Motion::Forward.icon(true), "arrow-left-to-line", "the front of a left-hand grip points left");
    }

    /// Where the group of an input meets the grip.
    fn anchor_of(layout: &Layout, input: &str) -> (f32, f32) {
        let group = layout.groups.iter().find(|group| group.controls.iter().any(|control| control.input == input));
        group.unwrap_or_else(|| panic!("a group holds {input}")).anchor
    }

    /// The field of the names of the group of an input.
    fn field_of(layout: &Layout, input: &str) -> (f32, f32) {
        let group = layout.groups.iter().find(|group| group.controls.iter().any(|control| control.input == input));
        group.unwrap_or_else(|| panic!("a group holds {input}")).field
    }

    #[test]
    fn the_buttons_of_the_flip_trigger_sit_at_the_front_and_those_behind_it_further_back() {
        // Measured on the grip by the owner: 1 and 2 on the flip trigger at the front, 4 and 5 on the trigger behind
        // it; the left-hand grip is the mirror image.
        assert_eq!(anchor_of(&ALPHA_PRIME_RIGHT, "button1"), (475.9, 226.1));
        assert_eq!(anchor_of(&ALPHA_PRIME_RIGHT, "button2"), (475.9, 226.1));
        assert_eq!(anchor_of(&ALPHA_PRIME_RIGHT, "button4"), (442.7, 247.5));
        assert_eq!(anchor_of(&ALPHA_PRIME_RIGHT, "button5"), (442.7, 247.5));
        assert_eq!(anchor_of(&ALPHA_PRIME_LEFT, "button1"), (367.3, 227.7));
        assert_eq!(anchor_of(&ALPHA_PRIME_LEFT, "button5"), (399.7, 247.5));
        for layout in [&ALPHA_PRIME_RIGHT, &ALPHA_PRIME_LEFT] {
            // The front point lies above the one behind it, so its box stands above the other: the lines do not cross.
            let (front, behind) = (anchor_of(layout, "button1"), anchor_of(layout, "button4"));
            assert!(front.1 < behind.1, "the flip trigger lies further up in the picture");
            assert!(
                field_of(layout, "button1").1 < field_of(layout, "button4").1,
                "the box of the upper point stands above the box of the lower one"
            );
        }
    }

    #[test]
    fn the_modifiers_and_the_line_of_an_input_are_told_apart() {
        assert_eq!(modifiers_of("rctrl+button8"), vec!["rctrl".to_string()]);
        assert_eq!(modifiers_of("lshift+ralt+button8"), vec!["lshift".to_string(), "ralt".to_string()]);
        assert!(modifiers_of("button8").is_empty() && modifiers_of("").is_empty());
        assert_eq!(split_line("js2_rctrl+Button8"), Some((2, "rctrl+button8".to_string())));
        assert_eq!(split_line("js1_x"), Some((1, "x".to_string())));
        assert_eq!(split_line("kb1_f"), None);
        assert_eq!(split_line("js_x"), None);
        assert_eq!(split_line("js3_"), None);
    }

    /// The SOL-R 2 tells its side by its name; another vendor, a name without a side or with both is no SOL-R 2.
    #[test]
    fn the_sol_r_2_is_told_by_its_name_and_its_vendor() {
        let id = "{042A044F-0000-0000-0000-504944564944}";
        assert_eq!(sol_r_grip("Sol-R [L] Flightstick", id), Some(Grip::SolRLeft));
        assert_eq!(
            sol_r_grip("Sol-R [R] Flightstick", "{0422044F-0000-0000-0000-504944564944}"),
            Some(Grip::SolRRight)
        );
        assert_eq!(sol_r_grip("SOL-R [r] FLIGHTSTICK", ""), Some(Grip::SolRRight), "no id: the name decides");
        assert_eq!(sol_r_grip("Sol-R [L] Flightstick", "{042A3344-0000-0000-0000-504944564944}"), None, "Virpil");
        assert_eq!(sol_r_grip("Sol-R Flightstick", id), None, "no side");
        assert_eq!(sol_r_grip("Sol-R [L][R] Flightstick", id), None, "both sides");
        assert_eq!(sol_r_grip("T.16000M", id), None);
        assert!(is_stick("Sol-R [L] Flightstick"), "a stick, not pedals or a throttle");
        for grip in [Grip::SolRLeft, Grip::SolRRight] {
            assert!(grip.is_sol_r() && !grip.is_alpha() && !grip.is_pedals(), "{grip:?}");
            assert_eq!(Grip::from_word(grip.word()), Some(grip));
            assert!(grip.layout().base.is_some(), "grip and base");
        }
        assert!(Grip::SolRRight.is_right_hand() && !Grip::SolRLeft.is_right_hand());
        assert!(Grip::AlphaPrimeRight.is_right_hand() && !Grip::AlphaPrimeLeft.is_right_hand());
    }

    /// Both sticks have the buttons 1 to 44 once each, and the axes of the grip and the slider; nothing else.
    #[test]
    fn the_sol_r_2_has_each_button_from_1_to_44_in_exactly_one_box() {
        for grip in [Grip::SolRLeft, Grip::SolRRight] {
            let layout = grip.layout();
            let mut inputs: Vec<&str> = layout.inputs().map(|control| control.input).collect();
            inputs.sort_unstable();
            let mut wanted: Vec<String> = (1..=44).map(|n| format!("button{n}")).collect();
            wanted.extend(["x", "y", "rotz", "slider1"].map(String::from));
            wanted.sort_unstable();
            assert_eq!(inputs, wanted.iter().map(String::as_str).collect::<Vec<_>>(), "{grip:?}");
            for n in 1..=44 {
                let boxes = layout
                    .groups
                    .iter()
                    .filter(|group| group.controls.iter().any(|control| control.input == format!("button{n}")))
                    .count();
                assert_eq!(boxes, 1, "{grip:?}: button {n} stands in {boxes} boxes");
            }
            // The label of each button is its number.
            for control in layout.inputs().filter(|control| control.input.starts_with("button")) {
                assert_eq!(format!("button{}", control.label), control.input, "{grip:?}");
            }
        }
    }

    /// Nothing is said about what is not known: the two stages or two directions of the trigger and of the short
    /// lever, and the way the knob turns, stay plain; no axis of the thumb stick is drawn.
    #[test]
    fn the_sol_r_2_names_nothing_that_is_not_known() {
        let layout = Grip::SolRRight.layout();
        let motion_of =
            |input: &str| layout.inputs().find(|control| control.input == input).map(|control| control.motion);
        for input in ["button24", "button25", "button26", "button27", "button28", "button29"] {
            assert_eq!(motion_of(input), Some(Motion::Press), "{input}");
        }
        assert_eq!(motion_of("button9"), motion_of("button10"), "no direction is named for the knob");
        assert_eq!(motion_of("button11"), Some(Motion::Press));
        assert_eq!(motion_of("button1"), Some(Motion::Up));
        assert_eq!(motion_of("button2"), Some(Motion::Down));
        let axes: Vec<&str> =
            layout.inputs().map(|control| control.input).filter(|input| !input.starts_with("button")).collect();
        assert_eq!(axes.len(), 4, "x, y, rZ and the slider only: {axes:?}");
        // The button 28 sits at the front under the grip: its line ends at the front edge, which is the right
        // edge of the picture of the left grip and the left edge of the picture of the right grip.
        let middle = (SOL_GRIP_PICTURE.0 + SOL_GRIP_PICTURE.2) / 2.0;
        assert!(anchor_of(&SOL_R_LEFT, "button28").0 > middle, "front of the left grip: right");
        assert!(anchor_of(&SOL_R_RIGHT, "button28").0 < middle, "front of the right grip: left");
    }

    fn bound(action: &str, input: &str, area: Area) -> Bound {
        Bound { action: action.into(), input: input.into(), mine: true, area, group: "g".into() }
    }

    /// With the hat sent as a point of view the directions are `hat1_up` and so on, else the buttons 41 to 44 (right
    /// stick) or 31 to 34 (left stick): both ways to write one direction land in one box, the middle stays.
    #[test]
    fn the_hat_as_a_point_of_view_and_as_buttons_land_in_the_same_box() {
        let table = [
            (
                Grip::SolRRight,
                [
                    ("button42", "hat1_up"),
                    ("button44", "hat1_down"),
                    ("button41", "hat1_left"),
                    ("button43", "hat1_right"),
                ],
            ),
            (
                Grip::SolRLeft,
                [
                    ("button32", "hat1_up"),
                    ("button34", "hat1_down"),
                    ("button31", "hat1_left"),
                    ("button33", "hat1_right"),
                ],
            ),
        ];
        for (grip, pairs) in table {
            for (button, hat) in pairs {
                assert_eq!(grip.pov_input(button), Some(hat), "{grip:?}");
                assert_eq!(grip.pov_button(hat), Some(button), "{grip:?}");
                assert!(grip.layout().inputs().any(|control| control.input == button), "{grip:?}: {button} has a box");
            }
            let middle = if grip == Grip::SolRRight { "button40" } else { "button30" };
            assert_eq!(grip.pov_input(middle), None, "the middle is never a point of view");
            assert_eq!(grip.pov_button("hat1_center"), None);
            // The hat of the other side stays buttons.
            let other = if grip == Grip::SolRRight { "button32" } else { "button42" };
            assert_eq!(grip.pov_input(other), None);
            let mut on: BTreeMap<String, Vec<Bound>> = BTreeMap::new();
            on.insert(
                pairs[0].1.into(),
                vec![bound("v_a", pairs[0].1, Area::Combat), bound("v_both", pairs[0].1, Area::General)],
            );
            on.insert(
                pairs[0].0.into(),
                vec![bound("v_both", pairs[0].0, Area::Navigation), bound("v_b", pairs[0].0, Area::Scan)],
            );
            on.insert(pairs[1].1.into(), vec![bound("v_c", pairs[1].1, Area::Mining)]);
            on.insert("hat2_up".into(), vec![bound("v_other", "hat2_up", Area::General)]);
            on.insert("button1".into(), vec![bound("v_toggle", "button1", Area::General)]);
            grip.merge_pov(&mut on);
            assert!(!on.contains_key(pairs[0].1) && !on.contains_key(pairs[1].1), "{grip:?}: no hat key is left");
            let names = |input: &str| on[input].iter().map(|b| b.action.as_str()).collect::<Vec<_>>();
            assert_eq!(names(pairs[0].0), ["v_both", "v_b", "v_a"], "{grip:?}: the action on both stays once");
            assert_eq!(names(pairs[1].0), ["v_c"], "{grip:?}");
            assert!(on.contains_key("hat2_up") && on.contains_key("button1"), "{grip:?}: the rest is not touched");
        }
        // The grips of the Virpil know no point of view of their own.
        assert_eq!(Grip::AlphaPrimeRight.pov_input("button9"), None);
        assert_eq!(Grip::AlphaPrimeLeft.pov_button("hat1_up"), None);
        let mut on: BTreeMap<String, Vec<Bound>> = BTreeMap::new();
        on.insert("hat1_up".into(), vec![bound("v_a", "hat1_up", Area::Combat)]);
        Grip::AlphaPrimeRight.merge_pov(&mut on);
        assert!(on.contains_key("hat1_up") && on.len() == 1);
    }

    /// Both SOL-R 2 maps: the pictures keep their shape, the grip lies above the base, the boxes stand in two
    /// columns beside the pictures and do not touch each other, and every place lies on its picture. The base
    /// stands the same on both, the grips differ.
    #[test]
    fn the_sol_r_2_map_has_the_grip_above_the_base_and_its_boxes_beside_them() {
        let ratio = |(l, t, r, b): (f32, f32, f32, f32)| (r - l) / (b - t);
        assert!((ratio(SOL_GRIP_PICTURE) - SOL_GRIP_PIXELS.0 as f32 / SOL_GRIP_PIXELS.1 as f32).abs() < 0.003);
        assert!((ratio(SOL_BASE_PICTURE_RECT) - SOL_BASE_PIXELS.0 as f32 / SOL_BASE_PIXELS.1 as f32).abs() < 0.003);
        assert!(SOL_GRIP_PICTURE.3 < SOL_BASE_PICTURE_RECT.1, "the grip is above the base");
        for grip in [Grip::SolRLeft, Grip::SolRRight] {
            let layout = grip.layout();
            let (el, et, er, eb) = layout.extent();
            assert!(el >= 0.0 && et >= 0.0 && er <= PAGE.0, "{grip:?}: {:?}", layout.extent());
            assert!(eb <= 800.0, "{grip:?}: the map is {eb} points high");
            let (gl, gt, gr, gb) = SOL_GRIP_PICTURE;
            let (bl, bt, br, bb) = SOL_BASE_PICTURE_RECT;
            for group in layout.groups {
                let (x, y) = group.anchor;
                let on_grip = x > gl && x < gr && y > gt && y < gb;
                let on_base = x > bl && x < br && y > bt && y < bb;
                assert!(on_grip != on_base, "{grip:?}: {:?} lies on exactly one picture", group.controls[0].input);
                // The grip carries the controls of the grip, the base those of the base.
                let first: u32 = group.controls[0].input.trim_start_matches("button").parse().unwrap_or(0);
                let base_control = matches!(first, 1..=23) || group.controls[0].input == "slider1";
                assert_eq!(on_base, base_control, "{grip:?}: {}", group.controls[0].input);
            }
            // The two columns: boxes of one column are above each other with room between them; none stands over
            // a picture.
            for (n, a) in layout.groups.iter().enumerate() {
                let ra = layout.box_of(a, a.controls.len());
                assert!(
                    ra.2 <= gl.min(bl) && ra.0 >= el || ra.0 >= gr.max(br) && ra.2 <= er,
                    "{grip:?}: box {n} beside"
                );
                for b in &layout.groups[n + 1..] {
                    let rb = layout.box_of(b, b.controls.len());
                    let apart = ra.2 <= rb.0 || rb.2 <= ra.0 || ra.3 + 6.0 <= rb.1 || rb.3 + 6.0 <= ra.1;
                    assert!(apart, "{grip:?}: {ra:?} and {rb:?} are too near");
                }
            }
        }
        // The base is one picture used twice: its boxes and places are the same on both sticks.
        type Place = (i32, (f32, f32), (f32, f32));
        let base_of = |layout: &Layout| -> Vec<Place> {
            let mut out: Vec<_> = layout
                .groups
                .iter()
                .filter(|group| {
                    matches!(group.element, Element::Toggle | Element::Knob | Element::Selector | Element::Slider)
                        || group
                            .controls
                            .iter()
                            .all(|c| matches!(c.input.trim_start_matches("button").parse::<u32>(), Ok(5..=8 | 16..=19)))
                })
                .map(|group| {
                    (
                        group.controls[0].input.trim_start_matches("button").parse().unwrap_or(99),
                        group.anchor,
                        group.field,
                    )
                })
                .collect();
            out.sort_by_key(|(n, ..)| *n);
            out
        };
        assert_eq!(base_of(&SOL_R_LEFT), base_of(&SOL_R_RIGHT));
        assert_eq!(base_of(&SOL_R_LEFT).len(), 9, "four toggles, two blocks of buttons, two knobs and the slider");
    }

    /// The inputs a map of one of the further devices draws: the buttons without the ones the picture cannot show,
    /// the point of view where the device has a hat, and the axes.
    fn drawn_inputs(grip: Grip) -> Vec<&'static str> {
        let mut inputs: Vec<&str> = grip.layout().inputs().map(|control| control.input).collect();
        inputs.sort_unstable();
        inputs
    }

    fn wanted_inputs(buttons: &[u32], hat: bool, axes: &[&'static str]) -> Vec<String> {
        let mut wanted: Vec<String> = buttons.iter().map(|n| format!("button{n}")).collect();
        if hat {
            wanted.extend(["hat1_up", "hat1_right", "hat1_down", "hat1_left"].map(String::from));
        }
        wanted.extend(axes.iter().map(|axis| axis.to_string()));
        wanted.sort_unstable();
        wanted
    }

    /// Each device draws the buttons the manual numbers, each in one box and once, and its axes; what the picture
    /// cannot show of the Warthog throttle stays among the further inputs.
    #[test]
    fn the_further_devices_have_each_of_their_numbers_once() {
        let all = |from: u32, to: u32| (from..=to).collect::<Vec<u32>>();
        let throttle: Vec<u32> = all(1, 32).into_iter().filter(|n| ![1, 15, 16, 17, 29, 30].contains(n)).collect();
        let cases: [(Grip, Vec<String>); 7] = [
            (Grip::T16000mLeft, wanted_inputs(&all(1, 16), true, &["x", "y", "rotz", "slider1"])),
            (Grip::T16000mRight, wanted_inputs(&all(1, 16), true, &["x", "y", "rotz", "slider1"])),
            (Grip::Twcs, wanted_inputs(&all(1, 14), true, &["x", "y", "rotz", "slider1"])),
            (Grip::WarthogStick, wanted_inputs(&all(1, 19), true, &["x", "y"])),
            (Grip::WarthogThrottle, wanted_inputs(&throttle, false, &["rotz", "z", "slider1"])),
            (Grip::GladiatorRight, wanted_inputs(&all(1, 29), true, &["x", "y", "rotz", "slider1"])),
            (Grip::GladiatorLeft, wanted_inputs(&all(1, 29), true, &["x", "y", "rotz", "slider1"])),
        ];
        for (grip, wanted) in cases {
            let drawn = drawn_inputs(grip);
            assert_eq!(drawn, wanted.iter().map(String::as_str).collect::<Vec<_>>(), "{grip:?}");
            assert_eq!(Grip::from_word(grip.word()), Some(grip));
            assert!(grip.is_other_picture(), "{grip:?}");
        }
        assert!(Grip::WarthogThrottle.layout().inputs().any(|c| c.input == "button3"), "the hat is buttons here");
    }

    /// The T.16000M for the left hand is the mirror of the one for the right hand: the blocks of buttons change
    /// sides and the hat and the pads change places, the numbers stay.
    #[test]
    fn the_t16000m_for_the_left_hand_has_its_blocks_of_buttons_on_the_other_sides() {
        let side_of = |grip: Grip, input: &str| -> f32 {
            let layout = grip.layout();
            let (left, _, right, _) = layout.picture;
            layout.groups.iter().find(|g| g.controls.iter().any(|c| c.input == input)).expect(input).anchor.0
                - (left + right) / 2.0
        };
        assert!(side_of(Grip::T16000mRight, "button11") < 0.0 && side_of(Grip::T16000mRight, "button5") > 0.0);
        assert!(side_of(Grip::T16000mLeft, "button5") < 0.0 && side_of(Grip::T16000mLeft, "button11") > 0.0);
        assert_eq!(drawn_inputs(Grip::T16000mLeft), drawn_inputs(Grip::T16000mRight));
    }

    /// The further devices are told by their names and by the vendor in the id; the hand of the T.16000M
    /// and that of a Gladiator that names none are not guessed.
    #[test]
    fn the_further_devices_are_told_by_their_names_and_their_vendors() {
        let thrustmaster = "{0402044F-0000-0000-0000-504944564944}";
        let vkb = "{0200231D-0000-0000-0000-504944564944}";
        let virpil = "{43F43344-0000-0000-0000-504944564944}";
        assert_eq!(known_grip("TWCS Throttle", thrustmaster), Some(Grip::Twcs));
        assert_eq!(known_grip("Joystick - HOTAS Warthog", thrustmaster), Some(Grip::WarthogStick));
        assert_eq!(known_grip("Throttle - HOTAS Warthog", ""), Some(Grip::WarthogThrottle), "no id: the name decides");
        assert_eq!(known_grip("Throttle - HOTAS Warthog", virpil), None, "another vendor");
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO R", vkb), Some(Grip::GladiatorRight));
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO R SCG", vkb), Some(Grip::GladiatorRight));
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO L", vkb), Some(Grip::GladiatorLeft));
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO L SCG", vkb), Some(Grip::GladiatorLeft));
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO", vkb), None, "the name says no hand");
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO L", thrustmaster), None, "another vendor");
        assert_eq!(known_grip("VKBsim Gladiator NXT EVO R", thrustmaster), None, "another vendor");
        assert_eq!(known_grip("T.16000M", thrustmaster), None, "its hand is the player's to name");
        assert!(is_t16000m("T.16000M", thrustmaster) && is_t16000m("T16000M FCS", ""));
        assert!(!is_t16000m("T.16000M", vkb) && !is_t16000m("TWCS Throttle", thrustmaster));
        assert!(Grip::T16000mRight.is_right_hand() && !Grip::T16000mLeft.is_right_hand());
        assert!(Grip::GladiatorRight.is_right_hand() && !Grip::GladiatorLeft.is_right_hand());
    }

    /// The Gladiator for the left hand is the mirror of the one for the right hand, with the same number on the same
    /// control; on the base the buttons and the wheels keep their order from left to right.
    #[test]
    fn the_gladiator_for_the_left_hand_is_the_mirror_with_the_base_in_the_same_order() {
        let place = |grip: Grip, input: &str| -> (f32, f32) {
            grip.layout().groups.iter().find(|g| g.controls.iter().any(|c| c.input == input)).expect(input).anchor
        };
        let (left, _, right, _) = GLADIATOR_PIC.rect;
        for control in GLADIATOR_LAYOUT.inputs() {
            // The two wheels change places in the mirror; the buttons of the base have marks of their own.
            if ["button23", "button24", "button25", "button26"].contains(&control.input) {
                continue;
            }
            let (rx, ry) = place(Grip::GladiatorRight, control.input);
            let (lx, ly) = place(Grip::GladiatorLeft, control.input);
            assert!((lx - (left + right - rx)).abs() < 0.1 && (ly - ry).abs() < 0.1, "{}", control.input);
        }
        for grip in [Grip::GladiatorLeft, Grip::GladiatorRight] {
            assert!(place(grip, "button23").0 < place(grip, "button25").0, "{grip:?}: Sw1 stands left of En1");
            let marks: Vec<(&str, f32)> =
                grip.layout().groups.iter().flat_map(|g| g.marks.iter().map(|m| (m.input, m.at.0))).collect();
            assert_eq!(marks.iter().map(|m| m.0).collect::<Vec<_>>(), ["button28", "button27", "button29"]);
            assert!(marks.windows(2).all(|two| two[0].1 < two[1].1), "{grip:?}: F2, F1, F3 from left to right");
        }
    }

    /// The hat of the Warthog throttle is a point of view from the factory on: its four buttons and the directions
    /// map into each other, the press of the hat (the button 2) stays a button.
    #[test]
    fn the_hat_of_the_warthog_throttle_is_a_point_of_view() {
        let grip = Grip::WarthogThrottle;
        for (button, hat) in
            [("button3", "hat1_up"), ("button4", "hat1_right"), ("button5", "hat1_down"), ("button6", "hat1_left")]
        {
            assert_eq!(grip.pov_input(button), Some(hat));
            assert_eq!(grip.pov_button(hat), Some(button));
        }
        assert_eq!(grip.pov_input("button2"), None);
        assert_eq!(Grip::Twcs.pov_input("button3"), None);
    }

    /// Where the places of the further devices lie: on the picture, the boxes in two columns beside it and clear of
    /// each other and of the lines of the others; the map stays on the page.
    #[test]
    fn the_maps_of_the_further_devices_stand_on_the_page() {
        for grip in [
            Grip::T16000mLeft,
            Grip::T16000mRight,
            Grip::Twcs,
            Grip::WarthogStick,
            Grip::WarthogThrottle,
            Grip::GladiatorRight,
            Grip::GladiatorLeft,
        ] {
            let layout = grip.layout();
            let (el, et, er, eb) = layout.extent();
            assert!(el >= 0.0 && et >= 0.0 && er <= PAGE.0 && eb <= PAGE.1 + 40.0, "{grip:?}: {:?}", layout.extent());
            let (pl, pt, pr, pb) = layout.picture;
            let (w, h) = grip.picture_pixels();
            assert!(
                ((pr - pl) / (pb - pt) - w as f32 / h as f32).abs() < 0.003,
                "{grip:?}: the picture keeps its shape"
            );
            for (n, a) in layout.groups.iter().enumerate() {
                assert!(
                    a.anchor.0 > pl && a.anchor.0 < pr && a.anchor.1 > pt && a.anchor.1 < pb,
                    "{grip:?}: {:?}",
                    a.element
                );
                let ra = layout.box_of(a, a.controls.len());
                assert!(ra.2 <= pl || ra.0 >= pr, "{grip:?}: a box stands beside the picture");
                for b in &layout.groups[n + 1..] {
                    let rb = layout.box_of(b, b.controls.len());
                    let apart = ra.2 <= rb.0 || rb.2 <= ra.0 || ra.3 + 6.0 <= rb.1 || rb.3 + 6.0 <= ra.1;
                    assert!(apart, "{grip:?}: {ra:?} and {rb:?} are too near");
                }
            }
        }
    }
}
