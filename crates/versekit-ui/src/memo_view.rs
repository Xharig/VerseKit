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

//! One memo of the page "Notes" over the game, drawn into the window the overlay gives it: coloured paper with dark
//! ink. While the lock is open a head stands on top: its ground moves the window, its buttons show the memo as its
//! text or as its list with ticks ([`crate::memo_list`]), change the colour of the paper and how opaque it is, and
//! the X puts the memo back onto the page only. Only the head left of the buttons moves the window, so that each
//! button keeps its own hint.
//! The grip at the lower right resizes the window. The text is written in the same field as on the page
//! ([`crate::notes_page`]), without its bar: the keys for the look (Ctrl+B and the others) work. With the lock closed
//! only the paper shows and nothing answers: the clicks go on into the game (the window passes them, see the overlay).

use egui::{Align, Color32, CornerRadius, CursorIcon, Layout, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder};
use egui::{Vec2, WidgetInfo, pos2, vec2};
use versekit_core::language::{Arg, t, tf};
use versekit_core::memo::{self, INK, Kind, Memo};
use versekit_core::theme::{Color as Ink, Scheme};

use crate::memo_list::ListInk;
use crate::notes_page::{self, FieldState};
use crate::overlay::Drag;

/// The height of the head in points.
pub const HEAD: f32 = 24.0;
/// The side of a button of the head.
pub const BUTTON: f32 = 20.0;
/// The side of the grip.
pub const GRIP: f32 = 16.0;
/// The room round the text.
const PAD: f32 = 7.0;
/// How strongly the ink shows in a hint: at least 4.5 : 1 on every paper (see the checks).
const FAINT: f32 = 0.7;

/// What a frame of the memo found out.
#[derive(Debug, Default)]
pub struct Output {
    /// The text, its look, the paper or the opacity changed: the memo is to be kept.
    pub changed: bool,
    /// A drag began on the head (move) or on the grip (resize).
    pub drag: Option<Drag>,
    /// The X was clicked: the memo goes back onto the page only.
    pub close: bool,
    /// The field has the cursor: the window needs the keyboard.
    pub typing: bool,
    /// Where the ticks of the list were drawn (read by the checks).
    pub boxes: Vec<Rect>,
}

/// What the memo is drawn with.
pub struct View {
    /// The lock is open: the head, the field and the grip answer.
    pub movable: bool,
    /// The window can be seen through: the paper takes the opacity of the memo, and its button is there.
    pub transparent: bool,
}

/// The buttons of the head at their places, left to right: text or list, colour, opacity, close. (Hiding all memos over
/// the game is the overlay's: its shortcut, its button and the Stream Deck key; a button for it in each memo hid the
/// memos without a way back that anyone found.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadButtons {
    pub kind: Rect,
    pub color: Rect,
    pub opacity: Rect,
    pub close: Rect,
}

/// Where the buttons of the head stand in a memo whose window is `rect`.
pub fn head_buttons(rect: Rect) -> HeadButtons {
    let top = rect.top() + (HEAD - BUTTON) / 2.0;
    let at =
        |n: f32| Rect::from_min_size(pos2(rect.right() - 4.0 - BUTTON * n - 2.0 * (n - 1.0), top), Vec2::splat(BUTTON));
    HeadButtons { close: at(1.0), opacity: at(2.0), color: at(3.0), kind: at(4.0) }
}

/// The ground of the head that moves the window: the head left of its buttons, so that a button keeps its own hint
/// and its own click.
pub fn head_ground(rect: Rect) -> Rect {
    let left_button = head_buttons(rect).kind.left();
    Rect::from_min_max(rect.min, pos2((left_button - 2.0).max(rect.left()), rect.top() + HEAD))
}

/// The icon and the meaning of the button that switches between text and list, for a memo that shows `kind` now.
pub fn kind_button(kind: Kind) -> (&'static str, String) {
    match kind {
        Kind::Text => ("list-checks", t("s_nz_als_liste")),
        Kind::List => ("file-text", t("s_nz_als_text")),
    }
}

fn ink_tint() -> Ink {
    Ink { r: INK[0], g: INK[1], b: INK[2] }
}

fn ink() -> Color32 {
    Color32::from_rgb(INK[0], INK[1], INK[2])
}

/// The paper of `color`, as a colour of egui.
pub fn paper(color: memo::Color) -> Color32 {
    let [r, g, b] = color.paper();
    Color32::from_rgb(r, g, b)
}

/// `color` a little darker (`factor` below one).
fn shade(color: Color32, factor: f32) -> Color32 {
    let k = |v: u8| (f32::from(v) * factor).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(k(color.r()), k(color.g()), k(color.b()))
}

/// `color` with the opacity `percent`.
fn with_opacity(color: Color32, percent: u8) -> Color32 {
    let alpha = (f32::from(percent.min(100)) / 100.0 * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn as_ink(color: Color32) -> Ink {
    Ink { r: color.r(), g: color.g(), b: color.b() }
}

/// The ink with a part of its strength on `paper` (hints).
fn faint(paper: Color32) -> Color32 {
    let mix = |ink: u8, paper: u8| (f32::from(ink) * FAINT + f32::from(paper) * (1.0 - FAINT)).round() as u8;
    Color32::from_rgb(mix(INK[0], paper.r()), mix(INK[1], paper.g()), mix(INK[2], paper.b()))
}

/// The scheme the text of the field is written in on `paper`: dark ink, a faint ink for the hint, the lines of a
/// table a little darker than the paper.
fn paper_scheme(base: &Scheme, paper: Color32) -> Scheme {
    let mut scheme = base.clone();
    scheme.fg = ink_tint();
    scheme.sub = as_ink(faint(paper));
    scheme.line = as_ink(shade(paper, 0.7));
    scheme.accent = ink_tint();
    scheme.accent_headings = false;
    scheme
}

/// The text and the cursor in the colours of the paper: no field of its own, dark ink, a selection that reads.
fn style_for_paper(ui: &mut Ui) {
    let visuals = ui.visuals_mut();
    visuals.override_text_color = Some(ink());
    visuals.text_cursor.stroke = Stroke::new(2.0, ink());
    visuals.selection.bg_fill = Color32::from_black_alpha(60);
    visuals.selection.stroke = Stroke::new(1.0, ink());
    visuals.extreme_bg_color = Color32::TRANSPARENT;
}

/// The darker field under the pointer and the ring of the keyboard focus.
fn marks(ui: &Ui, at: Rect, response: &egui::Response) {
    if response.hovered() {
        ui.painter().rect_filled(at, CornerRadius::same(4), Color32::from_black_alpha(40));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(at, CornerRadius::same(4), Stroke::new(2.0, ink()), StrokeKind::Inside);
    }
}

/// A button of the head: the icon in ink, a darker field under the pointer, the meaning on hover and for screen
/// readers.
fn tool(ui: &mut Ui, at: Rect, icon: &str, meaning: &str, name: &str) -> egui::Response {
    let response = ui.interact(at, ui.make_persistent_id(("notiz-knopf", name)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, meaning));
    marks(ui, at, &response);
    if let Some(image) = crate::icons::image(icon, ink_tint(), 14.0) {
        image.paint_at(ui, Rect::from_center_size(at.center(), Vec2::splat(14.0)));
    }
    response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(meaning)
}

/// Draws `memo` into the whole of `ui` and changes it by what the player does.
pub fn show(ui: &mut Ui, scheme: &Scheme, view: &View, memo: &mut Memo, field: &mut FieldState) -> Output {
    let mut out = Output::default();
    let rect = ui.max_rect();
    let paper = paper(memo.color);
    let opacity = if view.transparent { memo.opacity } else { 100 };
    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        with_opacity(paper, opacity),
        Stroke::new(1.0, shade(paper, 0.78)),
        StrokeKind::Inside,
    );
    let head_height = if view.movable { HEAD } else { 6.0 };
    if view.movable {
        head(ui, view, rect, memo, &mut out);
    }
    let body = Rect::from_min_max(
        pos2(rect.left() + PAD, rect.top() + head_height + 3.0),
        pos2(rect.right() - PAD, rect.bottom() - if view.movable { GRIP } else { PAD }),
    );
    if body.width() > 10.0 && body.height() > 10.0 {
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
        inner.set_clip_rect(body);
        style_for_paper(&mut inner);
        let on_paper = paper_scheme(scheme, paper);
        egui::ScrollArea::vertical().id_salt(("notiz-rolle", memo.id)).auto_shrink([false, false]).show(
            &mut inner,
            |text| {
                if memo.kind == Kind::List {
                    let ink = ListInk {
                        ink: ink(),
                        icon: ink_tint(),
                        faint: faint(paper),
                        hover: Color32::from_black_alpha(40),
                    };
                    let base = text.make_persistent_id(("notiz-punkt", memo.id));
                    let shown = crate::memo_list::checklist(text, &ink, base, memo, view.movable);
                    out.changed |= shown.changed;
                    out.typing |= view.movable && shown.typing;
                    out.boxes = shown.boxes;
                    return;
                }
                let rows = (text.available_height() / text.text_style_height(&egui::TextStyle::Body)).floor();
                let spec = notes_page::Field {
                    id: text.make_persistent_id(("notiz-text", memo.id)),
                    action: None,
                    height: text.available_height(),
                    rows: (rows as usize).max(1),
                    interactive: view.movable,
                    framed: false,
                };
                let (caret, reselect) = field.parts();
                let shown = notes_page::memo_field(text, &on_paper, memo, &spec, caret, reselect);
                out.changed |= shown.changed;
                out.typing |= view.movable && shown.response.has_focus();
            },
        );
    }
    if view.movable {
        let grip = Rect::from_min_size(rect.right_bottom() - Vec2::splat(GRIP), Vec2::splat(GRIP));
        let response = ui.interact(grip, ui.make_persistent_id("notiz-griff"), Sense::drag());
        marks(ui, grip, &response);
        if let Some(image) = crate::icons::image("arrow-down-right", ink_tint(), GRIP - 4.0) {
            image.paint_at(ui, grip.shrink(2.0));
        }
        if response.drag_started() {
            out.drag = Some(Drag::Resize);
        }
        let meaning = t("hinweis_groesse");
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &meaning));
        response.on_hover_cursor(CursorIcon::ResizeNwSe).on_hover_text(meaning);
    }
    out
}

/// The head: the ground that moves the window, the buttons.
fn head(ui: &mut Ui, view: &View, rect: Rect, memo: &mut Memo, out: &mut Output) {
    let band = Rect::from_min_size(rect.min, vec2(rect.width(), HEAD));
    let paper = paper(memo.color);
    let opacity = if view.transparent { memo.opacity } else { 100 };
    ui.painter().rect_filled(
        band.shrink(1.0),
        CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 },
        with_opacity(shade(paper, 0.9), opacity),
    );
    let ground = ui.interact(head_ground(rect), ui.make_persistent_id("notiz-grund"), Sense::drag());
    if ground.drag_started() {
        out.drag = Some(Drag::Move);
    }
    let meaning = t("s_nz_fenster_verschieben");
    ground.widget_info(|| WidgetInfo::labeled(Role::Button, true, &meaning));
    let _ = ground.on_hover_cursor(CursorIcon::Grab).on_hover_text(&meaning);
    if let Some(image) = crate::icons::image("sticky-note", ink_tint(), 14.0) {
        image.paint_at(
            ui,
            Rect::from_min_size(pos2(band.left() + 7.0, band.top() + (HEAD - 14.0) / 2.0), Vec2::splat(14.0)),
        );
    }
    let buttons = head_buttons(rect);
    let (icon, meaning) = kind_button(memo.kind);
    if tool(ui, buttons.kind, icon, &meaning, "art").clicked() {
        out.changed |= memo.set_kind(memo.kind.other(), versekit_core::export::now_unix());
    }
    if tool(ui, buttons.color, "palette", &t("s_nz_farbe_wechseln"), "farbe").clicked() {
        memo.color = memo.color.next();
        out.changed = true;
    }
    if view.transparent {
        let next = memo::next_opacity(memo.opacity);
        let meaning =
            tf("s_nz_deckkraft", &[("0", Arg::from(memo.opacity.to_string())), ("1", Arg::from(next.to_string()))]);
        if tool(ui, buttons.opacity, "droplet", &meaning, "deckkraft").clicked() {
            memo.opacity = next;
            out.changed = true;
        }
    }
    if tool(ui, buttons.close, "x", &t("s_nz_fenster_schliessen"), "schliessen").clicked() {
        out.close = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Pos2;
    use versekit_core::language::{Choice, set_thread_language};

    const SIZE: Vec2 = vec2(300.0, 240.0);

    /// Runs frames of a window of `SIZE` over a memo; each step gives the events of one frame. The painted shapes
    /// of the last frame come back as well.
    fn run_in(
        ctx: &egui::Context,
        memo: &mut Memo,
        field: &mut FieldState,
        view: &View,
        steps: Vec<Vec<egui::Event>>,
    ) -> (Vec<Output>, Vec<egui::epaint::ClippedShape>) {
        let scheme = versekit_core::theme::current();
        let (mut outs, mut shapes) = (Vec::new(), Vec::new());
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
                events,
                ..Default::default()
            };
            let mut out = Output::default();
            let mut output = ctx.run_ui(input, |ui| out = show(ui, scheme, view, memo, field));
            output.textures_delta.clear();
            shapes = output.shapes;
            outs.push(out);
        }
        (outs, shapes)
    }

    const OPEN: View = View { movable: true, transparent: true };

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        ctx
    }

    fn press(at: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }

    fn click_at(at: Pos2) -> Vec<Vec<egui::Event>> {
        vec![
            vec![egui::Event::PointerMoved(at)],
            vec![egui::Event::PointerMoved(at)],
            vec![press(at, true)],
            vec![press(at, false)],
            vec![],
        ]
    }

    fn memo() -> Memo {
        Memo { text: "Einkauf\nTitanium".into(), id: 3, over_game: true, ..Memo::default() }
    }

    fn window() -> Rect {
        Rect::from_min_size(Pos2::ZERO, SIZE)
    }

    /// The fill of the paper: the first filled rectangle as large as the window.
    fn paper_fill(shapes: &[egui::epaint::ClippedShape]) -> Color32 {
        shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::epaint::Shape::Rect(r)
                    if (r.rect.width() - SIZE.x).abs() < 0.5 && r.fill != Color32::TRANSPARENT =>
                {
                    Some(r.fill)
                }
                _ => None,
            })
            .expect("the paper is drawn")
    }

    /// The head also fits the least window: the four buttons stand beside each other inside it, right of the icon.
    #[test]
    fn the_head_buttons_fit_the_least_window() {
        let (w, h) = memo::MIN_SIZE;
        let least = Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32));
        let b = head_buttons(least);
        let all = [b.kind, b.color, b.opacity, b.close];
        assert!(all.iter().all(|r| least.contains_rect(*r)));
        assert!(b.kind.left() > 7.0 + 14.0, "the buttons leave the icon of the head free");
        for pair in all.windows(2) {
            assert!(pair[0].right() <= pair[1].left());
        }
    }

    /// The hints are the ink with a part of its strength: they must still read on every paper.
    #[test]
    fn the_faint_ink_of_hints_reads_on_every_paper() {
        fn luminance(c: Color32) -> f32 {
            let linear = |v: u8| {
                let v = f32::from(v) / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
        }
        for color in memo::Color::ALL {
            let (a, b) = (luminance(faint(paper(color))), luminance(paper(color)));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(ratio >= 4.5, "{color:?}: contrast {ratio:.2}");
        }
    }

    /// The X puts the memo back onto the page; the memo itself stays. The palette changes the paper.
    #[test]
    fn the_x_closes_and_the_palette_changes_the_paper() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let (mut m, mut field) = (memo(), FieldState::default());
        let buttons = head_buttons(window());
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, click_at(buttons.close.center()));
        assert!(outs.iter().any(|o| o.close) && !outs.iter().any(|o| o.changed));
        assert_eq!(m, memo(), "nothing in the memo changed");
        let (outs, shapes) = run_in(&ctx, &mut m, &mut field, &OPEN, click_at(buttons.color.center()));
        assert!(outs.iter().any(|o| o.changed));
        assert_eq!(m.color, memo::Color::Green);
        assert_eq!(paper_fill(&shapes), paper(memo::Color::Green));
    }

    /// The droplet makes the paper less opaque step by step, round about to opaque; the paper is painted with that
    /// opacity. Where the window cannot be seen through, the paper stays opaque and the button is not there.
    #[test]
    fn the_droplet_makes_the_paper_see_through_step_by_step() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let (mut m, mut field) = (memo(), FieldState::default());
        let at = head_buttons(window()).opacity.center();
        let (_, shapes) = run_in(&ctx, &mut m, &mut field, &OPEN, vec![vec![]]);
        assert_eq!(paper_fill(&shapes).a(), 255);
        let (outs, shapes) = run_in(&ctx, &mut m, &mut field, &OPEN, click_at(at));
        assert!(outs.iter().any(|o| o.changed));
        assert_eq!(m.opacity, 85);
        assert_eq!(paper_fill(&shapes).a(), (0.85f32 * 255.0).round() as u8);
        for _ in 0..3 {
            run_in(&ctx, &mut m, &mut field, &OPEN, click_at(at));
        }
        assert_eq!(m.opacity, 40);
        run_in(&ctx, &mut m, &mut field, &OPEN, click_at(at));
        assert_eq!(m.opacity, 100, "after the least step opaque again");
        // Not see-through: opaque paper, the click on the place of the button does nothing.
        let solid = View { movable: true, transparent: false };
        m.opacity = 55;
        let (outs, shapes) = run_in(&ctx, &mut m, &mut field, &solid, click_at(at));
        assert_eq!(paper_fill(&shapes).a(), 255);
        assert!(!outs.iter().any(|o| o.changed) && m.opacity == 55);
    }

    /// A click into the text gives it the cursor; what is typed goes into the memo, keeps its look and asks for the
    /// keyboard. With the lock closed nothing answers.
    #[test]
    fn typing_goes_into_the_memo_and_the_closed_lock_takes_nothing() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let (mut m, mut field) = (memo(), FieldState::default());
        let mut look = m.look.clone();
        look.set_style(8..16, versekit_core::memo::format::BOLD, true);
        m.look = look;
        let text = pos2(150.0, HEAD + 60.0);
        run_in(&ctx, &mut m, &mut field, &OPEN, click_at(text));
        let end = egui::Event::Key {
            key: egui::Key::End,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        let (outs, _) =
            run_in(&ctx, &mut m, &mut field, &OPEN, vec![vec![end], vec![egui::Event::Text(" Gold".into())], vec![]]);
        assert_eq!(m.text, "Einkauf\nTitanium Gold");
        assert!(m.look.all_have(8..16, versekit_core::memo::format::BOLD), "the look stays");
        assert!(outs.iter().any(|o| o.changed) && outs.last().is_some_and(|o| o.typing));
        // Closed: no head, no buttons, the text takes nothing.
        let ctx = context();
        let (mut m, mut field) = (memo(), FieldState::default());
        let closed = View { movable: false, transparent: true };
        let mut steps = click_at(pos2(150.0, 60.0));
        steps.extend(click_at(head_buttons(window()).close.center()));
        steps.push(vec![egui::Event::Text("x".into())]);
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &closed, steps);
        assert_eq!(m, memo());
        assert!(outs.iter().all(|o| !o.close && !o.typing && !o.changed && o.drag.is_none()));
    }

    /// The window over the game turns Markdown into the look like the page does, typed and pasted, and Ctrl+Z brings
    /// the signs back.
    #[test]
    fn markdown_turns_into_the_look_over_the_game_too() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let (mut m, mut field) = (memo(), FieldState::default());
        run_in(&ctx, &mut m, &mut field, &OPEN, click_at(pos2(150.0, HEAD + 60.0)));
        let press = |key, modifiers| {
            vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]
        };
        let command = egui::Modifiers::COMMAND;
        let mut steps = vec![press(egui::Key::End, command)];
        steps.extend(" 2*3 *neu*".chars().map(|c| vec![egui::Event::Text(c.to_string())]));
        steps.push(vec![]);
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, steps);
        assert_eq!(m.text, "Einkauf\nTitanium 2*3 neu");
        assert!(m.look.all_have(21..24, versekit_core::memo::format::ITALIC));
        assert!(outs.iter().any(|o| o.changed));
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, vec![press(egui::Key::Z, command), vec![]]);
        assert_eq!(m.text, "Einkauf\nTitanium 2*3 *neu*");
        assert!(m.look.is_plain() && outs[0].changed, "the change is written");
        let paste = vec![vec![egui::Event::Paste("\n- a\n- b".into())], vec![]];
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, paste);
        assert_eq!(m.text, "Einkauf\nTitanium 2*3 *neu*\na\nb");
        assert!(m.look.all_lines(2..4, versekit_core::memo::format::LineKind::Bullet) && outs[0].changed);
    }

    /// The texts drawn after the pointer rested on `at` long enough for a hint.
    fn hint_at(at: Pos2, memo: &mut Memo) -> Vec<String> {
        fn collect(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_string()),
                egui::epaint::Shape::Vec(all) => all.iter().for_each(|s| collect(s, out)),
                _ => {}
            }
        }
        let ctx = context();
        let scheme = versekit_core::theme::current();
        let mut field = FieldState::default();
        let mut texts = Vec::new();
        for step in 0..30 {
            let events = if step < 2 { vec![egui::Event::PointerMoved(at)] } else { Vec::new() };
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
                time: Some(f64::from(step) * 0.1),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui, scheme, &OPEN, memo, &mut field);
            });
            output.textures_delta.clear();
            texts.clear();
            output.shapes.iter().for_each(|c| collect(&c.shape, &mut texts));
        }
        texts
    }

    /// Every button of the head says what it does when the pointer rests on it, and not "move the memo": the ground
    /// that moves the window lies left of the buttons only. Left of them it says "move the memo".
    #[test]
    fn every_button_of_the_head_has_its_own_hint_and_the_ground_only_its_own_place() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let mut m = memo();
        let b = head_buttons(window());
        let next = memo::next_opacity(m.opacity);
        let opacity =
            tf("s_nz_deckkraft", &[("0", Arg::from(m.opacity.to_string())), ("1", Arg::from(next.to_string()))]);
        let move_word = t("s_nz_fenster_verschieben");
        for (at, own) in [
            (b.kind, t("s_nz_als_liste")),
            (b.color, t("s_nz_farbe_wechseln")),
            (b.opacity, opacity),
            (b.close, t("s_nz_fenster_schliessen")),
        ] {
            let shown = hint_at(at.center(), &mut m);
            assert!(shown.contains(&own), "{own}: {shown:?}");
            assert!(!shown.contains(&move_word), "{own}: the ground covers the button: {shown:?}");
        }
        let shown = hint_at(pos2(40.0, HEAD / 2.0), &mut m);
        assert!(shown.contains(&move_word), "the ground left of the buttons: {shown:?}");
        assert!(head_ground(window()).right() < b.kind.left());
    }

    /// Only the paper is see-through: at the least opacity the text of the memo, the points of a list and the icons
    /// keep their full strength, the paper alone takes the opacity.
    #[test]
    fn at_the_least_opacity_only_the_paper_is_see_through_and_the_ink_stays_full() {
        fn collect(
            shape: &egui::epaint::Shape,
            texts: &mut Vec<egui::epaint::TextShape>,
            meshes: &mut usize,
            faint: &mut Vec<Color32>,
        ) {
            match shape {
                egui::epaint::Shape::Text(text) => texts.push(text.clone()),
                egui::epaint::Shape::Mesh(mesh) => {
                    *meshes += 1;
                    faint.extend(mesh.vertices.iter().map(|v| v.color).filter(|c| c.a() < 255));
                }
                // An icon: a rectangle filled with its picture, tinted.
                egui::epaint::Shape::Rect(rect) if rect.brush.is_some() => {
                    *meshes += 1;
                    if rect.fill.a() < 255 {
                        faint.push(rect.fill);
                    }
                }
                egui::epaint::Shape::Vec(all) => all.iter().for_each(|s| collect(s, texts, meshes, faint)),
                _ => {}
            }
        }
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        for kind in [Kind::Text, Kind::List] {
            let ctx = context();
            let (mut m, mut field) = (memo(), FieldState::default());
            m.opacity = 40;
            m.kind = kind;
            m.points = vec![memo::Point { text: "Titanium".into(), done: false }];
            let (_, shapes) = run_in(&ctx, &mut m, &mut field, &OPEN, vec![vec![], vec![]]);
            assert_eq!(paper_fill(&shapes).a(), (0.40f32 * 255.0).round() as u8, "the paper takes the opacity");
            let (mut texts, mut meshes, mut faint) = (Vec::new(), 0, Vec::new());
            shapes.iter().for_each(|c| collect(&c.shape, &mut texts, &mut meshes, &mut faint));
            let wanted = if kind == Kind::Text { "Einkauf" } else { "Titanium" };
            let text = texts.iter().find(|t| t.galley.text().contains(wanted)).expect("the text is drawn");
            for section in &text.galley.job.sections {
                assert_eq!(section.format.color.a(), 255, "{kind:?}: the ink keeps its full strength");
            }
            assert!(text.opacity_factor >= 1.0 && text.override_text_color.is_none_or(|c| c.a() == 255), "{kind:?}");
            assert!(meshes > 0, "the icons are drawn");
            assert!(faint.is_empty(), "{kind:?}: no icon is see-through: {faint:?}");
        }
    }

    /// The button of the head switches the memo between text and list and says what it does next; the text stays.
    /// In the list a tick is set over the game while the lock is open, and not while it is closed.
    #[test]
    fn the_kind_button_switches_to_the_list_and_its_ticks_answer_while_the_lock_is_open() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        let ctx = context();
        let (mut m, mut field) = (memo(), FieldState::default());
        m.points = vec![
            memo::Point { text: "Titanium".into(), done: false },
            memo::Point { text: "Gold".into(), done: false },
        ];
        assert_eq!(kind_button(Kind::Text), ("list-checks", t("s_nz_als_liste")));
        assert_eq!(kind_button(Kind::List), ("file-text", t("s_nz_als_text")));
        let at = head_buttons(window()).kind.center();
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, click_at(at));
        assert!(outs.iter().any(|o| o.changed));
        assert_eq!(m.kind, Kind::List);
        assert_eq!(m.text, "Einkauf\nTitanium", "the text stays");
        let boxes = outs.last().unwrap().boxes.clone();
        assert_eq!(boxes.len(), 2, "a tick per point");
        assert!(boxes.iter().all(|b| b.top() >= HEAD), "below the head");
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, click_at(boxes[0].center()));
        assert!(outs.iter().any(|o| o.changed));
        assert_eq!(m.points.iter().map(|p| p.done).collect::<Vec<_>>(), [true, false]);
        // Closed: the ticks show (shifted up, the head is gone) and take nothing.
        let closed = View { movable: false, transparent: true };
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &closed, vec![vec![]]);
        let locked = outs.last().unwrap().boxes[1];
        let before = m.clone();
        let (outs, _) = run_in(&ctx, &mut m, &mut field, &closed, click_at(locked.center()));
        assert!(outs.iter().all(|o| !o.changed));
        assert_eq!(m, before);
        // And back to the text.
        run_in(&ctx, &mut m, &mut field, &OPEN, click_at(at));
        assert_eq!(m.kind, Kind::Text);
        assert_eq!(m.points.len(), 2, "the points stay");
    }

    /// Dragging the head moves the window, dragging the grip resizes it.
    #[test]
    fn the_head_moves_and_the_grip_resizes() {
        let _language = crate::language_lock();
        set_thread_language(Choice::De);
        for (from, drag) in
            [(pos2(60.0, HEAD / 2.0), Drag::Move), (window().right_bottom() - Vec2::splat(GRIP / 2.0), Drag::Resize)]
        {
            let ctx = context();
            let (mut m, mut field) = (memo(), FieldState::default());
            let to = from + vec2(-30.0, -20.0);
            let steps = vec![
                vec![egui::Event::PointerMoved(from)],
                vec![press(from, true)],
                vec![egui::Event::PointerMoved(from + vec2(-10.0, -5.0))],
                vec![egui::Event::PointerMoved(to)],
                vec![press(to, false)],
            ];
            let (outs, _) = run_in(&ctx, &mut m, &mut field, &OPEN, steps);
            assert_eq!(outs.iter().find_map(|o| o.drag), Some(drag));
        }
    }
}
