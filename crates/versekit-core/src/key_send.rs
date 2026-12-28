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

//! Sends the keys of a game action into the game when the player presses a key of the Stream Deck or of Touch Portal
//! ([`crate::streamdeck_keys`]), never by itself: the key events as the player's own, whether the game is in front,
//! and why keys cannot reach it (rights of the processes, `/dev/uinput` on Linux).
//!
//! Windows sends scan codes (`SendInput`), Linux a virtual keyboard ([`crate::linux_keys`]); elsewhere nothing is
//! sent.

use crate::game_keys::Key;

/// The program of the game.
pub const GAME_EXE: &str = "starcitizen.exe";

/// A key event could not be sent.
#[derive(Debug)]
pub struct SendError(pub String);

/// A key event: the key, and down or up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub up: bool,
}

/// The events of one press: down in the order of `keys` (the modifiers first), up in the reverse order.
pub fn key_events(keys: &[Key], up: bool) -> Vec<KeyEvent> {
    let ordered: Vec<Key> = if up { keys.iter().rev().copied().collect() } else { keys.to_vec() };
    ordered.into_iter().map(|key| KeyEvent { key, up }).collect()
}

/// The window class and the title of the window of the game, for where its process cannot be asked.
pub fn is_game_window(class: &str, title: &str) -> bool {
    class == "CryENGINE" && title.trim().starts_with("Star Citizen")
}

/// Why a key was not sent because the game is not in front, for the log: the window in front as far as it can be
/// read. Empty where this system cannot say.
pub fn front_report() -> String {
    #[cfg(windows)]
    {
        let front = windows_system::front();
        format!(
            "Fenster vorn: Programm \"{}\", Klasse \"{}\", Titel \"{}\", OpenProcess-Fehler {}",
            front.name, front.class, front.title, front.open_error
        )
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

/// Is the foreground window one of the game? Windows: the program of the window (or, where it cannot be read,
/// [`is_game_window`]); Linux: the window under X11 and
/// XWayland ([`crate::screen_grab::foreground_is_game`]); elsewhere never.
pub fn game_in_front() -> bool {
    #[cfg(windows)]
    {
        windows_system::game_in_front()
    }
    #[cfg(target_os = "linux")]
    {
        crate::screen_grab::foreground_is_game()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

/// Sends key events as the player's own (a key of the Stream Deck).
///
/// # Errors
///
/// [`SendError`] where the system took not all events, or cannot send keys.
pub fn send_player_keys(events: &[KeyEvent]) -> Result<(), SendError> {
    #[cfg(windows)]
    {
        windows_system::send(events)
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux_keys::send(events)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = events;
        Err(SendError("no api".into()))
    }
}

/// Why keys cannot go into the game on this system whatever the rights of the processes: on Linux
/// [`crate::linux_keys::BLOCK`] where this process may not write `/dev/uinput`; `None` otherwise.
pub fn key_block() -> Option<&'static str> {
    #[cfg(target_os = "linux")]
    {
        (!crate::linux_keys::writable()).then_some(crate::linux_keys::BLOCK)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Does this program run with administrator rights? `None` where that cannot be told.
pub fn self_elevated() -> Option<bool> {
    #[cfg(windows)]
    {
        windows_system::self_elevated()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Does a process of the game run with administrator rights, whichever window is in front? `None` where that cannot
/// be told (no game process, one that cannot be asked, no Windows).
pub fn game_process_elevated() -> Option<bool> {
    #[cfg(windows)]
    {
        windows_system::game_process_elevated()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
mod windows_system {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
    use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
        KEYEVENTF_SCANCODE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP,
        MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT,
        SendInput,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, XBUTTON1, XBUTTON2,
    };

    use super::{GAME_EXE, KeyEvent, SendError};

    /// The process number of the foreground window; 0 where there is none.
    fn foreground_pid() -> u32 {
        // SAFETY: plain calls without arguments the system owns; a handle of 0 is "no window".
        let window = unsafe { GetForegroundWindow() };
        if window.is_null() {
            return 0;
        }
        let mut pid = 0u32;
        // SAFETY: `pid` lives during the call.
        unsafe { GetWindowThreadProcessId(window, &raw mut pid) };
        pid
    }

    /// The file name of the program behind the process, in lower case; empty where it cannot be read.
    fn process_name(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        // SAFETY: asks for a handle with the least rights; closed below.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return String::new();
        }
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        // SAFETY: the buffer is as large as `size` says and lives during the call.
        let read = unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &raw mut size) } != 0;
        // SAFETY: the handle was opened above.
        unsafe { CloseHandle(handle) };
        if !read {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buffer[..size as usize]).replace('/', "\\");
        path.rsplit('\\').next().unwrap_or_default().to_lowercase()
    }

    pub(super) fn game_in_front() -> bool {
        if process_name(foreground_pid()) == GAME_EXE {
            return true;
        }
        let front = front();
        front.name.is_empty() && super::is_game_window(&front.class, &front.title)
    }

    /// The window in front, as far as it can be read.
    pub(super) struct Front {
        pub name: String,
        pub class: String,
        pub title: String,
        /// Why there is no handle of its process; 0 where there is one.
        pub open_error: u32,
    }

    pub(super) fn front() -> Front {
        let pid = foreground_pid();
        let name = process_name(pid);
        // SAFETY: a call without arguments the system owns; a handle of 0 is "no window".
        let window = unsafe { GetForegroundWindow() };
        let mut class = [0u16; 256];
        let mut title = [0u16; 256];
        // SAFETY: the buffers are as large as stated and live during the calls; a window that is gone reads empty.
        let (class_length, title_length) = unsafe {
            (
                GetClassNameW(window, class.as_mut_ptr(), class.len() as i32),
                GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32),
            )
        };
        let text = |buffer: &[u16], length: i32| {
            String::from_utf16_lossy(&buffer[..usize::try_from(length).unwrap_or(0).min(buffer.len())])
        };
        let mut open_error = 0;
        if name.is_empty() && pid != 0 {
            // SAFETY: asks for a handle with the least rights; closed below. The error is read at once.
            let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
            if handle.is_null() {
                // SAFETY: a call without arguments.
                open_error = unsafe { GetLastError() };
            } else {
                // SAFETY: the handle was opened above.
                unsafe { CloseHandle(handle) };
            }
        }
        Front { name, class: text(&class, class_length), title: text(&title, title_length), open_error }
    }

    /// Does the process behind `handle` run with administrator rights? `None` where that is unclear.
    fn elevated(handle: HANDLE) -> Option<bool> {
        let mut token: HANDLE = std::ptr::null_mut();
        // SAFETY: `token` lives during the call; closed below.
        if unsafe { OpenProcessToken(handle, TOKEN_QUERY, &raw mut token) } == 0 {
            return None;
        }
        let mut value = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut size = 0u32;
        // SAFETY: the buffer is as large as stated and lives during the call.
        let asked = unsafe {
            GetTokenInformation(
                token,
                TokenElevation,
                (&raw mut value).cast(),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &raw mut size,
            )
        } != 0;
        // SAFETY: the token was opened above.
        unsafe { CloseHandle(token) };
        asked.then_some(value.TokenIsElevated != 0)
    }

    /// One key event as a scan code, without a virtual key: the layout of the system has nothing to turn.
    fn keyboard_event(event: KeyEvent) -> INPUT {
        let flags = KEYEVENTF_SCANCODE
            | if event.up { KEYEVENTF_KEYUP } else { 0 }
            | if event.key.extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: 0, wScan: event.key.scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    /// The inputs of key events: scan codes; a mouse button down or up, a wheel step on its down (its up sends
    /// nothing).
    fn inputs(events: &[KeyEvent]) -> Vec<INPUT> {
        events
            .iter()
            .copied()
            .filter_map(|event| if event.key.is_mouse() { mouse_event(event) } else { Some(keyboard_event(event)) })
            .collect()
    }

    /// One event of a mouse button or a wheel step ([`crate::game_keys::MOUSE_KEYS`]); `None` for the up of a wheel
    /// step.
    fn mouse_event(event: KeyEvent) -> Option<INPUT> {
        const WHEEL_STEP: i32 = 120;
        let (flags, data): (u32, i32) = match (event.key.scan, event.up) {
            (0xFF01, false) => (MOUSEEVENTF_LEFTDOWN, 0),
            (0xFF01, true) => (MOUSEEVENTF_LEFTUP, 0),
            (0xFF02, false) => (MOUSEEVENTF_RIGHTDOWN, 0),
            (0xFF02, true) => (MOUSEEVENTF_RIGHTUP, 0),
            (0xFF03, false) => (MOUSEEVENTF_MIDDLEDOWN, 0),
            (0xFF03, true) => (MOUSEEVENTF_MIDDLEUP, 0),
            (0xFF04, false) => (MOUSEEVENTF_XDOWN, i32::from(XBUTTON1)),
            (0xFF04, true) => (MOUSEEVENTF_XUP, i32::from(XBUTTON1)),
            (0xFF05, false) => (MOUSEEVENTF_XDOWN, i32::from(XBUTTON2)),
            (0xFF05, true) => (MOUSEEVENTF_XUP, i32::from(XBUTTON2)),
            (0xFF10, false) => (MOUSEEVENTF_WHEEL, WHEEL_STEP),
            (0xFF11, false) => (MOUSEEVENTF_WHEEL, -WHEEL_STEP),
            _ => return None,
        };
        Some(INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        })
    }

    pub(super) fn send(events: &[KeyEvent]) -> Result<(), SendError> {
        let inputs = inputs(events);
        // SAFETY: the array lives during the call and the size is that of one element.
        let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
        if sent as usize == inputs.len() {
            return Ok(());
        }
        // SAFETY: reads the last error of this thread.
        let error = unsafe { GetLastError() };
        Err(SendError(format!("SendInput {sent}/{}, error {error}", inputs.len())))
    }

    /// Does this program run with administrator rights?
    pub(super) fn self_elevated() -> Option<bool> {
        // SAFETY: the pseudo handle of this process needs no closing.
        elevated(unsafe { GetCurrentProcess() })
    }

    /// Does a process of the game's program run with administrator rights, in the foreground or not? `None` where
    /// the process list cannot be read or no process of the game can be asked; `Some(false)` where every one that
    /// can be asked runs without.
    pub(super) fn game_process_elevated() -> Option<bool> {
        crate::game_start::note_process_list();
        use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
        };
        // SAFETY: a snapshot handle that is closed below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        // SAFETY: an all-zero entry is a valid empty one; its size is set as the call wants.
        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found: Option<bool> = None;
        // SAFETY: `entry` carries its size; the snapshot is valid until closed.
        let mut more = unsafe { Process32FirstW(snapshot, &raw mut entry) } != 0;
        while more {
            let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..end]).eq_ignore_ascii_case(GAME_EXE) {
                // SAFETY: asks for a handle with the least rights; closed below.
                let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID) };
                if !handle.is_null() {
                    let this = elevated(handle);
                    // SAFETY: the handle was opened above.
                    unsafe { CloseHandle(handle) };
                    found = match (found, this) {
                        (Some(true), _) | (_, Some(true)) => Some(true),
                        (_, Some(false)) | (Some(false), None) => Some(false),
                        (None, None) => None,
                    };
                }
            }
            // SAFETY: as above.
            more = unsafe { Process32NextW(snapshot, &raw mut entry) } != 0;
        }
        // SAFETY: the handle from above, closed once.
        unsafe { CloseHandle(snapshot) };
        found
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_UNICODE;

        #[test]
        fn a_key_of_the_stream_deck_goes_out_as_a_scan_code_without_a_virtual_key_or_a_sign() {
            // Without a virtual key the layout of the system has nothing to turn: Ü on German, [ on US is the
            // same key the game reads as lbracket.
            let lbracket = crate::game_keys::key_of("lbracket").expect("key");
            let ralt = crate::game_keys::key_of("ralt").expect("key");
            for input in inputs(&super::super::key_events(&[ralt, lbracket], false)) {
                // SAFETY: the inputs are keyboard inputs, built above.
                let ki = unsafe { input.Anonymous.ki };
                assert_eq!(input.r#type, INPUT_KEYBOARD);
                assert_eq!(ki.wVk, 0, "no virtual key");
                assert_ne!(ki.dwFlags & KEYEVENTF_SCANCODE, 0, "the scan code counts");
                assert_eq!(ki.dwFlags & KEYEVENTF_UNICODE, 0, "no sign");
                assert_eq!(ki.dwExtraInfo, 0, "no mark: the player's own key");
            }
            let ups = inputs(&super::super::key_events(&[lbracket], true));
            // SAFETY: as above.
            let ki = unsafe { ups[0].Anonymous.ki };
            assert_eq!((ki.wScan, ki.dwFlags & KEYEVENTF_KEYUP != 0), (0x1A, true));
        }

        #[test]
        fn the_right_control_key_of_an_emote_goes_out_as_the_extended_scan_code() {
            // Strg rechts + E (the emotes of the player): the right Ctrl is the scan code of the left one with the
            // extended flag; without the flag the game would see the left Ctrl.
            let keys = crate::game_keys::parse("rctrl+e").expect("keys");
            let down = inputs(&super::super::key_events(&keys, false));
            let up = inputs(&super::super::key_events(&keys, true));
            let read = |input: &INPUT| {
                // SAFETY: keyboard inputs, built above.
                let ki = unsafe { input.Anonymous.ki };
                (ki.wScan, ki.dwFlags & KEYEVENTF_EXTENDEDKEY != 0, ki.dwFlags & KEYEVENTF_KEYUP != 0)
            };
            let down: Vec<_> = down.iter().map(read).collect();
            let up: Vec<_> = up.iter().map(read).collect();
            assert_eq!(down, [(0x1D, true, false), (0x12, false, false)], "Ctrl right first, then E");
            assert_eq!(up, [(0x12, false, true), (0x1D, true, true)], "E first, then Ctrl right");
        }

        #[test]
        fn a_mouse_button_and_a_wheel_step_of_the_stream_deck_go_out_as_mouse_input() {
            let keys = crate::game_keys::parse_with_mouse("lalt+mwheel_up").expect("keys");
            let down = inputs(&super::super::key_events(&keys, false));
            assert_eq!(down.len(), 2, "Alt and one wheel step");
            assert_eq!(down[0].r#type, INPUT_KEYBOARD);
            assert_eq!(down[1].r#type, INPUT_MOUSE);
            // SAFETY: a mouse input, built above.
            let mi = unsafe { down[1].Anonymous.mi };
            assert_eq!((mi.dwFlags, mi.mouseData as i32), (MOUSEEVENTF_WHEEL, 120));
            let up = inputs(&super::super::key_events(&keys, true));
            assert_eq!(up.len(), 1, "the wheel step has no up, Alt comes up");
            let back = crate::game_keys::parse_with_mouse("mwheel_down").expect("keys");
            // SAFETY: as above.
            let mi = unsafe { inputs(&super::super::key_events(&back, false))[0].Anonymous.mi };
            assert_eq!(mi.mouseData as i32, -120);
            let side = crate::game_keys::parse_with_mouse("mo1_mouse4").expect("keys");
            let both: Vec<MOUSEINPUT> = [false, true]
                .iter()
                // SAFETY: as above.
                .map(|up| unsafe { inputs(&super::super::key_events(&side, *up))[0].Anonymous.mi })
                .collect();
            assert_eq!((both[0].dwFlags, both[0].mouseData), (MOUSEEVENTF_XDOWN, u32::from(XBUTTON1)));
            assert_eq!((both[1].dwFlags, both[1].mouseData), (MOUSEEVENTF_XUP, u32::from(XBUTTON1)));
            assert!(both.iter().all(|mi| mi.dwExtraInfo == 0), "the player's own");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_of_the_game_is_known_by_class_and_title() {
        assert!(is_game_window("CryENGINE", "Star Citizen "));
        assert!(!is_game_window("CryENGINE", "Kingdom Come"));
        assert!(!is_game_window("Chrome_WidgetWin_1", "Star Citizen - Wiki"));
        assert!(!is_game_window("", ""));
    }

    #[test]
    fn a_press_goes_down_with_the_modifiers_first_and_up_the_other_way_round() {
        let keys = crate::game_keys::parse("lalt+lshift+b").expect("keys");
        let down: Vec<Key> = key_events(&keys, false).iter().map(|e| e.key).collect();
        let up: Vec<Key> = key_events(&keys, true).iter().map(|e| e.key).collect();
        assert_eq!(down, keys);
        assert_eq!(up, keys.iter().rev().copied().collect::<Vec<Key>>());
        assert!(key_events(&keys, true).iter().all(|e| e.up) && key_events(&keys, false).iter().all(|e| !e.up));
    }

    #[test]
    fn asking_about_the_game_and_the_rights_does_not_fail() {
        let _ = (game_in_front(), key_block(), self_elevated(), game_process_elevated());
    }
}
