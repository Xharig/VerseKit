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

//! The Basetool waits for the member to do something over there (choose the new home location, accept new terms):
//! what the main window hands the overlay of that, in memory only, and the text key and the address of the hint.

use crate::basetool::config::Config;
use crate::basetool::error::RELOCATION_PENDING;
use crate::basetool::sync::{Phase, Status};

/// The refusal that asks the member to accept new terms.
pub const TERMS_NOT_ACCEPTED: &str = "TERMS_NOT_ACCEPTED";

/// The codes the member settles at the Basetool itself.
const CODES: [&str; 2] = [RELOCATION_PENDING, TERMS_NOT_ACCEPTED];

/// The code the last answer of the Basetool left, while the member has to act: only with a connection that
/// stands (`linked`) and not while a pass runs.
pub fn code_of(status: &Status, linked: bool) -> Option<&'static str> {
    if !linked || status.phase == Phase::Running {
        return None;
    }
    CODES.iter().copied().find(|code| *code == status.code)
}

/// What the main window hands over: the code, empty for nothing to wait for.
pub fn handover(code: Option<&str>) -> Vec<u8> {
    code.unwrap_or_default().as_bytes().to_vec()
}

/// What the overlay makes of [`handover`]; anything unknown is nothing.
pub fn taken_over(bytes: &[u8]) -> Option<&'static str> {
    let text = std::str::from_utf8(bytes).ok()?;
    CODES.iter().copied().find(|code| *code == text)
}

/// The text keys of the short hints, one for each code of [`CODES`].
pub const HINT_KEYS: [&str; 2] = ["ov_hinweis_heimatort", "ov_hinweis_bedingungen"];

/// The text key of the short hint for `code`.
pub fn hint_key(code: &str) -> &'static str {
    if code == RELOCATION_PENDING { HINT_KEYS[0] } else { HINT_KEYS[1] }
}

/// The code a hint of [`HINT_KEYS`] stands for.
pub fn code_of_hint(key: &str) -> Option<&'static str> {
    CODES.iter().copied().find(|code| hint_key(code) == key)
}

/// The page that settles `code`: the one where the home location is chosen, else the start page.
pub fn address(code: &str, config: &Config) -> String {
    if code == RELOCATION_PENDING { config.home_location_url() } else { config.website() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(phase: Phase, code: &str) -> Status {
        Status { phase, code: code.into(), ..Status::default() }
    }

    #[test]
    fn only_the_two_codes_wait_for_the_member_and_only_with_a_connection_and_no_pass_running() {
        for code in CODES {
            assert_eq!(code_of(&status(Phase::Ok, code), true), Some(code));
            assert_eq!(code_of(&status(Phase::Ok, code), false), None, "no connection, no hint");
            assert_eq!(code_of(&status(Phase::Running, code), true), None, "a pass runs");
        }
        for other in ["", "SCOPE_MISSING", "RATE_LIMITED", "PENDING_APPROVAL"] {
            assert_eq!(code_of(&status(Phase::Ok, other), true), None, "{other}");
        }
    }

    #[test]
    fn the_handover_carries_the_code_and_nothing_else_is_taken() {
        for code in CODES {
            assert_eq!(taken_over(&handover(Some(code))), Some(code));
        }
        assert_eq!(taken_over(&handover(None)), None);
        assert_eq!(taken_over(b"SOMETHING_ELSE"), None);
        assert_eq!(taken_over(&[0xff, 0xfe]), None);
    }

    #[test]
    fn the_address_of_a_pending_home_location_is_the_page_where_it_is_chosen() {
        let config = Config::current();
        assert_eq!(address(RELOCATION_PENDING, &config), config.home_location_url());
        assert_eq!(address(TERMS_NOT_ACCEPTED, &config), config.website());
        assert_ne!(hint_key(RELOCATION_PENDING), hint_key(TERMS_NOT_ACCEPTED));
    }
}
