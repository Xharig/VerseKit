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

//! The loadouts of the hangar against the stand-in of the Basetool (`ExchangeDouble`): the preview of the first
//! sync, both directions, conflicts, removals and what stays here. Everything is written into throwaway folders;
//! nothing reaches the net.

use std::sync::Arc;

use versekit_core::basetool::connection::system_clock;
use versekit_core::basetool::exchange_double::ExchangeDouble;
use versekit_core::basetool::loadout_area::{self, BuildHook, LoadoutArea, RecipeHook};
use versekit_core::basetool::loadout_sync::{self, Answer};
use versekit_core::basetool::orgunits::OrgUnitsArea;
use versekit_core::basetool::scopes::{SETTING_LOADOUTS, SETTING_SHIPS};
use versekit_core::basetool::ship_area::ShipArea;
use versekit_core::basetool::sync::{Setup, SyncHandle};
use versekit_core::equipment;
use versekit_core::hangar;
use versekit_core::jsonio::{Map, Value};
use versekit_core::paths::{Host, Paths};
use versekit_core::pypath::Flavor;
use versekit_core::recipe_position::{Position, RecipeSlot};

#[path = "basetool_loadouts/builds.rs"]
mod builds;

const ROUTE: &str = "/me/loadouts/changes";
const RIGHTS: &[&str] = &[
    "exchange.connect",
    "exchange.hangar.read",
    "exchange.hangar.write",
    "exchange.catalog.ships.read",
    "exchange.catalog.items.read",
    "exchange.loadouts.read",
    "exchange.loadouts.write",
    "exchange.catalog.loadouts.read",
];

struct Bench {
    dir: String,
    paths: Arc<Paths>,
    double: Arc<ExchangeDouble>,
    sync: SyncHandle,
    /// What happens once when the hangar was written with what comes from the Basetool.
    after_take: Click,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The game build both sides have unless a test says otherwise.
const BUILD: &str = "4.10.2-live.100";

fn recipe_hook() -> RecipeHook {
    Arc::new(|key: &str| {
        let barrel =
            RecipeSlot { name: "Barrel".into(), positions: vec![Position::mandatory(0)], ..RecipeSlot::default() };
        (key == "bp-gun").then(|| vec![barrel])
    })
}

/// The stand-in with the recipes of a game installation of the build [`BUILD`]; without recipes there is no
/// installation.
fn bench(name: &str, recipes: Option<RecipeHook>, rights: &[&str]) -> Bench {
    let build: Option<BuildHook> = recipes.as_ref().map(|_| Arc::new(|| Some(BUILD.to_string())) as BuildHook);
    bench_at(name, recipes, build, rights)
}

fn bench_at(name: &str, recipes: Option<RecipeHook>, build: Option<BuildHook>, rights: &[&str]) -> Bench {
    let dir = std::env::temp_dir().join(format!("versekit-loadouts-{}-{name}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("folder");
    let data = dir.to_string_lossy().replace('\\', "/");
    let game = format!("{data}/Spiel");
    std::fs::create_dir_all(&game).expect("game folder");
    let host = Host::new(
        Flavor::native(),
        &[(versekit_core::envvars::ENV_HOME, &data), (versekit_core::paths::ENV_INSTALL_DIR, &game)],
        &data,
    );
    let paths = Arc::new(Paths::new(host));
    for switch in [SETTING_SHIPS, SETTING_LOADOUTS] {
        assert!(paths.set_setting(switch, Value::Bool(true)));
    }
    let double = Arc::new(ExchangeDouble::new());
    double.set_rights(rights);
    double.set_build(Some(BUILD));
    // The catalog: a gun port that is offered and a battery port that is not.
    double.add_part("gun-stock", "bt-gun-stock", &[]);
    double.add_part("gun-new", "bt-gun-new", &[]);
    double.add_part("gun-other", "bt-gun-other", &[]);
    double.add_part("bat-new", "bt-bat-new", &[]);
    let units = OrgUnitsArea::default();
    let after_take: Click = Arc::default();
    let held = after_take.clone();
    let hook = Arc::new(move || {
        if let Some(work) = held.lock().expect("after the take").take() {
            work();
        }
    });
    let clock = system_clock();
    let sync = SyncHandle::without_worker(Setup {
        conn: Arc::new(double.connection(clock.clone())),
        paths: paths.clone(),
        clock,
        version: "5.0.0".into(),
        own_account: Arc::new(|| Some("PlayerOne".to_string())),
        waker: Arc::new(|| {}),
        areas: vec![
            Box::new(units.clone()),
            Box::new(ShipArea::new(units.units.clone())),
            Box::new(LoadoutArea { recipes, build, names: None, after_take: Some(hook) }),
        ],
    });
    Bench { dir: data, paths, double, sync, after_take }
}

fn slot(path: &str, guid: &str, acquisition: &str) -> String {
    format!(r#"{{"portPath":"{path}","itemGuid":"{guid}","acquisition":"{acquisition}"}}"#)
}

fn equipment_json(name: &str, active: bool, slots: &[String]) -> String {
    format!(r#"{{"name":"{name}","active":{active},"slots":[{}]}}"#, slots.join(","))
}

impl Bench {
    /// One Avenger Titan in the hangar with the given equipments, and the same ship over there with the ports
    /// of its type; gives the `shipId`.
    fn ship(&self, equipments: &[String]) -> String {
        let id =
            self.double.add_ship("Avenger Titan", None, Value::Object(vec![("kind".into(), Value::str("LTI"))]), "");
        let type_bt = self.double.ships().iter().find(|s| s.id == id).map(|s| s.type_bt.clone()).expect("ship");
        self.double.add_type_ports(
            &type_bt,
            &[
                ("hardpoint_Gun", "gun-stock", true),
                ("hardpoint_Battery", "bat-stock", false),
                ("hardpoint_Shield", "", true),
            ],
        );
        let path = self.paths.app_file(hangar::FILE);
        let mut data = hangar::load(&path);
        let list = versekit_core::jsonio::loads(&format!("[{}]", equipments.join(","))).expect("json");
        let rest: Map = vec![("lti".into(), Value::Bool(true))];
        hangar::add_ship(&mut data, "Avenger Titan", "Aegis Dynamics", "pledge", &rest);
        hangar::edit_ships(&mut data, |ships| {
            let entry = ships.last_mut().expect("entry");
            versekit_core::jsonio::map_set(entry, equipment::KEY, list);
            // The plan of the pages is that of the active equipment, as the pages keep it.
            entry.retain(|(k, _)| k != "belegung");
            equipment::restore_loadout(entry, &|g| g.to_string(), &[]);
            versekit_core::basetool::ship_sync::keep_ids(ships)
        });
        assert!(hangar::save(&path, &mut data));
        id
    }

    fn pass(&self) {
        self.sync.pass_now().expect("a pass");
    }

    /// The preview, the yes and the first sync.
    fn first_sync(&self) {
        self.pass();
        self.sync.decide(self.approving());
        self.pass();
    }

    fn answer(&self, answer: Answer) {
        self.sync.decide(self.answering(answer));
        self.pass();
    }

    fn area(&self) -> Map {
        match self.sync.state().expect("state").iter().find(|(k, _)| k == "loadouts") {
            Some((_, Value::Object(area))) => area.clone(),
            other => panic!("no state of the loadouts: {other:?}"),
        }
    }

    fn lines(&self, key: &str) -> Vec<Value> {
        match self.area().iter().find(|(k, _)| k == key) {
            Some((_, Value::Array(items))) => items.clone(),
            _ => Vec::new(),
        }
    }

    /// `(id, what is asked, name)` of the open questions.
    fn questions(&self) -> Vec<(String, String, String)> {
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        self.lines("questions").iter().map(|q| (text(q, "id"), text(q, "ask"), text(q, "name"))).collect()
    }

    /// The operations sent, in the order they went.
    fn ops(&self) -> Vec<Value> {
        self.double.ops_sent(ROUTE).into_iter().flatten().collect()
    }

    fn equipments(&self) -> Vec<equipment::Equipment> {
        let data = hangar::load(&self.paths.app_file(hangar::FILE));
        hangar::ships(&data).first().map(|e| equipment::read_all(e, &[]).0).unwrap_or_default()
    }

    fn equipment(&self, name: &str) -> equipment::Equipment {
        self.equipments().into_iter().find(|e| e.name == name).expect("equipment")
    }

    fn file(&self) -> String {
        std::fs::read_to_string(self.paths.app_file(hangar::FILE)).unwrap_or_default()
    }
}

fn word(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn name_of(map: &Map) -> String {
    map.iter().find(|(k, _)| k == "name").and_then(|(_, v)| v.as_str()).unwrap_or_default().to_string()
}

fn gun(guid: &str) -> String {
    slot("hardpoint_gun", guid, "purchased")
}

fn remote_slot(bt: &str) -> Value {
    Value::Array(vec![Value::Object(vec![
        ("slot".into(), Value::str("hardpoint_Gun")),
        ("itemBt".into(), Value::str(bt)),
        ("acquisition".into(), Value::str("PURCHASED")),
        ("status".into(), Value::str("FITS")),
    ])])
}

#[test]
fn the_first_sync_shows_a_preview_and_changes_nothing_before_the_yes() {
    let b = bench("preview", None, RIGHTS);
    let ship =
        b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[gun("gun-other")])]);
    b.double.add_loadout(&ship, "KAMPF", vec![("slots", remote_slot("bt-gun-new"))]);
    b.double.add_loadout(&ship, "Fracht", vec![("slots", remote_slot("bt-gun-other"))]);
    let before = b.file();
    b.pass();
    assert!(b.ops().is_empty(), "nothing is sent before the yes");
    assert_eq!(b.file(), before, "nothing is written before the yes");
    let preview: Vec<(String, String)> =
        b.lines("preview").iter().map(|p| (word(p, "what"), word(p, "name"))).collect();
    let expected = [("link", "Kampf"), ("create", "Alt"), ("take", "Fracht")];
    assert_eq!(preview, expected.map(|(a, b)| (a.to_string(), b.to_string())), "names match without case");

    b.sync.decide(b.approving());
    b.pass();
    let kinds: Vec<String> = b.ops().iter().map(|op| word(op, "op")).collect();
    assert_eq!(kinds.first().map(String::as_str), Some("link"), "links first: {kinds:?}");
    let first_create = kinds.iter().position(|k| k == "create").expect("create");
    assert!(kinds.iter().rposition(|k| k == "link").expect("link") < first_create, "{kinds:?}");
    assert!(!kinds.iter().any(|k| k == "activate"));
    assert!(!format!("{:?}", b.ops()).contains("active"), "the mark active is never sent");
    let names: Vec<String> = b.equipments().iter().map(|e| e.name.clone()).collect();
    assert_eq!(names, ["Kampf", "Alt", "Fracht"]);
    assert!(b.equipment("Kampf").active && !b.equipment("Fracht").active);
    assert_eq!(b.equipment("Fracht").slot("hardpoint_gun").expect("slot").item_guid, "gun-other");
    assert!(b.double.loadouts().iter().any(|l| name_of(l) == "Alt"));
    let sent = b.ops().len();
    b.pass();
    assert_eq!(b.ops().len(), sent, "the second pass has nothing to do");
    assert!(b.questions().is_empty(), "{:?}", b.questions());
}

#[test]
fn a_change_on_one_side_goes_over_and_one_on_both_is_asked() {
    let b = bench("conflict", None, RIGHTS);
    let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    let id = word(&Value::Object(b.double.loadouts()[0].clone()), "loadoutId");
    let _ = ship;
    // Changed over there only: it comes in.
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-other"));
    b.pass();
    assert_eq!(b.equipment("Kampf").slot("hardpoint_gun").expect("slot").item_guid, "gun-other");
    assert!(b.questions().is_empty());
    // Changed on both sides: nothing is overwritten until the member answers.
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-new"));
    b.set_gun("gun-third");
    b.double.add_part("gun-third", "bt-gun-third", &[]);
    let sent = b.ops().len();
    b.pass();
    assert_eq!(b.questions().iter().map(|q| q.1.clone()).collect::<Vec<_>>(), ["differs"]);
    assert_eq!(b.ops().len(), sent, "nothing is sent over a conflict");
    assert_eq!(b.equipment("Kampf").slot("hardpoint_gun").expect("slot").item_guid, "gun-third");
    b.answer(Answer::Mine);
    let there = format!("{:?}", b.double.loadouts()[0]);
    assert!(there.contains("bt-gun-third"), "{there}");
    assert!(b.questions().is_empty());
}

impl Bench {
    /// The member changes the gun of the equipment in the hangar.
    fn set_gun(&self, guid: &str) {
        let path = self.paths.app_file(hangar::FILE);
        let mut data = hangar::load(&path);
        hangar::edit_ships(&mut data, |ships| {
            let entry = &mut ships[0];
            let mut changed = equipment::read_all(entry, &[]).0.remove(0);
            changed.put(equipment::Slot::new("hardpoint_gun", guid, equipment::Acquisition::Purchased));
            let old = changed.name.clone();
            equipment::replace_stored(entry, &old, &changed, &|g| g.to_string(), &[])
        });
        assert!(hangar::save(&path, &mut data));
    }
}

/// What the privacy notice says about disconnecting, also right after a start, before any pass: the state goes with its
/// previous version; the hangar with the keys, its copy and the list of the catalog stay.
#[test]
fn disconnecting_takes_the_state_and_leaves_the_hangar() {
    for started_anew in [false, true] {
        let b = bench(if started_anew { "disconnect-new" } else { "disconnect" }, None, RIGHTS);
        let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
        let id = b.double.add_loadout(&ship, "Fracht", vec![("slots", remote_slot("bt-gun-other"))]);
        b.first_sync();
        b.pass();
        let states = || {
            let files = std::fs::read_dir(b.paths.app_file("")).expect("the data folder");
            let names = files.filter_map(|f| f.ok()?.file_name().into_string().ok());
            names.filter(|n| n.starts_with("basetool-")).count()
        };
        assert_eq!(states(), 2, "the state and its previous version");
        let clock = system_clock();
        let anew = started_anew.then(|| {
            SyncHandle::without_worker(Setup {
                conn: Arc::new(b.double.connection(clock.clone())),
                paths: b.paths.clone(),
                clock,
                version: "5.0.0".into(),
                own_account: Arc::new(|| None),
                waker: Arc::new(|| {}),
                areas: Vec::new(),
            })
        });
        let sync = anew.as_ref().unwrap_or(&b.sync);
        sync.disconnect().wait(std::time::Duration::from_secs(10)).expect("disconnected");
        assert_eq!(states(), 0, "started anew: {started_anew}");
        let hangar = b.file();
        assert!(hangar.contains("Fracht") && hangar.contains(&loadout_sync::new_id(&id)), "{hangar}");
        assert!(!hangar.contains(&format!("\"{id}\"")), "the identifier of the Basetool itself is not in the hangar");
        let copy = versekit_core::jsonio::backup_name(&b.paths.app_file(hangar::FILE));
        for kept in [copy, b.paths.app_file(versekit_core::basetool::loadout_catalog::FILE)] {
            assert!(std::path::Path::new(&kept).exists(), "{kept}");
        }
    }
}

#[test]
fn removals_are_asked_about_before_anything_goes() {
    let b = bench("removed", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[gun("gun-other")])]);
    b.first_sync();
    let id_of = |name: &str| {
        let all = b.double.loadouts();
        let found = all.iter().find(|l| name_of(l) == name).expect("there");
        word(&Value::Object(found.clone()), "loadoutId")
    };
    // Removed over there: asked, and kept here until then.
    b.double.delete_loadout(&id_of("Alt"));
    b.pass();
    assert_eq!(
        b.questions().iter().map(|q| (q.1.clone(), q.2.clone())).collect::<Vec<_>>(),
        [("removed_there".into(), "Alt".into())]
    );
    assert_eq!(b.equipments().len(), 2);
    let sent = b.ops().len();
    b.answer(Answer::Keep);
    assert_eq!(b.equipments().len(), 2, "kept here");
    b.pass();
    assert_eq!(b.ops().len(), sent, "and not sent again");
    // Removed here: nothing goes over there without a yes.
    let path = b.paths.app_file(hangar::FILE);
    let mut data = hangar::load(&path);
    hangar::edit_ships(&mut data, |ships| equipment::drop_stored(&mut ships[0], "Kampf", &[], &|g| g.to_string(), &[]));
    assert!(hangar::save(&path, &mut data));
    b.pass();
    assert_eq!(b.questions().iter().map(|q| q.1.clone()).collect::<Vec<_>>(), ["removed_here"]);
    assert_eq!(b.double.loadouts().len(), 1, "still there");
    b.answer(Answer::Remove);
    assert!(b.double.loadouts().is_empty());
}

#[test]
fn removed_over_there_and_taken_away_here_keeps_a_copy_first() {
    let b = bench("copy", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[gun("gun-other")])]);
    b.first_sync();
    let id =
        b.double.loadouts().iter().find(|l| name_of(l) == "Alt").map(|l| word(&Value::Object(l.clone()), "loadoutId"));
    b.double.delete_loadout(&id.expect("there"));
    b.pass();
    b.answer(Answer::Remove);
    assert_eq!(b.equipments().iter().map(|e| e.name.clone()).collect::<Vec<_>>(), ["Kampf"]);
    let copy = versekit_core::jsonio::backup_name(&b.paths.app_file(hangar::FILE));
    let kept = std::fs::read_to_string(copy).unwrap_or_default();
    assert!(kept.contains("Alt"), "a copy of the hangar with the removed equipment: {kept}");
}

#[test]
fn a_refusal_as_removed_elsewhere_is_made_anew_only_with_a_yes() {
    let b = bench("elsewhere", None, RIGHTS);
    let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    let _ = ship;
    b.pass();
    // The Basetool remembers the identifier the equipment goes with as removed.
    let data = hangar::load(&b.paths.app_file(hangar::FILE));
    let ext = versekit_core::basetool::ship_sync::external_id(hangar::ships(&data)[0]);
    b.double.remember_removed(&versekit_core::basetool::loadout_sync::new_id(&format!("{ext}|Kampf")));
    b.sync.decide(b.approving());
    b.pass();
    b.pass();
    assert_eq!(b.questions().iter().map(|q| q.1.clone()).collect::<Vec<_>>(), ["removed_elsewhere"]);
    assert!(b.double.loadouts().is_empty());
    let sent = b.ops().len();
    b.pass();
    assert_eq!(b.ops().len(), sent, "not sent again without a yes");
    b.answer(Answer::Again);
    assert_eq!(b.double.loadouts().len(), 1);
    assert!(b.ops().iter().any(|op| op.get("override") == Some(&Value::Bool(true))));
}

#[test]
fn what_the_basetool_does_not_offer_stays_here() {
    let b = bench("local-only", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new"), slot("hardpoint_battery", "bat-new", "purchased")])]);
    b.first_sync();
    assert!(!format!("{:?}", b.ops()).contains("bt-bat-new"));
    let only: Vec<(String, String)> = b.lines("local_only").iter().map(|l| (word(l, "why"), word(l, "slot"))).collect();
    assert_eq!(only, [("local_only".to_string(), "hardpoint_battery".to_string())]);
    // A change over there does not take the battery away.
    let id = word(&Value::Object(b.double.loadouts()[0].clone()), "loadoutId");
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-other"));
    b.pass();
    let kampf = b.equipment("Kampf");
    assert_eq!(kampf.slot("hardpoint_battery").expect("slot").item_guid, "bat-new");
    assert_eq!(kampf.slot("hardpoint_gun").expect("slot").item_guid, "gun-other");
}

#[test]
fn names_that_do_not_fit_and_an_eleventh_loadout_are_shown_not_cut() {
    let b = bench("limits", None, RIGHTS);
    let long = "L".repeat(61);
    let mut all = vec![equipment_json(&long, true, &[]), equipment_json("Kampf", false, &[])];
    all.push(equipment_json("KAMPF", false, &[]));
    all.extend((0..10).map(|n| equipment_json(&format!("N{n}"), false, &[])));
    b.ship(&all);
    b.first_sync();
    let skipped: Vec<(String, String)> = b.lines("skipped").iter().map(|s| (word(s, "why"), word(s, "name"))).collect();
    assert!(skipped.contains(&("name_too_long".to_string(), long.clone())), "{skipped:?}");
    assert!(skipped.contains(&("name_twice".to_string(), "KAMPF".to_string())), "{skipped:?}");
    assert_eq!(skipped.iter().filter(|(why, _)| why == "too_many").count(), 1, "{skipped:?}");
    assert_eq!(b.double.loadouts().len(), 10);
    assert_eq!(b.equipments().len(), 13, "nothing is taken away here");
    assert!(b.equipments().iter().any(|e| e.name == long), "and no name is cut");
}

#[test]
fn a_quality_goes_with_its_position_and_without_recipes_no_position_is_made() {
    let crafted = r#"{"portPath":"hardpoint_gun","itemGuid":"gun-new","acquisition":"crafted","blueprintGuid":"bp-gun","quality":{"Barrel":800}}"#;
    let b = bench("quality", Some(recipe_hook()), RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[crafted.to_string()])]);
    b.first_sync();
    let sent = format!("{:?}", b.ops());
    assert!(sent.contains("tierIndex") && sent.contains("800"), "{sent}");

    let b = bench("quality-none", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[crafted.to_string()])]);
    b.first_sync();
    let sent = format!("{:?}", b.ops());
    assert!(!sent.contains("tierIndex") && !sent.contains("bt-gun-new"), "the slot is not written: {sent}");
    let why: Vec<String> = b.lines("local_only").iter().map(|l| word(l, "why")).collect();
    assert_eq!(why, ["unplaced"]);
}

#[test]
fn without_the_rights_the_hangar_goes_on_and_nothing_of_the_loadouts_is_asked() {
    let rights: Vec<&str> = RIGHTS.iter().copied().filter(|r| !r.contains("loadouts")).collect();
    let b = bench("no-rights", None, &rights);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    assert!(!b.double.seen().iter().any(|l| l.contains("loadouts")), "{:?}", b.double.seen());
    let status = b.sync.status().get().1.expect("status");
    let counts = format!("{:?}", status.counts);
    assert!(counts.contains("no_right"), "{counts}");
    assert!(!counts.contains("error"), "{counts}");
}

#[test]
fn a_held_mass_change_sends_nothing_past_it_and_is_kept_as_held() {
    let b = bench("held", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[slot("hardpoint_Gun", "gun-new", "bought")])]);
    b.pass();
    b.sync.decide(b.approving());
    b.double.hold_next(ROUTE);
    b.pass();
    assert!(b.double.loadouts().is_empty(), "held until the member confirms it");
    let state = b.sync.state().expect("state");
    let held = versekit_core::basetool::hold::held_routes(&state, 0.0);
    assert!(held.iter().any(|(route, _)| route == ROUTE), "{held:?}");
    b.pass();
    assert!(b.double.loadouts().is_empty(), "not sent again while it is held");
    assert!(b.file().contains("Kampf"), "nothing here is lost");
}

#[test]
fn a_dormant_loadout_is_shown_and_not_changed() {
    let b = bench("dormant", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[slot("hardpoint_Gun", "gun-new", "bought")])]);
    b.first_sync();
    let there = b.double.loadouts()[0].iter().find(|(k, _)| k == "loadoutId").expect("id").1.clone();
    let there = there.as_str().expect("text").to_string();
    b.double.change_loadout(&there, "dormant", Value::Bool(true));
    b.double.change_loadout(&there, "name", Value::str("Anders"));
    let sent = b.ops().len();
    b.pass();
    assert_eq!(b.ops().len(), sent, "nothing is sent for it");
    assert!(b.file().contains("Kampf") && !b.file().contains("Anders"), "nothing is taken over");
    let skipped = b.lines("skipped");
    assert!(skipped.iter().any(|s| s.get("why").and_then(Value::as_str) == Some("dormant")), "{skipped:?}");
}

impl Bench {
    /// A change of the hangar entry, as a page makes it.
    fn edit(&self, change: impl FnOnce(&mut Map)) {
        let path = self.paths.app_file(hangar::FILE);
        let mut data = hangar::load(&path);
        hangar::edit_ships(&mut data, |ships| change(&mut ships[0]));
        assert!(hangar::save(&path, &mut data));
    }

    /// A further equipment with a gun of its own.
    fn create(&self, name: &str, guid: &str) {
        self.edit(|entry| {
            assert!(equipment::create(entry, name, &[]), "{name}");
            let mut new = equipment::read_all(entry, &[]).0.into_iter().find(|e| e.name == name).expect("new");
            new.put(equipment::Slot::new("hardpoint_gun", guid, equipment::Acquisition::Purchased));
            equipment::replace_stored(entry, name, &new, &|g| g.to_string(), &[]);
        });
    }

    fn rename(&self, old: &str, new: &str) {
        self.edit(|entry| assert!(equipment::rename(entry, old, new)));
    }

    fn delete(&self, name: &str) {
        self.edit(|entry| assert!(equipment::drop_stored(entry, name, &[], &|g| g.to_string(), &[])));
    }

    /// The loadout over there of that name, as text.
    fn there(&self, name: &str) -> String {
        let found = self.double.loadouts().into_iter().find(|l| name_of(l) == name);
        format!("{:?}", found.unwrap_or_else(|| panic!("no loadout {name}: {:?}", self.double.loadouts())))
    }

    fn there_value(&self, name: &str, key: &str) -> String {
        let found = self.double.loadouts().into_iter().find(|l| name_of(l) == name).expect("there");
        word(&Value::Object(found), key)
    }

    fn asked(&self) -> Vec<(String, String)> {
        self.questions().into_iter().map(|(_, ask, name)| (ask, name)).collect()
    }

    fn skipped(&self) -> Vec<(String, String)> {
        self.lines("skipped").iter().map(|s| (word(s, "why"), word(s, "name"))).collect()
    }

    fn answered(&self) -> usize {
        match self.area().iter().find(|(k, _)| k == "answers") {
            Some((_, Value::Object(answers))) => answers.len(),
            _ => 0,
        }
    }

    /// What the status line of the last pass counts for the loadouts under `key`.
    fn count(&self, key: &str) -> i64 {
        let status = self.sync.status().get().1.expect("status");
        let counts = format!("{:?}", status.counts);
        let at = counts.find("\"loadouts\"").expect("loadouts counted");
        let rest = &counts[at..];
        let Some(found) = rest.find(&format!("\"{key}\"")) else { return 0 };
        let number: String = rest[found + key.len() + 2..]
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(char::is_ascii_digit)
            .collect();
        number.parse().expect("number")
    }
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.to_string(), b.to_string())
}

#[test]
fn a_new_equipment_under_an_old_name_does_not_land_in_the_renamed_one() {
    let b = bench("renamed", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    b.rename("Kampf", "PvP");
    b.create("Kampf", "gun-other");
    b.pass();
    b.pass();
    assert!(b.there("PvP").contains("bt-gun-new"), "the renamed one keeps its gun: {}", b.there("PvP"));
    assert!(b.there("Kampf").contains("bt-gun-other"), "the new one is made of its own");
    assert_ne!(b.there_value("PvP", "externalId"), b.there_value("Kampf", "externalId"));
}

#[test]
fn deleting_and_making_anew_under_the_name_still_asks_and_the_new_one_is_not_lost() {
    let b = bench("anew", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[])]);
    b.first_sync();
    b.delete("Kampf");
    b.create("Kampf", "gun-other");
    let sent = b.ops().len();
    b.pass();
    assert_eq!(b.asked(), [pair("removed_here", "Kampf")]);
    assert_eq!(b.ops().len(), sent, "nothing over there is touched without a yes");
    assert!(b.there("Kampf").contains("bt-gun-new"));
    // Kept there: the new one is no longer the old one. Its name is taken over there, which is shown.
    b.answer(Answer::Keep);
    b.pass();
    assert!(b.skipped().contains(&pair("name_twice", "Kampf")), "{:?}", b.skipped());
    b.rename("Kampf", "Neu");
    b.pass();
    assert!(b.there("Neu").contains("bt-gun-other"), "under a free name it goes over");
    assert!(b.there("Kampf").contains("bt-gun-new"));
}

#[test]
fn a_name_given_again_after_a_removal_gets_an_identifier_of_its_own() {
    let b = bench("again", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[])]);
    b.first_sync();
    let first = b.there_value("Kampf", "externalId");
    b.delete("Kampf");
    b.pass();
    b.answer(Answer::Remove);
    b.pass();
    b.create("Kampf", "gun-other");
    b.pass();
    b.pass();
    assert_ne!(b.there_value("Kampf", "externalId"), first);
}

#[test]
fn a_takeover_leaves_alone_what_the_comparison_does_not_see() {
    let crafted = r#"{"portPath":"hardpoint_shield","itemGuid":"gun-new","acquisition":"crafted","blueprintGuid":"bp-gun","quality":{"Barrel":800}}"#;
    for (name, slot_text) in
        [("unknown", slot("hardpoint_shield", "mystery", "purchased")), ("unplaced", crafted.to_string())]
    {
        let b = bench(&format!("leftout-{name}"), None, RIGHTS);
        let painted = format!(
            r#"{{"name":"Kampf","active":true,"paintItemGuid":"paint-unknown","slots":[{},{slot_text}]}}"#,
            gun("gun-new")
        );
        b.ship(&[painted]);
        b.first_sync();
        let id = b.there_value("Kampf", "loadoutId");
        b.double.change_loadout(&id, "slots", remote_slot("bt-gun-other"));
        b.pass();
        b.pass();
        if !b.questions().is_empty() {
            b.answer(Answer::Theirs);
        }
        let kampf = b.equipment("Kampf");
        assert_eq!(kampf.slot("hardpoint_gun").expect("gun").item_guid, "gun-other", "{name}: it did come in");
        assert_eq!(kampf.paint_item_guid.as_deref(), Some("paint-unknown"), "{name}: the paint stays");
        assert!(kampf.slot("hardpoint_shield").is_some(), "{name}: the slot stays");
    }
}

#[test]
fn a_built_part_without_recipes_is_not_asked_about_for_ever() {
    let crafted = r#"{"portPath":"hardpoint_gun","itemGuid":"gun-new","acquisition":"crafted","blueprintGuid":"bp-gun","quality":{"Barrel":800}}"#;
    let b = bench("no-recipes", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[crafted.to_string()])]);
    b.first_sync();
    b.pass();
    assert!(b.questions().is_empty(), "{:?}", b.asked());
    let sent = b.ops().len();
    b.pass();
    assert_eq!(b.ops().len(), sent);
    assert_eq!(b.equipment("Kampf").slot("hardpoint_gun").expect("gun").item_guid, "gun-new", "the part stays");
}

/// Both sides changed the gun; gives the bench with the question open.
fn conflict(name: &str) -> Bench {
    let b = bench(name, None, RIGHTS);
    b.double.add_part("gun-third", "bt-gun-third", &[]);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    let id = b.there_value("Kampf", "loadoutId");
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-other"));
    b.set_gun("gun-third");
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
    b
}

#[test]
fn an_answer_holds_until_it_arrived() {
    let b = conflict("waiting");
    b.double.fail(ROUTE, 429, "RATE_LIMITED", Some(1), 1);
    b.answer(Answer::Mine);
    assert!(b.there("Kampf").contains("bt-gun-other"), "not sent yet");
    assert_eq!(b.answered(), 1, "the answer is kept");
    std::thread::sleep(std::time::Duration::from_millis(1600));
    b.pass();
    assert!(b.there("Kampf").contains("bt-gun-third"), "sent without asking again: {:?}", b.asked());
    assert!(b.questions().is_empty());
}

#[test]
fn an_answer_kept_back_by_a_hold_is_not_forgotten() {
    let b = conflict("held-answer");
    b.double.hold_next(ROUTE);
    b.answer(Answer::Mine);
    b.pass();
    assert_eq!(b.answered(), 1, "the answer is kept");
    let held = versekit_core::basetool::hold::held_routes(&b.sync.state().expect("state"), 0.0);
    assert!(held.iter().any(|(route, _)| route == ROUTE), "and the held set too: {held:?}");
}

#[test]
fn an_answer_about_something_that_changed_since_is_asked_again() {
    let b = conflict("stale-answer");
    b.double.fail(ROUTE, 429, "RATE_LIMITED", Some(1), 1);
    b.answer(Answer::Mine);
    let id = b.there_value("Kampf", "loadoutId");
    // Over there it is a third part now: the yes was not about that one.
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-stock"));
    std::thread::sleep(std::time::Duration::from_millis(1600));
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")], "asked again");
    assert_eq!(b.answered(), 0, "and shown as open");
    assert!(b.there("Kampf").contains("bt-gun-stock"), "nothing is written over it");
}

#[test]
fn a_change_between_the_preview_and_the_yes_shows_a_new_preview() {
    let b = bench("moved", None, RIGHTS);
    let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    b.double.add_loadout(&ship, "Fracht", vec![("slots", remote_slot("bt-gun-other"))]);
    b.sync.decide(b.approving());
    let before = b.file();
    b.pass();
    assert!(b.ops().is_empty(), "nothing is sent on a yes to another preview");
    assert_eq!(b.file(), before);
    assert_eq!(b.lines("preview").len(), 2, "the new one is shown");
    b.sync.decide(b.approving());
    b.pass();
    assert!(!b.ops().is_empty());
    assert_eq!(b.equipments().len(), 2);
}

#[test]
fn a_ship_that_drops_out_of_the_list_is_no_removal_of_its_loadouts() {
    for case in ["catalog", "link"] {
        let b = bench(&format!("dropped-{case}"), None, RIGHTS);
        let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
        b.first_sync();
        if case == "catalog" {
            b.double.clear_type_ports();
            // A loadout made over there meanwhile waits until the type is in the catalog again.
            b.double.add_loadout(&ship, "Fracht", Vec::new());
        } else {
            b.double.remove_ship_elsewhere(&ship);
        }
        let sent = b.ops().len();
        b.pass();
        b.pass();
        assert!(b.questions().is_empty(), "{case}: {:?}", b.asked());
        assert_eq!(b.ops().len(), sent, "{case}");
        assert_eq!(b.equipments().len(), 1, "{case}");
    }
}

#[test]
fn the_status_counts_only_what_arrived() {
    let b = bench("counted", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    b.sync.decide(b.approving());
    b.double.hold_next(ROUTE);
    b.pass();
    assert_eq!(b.count("created"), 0, "held is not created");
    let c = bench("counted-through", None, RIGHTS);
    c.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    c.first_sync();
    assert_eq!(c.count("created"), 1);
}

#[test]
fn writing_the_identifiers_keeps_a_copy_of_the_hangar_first() {
    let b = bench("ids-copy", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    let before = b.file();
    b.first_sync();
    assert!(b.file().contains("abgleichId"));
    let copy = versekit_core::jsonio::backup_name(&b.paths.app_file(hangar::FILE));
    let kept = std::fs::read_to_string(copy).unwrap_or_default();
    assert_eq!(kept, before, "the hangar as it was");
}

#[test]
fn the_sync_does_not_lose_what_differs_from_the_factory_parts_of_the_game() {
    let b = bench("factory", None, RIGHTS);
    // The Basetool names another factory part for the gun and none for the shield than the game does.
    let emptied = slot("hardpoint_shield", "", "unknown");
    let fitted = slot("hardpoint_gun", "gun-stock", "purchased");
    let ship = b.ship(&[equipment_json("Kampf", true, &[fitted, emptied])]);
    b.first_sync();
    // A takeover writes the hangar: a further loadout from over there.
    b.double.add_loadout(&ship, "Fracht", vec![("slots", remote_slot("bt-gun-other"))]);
    b.pass();
    assert_eq!(b.equipments().len(), 2);
    let kampf = b.equipment("Kampf");
    assert!(kampf.slot("hardpoint_shield").is_some_and(|s| s.item_guid.is_empty()), "the emptied port: {kampf:?}");
    assert!(kampf.slot("hardpoint_gun").is_some_and(|s| s.item_guid == "gun-stock"), "the fitted part: {kampf:?}");
}

#[test]
fn a_ship_is_named_as_the_hangar_names_it() {
    let b = bench("ship-name", None, RIGHTS);
    let ship = b.ship(&[equipment_json("Kampf", true, &[slot("hardpoint_battery", "bat-new", "purchased")])]);
    b.double.rename_ship(&ship, "Mein Kahn");
    b.first_sync();
    b.pass();
    let named: Vec<String> = b.lines("local_only").iter().map(|l| word(l, "ship")).collect();
    assert_eq!(named, ["Avenger Titan"]);
}

/// What a button does that is pressed while a pass runs: the recipe hook is asked in the middle of one.
type Click = Arc<std::sync::Mutex<Option<Box<dyn FnOnce() + Send>>>>;

fn clicking_bench(name: &str) -> (Bench, Click) {
    let click: Click = Arc::default();
    let held = click.clone();
    let inner = recipe_hook();
    let hook: RecipeHook = Arc::new(move |key: &str| {
        if let Some(press) = held.lock().expect("click").take() {
            press();
        }
        inner(key)
    });
    (bench(name, Some(hook), RIGHTS), click)
}

/// An equipment whose built part makes a pass ask the recipe hook.
fn built() -> String {
    let slot = r#"{"portPath":"hardpoint_shield","itemGuid":"gun-new","acquisition":"crafted","blueprintGuid":"bp-gun","quality":{"Barrel":800}}"#;
    equipment_json("Bau", false, &[slot.to_string()])
}

impl Bench {
    /// The button of the preview, with what is shown now.
    fn approving(&self) -> versekit_core::basetool::sync::Change {
        let shown = Value::Array(self.lines("preview"));
        Arc::new(move |state: &mut Map| loadout_area::approve(state, &shown))
    }

    /// The button of every open question, with what is shown now.
    fn answering(&self, answer: Answer) -> versekit_core::basetool::sync::Change {
        let asked: Vec<(String, loadout_sync::Seen)> =
            self.lines("questions").iter().map(|q| (word(q, "id"), loadout_area::seen_of(q))).collect();
        Arc::new(move |state: &mut Map| {
            for (id, seen) in &asked {
                loadout_area::answer(state, id, answer, seen);
            }
        })
    }

    fn during_the_next_pass(&self, click: &Click, change: versekit_core::basetool::sync::Change) {
        let sync = self.sync.clone();
        *click.lock().expect("click") = Some(Box::new(move || {
            assert!(sync.decide(change));
        }));
        self.pass();
        assert!(click.lock().expect("click").is_none(), "the click happened");
    }

    fn set_paint(&self, paint: Option<&str>) {
        self.edit(|entry| {
            let mut changed = equipment::read_all(entry, &[]).0.remove(0);
            changed.paint_item_guid = paint.map(str::to_string);
            let old = changed.name.clone();
            equipment::replace_stored(entry, &old, &changed, &|g| g.to_string(), &[]);
        });
    }

    /// The hangar as a copy from before the sync holds it: without identifiers.
    fn drop_identifiers(&self) {
        self.edit(|entry| {
            let Some((_, Value::Array(all))) = entry.iter_mut().find(|(k, _)| k == equipment::KEY) else {
                panic!("no equipments")
            };
            for item in all {
                if let Value::Object(fields) = item {
                    fields.retain(|(k, _)| k != "abgleichId");
                }
            }
        });
        assert!(!self.file().contains("abgleichId"));
    }

    fn external_ids(&self) -> Vec<String> {
        let mut out: Vec<String> =
            self.double.loadouts().into_iter().map(|l| word(&Value::Object(l), "externalId")).collect();
        out.sort();
        out
    }
}

fn two_slots(gun: &str, shield: &str) -> Value {
    let slot = |path: &str, bt: &str| {
        Value::Object(vec![
            ("slot".into(), Value::str(path)),
            ("itemBt".into(), Value::str(bt)),
            ("acquisition".into(), Value::str("PURCHASED")),
            ("status".into(), Value::str("FITS")),
        ])
    };
    Value::Array(vec![slot("hardpoint_Gun", gun), slot("hardpoint_Shield", shield)])
}

#[test]
fn a_yes_pressed_during_a_pass_counts_for_the_preview_that_was_shown() {
    let (b, click) = clicking_bench("click-yes");
    let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), built()]);
    b.pass();
    b.double.add_loadout(&ship, "Fracht", vec![("slots", remote_slot("bt-gun-other"))]);
    let before = b.file();
    b.during_the_next_pass(&click, b.approving());
    b.pass();
    assert!(b.ops().is_empty(), "nothing is sent on a yes to another preview: {:?}", b.ops());
    assert_eq!(b.file(), before);
    assert_eq!(b.lines("preview").len(), 3, "the new one is shown");
}

#[test]
fn an_answer_pressed_during_a_pass_counts_for_the_question_that_was_shown() {
    let (b, click) = clicking_bench("click-answer");
    b.double.add_part("gun-third", "bt-gun-third", &[]);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), built()]);
    b.first_sync();
    let id = b.there_value("Kampf", "loadoutId");
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-other"));
    b.set_gun("gun-third");
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
    // The member sees the question about gun-other; the pass that runs finds another part over there.
    b.double.change_loadout(&id, "slots", remote_slot("bt-gun-stock"));
    b.during_the_next_pass(&click, b.answering(Answer::Mine));
    b.pass();
    assert!(b.there("Kampf").contains("bt-gun-stock"), "not written over: {}", b.there("Kampf"));
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
}

#[test]
fn a_part_hidden_for_a_while_does_not_come_back_unasked() {
    let b = bench("hidden-slot", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    b.set_gun("mystery");
    b.pass();
    b.pass();
    b.set_gun("gun-stock");
    b.pass();
    b.pass();
    let slot = b.equipment("Kampf").slot("hardpoint_gun").map(|s| s.item_guid.clone()).unwrap_or_default();
    assert_ne!(slot, "gun-new", "what was taken out here stays out: {:?}", b.asked());
}

#[test]
fn a_paint_hidden_for_a_while_does_not_come_back_unasked() {
    let b = bench("hidden-paint", None, RIGHTS);
    b.double.add_part("paint-new", "bt-paint-new", &[]);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.set_paint(Some("paint-new"));
    b.first_sync();
    assert!(b.there("Kampf").contains("bt-paint-new"), "{}", b.there("Kampf"));
    b.set_paint(Some("paint-mystery"));
    b.pass();
    b.pass();
    b.set_paint(None);
    b.pass();
    b.pass();
    assert_eq!(b.equipment("Kampf").paint_item_guid, None, "{:?}", b.asked());
}

#[test]
fn a_port_the_catalog_no_longer_offers_is_not_reset_over_there() {
    let b = bench("port-gone", None, RIGHTS);
    let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    let type_bt = b.double.ships().iter().find(|s| s.id == ship).map(|s| s.type_bt.clone()).expect("ship");
    b.double.clear_type_ports();
    b.double.add_type_ports(&type_bt, &[("hardpoint_Gun", "gun-stock", false), ("hardpoint_Shield", "", true)]);
    b.pass();
    b.pass();
    assert!(b.there("Kampf").contains("bt-gun-new"), "{}", b.there("Kampf"));
}

#[test]
fn an_answer_given_while_a_slot_was_hidden_is_asked_again_when_it_shows() {
    let b = bench("hidden-answer", None, RIGHTS);
    b.double.add_part("gun-third", "bt-gun-third", &[]);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new"), slot("hardpoint_shield", "gun-new", "purchased")])]);
    b.first_sync();
    let id = b.there_value("Kampf", "loadoutId");
    b.edit(|entry| {
        let mut changed = equipment::read_all(entry, &[]).0.remove(0);
        changed.put(equipment::Slot::new("hardpoint_shield", "mystery", equipment::Acquisition::Purchased));
        let old = changed.name.clone();
        equipment::replace_stored(entry, &old, &changed, &|g| g.to_string(), &[]);
    });
    b.double.change_loadout(&id, "slots", two_slots("bt-gun-other", "bt-gun-new"));
    b.set_gun("gun-third");
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
    let mine = b.answering(Answer::Mine);
    // Before the pass the slot shows again, with the factory part.
    b.edit(|entry| {
        let mut changed = equipment::read_all(entry, &[]).0.remove(0);
        changed.slots.retain(|s| s.port_path != "hardpoint_shield");
        let old = changed.name.clone();
        equipment::replace_stored(entry, &old, &changed, &|g| g.to_string(), &[]);
    });
    b.sync.decide(mine);
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")], "asked again");
    assert!(b.there("Kampf").contains("bt-gun-other"), "nothing written: {}", b.there("Kampf"));
}

#[test]
fn a_hangar_back_without_identifiers_finds_its_loadouts_again() {
    let b = bench("restored", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[gun("gun-other")])]);
    b.first_sync();
    let ids = b.external_ids();
    b.drop_identifiers();
    let sent = b.ops().len();
    b.pass();
    b.pass();
    assert!(b.questions().is_empty(), "{:?}", b.asked());
    assert!(b.skipped().is_empty(), "{:?}", b.skipped());
    assert_eq!(b.ops().len(), sent);
    assert_eq!(b.external_ids(), ids);
}

#[test]
fn a_hangar_back_without_identifiers_and_older_content_is_asked_about() {
    let b = bench("restored-old", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    b.drop_identifiers();
    b.set_gun("gun-other");
    b.pass();
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
    assert!(b.there("Kampf").contains("bt-gun-new"), "nothing written: {}", b.there("Kampf"));
}

#[test]
fn an_equipment_kept_here_stays_here_without_its_identifier() {
    let b = bench("restored-kept", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    b.double.delete_loadout(&b.there_value("Kampf", "loadoutId"));
    b.pass();
    b.answer(Answer::Keep);
    b.drop_identifiers();
    let sent = b.ops().len();
    b.pass();
    b.pass();
    assert_eq!(b.ops().len(), sent, "{:?}", b.ops().last());
}

#[test]
fn nothing_is_sent_when_the_identifiers_cannot_be_written() {
    let b = bench("no-write", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    // A folder where the copy belongs: the copy fails, and with it the writing.
    let copy = versekit_core::jsonio::backup_name(&b.paths.app_file(hangar::FILE));
    std::fs::create_dir_all(&copy).expect("folder");
    b.sync.decide(b.approving());
    let _ = b.sync.pass_now();
    assert!(b.ops().is_empty(), "{:?}", b.ops());
}

#[test]
fn a_keep_about_something_that_changed_since_is_asked_again() {
    let b = bench("stale-keep", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.first_sync();
    b.double.delete_loadout(&b.there_value("Kampf", "loadoutId"));
    b.pass();
    assert_eq!(b.asked(), [pair("removed_there", "Kampf")]);
    let keep = b.answering(Answer::Keep);
    b.set_gun("gun-other");
    b.sync.decide(keep);
    b.pass();
    assert_eq!(b.asked(), [pair("removed_there", "Kampf")], "asked again");
}

#[test]
fn the_state_holds_no_copy_of_the_loadouts_of_the_basetool() {
    let b = bench("stored", None, RIGHTS);
    let ship = b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.double.add_loadout(&ship, "Fracht", vec![("slots", remote_slot("bt-gun-other"))]);
    let held = |b: &Bench| -> Vec<String> {
        let kept = ["server", "cursor", "deleted", "rejected"];
        b.area().iter().map(|(k, _)| k.clone()).filter(|k| kept.contains(&k.as_str())).collect()
    };
    b.pass();
    assert!(held(&b).is_empty(), "before the yes: {:?}", held(&b));
    b.sync.decide(b.approving());
    b.pass();
    b.delete("Fracht");
    b.pass();
    b.answer(Answer::Remove);
    assert!(held(&b).is_empty(), "after a removal: {:?}", held(&b));
}

#[test]
fn a_removal_pressed_for_a_loadout_that_changed_over_there_is_asked_again() {
    let b = bench("stale-remove", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Alt", false, &[])]);
    b.first_sync();
    let id = b.there_value("Kampf", "loadoutId");
    b.delete("Kampf");
    b.pass();
    assert_eq!(b.asked(), [pair("removed_here", "Kampf")]);
    let remove = b.answering(Answer::Remove);
    // A part the catalog does not know yet: the content the sync can read stays the same.
    b.double.change_loadout(&id, "slots", two_slots("bt-gun-new", "bt-mystery"));
    b.sync.decide(remove);
    b.pass();
    assert!(b.there("Kampf").contains("bt-mystery"), "not removed");
    assert_eq!(b.asked(), [pair("removed_here", "Kampf")], "asked again");
}

#[test]
fn a_slot_that_started_to_stay_here_since_the_preview_shows_it_again() {
    let b = bench("hidden-preview", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    let yes = b.approving();
    // A part the Basetool does not know in a slot that was empty: the content to send stays the same.
    b.edit(|entry| {
        let mut changed = equipment::read_all(entry, &[]).0.remove(0);
        let mut unknown = changed.slots[0].clone();
        unknown.port_path = "hardpoint_shield".into();
        unknown.item_guid = "gun-mystery".into();
        changed.slots.push(unknown);
        let old = changed.name.clone();
        equipment::replace_stored(entry, &old, &changed, &|g| g.to_string(), &[]);
    });
    b.sync.decide(yes);
    b.pass();
    assert!(b.ops().is_empty(), "nothing is sent on a yes to another preview: {:?}", b.ops());
}

#[test]
fn nothing_is_sent_when_an_identifier_finds_no_equipment_to_stand_in() {
    let (b, click) = clicking_bench("renamed-during");
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), built()]);
    b.pass();
    b.sync.decide(b.approving());
    let path = b.paths.app_file(hangar::FILE);
    // Renamed while the pass runs, after it read the hangar.
    *click.lock().expect("click") = Some(Box::new(move || {
        let mut data = hangar::load(&path);
        hangar::edit_ships(&mut data, |ships| {
            let entry = ships.last_mut().expect("entry");
            let mut changed = equipment::read_all(entry, &[]).0.remove(0);
            let old = changed.name.clone();
            changed.name = "Jagd".into();
            equipment::replace_stored(entry, &old, &changed, &|g| g.to_string(), &[])
        });
        assert!(hangar::save(&path, &mut data));
    }));
    let _ = b.sync.pass_now();
    assert!(click.lock().expect("click").is_none(), "the rename happened");
    assert!(b.ops().is_empty(), "{:?}", b.ops());
    // The yes does not count for what stands now.
    b.pass();
    assert!(b.ops().is_empty(), "{:?}", b.ops());
}

/// The state file as it stood when the next change set went out: what is left of it when the program ends
/// right there, or when something fails before the pass stores its state.
struct Ending {
    path: String,
    stood: Arc<std::sync::Mutex<Vec<u8>>>,
}

impl Ending {
    fn now(&self) {
        let stood = self.stood.lock().expect("state").clone();
        assert!(!stood.is_empty(), "a change set went out");
        std::fs::write(&self.path, stood).expect("state");
    }
}

impl Bench {
    fn end_at_the_next_send(&self) -> Ending {
        let id = self.sync.state().expect("state");
        let id = id.iter().find(|(k, _)| k == "installation_id").and_then(|(_, v)| v.as_str()).expect("id");
        let path = versekit_core::basetool::state::state_file(&self.paths, id);
        let stood: Arc<std::sync::Mutex<Vec<u8>>> = Arc::default();
        let (from, to) = (path.clone(), stood.clone());
        self.double.on_next_request(ROUTE, move || *to.lock().expect("state") = std::fs::read(from).expect("state"));
        Ending { path, stood }
    }

    fn set_gun_of(&self, name: &str, guid: &str) {
        self.edit(|entry| {
            let mut changed = equipment::read_all(entry, &[]).0.into_iter().find(|e| e.name == name).expect("name");
            changed.put(equipment::Slot::new("hardpoint_gun", guid, equipment::Acquisition::Purchased));
            equipment::replace_stored(entry, name, &changed, &|g| g.to_string(), &[]);
        });
    }

    fn gun_here(&self, name: &str) -> String {
        let slots = self.equipment(name).slots;
        slots.iter().find(|s| s.port_path == "hardpoint_gun").map(|s| s.item_guid.clone()).unwrap_or_default()
    }

    fn change_there(&self, name: &str, bt: &str) {
        self.double.change_loadout(&self.there_value(name, "loadoutId"), "slots", remote_slot(bt));
    }
}

fn two_guns(name: &str) -> Bench {
    let b = bench(name, None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")]), equipment_json("Zwei", false, &[gun("gun-new")])]);
    b.first_sync();
    b
}

#[test]
fn a_hangar_without_identifiers_stays_asked_about_when_the_pass_ends_midway() {
    let b = two_guns("end-bare");
    b.set_gun_of("Kampf", "gun-other");
    b.pass();
    // The copy from before that change comes back, without identifiers.
    b.set_gun_of("Kampf", "gun-new");
    b.drop_identifiers();
    b.create("Neu", "gun-other");
    let ending = b.end_at_the_next_send();
    b.pass();
    ending.now();
    b.pass();
    assert!(b.there("Kampf").contains("bt-gun-other"), "overwritten unasked: {}", b.there("Kampf"));
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
}

#[test]
fn a_change_taken_back_here_goes_over_there_after_a_send_that_was_not_stored() {
    let b = two_guns("end-sent");
    b.set_gun_of("Kampf", "gun-other");
    let ending = b.end_at_the_next_send();
    b.pass();
    ending.now();
    b.set_gun_of("Kampf", "gun-new");
    b.pass();
    assert_eq!(b.gun_here("Kampf"), "gun-new", "overwritten unasked");
    assert!(b.there("Kampf").contains("bt-gun-new"), "{}", b.there("Kampf"));
}

#[test]
fn a_change_taken_back_over_there_comes_here_after_a_take_that_was_not_stored() {
    let b = two_guns("end-taken");
    b.change_there("Kampf", "bt-gun-other");
    b.set_gun_of("Zwei", "gun-other");
    let ending = b.end_at_the_next_send();
    b.pass();
    assert_eq!(b.gun_here("Kampf"), "gun-other", "taken");
    ending.now();
    b.change_there("Kampf", "bt-gun-new");
    b.pass();
    assert!(b.there("Kampf").contains("bt-gun-new"), "overwritten unasked: {}", b.there("Kampf"));
    assert_eq!(b.gun_here("Kampf"), "gun-new");
}

#[test]
fn a_yes_does_not_outlive_a_send_that_failed() {
    let b = bench("yes-failed", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    b.sync.decide(b.approving());
    b.double.fail(ROUTE, 500, "INTERNAL", None, 1);
    let _ = b.sync.pass_now();
    let tried = b.ops().len();
    b.create("Neu", "gun-other");
    b.pass();
    assert_eq!(b.ops().len(), tried, "nothing goes that was not shown: {:?}", b.ops());
    assert_eq!(b.lines("preview").len(), 2, "shown anew");
}

#[test]
fn whatever_fails_in_a_pass_both_changes_arrive_and_nothing_is_overwritten() {
    for case in ["read", "send", "reading again", "no copy", "end"] {
        let b = two_guns(&format!("fails-{}", case.replace(' ', "-")));
        b.set_gun_of("Kampf", "gun-other");
        b.change_there("Zwei", "bt-gun-other");
        let copy = versekit_core::jsonio::backup_name(&b.paths.app_file(hangar::FILE));
        let mut ending = None;
        match case {
            "read" => b.double.fail("/me/loadouts", 500, "INTERNAL", None, 1),
            "send" => b.double.fail(ROUTE, 500, "INTERNAL", None, 1),
            // The send goes through, the reading after it does not: the state stands as at the send.
            "reading again" | "end" => ending = Some(b.end_at_the_next_send()),
            _ => {
                let _ = std::fs::remove_file(&copy);
                std::fs::create_dir_all(&copy).expect("folder");
            }
        }
        let _ = b.sync.pass_now();
        if let Some(ending) = ending {
            ending.now();
        }
        b.double.heal();
        if case == "no copy" {
            std::fs::remove_dir_all(&copy).expect("folder gone");
        }
        b.pass();
        b.pass();
        assert!(b.asked().is_empty(), "{case}: {:?}", b.asked());
        assert_eq!(b.gun_here("Kampf"), "gun-other", "{case}");
        assert_eq!(b.gun_here("Zwei"), "gun-other", "{case}");
        assert!(b.there("Kampf").contains("bt-gun-other"), "{case}: {}", b.there("Kampf"));
        assert!(b.there("Zwei").contains("bt-gun-other"), "{case}: {}", b.there("Zwei"));
    }
}

#[test]
fn a_pass_that_cannot_look_at_a_loadout_keeps_what_is_on_its_way() {
    let b = two_guns("end-unlooked");
    let type_bt = b.double.ships()[0].type_bt.clone();
    b.set_gun_of("Kampf", "gun-other");
    let ending = b.end_at_the_next_send();
    b.pass();
    ending.now();
    b.double.clear_type_ports();
    b.pass();
    b.double.add_type_ports(
        &type_bt,
        &[
            ("hardpoint_Gun", "gun-stock", true),
            ("hardpoint_Battery", "bat-stock", false),
            ("hardpoint_Shield", "", true),
        ],
    );
    b.set_gun_of("Kampf", "gun-new");
    b.pass();
    assert_eq!(b.gun_here("Kampf"), "gun-new", "overwritten unasked");
    assert!(b.there("Kampf").contains("bt-gun-new"), "{}", b.there("Kampf"));
}

#[test]
fn what_arrived_is_kept_while_a_question_about_the_loadout_is_open() {
    let b = two_guns("end-asked");
    b.set_gun_of("Kampf", "gun-other");
    let ending = b.end_at_the_next_send();
    b.pass();
    ending.now();
    b.set_gun_of("Kampf", "gun-new");
    b.edit(|entry| {
        let mut changed = equipment::read_all(entry, &[]).0.into_iter().find(|e| e.name == "Kampf").expect("name");
        changed.put(equipment::Slot::new("hardpoint_shield", "gun-other", equipment::Acquisition::Purchased));
        equipment::replace_stored(entry, "Kampf", &changed, &|g| g.to_string(), &[]);
    });
    let id = b.there_value("Kampf", "loadoutId");
    b.double.change_loadout(&id, "slots", two_slots("bt-gun-other", "bt-gun-new"));
    b.pass();
    assert_eq!(b.asked(), [pair("differs", "Kampf")]);
    // The shield is brought into line by hand; the question is gone.
    b.edit(|entry| {
        let mut changed = equipment::read_all(entry, &[]).0.into_iter().find(|e| e.name == "Kampf").expect("name");
        changed.put(equipment::Slot::new("hardpoint_shield", "gun-new", equipment::Acquisition::Purchased));
        equipment::replace_stored(entry, "Kampf", &changed, &|g| g.to_string(), &[]);
    });
    b.pass();
    assert_eq!(b.gun_here("Kampf"), "gun-new", "overwritten unasked");
}

#[test]
fn what_goes_out_after_a_take_is_stored_before_it_goes() {
    let b = two_guns("end-after-take");
    b.change_there("Kampf", "bt-gun-other");
    // Changed here while the take was written.
    let path = b.paths.app_file(hangar::FILE);
    *b.after_take.lock().expect("after the take") = Some(Box::new(move || {
        let mut data = hangar::load(&path);
        hangar::edit_ships(&mut data, |ships| {
            let entry = &mut ships[0];
            let mut changed = equipment::read_all(entry, &[]).0.into_iter().find(|e| e.name == "Zwei").expect("name");
            changed.put(equipment::Slot::new("hardpoint_gun", "gun-other", equipment::Acquisition::Purchased));
            equipment::replace_stored(entry, "Zwei", &changed, &|g| g.to_string(), &[]);
        });
        assert!(hangar::save(&path, &mut data));
    }));
    let ending = b.end_at_the_next_send();
    b.pass();
    ending.now();
    b.set_gun_of("Zwei", "gun-new");
    b.pass();
    assert_eq!(b.gun_here("Zwei"), "gun-new", "overwritten unasked");
    assert!(b.there("Zwei").contains("bt-gun-new"), "{}", b.there("Zwei"));
}

#[test]
fn a_yes_holds_when_all_arrived_and_only_the_reading_after_it_failed() {
    let b = bench("yes-arrived", None, RIGHTS);
    b.ship(&[equipment_json("Kampf", true, &[gun("gun-new")])]);
    b.pass();
    b.sync.decide(b.approving());
    let ending = b.end_at_the_next_send();
    b.pass();
    ending.now();
    b.pass();
    let area = b.area();
    assert!(!area.iter().any(|(k, _)| k == "preview" || k == "preview_changed"), "{area:?}");
}

#[test]
fn a_take_that_wrote_nothing_is_not_on_its_way() {
    let b = two_guns("take-failed");
    b.change_there("Kampf", "bt-gun-other");
    let copy = versekit_core::jsonio::backup_name(&b.paths.app_file(hangar::FILE));
    let _ = std::fs::remove_file(&copy);
    std::fs::create_dir_all(&copy).expect("folder");
    let _ = b.sync.pass_now();
    std::fs::remove_dir_all(&copy).expect("folder gone");
    assert_eq!(b.gun_here("Kampf"), "gun-new", "nothing was taken");
    b.set_gun_of("Kampf", "gun-other");
    b.change_there("Kampf", "bt-gun-new");
    b.pass();
    assert_eq!(b.gun_here("Kampf"), "gun-other", "overwritten unasked");
    assert!(b.there("Kampf").contains("bt-gun-other"), "{}", b.there("Kampf"));
}

#[test]
fn a_loadout_brought_back_here_is_known_as_taken_when_the_pass_ends_there() {
    let b = two_guns("end-back");
    b.change_there("Zwei", "bt-gun-other");
    b.delete("Zwei");
    b.pass();
    assert_eq!(b.asked(), [pair("removed_here", "Zwei")]);
    b.create("Neu", "gun-other");
    let back = b.answering(Answer::Theirs);
    let ending = b.end_at_the_next_send();
    b.sync.decide(back);
    b.pass();
    assert_eq!(b.gun_here("Zwei"), "gun-other", "brought back");
    ending.now();
    b.change_there("Zwei", "bt-gun-new");
    b.pass();
    assert!(b.there("Zwei").contains("bt-gun-new"), "overwritten unasked: {}", b.there("Zwei"));
    assert_eq!(b.gun_here("Zwei"), "gun-new");
}
