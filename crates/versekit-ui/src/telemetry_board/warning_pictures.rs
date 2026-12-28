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

//! The tiles of the warning lamps as pictures, in every state, two sizes, both languages and two schemes: kept where
//! `VERSEKIT_PICTURES` names a folder.

use versekit_core::language::{Choice, set_thread_language};

use super::*;
use crate::test_picture::{dark_and_light, frame, keep};

/// The states of a lamp in the rows of a picture: well, small warning, large warning, off.
const STATES: [&str; 4] = ["tm_c_normal", "tm_c_klein_an", "tm_c_gross_an", "tm_c_aus"];

#[test]
fn the_warning_tiles_in_pictures() {
    let _guard = crate::language_lock();
    for (scheme, tone) in dark_and_light().into_iter().zip(["dunkel", "hell"]) {
        for (choice, lang) in [(Choice::De, "de"), (Choice::En, "en")] {
            set_thread_language(choice);
            for (cell, size) in [(170.0_f32, "gross"), (112.0, "klein")] {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                // Eleven across: the ten lamps and, at the end, the shields in per cent and the board of the lamps.
                let area = egui::vec2(cell * 11.0 + 120.0, cell * 4.0 + 50.0);
                let image = frame(&ctx, scheme, area, 1.0, |ui| {
                    for (row, state) in STATES.into_iter().enumerate() {
                        ui.horizontal_top(|line| {
                            let mut tile = |key: &str, reading: Reading| {
                                let entry = catalog::entry(key).expect("in the catalogue");
                                let (rect, _) = line.allocate_exact_size(egui::Vec2::splat(cell), Sense::hover());
                                let edge = Stroke::new(1.0, color(scheme.line));
                                line.painter().rect_stroke(rect, 6.0, edge, egui::StrokeKind::Inside);
                                let mut inner = line.new_child(egui::UiBuilder::new().max_rect(rect.shrink(6.0)));
                                reading_tile(&mut inner, scheme, entry, Some(reading), &Limits::default());
                            };
                            for key in catalog::LAMPS {
                                tile(key, Reading::Choice(state));
                            }
                            if row == 0 {
                                tile("schilde", Reading::Number(1.0));
                            } else {
                                let codes = ["1411221111", "5416234116", "0000000000"][row - 1];
                                tile("warn_tafel", Reading::Text(codes.to_string()));
                            }
                        });
                    }
                });
                let ground = image.get_pixel(0, 0).0;
                assert!(image.pixels().filter(|p| p.0 != ground).count() > 5_000, "the tiles are drawn");
                if let Some(path) = keep(&image, &format!("kacheln-{tone}-{lang}-{size}.png")) {
                    eprintln!("picture: {}", path.display());
                }
            }
        }
    }
    set_thread_language(Choice::De);
}
