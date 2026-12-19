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

//! The sections are drawn without a window, on made-up values.

use egui::{Rect, vec2};
use versekit_core::language::{Choice, set_thread_language};

use super::*;

fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
        match shape {
            egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_string()),
            egui::epaint::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut out));
    out
}

/// Draws `add` a few times in the page frame: its texts and how far it sticks out.
fn draw(width: f32, mut add: impl FnMut(&mut Ui, &Scheme)) -> (Vec<String>, f32) {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let scheme = versekit_core::theme::current();
    let (mut shown, mut over) = (Vec::new(), 0.0);
    for _ in 0..3 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 4000.0))),
                ..Default::default()
            },
            |ui| {
                let page = crate::layout::page(ui, scheme, "book-test", |ui| add(ui, scheme));
                over = page.overflow;
            },
        );
        output.textures_delta.clear();
        shown = texts(&output.shapes);
    }
    (shown, over)
}

/// The sample ledger: the bookings are those of the sample page of the finances.
fn ledger() -> Ledger {
    let data = crate::finance_page::Data::sample();
    data.ledger
}

fn label(entry: &Entry) -> String {
    format!("booking {}", entry.amount)
}

#[test]
fn the_sample_changes_find_the_bookings_of_the_log_and_the_unexplained_one_says_so() {
    let ledger = ledger();
    assert!(ledger.shows());
    let explained = ledger.reasons.iter().filter(|r| r.is_some()).count();
    let open = ledger.reasons.len() - explained;
    assert!(explained >= 5, "{:?}", ledger.reasons);
    assert_eq!(open, 1, "only the last change has no booking: {:?}", ledger.reasons);
}

/// A claim takes money without a line in the log: the change close to a ship brought out says that ship, as a guess.
#[test]
fn a_change_without_a_booking_close_to_a_ship_brought_out_says_that_ship_as_a_guess() {
    set_thread_language(Choice::De);
    let mut book = Book::default();
    let at = 1_800_000_000;
    book.changes = vec![
        versekit_core::telemetry_book::Change { at, from: 500_000, to: 409_340, session: 0, gap: false },
        versekit_core::telemetry_book::Change { at: at + 7200, from: 409_340, to: 400_000, session: 0, gap: false },
    ];
    let found = [Spawn { at: at + 8, class: Some("RSI_Perseus".into()) }, Spawn { at: at + 7190, class: None }];
    let ledger = Ledger::new(book, Vec::new()).with_spawns(&found, &|class| format!("name of {class}"));
    assert_eq!(ledger.open(at + 7300), vec![at, at + 7200]);
    let named = || tf("tb_g_schiff_vermutlich", &[("0", Arg::from("name of RSI_Perseus".to_string()))]);
    assert_eq!(probable_text(&ledger, 0), Some(named()));
    assert!(named().starts_with("Wahrscheinlich") && named().contains("name of RSI_Perseus"), "a guess, with the ship");
    assert_eq!(probable_text(&ledger, 1), Some(t("tb_g_schiff_vermutlich_ohne_name")), "no class in the log");
    // Without a ship brought out the change keeps the word that the log has no reason.
    assert_eq!(probable_text(&Ledger::new(ledger.book.clone(), Vec::new()), 0), None);
    set_thread_language(Choice::En);
    assert!(probable_text(&ledger, 0).is_some_and(|text| text.starts_with("Probably") && text.contains("RSI_Perseus")));
    set_thread_language(Choice::Auto);
}

#[test]
fn the_ledger_section_draws_the_figures_the_tables_and_the_reasons_in_both_languages_and_widths() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        for width in [360.0, 900.0] {
            let ledger = ledger();
            let mut shown_count = PAGE;
            let (shown, over) = draw(width, |ui, scheme| {
                ledger_section(ui, scheme, &ledger, everything(), &mut shown_count, &label);
            });
            assert_eq!(over, 0.0, "{width}");
            for key in [
                "tb_f_titel",
                "tb_f_stand",
                "tb_f_ergebnis",
                "tb_f_stunde",
                "tb_f_sitzungen",
                "tb_f_verlauf",
                "tb_g_unbekannt",
            ] {
                assert!(shown.iter().any(|s| s.contains(&t(key))), "{width} {key}: {shown:?}");
            }
        }
    }
}

/// One session of the game whose balance is read only after its start: the tab "Sitzung", the table of the sessions
/// and the profit per hour of the account history say the same start and the same time in the game.
#[test]
fn the_tab_the_table_and_the_account_history_begin_a_session_at_the_start_of_the_log_with_the_same_play_time() {
    use versekit_core::finance::{Ask, Period};
    use versekit_core::telemetry_book::{Change, Session};
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let start = 1_800_000_000;
    let (late, end, now) = (start + 1800, start + 7000, start + 7200);
    let book = Book {
        sessions: vec![Session {
            start: late,
            end,
            balance_start: Some(1_000_000),
            balance_end: Some(1_142_000),
            active: vec![(late, end)],
        }],
        changes: vec![
            Change { at: start + 2000, from: 1_000_000, to: 1_100_000, session: late, gap: false },
            Change { at: start + 4000, from: 1_100_000, to: 1_142_000, session: late, gap: false },
        ],
        ..Book::default()
    };
    let spans = vec![(start - 90_000, start - 80_000), (start, end)];
    let starts: Vec<i64> = spans.iter().map(|(from, _)| *from).collect();
    let ledger = Ledger::new(book, Vec::new()).with_log(starts.clone(), spans.clone());
    // The tab: the window of the newest session and its time in the game.
    let ask = Ask { period: Period::Session, now, sessions: &starts, custom: None };
    let (window, _, _) = versekit_core::finance::windows(&ask, &|_| 0).expect("a session");
    let tab = (window.from, versekit_core::finance::play_seconds(&spans, window));
    assert_eq!(tab, (start, 7000));
    // The table: the same start and time in the game.
    let newest = ledger.sessions().into_iter().next().expect("a session");
    assert_eq!((newest.start, newest.profit.active), tab);
    assert_eq!(newest.late(), Some(late), "the balance was read later and says so");
    // The account history: the profit per hour counts the same time, and the page says all three in words.
    assert_eq!(ledger.play(window), tab.1);
    let (shown, over) = draw(900.0, |ui, scheme| {
        let mut count = PAGE;
        ledger_section(ui, scheme, &ledger, window, &mut count, &label);
    });
    assert_eq!(over, 0.0);
    let play = playtime::as_text(tab.1);
    let lang = language::current();
    let row = format!("{}\n{}: {}", moment(lang, start), t("tb_k_spielzeit"), play);
    assert!(shown.iter().any(|s| s.starts_with(&row)), "{row:?} in {shown:?}");
    let hint = tf("tb_k_ab_gelesen", &[("0", Arg::from(clock(late)))]);
    assert!(shown.iter().any(|s| s.contains(&hint)), "{hint:?} in {shown:?}");
    let per_hour = tf("tb_f_stunde_h", &[("0", Arg::from(play.clone()))]);
    assert!(shown.iter().any(|s| s.contains(&per_hour)), "{per_hour:?} in {shown:?}");
    set_thread_language(Choice::Auto);
}

#[test]
fn without_a_book_the_ledger_section_draws_nothing() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let empty = Ledger::default();
    assert!(!empty.shows());
    let mut shown_count = PAGE;
    let (shown, _) =
        draw(600.0, |ui, scheme| ledger_section(ui, scheme, &empty, everything(), &mut shown_count, &label));
    assert!(!shown.iter().any(|s| s.contains(&t("tb_f_titel"))), "{shown:?}");
    let book = Book::default();
    let (shown, _) = draw(600.0, |ui, scheme| {
        flight_section(ui, scheme, &book, &|c| c.to_string(), &mut false, None);
    });
    assert!(shown.is_empty(), "{shown:?}");
}

/// In a period the sums of a ship say that they count everything, and only the deaths of the period stand.
#[test]
fn a_period_marks_the_sums_of_a_ship_and_leaves_out_the_deaths_outside_it() {
    let book = versekit_core::telemetry_book::sample::book(1_800_000_000);
    let long_ago = versekit_core::finance::Window { from: 0, to: 1 };
    let shown = |window| {
        draw(900.0, |ui, scheme| {
            flight_section(ui, scheme, &book, &|c| c.to_string(), &mut false, window);
        })
        .0
    };
    let (all, period) = (shown(None), shown(Some(long_ago)));
    let word = t("s_zr_nur_gesamt");
    assert!(!all.iter().any(|s| s.contains(&word)), "{all:?}");
    assert!(period.iter().any(|s| s.contains(&word)), "{period:?}");
    assert!(period.contains(&t("s_zr_nichts")) && !all.contains(&t("s_zr_nichts")), "{period:?}");
}

#[test]
fn the_changes_of_the_period_are_only_those_inside_the_window() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let ledger = ledger();
    let first = ledger.book.changes[0].at;
    let window = Window { from: first, to: first + 1 };
    let mut shown_count = PAGE;
    let (shown, _) = draw(900.0, |ui, scheme| ledger_section(ui, scheme, &ledger, window, &mut shown_count, &label));
    let lines = shown.iter().filter(|s| s.starts_with("booking ")).count();
    assert_eq!(lines, 1, "{shown:?}");
}

#[test]
fn the_flight_section_lists_ships_and_deaths_with_their_causes_in_both_languages_and_widths() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        for width in [360.0, 900.0] {
            let book = versekit_core::telemetry_book::sample::book(1_800_000_000);
            let (shown, over) = draw(width, |ui, scheme| {
                flight_section(ui, scheme, &book, &|c| format!("name of {c}"), &mut false, None);
            });
            assert_eq!(over, 0.0, "{width}");
            for text in [
                t("tb_b_titel"),
                t("tb_b_tode"),
                t("tb_k_flugzeit"),
                "name of MISC_Prospector".to_string(),
                t("tb_u_collision"),
                t("tb_u_zu_fuss"),
                tf("tb_v_durch", &[("0", Arg::from(tf("tb_v_npc", &[("0", Arg::from(t("tb_v_g_ninetails")))])))]),
            ] {
                assert!(shown.iter().any(|s| s.contains(&text)), "{width} {text}: {shown:?}");
            }
        }
    }
}

#[test]
fn a_destroyed_ship_names_who_destroyed_it_and_nobody_stays_as_before() {
    let _language = crate::language_lock();
    let death = |killer: Option<Killer>| Death {
        at: 1,
        ship: Some("ANVL_Lightning_F8C".into()),
        health: None,
        shields: None,
        cause: Some("combat".into()),
        killer,
        checked: true,
        session: 0,
    };
    let name_of = |class: &str| format!("name of {class}");
    for (language, start) in [(Choice::De, "zerst"), (Choice::En, "destroyed")] {
        set_thread_language(language);
        let by = |name: &str| tf("tb_v_durch", &[("0", Arg::from(name.to_string()))]);
        assert!(by("x").starts_with(start), "{}", by("x"));
        let said = |killer: Option<Killer>| killer_text(&death(killer), &name_of);
        assert_eq!(said(Some(Killer::Player("Moon_Raider-7".into()))), Some(by("Moon_Raider-7")));
        let vanduul = tf("tb_v_npc", &[("0", Arg::from(t("tb_v_g_vanduul")))]);
        assert!(vanduul.contains(&t("tb_v_g_vanduul")) && vanduul.ends_with("(NPC)"), "{vanduul}");
        assert_eq!(said(Some(Killer::Npc("vanduul".into()))), Some(by(&vanduul)));
        assert_eq!(said(Some(Killer::Ship("AEGS_Tiburon".into()))), Some(by("name of AEGS_Tiburon")));
        assert_eq!(
            said(Some(Killer::Npc("a_group_of_a_later_version".into()))),
            None,
            "a group without a name is left out"
        );
        assert_eq!(said(None), None);
        // The first cell: ship and moment, below them who; a player as a link of the sentence, anyone else as
        // text, without one ship and moment as before. The cause stays.
        let lang = language::current();
        let head = format!("name of ANVL_Lightning_F8C\n{}", moment(lang, 1));
        let (text, link) = death_cell(lang, &death(Some(Killer::Player("Moon_Raider-7".into()))), &name_of);
        let link = link.expect("a player is a link");
        assert_eq!((text, link.name.as_str(), link.text()), (head.clone(), "Moon_Raider-7", by("Moon_Raider-7")));
        assert_eq!(link.tip, t("tb_v_suche_tip"));
        let (text, link) = death_cell(lang, &death(Some(Killer::Npc("vanduul".into()))), &name_of);
        assert_eq!((text, link), (format!("{head}\n{}", by(&vanduul)), None), "a group of the game is no link");
        assert_eq!(death_cell(lang, &death(None), &name_of), (head, None));
        assert_eq!(cause_text(&death(None)), t("tb_u_combat"));
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn a_long_unknown_cause_word_does_not_push_the_deaths_out_of_a_narrow_page() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let mut book = versekit_core::telemetry_book::sample::book(1_800_000_000);
    book.deaths[0].cause = Some("averyveryverylongunknownwordofthelogthatnobodyknows".to_string());
    let (shown, over) = draw(360.0, |ui, scheme| {
        flight_section(ui, scheme, &book, &|c| c.to_string(), &mut false, None);
    });
    assert_eq!(over, 0.0, "{shown:?}");
}

#[test]
fn a_long_handle_and_a_group_wrap_in_the_deaths_of_a_narrow_page_in_both_languages() {
    let _language = crate::language_lock();
    for language in [Choice::De, Choice::En] {
        set_thread_language(language);
        let mut book = versekit_core::telemetry_book::sample::book(1_800_000_000);
        let mut by_player = book.deaths[0].clone();
        by_player.killer = Some(Killer::Player("A_Very_Long_Handle_Without_Spaces_30".into()));
        book.deaths.push(by_player);
        for only in [false, true] {
            let mut only_destroyed = only;
            let (shown, over) = draw(360.0, |ui, scheme| {
                flight_section(ui, scheme, &book, &|c| c.to_string(), &mut only_destroyed, None);
            });
            assert_eq!(over, 0.0, "{language:?} only {only}: {shown:?}");
            assert!(
                shown.iter().any(|s| s.contains("A_Very_Long_Handle_Without_Spaces_30")),
                "{language:?}: {shown:?}"
            );
            assert_eq!(shown.iter().any(|s| s.contains(&t("tb_u_zu_fuss"))), !only, "{language:?} only {only}");
        }
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn the_cause_is_the_word_of_the_log_known_words_in_the_language_of_the_player() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    let death = |ship: Option<&str>, cause: Option<&str>, checked: bool| Death {
        at: 1,
        ship: ship.map(str::to_string),
        health: None,
        shields: None,
        cause: cause.map(str::to_string),
        killer: None,
        checked,
        session: 0,
    };
    assert_eq!(cause_text(&death(Some("A_B"), Some("collision"), true)), t("tb_u_collision"));
    assert_eq!(cause_text(&death(Some("A_B"), Some("combat"), true)), t("tb_u_combat"));
    assert_eq!(cause_text(&death(Some("A_B"), Some("blasted"), true)), "blasted", "an unknown word stands as read");
    assert_eq!(cause_text(&death(None, None, true)), t("tb_u_zu_fuss"));
    assert_eq!(cause_text(&death(Some("A_B"), None, true)), t("tb_u_unbekannt"));
    assert_eq!(cause_text(&death(Some("A_B"), None, false)), t("tb_u_offen"));
}

/// The health of the ship of a death: in per cent, unknown where the game sent none, a dash on foot.
#[test]
fn the_health_of_a_death_is_unknown_where_the_game_sent_none() {
    let death = |ship: Option<&str>, health: Option<f64>| Death {
        at: 1,
        ship: ship.map(str::to_string),
        health,
        shields: None,
        cause: None,
        killer: None,
        checked: true,
        session: 0,
    };
    assert_eq!(death_health(Lang::De, &death(Some("A_B"), Some(0.12))), "12 %");
    assert_eq!(death_health(Lang::De, &death(Some("A_B"), Some(0.0))), "0 %", "a health of 0 the game sent");
    assert_eq!(death_health(Lang::De, &death(Some("A_B"), None)), "unbekannt");
    assert_eq!(death_health(Lang::En, &death(Some("A_B"), None)), "unknown");
    assert_eq!(death_health(Lang::De, &death(None, None)), NONE, "on foot");
}
