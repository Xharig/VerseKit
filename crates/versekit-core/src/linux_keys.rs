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

//! Keys into the game on Linux: a keyboard and mouse of its own through the kernel (`/dev/uinput`), whose events go
//! to the window in front like those of a real keyboard, under X11 and Wayland alike, also into Wine and Proton.
//!
//! The keys are those of [`crate::anti_afk_key`]: scan codes of set 1 with the extended flag, mouse buttons and wheel
//! steps as codes no keyboard sends. [`events`] turns them into the events of the kernel; it is the same on every
//! system, so it is checked everywhere. The device itself exists on Linux only ([`send`], [`writable`]).
//!
//! ⚠ Writing `/dev/uinput` needs a right most systems give only to root: a udev rule that gives the device to the
//! group `input`, and the player in that group ([`BLOCK`], the hint of the Stream Deck says how).

use crate::anti_afk::KeyEvent;
use crate::anti_afk_key::Key;

/// The type of an event of a key or button (`EV_KEY`), of a relative axis (`EV_REL`) and of the end of one report
/// (`EV_SYN`).
pub const EV_SYN: u16 = 0x00;
pub const EV_KEY: u16 = 0x01;
pub const EV_REL: u16 = 0x02;
/// The end of one report (`SYN_REPORT`) and the wheel (`REL_WHEEL`).
pub const SYN_REPORT: u16 = 0x00;
pub const REL_WHEEL: u16 = 0x08;

/// The reason game keys are held back where the device cannot be written: the code the Stream Deck shows.
pub const BLOCK: &str = "linux_rechte";

/// One event of the kernel: type, code and value.
pub type Event = (u16, u16, i32);

/// The key code of Linux (`KEY_*`, `BTN_*`) for a key or a mouse button; `None` for a wheel step and a code the table
/// does not know.
pub fn key_code(key: Key) -> Option<u16> {
    if key.is_mouse() {
        return match key.scan {
            0xFF01 => Some(0x110),
            0xFF02 => Some(0x111),
            0xFF03 => Some(0x112),
            0xFF04 => Some(0x113),
            0xFF05 => Some(0x114),
            _ => None,
        };
    }
    if !key.extended {
        // Set 1 and the key codes of Linux agree up to F12.
        return (0x01..=0x58).contains(&key.scan).then_some(key.scan);
    }
    match key.scan {
        0x1C => Some(96),
        0x1D => Some(97),
        0x35 => Some(98),
        0x37 => Some(99),
        0x38 => Some(100),
        0x47 => Some(102),
        0x48 => Some(103),
        0x49 => Some(104),
        0x4B => Some(105),
        0x4D => Some(106),
        0x4F => Some(107),
        0x50 => Some(108),
        0x51 => Some(109),
        0x52 => Some(110),
        0x53 => Some(111),
        0x5B => Some(125),
        0x5C => Some(126),
        0x5D => Some(127),
        _ => None,
    }
}

/// The step of the wheel (`+1` up, `-1` down) of a wheel key; `None` for any other key.
pub fn wheel_step(key: Key) -> Option<i32> {
    match (key.is_mouse(), key.scan) {
        (true, 0xFF10) => Some(1),
        (true, 0xFF11) => Some(-1),
        _ => None,
    }
}

/// The events of the kernel for `events`, each followed by the end of its report, so that a modifier is down before
/// the key it modifies: a key or button down (1) or up (0), a wheel step on its down (its up sends nothing). `None`
/// when one of them has no code: nothing is sent then.
pub fn events(events: &[KeyEvent]) -> Option<Vec<Event>> {
    let mut out = Vec::with_capacity(events.len() * 2);
    for event in events {
        let one = match (key_code(event.key), wheel_step(event.key)) {
            (Some(code), _) => (EV_KEY, code, i32::from(!event.up)),
            (None, Some(_)) if event.up => continue,
            (None, Some(step)) => (EV_REL, REL_WHEEL, step),
            (None, None) => return None,
        };
        out.push(one);
        out.push((EV_SYN, SYN_REPORT, 0));
    }
    Some(out)
}

/// Every key code the device announces: those of every key and button VerseKit can press.
pub fn announced_codes() -> Vec<u16> {
    let mut codes: Vec<u16> = crate::anti_afk_key::known_keys().filter_map(key_code).collect();
    codes.sort_unstable();
    codes.dedup();
    codes
}

#[cfg(target_os = "linux")]
pub use device::{send, writable};

#[cfg(target_os = "linux")]
mod device {
    use std::fs::{File, OpenOptions};
    use std::io::Write as _;
    use std::os::fd::AsRawFd as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    use std::sync::{Mutex, PoisonError};
    use std::time::Duration;

    use super::{EV_KEY, EV_REL, EV_SYN, REL_WHEEL, announced_codes, events};
    use crate::anti_afk::{KeyEvent, SendError};

    /// The device file of the kernel.
    const PATH: &str = "/dev/uinput";
    /// The requests of `ioctl` (`linux/uinput.h`): `_IOW('U', 100..102, int)`, `_IO('U', 1)` and
    /// `_IOW('U', 3, struct uinput_setup)`.
    const UI_SET_EVBIT: libc::Ioctl = 0x4004_5564;
    const UI_SET_KEYBIT: libc::Ioctl = 0x4004_5565;
    const UI_SET_RELBIT: libc::Ioctl = 0x4004_5566;
    const UI_DEV_CREATE: libc::Ioctl = 0x5501;
    const UI_DEV_SETUP: libc::Ioctl = 0x405C_5503;
    /// `BUS_VIRTUAL` of `linux/input.h`.
    const BUS_VIRTUAL: u16 = 0x06;
    /// How long a new device needs before the system takes its events.
    const SETTLE: Duration = Duration::from_millis(300);

    /// The device of this process, made at the first key and kept: closing the file removes it.
    static DEVICE: Mutex<Option<File>> = Mutex::new(None);

    /// Can this process write the device file?
    pub fn writable() -> bool {
        let path = c"/dev/uinput";
        // SAFETY: a zero-terminated path that lives during the call.
        unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
    }

    fn request(file: &File, what: libc::Ioctl, value: libc::c_int) -> std::io::Result<()> {
        // SAFETY: the requests that take an `int` by value, on a file that is open.
        if unsafe { libc::ioctl(file.as_raw_fd(), what, value) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    /// Makes the device: a keyboard with every key VerseKit presses, the mouse buttons and the wheel.
    fn create() -> std::io::Result<File> {
        let file = OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(PATH)?;
        for kind in [EV_SYN, EV_KEY, EV_REL] {
            request(&file, UI_SET_EVBIT, libc::c_int::from(kind))?;
        }
        for code in announced_codes() {
            request(&file, UI_SET_KEYBIT, libc::c_int::from(code))?;
        }
        request(&file, UI_SET_RELBIT, libc::c_int::from(REL_WHEEL))?;
        // SAFETY: an all-zero setup is a valid one; the fields are set below.
        let mut setup: libc::uinput_setup = unsafe { std::mem::zeroed() };
        setup.id = libc::input_id { bustype: BUS_VIRTUAL, vendor: 0x5653, product: 0x4b54, version: 1 };
        for (slot, byte) in setup.name.iter_mut().zip(b"VerseKit".iter()) {
            *slot = *byte as libc::c_char;
        }
        // SAFETY: the setup lives during the call and is the structure the request names.
        if unsafe { libc::ioctl(file.as_raw_fd(), UI_DEV_SETUP, &raw const setup) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: a request without an argument on a file that is open.
        if unsafe { libc::ioctl(file.as_raw_fd(), UI_DEV_CREATE) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        std::thread::sleep(SETTLE);
        Ok(file)
    }

    /// The bytes of one event of the kernel, the time left at zero (the kernel sets it).
    fn bytes((kind, code, value): super::Event) -> Vec<u8> {
        // SAFETY: an all-zero event is a valid one; type, code and value are set below.
        let mut event: libc::input_event = unsafe { std::mem::zeroed() };
        event.type_ = kind;
        event.code = code;
        event.value = value;
        // SAFETY: reads the plain bytes of a `repr(C)` structure that lives during the copy.
        let raw = unsafe {
            std::slice::from_raw_parts((&raw const event).cast::<u8>(), std::mem::size_of::<libc::input_event>())
        };
        raw.to_vec()
    }

    /// Sends the key events through the device, made first where there is none yet. A device that fails is dropped
    /// and made again at the next press.
    ///
    /// # Errors
    ///
    /// [`SendError`] where a key has no code, the device cannot be made (no right to `/dev/uinput`) or not written.
    pub fn send(keys: &[KeyEvent]) -> Result<(), SendError> {
        let list = events(keys).ok_or_else(|| SendError("uinput: a key without a code".into()))?;
        let mut held = DEVICE.lock().unwrap_or_else(PoisonError::into_inner);
        if held.is_none() {
            *held = Some(create().map_err(|e| SendError(format!("uinput {PATH}: {e}")))?);
        }
        let Some(file) = held.as_mut() else { return Err(SendError("uinput: no device".into())) };
        let data: Vec<u8> = list.into_iter().flat_map(bytes).collect();
        if let Err(error) = file.write_all(&data) {
            *held = None;
            return Err(SendError(format!("uinput write: {error}")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anti_afk::key_events;
    use crate::anti_afk_key::{parse, parse_with_mouse};

    /// Left Alt + X, the default of „wipe visor“: Alt down first, X down, then up the other way round, each event
    /// ending its report.
    #[test]
    fn a_chord_becomes_the_key_codes_of_linux_in_order() {
        let keys = parse("lalt+x").unwrap();
        let down = events(&key_events(&keys, false)).unwrap();
        assert_eq!(down, [(EV_KEY, 56, 1), (EV_SYN, SYN_REPORT, 0), (EV_KEY, 45, 1), (EV_SYN, SYN_REPORT, 0)]);
        let up = events(&key_events(&keys, true)).unwrap();
        assert_eq!(up, [(EV_KEY, 45, 0), (EV_SYN, SYN_REPORT, 0), (EV_KEY, 56, 0), (EV_SYN, SYN_REPORT, 0)]);
    }

    /// The extended keys are not those of the number block: Right Ctrl, Right Alt, the arrows and the block above.
    #[test]
    fn extended_keys_are_their_own_keys_and_not_the_number_block() {
        let code = |name: &str| key_code(parse(name).unwrap()[0]);
        let expected = [
            ("rctrl", 97),
            ("ralt", 100),
            ("np_enter", 96),
            ("np_divide", 98),
            ("up", 103),
            ("down", 108),
            ("left", 105),
            ("right", 106),
            ("home", 102),
            ("end", 107),
            ("pgup", 104),
            ("pgdn", 109),
            ("insert", 110),
            ("delete", 111),
        ];
        for (name, linux) in expected {
            assert_eq!(code(name), Some(linux), "{name}");
        }
        assert_eq!(code("np_8"), Some(72), "the 8 of the number block");
        assert_eq!(code("f12"), Some(88));
        assert_eq!(code("escape"), Some(1));
    }

    /// Mouse buttons are the buttons of Linux; a wheel step is one step of the wheel on its down, nothing on its up.
    #[test]
    fn mouse_buttons_and_wheel_steps() {
        let keys = parse_with_mouse("lshift+mouse4").unwrap();
        assert_eq!(
            events(&key_events(&keys, false)).unwrap(),
            [(EV_KEY, 42, 1), (EV_SYN, SYN_REPORT, 0), (EV_KEY, 0x113, 1), (EV_SYN, SYN_REPORT, 0)]
        );
        let wheel = parse_with_mouse("mwheel_down").unwrap();
        assert_eq!(events(&key_events(&wheel, false)).unwrap(), [(EV_REL, REL_WHEEL, -1), (EV_SYN, SYN_REPORT, 0)]);
        assert_eq!(events(&key_events(&wheel, true)).unwrap(), []);
        let up = parse_with_mouse("mwheel_up").unwrap();
        assert_eq!(events(&key_events(&up, false)).unwrap(), [(EV_REL, REL_WHEEL, 1), (EV_SYN, SYN_REPORT, 0)]);
    }

    /// Every key and button VerseKit knows has a code of its own, and the device announces each; a code the table
    /// does not know sends nothing at all.
    #[test]
    fn every_known_key_has_a_code_of_its_own() {
        let keys: Vec<Key> = crate::anti_afk_key::known_keys().filter(|key| wheel_step(*key).is_none()).collect();
        let codes: Vec<u16> = keys.iter().map(|key| key_code(*key).unwrap_or_else(|| panic!("{key:?}"))).collect();
        let mut unique = codes.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), codes.len(), "two keys share a code");
        assert_eq!(announced_codes(), unique);
        let unknown = Key { scan: 0x60, extended: true };
        assert_eq!(events(&key_events(&[parse("lalt").unwrap()[0], unknown], false)), None);
    }
}
