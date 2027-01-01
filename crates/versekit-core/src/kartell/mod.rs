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

//! The hangar of the KRT website and the own hangar.
//!
//! | Module | Does |
//! |---|---|
//! | `site` | which address is spoken to, and whether it may be |
//! | `client` | one request with the token |
//! | `pace` | how fast requests leave |
//! | `data` | the ships of the website, checked one by one |
//! | `session` | the connection of this computer: the stored token |
//! | `compare` | which own ship is which ship of the website, and what the two sides differ in; no network |
//! | `plan` | what a sync changes on each side, and the body that is sent; no network |
//! | `state` | what the last sync left behind, in the data folder; no secret |
//! | `hub` | the work in the background for the page |
//! | `double` | a made-up website in memory, for the checks and the preview |
//!
//! ⚠⚠ The token leaves these modules only in the header of a request to the website: it never goes into a log, an
//! error, the report or the backup. It lies in the secret store of the system only.

pub mod client;
pub mod compare;
pub mod data;
pub mod double;
pub mod hub;
pub mod pace;
pub mod plan;
pub mod session;
pub mod site;
pub mod state;

/// The network failed, or no answer came in time.
pub const E_NETWORK: &str = "NETWORK";
/// The answer has not the form of the contract.
pub const E_ANSWER: &str = "ANSWER";
/// The website sent the program or the member to another address.
pub const E_FOREIGN: &str = "FOREIGN_ADDRESS";
/// What was pasted cannot be a token.
pub const E_FORM: &str = "TOKEN_FORM";
/// The website does not know the token (any more): only another one helps.
pub const E_RELOGIN: &str = "RELOGIN";
/// The connection lacks the right.
pub const E_SCOPE: &str = "SCOPE_MISSING";
/// The member may not use the hangar of the website.
pub const E_MEMBER: &str = "MEMBER_NOT_ALLOWED";
/// Too many requests or maintenance: later again.
pub const E_BUSY: &str = "BUSY";
/// The website refused the request as wrong.
pub const E_REQUEST: &str = "INVALID_REQUEST";
/// Any other refusal.
pub const E_SERVER: &str = "SERVER";
/// The secret store of the system failed.
pub const E_STORE: &str = "STORE";
/// The own hangar or the state could not be read or written.
pub const E_FILE: &str = "FILE";
/// A test channel of the game is followed: nothing is sent.
pub const E_TEST_CHANNEL: &str = "TEST_CHANNEL";
/// This program may not speak to the website ([`site::Access`]).
pub const E_LOCKED: &str = "LOCKED";
/// The website did not take everything the sync was to do.
pub const E_UNFINISHED: &str = "UNFINISHED";
/// A login or the connection was ended meanwhile.
pub const E_GONE: &str = "GONE";

/// What went wrong; it never carries an address, a token or a text of the website.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KartellError {
    pub code: &'static str,
    /// The status of the answer, `0` without one.
    pub status: u16,
    /// Seconds to wait, as the website said.
    pub retry_after: Option<u64>,
}

impl KartellError {
    pub const fn new(code: &'static str) -> KartellError {
        KartellError { code, status: 0, retry_after: None }
    }

    pub const fn with_status(self, status: u16) -> KartellError {
        KartellError { status, ..self }
    }

    /// Whether the same may work by itself later.
    pub fn passing(&self) -> bool {
        matches!(self.code, E_NETWORK | E_BUSY | E_FILE | E_TEST_CHANNEL | E_UNFINISHED)
            || (self.code == E_SERVER && (self.status >= 500 || self.status == 401))
    }
}

impl std::fmt::Display for KartellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.code, self.status)
    }
}

impl std::error::Error for KartellError {}
