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

//! The three areas blueprints, stock and hangar of the sync against a stand-in
//! of the Basetool in memory (`ExchangeDouble`): the first sync, the steady
//! state, removals on one side, conflicts and their decisions, a held mass
//! change, maintenance and refused tokens. Everything is written into throwaway
//! folders; nothing reaches the net.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use versekit_core::account_stock::AccountStock;
use versekit_core::basetool::blueprint_area::{BlueprintArea, FileBlueprintHost};
use versekit_core::basetool::connection::system_clock;
use versekit_core::basetool::decisions;
use versekit_core::basetool::exchange_double::{CONFIRM_URL, ExchangeDouble};
use versekit_core::basetool::feed::Sent;
use versekit_core::basetool::loaners::{
    LoanerChange, ROUTE_LOANER_CHANGES, change as change_loaner, loaner_op, read_matrix, send_loaner_changes,
};
use versekit_core::basetool::orgunits::OrgUnitsArea;
use versekit_core::basetool::scopes::{
    ROUTE_BLUEPRINTS, ROUTE_SHIPS, ROUTE_STOCK, SETTING_BLUEPRINTS, SETTING_SHIPS, SETTING_STOCK,
};
use versekit_core::basetool::ship_area::ShipArea;
use versekit_core::basetool::stock_area::StockArea;
use versekit_core::basetool::sync::{Phase, Setup, SyncHandle};
use versekit_core::collection::{self, Collection, NoCatalog, NoExports};
use versekit_core::jsonio::{Map, Value, map_set};
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::logscan::Identity;
use versekit_core::paths::{Host, Paths};
use versekit_core::phrases::{BackRoute, NoArchive};
use versekit_core::pypath::Flavor;

struct Bench {
    dir: String,
    paths: Arc<Paths>,
    double: Arc<ExchangeDouble>,
    sync: SyncHandle,
    /// Seconds the clock of the sync runs ahead.
    skew: Arc<AtomicU64>,
}

fn bench(name: &str, switches: &[&str]) -> Bench {
    bench_with_names(name, switches, None)
}

fn bench_with_names(name: &str, switches: &[&str], on_names: Option<Arc<dyn Fn() + Send + Sync>>) -> Bench {
    build(name, switches, on_names, None)
}

/// A bench with the write guard of a test on (`VERSEKIT_BASETOOL_WRITE_MAX`): `max` changes for the whole run of
/// the bench.
fn guarded(name: &str, switches: &[&str], max: u32) -> Bench {
    build(name, switches, None, Some(max))
}

fn build(name: &str, switches: &[&str], on_names: Option<Arc<dyn Fn() + Send + Sync>>, guard: Option<u32>) -> Bench {
    let dir = std::env::temp_dir().join(format!("versekit-areas-{}-{name}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");
    let data = dir.to_string_lossy().replace('\\', "/");
    // An empty game folder of its own: the logs of the machine must not be read by a test.
    let game = format!("{data}/Spiel");
    std::fs::create_dir_all(&game).expect("game folder");
    let host = Host::new(
        Flavor::native(),
        &[(versekit_core::envvars::ENV_HOME, &data), (versekit_core::paths::ENV_INSTALL_DIR, &game)],
        &data,
    );
    let paths = Arc::new(Paths::new(host));
    for switch in switches {
        assert!(paths.set_setting(switch, Value::Bool(true)));
    }
    let double = Arc::new(ExchangeDouble::new());
    let skew = Arc::new(AtomicU64::new(0));
    let sync = sync_for(&paths, &double, &skew, on_names, guard);
    Bench { dir: data, paths, double, sync, skew }
}

/// The moment the clocks of all benches start at: the real time, taken once for the whole run.
fn start_time() -> f64 {
    static START: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *START.get_or_init(|| system_clock()())
}

/// A sync over the files of `paths` and the stand-in, as the program makes it at its start.
fn sync_for(
    paths: &Arc<Paths>,
    double: &Arc<ExchangeDouble>,
    skew: &Arc<AtomicU64>,
    on_names: Option<Arc<dyn Fn() + Send + Sync>>,
    guard: Option<u32>,
) -> SyncHandle {
    let units = OrgUnitsArea::default();
    let host = Arc::new(FileBlueprintHost::new(paths.clone(), Arc::new(NoCatalog)));
    let clock: versekit_core::basetool::connection::Clock = {
        // A clock that stands still until the test sets it on (`later`): the time that really goes by while a
        // busy machine runs the test must not end a wait the test means to be still on.
        let (base, skew) = (start_time(), skew.clone());
        Arc::new(move || base + skew.load(Ordering::SeqCst) as f64)
    };
    let mut ships = ShipArea::new(units.units.clone());
    ships.on_names = on_names;
    SyncHandle::without_worker(Setup {
        conn: Arc::new(double.connection(clock.clone()).with_write_guard(guard)),
        paths: paths.clone(),
        clock,
        version: "5.0.0".into(),
        own_account: Arc::new(|| Some("PlayerOne".to_string())),
        waker: Arc::new(|| {}),
        areas: vec![Box::new(BlueprintArea::new(host)), Box::new(StockArea), Box::new(units.clone()), Box::new(ships)],
    })
}

impl Bench {
    /// The program starts anew over the same files: only what the state holds is known.
    fn restart(&mut self) {
        self.sync = sync_for(&self.paths, &self.double, &self.skew, None, None);
    }

    /// The clock runs `seconds` further.
    fn later(&self, seconds: u64) {
        self.skew.fetch_add(seconds, Ordering::SeqCst);
    }

    /// How many change sets came in on `route`, accepted or not.
    fn posts(&self, route: &str) -> usize {
        self.double.seen().iter().filter(|line| line.starts_with(&format!("POST {route}"))).count()
    }
    fn pass(&self) {
        self.sync.pass_now().expect("a pass");
    }

    fn state(&self) -> Map {
        self.sync.state().expect("a state")
    }

    fn counts(&self, area: &str) -> Map {
        let status = self.sync.status().get().1.expect("status");
        match status.counts.iter().find(|(k, _)| k == area).map(|(_, v)| v) {
            Some(Value::Object(counts)) => counts.clone(),
            other => panic!("no counts for {area}: {other:?}"),
        }
    }

    /// The collection as the program keeps it.
    fn with_collection<R>(&self, work: impl FnOnce(&Collection) -> R) -> R {
        let names = BackRoute { paths: &self.paths, archive: &NoArchive };
        let collection = Collection {
            paths: &self.paths,
            catalog: &NoCatalog,
            names: &names,
            exports: &NoExports,
            clock: collection::now_text,
        };
        work(&collection)
    }

    fn add_local(&self, name: &str, source: &str) {
        self.with_collection(|c| {
            let mut data = c.load();
            c.add(&mut data, name, source, None);
            assert!(c.save(&mut data));
        });
    }

    fn remove_local(&self, name: &str) {
        self.with_collection(|c| {
            let mut data = c.load();
            assert!(collection::remove(&mut data, name));
            assert!(c.save(&mut data));
        });
    }

    /// An entry of the collection under a key of its own, as an older version wrote it.
    fn add_local_under(&self, key: &str, name: &str, source: &str) {
        self.with_collection(|c| {
            let mut data = c.load();
            let entry = Value::Object(vec![
                ("name".into(), Value::str(name)),
                ("quelle".into(), Value::str(source)),
                ("zeit".into(), Value::str("2026-09-30 12:00:00")),
            ]);
            match data.iter_mut().find(|(k, _)| k == "bauplaene") {
                Some((_, Value::Object(blueprints))) => map_set(blueprints, key, entry),
                _ => map_set(&mut data, "bauplaene", Value::Object(vec![(key.to_string(), entry)])),
            }
            assert!(c.save(&mut data));
        });
    }

    fn local_names(&self) -> Vec<String> {
        let mut names = self.with_collection(|c| collection::names(&c.load()));
        names.sort();
        names
    }

    fn local_source(&self, name: &str) -> Option<String> {
        self.with_collection(|c| {
            let data = c.load();
            collection::blueprints(&data)
                .iter()
                .find(|(k, _)| *k == versekit_core::paths::name_key(name))
                .and_then(|(_, entry)| entry.get("quelle").and_then(Value::as_str).map(str::to_string))
        })
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn count(counts: &Map, name: &str) -> i64 {
    match counts.iter().find(|(k, _)| k == name).map(|(_, v)| v) {
        Some(Value::Int(n)) => n.parse().unwrap_or(-1),
        other => panic!("{name}: {other:?}"),
    }
}

fn text_list(state: &Map, key: &str) -> Vec<String> {
    match state.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

fn object_keys(state: &Map, key: &str) -> Vec<String> {
    match state.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(Value::Object(items)) => items.iter().map(|(k, _)| k.clone()).collect(),
        _ => Vec::new(),
    }
}

fn blueprint_key(name: &str) -> String {
    versekit_core::paths::name_key(name)
}

fn sent(double: &ExchangeDouble, route: &str) -> usize {
    double.ops_sent(route).iter().map(Vec::len).sum()
}

// ------------------------------------------------------------- blueprints

#[test]
fn the_first_sync_adds_in_both_directions_and_the_next_has_nothing_to_do() {
    let b = bench("bp-first", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.add_local("Bastion Helm", "log");
    b.double.add_blueprint("Bastion Helm", false, Some("2026-10-21T12:00:00Z"));
    b.double.add_blueprint("Corsair Legs", false, Some("2026-10-20T08:30:00Z"));
    b.pass();
    // The one only here goes out, the one only there comes in as "basetool".
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle", "Bastion Helm", "Corsair Legs"]);
    assert_eq!(b.local_names(), ["Aether Rifle", "Bastion Helm", "Corsair Legs"]);
    assert_eq!(b.local_source("Corsair Legs").as_deref(), Some("basetool"));
    assert_eq!(b.local_source("Bastion Helm").as_deref(), Some("log"), "what the log proves stays a log find");
    let counts = b.counts("blueprints");
    assert_eq!((count(&counts, "added"), count(&counts, "local_added"), count(&counts, "removed")), (1, 1, 0));
    let ops = &b.double.ops_sent(ROUTE_BLUEPRINTS)[0];
    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0].get("ref").and_then(|r| r.get("bt")).and_then(Value::as_str), Some("bt-aether-rifle"));
    assert_eq!(ops[0].get("provenance").and_then(|p| p.get("source")).and_then(Value::as_str), Some("manual"));
    assert_eq!(ops[0].get("op").and_then(Value::as_str), Some("add"));
    // The state knows the links and the stand.
    let state = b.state();
    assert_eq!(object_keys(&state, "links").len(), 3);
    assert_eq!(object_keys(&state, "baseline").len(), 3);
    assert!(object_keys(&state, "conflicts").is_empty());
    // Again: nothing goes out, nothing changes.
    let before = b.double.bodies().len();
    b.pass();
    assert_eq!(b.double.bodies().len(), before, "a steady state sends nothing");
    let counts = b.counts("blueprints");
    assert_eq!((count(&counts, "added"), count(&counts, "local_added")), (0, 0));
}

#[test]
fn what_is_removed_in_the_browser_is_a_conflict_and_comes_back_only_with_consent() {
    let b = bench("bp-conflict", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    b.double.remove_blueprint_elsewhere("Aether Rifle");
    let sent_before = sent(&b.double, ROUTE_BLUEPRINTS);
    b.pass();
    // Not sent again: it is a conflict for the player.
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before);
    assert_eq!(object_keys(&b.state(), "conflicts"), [blueprint_key("Aether Rifle")]);
    assert_eq!(b.local_names(), ["Aether Rifle"], "it stays here, the game log proves it");
    b.pass();
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before, "and it stays unsent from pass to pass");
    // The player says: bring it back.
    assert!(b.sync.decide(decisions::override_conflicts(vec![blueprint_key("Aether Rifle")])));
    b.pass();
    let ops = b.double.ops_sent(ROUTE_BLUEPRINTS);
    let last = ops.last().expect("a send").first().expect("an op");
    assert_eq!(last.get("override"), Some(&Value::Bool(true)));
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    assert!(object_keys(&b.state(), "conflicts").is_empty());
    assert!(text_list(&b.state(), "overrides").is_empty(), "the release is used up");
}

#[test]
fn a_blueprint_removed_here_is_asked_about_and_removed_over_there_only_when_released() {
    let b = bench("bp-removed", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.add_local("Bastion Helm", "hand");
    b.pass();
    b.remove_local("Bastion Helm");
    b.pass();
    // Nothing is deleted because it is missing.
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle", "Bastion Helm"]);
    assert_eq!(object_keys(&b.state(), "local_removed"), [blueprint_key("Bastion Helm")]);
    // The player releases the removal.
    assert!(b.sync.decide(decisions::release_removals(vec![blueprint_key("Bastion Helm")])));
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    let state = b.state();
    assert!(text_list(&state, "pending_removals").is_empty());
    assert!(text_list(&state, "own_removed_keys").contains(&"bt-bastion-helm".to_string()));
    assert!(object_keys(&state, "local_removed").is_empty());
    assert_eq!(count(&b.counts("blueprints"), "removed"), 1);
    // Our own deletion mark is no conflict at the next pass.
    b.pass();
    assert!(object_keys(&b.state(), "conflicts").is_empty());
    assert_eq!(b.local_names(), ["Aether Rifle"]);
}

#[test]
fn a_blueprint_that_came_only_from_the_basetool_goes_when_it_is_removed_there() {
    let b = bench("bp-basetool-only", &[SETTING_BLUEPRINTS]);
    b.double.add_blueprint("Corsair Legs", false, None);
    b.pass();
    assert_eq!(b.local_source("Corsair Legs").as_deref(), Some("basetool"));
    b.double.remove_blueprint_elsewhere("Corsair Legs");
    b.pass();
    assert!(b.local_names().is_empty(), "no proof in the game: the removal counts here too");
    assert!(object_keys(&b.state(), "conflicts").is_empty());
    assert_eq!(count(&b.counts("blueprints"), "local_removed"), 1);
}

#[test]
fn start_blueprints_never_go_out_and_default_ones_are_never_removed_over_there() {
    let b = bench("bp-start", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "start");
    b.add_local("Bastion Helm", "hand");
    b.double.add_blueprint("Dust Gloves", true, None);
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Bastion Helm", "Dust Gloves"], "the start blueprint stays here");
    // Released for removal, but the Basetool gives it to everybody: it is not sent.
    b.remove_local("Dust Gloves");
    b.pass();
    assert_eq!(object_keys(&b.state(), "local_removed"), [blueprint_key("Dust Gloves")], "asked about");
    assert!(b.sync.decide(decisions::release_removals(vec![blueprint_key("Dust Gloves")])));
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Bastion Helm", "Dust Gloves"]);
    // Not even asked: the double would refuse the removal itself, so only the ops tell that the plan is right.
    let removals = b
        .double
        .ops_sent(ROUTE_BLUEPRINTS)
        .iter()
        .flatten()
        .filter(|op| op.get("op").and_then(Value::as_str) == Some("remove"))
        .count();
    assert_eq!(removals, 0, "a start blueprint is never sent for removal");
}

/// The five blueprints of issue 17: key of the collection, name of the collection, name of the Basetool, the GUID
/// the Basetool moved it onto.
const MOVED: [(&str, &str, &str, &str); 5] = [
    ("[civ-s3-a] kragen", "[CIV-S3-A] Kragen", "Kragen", "3c5a56d9-ff6e-426c-a0dd-6fe0d64037f7"),
    (
        "[e-s1] cf-117 bulldog 'hazard-zone' repeater",
        "[E-S1] CF-117 Bulldog \"Hazard-Zone\" Repeater",
        "CF-117 Bulldog \"Hazard-Zone\" Repeater",
        "b6560a92-d608-40d9-ba56-3207a71c0948",
    ),
    (
        "[e-s2] cf-227 badger 'hazard-zone' repeater",
        "[E-S2] CF-227 Badger \"Hazard-Zone\" Repeater",
        "CF-227 Badger \"Hazard-Zone\" Repeater",
        "43370d53-f207-4189-bc95-c5b98c8db0d0",
    ),
    (
        "[e-s3] cf-337 panther 'hazard-zone' repeater",
        "[E-S3] CF-337 Panther \"Hazard-Zone\" Repeater",
        "CF-337 Panther \"Hazard-Zone\" Repeater",
        "e4870a3c-b2f8-462b-8be2-dd04520551cf",
    ),
    ("[mil-s0-a] v60-26", "[MIL-S0-A] V60-26", "V60-26", "ad4f59d3-1fca-470a-bece-a14484e9ff61"),
];

/// A bench whose collection holds the five under their old keys, sent to the Basetool in a first pass under their
/// name keys.
fn moved_bench(name: &str) -> Bench {
    let b = bench(name, &[SETTING_BLUEPRINTS]);
    for (key, local, basetool, _) in MOVED {
        b.add_local_under(key, local, "log");
        b.double.name_blueprint(basetool, local);
    }
    b.pass();
    assert_eq!(count(&b.counts("blueprints"), "added"), 5);
    b
}

fn moved_keys() -> Vec<String> {
    MOVED.iter().map(|(key, ..)| (*key).to_string()).collect()
}

fn link_of(state: &Map, key: &str) -> Option<String> {
    match state.iter().find(|(k, _)| k == "links").map(|(_, v)| v) {
        Some(Value::Object(links)) => {
            links.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.as_str().map(String::from))
        }
        _ => None,
    }
}

#[test]
fn a_blueprint_the_basetool_moved_onto_its_guid_is_linked_anew_and_no_conflict() {
    let b = moved_bench("bp-moved");
    for (_, _, basetool, guid) in MOVED {
        b.double.move_blueprint_to_guid(basetool, guid);
    }
    let sent_before = sent(&b.double, ROUTE_BLUEPRINTS);
    b.pass();
    let state = b.state();
    let conflicts = object_keys(&state, "conflicts");
    assert!(conflicts.is_empty(), "a move is no removal: {conflicts:?}");
    for (key, _, _, guid) in MOVED {
        assert_eq!(link_of(&state, key).as_deref(), Some(guid), "{key}");
    }
    assert_eq!(count(&b.counts("blueprints"), "local_added"), 0, "the entries under the GUID are the old ones");
    assert_eq!(b.local_names().len(), 5, "no second entry: {:?}", b.local_names());
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before, "nothing to send");
    b.pass();
    assert!(object_keys(&b.state(), "conflicts").is_empty());
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before, "and the next pass has nothing to do");
}

/// The five as an installation before the fix holds them: a conflict each on the old name key. The entries the
/// Basetool sent under the GUID came in as second entries under the catalogue name (`kragen` beside
/// `[civ-s3-a] kragen`), as they did then.
fn stuck_bench(name: &str) -> Bench {
    let b = moved_bench(name);
    b.double.resolve_old_keys(true);
    for (_, _, basetool, guid) in MOVED {
        b.double.move_blueprint_to_guid(basetool, guid);
    }
    b.pass();
    let mut conflicts = object_keys(&b.state(), "conflicts");
    conflicts.sort();
    let mut keys = moved_keys();
    keys.sort();
    assert_eq!(conflicts, keys, "while the catalogue answers the old keys they stay conflicts");
    b
}

#[test]
fn bringing_back_what_the_basetool_already_has_links_it_anew() {
    let b = stuck_bench("bp-moved-override");
    let names = b.local_names();
    b.double.resolve_old_keys(false);
    assert!(b.sync.decide(decisions::override_conflicts(moved_keys())));
    b.pass();
    let ops = b.double.ops_sent(ROUTE_BLUEPRINTS);
    let last = ops.last().expect("a send");
    assert_eq!(last.len(), 5);
    assert!(last.iter().all(|op| op.get("override") == Some(&Value::Bool(true))));
    let state = b.state();
    let conflicts = object_keys(&state, "conflicts");
    assert!(conflicts.is_empty(), "the Basetool has them: {conflicts:?}");
    assert!(text_list(&state, "overrides").is_empty(), "the release is used up");
    for (key, _, _, guid) in MOVED {
        assert_eq!(link_of(&state, key).as_deref(), Some(guid), "{key}");
    }
    assert_eq!(b.local_names(), names, "nothing new in the collection");
}

#[test]
fn a_conflict_on_an_old_name_key_is_resolved_once_more_and_clears() {
    let b = stuck_bench("bp-moved-stuck");
    let names = b.local_names();
    b.double.resolve_old_keys(false);
    let sent_before = sent(&b.double, ROUTE_BLUEPRINTS);
    b.later(43_200);
    b.pass();
    let state = b.state();
    assert!(object_keys(&state, "conflicts").is_empty(), "{:?}", object_keys(&state, "conflicts"));
    for (key, _, _, guid) in MOVED {
        assert_eq!(link_of(&state, key).as_deref(), Some(guid), "{key}");
    }
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before, "nothing is sent for it");
    assert_eq!(b.local_names(), names, "nothing new in the collection");
}

/// An installation from before the GUID fix updates: its collection of version 3 holds each of the five twice
/// (`[civ-s3-a] kragen` from the log, `kragen` from the Basetool). Version 4 joins them, the sync takes the joined
/// keys over: nothing is asked, nothing is sent, nothing is removed.
#[test]
fn the_old_doubles_become_one_and_the_sync_asks_and_sends_nothing() {
    let b = stuck_bench("bp-doubles");
    assert_eq!(b.local_names().len(), 10, "each twice: {:?}", b.local_names());
    // The GUID fix links the old keys anew: both keys of each blueprint point at its GUID over there.
    b.double.resolve_old_keys(false);
    b.later(43_200);
    b.pass();
    for (key, _, _, guid) in MOVED {
        assert_eq!(link_of(&b.state(), key).as_deref(), Some(guid), "{key}");
    }
    let path = b.with_collection(|c| c.path());
    let text = std::fs::read_to_string(&path).expect("the collection");
    std::fs::write(&path, text.replace("\"version\": 4", "\"version\": 3")).expect("version 3");
    let sent_before = sent(&b.double, ROUTE_BLUEPRINTS);
    let over_there = b.double.blueprint_keys();
    b.pass();
    let names = b.local_names();
    assert_eq!(names.len(), 5, "{names:?}");
    let state = b.state();
    assert!(object_keys(&state, "conflicts").is_empty(), "{:?}", object_keys(&state, "conflicts"));
    assert!(object_keys(&state, "local_removed").is_empty(), "{:?}", object_keys(&state, "local_removed"));
    assert!(text_list(&state, "pending_removals").is_empty());
    for (key, local, _, guid) in MOVED {
        let fresh = blueprint_key(local);
        assert_ne!(fresh, key);
        assert_eq!(link_of(&state, &fresh).as_deref(), Some(guid), "{fresh}");
        assert_eq!(link_of(&state, key), None, "the old key is gone from the state");
        assert_eq!(b.local_source(local).as_deref(), Some("log"), "the proof of the game stays");
    }
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before, "nothing goes to the Basetool");
    assert_eq!(b.double.blueprint_keys(), over_there, "nothing is removed over there");
    b.pass();
    assert_eq!(b.local_names(), names, "a second pass changes nothing");
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), sent_before);
}

/// The blueprints of another account (`bestand-konten.json`) never go to the Basetool: only the collection of the
/// own account is the stand of the sync.
#[test]
fn the_blueprints_of_another_account_never_go_to_the_basetool() {
    let b = bench("bp-zweit", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "log");
    b.with_collection(|c| {
        let _lock = versekit_core::jsonio::lock_saves();
        let mut stock = AccountStock::load(&b.paths);
        let second = Identity { handle: Some("Zweitkonto".into()), id: Some("4711".into()) };
        assert!(stock.add(c, &second, "Ember Core", "log", None));
        assert!(stock.add(c, &second, "Forge Pack", "hand", None));
        stock.save(&b.paths).expect("the lists of the other accounts");
    });
    b.pass();
    b.pass();
    let names: Vec<String> = b
        .double
        .ops_sent(ROUTE_BLUEPRINTS)
        .iter()
        .flatten()
        .filter_map(|op| op.get("ref").and_then(|r| r.get("name")).and_then(Value::as_str).map(str::to_string))
        .collect();
    assert_eq!(names, ["Aether Rifle"], "only the own account goes out");
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    assert_eq!(b.local_names(), ["Aether Rifle"], "the collection stays the own account's");
}

#[test]
fn a_blueprint_with_a_guid_goes_out_under_its_guid() {
    let b = bench("bp-guid", &[SETTING_BLUEPRINTS]);
    let (key, local, basetool, guid) = MOVED[0];
    b.add_local_under(key, local, "hand");
    b.double.name_blueprint(basetool, local);
    b.double.move_blueprint_to_guid(basetool, guid);
    b.pass();
    let ops = b.double.ops_sent(ROUTE_BLUEPRINTS);
    let op = ops.first().and_then(|o| o.first()).expect("an add");
    let reference = op.get("ref").expect("a reference");
    assert_eq!(reference.get("guid").and_then(Value::as_str), Some(guid));
    assert_eq!(reference.get("bt"), None, "bt only where there is no guid");
    assert_eq!(b.double.blueprint_keys(), [guid]);
    assert_eq!(link_of(&b.state(), key).as_deref(), Some(guid));
}

/// Sets or lifts the read-only mark of a file (the write of the sync into it then fails on Windows).
#[cfg(windows)]
fn read_only(path: &str, on: bool) {
    let mut permissions = std::fs::metadata(path).expect("file").permissions();
    permissions.set_readonly(on);
    std::fs::set_permissions(path, permissions).expect("permissions");
}

#[cfg(windows)]
#[test]
fn a_collection_that_cannot_be_written_ends_the_pass_and_the_next_one_takes_the_blueprint_over() {
    let b = bench("bp-write", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.pass();
    let state_before = b.state();
    b.double.add_blueprint("Bastion Helm", false, Some("2026-10-21T12:00:00Z"));
    let file = b.paths.app_file(versekit_core::collection::FILE_NAME);
    let marked = file.clone();
    // The player's collection is locked just before the pass reads the stand over there.
    b.double.on_next_request("/me/blueprints", move || read_only(&marked, true));
    assert!(b.sync.pass_now().is_err(), "the write failed, the pass ends");
    read_only(&file, false);
    assert_eq!(b.local_names(), ["Aether Rifle"], "nothing was taken over");
    assert_eq!(b.state(), state_before, "the state of the failed pass is thrown away");
    b.pass();
    assert_eq!(b.local_names(), ["Aether Rifle", "Bastion Helm"], "the next pass takes it over");
}

#[test]
fn an_expired_cursor_takes_the_stand_anew_and_counts_what_is_missing_as_removed_elsewhere() {
    let b = bench("bp-expired", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.double.add_blueprint("Bastion Helm", false, None);
    b.pass();
    b.double.remove_blueprint_elsewhere("Aether Rifle");
    b.double.expire_cursor();
    b.pass();
    // No first sync: the last stand is compared with the new one.
    assert_eq!(object_keys(&b.state(), "conflicts"), [blueprint_key("Aether Rifle")]);
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), 1, "only the first send exists");
}

#[test]
fn a_held_mass_change_waits_for_the_browser_and_goes_out_after_the_release() {
    let b = bench("bp-held", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.double.hold_next(ROUTE_BLUEPRINTS);
    b.pass();
    assert_eq!(count(&b.counts("blueprints"), "paused"), 1);
    assert_eq!(b.double.blueprint_names(), Vec::<String>::new(), "nothing was taken");
    assert_eq!(b.sync.confirm_link(ROUTE_BLUEPRINTS).as_deref(), Some(CONFIRM_URL));
    // While it is held nothing goes out again.
    let tries = b.double.ops_sent(ROUTE_BLUEPRINTS).len();
    b.pass();
    assert_eq!(b.double.ops_sent(ROUTE_BLUEPRINTS).len(), tries);
    assert_eq!(count(&b.counts("blueprints"), "paused"), 1);
    // After the time is over the same set does not go out by itself ...
    b.skew.fetch_add(2000, Ordering::SeqCst);
    b.pass();
    assert_eq!(b.double.ops_sent(ROUTE_BLUEPRINTS).len(), tries, "an expired hold of the same set stays");
    assert_eq!(b.sync.confirm_link(ROUTE_BLUEPRINTS), None, "and its link is no longer valid");
    // ... but a sync button lets it go once.
    b.sync.release_held(&[ROUTE_BLUEPRINTS]);
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    assert_eq!(count(&b.counts("blueprints"), "added"), 1);
}

// ------------------------------------------------------- the write guard of a test

/// The three areas with something to send and something to fetch each.
fn seed_all_areas(b: &Bench) {
    b.add_local("Aether Rifle", "hand");
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.save_hangar(vec![ship("Cutlass Black", "Drake", "pledge")]);
    b.double.add_blueprint("Corsair Legs", false, Some("2026-10-20T08:30:00Z"));
    b.double.set_lot("Copper", "Area18", 100, false, 4.0);
    b.double.add_ship("Prospector", None, months(0), "");
}

const ALL_AREAS: [&str; 3] = [SETTING_BLUEPRINTS, SETTING_STOCK, SETTING_SHIPS];

/// The daily limit of the catalog holds back the area that hit it until the time the Basetool names; the other
/// areas run on and nothing of the waiting one is lost.
#[test]
fn over_the_daily_catalog_limit_one_area_waits_and_loses_nothing() {
    let b = bench("catalog-quota", &ALL_AREAS);
    seed_all_areas(&b);
    b.double.fail("/catalog/resolve", 429, "QUOTA_EXCEEDED", Some(50_000), 1);
    b.pass();
    let status = b.sync.status().get().1.expect("status");
    assert_eq!((status.phase, status.code.as_str()), (Phase::Ok, "QUOTA_EXCEEDED"));
    assert_eq!(b.double.blueprint_names(), ["Corsair Legs"], "the blueprint waits");
    assert_eq!(b.local_names(), ["Aether Rifle"]);
    assert_eq!(b.double.ships().len(), 2, "the hangar ran");
    let posts = b.posts(ROUTE_BLUEPRINTS);
    b.later(1000);
    b.pass();
    assert_eq!(b.sync.status().get().1.expect("status").code, "QUOTA_EXCEEDED");
    assert_eq!(b.posts(ROUTE_BLUEPRINTS), posts);
    // Nor after a restart of the program.
    let double = b.double.clone();
    let lookups = || double.seen().iter().filter(|line| line.starts_with("POST /catalog/resolve")).count();
    let before = lookups();
    let mut b = b;
    b.restart();
    b.pass();
    assert_eq!(b.sync.status().get().1.expect("status").code, "QUOTA_EXCEEDED");
    assert_eq!(lookups(), before);
    b.later(50_000);
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle", "Corsair Legs"]);
    assert_eq!(b.local_names(), ["Aether Rifle", "Corsair Legs"]);
    assert_eq!(b.sync.status().get().1.expect("status").code, "");
}

/// After the transition the Basetool turns a catalog route away without its right: that area stops and asks for the
/// new login, the others run on.
#[test]
fn without_the_catalog_right_one_area_stops_and_the_others_run() {
    let b = bench("catalog-refused", &ALL_AREAS);
    seed_all_areas(&b);
    b.double.fail("/catalog/resolve", 403, "SCOPE_MISSING", None, 1);
    b.pass();
    let status = b.sync.status().get().1.expect("status");
    assert_eq!(status.phase, Phase::Ok);
    assert!(status.catalog_refused);
    assert_eq!(b.double.blueprint_names(), ["Corsair Legs"]);
    assert_eq!(b.double.ships().len(), 2, "the hangar ran");
}

/// A lot held back as refused comes by at every pass: its id is looked up once, not every time.
#[test]
fn a_refused_lot_is_not_looked_up_at_every_pass() {
    let b = bench("catalog-orphan", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 0, "Orbituary")], &[]);
    b.pass();
    // The name still resolves to the id the change is refused under.
    b.double.refuse_material("Iron", "UNMATCHED");
    b.save_stock(&[raw_row("Iron", 5.0, 0, "Orbituary")], &[]);
    b.pass();
    b.pass();
    b.pass();
    let lookups = b.posts("/catalog/resolve");
    for _ in 0..5 {
        b.later(60);
        b.pass();
    }
    assert_eq!(b.posts("/catalog/resolve"), lookups);
}

/// The day of the end of the transition comes from the service document, and only while a right is missing.
#[test]
fn the_new_login_for_the_catalog_rights_is_named_with_the_day_of_the_service_document() {
    let b = bench("catalog-hint", &[SETTING_SHIPS]);
    let until = |b: &Bench| {
        b.pass();
        b.sync.status().get().1.expect("status").catalog_until.clone()
    };
    assert_eq!(until(&b), None, "no end announced");
    b.double.end_catalog_transition("2027-03-21T00:00:00Z");
    assert_eq!(until(&b).as_deref(), Some("2027-03-21"));
    b.double.end_catalog_transition("2027-06-01T00:00:00Z");
    assert_eq!(until(&b).as_deref(), Some("2027-06-01"));
    b.double.set_rights(&["exchange.hangar.read", "exchange.hangar.write", "exchange.catalog.ships.read"]);
    assert_eq!(until(&b), None, "the right is there");
}

/// What the catalog does not know falls due together again, so it costs one request and not one each.
#[test]
fn misses_of_the_catalog_are_asked_again_in_one_request() {
    use versekit_core::basetool::feed::{RESOLVE_AGAIN, resolve_refs};
    let b = bench("catalog-batch", &[SETTING_STOCK]);
    let conn = b.double.connection(Arc::new(start_time));
    let item = |name: &str| (name.to_string(), Value::Object(vec![("name".into(), Value::str(name))]));
    let mut cache = Map::new();
    let asked = || b.double.seen().iter().filter(|line| line.starts_with("POST /catalog/resolve")).count();
    // Without the sync nothing has logged the connection in; the stand-in takes any refresh token.
    conn.secrets().save(versekit_core::basetool::secrets::REFRESH_SECRET, "R").expect("token");
    resolve_refs(&conn, "ITEM", &[item("one")], &mut cache, 0.0).expect("first");
    let both = [item("one"), item("two")];
    resolve_refs(&conn, "ITEM", &both, &mut cache, 100.0).expect("second");
    assert_eq!(asked(), 2);
    resolve_refs(&conn, "ITEM", &both, &mut cache, RESOLVE_AGAIN + 10.0).expect("not due");
    resolve_refs(&conn, "ITEM", &both, &mut cache, RESOLVE_AGAIN + 110.0).expect("due");
    assert_eq!(asked(), 3, "one request for both");
    // A client with a smaller daily limit asks less often.
    let doc = |limit: i64| {
        let limits = Value::Object(vec![("catalogTransfersPerDay".into(), Value::int(limit))]);
        vec![("limits".to_string(), limits)]
    };
    conn.note_limits(&doc(2));
    assert_eq!(conn.resolve_again(), 259_200.0);
    conn.note_limits(&doc(100));
    assert_eq!(conn.resolve_again(), RESOLVE_AGAIN);
}

#[test]
fn a_guard_of_zero_fetches_in_every_area_and_sends_from_none() {
    // Counter-check: the same data without a guard goes out in all three areas.
    let open = bench("guard-offen", &ALL_AREAS);
    seed_all_areas(&open);
    open.pass();
    for route in [ROUTE_BLUEPRINTS, ROUTE_STOCK, ROUTE_SHIPS] {
        assert!(!open.double.ops_sent(route).is_empty(), "without a guard {route} goes out");
    }

    let b = guarded("guard-null", &ALL_AREAS, 0);
    seed_all_areas(&b);
    // The pass is no failure and does not stop at the first area: every one fetches and keeps its send back.
    b.pass();
    for route in [ROUTE_BLUEPRINTS, ROUTE_STOCK, ROUTE_SHIPS] {
        assert!(b.double.ops_sent(route).is_empty(), "the guard kept {route} back");
    }
    for area in ["blueprints", "stock", "ships"] {
        assert_eq!(count(&b.counts(area), "paused"), 1, "{area} is kept back like a held send");
    }
    assert_eq!(b.double.blueprint_names(), ["Corsair Legs"], "over there is as it was");
    assert!(b.local_names().contains(&"Corsair Legs".to_string()), "fetching goes on");
    assert!(ship_named(&b.hangar_ships(), "Prospector").is_some(), "the hangar fetched as well");
    // Unlike a held send nothing is remembered: no pending confirmation, no link, no hold in the state.
    assert!(object_keys(&b.state(), "held").is_empty());
    assert_eq!(b.sync.confirm_link(ROUTE_BLUEPRINTS), None);
    // The next pass tries again and is kept back again, and it still does not fail.
    b.pass();
    assert!(b.double.ops_sent(ROUTE_BLUEPRINTS).is_empty());
}

#[test]
fn a_guard_of_one_lets_one_change_go_and_keeps_two_back() {
    let one = guarded("guard-eins", &[SETTING_BLUEPRINTS], 1);
    one.add_local("Aether Rifle", "hand");
    one.pass();
    assert_eq!(one.double.blueprint_names(), ["Aether Rifle"], "one change per send goes");
    assert_eq!(sent(&one.double, ROUTE_BLUEPRINTS), 1);

    let two = guarded("guard-zwei", &[SETTING_BLUEPRINTS], 1);
    two.add_local("Aether Rifle", "hand");
    two.add_local("Bastion Helm", "hand");
    two.pass();
    assert!(two.double.ops_sent(ROUTE_BLUEPRINTS).is_empty(), "two changes in one send are over the ceiling");
    assert_eq!(two.double.blueprint_names(), Vec::<String>::new());
    assert_eq!(count(&two.counts("blueprints"), "paused"), 1);
    assert_eq!(two.local_names(), ["Aether Rifle", "Bastion Helm"], "nothing here was given up");
}

#[test]
fn a_guard_of_one_lets_one_change_go_in_the_whole_run() {
    // Across areas: blueprints and stock have one change each, only the first area's goes.
    let b = guarded("guard-lauf", &[SETTING_BLUEPRINTS, SETTING_STOCK], 1);
    b.add_local("Aether Rifle", "hand");
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.pass();
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), 1, "the first change of the run went");
    assert!(b.double.ops_sent(ROUTE_STOCK).is_empty(), "the stock waits: the run has nothing left");
    assert_eq!(count(&b.counts("stock"), "paused"), 1);
    assert_eq!(b.sync.connection().write_left(), Some(0));
    // Across passes: a later change of the player is kept back as well, and the pass still does not fail.
    b.add_local("Bastion Helm", "hand");
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"], "nothing more went in this run");
    assert_eq!(count(&b.counts("blueprints"), "paused"), 1);
    assert!(b.local_names().contains(&"Bastion Helm".to_string()), "nothing here was given up");
}

// ------------------------------------------------------------------ stock

fn raw_row(material: &str, amount: f64, quality: i64, place: &str) -> Value {
    Value::Object(vec![
        ("material".into(), Value::str(material)),
        ("menge".into(), Value::Float(amount)),
        ("qualitaet".into(), Value::int(quality)),
        ("ort".into(), Value::str(place)),
    ])
}

fn trade_row(goods: &str, amount: i64, place: &str, piece: bool) -> Value {
    let mut row = vec![
        ("ware".to_string(), Value::str(goods)),
        ("menge".to_string(), Value::int(amount)),
        ("ort".to_string(), Value::str(place)),
    ];
    if piece {
        row.push(("stueck".to_string(), Value::Bool(true)));
    }
    Value::Object(row)
}

impl Bench {
    fn save_stock(&self, raw: &[Value], trade: &[Value]) {
        use versekit_core::stock;
        assert!(stock::save(&self.paths.app_file(stock::RAW_FILE), raw, "test"));
        assert!(stock::save(&self.paths.app_file(stock::TRADE_FILE), trade, "test"));
    }

    fn raw(&self) -> Vec<Value> {
        versekit_core::stock::load(&self.paths.app_file(versekit_core::stock::RAW_FILE), "test")
    }

    fn trade(&self) -> Vec<Value> {
        versekit_core::stock::load(&self.paths.app_file(versekit_core::stock::TRADE_FILE), "test")
    }
}

#[test]
fn an_item_from_over_there_comes_into_the_trade_stock_in_whole_pieces() {
    let b = bench("stock-item", &[SETTING_STOCK]);
    b.save_stock(&[], &[]);
    b.double.set_lot("Medpen", "Lorville", 0, false, 4.0);
    b.pass();
    let trade = b.trade();
    let medpen = find_row(&trade, "ware", "Medpen").expect("the item came in as goods in pieces");
    assert_eq!(medpen.get("stueck"), Some(&Value::Bool(true)));
    assert_eq!(medpen.get("menge"), Some(&Value::int(4)), "whole pieces are whole numbers");
    assert!(b.raw().is_empty());
}

fn amount(row: &Value) -> f64 {
    match row.get("menge") {
        Some(Value::Float(x)) => *x,
        Some(Value::Int(n)) => n.parse().unwrap_or(f64::NAN),
        other => panic!("{other:?}"),
    }
}

fn find_row<'a>(rows: &'a [Value], key: &str, name: &str) -> Option<&'a Value> {
    rows.iter().find(|r| r.get(key).and_then(Value::as_str) == Some(name))
}

#[test]
fn the_first_stock_sync_adds_only_and_leaves_a_difference_on_both_sides_to_the_player() {
    let b = bench("stock-first", &[SETTING_STOCK]);
    b.save_stock(
        &[raw_row("Iron", 3.0, 500, "Orbituary"), raw_row("Gold", 1.0, 100, "Lorville")],
        &[trade_row("Pistol", 2, "Orbituary", true)],
    );
    b.double.set_lot("Gold", "Lorville", 100, false, 2.0);
    b.double.set_lot("Copper", "Area18", 100, false, 4.0);
    b.pass();
    let counts = b.counts("stock");
    assert_eq!((count(&counts, "sent"), count(&counts, "taken"), count(&counts, "conflicts")), (2, 1, 1));
    // Out: what only stood here (iron, and the pistol in whole pieces).
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 3.0);
    assert_eq!(b.double.lot_amount("Pistol", "Orbituary", 0, false), 2.0);
    let pistol = b.double.lots().into_iter().find(|l| l.name == "Pistol").expect("pistol");
    assert_eq!(pistol.unit, "PIECE");
    let ops = &b.double.ops_sent(ROUTE_STOCK)[0];
    let iron =
        ops.iter().find(|o| o.get("material").and_then(|m| m.get("bt")).and_then(Value::as_str) == Some("bt-iron"));
    let iron = iron.expect("iron");
    assert_eq!(iron.get("expectedQuantity").and_then(|q| q.get("amount")), Some(&Value::Float(0.0)));
    // In: what only stood there.
    let copper = find_row(&b.raw(), "material", "Copper").cloned().expect("copper came in");
    assert_eq!((amount(&copper), copper.get("qualitaet")), (4.0, Some(&Value::int(100))));
    assert_eq!(copper.get("ort").and_then(Value::as_str), Some("Area18"));
    // Both sides different: nobody decides but the player.
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 100, false), 2.0);
    assert_eq!(amount(find_row(&b.raw(), "material", "Gold").expect("gold")), 1.0);
    let state = b.state();
    let stock = state.iter().find(|(k, _)| k == "stock").map(|(_, v)| v.clone()).expect("stock state");
    assert_eq!(stock.get("conflicts").and_then(Value::as_object).map(Vec::len), Some(1));
    assert_eq!(
        stock.get("conflict_names").and_then(|n| n.get("bt-gold|lorville|100|0")).and_then(Value::as_str),
        Some("Gold @ Lorville (Q100)")
    );
    // Steady: nothing more goes out, the open conflict stays open.
    let before = b.double.bodies().len();
    b.pass();
    assert_eq!(b.double.bodies().len(), before);
    assert_eq!(count(&b.counts("stock"), "conflicts"), 1);
}

#[test]
fn the_player_decides_a_stock_conflict_for_this_side_or_for_the_basetool() {
    let b = bench("stock-decide", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Gold", 1.0, 100, "Lorville"), raw_row("Iron", 5.0, 500, "Orbituary")], &[]);
    b.double.set_lot("Gold", "Lorville", 100, false, 2.0);
    b.double.set_lot("Iron", "Orbituary", 500, false, 9.0);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "conflicts"), 2);
    // Gold: mine counts. Iron: theirs counts.
    let gold = stock_answer(&b, &["bt-gold|lorville|100|0"], "mine");
    let iron = stock_answer(&b, &["bt-iron|orbituary|500|0"], "theirs");
    assert!(b.sync.decide(gold));
    assert!(b.sync.decide(iron));
    b.pass();
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 100, false), 1.0);
    let ops = b.double.ops_sent(ROUTE_STOCK);
    let gold = ops.last().and_then(|set| set.first()).expect("a send");
    assert_eq!(gold.get("override"), Some(&Value::Bool(true)));
    assert_eq!(gold.get("expectedQuantity").and_then(|q| q.get("amount")), Some(&Value::Float(2.0)));
    assert_eq!(amount(find_row(&b.raw(), "material", "Iron").expect("iron")), 9.0);
    assert_eq!(count(&b.counts("stock"), "conflicts"), 0);
    // Used up.
    let state = b.state();
    let stock = state.iter().find(|(k, _)| k == "stock").map(|(_, v)| v.clone()).expect("stock state");
    assert_eq!(stock.get("decisions").and_then(Value::as_object).map(Vec::len), Some(0));
}

#[test]
fn a_change_here_and_a_change_over_there_after_the_last_sync_meet_as_a_refused_send_and_then_a_conflict() {
    let b = bench("stock-race", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.pass();
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 3.0);
    // The player has 5 now; just before the send another member makes it 7 over there.
    b.save_stock(&[raw_row("Iron", 5.0, 500, "Orbituary")], &[]);
    b.double.race_lot("Iron", "Orbituary", 500, false, 7.0);
    b.pass();
    let counts = b.counts("stock");
    assert_eq!((count(&counts, "sent"), count(&counts, "rejected")), (0, 1), "VERSION_CONFLICT is refused, not forced");
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 7.0);
    // The next pass fetches and compares: both sides changed since the stand, the player decides.
    b.pass();
    assert_eq!(count(&b.counts("stock"), "conflicts"), 1);
    assert_eq!(amount(find_row(&b.raw(), "material", "Iron").expect("iron")), 5.0, "nothing is overwritten here");
}

#[test]
fn a_lot_removed_over_there_empties_the_row_here_when_nothing_changed_here() {
    let b = bench("stock-gone", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary"), raw_row("Gold", 1.0, 100, "Lorville")], &[]);
    b.pass();
    b.double.remove_lot_elsewhere("Iron", "Orbituary", 500, false);
    b.pass();
    assert!(find_row(&b.raw(), "material", "Iron").is_none());
    assert!(find_row(&b.raw(), "material", "Gold").is_some());
}

#[test]
fn a_place_the_basetool_does_not_know_stays_here_and_protects_the_lot_over_there() {
    let b = bench("stock-place", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Nirgendwo")], &[]);
    b.double.set_lot("Iron", "Nirgendwo", 500, false, 3.0);
    b.pass();
    let counts = b.counts("stock");
    assert_eq!((count(&counts, "skipped_location"), count(&counts, "sent")), (1, 0));
    // Over there somebody changes the lot. Here the row stays, but is not booked: it would look as if the lot
    // was emptied here, and a send to 0 would follow. That must not happen, and it is no conflict either.
    let sent_before = sent(&b.double, ROUTE_STOCK);
    b.double.set_lot("Iron", "Nirgendwo", 500, false, 5.0);
    b.pass();
    let counts = b.counts("stock");
    assert_eq!(sent(&b.double, ROUTE_STOCK), sent_before, "nothing goes out for a place that cannot be booked");
    assert_eq!((count(&counts, "guarded"), count(&counts, "conflicts"), count(&counts, "taken")), (1, 0, 0));
    assert_eq!(b.double.lot_amount("Iron", "Nirgendwo", 500, false), 5.0);
    assert_eq!(amount(find_row(&b.raw(), "material", "Iron").expect("iron")), 3.0, "the row stays as it is");
}

#[test]
fn an_unreadable_stock_file_is_left_alone_and_nothing_is_asked() {
    let b = bench("stock-broken", &[SETTING_STOCK]);
    let path = b.paths.app_file(versekit_core::stock::RAW_FILE);
    std::fs::write(&path, "{kaputt").expect("file");
    b.double.set_lot("Iron", "Orbituary", 500, false, 3.0);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "unreadable"), 1);
    assert_eq!(std::fs::read_to_string(&path).expect("file"), "{kaputt", "the file is not written over");
    assert!(!b.double.seen().iter().any(|line| line.contains("/me/stock")), "not even asked");
}

#[test]
fn a_stock_the_player_wrote_during_the_pass_is_not_written_over_and_the_pass_starts_again() {
    let b = bench("stock-touched", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.double.set_lot("Iron", "Orbituary", 500, false, 3.0);
    b.pass();
    // Over there Iron grows to 9 (to take over), here a new row is booked (to send).
    b.double.set_lot("Iron", "Orbituary", 500, false, 9.0);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary"), raw_row("Copper", 2.0, 500, "Orbituary")], &[]);
    let path = b.paths.app_file(versekit_core::stock::RAW_FILE);
    b.double.on_next_request(ROUTE_STOCK, move || {
        let rows = [
            raw_row("Iron", 3.0, 500, "Orbituary"),
            raw_row("Copper", 2.0, 500, "Orbituary"),
            raw_row("Gold", 1.0, 100, "Orbituary"),
        ];
        assert!(versekit_core::stock::save(&path, &rows, "test"));
    });
    assert!(b.sync.pass_now().is_err(), "the file changed after it was read");
    let rows = b.raw();
    assert!(find_row(&rows, "material", "Gold").is_some(), "what the player wrote stays");
    assert_eq!(amount(find_row(&rows, "material", "Iron").expect("iron")), 3.0, "nothing is taken over yet");
    // The next pass starts over with the new file and takes the 9 over.
    b.pass();
    let rows = b.raw();
    assert_eq!(amount(find_row(&rows, "material", "Iron").expect("iron")), 9.0);
    assert!(find_row(&rows, "material", "Gold").is_some());
    assert_eq!(b.double.lot_amount("Gold", "Orbituary", 100, false), 1.0, "and the new row goes out");
}

fn priced_item(goods: &str, amount: i64, place: &str, cost: f64) -> Value {
    let mut row = trade_row(goods, amount, place, true);
    if let Value::Object(fields) = &mut row {
        fields.push(("einkauf".to_string(), Value::Float(cost)));
    }
    row
}

fn cost_at(rows: &[Value], goods: &str, place: &str) -> Option<Option<f64>> {
    let row = rows.iter().find(|r| {
        r.get("ware").and_then(Value::as_str) == Some(goods) && r.get("ort").and_then(Value::as_str) == Some(place)
    })?;
    Some(versekit_core::stock::cost_of(row))
}

#[test]
fn an_item_the_basetool_moved_to_another_place_keeps_the_price_paid_where_it_is_clear() {
    let b = bench("stock-move-price", &[SETTING_STOCK]);
    b.save_stock(&[], &[priced_item("Medpen", 4, "Lorville", 500.0)]);
    b.pass();
    assert_eq!(b.double.lot_amount("Medpen", "Lorville", 0, false), 4.0);
    // Over there the whole stack went to another place.
    b.double.remove_lot_elsewhere("Medpen", "Lorville", 0, false);
    b.double.set_lot("Medpen", "Area18", 0, false, 4.0);
    b.pass();
    let trade = b.trade();
    assert_eq!(cost_at(&trade, "Medpen", "Lorville"), None, "the old row is gone: {trade:?}");
    assert_eq!(cost_at(&trade, "Medpen", "Area18"), Some(Some(500.0)), "the price went with it: {trade:?}");
}

#[test]
fn a_split_or_unclear_move_of_an_item_leaves_the_price_empty() {
    // The stack was split over two places: no row is the old one.
    let b = bench("stock-move-split", &[SETTING_STOCK]);
    b.save_stock(&[], &[priced_item("Medpen", 4, "Lorville", 500.0)]);
    b.pass();
    b.double.remove_lot_elsewhere("Medpen", "Lorville", 0, false);
    b.double.set_lot("Medpen", "Area18", 0, false, 1.0);
    b.double.set_lot("Medpen", "Orbituary", 0, false, 3.0);
    b.pass();
    let trade = b.trade();
    assert_eq!(cost_at(&trade, "Medpen", "Area18"), Some(None), "{trade:?}");
    assert_eq!(cost_at(&trade, "Medpen", "Orbituary"), Some(None), "{trade:?}");

    // Two places got the same amount: it cannot be told which one is the old stack.
    let b = bench("stock-move-twin", &[SETTING_STOCK]);
    b.save_stock(&[], &[priced_item("Medpen", 4, "Lorville", 500.0)]);
    b.pass();
    b.double.remove_lot_elsewhere("Medpen", "Lorville", 0, false);
    b.double.set_lot("Medpen", "Area18", 0, false, 4.0);
    b.double.set_lot("Medpen", "Orbituary", 0, false, 4.0);
    b.pass();
    let trade = b.trade();
    assert_eq!(cost_at(&trade, "Medpen", "Area18"), Some(None), "{trade:?}");
    assert_eq!(cost_at(&trade, "Medpen", "Orbituary"), Some(None), "{trade:?}");
}

#[cfg(windows)]
#[test]
fn a_stock_that_cannot_be_written_ends_the_pass_and_the_take_over_is_not_counted_as_an_own_change() {
    let b = bench("stock-write", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.double.set_lot("Iron", "Orbituary", 500, false, 3.0);
    b.pass();
    let state_before = b.state();
    // Over there Iron grows to 9; here the file is locked just before the pass reads it.
    b.double.set_lot("Iron", "Orbituary", 500, false, 9.0);
    let file = b.paths.app_file(versekit_core::stock::RAW_FILE);
    let marked = file.clone();
    b.double.on_next_request("/me/stock", move || read_only(&marked, true));
    assert!(b.sync.pass_now().is_err(), "the write failed, the pass ends");
    read_only(&file, false);
    assert_eq!(amount(find_row(&b.raw(), "material", "Iron").expect("iron")), 3.0);
    assert_eq!(b.state(), state_before, "the baseline stays at the old stand");
    let sent_before = sent(&b.double, ROUTE_STOCK);
    // The next pass takes the 9 over; with a baseline moved on, it would have sent the 3 back instead.
    b.pass();
    assert_eq!(amount(find_row(&b.raw(), "material", "Iron").expect("iron")), 9.0);
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 9.0);
    assert_eq!(sent(&b.double, ROUTE_STOCK), sent_before, "nothing went back to the Basetool");
}

#[test]
fn more_than_five_hundred_stock_changes_go_out_in_sends_of_five_hundred() {
    let b = bench("stock-batch", &[SETTING_STOCK]);
    // 501 different lots of one material: the quality tells them apart.
    let rows: Vec<Value> = (0..501).map(|quality| raw_row("Iron", 1.0, quality, "Orbituary")).collect();
    b.save_stock(&rows, &[]);
    b.pass();
    let sends: Vec<usize> = b.double.ops_sent(ROUTE_STOCK).iter().map(Vec::len).collect();
    assert_eq!(sends, [500, 1], "{sends:?}");
}

#[test]
fn an_amount_that_is_no_number_ends_the_pass_and_is_never_sent_as_nothing() {
    let b = bench("stock-amount", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.pass();
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 3.0);
    let state_before = b.state();
    let sent_before = sent(&b.double, ROUTE_STOCK);
    // Somebody wrote a word into the file by hand.
    let mut broken = raw_row("Iron", 3.0, 500, "Orbituary");
    if let Value::Object(row) = &mut broken {
        map_set(row, "menge", Value::str("viel"));
    }
    b.save_stock(&[broken], &[]);
    assert!(b.sync.pass_now().is_err(), "the pass ends with an error");
    assert_eq!(sent(&b.double, ROUTE_STOCK), sent_before, "nothing goes out");
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 3.0, "the lot over there is as it was");
    assert_eq!(b.state(), state_before, "the state of the pass is thrown away");
}

#[test]
fn a_held_stock_send_waits_and_remembers_the_hold_for_the_confirmation() {
    let b = bench("stock-held", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.double.hold_next(ROUTE_STOCK);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "paused"), 1);
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 0.0);
    assert_eq!(b.sync.confirm_link(ROUTE_STOCK).as_deref(), Some(CONFIRM_URL));
    let held = b.state().iter().find(|(k, _)| k == "held").map(|(_, v)| v.clone()).expect("held");
    assert!(held.get(ROUTE_STOCK).is_some());
}

/// Held, confirmed in the browser, and the same lot scanned anew meanwhile: the hold ends long before its time,
/// the new amount goes out in that pass and is no difference to decide about.
#[test]
fn a_confirmed_stock_hold_ends_at_once_and_a_newer_amount_goes_out_without_a_conflict() {
    let b = bench("stock-bestaetigt", &[SETTING_STOCK]);
    let lots = |iron: f64| [raw_row("Iron", iron, 500, "Orbituary"), raw_row("Gold", 2.0, 100, "Lorville")];
    b.save_stock(&lots(3.0), &[]);
    b.pass();
    b.save_stock(&lots(5.0), &[]);
    b.double.hold_next(ROUTE_STOCK);
    b.pass();
    // Not confirmed yet: a newer scan waits, and it is no difference either.
    b.save_stock(&lots(7.0), &[]);
    let sent_held = sent(&b.double, ROUTE_STOCK);
    b.pass();
    assert_eq!(sent(&b.double, ROUTE_STOCK), sent_held, "the hold stays while nothing is confirmed");
    assert!(object_keys(&b.state(), "held").len() == 1);
    assert_eq!(count(&b.counts("stock"), "conflicts"), 0);
    b.double.confirm_held();
    b.pass();
    assert!(object_keys(&b.state(), "held").is_empty(), "the hold is gone");
    assert_eq!(b.sync.confirm_link(ROUTE_STOCK), None);
    assert_eq!(count(&b.counts("stock"), "conflicts"), 0, "{:?}", b.counts("stock"));
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 7.0, "the newer amount went out");
    assert_eq!(amount(find_row(&b.raw(), "material", "Iron").expect("iron")), 7.0);
}

/// Two versions of one item share the name: the one the other builds on goes with it, also where only the parts of
/// the game know it.
#[test]
fn every_item_goes_with_the_class_of_its_shop_version() {
    let b = bench("stock-shopklasse", &[SETTING_STOCK]);
    game_values(
        &b,
        &[("SHLD_GODI_S01_AllStop_SCItem_ResistGasclouds", "AllStop"), ("SHLD_GODI_S01_AllStop_SCItem", "AllStop")],
    );
    let parts = Value::Object(vec![(
        "teile".into(),
        Value::Object(vec![(
            "g".into(),
            Value::Object(vec![
                ("klasse".into(), Value::str("RADR_IASI_S03_Name")),
                ("name".into(), Value::str("Delphi RS-30")),
            ]),
        )]),
    )]);
    let path = b.paths.app_file(versekit_core::erkul_slots::GAME_PARTS_FILE);
    std::fs::write(path, versekit_core::jsonio::dumps(&parts, None, false)).expect("parts");
    let classes = versekit_core::stock_journal::names::classes_by_name(&b.paths);
    let class = |name: &str| classes.get(name).map(String::as_str);
    assert_eq!(class("allstop"), Some("SHLD_GODI_S01_AllStop_SCItem"));
    assert_eq!(class("delphi rs-30"), Some("RADR_IASI_S03_Name"));
    assert_eq!(class("exodus-10 laser beam"), Some("HRST_LaserBeam_Bespoke"));
    assert_eq!(class("ppb-116"), Some("Turret_PDC_BEHR_M"));
}

/// "Not your account" is not kept for good: the player may set the handle at the Basetool at any time. Asked
/// again after ten minutes and at once after a button; "it is you" stays.
#[test]
fn an_unknown_account_is_asked_again_after_a_while_and_after_a_button() {
    let code = |b: &Bench| b.sync.status().get().1.expect("status").code.clone();
    let checks = |b: &Bench| b.double.seen().iter().filter(|line| line.contains("account")).count();
    let b = bench("konto-neu", &[SETTING_STOCK]);
    b.double.script_account("unknown");
    b.pass();
    assert_eq!(code(&b), "account_unknown");
    b.double.script_account("match");
    b.pass();
    assert_eq!((code(&b).as_str(), checks(&b)), ("account_unknown", 1), "not asked at every pass");
    b.later(601);
    b.pass();
    assert_eq!((code(&b).as_str(), checks(&b)), ("", 2));
    b.later(601);
    b.pass();
    assert_eq!(checks(&b), 2, "it is you: never asked again");

    let b = bench("konto-knopf", &[SETTING_STOCK]);
    b.double.script_account("mismatch");
    b.pass();
    b.double.script_account("match");
    b.sync.request_now();
    b.pass();
    assert_eq!((code(&b).as_str(), checks(&b)), ("", 2), "a button asks at once");
}

fn rejected_of(b: &Bench) -> Vec<(String, String)> {
    let state = b.state();
    let stock = state.iter().find(|(k, _)| k == "stock").map(|(_, v)| v.clone()).expect("stock state");
    match stock.get("rejected") {
        Some(Value::Object(entries)) => {
            entries.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).collect()
        }
        _ => Vec::new(),
    }
}

#[test]
fn a_refused_lot_goes_out_once_and_again_only_when_it_changes_a_restart_changes_nothing_and_the_button_sends() {
    let mut b = bench("stock-sparsam", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary"), raw_row("Gold", 1.0, 100, "Lorville")], &[]);
    b.double.refuse_material("Gold", "AMBIGUOUS");
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 1, "both lots in one change set");
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 3.0);
    let gold = ("bt-gold|lorville|100|0".to_string(), "AMBIGUOUS".to_string());
    assert_eq!(rejected_of(&b), std::slice::from_ref(&gold));
    // Nothing changed here: no request at all, and the refusal still stands for the page.
    for _ in 0..3 {
        b.pass();
    }
    assert_eq!(b.posts(ROUTE_STOCK), 1, "a steady stock with a refused lot sends nothing");
    assert_eq!(rejected_of(&b), std::slice::from_ref(&gold));
    assert_eq!(count(&b.counts("stock"), "rejected"), 1);
    // A restart knows it from the state.
    b.restart();
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 1, "nothing goes out after a restart either");
    // The amount changes here: that change goes out once.
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary"), raw_row("Gold", 2.0, 100, "Lorville")], &[]);
    b.pass();
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 2);
    // The Basetool takes it now, but only a sync button or a day later sends the same again.
    b.double.heal();
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 2);
    b.sync.release_held(&[]);
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 3);
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 100, false), 2.0);
    assert!(rejected_of(&b).is_empty());
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 3, "and steady again");
}

#[test]
fn a_refused_lot_goes_out_again_after_a_day() {
    let b = bench("stock-tag", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Gold", 1.0, 100, "Lorville")], &[]);
    b.double.refuse_material("Gold", "AMBIGUOUS");
    b.pass();
    b.double.heal();
    b.later(3600);
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 1);
    b.later(24 * 3600);
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), 2);
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 100, false), 1.0);
}

#[test]
fn a_full_budget_waits_for_retry_after_on_every_route_also_over_a_restart_and_then_sends() {
    let mut b = bench("stock-budget", &[SETTING_STOCK, SETTING_SHIPS, SETTING_BLUEPRINTS]);
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary")], &[]);
    b.double.fail(ROUTE_STOCK, 503, "EXCHANGE_BUDGET_EXHAUSTED", Some(127), 1);
    b.pass();
    assert_eq!(b.sync.status().get().1.expect("status").phase, Phase::Ok, "a full budget is no error of the pass");
    assert_eq!(count(&b.counts("stock"), "waiting"), 1);
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 0.0);
    // Meanwhile a ship and a blueprint come in here; nothing goes out on any route until the time is over.
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.add_local("Aether Rifle", "hand");
    let posts = |b: &Bench| (b.posts(ROUTE_STOCK), b.posts(ROUTE_SHIPS), b.posts(ROUTE_BLUEPRINTS));
    let before = posts(&b);
    b.later(60);
    b.pass();
    assert_eq!(posts(&b), before, "not before Retry-After");
    assert_eq!(count(&b.counts("ships"), "waiting"), 1);
    b.restart();
    b.later(60);
    b.pass();
    assert_eq!(posts(&b), before, "a restart does not shorten the wait");
    b.later(7);
    b.pass();
    assert_eq!(b.double.lot_amount("Iron", "Orbituary", 500, false), 3.0, "after the wait it goes out");
    assert_eq!(b.double.ships().len(), 1);
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    assert_eq!(count(&b.counts("stock"), "waiting"), 0);
    assert!(!b.state().iter().any(|(k, _)| k == versekit_core::basetool::pacing::WAIT), "the wait is gone");
}

/// The game values with the class of each item, as the program keeps them.
fn game_values(b: &Bench, items: &[(&str, &str)]) {
    let entries: Vec<(String, Value)> = items
        .iter()
        .enumerate()
        .map(|(n, (class, name))| {
            (
                format!("guid-{n}"),
                Value::Object(vec![("class_name".into(), Value::str(*class)), ("name".into(), Value::str(*name))]),
            )
        })
        .collect();
    let values = Value::Object(vec![("values".into(), Value::Object(vec![("items".into(), Value::Object(entries))]))]);
    let path = b.paths.app_file(versekit_core::stock_journal::names::VALUES_FILE);
    std::fs::write(path, versekit_core::jsonio::dumps(&values, None, false)).expect("values");
}

#[test]
fn an_item_goes_out_by_its_class_without_its_name_and_one_the_basetool_names_otherwise_is_found_by_it() {
    let b = bench("stock-klasse", &[SETTING_STOCK]);
    game_values(
        &b,
        &[("SHLD_GODI_S02_CoverAll_SCItem", "CoverAll"), ("BEHR_BallisticGatling_S6", "AD6B Ballistic Gatling")],
    );
    b.double.add_item("bt-coverall", "CoverAll", "SHLD_GODI_S02_CoverAll_SCItem");
    b.double.add_item("bt-ad6b", "Breakneck S4 Gatling", "BEHR_BallisticGatling_S6");
    // While a name stands in the change, the Basetool takes it for a near material.
    b.double.refuse_material("CoverAll", "AMBIGUOUS");
    b.save_stock(
        &[raw_row("Iron", 3.0, 500, "Orbituary")],
        &[trade_row("CoverAll", 1, "Orbituary", true), trade_row("AD6B Ballistic Gatling", 2, "Orbituary", true)],
    );
    b.pass();
    let counts = b.counts("stock");
    assert_eq!((count(&counts, "rejected"), count(&counts, "skipped_material")), (0, 0), "{counts:?}");
    let amount_of = |bt: &str| b.double.lots().iter().find(|l| l.bt == bt).map(|l| l.amount);
    assert_eq!(amount_of("bt-coverall"), Some(1.0));
    assert_eq!(amount_of("bt-ad6b"), Some(2.0), "found by its class, not by the name of the Basetool");
    let ops = b.double.ops_sent(ROUTE_STOCK).concat();
    let material = |bt: &str| {
        ops.iter()
            .find_map(|op| op.get("material").filter(|m| m.get("bt").and_then(Value::as_str) == Some(bt)).cloned())
            .expect(bt)
    };
    assert_eq!(material("bt-coverall").get("scRecord").and_then(Value::as_str), Some("SHLD_GODI_S02_CoverAll_SCItem"));
    assert_eq!(material("bt-coverall").get("name"), None, "no name for an item");
    assert_eq!(material("bt-ad6b").get("scRecord").and_then(Value::as_str), Some("BEHR_BallisticGatling_S6"));
    assert_eq!(material("bt-iron").get("name").and_then(Value::as_str), Some("Iron"), "a raw material stays as it is");
}

#[test]
fn without_the_class_an_item_the_basetool_names_otherwise_stays_unknown() {
    let b = bench("stock-ohne-klasse", &[SETTING_STOCK]);
    b.double.add_item("bt-ad6b", "Breakneck S4 Gatling", "BEHR_BallisticGatling_S6");
    b.save_stock(&[], &[trade_row("AD6B Ballistic Gatling", 2, "Orbituary", true)]);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "skipped_material"), 1);
    // The class becomes known (new game values): the miss of before is asked again at once.
    game_values(&b, &[("BEHR_BallisticGatling_S6", "AD6B Ballistic Gatling")]);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "skipped_material"), 0);
    assert_eq!(b.double.lots().iter().find(|l| l.bt == "bt-ad6b").map(|l| l.amount), Some(2.0));
}

// ------------------------------------------------- merges and retired materials

fn stock_entry(b: &Bench, key: &str) -> Value {
    let state = b.state();
    let stock = state.iter().find(|(k, _)| k == "stock").map(|(_, v)| v.clone()).expect("stock state");
    stock.get(key).cloned().unwrap_or(Value::Null)
}

fn rows_named<'a>(rows: &'a [Value], name: &str) -> Vec<&'a Value> {
    rows.iter().filter(|r| r.get("material").and_then(Value::as_str) == Some(name)).collect()
}

/// The Basetool folds one material into another: the tombstone of the old lot and the grown lot of the new one
/// come in one feed. The row here moves to the new material and stands together with the one already there, a
/// change made here in the meantime goes out on top of it, and nothing is left twice.
#[test]
fn a_folded_material_moves_its_row_to_the_new_one_and_leaves_no_second_row() {
    let b = bench("merge-material", &[SETTING_STOCK]);
    b.double.add_material("Party Favors", false);
    b.double.add_material("Fireworks", false);
    b.save_stock(
        &[
            raw_row("Party Favors", 10.0, 0, "Orbituary"),
            raw_row("Fireworks", 5.0, 0, "Orbituary"),
            raw_row("Iron", 1.0, 0, "Lorville"),
        ],
        &[],
    );
    b.pass();
    assert_eq!(b.double.lot_amount("Party Favors", "Orbituary", 0, false), 10.0);
    let (old_bt, new_bt) = b.double.merge_material("Party Favors", "Fireworks");
    assert_eq!(b.double.lot_amount("Fireworks", "Orbituary", 0, false), 15.0);
    // Meanwhile the player books two more Party Favors here.
    b.save_stock(
        &[
            raw_row("Party Favors", 12.0, 0, "Orbituary"),
            raw_row("Fireworks", 5.0, 0, "Orbituary"),
            raw_row("Iron", 1.0, 0, "Lorville"),
        ],
        &[],
    );
    let posts = b.posts(ROUTE_STOCK);
    b.pass();
    let counts = b.counts("stock");
    let raw = b.raw();
    assert!(rows_named(&raw, "Party Favors").is_empty(), "the old row moved: {raw:?}");
    let fireworks = rows_named(&raw, "Fireworks");
    assert_eq!(fireworks.len(), 1, "one row for one lot: {raw:?}");
    assert_eq!(amount(fireworks[0]), 17.0, "both rows together, with the change made here");
    assert_eq!(raw.len(), 2, "iron stays: {raw:?}");
    assert_eq!(
        (count(&counts, "merged"), count(&counts, "conflicts"), count(&counts, "rejected"), count(&counts, "sent")),
        (1, 0, 0, 1),
        "{counts:?}"
    );
    assert_eq!(b.posts(ROUTE_STOCK), posts + 1);
    assert_eq!(b.double.lot_amount("Fireworks", "Orbituary", 0, false), 17.0, "the change here went out once");
    let sent: Vec<Value> = b.double.ops_sent(ROUTE_STOCK).last().cloned().unwrap_or_default();
    assert!(
        sent.iter()
            .all(|op| op.get("material").and_then(|m| m.get("bt")).and_then(Value::as_str) == Some(new_bt.as_str())),
        "nothing goes out under the old id {old_bt}: {sent:?}"
    );
    // The name that led to the old id leads to the new one now.
    let cache = stock_entry(&b, "resolved");
    assert_eq!(cache.get("party favors").and_then(Value::as_str), Some(new_bt.as_str()));
    // Steady.
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), posts + 1, "steady after the move");
    assert_eq!(rows_named(&b.raw(), "Fireworks").len(), 1);
    // A Party Favors booked later goes to the new lot, under the new name.
    let mut raw = b.raw();
    raw.push(raw_row("Party Favors", 3.0, 0, "Orbituary"));
    b.save_stock(&raw, &[]);
    b.pass();
    assert_eq!(b.double.lot_amount("Fireworks", "Orbituary", 0, false), 20.0);
    assert_eq!(rows_named(&b.raw(), "Fireworks").len(), 1);
    assert!(rows_named(&b.raw(), "Party Favors").is_empty());
}

/// Counter-check of the guard against a guess: a lot gone and another one grown by its amount, while the catalog
/// still knows the old material, is no merge. Nothing is renamed.
#[test]
fn a_lot_gone_while_another_grew_is_no_merge_while_the_catalog_still_knows_the_old_one() {
    let b = bench("merge-guess", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Gold", 4.0, 0, "Orbituary"), raw_row("Copper", 1.0, 0, "Orbituary")], &[]);
    b.pass();
    // In the browser: gold sold, copper bought for the same amount.
    b.double.remove_lot_elsewhere("Gold", "Orbituary", 0, false);
    b.double.set_lot("Copper", "Orbituary", 0, false, 5.0);
    b.pass();
    let raw = b.raw();
    assert!(rows_named(&raw, "Gold").is_empty(), "gold went as it went over there");
    assert_eq!(rows_named(&raw, "Copper").len(), 1);
    assert_eq!(amount(rows_named(&raw, "Copper")[0]), 5.0);
    assert_eq!(count(&b.counts("stock"), "merged"), 0);
    assert_eq!(stock_entry(&b, "merged"), Value::Null, "nothing remembered as merged");
}

/// A lot not on the Basetool when the merge came: the old id goes out, `unmatched` comes back. The name is no
/// alias of the new one, so the row waits; once the catalog resolves the old id, it moves.
#[test]
fn an_old_id_that_comes_back_unmatched_is_asked_again_and_moves_once_the_catalog_resolves_it() {
    let b = bench("merge-unmatched", &[SETTING_STOCK]);
    b.double.add_material("Party Favors", false);
    b.double.add_material("Fireworks", false);
    b.save_stock(&[raw_row("Party Favors", 10.0, 0, "Orbituary")], &[]);
    b.pass();
    b.save_stock(&[], &[]);
    b.pass();
    assert_eq!(b.double.lot_amount("Party Favors", "Orbituary", 0, false), 0.0);
    b.double.merge_material("Party Favors", "Fireworks");
    b.save_stock(&[raw_row("Party Favors", 4.0, 0, "Orbituary")], &[]);
    b.pass();
    assert_eq!(rejected_of(&b), [("bt-party-favors|orbituary|0|0".to_string(), "UNMATCHED".to_string())]);
    assert!(b.double.lots().is_empty(), "nothing booked under the old id");
    // The next pass asks by name: no alias, the row is left out and stays as it is.
    let posts = b.posts(ROUTE_STOCK);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "skipped_material"), 1);
    assert_eq!(b.posts(ROUTE_STOCK), posts, "nothing goes out again");
    assert_eq!(amount(rows_named(&b.raw(), "Party Favors")[0]), 4.0);
    // A later release of the Basetool resolves the old id; a day on, VerseKit asks again.
    b.double.resolve_merged_ids(true);
    b.later(24 * 3600 + 1);
    b.pass();
    let raw = b.raw();
    assert!(rows_named(&raw, "Party Favors").is_empty(), "{raw:?}");
    assert_eq!(rows_named(&raw, "Fireworks").len(), 1);
    assert_eq!(b.double.lot_amount("Fireworks", "Orbituary", 0, false), 4.0);
    assert_eq!(count(&b.counts("stock"), "skipped_material"), 0);
}

/// A material the Basetool no longer takes in: the refused addition is not sent again and is no refusal, the row
/// says why; reductions and a move in one send still go.
#[test]
fn a_retired_material_is_not_sent_again_and_still_goes_out_when_taken_away_or_moved() {
    let b = bench("retired", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Hadanite", 3.0, 0, "Orbituary")], &[]);
    b.pass();
    b.double.retire_material("Hadanite");
    let key = "bt-hadanite|orbituary|0|0".to_string();
    b.save_stock(&[raw_row("Hadanite", 5.0, 0, "Orbituary")], &[]);
    b.pass();
    let counts = b.counts("stock");
    assert_eq!((count(&counts, "retired"), count(&counts, "rejected")), (1, 0), "no refusal counted: {counts:?}");
    assert_eq!(b.double.lot_amount("Hadanite", "Orbituary", 0, false), 3.0);
    assert_eq!(stock_entry(&b, "retired_lots").get(&key).and_then(Value::as_str), Some("MATERIAL_RETIRED"));
    // Not sent again, also not after a day (only the sync button tries once more).
    let posts = b.posts(ROUTE_STOCK);
    b.pass();
    b.later(24 * 3600 + 1);
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), posts, "the addition stays back");
    assert_eq!(count(&b.counts("stock"), "retired"), 1);
    let state = b.state();
    let snap = versekit_core::basetool::stock_split::snapshot(&state).expect("a snapshot");
    assert_eq!(
        versekit_core::basetool::stock_split::gap_of("Hadanite", "Orbituary", Some(&key), &snap),
        Some(versekit_core::basetool::stock_split::Gap::Retired)
    );
    // Back to what the Basetool holds, then a move to another place: both halves go in one send.
    b.save_stock(&[raw_row("Hadanite", 3.0, 0, "Orbituary")], &[]);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "retired"), 0);
    b.save_stock(&[raw_row("Hadanite", 3.0, 0, "Lorville")], &[]);
    let posts = b.posts(ROUTE_STOCK);
    b.pass();
    assert_eq!(b.posts(ROUTE_STOCK), posts + 1, "one send");
    assert_eq!(b.double.lot_amount("Hadanite", "Orbituary", 0, false), 0.0);
    assert_eq!(b.double.lot_amount("Hadanite", "Lorville", 0, false), 3.0, "the move went through");
    // Taking away still goes.
    b.save_stock(&[raw_row("Hadanite", 1.0, 0, "Lorville")], &[]);
    b.pass();
    assert_eq!(b.double.lot_amount("Hadanite", "Lorville", 0, false), 1.0);
    assert_eq!((count(&b.counts("stock"), "retired"), count(&b.counts("stock"), "rejected")), (0, 0));
}

// ----------------------------------------------------------------- hangar

fn ship(name: &str, maker: &str, origin: &str) -> Value {
    Value::Object(vec![
        ("name".into(), Value::str(name)),
        ("hersteller".into(), Value::str(maker)),
        ("herkunft".into(), Value::str(origin)),
        ("belegung".into(), Value::Object(Map::new())),
    ])
}

impl Bench {
    fn save_hangar(&self, ships: Vec<Value>) {
        use versekit_core::hangar;
        let data: Map = vec![("format".into(), Value::int(1)), ("schiffe".into(), Value::Array(ships))];
        assert!(hangar::write(&self.paths.app_file(hangar::FILE), &data));
    }

    fn hangar_ships(&self) -> Vec<Map> {
        let data = versekit_core::hangar::load(&self.paths.app_file(versekit_core::hangar::FILE));
        versekit_core::hangar::ships(&data).into_iter().cloned().collect()
    }
}

fn months(n: i64) -> Value {
    Value::Object(vec![("kind".into(), Value::str("MONTHS")), ("months".into(), Value::int(n))])
}

fn external_of(ship: &Map) -> String {
    versekit_core::basetool::ship_sync::external_id(ship)
}

fn ship_named<'a>(ships: &'a [Map], name: &str) -> Option<&'a Map> {
    ships.iter().find(|s| s.iter().any(|(k, v)| k == "name" && v.as_str() == Some(name)))
}

#[test]
fn the_first_hangar_sync_links_creates_and_takes_what_is_only_over_there() {
    let b = bench("ships-first", &[SETTING_SHIPS]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge"), ship("Cutlass Black", "Drake", "pledge")]);
    b.double.add_ship("Avenger Titan", None, months(6), "");
    b.double.add_ship("Prospector", None, months(0), "");
    b.pass();
    let counts = b.counts("ships");
    assert_eq!(
        (count(&counts, "linked"), count(&counts, "created"), count(&counts, "taken"), count(&counts, "rejected")),
        (1, 1, 1, 0),
        "{counts:?}"
    );
    let ships = b.double.ships();
    let avenger = ships.iter().find(|s| s.type_name == "Avenger Titan").expect("avenger");
    assert!(avenger.external.as_deref().is_some_and(|e| e.starts_with("vk-")), "linked by the identifier of the entry");
    assert!(ships.iter().any(|s| s.type_name == "Cutlass Black"), "created over there");
    assert_eq!(ships.len(), 3);
    // The one only over there came in, as a ship from the Basetool.
    let local = b.hangar_ships();
    let prospector = ship_named(&local, "Prospector").expect("taken in");
    assert_eq!(prospector.iter().find(|(k, _)| k == "herkunft").and_then(|(_, v)| v.as_str()), Some("basetool"));
    // The insurance of the Basetool came with the link (nothing was known here).
    let titan = ship_named(&local, "Avenger Titan").expect("avenger");
    assert_eq!(titan.iter().find(|(k, _)| k == "versicherung").map(|(_, v)| v.clone()), Some(Value::int(6)));
    // The ship that was taken in is hung on its entry at the next pass (a `link`), and then it is steady.
    b.pass();
    let second = b.double.ops_sent(ROUTE_SHIPS);
    assert_eq!(second.len(), 2);
    assert_eq!(second[1].len(), 1);
    assert_eq!(second[1][0].get("op").and_then(Value::as_str), Some("link"));
    assert!(b.double.ships().iter().all(|s| s.external.is_some()));
    let before = b.double.bodies().len();
    b.pass();
    assert_eq!(b.double.bodies().len(), before, "steady");
}

#[test]
fn a_ship_removed_here_is_asked_about_and_one_removed_over_there_is_not_made_again_without_consent() {
    let b = bench("ships-removed", &[SETTING_SHIPS]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge"), ship("Cutlass Black", "Drake", "pledge")]);
    b.pass();
    let ext_cutlass = external_of(&ship_entry("Cutlass Black", "Drake"));
    let ext_avenger = external_of(&ship_entry("Avenger Titan", "Aegis Dynamics"));
    // Removed here: asked about, not removed over there.
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    assert_eq!(b.double.ships().len(), 2);
    let state = b.state();
    let ships = state.iter().find(|(k, _)| k == "ships").map(|(_, v)| v.clone()).expect("ships state");
    assert!(ships.get("local_removed").and_then(|l| l.get(&ext_cutlass)).is_some());
    assert!(b.sync.decide(decisions::ships_release(vec![ext_cutlass.clone()])));
    b.pass();
    assert_eq!(b.double.ships().len(), 1);
    assert_eq!(count(&b.counts("ships"), "removed"), 1);
    // Removed over there: not made again by itself.
    let avenger_id = b.double.ships().iter().find(|s| s.type_name == "Avenger Titan").expect("avenger").id.clone();
    b.double.remove_ship_elsewhere(&avenger_id);
    b.pass();
    assert!(b.double.ships().is_empty(), "the entry here stays, the ship over there is not made again");
    assert_eq!(b.hangar_ships().len(), 1);
    let state = b.state();
    let ships = state.iter().find(|(k, _)| k == "ships").map(|(_, v)| v.clone()).expect("ships state");
    let elsewhere = ships.get("removed_elsewhere").cloned().unwrap_or(Value::Null);
    assert_eq!(elsewhere, Value::Array(vec![Value::str(&ext_avenger)]));
    // With consent it is made again.
    assert!(b.sync.decide(decisions::ships_override(vec![ext_avenger.clone()])));
    b.pass();
    assert_eq!(b.double.ships().len(), 1);
}

fn ships_state(b: &Bench, key: &str) -> Value {
    let state = b.state();
    let ships = state.iter().find(|(k, _)| k == "ships").map(|(_, v)| v.clone()).expect("ships state");
    ships.get(key).cloned().unwrap_or(Value::Null)
}

/// An import that fills in the maker of an entry: the entry keeps its identifier, the ship over there stays the
/// one it is linked to and no second one is made.
#[test]
fn a_ship_change_set_held_by_busy_loaners_keeps_its_key_and_is_tried_again() {
    let b = bench("ships-key", &[SETTING_SHIPS]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.double.fail(ROUTE_SHIPS, 409, "HANGAR_LOANERS_BUSY", None, 1);
    b.pass();
    assert!(b.double.ships().is_empty(), "nothing written while busy");
    let keys = |b: &Bench| {
        let state = b.state();
        let kept = state.iter().find(|(k, _)| k == "kept_keys").map(|(_, v)| v.clone());
        kept.as_ref().and_then(|k| k.get(ROUTE_SHIPS)).and_then(Value::as_object).map(Vec::len)
    };
    assert_eq!(keys(&b), Some(1), "kept until an answer comes");
    b.later(11);
    b.pass();
    assert_eq!(b.double.ships().len(), 1, "made once");
    assert_eq!(keys(&b), None, "answered: gone");
}

#[test]
fn a_maker_filled_in_later_keeps_the_ship_it_is_linked_to() {
    let b = bench("ships-maker-later", &[SETTING_SHIPS]);
    b.save_hangar(vec![ship("Avenger Titan", "", "pledge")]);
    b.pass();
    assert_eq!(b.double.ships().len(), 1);
    let entry = b.hangar_ships().into_iter().next().expect("entry");
    let kept = entry.iter().find(|(k, _)| k == "kennung").and_then(|(_, v)| v.as_str()).unwrap_or("").to_string();
    assert!(kept.starts_with("vk-"), "the entry keeps its identifier: {entry:?}");
    let mut filled = entry.clone();
    map_set(&mut filled, "hersteller", Value::str("Aegis Dynamics"));
    b.save_hangar(vec![Value::Object(filled)]);
    b.pass();
    b.pass();
    let ships = b.double.ships();
    assert_eq!(ships.len(), 1, "no second ship over there");
    assert_eq!(ships[0].external.as_deref(), Some(kept.as_str()));
    assert_eq!(ships_state(&b, "local_removed"), Value::Object(Map::new()), "nothing counts as removed here");
}

/// Two ships here of a type the Basetool does not tell apart: one entry over there. When that one is removed
/// over there, the card of ships removed over there does not keep one that can never come back.
#[test]
fn a_ship_whose_type_another_one_holds_is_no_ship_removed_over_there() {
    let b = bench("ships-type-held", &[SETTING_SHIPS]);
    b.double.add_ship_type_name("bt-ship-avenger", "Aegis Avenger Titan Renegade");
    let titan = ship("Avenger Titan", "Aegis Dynamics", "pledge");
    b.save_hangar(vec![titan.clone()]);
    b.pass();
    let id = b.double.ships()[0].id.clone();
    b.double.remove_ship_elsewhere(&id);
    b.pass();
    let ext_titan = external_of(&ship_entry("Avenger Titan", "Aegis Dynamics"));
    assert_eq!(ships_state(&b, "removed_elsewhere"), Value::Array(vec![Value::str(&ext_titan)]));
    // A second ship of the same type comes in and is made over there: now it holds the type.
    b.save_hangar(vec![titan, ship("Avenger Titan Renegade", "Aegis Dynamics", "pledge")]);
    b.pass();
    assert_eq!(b.double.ships().len(), 1, "one entry per type");
    // Consent for the first one can never make it again: it is off the card, nothing is made twice.
    assert!(b.sync.decide(decisions::ships_override(vec![ext_titan.clone()])));
    b.pass();
    b.pass();
    assert_eq!(b.double.ships().len(), 1, "never two of the type over there");
    assert_eq!(ships_state(&b, "removed_elsewhere"), Value::Array(Vec::new()), "the card is empty");
    assert_eq!(ships_state(&b, "overrides"), Value::Array(Vec::new()), "no consent stays waiting");
}

fn ship_entry(name: &str, maker: &str) -> Map {
    match ship(name, maker, "pledge") {
        Value::Object(map) => map,
        _ => unreachable!(),
    }
}

/// The `shipType` of every `upsert` sent so far.
fn types_sent(b: &Bench) -> Vec<Value> {
    b.double.ops_sent(ROUTE_SHIPS).into_iter().flatten().filter_map(|op| op.get("shipType").cloned()).collect()
}

/// The ship of the hangar is created as the type the Basetool knows under its full name, by `bt` alone.
fn created_as(case: &str, name: &str, maker: &str, full: &str) {
    let b = bench(case, &[SETTING_SHIPS]);
    b.double.add_ship_type_name("bt-wanted", full);
    b.save_hangar(vec![ship(name, maker, "pledge")]);
    b.pass();
    let counts = b.counts("ships");
    assert_eq!((count(&counts, "created"), count(&counts, "unresolved")), (1, 0), "{name}: {counts:?}");
    let only_bt = Value::Object(vec![("bt".into(), Value::str("bt-wanted"))]);
    assert_eq!(types_sent(&b), [only_bt], "{name}");
}

#[test]
fn a_ship_type_is_asked_for_with_the_makers_word() {
    created_as("ships-carrack", "Carrack", "Anvil Aerospace", "Anvil Carrack");
    created_as("ships-misc", "Starlancer TAC", "Musashi Industrial & Starflight Concern", "MISC Starlancer TAC");
    created_as("ships-rsi", "Polaris", "Roberts Space Industries", "RSI Polaris");
    created_as("ships-co", "Nomad", "Consolidated Outland", "C.O. Nomad");
}

#[test]
fn a_makers_word_already_in_the_name_is_not_said_twice() {
    created_as("ships-twice", "Mirai Guardian QI", "Mirai", "Mirai Guardian QI");
    created_as("ships-twice-co", "C.O. Nomad", "Consolidated Outland", "C.O. Nomad");
    created_as("ships-no-maker", "Anvil Carrack", "", "Anvil Carrack");
}

#[test]
fn an_answer_under_another_name_is_not_taken() {
    let b = bench("ships-other-name", &[SETTING_SHIPS]);
    b.double.add_ship_type_name("bt-expedition", "Anvil Carrack Expedition");
    b.double.add_ship_record("bt-expedition", "ANVL_Carrack");
    let mut carrack = ship_entry("Carrack", "Anvil Aerospace");
    map_set(&mut carrack, "kurz", Value::str("ANVL_Carrack"));
    b.save_hangar(vec![Value::Object(carrack)]);
    b.pass();
    let counts = b.counts("ships");
    assert_eq!((count(&counts, "created"), count(&counts, "unresolved")), (0, 1), "{counts:?}");
    assert!(types_sent(&b).is_empty());
}

#[test]
fn a_hangar_file_that_cannot_be_read_is_left_alone() {
    let b = bench("ships-broken", &[SETTING_SHIPS]);
    let path = b.paths.app_file(versekit_core::hangar::FILE);
    std::fs::write(&path, "{kaputt").expect("file");
    b.double.add_ship("Prospector", Some("fremd"), months(0), "");
    b.pass();
    assert_eq!(count(&b.counts("ships"), "unreadable"), 1);
    assert_eq!(std::fs::read_to_string(&path).expect("file"), "{kaputt");
    assert!(!b.double.seen().iter().any(|line| line.contains("/me/ships")));
}

#[test]
fn a_change_of_the_insurance_over_there_comes_in_after_the_first_agreement() {
    let b = bench("ships-insurance", &[SETTING_SHIPS]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    let id = b.double.ships()[0].id.clone();
    // The member buys more months in the browser; here nothing changed since the last sync.
    b.double.set_insurance(&id, months(24));
    b.pass();
    let local = b.hangar_ships();
    let titan = ship_named(&local, "Avenger Titan").expect("avenger");
    assert_eq!(titan.iter().find(|(k, _)| k == "versicherung").map(|(_, v)| v.clone()), Some(Value::int(24)));
    assert_eq!(
        titan.iter().find(|(k, _)| k == "versicherung_basetool").map(|(_, v)| v.clone()),
        Some(Value::Bool(true)),
        "later imports leave an insurance from the Basetool alone"
    );
}

// ----------------------------------------------------------------- faults

#[test]
fn maintenance_with_retry_after_is_a_retry_and_the_connection_stays() {
    let b = bench("fault-503", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.double.fail("", 503, "SERVICE_UNAVAILABLE", Some(120), 1);
    let error = b.sync.pass_now().expect_err("maintenance");
    assert_eq!(error.code, "SERVICE_UNAVAILABLE");
    assert_eq!(error.status, 503);
    assert_eq!(error.retry_after, Some(120));
    assert_eq!(error.action(), versekit_core::basetool::error::Action::Retry);
    assert!(b.sync.connection().connected(), "the connection stays");
    assert_eq!(b.sync.status().get().1.expect("status").phase, Phase::Error);
    b.double.heal();
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"], "the next pass goes through");
}

#[test]
fn a_refused_token_with_405_keeps_the_connection_and_invalid_grant_ends_it() {
    let b = bench("fault-token", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.double.fail_token(405, "", 1);
    let error = b.sync.pass_now().expect_err("no token");
    assert_eq!(error.code, "TOKEN_FAILED");
    assert_eq!(error.status, 405);
    assert_eq!(error.action(), versekit_core::basetool::error::Action::Retry, "a 405 is tried again by itself");
    assert!(b.sync.connection().connected(), "the refresh token is kept");
    b.double.heal();
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"]);
    b.double.fail_token(400, "invalid_grant", 1);
    // The access token is still valid: let the time run so that it has to be renewed.
    b.skew.fetch_add(1000, Ordering::SeqCst);
    let error = b.sync.pass_now().expect_err("revoked");
    assert_eq!(error.code, "invalid_grant");
    assert_eq!(error.action(), versekit_core::basetool::error::Action::Relogin);
    assert!(!b.sync.connection().connected(), "the refresh token is forgotten");
}

#[test]
fn a_missing_installation_id_stops_the_pass_with_its_own_code() {
    let b = bench("fault-id", &[SETTING_BLUEPRINTS]);
    b.double.script_no_installation(true);
    let error = b.sync.pass_now().expect_err("no id");
    assert_eq!(error.code, "INSTALLATION_ID_MISSING");
    let _ = (ROUTE_SHIPS, ROUTE_STOCK, SETTING_SHIPS, SETTING_STOCK);
}

#[test]
fn a_blueprint_the_basetool_knows_under_no_name_stays_only_here_is_counted_and_asked_again_only_after_a_day() {
    use versekit_core::basetool::overview::area_lines;
    use versekit_core::language::{Arg, tf};
    let b = bench("bp-unknown", &[SETTING_BLUEPRINTS]);
    b.add_local("Name Von Nirgendwo", "hand");
    b.pass();
    let counts = b.counts("blueprints");
    assert_eq!((count(&counts, "unresolved"), count(&counts, "added")), (1, 0), "{counts:?}");
    assert!(!b.double.blueprint_names().iter().any(|n| n.contains("Nirgendwo")), "never sent under a made-up name");
    assert!(b.local_names().iter().any(|n| n.contains("Nirgendwo")), "it stays here");
    let status = b.sync.status().get().1.expect("status");
    let lines = area_lines(SETTING_BLUEPRINTS, &status.counts, &b.state(), None);
    assert!(lines.contains(&tf("s_btv_unbekannt", &[("n", Arg::Int(1))])), "{lines:?}");
    // Asked again after a day, not at every pass.
    let questions = |b: &Bench| b.double.seen().iter().filter(|r| r.starts_with("POST /catalog/resolve")).count();
    let before = questions(&b);
    assert!(before > 0, "the first pass asked");
    b.pass();
    assert_eq!(questions(&b), before, "the answer is remembered");
    b.skew.store(86_400 + 600, Ordering::SeqCst);
    b.pass();
    assert!(questions(&b) > before, "after a day the question goes out again");
}

/// The lines under an area after the last pass.
fn lines_of(b: &Bench, setting: &str) -> Vec<String> {
    let status = b.sync.status().get().1.expect("status");
    versekit_core::basetool::overview::area_lines(setting, &status.counts, &b.state(), None)
}

fn said(key: &str, n: i64) -> String {
    use versekit_core::language::{Arg, tf};
    tf(key, &[("n", Arg::Int(n))])
}

#[test]
fn the_notes_after_a_stock_pass_tell_about_offers_and_rows_that_moved_and_refusals() {
    let b = bench("stock-notes", &[SETTING_STOCK]);
    // A medpen in the raw stock stands in the wrong store: it moves to the trade stock; iron goes out.
    b.save_stock(&[raw_row("Iron", 3.0, 500, "Orbituary"), raw_row("Medpen", 2.0, 0, "Lorville")], &[]);
    b.double.set_lot("Medpen", "Lorville", 0, false, 2.0);
    b.double.script_effect(ROUTE_STOCK, "offersReduced", 2);
    b.double.script_effect(ROUTE_STOCK, "offersRemoved", 1);
    b.pass();
    let lines = lines_of(&b, SETTING_STOCK);
    assert!(lines.contains(&said("s_btv_lager_angebote", 3)), "{lines:?}");
    assert!(lines.contains(&said("s_btv_lager_umgezogen", 1)), "{lines:?}");
    // The overview of the lots over there and the line of what went and came.
    assert!(lines.contains(&said("s_btv_lager_ueberblick", 2)), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("Angebote") && l.contains("abgelehnt")), "no refusal, no line");
}

#[test]
fn the_notes_after_a_hangar_pass_tell_about_lost_missions_and_the_unit_of_the_basetool_that_wins() {
    let b = bench("hangar-notes", &[SETTING_SHIPS]);
    b.double.set_units(&[("u1", "Alpha"), ("u2", "Beta")]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    b.pass();
    let id = b.double.ships()[0].id.clone();
    // Both sides moved the ship to a unit since the last sync: the Basetool wins.
    let path = b.paths.app_file(versekit_core::hangar::FILE);
    let mut data = versekit_core::hangar::load(&path);
    versekit_core::hangar::edit_ships(&mut data, |ships| {
        map_set(&mut ships[0], "einheit", Value::str("u1"));
        // A second ship to create over there: that change set reports the missions that lost a ship.
        ships.push(ship_entry("Cutlass Black", "Drake"));
    });
    assert!(versekit_core::hangar::write(&path, &data));
    b.double.set_ship_unit(&id, Some("u2"));
    b.double.script_effect(ROUTE_SHIPS, "detachedFromMissions", 2);
    b.pass();
    let counts = b.counts("ships");
    let lines = lines_of(&b, SETTING_SHIPS);
    assert_eq!(count(&counts, "unit_taken"), 1, "{counts:?}");
    assert!(lines.contains(&said("s_btv_einheit_uebernommen", 1)), "{lines:?}");
    let ship = ship_named(&b.hangar_ships(), "Avenger Titan").cloned().expect("ship");
    assert_eq!(ship.iter().find(|(k, _)| k == "einheit").map(|(_, v)| v.clone()), Some(Value::str("u2")));
    assert_eq!(count(&counts, "detached"), 2, "{counts:?}");
    assert!(lines.contains(&said("s_btv_hangar_missionen", 2)), "{lines:?}");
}

#[test]
fn a_unit_the_basetool_refuses_is_counted_said_under_the_area_and_the_unit_over_there_is_taken() {
    let b = bench("hangar-unit-refused", &[SETTING_SHIPS]);
    b.double.set_units(&[("u1", "Alpha"), ("u2", "Beta")]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    b.pass();
    let id = b.double.ships()[0].id.clone();
    // Over there the ship stands in Beta; here it is moved to Alpha, and the Basetool refuses that unit.
    b.double.set_ship_unit(&id, Some("u2"));
    b.pass();
    let unit_here = |b: &Bench| {
        let ship = ship_named(&b.hangar_ships(), "Avenger Titan").cloned().expect("ship");
        ship.iter().find(|(k, _)| k == "einheit").map(|(_, v)| v.clone())
    };
    assert_eq!(unit_here(&b), Some(Value::str("u2")), "the unit of the Basetool came over first");
    let path = b.paths.app_file(versekit_core::hangar::FILE);
    let mut data = versekit_core::hangar::load(&path);
    versekit_core::hangar::edit_ships(&mut data, |ships| map_set(&mut ships[0], "einheit", Value::str("u1")));
    assert!(versekit_core::hangar::write(&path, &data));
    b.double.refuse_unit(&id, "ORG_UNIT_NOT_ALLOWED");
    let sent_before = b.double.ops_sent(ROUTE_SHIPS).len();
    b.pass();
    let sent = b.double.ops_sent(ROUTE_SHIPS);
    assert!(
        sent[sent_before..].iter().flatten().any(|op| op.get("orgUnit").and_then(Value::as_str) == Some("u1")),
        "the unit went out: {sent:?}"
    );
    let counts = b.counts("ships");
    assert_eq!(count(&counts, "unit_refused"), 1, "{counts:?}");
    assert_eq!(count(&counts, "rejected"), 0, "a refused unit is no refused change: {counts:?}");
    let lines = lines_of(&b, SETTING_SHIPS);
    assert!(lines.contains(&said("s_btv_einheit_abgelehnt", 1)), "{lines:?}");
    assert!(!lines.contains(&said("s_btv_einheit_uebernommen", 1)), "{lines:?}");
    assert_eq!(b.double.ships()[0].unit.as_deref(), Some("u2"), "the Basetool kept its unit");
    assert_eq!(unit_here(&b), Some(Value::str("u2")), "the hangar takes the unit of the Basetool");
    // The next pass has nothing to send for it and nothing to say.
    let sent_before = b.double.ops_sent(ROUTE_SHIPS).len();
    b.pass();
    assert_eq!(b.double.ops_sent(ROUTE_SHIPS).len(), sent_before, "the refused unit does not go out again");
    assert_eq!(count(&b.counts("ships"), "unit_refused"), 0);
}

#[test]
fn the_report_line_of_the_basetool_names_connection_rights_last_pass_and_refusal_only_with_an_area_on() {
    use versekit_core::language::Lang;
    use versekit_core::report_facts::basetool_line;
    let b = bench("report-line", &[SETTING_SHIPS]);
    assert_eq!(
        basetool_line(&b.paths, Lang::De, None).as_deref(),
        Some("Verbindung aus · Rechte — · zuletzt abgeglichen — · letzte Absage —"),
        "switched on, no sync of the program"
    );
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    let line = basetool_line(&b.paths, Lang::De, Some(&b.sync)).expect("a line");
    // The rights of the login, sorted, without the prefix.
    assert!(
        line.starts_with("Verbindung an · Rechte blueprints.read, blueprints.write, connect, hangar.read"),
        "{line}"
    );
    assert!(!line.contains("exchange.") && !line.contains("zuletzt abgeglichen —"), "{line}");
    assert!(line.ends_with("letzte Absage —"), "{line}");
    let stamp = line.split("zuletzt abgeglichen ").nth(1).and_then(|rest| rest.split(" · ").next()).unwrap_or("");
    assert_eq!(stamp.len(), "2026-10-30 12:00:00".len(), "{line}");
    // The code of a refusal stands at the end.
    b.double.fail("/me/ships", 503, "MAINTENANCE", None, 5);
    let _ = b.sync.pass_now();
    let line = basetool_line(&b.paths, Lang::En, Some(&b.sync)).expect("a line");
    assert!(line.starts_with("connection on") && line.ends_with("MAINTENANCE"), "{line}");
    b.double.heal();
    // Nobody who switched no area on gets the line.
    assert!(b.paths.set_setting(SETTING_SHIPS, Value::Bool(false)));
    assert_eq!(basetool_line(&b.paths, Lang::De, Some(&b.sync)), None);
}

#[test]
fn the_sync_takes_over_into_the_stock_only_when_the_page_does_not_hold_the_lock() {
    use std::sync::atomic::AtomicBool;
    let b = bench("stock-lock", &[SETTING_STOCK]);
    b.save_stock(&[], &[]);
    b.double.set_lot("Copper", "Area18", 100, false, 4.0);
    let guard = versekit_core::stock::lock();
    let done = Arc::new(AtomicBool::new(false));
    let worker = {
        let (sync, done) = (b.sync.clone(), done.clone());
        std::thread::spawn(move || {
            sync.pass_now().expect("a pass");
            done.store(true, Ordering::SeqCst);
        })
    };
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert!(!done.load(Ordering::SeqCst), "the pass waits for the page");
    assert!(b.raw().is_empty(), "nothing written while the page holds the files");
    drop(guard);
    worker.join().expect("the pass ends");
    assert!(find_row(&b.raw(), "material", "Copper").is_some(), "taken over once the page let go");
}

fn titanium_row(amount: f64) -> versekit_core::basetool::stock_split::RowRef {
    versekit_core::basetool::stock_split::RowRef {
        lookup: "Titanium".into(),
        raw: true,
        item: false,
        quality: Some(600),
        place: "Area18".into(),
        stolen: false,
        amount,
    }
}

#[test]
fn a_share_goes_into_the_pool_of_a_unit_and_comes_back_and_each_refusal_keeps_its_reason() {
    use versekit_core::basetool::stock_split::{Failure, attach, send, share_op, snapshot, unshare_op};
    let b = bench("stock-split", &[SETTING_STOCK]);
    b.save_stock(&[raw_row("Titanium", 10.0, 600, "Area18")], &[]);
    b.double.set_units(&[("u1", "Alpha")]);
    b.double.set_lot("Titanium", "Area18", 600, false, 10.0);
    b.pass();
    let snap = snapshot(&b.state()).expect("the stock was synced");
    let shares = attach(&[titanium_row(10.0)], Some(&snap));
    assert_eq!((shares[0].personal, shares[0].shared), (10.0, 0.0));
    let lot = snap.lots.get(shares[0].lot.as_ref().expect("a lot")).expect("the lot").clone();

    send(&b.sync, &share_op(&lot, "u1", 4.0)).expect("shared");
    assert_eq!(b.double.lots()[0].pools, vec![("u1".to_string(), 4.0)]);
    let after = b.double.ops_sent(ROUTE_STOCK).len();
    b.pass();
    let snap = snapshot(&b.state()).expect("snapshot");
    let shares = attach(&[titanium_row(10.0)], Some(&snap));
    assert_eq!((shares[0].personal, shares[0].shared), (6.0, 4.0), "the new split came with the feed");
    assert_eq!(b.double.ops_sent(ROUTE_STOCK).len(), after, "the share is no change of the own stock");
    assert_eq!(b.double.lots()[0].amount, 10.0);
    assert_eq!(amount(&b.raw()[0]), 10.0, "the own file stays as it was");

    let lot = snap.lots.get(shares[0].lot.as_ref().expect("a lot")).expect("the lot").clone();
    // More than is personal, a stranger's unit, an old expectation: each its own reason.
    let refused = |op| match send(&b.sync, &op) {
        Err(Failure::Reason(reason)) => reason,
        other => panic!("{other:?}"),
    };
    assert_eq!(refused(share_op(&lot, "u1", 7.0)), "QUANTITY_ABOVE_EXPECTED");
    assert_eq!(refused(share_op(&lot, "u9", 1.0)), "NOT_A_MEMBER");
    assert_eq!(refused(unshare_op(&lot, "u1", 5.0)), "QUANTITY_ABOVE_EXPECTED");
    let stale = share_op(&lot, "u1", 1.0);
    send(&b.sync, &unshare_op(&lot, "u1", 4.0)).expect("taken back");
    assert_eq!(b.double.lots()[0].pools, Vec::<(String, f64)>::new());
    assert_eq!(refused(stale), "VERSION_CONFLICT", "the personal part is no longer what the page showed");
}

/// A game folder with a language file that knows the ship, so the entry has a key for its own name.
fn game_with_ship_names(b: &Bench) {
    let game = format!("{}/Spiel", b.dir);
    let folder = format!("{game}/data/Localization/german_(germany)");
    std::fs::create_dir_all(&folder).expect("language folder");
    std::fs::write(format!("{game}/Game.log"), "").expect("log");
    std::fs::write(format!("{folder}/global.ini"), "vehicle_NameAEGS_Avenger_Titan=Avenger Titan\n").expect("ini");
}

const TITAN_KEY: &str = "vehicle_NameAEGS_Avenger_Titan";

#[test]
fn a_name_changed_over_there_goes_into_the_names_file_and_calls_the_hook_once() {
    use std::sync::atomic::AtomicUsize;
    let calls = Arc::new(AtomicUsize::new(0));
    let hook: Arc<dyn Fn() + Send + Sync> = {
        let calls = calls.clone();
        Arc::new(move || {
            calls.fetch_add(1, Ordering::SeqCst);
        })
    };
    let b = bench_with_names("ships-names", &[SETTING_SHIPS], Some(hook));
    game_with_ship_names(&b);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no name came in yet");
    let id = b.double.ships().first().expect("the ship was created over there").id.clone();
    b.double.rename_ship(&id, "Rote Kuh");
    b.pass();
    let stand = versekit_core::asop::load(&b.paths.app_file(versekit_core::asop::FILE));
    assert_eq!(versekit_core::asop::entry(&stand, TITAN_KEY).0, "Rote Kuh");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    b.pass();
    assert_eq!(calls.load(Ordering::SeqCst), 1, "steady: nothing new, nothing written");
}

#[test]
fn an_own_name_goes_out_and_the_ready_mark_and_the_unit_come_back() {
    let b = bench("ships-fields", &[SETTING_SHIPS]);
    game_with_ship_names(&b);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    let path = b.paths.app_file(versekit_core::asop::FILE);
    assert_eq!(versekit_core::asop::store(&path, TITAN_KEY, "Blitz", false).0, versekit_core::asop::Stored::Written);
    b.pass();
    let ship = b.double.ships().into_iter().next().expect("created");
    assert_eq!(ship.name, "Blitz", "the own name goes out");
    b.double.set_fitted(&ship.id, true);
    b.double.set_ship_unit(&ship.id, Some("u7"));
    b.pass();
    let local = b.hangar_ships();
    let entry = ship_named(&local, "Avenger Titan").expect("entry");
    let get = |key: &str| entry.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    assert_eq!(get("einsatzbereit"), Some(Value::Bool(true)));
    assert_eq!(get("einheit"), Some(Value::str("u7")));
}

/// The Basetool folds a ship type into another: the linked ship keeps its link and carries the new type, the
/// entry here counts for the new type, and a second entry of that type is neither created nor taken in twice.
#[test]
fn a_folded_ship_type_keeps_the_linked_ship_and_makes_no_double() {
    let b = bench("ships-merge", &[SETTING_SHIPS]);
    b.double.add_ship_type_name("bt-ship-titan", "Titan");
    b.double.add_ship_type_name("bt-ship-titan", "Aegis Titan");
    b.save_hangar(vec![ship("Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    let ships = b.double.ships();
    assert_eq!(ships.len(), 1, "created");
    let id = ships[0].id.clone();
    b.double.merge_ship_type("Titan", "Avenger Titan");
    b.pass();
    let ships = b.double.ships();
    assert_eq!((ships.len(), ships[0].id.as_str(), ships[0].type_bt.as_str()), (1, id.as_str(), "bt-ship-avenger"));
    assert!(ships[0].external.is_some(), "still linked");
    assert_eq!(b.hangar_ships().len(), 1, "nothing taken in");
    let merged = ships_state(&b, "merged_types");
    assert_eq!(merged.get("bt-ship-titan").and_then(Value::as_str), Some("bt-ship-avenger"));
    let resolved = ships_state(&b, "resolved");
    assert!(
        resolved.as_object().is_some_and(|r| r.iter().all(|(_, bt)| bt.as_str() != Some("bt-ship-titan"))),
        "no entry keeps the old type: {resolved:?}"
    );
    // A second entry of the type the linked ship holds now: one entry per type, so no second ship over there.
    b.save_hangar(vec![ship("Titan", "Aegis Dynamics", "pledge"), ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    assert_eq!(b.double.ships().len(), 1, "no double over there: {:?}", b.double.ships());
    assert_eq!(count(&b.counts("ships"), "created"), 0);
    assert_eq!(b.hangar_ships().len(), 2, "nothing taken in");
}

fn ready(name: &str, maker: &str) -> Value {
    let mut entry = ship(name, maker, "pledge");
    if let Value::Object(pairs) = &mut entry {
        map_set(pairs, "einsatzbereit", Value::Bool(true));
    }
    entry
}

/// A concept ship of the hangar goes out like any other, without an `origin`; its ready tick, which the Basetool
/// never keeps for it, is not sent again at every pass.
#[test]
fn a_concept_ship_is_sent_without_an_origin_and_its_ready_tick_does_not_loop() {
    let b = bench("ships-concept", &[SETTING_SHIPS]);
    b.double.add_concept_type("Drake Kraken", true);
    b.save_hangar(vec![marked(ready("Kraken", "Drake"))]);
    b.pass();
    let sent = b.double.ops_sent(ROUTE_SHIPS);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0][0].get("op").and_then(Value::as_str), Some("upsert"));
    assert_eq!(sent[0][0].get("origin"), None);
    assert_eq!(b.double.ships().len(), 1);
    // The Basetool never marks a concept ship ready.
    let id = b.double.ships()[0].id.clone();
    b.double.set_fitted(&id, false);
    b.pass();
    b.pass();
    assert_eq!(b.double.ops_sent(ROUTE_SHIPS).len(), 1, "nothing more goes out");
    let entry = b.hangar_ships().into_iter().next().expect("entry");
    assert!(entry.iter().any(|(k, v)| k == "einsatzbereit" && *v == Value::Bool(true)), "the tick here stays");
}

#[test]
fn a_type_nobody_may_hold_is_not_sent_and_is_asked_for_again_a_day_later() {
    let b = bench("ships-closed", &[SETTING_SHIPS]);
    b.double.add_concept_type("RSI Galaxy", false);
    b.save_hangar(vec![ship("Galaxy", "RSI", "pledge")]);
    b.pass();
    b.pass();
    assert!(b.double.ops_sent(ROUTE_SHIPS).is_empty(), "no create for it");
    assert_eq!(count(&b.counts("ships"), "rejected"), 1);
    let ext = external_of(&ship_entry("Galaxy", "RSI"));
    assert_eq!(ships_state(&b, "rejected").get(&ext).and_then(Value::as_str), Some("SHIP_TYPE_NOT_HOLDABLE"));
    let asked = |b: &Bench| b.double.seen().iter().filter(|r| r.contains("/catalog/resolve")).count();
    let before = asked(&b);
    b.later(86401);
    b.pass();
    assert_eq!(asked(&b), before + 1);
}

/// The entry as an export of the pledges leaves it.
fn marked(mut entry: Value) -> Value {
    if let Value::Object(pairs) = &mut entry {
        map_set(pairs, "aus_pledges", Value::Bool(true));
    }
    entry
}

fn origins_sent(b: &Bench) -> Vec<Option<String>> {
    let sent = b.double.ops_sent(ROUTE_SHIPS);
    sent.iter().flatten().map(|op| op.get("origin").and_then(Value::as_str).map(str::to_string)).collect()
}

#[test]
fn a_ship_from_the_pledges_is_created_with_the_origin_pledge() {
    set_thread_language(Choice::De);
    let b = bench("ships-origin-new", &[SETTING_SHIPS]);
    b.save_hangar(vec![marked(ship("Avenger Titan", "Aegis Dynamics", "pledge"))]);
    b.pass();
    assert_eq!(origins_sent(&b), vec![Some("PLEDGE".to_string())]);
    b.pass();
    assert_eq!(origins_sent(&b).len(), 1, "said once, nothing more goes out");
}

#[test]
fn an_unknown_origin_over_there_is_said_once() {
    set_thread_language(Choice::De);
    let b = bench("ships-origin-unknown", &[SETTING_SHIPS]);
    let id = b.double.add_ship("Avenger Titan", None, json(r#"{"kind": "MONTHS", "months": 0}"#), "");
    b.save_hangar(vec![marked(ship("Avenger Titan", "Aegis Dynamics", "pledge"))]);
    for _ in 0..4 {
        b.pass();
    }
    let sent = origins_sent(&b);
    assert_eq!(sent.iter().filter(|o| o.is_some()).count(), 1, "{sent:?}");
    assert_eq!(b.double.ships().iter().find(|s| s.id == id).expect("ship").origin, "PLEDGE");
}

#[test]
fn an_origin_the_member_chose_is_never_overwritten() {
    set_thread_language(Choice::De);
    let b = bench("ships-origin-chosen", &[SETTING_SHIPS]);
    let id = b.double.add_ship("Avenger Titan", None, json(r#"{"kind": "MONTHS", "months": 0}"#), "");
    b.double.set_origin(&id, "IN_GAME");
    let mut entry = marked(ship("Avenger Titan", "Aegis Dynamics", "pledge"));
    if let Value::Object(pairs) = &mut entry {
        map_set(pairs, "lti", Value::Bool(true));
    }
    b.save_hangar(vec![entry]);
    b.pass();
    b.pass();
    let sent = origins_sent(&b);
    assert!(sent.len() > 1, "the link and the insurance go out: {sent:?}");
    assert!(sent.iter().all(Option::is_none), "{sent:?}");
    assert_eq!(b.double.ships()[0].origin, "IN_GAME");
}

#[test]
fn a_ship_from_a_fleetyards_list_or_entered_by_hand_goes_without_an_origin() {
    set_thread_language(Choice::De);
    let b = bench("ships-origin-list", &[SETTING_SHIPS]);
    let mut listed = ship("Cutlass Black", "Drake", "liste");
    if let Value::Object(pairs) = &mut listed {
        map_set(pairs, "quelle", Value::str("Fleetyards"));
    }
    b.save_hangar(vec![listed, ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    b.pass();
    assert_eq!(origins_sent(&b), vec![None, None]);
}

#[test]
fn new_terms_stop_the_pass_at_the_service_document_and_ask_to_accept_them() {
    set_thread_language(Choice::De);
    let b = bench("fault-terms", &[SETTING_SHIPS]);
    b.double.fail("", 403, "TERMS_NOT_ACCEPTED", None, 1);
    let error = b.sync.pass_now().expect_err("refused");
    assert_eq!((error.code.as_str(), error.status), ("TERMS_NOT_ACCEPTED", 403));
    let text = versekit_core::basetool::error::error_text(&error.code);
    assert!(text.contains("Öffne das Basetool"), "{text}");
    b.pass();
}

/// 19.12.2026: after a patch the Basetool refused the stock and ship change sets with `RELOCATION_PENDING` (409) until
/// the member chose a new home location over there. The text said "try again later"; waiting never helped. Now the two
/// areas pause with their local data kept, the other areas go on, the text names the way, and the next pass sends
/// what was held back once the Basetool takes it.
#[test]
fn a_pending_home_location_pauses_stock_and_ships_keeps_their_data_and_the_rest_goes_on() {
    set_thread_language(Choice::De);
    let b = bench("relocation", &[SETTING_STOCK, SETTING_SHIPS, SETTING_BLUEPRINTS]);
    b.save_stock(&[raw_row("Gold", 3.0, 500, "Lorville")], &[]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.add_local("Aether Rifle", "hand");
    b.double.fail(ROUTE_STOCK, 409, "RELOCATION_PENDING", None, 1);
    b.double.fail(ROUTE_SHIPS, 409, "RELOCATION_PENDING", None, 1);
    b.pass();
    let status = b.sync.status().get().1.expect("status");
    assert_eq!(status.phase, Phase::Ok, "no error of the pass: the other areas went on");
    assert_eq!(status.code, "RELOCATION_PENDING", "the connection page says why");
    for area in ["stock", "ships"] {
        assert_eq!(
            b.counts(area).iter().find(|(k, _)| k == "error").and_then(|(_, v)| v.as_str()),
            Some("RELOCATION_PENDING")
        );
    }
    assert_eq!(b.posts(ROUTE_BLUEPRINTS), 1, "the blueprints are not held up");
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 500, false), 0.0, "nothing written");
    assert!(b.double.ships().is_empty(), "nothing written");
    assert_eq!(b.hangar_ships().len(), 1, "the local ship stays");
    // The text names the way, not "later".
    let said = versekit_core::basetool::error::error_text("RELOCATION_PENDING");
    assert!(said.contains("Home Location") && !said.contains("später"), "{said}");
    // The page of the hangar says it too, as a failure of its area.
    let state = b.state();
    let (line, verdict) = versekit_core::basetool::overview::sync_result(&status, &state, Some(SETTING_SHIPS), 0.0);
    assert_eq!((line.as_str(), verdict), (said.as_str(), versekit_core::basetool::overview::Verdict::Failed));
    // The member chose over there: the next pass sends what was held back, and the code is gone.
    b.pass();
    let status = b.sync.status().get().1.expect("status");
    assert_eq!(status.code, "");
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 500, false), 3.0);
    assert_eq!(b.double.ships().len(), 1);
}

fn json(text: &str) -> Value {
    versekit_core::jsonio::loads(text).expect("json")
}

#[test]
fn the_loaner_feed_is_followed_and_a_loaner_is_never_sent_as_a_ship() {
    let b = bench("ships-loaners", &[SETTING_SHIPS]);
    b.double.add_loaner("L1", json(r#"{"loanerId": "L1", "version": 1, "hidden": false}"#));
    b.double.add_loaner("L2", json(r#"{"loanerId": "L2", "version": 0, "hidden": true}"#));
    b.pass();
    assert_eq!(count(&b.counts("ships"), "loaners"), 1, "hidden ones are not counted");
    assert!(b.double.ops_sent(ROUTE_SHIPS).is_empty());
    assert!(b.hangar_ships().is_empty(), "no hangar entry is made of a loaner");
    b.double.end_loaner("L1");
    b.pass();
    let kept = ships_state(&b, "loaners");
    let server = kept.get("server").and_then(Value::as_object).expect("server");
    assert_eq!(server.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["L2"]);
}

/// The loaner over there with `id`, as the feed holds it.
fn held_loaner(double: &ExchangeDouble, id: &str) -> Value {
    double.loaners().into_iter().find(|(k, _)| k == id).map(|(_, v)| v).expect("held")
}

#[test]
fn the_loaner_scenarios_of_the_basetool_run_against_the_double_as_the_resource_tells_them() {
    let double = Arc::new(ExchangeDouble::new());
    let conn = double.connection(system_clock());
    double.add_ship_type_name("bt-hauler", "Hauler");
    let ship = double.add_ship("Hauler", Some("ext-1"), Value::Null, "Own");
    double.add_loaner(
        "L1",
        json(r#"{"loanerId": "L1", "version": 3, "hidden": false, "fitted": false, "location": {"name": "Area18"}}"#),
    );
    double.add_loaner("L2", json(r#"{"loanerId": "L2", "version": 0, "hidden": true}"#));
    double.add_loaner("L3", json(r#"{"loanerId": "L3", "version": 1, "hidden": false}"#));
    let mut keys = (1..).map(|n| format!("00000000-0000-4000-8000-{n:012}"));
    let mut send = |id: &str, what: &LoanerChange| -> Option<String> {
        let loaner = held_loaner_or(&double, id);
        change_loaner(&conn, &loaner, what, &keys.next().expect("key")).expect("sent")
    };

    // Hide and show set the mark; the same again is `unchanged` and says no reason.
    assert_eq!(send("L1", &LoanerChange::Hide), None);
    assert_eq!(held_loaner(&double, "L1").get("hidden"), Some(&Value::Bool(true)));
    assert_eq!(send("L1", &LoanerChange::Hide), None, "unchanged is no refusal");
    assert_eq!(send("L2", &LoanerChange::Show), None);
    assert_eq!(held_loaner(&double, "L2").get("hidden"), Some(&Value::Bool(false)));

    // A place and the fitted mark go with the version; the version grows by one.
    let moved = LoanerChange::Update { location: Some(json(r#"{"name": "Levski"}"#)), fitted: Some(true), unit: None };
    assert_eq!(send("L3", &moved), None);
    let after = held_loaner(&double, "L3");
    assert_eq!(after.get("location"), Some(&json(r#"{"name": "Levski"}"#)));
    assert_eq!(after.get("fitted"), Some(&Value::Bool(true)));
    assert_eq!(after.get("version"), Some(&Value::int(2)));
    assert_eq!(send("L3", &moved), None, "the same place and mark again is unchanged and keeps the version");
    assert_eq!(held_loaner(&double, "L3").get("version"), Some(&Value::int(2)));

    // A change on an old version is refused with its reason, nothing is written.
    let stale = json(r#"{"loanerId": "L3", "version": 1}"#);
    let refused = change_loaner(&conn, &stale, &moved, "00000000-0000-4000-8000-0000000000aa").expect("sent");
    assert_eq!(refused.as_deref(), Some("VERSION_CONFLICT"));
    assert_eq!(held_loaner(&double, "L3").get("version"), Some(&Value::int(2)));

    // A loaner the member never held, one that ended, and the id of an own ship.
    let unknown = json(r#"{"loanerId": "L9", "version": 0}"#);
    assert_eq!(
        change_loaner(&conn, &unknown, &LoanerChange::Hide, "00000000-0000-4000-8000-0000000000b1").unwrap().as_deref(),
        Some("UNMATCHED")
    );
    double.end_loaner("L2");
    let ended = json(r#"{"loanerId": "L2", "version": 0}"#);
    assert_eq!(
        change_loaner(&conn, &ended, &LoanerChange::Show, "00000000-0000-4000-8000-0000000000b2").unwrap().as_deref(),
        Some("REMOVED_ELSEWHERE")
    );
    let own_ship = json(&format!(r#"{{"loanerId": "{ship}", "version": 0}}"#));
    assert_eq!(
        change_loaner(&conn, &own_ship, &LoanerChange::Hide, "00000000-0000-4000-8000-0000000000b3")
            .unwrap()
            .as_deref(),
        Some("IS_SHIP")
    );

    // Busy: nothing written, the same key goes again and then works.
    double.fail(ROUTE_LOANER_CHANGES, 409, "HANGAR_LOANERS_BUSY", None, 1);
    let l3 = held_loaner(&double, "L3");
    let key = "00000000-0000-4000-8000-0000000000c1";
    let busy = change_loaner(&conn, &l3, &LoanerChange::Hide, key).expect_err("busy");
    assert_eq!(busy.code, "HANGAR_LOANERS_BUSY");
    assert_eq!(held_loaner(&double, "L3").get("hidden"), Some(&Value::Bool(false)), "nothing written while busy");
    assert_eq!(change_loaner(&conn, &l3, &LoanerChange::Hide, key).unwrap(), None);
    assert_eq!(held_loaner(&double, "L3").get("hidden"), Some(&Value::Bool(true)));
}

/// A loaner as the page holds it: the held one, or the bare entry of an id nobody holds.
fn held_loaner_or(double: &ExchangeDouble, id: &str) -> Value {
    double
        .loaners()
        .into_iter()
        .find(|(k, _)| k == id)
        .map_or_else(|| json(&format!(r#"{{"loanerId": "{id}", "version": 0}}"#)), |(_, v)| v)
}

#[test]
fn a_loaner_change_carries_the_place_and_goes_again_under_its_key_when_busy() {
    let double = Arc::new(ExchangeDouble::new());
    let conn = double.connection(system_clock());
    let loaner =
        json(r#"{"loanerId": "L1", "version": 3, "orgUnitVersion": 2, "location": {"name": "Area18", "other": 1}}"#);
    let update = LoanerChange::Update { location: None, fitted: Some(true), unit: Some(String::new()) };
    let op = loaner_op(&loaner, &update).expect("op");
    assert_eq!(
        op,
        json(
            r#"{"op": "update", "loanerId": "L1", "version": 3, "location": {"name": "Area18"}, "fitted": true, "orgUnit": null, "orgUnitVersion": 2}"#
        )
    );
    assert_eq!(loaner_op(&loaner, &LoanerChange::Hide), Some(json(r#"{"op": "hide", "loanerId": "L1"}"#)));
    double.fail(ROUTE_LOANER_CHANGES, 409, "HANGAR_LOANERS_BUSY", None, 1);
    let key = "11111111-2222-4333-8444-555555555555";
    let busy = send_loaner_changes(&conn, conn.config(), vec![op.clone()], key).expect_err("busy");
    assert_eq!(busy.code, "HANGAR_LOANERS_BUSY");
    let again = send_loaner_changes(&conn, conn.config(), vec![op], key).expect("sent");
    assert!(matches!(again, Sent::Answer(_)));
    let matrix = read_matrix(&conn).expect("matrix");
    assert_eq!((matrix.items.len(), matrix.possible.len()), (1, 2));
    assert_eq!(matrix.items[0].loaners, ["bt-loaner"]);
}

// ----------------------------------------------------- the same ship under two writings

/// The names the Basetool gives the types of the hangar below.
const THERE: [&str; 7] = [
    "Aegis Idris-P",
    "Kruger L-22 Alpha Wolf",
    "RSI Ursa Medivac",
    "Anvil C8R Pisces Rescue",
    "Anvil F8C Lightning",
    "Mirai Razor EX",
    "Arrastra",
];

fn pledge(name: &str, maker: &str, kurz: &str) -> Value {
    let mut entry = ship(name, maker, "pledge");
    if let Value::Object(pairs) = &mut entry {
        map_set(pairs, "kurz", Value::str(kurz));
    }
    entry
}

fn pledged_ships() -> Vec<Value> {
    vec![
        pledge("Idris-P Frigate", "Aegis Dynamics", "AEGS_Idris_P"),
        pledge("L-22 Alpha Wolf", "Kruger Intergalactic", "KRIG_L_22_Alpha_Wolf"),
        pledge("Ursa Medivac", "Roberts Space Industries", "RSI_Ursa"),
        pledge("C8R Pisces", "Anvil Aerospace", "ANVL_C8R_Pisces"),
        pledge("F8C Lightning", "", "ANVL_Lightning_F8C"),
        pledge("Razor EX", "Musashi Industrial & Starflight Concern", "MISC_Razor_EX"),
        pledge("Arrastra", "Roberts Space Industries", "RSI_Arrastra"),
        pledge("Gladius Valiant", "Aegis Dynamics", "AEGS_Gladius"),
    ]
}

/// The types over there, each with one ship of the member. The Basetool finds them by their class too; the Valiant
/// carries the class of the Gladius.
fn ships_over_there(b: &Bench) {
    for name in THERE.into_iter().chain(["Aegis Gladius"]) {
        b.double.add_ship(name, None, months(12), "");
    }
    for (name, kurz) in THERE.into_iter().chain(["Aegis Gladius"]).zip([
        "AEGS_Idris_P",
        "KRIG_L_22_Alpha_Wolf",
        "RSI_Ursa",
        "ANVL_C8R_Pisces",
        "ANVL_Lightning_F8C",
        "MISC_Razor_EX",
        "RSI_Arrastra",
        "AEGS_Gladius",
    ]) {
        b.double.add_ship_record(&format!("bt-ship-{}", name.to_lowercase().replace(' ', "-")), kurz);
    }
}

fn hangar_names(b: &Bench) -> Vec<String> {
    let mut names: Vec<String> = b
        .hangar_ships()
        .iter()
        .filter_map(|s| s.iter().find(|(k, _)| k == "name").and_then(|(_, v)| v.as_str()).map(str::to_string))
        .collect();
    names.sort();
    names
}

fn ops_of_kind(b: &Bench, kind: &str) -> usize {
    b.double
        .ops_sent(ROUTE_SHIPS)
        .iter()
        .flatten()
        .filter(|op| op.get("op").and_then(Value::as_str) == Some(kind))
        .count()
}

#[test]
fn a_ship_the_basetool_writes_differently_is_linked_and_not_taken_in_again() {
    let b = bench("ships-writings", &[SETTING_SHIPS]);
    ships_over_there(&b);
    let mut entries = pledged_ships();
    // What earlier passes took in beside the bought entries, with the variant that is a ship of its own.
    for name in THERE.into_iter().take(6).chain(["Aegis Gladius"]) {
        entries.push(ship(name, "", "basetool"));
    }
    b.save_hangar(entries);
    b.pass();
    let mut wanted: Vec<String> = [
        "Aegis Gladius",
        "Arrastra",
        "C8R Pisces",
        "F8C Lightning",
        "Gladius Valiant",
        "Idris-P Frigate",
        "L-22 Alpha Wolf",
        "Razor EX",
        "Ursa Medivac",
    ]
    .map(str::to_string)
    .to_vec();
    assert_eq!(hangar_names(&b), wanted);
    let counts = b.counts("ships");
    assert_eq!((count(&counts, "linked"), count(&counts, "created"), count(&counts, "taken")), (8, 0, 0), "{counts:?}");
    assert_eq!((ops_of_kind(&b, "remove"), ops_of_kind(&b, "upsert")), (0, 0), "nothing made, nothing removed");
    assert_eq!(b.double.ships().len(), 8);
    // The Valiant is another ship: the Basetool is not asked to take it for the Gladius.
    assert_eq!(count(&counts, "unresolved"), 1, "{counts:?}");
    b.pass();
    let sent = b.double.bodies().len();
    b.pass();
    wanted.sort();
    assert_eq!((b.double.bodies().len(), hangar_names(&b)), (sent, wanted), "steady");
    assert_eq!(ships_state(&b, "local_removed"), Value::Object(Map::new()));
}

/// The double was the linked one: the link goes over to the bought entry, nothing is removed or made over there.
#[test]
fn the_link_of_a_double_goes_over_to_the_bought_entry() {
    let mut b = bench("ships-double-linked", &[SETTING_SHIPS]);
    b.double.add_ship("Aegis Idris-P", None, months(12), "");
    b.pass();
    b.pass();
    let linked = b.double.ships()[0].external.clone().expect("the taken ship is linked");
    let taken = b.hangar_ships();
    assert_eq!(hangar_names(&b), ["Aegis Idris-P"]);
    // Now the pledge is imported beside it.
    let mut entries: Vec<Value> = taken.into_iter().map(Value::Object).collect();
    entries.push(pledge("Idris-P Frigate", "Aegis Dynamics", "AEGS_Idris_P"));
    b.save_hangar(entries);
    b.restart();
    b.pass();
    b.pass();
    assert_eq!(hangar_names(&b), ["Idris-P Frigate"]);
    let ships = b.double.ships();
    assert_eq!(ships.len(), 1);
    assert_eq!(ships[0].external.as_deref(), Some(linked.as_str()), "the link stays as it is over there");
    assert_eq!((ops_of_kind(&b, "remove"), count(&b.counts("ships"), "created")), (0, 0));
    assert_eq!(ships_state(&b, "local_removed"), Value::Object(Map::new()), "no removal is asked for");
    let entry = &b.hangar_ships()[0];
    assert_ne!(external_of(entry), "", "it goes by the linked identifier");
    assert_eq!(external_of(entry), linked);
    let sent = b.double.bodies().len();
    b.pass();
    assert_eq!(b.double.bodies().len(), sent, "steady");
}

/// An answer remembered as another name before the writings counted as one is asked again at once.
#[test]
fn a_remembered_other_name_is_asked_again() {
    let mut b = bench("ships-asked-again", &[SETTING_SHIPS]);
    b.double.add_ship_type_name("bt-arrastra", "Arrastra");
    b.save_hangar(vec![ship("Gladius", "Aegis Dynamics", "pledge")]);
    b.pass();
    b.double.add_ship_record("bt-arrastra", "RSI_Arrastra");
    b.save_hangar(vec![pledge("Arrastra", "Roberts Space Industries", "RSI_Arrastra")]);
    let ext = external_of(&ship_entry("Arrastra", "Roberts Space Industries"));
    let store = b.paths.app_file("x");
    let file = std::fs::read_dir(std::path::Path::new(&store).parent().expect("parent"))
        .expect("folder")
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            name.starts_with("basetool-") && name.ends_with(".json") && !name.contains(".bak")
        })
        .expect("the state file");
    let text = std::fs::read_to_string(&file).expect("state");
    let mut state = versekit_core::jsonio::loads(&text).expect("JSON");
    let old = Value::Object(vec![("status".into(), Value::str("other_name")), ("at".into(), Value::Float(9.9e9))]);
    if let Value::Object(root) = &mut state
        && let Some((_, Value::Object(ships))) = root.iter_mut().find(|(k, _)| k == "ships")
        && let Some((_, Value::Object(resolved))) = ships.iter_mut().find(|(k, _)| k == "resolved")
    {
        map_set(resolved, &ext, old);
    } else {
        panic!("no resolved in {text}");
    }
    std::fs::write(&file, versekit_core::jsonio::dumps(&state, None, false)).expect("state");
    b.restart();
    b.pass();
    assert_eq!(count(&b.counts("ships"), "unresolved"), 0, "{:?}", b.counts("ships"));
}

/// A ship linked now that has no own name here keeps the one it has over there, and takes it.
#[test]
fn linking_a_ship_does_not_delete_its_name_over_there() {
    let b = bench("ships-link-name", &[SETTING_SHIPS]);
    game_with_ship_names(&b);
    b.double.add_ship("Aegis Avenger Titan", None, months(12), "Bob");
    b.double.add_ship_record("bt-ship-avenger", "AEGS_Avenger_Titan");
    b.save_hangar(vec![pledge("Avenger Titan", "Aegis Dynamics", "AEGS_Avenger_Titan")]);
    for _ in 0..3 {
        b.pass();
    }
    assert_eq!(ops_of_kind(&b, "link"), 1);
    assert_eq!(b.double.ships()[0].name, "Bob", "{:?}", b.double.ops_sent(ROUTE_SHIPS));
    let names = versekit_core::asop::load(&b.paths.app_file(versekit_core::asop::FILE));
    assert_eq!(versekit_core::asop::entry(&names, TITAN_KEY).0, "Bob");
}

/// Both the double and the bought entry are linked, each with a ship of its own over there: both stay there.
#[test]
fn a_double_linked_beside_the_bought_entry_is_not_asked_to_be_removed() {
    let b = bench("ships-both-linked", &[SETTING_SHIPS]);
    let bought = external_of(&ship_entry("Idris-P Frigate", "Aegis Dynamics"));
    b.double.add_ship("Aegis Idris-P", Some("vk-double"), months(12), "");
    b.double.add_ship("Aegis Idris-P", Some(&bought), months(12), "");
    let mut double = ship("Aegis Idris-P", "", "basetool");
    if let Value::Object(pairs) = &mut double {
        map_set(pairs, "kennung", Value::str("vk-double"));
    }
    b.save_hangar(vec![ship("Idris-P Frigate", "Aegis Dynamics", "pledge"), double]);
    for _ in 0..3 {
        b.pass();
    }
    assert_eq!(hangar_names(&b), ["Idris-P Frigate"]);
    assert_eq!(external_of(&b.hangar_ships()[0]), bought, "its own link stays its own");
    assert_eq!((b.double.ships().len(), ops_of_kind(&b, "remove")), (2, 0));
    assert_eq!(ships_state(&b, "local_removed"), Value::Object(Map::new()), "no removal is asked for");
}

// ---------------------------------------------------------------- an answer counts for what was asked

impl Bench {
    /// One pass during which `click` runs: it starts when the pass asks for `route`, and the pass goes on
    /// after it.
    fn click_during_pass(&self, route: &str, click: impl FnOnce()) {
        let (arrived_tx, arrived_rx) = std::sync::mpsc::channel();
        let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
        self.double.on_next_request(route, move || {
            arrived_tx.send(()).expect("test waits");
            let _ = go_rx.recv_timeout(std::time::Duration::from_secs(30));
        });
        std::thread::scope(|scope| {
            let pass = scope.spawn(|| self.pass());
            arrived_rx.recv_timeout(std::time::Duration::from_secs(30)).expect("the pass asks for the route");
            click();
            go_tx.send(()).expect("pass waits");
            pass.join().expect("the pass");
        });
    }
}

const GOLD: &str = "bt-gold|lorville|100|0";

/// What the button of the stock card does: the answer carries the amounts the card shows.
fn answer_stock(b: &Bench, choice: &str) -> versekit_core::basetool::sync::Change {
    stock_answer(b, &[GOLD], choice)
}

fn stock_answer(b: &Bench, keys: &[&str], choice: &str) -> versekit_core::basetool::sync::Change {
    let card = versekit_core::basetool::overview::decision_cards(&b.state())
        .into_iter()
        .find(|card| card.kind == versekit_core::basetool::overview::DecisionKind::StockAmounts)
        .expect("the card of the amounts");
    let shown: Map = card.amounts.into_iter().filter(|(key, _)| keys.contains(&key.as_str())).collect();
    assert_eq!(shown.len(), keys.len(), "the card asks about {keys:?}");
    decisions::stock_decide(shown, choice)
}

/// A decision an older version wrote has no amounts: the player is asked again, nothing is sent or taken.
#[test]
fn a_stock_decision_without_its_amounts_is_asked_again() {
    let b = gold_conflict("answer-stock-old");
    assert!(b.sync.decide(Arc::new(|state: &mut Map| {
        let Some((_, Value::Object(stock))) = state.iter_mut().find(|(k, _)| k == "stock") else { return };
        let decided = Value::Object(vec![(GOLD.into(), Value::str("mine"))]);
        map_set(stock, "decisions", decided);
        map_set(stock, "conflicts", Value::Object(Map::new()));
    })));
    b.pass();
    b.pass();
    assert_eq!(sent(&b.double, ROUTE_STOCK), 0);
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 100, false), 2.0);
    assert_eq!(amount(find_row(&b.raw(), "material", "Gold").expect("gold")), 1.0);
    assert_eq!(count(&b.counts("stock"), "conflicts"), 1, "asked again");
}

/// Gold 1 here and 2 over there: a conflict the card shows with these amounts.
fn gold_conflict(name: &str) -> Bench {
    let b = bench(name, &[SETTING_BLUEPRINTS, SETTING_STOCK]);
    b.save_stock(&[raw_row("Gold", 1.0, 100, "Lorville")], &[]);
    b.double.set_lot("Gold", "Lorville", 100, false, 2.0);
    b.pass();
    assert_eq!(count(&b.counts("stock"), "conflicts"), 1);
    b
}

/// `route`: before the stock area runs, or while it runs.
fn a_stock_answer_for_old_amounts(name: &str, route: &str) {
    let b = gold_conflict(name);
    let answer = answer_stock(&b, "mine");
    b.double.set_lot("Gold", "Lorville", 100, false, 7.0);
    b.click_during_pass(route, || assert!(b.sync.decide(answer)));
    let card = versekit_core::basetool::overview::decision_cards(&b.state());
    let now_shown = Value::Array(vec![Value::Float(1.0), Value::Float(7.0)]);
    assert_eq!(
        card.iter().find_map(|card| card.amounts.iter().find(|(key, _)| key == GOLD).map(|(_, v)| v)),
        Some(&now_shown),
        "the conflict found in this pass stays on the card",
    );
    b.pass();
    b.pass();
    assert_eq!(b.double.lot_amount("Gold", "Lorville", 100, false), 7.0, "7 was never shown");
    assert_eq!(sent(&b.double, ROUTE_STOCK), 0);
    assert_eq!(amount(find_row(&b.raw(), "material", "Gold").expect("gold")), 1.0);
    assert_eq!(count(&b.counts("stock"), "conflicts"), 1, "asked again");
}

#[test]
fn a_stock_answer_given_before_the_stock_area_runs_counts_only_for_the_amounts_shown() {
    a_stock_answer_for_old_amounts("answer-stock-before", "/me/blueprints");
}

#[test]
fn a_stock_answer_given_while_the_stock_area_runs_counts_only_for_the_amounts_shown() {
    a_stock_answer_for_old_amounts("answer-stock-during", "/me/stock");
}

/// The hangar with one of two ships gone here: the card asks about it. Returns the identifier.
fn cutlass_missing(name: &str) -> (Bench, String) {
    let b = bench(name, &[SETTING_STOCK, SETTING_SHIPS]);
    b.save_stock(&[], &[]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge"), ship("Cutlass Black", "Drake", "pledge")]);
    b.pass();
    let ext = external_of(&ship_entry("Cutlass Black", "Drake"));
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    assert!(ships_state(&b, "local_removed").get(&ext).is_some());
    (b, ext)
}

/// The ship is back when the button of the old card is pressed, and goes away again later: nothing was
/// answered for that second time.
fn a_ship_answer_after_it_came_back(
    name: &str,
    route: &str,
    answer: fn(Vec<String>) -> versekit_core::basetool::sync::Change,
) {
    let (b, ext) = cutlass_missing(name);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge"), ship("Cutlass Black", "Drake", "pledge")]);
    b.click_during_pass(route, || assert!(b.sync.decide(answer(vec![ext.clone()]))));
    b.pass();
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    b.pass();
    assert_eq!(b.double.ships().len(), 2, "not removed over there without a new yes");
    assert!(ships_state(&b, "local_removed").get(&ext).is_some(), "asked again");
}

#[test]
fn keeping_a_ship_that_came_back_is_not_kept_for_good_before_the_hangar_runs() {
    a_ship_answer_after_it_came_back("answer-keep-before", "/me/stock", decisions::ships_keep);
}

#[test]
fn keeping_a_ship_that_came_back_is_not_kept_for_good_while_the_hangar_runs() {
    a_ship_answer_after_it_came_back("answer-keep-during", "/me/ships", decisions::ships_keep);
}

#[test]
fn a_yes_to_remove_a_ship_that_came_back_is_void_before_the_hangar_runs() {
    a_ship_answer_after_it_came_back("answer-release-before", "/me/stock", decisions::ships_release);
}

#[test]
fn a_yes_to_remove_a_ship_that_came_back_is_void_while_the_hangar_runs() {
    a_ship_answer_after_it_came_back("answer-release-during", "/me/ships", decisions::ships_release);
}

/// The yes to make a ship again is used up by the pass it is given in: removed over there once more, it is
/// asked about once more.
#[test]
fn a_yes_to_make_a_ship_again_counts_once() {
    let b = bench("answer-ship-again", &[SETTING_STOCK, SETTING_SHIPS]);
    b.save_stock(&[], &[]);
    b.save_hangar(vec![ship("Avenger Titan", "Aegis Dynamics", "pledge")]);
    b.pass();
    let ext = external_of(&ship_entry("Avenger Titan", "Aegis Dynamics"));
    let id = b.double.ships()[0].id.clone();
    b.double.remove_ship_elsewhere(&id);
    b.pass();
    b.click_during_pass("/me/stock", || assert!(b.sync.decide(decisions::ships_override(vec![ext.clone()]))));
    assert_eq!(b.double.ships().len(), 1, "made again");
    let id = b.double.ships()[0].id.clone();
    b.double.remove_ship_elsewhere(&id);
    b.pass();
    b.pass();
    assert!(b.double.ships().is_empty(), "not made a second time without a new yes");
}

#[test]
fn a_yes_to_bring_a_blueprint_back_counts_once() {
    let b = bench("answer-bp-again", &[SETTING_BLUEPRINTS]);
    b.add_local("Aether Rifle", "hand");
    b.pass();
    b.double.remove_blueprint_elsewhere("Aether Rifle");
    b.pass();
    // A new name of this installation is sent at the start of the pass, before the area runs.
    assert!(b.paths.set_setting(versekit_core::basetool::scopes::SETTING_LABEL, Value::str("new name")));
    let answer = decisions::override_conflicts(vec![blueprint_key("Aether Rifle")]);
    b.click_during_pass("/me/installation", || assert!(b.sync.decide(answer)));
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle"], "brought back");
    b.double.remove_blueprint_elsewhere("Aether Rifle");
    let before = sent(&b.double, ROUTE_BLUEPRINTS);
    b.pass();
    b.pass();
    assert_eq!(sent(&b.double, ROUTE_BLUEPRINTS), before, "not sent a second time without a new yes");
    assert!(b.double.blueprint_names().is_empty());
}

/// The blueprint is here again when the button of the old card is pressed.
fn a_blueprint_yes_after_it_came_back(name: &str, route: &str) {
    let b = bench(name, &[SETTING_BLUEPRINTS, SETTING_STOCK]);
    b.save_stock(&[], &[]);
    b.add_local("Aether Rifle", "hand");
    b.add_local("Bastion Helm", "hand");
    b.pass();
    b.remove_local("Bastion Helm");
    b.pass();
    b.add_local("Bastion Helm", "log");
    assert!(b.paths.set_setting(versekit_core::basetool::scopes::SETTING_LABEL, Value::str("new name")));
    let answer = decisions::release_removals(vec![blueprint_key("Bastion Helm")]);
    b.click_during_pass(route, || assert!(b.sync.decide(answer)));
    b.pass();
    let removals = b.double.ops_sent(ROUTE_BLUEPRINTS);
    let removals = removals.iter().flatten().filter(|op| op.get("op").and_then(Value::as_str) == Some("remove"));
    assert_eq!(removals.count(), 0, "it is here: no removal is sent, not even for a moment");
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle", "Bastion Helm"], "it is here: it stays over there");
    b.remove_local("Bastion Helm");
    b.pass();
    b.pass();
    assert_eq!(b.double.blueprint_names(), ["Aether Rifle", "Bastion Helm"], "not removed without a new yes");
    assert_eq!(object_keys(&b.state(), "local_removed"), [blueprint_key("Bastion Helm")], "asked again");
}

#[test]
fn a_yes_to_remove_a_blueprint_that_came_back_is_void_before_the_blueprints_run() {
    a_blueprint_yes_after_it_came_back("answer-bp-before", "/me/installation");
}

#[test]
fn a_yes_to_remove_a_blueprint_that_came_back_is_void_while_the_blueprints_run() {
    a_blueprint_yes_after_it_came_back("answer-bp-during", "/me/blueprints");
}
