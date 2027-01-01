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

//! The section "KRT website" without a window, against a made-up website in memory: connect with a pasted token, see
//! both hangars, disconnect; what a locked program and the preview show, in both languages.

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use versekit_core::basetool::connection::system_clock;
use versekit_core::basetool::secrets::MemorySecrets;
use versekit_core::kartell::client::Client;
use versekit_core::kartell::compare::Group;
use versekit_core::kartell::double::{Double, Fault, OTHER_TOKEN, TOKEN};
use versekit_core::kartell::hub::{Hub, Setup};
use versekit_core::kartell::session::Session;
use versekit_core::kartell::site::{Access, Site};
use versekit_core::language::{Arg, Choice, set_thread_language, t, tf};
use versekit_core::paths::{Host, Paths};
use versekit_core::pypath::Flavor;
use versekit_core::theme;
use versekit_ui::kartell_page::{KartellState, show_page};

fn harness(state: KartellState, width: f32) -> Harness<'static, KartellState> {
    Harness::builder()
        .with_size(vec2(width, 1600.0))
        .with_context_setup(versekit_ui::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(|ui, state: &mut KartellState| show_page(ui, theme::current(), state), state)
}

fn wait_for_text(harness: &mut Harness<'_, KartellState>, text: &str) {
    let start = Instant::now();
    loop {
        harness.step();
        if harness.query_by_label_contains(text).is_some() {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "{text:?} never showed");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn hub(double: &Double, dir: &versekit_core::testdir::Dir, access: Access) -> Hub {
    let folder = dir.path().to_string_lossy().into_owned();
    let host = Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &folder)], &folder);
    let client = Client::new(Arc::new(double.clone()), access.site(), "5.0.0");
    let session = Session::new(client, Arc::new(MemorySecrets::default()));
    Hub::start(Setup { session, paths: Arc::new(Paths::new(host)), access, clock: system_clock() })
}

/// Pastes `token` into its field and presses the button.
fn connect(harness: &mut Harness<'_, KartellState>, token: &str) {
    wait_for_text(harness, &t("s_kw_schritt_1"));
    let field = t("s_kw_token");
    harness.get_by_label(&field).focus();
    harness.step();
    harness.get_by_label(&field).type_text(token);
    harness.run_steps(2);
    harness.get_by_label(&t("s_kw_verbinden")).click();
    harness.step();
}

#[test]
fn a_member_connects_with_a_token_sees_both_hangars_and_disconnects() {
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        theme::set_thread_current("krt");
        let dir = versekit_core::testdir::Dir::new("kartell-seite");
        let double = Double::new(Site::Test).with_type("30", "Gladius", "Aegis Dynamics", "");
        double.put("30", "PLEDGE", 2, &[], false, false);
        let hub = hub(&double, &dir, Access::Open(Site::Test));
        let mut harness = harness(KartellState::with_hub(hub.clone()), 1280.0);
        wait_for_text(&mut harness, &t("s_kw_nicht_verbunden"));
        assert!(double.requests().is_empty(), "off from the start: nothing is asked before a click");
        assert!(
            harness
                .query_by_label_contains(&tf("s_kw_testsystem", &[("seite", Arg::from(Site::Test.host()))]))
                .is_some()
        );
        harness.get_by_label(&t("s_kw_verbinden")).click();
        harness.run_steps(3);
        assert!(double.requests().is_empty(), "an empty field connects nothing");
        connect(&mut harness, OTHER_TOKEN);
        wait_for_text(&mut harness, &t("s_kw_f_token"));
        // The field still has what was typed; the rest is pasted anew after emptying it.
        harness.state_mut().clear_token();
        connect(&mut harness, TOKEN);
        wait_for_text(&mut harness, &tf("s_kw_verbunden", &[("name", Arg::from("MusterPilot"))]));
        // The number in the title is the one the comparison counts.
        wait_for_text(&mut harness, &t("s_kw_g_her"));
        let counted = hub.view().comparison.unwrap().counted(Group::ToOwn);
        assert_eq!(counted.ships, 2);
        assert!(harness.query_by_label(&format!("{} ({})", t("s_kw_g_her"), counted.ships)).is_some());
        assert!(harness.query_by_label("Gladius").is_some());
        harness.get_by_label(&t("s_btv_trennen")).click();
        wait_for_text(&mut harness, &t("s_kw_getrennt"));
        assert!(harness.query_by_label_contains(TOKEN).is_none(), "the token does not come back");
        assert!(harness.query_by_value(TOKEN).is_none());
    }
}

/// A token that is worth nothing any more asks for a new one, with the field for it; a disconnection the website did
/// not confirm says what is left to do there.
#[test]
fn a_replaced_token_asks_for_a_new_one_and_an_unconfirmed_disconnection_says_so() {
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        theme::set_thread_current("krt");
        let dir = versekit_core::testdir::Dir::new("kartell-neuer-token");
        let double = Double::new(Site::Test).with_type("30", "Gladius", "Aegis Dynamics", "");
        let hub = hub(&double, &dir, Access::Open(Site::Test));
        let mut harness = harness(KartellState::with_hub(hub.clone()), 1280.0);
        connect(&mut harness, TOKEN);
        wait_idle(&mut harness, &hub, &t("s_kw_neu_lesen"));
        double.fault("/me", Fault::Answer(401, serde_json::Value::Null, None));
        harness.get_by_label(&t("s_kw_neu_lesen")).click();
        wait_idle(&mut harness, &hub, &t("s_kw_f_401"));
        double.set_token(OTHER_TOKEN);
        harness.get_by_label(&t("s_kw_neu_lesen")).click();
        wait_idle(&mut harness, &hub, &t("s_kw_f_neu"));
        assert!(harness.query_by_label(&t("s_kw_token")).is_some(), "the new token can be pasted at once");
        connect(&mut harness, OTHER_TOKEN);
        wait_idle(&mut harness, &hub, &t("s_kw_neu_lesen"));
        double.fault("/auth/revoke", Fault::Unsent);
        harness.get_by_label(&t("s_btv_trennen")).click();
        wait_for_text(&mut harness, &t("s_kw_getrennt_hier"));
    }
}

/// The own hangar in the folder of the program.
fn own_hangar(dir: &versekit_core::testdir::Dir, ships: &str) -> String {
    let folder = dir.path().to_string_lossy().into_owned();
    let host = Host::new(Flavor::native(), &[(versekit_core::envvars::ENV_HOME, &folder)], &folder);
    let file = Paths::new(host).app_file(versekit_core::hangar::FILE);
    std::fs::create_dir_all(std::path::Path::new(&file).parent().unwrap()).unwrap();
    std::fs::write(&file, format!(r#"{{"format": 2, "schiffe": [{ships}]}}"#)).unwrap();
    file
}

/// Waits until the text shows and nothing runs any more, so that the buttons can be clicked.
fn wait_idle(harness: &mut Harness<'_, KartellState>, hub: &Hub, text: &str) {
    wait_for_text(harness, text);
    let start = Instant::now();
    while hub.view().work.is_some() {
        assert!(start.elapsed() < Duration::from_secs(30), "still at work");
        std::thread::sleep(Duration::from_millis(10));
    }
    harness.run_steps(3);
}

/// Clicks the button `label` and waits for the comparison read after the click, then for `text`. For a click after
/// which `text` shows already: the worker may not have begun, so that nothing seems to run.
fn click_and_read(harness: &mut Harness<'_, KartellState>, hub: &Hub, label: &str, text: &str) {
    let before = hub.view().comparison.expect("a comparison before the click");
    harness.get_by_label(label).click();
    let start = Instant::now();
    loop {
        harness.step();
        if hub.view().comparison.is_some_and(|now| !Arc::ptr_eq(&now, &before)) {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "no new comparison");
        std::thread::sleep(Duration::from_millis(10));
    }
    wait_idle(harness, hub, text);
}

/// From the preview over leaving a ship out and starting the sync to a question that is answered by a click.
#[test]
fn a_member_starts_the_sync_leaves_a_ship_out_and_answers_a_question() {
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        theme::set_thread_current("krt");
        let dir = versekit_core::testdir::Dir::new("kartell-abgleich");
        let double = Double::new(Site::Test).with_type("30", "Gladius", "Aegis Dynamics", "").with_type(
            "41",
            "Prospector",
            "MISC",
            "",
        );
        let double = double.with_type("17", "300i", "Origin Jumpworks", "");
        let gladius = r#"{"name": "Gladius", "hersteller": "Aegis Dynamics", "herkunft": "pledge"}"#;
        let prospector = r#"{"name": "Prospector", "hersteller": "MISC", "herkunft": "ingame"}"#;
        own_hangar(&dir, &format!("{gladius}, {prospector}"));
        let hub = hub(&double, &dir, Access::Open(Site::Test));
        let mut harness = harness(KartellState::with_hub(hub.clone()), 1280.0);
        connect(&mut harness, TOKEN);
        wait_idle(&mut harness, &hub, &t("s_kw_g_hin"));
        assert!(double.entries().is_empty(), "the preview changes nothing");
        // The second row is the Prospector: the rows stand by name.
        harness.get_all_by_label(&t("s_kw_auslassen")).last().unwrap().click();
        wait_idle(&mut harness, &hub, &t("s_kw_g_aus"));
        // Changed since the preview: the start changes nothing and says why.
        let i300 = r#"{"name": "300i", "hersteller": "Origin Jumpworks", "herkunft": "pledge"}"#;
        own_hangar(&dir, &format!("{gladius}, {prospector}, {i300}"));
        harness.get_by_label(&t("s_kw_start")).click();
        wait_idle(&mut harness, &hub, &t("s_kw_vergleich_neu"));
        assert!(double.entries().is_empty(), "the member saw another preview");
        own_hangar(&dir, &format!("{gladius}, {prospector}"));
        click_and_read(&mut harness, &hub, &t("s_kw_neu_lesen"), &t("s_kw_start"));
        harness.get_by_label(&t("s_kw_start")).click();
        wait_for_text(&mut harness, &t("s_kw_abgleich_h"));
        wait_idle(&mut harness, &hub, &t("s_kw_jetzt"));
        let there: Vec<String> = double.entries().into_iter().map(|e| e.ship_type).collect();
        assert_eq!(there, ["30"], "the ship left out stays here");
        own_hangar(&dir, prospector);
        harness.get_by_label(&t("s_kw_jetzt")).click();
        wait_idle(&mut harness, &hub, &t("s_kw_g_frage"));
        assert_eq!(double.entries().len(), 1, "a question removes nothing");
        harness.get_by_label(&t("s_kw_weg_web")).click();
        let start = Instant::now();
        while !double.entries().is_empty() {
            harness.step();
            assert!(start.elapsed() < Duration::from_secs(30), "the answer never arrived");
            std::thread::sleep(Duration::from_millis(10));
        }

        // "Remove all" acts on both sides: it names the ships of each and asks once more.
        wait_idle(&mut harness, &hub, &t("s_kw_jetzt"));
        own_hangar(&dir, &format!("{gladius}, {prospector}, {i300}"));
        harness.get_by_label(&t("s_kw_jetzt")).click();
        let start = Instant::now();
        while double.entries().len() != 2 {
            harness.step();
            assert!(start.elapsed() < Duration::from_secs(30), "the ships never arrived");
            std::thread::sleep(Duration::from_millis(10));
        }
        wait_idle(&mut harness, &hub, &t("s_kw_jetzt"));
        let file = own_hangar(&dir, &format!("{prospector}, {i300}"));
        double.drop_type("17");
        click_and_read(&mut harness, &hub, &t("s_kw_jetzt"), &t("s_kw_alle_weg"));
        let read = || std::fs::read_to_string(&file).unwrap();
        let before = (read(), double.entries());
        let (here, there) = hub.view().comparison.unwrap().removals();
        assert_eq!((here, there), (1, 1));
        let count = |n: u32| Arg::from(i64::from(n));
        let asks = tf("s_kw_alle_frage", &[("hier", count(here)), ("dort", count(there))]);
        for answer in ["s_kw_viele_nein", "s_kw_viele_ja"] {
            harness.get_by_label(&t("s_kw_alle_weg")).click();
            wait_idle(&mut harness, &hub, &asks);
            assert!(harness.query_by_label(&t("s_kw_alle_belegung")).is_some());
            assert_eq!((read(), double.entries()), before, "one click removes nothing");
            harness.get_by_label(&t(answer)).click();
            harness.run_steps(3);
            assert!(harness.query_by_label(&asks).is_none());
        }
        let start = Instant::now();
        while !double.entries().is_empty() || read().contains("300i") {
            harness.step();
            assert!(start.elapsed() < Duration::from_secs(30), "the answers never arrived");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn a_locked_program_says_why_and_has_no_button_to_connect() {
    set_thread_language(Choice::De);
    for (access, text) in [(Access::LockedCopy, "s_kw_gesperrt_kopie"), (Access::LockedReal, "s_kw_gesperrt_echt")] {
        let dir = versekit_core::testdir::Dir::new("kartell-gesperrt");
        let double = Double::new(access.site());
        let mut harness = harness(KartellState::with_hub(hub(&double, &dir, access)), 1280.0);
        wait_for_text(&mut harness, &t(text));
        assert!(harness.query_by_label(&t("s_kw_verbinden")).is_none());
        assert!(double.requests().is_empty());
    }
}

/// The preview shows every list, and a click says that nothing happens.
#[test]
fn the_preview_shows_every_list_and_answers_a_click() {
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        for width in [480.0, 900.0, 1900.0] {
            let mut harness = harness(KartellState::sample(), width);
            harness.step();
            for key in ["s_kw_beispiel", "s_kw_g_her", "s_kw_g_hin", "s_kw_g_gleich", "s_kw_g_bleibt", "s_kw_g_offen"] {
                assert!(harness.query_by_label_contains(&t(key)).is_some(), "{key} at {width}");
            }
            harness.get_by_label(&t("s_kw_neu_lesen")).click();
            wait_for_text(&mut harness, &t("s_kw_beispiel_klick"));
        }
    }
}
