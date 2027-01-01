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

//! The connection of this computer: the token the member made on the website and pasted here. It is tried once before
//! it is kept, lies in the secret store of the system only, and is never given out again.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::basetool::http::Response;
use crate::basetool::secrets::{SecretError, SecretStore};
use crate::kartell::client::{self, Client};
use crate::kartell::data::{self, Me};
use crate::kartell::{E_FORM, E_GONE, E_NETWORK, E_RELOGIN, E_SCOPE, E_STORE, KartellError};

/// The connection.
pub struct Session {
    client: Client,
    secrets: Arc<dyn SecretStore>,
    /// How long is waited before the one repeat of a change.
    pause: Duration,
    /// Held while the stored token is changed.
    changing: Mutex<()>,
}

fn store_failed(_: SecretError) -> KartellError {
    KartellError::new(E_STORE)
}

/// Whether the website said that the token is worthless. A `401` without its code may come from anything in between.
fn worthless(response: &Response) -> bool {
    response.status == 401 && client::refusal(response).code == E_RELOGIN
}

impl Session {
    pub fn new(client: Client, secrets: Arc<dyn SecretStore>) -> Session {
        Session { client, secrets, pause: Duration::from_secs(1), changing: Mutex::default() }
    }

    /// The same with another pause before the repeat (the checks).
    pub fn with_pause(mut self, pause: Duration) -> Session {
        self.pause = pause;
        self
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Whether the token lies in a plain file; the page says so.
    pub fn uses_file(&self) -> bool {
        self.secrets.uses_file()
    }

    fn secret(&self) -> &'static str {
        self.client.site().secret()
    }

    fn stored(&self) -> Result<Option<String>, KartellError> {
        self.secrets.load(self.secret()).map_err(store_failed).map(|t| t.filter(|t| !t.is_empty()))
    }

    /// Whether this computer is connected.
    pub fn connected(&self) -> Result<bool, KartellError> {
        self.stored().map(|token| token.is_some())
    }

    /// Asks the website who `token` belongs to; it is not kept.
    ///
    /// # Errors
    ///
    /// Why the token is of no use.
    pub fn check(&self, token: &str) -> Result<Me, KartellError> {
        if !client::token_ok(token) {
            return Err(KartellError::new(E_FORM));
        }
        let response = self.client.call(token, "GET", "/me", &[], None)?;
        if response.status != 200 {
            return Err(client::refusal(&response));
        }
        let me = data::parse_me(&client::json_of(&response)?)?;
        if me.may(client::SCOPE_READ) { Ok(me) } else { Err(KartellError::new(E_SCOPE)) }
    }

    /// Keeps `token`.
    ///
    /// # Errors
    ///
    /// The secret store failed.
    pub fn take(&self, token: &str) -> Result<(), KartellError> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        self.secrets.save(self.secret(), token).map_err(store_failed)
    }

    /// Forgets `token`; one that was pasted meanwhile stays.
    pub fn drop_token(&self, token: &str) {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        if self.stored().is_ok_and(|stored| stored.as_deref() == Some(token)) {
            let _ = self.secrets.delete(self.secret());
        }
    }

    /// Asks the website to make the token worthless and forgets it on this computer, also when the website does not
    /// answer. Gives whether the token is worthless now.
    ///
    /// # Errors
    ///
    /// The secret store failed.
    pub fn disconnect(&self) -> Result<bool, KartellError> {
        let worth_nothing = match self.stored() {
            Ok(Some(token)) => self
                .client
                .call(&token, "POST", "/auth/revoke", &[], None)
                .is_ok_and(|response| response.status == 200 || worthless(&response)),
            Ok(None) => true,
            // One that cannot be read can still be deleted.
            Err(_) => false,
        };
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        self.secrets.delete(self.secret()).map_err(store_failed)?;
        Ok(worth_nothing)
    }

    /// One request of the API. The answer whatever its status; a token the website calls worthless is forgotten.
    pub fn call(
        &self,
        method: &str,
        path: &str,
        extra: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> Result<Response, KartellError> {
        self.with_token(|token| self.client.call(token, method, path, extra, body))
    }

    /// A change: after a broken line the same bytes go out once more with the same `key`, so that nothing is done
    /// twice.
    pub fn change(&self, path: &str, key: &str, body: &[u8]) -> Result<Response, KartellError> {
        let extra = [("Idempotency-Key", key)];
        self.with_token(|token| match self.client.call(token, "POST", path, &extra, Some(body)) {
            Err(error) if error.code == E_NETWORK => {
                std::thread::sleep(self.pause);
                self.client.call(token, "POST", path, &extra, Some(body))
            }
            answer => answer,
        })
    }

    fn with_token(&self, send: impl Fn(&str) -> Result<Response, KartellError>) -> Result<Response, KartellError> {
        let Some(token) = self.stored()? else { return Err(KartellError::new(E_GONE)) };
        let response = send(&token)?;
        if worthless(&response) {
            self.drop_token(&token);
            return Err(KartellError::new(E_RELOGIN).with_status(401));
        }
        Ok(response)
    }
}
