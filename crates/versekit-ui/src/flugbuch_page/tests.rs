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

//! The lines of the logs are made up; the page is driven without a window (egui_kittest).

use std::path::PathBuf;

use egui::accesskit::Role;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_core::envvars::ENV_HOME;
use versekit_core::flugbuch;
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::logsource::LogSource;
use versekit_core::paths::ENV_INSTALL_DIR;
use versekit_core::pypath::Flavor;
use versekit_core::{location, mission_log, theme};

use super::*;

const OWN: &str = "RSI_Polaris_465232524500";

/// A data folder and a game folder of their own, so that nothing real is touched.
fn world(tag: &str) -> (PathBuf, Paths) {
    let root =
        std::env::temp_dir().join(format!("versekit-flugbuch-seite-{tag}-{}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&root);
    let (home, game) = (root.join("home"), root.join("LIVE"));
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&game).unwrap();
    let (home_text, game_text) = (home.to_string_lossy().into_owned(), game.to_string_lossy().into_owned());
    let host = Host::new(
        Flavor::native(),
        &[(ENV_HOME, home_text.as_str()), (ENV_INSTALL_DIR, game_text.as_str())],
        root.to_str().unwrap(),
    );
    (root, Paths::new(host))
}

/// A made-up log of one session: a landing, a target, a jump, a contract's second.
fn session_log(day: u32, place_number: &str) -> String {
    let stamp = |minute: u32, second: u32| format!("<2026-10-{day:02}T10:{minute:02}:{second:02}.000Z>");
    let mut out = format!("{} Start OnClientSpawned\n", stamp(0, 0));
    out.push_str(&format!(
        "{} <Update Inventory Location> Player [Xharig] is changing location. Landing [0] -> [{place_number}]. Location [0] -> [5]\n",
        stamp(1, 0)
    ));
    out.push_str(&format!(
        "{} <Player Selected Quantum Target - Local> a | {OWN}[900001]|b Player has selected point LOC_rs_ext_nyx-castra_jp1 as their destination\n",
        stamp(10, 0)
    ));
    out.push_str(&format!(
        "{} <Quantum Drive Arrived - Arrived at Final Destination> a | {OWN}[900002]|b\n",
        stamp(11, 0)
    ));
    out.push_str(&format!(
        "{} [Notice] <Join PU> address[35.241.242.86] port[64388] shard[pub_euw1b_12881860_420] locationId[5629]\n",
        stamp(12, 0)
    ));
    out.push_str(&format!("{} <SystemQuit>\n{} Ende\n", stamp(40, 0), stamp(41, 0)));
    out
}

/// Two sessions on two days, a learned place and one contract that began in the second.
fn fill(paths: &Paths, root: &std::path::Path) {
    let logs = root.join("logs");
    std::fs::create_dir_all(&logs).unwrap();
    let mut files = Vec::new();
    for (day, number) in [(1, "123"), (2, "123")] {
        let file = logs.join(format!("Game-{day}.log"));
        std::fs::write(&file, session_log(day, number)).unwrap();
        files.push(file.to_str().unwrap().to_string());
    }
    let source = LogSource::new(paths, LogSource::sources_of(paths));
    assert_eq!(flugbuch::catch_up(&source, &files), 2);
    location::remember(paths, &vec![("123".to_string(), "Nyx_Levski".to_string())]);
    let contract = vec![
        ("name".to_string(), Value::str("Retake the Outpost")),
        ("wann".to_string(), Value::str("2026-10-02T10:20:00")),
        ("bis".to_string(), Value::str("2026-10-02T10:30:00")),
        ("zustand".to_string(), Value::str(mission_log::COMPLETED)),
        ("bauplaene".to_string(), Value::Array(vec![Value::str("Arclight Helm")])),
    ];
    mission_log::save(paths, &[contract]);
}

fn harness(state: FlightState, width: f32) -> Harness<'static, FlightState> {
    let mut harness = Harness::builder()
        .with_size(vec2(width, 2400.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            |ui, state: &mut FlightState| {
                show(ui, theme::current(), state);
            },
            state,
        );
    harness.run_steps(3);
    harness
}

/// The page on real files, loaded to the end.
fn loaded(tag: &str, width: f32) -> (PathBuf, Paths, Harness<'static, FlightState>) {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let (root, paths) = world(tag);
    fill(&paths, &root);
    let mut harness = harness(FlightState::of(&paths), width);
    harness.state_mut().wait();
    harness.run_steps(3);
    (root, paths, harness)
}

/// The page of made-up sessions, nothing read.
fn of_sessions(sessions: Vec<Session>) -> Harness<'static, FlightState> {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let mut state = FlightState::sample();
    state.view = Some(Arc::new(View::of(Book::of_sessions(sessions))));
    harness(state, 1100.0)
}

fn labels(harness: &Harness<'static, FlightState>, part: &str) -> usize {
    harness.query_all_by_label_contains(part).count()
}

fn click_tab(harness: &mut Harness<'static, FlightState>, key: &str) {
    harness.get_by_role_and_label(Role::Tab, &t(key)).click();
    harness.run_steps(3);
}

/// What a screen reader says for the head of a session.
fn head_name(brief: &Brief) -> String {
    let when = formats::date_time(language::current(), brief.start as f64);
    tf("s_flb_z_name", &[("when", Arg::from(when)), ("summary", Arg::from(brief_text(brief)))])
}

/// How many heads of sessions stand.
fn heads(harness: &Harness<'static, FlightState>) -> usize {
    let view = harness.state().view.clone().expect("loaded");
    view.briefs
        .iter()
        .filter(|brief| harness.query_by_role_and_label(Role::Button, &head_name(brief)).is_some())
        .count()
}

/// Clicks the head of the session that began at `start`.
fn click_head(harness: &mut Harness<'static, FlightState>, start: i64) {
    let view = harness.state().view.clone().expect("loaded");
    let brief = view.briefs.iter().find(|b| b.start == start).expect("a session");
    harness.get_by_role_and_label(Role::Button, &head_name(brief)).click();
    harness.run_steps(3);
}

#[test]
fn the_page_shows_a_box_per_session_the_newest_open() {
    let (root, _, harness) = loaded("liste", 1100.0);
    for title in ["Sitzungen", "Exportieren", "Alles", "Reisen", "Aufträge & Baupläne", "Gefahr"] {
        assert!(harness.query_by_label(title).is_some(), "{title}");
    }
    let state = harness.state();
    let view = state.view.clone().expect("loaded");
    assert_eq!(view.briefs.len(), 2);
    assert!(view.briefs[0].start > view.briefs[1].start, "the newest first");
    assert_eq!(state.open, [view.briefs[0].start].into_iter().collect(), "only the newest is open");
    assert_eq!(state.selected, Some(view.briefs[0].start), "the export takes the newest");
    // The head of each box counts what happened; only the newest has the contract and its blueprint.
    assert!(
        head_name(&view.briefs[0]).contains("1 Ort · Aufträge: 1 angenommen, 1 beendet · 1 Bauplan"),
        "the head of the newest"
    );
    assert!(!head_name(&view.briefs[1]).contains("Aufträge"), "the older one has no contract");
    assert_eq!(heads(&harness), 2, "a head per session");
    // The newest is open: its legs and below them what happened.
    assert!(labels(&harness, "Auftrag angenommen: Retake the Outpost") > 0);
    assert!(labels(&harness, "Bauplan erhalten: Arclight Helm") > 0);
    assert!(labels(&harness, "Quantensprung nach") > 0, "an own jump to the target");
    assert!(labels(&harness, "Nyx Levski · ") > 0, "the stay at the place is a leg");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_click_on_the_head_opens_and_closes_a_session_and_the_export_takes_the_one_opened_last() {
    let (root, _, mut harness) = loaded("klick", 1100.0);
    let view = harness.state().view.clone().expect("loaded");
    let (newest, older) = (view.briefs[0].start, view.briefs[1].start);
    let jumps = labels(&harness, "Quantensprung nach");
    click_head(&mut harness, older);
    assert!(harness.state().open.contains(&older) && harness.state().open.contains(&newest), "both open");
    assert_eq!(harness.state().selected, Some(older), "the export takes the one opened last");
    assert!(labels(&harness, "Quantensprung nach") > jumps, "the jump of the older one shows too");
    click_head(&mut harness, newest);
    assert!(!harness.state().open.contains(&newest), "closed again");
    assert_eq!(labels(&harness, "Auftrag angenommen: Retake the Outpost"), 0, "the closed box shows only its head");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_views_choose_the_lines_and_are_kept() {
    let (root, paths, mut harness) = loaded("ansichten", 1100.0);
    assert_eq!(harness.state().lens, Lens::All, "everything from the start");
    click_tab(&mut harness, "s_flb_l_gefahr");
    assert_eq!(labels(&harness, "Auftrag angenommen"), 0, "no contract under danger");
    assert_eq!(labels(&harness, "Quantensprung nach"), 0, "no jump under danger");
    assert!(labels(&harness, &t("s_flb_a_leer")) > 0, "the open session says that it has nothing of the view");
    click_tab(&mut harness, "s_flb_l_auftraege");
    assert!(labels(&harness, "Auftrag angenommen: Retake the Outpost") > 0);
    assert!(labels(&harness, "Bauplan erhalten: Arclight Helm") > 0);
    assert_eq!(labels(&harness, "Quantensprung nach"), 0, "no jump under contracts");
    assert!(labels(&harness, "Nyx Levski · ") > 0, "the contract stands under the leg it happened in");
    click_tab(&mut harness, "s_flb_l_reisen");
    assert_eq!(labels(&harness, "Quantensprung nach"), 0, "the travels show the places, no line under them");
    assert_eq!(labels(&harness, "Auftrag angenommen"), 0, "no contract under travel");
    // Kept in the settings: the page opened anew starts with it.
    assert_eq!(paths.setting(SETTING_VIEW).as_deref(), Some("reisen"));
    assert_eq!(FlightState::of(&paths).lens, Lens::Travel, "a new page reads it");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_switch_only_the_places_of_before_opens_the_travels() {
    let (root, paths) = world("alt-orte");
    assert_eq!(FlightState::of(&paths).lens, Lens::All);
    paths.set_setting(SETTING_ONLY_PLACES, Value::Bool(true));
    assert_eq!(FlightState::of(&paths).lens, Lens::Travel, "the old switch was on");
    paths.set_setting(SETTING_VIEW, Value::str("gefahr"));
    assert_eq!(FlightState::of(&paths).lens, Lens::Danger, "a view kept wins");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_technical_lines_stand_only_on_request_and_the_switch_is_kept() {
    let (root, paths, mut harness) = loaded("technik", 1100.0);
    assert!(!harness.state().technical, "off from the start");
    assert_eq!(labels(&harness, "Shard gewechselt"), 0, "the shard is technical");
    harness.get_by_role_and_label(Role::CheckBox, &t("s_flb_technik")).click();
    harness.run_steps(3);
    assert!(labels(&harness, "Shard gewechselt") > 0, "on request");
    assert!(paths.setting_bool(SETTING_TECHNICAL, false), "in the settings");
    assert!(FlightState::of(&paths).technical, "a new page reads it");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn every_on_the_way_one_after_the_other_is_one_line_from_place_to_place() {
    let at = SAMPLE_START;
    let place = |seconds: i64, number: &str| Event {
        at: at + seconds,
        kind: Kind::Place,
        data: Data { place: Some(number.to_string()), ..Data::default() },
    };
    let jump = |seconds: i64| Event { at: at + seconds, kind: Kind::Jump, data: Data::default() };
    let events = vec![
        place(100, "1"),
        place(200, "0"),
        place(300, "0"),
        jump(350),
        place(400, "0"),
        jump(450),
        place(500, "0"),
        place(600, "2"),
    ];
    let mut harness = of_sessions(vec![Session { start: at, end: at + 1800, account: String::new(), events }]);
    assert_eq!(labels(&harness, "Unterwegs"), 0, "no line of its own for the way");
    let view = harness.state().view.clone().expect("loaded");
    let filtered = harness.state_mut().filtered(&view, at, Lang::De).expect("worked out");
    let shown: Vec<(bool, &str)> = filtered
        .entries
        .iter()
        .map(|entry| match entry {
            Entry::Leg { text, .. } => (true, text.as_str()),
            Entry::Line { text, .. } => (false, text.as_str()),
        })
        .collect();
    assert_eq!(shown.len(), 5, "three legs and the two jumps: {shown:?}");
    assert!(shown[0].0 && shown[1].0 && shown[4].0, "{shown:?}");
    assert!(
        shown[1].1.contains(" → ") && shown[1].1.contains("2 eigene Sprünge"),
        "one leg from place to place: {shown:?}"
    );
    assert_eq!((shown[2], shown[3]), ((false, "Quantensprung"), (false, "Quantensprung")), "each jump below the way");
}

/// A session of two stays with jumps in both and a way between them.
fn two_stays() -> Harness<'static, FlightState> {
    let at = SAMPLE_START;
    let place = |seconds: i64, number: &str| Event {
        at: at + seconds,
        kind: Kind::Place,
        data: Data { place: Some(number.to_string()), ..Data::default() },
    };
    let jump = |seconds: i64| Event { at: at + seconds, kind: Kind::Jump, data: Data::default() };
    let events = vec![place(100, "1"), jump(150), jump(180), place(300, "0"), place(400, "2"), jump(450)];
    of_sessions(vec![Session { start: at, end: at + 1800, account: String::new(), events }])
}

fn entry_times(harness: &mut Harness<'static, FlightState>, lens: Lens) -> Vec<(bool, String)> {
    harness.state_mut().set_lens(lens);
    let view = harness.state().view.clone().expect("loaded");
    let filtered = harness.state_mut().filtered(&view, SAMPLE_START, Lang::De).expect("worked out");
    filtered
        .entries
        .iter()
        .map(|entry| match entry {
            Entry::Leg { text, .. } => (true, text.clone()),
            Entry::Line { time, .. } => (false, time.clone()),
        })
        .collect()
}

#[test]
fn the_newest_stands_on_top_in_every_view_and_the_export_keeps_the_time_order() {
    let mut harness = two_stays();
    let times = |seconds: &[i64]| -> Vec<String> { seconds.iter().map(|s| clock(SAMPLE_START + s)).collect() };
    // All: the way and the second stay come before the first stay, and inside the first stay the later jump first.
    let all = entry_times(&mut harness, Lens::All);
    let lines: Vec<String> = all.iter().filter(|(leg, _)| !leg).map(|(_, time)| time.clone()).collect();
    assert_eq!(lines, times(&[450, 180, 150]), "the lines stand newest first: {all:?}");
    let legs: Vec<usize> = all.iter().enumerate().filter(|(_, (leg, _))| *leg).map(|(i, _)| i).collect();
    assert_eq!(legs.len(), 3, "{all:?}");
    assert!(!all[legs[2] + 1].0 && !all[legs[2] + 2].0, "the two jumps stand under the oldest leg: {all:?}");
    // Contracts and danger keep the order too (here nothing of them: no line, the stays only where something was).
    // The travels: the stays, newest first, and no line.
    let travel = entry_times(&mut harness, Lens::Travel);
    assert!(travel.iter().all(|(leg, _)| *leg), "no line under the travels: {travel:?}");
    assert_eq!(travel.len(), 2, "{travel:?}");
    // The export stays forward (in the view "All": the travels show the stays only).
    harness.state_mut().set_lens(Lens::All);
    let view = harness.state().view.clone().expect("loaded");
    let filtered = harness.state_mut().filtered(&view, SAMPLE_START, Lang::De).expect("worked out");
    let starts: Vec<i64> = filtered.sections.iter().map(|section| section.from).collect();
    assert!(starts.windows(2).all(|pair| pair[0] <= pair[1]), "the export runs forward: {starts:?}");
    assert_eq!(starts.len(), 3);
}

#[test]
fn the_view_travels_shows_the_stays_and_no_line_keeps_the_head_and_is_kept() {
    let (root, paths, mut harness) = loaded("stationen", 1100.0);
    assert!(labels(&harness, "Quantensprung nach") > 0, "the other views show the jump");
    let heads_of_all = heads(&harness);
    assert!(heads_of_all > 0);
    assert!(
        harness.query_by_role_and_label(Role::Tab, "Nur Stationen").is_none(),
        "no view of its own for the places any more"
    );
    click_tab(&mut harness, "s_flb_l_reisen");
    assert_eq!(heads(&harness), heads_of_all, "the head of a session (places, jumps, ship) stays");
    assert!(labels(&harness, "Nyx Levski · ") > 0, "the stay stands");
    assert_eq!(labels(&harness, " → "), 0, "no way between the places");
    assert_eq!(labels(&harness, "Quantensprung nach"), 0, "no line under a place");
    assert_eq!(labels(&harness, "Auftrag angenommen"), 0);
    // The technical switch adds no line to this view.
    harness.state_mut().set_technical(true);
    harness.run_steps(3);
    assert_eq!(labels(&harness, "Quantensprung nach"), 0);
    assert_eq!(labels(&harness, "Shard"), 0);
    assert_eq!(paths.setting(SETTING_VIEW).as_deref(), Some("reisen"));
    assert_eq!(FlightState::of(&paths).lens, Lens::Travel, "a new page reads it");
    // Someone who kept the view "stationen" of the version before lands on the travels.
    paths.set_setting(SETTING_VIEW, Value::str("stationen"));
    assert_eq!(FlightState::of(&paths).lens, Lens::Travel, "the old name opens the travels");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_travels_view_has_only_legs_of_the_stays() {
    let mut harness = two_stays();
    let places = entry_times(&mut harness, Lens::Travel);
    assert!(places.iter().all(|(leg, _)| *leg), "no line: {places:?}");
    assert_eq!(places.len(), 2, "the two stays, not the way: {places:?}");
    assert!(places.iter().all(|(_, text)| !text.contains(" → ")), "{places:?}");
}

#[test]
fn the_search_keeps_the_sessions_and_lines_that_hold_the_word() {
    let (root, _, mut harness) = loaded("suche", 1100.0);
    harness.state_mut().search = "retake".to_string();
    harness.run_steps(3);
    assert_eq!(heads(&harness), 1, "only the session with the contract");
    assert!(labels(&harness, "Auftrag angenommen: Retake the Outpost") > 0);
    assert_eq!(labels(&harness, "Quantensprung nach"), 0, "the search finds only what holds the word");
    harness.state_mut().search = "levski".to_string();
    harness.run_steps(3);
    assert!(labels(&harness, "Quantensprung nach") > 0, "a leg that holds the word keeps its lines");
    harness.state_mut().search = "gibt es nicht".to_string();
    harness.run_steps(3);
    assert!(harness.query_by_label(&t("s_flb_kein_treffer")).is_some());
    assert_eq!(heads(&harness), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn many_sessions_stand_in_pages() {
    let sessions: Vec<Session> = (0..45)
        .map(|n| {
            let start = SAMPLE_START + n * 86_400;
            Session {
                start,
                end: start + 600,
                account: String::new(),
                events: vec![Event { at: start, kind: Kind::Start, data: Data::default() }],
            }
        })
        .collect();
    let mut harness = of_sessions(sessions);
    assert_eq!(heads(&harness), SESSIONS_AT_ONCE);
    let more = tf("s_flb_z_mehr", &[("n", Arg::from(SESSIONS_AT_ONCE as i64))]);
    harness.get_by_role_and_label(Role::Button, &more).click();
    harness.run_steps(3);
    assert_eq!(heads(&harness), 2 * SESSIONS_AT_ONCE);
    // The button now stands below the window of the test: it names the rest, the next page is turned by hand.
    let rest = tf("s_flb_z_mehr", &[("n", Arg::from(5_i64))]);
    assert!(harness.query_by_role_and_label(Role::Button, &rest).is_some(), "the button names the five left");
    harness.state_mut().showing += SESSIONS_AT_ONCE;
    harness.run_steps(3);
    assert_eq!(heads(&harness), 45);
    assert_eq!(labels(&harness, "ältere Sitzungen zeigen"), 0, "no button when all stand");
}

#[test]
fn only_destroyed_by_shows_the_deaths_with_a_killer_and_a_player_is_a_link_to_the_handle_search() {
    use versekit_core::telemetry_book::{self, causes::Killer};
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let (root, paths) = world("verursacher");
    fill(&paths, &root);
    let death = |at: i64, ship: Option<&str>, killer: Option<Killer>| telemetry_book::Death {
        at,
        ship: ship.map(str::to_string),
        health: None,
        shields: None,
        cause: ship.map(|_| "combat".to_string()),
        killer,
        checked: true,
        session: 0,
    };
    let book = telemetry_book::Book {
        deaths: vec![
            death(1_790_000_000, None, None),
            death(1_790_000_100, Some("AEGS_Gladius"), Some(Killer::Npc("vanduul".into()))),
            death(1_790_000_200, Some("AEGS_Gladius"), Some(Killer::Player("Moon_Raider-7".into()))),
        ],
        ..telemetry_book::Book::default()
    };
    assert!(telemetry_book::save(&paths, &book));
    let mut harness = harness(FlightState::of(&paths), 1100.0);
    harness.state_mut().wait();
    harness.run_steps(3);
    let switch = t("tb_v_nur");
    assert!(!harness.state().only_destroyed, "off from the start");
    assert!(labels(&harness, &t("tb_u_zu_fuss")) > 0, "a death on foot stands while the switch is off");
    let vanduul = tf("tb_v_npc", &[("0", Arg::from(t("tb_v_g_vanduul")))]);
    assert!(harness.query_by_role_and_label(Role::Link, "Moon_Raider-7").is_some(), "the player is a link");
    assert!(harness.query_by_role_and_label(Role::Link, &vanduul).is_none(), "a group of the game is no link");
    // The switch: only the deaths with a killer, kept in the settings.
    harness.get_by_role_and_label(Role::CheckBox, &switch).click();
    harness.run_steps(3);
    assert!(harness.state().only_destroyed);
    assert_eq!(labels(&harness, &t("tb_u_zu_fuss")), 0, "the death without a killer is hidden");
    assert!(labels(&harness, &vanduul) > 0, "the group stays");
    assert!(paths.setting_bool(SETTING_ONLY_DESTROYED, false), "in the settings");
    assert!(FlightState::of(&paths).only_destroyed, "a new page reads it");
    // The link: the handle goes to the window, once.
    harness.get_by_role_and_label(Role::Link, "Moon_Raider-7").click();
    harness.run_steps(2);
    assert_eq!(harness.state_mut().take_handle_jump().as_deref(), Some("Moon_Raider-7"));
    assert_eq!(harness.state_mut().take_handle_jump(), None);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_shard_stands_in_no_line_and_covered_in_the_hover_of_streamer_mode() {
    let (root, _, mut harness) = loaded("shard", 1100.0);
    harness.state_mut().technical = true;
    harness.run_steps(3);
    assert!(labels(&harness, "Shard gewechselt") > 0, "the line says only that it changed");
    for part in ["12881860", "pub_euw1b", "35.241", "64388", "5629"] {
        assert_eq!(labels(&harness, part), 0, "{part} is on no line");
    }
    // The hover shows the shard; streamer mode covers its number.
    let view = harness.state().view.clone().expect("loaded");
    let session = &view.book.sessions[1];
    let row = view.book.rows(session).into_iter().find(|r| r.topic() == Topic::Shard).expect("a shard row");
    let (_, plain) = row_text(&view.book, &row, Lang::De);
    assert!(plain.contains("12881860"), "{plain}");
    versekit_core::streamer::set_thread_active(Some(true));
    let (_, covered) = row_text(&view.book, &row, Lang::De);
    versekit_core::streamer::set_thread_active(None);
    assert!(!covered.contains("12881860"), "{covered}");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_empty_folder_says_so_and_the_sample_page_reads_nothing() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let (root, paths) = world("leer");
    let mut harness = harness(FlightState::of(&paths), 1100.0);
    harness.state_mut().wait();
    harness.run_steps(3);
    assert!(harness.query_by_label_contains("Noch keine Sitzung").is_some());
    assert!(harness.query_by_label("Exportieren").is_none(), "no export without a session");
    assert!(harness.query_by_role(Role::Tab).is_none(), "no views without a session");
    let sample = harness_for_sample();
    assert!(sample.state().is_sample());
    assert!(sample.query_all_by_label_contains("Quantensprung nach").count() > 0, "made-up lines");
    let _ = std::fs::remove_dir_all(root);
}

fn harness_for_sample() -> Harness<'static, FlightState> {
    set_thread_language(Choice::De);
    harness(FlightState::sample(), 1100.0)
}

#[test]
fn the_export_has_the_legs_copies_saves_and_keeps_out_what_is_not_the_whitelist() {
    let (root, _, mut harness) = loaded("export", 1100.0);
    for name in ["In die Zwischenablage kopieren", "Als Text speichern", "Als JSON speichern"] {
        assert!(harness.query_by_role_and_label(Role::Button, name).is_some(), "{name}");
    }
    harness.get_by_role_and_label(Role::Button, "In die Zwischenablage kopieren").click();
    harness.run_steps(2);
    assert_eq!(harness.state().said, ["In die Zwischenablage kopiert."]);
    // A save: the dialog answers with a file.
    let text_file = root.join("flug.txt");
    let json_file = root.join("flug.json");
    for (file, format) in [(&text_file, Format::Text), (&json_file, Format::Json)] {
        harness.state_mut().said.clear();
        harness.state_mut().dialog =
            Some((file_dialog::Pending::answered(Some(file.to_string_lossy().into_owned())), format));
        harness.run_steps(2);
        let said = harness.state().said.first().cloned().expect("a notice");
        assert!(said.starts_with("Gespeichert: flug."), "{said}");
    }
    let text = std::fs::read_to_string(&text_file).unwrap();
    let json = std::fs::read_to_string(&json_file).unwrap();
    assert!(text.contains("Quantensprung nach") && text.contains("Retake the Outpost"), "{text}");
    // The same order as the page: the leg at Levski, below it its events.
    let lines: Vec<&str> = text.lines().collect();
    let stay = lines
        .iter()
        .position(|l| !l.starts_with(' ') && l.contains("  Nyx Levski"))
        .unwrap_or_else(|| panic!("the leg: {text}"));
    assert!(lines[stay + 1].starts_with("    ") && lines[stay + 1].contains("Ziel gewählt"), "{text}");
    assert!(json.contains("\"legs\"") && json.contains("\"type\": \"stay\""), "{json}");
    assert!(json.contains("\"type\": \"jump\"") && json.contains("\"title\": \"Retake the Outpost\""), "{json}");
    for secret in ["12881860", "pub_euw1b", "35.241", "64388", "5629", "Xharig"] {
        assert!(!text.contains(secret) && !json.contains(secret), "{secret} in the export");
    }
    // A cancelled dialog writes nothing and says nothing.
    let never = root.join("nie.txt");
    harness.state_mut().said.clear();
    harness.state_mut().dialog = Some((file_dialog::Pending::answered(None), Format::Text));
    harness.run_steps(2);
    assert!(!never.exists());
    assert!(harness.state().said.is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_views_the_switch_the_search_and_the_heads_have_a_name() {
    let (root, _, harness) = loaded("namen", 1100.0);
    for key in ["s_flb_l_alles", "s_flb_l_reisen", "s_flb_l_auftraege", "s_flb_l_gefahr"] {
        assert!(harness.query_by_role_and_label(Role::Tab, &t(key)).is_some(), "tab {key}");
    }
    assert!(harness.query_by_role_and_label(Role::CheckBox, &t("s_flb_technik")).is_some());
    assert!(harness.query_by_role(Role::TextInput).is_some(), "the search field");
    assert_eq!(heads(&harness), 2, "each head is a button with what happened in its name");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_page_fits_at_every_width_in_both_languages() {
    // The layout check of all pages (`tests/layout_guard.rs`) does the same; this one runs in the full run only.
    if crate::skip_unless_full_run() {
        return;
    }
    for language in [Choice::De, Choice::En] {
        for width in crate::test_pick(&[380.0, 520.0, 700.0, 900.0, 1300.0]) {
            set_thread_language(language);
            theme::set_thread_current("krt");
            let (root, paths) = world("breite");
            fill(&paths, &root);
            let mut state = FlightState::of(&paths);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let scheme = theme::current();
            let mut overflow = 0.0_f32;
            state.start(&ctx, 0.0);
            state.wait();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 2400.0))),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    show(ui, scheme, &mut state);
                    overflow = overflow.max(ui.min_rect().width() - ui.max_rect().width());
                });
                output.textures_delta.clear();
            }
            assert!(overflow <= 0.5, "{language:?} at {width}: {overflow}");
            let _ = std::fs::remove_dir_all(root);
        }
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn a_long_session_draws_only_the_lines_in_view() {
    let at = SAMPLE_START;
    // Two places by turns: every change is a leg of its own.
    let events = (0..4000)
        .map(|n| Event {
            at: at + n,
            kind: Kind::Place,
            data: Data { place: Some((1 + n % 2).to_string()), ..Data::default() },
        })
        .collect();
    let harness = of_sessions(vec![Session { start: at, end: at + 4000, account: String::new(), events }]);
    let drawn = harness.query_all_by_label_contains(&t("s_uv_ort_unbekannt")).count();
    assert!(drawn > 0 && drawn < 200, "{drawn} legs drawn of 4000");
}

/// The game is closed: the last session still lies in the `Game.log`, the one before it in `logbackups`.
#[test]
fn the_last_session_of_the_game_log_shows_although_the_game_is_closed() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let (root, paths) = world("letzte");
    let game = root.join("LIVE");
    let backups = game.join("logbackups");
    std::fs::create_dir_all(&backups).unwrap();
    std::fs::write(backups.join("Game Build(1) 01 Oct 26 (10 00 00).log"), session_log(1, "123")).unwrap();
    std::fs::write(game.join("Game.log"), session_log(2, "123")).unwrap();
    let mut harness = harness(FlightState::of(&paths), 1100.0);
    harness.state_mut().wait();
    let view = harness.state().view.clone().expect("loaded");
    assert_eq!(view.briefs.len(), 2, "the backup and the running log");
    // The next start moves the log into the backups: it is no second session.
    std::fs::rename(game.join("Game.log"), backups.join("Game Build(1) 02 Oct 26 (10 00 00).log")).unwrap();
    std::fs::write(game.join("Game.log"), "").unwrap();
    harness.state_mut().started = None;
    harness.state_mut().start(&egui::Context::default(), 0.0);
    harness.state_mut().wait();
    assert_eq!(harness.state().view.clone().expect("loaded").briefs.len(), 2, "no double");
    let _ = std::fs::remove_dir_all(root);
}

/// After a new format every log is read anew: the page shows the saved sessions at once and says that it reads.
#[test]
fn the_saved_sessions_show_at_once_while_the_logs_are_read() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let (root, paths) = world("erstmal");
    fill(&paths, &root);
    let game = root.join("LIVE");
    std::fs::write(game.join("Game.log"), session_log(3, "123")).unwrap();
    let reading = t("s_sa_laeuft");
    let mut harness = {
        // Held here, the save of the reading waits: the page stands between the saved sessions and the new ones.
        let _held = versekit_core::jsonio::lock_saves();
        let mut harness = harness(FlightState::of(&paths), 1100.0);
        let shown = crate::wait_for(|| {
            harness.run_steps(1);
            harness.state().view.is_some()
        });
        assert!(shown, "the saved sessions show before the logs are read");
        harness.run_steps(2);
        assert_eq!(harness.state().view.clone().expect("saved").briefs.len(), 2);
        assert!(harness.state().running(), "the reading waits for the save");
        assert!(harness.query_all_by_label_contains(&reading).count() > 0, "the page says that it reads");
        harness
    };
    harness.state_mut().wait();
    harness.run_steps(3);
    assert_eq!(harness.state().view.clone().expect("loaded").briefs.len(), 3, "and then the session of the log");
    assert_eq!(harness.query_all_by_label_contains(&reading).count(), 0, "nothing to say when it is done");
    let _ = std::fs::remove_dir_all(root);
}

// ---------------------------------------------------------------------------
// The finishing touches: long lines wrap, the words, the own jumps
// ---------------------------------------------------------------------------

const LONG_CONTRACT: &str =
    "Retake the Outpost and hold it against every wave of the attackers until the relief arrives at last";
const LONG_PLACE: &str = "Observation Platform on the far side of the moon with a name nobody can say in one breath";

/// What the frame drew as text: each line with the number of its rows and whether the galley had to shorten it.
fn drawn_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, usize, bool)> {
    fn collect(shape: &egui::epaint::Shape, into: &mut Vec<(String, usize, bool)>) {
        match shape {
            egui::epaint::Shape::Text(text) => {
                into.push((text.galley.text().to_string(), text.galley.rows.len(), text.galley.elided));
            }
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
    out
}

/// The page on files with a long contract and a long place name, drawn at `width` in the view `lens`.
fn draw_long(width: f32, language: Choice, tag: &str, lens: Lens) -> (Vec<(String, usize, bool)>, f32) {
    set_thread_language(language);
    theme::set_thread_current("krt");
    let (root, paths) = world(tag);
    fill(&paths, &root);
    location::remember(&paths, &vec![("123".to_string(), LONG_PLACE.to_string())]);
    let contract = vec![
        ("name".to_string(), Value::str(LONG_CONTRACT)),
        ("wann".to_string(), Value::str("2026-10-02T10:20:00")),
        ("bis".to_string(), Value::str("2026-10-02T10:30:00")),
        ("zustand".to_string(), Value::str(mission_log::COMPLETED)),
        ("bauplaene".to_string(), Value::Array(vec![Value::str(LONG_CONTRACT)])),
    ];
    mission_log::save(&paths, &[contract]);
    let mut state = FlightState::of(&paths);
    state.lens = lens;
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let scheme = theme::current();
    state.start(&ctx, 0.0);
    state.wait();
    let mut overflow = 0.0_f32;
    let mut texts = Vec::new();
    for _ in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 2400.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            show(ui, scheme, &mut state);
            overflow = overflow.max(ui.min_rect().width() - ui.max_rect().width());
        });
        texts = drawn_texts(&output.shapes);
        output.textures_delta.clear();
    }
    let _ = std::fs::remove_dir_all(root);
    (texts, overflow)
}

#[test]
fn long_lines_wrap_and_nothing_is_cut_at_any_width_in_both_languages() {
    for language in [Choice::De, Choice::En] {
        for width in [380.0, 520.0, 900.0] {
            let (texts, overflow) = draw_long(width, language, "lang", Lens::All);
            assert!(overflow <= 0.5, "{language:?} at {width}: {overflow}");
            let cut: Vec<&str> =
                texts.iter().filter(|(_, _, elided)| *elided).map(|(text, ..)| text.as_str()).collect();
            assert!(cut.is_empty(), "{language:?} at {width}: shortened {cut:?}");
            // The long lines are there whole.
            for part in [LONG_CONTRACT, LONG_PLACE] {
                assert!(texts.iter().any(|(text, ..)| text.contains(part)), "{language:?} at {width}: {part}");
            }
        }
        // At the narrow width the long contract needs more than one row.
        let (texts, _) = draw_long(380.0, language, "lang-schmal", Lens::All);
        let rows = texts.iter().find(|(text, ..)| text.contains(LONG_CONTRACT)).map(|(_, rows, _)| *rows);
        assert!(rows.is_some_and(|rows| rows > 1), "{language:?}: {rows:?}");
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_legs_of_the_travels_wrap_and_nothing_is_cut_at_any_width_in_both_languages() {
    for language in [Choice::De, Choice::En] {
        for width in [360.0, 380.0, 520.0, 900.0] {
            let (texts, overflow) = draw_long(width, language, "reisen-breit", Lens::Travel);
            assert!(overflow <= 0.5, "{language:?} at {width}: {overflow}");
            let cut: Vec<&str> =
                texts.iter().filter(|(_, _, elided)| *elided).map(|(text, ..)| text.as_str()).collect();
            assert!(cut.is_empty(), "{language:?} at {width}: shortened {cut:?}");
            assert!(
                texts.iter().any(|(text, ..)| text.contains(LONG_PLACE)),
                "{language:?} at {width}: the place whole"
            );
            assert!(
                !texts.iter().any(|(text, ..)| text.contains(LONG_CONTRACT)),
                "{language:?} at {width}: no contract line under travel"
            );
        }
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_rows_of_a_session_are_as_tall_as_their_text() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let line =
        |text: &str| Entry::Line { time: "10:00:00".into(), icon: "map-pin", text: text.into(), tip: text.into() };
    let mut heights = (0.0, 0.0, 0.0);
    ctx.run_ui(egui::RawInput::default(), |ui| {
        heights = (
            entry_height(ui, &line("kurz"), 300.0, 60.0),
            entry_height(ui, &line(LONG_CONTRACT), 300.0, 60.0),
            entry_height(ui, &line(LONG_CONTRACT), 1500.0, 60.0),
        );
    })
    .textures_delta
    .clear();
    assert!(heights.1 > heights.0 * 1.8, "the long line takes several rows: {heights:?}");
    assert!((heights.2 - heights.0).abs() < 0.5, "wide enough, it is one row: {heights:?}");
}

#[test]
fn the_hover_of_a_line_holds_the_whole_sentence() {
    let (root, _, harness) = loaded("hover", 1100.0);
    let view = harness.state().view.clone().expect("loaded");
    let session = &view.book.sessions[1];
    let rows = view.book.rows(session);
    let contracts: Vec<_> = rows.iter().filter(|row| row.topic() == Topic::Contract).collect();
    assert!(!contracts.is_empty());
    for row in contracts {
        let (text, tip) = row_text(&view.book, row, Lang::De);
        assert_eq!(text, tip, "the hover shows what the line says");
    }
    let _ = std::fs::remove_dir_all(root);
}

/// A death is a death: no word of a guess, in the head, the line or the export.
#[test]
fn the_words_say_what_they_count_and_a_death_is_no_guess() {
    for (lang, one, many, line) in [(Lang::De, "1 Tod", "3 Tode", "Tod"), (Lang::En, "1 death", "3 deaths", "Death")] {
        let said = |key: &str| language::t_in(lang, key);
        assert_eq!(said("s_flb_z_tod_eins"), one);
        assert_eq!(language::tf_in(lang, "s_flb_z_tod", &[("n", Arg::from(3_i64))]), many);
        assert_eq!(said("s_flb_e_tod"), line);
        for key in ["s_flb_z_tod_eins", "s_flb_z_tod", "s_flb_e_tod"] {
            let text = said(key).to_lowercase();
            assert!(!text.contains("vermut") && !text.contains("presum"), "{key}: {text}");
        }
    }
}

/// A foreign ship arriving is no jump of the player, in the head and in the lines.
#[test]
fn the_jumps_of_a_session_are_the_own_ones_only() {
    set_thread_language(Choice::De);
    theme::set_thread_current("krt");
    let (root, paths) = world("fremd");
    let logs = root.join("logs");
    std::fs::create_dir_all(&logs).unwrap();
    let foreign = "<2026-10-01T10:20:00.000Z> <Quantum Drive Arrived - Arrived at Final Destination> a | AEGS_Gladius_555555[900009]|b\n";
    let quit = "<2026-10-01T10:40:00.000Z> <SystemQuit>";
    let text = session_log(1, "123").replace(quit, &format!("{foreign}{quit}"));
    assert!(text.contains("AEGS_Gladius"), "the foreign arrival is in the log");
    let file = logs.join("Game-1.log");
    std::fs::write(&file, text).unwrap();
    let source = LogSource::new(&paths, LogSource::sources_of(&paths));
    assert_eq!(flugbuch::catch_up(&source, &[file.to_str().unwrap().to_string()]), 1);
    let mut harness = harness(FlightState::of(&paths), 1100.0);
    harness.state_mut().wait();
    harness.run_steps(3);
    let view = harness.state().view.clone().expect("loaded");
    assert_eq!(view.briefs[0].summary.jumps, 1, "the own jump only");
    assert!(labels(&harness, "1 eigener Sprung") >= 2, "the head and the leg say that it is the own one");
    let session = &view.book.sessions[0];
    let jump_rows = view.book.rows(session).iter().filter(|row| row.topic() == Topic::Jump).count();
    assert_eq!(jump_rows, 1, "one line of a jump");
    let _ = std::fs::remove_dir_all(root);
}

/// A view that is empty or turned (its bottom above its top, as while the list is out of sight) gives an empty
/// range: the start never lies after the end, so the slice of the entries cannot fail.
#[test]
fn a_turned_view_of_the_list_shows_no_entry_and_does_not_fail() {
    let tops: Vec<f32> = (0..=40).map(|i| i as f32 * 20.0).collect();
    assert_eq!(super::visible_range(&tops, 40, 100.0, 200.0), (5, 11), "the entries in view and one beyond");
    let (first, last) = super::visible_range(&tops, 40, 580.0, 520.0);
    assert!(first <= last, "turned view: {first}..{last}");
    assert_eq!(first, last, "a turned view shows nothing");
    let (first, last) = super::visible_range(&tops, 40, 5_000.0, 6_000.0);
    assert!(first <= last && last <= 40, "below the list: {first}..{last}");
    assert_eq!(super::visible_range(&tops[..3], 40, 0.0, 100.0), (0, 2), "fewer tops than entries");
}

/// Five unknown places in a row, a way, one unknown place alone: the five are one line with the times of the first
/// and of the last, the single one stays as it was, and every line under them is still there in its order.
fn unknown_in_a_row() -> Harness<'static, FlightState> {
    let at = SAMPLE_START;
    let place = |seconds: i64, number: &str| Event {
        at: at + seconds,
        kind: Kind::Place,
        data: Data { place: Some(number.to_string()), ..Data::default() },
    };
    let jump = |seconds: i64| Event { at: at + seconds, kind: Kind::Jump, data: Data::default() };
    let events = vec![
        place(100, "11"),
        jump(110),
        place(200, "12"),
        place(300, "13"),
        jump(310),
        place(400, "14"),
        place(500, "15"),
        place(600, "0"),
        place(700, "16"),
        jump(710),
    ];
    of_sessions(vec![Session { start: at, end: at + 1800, account: String::new(), events }])
}

#[test]
fn unknown_places_in_a_row_are_one_line_and_no_line_under_them_is_lost() {
    for lang in [Lang::De, Lang::En] {
        let mut harness = unknown_in_a_row();
        let view = harness.state().view.clone().expect("loaded");
        let legs = view.book.legs(view.session(SAMPLE_START).expect("session"));
        let unknown =
            legs.iter().filter(|leg| matches!(&leg.stretch, Stretch::Stay { at, .. } if at.name.is_none())).count();
        let rows: usize = legs.iter().map(|leg| leg.rows.len()).sum();
        assert_eq!((unknown, rows), (6, 3), "the made-up session: {legs:?}");
        for lens in [Lens::All, Lens::Travel] {
            harness.state_mut().set_lens(lens);
            let filtered = harness.state_mut().filtered(&view, SAMPLE_START, lang).expect("worked out");
            let heads: Vec<&str> = filtered
                .entries
                .iter()
                .filter_map(|entry| match entry {
                    Entry::Leg { text, .. } => Some(text.as_str()),
                    Entry::Line { .. } => None,
                })
                .collect();
            let first = short_clock(SAMPLE_START + 100);
            let last = short_clock(SAMPLE_START + 600);
            let (word, between) = if lang == Lang::De { ("Unbekannter Ort", "bis") } else { ("Unknown place", "to") };
            let points = if lang == Lang::De { "Punkte" } else { "points" };
            let merged = format!("{word} · {first} {between} {last} · 5 {points}");
            assert!(heads.contains(&merged.as_str()), "{lens:?} {lang:?}: five in one line: {heads:?}");
            assert_eq!(
                heads.iter().filter(|head| head.starts_with(word) && !head.contains('→')).count(),
                2,
                "{lens:?}: the five and the one after the way: {heads:?}"
            );
            let lines = filtered.entries.iter().filter(|entry| matches!(entry, Entry::Line { .. })).count();
            assert_eq!(lines, if lens == Lens::All { rows } else { 0 }, "{lens:?}: the lines under them are all there");
            let legs_shown = if lens == Lens::All { 7 } else { 6 };
            assert_eq!(filtered.sections.len(), legs_shown, "{lens:?}: the export keeps every leg");
        }
        // The lines stand newest first under the one line: jump 310, then jump 110.
        harness.state_mut().set_lens(Lens::All);
        let filtered = harness.state_mut().filtered(&view, SAMPLE_START, lang).expect("worked out");
        let times: Vec<String> = filtered
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Line { time, .. } => Some(time.clone()),
                Entry::Leg { .. } => None,
            })
            .collect();
        let expect: Vec<String> = [710, 310, 110].iter().map(|s| clock(SAMPLE_START + s)).collect();
        assert_eq!(times, expect, "the order of the lines");
    }
}
