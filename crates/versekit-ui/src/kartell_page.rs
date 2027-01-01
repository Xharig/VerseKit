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

//! The sub-tab "KRT website" of the tab "Das Kartell" on the page "Connections": the connection with the
//! token the member makes on the website, and both hangars side by side with what the member decides about the sync.
//!
//! ⚠ The token stands hidden in its field until the website took it, then nowhere on the page. The page draws the
//! [`View`] of the [`Hub`], and every number of it comes from the [`Comparison`].

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Align, Layout, Rect, RichText, TextStyle, Ui, UiBuilder, Vec2, pos2, vec2};
use versekit_core::basetool::connection::system_clock;
use versekit_core::basetool::error::ApiError;
use versekit_core::basetool::http::{HttpTransport, Request, Response, Transport};
use versekit_core::kartell::compare::{self, Comparison, Counted, Group, OwnShip, Row, Step, Unmatched};
use versekit_core::kartell::data::{Acquisition, ShipType, WebEntry};
use versekit_core::kartell::hub::{self, Hub, Login, Parted, Removals, Setup, View, Work};
use versekit_core::kartell::plan::Choice;
use versekit_core::kartell::site::{self, Access, Site};
use versekit_core::kartell::{self as kartell, KartellError};
use versekit_core::language::{self, Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::streamer;
use versekit_core::theme::{Color, Scheme};

use crate::joysticks_page::text_width;
use crate::layout::GAP;
use crate::links::{self, Kind};
use crate::widgets::{self, ButtonKind};
use crate::{color, org_connect_page};

/// A transport that never reaches the network: the preview, or a program without one.
struct Offline;

impl Transport for Offline {
    fn send(&self, _request: &Request) -> Result<Response, ApiError> {
        Err(ApiError::network("preview"))
    }
}

/// The widest field for a token.
const TOKEN_WIDTH: f32 = 420.0;

/// What the page keeps between frames.
pub struct KartellState {
    /// `None` in the preview, which draws a made-up view.
    hub: Option<Hub>,
    sample: Option<View>,
    /// The token being pasted.
    typed: String,
    notice: Option<(String, f64)>,
    /// The comparison whose questions are all to be answered with "remove", until the member says yes or no.
    all_away: Option<Arc<Comparison>>,
}

enum Act {
    Connect,
    Cancel,
    /// Opens the website to make a token.
    Website,
    Refresh,
    Disconnect,
    StartSync,
    /// A ship type stays out of the sync, or takes part again.
    LeaveOut(String, bool),
    /// About one ship type, or about all questions.
    Answer(Option<String>, Choice),
    /// "Remove all" was pressed (`true`), or taken back.
    AllAway(bool),
    /// Whether these many removals are meant.
    Confirm(Removals, bool),
}

fn sample_view() -> View {
    let own = |name: &str, maker: &str, acquisition, sent| OwnShip {
        index: 0,
        name: name.into(),
        maker: maker.into(),
        game_class: String::new(),
        count: 1,
        acquisition,
        sent,
    };
    let kind = |id: &str, name: &str, maker: &str| ShipType {
        id: id.into(),
        name: name.into(),
        maker: maker.into(),
        game_class: String::new(),
    };
    let there = |id: &str, count| WebEntry {
        id: id.into(),
        version: 1,
        ship_type: id.into(),
        acquisition: Acquisition::Pledge,
        count,
        names: Vec::new(),
        loaner: false,
    };
    let types = [
        kind("17", "300i", "Origin Jumpworks"),
        kind("20", "Carrack", "Anvil Aerospace"),
        kind("30", "Gladius", "Aegis Dynamics"),
        kind("41", "Prospector", "MISC"),
        kind("52", "Cutlass Black", "Drake Interplanetary"),
    ];
    let ships = [
        own("300i", "Origin Jumpworks", Acquisition::Pledge, true),
        own("Gladius", "Aegis Dynamics", Acquisition::InGame, true),
        own("Cutlass Black", "Drake Interplanetary", Acquisition::Unknown, false),
        own("Railen", "Gatac Manufacture", Acquisition::Pledge, true),
    ];
    let web = [there("17", 1), there("20", 1), there("41", 2)];
    let comparison = compare::compare(&ships, &web, &types, &BTreeMap::new());
    View {
        generation: 1,
        access: Access::Open(Site::Real),
        connected: Some(true),
        login: None,
        work: None,
        error: None,
        parted: None,
        member: "Vega".into(),
        connected_at: Some(1_763_100_000.0),
        read_at: Some(1_763_103_600.0),
        last_sync: None,
        comparison: Some(Arc::new(comparison)),
        approved: false,
        preview_changed: false,
        may_write: true,
        confirm: None,
        uses_file: false,
    }
}

impl KartellState {
    /// The page over `hub`.
    pub fn with_hub(hub: Hub) -> KartellState {
        KartellState { hub: Some(hub), sample: None, typed: String::new(), notice: None, all_away: None }
    }

    /// The preview: a made-up connection, nothing goes out.
    pub fn sample() -> KartellState {
        KartellState { hub: None, sample: Some(sample_view()), typed: String::new(), notice: None, all_away: None }
    }

    /// The connection of this machine. On a data folder fixed from outside the key lies inside it.
    pub fn system(paths: &Paths) -> KartellState {
        use versekit_core::envvars::{ENV_SECRETS, ENV_SECRETS_FILE};
        let mut secret_host = paths.host.clone();
        if let Some(fixed) = paths.given().data {
            secret_host.set_var(ENV_SECRETS, &paths.host.flavor.join(&fixed.folder, "kartell-geheim"));
            secret_host.set_var(ENV_SECRETS_FILE, "1");
        }
        let transport: Arc<dyn Transport> = match HttpTransport::new("", &paths.host) {
            Ok(transport) => Arc::new(transport),
            Err(_) => Arc::new(Offline),
        };
        let setup = Setup {
            session: hub::system_session(paths, &secret_host, transport),
            paths: Arc::new(paths.working_copy()),
            access: site::access(paths),
            clock: system_clock(),
        };
        KartellState::with_hub(Hub::start(setup))
    }

    /// Empties the field for the token.
    pub fn clear_token(&mut self) {
        self.typed.clear();
    }

    fn view(&self) -> View {
        match (&self.hub, &self.sample) {
            (Some(hub), _) => hub.view(),
            (None, Some(view)) => view.clone(),
            (None, None) => sample_view(),
        }
    }
}

/// The text of an error; `login` about a token just pasted.
pub fn error_text(error: KartellError, login: bool) -> String {
    let key = match error.code {
        kartell::E_NETWORK if login => "s_kw_f_netz_anmeldung",
        kartell::E_NETWORK => "s_kw_f_netz",
        kartell::E_FOREIGN => "s_kw_f_fremd",
        kartell::E_FORM => "s_kw_f_form",
        kartell::E_RELOGIN if login => "s_kw_f_token",
        kartell::E_SERVER if error.status == 401 && login => "s_kw_f_token",
        kartell::E_SERVER if error.status == 401 => "s_kw_f_401",
        kartell::E_RELOGIN | kartell::E_GONE => "s_kw_f_neu",
        kartell::E_SCOPE => "s_kw_f_recht",
        kartell::E_MEMBER => "s_kw_f_mitglied",
        kartell::E_BUSY => "s_kw_f_warten",
        kartell::E_REQUEST => "s_kw_f_anfrage",
        kartell::E_STORE => "s_kw_f_speicher",
        kartell::E_FILE => "s_kw_f_datei",
        kartell::E_UNFINISHED => "s_kw_f_unfertig",
        kartell::E_TEST_CHANNEL => "s_kw_f_testkanal",
        kartell::E_LOCKED => "s_kw_gesperrt_kopie",
        kartell::E_SERVER => return tf("s_kw_f_server", &[("status", Arg::from(i64::from(error.status)))]),
        _ => "s_kw_f_antwort",
    };
    t(key)
}

fn small(ui: &mut Ui, text: &str, tone: Color) {
    widgets::reading(ui, RichText::new(text).small().color(color(tone)));
}

fn button<'a>(text: &'a str, kind: ButtonKind, scheme: &'a Scheme) -> widgets::Button<'a> {
    widgets::Button::new(text, kind, scheme)
}

fn when(at: Option<f64>) -> String {
    at.map_or_else(|| t("s_os_nie"), |at| versekit_core::formats::date_time(language::current(), at))
}

/// The page.
pub fn show_page(ui: &mut Ui, scheme: &Scheme, state: &mut KartellState) {
    let ctx = ui.ctx().clone();
    let now = ui.input(|i| i.time);
    let view = state.view();
    if view.connected == Some(true) {
        state.typed.clear();
    }
    // A yes counts for what the member read: other numbers close the box.
    if state.all_away.as_ref().is_some_and(|seen| !view.comparison.as_ref().is_some_and(|c| c.shows_the_same(seen))) {
        state.all_away = None;
    }
    let mut acts = Vec::new();
    small(ui, &t("s_kw_lead"), scheme.sub);
    if state.hub.as_ref().is_some_and(Hub::paused) {
        small(ui, &t("s_kw_f_testkanal"), scheme.yellow);
    }
    ui.add_space(GAP);
    org_connect_page::three_cards(ui, |ui, card| match card {
        0 => connection_card(ui, scheme, state, &view, &mut acts),
        1 => comparison_card(ui, scheme, &view, state.all_away.is_some(), &mut acts),
        _ => privacy_card(ui, scheme),
    });
    for act in acts {
        apply(state, &view, act, now);
    }
    if let Some((text, since)) = state.notice.clone()
        && !widgets::notice(&ctx, scheme, since, "check", &text, None).shown
    {
        state.notice = None;
    }
    if state.hub.as_ref().is_some_and(Hub::working) {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    } else if state.hub.is_some() {
        // The worker reads on its own; the page shows it without a move of the mouse.
        ctx.request_repaint_after(std::time::Duration::from_secs(5));
    }
}

/// The card that says where the key lies.
fn privacy_card(ui: &mut Ui, scheme: &Scheme) {
    widgets::card(ui, scheme, |ui| {
        ui.set_width(ui.available_width());
        widgets::card_title(ui, scheme, &t("s_kw_datenschutz"));
        ui.add_space(4.0);
        small(ui, &t("s_kw_datenschutz_h"), scheme.sub);
    });
}

fn apply(state: &mut KartellState, view: &View, act: Act, now: f64) {
    let Some(hub) = &state.hub else {
        state.notice = Some((t("s_kw_beispiel_klick"), now));
        return;
    };
    match act {
        Act::Connect => hub.connect(&state.typed),
        Act::Cancel => hub.cancel_login(),
        Act::Website => {
            versekit_core::browser::open_in_browser(view.access.site().page());
        }
        Act::Refresh => hub.refresh(),
        Act::Disconnect => hub.disconnect(),
        Act::StartSync => {
            if let Some(seen) = &view.comparison {
                hub.start_sync(seen);
            }
        }
        Act::LeaveOut(ship_type, out) => hub.leave_out(&ship_type, out),
        Act::AllAway(asked) => state.all_away = view.comparison.clone().filter(|_| asked),
        Act::Answer(ship_type, choice) => {
            state.all_away = None;
            if let Some(seen) = &view.comparison {
                hub.answer(seen, ship_type.as_deref(), choice);
            }
        }
        Act::Confirm(seen, yes) => hub.confirm_removals(&seen, yes),
    }
}

fn connection_card(ui: &mut Ui, scheme: &Scheme, state: &mut KartellState, view: &View, acts: &mut Vec<Act>) {
    widgets::card(ui, scheme, |ui| {
        ui.set_width(ui.available_width());
        widgets::card_title(ui, scheme, &t("s_kw_verbindung"));
        ui.add_space(4.0);
        if state.sample.is_some() {
            small(ui, &t("s_kw_beispiel"), scheme.sub);
            ui.add_space(4.0);
        }
        match view.access {
            Access::LockedCopy => return small(ui, &t("s_kw_gesperrt_kopie"), scheme.yellow),
            Access::LockedReal => return small(ui, &t("s_kw_gesperrt_echt"), scheme.yellow),
            Access::Open(Site::Test) => {
                small(ui, &tf("s_kw_testsystem", &[("seite", Arg::from(Site::Test.host()))]), scheme.yellow);
                ui.add_space(4.0);
            }
            Access::Open(Site::Real) => {}
        }
        match (&view.login, view.connected) {
            (Some(Login::Checking), _) => {
                small(ui, &t("s_kw_prueft_token"), scheme.sub);
                ui.add_space(6.0);
                if ui.add(button(&t("s_os_abbrechen"), ButtonKind::Normal, scheme)).clicked() {
                    acts.push(Act::Cancel);
                }
            }
            (_, None) => small(ui, &t("s_kw_prueft"), scheme.sub),
            (login, Some(true)) => {
                if let Some(Login::Failed(error)) = login {
                    small(ui, &error_text(*error, true), scheme.yellow);
                    ui.add_space(4.0);
                }
                connected_box(ui, scheme, view, acts);
            }
            (login, Some(false)) => {
                let failed = match login {
                    Some(Login::Failed(error)) => Some(error_text(*error, true)),
                    _ => view.error.map(|error| error_text(error, false)),
                };
                let (text, tone) = match (failed, view.parted) {
                    (Some(text), _) => (text, scheme.yellow),
                    (None, Some(Parted::Everywhere)) => (t("s_kw_getrennt"), scheme.sub),
                    (None, Some(Parted::HereOnly)) => (t("s_kw_getrennt_hier"), scheme.yellow),
                    (None, None) => (t("s_kw_nicht_verbunden"), scheme.sub),
                };
                small(ui, &text, tone);
                ui.add_space(4.0);
                token_box(ui, scheme, &mut state.typed, acts);
            }
        }
    });
}

/// The steps to a token, the button to the page that makes it and the hidden field for it.
fn token_box(ui: &mut Ui, scheme: &Scheme, typed: &mut String, acts: &mut Vec<Act>) {
    for step in ["s_kw_schritt_1", "s_kw_schritt_2", "s_kw_schritt_3"] {
        small(ui, &t(step), scheme.sub);
    }
    ui.add_space(6.0);
    if ui.add(button(&t("s_kw_seite_oeffnen"), ButtonKind::Normal, scheme).icon("external-link")).clicked() {
        acts.push(Act::Website);
    }
    ui.add_space(6.0);
    let mut entered = false;
    ui.horizontal_wrapped(|row| {
        let hint = t("s_kw_token_feld");
        let field = widgets::text_field(typed, &hint, scheme)
            .password(true)
            .char_limit(512)
            .desired_width(TOKEN_WIDTH.min(row.available_width()));
        let field = row.add(field);
        // The name a screen reader says; egui gives the field only its hint.
        let spoken = t("s_kw_token");
        row.ctx().accesskit_node_builder(field.id, |node| node.set_label(spoken.as_str()));
        entered = field.lost_focus() && row.input(|i| i.key_pressed(egui::Key::Enter));
        if row.add(button(&t("s_kw_einfuegen"), ButtonKind::Normal, scheme).icon("clipboard-paste")).clicked() {
            // The window answers with a paste into the field that has the focus.
            typed.clear();
            field.request_focus();
            row.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
    });
    small(ui, &t("s_kw_token_warnung"), scheme.yellow);
    ui.add_space(6.0);
    let empty = versekit_core::text::py_strip(typed).is_empty();
    let first = t("s_kw_token_erst");
    let label = t("s_kw_verbinden");
    let connect = button(&label, ButtonKind::Strong, scheme).icon("share-2").blocked(empty.then_some(first.as_str()));
    if (ui.add(connect).clicked() || entered) && !empty {
        acts.push(Act::Connect);
    }
}

/// What runs now; the buttons say it as their reason.
fn running(view: &View) -> Option<String> {
    Some(t(match view.work? {
        Work::Reading if view.approved && view.may_write => "s_kw_gleicht_ab",
        Work::Reading => "s_kw_liest",
        Work::Disconnecting => "s_kw_trennt",
    }))
}

fn connected_box(ui: &mut Ui, scheme: &Scheme, view: &View, acts: &mut Vec<Act>) {
    let head = if view.member.is_empty() {
        t("s_kw_verbunden_ohne")
    } else {
        tf("s_kw_verbunden", &[("name", Arg::from(view.member.as_str()))])
    };
    widgets::status_box(ui, scheme, scheme.accent, "circle-check", &head, "");
    ui.add_space(6.0);
    let times = [("s_os_seit", view.connected_at), ("s_kw_gelesen", view.read_at), ("s_kw_abgleich", view.last_sync)];
    org_connect_page::facts(ui, scheme, &times.map(|(name, at)| (t(name), when(at))));
    if view.uses_file {
        small(ui, &t("s_kw_datei"), scheme.yellow);
    }
    let running = running(view);
    if let Some(text) = &running {
        small(ui, text, scheme.sub);
    } else if let Some(error) = view.error {
        small(ui, &error_text(error, false), scheme.yellow);
    }
    ui.add_space(6.0);
    let reason = running.as_deref();
    ui.horizontal_wrapped(|row| {
        let read = t(if view.approved && view.may_write { "s_kw_jetzt" } else { "s_kw_neu_lesen" });
        if row.add(button(&read, ButtonKind::Normal, scheme).icon("rotate-cw").blocked(reason)).clicked() {
            acts.push(Act::Refresh);
        }
        if row.add(button(&t("s_btv_trennen"), ButtonKind::Danger, scheme).blocked(reason)).clicked() {
            acts.push(Act::Disconnect);
        }
    });
}

/// Both hangars side by side.
fn comparison_card(ui: &mut Ui, scheme: &Scheme, view: &View, all_away: bool, acts: &mut Vec<Act>) {
    widgets::card(ui, scheme, |ui| {
        ui.set_width(ui.available_width());
        widgets::card_title(ui, scheme, &t(if view.approved { "s_kw_abgleich_titel" } else { "s_kw_vergleich" }));
        ui.add_space(4.0);
        let Some(comparison) = &view.comparison else {
            let reading = view.connected == Some(true) && view.work == Some(Work::Reading);
            return small(ui, &t(if reading { "s_kw_liest" } else { "s_kw_vergleich_leer" }), scheme.sub);
        };
        small(ui, &t(if view.approved { "s_kw_abgleich_h" } else { "s_kw_vergleich_h" }), scheme.sub);
        ui.add_space(4.0);
        let running = running(view);
        let reason = running.as_deref();
        if !view.may_write {
            small(ui, &t("s_kw_nur_lesen"), scheme.yellow);
        } else if !view.approved {
            if view.preview_changed {
                small(ui, &t("s_kw_vergleich_neu"), scheme.yellow);
                ui.add_space(4.0);
            }
            let start = t("s_kw_start");
            if ui.add(button(&start, ButtonKind::Strong, scheme).icon("arrow-left-right").blocked(reason)).clicked() {
                acts.push(Act::StartSync);
            }
            ui.add_space(4.0);
        }
        if let Some(removals) = &view.confirm {
            confirm_box(ui, scheme, removals, reason, acts);
        }
        if comparison.rows.is_empty() && comparison.unmatched() == Counted::default() {
            return small(ui, &t("s_kw_nichts"), scheme.sub);
        }
        // The lists with one button a row share their columns, so all these buttons stand under each other.
        let with_button: Vec<ShipLine> = [Group::ToOwn, Group::ToWeb, Group::LeftOut]
            .into_iter()
            .flat_map(|group| comparison.listed(group))
            .map(|(row, count)| ship_of(row, count))
            .collect();
        for (group, key, help, open) in [
            (Group::Questions, "s_kw_g_frage", None, true),
            (Group::ToOwn, "s_kw_g_her", None, true),
            (Group::ToWeb, "s_kw_g_hin", None, true),
            (Group::Equal, "s_kw_g_gleich", None, false),
            (Group::Refused, "s_kw_g_abgelehnt", None, true),
            (Group::StaysHere, "s_kw_g_bleibt", Some("s_kw_g_bleibt_h"), false),
            (Group::LeftOut, "s_kw_g_aus", None, true),
        ] {
            let rows = comparison.listed(group);
            section(ui, scheme, key, comparison.counted(group), help, open, |ui| {
                if group == Group::Questions && rows.len() > 1 {
                    if all_away {
                        all_away_box(ui, scheme, comparison, reason, acts);
                    } else {
                        all_questions(ui, scheme, reason, acts);
                    }
                }
                let ships: Vec<ShipLine> = rows.iter().map(|(row, count)| ship_of(row, *count)).collect();
                let columns = match group {
                    Group::ToOwn | Group::ToWeb | Group::LeftOut => {
                        ShipColumns::of(ui, scheme, &with_button, &["s_kw_auslassen", "s_kw_aufnehmen"])
                    }
                    _ => ShipColumns::of(ui, scheme, &ships, &[]),
                };
                for ((row, _), ship) in rows.iter().zip(&ships) {
                    row_line(ui, scheme, row, ship, &columns, reason, acts);
                }
            });
        }
        section(ui, scheme, "s_kw_g_offen", comparison.unmatched(), Some("s_kw_g_offen_h"), true, |ui| {
            unmatched_lines(ui, scheme, comparison)
        });
    });
}

/// A folding list with its number in the title; an empty one is left out.
fn section(
    ui: &mut Ui,
    scheme: &Scheme,
    key: &'static str,
    counted: Counted,
    help: Option<&str>,
    open: bool,
    lines: impl FnOnce(&mut Ui),
) {
    if counted.types == 0 {
        return;
    }
    let title = format!("{} ({})", t(key), counted.ships);
    widgets::collapsing(&title).id_salt(("kartell-vergleich", key)).default_open(open).show(ui, |ui| {
        if let Some(help) = help {
            small(ui, &t(help), scheme.sub);
        }
        lines(ui);
    });
}

/// The many removals the website wants confirmed.
fn confirm_box(ui: &mut Ui, scheme: &Scheme, removals: &Removals, reason: Option<&str>, acts: &mut Vec<Act>) {
    small(ui, &tf("s_kw_viele", &[("zahl", Arg::from(i64::from(removals.ships)))]), scheme.yellow);
    ui.horizontal_wrapped(|line| {
        for (key, kind, yes) in
            [("s_kw_viele_ja", ButtonKind::Danger, true), ("s_kw_viele_nein", ButtonKind::Normal, false)]
        {
            if line.add(button(&t(key), kind, scheme).blocked(reason)).clicked() {
                acts.push(Act::Confirm(removals.clone(), yes));
            }
        }
    });
    ui.add_space(4.0);
}

fn all_questions(ui: &mut Ui, scheme: &Scheme, reason: Option<&str>, acts: &mut Vec<Act>) {
    ui.horizontal_wrapped(|line| {
        if line.add(button(&t("s_kw_alle_behalten"), ButtonKind::Normal, scheme).blocked(reason)).clicked() {
            acts.push(Act::Answer(None, Choice::Keep));
        }
        if line.add(button(&t("s_kw_alle_weg"), ButtonKind::Danger, scheme).blocked(reason)).clicked() {
            acts.push(Act::AllAway(true));
        }
    });
}

/// After "remove all": how many ships go on which side and what goes with them, before anything is answered.
fn all_away_box(ui: &mut Ui, scheme: &Scheme, comparison: &Comparison, reason: Option<&str>, acts: &mut Vec<Act>) {
    let (here, there) = comparison.removals();
    let count = |n: u32| Arg::from(i64::from(n));
    small(ui, &tf("s_kw_alle_frage", &[("hier", count(here)), ("dort", count(there))]), scheme.yellow);
    if here > 0 {
        small(ui, &t("s_kw_alle_belegung"), scheme.yellow);
    }
    ui.horizontal_wrapped(|line| {
        if line.add(button(&t("s_kw_viele_ja"), ButtonKind::Danger, scheme).blocked(reason)).clicked() {
            acts.push(Act::Answer(None, Choice::Follow));
        }
        if line.add(button(&t("s_kw_viele_nein"), ButtonKind::Normal, scheme).blocked(reason)).clicked() {
            acts.push(Act::AllAway(false));
        }
    });
}

/// What a row of a list says about its ship.
struct ShipLine {
    name: String,
    /// How many, where more than one.
    count: String,
    /// The maker, or what there is to say.
    note: String,
}

impl ShipLine {
    fn new(name: &str, count: u32, note: String) -> ShipLine {
        let count = if count > 1 { format!("× {count}") } else { String::new() };
        ShipLine { name: name.into(), count, note }
    }

    /// How wide the name and the number are in one row.
    fn width(&self, ui: &Ui) -> f32 {
        let name = text_width(ui, &streamer::scrub(&self.name), TextStyle::Body);
        let count = if self.count.is_empty() { 0.0 } else { GAP + text_width(ui, &self.count, TextStyle::Body) };
        (name + count).ceil()
    }
}

fn ship_of(row: &Row, count: u32) -> ShipLine {
    // The own entry is what the hangar page knows; a ship not there yet has the name of the website.
    let name = row.own.as_ref().map_or(row.name.as_str(), |own| own.name.as_str());
    let numbers = |key: &str| {
        let count = |n: u32| Arg::from(i64::from(n));
        tf(key, &[("hier", count(row.own_count())), ("dort", count(row.web_count()))])
    };
    let note = match row.step {
        Step::AskWeb => numbers("s_kw_frage_web"),
        Step::AskOwn => numbers("s_kw_frage_hier"),
        _ => row.maker.clone(),
    };
    ShipLine::new(name, count, note)
}

/// The columns of a list of ships: name with number, note and button. A row whose name does not fit beside the notes
/// has its note under the name.
struct ShipColumns {
    /// Zero where every note stands under its name.
    name: f32,
    /// The name and the note together.
    text: f32,
    /// The size of the buttons; zero in a list without them.
    button: Vec2,
}

impl ShipColumns {
    /// For `ships`, each with a button that has one of the labels `buttons`.
    fn of(ui: &Ui, scheme: &Scheme, ships: &[ShipLine], buttons: &[&str]) -> ShipColumns {
        let button = buttons
            .iter()
            .map(|label| widgets::button_size(ui, scheme, ButtonKind::Normal, &t(label)))
            .fold(Vec2::ZERO, Vec2::max)
            .ceil();
        let room = ui.available_width() - if button.x > 0.0 { button.x + GAP } else { 0.0 };
        let note = ships.iter().map(|s| text_width(ui, &s.note, TextStyle::Small)).fold(0.0, f32::max).ceil();
        let names: Vec<f32> = ships.iter().map(|ship| ship.width(ui)).collect();
        let beside: Vec<f32> = names.iter().copied().filter(|name| name + GAP + note <= room).collect();
        let name = if 2 * beside.len() < names.len() { 0.0 } else { beside.into_iter().fold(0.0, f32::max) };
        let text = names.into_iter().fold(name + GAP + note, f32::max).min(room);
        ShipColumns { name, text, button }
    }
}

/// A ship type of the comparison with what the member may decide about it.
fn row_line(
    ui: &mut Ui,
    scheme: &Scheme,
    row: &Row,
    ship: &ShipLine,
    columns: &ShipColumns,
    reason: Option<&str>,
    acts: &mut Vec<Act>,
) {
    let id = || row.type_id.clone();
    match row.step {
        Step::AskWeb | Step::AskOwn => {
            let web = row.step == Step::AskWeb;
            ship_line(ui, scheme, ship, columns, |_| {});
            // As wide for either side, so the button after it stands at one place.
            let away_size = ["s_kw_weg_web", "s_kw_weg_hier"]
                .map(|label| widgets::button_size(ui, scheme, ButtonKind::Danger, &t(label)));
            let away_size = away_size[0].max(away_size[1]).ceil();
            ui.push_id(("kartell-frage", &row.type_id), |ui| {
                ui.horizontal_wrapped(|line| {
                    if line.add(button(&t("s_kw_behalten"), ButtonKind::Normal, scheme).blocked(reason)).clicked() {
                        acts.push(Act::Answer(Some(id()), Choice::Keep));
                    }
                    let away = t(if web { "s_kw_weg_web" } else { "s_kw_weg_hier" });
                    let away = button(&away, ButtonKind::Danger, scheme).wide().blocked(reason);
                    let place = Layout::top_down(Align::Min);
                    if line.allocate_ui_with_layout(away_size, place, |cell| cell.add(away)).inner.clicked() {
                        acts.push(Act::Answer(Some(id()), Choice::Follow));
                    }
                    let label = t("s_kw_auslassen");
                    let out = button(&label, ButtonKind::Normal, scheme).blocked(reason);
                    if line.add(out).on_hover_text(t("s_kw_auslassen_h")).clicked() {
                        acts.push(Act::LeaveOut(id(), true));
                    }
                });
            });
        }
        Step::ToOwn(_) | Step::ToWeb(_) | Step::LeftOut => {
            let out = row.step != Step::LeftOut;
            let label = t(if out { "s_kw_auslassen" } else { "s_kw_aufnehmen" });
            ui.push_id(("kartell-auslassen", &row.type_id), |ui| {
                ship_line(ui, scheme, ship, columns, |line| {
                    let mut answer = line.add(button(&label, ButtonKind::Normal, scheme).wide().blocked(reason));
                    if out {
                        answer = answer.on_hover_text(t("s_kw_auslassen_h"));
                    }
                    if answer.clicked() {
                        acts.push(Act::LeaveOut(id(), out));
                    }
                });
            });
        }
        _ => ship_line(ui, scheme, ship, columns, |_| {}),
    }
}

/// A ship in the `columns` of its list, all of them centred on one line; `more` draws the button.
fn ship_line(ui: &mut Ui, scheme: &Scheme, ship: &ShipLine, columns: &ShipColumns, more: impl FnOnce(&mut Ui)) {
    let high = |ui: &Ui, text: String, style: TextStyle, width: f32| {
        let font = style.resolve(ui.style());
        ui.painter().layout(text, font, egui::Color32::WHITE, width).size().y
    };
    let under = ship.width(ui) > columns.name;
    let name_wide = if under { columns.text } else { columns.name };
    let note_left = if under { 0.0 } else { columns.name + GAP };
    let note_wide = columns.text - note_left;
    let words = format!("{} {}", streamer::scrub(&ship.name), ship.count);
    // The number stands a gap behind the name, more than the space it is measured with.
    let measured = if ship.width(ui) <= name_wide { f32::INFINITY } else { name_wide - GAP };
    let name_high = high(ui, words, TextStyle::Body, measured);
    let note_high = if ship.note.is_empty() { 0.0 } else { high(ui, ship.note.clone(), TextStyle::Small, note_wide) };
    let text_high = if under { name_high + note_high } else { name_high.max(note_high) };
    let (_, line) = ui.allocate_space(vec2(ui.available_width(), text_high.max(columns.button.y)));
    let cell = |ui: &mut Ui, left: f32, top: f32, size: Vec2| {
        let place = Rect::from_min_size(pos2(line.left() + left, top), size);
        ui.new_child(UiBuilder::new().max_rect(place).layout(Layout::top_down(Align::Min)))
    };
    let centred = |high: f32| line.center().y - high / 2.0;
    let top = if under { centred(text_high) } else { centred(name_high) };
    let mut name = cell(ui, 0.0, top, vec2(name_wide, name_high));
    if ship.count.is_empty() {
        links::name_link(&mut name, Kind::Ship, &ship.name);
    } else {
        name.spacing_mut().item_spacing = vec2(GAP, 0.0);
        name.spacing_mut().interact_size.y = 0.0;
        name.horizontal_wrapped(|name| {
            links::name_link(name, Kind::Ship, &ship.name);
            name.label(&ship.count);
        });
    }
    if !ship.note.is_empty() {
        let top = if under { top + name_high } else { centred(note_high) };
        let note = RichText::new(&ship.note).small().color(color(scheme.sub));
        cell(ui, note_left, top, vec2(note_wide, note_high)).label(note);
    }
    more(&mut cell(ui, columns.text + GAP, centred(columns.button.y), columns.button));
}

fn unmatched_lines(ui: &mut Ui, scheme: &Scheme, comparison: &Comparison) {
    let reason = |why: &Unmatched| match why {
        Unmatched::None => "s_kw_o_keins",
        Unmatched::Several => "s_kw_o_mehrere",
        Unmatched::Double => "s_kw_o_doppelt",
    };
    let ships: Vec<ShipLine> = comparison
        .own_unmatched
        .iter()
        .map(|(ship, why)| ShipLine::new(&ship.name, ship.count, t(reason(why))))
        .collect();
    let columns = ShipColumns::of(ui, scheme, &ships, &[]);
    for ship in &ships {
        ship_line(ui, scheme, ship, &columns, |_| {});
    }
    for entry in &comparison.web_unmatched {
        small(ui, &tf("s_kw_o_web", &[("nummer", Arg::from(entry.ship_type.as_str()))]), scheme.sub);
    }
}

#[cfg(test)]
mod tests {
    use versekit_core::language::{Choice as Language, set_thread_language};

    use super::*;

    fn not_connected(login: Option<Login>) -> KartellState {
        let view = View { connected: Some(false), comparison: None, login, ..sample_view() };
        KartellState { sample: Some(view), ..KartellState::sample() }
    }

    /// Once connected the page holds no token any more.
    #[test]
    fn the_field_is_empty_once_connected() {
        for (connected, left) in [(Some(false), "getippt"), (Some(true), "")] {
            let sample = Some(View { connected, comparison: None, login: None, ..sample_view() });
            let state = KartellState { sample, typed: "getippt".into(), ..KartellState::sample() };
            let mut harness = egui_kittest::Harness::builder().with_context_setup(crate::install).build_ui_state(
                |ui, state: &mut KartellState| show_page(ui, versekit_core::theme::current(), state),
                state,
            );
            harness.run_steps(2);
            assert_eq!(harness.state().typed, left, "{connected:?}");
        }
    }

    /// The three cards of a connection fill every width up to three columns of the widest card, with no strip left
    /// empty at the right.
    #[test]
    fn the_cards_fill_the_width() {
        for step in 0..=379 {
            let width = 300.0 + 4.0 * step as f32;
            let right = std::cell::Cell::new(0.0_f32);
            let mut harness =
                egui_kittest::Harness::builder().with_size(egui::vec2(width + 40.0, 400.0)).build_ui(|ui| {
                    ui.set_width(width);
                    let left = ui.max_rect().left();
                    org_connect_page::three_cards(ui, |ui, _| {
                        right.set(right.get().max(ui.max_rect().right() - left));
                        ui.allocate_space(egui::vec2(ui.available_width(), 20.0));
                    });
                });
            harness.run_steps(1);
            assert!((width - 3.0..=width + 0.5).contains(&right.get()), "{width}: {}", right.get());
        }
    }

    /// A longer name than any ship of the game has.
    const LONG: &str = "Constellation Andromeda Emerald Heartseeker Executive Edition Mk II";

    /// The sample with every list whose rows have buttons: two rows and more each, one with a long name.
    fn every_list() -> View {
        let view = sample_view();
        let mut comparison = view.comparison.as_deref().cloned().unwrap();
        let mut add = |id: &str, name: &str, maker: &str, step| {
            comparison.rows.push(Row {
                type_id: id.into(),
                name: name.into(),
                maker: maker.into(),
                own: None,
                web: Vec::new(),
                step,
            });
        };
        add("60", LONG, "Roberts Space Industries", Step::ToOwn(1));
        add("61", "Idris-P", "Aegis Dynamics", Step::ToWeb(3));
        add("62", "Pisces", "Anvil Aerospace", Step::AskWeb);
        add("63", "Buccaneer", "Drake Interplanetary", Step::AskOwn);
        add("64", "Cyclone", "Tumbril Land Systems", Step::LeftOut);
        View { approved: true, comparison: Some(Arc::new(comparison)), ..view }
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1.0
    }

    /// The times of the connection stand in one column, each on the line of its name. In the lists of ships the
    /// buttons stand in one column, on the line of the name and the maker, and nothing lies over something else or runs
    /// out of the page, in every width and both languages; kept as pictures where `VERSEKIT_PICTURES` names a folder.
    #[test]
    fn values_and_buttons_stand_in_columns_on_the_line_of_their_name() {
        use crate::test_picture::{frame, keep};
        use egui_kittest::kittest::Queryable as _;
        versekit_core::theme::set_thread_current("krt");
        let scheme = versekit_core::theme::current();
        for (language, word) in [(Language::De, "de"), (Language::En, "en")] {
            set_thread_language(language);
            for width in [360.0_f32, 420.0, 560.0, 700.0, 830.0, 900.0, 1300.0, 1900.0] {
                let state = || KartellState { sample: Some(every_list()), ..KartellState::sample() };
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let mut drawn = state();
                let image = frame(&ctx, scheme, egui::vec2(width, 1500.0), 1.5, |ui| show_page(ui, scheme, &mut drawn));
                keep(&image, &format!("kartell-listen-{word}-{width}.png"));
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(width, 2400.0))
                    .with_context_setup(crate::install)
                    .with_accessibility_check(false)
                    .allow_missing_glyphs()
                    .build_ui_state(
                        |ui, state: &mut KartellState| show_page(ui, versekit_core::theme::current(), state),
                        state(),
                    );
                harness.run_steps(3);
                let at = format!("{word} at {width}");
                let one = |text: &str| harness.get_by_label(text).rect();
                let all = |text: &str| -> Vec<egui::Rect> {
                    let mut found: Vec<_> = harness.get_all_by_label(text).map(|node| node.rect()).collect();
                    found.sort_by(|a, b| a.top().total_cmp(&b.top()));
                    found
                };
                let view = every_list();
                let facts = [("s_os_seit", view.connected_at), ("s_kw_gelesen", view.read_at), ("s_kw_abgleich", None)]
                    .map(|(name, value)| (one(&format!("{}:", t(name))), one(&when(value))));
                for (name, value) in facts {
                    assert!(near(name.top(), value.top()), "{at}: {name:?} {value:?}");
                    assert!(near(value.left(), facts[0].1.left()), "{at}: {facts:?}");
                    assert!(name.right() < value.left() && value.right() <= width, "{at}: {name:?} {value:?}");
                }
                let mut out = all(&t("s_kw_auslassen"));
                // The questions come first, each with three buttons under its sentence.
                let asked: Vec<_> = out.drain(..2).collect();
                assert!(near(asked[0].left(), asked[1].left()), "{at}: {asked:?}");
                let keep_buttons = all(&t("s_kw_behalten"));
                assert!(near(keep_buttons[0].left(), keep_buttons[1].left()), "{at}: {keep_buttons:?}");
                let (web, here) = (one(&t("s_kw_weg_web")), one(&t("s_kw_weg_hier")));
                assert!(near(web.left(), here.left()) && near(web.width(), here.width()), "{at}: {web:?} {here:?}");
                out.extend(all(&t("s_kw_aufnehmen")));
                let comparison = view.comparison.as_ref().unwrap();
                let rows: Vec<&Row> = [Group::ToOwn, Group::ToWeb, Group::LeftOut]
                    .into_iter()
                    .flat_map(|group| comparison.listed(group))
                    .map(|(row, _)| row)
                    .collect();
                assert_eq!(out.len(), rows.len(), "{at}");
                for (row, button) in rows.iter().zip(&out) {
                    assert!(near(button.left(), out[0].left()), "{at}: {} {button:?} {:?}", row.name, out[0]);
                    assert!(button.right() <= width, "{at}: {button:?}");
                    let name = one(&row.name);
                    // The same maker may stand in several rows: the one of this row is the nearest.
                    let far = |r: &egui::Rect| (r.center().y - button.center().y).abs();
                    let maker = all(&row.maker).into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                    let text = name.union(maker);
                    assert!(near(text.center().y, button.center().y), "{at}: {} {text:?} {button:?}", row.name);
                    assert!(text.right() < button.left(), "{at}: {} {text:?} {button:?}", row.name);
                    assert!(!name.shrink(0.5).intersects(maker.shrink(0.5)), "{at}: {name:?} {maker:?}");
                    if width >= 1300.0 && row.name != LONG {
                        assert!(near(name.center().y, maker.center().y), "{at}: {name:?} {maker:?}");
                    }
                }
            }
        }
        set_thread_language(Language::De);
    }

    /// The field for the token and the longest error above it stay inside every width, in both languages; kept as
    /// pictures where `VERSEKIT_PICTURES` names a folder.
    #[test]
    fn the_field_for_the_token_fits_every_width_in_pictures() {
        use crate::test_picture::{frame, keep};
        versekit_core::theme::set_thread_current("krt");
        let scheme = versekit_core::theme::current();
        for (language, word) in [(Language::De, "de"), (Language::En, "en")] {
            set_thread_language(language);
            for width in [360.0_f32, 700.0, 1300.0] {
                let login = Some(Login::Failed(KartellError::new(kartell::E_FORM)));
                let mut harness = egui_kittest::Harness::builder()
                    .with_size(egui::vec2(width, 1400.0))
                    .with_context_setup(crate::install)
                    .with_accessibility_check(false)
                    .allow_missing_glyphs()
                    .build_ui_state(
                        |ui, state: &mut KartellState| show_page(ui, versekit_core::theme::current(), state),
                        not_connected(login),
                    );
                harness.run_steps(3);
                for key in [
                    "s_kw_token",
                    "s_kw_verbinden",
                    "s_kw_einfuegen",
                    "s_kw_seite_oeffnen",
                    "s_kw_schritt_2",
                    "s_kw_f_form",
                ] {
                    use egui_kittest::kittest::Queryable as _;
                    let label = t(key);
                    let node = harness.get_by_label(&label);
                    let area = node.rect();
                    assert!(area.left() >= 0.0 && area.right() <= width, "{key} {word} at {width}: {area:?}");
                    assert!(area.height() > 8.0, "{key} {word}");
                }
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let mut state = not_connected(login);
                let image = frame(&ctx, scheme, egui::vec2(width, 620.0), 1.5, |ui| show_page(ui, scheme, &mut state));
                if let Some(path) = keep(&image, &format!("kartell-token-{word}-{width}.png")) {
                    eprintln!("picture: {}", path.display());
                }
            }
        }
        set_thread_language(Language::De);
    }
}
