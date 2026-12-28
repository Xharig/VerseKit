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

//! Text laid out in a box of a given width: in at most some rows, and what does not fit ends in "…" instead of
//! running out of the box. The one way the values of the tiles of the overview and of the overlay are fitted.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, FontId, Galley, Painter};
use versekit_core::text::middle_cut;

/// `text` in at most `rows` rows, none wider than `width`; what does not fit ends in "…" ([`Galley::elided`]).
pub(crate) fn in_rows(
    painter: &Painter,
    text: &str,
    font: FontId,
    tint: Color32,
    width: f32,
    rows: usize,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, tint, width);
    job.wrap = TextWrapping {
        max_width: width,
        max_rows: rows.max(1),
        break_anywhere: rows <= 1,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

/// Like [`in_rows`], each row centred: the galley is painted at the middle of its box.
pub(crate) fn in_rows_centred(
    painter: &Painter,
    text: &str,
    font: FontId,
    tint: Color32,
    width: f32,
    rows: usize,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, tint, width);
    job.halign = egui::Align::Center;
    job.wrap = TextWrapping {
        max_width: width,
        max_rows: rows.max(1),
        break_anywhere: rows <= 1,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

/// The first of `forms` (longest first) that stands in one row of at most `width`, else the last one cut in the
/// middle ([`middle_cut`]) until it does.
pub(crate) fn fit_forms(painter: &Painter, forms: &[String], font: FontId, tint: Color32, width: f32) -> Arc<Galley> {
    let lay = |text: &str| painter.layout_no_wrap(text.to_string(), font.clone(), tint);
    if let Some(form) = forms.iter().find(|form| lay(form).size().x <= width) {
        return lay(form);
    }
    let shortest = forms.last().map_or("", String::as_str);
    lay(&middle_cut(shortest, &|text| lay(text).size().x <= width))
}
