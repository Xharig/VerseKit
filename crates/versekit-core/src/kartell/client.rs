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

//! One request of the contract with the token of the member. Redirects are not followed (`basetool::http`); an
//! answer that redirects is an error.

use std::sync::Arc;

use serde_json::Value;

use crate::basetool::http::{Request, Response, Transport};
use crate::kartell::pace::Pace;
use crate::kartell::site::Site;
use crate::kartell::{
    E_ANSWER, E_BUSY, E_FOREIGN, E_MEMBER, E_NETWORK, E_RELOGIN, E_REQUEST, E_SCOPE, E_SERVER, E_TEST_CHANNEL,
    KartellError,
};

pub const SCOPE_READ: &str = "hangar.read";
pub const SCOPE_WRITE: &str = "hangar.write";
/// The header that carries the token.
pub const TOKEN_HEADER: &str = "X-VerseKit-Token";
/// The length of a token behind `kv_`.
const TOKEN_LENGTH: usize = 43;
/// The longest wait taken from a `Retry-After` (seconds).
const LONGEST_WAIT: u64 = 86_400;

/// The client of one system of the website.
#[derive(Clone)]
pub struct Client {
    transport: Arc<dyn Transport>,
    site: Site,
    user_agent: String,
    /// While it answers `true` no request leaves.
    gate: Option<crate::paths::SyncGate>,
    pace: Arc<Pace>,
}

/// The JSON of an answer.
pub fn json_of(response: &Response) -> Result<Value, KartellError> {
    serde_json::from_slice(&response.body).map_err(|_| KartellError::new(E_ANSWER).with_status(response.status))
}

/// A header of an answer.
pub fn header(response: &Response, name: &str) -> Option<String> {
    response.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone())
}

fn retry_after(response: &Response) -> Option<u64> {
    header(response, "Retry-After").and_then(|v| v.trim().parse::<u64>().ok()).map(|s| s.clamp(1, LONGEST_WAIT))
}

/// The code of a refusal.
pub fn refusal_code(response: &Response) -> String {
    let body: Value = serde_json::from_slice(&response.body).unwrap_or(Value::Null);
    body.get("code").and_then(Value::as_str).unwrap_or_default().to_string()
}

/// The error of an answer that is no success.
pub fn refusal(response: &Response) -> KartellError {
    let said = refusal_code(response);
    let code = match (response.status, said.as_str()) {
        (300..=399, _) => E_FOREIGN,
        (401, "TOKEN_INVALID") => E_RELOGIN,
        (403, "MEMBER_NOT_ALLOWED") => E_MEMBER,
        (403, _) => E_SCOPE,
        (429 | 503, _) => E_BUSY,
        (400 | 409 | 413, _) => E_REQUEST,
        _ => E_SERVER,
    };
    KartellError { code, status: response.status, retry_after: retry_after(response) }
}

/// Whether the text has the form of a token: `kv_` and 43 letters, digits, `-` or `_`.
pub fn token_ok(token: &str) -> bool {
    token.strip_prefix("kv_").is_some_and(|rest| {
        rest.len() == TOKEN_LENGTH && rest.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    })
}

impl Client {
    /// `version` goes into the `User-Agent`.
    pub fn new(transport: Arc<dyn Transport>, site: Site, version: &str) -> Client {
        Client { transport, site, user_agent: format!("VerseKit/{version}"), gate: None, pace: Arc::default() }
    }

    /// Sends nothing while `gate` answers `true` (a test channel of the game is followed).
    pub fn with_channel_gate(mut self, gate: crate::paths::SyncGate) -> Client {
        self.gate = Some(gate);
        self
    }

    /// The same with another clock for its pace (the checks).
    pub fn with_pace(mut self, pace: Pace) -> Client {
        self.pace = Arc::new(pace);
        self
    }

    pub fn site(&self) -> Site {
        self.site
    }

    /// Whether a test channel holds everything back.
    pub fn paused(&self) -> bool {
        self.gate.as_ref().is_some_and(|gate| gate())
    }

    fn send(
        &self,
        method: &str,
        path: &str,
        extra: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> Result<Response, KartellError> {
        if self.paused() {
            return Err(KartellError::new(E_TEST_CHANNEL));
        }
        self.pace.wait(method != "GET");
        if self.paused() {
            return Err(KartellError::new(E_TEST_CHANNEL));
        }
        let mut headers =
            vec![("User-Agent".to_string(), self.user_agent.clone()), ("Accept".into(), "application/json".into())];
        headers.extend(extra.iter().map(|(n, v)| (n.to_string(), v.to_string())));
        if body.is_some() {
            headers.push(("Content-Type".into(), "application/json".into()));
        }
        let url = format!("{}{path}", self.site.api());
        let request = Request { method: method.into(), url, headers, body: body.map(<[u8]>::to_vec) };
        self.transport.send(&request).map_err(|_| KartellError::new(E_NETWORK))
    }

    /// One request with the token; the answer whatever its status.
    pub fn call(
        &self,
        token: &str,
        method: &str,
        path: &str,
        extra: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> Result<Response, KartellError> {
        let mut headers = vec![(TOKEN_HEADER, token)];
        headers.extend_from_slice(extra);
        self.send(method, path, &headers, body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_of_the_contract_has_its_code() {
        let answer = |status: u16, body: &str| Response { status, headers: vec![], body: body.as_bytes().to_vec() };
        for (status, body, code) in [
            (400, r#"{"code":"INVALID_REQUEST"}"#, E_REQUEST),
            (401, r#"{"code":"TOKEN_INVALID"}"#, E_RELOGIN),
            (401, "", E_SERVER),
            (403, r#"{"code":"SCOPE_MISSING"}"#, E_SCOPE),
            (403, r#"{"code":"MEMBER_NOT_ALLOWED"}"#, E_MEMBER),
            (409, r#"{"code":"IDEMPOTENCY_MISMATCH"}"#, E_REQUEST),
            (413, r#"{"code":"TOO_LARGE"}"#, E_REQUEST),
            (429, r#"{"code":"RATE_LIMITED"}"#, E_BUSY),
            (503, r#"{"code":"MAINTENANCE"}"#, E_BUSY),
            (302, "", E_FOREIGN),
            (500, "<html>", E_SERVER),
            (404, "", E_SERVER),
        ] {
            assert_eq!(refusal(&answer(status, body)).code, code, "{status} {body}");
        }
        let mut busy = answer(429, "");
        busy.headers.push(("retry-after".into(), " 90 ".into()));
        assert_eq!(refusal(&busy).retry_after, Some(90));
    }

    /// A clock that only moves when somebody waits.
    #[derive(Clone, Default)]
    struct Still(Arc<std::sync::Mutex<std::time::Duration>>);

    impl crate::kartell::pace::Watch for Still {
        fn now(&self) -> std::time::Duration {
            *self.0.lock().unwrap()
        }

        fn sleep(&self, time: std::time::Duration) {
            assert!(!time.is_zero(), "a wait that does not end");
            *self.0.lock().unwrap() += time;
        }
    }

    /// Notes when each request arrives and whether it is a change.
    struct Arrivals(Still, std::sync::Mutex<Vec<(std::time::Duration, bool)>>);

    impl Transport for Arrivals {
        fn send(&self, request: &Request) -> Result<Response, crate::basetool::error::ApiError> {
            let now = crate::kartell::pace::Watch::now(&self.0);
            self.1.lock().unwrap().push((now, request.method != "GET"));
            Ok(Response { status: 200, headers: vec![], body: b"{}".to_vec() })
        }
    }

    /// Whatever a member clicks: no minute holds more requests or more changes than the website takes.
    #[test]
    fn no_minute_holds_more_than_the_website_takes() {
        // Every so many-th request is a change.
        for every in [1, 2, 5, 100] {
            let clock = Still::default();
            let arrivals = Arc::new(Arrivals(clock.clone(), std::sync::Mutex::default()));
            let pace = Pace::with_watch(Box::new(clock.clone()));
            let client = Client::new(arrivals.clone(), Site::Test, "5.0.0").with_pace(pace);
            for n in 0..150 {
                let method = if n % every == 0 { "POST" } else { "GET" };
                client.call("t", method, "/me", &[], None).unwrap();
            }
            let all = arrivals.1.lock().unwrap().clone();
            assert_eq!(all.len(), 150, "nothing is dropped");
            for (start, _) in &all {
                let minute = *start..*start + std::time::Duration::from_secs(61);
                let within: Vec<bool> = all.iter().filter(|(at, _)| minute.contains(at)).map(|(_, c)| *c).collect();
                let changes = within.iter().filter(|c| **c).count();
                assert!(within.len() <= 60 && changes <= 10, "{} and {changes} at {start:?}", within.len());
            }
        }
    }
}
