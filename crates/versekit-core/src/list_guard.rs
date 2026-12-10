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

//! The guard of every list built from the game data: when a reading finds nothing, or far fewer entries than the
//! list kept so far, the kept list stays and the error log says so.

use crate::language::{Arg, tf};

/// Is `new` too few to replace a list of `before` entries: nothing at all, or less than two thirds.
pub fn too_few(new: usize, before: usize) -> bool {
    new == 0 || new.saturating_mul(3) < before.saturating_mul(2)
}

/// A list a guard refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Triggered {
    pub label: String,
    pub name: String,
    pub new: usize,
    pub before: usize,
}

/// What the guards of this run refused.
static TRIGGERED: std::sync::Mutex<Vec<Triggered>> = std::sync::Mutex::new(Vec::new());

/// The lists refused since the last call, each once.
pub fn take_triggered() -> Vec<Triggered> {
    std::mem::take(&mut *TRIGGERED.lock().unwrap_or_else(|e| e.into_inner()))
}

/// [`too_few`], recorded under `label` when it is; `name` says which list.
pub fn refuses(label: &str, name: &str, new: usize, before: usize) -> bool {
    let refused = too_few(new, before);
    if refused {
        let triggered = Triggered { label: label.to_string(), name: name.to_string(), new, before };
        let mut all = TRIGGERED.lock().unwrap_or_else(|e| e.into_inner());
        if !all.contains(&triggered) {
            all.push(triggered);
        }
        drop(all);
        let count = |n: usize| Arg::Int(i64::try_from(n).unwrap_or(i64::MAX));
        let args = [("name", Arg::Text(name.to_string())), ("neu", count(new)), ("alt", count(before))];
        crate::errors::record(label, &tf("s_spieldaten_weniger", &args));
    }
    refused
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_or_far_fewer_than_before_is_too_few() {
        assert!(too_few(0, 0), "nothing found");
        assert!(too_few(0, 100));
        assert!(too_few(66, 100), "less than two thirds");
        assert!(!too_few(67, 100));
        assert!(!too_few(120, 100));
        assert!(!too_few(1, 0), "the first list");
        assert!(refuses("list_guard.test", "x", 1, 100));
        assert!(!refuses("list_guard.test", "x", 100, 100));
    }
}
