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

//! The memos of the page "Notes" that the player put over the game: one window of its own for each, a further
//! viewport of the same egui context as the info bar and the parts pulled out of the overlay, but never inside the
//! overlay. Each window stays on top, never takes the keyboard unless its text has the cursor (the guard of the
//! overlay is hooked into it once it is found), passes every click into the game while the lock is closed, and is
//! moved and resized by the player. The memos are those of `notizen.json` ([`versekit_core::memo`]): a change here is
//! written a moment after it was made, a change of the main window is read within a second. The X puts the memo
//! back onto the page only; the overlay never adds or deletes a memo.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use eframe::egui;
use versekit_core::memo::{self, MIN_SIZE, Memo, Memos};
use versekit_core::overlay::{Pointer, Rect};
use versekit_core::paths::Paths;
use versekit_ui::memo_view as view;
use versekit_ui::notes_page::FieldState;
use versekit_ui::overlay::Drag;

use super::info_window::{passes, place_scale};
use super::{os, screens_now, work_at};

/// How often the native window is looked for after it was made, before the search gives up.
const LOOKS: u32 = 20;
/// How long a change waits before it is written, so that typing writes once and not at every letter.
const WRITE_AFTER: Duration = Duration::from_millis(500);
/// How often the file is read anew.
const READ_EVERY: Duration = Duration::from_secs(1);

/// What the window holds while a drag runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    /// Moving: where the pointer holds the window, from its top left corner.
    Move(i32, i32),
    /// Resizing: the pointer minus the size.
    Resize(i32, i32),
}

/// The window of one memo.
struct MemoWindow {
    id: u64,
    viewport: egui::ViewportId,
    hold: Option<Hold>,
    native: isize,
    looked: u32,
    last_topmost: Instant,
    passing: bool,
    /// The window has the keyboard: its text has the cursor.
    typing: bool,
    /// The text has the cursor in this frame (the keyboard is given after the frame, see [`give_keyboard`]).
    wants_typing: bool,
    /// Where the window stood in the last frame, in screen pixels.
    shown: Rect,
    /// Where the cursor of its text stands.
    field: FieldState,
}

impl MemoWindow {
    fn new(id: u64, shown: Rect) -> MemoWindow {
        MemoWindow {
            id,
            viewport: egui::ViewportId::from_hash_of(("versekit-notiz", id)),
            hold: None,
            native: 0,
            looked: 0,
            last_topmost: Instant::now(),
            passing: false,
            typing: false,
            wants_typing: false,
            shown,
            field: FieldState::default(),
        }
    }

    fn title(&self) -> String {
        versekit_core::language::window_title(&format!(
            "{} {}",
            versekit_core::language::t("s_nz_fenstertitel"),
            self.id
        ))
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

    /// Lets the window take the keyboard while its text has the cursor, and gives it back.
    fn allow_typing(&mut self, on: bool) {
        if on == self.typing {
            return;
        }
        self.typing = on;
        if self.native != 0 {
            if !os::allow_typing(self.native, on) && on {
                versekit_core::errors::record("memo_window.keyboard", &"the system refused the keyboard");
            }
        } else if on {
            versekit_core::errors::record("memo_window.keyboard", &"a field has the cursor, no window yet");
        }
    }
}

/// All the windows of the memos over the game and the memos they show.
pub struct MemoWindows {
    memos: Memos,
    windows: Vec<MemoWindow>,
    /// The memos changed here that are not written yet, and since when.
    dirty: HashSet<u64>,
    dirty_since: Option<Instant>,
    read_at: Option<Instant>,
}

impl Default for MemoWindows {
    fn default() -> Self {
        MemoWindows::new()
    }
}

impl MemoWindows {
    pub fn new() -> MemoWindows {
        MemoWindows {
            memos: Memos::default(),
            windows: Vec::new(),
            dirty: HashSet::new(),
            dirty_since: None,
            read_at: None,
        }
    }

    /// How many windows stand (read by the checks).
    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.windows.len()
    }

    /// The memos as they stand here (read by the checks).
    #[cfg(test)]
    pub fn memos(&self) -> &Memos {
        &self.memos
    }

    /// Where the windows stand now, in screen pixels (the other windows a dragged memo lines up with).
    pub fn places(&self) -> Vec<Rect> {
        self.windows.iter().map(|w| w.shown).collect()
    }

    /// Has a window the keyboard?
    pub fn typing(&self) -> bool {
        self.windows.iter().any(|w| w.typing)
    }

    fn mark_dirty(&mut self, id: u64) {
        self.dirty.insert(id);
        self.dirty_since.get_or_insert_with(Instant::now);
    }

    /// Writes what was changed here, at once (where the windows go: the overlay closes, or the player hides them).
    /// Only the part the overlay may change is written, and only into memos the file still has.
    pub fn flush(&mut self, paths: &Paths) {
        if self.dirty.is_empty() {
            return;
        }
        let local = self.memos.clone();
        let ids: Vec<u64> = self.dirty.drain().collect();
        self.dirty_since = None;
        let written = memo::update(paths, |file| {
            for id in ids {
                if let (Some(to), Some(from)) = (file.by_id_mut(id), local.by_id(id)) {
                    to.take_shown_part(from);
                }
            }
        });
        if let Err(error) = written {
            versekit_core::errors::record("memo_window.write", &error);
        }
    }

    /// Reads the file anew; a memo changed here that is not written yet stays as it is here.
    fn read(&mut self, paths: &Paths) {
        let mut file = memo::load(paths);
        for memo in file.items.iter_mut().filter(|m| self.dirty.contains(&m.id)) {
            if let Some(mine) = self.memos.by_id(memo.id) {
                memo.take_shown_part(mine);
            }
        }
        self.memos = file;
        self.read_at = Some(Instant::now());
    }

    /// Takes the memos the file holds now and keeps a window for each memo over the game.
    fn sync(&mut self, paths: &Paths) {
        let due = self.read_at.is_none_or(|at| at.elapsed() >= READ_EVERY);
        let waiting = self.dirty_since.is_some_and(|at| at.elapsed() >= WRITE_AFTER) && !self.typing();
        if waiting || self.dirty_since.is_some_and(|at| at.elapsed() >= WRITE_AFTER * 4) {
            self.flush(paths);
        }
        if due {
            self.read(paths);
        }
        let ids: Vec<u64> = self.memos.over_game().map(|m| m.id).collect();
        for window in self.windows.iter_mut().filter(|w| !ids.contains(&w.id)) {
            window.allow_typing(false);
        }
        self.windows.retain(|w| ids.contains(&w.id));
        let work = screens_now().1;
        for (index, memo) in self.memos.over_game().enumerate() {
            if self.windows.iter().any(|w| w.id == memo.id) {
                continue;
            }
            let place = memo.place.unwrap_or_else(|| memo::first_place(index, work));
            self.windows.push(MemoWindow::new(memo.id, place));
        }
    }

    /// One frame of all windows: shown while `on`, else gone (an immediate viewport not shown in a frame closes).
    /// `movable` is the lock of the overlay, `auto_through` its setting for the game that hides the pointer.
    pub fn step(
        &mut self,
        ctx: &egui::Context,
        paths: &Paths,
        on: bool,
        movable: bool,
        auto_through: bool,
        pointer: Option<Pointer>,
    ) {
        if !on {
            self.flush(paths);
            for window in &mut self.windows {
                window.allow_typing(false);
            }
            self.windows.clear();
            self.read_at = None;
            return;
        }
        self.sync(paths);
        let places = self.places();
        let ppp = ctx.pixels_per_point().max(0.01);
        let scheme = versekit_core::theme::current();
        let mut closed: Vec<u64> = Vec::new();
        let mut changed: Vec<u64> = Vec::new();
        for window in &mut self.windows {
            let Some(memo) = self.memos.by_id_mut(window.id) else { continue };
            let others: Vec<Rect> = places.iter().copied().filter(|r| *r != window.shown).collect();
            let place = memo.place;
            let first = place.unwrap_or(window.shown);
            let step = step_window(ctx, scheme, ppp, window, memo, first, movable, auto_through, pointer, &others);
            if place.is_none() {
                // The first place is kept, so that the memo stays where it was first put.
                memo.place = Some(window.shown);
            }
            if step.changed || place.is_none() {
                changed.push(window.id);
            }
            if step.close {
                memo.over_game = false;
                closed.push(window.id);
            }
        }
        for id in changed.into_iter().chain(closed.iter().copied()) {
            self.mark_dirty(id);
        }
        give_keyboard(&mut self.windows);
        if !closed.is_empty() {
            // Closed: written at once, so that the page shows it, and the window goes.
            for window in self.windows.iter_mut().filter(|w| closed.contains(&w.id)) {
                window.allow_typing(false);
            }
            self.windows.retain(|w| !closed.contains(&w.id));
            self.flush(paths);
        }
    }
}

/// Gives the keyboard to the window that wants it and takes it from the ones that do not, the taking first: the system
/// remembers one window the keyboard goes back to (the game), and a window that takes the keyboard before the other
/// gave it back would be remembered in its place.
fn give_keyboard(windows: &mut [MemoWindow]) {
    for window in windows.iter_mut().filter(|w| !w.wants_typing) {
        window.allow_typing(false);
    }
    for window in windows.iter_mut().filter(|w| w.wants_typing) {
        window.allow_typing(true);
    }
}

/// What one window found out in one frame.
#[derive(Default)]
struct WindowStep {
    changed: bool,
    close: bool,
}

#[allow(clippy::too_many_arguments)]
fn step_window(
    ctx: &egui::Context,
    scheme: &versekit_core::theme::Scheme,
    ppp: f32,
    window: &mut MemoWindow,
    memo: &mut Memo,
    first: Rect,
    movable: bool,
    auto_through: bool,
    pointer: Option<Pointer>,
    others: &[Rect],
) -> WindowStep {
    let mut step = WindowStep::default();
    if window.hold.is_none() {
        window.shown = memo.place.unwrap_or(first);
    }
    let shown = window.shown;
    let zoom = own_zoom(ctx);
    versekit_ui::viewport_zoom::set(ctx, window.viewport, zoom);
    let place = place_scale(ctx, window.viewport, zoom, ppp);
    window.passing = passes(
        movable,
        auto_through,
        window.passing,
        window.hold.is_some() || window.typing,
        pointer,
        (shown.x, shown.y, shown.w, shown.h),
    );
    let builder = egui::ViewportBuilder::default()
        .with_title(window.title())
        .with_app_id(versekit_core::paths::WM_CLASS)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top()
        .with_active(false)
        .with_taskbar(false)
        .with_position([shown.x as f32 / place, shown.y as f32 / place])
        .with_inner_size([shown.w as f32 / place, shown.h as f32 / place])
        .with_mouse_passthrough(window.passing)
        .with_visible(window.may_show());
    let field = &mut window.field;
    let (drawn, primary_down) = ctx.show_viewport_immediate(window.viewport, builder, |ui, _| {
        let mut drawn = view::show(
            ui,
            scheme,
            &view::View { movable, transparent: versekit_ui::renderer::draws_transparent() },
            memo,
            field,
        );
        // The window lost the focus (a click into the game): egui keeps the cursor in the field, but the keyboard is
        // gone, so the cursor goes and the next click into the memo asks for the keyboard anew.
        let lost = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(false))));
        if lost && let Some(id) = ui.memory(|m| m.focused()) {
            ui.memory_mut(|m| m.surrender_focus(id));
            drawn.typing = false;
        }
        (drawn, ui.input(|i| i.pointer.primary_down()))
    });
    step.changed = drawn.changed;
    step.close = drawn.close;
    window.wants_typing = drawn.typing && movable && !drawn.close;
    if let Some(p) = pointer {
        match drawn.drag {
            Some(Drag::Move) if movable => window.hold = Some(Hold::Move(p.x - shown.x, p.y - shown.y)),
            Some(Drag::Resize) if movable => window.hold = Some(Hold::Resize(p.x - shown.w, p.y - shown.h)),
            _ => {}
        }
    }
    if let Some(hold) = window.hold {
        if primary_down && movable {
            if let Some(p) = pointer {
                window.shown = held_rect(shown, hold, p);
            }
            ctx.request_repaint();
        } else {
            window.hold = None;
            if matches!(hold, Hold::Move(..)) {
                window.shown = snapped(window.shown, others);
            }
            memo.place = Some(window.shown);
            step.changed = true;
            ctx.request_repaint();
        }
    }
    window.find_native();
    if window.native != 0 && window.last_topmost.elapsed() >= Duration::from_secs(1) {
        os::reassert_topmost(window.native);
        window.last_topmost = Instant::now();
    }
    if !window.may_show() {
        ctx.request_repaint();
    }
    step
}

/// The zoom of a memo's window relative to the overlay's context: it takes the overlay's size back out, so that the
/// memo is drawn at the scale the screen gives (one pixel per point on a screen at 100 %), as the main window is. At
/// the overlay's size (say 115 %) the letters would stand on parts of pixels and look blurred.
fn own_zoom(ctx: &egui::Context) -> f32 {
    let zoom = ctx.zoom_factor();
    if zoom.is_finite() && zoom > 0.0 { 1.0 / zoom } else { 1.0 }
}

/// Where a window held by `hold` stands with the pointer at `p`: moved with it, or resized down to [`MIN_SIZE`].
fn held_rect(rect: Rect, hold: Hold, p: Pointer) -> Rect {
    match hold {
        Hold::Move(gx, gy) => Rect::new(p.x - gx, p.y - gy, rect.w, rect.h),
        Hold::Resize(gx, gy) => Rect::new(rect.x, rect.y, (p.x - gx).max(MIN_SIZE.0), (p.y - gy).max(MIN_SIZE.1)),
    }
}

/// The window let go after a move: near an edge of the screen under its middle or of another memo it goes onto that
/// edge, and it stands wholly on that screen, as the overlay does.
fn snapped(rect: Rect, others: &[Rect]) -> Rect {
    let (cx, cy) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
    let screen = versekit_core::screen::monitor_area(cx, cy, false).map(Rect::from_area);
    let work =
        versekit_core::screen::monitor_area(cx, cy, true).map(Rect::from_area).unwrap_or_else(|| work_at(cx, cy));
    match screen {
        Some(screen) => versekit_core::overlay::snapped_to(rect, screen, work, others),
        None => rect,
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

    /// Data of its own for one check, the way the other checks of the overlay make it.
    fn data(name: &str) -> (Paths, std::path::PathBuf) {
        let root =
            std::env::temp_dir().join(format!("versekit-notizfenster-{}-{name}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(versekit_core::paths::COPY_DATA_FOLDER)).expect("data folder");
        let host =
            versekit_core::paths::Host::new(versekit_core::pypath::Flavor::native(), &[], &root.to_string_lossy())
                .with_drives(&[]);
        (Paths::for_copy(host, &root.to_string_lossy()).expect("a copy"), root)
    }

    /// Memos as the page writes them: `texts` from the top, the ones named in `out` over the game; their ids.
    fn page_writes(paths: &Paths, texts: &[&str], out: &[usize]) -> Vec<u64> {
        let mut memos = Memos::default();
        for text in texts.iter().rev() {
            memos.add(1);
            memos.set_text(0, text, 1);
        }
        let ids = (0..texts.len()).map(|at| memos.ensure_id(at).expect("a memo")).collect();
        for at in out {
            memos.items[*at].over_game = true;
        }
        memo::save(paths, &memos).expect("written");
        ids
    }

    #[test]
    fn a_window_stands_for_each_memo_over_the_game_and_goes_with_it() {
        let (paths, root) = data("fenster");
        let ids = page_writes(&paths, &["eins", "zwei", "drei"], &[0, 2]);
        let mut windows = MemoWindows::new();
        windows.sync(&paths);
        assert_eq!(windows.count(), 2, "only the memos over the game");
        // The page takes one from the game: its window goes at the next reading; the memo stays.
        memo::update(&paths, |file| file.by_id_mut(ids[0]).expect("eins").over_game = false).expect("written");
        windows.read_at = None;
        windows.sync(&paths);
        assert_eq!(windows.count(), 1);
        assert_eq!(windows.memos().items.len(), 3);
        // The page deletes the other one: its window goes as well.
        memo::update(&paths, |file| file.items.retain(|m| m.id != ids[2])).expect("written");
        windows.read_at = None;
        windows.sync(&paths);
        assert_eq!(windows.count(), 0);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn what_is_changed_here_is_written_without_losing_what_the_page_wrote() {
        let (paths, root) = data("schreiben");
        let ids = page_writes(&paths, &["Erz", "Liste"], &[0]);
        let mine = ids[0];
        let mut windows = MemoWindows::new();
        windows.sync(&paths);
        windows.memos.by_id_mut(mine).expect("mine").edit("Erz: Quantanium", None, None, 5);
        windows.mark_dirty(mine);
        // The page adds a memo on top and changes the other one meanwhile: reading keeps the text changed here.
        memo::update(&paths, |file| {
            file.add(6);
            file.set_text(0, "neu von der Seite", 6);
            file.by_id_mut(ids[1]).expect("Liste").edit("Liste der Seite", None, None, 6);
        })
        .expect("written");
        windows.read(&paths);
        assert_eq!(windows.memos().by_id(mine).expect("mine").text, "Erz: Quantanium", "the change here stays");
        windows.flush(&paths);
        let file = memo::load(&paths);
        assert_eq!(
            file.items.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(),
            ["neu von der Seite", "Erz: Quantanium", "Liste der Seite"]
        );
        assert!(windows.dirty.is_empty() && windows.dirty_since.is_none());
        // A memo the page deleted meanwhile is not brought back by writing.
        windows.memos.by_id_mut(mine).expect("mine").edit("noch mehr", None, None, 7);
        windows.mark_dirty(mine);
        memo::update(&paths, |file| file.items.retain(|m| m.id != mine)).expect("written");
        windows.flush(&paths);
        assert!(memo::load(&paths).by_id(mine).is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    /// The keyboard goes to the window that wants it and away from the others (the taking is done first).
    #[test]
    fn the_keyboard_goes_to_one_window_and_is_taken_from_the_others() {
        let mut windows = vec![MemoWindow::new(1, Rect::default()), MemoWindow::new(2, Rect::default())];
        windows[1].typing = true;
        windows[0].wants_typing = true;
        give_keyboard(&mut windows);
        assert!(windows[0].typing && !windows[1].typing);
        windows[0].wants_typing = false;
        give_keyboard(&mut windows);
        assert!(!windows.iter().any(|w| w.typing));
    }

    /// Whatever size the overlay has, a memo's window draws one point per pixel of the screen's own scale: at the
    /// overlay's 115 % on a screen at 100 % the letters stood on parts of pixels and looked blurred. Its place on the
    /// screen stays where it was asked to be.
    #[test]
    fn a_memo_window_draws_at_the_scale_of_the_screen_whatever_size_the_overlay_has() {
        for (overlay, screen) in [(1.15, 1.0), (1.0, 1.0), (0.8, 1.0), (1.15, 1.5), (1.3, 1.25)] {
            let ctx = egui::Context::default();
            versekit_ui::install(&ctx);
            ctx.set_zoom_factor(overlay);
            // egui takes a new zoom with the next pass, as the overlay's frames do.
            let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
            output.textures_delta.clear();
            assert!((ctx.zoom_factor() - overlay).abs() < 1e-5);
            let viewport = MemoWindow::new(1, Rect::default()).viewport;
            let zoom = own_zoom(&ctx);
            versekit_ui::viewport_zoom::set(&ctx, viewport, zoom);
            let info = egui::ViewportInfo { native_pixels_per_point: Some(screen), ..Default::default() };
            let input = egui::RawInput {
                viewport_id: viewport,
                viewports: std::iter::once((viewport, info)).collect(),
                ..Default::default()
            };
            let mut drawn = 0.0;
            let mut output = ctx.run_ui(input, |ui| drawn = ui.ctx().pixels_per_point());
            output.textures_delta.clear();
            assert!(
                (drawn - screen).abs() < 1e-4,
                "overlay {overlay}, screen {screen}: drawn at {drawn} pixels per point"
            );
            // The place goes to the window system in points of the context, as before.
            let place = place_scale(&ctx, viewport, zoom, 9.0);
            assert!((place - overlay * screen).abs() < 1e-4, "overlay {overlay}, screen {screen}: place scale {place}");
        }
    }

    #[test]
    fn each_memo_has_a_window_title_of_its_own() {
        let (a, b) = (MemoWindow::new(1, Rect::default()), MemoWindow::new(12, Rect::default()));
        assert_ne!(a.title(), b.title());
        assert!(a.title().ends_with(" 1") && b.title().ends_with(" 12"), "{} / {}", a.title(), b.title());
        assert_ne!(a.viewport, b.viewport);
    }
}
