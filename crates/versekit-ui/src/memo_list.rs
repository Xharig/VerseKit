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

//! The list with ticks of a memo, the same on the page "Notes" ([`crate::notes_page`]) and in its window over the game
//! ([`crate::memo_view`]): a tick, the text of the point and a small cross for each point, then "add a point". Enter in
//! a point opens a new one under it, Backspace in an empty one removes it. Where it does not answer (the lock of the
//! window over the game is closed) the ticks and the points only show.

use egui::WidgetInfo;
use egui::{Color32, CornerRadius, CursorIcon, Frame, Id, Key, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2};
use versekit_core::language::t;
use versekit_core::memo::{MAX_POINT, MAX_POINTS, Memo, Point};
use versekit_core::theme::Color as Ink;

/// The side of the small targets of the list (tick, cross, "add a point").
pub const SMALL: f32 = 20.0;

/// The colours the list is drawn in.
pub(crate) struct ListInk {
    /// The text of a point and the icons.
    pub ink: Color32,
    pub icon: Ink,
    /// A ticked point and the hint of an empty one.
    pub faint: Color32,
    /// The field under the pointer.
    pub hover: Color32,
}

/// What the list found out in one frame.
#[derive(Debug, Default)]
pub(crate) struct ListShown {
    /// A point, a tick or the number of points changed.
    pub changed: bool,
    /// A point has the cursor: the window needs the keyboard.
    pub typing: bool,
    /// Where the ticks were drawn (read by the checks).
    pub boxes: Vec<Rect>,
}

fn marks(ui: &Ui, ink: &ListInk, at: Rect, response: &egui::Response) {
    if response.hovered() {
        ui.painter().rect_filled(at, CornerRadius::same(4), ink.hover);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(at, CornerRadius::same(4), Stroke::new(2.0, ink.ink), StrokeKind::Inside);
    }
}

/// A small cross after a point: true on a click.
fn cross(ui: &mut Ui, ink: &ListInk, meaning: &str) -> bool {
    let (at, response) = ui.allocate_exact_size(Vec2::splat(SMALL), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, meaning));
    marks(ui, ink, at, &response);
    if let Some(image) = crate::icons::image("x", ink.icon, 12.0) {
        image.paint_at(ui, Rect::from_center_size(at.center(), Vec2::splat(12.0)));
    }
    response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(meaning).clicked()
}

/// Draws the points of `memo` with their ticks, one under the other, into `ui` and changes them by what the player
/// does (the memo is stamped as edited). `base` names the fields of the points; `interactive` lets the ticks, the
/// fields and the buttons answer.
pub(crate) fn checklist(ui: &mut Ui, ink: &ListInk, base: Id, memo: &mut Memo, interactive: bool) -> ListShown {
    let mut out = ListShown::default();
    let point_id = move |at: usize| base.with(at);
    let mut points = memo.points.clone();
    let mut remove: Option<usize> = None;
    let mut open_after: Option<usize> = None;
    ui.spacing_mut().item_spacing.y = 2.0;
    let (tick_word, gone_word, hint) = (t("s_nz_punkt_haken"), t("s_nz_punkt_weg"), t("s_nz_hinweis_punkt"));
    for (at, point) in points.iter_mut().enumerate() {
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 4.0;
            let done = point.done;
            let (box_rect, ticked) = row.allocate_exact_size(Vec2::splat(SMALL), Sense::click());
            ticked.widget_info(|| WidgetInfo::selected(Role::CheckBox, interactive, done, &tick_word));
            if interactive {
                marks(row, ink, box_rect, &ticked);
            }
            if let Some(image) = crate::icons::image(if done { "square-check" } else { "square" }, ink.icon, 16.0) {
                image.paint_at(row, Rect::from_center_size(box_rect.center(), Vec2::splat(16.0)));
            }
            out.boxes.push(box_rect);
            if interactive {
                let ticked = ticked.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(&tick_word);
                if ticked.clicked() {
                    point.done = !done;
                }
            }
            let tint = if done { ink.faint } else { ink.ink };
            let width = (row.available_width() - if interactive { SMALL + 4.0 } else { 0.0 }).max(20.0);
            let was_empty = point.text.is_empty();
            let response = row.add(
                egui::TextEdit::multiline(&mut point.text)
                    .id(point_id(at))
                    .frame(Frame::NONE)
                    .desired_width(width)
                    .desired_rows(1)
                    .char_limit(MAX_POINT)
                    .return_key(None)
                    .hint_text(egui::RichText::new(&hint).color(ink.faint))
                    .text_color(tint)
                    .interactive(interactive),
            );
            response.widget_info(|| {
                let mut info = WidgetInfo::labeled(Role::TextInput, interactive, &hint);
                info.current_text_value = Some(point.text.clone());
                info
            });
            if interactive && response.has_focus() {
                out.typing = true;
                let (enter, back) = row.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Backspace)));
                if enter && !point.text.trim().is_empty() {
                    open_after = Some(at);
                } else if back && was_empty {
                    remove = Some(at);
                }
            }
            if interactive && cross(row, ink, &gone_word) {
                remove = Some(at);
            }
        });
    }
    if interactive && points.len() < MAX_POINTS {
        let add = ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 4.0;
            let (at, response) = row.allocate_exact_size(Vec2::splat(SMALL), Sense::click());
            marks(row, ink, at, &response);
            if let Some(image) = crate::icons::image("plus", ink.icon, 14.0) {
                image.paint_at(row, Rect::from_center_size(at.center(), Vec2::splat(14.0)));
            }
            let meaning = t("s_nz_punkt_neu");
            let label =
                row.add(egui::Label::new(egui::RichText::new(&meaning).small().color(ink.ink)).sense(Sense::click()));
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &meaning));
            let (response, label) = (
                response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(&meaning),
                label.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(&meaning),
            );
            response.clicked() || label.clicked()
        });
        if add.inner {
            // Under the last point, or (without any) the first one.
            open_after = Some(points.len().checked_sub(1).unwrap_or(usize::MAX));
        }
    }
    if let Some(at) = remove.filter(|at| *at < points.len()) {
        points.remove(at);
        if !points.is_empty() {
            let before = at.saturating_sub(1).min(points.len() - 1);
            ui.memory_mut(|m| m.request_focus(point_id(before)));
        }
    } else if let Some(at) = open_after
        && points.len() < MAX_POINTS
    {
        let place = if at == usize::MAX { 0 } else { (at + 1).min(points.len()) };
        points.insert(place, Point::default());
        ui.memory_mut(|m| m.request_focus(point_id(place)));
    }
    out.changed = memo.set_points(points, versekit_core::export::now_unix());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, pos2, vec2};
    use versekit_core::language::{Choice, set_thread_language};

    const SIZE: Vec2 = vec2(300.0, 300.0);

    fn ink() -> ListInk {
        let dark = Color32::from_rgb(0x1F, 0x23, 0x28);
        ListInk {
            ink: dark,
            icon: Ink { r: 0x1F, g: 0x23, b: 0x28 },
            faint: Color32::GRAY,
            hover: Color32::from_black_alpha(40),
        }
    }

    fn run(ctx: &egui::Context, memo: &mut Memo, interactive: bool, steps: Vec<Vec<egui::Event>>) -> Vec<ListShown> {
        let mut outs = Vec::new();
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
                events,
                ..Default::default()
            };
            let mut out = ListShown::default();
            let mut output =
                ctx.run_ui(input, |ui| out = checklist(ui, &ink(), Id::unique("liste-test"), memo, interactive));
            output.textures_delta.clear();
            outs.push(out);
        }
        outs
    }

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        ctx
    }

    fn click_at(at: Pos2) -> Vec<Vec<egui::Event>> {
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        vec![
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at)],
            vec![press(true)],
            vec![press(false)],
            vec![],
        ]
    }

    fn key(key: Key) -> Vec<Vec<egui::Event>> {
        let k = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        vec![vec![k(true)], vec![k(false)], vec![]]
    }

    fn list(points: &[(&str, bool)]) -> Memo {
        let points = points.iter().map(|(text, done)| Point { text: (*text).into(), done: *done }).collect();
        Memo { points, ..Memo::default() }
    }

    #[test]
    fn a_tick_per_point_one_under_the_other_and_a_click_ticks_and_unticks() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let mut memo = list(&[("Titanium", false), ("Gold", false)]);
        let boxes = run(&ctx, &mut memo, true, vec![vec![], vec![]]).pop().unwrap().boxes;
        assert_eq!(boxes.len(), 2);
        assert!(boxes[1].top() > boxes[0].top(), "one under the other");
        assert!(boxes.iter().all(|b| b.width() >= SMALL && b.height() >= SMALL), "a target of 20 points at the least");
        let outs = run(&ctx, &mut memo, true, click_at(boxes[1].center()));
        assert!(outs.iter().any(|o| o.changed));
        assert_eq!(memo.points.iter().map(|p| p.done).collect::<Vec<_>>(), [false, true]);
        assert_eq!(memo.open_points(), 1);
        run(&ctx, &mut memo, true, click_at(boxes[1].center()));
        assert!(!memo.points[1].done, "a second click takes the tick away");
    }

    /// Where the list does not answer it shows the ticks and changes nothing.
    #[test]
    fn a_list_that_does_not_answer_shows_the_ticks_and_changes_nothing() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let mut memo = list(&[("Titanium", false)]);
        let before = memo.clone();
        let outs = run(&ctx, &mut memo, false, vec![vec![], vec![]]);
        let at = outs.last().unwrap().boxes[0].center();
        let outs = run(&ctx, &mut memo, false, click_at(at));
        assert!(outs.iter().all(|o| !o.changed && !o.typing));
        assert_eq!(memo, before);
    }

    /// "Add a point" opens the first point, Enter after a point with text the next one, the cross takes a point away,
    /// and Backspace takes a point away only when it was empty already.
    #[test]
    fn add_enter_cross_and_backspace_change_the_points() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let mut memo = Memo::default();
        let outs = run(&ctx, &mut memo, true, vec![vec![], vec![]]);
        assert!(outs.last().unwrap().boxes.is_empty());
        // The plus stands where the first tick would.
        run(&ctx, &mut memo, true, click_at(pos2(SMALL / 2.0, SMALL / 2.0)));
        assert_eq!(memo.points.len(), 1, "add a point");
        run(&ctx, &mut memo, true, vec![vec![egui::Event::Text("Erz".into())], vec![]]);
        assert_eq!(memo.points[0].text, "Erz", "the new point has the cursor");
        let outs = run(&ctx, &mut memo, true, key(Key::Enter));
        assert!(outs.iter().any(|o| o.typing));
        assert_eq!(memo.points.len(), 2, "Enter opens the next point");
        assert_eq!(memo.points[0].text, "Erz", "and puts no line break into the point");
        run(&ctx, &mut memo, true, vec![vec![egui::Event::Text("Gold".into())], vec![]]);
        assert_eq!(memo.points[1].text, "Gold");
        run(&ctx, &mut memo, true, key(Key::Backspace));
        assert_eq!((memo.points.len(), memo.points[1].text.as_str()), (2, "Gol"), "only the last letter goes");
        let boxes = run(&ctx, &mut memo, true, vec![vec![]]).pop().unwrap().boxes;
        let cross_at = pos2(SIZE.x - SMALL / 2.0 - 8.0, boxes[0].center().y);
        let outs = run(&ctx, &mut memo, true, click_at(cross_at));
        assert!(outs.iter().any(|o| o.changed));
        assert_eq!(memo.points.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["Gol"], "the cross takes it away");
    }
}
