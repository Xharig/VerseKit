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

//! The open-source libraries of the program on the page „Danke & Lizenzen“: a card with their number, and a window
//! over the page with the whole list and the licence texts (`versekit_licences`).

use std::sync::LazyLock;

use egui::{RichText, Ui};
use versekit_core::language::{Arg, t, tf};
use versekit_core::theme::Scheme;

use crate::color;
use crate::widgets::{self, ButtonKind};

/// The widest and the highest the list gets.
const WIDTH: f32 = 860.0;
const HEIGHT: f32 = 620.0;
/// What the window leaves free of the page: at the sides, and above and below with its head and its button.
const BESIDE: f32 = 60.0;
const ABOVE: f32 = 190.0;

static LINES: LazyLock<Vec<&'static str>> = LazyLock::new(|| versekit_licences::TEXT.lines().collect());

/// The card. True when the list is asked for.
pub fn card(ui: &mut Ui, scheme: &Scheme) -> bool {
    widgets::card(ui, scheme, |ui| {
        ui.set_width(ui.available_width());
        widgets::card_title(ui, scheme, &t("s_ub_biblio"));
        let text = tf("s_ub_biblio_h", &[("0", Arg::from(versekit_licences::LIBRARIES.to_string()))]);
        ui.add(egui::Label::new(RichText::new(text).small().color(color(scheme.sub))).wrap());
        ui.add_space(4.0);
        let word = t("s_ub_biblio_zeigen");
        ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("scroll-text")).clicked()
    })
    .inner
}

/// The window with the list; only the lines in sight are drawn. True when it is to close.
pub fn window(ctx: &egui::Context, scheme: &Scheme) -> bool {
    let room = ctx.content_rect().size();
    let width = (room.x - BESIDE).clamp(200.0, WIDTH);
    let height = (room.y - ABOVE).clamp(120.0, HEIGHT);
    let (clicked, beside) = widgets::dialog_wide(ctx, scheme, "lizenztexte", width, |ui| {
        widgets::heading(ui, scheme, &t("s_ub_biblio"));
        ui.add_space(4.0);
        let line_height = ui.text_style_height(&egui::TextStyle::Monospace);
        let area = egui::ScrollArea::both()
            .id_salt("lizenztexte-liste")
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false]);
        widgets::scroll_viewport(ui, scheme, area, |ui, viewport| {
            ui.set_min_height(LINES.len() as f32 * line_height);
            let origin = ui.min_rect().min;
            let first = (viewport.min.y / line_height).max(0.0) as usize;
            let count = (viewport.height() / line_height) as usize + 2;
            for (at, line) in LINES.iter().enumerate().skip(first).take(count) {
                let font = egui::TextStyle::Monospace.resolve(ui.style());
                let galley = ui.painter().layout_no_wrap((*line).to_string(), font, color(scheme.fg));
                let place = origin + egui::vec2(0.0, at as f32 * line_height);
                ui.put(egui::Rect::from_min_size(place, galley.size()), egui::Label::new(galley));
            }
        });
        ui.add_space(8.0);
        let word = t("s_fk_schliessen");
        ui.add(widgets::Button::new(&word, ButtonKind::Strong, scheme)).clicked()
    });
    clicked || beside
}

#[cfg(test)]
mod tests {
    use versekit_core::language::{Choice, set_thread_language};

    use super::*;
    use crate::test_picture::{dark_and_light, frame, keep};

    /// The number on the card is the number of libraries the list names.
    #[test]
    fn the_card_names_the_number_of_the_list() {
        let named = LINES.iter().take_while(|line| !line.starts_with("====")).filter(|line| line.contains(" | Text "));
        assert_eq!(named.count(), versekit_licences::LIBRARIES);
    }

    /// The card and the window with the list in both languages; the window fits a small one too.
    #[test]
    fn the_card_and_the_list_in_pictures() {
        let _language = crate::language_lock();
        for language in [Choice::De, Choice::En] {
            set_thread_language(language);
            for scheme in dark_and_light() {
                for (name, size, open) in [
                    ("karte", egui::vec2(700.0, 160.0), false),
                    ("liste", egui::vec2(1100.0, 700.0), true),
                    ("liste-klein", egui::vec2(480.0, 420.0), true),
                ] {
                    let ctx = egui::Context::default();
                    crate::install(&ctx);
                    crate::apply(&ctx, scheme);
                    ctx.all_styles_mut(|style| style.animation_time = 0.0);
                    let image = frame(&ctx, scheme, size, 1.0, |ui| {
                        assert!(!card(ui, scheme), "nothing was clicked");
                        if open {
                            assert!(!window(ui.ctx(), scheme), "it stays open");
                        }
                    });
                    let area = ctx.memory(|m| m.area_rect(egui::Id::unique("lizenztexte")));
                    assert_eq!(area.is_some(), open, "{name}");
                    let whole = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
                    assert!(area.is_none_or(|area| whole.contains_rect(area)), "{name}: {area:?}");
                    if let Some(path) = keep(&image, &format!("lizenzen-{name}-{language:?}-{}.png", scheme.id)) {
                        eprintln!("picture: {}", path.display());
                    }
                }
            }
        }
    }
}
