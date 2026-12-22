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

//! What the sticks press, by Raw Input in a thread of its own (Windows): for the lighting of the joystick map.
//! Other systems follow the event files of the sticks ([`crate::input_device::follow_presses`]).
//!
//! ⛔ **No winmm.** `joyGetPosEx` runs DirectInput inside the program; for empty slots DirectInput searches the
//! devices again and can overrun its own heap block (`0xc0000374`, no `catch` helps). Raw Input is delivered by
//! the window manager: no device is opened, no driver is asked, DirectInput is never loaded. A report of a stick
//! is read with the HID parser (`HidP_GetData`), which reads only the bytes it is given, against the description
//! of the device (`RIDI_PREPARSEDDATA`, asked once per device).
//!
//! ⚠ **One registration per process and usage.** The listener registers the usages of the game devices (usage
//! page 0x01, usages 0x04, 0x05 and 0x08) for a message-only window of its own; the keyboard listener of the
//! overlay ([`crate::key_listener`]) holds usage 0x06 and is not touched. Nothing else of the process registers
//! these three usages, so there is one listener at a time ([`Listener::start`] gives `None` for a second).
//! It registers with `RIDEV_INPUTSINK`: no focus is needed and the game gets every report as before.
//!
//! The thread reads every report, keeps the last state of each stick and tells only what **changed**: a button
//! that went down (`button5`), a hat direction that came on (`hat1_up`), an axis that moved by [`AXIS_STEP`] from
//! where it was last told (`x`, `rotz`, `slider1`). At rest a HOTAS sends the same values twice a second; they
//! tell nothing. The page takes what came once per frame ([`Listener::take`]), so a stick with 1000 reports a
//! second costs the page nothing but one look per picture. A listener nobody asks for any more ends by itself
//! after [`GRACE_MS`] and gives its registration back.
//!
//! The names are those of the binding file: buttons from 1 as the usage says; the axes by usage (X, Y, Z, Rx,
//! Ry, Rz; of the sliders, dials and wheels the first is `slider1`, the second `slider2`); the hats by their
//! order in the report.

use std::collections::{BTreeMap, BTreeSet};

/// The full range of an axis after [`normalize`].
pub const AXIS_FULL: u32 = 65_535;
/// How far an axis has to move from where it was last told to count as a press (15 % of its way).
pub const AXIS_STEP: u32 = 9_830;
/// How long a listener goes on after the page last asked it, in milliseconds.
pub const GRACE_MS: u64 = 5_000;
/// The usage page of the buttons.
pub const BUTTON_PAGE: u16 = 0x09;
/// `RIM_TYPEHID`.
pub const TYPE_HID: u32 = 2;
/// The most presses held back for the page; more of the same are not told twice.
const QUEUE_MAX: usize = 512;

/// The bytes in front of the device part of a Raw Input packet (`RAWINPUTHEADER`: type, size, device,
/// `wParam`).
pub const HEADER: usize = 8 + 2 * std::mem::size_of::<usize>();

/// One press of a stick: which device (vendor and product, the ids of the game), which handle of the system
/// (tells two identical sticks apart), and which input (`button10`, `hat1_up`, `x`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StickPress {
    pub device: (u16, u16),
    pub handle: u64,
    pub input: String,
    /// How far an axis is from where it rested, on the scale `0..=AXIS_FULL`; 0 for a button and a hat direction.
    pub travel: u32,
}

/// What a control of a device is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A button, by its number (from 1).
    Button(u16),
    /// An axis, by the name of the binding file.
    Axis(&'static str),
    /// A hat, by its number (from 1).
    Hat(u8),
}

/// One control of a device: its kind, the report it comes in, and for a value its size and range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Control {
    pub kind: Kind,
    /// The report id of the report that carries it (0 for a device without report ids).
    pub report: u8,
    pub bits: u16,
    pub min: i32,
    pub max: i32,
}

/// A value capability of a device as the HID parser describes it (`HIDP_VALUE_CAPS`), reduced to what is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueCap {
    pub page: u16,
    pub report: u8,
    /// One cap for several usages in a row (`IsRange`).
    pub range: bool,
    pub first_usage: u16,
    pub first_index: u16,
    pub last_index: u16,
    /// How many values the cap carries; more than one without a range is a value array.
    pub count: u16,
    pub bits: u16,
    pub min: i32,
    pub max: i32,
}

/// A button capability (`HIDP_BUTTON_CAPS`), reduced to what is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonCap {
    pub page: u16,
    pub report: u8,
    pub range: bool,
    pub first_usage: u16,
    pub first_index: u16,
    pub last_index: u16,
}

/// The controls of one device by their data index (the number the HID parser gives every control).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    controls: BTreeMap<u16, Control>,
    sliders: u8,
    hats: u8,
}

impl Layout {
    /// Adds the controls of a value capability that count (axes and hats). A value array (several values under
    /// one data index) is left out: its values cannot be told apart.
    pub fn add_values(&mut self, cap: ValueCap) {
        if !cap.range && cap.count > 1 {
            return;
        }
        let last = if cap.range { cap.last_index } else { cap.first_index };
        for (offset, index) in (cap.first_index..=last).enumerate() {
            let Some(usage) = u16::try_from(offset).ok().and_then(|offset| cap.first_usage.checked_add(offset)) else {
                continue;
            };
            let kind = match (cap.page, usage) {
                (0x01, 0x30) => Kind::Axis("x"),
                (0x01, 0x31) => Kind::Axis("y"),
                (0x01, 0x32) => Kind::Axis("z"),
                (0x01, 0x33) => Kind::Axis("rotx"),
                (0x01, 0x34) => Kind::Axis("roty"),
                (0x01, 0x35) => Kind::Axis("rotz"),
                (0x01, 0x36..=0x38) => {
                    self.sliders = self.sliders.saturating_add(1);
                    match self.sliders {
                        1 => Kind::Axis("slider1"),
                        2 => Kind::Axis("slider2"),
                        _ => continue,
                    }
                }
                (0x01, 0x39) => {
                    self.hats = self.hats.saturating_add(1);
                    Kind::Hat(self.hats)
                }
                _ => continue,
            };
            self.controls
                .insert(index, Control { kind, report: cap.report, bits: cap.bits, min: cap.min, max: cap.max });
        }
    }

    /// Adds the buttons of a button capability; other pages (keys, LEDs) do not count.
    pub fn add_buttons(&mut self, cap: ButtonCap) {
        if cap.page != BUTTON_PAGE {
            return;
        }
        let last = if cap.range { cap.last_index } else { cap.first_index };
        for (offset, index) in (cap.first_index..=last).enumerate() {
            let Some(number) = u16::try_from(offset).ok().and_then(|offset| cap.first_usage.checked_add(offset)) else {
                continue;
            };
            self.controls
                .insert(index, Control { kind: Kind::Button(number), report: cap.report, bits: 1, min: 0, max: 1 });
        }
    }

    pub fn is_empty(&self) -> bool {
        self.controls.is_empty()
    }

    /// The kind of the control with this data index.
    pub fn kind(&self, index: u16) -> Option<Kind> {
        self.controls.get(&index).map(|control| control.kind)
    }
}

/// The value of an axis on the scale `0..=AXIS_FULL`. `raw` holds `bits` bits as the report carries them; a
/// range that starts below zero is read as signed. A range the device states wrongly (the maximum not above the
/// minimum) is taken as the whole unsigned range of the bits. Values outside the range are held at its ends.
pub fn normalize(raw: u32, bits: u16, min: i32, max: i32) -> u32 {
    let bits = u32::from(bits.clamp(1, 32));
    let mask = if bits == 32 { u64::from(u32::MAX) } else { (1u64 << bits) - 1 };
    let unsigned = u64::from(raw) & mask;
    let (value, low, high) = if max > min {
        let negative = min < 0 && (unsigned >> (bits - 1)) & 1 == 1;
        let value = if negative { unsigned as i64 - (mask as i64 + 1) } else { unsigned as i64 };
        (value, i64::from(min), i64::from(max))
    } else {
        (unsigned as i64, 0, mask as i64)
    };
    let scaled = (value.clamp(low, high) - low) * i64::from(AXIS_FULL) / (high - low);
    u32::try_from(scaled).unwrap_or(AXIS_FULL)
}

/// The directions of a hat as bits.
const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

/// The directions a hat value says: for a hat of eight directions the value counts from the minimum clockwise
/// from up (up, up-right, right, …), for four directions up, right, down, left. A value outside the range is the
/// resting hat (no direction).
pub fn hat_directions(raw: u32, bits: u16, min: i32, max: i32) -> u8 {
    let bits = u32::from(bits.clamp(1, 32));
    let mask = if bits == 32 { u64::from(u32::MAX) } else { (1u64 << bits) - 1 };
    let value = i64::from(u32::try_from(u64::from(raw) & mask).unwrap_or(u32::MAX));
    let signed = if min < 0 && bits < 32 && (value >> (bits - 1)) & 1 == 1 { value - (mask as i64 + 1) } else { value };
    if signed < i64::from(min) || signed > i64::from(max) {
        return 0;
    }
    let step = signed - i64::from(min);
    match i64::from(max) - i64::from(min) + 1 {
        8 => match step {
            0 => UP,
            1 => UP | RIGHT,
            2 => RIGHT,
            3 => DOWN | RIGHT,
            4 => DOWN,
            5 => DOWN | LEFT,
            6 => LEFT,
            7 => UP | LEFT,
            _ => 0,
        },
        4 => match step {
            0 => UP,
            1 => RIGHT,
            2 => DOWN,
            3 => LEFT,
            _ => 0,
        },
        _ => 0,
    }
}

/// What a device told so far, to find out what changed with the next report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tracker {
    /// The data indexes of the buttons that are down.
    down: BTreeSet<u16>,
    /// Where each axis was last told (or first seen).
    axes: BTreeMap<u16, u32>,
    /// Where each axis rested when it was first seen.
    rest: BTreeMap<u16, u32>,
    /// The directions each hat shows now.
    hats: BTreeMap<u16, u8>,
}

impl Tracker {
    /// Takes one report with the id `report`: `data` are the controls the parser found in it (data index, raw
    /// value; a button only while it is down). Gives the inputs that **came on** with it: a button that was up,
    /// a hat direction that was off, an axis that moved by [`AXIS_STEP`] from where it was last told. The first
    /// state of an axis and of a hat is only noted; a button held at the first look counts as pressed.
    pub fn apply(&mut self, layout: &Layout, report: u8, data: &[(u16, u32)]) -> Vec<String> {
        self.apply_travel(layout, report, data).into_iter().map(|(input, _)| input).collect()
    }

    /// As [`Tracker::apply`], with how far each input is from where it rested on the scale `0..=AXIS_FULL`: the
    /// distance of an axis from its first state, 0 for a button and a hat direction.
    pub fn apply_travel(&mut self, layout: &Layout, report: u8, data: &[(u16, u32)]) -> Vec<(String, u32)> {
        let mut said = Vec::new();
        for (&index, control) in &layout.controls {
            if control.report != report {
                continue;
            }
            let found = data.iter().find(|(at, _)| *at == index).map(|(_, value)| *value);
            match (control.kind, found) {
                (Kind::Button(number), found) => {
                    if found.is_some() {
                        if self.down.insert(index) {
                            said.push((format!("button{number}"), 0));
                        }
                    } else {
                        self.down.remove(&index);
                    }
                }
                (Kind::Axis(name), Some(raw)) => {
                    let value = normalize(raw, control.bits, control.min, control.max);
                    match self.axes.get(&index) {
                        None => {
                            self.axes.insert(index, value);
                            self.rest.insert(index, value);
                        }
                        Some(told) if value.abs_diff(*told) >= AXIS_STEP => {
                            self.axes.insert(index, value);
                            let rest = self.rest.get(&index).copied().unwrap_or(value);
                            said.push((name.to_string(), value.abs_diff(rest)));
                        }
                        Some(_) => {}
                    }
                }
                (Kind::Hat(number), Some(raw)) => {
                    let now = hat_directions(raw, control.bits, control.min, control.max);
                    let before = self.hats.insert(index, now).unwrap_or(0);
                    for (bit, word) in [(UP, "up"), (DOWN, "down"), (LEFT, "left"), (RIGHT, "right")] {
                        if now & bit != 0 && before & bit == 0 {
                            said.push((format!("hat{number}_{word}"), 0));
                        }
                    }
                }
                (Kind::Axis(_) | Kind::Hat(_), None) => {}
            }
        }
        said
    }
}

/// The plain number at `at` of a packet, in the byte order of the system that wrote it.
fn read_u32(packet: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(packet.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// A Raw Input packet of a HID device (`RAWINPUT` as `GetRawInputData` fills it): the device and its reports.
/// `None` for a packet of another type, without reports, or one whose stated sizes do not fit in its bytes.
pub fn hid_reports(packet: &[u8]) -> Option<(u64, Vec<&[u8]>)> {
    let kind = read_u32(packet, 0)?;
    if kind != TYPE_HID {
        return None;
    }
    let width = std::mem::size_of::<usize>();
    let device = u64::try_from(usize::from_ne_bytes(packet.get(8..8 + width)?.try_into().ok()?)).ok()?;
    let size = usize::try_from(read_u32(packet, HEADER)?).ok()?;
    let count = usize::try_from(read_u32(packet, HEADER + 4)?).ok()?;
    if size == 0 || count == 0 {
        return None;
    }
    let start = HEADER + 8;
    let body = packet.get(start..start.checked_add(size.checked_mul(count)?)?)?;
    Some((device, body.chunks_exact(size).collect()))
}

/// One stick as the listener follows it: whose it is, what it has, what it told so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Follow {
    pub ids: (u16, u16),
    pub layout: Layout,
    pub tracker: Tracker,
}

/// What a parser makes of one report: its report id and the controls found in it (data index, raw value).
pub type Parsed = (u8, Vec<(u16, u32)>);

impl Follow {
    /// The presses the reports of one packet of the device with this system `handle` bring; `read` is the HID
    /// parser (given the layout of the device; `None` for a report it cannot read, which is then left out).
    pub fn feed(
        &mut self,
        handle: u64,
        reports: &[&[u8]],
        read: &mut dyn FnMut(&Layout, &[u8]) -> Option<Parsed>,
    ) -> Vec<StickPress> {
        let mut presses = Vec::new();
        for report in reports {
            let Some((id, data)) = read(&self.layout, report) else { continue };
            for (input, travel) in self.tracker.apply_travel(&self.layout, id, &data) {
                presses.push(StickPress { device: self.ids, handle, input, travel });
            }
        }
        presses
    }
}

/// What the thread hands to the page: the presses since the last look, without repeats.
#[derive(Default)]
struct Queue {
    presses: Vec<StickPress>,
}

impl Queue {
    fn push(&mut self, press: StickPress) {
        if self.presses.len() < QUEUE_MAX && !self.presses.contains(&press) {
            self.presses.push(press);
        }
    }
}

#[cfg(windows)]
pub use system::Listener;
#[cfg(not(windows))]
pub use unix::Listener;

/// Can the sticks be followed on this system, and is one connected?
pub fn available() -> bool {
    crate::input_device::sticks_present()
}

#[cfg(windows)]
mod system {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Instant;

    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HIDP_BUTTON_CAPS, HIDP_CAPS, HIDP_DATA, HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, HidP_GetButtonCaps, HidP_GetCaps,
        HidP_GetData, HidP_GetValueCaps, HidP_Input, HidP_MaxDataListLength,
    };
    use windows_sys::Win32::Foundation::{HANDLE, HWND};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::{
        GetRawInputDeviceInfoW, RAWINPUTDEVICE, RIDEV_INPUTSINK, RIDEV_REMOVE, RIDI_PREPARSEDDATA,
        RegisterRawInputDevices,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, GetMessageW, KillTimer, MSG, PostQuitMessage, PostThreadMessageW, SetTimer,
        WM_INPUT, WM_QUIT, WM_TIMER,
    };

    use super::{ButtonCap, Follow, GRACE_MS, Layout, Queue, StickPress, Tracker, ValueCap, hid_reports};
    use crate::key_listener::{message_window, packet};

    /// What the functions of Raw Input give when they fail.
    const FAIL: u32 = u32::MAX;
    /// The timer that looks every second whether the page still asks.
    const TIMER: usize = 1;

    /// One device: what it is and has told so far, and the HID parser with its description and room for the
    /// answers.
    struct Device {
        follow: Follow,
        parser: Parser,
    }

    /// The description of a device (`PHIDP_PREPARSED_DATA`, aligned for the parser) and room for its answers.
    struct Parser {
        described: Vec<u64>,
        data: Vec<HIDP_DATA>,
        scratch: Vec<u8>,
    }

    impl Device {
        /// The device behind a Raw Input handle; `None` where it is no game device, its description cannot be
        /// read or nothing of it counts.
        fn of(handle: HANDLE) -> Option<Device> {
            let (page, usage, vendor, product) = crate::input_device::hid_info_of(handle)?;
            if !crate::input_device::counts_as_stick(page, usage) {
                return None;
            }
            let mut size: u32 = 0;
            // SAFETY: a null buffer only asks for the size in bytes.
            let asked =
                unsafe { GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, std::ptr::null_mut(), &raw mut size) };
            if asked == FAIL || size == 0 {
                return None;
            }
            let mut described: Vec<u64> = vec![0; (size as usize).div_ceil(8)];
            let mut room = size;
            // SAFETY: the buffer holds at least `size` bytes and lives during the call.
            let got = unsafe {
                GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, described.as_mut_ptr().cast(), &raw mut room)
            };
            if got == FAIL || got > size {
                return None;
            }
            let mut parser = Parser { described, data: Vec::new(), scratch: Vec::new() };
            let mut layout = Layout::default();
            let parsed = parser.described();
            let mut caps = HIDP_CAPS::default();
            // SAFETY: the description was filled above and lives in `parser`; `caps` lives during the call.
            if unsafe { HidP_GetCaps(parsed, &raw mut caps) } != HIDP_STATUS_SUCCESS {
                return None;
            }
            let mut count = caps.NumberInputValueCaps;
            let mut values = vec![HIDP_VALUE_CAPS::default(); usize::from(count)];
            // SAFETY: the list holds `count` entries; the description lives in `parser`.
            if count > 0
                && unsafe { HidP_GetValueCaps(HidP_Input, values.as_mut_ptr(), &raw mut count, parsed) }
                    == HIDP_STATUS_SUCCESS
            {
                values.truncate(usize::from(count));
                for cap in &values {
                    layout.add_values(value_cap(cap));
                }
            }
            let mut count = caps.NumberInputButtonCaps;
            let mut buttons = vec![HIDP_BUTTON_CAPS::default(); usize::from(count)];
            // SAFETY: as above.
            if count > 0
                && unsafe { HidP_GetButtonCaps(HidP_Input, buttons.as_mut_ptr(), &raw mut count, parsed) }
                    == HIDP_STATUS_SUCCESS
            {
                buttons.truncate(usize::from(count));
                for cap in &buttons {
                    layout.add_buttons(button_cap(cap));
                }
            }
            if layout.is_empty() {
                return None;
            }
            // SAFETY: the description lives in `parser`.
            let longest = unsafe { HidP_MaxDataListLength(HidP_Input, parsed) };
            parser.data = vec![HIDP_DATA::default(); longest as usize];
            Some(Device { follow: Follow { ids: (vendor, product), layout, tracker: Tracker::default() }, parser })
        }
    }

    impl Parser {
        fn described(&self) -> isize {
            self.described.as_ptr() as isize
        }

        /// The controls one report carries: (data index, raw value; a button only while it is down).
        fn read(&mut self, layout: &Layout, report: &[u8]) -> Option<Vec<(u16, u32)>> {
            self.scratch.clear();
            self.scratch.extend_from_slice(report);
            let mut length = u32::try_from(self.data.len()).ok()?;
            let parsed = self.described();
            // SAFETY: the list holds `length` entries, the report copy is as long as stated, the description
            // lives in `self`; the parser only reads the report.
            let status = unsafe {
                HidP_GetData(
                    HidP_Input,
                    self.data.as_mut_ptr(),
                    &raw mut length,
                    parsed,
                    self.scratch.as_mut_ptr(),
                    u32::try_from(self.scratch.len()).ok()?,
                )
            };
            if status != HIDP_STATUS_SUCCESS {
                return None;
            }
            let found = self.data.get(..length as usize)?;
            Some(
                found
                    .iter()
                    .filter_map(|item| match layout.kind(item.DataIndex)? {
                        super::Kind::Button(_) => Some((item.DataIndex, 1)),
                        // SAFETY: for a value the parser fills the raw value of the union.
                        super::Kind::Axis(_) | super::Kind::Hat(_) => {
                            Some((item.DataIndex, unsafe { item.Anonymous.RawValue }))
                        }
                    })
                    .collect(),
            )
        }
    }

    fn value_cap(cap: &HIDP_VALUE_CAPS) -> ValueCap {
        // SAFETY: both parts of the union are plain numbers; `IsRange` says which one the parser filled.
        let (first_usage, first_index, last_index) = unsafe {
            if cap.IsRange != 0 {
                (cap.Anonymous.Range.UsageMin, cap.Anonymous.Range.DataIndexMin, cap.Anonymous.Range.DataIndexMax)
            } else {
                (cap.Anonymous.NotRange.Usage, cap.Anonymous.NotRange.DataIndex, cap.Anonymous.NotRange.DataIndex)
            }
        };
        ValueCap {
            page: cap.UsagePage,
            report: cap.ReportID,
            range: cap.IsRange != 0,
            first_usage,
            first_index,
            last_index,
            count: cap.ReportCount,
            bits: cap.BitSize,
            min: cap.LogicalMin,
            max: cap.LogicalMax,
        }
    }

    fn button_cap(cap: &HIDP_BUTTON_CAPS) -> ButtonCap {
        // SAFETY: as in `value_cap`.
        let (first_usage, first_index, last_index) = unsafe {
            if cap.IsRange != 0 {
                (cap.Anonymous.Range.UsageMin, cap.Anonymous.Range.DataIndexMin, cap.Anonymous.Range.DataIndexMax)
            } else {
                (cap.Anonymous.NotRange.Usage, cap.Anonymous.NotRange.DataIndex, cap.Anonymous.NotRange.DataIndex)
            }
        };
        ButtonCap {
            page: cap.UsagePage,
            report: cap.ReportID,
            range: cap.IsRange != 0,
            first_usage,
            first_index,
            last_index,
        }
    }

    /// Registers the game devices for `window` (also while another program is in front), or takes their
    /// registration of this process away (`window` = `None`).
    fn register(window: Option<HWND>) -> bool {
        let devices: Vec<RAWINPUTDEVICE> = crate::input_device::GAME_USAGES
            .iter()
            .map(|&usage| RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: usage,
                dwFlags: if window.is_some() { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
                hwndTarget: window.unwrap_or(std::ptr::null_mut()),
            })
            .collect();
        // SAFETY: the list lives during the call and its size is that of one element.
        unsafe {
            RegisterRawInputDevices(
                devices.as_ptr(),
                devices.len() as u32,
                std::mem::size_of::<RAWINPUTDEVICE>() as u32,
            ) != 0
        }
    }

    /// What the thread and the page share.
    struct Shared {
        queue: Mutex<Queue>,
        /// Does the thread run?
        alive: AtomicBool,
        /// When the page last asked, in milliseconds since [`origin`].
        asked: AtomicU64,
    }

    fn origin() -> Instant {
        static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        *ORIGIN.get_or_init(Instant::now)
    }

    fn millis() -> u64 {
        origin().elapsed().as_millis() as u64
    }

    /// Is a listener there? Windows keeps one registration per process and usage.
    static ACTIVE: AtomicBool = AtomicBool::new(false);

    /// The presses of the sticks, as long as the value lives and is asked.
    pub struct Listener {
        thread: u32,
        shared: Arc<Shared>,
        join: Option<std::thread::JoinHandle<()>>,
    }

    impl Listener {
        /// Starts following the sticks; `None` where a listener runs already, the window cannot be made or
        /// Windows refuses the registration.
        pub fn start() -> Option<Listener> {
            if ACTIVE.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
                return None;
            }
            let shared = Arc::new(Shared {
                queue: Mutex::new(Queue::default()),
                alive: AtomicBool::new(true),
                asked: AtomicU64::new(millis()),
            });
            let (started, answer) = mpsc::channel();
            let inside = Arc::clone(&shared);
            let spawned = std::thread::Builder::new().name("versekit-stick-input".into()).spawn(move || {
                serve(&inside, &started);
                inside.alive.store(false, Ordering::SeqCst);
                ACTIVE.store(false, Ordering::SeqCst);
            });
            let Ok(join) = spawned else {
                ACTIVE.store(false, Ordering::SeqCst);
                return None;
            };
            match answer.recv() {
                Ok(Some(thread)) => Some(Listener { thread, shared, join: Some(join) }),
                _ => {
                    let _ = join.join();
                    None
                }
            }
        }

        /// The presses since the last look; also tells the thread that the page still asks.
        pub fn take(&self) -> Vec<StickPress> {
            self.shared.asked.store(millis(), Ordering::Relaxed);
            std::mem::take(&mut self.shared.queue.lock().unwrap_or_else(PoisonError::into_inner).presses)
        }

        /// Does the thread still run (it ends by itself when nobody asks)?
        pub fn running(&self) -> bool {
            self.shared.alive.load(Ordering::SeqCst)
        }
    }

    impl Drop for Listener {
        /// Ends the thread, which gives the registration back, and waits for it: a new listener must not
        /// register before this one has taken its registration away.
        fn drop(&mut self) {
            // SAFETY: posts a plain message to the thread of the listener; a thread that is gone just fails.
            unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
            if let Some(join) = self.join.take() {
                let _ = join.join();
            }
        }
    }

    /// The thread: window, registration, then the messages until the end.
    fn serve(shared: &Shared, started: &mpsc::Sender<Option<u32>>) {
        let Some(window) = message_window() else {
            let _ = started.send(None);
            return;
        };
        if !register(Some(window)) {
            // SAFETY: the window was made by this thread above.
            unsafe { DestroyWindow(window) };
            let _ = started.send(None);
            return;
        }
        // SAFETY: a timer of the window of this thread; a failing timer only means the thread does not end by
        // itself, the drop of the listener still ends it.
        unsafe { SetTimer(window, TIMER, 1000, None) };
        // SAFETY: a call without arguments.
        let _ = started.send(Some(unsafe { GetCurrentThreadId() }));
        let mut devices: HashMap<u64, Option<Device>> = HashMap::new();
        let mut buffer: Vec<u64> = Vec::new();
        // SAFETY: an empty message the loop fills.
        let mut message: MSG = unsafe { std::mem::zeroed() };
        // SAFETY: takes the messages of this thread (its window's and its own); `message` lives during the calls.
        while unsafe { GetMessageW(&raw mut message, std::ptr::null_mut(), 0, 0) } > 0 {
            if message.message == WM_INPUT
                && let Some(bytes) = packet(message.lParam, &mut buffer)
            {
                take(bytes, shared, &mut devices);
            } else if message.message == WM_TIMER
                && millis().saturating_sub(shared.asked.load(Ordering::Relaxed)) > GRACE_MS
            {
                // SAFETY: ends the loop of this thread.
                unsafe { PostQuitMessage(0) };
            }
            // SAFETY: the message as received; for WM_INPUT the system cleans up behind it.
            unsafe { DefWindowProcW(message.hwnd, message.message, message.wParam, message.lParam) };
        }
        register(None);
        // SAFETY: the timer and the window were made by this thread above.
        unsafe {
            KillTimer(window, TIMER);
            DestroyWindow(window);
        }
    }

    /// Takes one packet of a stick: what changed in its reports goes to the queue.
    fn take(packet: &[u8], shared: &Shared, devices: &mut HashMap<u64, Option<Device>>) {
        let Some((handle, reports)) = hid_reports(packet) else { return };
        let device = devices.entry(handle).or_insert_with(|| Device::of(handle as usize as HANDLE));
        let Some(device) = device else { return };
        let Device { follow, parser } = device;
        let presses =
            follow.feed(handle, &reports, &mut |layout, report| Some((*report.first()?, parser.read(layout, report)?)));
        if presses.is_empty() {
            return;
        }
        let mut queue = shared.queue.lock().unwrap_or_else(PoisonError::into_inner);
        for press in presses {
            queue.push(press);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::Listener;

        #[test]
        fn one_listener_at_a_time_registers_and_gives_it_back() {
            // Passive: only the registration of this test process; nothing is sent, no window can be seen.
            let _alone = crate::stick_input::exclusive();
            let listener = Listener::start().expect("Raw Input for the game devices");
            assert!(listener.running());
            assert!(Listener::start().is_none(), "a second one would take the registration of the first");
            assert!(listener.take().is_empty(), "nothing pressed in a test");
            drop(listener);
            let again = Listener::start().expect("the registration was given back");
            assert!(again.running());
        }
    }
}

/// Under test: the listeners of the tests of this crate one after the other (one per process).
#[cfg(all(test, windows))]
pub(crate) fn exclusive() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(not(windows))]
mod unix {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Instant;

    use super::{GRACE_MS, Queue, StickPress};
    use crate::input_device::{self, Pressed};

    /// The presses of the sticks by their event files, as long as the value lives and is asked.
    pub struct Listener {
        answer: Receiver<Pressed>,
        stop: Arc<AtomicBool>,
        asked: Arc<Mutex<Instant>>,
    }

    impl Listener {
        /// Starts following the sticks; `None` where the thread cannot start.
        pub fn start() -> Option<Listener> {
            let stop = Arc::new(AtomicBool::new(false));
            let asked = Arc::new(Mutex::new(Instant::now()));
            let (sender, answer) = mpsc::channel();
            let (seen, flag) = (Arc::clone(&asked), Arc::clone(&stop));
            let stopped = move || {
                let idle = seen.lock().unwrap_or_else(PoisonError::into_inner).elapsed();
                if flag.load(Ordering::Relaxed) || idle.as_millis() as u64 > GRACE_MS {
                    flag.store(true, Ordering::Relaxed);
                    return true;
                }
                false
            };
            input_device::follow_presses(stopped, move |pressed| sender.send(pressed).is_ok()).ok()?;
            Some(Listener { answer, stop, asked })
        }

        /// The presses since the last look; also tells the thread that the page still asks.
        pub fn take(&self) -> Vec<StickPress> {
            *self.asked.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
            let mut queue = Queue::default();
            while let Ok(pressed) = self.answer.try_recv() {
                if let Some(device) = input_device::ids_from_ident(&pressed.id) {
                    queue.push(StickPress { device, handle: 0, input: pressed.input, travel: 0 });
                }
            }
            queue.presses
        }

        /// Does the thread still run?
        pub fn running(&self) -> bool {
            !self.stop.load(Ordering::Relaxed)
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests;
