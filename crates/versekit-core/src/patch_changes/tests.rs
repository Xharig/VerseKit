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

use std::sync::Mutex;

use super::*;
use crate::erkul_fetch::{FnFeed, pack};
use crate::paths::Host;
use crate::pypath::Flavor;

const CATALOG: &str = r#"{"patches": [
    {"dataVersion": "4.9.0-LIVE.12232306", "generatedAt": "2026-08-01T10:00:00Z",
     "summary": {"added": 24, "removed": 4, "modified": 250, "unchanged": 9000}, "path": "changelog.49.bin"},
    {"dataVersion": "4.10.0-LIVE.12519617", "generatedAt": "2026-10-02T10:00:00Z",
     "summary": {"added": 17, "removed": 1, "modified": 352}, "path": "changelog.410.bin"},
    {"dataVersion": "4.10.1-LIVE.12600000", "generatedAt": "2026-10-09T10:00:00Z",
     "summary": {"added": 0, "removed": 0, "modified": 0, "unchanged": 9100}, "path": "changelog.4101.bin"},
    {"dataVersion": "4.10.2-LIVE.12700000", "generatedAt": "2026-10-16T10:00:00Z",
     "summary": {"modified": 3}, "path": "changelog.missing.bin"}]}"#;

const CHANGELOG: &str = r#"{"summary": {"added": 1, "removed": 1, "modified": 2}, "categories": [
    {"kind": "weapons", "unchanged": 400, "added": [{"id": "w1", "name": "New Gun", "size": 3, "changes": []}],
     "modified": [{"id": "w2", "className": "C788_Cannon", "changes": [
        {"path": "weapon.ammo.impactRadius", "oldValue": 1090},
        {"path": "weapon.ammo.speed", "oldValue": 110, "newValue": 120}]}]},
    {"kind": "ships", "removed": [{"id": "s1", "name": "Old Ship"}],
     "modified": [{"id": "s2", "name": "Cutter", "changes": [
        {"path": "precomputed.fuel.burnRate.main", "oldValue": 1.25e-06, "newValue": 2.67e-07}]},
        {"id": "s3", "name": "Aurora", "changes": [{"path": "x", "newValue": 5}]}]}]}"#;

fn feed(asked: &'static Mutex<Vec<String>>, with_net: bool) -> impl Feed {
    FnFeed(move |path: &str| {
        asked.lock().unwrap().push(path.to_string());
        if !with_net {
            return None;
        }
        match path {
            "LIVE/catalog.bin" => Some(pack(CATALOG)),
            "LIVE/changelog.49.bin" | "LIVE/changelog.410.bin" => Some(pack(CHANGELOG)),
            _ => None,
        }
    })
}

fn paths_in(name: &str) -> (Paths, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("versekit-patches-{}-{name}", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let home = dir.to_string_lossy().into_owned();
    (Paths::new(Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, home.as_str())], &home)), dir)
}

#[test]
fn only_patches_with_changes_are_fetched_and_kept_once() {
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let (paths, dir) = paths_in("sync");
    let new = sync(&paths, &feed(&ASKED, true)).expect("reachable");
    assert_eq!(
        new,
        ["4.10.0-LIVE.12519617", "4.9.0-LIVE.12232306"],
        "newest first, the empty one and the missing one not"
    );
    assert!(!ASKED.lock().unwrap().iter().any(|p| p.contains("4101")), "an empty patch is never fetched");
    assert_eq!(stored(&paths), ["4.10.0-LIVE.12519617", "4.9.0-LIVE.12232306"]);
    let kept = load(&paths, "4.10.0-LIVE.12519617").expect("kept");
    assert_eq!(text(&kept, "quelle"), "erkul.games");
    assert_eq!(text(&kept, "datum"), "2026-10-02");
    let raw = std::fs::read_to_string(file(&paths, "4.10.0-LIVE.12519617")).unwrap();
    assert!(!raw.contains(", ") && !raw.contains(": "), "compact");
    ASKED.lock().unwrap().clear();
    assert_eq!(sync(&paths, &feed(&ASKED, true)), Ok(Vec::new()), "nothing new");
    assert!(ASKED.lock().unwrap().iter().all(|p| !p.contains("changelog.4")), "kept ones are not fetched again");
    assert_eq!(sync(&paths, &feed(&ASKED, false)), Err(Unreachable::Source));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_collection_keeps_what_the_source_dropped() {
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let (paths, dir) = paths_in("overview");
    sync(&paths, &feed(&ASKED, true)).unwrap();
    // The source now offers only the newest two.
    let offer: Vec<Offered> = offered(&feed(&ASKED, true)).unwrap().into_iter().take(2).collect();
    let list = overview(&paths, &offer);
    let seen: Vec<(&str, bool, bool, bool)> =
        list.iter().map(|p| (p.short.as_str(), p.empty, p.at_source, p.kept)).collect();
    assert_eq!(
        seen,
        [
            ("4.10.2", false, true, false),
            ("4.10.1", true, true, false),
            ("4.10.0", false, false, true),
            ("4.9.0", false, false, true),
        ],
        "a patch the source dropped stays, kept here"
    );
    assert_eq!(list[2].summary, Summary { added: 1, removed: 1, modified: 2 }, "the summary of the file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn builds_of_one_version_stand_with_the_newest_first() {
    let (paths, dir) = paths_in("builds");
    let offer: Vec<Offered> = ["4.10.3-LIVE.100", "4.10.3-LIVE.300", "4.10.3-LIVE.200", "4.9.0-LIVE.900"]
        .iter()
        .map(|version| Offered {
            version: (*version).to_string(),
            date: String::new(),
            summary: Summary { added: 1, removed: 0, modified: 0 },
            path: String::new(),
        })
        .collect();
    let versions: Vec<String> = overview(&paths, &offer).into_iter().map(|p| p.version).collect();
    assert_eq!(versions, ["4.10.3-LIVE.300", "4.10.3-LIVE.200", "4.10.3-LIVE.100", "4.9.0-LIVE.900"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_changes_are_flat_with_missing_values_kept_apart() {
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let (paths, dir) = paths_in("changes");
    sync(&paths, &feed(&ASKED, true)).unwrap();
    let all = changes(&paths, "4.10.0-LIVE.12519617", None);
    let seen: Vec<(&str, Fate, &str)> = all.iter().map(|c| (c.kind.as_str(), c.fate, c.name.as_str())).collect();
    assert_eq!(
        seen,
        [
            ("weapons", Fate::New, "New Gun"),
            ("weapons", Fate::Changed, "C788_Cannon"),
            ("ships", Fate::Gone, "Old Ship"),
            ("ships", Fate::Changed, "Cutter"),
            ("ships", Fate::Changed, "Aurora"),
        ]
    );
    assert_eq!(categories(&all), [("ships".to_string(), 3), ("weapons".to_string(), 2)], "the largest first");
    assert_eq!(changes(&paths, "4.10.0-LIVE.12519617", Some("weapons")).len(), 2);
    let cannon = &all[1].fields;
    assert_eq!((cannon[0].old.is_some(), cannon[0].new.is_none()), (true, true), "a field that went");
    assert_eq!(all[0].size, Some(Value::int(3)));
    assert!(changes(&paths, "4.10.1-LIVE.12600000", None).is_empty(), "not kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn values_are_written_as_the_python_version_writes_them() {
    crate::language::set_thread_language(crate::language::Choice::De);
    let f = |x: f64| number_text(Some(&Value::Float(x)), 4);
    assert_eq!(f(975.0), "975");
    assert_eq!(f(0.30000000004), "0.3");
    assert_eq!(f(123_456.789), "123457", "%g: six digits");
    assert_eq!(f(1_234_567.0), "1.23457e+06");
    assert_eq!(f(0.00012), "0.0001", "rounded to four places first");
    assert_eq!(number_text(Some(&Value::Float(0.0000125)), 8), "0.0000125", "small ones written out");
    assert_eq!(number_text(Some(&Value::Bool(true)), 4), "ja");
    assert_eq!(number_text(Some(&Value::int(42)), 4), "42");
    assert_eq!(number_text(None, 4), "—");
    assert_eq!(number_text(Some(&jsonio::loads("[1]").unwrap()), 4), "…");
}

#[test]
fn a_difference_always_shows_and_never_as_a_false_zero() {
    let v = |x: f64| Value::Float(x);
    // Four places: both 0; six: the second a false 0; eight: both shown.
    assert_eq!(pair(Some(&v(1.25e-06)), Some(&v(2.67e-07))), ("0.00000125".into(), "0.00000027".into()));
    assert_eq!(pair(Some(&Value::int(110)), Some(&Value::int(120))), ("110".into(), "120".into()));
    assert_eq!(percent(Some(&Value::int(110)), Some(&Value::int(120))), "  (+9 %)");
    assert_eq!(percent(Some(&Value::int(100)), Some(&Value::int(350))), "  (×3.5)");
    assert_eq!(percent(Some(&Value::int(0)), Some(&Value::int(5))), "", "no base");
    assert_eq!(percent(Some(&Value::int(1000)), Some(&Value::int(1004))), "", "under half a percent");
    assert_eq!(percent(Some(&Value::Bool(false)), Some(&Value::Bool(true))), "");
    assert_eq!(direction(Some(&Value::int(1)), Some(&Value::int(2))), 1);
    assert_eq!(direction(Some(&Value::int(2)), Some(&Value::int(1))), -1);
    assert_eq!(direction(Some(&Value::Bool(false)), Some(&Value::Bool(true))), 0, "truth is no rise");
}

#[test]
fn nested_values_name_what_differs() {
    crate::language::set_thread_language(crate::language::Choice::De);
    let old = jsonio::loads(r#"[{"consumes": [{"resource": "Power", "units": 4}], "gone": 1}]"#).unwrap();
    let new = jsonio::loads(r#"[{"consumes": [{"resource": "Power", "units": 6}], "added": 2}]"#).unwrap();
    // In the order of the full paths: `[0].added`, `[0].consumes[0].units`, `[0].gone`.
    assert_eq!(struct_diff(&old, &new, 3), "added neu: 2, units 4 → 6, gone fällt weg");
    assert_eq!(struct_diff(&old, &old, 3), t("s_pa_gleich"));
    assert!(struct_diff(&old, &new, 1).ends_with(&tf("s_pa_mehr", &[("n", Arg::from(2))])));
    let change = |old: Option<Value>, new: Option<Value>| FieldChange { path: "p".into(), old, new };
    assert_eq!(field_text(&change(Some(Value::int(1090)), None)), ("1090 → fällt weg".to_string(), Tone::Gone));
    assert_eq!(field_text(&change(None, Some(Value::int(5)))), ("neu: 5".to_string(), Tone::Up));
    assert_eq!(field_text(&change(Some(Value::int(3)), Some(Value::int(3)))), ("3 → 3".to_string(), Tone::Same));
    // A field the table does not know: a rise and a fall claim no judgement.
    assert_eq!(field_text(&change(Some(Value::int(4)), Some(Value::int(2)))).1, Tone::Plain);
    let at = |path: &str, old: i64, new: i64| {
        let change = FieldChange { path: path.into(), old: Some(Value::int(old)), new: Some(Value::int(new)) };
        field_text(&change).1
    };
    assert_eq!(at("weapon.ammo.damage.energy", 4, 6), Tone::Better);
    assert_eq!(at("weapon.ammo.damage.energy", 6, 4), Tone::Worse);
    assert_eq!(at("qdrive.params.cooldownTime", 4, 6), Tone::Worse, "a longer cooldown is worse");
    assert_eq!(at("qdrive.params.cooldownTime", 6, 4), Tone::Better);
}

#[test]
fn the_table_says_per_field_whether_more_is_better() {
    // More is better.
    for path in [
        "weapon.ammo.damage.physical",
        "weapon.ammo.speed",
        "weapon.ammo.penetration.base",
        "shield.maxShieldHealth",
        "shield.maxShieldRegen",
        "precomputed.hp.total",
        "precomputed.dps.burst",
        "precomputed.quantum.rangeGm",
        "precomputed.thrust.main",
        "precomputed.fuel.hydrogenCapacity",
        "qdrive.params.driveSpeed",
        "qdrive.params.stageOneAccelRate",
        "cooler.coolingRate",
        "weapon.fireActions[0].fireRate",
        "weapon.overheatTemperature",
    ] {
        assert_eq!(wish(path), Wish::More, "{path}");
    }
    // Less is better: the same words inside a longer one (`regen`, `rate`, `damage`) do not turn it around.
    for path in [
        "precomputed.fuel.burnRate.main",
        "precomputed.fuel.usagePerSecond.maneuver",
        "qdrive.params.cooldownTime",
        "qdrive.params.spoolUpTime",
        "qdrive.params.interdictionEffectTime",
        "shield.damagedRegenDelay",
        "shield.downedRegenDelay",
        "resource.online.signatureParams.em.nominalSignature",
        "weapon.heatPerShot",
        "weapon.recoil.kick",
        "weapon.spread.max",
        "vehicle.mass",
        "powerPlant.powerDraw",
    ] {
        assert_eq!(wish(path), Wish::Less, "{path}");
    }
    // Neutral: a resistance, the crew, the dimensions, a slot, and what the table does not know.
    for path in [
        "vehicle.crewSize",
        "vehicle.dimensions.x",
        "weapon.resistance.energy",
        "mounts[0].slots",
        "craftingBlueprint",
        "i18n.name",
        "something.unheard.of",
        "",
    ] {
        assert_eq!(wish(path), Wish::Neutral, "{path}");
    }
    // The last name decides, the groups before it only when it says nothing.
    assert_eq!(wish("armor.damageMultiplier.physical"), Wish::Neutral, "a multiplier reads both ways");
    assert_eq!(wish("weapon.overheatFixTime"), Wish::Less, "the time to recover from overheating");
    assert_eq!(wish("weapon.overheatCooldown"), Wish::Less);
    assert_eq!(wish("weapon.overheatTemperature"), Wish::More, "the limit before overheating");
    assert_eq!(wish("weapon.ammo.lifetime"), Wish::More);
    assert_eq!(wish("shield.damagedRegenDelay"), Wish::Less, "`shield` in the group does not turn the delay around");
    assert_eq!(wish("weapon.ammo.mystery"), Wish::More, "a field the table does not know takes its group");
    // `hp` is a name or the start or end of one, never a piece inside a longer word.
    for path in ["x.searchPath", "x.launchPower", "x.growthPerSecond", "x.lengthPerShot"] {
        assert_eq!(wish(path), Wish::Neutral, "{path}");
    }
    for path in ["ship.hp", "ship.maxHp", "ship.hpTotal", "precomputed.hp.total"] {
        assert_eq!(wish(path), Wish::More, "{path}");
    }
    // The indices of a path do not matter, nor the case.
    assert_eq!(wish("weapon.fireActions[3].FIRERATE"), Wish::More);
    assert_eq!(wish("a[1].cooldown[2]"), Wish::Less);
}

#[test]
fn the_search_finds_a_part_by_name_key_area_or_changed_field_whatever_the_case() {
    crate::language::set_thread_language(crate::language::Choice::De);
    let change = Change {
        kind: "ships".into(),
        fate: Fate::Changed,
        id: "DRAK_Cutter_01".into(),
        name: "Drake Cutter".into(),
        size: None,
        fields: vec![FieldChange {
            path: "precomputed.fuel.hydrogenCapacity".into(),
            old: Some(Value::int(1)),
            new: Some(Value::int(2)),
        }],
    };
    for hit in ["", "  ", "cutter", "DRAKE", "drak_cutter", "Ships", "wasserstoff", "TANK", "hydrogencapacity"] {
        assert!(matches(&change, hit), "should fit: {hit:?}");
    }
    for miss in ["avenger", "weapons", "schild", "cutterx"] {
        assert!(!matches(&change, miss), "should not fit: {miss:?}");
    }
    // The readable name follows the language in use.
    crate::language::set_thread_language(crate::language::Choice::En);
    assert!(!matches(&change, "wasserstoff"), "the German name is not searched in English");
    assert!(matches(&change, "Hydrogen TANK"));
    crate::language::set_thread_language(crate::language::Choice::De);
}

#[test]
fn the_fields_that_real_patches_changed_are_placed_by_hand() {
    // The paths of the patches 4.9.0 to 4.10.2 (only the names of the fields), each placed by what it means.
    let more = [
        "precomputed.fuel.hydrogenCapacity",
        "precomputed.fuel.quantumCapacity",
        "precomputed.quantum.rangeGm",
        "weapon.ammo.penetration.base",
        "weapon.ammo.damage.physical",
        "weapon.ammo.damage.energy",
        "weapon.fireActions[0].fireRate",
        "qdrive.params.driveSpeed",
        "qdrive.params.stageOneAccelRate",
        "qdrive.params.stageTwoAccelRate",
        "fuelPod.capacity",
        "precomputed.dps.burst",
        "precomputed.dps.pilotBurst",
        "precomputed.thrust.total",
        "precomputed.thrust.main",
        "precomputed.thrust.maneuver",
        "precomputed.thrust.retro",
        "precomputed.hp.total",
        "precomputed.hp.vital",
        "precomputed.hp.secondary",
        "precomputed.hp.breakable",
        "precomputed.flight.pitch",
        "precomputed.flight.roll",
        "precomputed.flight.yaw",
        "precomputed.flight.boostedPitch",
        "mining.beams[0].damagePerSecond.energy",
    ];
    let less = [
        "precomputed.fuel.burnRate.main",
        "precomputed.fuel.burnRate.maneuver",
        "precomputed.fuel.burnRate.retro",
        "precomputed.fuel.usagePerSecond.main",
        "precomputed.fuel.usagePerSecond.retro",
        "qdrive.params.cooldownTime",
        "qdrive.params.spoolUpTime",
        "qdrive.params.interdictionEffectTime",
        "precomputed.signatureAtRest.em.nominal",
        // What a quantum drive draws while it spools up: a rise is worse.
        "resource.states[1].flows[1].consumes[0].units",
    ];
    let neutral = [
        "weapon.ammo.penetration.nearRadius",
        "weapon.ammo.penetration.farRadius",
        "qdrive.params.engageSpeed",
        "vehicle.crewSize",
        "vehicle.dimensions",
        "vehicle.dimensions.x",
        "i18n.name",
        "craftingBlueprint",
        "resource.states[0].flows",
        "params.positiveAngularScale.x",
        "params.negativeAngularScale.z",
        "params.positiveLinearScale.x",
        "modifiers[0].weaponBuff.regenMaxAmmoLoadMultiplier",
        "slots[3].item.armor.damageMultiplier.energy",
    ];
    for (paths, expected) in [(&more[..], Wish::More), (&less[..], Wish::Less), (&neutral[..], Wish::Neutral)] {
        for path in paths {
            assert_eq!(wish(path), expected, "{path}");
        }
    }
    assert_eq!(wish("part.heatCapacity"), Wish::More, "the heat a part takes is not the heat it makes");
    assert_eq!(wish("part.heatGeneration"), Wish::Less);
}

#[test]
fn a_change_is_better_or_worse_by_the_field_and_the_way_it_went() {
    let (i, f) = (Value::int, Value::Float);
    let v = |path: &str, old: &Value, new: &Value| verdict(path, Some(old), Some(new));
    assert_eq!(v("weapon.ammo.speed", &i(100), &i(120)), Verdict::Better);
    assert_eq!(v("weapon.ammo.speed", &i(120), &i(100)), Verdict::Worse);
    assert_eq!(v("qdrive.params.cooldownTime", &f(5.0), &f(3.5)), Verdict::Better);
    assert_eq!(v("qdrive.params.cooldownTime", &f(3.5), &f(5.0)), Verdict::Worse);
    assert_eq!(v("weapon.ammo.speed", &i(100), &i(100)), Verdict::Neutral, "the same");
    assert_eq!(v("unknown.field", &i(1), &i(9)), Verdict::Neutral, "unknown");
    assert_eq!(v("weapon.ammo.speed", &Value::Bool(false), &Value::Bool(true)), Verdict::Neutral, "truth");
    assert_eq!(v("weapon.ammo.speed", &Value::str("a"), &Value::str("b")), Verdict::Neutral, "text");
    assert_eq!(verdict("weapon.ammo.speed", None, Some(&i(5))), Verdict::Neutral, "a field that came");
    assert_eq!(verdict("weapon.ammo.speed", Some(&i(5)), None), Verdict::Neutral, "a field that went");
}

#[test]
fn a_version_from_the_net_stays_in_its_folder() {
    assert_eq!(safe_name("../../evil/4.10"), ".._.._evil_4.10");
    assert_eq!(safe_name(""), "unbekannt");
    let dir = std::env::temp_dir().join(format!("versekit-patches-{}-ordner", crate::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let appdata = dir.to_string_lossy().into_owned();
    let vars = [
        ("APPDATA", appdata.as_str()),
        ("LOCALAPPDATA", appdata.as_str()),
        ("USERPROFILE", appdata.as_str()),
        ("HOME", appdata.as_str()),
        ("XDG_CONFIG_HOME", appdata.as_str()),
    ];
    let home = Host::new(Flavor::native(), &vars, &appdata);
    let paths = Paths::new(home);
    let target = folder(&paths);
    assert!(target.ends_with(FOLDER) && target.starts_with(&appdata), "{target}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_kept_patch_says_how_many_items_stayed_the_same() {
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let (paths, dir) = paths_in("unveraendert");
    sync(&paths, &feed(&ASKED, true)).unwrap();
    assert_eq!(unchanged(&paths, "4.10.0-LIVE.12519617"), None, "one of two areas says it: no part as the whole");
    assert_eq!(unchanged(&paths, "4.10.1-LIVE.12600000"), None, "not kept");
    // A file whose summary says it wins over the areas.
    let target = file(&paths, "4.11.0-LIVE.1");
    let write = |text: &str| std::fs::write(&target, text).unwrap();
    write(
        r#"{"version": "4.11.0-LIVE.1", "summary": {"unchanged": 9000},
            "categories": [{"kind": "ships", "unchanged": 5}]}"#,
    );
    assert_eq!(unchanged(&paths, "4.11.0-LIVE.1"), Some(9000));
    let areas = r#"[{"kind": "ships", "unchanged": 5}, {"kind": "weapons", "unchanged": 7}]"#;
    write(&format!(r#"{{"version": "4.11.0-LIVE.1", "summary": {{"unchanged": null}}, "categories": {areas}}}"#));
    assert_eq!(unchanged(&paths, "4.11.0-LIVE.1"), Some(12), "an empty summary leaves it to the areas, all of them");
    write(r#"{"version": "4.11.0-LIVE.1", "categories": [{"kind": "ships"}]}"#);
    assert_eq!(unchanged(&paths, "4.11.0-LIVE.1"), None, "nothing said, nothing counted");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_largest_rises_and_falls_are_found_in_percent_of_the_old_value() {
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let (paths, dir) = paths_in("groesste");
    sync(&paths, &feed(&ASKED, true)).unwrap();
    let all = changes(&paths, "4.10.0-LIVE.12519617", None);
    let (rises, falls) = largest_moves(&all, 3);
    let named = |list: &[Move]| list.iter().map(|m| (m.name.clone(), m.path.clone())).collect::<Vec<_>>();
    assert_eq!(named(&rises), [("C788_Cannon".to_string(), "weapon.ammo.speed".to_string())]);
    assert_eq!(named(&falls), [("Cutter".to_string(), "precomputed.fuel.burnRate.main".to_string())]);
    assert!((rises[0].share - 100.0 / 11.0).abs() < 1e-9, "{}", rises[0].share);
    assert!((falls[0].share + 78.64).abs() < 1e-9, "{}", falls[0].share);
    let _ = std::fs::remove_dir_all(&dir);

    let field = |path: &str, old: Value, new: Value| FieldChange { path: path.into(), old: Some(old), new: Some(new) };
    let item = |fate: Fate, name: &str, fields: Vec<FieldChange>| Change {
        kind: "weapons".into(),
        fate,
        id: String::new(),
        name: name.into(),
        size: None,
        fields,
    };
    let (f, i) = (Value::Float, Value::int);
    let made = [
        item(
            Fate::Changed,
            "A",
            vec![
                field("up.small", i(100), i(110)),
                field("up.big", f(2.0), f(7.0)),
                field("from.zero", i(0), i(5)),
                field("truth", Value::Bool(false), Value::Bool(true)),
                field("tiny", i(1000), i(1004)),
                field("down", i(100), i(40)),
                field("negative.base", f(-1.0), f(2.0)),
                field("endless", f(1e-300), f(1e300)),
            ],
        ),
        item(Fate::Changed, "B", vec![field("up.same", i(100), i(110)), field("down.more", f(4.0), f(0.5))]),
        // A new item has no old value to compare with, even when its file names one.
        item(Fate::New, "C", vec![field("up.huge", i(1), i(1000))]),
    ];
    let (rises, falls) = largest_moves(&made, 2);
    let paths_of = |list: &[Move]| list.iter().map(|m| m.path.as_str()).collect::<Vec<_>>().join(",");
    assert_eq!(paths_of(&rises), "up.big,up.small", "the largest first, cut at two, equal ones in their order");
    assert_eq!(paths_of(&falls), "down.more,down", "by size: -87.5 % before -60 %");
    let rises = largest_moves(&made, 9).0;
    // Left out: a base of zero or below, truth, a tiny change, an endless share, a new item.
    assert_eq!(paths_of(&rises), "up.big,up.small,up.same");
    assert_eq!(share_text(Some(&i(100)), Some(&i(120))), "+20 %");
    assert_eq!(share_text(Some(&i(100)), Some(&i(350))), "×3.5");
    assert_eq!(share_text(Some(&i(1000)), Some(&i(1004))), "");
}

#[test]
fn the_patches_looked_at_are_kept_and_the_others_are_unread() {
    let (paths, dir) = paths_in("gelesen");
    assert_eq!(seen(&paths), None, "never opened");
    let patch = |version: &str, empty: bool| Patch {
        version: version.into(),
        short: String::new(),
        date: String::new(),
        summary: Summary::default(),
        empty,
        at_source: true,
        kept: false,
        own: false,
        confidential: false,
    };
    let list = [patch("4.11.0-LIVE.2", false), patch("4.10.1-LIVE.1", true), patch("4.10.0-LIVE.1", false)];
    let looked: BTreeSet<String> = ["4.10.0-LIVE.1".to_string()].into();
    set_seen(&paths, &looked).unwrap();
    assert_eq!(seen(&paths), Some(looked.clone()));
    assert!(stored(&paths).is_empty(), "the file is no patch file");
    assert_eq!(unread(&list, &looked), ["4.11.0-LIVE.2"], "a patch without changes is never unread");
    assert!(unread(&list, &list.iter().map(|p| p.version.clone()).collect()).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// An own comparison as `stand_diff` writes it, in the least form the list needs.
fn put_own(paths: &Paths, version: &str, channel: &str) {
    let text = format!(
        r#"{{"version": "{version}", "kanal": "{channel}", "quelle": "eigen", "datum": "2026-10-05",
        "summary": {{"added": 1, "removed": 0, "modified": 2}}, "categories": []}}"#
    );
    std::fs::write(own_file(paths, version), text).unwrap();
}

#[test]
fn one_version_from_two_sources_is_one_row() {
    static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let (paths, dir) = paths_in("two-sources");
    put_own(&paths, "4.10.0-live.12519617", "LIVE");
    let new = sync(&paths, &feed(&ASKED, true)).expect("reachable");
    assert_eq!(
        new,
        ["4.10.0-LIVE.12519617", "4.9.0-LIVE.12232306"],
        "an own file does not keep erkul's from being kept"
    );
    assert_eq!(stored(&paths), ["4.10.0-LIVE.12519617", "4.9.0-LIVE.12232306"], "listed once, not three times");
    let list = overview(&paths, &[]);
    assert_eq!(list.len(), 2);
    let both = list.iter().find(|p| p.short == "4.10.0").unwrap();
    assert!(both.own && both.kept, "{both:?}");
    assert!(!list.iter().find(|p| p.short == "4.9.0").unwrap().own);
    let source = |data: Option<Map>| text(&data.expect("kept"), "quelle");
    assert_eq!(source(load(&paths, "4.10.0-LIVE.12519617")), "eigen", "the own comparison is the one shown");
    assert_eq!(source(load_own(&paths, "4.10.0-LIVE.12519617")), "eigen");
    assert_eq!(source(load_erkul(&paths, "4.10.0-LIVE.12519617")), "erkul.games", "erkul's stays for the cross-check");
    assert_eq!(source(load(&paths, "4.9.0-LIVE.12232306")), "erkul.games", "without an own one erkul's is shown");
    let offered = [Offered {
        version: "4.10.0-LIVE.12519617".into(),
        date: "2026-10-02".into(),
        summary: Summary { added: 17, removed: 1, modified: 352 },
        path: String::new(),
    }];
    assert_eq!(
        overview(&paths, &offered).len(),
        2,
        "the offered one and the kept one of another spelling are one patch"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_same_patch_is_told_by_version_and_build() {
    assert!(same_version("4.10.0-LIVE.12519617", "4.10.0-live.12519617"));
    assert!(same_version("4.10.0-LIVE.12519617", "4.10.0-HOTFIX.12519617"), "the same build number");
    assert!(!same_version("4.10.0-LIVE.12519617", "4.10.0-LIVE.12600000"));
    assert!(!same_version("4.10.0", "4.10.1"));
    assert!(!same_version("4.10.0-LIVE.1", "4.10.0-LIVE.1x"), "a short number is no build");
}

#[cfg(not(feature = "test-build"))]
#[test]
fn an_own_file_of_a_channel_the_program_is_not_built_for_is_not_listed() {
    let (paths, dir) = paths_in("own-channel");
    put_own(&paths, "5.0.0-EPTU.1", "EPTU");
    put_own(&paths, "5.0.0-TECH-PREVIEW.2", "TECH-PREVIEW");
    put_own(&paths, "4.10.0-LIVE.12519617", "LIVE");
    assert_eq!(stored(&paths), ["4.10.0-LIVE.12519617"]);
    assert!(load_own(&paths, "5.0.0-EPTU.1").is_none());
    assert!(load(&paths, "5.0.0-TECH-PREVIEW.2").is_none());
    assert!(changes(&paths, "5.0.0-EPTU.1", None).is_empty());
    assert_eq!(overview(&paths, &[]).len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_is_not_an_own_comparison_is_not_one() {
    let (paths, dir) = paths_in("not-own");
    std::fs::write(
        own_file(&paths, "4.10.0-LIVE.1"),
        r#"{"version": "4.10.0-LIVE.1", "kanal": "LIVE", "quelle": "erkul.games"}"#,
    )
    .unwrap();
    assert!(stored(&paths).is_empty(), "a name that looks like ours is not enough");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_ptu_comparison_kept_with_the_old_mark_is_no_longer_confidential() {
    let (paths, dir) = paths_in("old-mark");
    let file = |version: &str, channel: &str| {
        let source = crate::stand_diff::SOURCE;
        let text = format!(
            r#"{{"version": "{version}", "kanal": "{channel}", "quelle": "{source}", "vertraulich": true, "von": "x", "summary": {{}}}}"#
        );
        std::fs::write(own_file(&paths, version), text).unwrap();
    };
    file("5.0.0-PTU.1", "PTU");
    assert!(own_extras(&paths, "5.0.0-PTU.1").is_some_and(|e| !e.confidential), "PTU is public");
    assert!(!overview(&paths, &[]).iter().any(|p| p.confidential), "nor in the list");
    // The channel decides: a file of a channel under an agreement keeps its mark (in the test build, which knows it).
    file("5.0.0-EPTU.2", "EPTU");
    assert_eq!(own_extras(&paths, "5.0.0-EPTU.2").is_some_and(|e| e.confidential), crate::edition::IS_TEST_BUILD);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_own_comparison_gives_its_counts_scales_gaps_and_the_rows_that_many_entries_share() {
    use crate::stands::{Area, Leaf, Stand, probe_of};
    let (paths, dir) = paths_in("own-extras");
    let make = |build: &str, level: i64, names: &[(&str, &str)], placeholders: usize| {
        let mut stand = Stand::new("LIVE", build, "2026-11-17", "r");
        let mut ships = Area::default();
        for (key, name) in names {
            ships.entries.insert((*key).into(), [("name".to_string(), Leaf::Text((*name).into()))].into());
        }
        for i in 0..placeholders {
            ships.entries.insert(format!("p{i}"), [("name".to_string(), Leaf::Text("~mission(X)".into()))].into());
        }
        stand.areas.insert("schiffe.schiffe".into(), ships);
        let mut ranks = Area::default();
        for i in 0..level {
            ranks.entries.insert(format!("r{i}"), [(String::new(), Leaf::Int(i * 100))].into());
        }
        stand.areas.insert("rufstufen.stufen".into(), ranks);
        stand.probe = probe_of(&stand.areas);
        stand
    };
    let old = make("4.9.0-LIVE.1111111", 51, &[("a", "Old"), ("b", "Old"), ("c", "Old")], 0);
    let new = make("4.10.0-LIVE.2222222", 5, &[("a", "New"), ("b", "New"), ("c", "New")], 2);
    let cmp = crate::stand_diff::compare(&old, &new);
    crate::stand_diff::write_patch(&paths, &cmp).unwrap().unwrap();

    let extras = own_extras(&paths, "4.10.0-LIVE.2222222").expect("the file of an own comparison");
    assert_eq!(extras.from, "4.9.0-LIVE.1111111");
    assert!(!extras.confidential && !extras.reader_changed);
    let ships = extras.counts.iter().find(|c| c.area == "schiffe.schiffe").unwrap();
    assert_eq!((ships.old, ships.new, ships.added, ships.changed), (3, 5, 2, 3));
    assert_eq!(extras.scales[0].old, Some((51, Some(5000))));
    assert_eq!(extras.scales[0].new, Some((5, Some(400))), "a scale rebuilt has a line of its own");
    assert!(
        extras
            .warnings
            .iter()
            .any(|w| w.name == "platzhalter" && (w.old, w.new) == (0, 2) && w.class == "sieht_anders_aus")
    );
    let row = extras.rows.get(&("schiffe.schiffe".to_string(), '~', "a".to_string())).expect("one row for the three");
    assert_eq!(row.count, 3);
    assert_eq!(row.examples, ["a", "b", "c"]);
    assert_eq!(row.kinds, [("name".to_string(), "text".to_string())]);
    assert!(own_extras(&paths, "4.9.0-LIVE.1111111").is_none(), "erkul's file or none says nothing of the kind");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The areas of an own comparison show as names for the player, grouped, in both languages; the tables of the
/// reader are not shown, and what is unknown is "Sonstiges", never the name of a table.
#[test]
fn own_areas_show_as_plain_groups_and_never_as_table_names() {
    let tables = [
        "katalog.werte",
        "werte.items",
        "auftragsruf.angaben",
        "katalog.namen_fehlen",
        "wikelo.angebote",
        "werte.recipes",
        "katalog.missionen",
        "katalog.bauplaene",
        "schiffe.ships",
        "rufstufen.stufen",
        "aktionsnamen.namen",
        "neuer_bereich.tabelle_x",
    ];
    let shown: Vec<(String, Option<String>)> = tables.iter().map(|t| (t.to_string(), area_group(t))).collect();
    for lang in crate::language::Lang::ALL {
        crate::language::with_language(lang, || {
            for (table, group) in &shown {
                let Some(group) = group else { continue };
                let text = area_text(group);
                assert!(!text.contains('.') && !text.contains('_') && !text.starts_with("s_pa_"), "{table}: {text}");
                assert_ne!(text, *table);
            }
        });
    }
    let hidden: Vec<&str> = shown.iter().filter(|(_, g)| g.is_none()).map(|(t, _)| t.as_str()).collect();
    assert_eq!(hidden, ["katalog.namen_fehlen"]);
    let group = |t: &str| area_group(t).unwrap();
    assert_eq!(group("katalog.werte"), group("werte.items"), "alike tables are one group");
    assert_eq!(group("neuer_bereich.tabelle_x"), "sonstiges");
    assert_eq!(area_group("ships").as_deref(), Some("ships"), "an area of erkul keeps its name");
    // Every group has a name in both languages.
    for group in AREA_GROUPS {
        for lang in crate::language::Lang::ALL {
            let key = format!("s_pa_bereich_{group}");
            assert_ne!(crate::language::with_language(lang, || t(&key)), key, "{group}");
        }
    }
}

/// The numbers of the tables of one group are summed, those of tables without use for the player are left out.
#[test]
fn the_numbers_of_alike_tables_are_one_row_of_the_group() {
    let row = |area: &str, old, new| AreaNumbers { area: area.into(), old, new, added: 1, ..AreaNumbers::default() };
    let rows =
        grouped_numbers(&[row("katalog.werte", 10, 12), row("werte.items", 5, 5), row("katalog.namen_fehlen", 1, 2)]);
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].area.as_str(), rows[0].old, rows[0].new, rows[0].added), ("gegenstaende", 15, 17, 2));
}
