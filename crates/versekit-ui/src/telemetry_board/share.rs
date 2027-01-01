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

//! The part of the settings of the dashboard that handles single tiles and whole presets: when each tile appears,
//! and a preset as a file to hand on. A file is shown before it is added, and it is always added as a new preset.

use std::path::Path;

use egui::{RichText, Ui, vec2};
use versekit_core::jsonio::{self, Newline};
use versekit_core::language::{Arg, t, tf};
use versekit_core::telemetry::board::{self, Preset, When};
use versekit_core::telemetry::preset_file::{self, Opened};
use versekit_core::theme::Scheme;

use super::TelemetryBoard;
use crate::file_dialog::{self, Pending};
use crate::layout::GAP;
use crate::widgets::{self, ButtonKind};
use crate::{color, icons};

/// The ending the file dialogs offer.
const FILES: file_dialog::Filters<'static> = &[("JSON", &["json"])];

/// The saving or opening that is under way.
#[derive(Default)]
pub(super) struct Share {
    pub(super) saving: Option<(Preset, Pending)>,
    pub(super) opening: Option<Pending>,
    /// The preset of the file just opened, until it is added or turned down.
    pub(super) offered: Option<Opened>,
    /// The name of that file, without its folder.
    pub(super) from: String,
    /// What happened last, and whether it is a fault.
    pub(super) said: Option<(String, bool)>,
}

#[derive(Clone, Copy)]
pub(super) enum File {
    Save,
    Open,
}

/// The two buttons beside the reset of a preset.
pub(super) fn buttons(row: &mut Ui, scheme: &Scheme) -> Option<File> {
    let mut asked = None;
    for (file, key, hint, icon) in [
        (File::Save, "tm_datei_speichern", "tm_datei_speichern_h", "save"),
        (File::Open, "tm_datei_oeffnen", "tm_datei_oeffnen_h", "folder-open"),
    ] {
        let text = t(key);
        let button = widgets::Button::new(&text, ButtonKind::Normal, scheme).icon(icon);
        if row.add(button).on_hover_text(t(hint)).clicked() {
            asked = Some(file);
        }
    }
    asked
}

impl TelemetryBoard {
    pub(super) fn ask_file(&mut self, ctx: &egui::Context, file: File) {
        self.share.said = None;
        match file {
            File::Save => {
                let Some(preset) = self.board.presets.get(self.chosen) else { return };
                let name = preset_file::file_name(preset);
                let pending = file_dialog::save_file(ctx, &t("tm_datei_speichern"), FILES, None, &name);
                self.share.saving = Some((preset.clone(), pending));
            }
            File::Open => {
                self.share.opening = Some(file_dialog::open_file(ctx, &t("tm_datei_oeffnen"), FILES, None));
            }
        }
    }

    /// The answers of open file dialogs: the preset is written to the file picked, or the file picked is read.
    pub(super) fn take_files(&mut self) {
        if let Some((preset, pending)) = &self.share.saving
            && let Some(answer) = pending.take()
        {
            let text = preset_file::to_text(preset);
            self.share.saving = None;
            let Some(target) = answer else { return };
            self.share.said = Some(match jsonio::write_text_atomic(&target, &text, Newline::Native) {
                Ok(()) => (t("tm_datei_gespeichert"), false),
                Err(e) => {
                    versekit_core::errors::record("telemetry_board.preset_file", &e);
                    (t("tm_datei_schreibfehler"), true)
                }
            });
        }
        if let Some(pending) = &self.share.opening
            && let Some(answer) = pending.take()
        {
            self.share.opening = None;
            let Some(path) = answer else { return };
            match preset_file::open(Path::new(&path)) {
                Ok(opened) => {
                    let name = Path::new(&path).file_name().unwrap_or_default();
                    self.share.from = name.to_string_lossy().into_owned();
                    self.share.offered = Some(opened);
                }
                Err(why) => self.share.said = Some((t(why.text_key()), true)),
            }
        }
    }

    pub(super) fn share_said(&mut self, ui: &mut Ui, scheme: &Scheme) {
        let Some((said, fault)) = &self.share.said else { return };
        let tone = if *fault { scheme.red } else { scheme.sub };
        ui.add(egui::Label::new(RichText::new(said).color(color(tone))).wrap());
    }

    /// What the file holds, before anything is added.
    pub(super) fn offered_dialog(&mut self, ctx: &egui::Context, scheme: &Scheme) {
        let Some(opened) = self.share.offered.clone() else { return };
        let full = self.board.presets.len() >= board::MOST;
        let ((add, cancel), closed) = widgets::dialog(ctx, scheme, "preset-datei", |d| {
            let title = tf("tm_datei_dazu", &[("0", Arg::from(opened.preset.name.as_str()))]);
            widgets::heading(d, scheme, &title);
            let count = opened.preset.tiles.len();
            let from = Arg::from(self.share.from.as_str());
            let holds = match count {
                1 => tf("tm_datei_wert", &[("1", from)]),
                _ => tf("tm_datei_werte", &[("0", Arg::from(count as i64)), ("1", from)]),
            };
            d.add(egui::Label::new(RichText::new(holds).color(color(scheme.sub))).wrap());
            let area = egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]);
            widgets::scroll_area(d, scheme, area, |list| {
                for tile in &opened.preset.tiles {
                    let Some(entry) = tile.entry() else { continue };
                    list.horizontal_wrapped(|row| {
                        if let Some(image) =
                            icons::image(versekit_core::telemetry::catalog::icon(entry), scheme.sub, 14.0)
                        {
                            row.add(image);
                        }
                        row.label(entry.name());
                        row.label(RichText::new(t(tile.when.text_key())).small().color(color(scheme.sub)));
                    });
                }
                if opened.preset.tiles.is_empty() {
                    list.label(t("tm_datei_leer"));
                }
            });
            if !opened.skipped.is_empty() {
                let named = tf("tm_datei_unbekannt", &[("0", Arg::from(opened.skipped.join(", ")))]);
                d.add(egui::Label::new(RichText::new(named).color(color(scheme.yellow))).wrap());
            }
            d.add(egui::Label::new(RichText::new(t("tm_datei_neu")).color(color(scheme.sub))).wrap());
            d.add_space(GAP);
            d.horizontal_wrapped(|row| {
                let reason = tf("tm_datei_voll", &[("0", Arg::from(board::MOST as i64))]);
                let text = t("tm_datei_hinzufuegen");
                let button = widgets::Button::new(&text, ButtonKind::Strong, scheme).icon("plus");
                let button = if full { button.blocked(Some(&reason)) } else { button };
                let add = row.add(button).clicked() && !full;
                let text = t("abbrechen");
                let cancel = row.add(widgets::Button::new(&text, ButtonKind::Normal, scheme)).clicked();
                (add, cancel)
            })
            .inner
        });
        if add {
            if let Some(at) = self.board.add(opened.preset) {
                self.chosen = at;
            }
            self.share.offered = None;
        } else if cancel || closed {
            self.share.offered = None;
        }
    }

    /// A line for each tile of the chosen preset: when it appears.
    pub(super) fn when_card(&mut self, ui: &mut Ui, scheme: &Scheme) {
        let Some(preset) = self.board.presets.get_mut(self.chosen) else { return };
        if preset.tiles.is_empty() {
            return;
        }
        widgets::card(ui, scheme, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t("tm_wann")).strong());
            ui.add(egui::Label::new(RichText::new(t("tm_wann_h")).small().color(color(scheme.sub))).wrap());
            let name_width = ui.text_style_height(&egui::TextStyle::Body) * 14.0;
            // As wide as the longest choice, so that the fields stand in one line and no word is cut.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let widest = When::ALL
                .iter()
                .map(|when| ui.painter().layout_no_wrap(t(when.text_key()), font.clone(), color(scheme.fg)).size().x)
                .fold(0.0_f32, f32::max)
                + ui.spacing().icon_width
                + 3.0 * ui.spacing().button_padding.x;
            for tile in &mut preset.tiles {
                let Some(entry) = tile.entry() else { continue };
                ui.horizontal_wrapped(|row| {
                    let height = row.spacing().interact_size.y;
                    let room = vec2(name_width.min(row.available_width()), height);
                    let left = egui::Layout::left_to_right(egui::Align::Center);
                    row.allocate_ui_with_layout(room, left, |name| {
                        name.set_min_width(room.x);
                        name.add(egui::Label::new(entry.name()).truncate());
                    });
                    let picked = t(tile.when.text_key());
                    let combo = egui::ComboBox::from_id_salt(("tm-wann", &tile.key))
                        .selected_text(picked.as_str())
                        .width(widest)
                        .show_ui(row, |list| {
                            for when in When::choices(entry) {
                                let hint = t(&format!("{}_h", when.text_key()));
                                list.selectable_value(&mut tile.when, when, t(when.text_key())).on_hover_text(hint);
                            }
                        });
                    crate::widgets::name_combo(&combo.response, &entry.name(), &picked);
                });
            }
        });
        ui.add_space(GAP);
    }
}
