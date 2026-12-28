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

//! A monitor that Windows no longer knows (display waking up, cable pulled) must not end the
//! program: the copy of winit in `vendor/winit` answers with what it last knew about it.

#![cfg(windows)]

use winit::platform::windows::{MonitorHandleExtWindows as _, monitor_handle_for_test, monitor_remember_for_test};

/// Four handles Windows does not know: `GetMonitorInfoW` answers 1461 (invalid monitor handle). Windows takes some
/// made-up numbers for a monitor that is there (`0x7fff_0001` for `0x2_0001`), so each one is asked for first.
fn unknown_handles() -> [isize; 4] {
    let free: Vec<isize> =
        (0x7fff_0001..0x7fff_0100).filter(|h| monitor_handle_for_test(Some(*h)).name().is_none()).take(4).collect();
    free.try_into().expect("four handles without a monitor")
}

#[test]
fn a_monitor_that_is_gone_answers_with_what_was_last_known() {
    let [first, second, third, never_read] = unknown_handles();
    // No monitor is needed up to here: a build machine may have none.
    monitor_remember_for_test(first, [-1920, 40, 0, 1120]);
    let gone = monitor_handle_for_test(Some(first));
    assert_eq!(gone.name(), None);
    assert_eq!(gone.native_id(), "");
    assert_eq!((gone.size().width, gone.size().height), (1920, 1080));
    assert_eq!((gone.position().x, gone.position().y), (-1920, 40));
    assert_eq!(gone.refresh_rate_millihertz(), None);
    assert_eq!(gone.video_modes().count(), 0);
    assert!(gone.scale_factor() > 0.0);

    // With several monitors each gone one keeps its own place and size.
    monitor_remember_for_test(second, [-2560, 0, 0, 1440]);
    monitor_remember_for_test(third, [0, 0, 3840, 2160]);
    for (handle, x, width) in [(second, -2560, 2560), (third, 0, 3840)] {
        let monitor = monitor_handle_for_test(Some(handle));
        assert_eq!((monitor.position().x, monitor.size().width), (x, width));
    }

    // Where Windows knows a monitor, the real query keeps its rectangle for a handle never read.
    let real = monitor_handle_for_test(None);
    if real.name().is_some() {
        let unknown = monitor_handle_for_test(Some(never_read));
        assert_eq!((unknown.size(), unknown.position()), (real.size(), real.position()));
    }
}
