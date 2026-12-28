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

//! The trade routes against the stand-in of the Basetool in memory: when the area is there, the catalog with its
//! `ETag`, searches, saved routes, the flight with its three counters, the start that must not happen twice, reports,
//! refusals, and that no name and no share code reaches a log or an address. Everything VerseKit sends and
//! everything the stand-in answers is checked against the schemas of the contract.

mod contract;

use std::sync::{Arc, Mutex};

use contract::{Contract, pointed};
use versekit_core::basetool::connection::{Clock, Connection};
use versekit_core::basetool::error::{Action, ApiError};
use versekit_core::basetool::exchange_double::ExchangeDouble;
use versekit_core::basetool::scopes::{self, SETTING_ROUTES, SETTING_STOCK};
use versekit_core::basetool::stock_area::StockArea;
use versekit_core::basetool::sync::{Phase, Setup, SyncHandle};
use versekit_core::basetool::trade_double::SHARE_CODE;
use versekit_core::basetool::trade_routes::desk::{Desk, Part, Task, Wait};
use versekit_core::basetool::trade_routes::model::{Flight, Position, Route, Scale, Side, StopTimes};
use versekit_core::basetool::trade_routes::wish::{self, Hull, Objective, Ship, Wish};
use versekit_core::basetool::trade_routes::write::{Held, Write, Written, check_label};
use versekit_core::basetool::trade_routes::{self as api, Access, texts};
use versekit_core::jsonio::Value;
use versekit_core::language::Lang;
use versekit_core::paths::{Host, Paths};
use versekit_core::pypath::Flavor;

const STOCK: [&str; 2] = ["exchange.stock.read", "exchange.stock.write"];

fn all_rights() -> Vec<&'static str> {
    scopes::SCOPES_ROUTES.iter().copied().chain(STOCK).collect()
}

/// Every line the error log got, for all tests of this file.
static LOGGED: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Bench {
    double: Arc<ExchangeDouble>,
    conn: Connection,
    desk: Desk,
    now: f64,
}

/// A desk with all rights, the catalog read.
fn bench() -> Bench {
    versekit_core::errors::set_sink(|label, text| {
        LOGGED.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{label}: {text}"));
    });
    let double = Arc::new(ExchangeDouble::new());
    double.set_rights(&all_rights());
    let clock: Clock = Arc::new(|| 1_798_000_000.0);
    let conn = double.connection(clock);
    let mut bench = Bench { double, conn, desk: Desk::default(), now: 1000.0 };
    bench.enter();
    bench.run();
    bench
}

fn full() -> Access {
    let rights: Vec<String> = scopes::SCOPES_ROUTES.iter().map(|s| (*s).to_string()).collect();
    Access::of(&rights).expect("the right to plan")
}

impl Bench {
    fn enter(&mut self) {
        self.desk.open(full(), self.now);
    }

    /// Runs one task, if one is due.
    fn one(&mut self) -> bool {
        let Some(task) = self.desk.next(self.now) else { return false };
        assert!(self.desk.next(self.now).is_none(), "one task at a time");
        self.desk.take(task.run(&self.conn), self.now);
        true
    }

    /// Runs what is due now.
    fn run(&mut self) {
        let mut rounds = 0;
        while self.one() {
            rounds += 1;
            assert!(rounds < 50, "it comes to rest");
        }
    }

    /// Lets time pass until the computation is over.
    fn finish_search(&mut self) {
        self.run();
        for _ in 0..10 {
            if !self.desk.search().is_some_and(|j| j.running()) {
                return;
            }
            self.now += 3.0;
            self.run();
        }
        panic!("the computation does not end");
    }

    fn search(&mut self) {
        let ship = self.desk.catalog().expect("catalog").ships[0].bt.clone();
        self.desk.start_search(Wish { ships: vec![Ship::of_type(&ship, 2)], ..Wish::default() });
        self.finish_search();
        assert_eq!(self.desk.refusal(Part::Search), None);
    }

    fn flight(&self) -> Arc<Flight> {
        self.desk.flight().expect("confirmed").0.expect("a flight").clone()
    }

    fn fly(&mut self) {
        self.search();
        self.desk.fly(0);
        self.run();
        assert_eq!(self.desk.refusal(Part::Flight), None);
    }

    /// The bodies sent to a route.
    fn sent(&self, route: &str) -> Vec<Value> {
        self.double.bodies().into_iter().filter(|(r, _)| r == route).map(|(_, b)| b).collect()
    }

    fn asked(&self, line: &str) -> usize {
        self.double.seen().iter().filter(|s| s.as_str() == line).count()
    }
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number(value: &Value, key: &str) -> i64 {
    match value.get(key) {
        Some(Value::Int(n)) => n.parse().expect("whole"),
        other => panic!("{key}: {other:?}"),
    }
}

// ------------------------------------------------------------ when the area is there

struct Handle {
    dir: String,
    double: Arc<ExchangeDouble>,
    sync: SyncHandle,
    paths: Arc<Paths>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn handle(name: &str) -> Handle {
    let dir = std::env::temp_dir().join(format!("versekit-routes-{}-{name}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    let data = dir.to_string_lossy().replace('\\', "/");
    let game = format!("{data}/Spiel");
    std::fs::create_dir_all(&game).expect("folders");
    let host = Host::new(
        Flavor::native(),
        &[(versekit_core::envvars::ENV_HOME, &data), (versekit_core::paths::ENV_INSTALL_DIR, &game)],
        &data,
    );
    let paths = Arc::new(Paths::new(host));
    assert!(paths.set_setting(SETTING_STOCK, Value::Bool(true)));
    let double = Arc::new(ExchangeDouble::new());
    double.set_rights(&STOCK);
    let clock: Clock = Arc::new(|| 1_798_000_000.0);
    let sync = SyncHandle::without_worker(Setup {
        conn: Arc::new(double.connection(clock.clone())),
        paths: paths.clone(),
        clock,
        version: "5.14.0".into(),
        own_account: Arc::new(|| Some("PlayerOne".to_string())),
        waker: Arc::new(|| {}),
        areas: vec![Box::new(StockArea)],
    });
    Handle { dir: data, double, sync, paths }
}

/// A connection from before the release: it goes on syncing, nobody is asked for anything, the area is not there.
/// It appears with the rights alone, without an update, and its switch takes it away again.
#[test]
fn the_area_follows_the_rights_and_leaves_an_existing_connection_alone() {
    let bench = handle("rechte");
    bench.sync.pass_now().expect("a pass");
    let status = bench.sync.status().get().1.expect("status");
    assert_eq!((status.phase, status.code.as_str()), (Phase::Ok, ""), "no hint about a missing right");
    assert!(status.missing.is_empty(), "{:?}", status.missing);
    assert!(bench.sync.linked());
    assert_eq!(bench.sync.trade_routes(), None);
    assert!(!bench.double.seen().iter().any(|s| s.contains("/trade-routes")), "nothing is asked there");

    let mut rights = STOCK.to_vec();
    rights.push(scopes::ROUTES_PLAN);
    bench.double.set_rights(&rights);
    bench.sync.pass_now().expect("a pass");
    let access = bench.sync.trade_routes().expect("there now");
    assert_eq!(access, Access::default(), "planning alone brings nothing else");

    bench.double.set_rights(&all_rights());
    bench.sync.pass_now().expect("a pass");
    let access = bench.sync.trade_routes().expect("there");
    assert!(access.saved && access.save && access.fly && access.ratings && access.report && !access.hangar);

    assert!(bench.paths.set_setting(SETTING_ROUTES, Value::Bool(false)));
    assert_eq!(bench.sync.trade_routes(), None, "switched off");
}

#[test]
fn writing_needs_reading() {
    let of = |rights: &[&str]| Access::of(&rights.iter().map(|r| (*r).to_string()).collect::<Vec<_>>());
    assert_eq!(of(&[scopes::ROUTES_READ, scopes::ROUTES_FLY]), None, "without planning nothing");
    let access = of(&[scopes::ROUTES_PLAN, scopes::ROUTES_WRITE, scopes::RATINGS_WRITE]).expect("planning");
    assert!(!access.saved && !access.save && !access.ratings && !access.report);
}

/// The route tool switched off over there takes this area away and nothing else.
#[test]
fn a_switched_off_route_tool_hides_only_this_area() {
    let bench = handle("aus");
    bench.double.set_rights(&all_rights());
    bench.double.trade(|t| t.on = false);
    bench.sync.pass_now().expect("a pass");
    let conn = bench.double.connection(Arc::new(|| 1_798_000_000.0));
    let mut desk = Desk::default();
    desk.open(bench.sync.trade_routes().expect("granted"), 10.0);
    let task = desk.next(10.0).expect("the catalog");
    desk.take(task.run(&conn), 10.0);
    assert!(desk.disabled() && !desk.visible());
    desk.open(full(), 5000.0);
    assert!(desk.next(5000.0).is_none(), "not asked again in this run");

    bench.sync.pass_now().expect("the sync goes on");
    let status = bench.sync.status().get().1.expect("status");
    assert_eq!((status.phase, status.code.as_str()), (Phase::Ok, ""));
    assert!(bench.sync.linked());

    // A new login asks again.
    bench.double.trade(|t| t.on = true);
    desk.close();
    desk.open(full(), 5001.0);
    let task = desk.next(5001.0).expect("the catalog");
    desk.take(task.run(&conn), 5001.0);
    assert!(desk.visible());
}

/// It is switched off while the page is open: everything held goes.
#[test]
fn switched_off_in_the_middle() {
    let mut bench = bench();
    bench.fly();
    assert!(bench.desk.visible());
    bench.double.trade(|t| t.on = false);
    bench.desk.step(true);
    bench.run();
    assert!(!bench.desk.visible() && bench.desk.disabled());
    assert!(bench.desk.search().is_none() && bench.desk.flight().is_none() && bench.desk.catalog().is_none());
}

// ------------------------------------------------------------ catalog and search

#[test]
fn an_unchanged_catalog_costs_an_empty_answer() {
    let mut bench = bench();
    assert!(bench.desk.visible());
    let first = bench.desk.catalog().expect("catalog").clone();
    assert_eq!((first.systems.len(), first.terminals.len(), first.ships.len()), (2, 7, 4));
    bench.enter();
    assert!(!bench.one(), "fresh enough");
    bench.now += 2000.0;
    bench.enter();
    let task = bench.desk.next(bench.now).expect("asked again");
    assert!(matches!(&task, Task::Catalog(Some(tag)) if tag.starts_with('"')), "with its ETag");
    bench.desk.take(task.run(&bench.conn), bench.now);
    assert!(Arc::ptr_eq(bench.desk.catalog().expect("catalog"), &first), "the one held stays");
    let known = api::read_catalog(&bench.conn, None).expect("catalog").etag.expect("an ETag");
    assert!(api::read_catalog(&bench.conn, Some(&known)).expect("304").value.is_none());

    bench.double.trade(|t| t.data_version = "daten-2".into());
    bench.now += 2000.0;
    bench.enter();
    bench.run();
    assert_eq!(bench.desk.catalog().expect("catalog").data_version, "daten-2");
}

/// Without the net the area is not shown and asked for again later, with a growing pause.
#[test]
fn a_catalog_that_does_not_come_is_asked_for_again() {
    let double = Arc::new(ExchangeDouble::new());
    double.set_rights(&all_rights());
    double.fail("/trade-routes/catalog", 503, "SERVICE_UNAVAILABLE", Some(60), 1);
    let conn = double.connection(Arc::new(|| 1_798_000_000.0));
    let mut bench = Bench { double, conn, desk: Desk::default(), now: 0.0 };
    bench.enter();
    bench.run();
    assert!(!bench.desk.visible());
    bench.now = 59.0;
    assert!(!bench.one(), "not before Retry-After");
    bench.now = 60.0;
    bench.run();
    assert!(bench.desk.visible());
}

#[test]
fn a_search_shows_what_the_basetool_answers() {
    let mut bench = bench();
    bench.double.trade(|t| t.polls = 3);
    let ship = bench.desk.catalog().expect("catalog").ships[0].bt.clone();
    bench.desk.start_search(Wish { ships: vec![Ship::of_type(&ship, 2)], ..Wish::default() });
    assert!(bench.desk.starting() && !bench.desk.writing());
    bench.run();
    assert!(!bench.desk.starting());
    assert_eq!(bench.desk.search().expect("job").status, "QUEUED");
    assert_eq!(bench.desk.due_in(bench.now), Some(2.0), "the wait the Basetool names");
    bench.now += 1.9;
    assert!(!bench.one());
    bench.now += 0.1;
    bench.run();
    let job = bench.desk.search().expect("job");
    assert_eq!((job.status.as_str(), job.result.as_ref().map(|r| r.routes.len())), ("RUNNING", Some(1)));
    assert!(!job.usable(), "the interim result is neither saved nor flown");
    bench.finish_search();
    let job = bench.desk.search().expect("job").clone();
    assert!(job.usable());
    let routes = &job.result.as_ref().expect("result").routes;
    assert_eq!(routes.len(), 3);
    // 240 SCU in two ships: 240 × 340 + 240 × 195, as the stand-in says it.
    assert_eq!((routes[0].profit, routes[0].round_trip, routes[0].stops.len()), (Some(128_400), true, 3));
    assert_eq!(routes[0].stops[0].trades[0].offered, Some(400));
    assert_eq!(routes[0].stops[1].trades[0].offered, None, "an unknown demand is not nought");
    assert_eq!((routes[2].duration.seconds, routes[2].profit_per_hour), (None, None), "an unknown time stays unknown");
    let calls = bench.double.seen().len();
    bench.now += 100_000.0;
    assert!(!bench.one(), "a finished computation is not asked about, nothing starts by itself");
    assert_eq!(bench.double.seen().len(), calls);
    assert_eq!(bench.double.trade(|t| t.starts), 1);
}

#[test]
fn a_search_can_be_stopped_and_a_newer_one_takes_its_place() {
    let mut bench = bench();
    bench.double.trade(|t| t.polls = 9);
    let ship = bench.desk.catalog().expect("catalog").ships[0].bt.clone();
    let wish = Wish { ships: vec![Ship::of_type(&ship, 1)], ..Wish::default() };
    bench.desk.start_search(wish.clone());
    bench.run();
    bench.desk.stop_search();
    bench.run();
    let job = bench.desk.search().expect("job").clone();
    assert!(job.status == "STOPPED" && job.usable(), "the best found stays");
    bench.desk.stop_search();
    assert!(!bench.desk.busy(), "nothing to stop any more");

    bench.desk.start_search(wish);
    bench.run();
    assert_ne!(bench.desk.search().expect("job").id, job.id);
}

/// Used up or busy: the wait of the Basetool stands, and nothing is sent by itself once it is over.
#[test]
fn a_refused_search_waits_for_the_member() {
    let mut bench = bench();
    let ship = bench.desk.catalog().expect("catalog").ships[0].bt.clone();
    let wish = Wish { ships: vec![Ship::of_type(&ship, 1)], ..Wish::default() };
    bench.double.fail("/trade-routes/jobs/search", 429, "TRADE_ROUTE_DAILY_CAP", Some(7200), 1);
    bench.desk.start_search(wish);
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Search).expect("refusal").code, "TRADE_ROUTE_DAILY_CAP");
    assert_eq!(bench.desk.wait(Wait::Search, bench.now + 200.0), Some(7000.0));
    bench.now += 7201.0;
    assert_eq!(bench.desk.wait(Wait::Search, bench.now), None);
    assert!(!bench.one(), "no search by a timer");
}

/// A `Retry-After` keeps waiting what it is about: a limit of the share codes is none of the search, a count per day is
/// one for everything that computes.
#[test]
fn each_kind_of_request_has_its_own_wait() {
    let mut bench = bench();
    let waits = |bench: &Bench| {
        [Wait::Search, Wait::Open, Wait::Code, Wait::Write, Wait::Read].map(|kind| bench.desk.wait(kind, bench.now))
    };
    bench.double.fail("/trade-routes/jobs/open-shared", 429, "RATE_LIMITED", Some(600), 1);
    bench.desk.open_shared(SHARE_CODE);
    bench.run();
    assert_eq!(waits(&bench), [None, None, Some(600.0), None, None]);
    bench.search();
    assert_eq!(waits(&bench)[2], Some(600.0 - (bench.now - 1000.0)), "a search does not end the wait of the codes");
    bench.now += 600.0;

    bench.double.fail("/trade-routes/jobs/open-shared", 429, "TRADE_ROUTE_DAILY_CAP", Some(100), 1);
    bench.desk.open_shared(SHARE_CODE);
    bench.run();
    assert_eq!(waits(&bench), [Some(100.0), Some(100.0), Some(100.0), None, None]);
    bench.now += 100.0;

    bench.double.fail("/trade-routes/stop-ratings/reports", 429, "RATE_LIMITED", Some(50), 1);
    let terminal = bench.desk.catalog().expect("catalog").terminals[0].bt.clone();
    bench.desk.write(Write::Report { scale: Scale::Danger, terminal, goods: None, value: 2 });
    bench.run();
    assert_eq!(waits(&bench), [None, None, None, Some(50.0), None]);
    bench.now += 50.0;

    // A read waits by itself and is made once the time is over; what the member clicked goes past it.
    bench.double.fail("/trade-routes/saved-routes", 429, "RATE_LIMITED", Some(40), 1);
    bench.desk.look(Part::Saved);
    bench.run();
    assert_eq!(waits(&bench), [None, None, None, None, Some(40.0)]);
    let asked = bench.asked("GET /trade-routes/saved-routes");
    bench.desk.reload(Part::Saved);
    bench.desk.open_shared(SHARE_CODE);
    bench.run();
    bench.now += 39.0;
    bench.run();
    assert_eq!(bench.sent("/trade-routes/jobs/open-shared").len(), 1, "the click did not wait");
    assert_eq!(bench.asked("GET /trade-routes/saved-routes"), asked, "not before Retry-After");
    bench.now += 1.0;
    bench.run();
    assert_eq!(bench.asked("GET /trade-routes/saved-routes"), asked + 1);
}

/// A question that fails on the way is asked again later; an expired job ends.
#[test]
fn a_question_that_fails_is_asked_again() {
    let mut bench = bench();
    let ship = bench.desk.catalog().expect("catalog").ships[0].bt.clone();
    bench.desk.start_search(Wish { ships: vec![Ship::of_type(&ship, 1)], ..Wish::default() });
    bench.run();
    bench.double.fail("/trade-routes/jobs/", 503, "SERVICE_UNAVAILABLE", Some(30), 1);
    bench.now += 2.0;
    bench.run();
    assert!(bench.desk.search().expect("still there").running());
    assert_eq!(bench.desk.due_in(bench.now), Some(30.0));
    bench.double.fail("/trade-routes/jobs/", 404, "TRADE_ROUTE_JOB_EXPIRED", None, 1);
    bench.now += 30.0;
    bench.run();
    assert!(bench.desk.search().is_none());
    assert_eq!(bench.desk.refusal(Part::Search).expect("refusal").code, "TRADE_ROUTE_JOB_EXPIRED");
}

#[test]
fn a_wish_is_checked_before_it_goes_out() {
    let ship = Ship::of_type("a", 1);
    let good = Wish { ships: vec![ship.clone()], ..Wish::default() };
    assert_eq!(wish::check(&good), None);
    assert_eq!(wish::check(&Wish::default()), Some("s_hr_f_schiff"));
    let many = Wish { ships: vec![Ship::of_type("a", 6), Ship::of_type("b", 5)], ..Wish::default() };
    assert_eq!(wish::check(&many), Some("s_hr_f_zu_viele_schiffe"));
    let fastest = Wish { objective: Some(Objective::Fastest { profit: 0 }), ..good.clone() };
    assert_eq!(wish::check(&fastest), Some("s_hr_f_mindestgewinn"));
    let timed = Wish { objective: Some(Objective::MaxProfit { minutes: Some(0) }), ..good.clone() };
    assert_eq!(wish::check(&timed), Some("s_hr_f_zeitgrenze"));
    assert_eq!(wish::check(&Wish { runs: 101, ..good.clone() }), Some("s_hr_f_laeufe"));
    let poor = Wish { ships: vec![Ship { capital: Some(-1), ..ship.clone() }], ..good.clone() };
    assert_eq!(wish::check(&poor), Some("s_hr_f_geld"));
    let full = Wish { ships: vec![Ship { reserved_scu: Some(-1), ..ship }], ..good };
    assert_eq!(wish::check(&full), Some("s_hr_f_frei"));
    assert_eq!(check_label("  ", ""), Some("s_hr_f_name"));
    assert_eq!(check_label(&"ä".repeat(80), &"n".repeat(500)), None);
    assert_eq!(check_label(&"ä".repeat(81), ""), Some("s_hr_f_lang"));
}

// ------------------------------------------------------------ saved routes

#[test]
fn saved_routes_with_two_counters() {
    let mut bench = bench();
    bench.search();
    bench.desk.look(Part::Saved);
    bench.desk.save(0, " Eisenrunde ", "nur mit Begleitung");
    bench.run();
    let saved = bench.desk.saved().expect("list")[0].clone();
    assert_eq!((saved.name.as_str(), saved.note.as_str()), ("Eisenrunde", "nur mit Begleitung"));
    assert_eq!((saved.label_version, saved.content_version), (0, 0));

    bench.desk.write(Write::Label {
        id: saved.id.clone(),
        name: "Titanrunde".into(),
        note: String::new(),
        version: saved.label_version,
    });
    bench.run();
    let renamed = bench.desk.saved().expect("list")[0].clone();
    assert_eq!((renamed.name.as_str(), renamed.note.as_str()), ("Titanrunde", ""));
    assert_eq!((renamed.label_version, renamed.content_version), (1, 0), "a name does not move the content");

    let job = bench.desk.search().expect("job").id.clone();
    bench.desk.write(Write::Content { id: saved.id.clone(), job, route: 1, version: renamed.content_version });
    bench.run();
    let replaced = bench.desk.saved().expect("list")[0].clone();
    assert_eq!((replaced.label_version, replaced.content_version), (1, 1));
    assert_ne!(replaced.profit, saved.profit);

    // Somebody renames it in the web: the stale counter writes nothing, the new state is read.
    bench.double.trade(|t| t.rename_elsewhere(&saved.id, "Im Web"));
    bench.desk.write(Write::Label { id: saved.id.clone(), name: "Alt".into(), note: String::new(), version: 1 });
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Saved).expect("refusal").code, "VERSION_CONFLICT");
    assert_eq!(bench.desk.saved().expect("list")[0].name, "Im Web");

    bench.desk.open_saved(&saved.id);
    bench.finish_search();
    let opened = bench.desk.search().expect("job").result.clone().expect("result");
    let profit = opened.deviations.expect("deviations").profit.expect("profit");
    assert_eq!((profit.before.map(|b| b - 8000.0), profit.now), (profit.now, replaced.profit.map(|p| p as f64)));

    bench.desk.write(Write::DeleteSaved { id: saved.id, version: 1 });
    bench.run();
    assert_eq!(bench.desk.saved().map(<[_]>::len), Some(0));
}

/// The answer to a saving is lost: the list is read first and the route is never there twice.
#[test]
fn a_route_is_not_saved_twice_after_a_lost_answer() {
    let mut bench = bench();
    bench.search();
    bench.double.trade(|t| t.save_elsewhere("Runde", 1, false));
    bench.double.lose_next_answer("/trade-routes/saved-routes");
    bench.desk.save(0, "Runde", "");
    bench.run();
    assert_eq!(bench.desk.saved().expect("list").len(), 2, "it went through after all");
    assert_eq!((bench.desk.saving_unclear(), bench.desk.saved_after_all()), (None, Some("Runde")));
    assert_eq!(bench.desk.refusal(Part::Saved), None);
    bench.desk.save_again();
    bench.run();
    assert_eq!(bench.sent("/trade-routes/saved-routes").len(), 1, "sent once");
    bench.desk.forget_saving();
    assert_eq!(bench.desk.saved_after_all(), None);

    // It did not go through: the same wish goes again under the same key.
    bench.double.fail("/trade-routes/saved-routes", 502, "BACKEND_RELAY_FAILED", None, 1);
    // The fault hits the write itself.
    let held = Held::new(
        Write::Save {
            job: bench.desk.search().expect("job").id.clone(),
            route: 2,
            name: "Neu".into(),
            note: String::new(),
        },
        bench.desk.saved().expect("list"),
    );
    let error = held.send(&bench.conn).err().expect("refused");
    let again = held.clone().after(&error).expect("held");
    assert!(again.unclear && again.key == held.key);
    assert!(matches!(again.send(&bench.conn), Ok(Written::Saved { .. })));
    assert_eq!(bench.double.trade(|t| t.saved().len()), 3);
}

/// The bench after a saving whose answer was lost, before the list could be read: the route is there, nobody knows it.
fn with_an_open_saving() -> Bench {
    let mut bench = bench();
    bench.search();
    bench.desk.look(Part::Saved);
    bench.run();
    bench.double.lose_next_answer("/trade-routes/saved-routes");
    bench.desk.save(0, "Abendrunde", "");
    assert!(bench.one(), "the write");
    bench.double.fail("/trade-routes/saved-routes", 503, "SERVICE_UNAVAILABLE", None, 1);
    bench.run();
    assert_eq!(bench.desk.saving_unclear(), Some("Abendrunde"));
    // Long after, the key itself no longer keeps a second route away: only looking first does.
    bench.double.forget_answers();
    bench
}

fn saved_once(bench: &Bench) {
    assert_eq!(bench.double.trade(|t| t.saved().len()), 1, "one route");
    assert_eq!(bench.sent("/trade-routes/saved-routes").len(), 1, "sent once");
    assert_eq!((bench.desk.saving_unclear(), bench.desk.saved_after_all()), (None, Some("Abendrunde")));
}

/// The outcome of a saving is open: another note does not get around looking first, and an error while looking leaves
/// it open.
#[test]
fn a_changed_note_does_not_save_a_second_route() {
    let mut bench = with_an_open_saving();
    bench.double.fail("/trade-routes/saved-routes", 503, "SERVICE_UNAVAILABLE", None, 1);
    bench.desk.save(0, "Abendrunde", "mit Begleitung");
    bench.run();
    assert_eq!(bench.desk.saving_unclear(), Some("Abendrunde"), "an error while looking answers nothing");
    assert_eq!(bench.sent("/trade-routes/saved-routes").len(), 1, "and nothing goes out past it");
    bench.desk.save(0, "Abendrunde", "mit Begleitung");
    bench.run();
    saved_once(&bench);
    // The member read it: the next one is a wish of its own.
    bench.desk.save(1, "Morgenrunde", "");
    bench.run();
    assert_eq!(bench.double.trade(|t| t.saved().len()), 2);
    assert_eq!(bench.desk.saved_after_all(), None);
}

#[test]
fn a_new_search_does_not_save_a_second_route() {
    let mut bench = with_an_open_saving();
    bench.search();
    bench.desk.save(1, "Abendrunde", "");
    bench.run();
    saved_once(&bench);
}

/// The list was read and did not have the route yet, which then arrives late: the list held is not trusted.
#[test]
fn a_saving_that_arrives_late_is_found_before_the_next_one() {
    let mut bench = bench();
    bench.search();
    bench.desk.look(Part::Saved);
    bench.run();
    bench.desk.save(0, "Abendrunde", "");
    let Some(Task::Write(held)) = bench.desk.next(bench.now) else { panic!("the write") };
    let lost = api::desk::Reply::Written(held, Err(ApiError::network("timeout")));
    bench.desk.take(lost, bench.now);
    bench.run();
    assert_eq!(bench.desk.saved().map(<[_]>::len), Some(0), "read, and not there");
    assert_eq!(bench.desk.saving_unclear(), Some("Abendrunde"));
    bench.double.trade(|t| t.save_elsewhere("Abendrunde", 0, false));
    bench.desk.save(0, "Abendrunde", "mit Begleitung");
    bench.run();
    assert_eq!(bench.desk.saved_after_all(), Some("Abendrunde"));
    assert!(bench.sent("/trade-routes/saved-routes").is_empty(), "the second one stays here");
}

/// The connection ends and comes back while the outcome is open, or the program is started anew.
#[test]
fn an_open_saving_outlives_the_connection_and_the_program() {
    for restarted in [false, true] {
        let mut bench = with_an_open_saving();
        let kept = bench.desk.to_keep().expect("something to keep");
        assert_eq!(bench.desk.to_keep(), None, "kept once");
        let text = versekit_core::jsonio::dumps(kept.as_ref().expect("open"), None, false);
        assert!(!text.contains("Abendrunde"), "no name in a file: {text}");
        if restarted {
            bench.desk = Desk::default();
            bench.enter();
            bench.desk.restore(kept);
        } else {
            bench.desk.close();
            bench.enter();
            bench.desk.look(Part::Saved);
        }
        bench.run();
        saved_once(&bench);
        assert_eq!(bench.desk.to_keep(), Some(None), "nothing is open any more");
    }
}

/// The saving never arrived: after a restart the member is told so and saves anew.
#[test]
fn a_saving_that_never_arrived_is_said_after_a_restart() {
    let mut bench = bench();
    bench.search();
    bench.desk.look(Part::Saved);
    bench.run();
    bench.desk.save(0, "Abendrunde", "");
    let task = bench.desk.next(bench.now).expect("the write");
    assert!(matches!(task, Task::Write(_)));
    // The program ends here: what goes out was kept before it did.
    let kept = bench.desk.to_keep().expect("kept");
    bench.desk = Desk::default();
    bench.enter();
    bench.desk.restore(kept);
    assert!(!bench.desk.saving_missing(), "not before the list was read");
    bench.run();
    assert!(bench.desk.saving_missing() && bench.desk.saved_after_all().is_none());
    bench.desk.forget_saving();
    assert!(!bench.desk.saving_missing());
    bench.search();
    bench.desk.save(0, "Abendrunde", "");
    bench.run();
    assert_eq!(bench.double.trade(|t| t.saved().len()), 1);
}

/// After a disconnect nothing is kept, and what the page still holds goes too.
#[test]
fn a_disconnect_ends_what_is_open() {
    let mut bench = with_an_open_saving();
    bench.desk.close();
    bench.enter();
    bench.desk.restore(None);
    bench.run();
    assert!(bench.desk.saving_unclear().is_none() && !bench.desk.saving_missing());
    assert_eq!(bench.desk.saved_after_all(), None);
}

#[test]
fn figures_held_back_stay_unknown() {
    let mut bench = bench();
    bench.double.trade(|t| t.save_elsewhere("Eigenes Schiff", 0, true));
    bench.desk.look(Part::Saved);
    bench.run();
    let saved = &bench.desk.saved().expect("list")[0];
    assert!(saved.withheld && saved.profit.is_none() && saved.duration.is_none() && saved.profit_per_hour.is_none());
    let (_, route) = api::read_saved_route(&bench.conn, &saved.id).expect("the route");
    assert_eq!(route.stops.len(), 3);
}

#[test]
fn a_shared_route_opens_by_its_code() {
    let mut bench = bench();
    bench.desk.open_shared(" k7qm 2xvd ");
    bench.finish_search();
    assert!(bench.desk.search().expect("job").usable());
    assert_eq!(field(&bench.sent("/trade-routes/jobs/open-shared")[0], "code"), "k7qm 2xvd");
    bench.desk.open_shared("FALSCH-1");
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Search).expect("refusal").code, "TRADE_ROUTE_SHARE_NOT_FOUND");
}

// ------------------------------------------------------------ the flight

#[test]
fn a_flight_from_start_to_end_with_three_counters() {
    let mut bench = bench();
    bench.fly();
    let flight = bench.flight();
    assert_eq!((flight.step, flight.step_counter, flight.route_counter), (0, 0, 0));
    assert_eq!(flight.position(), Position::At(0));
    let job = flight.jobs[0].clone();
    assert!(flight.can_tick(&job) && !flight.can_tick(flight.jobs.last().expect("a job")));

    // A tick moves its own version only.
    bench.desk.tick(&job, true, None, None);
    bench.run();
    let ticked = bench.flight();
    assert_eq!((ticked.step_counter, ticked.route_counter, ticked.jobs[0].version), (0, 0, 1));
    assert_eq!(ticked.jobs[0].actual_scu, job.planned_scu);
    assert_eq!(ticked.states[0].aboard.len(), 1);

    // A step moves the step counter only.
    bench.desk.step(true);
    bench.run();
    let moved = bench.flight();
    assert_eq!((moved.step, moved.step_counter, moved.route_counter), (1, 1, 0));
    assert_eq!(moved.position(), Position::After(0));
    // Two clicks in a row must not go out with the same counter: the page waits while a write is on its way.
    bench.desk.step(false);
    assert!(bench.desk.writing() && !bench.desk.starting());
    let task = bench.desk.next(bench.now).expect("the step");
    assert!(bench.desk.writing());
    bench.desk.take(task.run(&bench.conn), bench.now);
    assert!(!bench.desk.writing());
    assert_eq!((bench.flight().step, bench.flight().step_counter), (0, 2));

    // A mark moves the route counter only, and undo and redo go over it.
    let (terminal, good) =
        (flight.route.stops[1].terminal.bt.clone(), flight.route.stops[1].trades[1].commodity.bt.clone());
    let mark = Write::mark(&bench.flight(), &terminal, &good, Side::Purchase, Some(0));
    bench.desk.write(mark.expect("all marks known"));
    bench.run();
    let marked = bench.flight();
    assert_eq!((marked.step_counter, marked.route_counter, marked.route.marks.len()), (2, 1, 1));
    assert_eq!((marked.undo_steps, marked.redo_steps), (1, 0));
    bench.desk.write(Write::Undo { flight: marked.id.clone(), counter: marked.route_counter });
    bench.run();
    assert_eq!((bench.flight().route.marks.len(), bench.flight().redo_steps), (0, 1));
    bench.desk.write(Write::Redo { flight: marked.id.clone(), counter: bench.flight().route_counter });
    bench.run();
    assert_eq!(bench.flight().route.marks.len(), 1);
    // Taking one mark away leaves the others.
    let other = Write::mark(&bench.flight(), &terminal, &good, Side::Sale, Some(5));
    bench.desk.write(other.expect("all marks known"));
    bench.run();
    let gone = Write::mark(&bench.flight(), &terminal, &good, Side::Purchase, None);
    bench.desk.write(gone.expect("all marks known"));
    bench.run();
    let left: Vec<_> = bench.flight().route.marks.iter().map(|m| (m.side, m.remaining)).collect();
    assert_eq!(left, [(Side::Sale, Some(5))]);

    let id = bench.flight().id.clone();
    bench.desk.write(Write::Finish { flight: id.clone(), counter: bench.flight().route_counter });
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Flight).expect("refusal").code, "TRADE_ROUTE_POSITION_INVALID");
    while !bench.flight().at_the_end() {
        bench.desk.step(true);
        bench.run();
    }
    assert!(Write::step(&bench.flight(), true).is_none(), "no step after the last stop");
    bench.desk.write(Write::Finish { flight: id, counter: bench.flight().route_counter });
    bench.run();
    assert_eq!(bench.desk.flight().map(|(f, _)| f.is_none()), Some(true));
    let flown = &bench.desk.flown().expect("history")[0];
    assert_eq!((flown.outcome.as_str(), flown.stop_reached), ("FINISHED", Some(3)));
    let entry = flown.id.clone();
    bench.desk.write(Write::DeleteFlown { id: entry });
    bench.run();
    assert_eq!(bench.desk.flown().map(<[_]>::len), Some(0));
}

/// The tick carries only what differs from the plan.
#[test]
fn a_tick_sends_only_what_differs() {
    let mut bench = bench();
    bench.fly();
    let job = bench.flight().jobs[0].clone();
    let path = format!("/trade-routes/flight/loading-jobs/{}", job.id);
    bench.desk.tick(&job, true, job.planned_scu, job.planned_price);
    bench.run();
    let body = &bench.sent(&path)[0];
    assert!(body.get("actualScu").is_none() && body.get("actualPrice").is_none());
    let job = bench.flight().jobs[0].clone();
    bench.desk.tick(&job, false, Some(3), None);
    bench.run();
    assert!(bench.sent(&path)[1].get("actualScu").is_none(), "taking a tick back names no quantity");
    let job = bench.flight().jobs[0].clone();
    bench.desk.tick(&job, true, Some(0), None);
    bench.run();
    assert_eq!(number(&bench.sent(&path)[2], "actualScu"), 0, "nought says the trade did not happen");
    assert_eq!(bench.flight().route_counter, 1, "the rest is planned anew");
}

/// Another device moved the convoy: the stale counter moves nothing and the flight is read again.
#[test]
fn a_step_on_another_device_is_not_overwritten() {
    let mut bench = bench();
    bench.fly();
    bench.double.trade(|t| t.step_elsewhere());
    let stale = bench.flight();
    bench.desk.write(Write::Step { flight: stale.id.clone(), from: 0, to: 0, counter: stale.step_counter });
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Flight).expect("refusal").code, "VERSION_CONFLICT");
    assert_eq!((bench.flight().step, bench.flight().step_counter), (1, 1));
    // The tick at the old stop: its own counter is right, the place is not.
    bench.desk.tick(&stale.jobs[0], true, None, None);
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Flight).expect("refusal").code, "TRADE_ROUTE_POSITION_INVALID");
}

/// The answer to a start is lost: the same start id and the same key go again, and one flight flies.
#[test]
fn a_start_is_repeated_under_its_start_id() {
    let mut bench = bench();
    bench.search();
    bench.double.fail("/trade-routes/flight", 503, "SERVICE_UNAVAILABLE", None, 2);
    bench.desk.fly(0);
    bench.run();
    assert!(bench.desk.flight().is_none(), "nothing is confirmed");
    bench.desk.look(Part::Flight);
    bench.run();
    assert!(bench.desk.start_unclear());
    bench.double.lose_next_answer("/trade-routes/flight");
    bench.desk.fly_again();
    bench.run();
    assert!(!bench.desk.start_unclear(), "the flight read again answers it");
    bench.desk.fly(0);
    bench.run();
    let starts = bench.sent("/trade-routes/flight");
    let ids: Vec<&str> = starts.iter().map(|b| field(b, "startId")).collect();
    assert!(!ids.is_empty() && ids.iter().all(|i| *i == ids[0]), "{ids:?}");
    assert_eq!(bench.double.seen().iter().filter(|s| s.contains("(replay)")).count(), 1, "under the same key");
    assert_eq!(bench.desk.refusal(Part::Flight), None);
}

/// A refusal does not end the wish: its start id stays, the key is a new one.
#[test]
fn a_refused_start_keeps_its_start_id_and_takes_a_new_key() {
    let mut bench = bench();
    bench.search();
    let job = bench.desk.search().expect("job").id.clone();
    let first = Held::start(&[], &job, 0);
    for code in ["TRADE_ROUTE_FLIGHT_RUNNING", "TRADE_ROUTE_JOB_EXPIRED", "TRADE_ROUTE_BASE_NOT_USABLE"] {
        let after = first.clone().after(&ApiError::new(code, 409)).expect("the wish stays");
        assert!(after.write == first.write && after.key != first.key && !after.unclear, "{code}");
        let next = Held::start(std::slice::from_ref(&after), &job, 0);
        assert!(next == after, "the same route goes on with it");
        assert!(Held::start(&[after], &job, 1).write != first.write, "another route is another wish");
    }
    for error in [ApiError::network("timeout"), ApiError::new("IDEMPOTENCY_IN_PROGRESS", 409), ApiError::new("X", 502)]
    {
        let after = first.clone().after(&error).expect("the wish stays");
        assert!(after.write == first.write && after.key == first.key && after.unclear, "{}", error.code);
    }
    assert!(first.after(&ApiError::new("TRADE_ROUTE_FLIGHT_START_USED", 409)).is_none(), "used up");

    // With the stand-in, which keeps refusals under their key: the old key would bring the old refusal.
    bench.desk.fly(7);
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Flight).expect("refusal").code, "TRADE_ROUTE_BASE_NOT_USABLE");
    bench.desk.fly(7);
    bench.run();
    let sent = bench.sent("/trade-routes/flight");
    assert_eq!(sent.len(), 2, "not answered from the key");
    assert_eq!(field(&sent[0], "startId"), field(&sent[1], "startId"));
}

/// Every repeat of the same start goes under its first start id: also with another route tried in between, after the
/// connection came back, and after the program was started anew.
#[test]
fn a_start_id_outlives_other_starts_and_the_program() {
    let mut bench = bench();
    bench.search();
    bench.desk.look(Part::Flight);
    bench.run();
    for route in [7, 8, 7] {
        bench.desk.fly(route);
        bench.run();
    }
    bench.desk.close();
    bench.enter();
    bench.run();
    bench.search();
    let job = bench.desk.search().expect("job").id.clone();
    bench.desk.fly(0);
    let task = bench.desk.next(bench.now).expect("the start");
    let kept = bench.desk.to_keep().expect("kept before it goes out").expect("open");
    let (_, starts) = api::write::parse_open(&kept);
    let id = |held: &Held| match &held.write {
        Write::Start { start_id, .. } => start_id.clone(),
        _ => panic!("no start"),
    };
    assert_eq!(starts.len(), 3);
    assert!(starts[2].unclear, "it is open until an answer says otherwise");
    // Nothing arrived, and the program ends.
    drop(task);
    bench.desk = Desk::default();
    bench.enter();
    bench.desk.restore(Some(kept));
    bench.desk.look(Part::Flight);
    bench.run();
    assert!(bench.desk.start_unclear());
    bench.desk.fly_again();
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Flight), None);
    assert!(bench.desk.flight().is_some_and(|(flight, _)| flight.is_some()));
    let sent = bench.sent("/trade-routes/flight");
    let ids: Vec<&str> = sent.iter().map(|b| field(b, "startId")).collect();
    assert_eq!(ids.len(), 4);
    assert!(ids[0] == ids[2] && ids[0] != ids[1], "{ids:?}");
    assert_eq!(ids[3], id(&starts[2]));
    assert_eq!(field(&sent[3], "jobId"), job);
}

/// A flight that runs is never replaced, it is shown.
#[test]
fn a_running_flight_is_shown_instead() {
    let mut bench = bench();
    bench.fly();
    let running = bench.flight().id.clone();
    bench.search();
    bench.desk.fly(1);
    bench.run();
    assert_eq!(bench.desk.refusal(Part::Flight).expect("refusal").code, "TRADE_ROUTE_FLIGHT_RUNNING");
    assert_eq!(bench.flight().id, running);
}

/// Without a fresh answer the flight held is not shown as the current one; an unchanged one costs an empty answer.
#[test]
fn a_flight_is_shown_only_when_confirmed() {
    let mut bench = bench();
    bench.fly();
    bench.desk.look(Part::Flight);
    assert!(bench.desk.flight().is_none());
    bench.run();
    let first = bench.flight();
    bench.desk.look(Part::Flight);
    bench.run();
    assert!(Arc::ptr_eq(&first, &bench.flight()), "304: the one held");
    bench.double.fail("/trade-routes/flight", 503, "SERVICE_UNAVAILABLE", None, 2);
    bench.desk.look(Part::Flight);
    bench.run();
    assert!(bench.desk.flight().is_none());
}

// ------------------------------------------------------------ ratings

#[test]
fn reports_are_read_sent_and_deleted() {
    let mut bench = bench();
    bench.desk.look(Part::Ratings);
    bench.run();
    let ratings = bench.desk.ratings().expect("ratings");
    assert_eq!((ratings.places.len(), ratings.terminals[0].availability.len()), (2, 1));
    let catalog = bench.desk.catalog().expect("catalog").clone();
    let report = |value: i64| Write::Report {
        scale: Scale::Availability,
        terminal: catalog.terminals[0].bt.clone(),
        goods: Some((catalog.commodities[0].bt.clone(), Side::Purchase)),
        value,
    };
    bench.desk.write(report(50));
    bench.run();
    bench.desk.write(report(0));
    bench.run();
    bench.desk.write(Write::Report {
        scale: Scale::Danger,
        terminal: catalog.terminals[0].bt.clone(),
        goods: None,
        value: 2,
    });
    bench.run();
    let mine = bench.desk.mine().expect("own").to_vec();
    assert_eq!(mine.len(), 2, "the second of a day replaces the first");
    assert_eq!((mine[0].scale, mine[0].value, mine[0].about.as_str()), (Some(Scale::Danger), Some(2), "Baijini Point"));
    assert_eq!(
        (mine[1].scale, mine[1].value, mine[1].side),
        (Some(Scale::Availability), Some(0), Some(Side::Purchase))
    );
    bench.desk.write(Write::DeleteReport { id: mine[0].id.clone() });
    bench.run();
    assert_eq!(bench.desk.mine().map(<[_]>::len), Some(1));

    // An older aggregate is not kept when the next read fails.
    bench.double.fail("/trade-routes/stop-ratings", 503, "SERVICE_UNAVAILABLE", None, 2);
    bench.desk.look(Part::Ratings);
    bench.run();
    assert!(bench.desk.ratings().is_none());
}

// ------------------------------------------------------------ texts, logs, contract

#[test]
fn every_code_has_words_and_a_new_one_is_called_unknown() {
    let table =
        std::fs::read_to_string(contract::root().join("fehlercodes-handelsrouten.md")).expect("the table of the codes");
    let codes: Vec<&str> =
        table.lines().filter_map(|l| l.strip_prefix("| `TRADE_ROUTE")).filter_map(|l| l.split('`').next()).collect();
    assert!(codes.len() >= 34, "{}", codes.len());
    for lang in [Lang::De, Lang::En] {
        for tail in &codes {
            let code = format!("TRADE_ROUTE{tail}");
            let key = texts::error_key(&code).unwrap_or_else(|| panic!("no text for {code}"));
            assert_ne!(versekit_core::language::t_in(lang, key), key);
        }
    }
    assert!(texts::error_text("TRADE_ROUTE_GANZ_NEU").contains("TRADE_ROUTE_GANZ_NEU"));
    let unknown = texts::kind("MOON_BASE");
    assert_eq!(unknown, texts::status("PAUSED"));
    assert_eq!(unknown, texts::loading("TRACTOR"));
    assert_eq!(texts::reasons(&["NO_PATH".into(), "NO_TUNNEL".into(), "NEU".into()]).lines().count(), 2);
    for code in ["TRADE_ROUTE_DAILY_CAP", "TRADE_ROUTE_BUDGET_EXCEEDED"] {
        assert_eq!(ApiError::new(code, 429).action(), Action::Retry);
    }
}

/// A refusal keeps the place of a wrong reference and the systems out of reach, and nothing else of the answer.
#[test]
fn a_refusal_keeps_only_what_the_page_names() {
    let mut bench = bench();
    bench.desk.start_search(Wish { ships: vec![Ship::of_type("weg", 1)], ..Wish::default() });
    bench.run();
    let refusal = bench.desk.refusal(Part::Search).expect("refusal").clone();
    assert_eq!(refusal.pointer.as_deref(), Some("/ships/0/shipType"));
    assert_eq!(bench.asked("GET /trade-routes/catalog"), 2, "the catalog is read again");
    let mut error = ApiError::new("TRADE_ROUTE_SYSTEM_UNREACHABLE", 400);
    error.path = "POST /trade-routes/saved-routes/geheim/label".into();
    error.problem =
        vec![("detail".into(), Value::str("Geheim")), ("starSystems".into(), Value::Array(vec![Value::str("Nyx")]))];
    let quiet = api::quiet(&error);
    assert_eq!(quiet.path, "POST /trade-routes/saved-routes/{id}/label");
    assert_eq!(quiet.problem.len(), 1);
}

/// Names, notes and share codes travel in bodies only: no address and no line of the log carries one.
#[test]
fn no_name_and_no_code_leaves_the_bodies() {
    let mut bench = bench();
    bench.search();
    bench.desk.look(Part::Saved);
    bench.run();
    bench.double.fail("/trade-routes/saved-routes", 400, "SCHEMA_INVALID", None, 1);
    bench.desk.save(0, "Schmuggelpfad", "Treffpunkt Mitternacht");
    bench.run();
    bench.desk.reload(Part::Saved);
    bench.desk.save(0, "Schmuggelpfad", "Treffpunkt Mitternacht");
    bench.run();
    bench.double.fail("/trade-routes/jobs/open-shared", 404, "TRADE_ROUTE_SHARE_NOT_FOUND", None, 1);
    bench.desk.open_shared(SHARE_CODE);
    bench.run();
    let id = bench.desk.saved().expect("list")[0].id.clone();
    bench.double.fail("/trade-routes/saved-routes/", 409, "VERSION_CONFLICT", None, 1);
    bench.desk.write(Write::Label { id: id.clone(), name: "Schmuggelpfad 2".into(), note: String::new(), version: 9 });
    bench.run();
    let logged = LOGGED.lock().expect("log").join("\n");
    assert!(logged.contains("trade_routes.start") && logged.contains("trade_routes.write"), "{logged}");
    for secret in ["Schmuggelpfad", "Mitternacht", SHARE_CODE, "Detail-Geheimnis", "korrelation-geheim", &id] {
        assert!(!logged.contains(secret), "{secret} in the log");
    }
    for address in bench.double.seen() {
        for secret in ["Schmuggelpfad", "Mitternacht", SHARE_CODE] {
            assert!(!address.contains(secret), "{address}");
        }
    }
}

/// Everything VerseKit sends and everything the stand-in answers fits the schemas of the contract.
#[test]
fn both_sides_fit_the_contract() {
    let contract = Contract::load();
    let check = |name: &str, value: &Value| {
        let (file, part) = name.split_once("--").unwrap_or((name, ""));
        let file = format!("{file}.schema.json");
        let whole = contract.schemas.get(&file).unwrap_or_else(|| panic!("no schema {file}"));
        let schema = if part.is_empty() { whole } else { pointed(whole, &format!("$defs/{part}")) };
        if let Some(why) = contract.check(&file, schema, value, "") {
            panic!("{name}: {why}");
        }
    };
    let mut bench = bench();
    let catalog = bench.desk.catalog().expect("catalog").clone();
    let id = |n: usize| catalog.terminals[n].bt.clone();
    let everything = Wish {
        ships: vec![
            Ship {
                hull: Hull::Type { bt: catalog.ships[0].bt.clone(), count: 2 },
                drive: Some(catalog.drives[0].bt.clone()),
                reserved_scu: Some(10),
                capital: Some(500_000),
            },
            Ship { hull: Hull::Hangar(id(0)), drive: None, reserved_scu: None, capital: None },
        ],
        max_stops: Some(5),
        start: Some(id(3)),
        end: Some(id(3)),
        objective: Some(Objective::MaxProfit { minutes: Some(90) }),
        systems: vec![catalog.systems[0].bt.clone()],
        kinds: vec!["CITY".into()],
        loading: vec!["AUTO_LOAD".into()],
        forced: vec![id(0)],
        excluded: vec![id(4)],
        categories: vec![catalog.categories[0].bt.clone()],
        goods: vec![catalog.commodities[0].bt.clone()],
        goods_excluded: vec![catalog.commodities[1].bt.clone()],
        max_danger: Some(3.5),
        max_bugs: Some(4.0),
        min_availability: Some(50),
        avoided_connections: vec![[catalog.systems[0].bt.clone(), catalog.systems[1].bt.clone()]],
        avoided_systems: vec![catalog.systems[1].bt.clone()],
        runs: 3,
        times: Some(StopTimes::default()),
        ..Wish::default()
    };
    let round = Wish { round_trip: true, objective: Some(Objective::Fastest { profit: 1 }), ..everything.clone() };
    let hour =
        Wish { objective: Some(Objective::PerHour), ..Wish { ships: everything.ships.clone(), ..Wish::default() } };
    for wish in [&everything, &round, &hour] {
        check("trade-route-request", &wish::body(wish));
    }
    bench.search();
    bench.desk.look(Part::Saved);
    bench.desk.save(0, "Runde", "");
    bench.run();
    bench.desk.save(1, "Zweite", "Notiz");
    bench.run();
    let saved = bench.desk.saved().expect("list").to_vec();
    let job = bench.desk.search().expect("job").id.clone();
    bench.desk.write(Write::Label { id: saved[0].id.clone(), name: "N".into(), note: String::new(), version: 0 });
    bench.desk.write(Write::Content { id: saved[0].id.clone(), job, route: 1, version: 0 });
    bench.desk.write(Write::DeleteSaved { id: saved[1].id.clone(), version: 0 });
    bench.desk.fly(0);
    bench.run();
    let first = bench.flight().jobs[0].clone();
    bench.desk.tick(&first, true, Some(100), Some(2400));
    bench.run();
    let stop = bench.flight().route.stops[0].clone();
    let mark = Write::mark(&bench.flight(), &stop.terminal.bt, &stop.trades[0].commodity.bt, Side::Purchase, Some(0));
    bench.desk.write(mark.expect("all marks known"));
    bench.desk.step(true);
    bench.run();
    check("trade-route-flight", &bench.double.trade(|t| t.flight().cloned()).expect("a flight"));
    let flight = bench.flight();
    bench.desk.write(Write::Undo { flight: flight.id.clone(), counter: flight.route_counter });
    bench.run();
    bench.desk.write(Write::Abandon { flight: flight.id.clone(), counter: bench.flight().route_counter });
    for scale in Scale::ALL {
        let goods = Some((catalog.commodities[2].bt.clone(), Side::Sale));
        bench.desk.write(Write::Report { scale, terminal: id(0), goods, value: scale.values()[0] });
    }
    bench.run();
    bench.desk.open_saved(&saved[0].id);
    bench.finish_search();
    bench.desk.open_shared(SHARE_CODE);
    bench.finish_search();

    let mut checked = 0;
    for (route, body) in bench.double.bodies() {
        let schema = match route.trim_start_matches("/trade-routes") {
            "/jobs/search" => "trade-route-request",
            "/jobs/open-saved" => "trade-route-open--saved",
            "/jobs/open-shared" => "trade-route-open--shared",
            "/saved-routes" => "saved-trade-route-write--create",
            r if r.starts_with("/saved-routes/") && r.ends_with("/label") => "saved-trade-route-write--label",
            r if r.starts_with("/saved-routes/") && r.ends_with("/content") => "saved-trade-route-write--content",
            r if r.starts_with("/saved-routes/") => "saved-trade-route-write--delete",
            "/flight" => "trade-route-flight-write--start",
            "/flight/position" => "trade-route-flight-write--position",
            "/flight/marks" => "trade-route-flight-write--marks",
            r if r.starts_with("/flight/loading-jobs/") => "trade-route-flight-write--tick",
            r if r.starts_with("/flight/") => "trade-route-flight-write--counter",
            "/stop-ratings/reports" => "stop-rating-write--report",
            other => panic!("no schema for {other}"),
        };
        check(schema, &body);
        checked += 1;
    }
    assert!(checked >= 15, "{checked}");

    let read = |path: &str| Value::Object(bench.conn.request("GET", path, None, &[], None).expect(path));
    check("trade-route-catalog", &read(api::CATALOG));
    check("trade-route-settings", &read(api::TIMES));
    check("saved-trade-route-list", &read(api::SAVED));
    check("saved-trade-route", &read(&format!("{}/{}", api::SAVED, saved[0].id)));
    check("trade-route-flight-history", &read(api::HISTORY));
    check("stop-ratings", &read(api::RATINGS));
    check("stop-rating-reports", &read(api::MINE));
    let job = bench.desk.search().expect("job").id.clone();
    check("trade-route-job", &read(&format!("{}/{job}", api::JOBS)));
}

/// The examples of the contract are read as what they say.
#[test]
fn the_examples_of_the_contract_are_read() {
    let example = |path: &str| contract::read(&contract::root().join("beispiele").join(path));
    let job = api::model::RouteJob::parse(&example("trade-route-job/valid/completed.json"));
    let route: &Route = &job.result.as_ref().expect("result").routes[0];
    assert_eq!((route.profit, route.duration.seconds, route.duration.estimated), (Some(88_000), Some(2460), true));
    assert_eq!((route.profit_per_hour, route.runs_covered), (Some(128_780), None));
    assert_eq!(route.stops[0].danger.map(|d| (d.value, d.members)), Some((2.0, Some(4))));
    assert_eq!((route.stops[0].auto_load_fee, route.stops[0].bugs), (Some(1200), None));
    assert_eq!(job.ships.len(), 2);
    let flight = Flight::parse(&example("trade-route-flight/valid/ticked.json"));
    assert_eq!((flight.jobs.len(), flight.jobs.iter().filter(|j| j.ticked()).count()), (4, 1));
    assert_eq!(
        (flight.states[0].cash, flight.aboard_value, flight.planned),
        (Some(30_000), Some(220_000), Some(88_000))
    );
    let candidates = api::model::RouteJob::parse(&example("trade-route-job/valid/candidates.json"));
    assert!(!candidates.usable(), "a list of candidates is no route");
}

/// The example with these words in place of others.
fn changed(path: &str, words: &[(&str, &str)]) -> Value {
    let path = contract::root().join("beispiele").join(path);
    let mut text = std::fs::read_to_string(&path).expect("example");
    for (old, new) in words {
        assert!(text.contains(old), "{old}");
        text = text.replace(old, new);
    }
    versekit_core::jsonio::loads(&text).expect("JSON")
}

/// A figure the Basetool does not give is unknown, never 0, and a side VerseKit does not know is kept as one.
#[test]
fn what_is_missing_or_new_stays_visible_as_unknown() {
    let away = |key: &str| (format!("\"{key}\":"), format!("\"{key}Anders\":"));
    let words: Vec<(String, String)> = ["profit", "capital", "revenue", "scu", "price", "loadingSeconds", "members"]
        .into_iter()
        .map(away)
        .chain([("\"PURCHASE\"".to_string(), "\"BARTER\"".to_string())])
        .collect();
    let words: Vec<(&str, &str)> = words.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let whole = api::model::RouteJob::parse(&changed("trade-route-job/valid/completed.json", &[]));
    let job = api::model::RouteJob::parse(&changed("trade-route-job/valid/completed.json", &words));
    let (whole, route) = (&whole.result.expect("result").routes[0], &job.result.expect("result").routes[0]);
    assert_eq!((route.profit, route.capital, route.revenue), (None, None, None));
    assert_eq!(route.profit_per_hour, Some(128_780), "what is there stays");
    assert_eq!(route.stops[0].trades.len(), whole.stops[0].trades.len(), "no trade is dropped");
    let trade = &route.stops[0].trades[0];
    assert_eq!((trade.side, trade.scu, trade.price), (Side::Unknown, None, None));
    assert_eq!((route.stops[0].loading, route.stops[0].danger.expect("danger").members), (None, None));

    let gone = [("\"earned\":", "\"e\":"), ("\"aboardValue\":", "\"a\":"), ("\"plannedPrice\":", "\"p\":")];
    let flight = Flight::parse(&changed("trade-route-flight/valid/ticked.json", &gone));
    assert_eq!((flight.earned, flight.aboard_value, flight.planned), (None, None, Some(88_000)));
    assert_eq!((flight.jobs.len(), flight.jobs[0].planned_price), (4, None));
    let odd = Flight::parse(&changed("trade-route-flight/valid/ticked.json", &[("\"PURCHASE\"", "\"BARTER\"")]));
    assert_eq!(odd.jobs.len(), 4, "no loading job is dropped");
    assert!(odd.jobs.iter().any(|j| j.side == Side::Unknown));
}

/// The marks go over as a whole: with one that VerseKit does not understand none is written, or that one would be
/// deleted over there.
#[test]
fn an_unknown_mark_is_never_deleted() {
    let mut bench = bench();
    bench.fly();
    let flight = bench.flight();
    let stop = flight.route.stops[1].clone();
    let (place, good) = (stop.terminal.bt.as_str(), stop.trades[0].commodity.bt.as_str());
    let with = |side: &str, rest: &str| {
        let mark = format!("{{\"terminalBt\": \"{place}\", \"commodityBt\": \"{good}\", \"side\": \"{side}\"{rest}}}");
        let route = versekit_core::jsonio::loads(&format!("{{\"marks\": [{mark}]}}")).expect("JSON");
        let mut flight = Flight::clone(&flight);
        flight.route.marks = Route::parse(&route).marks;
        assert_eq!(flight.route.marks.len(), 1, "it is there");
        flight
    };
    let known = with("SALE", ", \"remainingScu\": 3");
    let sent = Write::mark(&known, place, good, Side::Purchase, Some(0)).expect("written");
    assert!(matches!(&sent, Write::Marks { marks, .. } if marks.len() == 2), "the other one goes along");
    for odd in [with("BARTER", ", \"remainingScu\": 3"), with("SALE", "")] {
        for remaining in [Some(0), None] {
            assert!(Write::mark(&odd, place, good, Side::Purchase, remaining).is_none());
        }
    }
    assert!(Write::mark(&known, place, good, Side::Unknown, None).is_none(), "and none is taken away by that name");
}
