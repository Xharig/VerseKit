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

//! Ending a process of VerseKit whose window does not answer, only when the player asked for it: first every window
//! of the process is asked to close (`WM_CLOSE`, as its own close button), and only when the process is still there
//! after [`CLOSE_WAIT`] it is ended hard. The process of the caller is never ended.
//!
//! ⚠ A window that hangs does not take the request to close either: such a process is nearly always ended hard. The
//! request comes first all the same, for a window that was only slow.

use std::time::Duration;

/// How long a process may take to close by itself before it is ended hard.
pub const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// How long the system may take to end a process ended hard.
pub const KILL_WAIT: Duration = Duration::from_secs(5);

/// How a process ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// It closed by itself after the request (or was gone already).
    Closed,
    /// It was ended hard after [`CLOSE_WAIT`].
    Killed,
    /// It could not be ended: no rights, the process of the caller, or still there after [`KILL_WAIT`].
    Failed,
}

impl Ending {
    /// Whether the process is gone.
    pub fn gone(self) -> bool {
        self != Ending::Failed
    }

    /// The word of the error log: `sauber beendet`, `hart beendet`, `nicht beendet`.
    pub fn word(self) -> &'static str {
        match self {
            Ending::Closed => "sauber beendet",
            Ending::Killed => "hart beendet",
            Ending::Failed => "nicht beendet",
        }
    }
}

/// The order of the ending: `close` asks the windows to close, `gone(wait)` waits up to `wait` for the end of the
/// process, `kill` ends it hard.
pub fn end_with(close: impl FnOnce(), mut gone: impl FnMut(Duration) -> bool, kill: impl FnOnce() -> bool) -> Ending {
    close();
    if gone(CLOSE_WAIT) {
        return Ending::Closed;
    }
    if kill() && gone(KILL_WAIT) { Ending::Killed } else { Ending::Failed }
}

/// Ends the process of the window `hwnd` ([`end_with`]); elsewhere than Windows nothing is ended.
pub fn end_process_of_window(hwnd: isize) -> Ending {
    imp::end_process_of_window(hwnd)
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, OpenProcess, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess,
        WaitForSingleObject,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};

    use super::{Ending, end_with};

    unsafe extern "system" fn close_each(window: HWND, process: LPARAM) -> windows_sys::core::BOOL {
        let mut owner = 0u32;
        // SAFETY: reads the process of a window the enumeration hands over.
        unsafe { GetWindowThreadProcessId(window, &raw mut owner) };
        if owner as LPARAM == process {
            // SAFETY: posts the close request; a window that is gone just fails.
            unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
        }
        1
    }

    pub(super) fn end_process_of_window(hwnd: isize) -> Ending {
        let mut process = 0u32;
        // SAFETY: reads the process of a window; a window that is gone gives 0.
        unsafe { GetWindowThreadProcessId(hwnd as HWND, &raw mut process) };
        if process == 0 {
            return Ending::Closed;
        }
        // SAFETY: no arguments.
        if process == unsafe { GetCurrentProcessId() } {
            return Ending::Failed;
        }
        // SAFETY: opens the process for waiting and ending; closed below.
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, process) };
        if handle.is_null() {
            return Ending::Failed;
        }
        let ending = end_with(
            // SAFETY: the callback only posts close requests to the windows of `process`.
            || unsafe {
                EnumWindows(Some(close_each), process as LPARAM);
            },
            |wait| {
                let millis = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
                // SAFETY: the handle opened above with the right to wait.
                unsafe { WaitForSingleObject(handle, millis) == WAIT_OBJECT_0 }
            },
            // SAFETY: the handle opened above with the right to end.
            || unsafe { TerminateProcess(handle, 1) != 0 },
        );
        // SAFETY: the handle opened above.
        unsafe { CloseHandle(handle) };
        ending
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Ending;

    /// Elsewhere a window that does not answer is never found ([`crate::window_signal::answers`]).
    pub(super) fn end_process_of_window(_hwnd: isize) -> Ending {
        Ending::Failed
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// The steps of [`end_with`] with a process that ends after the request (`closes`), only when ended hard
    /// (`dies`), or not at all.
    fn ended(closes: bool, dies: bool, killed: bool) -> (Ending, Vec<String>) {
        let steps = RefCell::new(Vec::new());
        let ended_hard = RefCell::new(false);
        let ending = end_with(
            || steps.borrow_mut().push("schliessen".to_string()),
            |wait| {
                steps.borrow_mut().push(format!("warten {}", wait.as_secs()));
                closes || (*ended_hard.borrow() && dies)
            },
            || {
                steps.borrow_mut().push("hart".to_string());
                *ended_hard.borrow_mut() = killed;
                killed
            },
        );
        (ending, steps.into_inner())
    }

    #[test]
    fn first_the_request_to_close_then_after_ten_seconds_the_hard_end() {
        assert_eq!(ended(true, false, true), (Ending::Closed, vec!["schliessen".into(), "warten 10".into()]));
        let hard = vec!["schliessen".into(), "warten 10".into(), "hart".into(), "warten 5".into()];
        assert_eq!(ended(false, true, true), (Ending::Killed, hard.clone()));
        assert_eq!(ended(false, false, true), (Ending::Failed, hard), "still there after the hard end");
        let refused = vec!["schliessen".into(), "warten 10".into(), "hart".into()];
        assert_eq!(ended(false, true, false), (Ending::Failed, refused), "no right to end it");
        assert!(Ending::Closed.gone() && Ending::Killed.gone() && !Ending::Failed.gone());
        assert_eq!(Ending::Killed.word(), "hart beendet");
    }

    /// A window of this very process is never ended nor asked to close. A hidden window of this test, never shown.
    #[cfg(windows)]
    #[test]
    fn the_own_process_is_never_ended() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, IsWindow, WS_POPUP};
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a plain window of a system class without parent, never shown; destroyed below.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!window.is_null());
        assert_eq!(end_process_of_window(window as isize), Ending::Failed);
        // SAFETY: only asks whether the window made above is still there.
        assert!(unsafe { IsWindow(window) } != 0, "the window is still there");
        // SAFETY: the window made above, on this thread.
        unsafe { DestroyWindow(window) };
        assert_eq!(end_process_of_window(window as isize), Ending::Closed, "a window that is gone: nothing to end");
    }
}
