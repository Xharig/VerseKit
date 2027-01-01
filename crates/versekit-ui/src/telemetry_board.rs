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

//! The values of the game telemetry on the overview: a row of tabs with the presets and a "+" for an own one, the
//! values of the chosen preset as tiles to drag, resize and hide, and on the tab of the hidden every value of the
//! catalogue the preset does not show, by group, to add. It shows only while the game serves the telemetry; without
//! it the overview stays as it was.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use egui::{RichText, Sense, Stroke, Ui, pos2, vec2};
#[cfg(not(test))]
use versekit_core::injuries::Phrases;
use versekit_core::jsonio::Value;
use versekit_core::language::{Arg, t, tf};
#[cfg(not(test))]
use versekit_core::logsource::LogSource;
use versekit_core::paths::Paths;
use versekit_core::streamdeck::{Seat, SeatWatch};
#[cfg(not(test))]
use versekit_core::telemetry;
#[cfg(not(test))]
use versekit_core::telemetry::biometrics::Tail;
use versekit_core::telemetry::biometrics::{self, Body, Card};
use versekit_core::telemetry::board::{self, Board, Kind};
use versekit_core::telemetry::catalog::{self, Entry, Group, Reading};
use versekit_core::telemetry::look::{self, Gauge, Tone};
use versekit_core::telemetry::warnings::Limits;
use versekit_core::telemetry::{Link, Reader, State};
use versekit_core::theme::{Color, Scheme};

mod passphrase_card;
mod share;

use crate::layout::GAP;
use crate::tiles::{self, TileTexts};
use crate::widgets::{self, ButtonKind};
use crate::{color, icons};

/// How long after the overview was drawn the reader still wakes the window.
#[cfg_attr(test, allow(dead_code))]
const WAKE_WITHIN: std::time::Duration = std::time::Duration::from_secs(3);
/// How often the overview looks whether the telemetry came, while it does not.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// The values of the game telemetry on the overview.
pub struct TelemetryBoard {
    /// Started when the overview is first drawn on real data, so a window that never shows it reads nothing.
    reader: Option<Reader>,
    /// The data folder, for the setting the reader asks before each connection.
    #[cfg_attr(test, allow(dead_code))]
    paths: Option<Paths>,
    /// The window the reader wakes when new values come, and when it drew the board last: only a window that shows
    /// the overview is woken.
    window: Arc<Mutex<Option<(egui::Context, Instant)>>>,
    pub board: Board,
    pub chosen: usize,
    /// Saved to the settings (real data); the sample keeps its changes to itself.
    saves: bool,
    /// The last preset deleted or reset, to take it back: its place, how it was, and what happened.
    undo: Option<(usize, board::Preset, Undo)>,
    /// Saving a preset to a file and opening one.
    share: share::Share,
    /// The thresholds of the warnings, which colour the rings of the supplies.
    pub limits: Limits,
    /// The biometrics card: shown or not, and the values beside the figure.
    pub card: Card,
    /// The injuries the Game.log told of; on real data a thread of its own reads them.
    body: Arc<Mutex<Body>>,
    /// The thread reading the Game.log is started.
    #[cfg_attr(test, allow(dead_code))]
    body_read: bool,
    /// Follows the seat of the player, for the preset that follows it.
    seat: SeatWatch,
    /// The passphrase of the telemetry: the field to paste it and which one counts.
    key: passphrase_card::PassphraseCard,
    /// The debug switch of the game profile as last read and when: read at most every [`DEBUG_SWITCH_EVERY`].
    debug_switch: Option<(Instant, Option<bool>)>,
}

/// The time between two looks at the debug switch of the game profile.
const DEBUG_SWITCH_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

/// The text key of the hint that the game sends no debug values: its switch is off.
pub const DEBUG_OFF_HINT: &str = "tm_hinweis_debug_aus";

/// What can be taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Undo {
    Removed,
    Reset,
}

impl TelemetryBoard {
    /// The sample of the preview: the values of a flight, shown always.
    pub fn sample() -> Self {
        TelemetryBoard {
            reader: Some(Reader::sample()),
            paths: None,
            window: Arc::default(),
            board: Board::shipped(),
            chosen: 0,
            saves: false,
            undo: None,
            share: Default::default(),
            limits: Limits::default(),
            card: Card::default(),
            body: Arc::new(Mutex::new(crate::biometrics_card::sample_body(Default::default()))),
            body_read: true,
            seat: SeatWatch::default(),
            key: Default::default(),
            debug_switch: None,
        }
    }

    /// Puts the body of the sample in the state `state`.
    pub(crate) fn set_sample_body(&mut self, state: crate::biometrics_card::SampleBody) {
        self.body = Arc::new(Mutex::new(crate::biometrics_card::sample_body(state)));
    }

    /// The sample of the preview while the game serves no telemetry: the tiles of the presets stand empty and dimmed.
    pub fn sample_waiting() -> Self {
        TelemetryBoard { reader: Some(Reader::quiet(Link::Waiting)), ..Self::sample() }
    }

    /// On real data: the saved presets, and a reader that waits for the game.
    pub fn with_files(paths: &Paths) -> Self {
        let board = Board::read(paths);
        let chosen = paths.setting_int(board::SETTING_TAB, 0, Some(0), None) as usize;
        let chosen = chosen.min(board.presets.len().saturating_sub(1));
        TelemetryBoard {
            reader: None,
            paths: Some(Paths::new(paths.host.clone())),
            window: Arc::default(),
            board,
            chosen,
            saves: true,
            undo: None,
            share: Default::default(),
            limits: Limits::read(paths),
            card: Card::read(paths),
            body: Arc::default(),
            body_read: false,
            seat: SeatWatch::default(),
            key: Default::default(),
            debug_switch: None,
        }
    }

    /// Starts the reader on real data at the first drawing; the unit tests never connect.
    fn start(&mut self, ctx: &egui::Context) {
        *self.window.lock().unwrap_or_else(PoisonError::into_inner) = Some((ctx.clone(), Instant::now()));
        if !self.saves
            && let Some(reader) = &self.reader
        {
            reader.refresh_sample(Instant::now());
        }
        #[cfg(not(test))]
        if self.saves
            && self.reader.is_none()
            && let Some(paths) = &self.paths
        {
            let own = Paths::new(paths.host.clone());
            let wake = Arc::clone(&self.window);
            self.reader = Some(Reader::start(
                telemetry::passphrase_of(Paths::new(paths.host.clone())),
                move || telemetry::enabled(&own),
                move || {
                    if let Some((ctx, drawn)) = wake.lock().unwrap_or_else(PoisonError::into_inner).as_ref()
                        && drawn.elapsed() < WAKE_WITHIN
                    {
                        // A delay, however short: egui draws two pictures for a request without one.
                        ctx.request_repaint_after(std::time::Duration::from_millis(1));
                    }
                },
            ));
        }
        #[cfg(not(test))]
        if self.saves
            && !self.body_read
            && let Some(paths) = &self.paths
        {
            self.body_read = true;
            read_injuries(Paths::new(paths.host.clone()), Arc::downgrade(&self.body));
        }
    }

    fn snapshot(&self) -> (State, Link) {
        self.reader.as_ref().map(Reader::snapshot).unwrap_or((State::default(), Link::Waiting))
    }

    /// Whether to say that the game's debug switch is off: the stream is live, the chosen preset shows debug values,
    /// none of them is in the stream, and the profile does not say the switch is on.
    fn debug_hint_due(&mut self, state: &State, now: Instant) -> bool {
        let wants_debug = self
            .board
            .presets
            .get(self.chosen)
            .is_some_and(|preset| preset.tiles.iter().filter_map(board::Tile::entry).any(Entry::is_debug));
        if !wants_debug || state.has_debug(now) {
            return false;
        }
        let Some(paths) = self.paths.as_ref() else { return false };
        let switch = match self.debug_switch {
            Some((at, switch)) if at.elapsed() < DEBUG_SWITCH_EVERY => switch,
            _ => {
                let switch = versekit_core::telemetry::game_switch::debug_read(paths, None);
                self.debug_switch = Some((Instant::now(), switch));
                switch
            }
        };
        switch != Some(true)
    }

    /// The settings as the board holds them; nothing on the sample.
    pub fn setting_values(&self) -> Vec<(&'static str, Value)> {
        if !self.saves {
            return Vec::new();
        }
        vec![
            (board::SETTING, self.board.to_value()),
            (board::SETTING_TAB, Value::int(self.chosen as i64)),
            (biometrics::SETTING, self.card.to_value()),
            (board::SETTING_HIDE_EMPTY, Value::Bool(self.board.hide_empty)),
            (board::SETTING_FOLLOW_SEAT, Value::Bool(self.board.follow_seat)),
        ]
    }

    /// The injuries now.
    pub fn injuries(&self) -> Body {
        self.body.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Whether the board shows: while the game serves the telemetry.
    pub fn showing(&self) -> bool {
        self.reader.as_ref().is_some_and(|r| r.link() == Link::Reading)
    }

    /// Whether the board stands on the page: once the reader runs (the first drawing starts it), unless the player
    /// turned the telemetry off. While the game serves nothing its tiles stand dimmed with a dash.
    pub fn visible(&self) -> bool {
        self.reader.as_ref().is_some_and(|r| r.link() != Link::Off)
    }

    /// Draws the biometrics card and the tiles of the chosen preset; the tiles dimmed and empty while the game serves
    /// no telemetry, nothing while the telemetry is off.
    pub fn show(&mut self, ui: &mut Ui, scheme: &Scheme, texts: &TileTexts) {
        if !self.visible() {
            return;
        }
        let (state, link) = self.snapshot();
        let live = link == Link::Reading;
        // Values left over from a game that ended do not show: the tiles stand empty until it sends again.
        let state = if live { state } else { State::default() };
        let now = Instant::now();
        crate::settings::setting_group(ui, scheme, &t("tm_titel"));
        if !live {
            widgets::hint(ui, scheme, &t(link.text_key()));
        } else if self.debug_hint_due(&state, now) {
            widgets::hint(ui, scheme, &t(DEBUG_OFF_HINT));
        }
        // Where the game asks or refuses, the field to paste into stands right here.
        if matches!(link, Link::NoPassphrase | Link::WrongPassphrase) {
            self.passphrase_card(ui, scheme, None);
        }
        // The injuries follow the telemetry: a death, a spawn or a full health again clears them.
        let body = {
            let mut body = self.body.lock().unwrap_or_else(PoisonError::into_inner);
            let count = |key: &str| match state.read_key(key, now) {
                Some(Reading::Whole(n)) => Some(n),
                _ => None,
            };
            let health = state.read_key("gesundheit", now).and_then(|r| r.number());
            if self.saves && live {
                body.step(health, count("ereignis_tode"), count("ereignis_erscheinen"));
            }
            body.clone()
        };
        // One card for the whole board: its tiles stand apart from the tiles of the overview below. The cells of the
        // board are room the tiles are dragged into and grown over, so the card is noted as a board.
        let shown = widgets::card(ui, scheme, |ui| {
            ui.set_width(ui.available_width());
            self.body(ui, scheme, texts, &state, &body, now, live);
        });
        widgets::drawn_cards::note_board(shown.response.rect);
        ui.add_space(GAP);
        // The values change about twenty times a second; the page shows them five times a second.
        if live {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// The tiles of the chosen preset, and the biometrics card at their top left while it is shown.
    #[allow(clippy::too_many_arguments)]
    fn body(
        &mut self,
        ui: &mut Ui,
        scheme: &Scheme,
        texts: &TileTexts,
        state: &State,
        body: &Body,
        now: Instant,
        live: bool,
    ) {
        let chosen = self.chosen.min(self.board.presets.len().saturating_sub(1));
        // The card stands at the top left of the board; the board keeps that corner free.
        let origin = ui.cursor().min;
        let card_size = (self.card.on && live).then(|| card_size(&self.card, ui.available_width()));
        let (hide_empty, limits) = (self.board.hide_empty, self.limits);
        let Some(preset) = self.board.presets.get_mut(chosen) else { return };
        // A value the game does not send, and one that is not needed now, shows no tile; it stays on the preset.
        // Without the game every tile stands, so each can be taken off the preset.
        let shown: Vec<bool> =
            preset.tiles.iter().map(|tile| !live || board::stands(tile, state, now, &limits, hide_empty)).collect();
        let mut list: Vec<tiles::Tile> =
            preset.tiles.iter().zip(&shown).filter(|(_, shown)| **shown).map(|(tile, _)| board_tile(tile)).collect();
        let empty = if preset.tiles.is_empty() {
            Some("tm_leer")
        } else if list.is_empty() {
            let needed = preset.tiles.iter().any(|tile| tile.when != board::When::Always);
            Some(if needed { "tm_leer_bedarf" } else { "tm_leer_wartet" })
        } else {
            None
        };
        if card_size.is_some() || empty.is_none() {
            let limits = self.limits;
            let mut add = |tile: &mut Ui, key: &str| {
                if let Some(entry) = catalog::entry(key) {
                    if !live {
                        tile.set_opacity(DIMMED);
                    }
                    value_tile(tile, scheme, entry, state, now, &limits);
                }
            };
            let title = |key: &str| catalog::entry(key).map(Entry::name).unwrap_or_default();
            let salt = format!("telemetrie-{chosen}");
            tiles::board_beside(ui, scheme, &salt, &mut list, texts, &mut add, &title, card_size, Some(CELL));
        }
        if let Some(key) = empty {
            widgets::hint(ui, scheme, &t(key));
        }
        // What the board changed: order, sizes, hidden values. The values left out keep their places; the shown ones
        // fill the places of the shown ones in their new order.
        let mut changed = list.iter().filter(|tile| !tile.hidden).map(|tile| preset_tile(tile, &preset.tiles));
        let merged: Vec<board::Tile> = preset
            .tiles
            .iter()
            .zip(&shown)
            .filter_map(|(tile, shown)| if *shown { changed.next() } else { Some(tile.clone()) })
            .collect();
        preset.tiles = merged;
        if let Some(size) = card_size {
            let limits = self.limits;
            let rect = egui::Rect::from_min_size(origin, size);
            crate::biometrics_card::tile(ui, scheme, rect, body, state, now, &limits);
            self.card_handle(ui, scheme, rect, texts);
        }
    }

    /// The biometrics card can be resized like a tile: its bottom right corner is dragged (snapping to halves of a
    /// cell across and down), or Shift and the arrow keys change it while it is selected.
    fn card_handle(&mut self, ui: &mut Ui, scheme: &Scheme, rect: egui::Rect, texts: &TileTexts) {
        let width = ui.max_rect().width();
        let name = format!("{}, {}", t("tm_bio_titel"), card_size_name(&self.card));
        let card = ui.interact(rect, ui.make_persistent_id("biometrie-karte"), Sense::click());
        card.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        if card.has_focus() {
            let step = |ui: &Ui, key: egui::Key| ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, key));
            let (w, h) = (&mut self.card.width_halves, &mut self.card.height_halves);
            if step(ui, egui::Key::ArrowRight) {
                *w = (*w + 1).min(*biometrics::WIDTHS.end());
            }
            if step(ui, egui::Key::ArrowLeft) {
                *w = w.saturating_sub(1).max(*biometrics::WIDTHS.start());
            }
            if step(ui, egui::Key::ArrowDown) {
                *h = (*h + 1).min(*biometrics::HEIGHTS.end());
            }
            if step(ui, egui::Key::ArrowUp) {
                *h = h.saturating_sub(1).max(*biometrics::HEIGHTS.start());
            }
            let ring = egui::Stroke::new(2.0, color(scheme.accent));
            ui.painter().rect_stroke(rect.shrink(1.0), crate::box_radius(scheme), ring, egui::StrokeKind::Inside);
        }
        let corner = egui::Rect::from_min_max(rect.max - egui::Vec2::splat(tiles::RESIZE_CORNER), rect.max);
        let handle = ui
            .interact(corner, ui.make_persistent_id("biometrie-ecke"), Sense::drag())
            .on_hover_cursor(egui::CursorIcon::ResizeNwSe)
            .on_hover_text(texts.size);
        if ui.rect_contains_pointer(rect) || handle.dragged() {
            let stroke = Stroke::new(1.5, color(scheme.accent));
            for step in [5.0, 9.0, 13.0] {
                let a = pos2(rect.right() - step, rect.bottom() - 3.0);
                let b = pos2(rect.right() - 3.0, rect.bottom() - step);
                ui.painter().line_segment([a, b], stroke);
            }
        }
        if let Some(pointer) = ui.ctx().pointer_interact_pos().filter(|_| handle.dragged() || handle.drag_stopped()) {
            let snapped = snapped_card(rect.min, pointer, width);
            let preview = egui::Rect::from_min_size(rect.min, card_size_of(snapped, width));
            ui.painter().rect_stroke(
                preview,
                crate::box_radius(scheme),
                Stroke::new(2.0, color(scheme.accent)),
                egui::StrokeKind::Outside,
            );
            if handle.drag_stopped() {
                (self.card.width_halves, self.card.height_halves) = snapped;
            }
        }
    }

    /// Whether the telemetry comes and the chosen preset leaves out a value of the catalogue; starts the reader on
    /// real data and looks again while it waits for the game.
    pub fn hides_values(&mut self, ctx: &egui::Context) -> bool {
        self.start(ctx);
        if self.reader.as_ref().is_some_and(|r| r.link().looks_again()) {
            ctx.request_repaint_after(LOOK_EVERY);
        }
        if !self.visible() {
            return false;
        }
        let chosen = self.chosen.min(self.board.presets.len().saturating_sub(1));
        self.board.presets.get(chosen).is_some_and(|preset| {
            Group::ALL.into_iter().any(|group| catalog::of_group(group).any(|e| !preset.contains(e.key)))
        })
    }

    /// The values the chosen preset does not show, by group below the name of the preset, each a button that adds it;
    /// whether there were any. Nothing while no telemetry comes.
    pub fn show_hidden(&mut self, ui: &mut Ui, scheme: &Scheme) -> bool {
        if !self.hides_values(ui.ctx()) {
            return false;
        }
        let chosen = self.chosen.min(self.board.presets.len().saturating_sub(1));
        let Some(preset) = self.board.presets.get_mut(chosen) else { return false };
        crate::settings::setting_group(ui, scheme, &t("s_ub_telemetrie"));
        hidden_values(ui, scheme, preset);
        true
    }

    /// The tabs of the presets and the "+" for an own one, at the top of the overview; nothing without telemetry.
    pub fn show_tabs(&mut self, ui: &mut Ui, scheme: &Scheme) {
        self.start(ui.ctx());
        if self.reader.as_ref().is_some_and(|r| r.link().looks_again()) {
            ui.ctx().request_repaint_after(LOOK_EVERY);
        }
        if !self.visible() {
            return;
        }
        let (state, _) = self.snapshot();
        let now = Instant::now();
        self.follow_seat(Seat::of(&state, now), now);
        let titles: Vec<String> = self.board.presets.iter().map(board::Preset::title).collect();
        let names: Vec<&str> = titles.iter().map(String::as_str).collect();
        let add_text = t("tm_neu_h");
        let can_add = self.board.presets.len() < board::MOST;
        let actions = [widgets::PageAction { icon: "plus", text: &add_text, on: false }];
        let shown: &[widgets::PageAction] = if can_add { &actions } else { &[] };
        let (_, action) = widgets::tab_bar_with_actions(ui, scheme, &names, &mut self.chosen, shown);
        if action == Some(0) {
            let number = self.board.presets.iter().filter(|p| p.kind == Kind::Own).count() + 1;
            if let Some(at) = self.board.add_own(&tf("tm_preset_neu", &[("0", Arg::from(number as i64))])) {
                self.chosen = at;
            }
        }
        ui.add_space(GAP);
    }

    /// The settings of the dashboard on the tab "Anpassen": the tabs of the presets, the name of the chosen one as the
    /// heading, then in a card its name (an own preset), its switch of the overlay, reset or delete with the way back,
    /// and the switches of the whole board. Whether the telemetry comes; nothing is drawn without it.
    pub fn show_settings(&mut self, ui: &mut Ui, scheme: &Scheme) -> bool {
        self.show_tabs(ui, scheme);
        if !self.visible() {
            return false;
        }
        let chosen = self.chosen.min(self.board.presets.len().saturating_sub(1));
        let title = self.board.presets.get(chosen).map(board::Preset::title).unwrap_or_default();
        crate::settings::setting_group(ui, scheme, &tf("s_ub_dashboard", &[("0", Arg::from(title))]));
        self.take_files();
        widgets::card(ui, scheme, |ui| {
            ui.set_width(ui.available_width());
            self.preset_row(ui, scheme);
        });
        ui.add_space(GAP);
        self.when_card(ui, scheme);
        self.offered_dialog(ui.ctx(), scheme);
        let link = self.snapshot().1;
        let refused = matches!(link, Link::NoPassphrase | Link::WrongPassphrase).then(|| t(link.text_key()));
        self.passphrase_card(ui, scheme, refused.as_deref());
        true
    }

    fn passphrase_card(&mut self, ui: &mut Ui, scheme: &Scheme, refused: Option<&str>) {
        let paths = self.paths.as_ref().filter(|_| self.saves);
        self.key.show(ui, scheme, paths, refused);
    }

    /// The seat at `now` (`None` without telemetry): when it changed and the switch is on, the preset of the new seat
    /// is chosen. A preset the player chose stays until the seat changes again.
    fn follow_seat(&mut self, seat: Option<Seat>, now: Instant) {
        if let Some(page) = self.seat.step(seat, now)
            && self.board.follow_seat
            && let Some(at) = self.board.preset_for_seat(page)
        {
            self.chosen = at;
        }
    }

    fn preset_row(&mut self, ui: &mut Ui, scheme: &Scheme) {
        let Some(preset) = self.board.presets.get_mut(self.chosen) else { return };
        let biometrics_on = &mut self.card.on;
        let mut remove = false;
        let mut reset = false;
        let mut file = None;
        ui.horizontal_wrapped(|row| {
            if preset.kind == Kind::Own {
                let name = t("tm_preset_eigen");
                let width = row.text_style_height(&egui::TextStyle::Body) * 12.0;
                row.add(widgets::text_field(&mut preset.name, &name, scheme).desired_width(width)).on_hover_text(&name);
            }
            let mut overlay = preset.overlay;
            let label = t("tm_im_overlay");
            if widgets::switch_row_help(row, scheme, &label, &t("tm_im_overlay_h"), &mut overlay).changed() {
                preset.overlay = overlay;
            }
            if preset.kind == Kind::Own {
                let text = t("tm_loeschen");
                remove = row
                    .add(widgets::Button::new(&text, ButtonKind::Danger, scheme).icon("trash-2"))
                    .on_hover_text(t("tm_loeschen_h"))
                    .clicked();
            } else {
                let text = t("tm_zuruecksetzen");
                let shipped = preset.is_shipped();
                let reason = t("tm_zuruecksetzen_h");
                let button = widgets::Button::new(&text, ButtonKind::Normal, scheme).icon("rotate-ccw");
                let button = if shipped { button.blocked(Some(&reason)) } else { button };
                reset = row.add(button).on_hover_text(&reason).clicked() && !shipped;
            }
            file = share::buttons(row, scheme);
        });
        // The biometrics card above the tiles belongs to no preset: the same switch on every tab, in a line of its own.
        let label = t("tm_bio_zeigen");
        widgets::switch_row_help(ui, scheme, &label, &t("tm_bio_zeigen_h"), biometrics_on);
        // Two switches of the whole board, also for the dashboard of the overlay.
        let label = t("tm_leere_aus");
        widgets::switch_row_help(ui, scheme, &label, &t("tm_leere_aus_h"), &mut self.board.hide_empty);
        let label = t("tm_sitz_folgen");
        widgets::switch_row_help(ui, scheme, &label, &t("tm_sitz_folgen_h"), &mut self.board.follow_seat);
        let before = self.board.presets.get(self.chosen).cloned();
        if remove && self.board.remove(self.chosen) {
            self.undo = before.map(|p| (self.chosen, p, Undo::Removed));
            self.chosen = self.chosen.saturating_sub(1);
        } else if reset && self.board.reset(self.chosen) {
            self.undo = before.map(|p| (self.chosen, p, Undo::Reset));
        }
        if let Some(file) = file {
            self.ask_file(ui.ctx(), file);
        }
        self.share_said(ui, scheme);
        self.undo_row(ui, scheme);
    }

    /// The line after a delete or a reset: what happened, and the way back.
    fn undo_row(&mut self, ui: &mut Ui, scheme: &Scheme) {
        let Some((at, preset, what)) = self.undo.clone() else { return };
        let key = if what == Undo::Removed { "tm_geloescht" } else { "tm_zurueckgesetzt" };
        let said = tf(key, &[("0", Arg::from(preset.title()))]);
        let mut back = false;
        ui.horizontal_wrapped(|row| {
            row.label(RichText::new(&said).color(color(scheme.sub)));
            let text = t("tm_rueckgaengig");
            back = row.add(widgets::Button::new(&text, ButtonKind::Normal, scheme).icon("undo-2")).clicked();
        });
        if back {
            match what {
                Undo::Removed => {
                    let at = at.min(self.board.presets.len());
                    self.board.presets.insert(at, preset);
                    self.chosen = at;
                }
                Undo::Reset => {
                    if let Some(slot) = self.board.presets.get_mut(at) {
                        *slot = preset;
                    }
                    self.chosen = at;
                }
            }
            self.undo = None;
        }
    }
}

/// Reads the injuries the Game.log tells of into `body`, once a second in a thread of its own, from now on; a new
/// Game.log (the game started again) clears them. The thread ends with the board.
#[cfg(not(test))]
fn read_injuries(paths: Paths, body: std::sync::Weak<Mutex<Body>>) {
    // Without the thread the figure stays unhurt; nothing else depends on it.
    let _detached = std::thread::Builder::new().name("versekit-verletzungen".into()).spawn(move || {
        let phrases = Phrases::of(&LogSource::sources_of(&paths));
        let mut tail: Option<(String, Tail)> = None;
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let Some(body) = body.upgrade() else { return };
            let Some(log) = paths.game_log(None) else { continue };
            // Another game folder chosen: its log is followed from its end.
            if tail.as_ref().is_none_or(|(path, _)| *path != log) {
                tail = Some((log.clone(), Tail::new(&log)));
            }
            let Some((_, tail)) = tail.as_mut() else { continue };
            let (lines, restarted) = tail.lines();
            let mut body = body.lock().unwrap_or_else(PoisonError::into_inner);
            if restarted {
                body.clear();
            }
            for line in &lines {
                body.take_line(&phrases, line, None);
            }
        }
    });
}

/// The least width of a square cell of the board of the telemetry: about the small tiles of the overlay, five to
/// eight of them in a row of a usual window.
pub const CELL: f32 = 130.0;

/// How strongly the tiles show while the game serves no telemetry.
const DIMMED: f32 = 0.45;

/// A value of a preset as a tile of the board of square cells.
fn board_tile(tile: &board::Tile) -> tiles::Tile {
    tiles::Tile::in_cells(&tile.key, (usize::from(tile.cells.0), usize::from(tile.cells.1)))
}

/// A tile of the board of square cells as a value of a preset; when it appears is not the board's to change and stays
/// as `before` had it.
fn preset_tile(tile: &tiles::Tile, before: &[board::Tile]) -> board::Tile {
    let clamp = |n: usize| (n.min(255) as u8).clamp(*board::CELLS.start(), *board::CELLS.end());
    let (across, down) = tile.cells();
    let when = before.iter().find(|t| t.key == tile.key).map(|t| t.when).unwrap_or_default();
    board::Tile { key: tile.key.clone(), cells: (clamp(across), clamp(down)), when }
}

/// The ring of a value, where it has one, with the thresholds of the warnings.
pub(crate) fn gauge_of(entry: &Entry, reading: Option<&Reading>, limits: &Limits) -> Option<Gauge> {
    look::gauge_or_none(entry, reading, limits)
}

/// The colour of the symbol of a value: that of its state for a warning lamp, the main colour of the scheme for any
/// other value.
pub(crate) fn symbol_colour(scheme: &Scheme, gauge: Option<Gauge>) -> Color {
    match gauge {
        Some(Gauge::Lamp { tone }) => tone_colour(scheme, tone),
        _ => scheme.accent,
    }
}

/// The orange between the yellow and the red of the warnings; the same in every scheme.
pub const ORANGE: Color = versekit_core::theme::WARNING_ORANGE;

/// The colour of a tone of a ring in `scheme`: a value that is well and the green of a scale in the good green of the
/// scheme, the warnings in yellow, orange and red.
pub fn tone_colour(scheme: &Scheme, tone: Tone) -> Color {
    match tone {
        Tone::Accent | Tone::Green => scheme.good,
        Tone::Yellow => scheme.yellow,
        Tone::Orange => ORANGE,
        Tone::Red => scheme.red,
        Tone::Blue => scheme.blue,
        Tone::Muted => scheme.sub,
    }
}

/// The colour of a scale at `place` (0 to 1), mixed between its two stops.
pub fn scale_colour(scheme: &Scheme, scale: &look::Scale, place: f32) -> Color {
    let (a, b, share) = scale.between(place);
    tone_colour(scheme, a).mix(tone_colour(scheme, b), f64::from(share))
}

/// The ring of a value, or the rose of the compass, around `center`.
fn ring_or_rose(
    ui: &Ui,
    scheme: &Scheme,
    entry: &Entry,
    reading: Option<&Reading>,
    center: egui::Pos2,
    radius: f32,
    gauge: Option<Gauge>,
) {
    if entry.key == "kompass" {
        let heading = reading.and_then(Reading::number).filter(|v| v.is_finite());
        crate::compass_band::rose(ui, scheme, center, radius, heading);
    } else {
        ring(ui, scheme, center, radius, gauge);
    }
}

/// Where the ring of three quarters starts (lower left) and how far it turns.
const RING_START: f32 = std::f32::consts::PI * 0.75;
const RING_TURN: f32 = std::f32::consts::PI * 1.5;
/// The mark on a scale: its radius and the edge in the ground around it.
const MARK_RADIUS: f32 = 4.0;
const MARK_EDGE: f32 = 1.0;
/// How far beyond its radius a ring reaches, at most: its mark with the edge (the line of a fill reaches 2).
pub(crate) const RING_REACH: f32 = MARK_RADIUS + MARK_EDGE / 2.0 + 0.5;

/// A ring of three quarters around the symbol: filled to its share in the colour of its level, or the colour scale
/// over the whole ring with a mark where the value stands.
pub(crate) fn ring(ui: &Ui, scheme: &Scheme, center: egui::Pos2, radius: f32, gauge: Option<Gauge>) {
    let point = |share: f32| {
        let a = RING_START + RING_TURN * share;
        pos2(center.x + radius * a.cos(), center.y + radius * a.sin())
    };
    let arc = |from: f32, to: f32| -> Vec<egui::Pos2> {
        let steps = 40;
        (0..=steps).map(|i| point(from + (to - from) * i as f32 / steps as f32)).collect()
    };
    match gauge {
        Some(Gauge::Range { at, scale }) => {
            // The scale in short pieces, each in the colour of its middle.
            let steps = 36;
            for i in 0..steps {
                let (from, to) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
                let tint = scale_colour(scheme, &scale, (from + to) / 2.0);
                ui.painter().line_segment([point(from), point(to)], Stroke::new(3.0, color(tint)));
            }
            // The mark: a dot in the colour of the text, ringed in the ground, with the colour under it in its middle,
            // so it stands out of the scale on any ground.
            let mark = point(at);
            ui.painter().circle(mark, MARK_RADIUS, color(scheme.fg), Stroke::new(MARK_EDGE, color(scheme.bg)));
            ui.painter().circle_filled(mark, MARK_RADIUS / 2.0, color(scale_colour(scheme, &scale, at)));
        }
        fill => {
            let track = Stroke::new(4.0, color(tiles::bar_track(scheme)));
            ui.painter().add(egui::Shape::line(arc(0.0, 1.0), track));
            let lit = match fill {
                Some(Gauge::Fill { share, tone }) if share > 0.0 => Some((share, tone)),
                Some(Gauge::Lamp { tone }) if tone != Tone::Muted => Some((1.0, tone)),
                _ => None,
            };
            if let Some((share, tone)) = lit {
                let lit = Stroke::new(4.0, color(tone_colour(scheme, tone)));
                ui.painter().add(egui::Shape::line(arc(0.0, share), lit));
            }
        }
    }
}

/// What the lamps of the board of warnings carry on them, in the order of [`catalog::LAMPS`]: the names of the
/// board of the ship, the same in every language.
const LAMP_LABELS: [&str; 10] = ["PWR", "WPN", "THR", "SHLD", "COOL", "QDRV", "RADR", "PROX", "HIT", "MISL"];
/// Room between the lamps of the board.
const LAMP_GAP: f32 = 3.0;
/// The most a lamp is tall.
const LAMP_TALL: f32 = 30.0;
/// How long a blinking lamp stays lit and dark, in seconds.
const LAMP_BLINK: f64 = 0.5;

/// The fill and the writing of a lamp in `state` (see [`catalog::lamp_states`]); a blinking lamp has two looks,
/// `lit` says which. The colours are those of the scheme: the yellow of a small warning, the red of a large one, the
/// good colour of one that is well.
fn lamp_look(scheme: &Scheme, state: u8, lit: bool) -> (Color, Color) {
    let faint = |tone: Color| tone.mix(scheme.surface, 0.8);
    match look::lamp_tone(state) {
        Tone::Muted => (faint(scheme.sub), scheme.sub.mix(scheme.surface, 0.4)),
        Tone::Green => (faint(scheme.good), scheme.good),
        tone => {
            let tone = tone_colour(scheme, tone);
            if state == 4 || state == 6 || lit { (tone, scheme.bg) } else { (faint(tone), tone) }
        }
    }
}

/// The smallest symbol a lamp of the board carries; a smaller lamp stays plain.
const LAMP_SYMBOL_LEAST: f32 = 10.0;
/// The largest symbol on a lamp.
const LAMP_SYMBOL_MOST: f32 = 18.0;
/// Room between the symbol of a lamp and its name.
const LAMP_SYMBOL_GAP: f32 = 3.0;

/// Whether a blinking lamp is in its lit half at `time`; with motion reduced it stays lit.
pub(crate) fn lamp_lit(time: f64) -> bool {
    versekit_core::motion::reduced() || (time / LAMP_BLINK) as i64 % 2 == 0
}

/// The grid of lamps in `rect` that makes the lamps largest: two columns of five or five columns of two.
fn lamp_grid(rect: egui::Rect) -> (usize, usize) {
    let size = |columns: usize, rows: usize| {
        let across = (rect.width() - LAMP_GAP * (columns - 1) as f32) / columns as f32;
        let down = ((rect.height() - LAMP_GAP * (rows - 1) as f32) / rows as f32).min(LAMP_TALL);
        across.min(down)
    };
    if size(5, 2) > size(2, 5) { (5, 2) } else { (2, 5) }
}

/// The board of the ten warning lamps in `rect`, each in the look of its state and with the symbol of its lamp where
/// it is large enough; `labels` writes the name of the lamp beside the symbol where it fits whole. Blinking lamps
/// change with `time` and ask for a new frame.
pub(crate) fn lamp_board(ui: &Ui, scheme: &Scheme, rect: egui::Rect, states: [u8; 10], time: f64, labels: bool) {
    let (columns, rows) = lamp_grid(rect);
    let across = ((rect.width() - LAMP_GAP * (columns - 1) as f32) / columns as f32).max(1.0);
    let down = ((rect.height() - LAMP_GAP * (rows - 1) as f32) / rows as f32).clamp(1.0, LAMP_TALL);
    let used = vec2(
        across * columns as f32 + LAMP_GAP * (columns - 1) as f32,
        down * rows as f32 + LAMP_GAP * (rows - 1) as f32,
    );
    let origin = rect.center() - used / 2.0;
    let font = egui::TextStyle::Small.resolve(ui.style());
    let symbol = (down - 4.0).min(across - 4.0).min(LAMP_SYMBOL_MOST).floor();
    let symbol = (symbol >= LAMP_SYMBOL_LEAST).then_some(symbol);
    let fits = labels
        && symbol.is_some_and(|symbol| {
            LAMP_LABELS.iter().all(|label| {
                let size = ui.painter().layout_no_wrap((*label).to_string(), font.clone(), egui::Color32::WHITE).size();
                symbol + LAMP_SYMBOL_GAP + size.x + 6.0 <= across && size.y + 2.0 <= down
            })
        });
    let still = versekit_core::motion::reduced();
    let lit = lamp_lit(time);
    let radius = crate::control_radius(scheme);
    for (i, state) in states.into_iter().enumerate() {
        let (column, row) = (i % columns, i / columns);
        let at = origin + vec2(column as f32 * (across + LAMP_GAP), row as f32 * (down + LAMP_GAP));
        let lamp = egui::Rect::from_min_size(at, vec2(across, down));
        let (fill, ink) = lamp_look(scheme, state, lit);
        let edge = if state == 2 { Stroke::new(1.0, color(scheme.line)) } else { Stroke::NONE };
        ui.painter().rect(lamp, radius, color(fill), edge, egui::StrokeKind::Inside);
        let Some(size) = symbol else { continue };
        let named = fits.then(|| ui.painter().layout_no_wrap(LAMP_LABELS[i].to_string(), font.clone(), color(ink)));
        let wide = size + named.as_ref().map_or(0.0, |name| LAMP_SYMBOL_GAP + name.size().x);
        let left = lamp.center().x - wide / 2.0;
        let place = egui::Rect::from_min_size(pos2(left, lamp.center().y - size / 2.0), vec2(size, size));
        let icon = catalog::entry(catalog::LAMPS[i]).map(catalog::icon);
        if let Some(icon) = icon.and_then(|name| icons::image(name, ink, size)) {
            icon.paint_at(ui, place);
        }
        if let Some(name) = named {
            let at = pos2(place.right() + LAMP_SYMBOL_GAP, lamp.center().y - name.size().y / 2.0);
            ui.painter().galley(at, name, color(ink));
        }
    }
    if !still && states.iter().any(|state| matches!(state, 3 | 5)) {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
}

/// The lamps of the text of a reading of the board (all dark without one).
pub(crate) fn lamp_states_of(reading: Option<&Reading>) -> [u8; 10] {
    match reading {
        Some(Reading::Text(codes)) => catalog::lamp_states(codes),
        _ => [0; 10],
    }
}

/// What a warning lamp says on hover in the overlay: that it flashes where it does, and what it is.
fn lamp_meaning(entry: &Entry, reading: Option<&Reading>) -> String {
    let lang = versekit_core::language::current();
    let help = t(&entry.help_key());
    match reading.map(|r| (catalog::said_in(lang, entry, r), catalog::shown(entry, r))) {
        Some((said, shown)) if said != shown => format!("{said}\n{help}"),
        _ => help,
    }
}

/// What the board of lamps says on hover: every lamp with its state.
pub(crate) fn lamp_help(name: &str, whole: &str, states: &[u8; 10]) -> String {
    let mut said = format!("{name}: {whole}");
    for (key, state) in catalog::LAMPS.iter().zip(states) {
        // The short title: the long name starts with the word a lamp in the yellow says.
        let lamp = catalog::entry(key);
        let title = lamp.map(Entry::title).unwrap_or_default();
        let word = catalog::ANNUNCIATOR.get(usize::from(*state)).filter(|k| !k.is_empty()).zip(lamp).map_or_else(
            || "–".to_string(),
            |(k, lamp)| catalog::said_in(versekit_core::language::current(), lamp, &Reading::Choice(k)),
        );
        said.push_str(&format!("\n{title}: {word}"));
    }
    said
}

/// `title` in at most two rows of `font`, centred, never wider than `width`, where that holds it whole: two rows only
/// between words, no word is torn apart.
fn whole_title(ui: &Ui, title: &str, font: &egui::FontId, tint: Color, width: f32) -> Option<Arc<egui::Galley>> {
    let words_fit = title
        .split_whitespace()
        .all(|word| ui.painter().layout_no_wrap(word.to_string(), font.clone(), color(tint)).size().x <= width);
    let rows = if words_fit { 2 } else { 1 };
    let galley = crate::text_fit::in_rows_centred(ui.painter(), title, font.clone(), color(tint), width, rows);
    (!galley.elided).then_some(galley)
}

/// The writing of the titles of the warning lamps on a tile that leaves them `width`, so tiles of one size write them
/// alike: the largest, at most that of the value below, that holds every one of the ten in one row; where not even the
/// small one does, the largest that holds every one in two.
fn lamp_title_font(ui: &Ui, tint: Color, width: f32) -> egui::FontId {
    let small = egui::TextStyle::Small.resolve(ui.style());
    let heading = egui::TextStyle::Heading.resolve(ui.style()).size;
    let titles: Vec<String> = catalog::LAMPS.iter().filter_map(|key| catalog::entry(key)).map(Entry::title).collect();
    for rows in [1, 2] {
        let mut size = heading;
        while size >= small.size {
            let font = egui::FontId::proportional(size);
            let holds = |title: &String| {
                whole_title(ui, title, &font, tint, width).is_some_and(|galley| galley.rows.len() <= rows)
            };
            if titles.iter().all(holds) {
                return font;
            }
            size -= 1.0;
        }
    }
    small
}

/// The title of a tile in at most two rows, centred, never wider than `width`, in `font`; where that does not hold
/// it, in the small writing. A title that writing does not hold either ends in "…".
fn title_galley(ui: &Ui, title: &str, font: &egui::FontId, tint: Color, width: f32) -> Arc<egui::Galley> {
    let small = egui::TextStyle::Small.resolve(ui.style());
    whole_title(ui, title, font, tint, width)
        .or_else(|| whole_title(ui, title, &small, tint, width))
        .unwrap_or_else(|| crate::text_fit::in_rows_centred(ui.painter(), title, small, color(tint), width, 2))
}

/// The tile of the board of warning lamps: its name small above, the lamps, the number that light below.
fn lamp_tile(ui: &mut Ui, scheme: &Scheme, entry: &Entry, reading: Option<Reading>) {
    let name = entry.name();
    let whole = reading.as_ref().map_or_else(|| "–".to_string(), |r| catalog::shown(entry, r));
    let states = lamp_states_of(reading.as_ref());
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let mut room = rect.shrink(TILE_GAP * 2.0);
    let line = ui.text_style_height(&egui::TextStyle::Small);
    let small = egui::TextStyle::Small.resolve(ui.style());
    let named = title_galley(ui, &entry.title(), &small, scheme.sub, room.width());
    // The lamps keep a row of their own below the name.
    if room.height() - named.size().y - TILE_GAP >= LAMP_SYMBOL_LEAST * 2.0 {
        let height = named.size().y;
        ui.painter().galley(pos2(room.center().x, room.top()), named, color(scheme.sub));
        room.min.y += height + TILE_GAP;
    }
    let valued =
        ui.painter().layout_no_wrap(whole.clone(), egui::TextStyle::Small.resolve(ui.style()), color(scheme.fg));
    if room.height() >= 60.0 && valued.size().x <= room.width() {
        room.max.y -= line + TILE_GAP;
        ui.painter().galley(
            pos2(room.center().x - valued.size().x / 2.0, room.max.y + TILE_GAP),
            valued,
            color(scheme.fg),
        );
    }
    let time = ui.input(|i| i.time);
    lamp_board(ui, scheme, room, states, time, true);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{name}: {whole}")));
    response.on_hover_text(lamp_help(&name, &whole, &states));
}

/// The ring of a tile at most, across, and at least; below that the ring stands left of the value.
const RING_MOST: f32 = 76.0;
const RING_LEAST: f32 = 26.0;
/// Room between the name, the ring and the value of a tile.
const TILE_GAP: f32 = 3.0;

/// One value in its tile, like the small tiles of the overlay, in any size of the tile: the symbol in its ring, the
/// value large below it and never cut with "…" (the short value or smaller writing where the whole one does not fit),
/// the title above them ([`title_galley`]). A tile too low for ring and value one above the other has the ring left
/// of the value, or the value alone; only a tile too low for title and value together leaves the title to the hover.
/// The tile of a warning lamp carries its short title larger, its ring and symbol in the colour of its state, and
/// says on hover what it is.
pub(crate) fn value_tile(ui: &mut Ui, scheme: &Scheme, entry: &Entry, state: &State, now: Instant, limits: &Limits) {
    reading_tile(ui, scheme, entry, state.read(entry, now), limits);
}

/// A tile of [`value_tile`] for `reading` itself, `None` while the game sends nothing.
pub fn reading_tile(ui: &mut Ui, scheme: &Scheme, entry: &Entry, reading: Option<Reading>, limits: &Limits) {
    if entry.source == catalog::Source::Lamps {
        lamp_tile(ui, scheme, entry, reading);
        return;
    }
    // A wide tile of the landing aid has room for the height and the sink speed beside the time.
    let lang = versekit_core::language::current();
    if let Some(reading) = &reading
        && let Some(lines) = catalog::landing_lines(lang, entry, reading)
        && ui.available_width() >= WIDE * ui.available_height()
        && landing_tile(ui, scheme, entry, reading, &lines, limits)
    {
        return;
    }
    let name = entry.name();
    let whole = reading.as_ref().map_or_else(|| "–".to_string(), |r| catalog::shown(entry, r));
    let short = reading.as_ref().map_or_else(|| "–".to_string(), |r| short_value(entry, r));
    // A path of names (the location) writes its place alone; the whole path stands on hover.
    let (whole_main, short_main) = match reading.as_ref().and_then(|r| catalog::place_of(entry, r)) {
        Some(place) => (place.clone(), place),
        None => (whole.clone(), short),
    };
    let is_text = matches!(reading, Some(Reading::Text(_)));
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let font_of = |style: &egui::TextStyle| style.resolve(ui.style());
    let galley = |text: &str, style: egui::TextStyle, tint: Color| {
        ui.painter().layout_no_wrap(text.to_string(), font_of(&style), color(tint))
    };
    let small_row = ui.text_style_height(&egui::TextStyle::Small);
    let unchecked = (!entry.checked).then(|| icons::image("circle-question-mark", scheme.sub, 12.0)).flatten();
    let mark_room = if unchecked.is_some() { 16.0 } else { 0.0 };
    let title_tint = if entry.is_lamp() { scheme.fg } else { scheme.sub };
    let title_width = rect.width() - mark_room;
    let title_font = if entry.is_lamp() {
        lamp_title_font(ui, title_tint, title_width)
    } else {
        egui::TextStyle::Small.resolve(ui.style())
    };
    let named = title_galley(ui, &entry.title(), &title_font, title_tint, title_width);
    let name_height = named.size().y + TILE_GAP;
    // The value: large where it fits, the short one or smaller writing where not.
    let tries = [
        (&whole_main, egui::TextStyle::Heading),
        (&short_main, egui::TextStyle::Heading),
        (&whole_main, egui::TextStyle::Body),
        (&short_main, egui::TextStyle::Body),
    ];
    let one_row =
        tries.iter().map(|(text, style)| galley(text, style.clone(), scheme.fg)).find(|g| g.size().x <= rect.width());
    let value = one_row.unwrap_or_else(|| {
        // A value that fits no row of the usual writing: a text in two rows of it, else in two rows of the small
        // writing (one row where the tile is too low for two); a number in one row of the small writing. What still
        // does not fit ends in "…".
        let rows_in = |text: &str, style: egui::TextStyle, rows: usize| {
            crate::text_fit::in_rows(ui.painter(), text, font_of(&style), color(scheme.fg), rect.width(), rows)
        };
        if !is_text {
            return rows_in(&short_main, egui::TextStyle::Small, 1);
        }
        let usual = rows_in(&whole_main, egui::TextStyle::Body, 2);
        if !usual.elided && usual.size().y <= rect.height() {
            return usual;
        }
        rows_in(&whole_main, egui::TextStyle::Small, if rect.height() >= 2.0 * small_row { 2 } else { 1 })
    });
    // The title stays while it and the value fit one above the other; the ring takes what the two leave.
    let with_name = name_height + value.size().y <= rect.height();
    let name_height = if with_name { name_height } else { 0.0 };
    let ring_size = (rect.height() - value.size().y - name_height - TILE_GAP * 2.0).min(rect.width()).min(RING_MOST);
    let gauge = gauge_of(entry, reading.as_ref(), limits);
    let tint = symbol_colour(scheme, gauge);
    let draw_name = |top: f32| {
        let middle = rect.center().x - mark_room / 2.0;
        ui.painter().galley(pos2(middle, top), named.clone(), color(title_tint));
        if let Some(mark) = &unchecked {
            let at = egui::Rect::from_min_size(pos2(middle + named.size().x / 2.0 + 4.0, top), vec2(12.0, 12.0));
            mark.paint_at(ui, at);
        }
    };
    let draw_ring = |center: egui::Pos2, across: f32| {
        let radius = (across / 2.0 - RING_REACH).max(4.0);
        ring_or_rose(ui, scheme, entry, reading.as_ref(), center, radius, gauge);
        let symbol = (across * 0.42).clamp(12.0, 32.0);
        if let Some(icon) = icons::image(catalog::icon_of(entry, reading.as_ref()), tint, symbol) {
            icon.paint_at(ui, egui::Rect::from_center_size(center, vec2(symbol, symbol)));
        }
    };
    if ring_size >= RING_LEAST {
        // Name, ring, value one below the other, together in the middle of the tile.
        let total = name_height + ring_size + TILE_GAP + value.size().y;
        let mut top = rect.center().y - total / 2.0;
        if with_name {
            draw_name(top);
            top += name_height;
        }
        draw_ring(pos2(rect.center().x, top + ring_size / 2.0), ring_size);
        top += ring_size + TILE_GAP;
        ui.painter().galley(pos2(rect.center().x - value.size().x / 2.0, top), value.clone(), color(scheme.fg));
    } else {
        // Low: below the title the ring left of the value where both fit, else the value alone.
        let ring_size = RING_LEAST.min(rect.height() - name_height);
        let row = ring_size.max(value.size().y);
        let top = rect.center().y - (name_height + row) / 2.0;
        if with_name {
            draw_name(top);
        }
        let middle = top + name_height + row / 2.0;
        let total = ring_size + 4.0 + value.size().x;
        if total <= rect.width() && ring_size >= RING_LEAST {
            let left = rect.center().x - total / 2.0;
            draw_ring(pos2(left + ring_size / 2.0, middle), ring_size);
            let at = pos2(left + ring_size + 4.0, middle - value.size().y / 2.0);
            ui.painter().galley(at, value.clone(), color(scheme.fg));
        } else {
            let at = pos2(rect.center().x - value.size().x / 2.0, middle - value.size().y / 2.0);
            ui.painter().galley(at, value.clone(), color(scheme.fg));
        }
    }
    let mut said = format!("{name}: {whole}");
    if entry.is_lamp() {
        let lang = versekit_core::language::current();
        let word = reading.as_ref().map_or_else(|| whole.clone(), |r| catalog::said_in(lang, entry, r));
        said = format!("{}: {word}\n{}", entry.title(), t(&entry.help_key()));
    }
    if let Some(full) = reading.as_ref().and_then(|r| catalog::whole_text(entry, r)) {
        said = format!("{said}\n{full}");
    }
    if unchecked.is_some() {
        said = format!("{said}\n{}", t("tm_ungeprueft"));
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{name}: {whole}")));
    response.on_hover_text(&said);
}

/// From this many times its height a tile counts as wide.
const WIDE: f32 = 1.5;

/// The wide tile of the landing aid: the title, below it the ring and beside the ring the time to the ground, the
/// height and the sink speed. `false`, with nothing drawn, where the three lines do not fit.
fn landing_tile(
    ui: &mut Ui,
    scheme: &Scheme,
    entry: &Entry,
    reading: &Reading,
    lines: &[String; 3],
    limits: &Limits,
) -> bool {
    let room = ui.available_size();
    let body = egui::TextStyle::Body.resolve(ui.style());
    let small = egui::TextStyle::Small.resolve(ui.style());
    let shaped = |text: &str, font: &egui::FontId, tint: Color| {
        ui.painter().layout_no_wrap(text.to_string(), font.clone(), color(tint))
    };
    let title = shaped(&entry.title(), &small, scheme.sub);
    let rows = [
        shaped(&lines[0], &body, scheme.fg),
        shaped(&lines[1], &small, scheme.sub),
        shaped(&lines[2], &small, scheme.sub),
    ];
    let wide = rows.iter().map(|row| row.size().x).fold(0.0, f32::max);
    let high: f32 = rows.iter().map(|row| row.size().y).sum();
    let left = room.y - title.size().y - TILE_GAP;
    let ring = left.min(RING_MOST).min(room.x - wide - GAP);
    if high > left || ring < RING_LEAST {
        return false;
    }
    let (rect, response) = ui.allocate_exact_size(room, Sense::hover());
    let top = rect.center().y - (title.size().y + TILE_GAP + ring.max(high)) / 2.0;
    ui.painter().galley(pos2(rect.center().x - title.size().x / 2.0, top), title.clone(), color(scheme.sub));
    let middle = top + title.size().y + TILE_GAP + ring.max(high) / 2.0;
    let start = rect.center().x - (ring + GAP + wide) / 2.0;
    let center = pos2(start + ring / 2.0, middle);
    let gauge = gauge_of(entry, Some(reading), limits);
    ring_or_rose(ui, scheme, entry, Some(reading), center, (ring / 2.0 - RING_REACH).max(4.0), gauge);
    let symbol = (ring * 0.42).clamp(12.0, 32.0);
    if let Some(icon) = icons::image(catalog::icon_of(entry, Some(reading)), symbol_colour(scheme, gauge), symbol) {
        icon.paint_at(ui, egui::Rect::from_center_size(center, vec2(symbol, symbol)));
    }
    let mut at = pos2(start + ring + GAP, middle - high / 2.0);
    for row in rows {
        let step = row.size().y;
        ui.painter().galley(at, row, color(scheme.fg));
        at.y += step;
    }
    let name = entry.name();
    let said = format!("{name}: {}", lines.join(" · "));
    let labeled = said.clone();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, labeled.clone()));
    let said = if entry.checked { said } else { format!("{said}\n{}", t("tm_ungeprueft")) };
    response.on_hover_text(said);
    true
}

/// Half a cell of a board `width` wide, with half the room between cells: the step the card snaps to, across and
/// down alike (the cells are square).
fn card_units(width: f32) -> (f32, f32) {
    let columns = tiles::square_columns(width, CELL);
    let cell = (width - GAP * (columns - 1) as f32) / columns as f32;
    ((cell + GAP) / 2.0, (cell + GAP) / 2.0)
}

/// The size of a card of `across` and `down` halves on a board `width` wide: two halves are one cell, and never wider
/// than the board.
fn card_size_of((across, down): (u8, u8), width: f32) -> egui::Vec2 {
    let (step_across, step_down) = card_units(width);
    vec2((f32::from(across) * step_across - GAP).min(width), f32::from(down) * step_down - GAP)
}

/// The size of the biometrics card on a board `width` wide.
fn card_size(card: &Card, width: f32) -> egui::Vec2 {
    card_size_of((card.width_halves, card.height_halves), width)
}

/// The size of the card whose top left is at `min` when its bottom right corner is dragged to `pointer`, in the
/// steps of [`biometrics::WIDTHS`] and [`biometrics::HEIGHTS`].
fn snapped_card(min: egui::Pos2, pointer: egui::Pos2, width: f32) -> (u8, u8) {
    let (across, down) = card_units(width);
    let steps = |distance: f32, unit: f32, range: std::ops::RangeInclusive<u8>| {
        ((distance + GAP) / unit).round().clamp(f32::from(*range.start()), f32::from(*range.end())) as u8
    };
    (steps(pointer.x - min.x, across, biometrics::WIDTHS), steps(pointer.y - min.y, down, biometrics::HEIGHTS))
}

/// The size of the card in tiles and rows, for the name a screen reader says: "1 × 2", "0.5 × 0.5".
fn card_size_name(card: &Card) -> String {
    let tiles = f32::from(card.width_halves) / 2.0;
    let rows = f32::from(card.height_halves) / 2.0;
    let shown =
        |n: f32| if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n:.2}").trim_end_matches('0').to_string() };
    format!("{} × {}", shown(tiles), shown(rows))
}

/// Every value the preset does not show, by group, each a small tile that adds it.
fn hidden_values(ui: &mut Ui, scheme: &Scheme, preset: &mut board::Preset) {
    let mut add: Option<&'static str> = None;
    let height = mini_height(ui);
    for group in Group::ALL {
        let entries: Vec<&Entry> = catalog::of_group(group).filter(|e| !preset.contains(e.key)).collect();
        if entries.is_empty() {
            continue;
        }
        ui.label(RichText::new(t(group.text_key())).small().color(color(scheme.sub)));
        ui.horizontal_wrapped(|row| {
            for entry in entries {
                if mini_tile(row, scheme, entry, height).clicked() {
                    add = Some(entry.key);
                }
            }
        });
    }
    if let Some(key) = add {
        preset.show(key);
    }
}

/// Room between the symbol, the name and the edge of a small tile.
const MINI_PAD: f32 = 6.0;
/// The symbol of a small tile.
const MINI_ICON: f32 = 16.0;

/// The height of a small tile: two lines, the name above the example.
fn mini_height(ui: &Ui) -> f32 {
    let lines = ui.text_style_height(&egui::TextStyle::Small) + ui.text_style_height(&egui::TextStyle::Body);
    lines + MINI_PAD * 2.0 + 2.0
}

/// What a small tile says on hover: the name, what the value shows, an example and whether LIVE sends it.
fn mini_help(entry: &Entry, example: &str) -> String {
    format!(
        "{}\n{}\n{}\n{}",
        entry.name(),
        t(&entry.help_key()),
        tf("tm_beispiel", &[("0", Arg::from(example.to_string()))]),
        t(entry.live().text_key())
    )
}

/// A value of the catalogue the preset does not show, as a small tile: its symbol, its name and an example reading;
/// a click is the answer. A value LIVE does not send (yet) stands dimmer.
fn mini_tile(ui: &mut Ui, scheme: &Scheme, entry: &Entry, height: f32) -> egui::Response {
    let name = entry.name();
    let example = short_value(entry, &catalog::usual(entry));
    let waits = entry.live() != catalog::Live::Sends;
    let small = egui::TextStyle::Small.resolve(ui.style());
    let body = egui::TextStyle::Body.resolve(ui.style());
    let named = ui.painter().layout_no_wrap(name.clone(), small, egui::Color32::PLACEHOLDER);
    let valued = ui.painter().layout_no_wrap(example.clone(), body, egui::Color32::PLACEHOLDER);
    // As wide as the longer of the two lines asks.
    let width = MINI_PAD * 3.0 + MINI_ICON + named.size().x.max(valued.size().x);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
    let radius = crate::box_radius(scheme);
    let lit = response.hovered() || response.has_focus();
    let (fill, edge) = if lit { (scheme.hover, scheme.accent) } else { (scheme.surface, scheme.line) };
    ui.painter().rect(rect, radius, color(fill), Stroke::new(1.0, color(edge)), egui::StrokeKind::Inside);
    let tint = |own: Color| if waits { own.mix(fill, 0.45) } else { own };
    let inner = rect.shrink(MINI_PAD);
    let usual = catalog::usual(entry);
    if let Some(icon) = icons::image(catalog::icon_of(entry, Some(&usual)), tint(scheme.accent), MINI_ICON) {
        icon.paint_at(ui, egui::Rect::from_min_size(inner.min, vec2(MINI_ICON, MINI_ICON)));
    }
    let left = inner.min.x + MINI_ICON + MINI_PAD;
    ui.painter().galley(pos2(left, inner.min.y), named, color(tint(scheme.sub)));
    let value_at = pos2(left, inner.max.y - valued.size().y);
    ui.painter().galley(value_at, valued, color(tint(scheme.fg)));
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(mini_help(entry, &example))
}

/// The dashboard of the overlay: the presets that show there, the chosen one (`tab`, the first one shown where it
/// is not among them) with its values as small tiles (without the values the game does not send, while the board
/// leaves those out); while no telemetry comes, the state of the link and every tile of the preset with "–", so the
/// player sees the board waiting; `names` writes the name of each value on its tile.
pub fn dashboard_of(
    board: &Board,
    tab: usize,
    state: &State,
    link: Link,
    now: Instant,
    limits: &Limits,
    names: bool,
) -> crate::overlay::Dashboard {
    let presets: Vec<(usize, String)> = board.in_overlay().into_iter().map(|(i, p)| (i, p.title())).collect();
    let chosen = if presets.iter().any(|(i, _)| *i == tab) { tab } else { presets.first().map_or(0, |(i, _)| *i) };
    let waiting = (link != Link::Reading).then(|| t(link.text_key()));
    let tiles = match board.presets.get(chosen) {
        Some(preset) => preset
            .tiles
            .iter()
            .filter(|tile| waiting.is_some() || board::stands(tile, state, now, limits, board.hide_empty))
            .filter_map(board::Tile::entry)
            .map(|entry| {
                let reading = if waiting.is_some() { None } else { state.read(entry, now) };
                // A path of names shows its place alone, the tile takes the forms of it that fit; the whole path
                // stands on hover.
                let place = reading.as_ref().and_then(|r| catalog::place_of(entry, r));
                crate::overlay::DashTile {
                    icon: catalog::icon_of(entry, reading.as_ref()),
                    name: entry.title(),
                    value: place
                        .clone()
                        .or_else(|| reading.as_ref().map(|r| short_value(entry, r)))
                        .unwrap_or_else(|| "–".to_string()),
                    gauge: gauge_of(entry, reading.as_ref(), limits),
                    lamps: (entry.source == catalog::Source::Lamps).then(|| lamp_states_of(reading.as_ref())),
                    row: reading.as_ref().and_then(|r| catalog::row_text(entry, r)),
                    // A warning lamp says on hover what it is, which its short title alone would not, and that it
                    // flashes.
                    whole: entry.is_lamp().then(|| lamp_meaning(entry, reading.as_ref())).or_else(|| {
                        reading.as_ref().and_then(|r| {
                            place.as_ref().map(|_| catalog::shown(entry, r)).or_else(|| catalog::whole_text(entry, r))
                        })
                    }),
                    text: matches!(reading, Some(Reading::Text(_))),
                }
            })
            .collect(),
        None => Vec::new(),
    };
    // A preset whose tiles all wait for their moment says so instead of claiming that it has none.
    let idle = tiles.is_empty()
        && board.presets.get(chosen).is_some_and(|p| p.tiles.iter().any(|tile| tile.when != board::When::Always));
    let waiting = waiting.or_else(|| idle.then(|| t("tm_leer_bedarf")));
    crate::overlay::Dashboard { presets, chosen, tiles, waiting, names, rows: false }
}

/// A value short enough for a small tile, in the language of this thread.
pub fn short_value(entry: &Entry, reading: &Reading) -> String {
    catalog::short_in(versekit_core::language::current(), entry, reading)
}
#[cfg(test)]
mod tests;
#[cfg(test)]
mod warning_pictures;
