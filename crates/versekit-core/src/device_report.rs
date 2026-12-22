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

//! The section "Eingabegeräte" of the error report: every game input device the system lists and every device
//! the game files name, one line each, with vendor and product number, the kind the device reports, whether
//! the program counts it as a stick, and the number the game gives it.
//!
//! The kind is the usage of the HID function block. Only a block of usage page 0x01 with the usage joystick,
//! game pad or multi-axis device counts ([`input_device::counts_as_stick`]); a device that reports another kind
//! stands here with "no". No path and no serial number go into the report: the path of a device holds the
//! serial number of some.

use crate::input_device::{self, HidBlock, SystemDevice};
use crate::joysticks::{self, Assigned, Device};
use crate::language::{Arg, Lang, t_in, tf_in};
use crate::paths::Paths;
use crate::report::Entry;

/// One device of the section, joined over vendor and product.
#[derive(Debug, Default)]
struct Row {
    vendor: u16,
    product: u16,
    name: String,
    /// The usages of its function blocks, `(page, usage)`, each once.
    kinds: Vec<(u16, u16)>,
    connected: bool,
    counted: bool,
    /// The `js` numbers of the binding.
    numbers: Vec<i64>,
    /// The numbers of the log (`Connected joystick<N>`).
    slots: Vec<u64>,
}

/// Is a function block of this kind worth a line even where the game does not name its device? Keyboards,
/// mice, system keys and blocks of the vendor are not.
fn worth_a_line(page: u16, usage: u16) -> bool {
    match page {
        0x01 => !matches!(usage, 0x02 | 0x06 | 0x80),
        0x02 | 0x05 => true,
        _ => false,
    }
}

/// The kind of a function block in words, with its numbers.
fn kind_text(page: u16, usage: u16, lang: Lang) -> String {
    let word = match (page, usage) {
        (0x01, 0x04) => t_in(lang, "b_gr_joystick"),
        (0x01, 0x05) => t_in(lang, "b_gr_gamepad"),
        (0x01, 0x08) => t_in(lang, "b_gr_mehrachs"),
        (0x02, _) => t_in(lang, "b_gr_simulation"),
        _ => "HID".to_string(),
    };
    format!("{word} ({page:02X}:{usage:02X})")
}

/// The row of a device, made where it is missing.
fn row_for(rows: &mut Vec<Row>, vendor: u16, product: u16) -> &mut Row {
    let at = match rows.iter().position(|row| row.vendor == vendor && row.product == product) {
        Some(at) => at,
        None => {
            rows.push(Row { vendor, product, ..Row::default() });
            rows.len() - 1
        }
    };
    &mut rows[at]
}

/// The lines of the section. `blocks` is the list of the system with the usages (`None` where the system tells
/// none: then `system`, the sticks the program counts, stands in for it).
pub fn entries(
    blocks: Option<&[HidBlock]>,
    system: &[SystemDevice],
    seen: &[Device],
    stored: &[Assigned],
    lang: Lang,
) -> Vec<Entry> {
    let mut rows: Vec<Row> = Vec::new();
    match blocks {
        Some(blocks) => {
            let named = |vendor: u16, product: u16| {
                let id = input_device::ident_from_ids(u64::from(vendor), u64::from(product));
                seen.iter().any(|d| d.id.eq_ignore_ascii_case(&id))
                    || stored.iter().any(|a| a.id.eq_ignore_ascii_case(&id))
            };
            // A device gets a line for one block worth it; then every block of it shows.
            let wanted = |vendor: u16, product: u16| {
                named(vendor, product)
                    || blocks
                        .iter()
                        .any(|b| b.vendor == vendor && b.product == product && worth_a_line(b.page, b.usage))
            };
            for block in blocks {
                if !wanted(block.vendor, block.product) {
                    continue;
                }
                let row = row_for(&mut rows, block.vendor, block.product);
                row.connected = true;
                row.counted |= input_device::counts_as_stick(block.page, block.usage);
                if !row.kinds.contains(&(block.page, block.usage)) {
                    row.kinds.push((block.page, block.usage));
                }
                if row.name.is_empty() {
                    row.name.clone_from(&block.name);
                }
            }
        }
        None => {
            for device in system {
                let Some((vendor, product)) = input_device::ids_from_ident(&device.id) else { continue };
                let row = row_for(&mut rows, vendor, product);
                row.connected = true;
                row.counted = true;
                if row.name.is_empty() {
                    row.name.clone_from(&device.name);
                }
            }
        }
    }
    for device in seen {
        let Some((vendor, product)) = input_device::ids_from_ident(&device.id) else { continue };
        let row = row_for(&mut rows, vendor, product);
        row.slots.push(device.slot);
        if row.name.is_empty() {
            row.name.clone_from(&device.name);
        }
    }
    for entry in stored {
        let Some((vendor, product)) = input_device::ids_from_ident(&entry.id) else { continue };
        let row = row_for(&mut rows, vendor, product);
        row.numbers.push(entry.number);
        if row.name.is_empty() {
            row.name.clone_from(&entry.name);
        }
    }
    if rows.is_empty() {
        return vec![Entry::new(t_in(lang, "bf_h_geraete"), t_in(lang, "b_gr_keine"))];
    }
    rows.into_iter().map(|row| line(&row, lang)).collect()
}

/// One line of the section.
fn line(row: &Row, lang: Lang) -> Entry {
    let kinds = if row.kinds.is_empty() {
        "—".to_string()
    } else {
        row.kinds.iter().map(|(page, usage)| kind_text(*page, *usage, lang)).collect::<Vec<_>>().join(", ")
    };
    let detected = match (row.connected, row.counted) {
        (false, _) => t_in(lang, "b_gr_ab"),
        (true, true) => t_in(lang, "b_gr_ja"),
        (true, false) => t_in(lang, "b_gr_nein"),
    };
    let mut game: Vec<String> = row.numbers.iter().map(|number| format!("js{number}")).collect();
    game.extend(row.slots.iter().map(|slot| tf_in(lang, "b_gr_log", &[("0", Arg::from(slot.to_string()))])));
    let game = if game.is_empty() { t_in(lang, "b_gr_nie") } else { game.join(", ") };
    let name = if row.name.is_empty() { t_in(lang, "b_gr_ohne_name") } else { row.name.clone() };
    Entry::new(
        name,
        tf_in(
            lang,
            "b_gr_zeile",
            &[
                ("0", Arg::from(format!("{:04X}", row.vendor))),
                ("1", Arg::from(format!("{:04X}", row.product))),
                ("2", Arg::from(kinds)),
                ("3", Arg::from(detected)),
                ("4", Arg::from(game)),
            ],
        ),
    )
}

/// The section for this computer and the game files of `paths`.
pub fn collect(paths: &Paths, lang: Lang) -> Vec<Entry> {
    let blocks = input_device::hid_blocks();
    let system = if blocks.is_some() { Vec::new() } else { input_device::devices_for_report() };
    let folder = paths.game_folder();
    let seen = joysticks::devices(paths, folder.as_deref());
    let stored = joysticks::assignment(paths, None, folder.as_deref());
    entries(blocks.as_deref(), &system, &seen, &stored, lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(name: &str, vendor: u16, product: u16, page: u16, usage: u16) -> HidBlock {
        HidBlock { name: name.into(), vendor, product, page, usage }
    }

    fn id(vendor: u16, product: u16) -> String {
        input_device::ident_from_ids(u64::from(vendor), u64::from(product))
    }

    /// The lines as `(label, value)`.
    fn lines(list: &[Entry]) -> Vec<(String, String)> {
        list.iter().map(|e| (e.label.clone(), e.value.clone().unwrap_or_default())).collect()
    }

    #[test]
    fn a_device_that_reports_another_kind_stands_with_no_and_its_kind() {
        let blocks = [
            block("Saitek Pro Flight X-56 Rhino Stick", 0x0738, 0xA215, 0x01, 0x04),
            block("Saitek Pro Flight X-56 Rhino Throttle", 0x0738, 0xA221, 0x01, 0x04),
            block("T-Rudder", 0x044F, 0xB679, 0x02, 0xBA),
            block("Keyboard", 0x046D, 0xC33F, 0x01, 0x06),
            block("Headset", 0x1532, 0x0527, 0x0C, 0x01),
        ];
        let seen = [Device { slot: 1, name: "T-Rudder".into(), id: id(0x044F, 0xB679) }];
        let stored = [Assigned { number: 1, name: "X-56 Stick".into(), id: id(0x0738, 0xA215) }];
        let got = lines(&entries(Some(&blocks), &[], &seen, &stored, Lang::De));
        assert_eq!(
            got,
            [
                (
                    "Saitek Pro Flight X-56 Rhino Stick".to_string(),
                    "VID 0738 · PID A215 · Joystick (01:04) · erkannt: ja · Spiel: js1".to_string()
                ),
                (
                    "Saitek Pro Flight X-56 Rhino Throttle".to_string(),
                    "VID 0738 · PID A221 · Joystick (01:04) · erkannt: ja · Spiel: nicht in den Spieldateien"
                        .to_string()
                ),
                (
                    "T-Rudder".to_string(),
                    "VID 044F · PID B679 · Simulation (02:BA) · erkannt: nein · Spiel: Log joystick1".to_string()
                ),
            ],
            "keyboard and headset stay out, the pedals stand with no"
        );
    }

    #[test]
    fn the_blocks_of_one_device_make_one_line_and_any_stick_block_counts() {
        let blocks = [
            block("Pedals", 0x044F, 0xB68F, 0xFF00, 0x01),
            block("Pedals", 0x044F, 0xB68F, 0x01, 0x04),
            block("Pedals", 0x044F, 0xB68F, 0x01, 0x04),
        ];
        let got = lines(&entries(Some(&blocks), &[], &[], &[], Lang::En));
        assert_eq!(
            got,
            [(
                "Pedals".to_string(),
                "VID 044F · PID B68F · HID (FF00:01), Joystick (01:04) · detected: yes · game: not in the game files"
                    .to_string()
            )]
        );
    }

    #[test]
    fn a_device_only_in_the_game_files_is_not_plugged_in_and_a_vendor_block_of_it_shows() {
        let stored = [
            Assigned { number: 2, name: "TPR".into(), id: id(0x044F, 0xB68E) },
            Assigned { number: 3, name: "Gone".into(), id: id(0x1234, 0x5678) },
            Assigned { number: 4, name: "XInput".into(), id: "{6F1D2B61-D5A0-11CF-BFC7-444553540000}".into() },
        ];
        let blocks = [block("", 0x044F, 0xB68E, 0xFF00, 0x01), block("", 0x0001, 0x0002, 0x01, 0x05)];
        let got = lines(&entries(Some(&blocks), &[], &[], &stored, Lang::De));
        assert_eq!(
            got,
            [
                ("TPR".to_string(), "VID 044F · PID B68E · HID (FF00:01) · erkannt: nein · Spiel: js2".to_string()),
                (
                    "(ohne Namen)".to_string(),
                    "VID 0001 · PID 0002 · Gamepad (01:05) · erkannt: ja · Spiel: nicht in den Spieldateien"
                        .to_string()
                ),
                ("Gone".to_string(), "VID 1234 · PID 5678 · — · erkannt: nicht angesteckt · Spiel: js3".to_string()),
            ],
            "the block of the vendor shows because the game names the device; an id of another form is left out"
        );
    }

    #[test]
    fn without_usages_the_counted_sticks_stand_in_and_nothing_found_says_so() {
        let system = [SystemDevice { path: "/dev/input/js0".into(), name: "Stick".into(), id: id(0x3344, 0x43F5) }];
        let got = lines(&entries(None, &system, &[], &[], Lang::En));
        assert_eq!(
            got,
            [(
                "Stick".to_string(),
                "VID 3344 · PID 43F5 · — · detected: yes · game: not in the game files".to_string()
            )]
        );
        let none = lines(&entries(Some(&[]), &[], &[], &[], Lang::De));
        assert_eq!(none, [("Eingabegeräte".to_string(), "keine gefunden".to_string())]);
    }

    #[test]
    fn the_id_of_the_game_gives_vendor_and_product() {
        assert_eq!(input_device::ids_from_ident("{A2210738-0000-0000-0000-504944564944}"), Some((0x0738, 0xA221)));
        assert_eq!(input_device::ids_from_ident("b679044f-0000-0000-0000-504944564944"), Some((0x044F, 0xB679)));
        assert_eq!(input_device::ids_from_ident("{6F1D2B61-D5A0-11CF-BFC7-444553540000}"), None);
        assert_eq!(input_device::ids_from_ident("XYZ10738-0000-0000-0000-504944564944"), None);
    }

    /// By hand: `cargo test -p versekit-core --lib -- device_report::tests::show --ignored --nocapture` prints the
    /// section for this computer.
    #[test]
    #[ignore = "reads the devices of this computer"]
    fn show_the_section_for_this_computer() {
        let blocks = input_device::hid_blocks();
        for entry in entries(blocks.as_deref(), &input_device::devices(), &[], &[], Lang::De) {
            println!("{}: {}", entry.label, entry.value.unwrap_or_default());
        }
    }
}
