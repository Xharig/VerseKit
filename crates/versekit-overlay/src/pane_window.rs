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

//! A tab of the overlay pulled out into a window of its own: a further viewport of the same egui context, like the
//! info bar. It never takes the keyboard (the guard of the overlay is hooked into it once it is found), stays on top,
//! has no head, moves by its ground, resizes by its grip and goes back into the tabs by its button (shown under the
//! pointer) or when dropped onto the overlay.

use std::time::{Duration, Instant};

use eframe::egui;
use versekit_core::overlay::{Pointer, Rect};
use versekit_core::overlay_tabs::{MIN_SIZE, Pane};
use versekit_ui::overlay::{self as view, Drag};

use super::info_window::{passes, place_scale};
use super::os;

/// How often the native window is looked for after it was made, before the search gives up.
const LOOKS: u32 = 20;

/// What a step found out for the overlay.
#[derive(Debug, Default, PartialEq)]
pub struct Step {
    /// A move or a resize ended: the window stands here now, to be stored.
    pub store: Option<Rect>,
    /// The player asked to put the part back into the tabs (its button, or dropped onto the overlay).
    pub put_back: bool,
    /// A preset of the dashboard was chosen in the window.
    pub preset: Option<usize>,
    /// A row about an own report was clicked in the window of the hints.
    pub open_reports: bool,
}

/// What the window holds while a drag runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    /// Moving: where the pointer holds the window, from its top left corner.
    Move(i32, i32),
    /// Resizing: the pointer minus the size.
    Resize(i32, i32),
}

pub struct PaneWindow {
    pane: Pane,
    id: egui::ViewportId,
    /// Where the window stands in screen pixels.
    rect: Rect,
    hold: Option<Hold>,
    native: isize,
    looked: u32,
    last_topmost: Instant,
    passing: bool,
    /// How many pixels the window stands taller than its place, so its content stands whole ([`grown_rect`]).
    grow: i32,
    /// Where the window stood in the last frame, its growth with it.
    shown: Rect,
}

impl PaneWindow {
    pub fn new(pane: Pane, rect: Rect) -> PaneWindow {
        PaneWindow {
            pane,
            id: egui::ViewportId::from_hash_of(("versekit-reiter", pane.saved())),
            rect,
            hold: None,
            native: 0,
            looked: 0,
            last_topmost: Instant::now(),
            passing: false,
            grow: 0,
            shown: rect,
        }
    }

    /// Where the window stands on the screen, its growth with it, in screen pixels.
    pub fn shown_rect(&self) -> Rect {
        self.shown
    }

    pub fn pane(&self) -> Pane {
        self.pane
    }

    /// Where the window stands, in screen pixels.
    pub fn rect(&self) -> Rect {
        self.rect
    }

    fn title(&self) -> String {
        let name = versekit_core::language::t(self.pane.text_key());
        versekit_core::language::window_title(&format!("VerseKit {name}"))
    }

    /// One frame of the window: `saved` is where the settings keep it, `movable` whether the lock is open, `overlay`
    /// where the overlay stands (a drop there puts the part back), `others` the other windows of the program it lines
    /// up with when let go beside one.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        ctx: &egui::Context,
        content: &view::View,
        saved: Rect,
        pointer: Option<Pointer>,
        movable: bool,
        auto_through: bool,
        overlay: Rect,
        others: &[Rect],
    ) -> Step {
        let mut out = Step::default();
        if self.hold.is_none() {
            self.rect = saved;
        }
        let ppp = ctx.pixels_per_point().max(0.01);
        let place = place_scale(ctx, self.id, 1.0, ppp);
        let work = super::work_at(self.rect.x + self.rect.w / 2, self.rect.y + self.rect.h / 2);
        // While the player resizes it, the window takes the size of the pointer alone.
        let shown = match self.hold {
            Some(Hold::Resize(..)) => self.rect,
            _ => grown_rect(self.rect, self.grow, work),
        };
        self.shown = shown;
        let area = (shown.x, shown.y, shown.w, shown.h);
        self.passing = passes(movable, auto_through, self.passing, self.hold.is_some(), pointer, area);
        let builder = egui::ViewportBuilder::default()
            .with_title(self.title())
            .with_app_id(versekit_core::paths::WM_CLASS)
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_always_on_top()
            .with_active(false)
            .with_taskbar(false)
            .with_position([shown.x as f32 / place, shown.y as f32 / place])
            .with_inner_size([shown.w as f32 / place, shown.h as f32 / place])
            .with_mouse_passthrough(self.passing)
            .with_visible(self.may_show());
        let pane = self.pane;
        let (drawn, primary_down) = ctx.show_viewport_immediate(self.id, builder, |ui, _| {
            (view::show_alone(ui, content, pane), ui.input(|i| i.pointer.primary_down()))
        });
        out.put_back = drawn.put_back;
        out.preset = drawn.preset;
        out.open_reports = drawn.open_reports;
        if let Some(p) = pointer {
            match drawn.drag {
                Some(Drag::Move) if movable => self.hold = Some(Hold::Move(p.x - shown.x, p.y - shown.y)),
                Some(Drag::Resize) if movable => {
                    // The size seen is where the resize begins; the content tells anew what it lacks after it.
                    self.rect = shown;
                    self.grow = 0;
                    self.hold = Some(Hold::Resize(p.x - shown.w, p.y - shown.h));
                }
                _ => {}
            }
        }
        if self.hold.is_none() {
            let points = drawn.need().map(|need| (need * place).round() as i32);
            let want = next_grow(self.grow, points, overlay_growth_room(self.rect, work));
            if want != self.grow {
                self.grow = want;
                ctx.request_repaint();
            }
        }
        self.follow(ctx, primary_down && movable, pointer, overlay, others, &mut out);
        self.find_native();
        if self.native != 0 && self.last_topmost.elapsed() >= Duration::from_secs(1) {
            os::reassert_topmost(self.native);
            self.last_topmost = Instant::now();
        }
        if !self.may_show() {
            ctx.request_repaint();
        }
        out
    }

    /// The window follows the pointer while a drag runs; let go, its place is stored, or the part goes back into the
    /// tabs when the pointer stands over the overlay.
    fn follow(
        &mut self,
        ctx: &egui::Context,
        held: bool,
        pointer: Option<Pointer>,
        overlay: Rect,
        others: &[Rect],
        out: &mut Step,
    ) {
        let Some(hold) = self.hold else { return };
        if held {
            if let Some(p) = pointer {
                self.rect = held_rect(self.rect, hold, p);
            }
            ctx.request_repaint();
            return;
        }
        self.hold = None;
        let over_overlay = pointer.is_some_and(|p| overlay.contains(p.x, p.y));
        if matches!(hold, Hold::Move(..)) && over_overlay {
            out.put_back = true;
        } else {
            if matches!(hold, Hold::Move(..)) {
                // Like the overlay: let go near an edge of its screen or of another window, onto it, and wholly on
                // the screen under its middle.
                let (cx, cy) = (self.shown.x + self.shown.w / 2, self.shown.y + self.shown.h / 2);
                let screen = versekit_core::screen::monitor_area(cx, cy, false).map(Rect::from_area);
                let work = versekit_core::screen::monitor_area(cx, cy, true).map(Rect::from_area);
                if let (Some(screen), Some(work)) = (screen, work) {
                    self.rect = let_go(self.rect, self.shown, screen, work, others);
                }
            }
            out.store = Some(self.rect);
        }
        ctx.request_repaint();
    }

    /// May the window be on the screen yet? On Windows only once the guard is in (or the search gave up).
    fn may_show(&self) -> bool {
        !cfg!(windows) || self.native != 0 || self.looked >= LOOKS
    }

    /// Looks for the native window a few times after it was made and hooks the guard into it.
    fn find_native(&mut self) {
        if self.native != 0 || self.looked >= LOOKS {
            return;
        }
        self.looked += 1;
        let title = self.title();
        #[cfg(windows)]
        {
            self.native = crate::win::own_window_titled(&title);
            if self.native != 0 {
                crate::win::guard_also(self.native);
            }
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            self.native = super::x11::own_window_named(&title);
            if self.native != 0 {
                super::x11::install(self.native);
            }
        }
        #[cfg(target_os = "macos")]
        let _ = title;
    }
}

/// The window at its place `rect`, `grow` pixels taller downwards, no taller than the work area `work` allows, and
/// moved up where its foot would leave it.
fn grown_rect(rect: Rect, grow: i32, work: Rect) -> Rect {
    let h = rect.h.saturating_add(grow.min(overlay_growth_room(rect, work)).max(0));
    let y = rect.y.min(work.bottom() - h).max(work.y.min(rect.y));
    Rect { y, h, ..rect }
}

/// The place of a window let go after a move: `seen` (its place `rect` with its growth) snaps as the overlay does
/// ([`versekit_core::overlay::snapped_to`]) onto an edge of `screen`, of `work` or of one of the windows `others`,
/// and the place moves along by as much.
fn let_go(rect: Rect, seen: Rect, screen: Rect, work: Rect, others: &[Rect]) -> Rect {
    let snapped = versekit_core::overlay::snapped_to(seen, screen, work, others);
    Rect { x: rect.x + snapped.x - seen.x, y: rect.y + snapped.y - seen.y, ..rect }
}

/// The most the window at `rect` may grow on the work area `work`.
fn overlay_growth_room(rect: Rect, work: Rect) -> i32 {
    versekit_core::overlay::growth_room(rect, work)
}

/// The growth after a frame whose content lacked `need` pixels (less than nought: it had room to spare; `None`: it
/// asks for nothing): the growth so far plus what was lacking, between nought and `room`. A pixel of rounding is no
/// change, so the window does not tremble.
fn next_grow(grow: i32, need: Option<i32>, room: i32) -> i32 {
    let want = need.map_or(0, |need| grow + need).clamp(0, room.max(0));
    if want != 0 && (want - grow).abs() <= 1 { grow } else { want }
}

/// Where a window held by `hold` stands with the pointer at `p`: moved with it, or resized down to [`MIN_SIZE`].
fn held_rect(rect: Rect, hold: Hold, p: Pointer) -> Rect {
    match hold {
        Hold::Move(gx, gy) => Rect::new(p.x - gx, p.y - gy, rect.w, rect.h),
        Hold::Resize(gx, gy) => Rect::new(rect.x, rect.y, (p.x - gx).max(MIN_SIZE.0), (p.y - gy).max(MIN_SIZE.1)),
    }
}

/// Where a part dragged out of the overlay first stands: its last place where it had one, else beside the pointer
/// with the size of the overlay's content.
pub fn first_rect(last: Option<Rect>, pointer: Option<Pointer>, overlay: Rect) -> Rect {
    let size = last.map(|r| (r.w, r.h)).unwrap_or((overlay.w.max(MIN_SIZE.0), (overlay.h / 2).max(MIN_SIZE.1 * 2)));
    match pointer {
        Some(p) => Rect::new(p.x - 24, p.y - 12, size.0, size.1),
        None => last.unwrap_or(Rect::new(overlay.x + overlay.w + 16, overlay.y, size.0, size.1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32, y: i32) -> Pointer {
        Pointer { hidden: false, x, y }
    }

    #[test]
    fn a_held_window_moves_with_the_pointer_and_resizes_no_smaller_than_the_least_size() {
        let rect = Rect::new(100, 100, 300, 200);
        assert_eq!(held_rect(rect, Hold::Move(10, 5), at(500, 400)), Rect::new(490, 395, 300, 200));
        assert_eq!(held_rect(rect, Hold::Resize(0, 0), at(450, 350)), Rect::new(100, 100, 450, 350));
        assert_eq!(held_rect(rect, Hold::Resize(0, 0), at(10, 10)), Rect::new(100, 100, MIN_SIZE.0, MIN_SIZE.1));
    }

    /// A part in a window of its own whose content lacks height grows by as much downwards, up to the foot of the
    /// work area (moving up where it would leave it), and shrinks back once the content has room to spare.
    #[test]
    fn a_part_alone_grows_by_what_its_content_lacks_up_to_the_work_area() {
        let work = Rect::new(0, 0, 1920, 1040);
        let room = overlay_growth_room(Rect::new(100, 100, 300, 200), work);
        assert!(room > 500, "{room}");
        // The content lacks 120 pixels: the window grows by as much, downwards.
        let grow = next_grow(0, Some(120), room);
        assert_eq!(grow, 120);
        assert_eq!(grown_rect(Rect::new(100, 100, 300, 200), grow, work), Rect::new(100, 100, 300, 320));
        // Then it lacks nothing: it stays; a pixel of rounding is no change.
        assert_eq!(next_grow(grow, Some(0), room), 120);
        assert_eq!(next_grow(grow, Some(1), room), 120);
        // It has 50 to spare: it shrinks by as much; without the content asking, it goes back to its place.
        assert_eq!(next_grow(grow, Some(-50), room), 70);
        assert_eq!(next_grow(grow, None, room), 0);
        assert_eq!(next_grow(grow, Some(-500), room), 0);
        // Never beyond the work area: the window low on the screen moves up, the rest rolls.
        let low = Rect::new(100, 800, 300, 200);
        let grow = next_grow(0, Some(5000), overlay_growth_room(low, work));
        let grown = grown_rect(low, grow, work);
        assert!(grown.bottom() <= work.bottom() && grown.y >= work.y, "{grown:?}");
        assert!(grown.h > low.h, "{grown:?}");
    }

    /// A part in a window of its own let go after a move snaps like the overlay: half over the top left corner of the
    /// screen back onto it, a few pixels beside the overlay or another part edge to edge with it; its stored place
    /// keeps its own height, the growth is not stored.
    #[test]
    fn a_part_alone_let_go_snaps_like_the_overlay() {
        let screen = Rect::new(0, 0, 1920, 1080);
        let work = Rect::new(0, 0, 1920, 1032);
        let overlay = Rect::new(600, 200, 400, 500);
        let other = Rect::new(1400, 600, 300, 200);
        // Half over the top left corner, as the dashboard stood: onto the screen.
        let place = Rect::new(-140, -60, 300, 200);
        assert_eq!(let_go(place, place, screen, work, &[overlay, other]), Rect::new(0, 0, 300, 200));
        // 10 pixels right of the overlay: onto its right edge, top to top.
        let place = Rect::new(1010, 205, 280, 200);
        assert_eq!(let_go(place, place, screen, work, &[overlay, other]), Rect::new(1000, 200, 280, 200));
        // 12 pixels left of the other part, its foot 6 above that of the other: onto both.
        let place = Rect::new(1400 - 280 - 12, 594, 280, 200);
        assert_eq!(let_go(place, place, screen, work, &[overlay, other]), Rect::new(1120, 600, 280, 200));
        // Grown by 100: the grown window snaps, its place moves by as much and keeps its height.
        let place = Rect::new(1010, 205, 280, 200);
        let seen = Rect { h: 300, ..place };
        assert_eq!(let_go(place, seen, screen, work, &[overlay]), Rect::new(1000, 200, 280, 200));
        // In the middle, far from all: it stays.
        let place = Rect::new(200, 800, 280, 150);
        assert_eq!(let_go(place, place, screen, work, &[overlay, other]), place);
    }

    #[test]
    fn a_part_pulled_out_stands_beside_the_pointer_with_its_last_size() {
        let overlay = Rect::new(0, 0, 400, 600);
        assert_eq!(first_rect(None, Some(at(900, 300)), overlay), Rect::new(876, 288, 400, 300));
        let last = Some(Rect::new(10, 10, 250, 180));
        assert_eq!(first_rect(last, Some(at(900, 300)), overlay), Rect::new(876, 288, 250, 180));
        assert_eq!(first_rect(last, None, overlay), Rect::new(10, 10, 250, 180));
    }
}
