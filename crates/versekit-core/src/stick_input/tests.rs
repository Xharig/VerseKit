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

use std::collections::BTreeMap;

use super::*;

/// The fake parser of the tests: a report is `[id, x low, x high, hat, buttons]` (a 16-bit axis, a hat of eight
/// directions where 8 is the resting hat, eight buttons); it gives what the HID parser gives (data index, raw
/// value, buttons only while down).
fn parse(_: &Layout, report: &[u8]) -> Option<Parsed> {
    if report.len() < 5 {
        return None;
    }
    let mut data = vec![(0, u32::from(u16::from_le_bytes([report[1], report[2]]))), (1, u32::from(report[3]))];
    for bit in 0..8u16 {
        if report[4] & (1 << bit) != 0 {
            data.push((2 + bit, 1));
        }
    }
    Some((report[0], data))
}

/// The controls the fake parser speaks of, as the system describes the stick.
fn layout() -> Layout {
    let mut layout = Layout::default();
    let value = |usage: u16, index: u16, bits: u16, max: i32| ValueCap {
        page: 0x01,
        report: 0,
        range: false,
        first_usage: usage,
        first_index: index,
        last_index: index,
        count: 1,
        bits,
        min: 0,
        max,
    };
    layout.add_values(value(0x30, 0, 16, 65_535));
    layout.add_values(value(0x39, 1, 4, 7));
    layout.add_buttons(ButtonCap {
        page: BUTTON_PAGE,
        report: 0,
        range: true,
        first_usage: 1,
        first_index: 2,
        last_index: 9,
    });
    layout
}

fn follow(vendor: u16, product: u16) -> Follow {
    Follow { ids: (vendor, product), layout: layout(), tracker: Tracker::default() }
}

fn report(x: u16, hat: u8, buttons: u8) -> [u8; 5] {
    let [low, high] = x.to_le_bytes();
    [0, low, high, hat, buttons]
}

/// A packet of the system as `GetRawInputData` lays it out: the header with type and device, then the size and
/// the number of the reports, then the reports.
fn packet(device: usize, reports: &[[u8; 5]]) -> Vec<u8> {
    let mut bytes = vec![0u8; HEADER];
    bytes[0..4].copy_from_slice(&TYPE_HID.to_ne_bytes());
    bytes[8..8 + std::mem::size_of::<usize>()].copy_from_slice(&device.to_ne_bytes());
    bytes.extend_from_slice(&5u32.to_ne_bytes());
    bytes.extend_from_slice(&(reports.len() as u32).to_ne_bytes());
    for report in reports {
        bytes.extend_from_slice(report);
    }
    bytes
}

/// Feeds packets of several devices the way the thread does: the handle of the packet picks the device.
fn feed(devices: &mut BTreeMap<u64, Follow>, packets: &[Vec<u8>]) -> Vec<StickPress> {
    let mut all = Vec::new();
    for bytes in packets {
        let (handle, reports) = hid_reports(bytes).expect("a packet of a stick");
        let device = devices.get_mut(&handle).expect("a known device");
        all.extend(device.feed(handle, &reports, &mut parse));
    }
    all
}

fn inputs(presses: &[StickPress]) -> Vec<&str> {
    presses.iter().map(|press| press.input.as_str()).collect()
}

fn one_device() -> BTreeMap<u64, Follow> {
    BTreeMap::from([(7, follow(0x3344, 0x03F3))])
}

#[test]
fn a_button_that_goes_down_is_told_once_and_again_after_it_was_let_go() {
    let mut devices = one_device();
    let rest = feed(&mut devices, &[packet(7, &[report(0, 8, 0)])]);
    assert!(rest.is_empty(), "the first look at a resting stick tells nothing: {rest:?}");
    let pressed = feed(&mut devices, &[packet(7, &[report(0, 8, 0b0000_0100)])]);
    assert_eq!(inputs(&pressed), ["button3"], "buttons count from one");
    assert_eq!(pressed[0].device, (0x3344, 0x03F3));
    let held = feed(&mut devices, &[packet(7, &[report(0, 8, 0b0000_0100), report(0, 8, 0b0000_0100)])]);
    assert!(held.is_empty(), "a button held down is no new press: {held:?}");
    feed(&mut devices, &[packet(7, &[report(0, 8, 0)])]);
    let again = feed(&mut devices, &[packet(7, &[report(0, 8, 0b0000_0100)])]);
    assert_eq!(inputs(&again), ["button3"]);
}

#[test]
fn two_buttons_in_one_report_and_the_last_button_of_a_packet_are_all_told() {
    let mut devices = one_device();
    feed(&mut devices, &[packet(7, &[report(0, 8, 0)])]);
    let told = feed(&mut devices, &[packet(7, &[report(0, 8, 0b1000_0001), report(0, 8, 0b1000_0011)])]);
    assert_eq!(inputs(&told), ["button1", "button8", "button2"]);
}

#[test]
fn a_hat_tells_each_direction_when_it_comes_on_and_the_resting_hat_nothing() {
    let mut devices = one_device();
    feed(&mut devices, &[packet(7, &[report(0, 8, 0)])]);
    let up = feed(&mut devices, &[packet(7, &[report(0, 0, 0)])]);
    assert_eq!(inputs(&up), ["hat1_up"]);
    let diagonal = feed(&mut devices, &[packet(7, &[report(0, 1, 0)])]);
    assert_eq!(inputs(&diagonal), ["hat1_right"], "up stays on, only right comes new");
    let rest = feed(&mut devices, &[packet(7, &[report(0, 8, 0)])]);
    assert!(rest.is_empty(), "back to rest: {rest:?}");
    let down = feed(&mut devices, &[packet(7, &[report(0, 4, 0)])]);
    assert_eq!(inputs(&down), ["hat1_down"]);
    let left = feed(&mut devices, &[packet(7, &[report(0, 8, 0), report(0, 6, 0)])]);
    assert_eq!(inputs(&left), ["hat1_left"]);
}

#[test]
fn an_axis_is_told_when_it_moves_far_and_not_when_it_only_shakes() {
    let mut devices = one_device();
    feed(&mut devices, &[packet(7, &[report(30_000, 8, 0)])]);
    let shake = feed(&mut devices, &[packet(7, &[report(30_300, 8, 0), report(29_800, 8, 0), report(32_000, 8, 0)])]);
    assert!(shake.is_empty(), "a shake of a few percent: {shake:?}");
    let moved = feed(&mut devices, &[packet(7, &[report(45_000, 8, 0)])]);
    assert_eq!(inputs(&moved), ["x"]);
    let after = feed(&mut devices, &[packet(7, &[report(45_500, 8, 0)])]);
    assert!(after.is_empty(), "the next look starts from where it was told: {after:?}");
    let back = feed(&mut devices, &[packet(7, &[report(5_000, 8, 0)])]);
    assert_eq!(inputs(&back), ["x"], "and the way back counts again");
}

#[test]
fn two_identical_sticks_keep_their_own_state_and_their_own_handle() {
    let mut devices = BTreeMap::from([(7, follow(0x3344, 0x03F3)), (9, follow(0x3344, 0x03F3))]);
    feed(&mut devices, &[packet(7, &[report(0, 8, 0)]), packet(9, &[report(0, 8, 0)])]);
    let told = feed(&mut devices, &[packet(7, &[report(0, 8, 0b10)]), packet(9, &[report(0, 8, 0b10)])]);
    assert_eq!(told.len(), 2, "each stick tells its own press: {told:?}");
    assert_eq!(told[0].device, told[1].device, "the same ids of the game");
    assert_eq!((told[0].handle, told[1].handle), (7, 9), "but two handles");
    let only_second = feed(&mut devices, &[packet(7, &[report(0, 8, 0b10)]), packet(9, &[report(0, 8, 0b110)])]);
    assert_eq!(inputs(&only_second), ["button3"]);
    assert_eq!(only_second[0].handle, 9, "the press of the second stick does not come from the first");
}

#[test]
fn a_packet_that_is_no_stick_or_whose_sizes_do_not_fit_is_not_read() {
    let mut keyboard = vec![0u8; HEADER + 16];
    keyboard[0..4].copy_from_slice(&1u32.to_ne_bytes());
    assert!(hid_reports(&keyboard).is_none(), "a key packet");
    let mut cut = packet(7, &[report(0, 8, 0), report(0, 8, 1)]);
    cut.truncate(cut.len() - 3);
    assert!(hid_reports(&cut).is_none(), "the second report is cut");
    let mut empty = packet(7, &[]);
    assert!(hid_reports(&empty).is_none(), "no report at all");
    empty.truncate(10);
    assert!(hid_reports(&empty).is_none(), "not even a head");
    let mut huge = packet(7, &[report(0, 8, 0)]);
    huge[HEADER..HEADER + 4].copy_from_slice(&u32::MAX.to_ne_bytes());
    assert!(hid_reports(&huge).is_none(), "a size that does not fit");
}

#[test]
fn a_report_the_parser_cannot_read_is_left_out_and_the_next_one_counts() {
    let mut device = follow(1, 2);
    device.feed(5, &[&report(0, 8, 0)], &mut parse);
    let short = [0u8, 1];
    let told = device.feed(5, &[&short, &report(0, 8, 1)], &mut parse);
    assert_eq!(inputs(&told), ["button1"]);
}

#[test]
fn the_layout_names_the_axes_by_usage_the_sliders_in_order_and_leaves_the_rest() {
    let mut layout = Layout::default();
    let value = |usage: u16, index: u16, page: u16| ValueCap {
        page,
        report: 0,
        range: false,
        first_usage: usage,
        first_index: index,
        last_index: index,
        count: 1,
        bits: 16,
        min: 0,
        max: 65_535,
    };
    for (n, usage) in [0x30u16, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38].into_iter().enumerate() {
        layout.add_values(value(usage, n as u16, 0x01));
    }
    layout.add_values(value(0x39, 9, 0x01));
    layout.add_values(value(0x39, 10, 0x01));
    layout.add_values(value(0x40, 11, 0x01));
    layout.add_values(value(0x30, 12, 0xFF00));
    layout.add_values(ValueCap { count: 4, ..value(0x30, 13, 0x01) });
    let names: Vec<Option<Kind>> = (0..14).map(|index| layout.kind(index)).collect();
    assert_eq!(
        names,
        [
            Some(Kind::Axis("x")),
            Some(Kind::Axis("y")),
            Some(Kind::Axis("z")),
            Some(Kind::Axis("rotx")),
            Some(Kind::Axis("roty")),
            Some(Kind::Axis("rotz")),
            Some(Kind::Axis("slider1")),
            Some(Kind::Axis("slider2")),
            None,
            Some(Kind::Hat(1)),
            Some(Kind::Hat(2)),
            None,
            None,
            None,
        ],
        "the third slider, an unknown usage, a vendor page and a value array count for nothing"
    );
}

/// The Virpil ACE Flight Pedals report no button and three values: Z, a slider and a dial. Lighting the map of the
/// pedals needs the names the game gives them, which are the ones the map has places for.
#[test]
fn the_three_axes_of_the_ace_pedals_are_named_as_the_map_of_the_pedals_has_them() {
    let mut layout = Layout::default();
    for (index, usage) in [0x32u16, 0x36, 0x37].into_iter().enumerate() {
        layout.add_values(ValueCap {
            page: 0x01,
            report: 1,
            range: false,
            first_usage: usage,
            first_index: index as u16,
            last_index: index as u16,
            count: 1,
            bits: 16,
            min: 0,
            max: 60_000,
        });
    }
    let named: Vec<Option<Kind>> = (0..3).map(|index| layout.kind(index)).collect();
    assert_eq!(named, [Some(Kind::Axis("z")), Some(Kind::Axis("slider1")), Some(Kind::Axis("slider2"))]);
    let mut on_map: Vec<&str> = crate::stick_map::ACE_PEDALS.inputs().map(|control| control.input).collect();
    on_map.sort_unstable();
    assert_eq!(on_map, ["slider1", "slider2", "z"], "every axis of the pedals has its place and nothing else does");
}

#[test]
fn buttons_of_a_range_count_from_the_usage_and_other_pages_do_not_count() {
    let mut layout = Layout::default();
    layout.add_buttons(ButtonCap {
        page: BUTTON_PAGE,
        report: 0,
        range: true,
        first_usage: 1,
        first_index: 0,
        last_index: 31,
    });
    layout.add_buttons(ButtonCap {
        page: BUTTON_PAGE,
        report: 0,
        range: true,
        first_usage: 33,
        first_index: 32,
        last_index: 33,
    });
    layout.add_buttons(ButtonCap {
        page: BUTTON_PAGE,
        report: 0,
        range: false,
        first_usage: 40,
        first_index: 34,
        last_index: 34,
    });
    layout.add_buttons(ButtonCap {
        page: 0x08,
        report: 0,
        range: true,
        first_usage: 1,
        first_index: 35,
        last_index: 36,
    });
    assert_eq!(layout.kind(0), Some(Kind::Button(1)));
    assert_eq!(layout.kind(31), Some(Kind::Button(32)));
    assert_eq!(layout.kind(32), Some(Kind::Button(33)));
    assert_eq!(layout.kind(34), Some(Kind::Button(40)));
    assert_eq!(layout.kind(35), None, "the LED page");
}

#[test]
fn the_values_of_hats_and_axes_land_on_one_scale_whatever_the_range() {
    assert_eq!(normalize(0, 16, 0, 65_535), 0);
    assert_eq!(normalize(65_535, 16, 0, 65_535), AXIS_FULL);
    assert_eq!(normalize(4_095, 12, 0, 4_095), AXIS_FULL);
    assert_eq!(normalize(0, 16, -32_768, 32_767), AXIS_FULL / 2 + 1, "a signed range, middle");
    assert_eq!(normalize(0x8000, 16, -32_768, 32_767), 0, "a signed range, lowest");
    assert_eq!(normalize(0xFFFF, 16, -32_768, 32_767), AXIS_FULL / 2, "minus one is just below the middle");
    assert_eq!(normalize(300, 8, 0, 0), AXIS_FULL * 44 / 255, "a range stated wrongly is the whole range of the bits");
    assert_eq!(hat_directions(0, 4, 0, 7), UP);
    assert_eq!(hat_directions(5, 4, 0, 7), DOWN | LEFT);
    assert_eq!(hat_directions(8, 4, 0, 7), 0, "the resting hat");
    assert_eq!(hat_directions(15, 4, 0, 7), 0);
    assert_eq!(hat_directions(1, 4, 1, 8), UP, "a hat that counts from one");
    assert_eq!(hat_directions(3, 3, 0, 3), LEFT, "four directions");
    assert_eq!(hat_directions(1, 8, 0, 0), 0, "an odd range tells nothing");
}

#[test]
fn the_queue_holds_no_press_twice_and_not_more_than_its_room() {
    let mut queue = Queue::default();
    let press = |input: &str| StickPress { device: (1, 2), handle: 3, input: input.to_string(), travel: 0 };
    queue.push(press("button1"));
    queue.push(press("button1"));
    queue.push(StickPress { handle: 4, ..press("button1") });
    assert_eq!(queue.presses.len(), 2, "the same press of the same stick once, another stick on its own");
    for n in 0..QUEUE_MAX * 2 {
        queue.push(press(&format!("button{n}")));
    }
    assert_eq!(queue.presses.len(), QUEUE_MAX);
}

/// A stick with 44 buttons (the SOL-R 2 goes to 44) and a hat: the button 44 and a direction of the hat are told,
/// and a button held down is told once, not again with the next report.
#[test]
fn the_44th_button_and_a_hat_direction_are_told() {
    let mut layout = Layout::default();
    layout.add_buttons(ButtonCap {
        page: BUTTON_PAGE,
        report: 0,
        range: true,
        first_usage: 1,
        first_index: 1,
        last_index: 44,
    });
    layout.add_values(ValueCap {
        page: 0x01,
        report: 0,
        range: false,
        first_usage: 0x39,
        first_index: 0,
        last_index: 0,
        count: 1,
        bits: 4,
        min: 1,
        max: 8,
    });
    let mut tracker = Tracker::default();
    // The hat rests (outside its range: no direction), then goes up while button 44 (data index 44) goes down.
    assert!(tracker.apply(&layout, 0, &[(0, 0)]).is_empty());
    let said = tracker.apply(&layout, 0, &[(44, 1), (0, 1)]);
    assert!(said.contains(&"button44".to_string()), "{said:?}");
    assert!(said.contains(&"hat1_up".to_string()), "{said:?}");
    assert!(tracker.apply(&layout, 0, &[(44, 1), (0, 1)]).is_empty(), "held: told once");
}

/// A stick with 36 buttons and a pedal axis, as a report of the HID parser would give it: the buttons above 32 and
/// the axis are told (the wait of the binding window used to know neither).
#[test]
fn the_36th_button_and_a_pedal_axis_are_told() {
    let mut layout = Layout::default();
    layout.add_buttons(ButtonCap {
        page: BUTTON_PAGE,
        report: 0,
        range: true,
        first_usage: 1,
        first_index: 2,
        last_index: 37,
    });
    layout.add_values(ValueCap {
        page: 0x01,
        report: 0,
        range: false,
        first_usage: 0x35,
        first_index: 0,
        last_index: 0,
        count: 1,
        bits: 16,
        min: 0,
        max: 65_535,
    });
    let mut tracker = Tracker::default();
    // Rest: the axis is only noted.
    assert!(tracker.apply(&layout, 0, &[(0, 0)]).is_empty());
    // Button 36 is data index 37; the pedal goes down by 70 %.
    let said = tracker.apply(&layout, 0, &[(37, 1), (0, 45_000)]);
    assert!(said.contains(&"button36".to_string()), "{said:?}");
    assert!(said.contains(&"rotz".to_string()), "{said:?}");
}
