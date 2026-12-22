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

//! The keys of the keyboard by Raw Input, in a thread of its own (Windows): for the hotkeys of the overlay
//! ([`on_keys`]), also while the game is in front. Only read, nothing is held back: the game gets the same keys.
//!
//! ⚠ **One Raw Input listener per process.** Windows keeps one registration per process and usage: a second
//! window that registers the keyboard takes it from the first, and a removal takes it from both. So the process
//! has one listener: a message-only window with `RIDEV_INPUTSINK` and the keyboard (usage page 0x01, usage 0x06).
//! The window loop of winit registers the keyboard for itself; the listener takes it from it.

/// The bytes in front of the device part of a Raw Input packet (`RAWINPUTHEADER`: type, size, device,
/// `wParam`).
pub const HEADER: usize = 8 + 2 * std::mem::size_of::<usize>();
/// `RIM_TYPEKEYBOARD`.
pub const TYPE_KEYBOARD: u32 = 1;
/// The usage of the keyboard on usage page 0x01.
pub const KEYBOARD_USAGE: u16 = 0x06;

/// The plain number at `at` of a packet, in the byte order of the system that wrote it.
fn read_u32(packet: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(packet.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

fn read_u16(packet: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_ne_bytes(packet.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

/// The type and the device of a Raw Input packet.
pub fn packet_head(packet: &[u8]) -> Option<(u32, u64)> {
    let pointer = std::mem::size_of::<usize>();
    let device = usize::from_ne_bytes(packet.get(8..8 + pointer)?.try_into().ok()?) as u64;
    Some((read_u32(packet, 0)?, device))
}

/// One key event as Raw Input reports it (`RAWKEYBOARD`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyReport {
    /// The device; 0 for an event a program injected.
    pub device: u64,
    pub scan: u16,
    /// `RI_KEY_BREAK` (let go), `RI_KEY_E0`, `RI_KEY_E1`.
    pub flags: u16,
    pub vkey: u16,
    /// What the sender gave along (`dwExtraInfo`).
    pub extra: u32,
}

/// The key event of a keyboard packet; `None` for another type or a cut packet.
pub fn key_report(packet: &[u8]) -> Option<KeyReport> {
    let (kind, device) = packet_head(packet)?;
    if kind != TYPE_KEYBOARD {
        return None;
    }
    Some(KeyReport {
        device,
        scan: read_u16(packet, HEADER)?,
        flags: read_u16(packet, HEADER + 2)?,
        vkey: read_u16(packet, HEADER + 6)?,
        extra: read_u32(packet, HEADER + 12)?,
    })
}

#[cfg(windows)]
pub use system::on_keys;
/// The message-only window and the packet reader, shared with the listener of the sticks
/// ([`crate::stick_input`]).
#[cfg(windows)]
pub(crate) use system::{message_window, packet};

#[cfg(windows)]
mod system {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Sender};
    use std::sync::{Arc, Mutex, PoisonError};

    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::{
        GetRawInputData, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT, RIDEV_INPUTSINK, RIDEV_REMOVE,
        RegisterRawInputDevices,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GetMessageW, HWND_MESSAGE, MSG, RegisterClassW, WM_INPUT,
        WNDCLASSW,
    };

    use super::{KEYBOARD_USAGE, KeyReport, key_report};

    /// What the functions of Raw Input give when they fail.
    const FAIL: u32 = u32::MAX;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// A message-only window of this thread: nobody sees it, it only takes the Raw Input packets.
    pub(crate) fn message_window() -> Option<HWND> {
        let class = wide("VerseKitRawInput");
        // SAFETY: the class name lives for the calls; a class that exists already makes the registration fail
        // harmlessly, the window is made all the same.
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&raw const wc);
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            (!hwnd.is_null()).then_some(hwnd)
        }
    }

    /// Registers the keyboard for `window` (also while another program is in front), or takes its registration of
    /// this process away (`window` = `None`).
    fn register(window: Option<HWND>) -> bool {
        let device = RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: KEYBOARD_USAGE,
            dwFlags: if window.is_some() { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
            hwndTarget: window.unwrap_or(std::ptr::null_mut()),
        };
        // SAFETY: the one entry lives during the call and its size is that of one element.
        unsafe { RegisterRawInputDevices(&raw const device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) != 0 }
    }

    /// The packet behind a `WM_INPUT`, read into `buffer`.
    pub(crate) fn packet(lparam: LPARAM, buffer: &mut Vec<u64>) -> Option<&[u8]> {
        let header = std::mem::size_of::<RAWINPUTHEADER>() as u32;
        let handle = lparam as HRAWINPUT;
        let mut size: u32 = 0;
        // SAFETY: a null buffer only asks for the size in bytes.
        if unsafe { GetRawInputData(handle, RID_INPUT, std::ptr::null_mut(), &raw mut size, header) } == FAIL {
            return None;
        }
        buffer.clear();
        buffer.resize((size as usize).div_ceil(8).max(1), 0);
        let mut room = size;
        // SAFETY: the buffer holds at least `size` bytes and lives during the call.
        let read = unsafe { GetRawInputData(handle, RID_INPUT, buffer.as_mut_ptr().cast(), &raw mut room, header) };
        if read == FAIL || read > size {
            return None;
        }
        // SAFETY: the buffer holds `buffer.len() * 8` bytes, `read` of them were written above.
        Some(unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), read as usize) })
    }

    /// A function that gets every key event.
    type KeyCallback = Box<dyn Fn(&KeyReport) + Send + Sync>;

    /// What the thread and the callers share.
    struct Shared {
        keys: Mutex<Vec<KeyCallback>>,
        /// Does the thread run?
        alive: AtomicBool,
    }

    static SHARED: Mutex<Option<Arc<Shared>>> = Mutex::new(None);

    /// How long the start of the thread (window and keyboard) is waited for.
    const START_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

    /// The listener of this process, started where it does not run yet; `None` where the window cannot be made
    /// or Windows refuses the keyboard.
    fn listener() -> Option<Arc<Shared>> {
        let mut slot = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(shared) = slot.as_ref().filter(|shared| shared.alive.load(Ordering::SeqCst)) {
            return Some(Arc::clone(shared));
        }
        let shared = Arc::new(Shared { keys: Mutex::new(Vec::new()), alive: AtomicBool::new(true) });
        let (started, answer) = mpsc::channel();
        let inside = Arc::clone(&shared);
        let spawned = std::thread::Builder::new().name("versekit-rawinput".into()).spawn(move || {
            serve(&inside, &started);
            inside.alive.store(false, Ordering::SeqCst);
        });
        let Ok(handle) = spawned else { return None };
        // Windows may hold the making of the window for good (a stuck system call): the wait for the answer has a
        // limit, and without an answer there is no listener (the thread is let go and ends with the process).
        if answer.recv_timeout(START_WAIT).unwrap_or(false) {
            drop(handle);
            *slot = Some(Arc::clone(&shared));
            Some(shared)
        } else {
            crate::bounded_join::join_within(handle, crate::bounded_join::READER_WAIT);
            None
        }
    }

    /// The thread: window, keyboard, then the messages for the life of the process.
    fn serve(shared: &Shared, started: &Sender<bool>) {
        let Some(window) = message_window() else {
            let _ = started.send(false);
            return;
        };
        if !register(Some(window)) {
            // SAFETY: the window was made by this thread above.
            unsafe { DestroyWindow(window) };
            let _ = started.send(false);
            return;
        }
        let _ = started.send(true);
        let mut buffer: Vec<u64> = Vec::new();
        // SAFETY: an empty message the loop fills.
        let mut message: MSG = unsafe { std::mem::zeroed() };
        // SAFETY: takes the messages of this thread; `message` lives during the calls.
        while unsafe { GetMessageW(&raw mut message, std::ptr::null_mut(), 0, 0) } > 0 {
            if message.message == WM_INPUT
                && let Some(bytes) = packet(message.lParam, &mut buffer)
                && let Some(report) = key_report(bytes)
            {
                for callback in shared.keys.lock().unwrap_or_else(PoisonError::into_inner).iter() {
                    callback(&report);
                }
            }
            if !message.hwnd.is_null() {
                // SAFETY: the message as received; for WM_INPUT the system cleans up behind it.
                unsafe { DefWindowProcW(message.hwnd, message.message, message.wParam, message.lParam) };
            }
        }
        register(None);
        // SAFETY: the window was made by this thread above.
        unsafe { DestroyWindow(window) };
    }

    /// Calls `callback` with every key event of this process's listener (on its thread; it must be quick), from
    /// now on for the life of the process. `false` where the listener cannot run.
    pub fn on_keys(callback: impl Fn(&KeyReport) + Send + Sync + 'static) -> bool {
        let Some(shared) = listener() else { return false };
        shared.keys.lock().unwrap_or_else(PoisonError::into_inner).push(Box::new(callback));
        true
    }

    #[cfg(test)]
    mod tests {
        use windows_sys::Win32::UI::Input::{RAWINPUT, RAWINPUTHEADER, RAWKEYBOARD};

        #[test]
        fn the_packet_is_read_with_the_layout_the_system_uses() {
            assert_eq!(std::mem::offset_of!(RAWINPUT, data), super::super::HEADER);
            assert_eq!(std::mem::size_of::<RAWINPUTHEADER>(), super::super::HEADER);
            assert_eq!(
                [
                    std::mem::offset_of!(RAWKEYBOARD, MakeCode),
                    std::mem::offset_of!(RAWKEYBOARD, Flags),
                    std::mem::offset_of!(RAWKEYBOARD, VKey),
                    std::mem::offset_of!(RAWKEYBOARD, ExtraInformation),
                ],
                [0, 2, 6, 12]
            );
        }

        #[test]
        fn the_listener_takes_the_keyboard_and_more_callbacks_share_it() {
            // Passive: only the registration of this test process; nothing is sent, no window can be seen.
            assert!(super::on_keys(|_| {}), "Raw Input for the keyboard");
            assert!(super::on_keys(|_| {}), "a second callback on the same listener");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(kind: u32, device: usize) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&kind.to_ne_bytes());
        out.extend_from_slice(&0u32.to_ne_bytes());
        out.extend_from_slice(&device.to_ne_bytes());
        out.extend_from_slice(&0usize.to_ne_bytes());
        out
    }

    /// A keyboard packet (`RAWKEYBOARD`: make code, flags, reserved, virtual key, message, extra).
    fn key_packet(device: usize, scan: u16, flags: u16, vkey: u16, extra: u32) -> Vec<u8> {
        let mut out = head(TYPE_KEYBOARD, device);
        for half in [scan, flags, 0, vkey] {
            out.extend_from_slice(&half.to_ne_bytes());
        }
        out.extend_from_slice(&0x0100u32.to_ne_bytes());
        out.extend_from_slice(&extra.to_ne_bytes());
        out
    }

    #[test]
    fn a_keyboard_packet_is_read_as_the_system_lays_it_out() {
        let key = key_packet(5, 0x2D, 1, 0x58, 7);
        assert_eq!(key_report(&key), Some(KeyReport { device: 5, scan: 0x2D, flags: 1, vkey: 0x58, extra: 7 }));
        assert!(key_report(&key[..key.len() - 1]).is_none(), "a cut packet");
        assert!(key_report(&head(0, 5)).is_none(), "a mouse packet is no key");
        assert_eq!(packet_head(&key), Some((TYPE_KEYBOARD, 5)));
        assert!(packet_head(&key[..4]).is_none());
    }
}
