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

//! The devices whose numbers are taught in: the picture knows where each control sits, but no number is known for
//! sure, so every control carries a slot (`@mt_kipp1_oben`) in place of an input. The player presses each control
//! once ([`crate::stick_learn`]) and the slot gets the input of that very device.

use super::Motion::*;
use super::{Control, Element, Layout, Mark, Motion, Pic, g, m};

/// The label of a control nobody taught in yet.
pub const NO_NUMBER: &str = "–";

const fn slot(key: &'static str, motion: Motion) -> Control {
    Control { input: key, label: NO_NUMBER, motion, only_bound: false }
}

/// Where the picture lies and how many pixels it has.
pub const MONGOOST_PIC: Pic = Pic { rect: (256.2, 500.0, 586.2, 804.3), pixels: (900, 830) };
/// The picture of the finger side of the two grips.
pub const MONGOOST_SIDE_PIC: Pic = Pic { rect: (247.2, 60.0, 587.2, 254.6), pixels: (900, 515) };
const MONGOOST_RAD_OBEN: [Control; 2] = [slot("@mt_rad_oben_hoch", WheelUp), slot("@mt_rad_oben_runter", WheelDown)];
const MONGOOST_RAD_HAT: [Control; 5] = [
    slot("@mt_rad_hat_druck", Press),
    slot("@mt_rad_hat_oben", Up),
    slot("@mt_rad_hat_rechts", Right),
    slot("@mt_rad_hat_unten", Down),
    slot("@mt_rad_hat_links", Left),
];
const MONGOOST_HAT_OBEN: [Control; 5] = [
    slot("@mt_hat_oben_druck", Press),
    slot("@mt_hat_oben_oben", Up),
    slot("@mt_hat_oben_rechts", Right),
    slot("@mt_hat_oben_unten", Down),
    slot("@mt_hat_oben_links", Left),
];
const MONGOOST_HAT_UNTEN: [Control; 5] = [
    slot("@mt_hat_unten_druck", Press),
    slot("@mt_hat_unten_oben", Up),
    slot("@mt_hat_unten_rechts", Right),
    slot("@mt_hat_unten_unten", Down),
    slot("@mt_hat_unten_links", Left),
];
const MONGOOST_KNOPF_ROT: [Control; 1] = [slot("@mt_knopf_rot_druck", Press)];
const MONGOOST_TASTE_LINKS: [Control; 1] = [slot("@mt_taste_links_druck", Press)];
const MONGOOST_TASTE_RECHTS: [Control; 1] = [slot("@mt_taste_rechts_druck", Press)];
const MONGOOST_MINISTICK: [Control; 3] = [
    slot("@mt_ministick_druck", Press),
    slot("@mt_ministick_quer", Horizontal),
    slot("@mt_ministick_laengs", Vertical),
];
const MONGOOST_HAT_FINGER: [Control; 5] = [
    slot("@mt_hat_finger_druck", Press),
    slot("@mt_hat_finger_oben", Up),
    slot("@mt_hat_finger_rechts", Right),
    slot("@mt_hat_finger_unten", Down),
    slot("@mt_hat_finger_links", Left),
];
const MONGOOST_RAD_FINGER: [Control; 1] = [slot("@mt_rad_finger_achse", Vertical)];
const MONGOOST_SCHALTER: [Control; 3] = [
    slot("@mt_schalter_stellung1", Position1),
    slot("@mt_schalter_stellung2", Position2),
    slot("@mt_schalter_stellung3", Position3),
];
const MONGOOST_TASTE_RUND: [Control; 1] = [slot("@mt_taste_rund_druck", Press)];
const MONGOOST_DREHKNOPF: [Control; 3] = [
    slot("@mt_drehknopf_links", TurnLeft),
    slot("@mt_drehknopf_rechts", TurnRight),
    slot("@mt_drehknopf_druck", Press),
];
const MONGOOST_SCHUB_RECHTS: [Control; 1] = [slot("@mt_schub_rechts_achse", Vertical)];
const MONGOOST_SCHUB_LINKS: [Control; 1] = [slot("@mt_schub_links_achse", Vertical)];
const MONGOOST_KIPP1: [Control; 1] = [slot("@mt_kipp1_druck", Press)];
const MONGOOST_KIPP2: [Control; 1] = [slot("@mt_kipp2_druck", Press)];
const MONGOOST_KIPP3: [Control; 1] = [slot("@mt_kipp3_druck", Press)];
const MONGOOST_KIPP4: [Control; 1] = [slot("@mt_kipp4_druck", Press)];
const MONGOOST_TASTEN: [Control; 6] = [
    slot("@mt_tasten_taste1", Press),
    slot("@mt_tasten_taste2", Press),
    slot("@mt_tasten_taste3", Press),
    slot("@mt_tasten_taste4", Press),
    slot("@mt_tasten_taste5", Press),
    slot("@mt_tasten_taste6", Press),
];
const MONGOOST_TASTEN_MARKS: [Mark; 6] = [
    m("@mt_tasten_taste1", MONGOOST_PIC.at(425.0, 555.0)),
    m("@mt_tasten_taste2", MONGOOST_PIC.at(475.0, 590.0)),
    m("@mt_tasten_taste3", MONGOOST_PIC.at(500.0, 529.0)),
    m("@mt_tasten_taste4", MONGOOST_PIC.at(547.0, 569.0)),
    m("@mt_tasten_taste5", MONGOOST_PIC.at(565.0, 509.0)),
    m("@mt_tasten_taste6", MONGOOST_PIC.at(615.0, 547.0)),
];
const MONGOOST_HEBEL: [Control; 1] = [slot("@mt_hebel_achse", Vertical)];
const MONGOOST_WAHLSCHALTER: [Control; 5] = [
    slot("@mt_wahlschalter_stellung1", Position1),
    slot("@mt_wahlschalter_stellung2", Position2),
    slot("@mt_wahlschalter_stellung3", Position3),
    slot("@mt_wahlschalter_stellung4", Position4),
    slot("@mt_wahlschalter_stellung5", Position5),
];
const MONGOOST_REGLER2: [Control; 3] =
    [slot("@mt_regler2_links", TurnLeft), slot("@mt_regler2_rechts", TurnRight), slot("@mt_regler2_druck", Press)];
const MONGOOST_REGLER1: [Control; 3] =
    [slot("@mt_regler1_links", TurnLeft), slot("@mt_regler1_rechts", TurnRight), slot("@mt_regler1_druck", Press)];
const MONGOOST_KIPP5: [Control; 2] = [slot("@mt_kipp5_oben", Up), slot("@mt_kipp5_unten", Down)];
const MONGOOST_KIPP6: [Control; 2] = [slot("@mt_kipp6_oben", Up), slot("@mt_kipp6_unten", Down)];
const MONGOOST_KIPP7: [Control; 2] = [slot("@mt_kipp7_oben", Up), slot("@mt_kipp7_unten", Down)];

/// The throttle Virpil MongoosT-50CM3: the whole device below, the finger side of its two grips above.
pub const MONGOOST: Layout = Layout {
    picture: MONGOOST_PIC.rect,
    base: Some(MONGOOST_SIDE_PIC.rect),
    third: None,
    left_hand: false,
    groups: &[
        // The end of the right grip.
        g(Element::Wheel, MONGOOST_PIC.at(600.0, 132.0), (640.2, 232.8), &MONGOOST_RAD_OBEN),
        g(Element::Hat, MONGOOST_PIC.at(634.0, 144.0), (640.2, 290.0), &MONGOOST_RAD_HAT),
        g(Element::Button, MONGOOST_PIC.at(495.0, 214.0), (98.0, 578.0), &MONGOOST_TASTE_LINKS),
        g(Element::Button, MONGOOST_PIC.at(615.0, 214.0), (640.2, 421.6), &MONGOOST_TASTE_RECHTS),
        g(Element::Hat, MONGOOST_PIC.at(546.0, 174.0), (98.0, 414.0), &MONGOOST_HAT_OBEN),
        g(Element::Hat, MONGOOST_PIC.at(553.0, 240.0), (640.2, 454.0), &MONGOOST_HAT_UNTEN),
        g(Element::Button, MONGOOST_PIC.at(554.0, 262.0), (640.2, 585.6), &MONGOOST_KNOPF_ROT),
        // The finger side.
        g(Element::MiniStick, MONGOOST_SIDE_PIC.at(234.0, 206.0), (98.0, 86.0), &MONGOOST_MINISTICK),
        g(Element::Hat, MONGOOST_SIDE_PIC.at(375.0, 206.0), (98.0, 168.0), &MONGOOST_HAT_FINGER),
        g(Element::Wheel, MONGOOST_SIDE_PIC.at(491.0, 221.0), (98.0, 299.6), &MONGOOST_RAD_FINGER),
        // The left grip.
        g(Element::Toggle, MONGOOST_SIDE_PIC.at(629.0, 242.0), (98.0, 332.0), &MONGOOST_SCHALTER),
        g(Element::Button, MONGOOST_SIDE_PIC.at(755.0, 238.0), (640.2, 168.0), &MONGOOST_TASTE_RUND),
        g(Element::Knob, MONGOOST_SIDE_PIC.at(859.0, 215.0), (640.2, 86.0), &MONGOOST_DREHKNOPF),
        // The base.
        g(Element::Throttle, MONGOOST_PIC.at(443.0, 73.0), (640.2, 200.4), &MONGOOST_SCHUB_RECHTS),
        g(Element::Throttle, MONGOOST_PIC.at(282.0, 167.0), (98.0, 545.6), &MONGOOST_SCHUB_LINKS),
        g(Element::Toggle, MONGOOST_PIC.at(507.0, 411.0), (98.0, 610.4), &MONGOOST_KIPP1),
        g(Element::Toggle, MONGOOST_PIC.at(563.0, 445.0), (640.2, 650.4), &MONGOOST_KIPP2),
        g(Element::Toggle, MONGOOST_PIC.at(331.0, 573.0), (98.0, 774.4), &MONGOOST_KIPP3),
        g(Element::Toggle, MONGOOST_PIC.at(387.0, 615.0), (98.0, 806.8), &MONGOOST_KIPP4),
        g(Element::Button, MONGOOST_PIC.at(521.0, 550.0), (98.0, 839.2), &MONGOOST_TASTEN)
            .marked(&MONGOOST_TASTEN_MARKS),
        g(Element::HandLever, MONGOOST_PIC.at(655.0, 296.0), (640.2, 618.0), &MONGOOST_HEBEL),
        g(Element::Selector, MONGOOST_PIC.at(708.0, 484.0), (98.0, 642.8), &MONGOOST_WAHLSCHALTER),
        g(Element::Knob, MONGOOST_PIC.at(789.0, 533.0), (640.2, 682.8), &MONGOOST_REGLER2),
        g(Element::Knob, MONGOOST_PIC.at(711.0, 567.0), (640.2, 764.8), &MONGOOST_REGLER1),
        g(Element::Toggle, MONGOOST_PIC.at(468.0, 651.0), (640.2, 961.2), &MONGOOST_KIPP5),
        g(Element::Toggle, MONGOOST_PIC.at(545.0, 627.0), (640.2, 904.0), &MONGOOST_KIPP6),
        g(Element::Toggle, MONGOOST_PIC.at(619.0, 602.0), (640.2, 846.8), &MONGOOST_KIPP7),
    ],
};

/// Where the picture lies and how many pixels it has.
pub const X52_PIC: Pic = Pic { rect: (256.2, 164.8, 546.2, 467.2), pixels: (720, 751) };
/// Where the second picture lies and how many pixels it has.
pub const X52_SECOND_PIC: Pic = Pic { rect: (556.2, 94.0, 846.2, 559.8), pixels: (640, 1028) };
/// The picture of the finger side of the throttle.
pub const X52_SIDE_PIC: Pic = Pic { rect: (256.2, 500.0, 546.2, 730.4), pixels: (720, 572) };
const X52_SCHUB_DREHKNOPF_OBEN: [Control; 2] =
    [slot("@x52_schub_drehknopf_oben_drehen", Twist), slot("@x52_schub_drehknopf_oben_druck", Press)];
const X52_SCHUB_KNOPF: [Control; 1] = [slot("@x52_schub_knopf_druck", Press)];
const X52_SCHUB_RAD: [Control; 3] = [
    slot("@x52_schub_rad_hoch", WheelUp),
    slot("@x52_schub_rad_runter", WheelDown),
    slot("@x52_schub_rad_druck", Press),
];
const X52_SCHUB_HAT: [Control; 4] = [
    slot("@x52_schub_hat_oben", Up),
    slot("@x52_schub_hat_rechts", Right),
    slot("@x52_schub_hat_unten", Down),
    slot("@x52_schub_hat_links", Left),
];
const X52_SCHUB_SCHIEBER: [Control; 1] = [slot("@x52_schub_schieber_achse", Vertical)];
const X52_SCHUB_DREHKNOPF: [Control; 2] =
    [slot("@x52_schub_drehknopf_drehen", Twist), slot("@x52_schub_drehknopf_druck", Press)];
const X52_SCHUB: [Control; 1] = [slot("@x52_schub_achse", Vertical)];
const X52_SCHUB_MAUS: [Control; 3] = [
    slot("@x52_schub_maus_druck", Press),
    slot("@x52_schub_maus_quer", Horizontal),
    slot("@x52_schub_maus_laengs", Vertical),
];
const X52_SCHUB_TASTEN: [Control; 3] = [
    slot("@x52_schub_tasten_taste1", Press),
    slot("@x52_schub_tasten_taste2", Press),
    slot("@x52_schub_tasten_taste3", Press),
];
const X52_SCHUB_TASTEN_MARKS: [Mark; 3] = [
    m("@x52_schub_tasten_taste1", X52_PIC.at(490.0, 562.0)),
    m("@x52_schub_tasten_taste2", X52_PIC.at(548.0, 545.0)),
    m("@x52_schub_tasten_taste3", X52_PIC.at(605.0, 532.0)),
];
const X52_KNOPF_KLAPPE: [Control; 1] = [slot("@x52_knopf_klappe_druck", Press)];
const X52_KNOPF_OBEN: [Control; 1] = [slot("@x52_knopf_oben_druck", Press)];
const X52_WAHLSCHALTER: [Control; 3] = [
    slot("@x52_wahlschalter_stellung1", Position1),
    slot("@x52_wahlschalter_stellung2", Position2),
    slot("@x52_wahlschalter_stellung3", Position3),
];
const X52_HAT_OBEN: [Control; 4] = [
    slot("@x52_hat_oben_oben", Up),
    slot("@x52_hat_oben_rechts", Right),
    slot("@x52_hat_oben_unten", Down),
    slot("@x52_hat_oben_links", Left),
];
const X52_KNOPF_UNTEN: [Control; 1] = [slot("@x52_knopf_unten_druck", Press)];
const X52_HAT_UNTEN: [Control; 4] = [
    slot("@x52_hat_unten_oben", Up),
    slot("@x52_hat_unten_rechts", Right),
    slot("@x52_hat_unten_unten", Down),
    slot("@x52_hat_unten_links", Left),
];
const X52_ABZUG: [Control; 2] = [slot("@x52_abzug_stufe1", Stage1), slot("@x52_abzug_stufe2", Stage2)];
const X52_ACHSEN: [Control; 3] =
    [slot("@x52_achsen_quer", Horizontal), slot("@x52_achsen_laengs", Vertical), slot("@x52_achsen_drehen", Twist)];
const X52_KLEINER_FINGER: [Control; 1] = [slot("@x52_kleiner_finger_druck", Press)];
const X52_KIPP3: [Control; 2] = [slot("@x52_kipp3_oben", Up), slot("@x52_kipp3_unten", Down)];
const X52_KIPP2: [Control; 2] = [slot("@x52_kipp2_oben", Up), slot("@x52_kipp2_unten", Down)];
const X52_KIPP1: [Control; 2] = [slot("@x52_kipp1_oben", Up), slot("@x52_kipp1_unten", Down)];

/// The Logitech X52 (also sold by Saitek): one device of two parts, the throttle left with its finger side below,
/// the stick right.
pub const X52: Layout = Layout {
    picture: X52_PIC.rect,
    base: Some(X52_SECOND_PIC.rect),
    third: Some(X52_SIDE_PIC.rect),
    left_hand: false,
    groups: &[
        g(Element::Knob, X52_PIC.at(388.0, 28.0), (98.0, 142.8), &X52_SCHUB_DREHKNOPF_OBEN),
        g(Element::Button, X52_PIC.at(457.0, 95.0), (98.0, 232.4), &X52_SCHUB_KNOPF),
        g(Element::Slider, X52_PIC.at(412.0, 130.0), (98.0, 264.8), &X52_SCHUB_SCHIEBER),
        g(Element::Knob, X52_PIC.at(500.0, 190.0), (900.2, 485.2), &X52_SCHUB_DREHKNOPF),
        g(Element::Throttle, X52_PIC.at(250.0, 300.0), (98.0, 379.2), &X52_SCHUB),
        g(Element::MiniStick, X52_PIC.at(460.0, 235.0), (98.0, 297.2), &X52_SCHUB_MAUS),
        g(Element::Button, X52_PIC.at(548.0, 552.0), (98.0, 411.6), &X52_SCHUB_TASTEN).marked(&X52_SCHUB_TASTEN_MARKS),
        g(Element::Wheel, X52_SIDE_PIC.at(243.0, 146.0), (98.0, 600.4), &X52_SCHUB_RAD),
        g(Element::Hat, X52_SIDE_PIC.at(137.0, 125.0), (98.0, 493.6), &X52_SCHUB_HAT),
        g(Element::Button, X52_SECOND_PIC.at(286.0, 155.0), (900.2, 174.4), &X52_KNOPF_KLAPPE),
        g(Element::Button, X52_SECOND_PIC.at(342.0, 135.0), (900.2, 142.0), &X52_KNOPF_OBEN),
        g(Element::Selector, X52_SECOND_PIC.at(385.0, 114.0), (900.2, 60.0), &X52_WAHLSCHALTER),
        g(Element::Hat, X52_SECOND_PIC.at(227.0, 173.0), (98.0, 36.0), &X52_HAT_OBEN),
        g(Element::Button, X52_SECOND_PIC.at(349.0, 210.0), (98.0, 200.0), &X52_KNOPF_UNTEN),
        g(Element::Hat, X52_SECOND_PIC.at(325.0, 249.0), (900.2, 206.8), &X52_HAT_UNTEN),
        g(Element::Trigger, X52_SECOND_PIC.at(164.0, 320.0), (900.2, 313.6), &X52_ABZUG),
        g(Element::Axes, X52_SECOND_PIC.at(311.0, 469.0), (900.2, 370.8), &X52_ACHSEN),
        g(Element::Pinkie, X52_SECOND_PIC.at(197.0, 529.0), (900.2, 452.8), &X52_KLEINER_FINGER),
        g(Element::Toggle, X52_SECOND_PIC.at(459.0, 889.0), (900.2, 542.4), &X52_KIPP3),
        g(Element::Toggle, X52_SECOND_PIC.at(385.0, 907.0), (900.2, 599.6), &X52_KIPP2),
        g(Element::Toggle, X52_SECOND_PIC.at(309.0, 929.0), (900.2, 656.8), &X52_KIPP1),
    ],
};

/// Where the picture lies and how many pixels it has.
pub const X56_STICK_PIC: Pic = Pic { rect: (256.2, 20.0, 586.2, 511.4), pixels: (640, 953) };
const X56_STICK_KNOPF_OBEN: [Control; 1] = [slot("@x56s_knopf_oben_druck", Press)];
const X56_STICK_MINISTICK: [Control; 3] = [
    slot("@x56s_ministick_druck", Press),
    slot("@x56s_ministick_quer", Horizontal),
    slot("@x56s_ministick_laengs", Vertical),
];
const X56_STICK_KNOPF_VORN: [Control; 1] = [slot("@x56s_knopf_vorn_druck", Press)];
const X56_STICK_ACHSEN: [Control; 3] =
    [slot("@x56s_achsen_quer", Horizontal), slot("@x56s_achsen_laengs", Vertical), slot("@x56s_achsen_drehen", Twist)];
const X56_STICK_KLEINER_FINGER: [Control; 1] = [slot("@x56s_kleiner_finger_druck", Press)];
const X56_STICK_HAT_OBEN: [Control; 4] = [
    slot("@x56s_hat_oben_oben", Up),
    slot("@x56s_hat_oben_rechts", Right),
    slot("@x56s_hat_oben_unten", Down),
    slot("@x56s_hat_oben_links", Left),
];
const X56_STICK_KNOPF_SEITE: [Control; 1] = [slot("@x56s_knopf_seite_druck", Press)];
const X56_STICK_HAT_UNTEN: [Control; 4] = [
    slot("@x56s_hat_unten_oben", Up),
    slot("@x56s_hat_unten_rechts", Right),
    slot("@x56s_hat_unten_unten", Down),
    slot("@x56s_hat_unten_links", Left),
];
const X56_STICK_ABZUG: [Control; 1] = [slot("@x56s_abzug_druck", Press)];

/// The stick of the Logitech X56 (also sold by Saitek as X-56).
pub const X56_STICK: Layout = Layout {
    picture: X56_STICK_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Button, X56_STICK_PIC.at(297.0, 44.0), (98.0, 138.1), &X56_STICK_KNOPF_OBEN),
        g(Element::MiniStick, X56_STICK_PIC.at(258.0, 98.0), (98.0, 170.9), &X56_STICK_MINISTICK),
        g(Element::Button, X56_STICK_PIC.at(231.0, 275.0), (98.0, 253.3), &X56_STICK_KNOPF_VORN),
        g(Element::Axes, X56_STICK_PIC.at(305.0, 400.0), (98.0, 286.1), &X56_STICK_ACHSEN),
        g(Element::Pinkie, X56_STICK_PIC.at(214.0, 487.0), (98.0, 368.5), &X56_STICK_KLEINER_FINGER),
        g(Element::Hat, X56_STICK_PIC.at(370.0, 48.0), (640.2, 129.7), &X56_STICK_HAT_OBEN),
        g(Element::Button, X56_STICK_PIC.at(465.0, 140.0), (640.2, 236.9), &X56_STICK_KNOPF_SEITE),
        g(Element::Hat, X56_STICK_PIC.at(357.0, 130.0), (640.2, 269.7), &X56_STICK_HAT_UNTEN),
        g(Element::Trigger, X56_STICK_PIC.at(387.0, 244.0), (640.2, 376.9), &X56_STICK_ABZUG),
    ],
};

/// Where the picture lies and how many pixels it has.
pub const X56_THROTTLE_PIC: Pic = Pic { rect: (256.2, 164.7, 586.2, 483.7), pixels: (900, 870) };
const X56_THROTTLE_SCHUB_RECHTS: [Control; 1] = [slot("@x56t_schub_rechts_achse", Vertical)];
const X56_THROTTLE_MINISTICK: [Control; 3] = [
    slot("@x56t_ministick_druck", Press),
    slot("@x56t_ministick_quer", Horizontal),
    slot("@x56t_ministick_laengs", Vertical),
];
const X56_THROTTLE_SCHUB_LINKS: [Control; 1] = [slot("@x56t_schub_links_achse", Vertical)];
const X56_THROTTLE_DREHKNOPF_LINKS: [Control; 2] =
    [slot("@x56t_drehknopf_links_drehen", Twist), slot("@x56t_drehknopf_links_druck", Press)];
const X56_THROTTLE_REGLER1: [Control; 1] = [slot("@x56t_regler1_drehen", Twist)];
const X56_THROTTLE_WAHLSCHALTER: [Control; 3] = [
    slot("@x56t_wahlschalter_stellung1", Position1),
    slot("@x56t_wahlschalter_stellung2", Position2),
    slot("@x56t_wahlschalter_stellung3", Position3),
];
const X56_THROTTLE_KIPP1: [Control; 2] = [slot("@x56t_kipp1_oben", Up), slot("@x56t_kipp1_unten", Down)];
const X56_THROTTLE_KIPP2: [Control; 2] = [slot("@x56t_kipp2_oben", Up), slot("@x56t_kipp2_unten", Down)];
const X56_THROTTLE_KIPP3: [Control; 2] = [slot("@x56t_kipp3_oben", Up), slot("@x56t_kipp3_unten", Down)];
const X56_THROTTLE_KIPP4: [Control; 2] = [slot("@x56t_kipp4_oben", Up), slot("@x56t_kipp4_unten", Down)];
const X56_THROTTLE_REGLER2: [Control; 1] = [slot("@x56t_regler2_drehen", Twist)];
const X56_THROTTLE_DREHKNOPF_OBEN: [Control; 2] =
    [slot("@x56t_drehknopf_oben_drehen", Twist), slot("@x56t_drehknopf_oben_druck", Press)];
const X56_THROTTLE_SCHIEBER: [Control; 2] = [slot("@x56t_schieber_vorn", Forward), slot("@x56t_schieber_hinten", Back)];
const X56_THROTTLE_KNOPF: [Control; 1] = [slot("@x56t_knopf_druck", Press)];
const X56_THROTTLE_DREHKNOPF_UNTEN: [Control; 2] =
    [slot("@x56t_drehknopf_unten_drehen", Twist), slot("@x56t_drehknopf_unten_druck", Press)];
const X56_THROTTLE_HAT_OBEN: [Control; 4] = [
    slot("@x56t_hat_oben_oben", Up),
    slot("@x56t_hat_oben_rechts", Right),
    slot("@x56t_hat_oben_unten", Down),
    slot("@x56t_hat_oben_links", Left),
];
const X56_THROTTLE_KIPP7: [Control; 2] = [slot("@x56t_kipp7_oben", Up), slot("@x56t_kipp7_unten", Down)];
const X56_THROTTLE_KIPP6: [Control; 2] = [slot("@x56t_kipp6_oben", Up), slot("@x56t_kipp6_unten", Down)];
const X56_THROTTLE_KIPP5: [Control; 2] = [slot("@x56t_kipp5_oben", Up), slot("@x56t_kipp5_unten", Down)];
const X56_THROTTLE_HAT_UNTEN: [Control; 4] = [
    slot("@x56t_hat_unten_oben", Up),
    slot("@x56t_hat_unten_rechts", Right),
    slot("@x56t_hat_unten_unten", Down),
    slot("@x56t_hat_unten_links", Left),
];

/// The throttle of the Logitech X56 (also sold by Saitek as X-56).
pub const X56_THROTTLE: Layout = Layout {
    picture: X56_THROTTLE_PIC.rect,
    base: None,
    third: None,
    left_hand: false,
    groups: &[
        g(Element::Throttle, X56_THROTTLE_PIC.at(470.0, 190.0), (98.0, 36.2), &X56_THROTTLE_SCHUB_RECHTS),
        g(Element::MiniStick, X56_THROTTLE_PIC.at(528.0, 338.0), (98.0, 69.0), &X56_THROTTLE_MINISTICK),
        g(Element::Throttle, X56_THROTTLE_PIC.at(310.0, 230.0), (98.0, 151.4), &X56_THROTTLE_SCHUB_LINKS),
        g(Element::Knob, X56_THROTTLE_PIC.at(217.0, 218.0), (98.0, 184.2), &X56_THROTTLE_DREHKNOPF_LINKS),
        g(Element::Knob, X56_THROTTLE_PIC.at(493.0, 505.0), (98.0, 241.8), &X56_THROTTLE_REGLER1),
        g(Element::Selector, X56_THROTTLE_PIC.at(122.0, 445.0), (98.0, 274.6), &X56_THROTTLE_WAHLSCHALTER),
        g(Element::Toggle, X56_THROTTLE_PIC.at(220.0, 480.0), (98.0, 357.0), &X56_THROTTLE_KIPP1),
        g(Element::Toggle, X56_THROTTLE_PIC.at(298.0, 510.0), (98.0, 414.6), &X56_THROTTLE_KIPP2),
        g(Element::Toggle, X56_THROTTLE_PIC.at(374.0, 541.0), (98.0, 472.2), &X56_THROTTLE_KIPP3),
        g(Element::Toggle, X56_THROTTLE_PIC.at(612.0, 445.0), (98.0, 529.8), &X56_THROTTLE_KIPP4),
        g(Element::Knob, X56_THROTTLE_PIC.at(587.0, 505.0), (98.0, 587.4), &X56_THROTTLE_REGLER2),
        g(Element::Knob, X56_THROTTLE_PIC.at(663.0, 65.0), (640.2, 31.8), &X56_THROTTLE_DREHKNOPF_OBEN),
        g(Element::Slider, X56_THROTTLE_PIC.at(597.0, 203.0), (640.2, 89.4), &X56_THROTTLE_SCHIEBER),
        g(Element::Button, X56_THROTTLE_PIC.at(550.0, 280.0), (640.2, 147.0), &X56_THROTTLE_KNOPF),
        g(Element::Knob, X56_THROTTLE_PIC.at(676.0, 238.0), (640.2, 179.8), &X56_THROTTLE_DREHKNOPF_UNTEN),
        g(Element::Hat, X56_THROTTLE_PIC.at(620.0, 295.0), (640.2, 237.4), &X56_THROTTLE_HAT_OBEN),
        g(Element::Toggle, X56_THROTTLE_PIC.at(785.0, 372.0), (640.2, 344.6), &X56_THROTTLE_KIPP7),
        g(Element::Toggle, X56_THROTTLE_PIC.at(718.0, 390.0), (640.2, 402.2), &X56_THROTTLE_KIPP6),
        g(Element::Toggle, X56_THROTTLE_PIC.at(681.0, 425.0), (640.2, 459.8), &X56_THROTTLE_KIPP5),
        g(Element::Hat, X56_THROTTLE_PIC.at(601.0, 347.0), (640.2, 517.4), &X56_THROTTLE_HAT_UNTEN),
    ],
};
