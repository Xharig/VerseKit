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

//! What every long list has: its search, filters and column heads stay at the top while the list scrolls
//! ([`pinned_head`]), and after one view of scrolling a button at the bottom right leads back to the top
//! ([`to_top`], part of [`crate::widgets::scroll_area`]).

use std::cell::Cell;

use egui::emath::GuiRounding;
use egui::scroll_area::ScrollAreaOutput;
use egui::{Align2, CursorIcon, Id, Layout, Rect, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, pos2, vec2};
use versekit_core::language::t;
use versekit_core::theme::{Color, IconTint, Scheme};

use crate::color;

/// The side of the round button back to the top.
pub const TOP_BUTTON: f32 = 32.0;
/// Its distance from the lower and the right edge of the view.
const TOP_GAP: f32 = 8.0;
/// The room a long area keeps below its last row, so the button never lies on it.
pub const FOOT_ROOM: f32 = TOP_BUTTON + TOP_GAP;
/// A view lower than this gets no button: it would hide too much of a small box.
const TOP_LEAST_VIEW: f32 = 160.0;
/// The share of a view a head may take and still stay; a taller one scrolls with the page.
pub const HEAD_SHARE: f32 = 0.4;

/// The scroll view being drawn, as far as heads and jumps have to know it.
#[derive(Clone, Copy)]
struct View {
    height: f32,
    /// How much of the view the heads above the list cover.
    covered: f32,
}

thread_local! {
    static VIEW: Cell<Option<View>> = const { Cell::new(None) };
}

/// Runs the content of a scroll area: it knows its view, and no head of an area around it covers it.
pub fn in_view<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let clip = ui.clip_rect();
    let before = VIEW.replace(Some(View { height: clip.height(), covered: 0.0 }));
    #[cfg(test)]
    probe::enter_scroll();
    let added = add(ui);
    #[cfg(test)]
    probe::leave_scroll();
    VIEW.set(before);
    added
}

/// How much of the view being drawn the heads that stay cover, from its top down. A jump to an element keeps
/// that much room above it.
pub fn covered() -> f32 {
    VIEW.get().map_or(0.0, |view| view.covered)
}

/// The room below content `content` high in a view `view` high: [`FOOT_ROOM`] where the button can show
/// at all, none elsewhere.
pub fn foot_room(content: f32, view: f32) -> f32 {
    if view >= TOP_LEAST_VIEW && content + FOOT_ROOM >= 2.0 * view { FOOT_ROOM } else { 0.0 }
}

/// The content of an area with its [`foot_room`] below it.
pub fn with_foot<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let view = ui.clip_rect().height();
    let start = ui.cursor().top();
    let added = add(ui);
    let room = foot_room(ui.min_rect().bottom() - start, view);
    if room > 0.0 {
        ui.add_space(room);
    }
    added
}

/// What tells an area that can get the button apart from the others, to be taken before it is shown: the `Ui` it
/// is shown in, the place in the code and how many came from there before it in this frame. Nothing of it depends
/// on where the area lies, so it stays when something above moves the area.
#[track_caller]
pub fn area_key(ui: &Ui) -> Id {
    let place = ui.scope_id().with(("back-to-top", std::panic::Location::caller()));
    let frame = ui.ctx().cumulative_pass_nr();
    let number = ui.data_mut(|d| {
        let seen = d.get_temp_mut_or_default::<(u64, u32)>(place);
        if seen.0 != frame {
            *seen = (frame, 0);
        }
        seen.1 += 1;
        seen.1
    });
    place.with(number)
}

/// The area to show, at its top where its button was clicked in the frame before. An older click does nothing.
pub fn from_top(ui: &Ui, area: ScrollArea, key: Id) -> ScrollArea {
    let clicked = ui.data_mut(|d| d.remove_temp::<u64>(key));
    if clicked.is_some_and(|frame| frame + 1 >= ui.ctx().cumulative_pass_nr()) {
        area.vertical_scroll_offset(0.0)
    } else {
        area
    }
}

/// The button back to the top, over the lower right corner of a shown area, left of its scroll bar. There is
/// none before the area was scrolled by the height of its view. `key` is the [`area_key`] of the area.
pub fn to_top<R>(ui: &mut Ui, scheme: &Scheme, shown: &ScrollAreaOutput<R>, key: Id) {
    let view = shown.inner_rect;
    let shows = view.height() >= TOP_LEAST_VIEW && shown.state.clamped_offset().y >= view.height();
    let corner = view.right_bottom() - vec2(TOP_GAP, TOP_GAP);
    let rect = Align2::RIGHT_BOTTOM.anchor_size(corner, vec2(TOP_BUTTON, TOP_BUTTON));
    #[cfg(test)]
    probe::note_area(shown.id, shown.state.clamped_offset().y, view.height(), shows.then_some(rect));
    if !shows {
        return;
    }
    let label = t("s_nach_oben");
    let response = ui.interact(rect, shown.id.with("to-top"), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let lit = response.hovered() || response.has_focus();
    let painter = ui.painter_at(view);
    let fill = color(if lit { scheme.hover } else { scheme.control() });
    let border = color(if lit { scheme.accent } else { scheme.control_border() });
    let radius = TOP_BUTTON / 2.0;
    painter.circle(rect.center(), radius - 0.5, fill, Stroke::new(1.0, border));
    let tint = if lit { IconTint::Highlight } else { IconTint::Normal };
    if let Some(image) = crate::icons::themed("arrow-up", scheme, tint, 18.0) {
        image.paint_at(ui, Rect::from_center_size(rect.center(), vec2(18.0, 18.0)));
    }
    if response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(label).clicked() {
        let frame = ui.ctx().cumulative_pass_nr();
        ui.data_mut(|d| d.insert_temp(key, frame));
        ui.ctx().request_repaint();
    }
}

/// A list with a head: `head` (search, filters, column heads) stays at the top of the view while `body`
/// (the list) scrolls below it, and leaves with the end of the list. A head taller than [`HEAD_SHARE`] of the
/// view scrolls with the page. `fill` is the colour of the ground the head stands on, `salt` tells the lists of
/// a page apart, and what `head` returns goes to `body`.
pub fn pinned_head<S: ?Sized, H, R>(
    ui: &mut Ui,
    scheme: &Scheme,
    salt: &str,
    fill: Color,
    state: &mut S,
    head: impl FnOnce(&mut Ui, &mut S) -> H,
    body: impl FnOnce(&mut Ui, &mut S, H) -> R,
) -> R {
    let key = ui.make_persistent_id(("pinned-head", salt));
    // Height of the head and of the list as they were drawn last.
    let (head_height, body_height): (f32, f32) = ui.data(|d| d.get_temp(key)).unwrap_or((0.0, f32::INFINITY));
    let clip = ui.clip_rect();
    let view = VIEW.get();
    let view_height = view.map_or(clip.height(), |v| v.height);
    let above = view.map_or(0.0, |v| v.covered);
    let stays = view.is_some() && head_height > 0.0 && above + head_height <= HEAD_SHARE * view_height;
    let top = ui.cursor().top();
    let y = if stays { clip.top().max(top).min(top + body_height).round_ui() } else { top };
    let width = ui.available_width();
    let place = Rect::from_min_size(pos2(ui.cursor().left(), y), vec2(width, view_height.max(head_height)));
    let mut cell =
        ui.new_child(UiBuilder::new().id_salt(key).max_rect(place).layout(Layout::top_down(egui::Align::Min)));
    let ground = cell.painter().add(Shape::Noop);
    // A head over its share scrolls along: for a test it is none.
    #[cfg(test)]
    if stays {
        probe::enter_head();
    }
    let handed = head(&mut cell, state);
    #[cfg(test)]
    if stays {
        probe::leave_head();
    }
    let height = cell.min_rect().height();
    if y > top + 0.5 {
        let behind = Rect::from_min_max(pos2(place.left() - 2.0, y), pos2(place.left() + width + 2.0, y + height));
        cell.painter().set(ground, Shape::rect_filled(behind, 0.0, color(fill)));
        cell.painter().hline(behind.x_range(), behind.bottom() - 0.5, Stroke::new(1.0, color(scheme.line)));
    }
    ui.allocate_space(vec2(width, height));
    let added = ui.scope(|ui| {
        if stays {
            let mut below = ui.clip_rect();
            below.min.y = below.min.y.max(y + height);
            ui.set_clip_rect(below);
            if let Some(view) = view {
                VIEW.set(Some(View { covered: above + height, ..view }));
            }
        }
        let added = body(ui, state, handed);
        VIEW.set(view);
        added
    });
    let now = (height, added.response.rect.height());
    if (now.0 - head_height).abs() > 0.5 || (now.1 - body_height).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(key, now));
        ui.ctx().request_repaint();
    }
    added.inner
}

#[cfg(test)]
mod tests;

/// What a test learns of the search fields and column heads of a frame: whether each stays where it is while
/// its page scrolls.
#[cfg(test)]
pub(crate) mod probe {
    use std::cell::{Cell, RefCell};

    /// A search field or a column head as it was drawn.
    #[derive(Clone, Debug)]
    pub struct Control {
        pub text: String,
        /// Drawn inside a scroll area.
        pub in_scroll: bool,
        /// Drawn inside a head that stays.
        pub in_head: bool,
    }

    /// A shared scroll area as it was shown: how far it is scrolled, how high its view is and where the
    /// button back to the top stands, if there is one.
    #[derive(Clone, Copy, Debug)]
    pub struct Area {
        pub id: egui::Id,
        pub offset: f32,
        pub view: f32,
        pub button: Option<egui::Rect>,
    }

    thread_local! {
        static AREAS: RefCell<Vec<Area>> = const { RefCell::new(Vec::new()) };
    }

    pub fn note_area(id: egui::Id, offset: f32, view: f32, button: Option<egui::Rect>) {
        AREAS.with_borrow_mut(|areas| areas.push(Area { id, offset, view, button }));
    }

    /// The scroll areas shown since the last call.
    pub fn take_areas() -> Vec<Area> {
        AREAS.with_borrow_mut(std::mem::take)
    }

    thread_local! {
        static SCROLL: Cell<u32> = const { Cell::new(0) };
        static HEAD: Cell<u32> = const { Cell::new(0) };
        static SEEN: RefCell<Vec<Control>> = const { RefCell::new(Vec::new()) };
    }

    pub fn enter_scroll() {
        SCROLL.set(SCROLL.get() + 1);
    }

    pub fn leave_scroll() {
        SCROLL.set(SCROLL.get().saturating_sub(1));
    }

    pub fn enter_head() {
        HEAD.set(HEAD.get() + 1);
    }

    pub fn leave_head() {
        HEAD.set(HEAD.get().saturating_sub(1));
    }

    /// Notes a search field or a column head of the page; windows above the page do not count.
    pub fn note(ui: &egui::Ui, text: &str) {
        if ui.layer_id().order != egui::Order::Background {
            return;
        }
        let control = Control { text: text.to_string(), in_scroll: SCROLL.get() > 0, in_head: HEAD.get() > 0 };
        SEEN.with_borrow_mut(|seen| seen.push(control));
    }

    /// The controls noted since the last call.
    pub fn take() -> Vec<Control> {
        SEEN.with_borrow_mut(std::mem::take)
    }
}
