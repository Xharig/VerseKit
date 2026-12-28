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

//! The page "Routen" against the stand-in of the Basetool: drawn frame by frame, clicked where its words stand.

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Pos2, Rect, vec2};
use versekit_core::basetool::exchange_double::ExchangeDouble;
use versekit_core::basetool::scopes;
use versekit_core::basetool::trade_double::{SHARE_CODE, TradeDouble};
use versekit_core::basetool::trade_routes::model::{Position, RouteJob};
use versekit_core::language::{Choice, set_thread_language};

use super::*;
use crate::basetool_page::Wire;
use crate::routes_page::RoutesState;

/// The stand-in with these rights, its search done at the first look, and a sync over it.
pub(crate) fn over_double(name: &str, rights: &[&str]) -> (Arc<ExchangeDouble>, Wire, versekit_core::testdir::Dir) {
    let dir = versekit_core::testdir::Dir::new(&format!("basetool-routen-{name}"));
    let double = Arc::new(ExchangeDouble::new());
    double.set_rights(rights);
    double.trade(|trade| {
        *trade = TradeDouble::new(trade::now());
        trade.polls = 0;
    });
    let wire = Wire::over_double(&double, &dir.path().to_string_lossy());
    (double, wire, dir)
}

impl BasetoolRoutes {
    /// Whether everything asked for is answered.
    pub(crate) fn answered(&self) -> bool {
        self.job.is_none()
            && self.rights.is_none()
            && !self.desk.busy()
            && !self.desk.search().is_some_and(RouteJob::running)
    }

    pub(crate) fn part_shown(&mut self, tab: usize) {
        self.tab = tab;
        self.look();
    }

    /// A search with a ship of the catalog, started as the button does it.
    pub(crate) fn search_now(&mut self) {
        let ship = self.desk.catalog().expect("catalog").ships[0].bt.clone();
        self.form.add_ship(&ship);
        self.desk.start_search(self.form.wish());
    }

    pub(crate) fn desk_mut(&mut self) -> &mut Desk {
        &mut self.desk
    }
}

struct Bench {
    double: Arc<ExchangeDouble>,
    ctx: egui::Context,
    state: RoutesState,
    texts: Vec<(String, Rect)>,
    _wire: Wire,
    _dir: versekit_core::testdir::Dir,
}

fn bench(name: &str, rights: &[&str]) -> Bench {
    bench_with(name, rights, |wire, state| state.connect(Some(wire.sync.clone())))
}

/// As [`bench`], with a connection to the page of its own kind.
fn bench_with(name: &str, rights: &[&str], connect: impl FnOnce(&Wire, &mut RoutesState)) -> Bench {
    set_thread_language(Choice::De);
    let (double, wire, dir) = over_double(name, rights);
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let mut state = RoutesState::default();
    connect(&wire, &mut state);
    let mut bench = Bench { double, ctx, state, texts: Vec::new(), _wire: wire, _dir: dir };
    bench.settle();
    bench
}

impl Bench {
    fn frame(&mut self, events: Vec<egui::Event>) {
        fn collect(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(text) => {
                    out.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2())))
                }
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
                _ => {}
            }
        }
        let scheme = versekit_core::theme::current();
        let state = &mut self.state;
        // Tall, so that every part of the page is drawn without turning the wheel.
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 6000.0));
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        let mut output = self.ctx.run_ui(input, |ui| {
            crate::layout::page(ui, scheme, "routen-test", |ui| crate::routes_page::show_page(ui, scheme, state));
        });
        output.textures_delta.clear();
        self.texts.clear();
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut self.texts));
    }

    /// Draws until every answer is there.
    fn settle(&mut self) {
        let end = Instant::now() + crate::wait_limit();
        for n in 0.. {
            self.frame(Vec::new());
            if n > 3 && self.state.basetool().answered() {
                break;
            }
            assert!(Instant::now() < end, "answered in time");
            std::thread::sleep(Duration::from_millis(5));
        }
        self.frame(Vec::new());
    }

    fn shows(&self, text: &str) -> bool {
        self.texts.iter().any(|(shown, _)| shown.contains(text))
    }

    /// Clicks the first text that is `text`.
    fn click(&mut self, text: &str) {
        let found = self.texts.iter().find(|(shown, _)| shown == text);
        let pos = found.unwrap_or_else(|| panic!("`{text}` is not drawn: {:?}", self.words())).1.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.settle();
    }

    fn words(&self) -> Vec<&str> {
        self.texts.iter().map(|(text, _)| text.as_str()).collect()
    }

    /// The calculation of the Basetool, with a finished search.
    fn searched(&mut self) {
        self.click(&t("s_hr_u_quelle_basetool"));
        self.state.basetool().search_now();
        self.settle();
    }

    fn starts(&self) -> u32 {
        self.double.trade(|trade| trade.starts)
    }
}

/// Without the right nothing of it is on the page; with it the page starts on the calculation it had before.
#[test]
fn the_choice_is_there_only_with_the_right_and_one_calculation_shows_at_a_time() {
    let _language = crate::language_lock();
    let (own, theirs) = (t("s_hd_lead_rt"), t("s_hr_u_lead"));
    let without = bench("ohne-recht", &["exchange.orgstock.read"]);
    assert!(!without.shows(&t("s_hr_u_quelle_versekit")) && without.shows(&own), "{:?}", without.words());
    assert!(!without.double.seen().iter().any(|line| line.contains("/trade-routes")), "and nothing was asked");

    let mut with = bench("mit-recht", scopes::SCOPES_ROUTES);
    assert!(with.shows(&t("s_hr_u_quelle_versekit")) && with.shows(&own) && !with.shows(&theirs));
    with.click(&t("s_hr_u_quelle_basetool"));
    assert!(with.shows(&theirs) && !with.shows(&own), "{:?}", with.words());
    assert!(!with.shows(&t("s_rt_scu")), "no field of the other calculation");
    with.click(&t("s_hr_u_quelle_versekit"));
    assert!(with.shows(&own) && !with.shows(&theirs));
}

/// Most players have no connection to the Basetool: for them the page is the one from before, to the point. No choice,
/// no hint, no grey button, and nothing is asked.
#[test]
fn without_a_connection_the_page_is_the_one_from_before() {
    let _language = crate::language_lock();
    let before = bench_with("vorher", scopes::SCOPES_ROUTES, |_, _| {});
    let without = bench_with("ohne-verbindung", scopes::SCOPES_ROUTES, |wire, state| {
        wire.sync.disconnect().wait(crate::wait_limit()).expect("disconnected in time");
        assert!(!wire.sync.linked());
        state.connect(Some(wire.sync.clone()));
    });
    assert!(before.shows(&t("s_hd_lead_rt")));
    assert_eq!(before.texts, without.texts, "every text in its place");
    for key in ["s_hr_u_quelle_versekit", "s_hr_u_quelle_basetool", "s_hr_u_lead", "s_btv_routen_gesperrt"] {
        assert!(!without.shows(&t(key)), "{key}");
    }
    let asked = without.double.seen();
    assert!(!asked.iter().any(|line| line.contains("/trade-routes")), "{asked:?}");
    // With a connection the same comparison sees the choice.
    let with = bench("mit-verbindung", scopes::SCOPES_ROUTES);
    assert_ne!(before.texts, with.texts);
}

/// After a start of the program nobody holds a token while no area syncs: the page asks once and the area is there.
/// Switched off, it asks for nothing.
#[test]
fn after_a_start_the_area_shows_without_any_area_that_syncs() {
    let _language = crate::language_lock();
    let mut open = false;
    let b = bench_with("neustart", scopes::SCOPES_ROUTES, |wire, state| {
        open = wire.sync.trade_rights_open() && wire.sync.trade_routes().is_none();
        state.connect(Some(wire.sync.clone()));
    });
    assert!(open, "nothing is known before the page asks");
    assert!(b.shows(&t("s_hr_u_quelle_basetool")), "{:?}", b.words());

    let off = bench_with("neustart-aus", scopes::SCOPES_ROUTES, |wire, state| {
        assert!(wire.sync.set_setting(scopes::SETTING_ROUTES, versekit_core::jsonio::Value::Bool(false)));
        state.connect(Some(wire.sync.clone()));
    });
    assert!(!off.shows(&t("s_hr_u_quelle_basetool")) && off.double.seen().is_empty(), "{:?}", off.double.seen());
}

/// The program ends while a route is being saved: the next start looks into the list and says that it is there. The
/// settings hold no name.
#[test]
fn a_saving_cut_off_by_an_end_of_the_program_is_answered_at_the_next_start() {
    let _language = crate::language_lock();
    let mut b = bench("abgebrochen", scopes::SCOPES_ROUTES);
    b.searched();
    b.state.basetool().desk.look(Part::Saved);
    b.settle();
    b.state.basetool().desk.save(0, "Abendrunde", "");
    b.frame(Vec::new());
    let sync = b._wire.sync.clone();
    let kept = versekit_core::jsonio::dumps(&sync.open_routes().expect("kept before it went out"), None, false);
    assert!(!kept.contains("Abendrunde"), "{kept}");
    b.state = RoutesState::default();
    let end = Instant::now() + crate::wait_limit();
    while b.double.trade(|trade| trade.saved().is_empty()) {
        assert!(Instant::now() < end, "it arrives over there");
        std::thread::sleep(Duration::from_millis(5));
    }
    b.state.connect(Some(sync.clone()));
    b.settle();
    b.click(&t("s_hr_u_quelle_basetool"));
    b.click(&t("s_hr_u_gespeichert"));
    let said = tf("s_hr_u_doch_da", &[("name", Arg::from("Abendrunde"))]);
    assert!(b.shows(&said), "{:?}", b.words());
    assert_eq!(sync.open_routes(), None, "nothing is open any more");
    b.click(&t("s_stest_gesehen"));
    assert!(!b.shows(&said));
    assert_eq!(b.double.trade(|trade| trade.saved().len()), 1);
}

/// A limit of the share codes blocks their button and no search.
#[test]
fn a_limit_of_the_codes_leaves_the_search_alone() {
    let _language = crate::language_lock();
    let mut b = bench("grenze", scopes::SCOPES_ROUTES);
    b.click(&t("s_hr_u_quelle_basetool"));
    b.double.fail("/trade-routes/jobs/open-shared", 429, "RATE_LIMITED", Some(600), 1);
    let codes = |b: &Bench| b.double.seen().iter().filter(|line| line.contains("open-shared")).count();
    for _ in 0..2 {
        b.click(&t("s_hr_u_gespeichert"));
        b.state.basetool().code = SHARE_CODE.into();
        b.settle();
        b.click(&t("s_hr_u_oeffnen"));
    }
    assert_eq!(codes(&b), 1, "the second click waits");
    assert_eq!(b.state.basetool().code, SHARE_CODE, "and the code stays in its field");
    b.click(&t("s_hr_u_suchen"));
    let ship = b.state.basetool().desk.catalog().expect("catalog").ships[0].bt.clone();
    b.state.basetool().form.add_ship(&ship);
    b.settle();
    b.click(&t("s_hr_u_suche_starten"));
    assert_eq!(b.starts(), 1);
}

/// A mark VerseKit does not know is shown as one, and no button changes the marks.
#[test]
fn an_unknown_mark_is_shown_and_left_alone() {
    let _language = crate::language_lock();
    let mut b = bench("marke", scopes::SCOPES_ROUTES);
    b.searched();
    b.click(&t("s_hr_u_fliegen"));
    let flight = b.state.basetool().desk.flight().and_then(|(f, _)| f.cloned()).expect("flight");
    let stop = &flight.route.stops[0];
    let sold_out = tf("s_hr_u_ausverkauft", &[("ware", Arg::from(stop.trades[0].commodity.name.as_str()))]);
    assert!(b.shows(&sold_out) && !b.shows(&t("s_hr_u_marken_fremd")), "{:?}", b.words());
    let mark = format!(
        "{{\"terminalBt\": \"{}\", \"commodityBt\": \"{}\", \"side\": \"BARTER\", \"remainingScu\": 0}}",
        stop.terminal.bt, stop.trades[0].commodity.bt
    );
    let mark = versekit_core::jsonio::loads(&mark).expect("JSON");
    b.double.trade(|trade| trade.mark_elsewhere(mark));
    b.click(&t("s_hr_u_neu_laden"));
    assert!(b.shows(&t("s_hr_u_marken_fremd")) && b.shows(&t("s_hr_u_marke_unbekannt")), "{:?}", b.words());
    assert!(!b.shows(&sold_out) && !b.shows(&t("s_hr_u_marke_weg")));
}

/// What the Basetool leaves out is called unknown on the page, never 0.
#[test]
fn a_missing_figure_is_no_nought() {
    let _language = crate::language_lock();
    let mut b = bench("luecken", scopes::SCOPES_ROUTES);
    b.searched();
    let mut job = RouteJob::clone(b.state.basetool().desk.search().expect("job"));
    let mut result = job.result.take().expect("result");
    result.routes.truncate(1);
    let route = &mut result.routes[0];
    (route.profit, route.capital) = (None, None);
    let stop = &mut route.stops[0];
    (stop.loading, stop.overhead, stop.surcharge) = (None, Some(0), None);
    stop.trades.truncate(1);
    let trade = &mut stop.trades[0];
    (trade.side, trade.scu, trade.price) = (Side::Unknown, None, None);
    let route = route.clone();
    let scheme = versekit_core::theme::current();
    let mut texts = Vec::new();
    let mut output = b.ctx.run_ui(egui::RawInput::default(), |ui| {
        results::head(ui, scheme, &route, true);
        results::stop(ui, scheme, 0, &route.stops[0]);
    });
    output.textures_delta.clear();
    for clipped in &output.shapes {
        if let egui::Shape::Text(text) = &clipped.shape {
            texts.push(text.galley.text().to_string());
        }
    }
    let unknown = t("s_hr_unbekannt");
    // Side and quantity stand alone; the sums have their caption, the price and the two times stand in a line.
    assert_eq!(texts.iter().filter(|text| **text == unknown).count(), 2, "{texts:?}");
    let all = texts.join("\n");
    for key in ["s_hr_u_gewinn", "s_hr_u_einsatz"] {
        assert!(all.contains(&format!("{} {unknown}", t(key))), "{key}: {texts:?}");
    }
    assert!(all.contains(&tf("s_hr_u_je_scu", &[("preis", Arg::from(unknown.as_str()))])), "{texts:?}");
    assert!(all.contains(&format!("{} {unknown}", t("s_hr_u_konvoi"))), "{texts:?}");
    assert!(!all.contains(&t("s_hr_u_aufenthalt")), "a known nought is left out as before: {texts:?}");
    assert!(!all.contains(&money(Some(0))), "{texts:?}");
}

/// Opening, looking at every part and waiting starts no search.
#[test]
fn nothing_is_computed_without_a_click() {
    let _language = crate::language_lock();
    let mut b = bench("kein-zeitgeber", scopes::SCOPES_ROUTES);
    b.click(&t("s_hr_u_quelle_basetool"));
    for tab in ["s_hr_u_gespeichert", "s_hr_u_flug", "s_hr_u_meldungen", "s_hr_u_suchen"] {
        b.click(&t(tab));
    }
    (0..20).for_each(|_| b.frame(Vec::new()));
    assert_eq!(b.starts(), 0);
    // Without a ship the button does nothing, with one it starts exactly one search.
    b.click(&t("s_hr_u_suche_starten"));
    assert_eq!(b.starts(), 0);
    let ship = b.state.basetool().desk.catalog().expect("catalog").ships[0].bt.clone();
    b.state.basetool().form.add_ship(&ship);
    b.settle();
    b.click(&t("s_hr_u_suche_starten"));
    (0..20).for_each(|_| b.frame(Vec::new()));
    assert_eq!(b.starts(), 1);
}

/// The page shows the figures of the Basetool as they came, an estimate as one and what is not known as unknown.
#[test]
fn a_result_is_shown_as_the_basetool_gave_it() {
    let _language = crate::language_lock();
    let mut b = bench("ergebnis", scopes::SCOPES_ROUTES);
    b.searched();
    let job = b.state.basetool().desk.search().expect("job").clone();
    let result = job.result.as_ref().expect("result");
    assert!(result.routes.len() > 1);
    for route in &result.routes {
        assert!(b.shows(&money(route.profit)), "{:?}", b.words());
        assert!(b.shows(&duration_text(&route.duration)));
    }
    let estimated = result.routes.iter().any(|r| r.duration.estimated && r.duration.seconds.is_some());
    let word = t("s_hr_u_etwa").rsplit(' ').next().unwrap_or_default().to_string();
    assert!(estimated && b.shows(&word));
    let trades: Vec<_> = result.routes.iter().flat_map(|r| &r.stops).flat_map(|s| &s.trades).collect();
    assert!(trades.iter().any(|t| t.offered.is_none()), "the stand-in leaves one open");
    let unknown = t("s_hr_unbekannt");
    let stock = [t("s_hr_u_bestand"), t("s_hr_u_bedarf")];
    assert!(stock.iter().any(|word| b.shows(&format!("{word} {unknown}"))), "{:?}", b.words());
    assert!(b.shows(&t("s_hr_u_zu_wenige")), "no mean is no nought");
}

#[test]
fn an_unknown_duration_and_sum_are_called_unknown() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    assert_eq!(duration_text(&super::Duration::default()), "unbekannt");
    assert_eq!(money(None), "unbekannt");
    assert_eq!(money(Some(0)), "0 aUEC");
    assert_eq!(age(None), "unbekannt");
    assert_eq!((typed(" "), typed("1.500"), typed("x"), typed("-5")), (None, Some(1500), Some(-1), Some(-1)));
}

/// The route tool switched off over there: the choice goes, the page is the one from before.
#[test]
fn a_switched_off_tool_leaves_the_page_as_it_was() {
    let _language = crate::language_lock();
    let mut b = bench("aus", scopes::SCOPES_ROUTES);
    b.searched();
    b.double.trade(|trade| trade.on = false);
    b.click(&t("s_hr_u_gespeichert"));
    assert!(!b.shows(&t("s_hr_u_quelle_basetool")) && b.shows(&t("s_hd_lead_rt")), "{:?}", b.words());
}

/// Saving, flying and ending a route with the buttons of the page.
#[test]
fn a_route_is_saved_flown_and_ended_from_the_page() {
    let _language = crate::language_lock();
    let mut b = bench("flug", scopes::SCOPES_ROUTES);
    b.searched();
    b.click(&t("s_hr_u_speichern"));
    let naming = b.state.basetool().naming.as_mut().expect("the dialog");
    assert_eq!(naming.route, Some(0));
    naming.name = "Abendrunde".into();
    let naming = b.state.basetool().naming.take().expect("the dialog");
    named(b.state.basetool(), naming);
    b.settle();
    assert_eq!(b.double.trade(|trade| trade.saved().len()), 1);
    b.click(&t("s_hr_u_gespeichert"));
    assert!(b.shows("Abendrunde"));

    b.click(&t("s_hr_u_suchen"));
    b.click(&t("s_hr_u_fliegen"));
    assert!(b.shows(&t("s_hr_u_verdient")) && b.shows(&t("s_hr_u_abhaken")), "{:?}", b.words());
    let flight = |b: &mut Bench| b.state.basetool().desk.flight().and_then(|(f, _)| f.cloned());
    let started = flight(&mut b).expect("flight");
    b.click(&t("s_hr_u_abhaken"));
    let ticked = flight(&mut b).expect("flight").jobs.iter().filter(|j| j.ticked()).count();
    assert_eq!(ticked, 1);
    for _ in 0..started.last_step() {
        let at_stop = matches!(flight(&mut b).expect("flight").position(), Position::At(_));
        b.click(&t(if at_stop { "s_hr_u_abflug" } else { "s_hr_u_angekommen" }));
    }
    b.click(&t("s_hr_u_beenden"));
    // The question comes first; nothing ends without its yes.
    assert!(flight(&mut b).is_some() && b.shows(&t("s_hr_u_beenden_frage")));
    b.click(&t("s_mlg_bestaetigen"));
    assert!(flight(&mut b).is_none() && b.shows(&t("s_hr_u_kein_flug")), "{:?}", b.words());
}

/// "Reset" empties the form that is shown and leaves the other calculation alone.
#[test]
fn reset_is_about_the_calculation_that_is_shown() {
    let _language = crate::language_lock();
    let mut b = bench("zuruecksetzen", scopes::SCOPES_ROUTES);
    b.searched();
    assert!(b.state.is_narrowed());
    b.state.reset();
    b.settle();
    assert!(!b.state.is_narrowed() && b.state.basetool().active());
    assert!(b.state.basetool().desk.search().is_some(), "the result stays");
    b.click(&t("s_hr_u_quelle_versekit"));
    b.state.reset();
    b.settle();
    assert!(b.shows(&t("s_hr_u_quelle_basetool")), "the connection stays");
}

/// A share code goes out in a body, leaves the field, and stands in no address.
#[test]
fn a_share_code_leaves_the_field_when_it_is_sent() {
    let _language = crate::language_lock();
    let mut b = bench("code", scopes::SCOPES_ROUTES);
    b.click(&t("s_hr_u_quelle_basetool"));
    b.click(&t("s_hr_u_gespeichert"));
    b.state.basetool().code = SHARE_CODE.into();
    b.settle();
    b.click(&t("s_hr_u_oeffnen"));
    assert!(b.state.basetool().code.is_empty() && b.starts() == 1);
    assert!(b.state.basetool().desk.search().is_some(), "{:?}", b.words());
    assert!(!b.double.seen().iter().any(|line| line.contains(SHARE_CODE)));
}
