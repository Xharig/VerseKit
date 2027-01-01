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

//! The plugin's side of the interface to VerseKit: the key file read anew whenever a request fails, one request per
//! connection, answers of at most [`MAX_ANSWER`] bytes.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::Value;
use versekit_core::paths::Paths;
use versekit_core::streamdeck::{self, Command, KeyFile, State};

/// The most bytes of an answer of VerseKit.
pub const MAX_ANSWER: usize = 2 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(2);
/// How long a check waits for an answer: it waits for the answer itself, however slow the computer is; only a
/// VerseKit that never answers ends the wait.
#[cfg(test)]
const PATIENCE: Duration = Duration::from_secs(120);

/// Why VerseKit gave no answer to use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Missing {
    /// No key file: VerseKit does not run or its interface is off.
    NoKeyFile,
    /// Nobody answers on the port of the key file.
    Unreachable,
    /// The key was refused, or the interface is locked.
    Refused(u16),
    /// VerseKit refused the command, with its code.
    Command(u16, String),
    /// The answer was not one of the interface.
    Broken,
}

/// What the plugin asks VerseKit; a test puts a fake in its place.
pub trait Verse {
    /// The state; `Ok(None)` when it is still the one of revision `since`.
    ///
    /// # Errors
    ///
    /// [`Missing`].
    fn state(&mut self, since: Option<u64>) -> Result<Option<State>, Missing>;
    /// Sends a command.
    ///
    /// # Errors
    ///
    /// [`Missing`].
    fn command(&mut self, command: &Command) -> Result<(), Missing>;
    /// The bindings of the game actions.
    ///
    /// # Errors
    ///
    /// [`Missing`].
    fn bindings(&mut self) -> Result<Value, Missing>;
}

/// How often the watch looks whether VerseKit answers on the port of its key file.
pub const WATCH_EVERY: Duration = Duration::from_millis(500);

/// VerseKit over HTTP on `127.0.0.1`.
pub struct Http {
    paths: Paths,
    key: Option<KeyFile>,
    /// Whether VerseKit answers, as a watch in a thread of its own last found ([`Http::watched`]); while it does
    /// not, every request fails at once instead of waiting up to [`TIMEOUT`] for the connection, so the keys of the
    /// deck never wait for a closed VerseKit.
    reachable: Option<Arc<AtomicBool>>,
    /// The key file a run on a copy of the data leaves ([`streamdeck::test_key_file`]), looked at where the one of the
    /// real data is not answered.
    test: Option<String>,
    /// What the plugin calls itself in [`streamdeck::PLUGIN_HEADER`]; the Stream Deck plugin names nothing.
    name: Option<&'static str>,
    /// How long one request waits for the connection; the answer may take twice as long ([`TIMEOUT`]).
    patience: Duration,
}

/// The key file the plugin works with now: the one of the real data while it answers, else the one of a run on a copy
/// of the data that answers ([`streamdeck::find_key_file`]).
fn current_key(paths: &Paths, test: Option<&str>) -> Option<KeyFile> {
    streamdeck::find_key_file(paths, test, |key| answers(Some(key)))
}

impl Http {
    /// VerseKit over HTTP with a watch: a thread looks every [`WATCH_EVERY`] whether VerseKit answers on the port of
    /// the key file, with the `Paths` that `make_paths` makes for it.
    pub fn watched(paths: Paths, make_paths: impl Fn() -> Paths + Send + 'static) -> Http {
        let reachable = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&reachable);
        let test = streamdeck::test_key_file();
        let watched_test = test.clone();
        let started = std::thread::Builder::new().name("verse-wache".into()).spawn(move || {
            let paths = make_paths();
            loop {
                flag.store(
                    current_key(&paths, watched_test.as_deref()).is_some_and(|key| answers(Some(&key))),
                    Ordering::Relaxed,
                );
                std::thread::sleep(WATCH_EVERY);
            }
        });
        Http { paths, key: None, reachable: started.is_ok().then_some(reachable), test, name: None, patience: TIMEOUT }
    }

    /// An [`Http`] that holds `key` already and whose watch says `reachable`, for a check (no key file is read).
    #[cfg(test)]
    pub fn with_reachable(paths: Paths, key: KeyFile, reachable: Arc<AtomicBool>) -> Http {
        Http { paths, key: Some(key), reachable: Some(reachable), test: None, name: None, patience: PATIENCE }
    }

    /// Names the plugin in every request. Used by the Touch Portal plugin, which includes this file.
    #[allow(dead_code)]
    #[must_use]
    pub fn named(self, name: &'static str) -> Http {
        Http { name: Some(name), ..self }
    }

    fn key(&mut self) -> Result<KeyFile, Missing> {
        if self.key.is_none() {
            self.key = current_key(&self.paths, self.test.as_deref());
        }
        self.key.clone().ok_or(Missing::NoKeyFile)
    }

    /// The own stock of VerseKit. Used by the Touch Portal plugin, which includes this file.
    ///
    /// # Errors
    ///
    /// [`Missing`].
    #[allow(dead_code)]
    pub fn stock(&mut self) -> Result<Value, Missing> {
        match self.request("GET", streamdeck::PATH_STOCK, None)? {
            (200, body) => serde_json::from_str(&body).map_err(|_| Missing::Broken),
            (status, _) => Err(Missing::Refused(status)),
        }
    }

    /// One request; the key file is read anew after a failure (VerseKit may have started again on another port).
    fn request(&mut self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), Missing> {
        let key = self.key()?;
        // While the watch finds VerseKit gone, nothing is tried; the key stays (a failed real request reads it anew).
        if self.reachable.as_ref().is_some_and(|flag| !flag.load(Ordering::Relaxed)) {
            return Err(Missing::Unreachable);
        }
        let result = exchange_as(self.name, self.patience, &key, method, path, body);
        if matches!(result, Err(Missing::Unreachable) | Ok((401 | 429, _))) {
            self.key = None;
        }
        result
    }
}

/// Whether something answers on the port of `key` within [`TIMEOUT`]; without a key file nothing does.
fn answers(key: Option<&KeyFile>) -> bool {
    key.is_some_and(|key| {
        TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, key.port)), TIMEOUT).is_ok()
    })
}

/// Sends one request and reads the whole answer.
///
/// # Errors
///
/// [`Missing::Unreachable`] or [`Missing::Broken`].
#[cfg(test)]
pub fn exchange(key: &KeyFile, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), Missing> {
    exchange_as(None, TIMEOUT, key, method, path, body)
}

/// [`exchange`] of a plugin that names itself.
fn exchange_as(
    name: Option<&str>,
    patience: Duration,
    key: &KeyFile,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Result<(u16, String), Missing> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, key.port));
    let mut stream = TcpStream::connect_timeout(&address, patience).map_err(|_| Missing::Unreachable)?;
    // VerseKit may still be waiting for the game: it has to be able to answer before this gives up.
    let _ = stream.set_read_timeout(Some(patience * 2));
    let _ = stream.set_write_timeout(Some(patience));
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n",
        key.port, key.key
    );
    if let Some(name) = name {
        request.push_str(&format!("{}: {name}\r\n", streamdeck::PLUGIN_HEADER));
    }
    if let Some(body) = body {
        request.push_str(&format!("Content-Type: application/json\r\nContent-Length: {}\r\n", body.len()));
    }
    request.push_str("\r\n");
    if let Some(body) = body {
        request.push_str(body);
    }
    stream.write_all(request.as_bytes()).map_err(|_| Missing::Unreachable)?;
    let answer = read_limited(&mut stream, MAX_ANSWER).map_err(|_| Missing::Broken)?;
    parse_answer(&answer).ok_or(Missing::Broken)
}

/// Status and body of an HTTP answer.
pub fn parse_answer(bytes: &[u8]) -> Option<(u16, String)> {
    let end = bytes.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&bytes[..end]).ok()?;
    let status = head.split(' ').nth(1)?.parse().ok()?;
    let body = String::from_utf8(bytes[end + 4..].to_vec()).ok()?;
    Some((status, body))
}

fn code_of(body: &str) -> String {
    serde_json::from_str::<Value>(body).ok().and_then(|v| v["code"].as_str().map(String::from)).unwrap_or_default()
}

impl Verse for Http {
    fn state(&mut self, since: Option<u64>) -> Result<Option<State>, Missing> {
        let path = match since {
            Some(rev) => format!("{}?seit={rev}", streamdeck::PATH_STATE),
            None => streamdeck::PATH_STATE.to_string(),
        };
        match self.request("GET", &path, None)? {
            (304, _) => Ok(None),
            (200, body) => State::parse(&body).map(Some).ok_or(Missing::Broken),
            (status, _) => Err(Missing::Refused(status)),
        }
    }

    fn command(&mut self, command: &Command) -> Result<(), Missing> {
        match self.request("POST", streamdeck::PATH_COMMAND, Some(&streamdeck::command_body(command)))? {
            (200, _) => Ok(()),
            (401 | 429, body) if code_of(&body) != "zu_oft" => Err(Missing::Refused(401)),
            (status, body) => Err(Missing::Command(status, code_of(&body))),
        }
    }

    fn bindings(&mut self) -> Result<Value, Missing> {
        match self.request("GET", streamdeck::PATH_BINDINGS, None)? {
            (200, body) => serde_json::from_str(&body).map_err(|_| Missing::Broken),
            (status, _) => Err(Missing::Refused(status)),
        }
    }
}

/// Reads to the end, but refuses more than `limit` bytes.
///
/// # Errors
///
/// The reading failed or there was more.
pub fn read_limited(input: &mut impl Read, limit: usize) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    input.take(limit as u64 + 1).read_to_end(&mut out)?;
    if out.len() > limit {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "answer too large"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use versekit_core::streamdeck_server::{self, Host, Refused, Server};

    const KEY: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

    struct Fake;

    impl Host for Fake {
        fn state(&self) -> serde_json::Map<String, Value> {
            let mut map = serde_json::Map::new();
            map.insert("sprache".into(), Value::from("en"));
            map
        }
        fn command(&self, command: &Command) -> Result<(), Refused> {
            match command {
                Command::Page(_) => Err(Refused { status: 409, code: "kein_hauptfenster" }),
                _ => Ok(()),
            }
        }
        fn bindings(&self) -> Value {
            serde_json::json!({"aktionen": [{"id": "v_eject"}]})
        }
    }

    fn real_server() -> KeyFile {
        let listener = streamdeck_server::bind().expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let server = Server::new(KEY.into());
        std::thread::spawn(move || streamdeck_server::serve(listener, server, Arc::new(Fake)));
        KeyFile { port, key: KEY.into(), pid: 1 }
    }

    #[test]
    fn the_plugin_talks_to_the_real_server() {
        let key = real_server();
        let (status, body) = exchange(&key, "GET", streamdeck::PATH_STATE, None).expect("answer");
        assert_eq!(status, 200);
        let state = State::parse(&body).expect("state");
        assert_eq!(state.language(), versekit_core::language::Lang::En);
        let rev = state.rev;
        let (status, _) = exchange(&key, "GET", &format!("/v1/zustand?seit={rev}"), None).expect("answer");
        assert_eq!(status, 304);
        let body = streamdeck::command_body(&Command::Overlay);
        assert_eq!(exchange(&key, "POST", streamdeck::PATH_COMMAND, Some(&body)).expect("answer").0, 200);
        let page = streamdeck::command_body(&Command::Page("hf_bank".into()));
        let (status, body) = exchange(&key, "POST", streamdeck::PATH_COMMAND, Some(&page)).expect("answer");
        assert_eq!((status, code_of(&body)), (409, "kein_hauptfenster".into()));
        let wrong = KeyFile { key: KEY.replace('f', "0"), ..key };
        assert_eq!(exchange(&wrong, "GET", streamdeck::PATH_STATE, None).expect("answer").0, 401);
    }

    #[test]
    fn nobody_on_the_port_is_unreachable() {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
        let port = listener.local_addr().expect("addr").port();
        drop(listener);
        let key = KeyFile { port, key: KEY.into(), pid: 1 };
        assert_eq!(exchange(&key, "GET", streamdeck::PATH_STATE, None), Err(Missing::Unreachable));
    }

    /// While the watch finds VerseKit gone, a request fails at once and no connection is even tried (a closed
    /// VerseKit cost the deck up to 2 s per request); once the watch finds it, the request reaches the port.
    #[test]
    fn a_request_does_not_wait_for_a_verse_kit_the_watch_found_gone() {
        let folder = versekit_core::testdir::Dir::new("verse-wache");
        let home = folder.path().to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[(versekit_core::envvars::ENV_HOME, home.as_str())],
            &home,
        );
        let paths = Paths::new(host);
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let flag = Arc::new(AtomicBool::new(false));
        let mut verse = Http::with_reachable(paths, KeyFile { port, key: KEY.into(), pid: 1 }, Arc::clone(&flag));
        let started = std::time::Instant::now();
        assert_eq!(verse.state(None), Err(Missing::Unreachable));
        assert!(started.elapsed() < Duration::from_millis(200), "waited {:?}", started.elapsed());
        assert!(listener.accept().is_err(), "no connection while the watch finds VerseKit gone");
        // Counter check: found again, the request goes to the port.
        flag.store(true, Ordering::Relaxed);
        let asking = std::thread::spawn(move || verse.state(None));
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut reached = false;
        while std::time::Instant::now() < deadline && !reached {
            reached = listener.accept().is_ok();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(reached, "the request reaches the port once the watch finds VerseKit");
        drop(listener);
        let _ = asking.join();
    }

    /// A plugin whose real data left no key file finds the run on a copy of the data by the file that run left apart,
    /// and says „no VerseKit“ without it.
    #[test]
    fn the_plugin_finds_the_run_on_a_copy_of_the_data_by_the_file_it_left_apart() {
        let folder = versekit_core::testdir::Dir::new("verse-testfassung");
        let home = folder.path().join("echt").to_string_lossy().into_owned();
        let host = versekit_core::paths::Host::new(
            versekit_core::pypath::Flavor::native(),
            &[
                ("APPDATA", home.as_str()),
                ("XDG_CONFIG_HOME", home.as_str()),
                (versekit_core::envvars::ENV_HOME, home.as_str()),
            ],
            &home,
        );
        let paths = Paths::new(host);
        let apart = streamdeck::test_key_file_in(&folder.path().join("temp"));
        let new_plugin = || Http {
            paths: Paths::new(paths.host.clone()),
            key: None,
            reachable: None,
            test: Some(apart.clone()),
            name: None,
            patience: PATIENCE,
        };
        assert_eq!(new_plugin().state(None), Err(Missing::NoKeyFile), "no run at all");
        streamdeck::write_key_file_at(&apart, &real_server()).expect("file of the copy");
        let state = new_plugin().state(None).expect("answer").expect("state");
        assert_eq!(state.language(), versekit_core::language::Lang::En, "the plugin reaches the run on the copy");
        // The folder of the real data stays untouched.
        assert!(!std::path::Path::new(&streamdeck::key_file_path(&paths)).exists());
        // Without the place for a copy the plugin does as before.
        let mut plain = Http { test: None, ..new_plugin() };
        assert_eq!(plain.state(None), Err(Missing::NoKeyFile));
    }

    #[test]
    fn an_answer_over_the_limit_is_not_read_whole() {
        let big = vec![b'a'; 100];
        assert!(read_limited(&mut big.as_slice(), 99).is_err());
        assert_eq!(read_limited(&mut big.as_slice(), 100).expect("fits").len(), 100);
    }

    #[test]
    fn an_answer_is_split_into_status_and_body() {
        assert_eq!(parse_answer(b"HTTP/1.1 200 OK\r\nX: y\r\n\r\n{}"), Some((200, "{}".into())));
        assert_eq!(parse_answer(b"kein http"), None);
    }
}
