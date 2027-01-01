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

mod sync;

use std::time::Instant;

use serde_json::json;

use super::*;
use crate::basetool::connection::system_clock;
use crate::basetool::secrets::{MemorySecrets, SecretStore};
use crate::kartell::client::TOKEN_HEADER;
use crate::kartell::compare::{Counted, Group};
use crate::kartell::double::{Double, Fault, OTHER_TOKEN, TOKEN};
use crate::kartell::site::{Site, TEST_SECRET};
use crate::kartell::{E_ANSWER, E_BUSY, E_FOREIGN, E_FORM, E_MEMBER, E_SERVER, E_TEST_CHANNEL};
use crate::paths::Host;

const SITE: Site = Site::Test;

struct Bench {
    dir: crate::testdir::Dir,
    double: Double,
    secrets: Arc<MemorySecrets>,
    paths: Arc<Paths>,
    hub: Hub,
}

fn paths_in(dir: &crate::testdir::Dir) -> Arc<Paths> {
    let folder = dir.path().to_string_lossy().into_owned();
    let host = Host::new(crate::pypath::Flavor::native(), &[(crate::envvars::ENV_HOME, &folder)], &folder);
    Arc::new(Paths::new(host))
}

fn session(double: &Double, secrets: &Arc<MemorySecrets>) -> Session {
    let client = Client::new(Arc::new(double.clone()), SITE, "5.0.0");
    Session::new(client, secrets.clone()).with_pause(Duration::from_millis(2))
}

fn bench(name: &str) -> Bench {
    bench_with(name, Access::Open(SITE))
}

fn bench_with(name: &str, access: Access) -> Bench {
    let dir = crate::testdir::Dir::new(&format!("kartell-{name}"));
    let double = Double::new(SITE).with_type("17", "300i", "Origin Jumpworks", "").with_type(
        "30",
        "Gladius",
        "Aegis Dynamics",
        "",
    );
    let secrets = Arc::new(MemorySecrets::default());
    let paths = paths_in(&dir);
    let setup = Setup { session: session(&double, &secrets), paths: paths.clone(), access, clock: system_clock() };
    let hub = Hub::without_worker(setup);
    Bench { dir, double, secrets, paths, hub }
}

impl Bench {
    fn until(&self, what: &str, done: impl Fn(&View) -> bool) -> View {
        let start = Instant::now();
        loop {
            let view = self.hub.view();
            if done(&view) {
                return view;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "{what}: {view:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn connected(self) -> Bench {
        self.hub.connect(TOKEN);
        self.until("connected", |v| v.connected == Some(true));
        self
    }

    /// Why connecting with `token` failed.
    fn failed(&self, token: &str) -> &'static str {
        self.hub.connect(token);
        let view = self.until("failed", |v| matches!(v.login, Some(Login::Failed(_))));
        let Some(Login::Failed(error)) = view.login else { unreachable!() };
        error.code
    }

    fn hangar(&self, ships: &str) {
        let file = self.paths.app_file(hangar::FILE);
        std::fs::create_dir_all(std::path::Path::new(&file).parent().unwrap()).unwrap();
        std::fs::write(&file, format!(r#"{{"format": 2, "schiffe": [{ships}]}}"#)).unwrap();
    }

    fn stored(&self) -> Option<String> {
        self.secrets.load(TEST_SECRET).unwrap()
    }

    fn count(&self, path: &str) -> usize {
        self.double.requests().iter().filter(|r| r.url.ends_with(path)).count()
    }
}

#[test]
fn a_pasted_token_is_tried_and_then_kept() {
    let bench = bench("anmelden");
    bench.hub.connect(&format!("  {TOKEN}\r\n"));
    bench.until("connected", |v| v.connected == Some(true) && v.login.is_none());
    assert_eq!(bench.stored().as_deref(), Some(TOKEN));
    let requests = bench.double.requests();
    assert_eq!(requests.len(), 1, "one question: who the token belongs to");
    assert!(requests[0].url.ends_with("/me") && requests[0].body.is_none());
    let headers = &requests[0].headers;
    assert!(headers.iter().any(|(name, value)| name == TOKEN_HEADER && value == TOKEN));
    assert!(headers.iter().all(|(name, _)| !name.eq_ignore_ascii_case("Authorization")));
    let machine = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default();
    assert!(
        machine.is_empty() || requests[0].headers.iter().all(|(_, value)| !value.contains(&machine)),
        "the name of the computer stays here"
    );
}

/// What cannot be a token does not leave; what the website refuses is not kept.
#[test]
fn a_token_of_no_use_is_not_kept() {
    let bench = bench("untauglich");
    for bad in [
        "",
        "  ",
        "kv_",
        &TOKEN[1..],
        &TOKEN[..45],
        &format!("{TOKEN}0"),
        &TOKEN.replace("kv_", "kx_"),
        &format!("Bearer {TOKEN}"),
        &TOKEN.replace('-', " "),
        &TOKEN.replace('-', "\n"),
        &TOKEN.replace('-', "ä"),
    ] {
        assert_eq!(bench.failed(bad), E_FORM, "{bad:?}");
    }
    assert!(bench.double.requests().is_empty());
    assert_eq!(bench.failed(OTHER_TOKEN), E_RELOGIN);
    for (status, body, code) in [
        (403, json!({"code": "MEMBER_NOT_ALLOWED"}), E_MEMBER),
        (302, json!({}), E_FOREIGN),
        (503, json!({}), E_BUSY),
        (200, json!({}), E_ANSWER),
        (200, json!({"displayName": " ", "scopes": ["hangar.read"]}), E_ANSWER),
        (200, json!({"displayName": "MusterPilot", "scopes": []}), E_SCOPE),
    ] {
        bench.double.fault("/me", Fault::Answer(status, body.clone(), None));
        assert_eq!(bench.failed(TOKEN), code, "{status} {body}");
    }
    bench.double.fault("/me", Fault::Unsent);
    assert_eq!(bench.failed(TOKEN), E_NETWORK);
    assert_eq!((bench.stored(), bench.hub.view().connected), (None, None));
}

#[test]
fn a_cancelled_login_stores_nothing() {
    let bench = bench("abbruch-anmeldung");
    // The pass of another thread holds the login back until it is cancelled.
    let working = lock(&bench.hub.engine.working);
    bench.hub.connect(TOKEN);
    let start = Instant::now();
    while bench.count("/me") == 0 {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(2));
    }
    bench.hub.cancel_login();
    drop(working);
    std::thread::sleep(Duration::from_millis(80));
    assert_eq!((bench.stored(), bench.hub.view().login), (None, None));
    assert_ne!(bench.hub.view().connected, Some(true));
}

#[test]
fn a_pass_reads_both_sides_and_changes_neither() {
    let bench = bench("lesen").connected();
    bench.hangar(r#"{"name": "300i", "hersteller": "Origin Jumpworks", "herkunft": "pledge", "preis": "60"}"#);
    let file = bench.paths.app_file(hangar::FILE);
    let before = std::fs::read(&file).unwrap();
    bench.double.put("30", "PLEDGE", 1, &["Brummer"], true, false);
    let there = bench.double.entries();
    bench.hub.pass_now().unwrap();
    let view = bench.hub.view();
    assert_eq!(view.member, "MusterPilot");
    let comparison = view.comparison.unwrap();
    assert_eq!(comparison.counted(Group::ToOwn), Counted { types: 1, ships: 1 });
    assert_eq!(comparison.counted(Group::ToWeb), Counted { types: 1, ships: 1 });
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert_eq!(bench.double.entries(), there);
    assert!(bench.double.requests().iter().all(|r| r.method == "GET"));
}

/// The website refuses a question that comes with a body or says it has one.
#[test]
fn a_question_has_no_body_and_no_content_type() {
    let bench = bench("ohne-rumpf").connected();
    bench.hub.pass_now().unwrap();
    let requests = bench.double.requests();
    assert!(requests.len() >= 4);
    for request in requests {
        assert!(request.body.is_none() && request.headers.iter().all(|(n, _)| !n.eq_ignore_ascii_case("Content-Type")));
    }
}

/// The list of ships is asked for once a day, then with its mark.
#[test]
fn the_ship_types_are_asked_for_once_a_day_and_kept_on_304() {
    let bench = bench("typen").connected();
    bench.hub.pass_now().unwrap();
    bench.hub.pass_now().unwrap();
    assert_eq!(bench.count("/ship-types"), 1);
    let mut state = state::load(&bench.paths, SITE).unwrap();
    assert_eq!(state.types.len(), 2);
    state.types_at = Some(1.0);
    state::save(&bench.paths, SITE, &state).unwrap();
    bench.hub.pass_now().unwrap();
    let asked = bench.double.requests().into_iter().rfind(|r| r.url.ends_with("/ship-types")).unwrap();
    assert!(asked.headers.iter().any(|(n, v)| n == "If-None-Match" && v == "\"2\""));
    let state = state::load(&bench.paths, SITE).unwrap();
    assert_eq!(state.types.len(), 2, "304 keeps the list");
    assert!(state.types_at.unwrap() > 1.0);
}

/// Busy, a broken line and a `401` that is not the website's own keep the token; its own ends the connection.
#[test]
fn only_a_token_the_website_calls_worthless_is_forgotten() {
    let bench = bench("beschaeftigt").connected();
    bench.double.fault("/me", Fault::Answer(503, json!({"code": "MAINTENANCE"}), Some(90)));
    let error = bench.hub.pass_now().unwrap_err();
    assert_eq!((error.code, error.retry_after), (E_BUSY, Some(90)));
    bench.double.fault("/me", Fault::Unsent);
    assert_eq!(bench.hub.pass_now().unwrap_err().code, E_NETWORK);
    bench.double.fault("/me", Fault::Answer(401, json!({}), None));
    let error = bench.hub.pass_now().unwrap_err();
    assert!(error.code == E_SERVER && error.passing(), "{error}");
    assert!(bench.stored().is_some() && bench.hub.view().connected == Some(true));
    bench.double.set_token(OTHER_TOKEN);
    assert_eq!(bench.hub.pass_now().unwrap_err().code, E_RELOGIN);
    let view = bench.hub.view();
    assert_eq!((bench.stored(), view.connected, view.comparison), (None, Some(false), None));
}

/// The token of before is refused late: the one pasted meanwhile stays.
#[test]
fn a_late_refusal_leaves_the_new_token() {
    let bench = bench("spaet").connected();
    bench.hub.engine.session.take(OTHER_TOKEN).unwrap();
    bench.hub.engine.session.drop_token(TOKEN);
    assert_eq!(bench.stored().as_deref(), Some(OTHER_TOKEN));
}

/// A new token of the same member goes on where the old one stopped, without another preview.
#[test]
fn a_new_token_of_the_same_member_keeps_the_state() {
    let bench = bench("neuer-token").connected();
    bench.hub.pass_now().unwrap();
    bench.hub.start_sync(&bench.hub.view().comparison.unwrap());
    bench.hub.pass_now().unwrap();
    bench.double.set_token(OTHER_TOKEN);
    assert_eq!(bench.hub.pass_now().unwrap_err().code, E_RELOGIN);
    bench.hub.connect(OTHER_TOKEN);
    bench.until("connected", |v| v.connected == Some(true));
    bench.hub.pass_now().unwrap();
    assert!(bench.hub.view().approved);
}

/// The website takes the token in any other way for none.
#[test]
fn the_website_knows_the_token_in_its_own_header_only() {
    let double = Double::new(SITE);
    let status = |headers: &[(&str, &str)]| {
        let headers = headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
        let url = format!("{}/me", SITE.api());
        let request = crate::basetool::http::Request { method: "GET".into(), url, headers, body: None };
        crate::basetool::http::Transport::send(&double, &request).unwrap().status
    };
    let bearer = format!("Bearer {TOKEN}");
    assert_eq!(status(&[(TOKEN_HEADER, TOKEN)]), 200);
    assert_eq!(status(&[("Authorization", &bearer)]), 401);
    assert_eq!(status(&[("Authorization", &bearer), (TOKEN_HEADER, TOKEN)]), 401);
    assert_eq!(status(&[]), 401);
}

/// Disconnecting makes the token worthless on the website and forgets it here.
#[test]
fn disconnecting_revokes_the_token_and_forgets_it_here() {
    let bench = bench("trennen").connected();
    bench.double.forget_requests();
    bench.hub.disconnect_now();
    let view = bench.hub.view();
    assert_eq!((bench.stored(), view.connected, view.parted), (None, Some(false), Some(Parted::Everywhere)));
    let requests = bench.double.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].method == "POST" && requests[0].url.ends_with("/auth/revoke") && requests[0].body.is_none());
    assert!(requests[0].headers.iter().any(|(name, value)| name == TOKEN_HEADER && value == TOKEN));
    assert_eq!(bench.failed(TOKEN), E_RELOGIN, "the token is worth nothing any more");
}

/// Without the word of the website the token still goes here, and the page is told that it may live on over there.
#[test]
fn disconnecting_without_an_answer_forgets_the_token_here_and_says_so() {
    for (fault, parted) in [
        (Fault::Unsent, Parted::HereOnly),
        (Fault::Answer(500, json!({}), None), Parted::HereOnly),
        (Fault::Answer(401, json!({}), None), Parted::HereOnly),
        (Fault::Answer(401, json!({"code": "TOKEN_INVALID"}), None), Parted::Everywhere),
    ] {
        let bench = bench("trennen-ohne-netz").connected();
        bench.double.fault("/auth/revoke", fault.clone());
        bench.hub.disconnect_now();
        let view = bench.hub.view();
        assert_eq!((bench.stored(), view.connected, view.parted), (None, Some(false), Some(parted)), "{fault:?}");
        assert_eq!(view.error, None);
    }
}

#[test]
fn a_wrong_answer_or_a_missing_right_shows_no_comparison_of_an_empty_hangar() {
    let bench = bench("falsch").connected();
    bench.double.put("30", "PLEDGE", 1, &[], false, false);
    for (body, code) in [(json!({}), E_ANSWER), (json!({"entries": null}), E_ANSWER)] {
        bench.double.fault("/me/hangar", Fault::Answer(200, body, None));
        assert_eq!(bench.hub.pass_now().unwrap_err().code, code);
        assert_eq!(bench.hub.view().comparison, None);
    }
    bench.double.fault("/me", Fault::Answer(403, json!({"code": "MEMBER_NOT_ALLOWED"}), None));
    assert_eq!(bench.hub.pass_now().unwrap_err().code, E_MEMBER);
    bench.double.set_scopes(&[]);
    assert_eq!(bench.hub.pass_now().unwrap_err().code, E_SCOPE);
    assert!(bench.stored().is_some(), "none of these ends the connection");
}

/// An own hangar that cannot be read is no empty one.
#[test]
fn an_unreadable_own_hangar_stops_the_pass() {
    let bench = bench("unlesbar").connected();
    let file = bench.paths.app_file(hangar::FILE);
    std::fs::create_dir_all(std::path::Path::new(&file).parent().unwrap()).unwrap();
    std::fs::write(&file, "{kaputt").unwrap();
    assert_eq!(bench.hub.pass_now().unwrap_err().code, E_FILE);
    assert_eq!(bench.hub.view().comparison, None);
}

#[test]
fn a_locked_program_sends_nothing() {
    for (name, access) in [("gesperrt-kopie", Access::LockedCopy), ("gesperrt-echt", Access::LockedReal)] {
        let bench = bench_with(name, access);
        bench.secrets.save(TEST_SECRET, TOKEN).unwrap();
        assert_eq!(bench.failed(TOKEN), E_LOCKED);
        assert_eq!(bench.hub.pass_now().unwrap_err().code, E_LOCKED);
        assert!(bench.double.requests().is_empty());
    }
}

#[test]
fn on_a_test_channel_nothing_leaves() {
    let double = Double::new(SITE);
    let client = Client::new(Arc::new(double.clone()), SITE, "5.0.0").with_channel_gate(Arc::new(|| true));
    let session = Session::new(client, Arc::new(MemorySecrets::default()));
    assert_eq!(session.check(TOKEN).unwrap_err().code, E_TEST_CHANNEL);
    session.take(TOKEN).unwrap();
    assert_eq!(session.change("/me/hangar/changes", "k", b"{}").unwrap_err().code, E_TEST_CHANNEL);
    assert!(double.requests().is_empty());
}

#[test]
fn another_member_starts_from_nothing() {
    let bench = bench("mitglied").connected();
    bench.hub.pass_now().unwrap();
    let mut state = state::load(&bench.paths, SITE).unwrap();
    state.approved = true;
    state.agreed.insert("17".into(), state::Agreed { count: 1, name: "300i".into(), own: None });
    state::save(&bench.paths, SITE, &state).unwrap();
    bench.double.set_member("Andere");
    bench.hub.pass_now().unwrap();
    let state = state::load(&bench.paths, SITE).unwrap();
    assert_eq!((state.member.as_str(), state.approved, state.agreed.len()), ("Andere", false, 0));
}

/// The token stands in no file of the data folder, in nothing the page draws and in nothing a failure notes.
#[test]
fn the_token_reaches_no_file_and_no_view() {
    let bench = bench("geheim").connected();
    bench.hub.pass_now().unwrap();
    bench.double.fault("/me/hangar", Fault::Answer(500, json!({ "code": TOKEN }), None));
    let _ = bench.hub.pass_now();
    assert!(!format!("{:?}", bench.hub.view()).contains(TOKEN));
    let _ = bench.failed(&format!("{TOKEN}0"));
    assert!(!format!("{:?}", bench.hub.view()).contains(TOKEN));
    assert!(!format!("{:?}", bench.double.requests()).contains(TOKEN), "a request written down names no value");
    let mut files = 0;
    let mut folders = vec![bench.dir.path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            if entry.path().is_dir() {
                folders.push(entry.path());
                continue;
            }
            files += 1;
            let text = String::from_utf8_lossy(&std::fs::read(entry.path()).unwrap()).into_owned();
            assert!(!text.contains(TOKEN), "{:?}", entry.path());
        }
    }
    assert!(files > 0);
}

/// The worker reads at the start and on the button, and ends with its last handle.
#[test]
fn the_worker_reads_at_the_start_and_ends_with_the_page() {
    let before = bench("arbeiter").connected();
    let setup = Setup {
        session: session(&before.double, &before.secrets),
        paths: before.paths.clone(),
        access: Access::Open(SITE),
        clock: system_clock(),
    };
    let hub = Hub::start(setup);
    let wait = |done: &dyn Fn(&View) -> bool| {
        let start = Instant::now();
        while !done(&hub.view()) {
            assert!(start.elapsed() < Duration::from_secs(20), "{:?}", hub.view());
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    wait(&|v| v.comparison.is_some() && v.work.is_none());
    before.double.put("30", "PLEDGE", 1, &[], false, false);
    hub.refresh();
    wait(&|v| v.comparison.as_ref().is_some_and(|c| c.rows.len() == 1));
    let engine = Arc::downgrade(&hub.engine);
    drop(hub);
    let start = Instant::now();
    while engine.upgrade().is_some() {
        assert!(start.elapsed() < Duration::from_secs(20), "the worker still runs");
        std::thread::sleep(Duration::from_millis(5));
    }
}
