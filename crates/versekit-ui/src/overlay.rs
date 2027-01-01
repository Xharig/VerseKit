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

//! What the overlay draws: its bar with the Lucide buttons, the status,
//! location and update rows, the rows of finds and hints, the grip at the
//! free corner, and the narrow strip that stands for a waiting overlay.
//!
//! The whole window is the overlay. Only the background takes the opacity;
//! text, icons and the accent stay solid. Square schemes draw square with
//! corner brackets, the others rounded.
//!
//! [`show`] draws one frame and returns what was clicked, where the lock
//! sits (it stays clickable while clicks pass through) and the sizes the
//! window needs.

use egui::{
    Align, Color32, CursorIcon, Layout, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use versekit_core::armistice::Zone;
use versekit_core::contested::{LAMPS, Lamp, OverlayLine, Phase};
use versekit_core::contracts::OBJECTIVES_MAX;
use versekit_core::language::{Phrase, t, tf};
use versekit_core::live_contracts::{Behind, Line as ContractLine};
use versekit_core::overlay::{BarSide, Message, Row, Rows, Shown};
pub use versekit_core::overlay_tabs::Pane;
use versekit_core::theme::{Color, IconTint, Scheme};

use crate::widgets::{TabFit, TabSize, corner_marks, rounded_corner_marks};
use crate::{box_radius, color};

/// Height of the bar in points.
pub const BAR_HEIGHT: f32 = 28.0;
/// Side of a button in the bar and of its icon.
pub const BAR_BUTTON: f32 = 24.0;
const BAR_ICON: f32 = 16.0;
/// Height of the waiting strip in points.
pub const STRIP_HEIGHT: f32 = 22.0;
const GRIP: f32 = 18.0;
const PAD: f32 = 8.0;

/// Everything one frame shows.
pub struct View<'a> {
    pub scheme: &'a Scheme,
    pub shown: Shown,
    pub rows: &'a Rows,
    /// The running contracts, as the log says: shown above the rows, nothing while there are none.
    pub contracts: &'a [ContractLine],
    /// The most contracts the game allows at a time, for the head of the bar (`3/10`).
    pub contracts_max: usize,
    /// What stands behind a running contract.
    pub behind: Behind,
    /// Whether a standing bounty contract shows its count of kills.
    pub bounty_line: bool,
    /// The contracts that ended in this session and wait to be taken again, one finished line each ("title ·
    /// available in: 25:00"): in the bar of the contracts, below the running ones.
    pub cooldowns: &'a [String],
    /// The title of the contract the player just hid: a line with the way back, for a few seconds.
    pub hidden: Option<&'a str>,
    /// The refinery jobs, one line each, `true` for a done one: under the contracts, nothing while there are none.
    pub refinery: &'a [(String, bool)],
    /// The lines of the Kartellbank under the jobs, `true` for one that needs the member (the queue); a click on
    /// one opens the bank page of the main window.
    pub bank: &'a [(String, bool)],
    /// A way to start the game is known: the rocket stands in the bar. Without one there is no
    /// button; a button that does nothing is worse than none.
    pub launcher: bool,
    pub status: &'a Message,
    pub location: Option<&'a Phrase>,
    /// The shard of the session in short and the frame rates read from the picture of the game: at the right of the
    /// first line, while the game runs.
    pub shard: Option<&'a str>,
    /// The whole name of the shard, on hover over it.
    pub shard_hint: Option<&'a str>,
    /// The scanned signature with its material in one line, while the scanner reads one and the player asked
    /// for the line (the window above the signature in the game is the usual place).
    pub signature: Option<&'a str>,
    /// What the unit wants of the ores behind that signature ("Die Einheit sucht: …"), under its line.
    pub demand: Option<&'a str>,
    /// A newer version is ready (only shown while the game runs).
    pub update: Option<&'a str>,
    /// Whole days that version has waited, from one day on (`auto_update::days_waiting`): then the line shows with
    /// the game closed too, with the button that installs it now.
    pub update_days: Option<u64>,
    /// The player left or entered an armistice zone just now: a framed notice under the status, while the game runs.
    pub zone: Option<Zone>,
    pub game: bool,
    /// The lock is closed: clicks pass through except on it.
    pub locked: bool,
    pub bar: BarSide,
    /// Which window edges stay put, `(bottom, right)`; the grip sits opposite.
    pub anchored: (bool, bool),
    /// Background opacity, 0.3 … 1.0.
    pub opacity: f32,
    /// Buttons besides the fixed ones: in the bar while there is room,
    /// otherwise behind "⋯".
    pub extras: &'a [Extra],
    /// Extras that do not fit go behind "⋯"; off only for a counter check.
    pub menu: bool,
    /// The area that moves the window lies under the buttons too; on only
    /// for a counter check.
    pub drag_under_buttons: bool,
    /// The line of the Executive Hangar under the status; none while the player did not ask for it.
    pub hangar: Option<&'a OverlayLine>,
    /// The hints of the bar go to a window of their own (only into [`Output::hint`]) instead of a tooltip, which
    /// the overlay's window would cut off where it ends.
    pub hints_outside: bool,
    /// The parts of the content drawn: all but the ones standing in windows of their own, or the one of the tab.
    pub parts: Parts,
    /// The tabs at the top of the content; `None` shows the parts all at once, as before.
    pub tabs: Option<&'a [Pane]>,
    /// The tab shown.
    pub tab: Pane,
    /// The small tiles of the game telemetry; `None` while the dashboard is off.
    pub dashboard: Option<&'a Dashboard>,
    /// The lines the game telemetry gives: the balance in the tab "Sonstiges", the warnings above the tabs; `None`
    /// while the telemetry carries nothing.
    pub telemetry: Option<&'a TelemetryLines>,
    /// The heading for the compass band, while its switch is on and the telemetry sends one (in a vehicle); `None`
    /// shows no band.
    pub compass: Option<f64>,
    /// The band stands in the overlay above the tabs, not in a window of its own.
    pub compass_inside: bool,
    /// The question whether to follow another channel of the game, above everything else; `None` while there is none.
    pub channel: Option<&'a ChannelPrompt>,
    /// An answer to an own report is unread: the text of the line above the tabs.
    pub report_line: Option<&'a str>,
}

/// The question about the channel of the game, with its two answers and their hints.
#[derive(Clone, Debug)]
pub struct ChannelPrompt {
    pub text: String,
    pub yes: String,
    pub yes_hint: String,
    pub no: String,
    pub no_hint: String,
}

/// The lines of the overlay that come from the game telemetry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TelemetryLines {
    /// The balance line, in the tab "Sonstiges".
    pub balance: Option<String>,
    /// The balance of the account of the finance page ("according to the log"), under the live balance's place: stands
    /// only while the telemetry gives no balance; `None` while the player entered none.
    pub balance_log: Option<String>,
    /// The money of today under the balance, with its biggest changes for the hint; `None` while switched off or the
    /// day has no change.
    pub earned: Option<crate::earned_today::Earned>,
    /// The warnings, one framed line each, above the tabs on every tab.
    pub alarms: Vec<Alarm>,
}

/// One warning of the telemetry.
#[derive(Clone, Debug, PartialEq)]
pub struct Alarm {
    /// The Lucide symbol.
    pub icon: &'static str,
    pub text: String,
    /// Red and bold where something is at stake (health); yellow otherwise.
    pub severe: bool,
}

/// Which parts of the content a frame draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts(u8);

impl Parts {
    /// Everything the overlay showed before it had tabs: all but the dashboard.
    pub const CLASSIC: Parts = Parts(0b11011);

    fn bit(pane: Pane) -> u8 {
        1 << Pane::ALL.iter().position(|p| *p == pane).unwrap_or(0)
    }

    pub fn only(pane: Pane) -> Parts {
        Parts(Parts::bit(pane))
    }

    pub fn of(panes: &[Pane]) -> Parts {
        Parts(panes.iter().fold(0, |bits, p| bits | Parts::bit(*p)))
    }

    pub fn has(self, pane: Pane) -> bool {
        self.0 & Parts::bit(pane) != 0
    }
}

/// One small tile of the dashboard, read already.
#[derive(Clone, Debug, PartialEq)]
pub struct DashTile {
    /// The Lucide symbol.
    pub icon: &'static str,
    pub name: String,
    /// The value with its unit, or a dash without one.
    pub value: String,
    /// What the ring around the symbol shows: a share in the colour of its level, or a scale with a mark.
    pub gauge: Option<versekit_core::telemetry::look::Gauge>,
    /// The state of each warning lamp where the tile is the board of lamps (all dark without a reading): the lamps
    /// stand in place of the ring and the symbol.
    pub lamps: Option<[u8; 10]>,
    /// The whole value where `value` is shortened (the full name of the shard): it stands on hover.
    pub whole: Option<String>,
    /// What the view with rows writes instead of `value`, where it has room for more than a small tile.
    pub row: Option<String>,
    /// The value is a text (a place, a name): the row view gives it the room before the name where both do not fit,
    /// and it takes shorter forms of itself ([`versekit_core::telemetry::catalog::place_forms`]) before it is cut.
    pub text: bool,
}

/// The dashboard of the overlay: the presets that show there, the chosen one and its tiles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dashboard {
    /// (place on the board, name) of each preset shown in the overlay.
    pub presets: Vec<(usize, String)>,
    pub chosen: usize,
    pub tiles: Vec<DashTile>,
    /// While no telemetry comes: the tiles stand dimmed, and the text, where there is one, is said over them (empty:
    /// no line).
    pub waiting: Option<String>,
    /// Each tile names its value in small writing over it; off: the symbol and the value alone.
    pub names: bool,
    /// Each value in a row of its own with its name, instead of the small tiles with their rings.
    pub rows: bool,
}

/// The id under which a frame keeps [`View::hints_outside`] for the buttons of the bar.
fn hints_outside_id() -> egui::Id {
    egui::Id::unique("overlay-hinweise-aussen")
}

/// The id under which a frame keeps where the symbol of the hint shown stands ([`Output::hint_rect`]).
fn hint_rect_id() -> egui::Id {
    egui::Id::unique("overlay-hinweis-stelle")
}

/// A tooltip that is never wider than its window: egui wraps it at 500 points, and the overlay is narrower.
fn tooltip(response: Response, text: &str) -> Response {
    // The frame of the tooltip and a margin at both sides.
    let room = response.ctx.content_rect().width() - 4.0 * PAD;
    let width = room.min(response.ctx.global_style().spacing.tooltip_width).max(BAR_BUTTON);
    egui::Tooltip::for_enabled(&response).width(width).show(|ui| {
        ui.set_max_width(width);
        ui.label(text);
    });
    response
}

/// Shows `meaning` on hover: as a tooltip, or, where the view gives its hints to a window of its own, only in `hint`
/// once the pointer rested on it as long as a tooltip waits.
fn hover_hint(ui: &Ui, response: Response, meaning: &str, hint: &mut Option<String>) -> Response {
    // Where the symbol stands: the window of the hint keeps clear of it.
    let remember = |ui: &Ui| {
        let seen = response.rect.intersect(ui.clip_rect());
        let seen = if seen.is_positive() { seen } else { response.rect };
        ui.ctx().data_mut(|d| d.insert_temp(hint_rect_id(), seen));
    };
    if !ui.ctx().data(|d| d.get_temp::<bool>(hints_outside_id())).unwrap_or(false) {
        if response.is_tooltip_open() {
            *hint = Some(meaning.to_string());
            remember(ui);
        }
        return tooltip(response, meaning);
    }
    if response.hovered() {
        let delay = ui.style().interaction.tooltip_delay;
        let still = ui.input(|i| i.pointer.time_since_last_movement());
        if still >= delay {
            *hint = Some(meaning.to_string());
            remember(ui);
        } else {
            ui.ctx().request_repaint_after_secs(delay - still);
        }
    }
    response
}

/// A button besides the fixed ones of the bar.
#[derive(Clone, Debug)]
pub struct Extra {
    pub action: Action,
    /// The Lucide icon.
    pub icon: &'static str,
    /// What it does: the hint on hover and the name for screen readers.
    pub meaning: String,
    pub id: &'static str,
    /// The colour its icon stands in.
    pub tone: Tone,
}

/// The colour of the icon of an extra button, from the colours of the scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Like the other buttons of the bar.
    #[default]
    Normal,
    /// "On": the accent (a switch of the bar, like the lock).
    Lit,
    /// Something happened just now: yellow.
    Flash,
    /// Something is wrong: red.
    Fault,
}

impl Tone {
    /// The colour in scheme `s`; `normal` is the tint of the other buttons.
    pub fn tint(self, s: &Scheme, normal: Color) -> Color {
        match self {
            Tone::Normal => normal,
            Tone::Lit => s.accent,
            Tone::Flash => s.yellow,
            Tone::Fault => s.red,
        }
    }
}

/// What was clicked in the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Quit,
    Clear,
    Fold,
    Lock,
    Rescan,
    /// Brings the main window to the front on the overview.
    Overview,
    /// Starts the game by the way the player has (the rocket); only there while a way is known.
    Launch,
    /// One of the extra buttons, by its id.
    Extra(&'static str),
}

/// A drag that began this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drag {
    /// On the bar: moves the window.
    Move,
    /// On the grip: resizes it.
    Resize,
}

/// What one frame learned.
#[derive(Clone, Debug, Default)]
pub struct Output {
    pub actions: Vec<Action>,
    pub drag: Option<Drag>,
    /// The lock button in window points; `None` while not drawn.
    pub lock: Option<Rect>,
    /// The grip for resizing in window points; `None` while the overlay is not open.
    pub grip: Option<Rect>,
    /// The buttons drawn in the bar and where, in window points.
    pub buttons: Vec<(Action, Rect)>,
    /// The extras behind the closed "⋯".
    pub in_menu: Vec<Action>,
    /// The "⋯" button; `None` while every extra fits.
    pub more: Option<Rect>,
    /// Where the title (or the opened menu) ends on the left.
    pub title_end: f32,
    /// The hint of the bar shown in the last frame: a button's own, or the
    /// one of the free bar.
    pub hint: Option<String>,
    /// Where the symbol of that hint stands, in window points (the visible part of it).
    pub hint_rect: Option<Rect>,
    /// The narrowest window that still shows every button of the bar.
    pub min_width: f32,
    /// The size of the waiting strip.
    pub strip: Vec2,
    /// The row texts drawn this frame (names, hints, the placeholder): what
    /// a check of the content looks for.
    pub drawn: Vec<String>,
    /// Rows of finds and hints wholly in view.
    pub visible_rows: usize,
    /// The contract the player took out of the bar by hand.
    pub hide: Option<String>,
    /// The hide buttons of the contract lines in window points, in the order of the lines.
    pub hide_buttons: Vec<Rect>,
    /// The player chose what stands behind a running contract.
    pub behind: Option<Behind>,
    /// The two choices of it in window points, while the contracts are drawn.
    pub behind_buttons: Vec<(Behind, Rect)>,
    /// The player took the hiding back (the button of the line that says a contract was hidden).
    pub unhide: bool,
    /// That button in window points; `None` while the line is not drawn.
    pub unhide_button: Option<Rect>,
    /// The lines of the contract bar drawn this frame (header, lines, objectives).
    pub contract_texts: Vec<String>,
    /// The lines of contracts that fold, with the title, in window points: a click there shows or hides the
    /// objectives.
    pub fold_buttons: Vec<(String, Rect)>,
    /// How many points the bar of contracts lacks to stand whole above the kept rows ([`ROWS_KEPT`]); less than
    /// nought where it has room to spare. `None` while no contract stands: the window may grow by as much, up to
    /// the edge of its screen, and only beyond that the bar rolls.
    pub contracts_need: Option<f32>,
    /// How many points the small tiles of the dashboard lack to stand whole in the window (above the kept rows where
    /// finds or hints follow); less than nought where they have room to spare. `None` while no tile stands. Unlike
    /// [`Self::contracts_need`] the window does not grow by it: the size the player drew holds, the tiles roll.
    pub dashboard_need: Option<f32>,
    /// A bank line was clicked: the bank page of the main window opens.
    pub open_bank: bool,
    /// The hint "the Basetool waits for you" was clicked: the text key of the row that was clicked.
    pub open_notice: Option<&'static str>,
    /// The line or a row about an own report was clicked: "Meine Meldungen" of the main window opens.
    pub open_reports: bool,
    /// The cross of the line about an answer: it goes until the next start of the program.
    pub hide_report_line: bool,
    /// That line and its cross in window points; `None` while it is not drawn.
    pub report_line: Option<(Rect, Rect)>,
    /// The player asked to install the waiting update now (the button of its line, only while the game is closed).
    pub update_now: bool,
    /// That button in window points, and whether it can be used; `None` while the line is not drawn.
    pub update_button: Option<(Rect, bool)>,
    /// The answer to the question about the channel: `true` to switch, `false` not to be asked again.
    pub channel_answer: Option<bool>,
    /// The two answer buttons in window points, empty while no question stands.
    pub channel_buttons: Vec<Rect>,
    /// A tab was clicked.
    pub tab: Option<Pane>,
    /// A tab was dragged out of the window and let go there, or its button asked for a window of its own.
    pub pull_out: Option<Pane>,
    /// The tabs in window points, for a check.
    pub tab_rects: Vec<(Pane, Rect)>,
    /// The small tiles of the dashboard in window points, for a check.
    pub tile_rects: Vec<Rect>,
    /// A preset of the dashboard was chosen (its place on the board).
    pub preset: Option<usize>,
    /// The window of a part alone: its head began a drag (the window moves), or its button puts it back.
    pub head_drag: bool,
    pub put_back: bool,
}

impl Output {
    /// How many points the window grows by: what the bar of contracts lacks ([`Self::contracts_need`]); `None` while
    /// no contract stands. The dashboard never makes the window grow, so the player can always draw it smaller.
    pub fn need(&self) -> Option<f32> {
        self.contracts_need
    }
}

fn with_alpha(c: Color, opacity: f32) -> Color32 {
    let base = color(c);
    Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (opacity.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The icon at the free corner points where the window can grow.
pub fn grip_icon(anchored: (bool, bool)) -> &'static str {
    match anchored {
        (false, false) => "arrow-down-right",
        (false, true) => "arrow-down-left",
        (true, false) => "arrow-up-right",
        (true, true) => "arrow-up-left",
    }
}

/// Where the grip for resizing sits in the open overlay `rect`: in the corner away from the anchored edges (the
/// window grows to it). Where that corner is on the side of the bar, the grip sits in the same corner right under
/// (or over) the bar, never in it: there it would lie over the buttons of the bar (over the cross).
fn grip_rect(rect: Rect, bar: BarSide, (bottom, right): (bool, bool)) -> Rect {
    let x = if right { rect.min.x + GRIP / 2.0 + 2.0 } else { rect.max.x - GRIP / 2.0 - 2.0 };
    let top_corner = bottom;
    let y = match (top_corner, bar) {
        (true, BarSide::Top) => rect.min.y + BAR_HEIGHT + GRIP / 2.0 + 2.0,
        (true, BarSide::Bottom) => rect.min.y + GRIP / 2.0 + 2.0,
        (false, BarSide::Bottom) => rect.max.y - BAR_HEIGHT - GRIP / 2.0 - 2.0,
        (false, BarSide::Top) => rect.max.y - GRIP / 2.0 - 2.0,
    };
    Rect::from_center_size(pos2(x, y), Vec2::splat(GRIP))
}

/// A button of the bar: only the icon, accent on hover, with its meaning
/// on hover and for screen readers. `hint` takes the meaning while its hint
/// is shown.
#[allow(clippy::too_many_arguments)]
fn bar_button(
    ui: &mut Ui,
    rect: Rect,
    icon: &str,
    tint: Color,
    hover: Color,
    meaning: &str,
    id: impl std::hash::Hash + std::fmt::Debug,
    hint: &mut Option<String>,
) -> Response {
    bar_button_named(ui, rect, icon, tint, hover, meaning, meaning, id, hint)
}

/// [`bar_button`] with a name for screen readers that differs from the hint
/// (the hide buttons of several contracts must not all be called the same).
#[allow(clippy::too_many_arguments)]
fn bar_button_named(
    ui: &mut Ui,
    rect: Rect,
    icon: &str,
    tint: Color,
    hover: Color,
    meaning: &str,
    name: &str,
    id: impl std::hash::Hash + std::fmt::Debug,
    hint: &mut Option<String>,
) -> Response {
    let response = ui.interact(rect, ui.make_persistent_id(("overlay-knopf", id)), Sense::click());
    let tone = if response.hovered() { hover } else { tint };
    // Under the pointer the button gets a field too: a changed color of the icon alone is hard to see.
    if response.hovered() {
        let fill = ui.visuals().widgets.hovered.bg_fill;
        ui.painter().rect_filled(rect.shrink(1.0), 4.0, fill);
    }
    if let Some(image) = crate::icons::image(icon, tone, BAR_ICON) {
        image.paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(BAR_ICON)));
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    hover_hint(ui, response.on_hover_cursor(CursorIcon::PointingHand), meaning, hint)
}

/// The buttons of the bar from the right edge: (action, icon, tint, meaning, id).
fn bar_buttons(view: &View) -> Vec<(Action, &'static str, Color, String, &'static str)> {
    let s = view.scheme;
    let open = view.shown == Shown::Open;
    let normal = s.icon(IconTint::Normal);
    let mut buttons = vec![
        (Action::Quit, "x", normal, t("hinweis_schliessen"), "quit"),
        (Action::Clear, "eraser", normal, t("ov_h_leeren"), "clear"),
        (
            Action::Fold,
            if open { "chevron-up" } else { "chevron-down" },
            normal,
            t(if open { "ov_h_einklappen" } else { "hinweis_ausklappen" }),
            "fold",
        ),
        (
            Action::Lock,
            if view.locked { "lock" } else { "lock-open" },
            if view.locked { s.accent } else { normal },
            t(if view.locked { "hinweis_schloss" } else { "hinweis_schloss_zu" }),
            "lock",
        ),
        (Action::Rescan, "rotate-cw", normal, t("ov_h_neulesen"), "rescan"),
        (Action::Overview, "settings", normal, t("hinweis_einstellungen"), "overview"),
    ];
    // A rocket, no play arrow: a triangle stands for playing a video everywhere, a rocket says "start" and space.
    if view.launcher {
        buttons.push((Action::Launch, "rocket", s.accent, t("s_sp_start"), "launch"));
    }
    buttons
}

/// How many extra buttons stand directly in a bar `width` points wide, when
/// `title` points on the left are taken and `fixed` buttons always stand
/// there. The rest goes behind "⋯", which then takes a place of its own.
pub fn extras_direct(width: f32, title: f32, fixed: usize, extras: usize) -> usize {
    // The small addition keeps a width summed from fractions from losing a place.
    let places = ((width - title - PAD) / BAR_BUTTON + 0.001).floor().max(0.0) as usize;
    let free = places.saturating_sub(fixed);
    if extras <= free { extras } else { free.saturating_sub(1) }
}

/// The room kept between the title and the first button, and the least room in which a cut title is still shown.
const TITLE_GAP: f32 = 6.0;
const TITLE_LEAST: f32 = 24.0;

/// The bar at `rect`: title on the left (a drag moves the window), buttons
/// on the right: the fixed ones, the extras that fit and "⋯" for the rest.
/// While "⋯" is open, the rest stands where the title was. Returns the
/// narrowest width that shows all of it.
fn bar(ui: &mut Ui, rect: Rect, view: &View, out: &mut Output) -> f32 {
    let s = view.scheme;
    let painter = ui.painter().clone();
    let title_font = crate::fonts::bold(TextStyle::Body.resolve(ui.style()).size);
    let title = painter.layout_no_wrap(t("hf_titel"), title_font, color(s.accent));
    let fixed = bar_buttons(view);
    let title_width = PAD + title.size().x + 12.0;
    let direct = match view.menu {
        true => extras_direct(rect.width(), title_width, fixed.len(), view.extras.len()),
        false => view.extras.len(),
    };
    let (shown, hidden) = view.extras.split_at(direct);
    let more_id = ui.make_persistent_id("overlay-mehr");
    if hidden.is_empty() {
        // Nothing behind "⋯": it opens closed when it comes back.
        ui.data_mut(|d| d.remove::<bool>(more_id));
    }
    let open = !hidden.is_empty() && ui.data(|d| d.get_temp::<bool>(more_id)).unwrap_or(false);
    let places = fixed.len() + shown.len() + usize::from(!hidden.is_empty());
    let with_more = fixed.len() + usize::from(!view.extras.is_empty());
    let mut min_width = title_width + with_more as f32 * BAR_BUTTON + PAD;
    // At the narrowest every extra is behind "⋯": the menu opened there takes the place of the title and must fit
    // in the same width, so opening it never widens the window.
    if view.menu && !view.extras.is_empty() {
        let all_hidden = view.extras.len() as f32 * BAR_BUTTON;
        min_width = min_width.max(PAD + all_hidden + 12.0 + with_more as f32 * BAR_BUTTON + PAD);
    }
    if open {
        // The hidden buttons take the place of the title.
        min_width = min_width.max(PAD + hidden.len() as f32 * BAR_BUTTON + 12.0 + places as f32 * BAR_BUTTON + PAD);
    }

    // The free bar between the buttons moves the window. It must not lie
    // under them: it would share their hover, and only the first hint of a
    // layer is shown.
    let buttons_left = rect.max.x - PAD / 2.0 - places as f32 * BAR_BUTTON;
    let free_left = if open { rect.min.x + PAD / 2.0 + hidden.len() as f32 * BAR_BUTTON } else { rect.min.x };
    let free = match view.drag_under_buttons {
        true => rect,
        false => Rect::from_min_max(pos2(free_left, rect.min.y), pos2(buttons_left.max(free_left), rect.max.y)),
    };
    let drag = ui.interact(free, ui.make_persistent_id("overlay-leiste"), Sense::click_and_drag());
    if drag.drag_started() {
        out.drag = Some(Drag::Move);
    }
    hover_hint(ui, drag.on_hover_cursor(CursorIcon::Grab), &t("hinweis_ziehen"), &mut out.hint);

    let y = rect.center().y;
    let hover = s.icon(IconTint::Hover);
    let normal = s.icon(IconTint::Normal);
    let mut close_menu = false;
    if open {
        let mut x = rect.min.x + PAD / 2.0;
        for extra in hidden {
            let r = Rect::from_min_size(pos2(x, y - BAR_BUTTON / 2.0), Vec2::splat(BAR_BUTTON));
            x += BAR_BUTTON;
            out.buttons.push((extra.action, r));
            // Extras have ids of their own: an extra called like a fixed button is another one.
            let tint = extra.tone.tint(s, normal);
            if bar_button(ui, r, extra.icon, tint, hover, &extra.meaning, ("extra", extra.id), &mut out.hint).clicked()
            {
                out.actions.push(extra.action);
                close_menu = true;
            }
        }
        out.title_end = x;
    } else {
        // The title gives way to the buttons: cut with "…" where the room before them is short, gone where not even
        // two letters fit. The buttons all stay.
        let room = buttons_left - TITLE_GAP - (rect.min.x + PAD);
        let font = crate::fonts::bold(TextStyle::Body.resolve(ui.style()).size);
        let shown = if title.size().x <= room {
            Some(title.clone())
        } else {
            let cut = crate::text_fit::in_rows(&painter, &t("hf_titel"), font, color(s.accent), room.max(1.0), 1);
            (room >= TITLE_LEAST && cut.size().x <= room + 0.5).then_some(cut)
        };
        out.title_end = rect.min.x + PAD + shown.as_ref().map_or(-PAD, |galley| galley.size().x);
        if let Some(galley) = shown {
            painter.galley(pos2(rect.min.x + PAD, y - galley.size().y / 2.0), galley, color(s.accent));
        }
        out.in_menu = hidden.iter().map(|e| e.action).collect();
    }

    let mut x = rect.max.x - PAD / 2.0;
    let place = |x: &mut f32| {
        let r = Rect::from_center_size(pos2(*x - BAR_BUTTON / 2.0, y), Vec2::splat(BAR_BUTTON));
        *x -= BAR_BUTTON;
        r
    };
    for (action, icon, tint, meaning, id) in fixed {
        let r = place(&mut x);
        if action == Action::Lock {
            out.lock = Some(r);
        }
        out.buttons.push((action, r));
        if bar_button(ui, r, icon, tint, hover, &meaning, id, &mut out.hint).clicked() {
            out.actions.push(action);
        }
    }
    for extra in shown {
        let r = place(&mut x);
        out.buttons.push((extra.action, r));
        let tint = extra.tone.tint(s, normal);
        if bar_button(ui, r, extra.icon, tint, hover, &extra.meaning, ("extra", extra.id), &mut out.hint).clicked() {
            out.actions.push(extra.action);
        }
    }
    if !hidden.is_empty() {
        let r = place(&mut x);
        out.more = Some(r);
        let (tint, meaning) = if open { (s.accent, t("ov_h_mehr_zu")) } else { (normal, t("ov_h_mehr")) };
        if bar_button(ui, r, "ellipsis", tint, hover, &meaning, "mehr", &mut out.hint).clicked() {
            close_menu = open;
            ui.data_mut(|d| d.insert_temp(more_id, !open));
        }
    }
    if close_menu {
        ui.data_mut(|d| d.insert_temp(more_id, false));
    }
    min_width
}

/// The waiting strip: an eye alone, what it does in its hint.
fn strip(ui: &mut Ui, view: &View, out: &mut Output) {
    let s = view.scheme;
    let rect = ui.max_rect();
    out.strip = vec2(PAD + BAR_ICON + PAD, STRIP_HEIGHT);
    let radius = if s.square || s.flat_gauges { 0.0 } else { STRIP_HEIGHT / 2.0 };
    ui.painter().rect(
        rect,
        radius,
        with_alpha(s.bar, view.opacity.max(0.85)),
        Stroke::new(1.0, color(s.accent)),
        StrokeKind::Inside,
    );
    let y = rect.center().y;
    if let Some(eye) = crate::icons::image("eye", s.accent, BAR_ICON) {
        eye.paint_at(ui, Rect::from_center_size(pos2(rect.min.x + PAD + BAR_ICON / 2.0, y), Vec2::splat(BAR_ICON)));
    }
    let meaning = t("ov_streifen_h");
    let response = ui.interact(rect, ui.make_persistent_id("overlay-streifen"), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &meaning));
    let _ = hover_hint(ui, response, &meaning, &mut out.hint);
}

/// Diameter of a dot of the hangar line and the gap between two.
const DOT: f32 = 9.0;
const DOT_GAP: f32 = 3.0;

/// The line of the Executive Hangar: its short name, five dots and what it does next in the colour of the
/// phase. The text is cut off with "…" where the line ends: the line never widens the window.
fn hangar_line(ui: &mut Ui, s: &Scheme, line: &OverlayLine, out: &mut Output) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(RichText::new(&line.label).small().strong().color(color(s.sub)));
        let width = LAMPS as f32 * DOT + (LAMPS - 1) as f32 * DOT_GAP;
        let (rect, response) = ui.allocate_exact_size(vec2(width, DOT), Sense::hover());
        let green = line.lamps.iter().filter(|lamp| **lamp == Lamp::Green).count();
        let said = tf("s_cz_lampen", &[("0", green.into()), ("1", LAMPS.into())]);
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &said));
        let meaning = tf("ov_h_hangar", &[("0", said.as_str().into())]);
        hover_hint(ui, response, &meaning, &mut out.hint);
        for (i, lamp) in line.lamps.iter().enumerate() {
            let center = pos2(rect.min.x + DOT / 2.0 + i as f32 * (DOT + DOT_GAP), rect.center().y);
            let radius = DOT / 2.0 - 0.5;
            match lamp {
                Lamp::Red => ui.painter().circle_filled(center, radius, color(s.red)),
                Lamp::Green => ui.painter().circle_filled(center, radius, color(s.accent)),
                Lamp::Dark => ui.painter().circle_stroke(center, radius, Stroke::new(1.0, color(s.sub))),
            };
        }
        let tint = match line.phase {
            Some(Phase::Closed) => s.red,
            Some(Phase::Open) => s.accent,
            Some(Phase::Resetting) | None => s.sub,
        };
        ui.add(egui::Label::new(RichText::new(&line.text).small().color(color(tint))).truncate());
    });
    out.drawn.push(format!("{} {}", line.label, line.text));
}

/// The question about the channel: its text and the two answers, in a line that wraps where the window is narrow.
fn channel_prompt(ui: &mut Ui, s: &Scheme, prompt: &ChannelPrompt, out: &mut Output) {
    ui.horizontal_wrapped(|row| {
        row.spacing_mut().item_spacing.x = 6.0;
        row.add(egui::Label::new(RichText::new(&prompt.text).small().strong().color(color(s.accent))).wrap());
        let yes = crate::widgets::Button::new(&prompt.yes, crate::widgets::ButtonKind::Strong, s);
        let yes = row.add(yes);
        out.channel_buttons.push(yes.rect);
        if hover_hint(row, yes, &prompt.yes_hint, &mut out.hint).clicked() {
            out.channel_answer = Some(true);
        }
        let no = crate::widgets::Button::new(&prompt.no, crate::widgets::ButtonKind::Normal, s);
        let no = row.add(no);
        out.channel_buttons.push(no.rect);
        if hover_hint(row, no, &prompt.no_hint, &mut out.hint).clicked() {
            out.channel_answer = Some(false);
        }
    });
    ui.add_space(4.0);
    out.drawn.push(prompt.text.clone());
}

/// The line of an update that has waited `days` whole days, in yellow, with the button that installs it now at its
/// right end. While the game runs the button is grey and its hint says why: the update never comes in the game.
fn update_waiting_line(ui: &mut Ui, s: &Scheme, version: &str, days: u64, game: bool, out: &mut Output) {
    let days = versekit_core::auto_update::days_text(days);
    let text = tf("ov_update_wartet", &[("0", version.into()), ("1", days.into())]);
    let rect = line_with_button(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(&text).small().color(color(s.yellow))).wrap());
    });
    let usable = !game;
    let name = t("s_ul_jetzt");
    let meaning = if usable { name.clone() } else { t("ov_update_nach_spiel") };
    let response = ui.interact(rect, ui.make_persistent_id("overlay-update-jetzt"), Sense::click());
    let tone = if !usable {
        s.sub
    } else if response.hovered() {
        s.fg
    } else {
        s.accent
    };
    if usable && response.hovered() {
        let fill = ui.visuals().widgets.hovered.bg_fill;
        ui.painter().rect_filled(rect.shrink(1.0), 4.0, fill);
    }
    if let Some(image) = crate::icons::image("download", tone, BAR_ICON) {
        image.paint_at(ui, Rect::from_center_size(rect.center(), Vec2::splat(BAR_ICON)));
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Button, usable, &name));
    let response = if usable { response.on_hover_cursor(CursorIcon::PointingHand) } else { response };
    if hover_hint(ui, response, &meaning, &mut out.hint).clicked() && usable {
        out.update_now = true;
    }
    out.update_button = Some((rect, usable));
    out.drawn.push(text);
}

/// The notice of an armistice zone in a frame over the full width: leaving it (weapons are free again) in the color of
/// warnings and in bold, entering it quietly in the house color.
fn zone_notice(ui: &mut Ui, s: &Scheme, zone: Zone, out: &mut Output) {
    let (key, tint) = match zone {
        Zone::Left => ("ov_zone_verlassen", color(s.yellow)),
        Zone::Entered => ("ov_zone_betreten", color(s.accent)),
    };
    let text = t(key);
    egui::Frame::new()
        .fill(tint.gamma_multiply(0.18))
        .stroke(Stroke::new(1.0, tint))
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let label = RichText::new(&text).color(tint);
            ui.add(egui::Label::new(if zone == Zone::Left { label.strong() } else { label }).wrap());
        });
    ui.add_space(2.0);
    out.drawn.push(text);
}

/// A warning of the telemetry in a frame over the full width, its symbol in front: red and bold for what is at
/// stake, yellow for the rest.
fn alarm_line(ui: &mut Ui, s: &Scheme, alarm: &Alarm, out: &mut Output) {
    let tint = if alarm.severe { color(s.red) } else { color(s.yellow) };
    egui::Frame::new()
        .fill(tint.gamma_multiply(0.18))
        .stroke(Stroke::new(1.0, tint))
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(image) =
                    crate::icons::image(alarm.icon, if alarm.severe { s.red } else { s.yellow }, BAR_ICON)
                {
                    ui.add(image);
                }
                let label = RichText::new(&alarm.text).color(tint);
                ui.add(egui::Label::new(if alarm.severe { label.strong() } else { label }).wrap());
            });
        });
    ui.add_space(2.0);
    out.drawn.push(alarm.text.clone());
}

/// The key of the hint of the icon in front of a row: what the green tick, the blue circle, the gold star and the
/// grey "i" mean.
fn row_hint_key(entry: &Row) -> &'static str {
    match entry {
        Row::Found { .. } => "ov_h_zeile_gefunden",
        Row::Hint { .. } => "ov_h_zeile_hinweis",
        Row::Catalog { watch_title: Some(_), .. } => "ov_h_zeile_merkliste",
        Row::Catalog { watch_title: None, .. } => "ov_h_zeile_katalog",
    }
}

/// One row: its icon and its texts, wrapping instead of cutting off.
fn row(ui: &mut Ui, scheme: &Scheme, entry: &Row, locked: bool, out: &mut Output) {
    let meaning = t(row_hint_key(entry));
    let (icon, tint, name, line, line_color) = match entry {
        Row::Found { name, kind, code, time, caught_up } => {
            ("check", scheme.accent, Some(name.clone()), Row::found_line(kind, code, time, *caught_up), scheme.sub)
        }
        Row::Hint { text, .. } => {
            (if report_row(entry) { "bug" } else { "info" }, scheme.sub, None, text.render(), scheme.sub)
        }
        Row::Catalog { name, kind, time, watch_title } => {
            let (icon, tint, first) = match watch_title {
                Some(title) => ("star", scheme.yellow, tf("ov_jetzt_craftbar", &[("0", title.as_str().into())])),
                None => ("circle", scheme.blue, t("neu_craftbar")),
            };
            let parts: Vec<&str> =
                [first.as_str(), kind.as_str(), time.as_str()].into_iter().filter(|p| !p.is_empty()).collect();
            (icon, tint, Some(name.clone()), parts.join(" · "), tint)
        }
    };
    let shown = ui.horizontal_top(|ui| {
        let (icon_rect, icon_response) = ui.allocate_exact_size(vec2(BAR_ICON, BAR_ICON + 2.0), Sense::hover());
        if let Some(image) = crate::icons::image(icon, tint, BAR_ICON - 2.0) {
            image.paint_at(ui, Rect::from_center_size(icon_rect.center(), Vec2::splat(BAR_ICON - 2.0)));
        }
        hover_hint(ui, icon_response, &meaning, &mut out.hint);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(name) = &name {
                let name_color = match entry {
                    Row::Catalog { watch_title: Some(_), .. } => scheme.yellow,
                    _ => scheme.fg,
                };
                ui.add(egui::Label::new(RichText::new(name).color(color(name_color))).wrap());
                out.drawn.push(name.clone());
            } else {
                out.drawn.push(line.clone());
            }
            // The hint that the Basetool waits for the member is a link: a click (never by itself) opens the page.
            let notice = match entry {
                Row::Hint { text: Message::Phrase(p), .. } => {
                    versekit_core::basetool::waiting::HINT_KEYS.into_iter().find(|key| p.key == *key)
                }
                _ => None,
            };
            // With the lock closed the clicks go to the game: nothing looks as if it took one.
            if report_row(entry) && !locked {
                if link(ui, scheme, &line, &t("ov_meldung_oeffnen")) {
                    out.open_reports = true;
                }
            } else if let Some(key) = notice {
                if link(ui, scheme, &line, &t("ov_hinweis_oeffnen")) {
                    out.open_notice = Some(key);
                }
            } else {
                ui.add(egui::Label::new(RichText::new(&line).small().color(color(line_color))).wrap());
            }
        });
    });
    if ui.clip_rect().contains_rect(shown.response.rect) {
        out.visible_rows += 1;
    }
}

/// Whether a row tells about an own report: it opens "Meine Meldungen".
fn report_row(entry: &Row) -> bool {
    matches!(entry, Row::Hint { text: Message::Phrase(p), .. }
        if versekit_core::my_reports::HINT_KEYS.contains(&p.key.as_str()))
}

/// The text of a row as a link; `true` when it was clicked.
fn link(ui: &mut Ui, scheme: &Scheme, line: &str, hint: &str) -> bool {
    let text = RichText::new(line).small().color(color(scheme.accent)).underline();
    let label = egui::Label::new(text).wrap().sense(Sense::click());
    let shown = tooltip(ui.add(label).on_hover_cursor(egui::CursorIcon::PointingHand), hint);
    shown.widget_info(|| WidgetInfo::labeled(Role::Link, true, line));
    shown.clicked()
}

/// The line about an unread answer, above the tabs on every tab: the sign of "Fehler melden", the text as a link and
/// the cross that hides it until the next start. With the lock closed the clicks go to the game: then only the text
/// stands there, without underline and without cross.
fn report_line(ui: &mut Ui, s: &Scheme, text: &str, locked: bool, out: &mut Output) {
    let mut drawn = Rect::NOTHING;
    let right = ui.cursor().left() + ui.available_width();
    let cross_room = if locked { 0.0 } else { BAR_BUTTON + 4.0 };
    let column = (ui.available_width() - cross_room).max(40.0);
    // Room above and below, so that the cross, higher than one line of text, stays inside the row.
    let room = ((BAR_BUTTON - BAR_ICON) / 2.0).max(0.0);
    ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(column);
        ui.add_space(room);
        let shown = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (icon, _) = ui.allocate_exact_size(vec2(BAR_ICON, BAR_ICON), Sense::hover());
            if let Some(image) = crate::icons::image("bug", s.accent, BAR_ICON - 2.0) {
                image.paint_at(ui, Rect::from_center_size(icon.center(), Vec2::splat(BAR_ICON - 2.0)));
            }
            if locked {
                ui.add(egui::Label::new(RichText::new(text).small().color(color(s.accent))).wrap());
            } else if link(ui, s, text, &t("ov_meldung_oeffnen")) {
                out.open_reports = true;
            }
        });
        drawn = shown.response.rect;
        ui.add_space(room);
    });
    let mut cross = Rect::NOTHING;
    if !locked {
        // On the middle of the text, at the right edge.
        cross = Rect::from_center_size(pos2(right - BAR_BUTTON / 2.0, drawn.center().y), Vec2::splat(BAR_BUTTON));
        let meaning = t("ov_meldung_aus");
        let button =
            bar_button_named(ui, cross, "x", s.sub, s.red, &meaning, &meaning, "meldung-zeile-aus", &mut out.hint);
        if button.clicked() {
            out.hide_report_line = true;
        }
    }
    out.report_line = Some((drawn, cross));
    out.drawn.push(text.to_string());
    ui.add_space(2.0);
}

/// The line "earned today": the sum in green (nought or more) or red, its biggest changes on hover. It has no button:
/// the settings alone switch it, so nobody takes it away by a stray click.
fn earned_line(ui: &mut Ui, s: &Scheme, earned: &crate::earned_today::Earned, out: &mut Output) {
    let text = earned.line();
    let tint = if earned.net >= 0 { s.good } else { s.red };
    let hint = earned.hint();
    let label = ui.add(egui::Label::new(RichText::new(&text).small().color(color(tint))).sense(Sense::hover()).wrap());
    hover_hint(ui, label, &hint, &mut out.hint);
    out.drawn.push(text);
}

/// A line of text with one button at the right edge: the text column has a fixed width, so the
/// buttons of several lines stand in one column. Gives the rect of the button; `text` draws the text.
fn line_with_button(ui: &mut Ui, text: impl FnOnce(&mut Ui)) -> Rect {
    let width = ui.available_width();
    let column = (width - BAR_BUTTON - 4.0).max(40.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.allocate_ui_with_layout(vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(column);
            text(ui);
        });
        ui.allocate_exact_size(vec2(BAR_BUTTON, BAR_BUTTON), Sense::hover()).0
    })
    .inner
}

/// The bar of the running contracts: its header, a line for each with the
/// button that takes it out by hand, under it the open objectives indented
/// (at most [`OBJECTIVES_MAX`], the rest counted) or, for a contract that
/// fell silent after a change of server, the grey line that says why.
/// Above them, for a few seconds after a contract was hidden, the line with the way back.
///
/// ⚠ A state, not a history: it shows what runs now and takes no room when
/// nothing does.
fn contracts_bar(ui: &mut Ui, view: &View, out: &mut Output) {
    if view.contracts.is_empty() && view.hidden.is_none() && view.cooldowns.is_empty() {
        return;
    }
    let s = view.scheme;
    let quiet = |ui: &mut Ui, text: &str| {
        ui.add(egui::Label::new(RichText::new(text).small().color(color(s.sub))).wrap());
    };
    if let Some(title) = view.hidden {
        let text = tf("ov_a_ausgeblendet", &[("0", title.into())]);
        let rect = line_with_button(ui, |ui| quiet(ui, &text));
        out.contract_texts.push(text);
        out.unhide_button = Some(rect);
        let meaning = t("s_p9_rueckgaengig");
        let name = tf("ov_a_zurueck_name", &[("0", title.into())]);
        if bar_button_named(ui, rect, "undo-2", s.accent, s.accent, &meaning, &name, "auftrag-zurueck", &mut out.hint)
            .clicked()
        {
            out.unhide = true;
        }
    }
    if view.contracts.is_empty() {
        cooldown_lines(ui, view, out);
        ui.add_space(2.0);
        return;
    }
    let head = contracts_head(versekit_core::live_contracts::running(view.contracts), view.contracts_max);
    head_with_switch(ui, view, out, &head);
    out.contract_texts.push(head);
    let behind = view.behind;
    let folds = |line: &ContractLine| line.complete && !line.grey && !line.goals_below(behind).is_empty();
    // Where one line folds, every title keeps the room of the arrow: the titles stand in one column, the
    // objectives under them indented by as much more.
    let lead = if view.contracts.iter().any(folds) { FOLD_ICON + 2.0 } else { 0.0 };
    let indent = 14.0 + lead;
    for line in view.contracts {
        let text = match line.count {
            0 | 1 => line.shown(behind),
            count => tf("ov_a_zeile_mehrfach", &[("0", count.into()), ("1", line.shown(behind).into())]),
        };
        let further = match line.further_goals(behind) {
            0 => None,
            1 => Some(t("ov_a_ziel_weiteres")),
            n => Some(tf("ov_a_ziele_weitere", &[("0", n.into())])),
        };
        let tone = if line.grey { s.sub } else { s.fg };
        // A contract with every blueprint had folds to its line: its objectives come with a click on it.
        let foldable = folds(line);
        let unfolded = !foldable || goals_unfolded(ui.ctx(), &line.title);
        let mut fold = None;
        // The text column has a fixed width, the button stands at the right edge in every line.
        let rect = line_with_button(ui, |ui| {
            // The field under the pointer goes behind the line, drawn once its place is known.
            let field = ui.painter().add(egui::Shape::Noop);
            let head = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if lead > 0.0 {
                    // The arrow in the middle of the first line of the text.
                    let small = ui.text_style_height(&TextStyle::Small);
                    let (place, _) = ui.allocate_exact_size(vec2(FOLD_ICON, small), Sense::hover());
                    let arrow = if unfolded { "chevron-down" } else { "chevron-right" };
                    if foldable && let Some(image) = crate::icons::image(arrow, s.sub, FOLD_ICON) {
                        image.paint_at(ui, Rect::from_center_size(place.center(), Vec2::splat(FOLD_ICON)));
                    }
                }
                let font = TextStyle::Small.resolve(ui.style());
                let mut job = egui::text::LayoutJob::default();
                job.append(&text, 0.0, egui::TextFormat::simple(font.clone(), color(tone)));
                if let Some(further) = &further {
                    job.append(&format!(" {further}"), 0.0, egui::TextFormat::simple(font, color(s.sub)));
                }
                ui.add(egui::Label::new(job).wrap());
            });
            if foldable {
                fold = Some((head.response.rect, field));
            }
        });
        if let Some((head, field)) = fold {
            let (meaning, name) = match unfolded {
                true => {
                    (t("ov_a_ziele_verbergen"), tf("ov_a_ziele_verbergen_name", &[("0", line.title.as_str().into())]))
                }
                false => (t("ov_a_ziele_zeigen"), tf("ov_a_ziele_zeigen_name", &[("0", line.title.as_str().into())])),
            };
            let response = ui.interact(head, fold_id(&line.title).with("knopf"), Sense::click());
            // Under the pointer or with the focus of the keyboard the line gets the field of the other buttons.
            if response.hovered() || response.has_focus() {
                let fill = ui.visuals().widgets.hovered.bg_fill;
                ui.painter().set(field, egui::Shape::rect_filled(head.expand(1.0), 4.0, fill));
            }
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
            let response = hover_hint(ui, response.on_hover_cursor(CursorIcon::PointingHand), &meaning, &mut out.hint);
            if response.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(fold_id(&line.title), !unfolded));
                ui.ctx().request_repaint();
            }
            out.fold_buttons.push((line.title.clone(), head));
        }
        out.hide_buttons.push(rect);
        let meaning = t("ov_auftrag_weg");
        let name = tf("ov_a_weg_name", &[("0", line.title.as_str().into())]);
        let id = ("auftrag-weg", line.title.as_str());
        // The cross is what hides a tile on the pages of the main window too.
        if bar_button_named(ui, rect, "x", s.sub, s.red, &meaning, &name, id, &mut out.hint).clicked() {
            out.hide = Some(line.title.clone());
        }
        out.contract_texts.push(match further {
            Some(further) => format!("{text} {further}"),
            None => text,
        });
        if let Some(tally) = line.bounty.filter(|_| view.bounty_line) {
            let count = bounty_text(tally);
            ui.horizontal_top(|ui| {
                ui.add_space(indent);
                quiet(ui, &count);
            });
            out.contract_texts.push(count);
        }
        if line.grey {
            let why = t("ov_a_unklar");
            ui.horizontal_top(|ui| {
                ui.add_space(indent);
                quiet(ui, &why);
            });
            out.contract_texts.push(why);
            continue;
        }
        if !unfolded {
            continue;
        }
        let below = line.goals_below(behind);
        for goal in below.iter().take(OBJECTIVES_MAX) {
            ui.horizontal_top(|ui| {
                ui.add_space(indent);
                // An empty circle: still open, as on the blueprint list.
                if let Some(image) = crate::icons::image("circle", s.sub, 10.0) {
                    let circle = ui.add(image.sense(Sense::hover()));
                    hover_hint(ui, circle, &t("ov_h_ziel_offen"), &mut out.hint);
                    ui.add_space(2.0);
                }
                quiet(ui, goal);
            });
            out.contract_texts.push(goal.clone());
        }
        if let Some(rest) = below.len().checked_sub(OBJECTIVES_MAX).filter(|r| *r > 0) {
            let more = tf("ov_ziele_mehr", &[("0", rest.into())]);
            ui.horizontal_top(|ui| {
                ui.add_space(indent);
                quiet(ui, &more);
            });
            out.contract_texts.push(more);
        }
    }
    cooldown_lines(ui, view, out);
    ui.add_space(2.0);
}

/// The head of the contracts with the choice of what stands behind each: at the right of the same line, below it
/// where the overlay is too narrow for both.
fn head_with_switch(ui: &mut Ui, view: &View, out: &mut Output, head: &str) {
    let s = view.scheme;
    let font = TextStyle::Small.resolve(ui.style());
    let names = Behind::ALL.map(|behind| t(behind.text_key()));
    let text = ui.painter().layout_no_wrap(head.to_string(), font, color(s.sub)).size().x;
    let switch: f32 = names.iter().map(|name| crate::channel_switch::segment_width(ui, s, name) + 2.0).sum();
    let beside = text + switch + 12.0 <= ui.available_width();
    let label = |ui: &mut Ui| ui.add(egui::Label::new(RichText::new(head).small().color(color(s.sub))).wrap());
    let mut segments = |ui: &mut Ui| {
        for (behind, name) in Behind::ALL.into_iter().zip(&names) {
            let on = view.behind == behind;
            let hint = t(match behind {
                Behind::Blueprints => "ov_a_hinter_bauplaene_h",
                Behind::Objective => "ov_a_hinter_ziel_h",
            });
            let (rect, clicked) = segment(ui, s, name, on, &hint, &mut out.hint);
            out.behind_buttons.push((behind, rect));
            if clicked && !on {
                out.behind = Some(behind);
            }
        }
    };
    if beside {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            label(ui);
            ui.add_space((ui.available_width() - switch).max(0.0));
            segments(ui);
        });
    } else {
        label(ui);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            segments(ui);
        });
    }
}

/// One choice of the switch in the head of the contracts: where it was drawn and whether it was clicked.
fn segment(
    ui: &mut Ui,
    scheme: &Scheme,
    name: &str,
    on: bool,
    hint_text: &str,
    hint: &mut Option<String>,
) -> (Rect, bool) {
    let response = crate::channel_switch::segment_shape(ui, scheme, name, on, false);
    let response = hover_hint(ui, response, hint_text, hint);
    (response.rect, response.clicked())
}

/// What a standing contract that pays per kill brought in this session; the money is covered in the streamer mode.
fn bounty_text(tally: versekit_core::bounty::Tally) -> String {
    let money = crate::finance_page::money(tally.amount as f64);
    match tally.count {
        0 => t("ov_a_dauer_leer"),
        1 => tf("ov_a_dauer_1", &[("0", money.into())]),
        count => tf("ov_a_dauer", &[("0", i64::from(count).into()), ("1", money.into())]),
    }
}

/// The contracts that wait to be taken again, one quiet line each, under the running ones.
fn cooldown_lines(ui: &mut Ui, view: &View, out: &mut Output) {
    if view.cooldowns.is_empty() {
        return;
    }
    if !view.contracts.is_empty() {
        ui.add_space(2.0);
    }
    for line in view.cooldowns {
        ui.add(egui::Label::new(RichText::new(line).small().color(color(view.scheme.sub))).wrap());
        out.contract_texts.push(line.clone());
    }
}

/// The side of the arrow before a contract that folds.
const FOLD_ICON: f32 = 12.0;

/// Where the session keeps whether the objectives of the contract `title` are unfolded (in the memory of egui,
/// not in a file: a new start folds them again).
fn fold_id(title: &str) -> egui::Id {
    egui::Id::unique(("overlay-auftrag-ziele", title))
}

/// The player unfolded the objectives of the contract `title` in this session.
fn goals_unfolded(ctx: &egui::Context, title: &str) -> bool {
    ctx.data(|d| d.get_temp::<bool>(fold_id(title))).unwrap_or(false)
}

/// The rows of finds the overlay keeps below the contracts: their bar takes what it needs above them.
pub const ROWS_KEPT: f32 = 2.0;

/// The head of the bar of contracts with how many run of the most the game allows (`3/10`).
pub fn contracts_head(running: usize, most: usize) -> String {
    tf("ov_auftraege_kopf_zahl", &[("0", running.into()), ("1", most.into())])
}

/// How many rows the overlay shows on its first start.
pub const DEFAULT_ROWS: usize = 6;

/// The size of the overlay on its first start, in points: the bar, the
/// status and a location line and [`DEFAULT_ROWS`] rows of finds in the
/// text size in use; the width of 4.12.
pub fn default_size(ui: &Ui) -> Vec2 {
    let body = ui.text_style_height(&TextStyle::Body);
    let small = ui.text_style_height(&TextStyle::Small);
    let spacing = ui.spacing().item_spacing.y;
    // A row: name and quiet line, 4 points apart from the next.
    let row = body + small + 4.0;
    // Inner margins of the body, status and location lines, the gap above the rows.
    let lines = 8.0 + 2.0 * (small + spacing) + 4.0;
    vec2(versekit_core::overlay::DEFAULT_WIDTH as f32, BAR_HEIGHT + lines + DEFAULT_ROWS as f32 * row + 4.0)
}

/// The first line with the shard at its right: the shard stays whole, the status is cut with "…" where the room ends.
/// Where the grip sits at the top, its side is kept clear.
fn status_with_shard(
    ui: &mut Ui,
    s: &Scheme,
    status: RichText,
    shard: &str,
    hint: Option<&str>,
    (bottom, right): (bool, bool),
    out: &mut Output,
) {
    let height = ui.text_style_height(&TextStyle::Small);
    ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::right_to_left(Align::Center), |ui| {
        if bottom && !right {
            ui.add_space(GRIP);
        }
        let shown = ui.add(egui::Label::new(RichText::new(shard).small().color(color(s.sub))).extend());
        if let Some(hint) = hint {
            hover_hint(ui, shown, hint, &mut out.hint);
        }
        let rest = (ui.available_width() - if bottom && right { GRIP } else { 0.0 }).max(0.0);
        ui.allocate_ui_with_layout(vec2(rest, height), Layout::left_to_right(Align::Center), |ui| {
            ui.add(egui::Label::new(status).truncate());
        });
    });
}

/// The corners of the bar: rounded like the box where they lie on its edge, square towards the body.
fn bar_corners(radius: egui::CornerRadius, shown: Shown, bar: BarSide) -> egui::CornerRadius {
    let (r, zero) = (radius.nw, 0);
    match (shown, bar) {
        (Shown::Bar | Shown::Strip, _) => radius,
        (Shown::Open, BarSide::Top) => egui::CornerRadius { nw: r, ne: r, sw: zero, se: zero },
        (Shown::Open, BarSide::Bottom) => egui::CornerRadius { nw: zero, ne: zero, sw: r, se: r },
    }
}

/// Draws the overlay over the whole of `ui` and says what happened.
pub fn show(ui: &mut Ui, view: &View) -> Output {
    ui.ctx().data_mut(|d| d.remove::<Rect>(hint_rect_id()));
    let mut out = draw(ui, view);
    if out.hint.is_some() {
        out.hint_rect = ui.ctx().data(|d| d.get_temp::<Rect>(hint_rect_id()));
    }
    out
}

/// [`show`] without the place of the hint.
fn draw(ui: &mut Ui, view: &View) -> Output {
    let mut out = Output::default();
    ui.ctx().data_mut(|d| d.insert_temp(hints_outside_id(), view.hints_outside));
    let s = view.scheme;
    let rect = ui.max_rect();
    ui.style_mut().interaction.selectable_labels = false;
    if view.shown == Shown::Strip {
        strip(ui, view, &mut out);
        return out;
    }

    let radius = box_radius(s);
    ui.painter().rect(
        rect,
        radius,
        with_alpha(s.bg, view.opacity),
        Stroke::new(1.0, color(s.line)),
        StrokeKind::Inside,
    );
    let bar_rect = match (view.shown, view.bar) {
        (Shown::Bar, _) | (_, BarSide::Top) => Rect::from_min_size(rect.min, vec2(rect.width(), BAR_HEIGHT)),
        (_, BarSide::Bottom) => Rect::from_min_max(pos2(rect.min.x, rect.max.y - BAR_HEIGHT), rect.max),
    };
    ui.painter().rect_filled(
        bar_rect.shrink(1.0),
        bar_corners(radius, view.shown, view.bar),
        with_alpha(s.bar, view.opacity),
    );
    out.min_width = bar(ui, bar_rect, view, &mut out);

    if view.shown == Shown::Open {
        let body = if view.bar == BarSide::Top {
            Rect::from_min_max(pos2(rect.min.x, bar_rect.max.y), rect.max)
        } else {
            Rect::from_min_max(rect.min, pos2(rect.max.x, bar_rect.min.y))
        }
        .shrink2(vec2(PAD, 4.0));
        let (bottom, right) = view.anchored;
        // The grip sits at the free corner; text on its row keeps clear of it.
        let grip_rect = grip_rect(rect, view.bar, view.anchored);
        out.grip = Some(grip_rect);
        // The tabs hang at the bar: right under it where it stands on top, right over it where it stands at the
        // bottom; there they take the height they took the frame before (they wrap in a narrow window).
        let mut body = body;
        if let Some(tabs) = view.tabs.filter(|_| view.bar == BarSide::Bottom) {
            let id = egui::Id::unique("overlay-reiter-hoehe");
            let height = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(BAR_HEIGHT);
            let tab_rect = Rect::from_min_max(pos2(body.min.x, body.max.y - height), body.max);
            let mut tab_ui =
                ui.new_child(egui::UiBuilder::new().max_rect(tab_rect).layout(Layout::top_down(Align::Min)));
            tab_row(&mut tab_ui, view, tabs, rect, &mut out);
            let used = tab_ui.min_rect().height();
            if (used - height).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(id, used));
                ui.ctx().request_repaint();
            }
            body.max.y = (tab_rect.min.y - 4.0).max(body.min.y);
        }
        // At the bottom the tabs stand under the body: the line takes the room right above them.
        if let Some(text) = view.report_line.filter(|_| view.bar == BarSide::Bottom) {
            let id = egui::Id::unique("overlay-meldung-hoehe");
            let height = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(BAR_BUTTON);
            let line_rect = Rect::from_min_max(pos2(body.min.x, (body.max.y - height).max(body.min.y)), body.max);
            let mut line_ui =
                ui.new_child(egui::UiBuilder::new().max_rect(line_rect).layout(Layout::top_down(Align::Min)));
            report_line(&mut line_ui, s, text, view.locked, &mut out);
            let used = line_ui.min_rect().height();
            if (used - height).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(id, used));
                ui.ctx().request_repaint();
            }
            body.max.y = (line_rect.min.y - 4.0).max(body.min.y);
        }
        let mut content = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
        if view.bar == BarSide::Top {
            if let Some(text) = view.report_line {
                report_line(&mut content, s, text, view.locked, &mut out);
            }
            if let Some(tabs) = view.tabs {
                tab_row(&mut content, view, tabs, rect, &mut out);
            }
        }
        let keep_clear = |ui: &mut Ui, text: RichText| {
            ui.horizontal(|ui| {
                if bottom && right {
                    ui.add_space(GRIP);
                } else if bottom {
                    // The grip stands at the right end of this line: the text wraps before it.
                    ui.set_max_width((ui.available_width() - GRIP).max(1.0));
                }
                ui.add(egui::Label::new(text).wrap());
            });
        };
        if let Some(prompt) = view.channel {
            channel_prompt(&mut content, s, prompt, &mut out);
        }
        let status = RichText::new(view.status.render()).small().color(color(s.sub));
        match view.shard.filter(|_| view.game) {
            Some(shard) => status_with_shard(&mut content, s, status, shard, view.shard_hint, view.anchored, &mut out),
            None => keep_clear(&mut content, status),
        }
        for alarm in view.telemetry.map(|lines| lines.alarms.as_slice()).unwrap_or_default() {
            alarm_line(&mut content, s, alarm, &mut out);
        }
        if let Some(heading) = view.compass.filter(|_| view.compass_inside) {
            compass_line(&mut content, view, heading, rect, &mut out);
        }
        parts_body(&mut content, view, &mut out);
        grip_and_marks(ui, view, rect, grip_rect, &mut out);
        return out;
    }
    corner_brackets(ui, s, rect, radius);
    out
}

/// The content of the parts in `view.parts`, top down: the notices of the rest, the contracts, the refinery and
/// the bank, the dashboard, then the rows of finds and of hints.
fn parts_body(content: &mut Ui, view: &View, out: &mut Output) {
    let s = view.scheme;
    let (other, contracts) = (view.parts.has(Pane::Other), view.parts.has(Pane::Contracts));
    let (finds, hints) = (view.parts.has(Pane::Blueprints), view.parts.has(Pane::Logs));
    {
        if let Some(zone) = view.zone.filter(|_| view.game && other) {
            zone_notice(content, s, zone, out);
        }
        if let Some(place) = view.location.filter(|_| other) {
            content.add(egui::Label::new(RichText::new(place.to_string()).small().color(color(s.sub))).wrap());
        }
        if let Some(line) = view.signature.filter(|_| other) {
            content.add(egui::Label::new(RichText::new(line).small().color(color(s.accent))).wrap());
            if let Some(wanted) = view.demand {
                content.add(egui::Label::new(RichText::new(wanted).small().color(color(s.fg))).wrap());
            }
        }
        match (view.update.filter(|_| other), view.update_days) {
            (Some(version), Some(days)) => update_waiting_line(content, s, version, days, view.game, out),
            (Some(version), None) if view.game => {
                let text = tf("ov_update", &[("0", version.into())]);
                content.add(egui::Label::new(RichText::new(text).small().color(color(s.accent))).wrap());
            }
            _ => {}
        }
        if let Some(line) = view.hangar.filter(|_| other) {
            hangar_line(content, s, line, out);
        }
        if let Some(balance) = view.telemetry.and_then(|lines| lines.balance.as_deref()).filter(|_| other) {
            content.add(egui::Label::new(RichText::new(balance).small().color(color(s.fg))).wrap());
            out.drawn.push(balance.to_string());
        }
        let live = view.telemetry.is_some_and(|lines| lines.balance.is_some());
        if let Some(logged) = view.telemetry.and_then(|lines| lines.balance_log.as_deref()).filter(|_| other && !live) {
            let label = content
                .add(egui::Label::new(RichText::new(logged).small().color(color(s.fg))).sense(Sense::hover()).wrap());
            hover_hint(content, label, &t("ov_kontostand_log_h"), &mut out.hint);
            out.drawn.push(logged.to_string());
        }
        if let Some(earned) = view.telemetry.and_then(|lines| lines.earned.as_ref()).filter(|_| other) {
            earned_line(content, s, earned, out);
        }
        content.add_space(4.0);
        if contracts && (!view.contracts.is_empty() || view.hidden.is_some() || !view.cooldowns.is_empty()) {
            // The bar takes what it needs; below it stay the lines of the refinery and the bank and
            // [`ROWS_KEPT`] rows of finds. What does not fit is told to the window, which grows by as much;
            // only where it cannot grow further the bar rolls in its own area.
            let small = content.text_style_height(&TextStyle::Small);
            let row = content.text_style_height(&TextStyle::Body) + small + 4.0;
            let line = small + content.spacing().item_spacing.y;
            let gap = |n: usize| if n == 0 { 0.0 } else { n as f32 * line + 4.0 };
            let kept = if finds || hints { ROWS_KEPT * row } else { 0.0 };
            let (refinery, bank) = if other { (view.refinery.len(), view.bank.len()) } else { (0, 0) };
            let below = kept + gap(refinery) + gap(bank);
            let room = (content.available_height() - below).max(48.0);
            let area = ScrollArea::vertical()
                .id_salt("overlay-auftraege")
                .max_height(room)
                .min_scrolled_height(room)
                .auto_shrink([false, true]);
            let shown = crate::widgets::scroll_area_bare(content, s, area, |ui| contracts_bar(ui, view, out));
            out.contracts_need = Some(shown.content_size.y - room);
        }
        let (refinery, bank) = if other { (view.refinery, view.bank) } else { (&[][..], &[][..]) };
        for (line, done) in refinery {
            let tint = if *done { s.accent } else { s.fg };
            content.add(egui::Label::new(RichText::new(line).small().color(color(tint))).truncate());
        }
        if !refinery.is_empty() {
            content.add_space(4.0);
        }
        let open = t("ov_bank_oeffnen");
        for (line, needs) in bank {
            let tint = if *needs { s.accent } else { s.fg };
            let label =
                egui::Label::new(RichText::new(line).small().color(color(tint))).truncate().sense(Sense::click());
            let response = tooltip(content.add(label).on_hover_cursor(egui::CursorIcon::PointingHand), &open);
            if response.clicked() {
                out.open_bank = true;
            }
            out.drawn.push(line.clone());
        }
        if !bank.is_empty() {
            content.add_space(4.0);
        }
        if let Some(dashboard) = view.dashboard.filter(|_| view.parts.has(Pane::Dashboard)) {
            // Below the tiles stay [`ROWS_KEPT`] rows of finds or hints, where they follow.
            let row = content.text_style_height(&TextStyle::Body) + content.text_style_height(&TextStyle::Small) + 4.0;
            let kept = if finds || hints { ROWS_KEPT * row } else { 0.0 };
            dashboard_tiles(content, s, dashboard, kept, out);
            content.add_space(4.0);
        }
        if finds || hints {
            crate::widgets::scroll_area_bare(
                content,
                s,
                ScrollArea::vertical().id_salt("overlay-zeilen").auto_shrink([false, false]),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for entry in view.rows.iter() {
                        let hint = matches!(entry, Row::Hint { .. });
                        if (hint && hints) || (!hint && finds) {
                            row(ui, s, entry, view.locked, out);
                        }
                    }
                },
            );
        }
    }
}

/// The grip at the free corner and the corner marks.
fn grip_and_marks(ui: &mut Ui, view: &View, rect: Rect, grip_rect: Rect, out: &mut Output) {
    let s = view.scheme;
    let (bottom, right) = view.anchored;
    {
        let grip = ui.interact(grip_rect, ui.make_persistent_id("overlay-griff"), Sense::drag());
        if let Some(image) = crate::icons::image(grip_icon(view.anchored), s.accent, GRIP - 2.0) {
            image.paint_at(ui, grip_rect.shrink(1.0));
        }
        if grip.drag_started() {
            out.drag = Some(Drag::Resize);
        }
        let cursor = if bottom == right { CursorIcon::ResizeNwSe } else { CursorIcon::ResizeNeSw };
        grip.widget_info(|| WidgetInfo::labeled(Role::Button, true, t("hinweis_groesse")));
        hover_hint(ui, grip.on_hover_cursor(cursor), &t("hinweis_groesse"), &mut out.hint);
    }
    corner_brackets(ui, s, rect, box_radius(s));
}

/// The accent marks at the corners of the window.
fn corner_brackets(ui: &Ui, s: &Scheme, rect: Rect, radius: egui::CornerRadius) {
    let stroke = Stroke::new(2.0, color(s.accent));
    if s.square {
        for mark in corner_marks(rect) {
            ui.painter().line(mark.to_vec(), stroke);
        }
    } else {
        for mark in rounded_corner_marks(rect, f32::from(radius.nw)) {
            ui.painter().line(mark, stroke);
        }
    }
}

/// The tabs at the bar: a click shows one, a tab dragged out of the window by its name and let go there stands in a
/// window of its own (the hint of the tabs says so).
fn tab_row(ui: &mut Ui, view: &View, tabs: &[Pane], window: Rect, out: &mut Output) {
    let s = view.scheme;
    let hint = t("ov_reiter_h");
    // Small tabs in one line in the width the window shows; when their names do not fit, each gets an equal share
    // and a longer name ends with an ellipsis. They never wrap.
    let left = ui.cursor().left();
    let right = ui.max_rect().right().min(ui.clip_rect().right() - PAD);
    let room = (right - left).max(BAR_BUTTON);
    // The hints that came while their tab was not in sight: a dot with their count at the tab of the hints. The
    // count is always written out; where the room is short, the name of that tab is cut or left out instead.
    let unseen = view.rows.unseen();
    // In front, the hints are seen at once: the number stays there only for what waits to be read.
    let in_sight = view.tab == Pane::Logs && view.rows.standing() == 0;
    let marked = tabs.iter().position(|&pane| pane == Pane::Logs).filter(|_| unseen > 0 && !in_sight);
    let count = if unseen > 9 { "9+".to_string() } else { unseen.to_string() };
    let spoken =
        if unseen == 1 { t("ov_reiter_logs_neu_eins") } else { tf("ov_reiter_logs_neu", &[("0", unseen.into())]) };
    let fits = tab_fits(ui, tabs, room);
    let layout = Layout::left_to_right(Align::Center);
    let mut chosen = None;
    let drawn = ui.allocate_ui_with_layout(vec2(room, 0.0), layout, |row| {
        row.set_max_width(room);
        row.spacing_mut().item_spacing.x = TAB_GAP;
        for (index, &pane) in tabs.iter().enumerate() {
            let name = t(pane.text_key());
            let fit = fits[index];
            let mark = (marked == Some(index)).then_some(crate::widgets::TabMark { shown: &count, spoken: &spoken });
            let tab = crate::widgets::tab_marked(row, s, pane == view.tab, &name, TabSize::Small, fit, mark)
                .interact(Sense::click_and_drag());
            if pane == view.tab {
                chosen = Some(tab.rect);
            }
            out.tab_rects.push((pane, tab.rect));
            if tab.clicked() {
                out.tab = Some(pane);
            }
            if tab.dragged() {
                row.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            if tab.drag_stopped()
                && let Some(at) = row.ctx().pointer_latest_pos()
                && !window.contains(at)
            {
                out.pull_out = Some(pane);
            }
            // A shortened name stands whole in the hint.
            let told = if fit.most.is_finite() { format!("{name}\n{hint}") } else { hint.clone() };
            let told = if mark.is_some() { format!("{spoken}\n{told}") } else { told };
            hover_hint(row, tab, &told, &mut out.hint);
        }
    });
    // The line in the accent under the tabs, open under the chosen one (as every row of folder tabs).
    crate::widgets::tab_row_line(ui, s, drawn.response.rect, chosen);
    ui.add_space(4.0);
}

/// The gap between two tabs of the overlay.
const TAB_GAP: f32 = 2.0;

/// The least room at the sides of a name in a tab of the overlay, left and right together.
const TAB_INSET_TIGHT: f32 = 4.0;

/// How each of `tabs` stands in `room`. The tab of the hints always keeps the room of its count, so that no tab moves
/// when the count comes. Before a name is cut, the room at the sides of all names shrinks. Where that is not enough,
/// the names of the other tabs are cut first, the longest ones first, and the name at the count last.
fn tab_fits(ui: &Ui, tabs: &[Pane], room: f32) -> Vec<TabFit> {
    let full = TabSize::Small.inset();
    let gaps = TAB_GAP * tabs.len().saturating_sub(1) as f32;
    let names: Vec<f32> =
        tabs.iter().map(|pane| (TabSize::Small.width(ui, &t(pane.text_key())) - full).ceil()).collect();
    let hints = tabs.iter().position(|&pane| pane == Pane::Logs);
    let reserve = hints.map_or(0.0, |_| crate::widgets::tab_mark_width(ui, TabSize::Small, Some("9+")).ceil());
    let free = room - gaps - reserve - names.iter().sum::<f32>();
    let inset = (free / tabs.len().max(1) as f32).floor().clamp(TAB_INSET_TIGHT, full);
    let whole = |at: usize| names[at] + inset + if hints == Some(at) { reserve } else { 0.0 };
    let mut fits: Vec<TabFit> = (0..tabs.len())
        .map(|at| TabFit { most: f32::INFINITY, inset, least: if hints == Some(at) { whole(at) } else { 0.0 } })
        .collect();
    if free >= inset * tabs.len() as f32 {
        return fits;
    }
    // Even a cut tab shows the start of its name.
    let floor = inset + 2.0 * TabSize::Small.width(ui, "…") - 2.0 * full;
    let mut left = room - gaps;
    let mut others: Vec<usize> = (0..tabs.len()).filter(|&at| hints != Some(at)).collect();
    if let Some(at) = hints {
        let width = whole(at).min((left - floor * others.len() as f32).max(floor));
        fits[at] = TabFit { most: width, inset, least: width };
        left -= width;
    }
    // The shortest names first: what they do not need goes to the longer ones.
    others.sort_by(|&a, &b| names[a].total_cmp(&names[b]));
    for (done, &at) in others.iter().enumerate() {
        let share = (left / (others.len() - done) as f32).floor();
        if whole(at) <= share {
            left -= whole(at);
        } else {
            fits[at].most = share;
            left -= share;
        }
    }
    fits
}

/// The compass band above the tabs: dragged out of the window and let go there, it stands in a window of its own.
fn compass_line(ui: &mut Ui, view: &View, heading: f64, window: Rect, out: &mut Output) {
    let band = crate::compass_band::band(ui, view.scheme, heading);
    out.drawn.push(versekit_core::telemetry::compass::shown_in(versekit_core::language::current(), heading));
    if band.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    if band.drag_stopped()
        && let Some(at) = ui.ctx().pointer_latest_pos()
        && !window.contains(at)
    {
        out.pull_out = Some(Pane::Compass);
    }
    hover_hint(ui, band.on_hover_cursor(CursorIcon::Grab), &t("ov_kompass_h"), &mut out.hint);
    ui.add_space(4.0);
}

/// The width of a small tile of the dashboard at least.
const MINI_TILE: f32 = 48.0;
const MINI_HEIGHT: f32 = 54.0;

/// The width of a small tile with its name on it.
const TILE_TARGET: f32 = 72.0;

/// The radius of the ring on a small tile and the size of its symbol.
const MINI_RING: f32 = 12.0;
const MINI_SYMBOL: f32 = 11.0;

/// The space a name keeps from the sides of its tile.
const NAME_INSET: f32 = 2.0;

/// The text key of the places where long words of the value names may be divided: words separated by spaces, each
/// place marked with `|`.
const NAME_BREAKS: &str = "tm_trennstellen";

/// `name` as it stands on a tile `cell` wide in the small writing: a word wider than the tile is divided into lines,
/// after a hyphen of its own or with one at a place of [`NAME_BREAKS`]; a word without a fitting place is divided
/// at the last character that fits. The writing is never made smaller and nothing is cut off.
fn name_on_tile(ui: &Ui, name: &str, cell: f32) -> String {
    let font = TextStyle::Small.resolve(ui.style());
    // One point less than the label has: its layout rounds the glyphs.
    let room = cell - 2.0 * NAME_INSET - 1.0;
    let fits =
        |text: &str| ui.painter().layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x <= room;
    let places = t(NAME_BREAKS);
    name.split(' ').map(|word| divided(word, &places, &fits)).collect::<Vec<_>>().join(" ")
}

fn divided(word: &str, places: &str, fits: &impl Fn(&str) -> bool) -> String {
    if fits(word) {
        return word.to_string();
    }
    // Where the word may be divided: (byte, whether a hyphen has to be added).
    let mut at: Vec<(usize, bool)> = word.match_indices('-').map(|(i, _)| (i + 1, false)).collect();
    for entry in places.split_whitespace() {
        if entry.replace('|', "") == word {
            let mut length = 0;
            for part in entry.split('|') {
                length += part.len();
                at.push((length, true));
            }
        }
    }
    let mut lines = Vec::new();
    let mut start = 0;
    while !fits(&word[start..]) {
        let head = |&(i, hyphen): &(usize, bool)| format!("{}{}", &word[start..i], if hyphen { "-" } else { "" });
        let best = at.iter().filter(|(i, _)| *i > start && *i < word.len()).filter(|place| fits(&head(place)));
        let place = best.max_by_key(|(i, _)| *i).copied().or_else(|| {
            let ends = word[start..].char_indices().skip(2).map(|(i, _)| (start + i, true));
            ends.take_while(|place| fits(&head(place))).last()
        });
        let Some(place) = place else { break };
        lines.push(head(&place));
        start = place.0;
    }
    lines.push(word[start..].to_string());
    lines.join("\n")
}

/// The lines `name` takes on a tile `cell` wide, as the label wraps it.
fn name_lines(ui: &Ui, name: &str, cell: f32) -> usize {
    let font = TextStyle::Small.resolve(ui.style());
    let galley = ui.painter().layout(name_on_tile(ui, name, cell), font, Color32::WHITE, cell - 2.0 * NAME_INSET);
    galley.rows.len().max(1)
}

/// How the small tiles stand in `width`: the columns, the width of a tile, its height, and the rows of tiles.
struct TileGrid {
    columns: usize,
    cell: f32,
    height: f32,
    /// The room between the cells, across and down.
    gap: Vec2,
    rows: usize,
    /// What the rows that are taller than `height` add together (the board of lamps in the view with rows).
    extra: f32,
}

const TILE_GAP: f32 = 4.0;

/// The gaps between the cells of the view with rows, across and down.
const ROW_GAP: Vec2 = vec2(6.0, 3.0);
/// The least width of a cell of the view with rows; below two of them the view keeps one column.
const ROW_CELL: f32 = 100.0;

/// The share of a row of the view with rows that a value that is not a text may take; the name keeps the rest.
const VALUE_SHARE: f32 = 2.0 / 3.0;

/// The room between the name and the value of a row.
const VALUE_GAP: f32 = 6.0;

/// The forms the value of a tile takes, from the whole to the shortest: those of a place for a text, else the value.
fn value_forms(tile: &DashTile) -> Vec<String> {
    if tile.text { versekit_core::telemetry::catalog::place_forms(&tile.value) } else { vec![tile.value.clone()] }
}

/// The height of a row in the view with rows; the board of lamps keeps the height of its tile.
const VALUE_ROW: f32 = 22.0;

/// The places of the small tiles in rows of `columns`: (index of the tile, cells it spans). A text value spans two
/// cells where a row has two, so that its writing stands whole. A row is filled without a gap: where a wide tile
/// finds one cell left, the next tile of one cell moves up to it (the order is kept otherwise); with none to move
/// the wide tile takes the one cell. The view with rows and a single column have one cell for each.
fn pack_tiles(tiles: &[DashTile], columns: usize, rows_view: bool) -> Vec<Vec<(usize, usize)>> {
    let wide = |index: usize| !rows_view && columns >= 2 && tiles[index].text;
    let mut rest: Vec<usize> = (0..tiles.len()).collect();
    let mut packed = Vec::new();
    while !rest.is_empty() {
        let (mut row, mut free) = (Vec::new(), columns);
        while free > 0 && !rest.is_empty() {
            let first = rest[0];
            let span = if wide(first) { 2 } else { 1 };
            if span <= free {
                row.push((first, span));
                free -= span;
                rest.remove(0);
            } else {
                let filler = rest.iter().position(|&index| !wide(index)).unwrap_or(0);
                row.push((rest.remove(filler), 1));
                free -= 1;
            }
        }
        packed.push(row);
    }
    packed
}

impl TileGrid {
    /// The tiles of `dashboard` in `width`: as many columns as tiles of [`TILE_TARGET`] fit (of [`MINI_TILE`] without
    /// names), each exactly that wide and the rows from the left, never stretched across the window; a long name is
    /// divided into lines instead of widening the tiles ([`name_on_tile`]). Each tile is as tall as the name that takes the most
    /// lines needs.
    fn of(ui: &Ui, dashboard: &Dashboard, width: f32) -> TileGrid {
        if dashboard.rows {
            let columns = if width >= 2.0 * ROW_CELL + ROW_GAP.x { 2 } else { 1 };
            let cell = (width - (columns - 1) as f32 * ROW_GAP.x) / columns as f32;
            let lamps =
                dashboard.tiles.chunks(columns).filter(|row| row.iter().any(|tile| tile.lamps.is_some())).count();
            let extra = lamps as f32 * (MINI_HEIGHT - VALUE_ROW);
            let rows = dashboard.tiles.len().div_ceil(columns);
            return TileGrid { columns, cell, height: VALUE_ROW, gap: ROW_GAP, rows, extra };
        }
        let cell = if dashboard.names { TILE_TARGET } else { MINI_TILE }.min(width);
        let columns = (((width + TILE_GAP) / (cell + TILE_GAP)).floor() as usize).max(1);
        // A named tile is as many lines of small writing taller as its longest name takes.
        let height = if dashboard.names {
            let lines = dashboard.tiles.iter().map(|tile| name_lines(ui, &tile.name, cell)).max().unwrap_or(1);
            MINI_HEIGHT + lines as f32 * ui.text_style_height(&TextStyle::Small) + 2.0
        } else {
            MINI_HEIGHT
        };
        TileGrid {
            columns,
            cell,
            height,
            gap: Vec2::splat(TILE_GAP),
            rows: pack_tiles(&dashboard.tiles, columns, false).len(),
            extra: 0.0,
        }
    }

    /// The height of all rows with the gap under each.
    fn total(&self) -> f32 {
        self.rows as f32 * (self.height + self.gap.y) + self.extra
    }
}

/// The dashboard: the presets as one slim line of small names (the chosen one green, a click chooses), then the
/// values of the chosen preset as small tiles. `kept` is the height that stays for the rows below. Tiles that do not
/// fit tell the window by how much ([`Output::dashboard_need`]); they roll in their own area.
fn dashboard_tiles(ui: &mut Ui, s: &Scheme, dashboard: &Dashboard, kept: f32, out: &mut Output) {
    if dashboard.presets.len() > 1 {
        ui.horizontal_wrapped(|row| {
            row.spacing_mut().item_spacing = vec2(8.0, 0.0);
            for (index, name) in &dashboard.presets {
                let tone = if *index == dashboard.chosen { s.accent } else { s.sub };
                let label = egui::Label::new(RichText::new(name).small().color(color(tone))).sense(Sense::click());
                let response = row.add(label).on_hover_cursor(CursorIcon::PointingHand);
                if response.clicked() {
                    out.preset = Some(*index);
                }
            }
        });
        ui.add_space(2.0);
    }
    if let Some(waiting) = &dashboard.waiting {
        // The line above the tiles, which stay in their place dimmed and with "–" until the telemetry comes; an
        // empty one draws no line, the tiles stand directly under the presets.
        if !waiting.is_empty() {
            ui.add(egui::Label::new(RichText::new(waiting).small().color(color(s.sub))).wrap());
            out.drawn.push(waiting.clone());
            ui.add_space(4.0);
        }
        if dashboard.tiles.is_empty() {
            return;
        }
    }
    if dashboard.tiles.is_empty() {
        let empty = t("ov_dash_leer");
        ui.add(egui::Label::new(RichText::new(&empty).small().color(color(s.sub))).wrap());
        out.drawn.push(empty);
        return;
    }
    // The width the window shows: a row above that does not wrap (the tabs of a narrow overlay) widens the content
    // beyond the window, and the tiles would follow it out.
    let right = ui.max_rect().right().min(ui.clip_rect().right() - PAD);
    let width = (right - ui.cursor().left()).max(MINI_TILE);
    let room = (ui.available_height() - kept).max(48.0);
    let grid = TileGrid::of(ui, dashboard, width);
    out.dashboard_need = Some(grid.total() - room);
    if grid.total() <= room {
        tile_rows(ui, s, dashboard, &grid, width, out);
        return;
    }
    // Rolling: the bar of the area takes its width from the tiles.
    let width = (width - crate::widgets::SCROLL_WIDTH - 2.0).max(MINI_TILE);
    let grid = TileGrid::of(ui, dashboard, width);
    let area = ScrollArea::vertical()
        .id_salt("overlay-dashboard")
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, true]);
    crate::widgets::scroll_area_bare(ui, s, area, |ui| tile_rows(ui, s, dashboard, &grid, width, out));
}

/// The rows of tiles of `grid`, `width` wide; each row is laid out as a whole and its tiles placed in it, so the gaps
/// and the right edge are exact.
fn tile_rows(ui: &mut Ui, s: &Scheme, dashboard: &Dashboard, grid: &TileGrid, width: f32, out: &mut Output) {
    ui.spacing_mut().item_spacing.y = 0.0;
    for row in pack_tiles(&dashboard.tiles, grid.columns, dashboard.rows) {
        let lamps = dashboard.rows && row.iter().any(|&(index, _)| dashboard.tiles[index].lamps.is_some());
        let height = if lamps { MINI_HEIGHT } else { grid.height };
        let (line, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let mut column = 0;
        for (index, span) in row {
            let left = line.left() + column as f32 * (grid.cell + grid.gap.x);
            let wide = grid.cell * span as f32 + grid.gap.x * (span - 1) as f32;
            let rect = Rect::from_min_size(pos2(left, line.top()), vec2(wide, height));
            column += span;
            let tile = &dashboard.tiles[index];
            if dashboard.rows {
                value_row(ui, s, tile, rect, index, dashboard, out);
            } else {
                mini_tile(ui, s, tile, rect, index, dashboard, out);
            }
        }
        ui.add_space(grid.gap.y);
    }
}

/// What a tile says on hover: its name and value, the whole value below where the tile shows it shortened.
fn tile_meaning(tile: &DashTile) -> String {
    let meaning = format!("{}: {}", tile.name, tile.value);
    match &tile.whole {
        Some(whole) => format!("{meaning}\n{whole}"),
        None => meaning,
    }
}

/// One value as a compact row: the symbol in the accent colour, the name (cut where it does not fit, whole on
/// hover) and the value at the right; the board of lamps fills its row. While the board waits for the telemetry
/// the symbol and the value are dimmed.
fn value_row(ui: &mut Ui, s: &Scheme, tile: &DashTile, rect: Rect, place: usize, board: &Dashboard, out: &mut Output) {
    let dim = board.waiting.is_some();
    let response = ui.interact(rect, ui.make_persistent_id(("overlay-zeile-wert", place)), Sense::hover());
    out.tile_rects.push(rect);
    let radius = crate::control_radius(s);
    ui.painter().rect(rect, radius, color(s.surface), Stroke::new(1.0, color(s.line)), StrokeKind::Inside);
    let inner = rect.shrink2(vec2(6.0, 2.0));
    if let Some(lamps) = tile.lamps {
        let time = ui.input(|i| i.time);
        crate::telemetry_board::lamp_board(ui, s, inner, lamps, time, false);
    } else {
        let tint = if dim { s.sub } else { crate::telemetry_board::symbol_colour(s, tile.gauge) };
        let symbol_rect =
            Rect::from_center_size(pos2(inner.left() + MINI_SYMBOL / 2.0, inner.center().y), Vec2::splat(MINI_SYMBOL));
        if let Some(symbol) = crate::icons::image(tile.icon, tint, MINI_SYMBOL) {
            symbol.paint_at(ui, symbol_rect);
        }
        let font = TextStyle::Small.resolve(ui.style());
        let ink = color(if dim { s.sub } else { s.fg });
        let name_left = symbol_rect.right() + 4.0;
        let room = inner.right() - name_left;
        let forms = value_forms(tile);
        let width_of = |text: &str| ui.painter().layout_no_wrap(text.to_string(), font.clone(), ink).size().x;
        let name_width = ui.painter().layout_no_wrap(tile.name.clone(), font.clone(), ink).size().x;
        // The longer form of a row stands where the whole name stays beside it.
        let longer = tile.row.as_ref().filter(|row| name_width + VALUE_GAP + width_of(row) <= room);
        let value = longer.unwrap_or(&tile.value);
        // A text takes the first of its forms that stands beside the whole name; where none does, the name gives way
        // and the value takes the row. Any other value keeps up to two thirds of the row, the name takes the rest.
        let beside = forms.iter().find(|form| name_width + VALUE_GAP + width_of(form) <= room);
        let (name_shown, galley) = match (tile.text, beside) {
            (true, Some(form)) => {
                (true, crate::text_fit::fit_forms(ui.painter(), std::slice::from_ref(form), font, ink, room))
            }
            (true, None) => (false, crate::text_fit::fit_forms(ui.painter(), &forms, font, ink, room)),
            (false, _) => (true, crate::text_fit::in_rows(ui.painter(), value, font, ink, room * VALUE_SHARE, 1)),
        };
        let value = Rect::from_min_size(
            pos2(inner.right() - galley.size().x, inner.center().y - galley.size().y / 2.0),
            galley.size(),
        );
        out.drawn.push(galley.text().to_string());
        ui.painter().galley(value.min, galley, ink);
        if name_shown {
            let line = ui.text_style_height(&TextStyle::Small);
            let name_rect = Rect::from_min_max(
                pos2(name_left, inner.center().y - line / 2.0),
                pos2((value.left() - VALUE_GAP).max(name_left + 2.0), inner.center().y + line / 2.0),
            );
            // Placed without moving the cursor of the rows.
            ui.place(Rect::from_min_size(name_rect.min, name_rect.size()), |ui: &mut Ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&tile.name).small().color(color(s.sub))).truncate())
                })
                .inner
            });
            out.drawn.push(tile.name.clone());
        }
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{} {}", tile.name, tile.value)));
    hover_hint(ui, response, &tile_meaning(tile), &mut out.hint);
}

/// One small tile in `rect`: the symbol in its ring, its name small under it where the board names its tiles, the
/// value at the bottom; the name and the value on hover always. While the board waits for the telemetry the symbol
/// and the value are dimmed.
fn mini_tile(ui: &mut Ui, s: &Scheme, tile: &DashTile, rect: Rect, place: usize, board: &Dashboard, out: &mut Output) {
    let named = board.names;
    let dim = board.waiting.is_some();
    let response = ui.interact(rect, ui.make_persistent_id(("overlay-kachel", place)), Sense::hover());
    out.tile_rects.push(rect);
    let radius = crate::control_radius(s);
    ui.painter().rect(rect, radius, color(s.surface), Stroke::new(1.0, color(s.line)), StrokeKind::Inside);
    // The ring with its mark stays clear of the edge of the tile at every value.
    let reach = crate::telemetry_board::RING_REACH;
    let center = pos2(rect.center().x, rect.top() + 4.0 + reach + MINI_RING);
    let line = ui.text_style_height(&TextStyle::Small);
    let value_rect = Rect::from_min_max(
        pos2(rect.left() + NAME_INSET, rect.bottom() - line - 4.0),
        pos2(rect.right() - NAME_INSET, rect.bottom() - 2.0),
    );
    let name_rows = if named { name_lines(ui, &tile.name, rect.width()) as f32 } else { 0.0 };
    // The board of lamps has no line for the value: its lamps stand down to the name (or the edge) and say the count
    // on hover.
    let name_top = if tile.lamps.is_some() { rect.bottom() - 3.0 } else { value_rect.top() } - 1.0 - name_rows * line;
    if let Some(lamps) = tile.lamps {
        let board = Rect::from_min_max(
            pos2(rect.left() + NAME_INSET, rect.top() + 4.0),
            pos2(rect.right() - NAME_INSET, if named { name_top - 1.0 } else { rect.bottom() - 4.0 }),
        );
        let time = ui.input(|i| i.time);
        crate::telemetry_board::lamp_board(ui, s, board, lamps, time, false);
    } else {
        crate::telemetry_board::ring(ui, s, center, MINI_RING, tile.gauge);
        let tint = if dim { s.sub } else { crate::telemetry_board::symbol_colour(s, tile.gauge) };
        if let Some(symbol) = crate::icons::image(tile.icon, tint, MINI_SYMBOL) {
            symbol.paint_at(ui, Rect::from_center_size(center, Vec2::splat(MINI_SYMBOL)));
        }
        // Placed without moving the cursor of the row: the row itself says where the next one starts.
        let ink = color(if dim { s.sub } else { s.fg });
        if tile.text {
            // A text takes the first of its forms that fits the tile, else the shortest cut in the middle.
            let font = TextStyle::Small.resolve(ui.style());
            let forms = value_forms(tile);
            let galley = crate::text_fit::fit_forms(ui.painter(), &forms, font, ink, value_rect.width());
            let at = pos2(value_rect.center().x - galley.size().x / 2.0, value_rect.top());
            ui.painter().galley(at, galley, ink);
        } else {
            ui.place(value_rect, egui::Label::new(RichText::new(&tile.value).small().color(ink)).truncate());
        }
    }
    if named {
        // Whole, wrapped into as many lines as it takes: the tile is wide and tall enough for it ([`TileGrid::of`]).
        let shown = name_on_tile(ui, &tile.name, rect.width());
        let name_rect = Rect::from_min_max(
            pos2(value_rect.left(), name_top),
            pos2(value_rect.right(), name_top + name_rows * line),
        );
        // Centred, not justified: a justified layout spreads the letters of a wrapped first line over the width.
        let name = egui::Label::new(RichText::new(shown).small().color(color(s.sub))).wrap();
        ui.new_child(egui::UiBuilder::new().max_rect(name_rect).layout(Layout::top_down(Align::Center))).add(name);
        out.drawn.push(tile.name.clone());
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{} {}", tile.name, tile.value)));
    out.drawn.push(tile.value.clone());
    hover_hint(ui, response, &tile_meaning(tile), &mut out.hint);
}

/// A part of the overlay in a window of its own, without a head: the content of the part fills the window, dragging
/// an empty spot moves the window, the way back into the tabs shows while the pointer is over the window, the grip
/// stands at the lower right. The compass fills the window with its band.
pub fn show_alone(ui: &mut Ui, view: &View, pane: Pane) -> Output {
    let mut out = Output::default();
    ui.ctx().data_mut(|d| d.insert_temp(hints_outside_id(), false));
    let s = view.scheme;
    let rect = ui.max_rect();
    ui.style_mut().interaction.selectable_labels = false;
    let radius = box_radius(s);
    ui.painter().rect(
        rect,
        radius,
        with_alpha(s.bg, view.opacity),
        Stroke::new(1.0, color(s.line)),
        StrokeKind::Inside,
    );
    if pane == Pane::Compass {
        compass_alone(ui, view, rect, &mut out);
        return out;
    }
    // The ground comes first: everything of the content lies above it and keeps its own clicks.
    let grab = ui.interact(rect, ui.make_persistent_id(("overlay-teil-grund", pane.saved())), Sense::drag());
    if grab.drag_started() {
        out.drag = Some(Drag::Move);
        out.head_drag = true;
    }
    let grab = grab.on_hover_cursor(CursorIcon::Grab);
    hover_hint(ui, grab, &t("ov_reiter_fenster_h"), &mut out.hint);
    let body = rect.shrink2(vec2(PAD, 4.0));
    let alone = View { parts: Parts::only(pane), tabs: None, tab: pane, anchored: (false, false), ..*view };
    let mut content = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
    parts_body(&mut content, &alone, &mut out);
    way_back(ui, view, rect, pane, &mut out);
    let grip = grip_rect(rect, BarSide::Top, (false, false));
    out.grip = Some(grip);
    grip_and_marks(ui, &alone, rect, grip, &mut out);
    out
}

/// The way back into the tabs at the upper right of a part alone, there while the pointer is over the window.
fn way_back(ui: &mut Ui, view: &View, rect: Rect, pane: Pane, out: &mut Output) {
    if !ui.rect_contains_pointer(rect) {
        return;
    }
    let s = view.scheme;
    let back_rect =
        Rect::from_min_size(pos2(rect.right() - BAR_BUTTON - 2.0, rect.top() + 2.0), Vec2::splat(BAR_BUTTON));
    // On its own ground, so the symbol reads over whatever stands there.
    ui.painter().rect_filled(back_rect, crate::control_radius(s), color(s.bar));
    let meaning = t("ov_reiter_zurueck");
    if bar_button(
        ui,
        back_rect,
        "undo-2",
        s.sub,
        s.accent,
        &meaning,
        ("overlay-teil-zurueck", pane.saved()),
        &mut out.hint,
    )
    .clicked()
    {
        out.put_back = true;
    }
}

/// The compass in a window of its own, without a head: the band in the whole window (dragging it moves the window),
/// the way back at the upper right while the pointer is over the window, the grip at the lower right.
fn compass_alone(ui: &mut Ui, view: &View, rect: Rect, out: &mut Output) {
    let s = view.scheme;
    let body = rect.shrink2(vec2(PAD, 4.0));
    let mut content = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
    if let Some(heading) = view.compass {
        let band = crate::compass_band::band(&mut content, s, heading);
        out.drawn.push(versekit_core::telemetry::compass::shown_in(versekit_core::language::current(), heading));
        if band.drag_started() {
            out.drag = Some(Drag::Move);
            out.head_drag = true;
        }
        let band = band.on_hover_cursor(CursorIcon::Grab);
        hover_hint(ui, band, &t("ov_reiter_fenster_h"), &mut out.hint);
    }
    way_back(ui, view, rect, Pane::Compass, out);
    let alone =
        View { parts: Parts::only(Pane::Compass), tabs: None, tab: Pane::Compass, anchored: (false, false), ..*view };
    let grip = grip_rect(rect, BarSide::Top, (false, false));
    out.grip = Some(grip);
    grip_and_marks(ui, &alone, rect, grip, out);
}
#[cfg(test)]
mod tests {
    use super::*;
    use egui::Pos2;
    use versekit_core::telemetry::look::{Gauge, Tone as GaugeTone};
    use versekit_core::{language, streamer, theme};

    /// The shard tile shows the short name; its hover names the whole one, a tile without it only name and value.
    #[test]
    fn a_shortened_tile_names_the_whole_value_on_hover() {
        let mut tile = DashTile {
            row: None,
            icon: "server",
            name: "Shard".into(),
            value: "PTU use1b · 010".into(),
            gauge: None,
            lamps: None,
            whole: Some("ptu_use1b_13459838_010".into()),
            text: false,
        };
        assert_eq!(tile_meaning(&tile), "Shard: PTU use1b · 010\nptu_use1b_13459838_010");
        tile.whole = None;
        assert_eq!(tile_meaning(&tile), "Shard: PTU use1b · 010");
    }

    fn rows() -> Rows {
        let mut rows = Rows::default();
        rows.push(
            Row::Found {
                name: "Ultra-Fine Kühler".into(),
                kind: "Kühler".into(),
                code: "Militär · S2 · A".into(),
                time: "12:00:00".into(),
                caught_up: false,
            },
            20,
        );
        rows.push(Row::Hint { text: Message::Plain("Ein Hinweis".into()), contract: None }, 20);
        rows
    }

    /// Draws one frame of `size` points and returns its output and the texts painted.
    fn frame(view: &View, size: Vec2, pointer: Option<Pos2>) -> (Output, Vec<String>) {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, view.scheme);
        let mut out = Output::default();
        let mut painted = Vec::new();
        for _ in 0..2 {
            let mut input =
                egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
            if let Some(p) = pointer {
                input.events.push(egui::Event::PointerMoved(p));
            }
            let mut output = ctx.run_ui(input, |ui| out = show(ui, view));
            output.textures_delta.clear();
            painted = output
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_string()),
                    _ => None,
                })
                .collect();
        }
        (out, painted)
    }

    fn view<'a>(scheme: &'a Scheme, rows: &'a Rows, status: &'a Message, shown: Shown) -> View<'a> {
        View {
            scheme,
            shown,
            rows,
            contracts: &[],
            contracts_max: 10,
            behind: Behind::Blueprints,
            bounty_line: true,
            hidden: None,
            cooldowns: &[],
            refinery: &[],
            bank: &[],
            launcher: false,
            status,
            location: None,
            shard: None,
            shard_hint: None,
            signature: None,
            demand: None,
            update: None,
            update_days: None,
            zone: None,
            game: true,
            locked: false,
            bar: BarSide::Top,
            anchored: (false, false),
            opacity: 0.93,
            extras: &[],
            menu: true,
            drag_under_buttons: false,
            hangar: None,
            hints_outside: false,
            parts: crate::overlay::Parts::CLASSIC,
            tabs: None,
            tab: crate::overlay::Pane::Blueprints,
            dashboard: None,
            telemetry: None,
            compass: None,
            compass_inside: false,
            channel: None,
            report_line: None,
        }
    }

    /// The compass band stands with the content under the tabs (they stay at the bar) while a heading comes, says the
    /// heading, and dragged out of the window it asks to stand in a window of its own; without a heading nothing of
    /// it shows.
    #[test]
    fn the_compass_band_shows_the_heading_under_the_tabs_and_comes_out_by_dragging() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tabs = [Pane::Blueprints, Pane::Logs];
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.tabs = Some(&tabs);
        shown.compass_inside = true;
        let size = vec2(440.0, 400.0);
        let tabs_top = |out: &Output| out.tab_rects.iter().map(|(_, r)| r.top()).fold(f32::INFINITY, f32::min);
        let (out, painted) = frame(&shown, size, None);
        assert!(!out.drawn.iter().any(|d| d.contains('°')), "no heading, no band: {:?}", out.drawn);
        assert!(!painted.contains(&"NW".to_string()));
        let without = tabs_top(&out);
        shown.compass = Some(332.1);
        let (out, painted) = frame(&shown, size, None);
        assert!(out.drawn.contains(&"332° NW".to_string()), "{:?}", out.drawn);
        assert!(painted.contains(&"332°".to_string()) && painted.contains(&"NW".to_string()), "{painted:?}");
        assert!(
            painted.contains(&"N".to_string()) && painted.contains(&"W".to_string()),
            "the directions: {painted:?}"
        );
        // The tabs stay at the bar: the band does not push them away.
        let with = tabs_top(&out);
        assert!((with - without).abs() < 0.5, "tabs at {with}, before at {without}");
        // In a window of its own the overlay shows no band.
        shown.compass_inside = false;
        let (out, _) = frame(&shown, size, None);
        assert!(!out.drawn.iter().any(|d| d.contains('°')));
        let alone_ctx = egui::Context::default();
        crate::install(&alone_ctx);
        shown.compass = Some(90.0);
        let mut alone = Output::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 90.0))),
            ..Default::default()
        };
        let mut output = alone_ctx.run_ui(input, |ui| alone = show_alone(ui, &shown, Pane::Compass));
        output.textures_delta.clear();
        assert!(alone.drawn.contains(&"90° O".to_string()), "{:?}", alone.drawn);
    }

    fn dashboard() -> Dashboard {
        Dashboard {
            presets: vec![(0, "Generell".into()), (2, "Zu Fuss".into())],
            chosen: 0,
            tiles: vec![
                DashTile {
                    row: None,
                    icon: "heart-pulse",
                    name: "Gesundheit".into(),
                    value: "97 %".into(),
                    gauge: Some(Gauge::Fill { share: 0.97, tone: GaugeTone::Accent }),
                    lamps: None,
                    whole: None,
                    text: false,
                },
                DashTile {
                    row: None,
                    icon: "wallet",
                    name: "Kontostand".into(),
                    value: "1,3M".into(),
                    gauge: None,
                    lamps: None,
                    whole: None,
                    text: false,
                },
            ],
            waiting: None,
            names: false,
            rows: false,
        }
    }

    /// With tabs the overlay draws the tab row and only the part of the chosen tab: the finds stand under
    /// "Baupläne", the hints under "Hinweise", the small tiles under "Dashboard"; without tabs everything stands at once.
    #[test]
    fn with_tabs_only_the_part_of_the_chosen_tab_is_drawn() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tabs = [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other];
        let board = dashboard();
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.tabs = Some(&tabs);
        shown.dashboard = Some(&board);
        let size = vec2(440.0, 400.0);
        for (pane, wanted, not) in [
            (Pane::Blueprints, "Ultra-Fine Kühler", "Ein Hinweis"),
            (Pane::Logs, "Ein Hinweis", "Ultra-Fine Kühler"),
            (Pane::Dashboard, "97 %", "Ultra-Fine Kühler"),
        ] {
            shown.tab = pane;
            shown.parts = Parts::only(pane);
            let (out, painted) = frame(&shown, size, None);
            assert_eq!(out.tab_rects.iter().map(|(p, _)| *p).collect::<Vec<_>>(), tabs.to_vec());
            for tab in tabs {
                assert!(painted.contains(&t(tab.text_key())), "{pane:?}: the tab {tab:?} is in the row");
            }
            assert!(out.drawn.iter().any(|d| d == wanted), "{pane:?}: {wanted} drawn: {:?}", out.drawn);
            assert!(!out.drawn.iter().any(|d| d == not), "{pane:?}: {not} not drawn");
        }
        // Without tabs: no row of tabs, the finds and the hints at once, no dashboard in the classic parts.
        let classic = view(scheme, &rows, &status, Shown::Open);
        let (out, painted) = frame(&classic, size, None);
        assert!(out.tab_rects.is_empty() && !painted.contains(&t("ov_reiter_logs")));
        assert!(out.drawn.iter().any(|d| d == "Ultra-Fine Kühler") && out.drawn.iter().any(|d| d == "Ein Hinweis"));
        assert!(!out.drawn.iter().any(|d| d == "97 %"));
        // A part standing in a window of its own is left out of the classic overlay.
        let mut without_logs = view(scheme, &rows, &status, Shown::Open);
        without_logs.parts = Parts::of(&[Pane::Blueprints, Pane::Contracts, Pane::Other]);
        let (out, _) = frame(&without_logs, size, None);
        assert!(!out.drawn.iter().any(|d| d == "Ein Hinweis"));
    }

    /// However wide the overlay and in both languages, the tabs stand in one line inside the content, none on another:
    /// a narrow overlay shortens their names, it never wraps them.
    #[test]
    fn the_tabs_stand_in_one_line_inside_the_window() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let board = dashboard();
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for tabs in [&Pane::ALL[..5], &[Pane::Blueprints, Pane::Contracts, Pane::Logs, Pane::Other][..]] {
                for width in [220.0, 240.0, 260.0, 300.0, 360.0, 440.0, 520.0, 700.0] {
                    let mut shown = view(scheme, &rows, &status, Shown::Open);
                    shown.tabs = Some(tabs);
                    shown.tab = tabs[0];
                    shown.parts = Parts::only(tabs[0]);
                    shown.dashboard = Some(&board);
                    let (out, _) = frame(&shown, vec2(width, 600.0), None);
                    let what = format!("{choice:?} {width} {} tabs", tabs.len());
                    let right = width - PAD + 0.5;
                    assert_eq!(out.tab_rects.len(), tabs.len(), "{what}: every tab drawn");
                    for (pane, rect) in &out.tab_rects {
                        assert!(
                            rect.left() >= PAD - 0.5 && rect.right() <= right,
                            "{what}: {pane:?} {rect:?} sticks out"
                        );
                    }
                    for (i, (_, a)) in out.tab_rects.iter().enumerate() {
                        assert!((a.top() - out.tab_rects[0].1.top()).abs() < 0.5, "{what}: {a:?} in another line");
                        for (_, b) in &out.tab_rects[i + 1..] {
                            assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{what}: {a:?} lies on {b:?}");
                        }
                    }
                }
            }
        }
    }

    /// In the width of a new overlay, at 100, 115 and 130 % and at every size of the writing, in both languages, the
    /// five tabs stand whole in one line (as wide as in a very wide overlay), and none is taller than a line of the
    /// small writing with a little room.
    #[test]
    fn at_the_first_width_the_tabs_stand_whole_in_one_line() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tabs = &Pane::ALL[..5];
        let shown_at = |zoom: f32, width: f32| {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            ctx.set_zoom_factor(zoom);
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.tabs = Some(tabs);
            v.tab = tabs[0];
            v.parts = Parts::only(tabs[0]);
            let (mut out, mut line) = (Output::default(), 0.0);
            for _ in 0..2 {
                let raw = vec2(width * zoom, 600.0 * zoom);
                let input =
                    egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, raw)), ..Default::default() };
                let mut output = ctx.run_ui(input, |ui| {
                    line = ui.text_style_height(&TextStyle::Small);
                    out = show(ui, &v);
                });
                output.textures_delta.clear();
            }
            (out.tab_rects, line)
        };
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for percent in [100, 115, 130] {
                for points in versekit_core::font_size::POINTS_RANGE.0..=versekit_core::font_size::POINTS_RANGE.1 {
                    let zoom = crate::window_zoom(points, percent);
                    let what = format!("{choice:?} {percent} % Stufe {points}");
                    let (first, line) = shown_at(zoom, versekit_core::overlay::DEFAULT_WIDTH as f32);
                    let (wide, _) = shown_at(zoom, 2000.0);
                    assert_eq!(first.len(), tabs.len(), "{what}");
                    for ((pane, at), (_, whole)) in first.iter().zip(&wide) {
                        assert!((at.top() - first[0].1.top()).abs() < 0.5, "{what}: {pane:?} in another line");
                        assert!((at.width() - whole.width()).abs() < 0.5, "{what}: {pane:?} shortened {at:?}");
                        assert!(at.height() <= line + 6.0, "{what}: {pane:?} {} high", at.height());
                    }
                }
            }
        }
    }

    /// However wide the overlay and in both languages, with the tabs and the compass band or without, with the names
    /// of the values or without, the small tiles wrap into rows that stay inside the window, none on another, a full
    /// row reaches across the content, and every writing stays inside its tile (a long name wraps, the tile grows).
    #[test]
    fn the_small_tiles_wrap_inside_the_window_at_every_width() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        // Long names among them: the weakest shield face, the warning of the quantum drive, the body temperature.
        let keys = ["gesundheit", "koerpertemperatur", "schild_schwaechste", "warn_qdrv", "aussentemperatur", "durst"];
        let values = ["86 %", "36,5 °C", "18 %", "Normal", "21,0 °C", "7 %", "1,00", "332°", "1,3M"];
        let tabs = [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other];
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let tiles: Vec<DashTile> = values
                .iter()
                .enumerate()
                .map(|(i, value)| DashTile {
                    row: None,
                    icon: "gauge",
                    name: t(&format!("tm_w_{}", keys[i % keys.len()])),
                    value: (*value).into(),
                    gauge: None,
                    lamps: None,
                    whole: None,
                    text: false,
                })
                .collect();
            for names in [false, true] {
                let board = Dashboard {
                    presets: vec![(0, t("tm_preset_generell")), (1, t("tm_preset_flug"))],
                    chosen: 0,
                    tiles: tiles.clone(),
                    waiting: None,
                    names,
                    rows: false,
                };
                for width in [220.0, 260.0, 300.0, 360.0, 440.0, 520.0, 700.0] {
                    for (tabbed, compass) in [(false, None), (true, None), (true, Some(332.1))] {
                        let mut shown = view(scheme, &rows, &status, Shown::Open);
                        shown.dashboard = Some(&board);
                        shown.parts = Parts::only(Pane::Dashboard);
                        shown.compass = compass;
                        shown.compass_inside = compass.is_some();
                        if tabbed {
                            shown.tabs = Some(&tabs);
                            shown.tab = Pane::Dashboard;
                        }
                        let mut out = Output::default();
                        let mut shapes = Vec::new();
                        for _ in 0..2 {
                            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 1200.0));
                            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                            let mut output = ctx.run_ui(input, |ui| out = show(ui, &shown));
                            output.textures_delta.clear();
                            shapes = output.shapes;
                        }
                        let what = format!("{choice:?} {width} names {names} tabs {tabbed} compass {compass:?}");
                        tiles_in_place(&out, &shapes, &board, width, &what);
                        let named = board.tiles.iter().filter(|tile| out.drawn.contains(&tile.name)).count();
                        assert_eq!(named > 0, names, "{what}: the names stand on the tiles only when asked for");
                    }
                }
            }
        }
    }

    /// The tiles of one frame of [`the_small_tiles_wrap_inside_the_window_at_every_width`]: all drawn, inside the
    /// window, none on another, the first row full, and the writing of each inside its tile.
    fn tiles_in_place(out: &Output, shapes: &[egui::epaint::ClippedShape], board: &Dashboard, width: f32, what: &str) {
        for clipped in shapes {
            let egui::Shape::Text(text) = &clipped.shape else { continue };
            let Some(tile) = out.tile_rects.iter().find(|r| r.contains(text.pos)) else { continue };
            // The rect of the galley is relative to the position: centred text lies on both sides of it.
            let shown = text.galley.rect.translate(text.pos.to_vec2()).intersect(clipped.clip_rect);
            assert!(
                tile.expand(0.5).contains_rect(shown),
                "{what}: {:?} at {shown:?} leaves {tile:?}",
                text.galley.text()
            );
        }
        assert_eq!(out.tile_rects.len(), board.tiles.len(), "{what}: every tile drawn");
        for tile in &out.tile_rects {
            assert!(tile.left() >= 0.0 && tile.right() <= width - PAD + 0.5, "{what}: {tile:?} sticks out");
        }
        for (i, a) in out.tile_rects.iter().enumerate() {
            for b in &out.tile_rects[i + 1..] {
                assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{what}: {a:?} lies on {b:?}");
            }
        }
        // The first row is full where more tiles follow: no further tile of the counted width fits after it.
        let first_top = out.tile_rects[0].top();
        let first_row: Vec<&Rect> = out.tile_rects.iter().filter(|r| (r.top() - first_top).abs() < 0.5).collect();
        if first_row.len() < board.tiles.len() {
            let end = first_row.iter().map(|r| r.right()).fold(0.0, f32::max);
            let counted = if board.names { TILE_TARGET } else { MINI_TILE };
            assert!(
                end + TILE_GAP + counted > width - PAD,
                "{what}: the first row ends at {end}, room to {}",
                width - PAD
            );
        }
        // Small: never stretched across the window, every tile exactly its width.
        let counted = if board.names { TILE_TARGET } else { MINI_TILE };
        for tile in &out.tile_rects {
            assert!((tile.width() - counted).abs() < 0.5, "{what}: {tile:?} not {counted} wide");
        }
    }

    /// The longest place names of the game's list.
    const LONGEST_PLACES: [&str; 40] = [
        "Dupree Industrial Manufacturing Facility",
        "Greycat Stanton IV Production Complex-A",
        "Greycat Stanton I Production Complex-B",
        "Covalex Distribution Centre S1DC06",
        "Covalex Distribution Centre S4DC05",
        "Lazarus Transport Hub Tithonus-III",
        "Shubin Processing Facility SPMC-11",
        "Shubin Processing Facility SPMC-10",
        "Stanton-Pyro Jump Point Wreck Site",
        "Shubin Processing Facility SPAL-21",
        "Shubin Processing Facility SPAL-12",
        "Shubin Processing Facility SPMC-14",
        "Shubin Processing Facility SPAL-16",
        "Shubin Processing Facility SPAL-7",
        "Lazarus Transport Hub Phoenix-III",
        "MT DataCenter L8P-JUC-8 (Offline)",
        "Shubin Processing Facility SPMC-3",
        "Shubin Processing Facility SPAL-3",
        "HUR-L3 Thundering Express Station",
        "Lazarus Transport Hub Tithonus-II",
        "Shubin Processing Facility SPMC-5",
        "Empire Health Services Medstation",
        "Shubin Processing Facility SPMC-1",
        "Shubin Processing Facility SPAL-9",
        "microTech Logistics Depot S4LD13",
        "Rayari Cantwell Research Outpost",
        "Cry-Astro Processing Plant 34-12",
        "HUR-L3 Thundering Express Clinic",
        "microTech Logistics Depot S4LD01",
        "Lazarus Transport Hub Phoenix-II",
        "Lazarus Transport Hub Tithonus-I",
        "Cry-Astro Processing Plant 19-02",
        "Klescher Rehabilitation Facility",
        "People's Service Station Lambda",
        "Lazarus Transport Hub Phoenix-I",
        "Rayari McGrath Research Outpost",
        "MIC-L1 Shallow Frontier Station",
        "Rayari Deltana Research Outpost",
        "Sakura Sun Goldenrod Workcenter",
        "MicroTech - Hurston Jump Point",
    ];

    /// The location and the territory with the longest names of the game, in the view with rows and in the small
    /// tiles, in both languages, from the narrowest to a very wide overlay: every writing stands inside its own tile,
    /// none on a writing of the same tile (the name of the value) and none on a neighbouring tile.
    #[test]
    fn the_longest_places_stand_inside_their_tile_and_on_no_neighbour() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for place in LONGEST_PLACES.iter().chain(&["Lorville", "Everus Harbor"]) {
                let text_tile = |key: &str, icon: &'static str, value: &str, whole: Option<String>| DashTile {
                    row: None,
                    icon,
                    name: t(&format!("tm_w_{key}")),
                    value: value.into(),
                    gauge: None,
                    lamps: None,
                    whole,
                    text: true,
                };
                let mut tiles = vec![
                    text_tile("ort", "map-pin", place, Some(format!("Stanton System › Stanton › {place}"))),
                    text_tile("hoheitsgebiet", "landmark", "People's Alliance", None),
                    text_tile("hoheitsgebiet", "landmark", "Hurston Dynamics", None),
                    text_tile("ort", "map-pin", place, None),
                ];
                tiles.push(DashTile { text: false, value: "97 %".into(), ..tiles[1].clone() });
                for rows_view in [true, false] {
                    let board = Dashboard {
                        presets: Vec::new(),
                        chosen: 0,
                        tiles: tiles.clone(),
                        waiting: None,
                        names: !rows_view,
                        rows: rows_view,
                    };
                    for width in [200.0, 264.0, 420.0, 900.0, 1600.0] {
                        let mut shown = view(scheme, &rows, &status, Shown::Open);
                        shown.dashboard = Some(&board);
                        shown.parts = Parts::only(Pane::Dashboard);
                        let mut out = Output::default();
                        let mut shapes = Vec::new();
                        for _ in 0..2 {
                            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 1200.0));
                            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                            let mut output = ctx.run_ui(input, |ui| out = show(ui, &shown));
                            output.textures_delta.clear();
                            shapes = output.shapes;
                        }
                        let what = format!("{choice:?} {place} rows {rows_view} width {width}");
                        assert_eq!(out.tile_rects.len(), tiles.len(), "{what}: every tile drawn");
                        let mut in_tile: Vec<Vec<Rect>> = vec![Vec::new(); out.tile_rects.len()];
                        for clipped in &shapes {
                            let egui::Shape::Text(text) = &clipped.shape else { continue };
                            let at = text.galley.rect.translate(text.pos.to_vec2());
                            // The head of the window stands above the tiles.
                            if at.bottom() <= out.tile_rects[0].top() {
                                continue;
                            }
                            let owner = out.tile_rects.iter().position(|tile| tile.expand(0.5).contains_rect(at));
                            let Some(owner) = owner else {
                                panic!(
                                    "{what}: {:?} at {at:?} is in no tile of {:?}",
                                    text.galley.text(),
                                    out.tile_rects
                                )
                            };
                            in_tile[owner].push(at);
                        }
                        for (tile, writings) in in_tile.iter().enumerate() {
                            assert!(!writings.is_empty(), "{what}: tile {tile} writes nothing");
                            for (i, a) in writings.iter().enumerate() {
                                for b in &writings[i + 1..] {
                                    assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{what}: {a:?} on {b:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
        language::set_thread_language(language::Choice::De);
    }

    /// The small tiles with a text value (place, territory, name) are two cells wide, the same height; the rows stay
    /// full without a gap (a wide tile that finds one cell left lets the next small tile move up), and the place is
    /// written whole or cut in the middle, at every width of the overlay, in both languages.
    #[test]
    fn a_text_value_takes_two_cells_in_the_small_tiles_and_the_rows_stay_full() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tile = |value: &str, text: bool| DashTile {
            row: None,
            icon: "map-pin",
            name: "Name".into(),
            value: value.into(),
            gauge: None,
            lamps: None,
            whole: None,
            text,
        };
        // The packing: a wide tile with one cell left lets the next small one move up; the rest keeps its order.
        let tiles = [tile("1", false), tile("a", true), tile("b", true), tile("2", false), tile("3", false)];
        assert_eq!(
            pack_tiles(&tiles, 3, false),
            vec![vec![(0, 1), (1, 2)], vec![(2, 2), (3, 1)], vec![(4, 1)]],
            "full rows"
        );
        assert_eq!(pack_tiles(&tiles, 1, false).len(), 5, "one column: one cell each");
        assert_eq!(pack_tiles(&tiles, 3, true).len(), 2, "the view with rows has no wide tile");
        let wide_last = [tile("1", false), tile("a", true)];
        assert_eq!(pack_tiles(&wide_last, 2, false), vec![vec![(0, 1), (1, 1)]], "one cell left: as it is today");
        let only_wide = [tile("a", true), tile("b", true), tile("c", true)];
        assert_eq!(
            pack_tiles(&only_wide, 3, false),
            vec![vec![(0, 2), (1, 1)], vec![(2, 2)]],
            "one cell left, none to move"
        );
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for place in LONGEST_PLACES.iter().chain(&["People's Service Station Alpha", "Lorville"]) {
                let tiles = vec![
                    tile("97 %", false),
                    tile(place, true),
                    tile("People's Alliance", true),
                    tile("100 %", false),
                    tile("60 bpm", false),
                    tile(place, true),
                    tile("27,3M", false),
                ];
                for width in [200.0, 264.0, 420.0] {
                    let board = Dashboard {
                        presets: Vec::new(),
                        chosen: 0,
                        tiles: tiles.clone(),
                        waiting: None,
                        names: false,
                        rows: false,
                    };
                    let mut shown = view(scheme, &rows, &status, Shown::Open);
                    shown.dashboard = Some(&board);
                    shown.parts = Parts::only(Pane::Dashboard);
                    let (out, painted) = frame(&shown, vec2(width, 1200.0), None);
                    let what = format!("{choice:?} {place} width {width}");
                    assert_eq!(out.tile_rects.len(), tiles.len(), "{what}");
                    let cell = out.tile_rects.iter().map(|r| r.width()).fold(f32::MAX, f32::min);
                    let height = out.tile_rects[0].height();
                    let mut by_row: Vec<(f32, f32, f32)> = Vec::new();
                    for rect in &out.tile_rects {
                        assert!((rect.height() - height).abs() < 0.5, "{what}: same height {rect:?}");
                        let wide = (rect.width() - (2.0 * cell + TILE_GAP)).abs() < 0.5;
                        assert!(wide || (rect.width() - cell).abs() < 0.5, "{what}: one or two cells: {rect:?}");
                        match by_row.iter_mut().find(|row| (row.0 - rect.top()).abs() < 0.5) {
                            Some(row) => {
                                row.1 = row.1.min(rect.left());
                                row.2 = row.2.max(rect.right());
                            }
                            None => by_row.push((rect.top(), rect.left(), rect.right())),
                        }
                    }
                    // Every row but the last ends where the first one does: no gap on its right.
                    let end = by_row[0].2;
                    for row in &by_row[..by_row.len() - 1] {
                        assert!((row.2 - end).abs() < 0.5 && (row.1 - by_row[0].1).abs() < 0.5, "{what}: {by_row:?}");
                    }
                    // The place of the two wide tiles is whole or cut in the middle, the end of it stays.
                    let end: String = place.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
                    let forms = versekit_core::telemetry::catalog::place_forms(place);
                    let written = painted.iter().filter(|text| text.ends_with(&end) || forms.contains(text)).count();
                    assert!(written >= 2, "{what}: the place stands at its end twice: {painted:?}");
                }
            }
        }
        language::set_thread_language(language::Choice::De);
    }

    /// Pictures of the location in the overlay (the view with rows at the width of the report, and the small tiles)
    /// and in the overview, with made-up values, in one picture; kept where `VERSEKIT_PICTURES` names a folder.
    /// The warning lamps of the ship in the overlay, green, amber, red and off, in small tiles and in rows; kept where
    /// `VERSEKIT_PICTURES` names a folder.
    #[test]
    fn the_warning_values_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::telemetry::catalog::{self, Reading};
        use versekit_core::telemetry::look;
        use versekit_core::telemetry::warnings::Limits;
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = dark_and_light()[0];
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let states = ["tm_c_normal", "tm_c_klein_an", "tm_c_gross_an", "tm_c_aus"];
        let tiles: Vec<DashTile> = ["warn_shld", "warn_wpn", "warn_qdrv", "warn_radr"]
            .into_iter()
            .zip(states)
            .map(|(key, state)| {
                let entry = catalog::entry(key).expect("entry");
                let reading = Reading::Choice(state);
                DashTile {
                    row: None,
                    icon: catalog::icon(entry),
                    name: entry.title(),
                    value: catalog::short_in(language::current(), entry, &reading),
                    gauge: look::gauge_or_none(entry, Some(&reading), &Limits::default()),
                    lamps: None,
                    whole: None,
                    text: false,
                }
            })
            .collect();
        for (rows_view, size, file) in
            [(false, vec2(264.0, 190.0), "overlay-kacheln.png"), (true, vec2(480.0, 190.0), "overlay-zeilen.png")]
        {
            let board = Dashboard {
                presets: Vec::new(),
                chosen: 0,
                tiles: tiles.clone(),
                waiting: None,
                names: true,
                rows: rows_view,
            };
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            shown.dashboard = Some(&board);
            shown.parts = Parts::only(Pane::Dashboard);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let image = frame(&ctx, scheme, size, 2.0, |ui| {
                show(ui, &shown);
            });
            keep(&image, file);
        }
    }

    /// What the shapes write, as it shows: a cut text with its ellipsis.
    fn texts_of(shape: &egui::Shape, into: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => {
                let rows = text.galley.rows.iter();
                into.push(rows.map(|row| row.glyphs.iter().map(|glyph| glyph.chr).collect::<String>()).collect());
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts_of(shape, into)),
            _ => {}
        }
    }

    /// The landing aid as tiles and as a row, in both languages and both widths.
    #[test]
    fn the_landing_row_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::telemetry::catalog::{self, Landing, Reading};
        use versekit_core::telemetry::look;
        use versekit_core::telemetry::warnings::Limits;
        let _language = crate::language_lock();
        let scheme = dark_and_light()[0];
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        for (choice, word) in [(language::Choice::De, "de"), (language::Choice::En, "en")] {
            language::set_thread_language(choice);
            let tiles: Vec<DashTile> = [(96.0, 12.0), (30.0, 9.0)]
                .into_iter()
                .map(|(distance, speed)| {
                    let entry = catalog::entry("landehilfe").expect("entry");
                    let reading = Reading::Landing(Landing::Sinking { distance, speed });
                    DashTile {
                        row: catalog::row_text(entry, &reading),
                        icon: catalog::icon(entry),
                        name: entry.title(),
                        value: catalog::shown(entry, &reading),
                        gauge: look::gauge_or_none(entry, Some(&reading), &Limits::default()),
                        lamps: None,
                        whole: catalog::whole_text(entry, &reading),
                        text: false,
                    }
                })
                .collect();
            for (rows_view, size) in
                [(false, vec2(264.0, 150.0)), (true, vec2(260.0, 150.0)), (true, vec2(480.0, 150.0))]
            {
                let board = Dashboard {
                    presets: Vec::new(),
                    chosen: 0,
                    tiles: tiles.clone(),
                    waiting: None,
                    names: true,
                    rows: rows_view,
                };
                let mut shown = view(scheme, &rows, &status, Shown::Open);
                shown.dashboard = Some(&board);
                shown.parts = Parts::only(Pane::Dashboard);
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let mut drawn = Vec::new();
                let image = frame(&ctx, scheme, size, 2.0, |ui| {
                    show(ui, &shown);
                    let shapes = ui.ctx().graphics(|layers| {
                        layers.get(ui.layer_id()).map(|list| list.all_entries().cloned().collect::<Vec<_>>())
                    });
                    drawn.clear();
                    for clipped in shapes.unwrap_or_default() {
                        texts_of(&clipped.shape, &mut drawn);
                    }
                });
                if rows_view {
                    let name = &tiles[0].name;
                    let longer = tiles[0].row.as_ref().expect("row form");
                    let has = |wanted: &str| drawn.iter().any(|text| text == wanted);
                    assert!(has(name), "{word} {}: the whole name: {drawn:?}", size.x);
                    assert_eq!(has(longer), size.x > 400.0, "{word} {}: {drawn:?}", size.x);
                }
                let kind = if rows_view { "zeilen" } else { "kacheln" };
                keep(&image, &format!("overlay-landung-{kind}-{word}-{}.png", size.x as u32));
            }
        }
        language::set_thread_language(language::Choice::De);
    }

    #[test]
    fn the_location_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::telemetry::catalog::{self, Reading};
        use versekit_core::telemetry::warnings::Limits;
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = dark_and_light()[0];
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        // Every picture on a context of its own: the letters of a picture come with the first frame of its context.
        let fresh = || {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            ctx
        };
        let tile = |key: &str, icon: &'static str, value: &str, text: bool| DashTile {
            row: None,
            icon,
            name: t(&format!("tm_w_{key}")),
            value: value.into(),
            gauge: None,
            lamps: None,
            whole: None,
            text,
        };
        let caption = |text: &str, width: f32| {
            frame(&fresh(), scheme, vec2(width, 24.0), 2.0, |ui| {
                ui.label(egui::RichText::new(text).strong());
            })
        };
        let mut parts: Vec<image::RgbaImage> = Vec::new();
        for (rows_view, width) in [(true, 480.0), (false, 200.0), (false, 264.0)] {
            for place in ["People's Service Station Alpha", "Dupree Industrial Manufacturing Facility"] {
                let board = Dashboard {
                    presets: Vec::new(),
                    chosen: 0,
                    tiles: vec![
                        tile("gesundheit", "heart-pulse", "97 %", false),
                        tile("ort", "map-pin", place, true),
                        tile("hoheitsgebiet", "landmark", "People's Alliance", true),
                        tile("sauerstoff", "gauge", "100 %", false),
                        tile("puls", "activity", "60 bpm", false),
                        tile("konto", "wallet", "27,3M", false),
                    ],
                    waiting: None,
                    names: false,
                    rows: rows_view,
                };
                let mut shown = view(scheme, &rows, &status, Shown::Open);
                shown.dashboard = Some(&board);
                shown.parts = Parts::only(Pane::Dashboard);
                let title = format!("Overlay, {}: {place}", if rows_view { "Zeilenansicht" } else { "kleine Kacheln" });
                parts.push(caption(&title, 560.0));
                parts.push(frame(&fresh(), scheme, vec2(width, if rows_view { 150.0 } else { 190.0 }), 2.0, |ui| {
                    show(ui, &shown);
                }));
            }
        }
        let entry = catalog::entry("ort").expect("entry");
        let reading = Reading::Text("Nyx System › Nyx › People's Service Station Alpha".to_string());
        parts.push(caption("Übersicht: nur der Ort, eine Zeile", 760.0));
        parts.push(frame(&fresh(), scheme, vec2(760.0, 170.0), 2.0, |ui| {
            ui.horizontal_top(|row| {
                for (w, h) in [(110.0, 110.0), (150.0, 110.0), (230.0, 110.0), (150.0, 160.0)] {
                    let (rect, _) = row.allocate_exact_size(vec2(w, h), egui::Sense::hover());
                    let line = egui::Stroke::new(1.0, crate::color(scheme.line));
                    row.painter().rect_stroke(rect, 6.0, line, egui::StrokeKind::Inside);
                    let mut inner = row.new_child(egui::UiBuilder::new().max_rect(rect.shrink(4.0)));
                    crate::telemetry_board::reading_tile(
                        &mut inner,
                        scheme,
                        entry,
                        Some(reading.clone()),
                        &Limits::default(),
                    );
                }
            });
        }));
        let width = parts.iter().map(image::RgbaImage::width).max().unwrap_or(1);
        let height: u32 = parts.iter().map(|p| p.height() + 8).sum();
        let ground = *parts[0].get_pixel(0, 0);
        let mut all = image::RgbaImage::from_pixel(width, height, ground);
        let mut y = 0;
        for part in &parts {
            image::imageops::replace(&mut all, part, 0, i64::from(y));
            y += part.height() + 8;
        }
        assert!(all.pixels().filter(|p| **p != ground).count() > 5_000, "the pictures are drawn");
        if let Some(path) = keep(&all, "neu.png") {
            eprintln!("picture: {}", path.display());
        }
    }

    /// A narrow overlay with the names on stands at least three small tiles in a row: a long one-word name such as
    /// "Körpertemperatur" is divided into lines instead of widening every tile to two in a row.
    #[test]
    fn a_narrow_overlay_shows_three_small_named_tiles_in_a_row() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let keys = ["gesundheit", "sauerstoff", "puls", "koerpertemperatur", "aussentemperatur", "druck", "atemluft"];
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let tiles: Vec<DashTile> = keys
                .iter()
                .map(|key| DashTile {
                    row: None,
                    icon: "gauge",
                    name: t(&format!("tm_w_{key}")),
                    value: "36,5 °C".into(),
                    gauge: None,
                    lamps: None,
                    whole: None,
                    text: false,
                })
                .collect();
            let board = Dashboard { presets: Vec::new(), chosen: 0, tiles, waiting: None, names: true, rows: false };
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            shown.parts = Parts::only(Pane::Dashboard);
            shown.dashboard = Some(&board);
            let (out, _) = frame(&shown, vec2(264.0, 1200.0), None);
            let first_top = out.tile_rects[0].top();
            let in_row = out.tile_rects.iter().filter(|r| (r.top() - first_top).abs() < 0.5).count();
            assert!(in_row >= 3, "{choice:?}: only {in_row} tiles in a row: {:?}", out.tile_rects);
            for name in board.tiles.iter().map(|tile| &tile.name) {
                assert!(out.drawn.contains(name), "{choice:?}: {name} not drawn whole");
            }
        }
    }

    /// The view with rows stands compact rows in two columns, each with the name and the value written out, in the
    /// overlay and in the window of its own; a narrow window keeps one column. The view with rings has no names.
    #[test]
    fn the_view_with_rows_names_every_value_in_two_columns() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let mut board = dashboard();
        board.rows = true;
        let size = vec2(264.0, 400.0);
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.parts = Parts::only(Pane::Dashboard);
        shown.dashboard = Some(&board);
        let (inside, _) = frame(&shown, size, None);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let mut alone = Output::default();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| alone = show_alone(ui, &shown, Pane::Dashboard));
        output.textures_delta.clear();
        for (what, out) in [("overlay", &inside), ("alone", &alone)] {
            assert_eq!(out.tile_rects.len(), 2, "{what}");
            assert_eq!(out.tile_rects[0].top(), out.tile_rects[1].top(), "{what}: {:?}", out.tile_rects);
            assert_eq!(out.tile_rects[1].left() - out.tile_rects[0].right(), 6.0, "{what}: {:?}", out.tile_rects);
            assert!(out.tile_rects[0].width() > 100.0, "{what}: {:?}", out.tile_rects);
            assert!(out.tile_rects[0].height() < 30.0, "{what}: {:?}", out.tile_rects);
            for text in ["Gesundheit", "97 %", "Kontostand", "1,3M"] {
                assert!(out.drawn.iter().any(|d| d == text), "{what}: {text} in {:?}", out.drawn);
            }
        }
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.parts = Parts::only(Pane::Dashboard);
        shown.dashboard = Some(&board);
        let (narrow, _) = frame(&shown, vec2(170.0, 400.0), None);
        assert_eq!(narrow.tile_rects[1].top() - narrow.tile_rects[0].bottom(), 3.0, "{:?}", narrow.tile_rects);
        board.rows = false;
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.parts = Parts::only(Pane::Dashboard);
        shown.dashboard = Some(&board);
        let (rings, _) = frame(&shown, size, None);
        assert_eq!(rings.tile_rects[0].top(), rings.tile_rects[1].top(), "{:?}", rings.tile_rects);
        assert!(!rings.drawn.iter().any(|d| d == "Gesundheit"), "rings without names");
    }

    /// An overlay about 230 points wide, the width that suits it best, stands four small tiles without names in a row.
    #[test]
    fn a_slim_overlay_shows_four_small_tiles_in_a_row() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tiles: Vec<DashTile> = ["36,5 °C", "100 %", "60 bpm", "27,3M", "-0,0 °C"]
            .iter()
            .map(|value| DashTile {
                row: None,
                icon: "gauge",
                name: "x".into(),
                value: (*value).into(),
                gauge: None,
                lamps: None,
                whole: None,
                text: false,
            })
            .collect();
        let board = Dashboard { presets: Vec::new(), chosen: 0, tiles, waiting: None, names: false, rows: false };
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.parts = Parts::only(Pane::Dashboard);
        shown.dashboard = Some(&board);
        let (out, _) = frame(&shown, vec2(230.0, 600.0), None);
        let first_top = out.tile_rects[0].top();
        let in_row = out.tile_rects.iter().filter(|r| (r.top() - first_top).abs() < 0.5).count();
        assert!(in_row >= 4, "only {in_row} tiles in a row: {:?}", out.tile_rects);
    }

    /// While the telemetry has not come, the dashboard says so in a line and keeps its tiles in their place with "–",
    /// instead of only the line.
    #[test]
    fn a_waiting_dashboard_keeps_its_tiles_with_a_dash() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tiles: Vec<DashTile> = ["gesundheit", "puls", "durst"]
            .iter()
            .map(|key| DashTile {
                row: None,
                icon: "gauge",
                name: t(&format!("tm_w_{key}")),
                value: "–".into(),
                gauge: None,
                lamps: None,
                whole: None,
                text: false,
            })
            .collect();
        let waiting = t("tm_status_wartet");
        let board = Dashboard {
            presets: Vec::new(),
            chosen: 0,
            tiles,
            waiting: Some(waiting.clone()),
            names: false,
            rows: false,
        };
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.parts = Parts::only(Pane::Dashboard);
        shown.dashboard = Some(&board);
        let (out, _) = frame(&shown, vec2(264.0, 600.0), None);
        assert!(out.drawn.contains(&waiting), "the line says it waits: {:?}", out.drawn);
        assert_eq!(out.tile_rects.len(), 3, "the tiles stay while it waits");
        assert!(out.drawn.iter().filter(|text| *text == "–").count() == 3, "each tile shows a dash: {:?}", out.drawn);
    }

    /// A waiting dashboard with an empty text draws no line: its tiles stand where a dashboard with values has them,
    /// directly under the presets, and nothing but the tiles is drawn.
    #[test]
    fn a_waiting_dashboard_without_text_starts_its_tiles_under_the_presets() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tile = |key: &str| DashTile {
            row: None,
            icon: "gauge",
            name: t(&format!("tm_w_{key}")),
            value: "–".into(),
            gauge: None,
            lamps: None,
            whole: None,
            text: false,
        };
        let board = |waiting: Option<String>| Dashboard {
            presets: vec![(0, "Eins".into()), (1, "Zwei".into())],
            chosen: 0,
            tiles: ["gesundheit", "puls", "durst"].iter().map(|key| tile(key)).collect(),
            waiting,
            names: false,
            rows: false,
        };
        let first_tile = |waiting: Option<String>| {
            let board = board(waiting);
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            shown.parts = Parts::only(Pane::Dashboard);
            shown.dashboard = Some(&board);
            let (out, painted) = frame(&shown, vec2(498.0, 600.0), None);
            (out.tile_rects.iter().map(|r| r.top()).fold(f32::MAX, f32::min), out.drawn, painted)
        };
        let (with_values, _, _) = first_tile(None);
        let (silent, drawn, painted) = first_tile(Some(String::new()));
        let (told, _, _) = first_tile(Some("Wartet".into()));
        assert!((silent - with_values).abs() < 0.5, "tiles at {silent}, with values at {with_values}");
        assert!(told > silent + 4.0, "a text pushes the tiles down ({told} against {silent})");
        assert_eq!(drawn.iter().filter(|text| *text == "–").count(), 3, "{drawn:?}");
        assert!(!painted.iter().any(|text| text.contains("Wartet") || text.contains("Telemetrie")), "{painted:?}");
    }

    /// The hint about the telemetry switch of the game is a row of the tab of the hints, in both languages, whole.
    #[test]
    fn the_telemetry_hint_is_a_row_of_the_tab_of_the_hints() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let status = Message::Plain("Status".into());
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for key in ["tm_status_spiel_aus_hinweis", "tm_status_dienst_aus_hinweis"] {
                let mut rows = Rows::default();
                rows.push(Row::Hint { text: Phrase::new(key).into(), contract: None }, 9);
                let mut shown = view(scheme, &rows, &status, Shown::Open);
                shown.parts = Parts::only(Pane::Logs);
                let (_, painted) = frame(&shown, vec2(498.0, 600.0), None);
                let text = t(key);
                assert_ne!(text, key, "{choice:?}: the key has a text");
                assert!(painted.contains(&text), "{choice:?} {key}: {painted:?}");
            }
        }
    }

    /// `n` different hints, none of them seen.
    fn unseen_rows(n: usize) -> Rows {
        let mut rows = Rows::default();
        for i in 0..n {
            rows.push(Row::Hint { text: Message::Plain(format!("Hinweis {i}")), contract: None }, 99);
        }
        rows
    }

    /// The tabs of a frame `width` wide in the zoom `zoom`, with the tab `chosen` shown.
    fn tabs_of(rows: &Rows, zoom: f32, width: f32, chosen: Pane) -> (Vec<(Pane, Rect)>, Vec<String>) {
        let scheme = theme::by_id("original").expect("scheme");
        let status = Message::Plain("Status".into());
        let tabs = &Pane::ALL[..5];
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        ctx.set_zoom_factor(zoom);
        let mut v = view(scheme, rows, &status, Shown::Open);
        v.tabs = Some(tabs);
        v.tab = chosen;
        v.parts = Parts::only(chosen);
        let (mut out, mut painted) = (Output::default(), Vec::new());
        for _ in 0..2 {
            let raw = vec2(width * zoom, 600.0 * zoom);
            let input =
                egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, raw)), ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| out = show(ui, &v));
            output.textures_delta.clear();
            painted = output
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_string()),
                    _ => None,
                })
                .collect();
        }
        (out.tab_rects, painted)
    }

    /// New hints, while the tab of the hints is not shown, make a dot with their count at that tab (9+ above nine);
    /// shown, or without a hint, or with only finds, there is none. The tab keeps the room for it: no tab changes.
    #[test]
    fn a_dot_with_the_count_stands_at_the_tab_of_the_hints() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let width_of =
            |tabs: &[(Pane, Rect)], pane: Pane| tabs.iter().find(|(p, _)| *p == pane).expect("tab").1.width();
        let (quiet, painted) = tabs_of(&Rows::default(), 1.0, 520.0, Pane::Blueprints);
        assert!(!painted.iter().any(|text| text == "1" || text == "9+"), "{painted:?}");
        for (n, shown) in [(1, "1"), (3, "3"), (9, "9"), (12, "9+")] {
            let (marked, painted) = tabs_of(&unseen_rows(n), 1.0, 520.0, Pane::Blueprints);
            assert!(painted.iter().any(|text| text == shown), "{n}: {shown} in {painted:?}");
            for pane in Pane::ALL[..5].iter().copied() {
                assert!(
                    (width_of(&marked, pane) - width_of(&quiet, pane)).abs() < 0.5,
                    "{n}: {pane:?} keeps its width"
                );
            }
        }
        // The tab of the hints shown: seen, no dot.
        let (shown, painted) = tabs_of(&unseen_rows(3), 1.0, 520.0, Pane::Logs);
        assert!(!painted.iter().any(|text| text == "3"), "{painted:?}");
        assert!((width_of(&shown, Pane::Logs) - width_of(&quiet, Pane::Logs)).abs() < 0.5);
        // Finds do not count.
        let mut finds = Rows::default();
        finds.push(
            Row::Found { name: "A".into(), kind: "K".into(), code: "C".into(), time: "1".into(), caught_up: false },
            9,
        );
        let (with_finds, _) = tabs_of(&finds, 1.0, 520.0, Pane::Blueprints);
        assert!((width_of(&with_finds, Pane::Logs) - width_of(&quiet, Pane::Logs)).abs() < 0.5);
        // Seen again: gone.
        let mut seen = unseen_rows(2);
        seen.mark_seen();
        let (after, _) = tabs_of(&seen, 1.0, 520.0, Pane::Blueprints);
        assert!((width_of(&after, Pane::Logs) - width_of(&quiet, Pane::Logs)).abs() < 0.5);
    }

    /// The line about an unread answer stands above the tabs on every tab, whole and inside the window, at both sides
    /// of the bar and at the narrowest; without it nothing takes room.
    #[test]
    fn the_line_about_an_answer_stands_above_the_tabs_on_every_tab() {
        let _language = crate::language_lock();
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let line = t("ov_meldung_zeile_viele");
            for bar in [BarSide::Top, BarSide::Bottom] {
                for chosen in &Pane::ALL[..5] {
                    for width in [versekit_core::overlay::MIN_BAR_WIDTH, versekit_core::overlay::DEFAULT_WIDTH] {
                        let what = format!("{choice:?} {bar:?} {chosen:?} {width}");
                        let out = with_report_line(Some(&line), bar, *chosen, width as f32, &[]);
                        let (text, cross) = out.report_line.expect("drawn");
                        let top = out.tab_rects.iter().map(|(_, r)| r.top()).fold(f32::INFINITY, f32::min);
                        assert!(text.bottom() <= top + 0.5 && cross.bottom() <= top + 0.5, "{what}: above the tabs");
                        assert!(text.left() >= 0.0 && cross.right() <= width as f32, "{what}: inside");
                        assert!(text.right() <= cross.left() + 0.5, "{what}: the cross is free");
                        assert_eq!(with_report_line(None, bar, *chosen, width as f32, &[]).report_line, None);
                    }
                }
            }
        }
    }

    /// At the largest writing on the narrowest overlay the line about an answer stays inside the window, above the
    /// tabs, with its cross free.
    #[test]
    fn the_line_about_an_answer_holds_at_the_largest_writing() {
        let _language = crate::language_lock();
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let scheme = theme::by_id("original").expect("scheme");
            let status = Message::Plain("Status".into());
            let rows = unseen_rows(1);
            let zoom = crate::window_zoom(versekit_core::font_size::POINTS_RANGE.1, 130);
            let width = versekit_core::overlay::MIN_BAR_WIDTH as f32;
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            ctx.set_zoom_factor(zoom);
            let line = t("ov_meldung_zeile_viele");
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.tabs = Some(&Pane::ALL[..5]);
            v.report_line = Some(&line);
            let mut out = Output::default();
            for _ in 0..3 {
                let screen = Rect::from_min_size(Pos2::ZERO, vec2(width * zoom, 600.0 * zoom));
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let mut output = ctx.run_ui(input, |ui| out = show(ui, &v));
                output.textures_delta.clear();
            }
            let (text, cross) = out.report_line.expect("drawn");
            let top = out.tab_rects.iter().map(|(_, r)| r.top()).fold(f32::INFINITY, f32::min);
            assert!(text.left() >= 0.0 && cross.right() <= width * zoom, "{choice:?}: {text:?} {cross:?} inside");
            assert!(text.right() <= cross.left() + 0.5, "{choice:?}: the cross is free");
            assert!(text.bottom() <= top + 0.5 && cross.bottom() <= top + 0.5, "{choice:?}: above the tabs");
        }
    }

    /// A click on the line opens the reports, one on its cross hides it; a row about a report opens them too.
    #[test]
    fn the_line_and_the_row_about_an_answer_answer_to_a_click() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let line = t("ov_meldung_zeile");
        let drawn = with_report_line(Some(&line), BarSide::Top, Pane::Blueprints, 420.0, &[]);
        let (text, cross) = drawn.report_line.expect("drawn");
        let on_text = pos2(text.left() + BAR_ICON + 20.0, text.center().y);
        let out = with_report_line(Some(&line), BarSide::Top, Pane::Blueprints, 420.0, &[on_text]);
        assert!(out.open_reports && !out.hide_report_line, "the text opens");
        let out = with_report_line(Some(&line), BarSide::Top, Pane::Blueprints, 420.0, &[cross.center()]);
        assert!(out.hide_report_line && !out.open_reports, "the cross hides");
    }

    /// The cross stands on the height of the line, and the number of an unread answer stands on the tab of the
    /// hints also while that tab is in front.
    #[test]
    fn an_unread_answer_keeps_its_number_on_the_tab_in_front() {
        let _language = crate::language_lock();
        let line = t("ov_meldung_zeile");
        let drawn = with_report_line(Some(&line), BarSide::Top, Pane::Blueprints, 420.0, &[]);
        let (text, cross) = drawn.report_line.expect("drawn");
        assert!((text.center().y - cross.center().y).abs() <= 2.0, "{text:?} {cross:?}");
        let mut rows = unseen_rows(0);
        rows.set_standing(1);
        let (_, painted) = tabs_of(&rows, 1.0, 520.0, Pane::Logs);
        assert!(painted.iter().any(|text| text == "1"), "{painted:?}");
    }

    /// With the lock closed the line and the row about an answer are only text: no cross, and a click where they
    /// stand opens nothing.
    #[test]
    fn a_locked_overlay_shows_the_line_about_an_answer_without_link_and_cross() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let line = t("ov_meldung_zeile");
        let open = report_frames(Some(&line), false, 420.0, &[]);
        let (text, cross) = open.report_line.expect("drawn");
        let on_text = pos2(text.left() + BAR_ICON + 20.0, text.center().y);
        let locked = report_frames(Some(&line), true, 420.0, &[]);
        let (shown, none) = locked.report_line.expect("still shown");
        assert_eq!(none, Rect::NOTHING, "no cross");
        assert!((shown.top() - text.top()).abs() < 4.0, "in its place: {shown:?} {text:?}");
        let out = report_frames(Some(&line), true, 420.0, &[on_text, cross.center()]);
        assert!(!out.open_reports && !out.hide_report_line, "nothing takes a click");
        // The row among the hints: a link with the lock open, text with it closed.
        for (lock, opens) in [(false, true), (true, false)] {
            let at = row_link();
            assert_eq!(report_frames(None, lock, 420.0, &[at]).open_reports, opens, "locked: {lock}");
        }
    }

    /// The place of the link of the row about an answer, found by clicking down the overlay with the lock open.
    fn row_link() -> Pos2 {
        let mut ys = Vec::new();
        for y in (20..580).step_by(4) {
            let at = pos2(60.0, y as f32);
            if report_frames(None, false, 420.0, &[at]).open_reports {
                ys.push(y as f32);
            }
        }
        assert!(!ys.is_empty(), "the row is a link while the lock is open");
        pos2(60.0, ys[ys.len() / 2])
    }

    /// Frames of an overlay on the tab of the hints with one row about an answer and the line `line`.
    fn report_frames(line: Option<&str>, locked: bool, width: f32, clicks: &[Pos2]) -> Output {
        let mut rows = Rows::default();
        let key = versekit_core::my_reports::HINT_KEYS[0];
        rows.push(Row::Hint { text: Phrase::new(key).with("0", "Karte leer").into(), contract: None }, 9);
        frames_with(&rows, line, locked, BarSide::Top, Pane::Logs, width, clicks)
    }

    /// An overlay with tabs and the line `line`, `width` wide, after a click at each of `clicks`.
    fn with_report_line(line: Option<&str>, bar: BarSide, chosen: Pane, width: f32, clicks: &[Pos2]) -> Output {
        frames_with(&unseen_rows(1), line, false, bar, chosen, width, clicks)
    }

    #[allow(clippy::too_many_arguments)]
    fn frames_with(
        rows: &Rows,
        line: Option<&str>,
        locked: bool,
        bar: BarSide,
        chosen: Pane,
        width: f32,
        clicks: &[Pos2],
    ) -> Output {
        let scheme = theme::by_id("original").expect("scheme");
        let status = Message::Plain("Status".into());
        let tabs = &Pane::ALL[..5];
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let mut v = view(scheme, rows, &status, Shown::Open);
        v.tabs = Some(tabs);
        v.tab = chosen;
        v.parts = Parts::only(chosen);
        v.locked = locked;
        v.bar = bar;
        v.report_line = line;
        let mut out = Output::default();
        let frame = |events: Vec<egui::Event>, out: &mut Output| {
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0));
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| *out = show(ui, &v));
            output.textures_delta.clear();
        };
        for _ in 0..3 {
            frame(Vec::new(), &mut out);
        }
        for &at in clicks {
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![egui::Event::PointerMoved(at)], &mut out);
            frame(vec![button(true)], &mut out);
            frame(vec![button(false)], &mut out);
        }
        out
    }

    /// The count in the name for screen readers and in the hint of the tab: the singular is right in both languages.
    #[test]
    fn the_new_hints_are_counted_in_words_in_both_languages() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        assert_eq!(t("ov_reiter_logs_neu_eins"), "1 neuer Hinweis");
        assert_eq!(tf("ov_reiter_logs_neu", &[("0", 3.into())]), "3 neue Hinweise");
        language::set_thread_language(language::Choice::En);
        assert_eq!(t("ov_reiter_logs_neu_eins"), "1 new note");
        assert_eq!(tf("ov_reiter_logs_neu", &[("0", 12.into())]), "12 new notes");
    }

    /// With the number, all the tabs stand in one line inside the window, at the width of a new overlay and at the
    /// narrowest, at every size of the writing, in both languages; the number is always written out and only the tab
    /// of the hints gives up room for it.
    #[test]
    fn with_the_number_all_the_tabs_stand_in_one_line_and_only_its_own_tab_gives_room() {
        let _language = crate::language_lock();
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for percent in [100, 115, 130] {
                for points in versekit_core::font_size::POINTS_RANGE.0..=versekit_core::font_size::POINTS_RANGE.1 {
                    let zoom = crate::window_zoom(points, percent);
                    for width in
                        [versekit_core::overlay::MIN_BAR_WIDTH as f32, versekit_core::overlay::DEFAULT_WIDTH as f32]
                    {
                        let what = format!("{choice:?} {percent} % Stufe {points}, {width}");
                        let (quiet, _) = tabs_of(&Rows::default(), zoom, width, Pane::Blueprints);
                        for (n, count) in [(1, "1"), (12, "9+")] {
                            let (marked, painted) = tabs_of(&unseen_rows(n), zoom, width, Pane::Blueprints);
                            assert!(painted.iter().any(|text| text == count), "{what}: the number: {painted:?}");
                            assert_eq!(marked.len(), 5, "{what}: every tab drawn");
                            for (i, (pane, a)) in marked.iter().enumerate() {
                                assert!((a.top() - marked[0].1.top()).abs() < 0.5, "{what}: {pane:?} in another line");
                                assert!(
                                    a.left() >= PAD - 0.5 && a.right() <= width * zoom - PAD + 0.5,
                                    "{what}: {pane:?} {a:?} sticks out"
                                );
                                for (_, b) in &marked[i + 1..] {
                                    assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{what}: {a:?} lies on {b:?}");
                                }
                            }
                            // The other tabs keep their widths, the tab of the hints is never narrower than without
                            // the number.
                            for ((pane, a), (_, q)) in marked.iter().zip(&quiet) {
                                if *pane != Pane::Logs {
                                    assert!((a.width() - q.width()).abs() < 0.5, "{what}: {pane:?} cut for the dot");
                                } else {
                                    assert!(a.width() >= q.width() - 0.5, "{what}: the tab of the hints got narrower");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// A text without its hyphens and line breaks: a divided name reads like the name.
    fn letters(text: &str) -> String {
        text.chars().filter(|c| !matches!(c, '-' | '\n')).collect()
    }

    /// A long one-word name is divided with a hyphen at a place of the language file, in the small writing; so is
    /// every other name of the catalogue that does not fit, never at a place chosen by the width alone.
    #[test]
    fn a_long_name_is_divided_at_the_places_of_the_language() {
        let _language = crate::language_lock();
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, theme::by_id("original").expect("scheme"));
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let mut wrong = Vec::new();
            for _ in 0..2 {
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    wrong.clear();
                    let places = t(NAME_BREAKS);
                    for entry in versekit_core::telemetry::catalog::CATALOG {
                        let name = entry.name();
                        let shown = name_on_tile(ui, &name, TILE_TARGET);
                        // Every added hyphen sits at a listed place.
                        for (word, drawn) in name.split(' ').zip(shown.split(' ')) {
                            let listed = places.split_whitespace().find(|p| p.replace('|', "") == word);
                            let mut left = word;
                            for line in drawn.split('\n') {
                                if let Some(rest) = left.strip_prefix(line) {
                                    left = rest;
                                    continue;
                                }
                                let head = line.trim_end_matches('-');
                                left = left.strip_prefix(head).unwrap_or(left);
                                let done = &word[..word.len() - left.len()];
                                let mut parts = String::new();
                                let at_place = listed.is_some_and(|p| {
                                    p.split('|').any(|part| {
                                        parts.push_str(part);
                                        parts == done
                                    })
                                });
                                if !at_place {
                                    wrong.push(format!("{word} -> {drawn:?}"));
                                }
                            }
                        }
                    }
                    if language::current() == language::Lang::De {
                        assert_eq!(name_on_tile(ui, "Körpertemperatur", TILE_TARGET), "Körper-\ntemperatur");
                        assert_eq!(name_on_tile(ui, "Außentemperatur", TILE_TARGET), "Außen-\ntemperatur");
                    }
                });
                output.textures_delta.clear();
            }
            assert!(wrong.is_empty(), "{choice:?}: divided without a listed place: {wrong:#?}");
        }
    }

    /// With the names on, every name of the catalogue stands whole on its tile, in both languages and at every width
    /// of the overlay: drawn in full (not cut short with "…"), inside its tile, measured on the painted text.
    #[test]
    fn every_name_of_the_catalogue_stands_whole_on_its_tile() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let catalog = versekit_core::telemetry::catalog::CATALOG;
        let mut checked = 0;
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            // Six tiles to a preset, as many as a board of the overlay shows at most in a row of a wide window.
            for preset in catalog.chunks(6) {
                let tiles: Vec<DashTile> = preset
                    .iter()
                    .map(|entry| DashTile {
                        row: None,
                        icon: "gauge",
                        name: entry.name(),
                        value: "36,5 °C".into(),
                        gauge: None,
                        lamps: None,
                        whole: None,
                        text: false,
                    })
                    .collect();
                let board =
                    Dashboard { presets: Vec::new(), chosen: 0, tiles, waiting: None, names: true, rows: false };
                for width in [220.0, 260.0, 300.0, 360.0, 440.0, 700.0] {
                    let mut shown = view(scheme, &rows, &status, Shown::Open);
                    shown.dashboard = Some(&board);
                    shown.parts = Parts::only(Pane::Dashboard);
                    let mut out = Output::default();
                    let mut shapes = Vec::new();
                    for _ in 0..2 {
                        let input = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 2400.0))),
                            ..Default::default()
                        };
                        let mut output = ctx.run_ui(input, |ui| out = show(ui, &shown));
                        output.textures_delta.clear();
                        shapes = output.shapes;
                    }
                    for tile in &board.tiles {
                        let what = format!("{choice:?} {width}: {:?}", tile.name);
                        let painted = shapes.iter().find_map(|clipped| match &clipped.shape {
                            egui::Shape::Text(text) if letters(text.galley.text()) == letters(&tile.name) => {
                                Some((text, clipped.clip_rect))
                            }
                            _ => None,
                        });
                        let (text, clip) = painted.unwrap_or_else(|| panic!("{what} not painted"));
                        assert!(!text.galley.elided, "{what} is cut short");
                        let small = egui::TextStyle::Small.resolve(&ctx.style_of(ctx.theme())).size;
                        let sizes: Vec<f32> = text.galley.job.sections.iter().map(|s| s.format.font_id.size).collect();
                        assert!(sizes.iter().all(|size| *size == small), "{what} is set smaller: {sizes:?}");
                        // A word goes on in the next line only behind a hyphen.
                        let lines: Vec<String> = text.galley.rows.iter().map(|row| row.text()).collect();
                        for pair in lines.windows(2) {
                            let whole = tile.name.split([' ', '-']).any(|word| pair[0].trim_end().ends_with(word));
                            assert!(
                                pair[0].ends_with([' ', '-']) || whole,
                                "{what} is broken inside a word: {lines:?}"
                            );
                        }
                        assert!(!text.galley.job.justify, "{what} has its letters spread over the width");
                        let rect = text.galley.rect.translate(text.pos.to_vec2());
                        assert!(clip.contains_rect(rect), "{what} at {rect:?} is clipped by {clip:?}");
                        let place = out
                            .tile_rects
                            .iter()
                            .find(|r| r.contains(rect.center()))
                            .unwrap_or_else(|| panic!("{what} on no tile"));
                        assert!(place.shrink(1.0).contains_rect(rect), "{what} at {rect:?} leaves {place:?}");
                        checked += 1;
                    }
                }
            }
        }
        assert_eq!(checked, catalog.len() * 2 * 6, "every name in both languages at every width");
    }

    /// The tiles of the dashboard in a window too low for them tell the window what they lack, and where it cannot
    /// grow so far they roll: the last tile can be brought into the window. In a window tall enough they lack nothing,
    /// and without tiles they say nothing.
    #[test]
    fn the_tiles_of_a_low_overlay_tell_what_they_lack_and_roll() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let tabs = [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other];
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let tiles: Vec<DashTile> = versekit_core::telemetry::catalog::CATALOG[..12]
                .iter()
                .map(|entry| DashTile {
                    row: None,
                    icon: "gauge",
                    name: entry.name(),
                    value: "86 %".into(),
                    gauge: None,
                    lamps: None,
                    whole: None,
                    text: false,
                })
                .collect();
            let board = Dashboard {
                presets: vec![(0, t("tm_preset_generell")), (1, t("tm_preset_flug"))],
                chosen: 0,
                tiles,
                waiting: None,
                names: true,
                rows: false,
            };
            for (width, height) in [(260.0, 260.0), (440.0, 220.0)] {
                let what = format!("{choice:?} {width}x{height}");
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let mut shown = view(scheme, &rows, &status, Shown::Open);
                shown.tabs = Some(&tabs);
                shown.tab = Pane::Dashboard;
                shown.parts = Parts::only(Pane::Dashboard);
                shown.dashboard = Some(&board);
                let size = vec2(width, height);
                let mut time = 0.0;
                let mut run = |events: Vec<egui::Event>| {
                    let mut out = Output::default();
                    time += 0.1;
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        events,
                        time: Some(time),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| out = show(ui, &shown));
                    output.textures_delta.clear();
                    out
                };
                run(Vec::new());
                let out = run(Vec::new());
                let lacks = out.dashboard_need.unwrap_or_else(|| panic!("{what}: the tiles say what they lack"));
                assert!(lacks > 40.0, "{what}: too low, yet lacks only {lacks}");
                assert_eq!(out.need(), None, "{what}: the window does not grow for the tiles, its drawn size holds");
                let last = *out.tile_rects.last().expect("tiles");
                assert!(last.bottom() > height, "{what}: the last tile stands below the window at first: {last:?}");
                // Rolled down, the last tile comes into the window.
                let over = out.tile_rects[0].center();
                run(vec![egui::Event::PointerMoved(over)]);
                run(vec![egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, -4000.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: egui::Modifiers::default(),
                }]);
                let mut out = Output::default();
                for _ in 0..30 {
                    out = run(Vec::new());
                }
                let last = *out.tile_rects.last().expect("tiles");
                assert!(
                    last.bottom() <= height,
                    "{what}: rolled down, the last tile stays out of the window: {last:?}"
                );
            }
            // Tall enough: room to spare; without tiles: nothing to say.
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            shown.parts = Parts::only(Pane::Dashboard);
            shown.dashboard = Some(&board);
            let (out, _) = frame(&shown, vec2(440.0, 1400.0), None);
            assert!(out.dashboard_need.is_some_and(|need| need < 0.0), "{choice:?}: {:?}", out.dashboard_need);
            let empty = Dashboard { tiles: Vec::new(), ..board.clone() };
            shown.dashboard = Some(&empty);
            let (out, _) = frame(&shown, vec2(440.0, 300.0), None);
            assert_eq!(out.dashboard_need, None);
            assert_eq!(out.need(), None);
        }
    }

    /// The mark of a scale and the ring around the symbol stay inside their small tile at every value, clear of its
    /// edge line.
    #[test]
    fn the_mark_of_a_scale_stays_inside_its_small_tile_at_every_value() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let scale = versekit_core::telemetry::look::GRAVITY;
        let tiles: Vec<DashTile> = [0.0, 0.1, 0.25, 0.4, 0.5, 0.6, 0.75, 0.9, 1.0]
            .into_iter()
            .map(|at| DashTile {
                row: None,
                icon: "weight",
                name: t("tm_w_schwerkraft"),
                value: "1,00".into(),
                gauge: Some(Gauge::Range { at, scale }),
                lamps: None,
                whole: None,
                text: false,
            })
            .collect();
        let board = Dashboard { presets: Vec::new(), chosen: 0, tiles, waiting: None, names: true, rows: false };
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.dashboard = Some(&board);
        shown.parts = Parts::only(Pane::Dashboard);
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let mut out = Output::default();
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(440.0, 900.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| out = show(ui, &shown));
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        assert_eq!(out.tile_rects.len(), 9);
        let mut marks = 0;
        for clipped in &shapes {
            let egui::Shape::Circle(circle) = &clipped.shape else { continue };
            let Some(tile) = out.tile_rects.iter().find(|r| r.contains(circle.center)) else { continue };
            let reach = circle.radius + circle.stroke.width / 2.0;
            let spot = Rect::from_center_size(circle.center, Vec2::splat(reach * 2.0));
            // Clear of the edge line of the tile (1 point inside it) by 2 points more.
            assert!(tile.shrink(3.0).contains_rect(spot), "{spot:?} touches the edge of {tile:?}");
            marks += 1;
        }
        assert!(marks >= 9, "every tile has its mark: {marks}");
    }

    /// The dashboard says why it is empty instead of drawing empty tiles, and offers its presets as one slim line of
    /// small names.
    #[test]
    fn the_dashboard_waits_calmly_without_telemetry_and_offers_its_presets_slim() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let waiting = Dashboard { waiting: Some(t("tm_status_wartet")), tiles: Vec::new(), ..dashboard() };
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.parts = Parts::only(Pane::Dashboard);
        shown.dashboard = Some(&waiting);
        let (out, painted) = frame(&shown, vec2(440.0, 300.0), None);
        assert!(out.drawn.contains(&t("tm_status_wartet")));
        assert!(painted.contains(&"Zu Fuss".to_string()), "the presets stand as small names: {painted:?}");
        let empty = Dashboard { tiles: Vec::new(), ..dashboard() };
        shown.dashboard = Some(&empty);
        let (out, _) = frame(&shown, vec2(440.0, 300.0), None);
        assert!(out.drawn.contains(&t("ov_dash_leer")));
    }

    /// A part pulled out has no head: only its content and the grip, no name and no button while the pointer is
    /// elsewhere. Dragging an empty spot moves the window; the way back shows under the pointer and puts the part back.
    #[test]
    fn a_part_alone_has_no_head_moves_by_its_ground_and_shows_its_way_back_under_the_pointer() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let board = dashboard();
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.dashboard = Some(&board);
        let size = vec2(360.0, 260.0);
        let back = pos2(size.x - 2.0 - BAR_BUTTON / 2.0, 2.0 + BAR_BUTTON / 2.0);
        for pane in [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other] {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let run = |events: Vec<egui::Event>| {
                let mut out = Output::default();
                let mut painted = Vec::new();
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| out = show_alone(ui, &shown, pane));
                output.textures_delta.clear();
                for c in &output.shapes {
                    if let egui::Shape::Text(text) = &c.shape {
                        painted.push(text.galley.text().to_string());
                    }
                }
                (out, painted)
            };
            let button = |at: Pos2, pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            };
            run(Vec::new());
            let (out, painted) = run(Vec::new());
            assert!(!painted.contains(&t(pane.text_key())), "{pane:?}: {painted:?}");
            assert!(out.grip.is_some(), "{pane:?}");
            if pane == Pane::Dashboard {
                assert!(out.drawn.iter().any(|d| d == "97 %"));
                assert!(!out.drawn.iter().any(|d| d == "Ultra-Fine Kühler"), "only the dashboard");
                assert!(
                    out.tile_rects[0].top() < 40.0,
                    "the presets and the tiles start at the top: {:?}",
                    out.tile_rects
                );
            }
            // Without the pointer over the window there is no button where the way back would be.
            run(vec![button(back, true), egui::Event::PointerGone]);
            let (out, _) = run(vec![button(back, false), egui::Event::PointerGone]);
            assert!(!out.put_back, "{pane:?}");
            // Dragging an empty spot low in the window moves it.
            let ground = pos2(size.x / 2.0, size.y - 40.0);
            run(vec![egui::Event::PointerMoved(ground)]);
            // A widget that only drags starts its drag with the press.
            let (pressed, _) = run(vec![button(ground, true)]);
            let (moved, _) = run(vec![egui::Event::PointerMoved(ground + vec2(30.0, -10.0))]);
            assert_eq!(pressed.drag.or(moved.drag), Some(Drag::Move), "{pane:?}");
            run(vec![button(ground + vec2(30.0, -10.0), false)]);
            run(vec![egui::Event::PointerMoved(back)]);
            run(vec![button(back, true)]);
            let (out, _) = run(vec![button(back, false)]);
            assert!(out.put_back, "{pane:?}: the button puts the part back");
        }
    }

    /// The parts of a frame: one bit each, the classic ones all but the dashboard (and the compass, which is no part
    /// of the content but a band above it).
    #[test]
    fn the_classic_parts_are_everything_but_the_dashboard() {
        for pane in Pane::ALL {
            assert_eq!(Parts::CLASSIC.has(pane), ![Pane::Dashboard, Pane::Compass].contains(&pane), "{pane:?}");
            assert!(Parts::only(pane).has(pane));
            assert_eq!(Pane::ALL.iter().filter(|p| Parts::only(pane).has(**p)).count(), 1);
        }
        assert_eq!(Parts::of(&Pane::ALL), Parts(0b111111));
    }
    /// Leaving an armistice zone stands in the open overlay in plain words, in both languages; entering one says the
    /// opposite; nothing stands there without a notice, in the folded bar, or while the game does not run.
    #[test]
    fn the_notice_of_an_armistice_zone_stands_in_the_open_overlay_in_both_languages() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            let (calm, painted) = frame(&shown, vec2(440.0, 300.0), None);
            assert!(!painted.contains(&t("ov_zone_verlassen")), "{choice:?}: no notice, no text");
            assert!(calm.drawn.iter().all(|text| text != &t("ov_zone_verlassen")));
            for (zone, key) in [(Zone::Left, "ov_zone_verlassen"), (Zone::Entered, "ov_zone_betreten")] {
                shown.zone = Some(zone);
                let (out, painted) = frame(&shown, vec2(440.0, 300.0), None);
                assert!(painted.contains(&t(key)), "{choice:?} {zone:?}: the notice is painted: {painted:?}");
                assert!(out.drawn.contains(&t(key)), "{choice:?} {zone:?}: and told as drawn");
                // Counter check: the other notice is not painted with it.
                let other = if zone == Zone::Left { "ov_zone_betreten" } else { "ov_zone_verlassen" };
                assert!(!painted.contains(&t(other)), "{choice:?} {zone:?}: only its own words");
            }
            shown.zone = Some(Zone::Left);
            let mut bar = view(scheme, &rows, &status, Shown::Bar);
            bar.zone = Some(Zone::Left);
            let (_, folded) = frame(&bar, vec2(440.0, 300.0), None);
            assert!(!folded.contains(&t("ov_zone_verlassen")), "{choice:?}: the folded bar shows no notice");
            shown.game = false;
            let (_, idle) = frame(&shown, vec2(440.0, 300.0), None);
            assert!(!idle.contains(&t("ov_zone_verlassen")), "{choice:?}: no notice without the game");
        }
        language::set_thread_language(language::Choice::De);
    }

    /// The bar carries the name of the program and no version number, open and folded: the version stands in the
    /// main window only.
    #[test]
    fn the_bar_shows_the_name_without_a_version_number() {
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        // Three numbers joined by dots, as `5.0.0` or `5.0.0-dev`.
        let has_version = |text: &str| {
            text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
                .any(|word| word.split('.').filter(|part| !part.is_empty()).count() >= 3 && !word.contains(".."))
        };
        assert!(has_version("VerseKit 5.0.0-dev") && !has_version("Status 21:14"), "the check sees a version");
        for shown in [Shown::Open, Shown::Bar] {
            let (out, painted) = frame(&view(scheme, &rows, &status, shown), vec2(440.0, 300.0), None);
            assert!(painted.contains(&t("hf_titel")), "{shown:?}: the name stands in the bar: {painted:?}");
            let numbered: Vec<_> = painted.iter().filter(|text| has_version(text)).collect();
            assert!(numbered.is_empty(), "{shown:?}: a version number in the overlay: {numbered:?}");
            assert!(out.title_end > 0.0 && out.title_end < 200.0, "{shown:?}: the title ends after the name");
        }
    }

    #[test]
    fn the_lines_of_the_telemetry_show_only_when_given_the_warnings_on_every_tab_and_the_balance_in_other() {
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let lines = TelemetryLines {
            balance: Some("Kontostand: 1.250.000 aUEC".into()),
            alarms: vec![
                Alarm { icon: "utensils", text: "Hunger niedrig: 12 %".into(), severe: false },
                Alarm { icon: "heart-pulse", text: "Gesundheit niedrig: 24 %".into(), severe: true },
            ],
            earned: None,
            balance_log: None,
        };
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        let (_, painted) = frame(&shown, vec2(440.0, 400.0), None);
        assert!(!painted.iter().any(|t| t.contains("Kontostand") || t.contains("niedrig")), "{painted:?}");

        shown.telemetry = Some(&lines);
        let (out, painted) = frame(&shown, vec2(440.0, 400.0), None);
        for text in ["Kontostand: 1.250.000 aUEC", "Hunger niedrig: 12 %", "Gesundheit niedrig: 24 %"] {
            assert!(painted.contains(&text.to_string()), "{text}: {painted:?}");
            assert!(out.drawn.contains(&text.to_string()), "{text}");
        }

        // With tabs: on the tab of the blueprints the warnings stay, the balance (tab "Sonstiges") goes.
        let tabs = [Pane::Blueprints, Pane::Other];
        shown.tabs = Some(&tabs);
        shown.parts = Parts::only(Pane::Blueprints);
        let (_, painted) = frame(&shown, vec2(440.0, 400.0), None);
        assert!(painted.contains(&"Gesundheit niedrig: 24 %".to_string()), "{painted:?}");
        assert!(!painted.iter().any(|t| t.contains("Kontostand")), "{painted:?}");
        shown.parts = Parts::only(Pane::Other);
        shown.tab = Pane::Other;
        let (_, painted) = frame(&shown, vec2(440.0, 400.0), None);
        assert!(painted.contains(&"Kontostand: 1.250.000 aUEC".to_string()), "{painted:?}");
    }

    /// The balance "according to the log" stands in the tab "Sonstiges" only while the telemetry gives no balance.
    #[test]
    fn the_balance_according_to_the_log_stands_only_while_the_telemetry_gives_no_balance() {
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let logged = "Kontostand laut Log: 5 aUEC".to_string();
        let only_log = TelemetryLines { balance_log: Some(logged.clone()), ..TelemetryLines::default() };
        let with_live = TelemetryLines { balance: Some("Kontostand: 9 aUEC".into()), ..only_log.clone() };
        let mut v = view(scheme, &rows, &status, Shown::Open);
        v.telemetry = Some(&only_log);
        let (out, painted) = frame(&v, vec2(440.0, 400.0), None);
        assert!(painted.contains(&logged) && out.drawn.contains(&logged), "{painted:?}");
        v.telemetry = Some(&with_live);
        let (_, painted) = frame(&v, vec2(440.0, 400.0), None);
        assert!(painted.contains(&"Kontostand: 9 aUEC".to_string()) && !painted.contains(&logged), "{painted:?}");
    }

    /// The line "earned today" carries no button: with it the overlay has not one button more than without it. It is
    /// switched in the settings alone.
    #[test]
    fn the_line_earned_today_has_no_button() {
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let earned = crate::earned_today::Earned { net: 245_000, ..Default::default() };
        let lines = TelemetryLines { earned: Some(earned), ..TelemetryLines::default() };
        let without = TelemetryLines { balance: Some("Kontostand: 9 aUEC".into()), ..TelemetryLines::default() };
        let with = TelemetryLines { balance: without.balance.clone(), ..lines };
        let buttons = |telemetry: &TelemetryLines| {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.telemetry = Some(telemetry);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            ctx.enable_accesskit();
            let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, vec2(440.0, 400.0)));
            let mut count = 0;
            for _ in 0..2 {
                let input = egui::RawInput { screen_rect, ..Default::default() };
                let mut output = ctx.run_ui(input, |ui| {
                    show(ui, &v);
                });
                output.textures_delta.clear();
                if let Some(tree) = output.platform_output.accesskit_update {
                    count = tree.nodes.iter().filter(|(_, node)| node.role() == egui::accesskit::Role::Button).count();
                }
            }
            count
        };
        assert!(buttons(&without) > 0, "the overlay's own buttons are counted");
        assert_eq!(buttons(&with), buttons(&without), "no button at the line");
    }

    /// The line "earned today" stands under the balance in the tab "Sonstiges", in green or red by its sign.
    /// A standing bounty contract beside a normal one: its count stands under it, it is not counted as running, the
    /// switch takes the line away and the streamer mode covers the money.
    #[test]
    fn a_standing_bounty_contract_shows_its_kills_under_it() {
        use versekit_core::bounty::Tally;
        use versekit_core::language::{Choice, set_thread_language};
        use versekit_core::streamer;
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let mut standing = line("A Call to Arms", "A Call to Arms", &[], false);
        standing.bounty = Some(Tally { count: 3, amount: 1500 });
        let contracts = [standing, line("Cargo run", "Cargo run", &["Deliver the boxes"], false)];
        let size = vec2(300.0, 300.0);
        for (choice, name) in [(Choice::De, "de"), (Choice::En, "en")] {
            set_thread_language(choice);
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.contracts = &contracts;
            let count = bounty_text(Tally { count: 3, amount: 1500 });
            let (out, painted) = frame(&v, size, None);
            assert!(painted.contains(&count) && out.contract_texts.contains(&count), "{painted:?}");
            assert!(count.contains('3') && count.contains("1"), "{count}");
            assert!(out.contract_texts.contains(&contracts_head(1, 10)), "{:?}", out.contract_texts);
            v.bounty_line = false;
            let (out, painted) = frame(&v, size, None);
            assert!(!painted.contains(&count) && out.contract_texts.contains(&contracts_head(1, 10)), "{painted:?}");
            v.bounty_line = true;
            streamer::set_thread_active(Some(true));
            let covered = bounty_text(Tally { count: 3, amount: 1500 });
            assert!(covered.contains(&streamer::placeholder()) && !covered.contains("500"), "{covered}");
            streamer::set_thread_active(None);
            for (number, scheme) in crate::test_picture::dark_and_light().into_iter().enumerate() {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let mut v = view(scheme, &rows, &status, Shown::Open);
                v.contracts = &contracts;
                v.opacity = 1.0;
                let image = crate::test_picture::frame(&ctx, scheme, size, 2.0, |ui| {
                    show(ui, &v);
                });
                crate::test_picture::keep(&image, &format!("abschuesse-{name}-{number}.png"));
            }
        }
        set_thread_language(Choice::De);
    }

    #[test]
    fn the_line_earned_today_stands_in_other() {
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let earned = crate::earned_today::Earned {
            net: 245_000,
            posts: vec![("Verkauf".into(), 260_000)],
            ..Default::default()
        };
        let lines = TelemetryLines { earned: Some(earned.clone()), ..TelemetryLines::default() };
        let mut v = view(scheme, &rows, &status, Shown::Open);
        let size = vec2(440.0, 400.0);
        let (none, _) = frame(&v, size, None);
        assert!(!none.drawn.contains(&earned.line()), "no telemetry: no line");
        v.telemetry = Some(&lines);
        let (out, painted) = frame(&v, size, None);
        assert!(painted.contains(&earned.line()) && out.drawn.contains(&earned.line()), "{painted:?}");
        // On another tab the line goes with the balance.
        let tabs = [Pane::Blueprints, Pane::Other];
        v.tabs = Some(&tabs);
        v.parts = Parts::only(Pane::Blueprints);
        assert!(!frame(&v, size, None).0.drawn.contains(&earned.line()));
    }

    #[test]
    fn the_hangar_line_shows_only_when_given_and_is_cut_off_instead_of_widening_the_window() {
        let scheme = theme::by_id("original").expect("scheme");
        let (rows, status) = (rows(), Message::Plain("Status".into()));
        let line = OverlayLine {
            label: "EXHANG".into(),
            phase: Some(Phase::Closed),
            lamps: [Lamp::Green, Lamp::Green, Lamp::Green, Lamp::Green, Lamp::Red],
            text: "öffnet in 14:39".into(),
        };
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        let (without, painted) = frame(&shown, vec2(440.0, 300.0), None);
        assert!(!painted.iter().any(|t| t.contains("EXHANG") || t.contains("14:39")), "{painted:?}");
        assert!(!without.drawn.iter().any(|t| t.contains("EXHANG")));

        shown.hangar = Some(&line);
        let (with, painted) = frame(&shown, vec2(440.0, 300.0), None);
        assert!(
            painted.contains(&"EXHANG".to_string()) && painted.contains(&"öffnet in 14:39".to_string()),
            "{painted:?}"
        );
        assert!(with.drawn.contains(&"EXHANG öffnet in 14:39".to_string()));
        assert_eq!(with.min_width, without.min_width, "the line asks for no more room");

        // Where the line has no room the text is cut with "…" (the galley keeps the whole text and says it
        // was elided), and it stays inside the window.
        let elided = |width: f32| {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let mut found = None;
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 300.0))),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    show(ui, &shown);
                });
                output.textures_delta.clear();
                found = output.shapes.iter().find_map(|c| match &c.shape {
                    egui::Shape::Text(text) if text.galley.text() == "öffnet in 14:39" => {
                        Some((text.galley.elided, text.pos.x + text.galley.size().x))
                    }
                    _ => None,
                });
            }
            found.expect("the text of the line is drawn")
        };
        let (cut, right_edge) = elided(150.0);
        assert!(cut && right_edge <= 150.0, "cut off at the edge of the window: {cut} {right_edge}");
        assert!(!elided(440.0).0, "whole where there is room");
    }

    /// A drawn text: what it says, its left and right end, its top, and whether it was cut with "…".
    struct Drawn {
        text: String,
        left: f32,
        right: f32,
        top: f32,
        cut: bool,
    }

    /// Draws `view` `width` points wide in the text size `points`, the pointer at `pointer`, tooltips at once.
    fn drawn(view: &View, width: f32, points: i64, pointer: Option<Pos2>) -> Vec<Drawn> {
        drawn_with_width(view, width, points, pointer).1
    }

    /// [`drawn`] with the narrowest width the overlay asks for in that frame.
    fn drawn_with_width(view: &View, width: f32, points: i64, pointer: Option<Pos2>) -> (f32, Vec<Drawn>) {
        let (out, found) = drawn_all(view, width, points, pointer);
        (out.min_width, found)
    }

    /// In 496 points, at the usual size of the writing, every name of the five tabs stands whole, without a number and
    /// with one or two digits at the hints, and no tab moves or grows when the number comes.
    #[test]
    fn every_tab_name_stands_whole_in_496_points_with_and_without_the_number() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let status = Message::Plain("Status".into());
        let tabs = &Pane::ALL[..5];
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            // The narrowest width that takes all names beside the count with the tight sides: what they take in a very
            // wide overlay, less the difference of the sides. The overlay is zoomed as a whole, so a window of 496
            // leaves fewer points the larger the writing is: every width from there up counts.
            let points = 1;
            let none = Rows::default();
            let mut wide = view(scheme, &none, &status, Shown::Open);
            wide.tabs = Some(tabs);
            wide.tab = tabs[0];
            let (wide, _) = drawn_all(&wide, 2000.0, points, None);
            let taken: f32 = wide.tab_rects.iter().map(|(_, r)| r.width()).sum();
            // Tight sides are four points together.
            let tight = taken + 4.0 * TAB_GAP - 5.0 * (TabSize::Small.inset() - 4.0);
            // Two points more for the rounding of the sides, five for that of the names.
            let narrowest = (tight + 2.0 * PAD + 7.0).ceil();
            assert!(narrowest < 400.0, "{choice:?}: {narrowest}");
            for width in [narrowest, narrowest + 12.0, narrowest + 30.0, 420.0, 440.0, 496.0] {
                let mut places: Vec<Vec<(Pane, Rect)>> = Vec::new();
                for hints in [0, 3, 12] {
                    let mut rows = Rows::default();
                    for n in 0..hints {
                        rows.push(Row::Hint { text: Message::Plain(format!("Hinweis {n}")), contract: None }, 20);
                    }
                    let mut shown = view(scheme, &rows, &status, Shown::Open);
                    shown.tabs = Some(tabs);
                    shown.tab = tabs[0];
                    shown.parts = Parts::only(tabs[0]);
                    let (out, found) = drawn_all(&shown, width, points, None);
                    let what = format!("{choice:?} {width} wide, {hints} hints");
                    for pane in tabs {
                        let name = t(pane.text_key());
                        let drawn = found.iter().find(|d| d.text == name).unwrap_or_else(|| panic!("{what}: {name}"));
                        assert!(!drawn.cut, "{what}: {name} is cut");
                    }
                    assert!(out.tab_rects.iter().all(|(_, r)| r.right() <= width - PAD + 0.5), "{what}: sticks out");
                    places.push(out.tab_rects);
                }
                for other in &places[1..] {
                    for ((pane, a), (_, b)) in places[0].iter().zip(other) {
                        let same = (a.left() - b.left()).abs() < 0.5 && (a.width() - b.width()).abs() < 0.5;
                        assert!(same, "{choice:?} {width}: {pane:?} moves with the number: {a:?} {b:?}");
                    }
                }
            }
        }
    }

    /// The hint of every tab, and of everything else the pointer can rest on in the top lines, stands whole inside the
    /// window, in 496 points and in the narrowest width.
    #[test]
    fn every_hint_stands_whole_inside_the_window() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("scheme");
        let status = Message::Plain("Status".into());
        let tabs = &Pane::ALL[..5];
        let line = "Neue Antwort auf deine Meldung: der Scanner zeigt nach dem Patch keine Werte mehr an";
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let mut rows = rows();
            rows.push(Row::Hint { text: Message::Plain("Noch ein Hinweis".into()), contract: None }, 20);
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            shown.tabs = Some(tabs);
            shown.tab = tabs[0];
            shown.parts = Parts::only(tabs[0]);
            shown.report_line = Some(line);
            for width in [versekit_core::overlay::MIN_BAR_WIDTH as f32, 496.0] {
                let points = 1;
                let (out, _) = drawn_all(&shown, width, points, None);
                let mut places: Vec<Pos2> = out.tab_rects.iter().map(|(_, r)| r.center()).collect();
                let lowest = places[0].y;
                let mut y = 6.0;
                while y < lowest {
                    let mut x = 6.0;
                    while x < width {
                        places.push(pos2(x, y));
                        x += 16.0;
                    }
                    y += 12.0;
                }
                let mut hints = 0;
                for (index, at) in places.into_iter().enumerate() {
                    let (_, found) = drawn_all(&shown, width, points, Some(at));
                    if index < tabs.len() {
                        let told = t("ov_reiter_h");
                        assert!(found.iter().any(|d| d.text.contains(&told)), "{choice:?} {width}: no hint at {at:?}");
                        hints += 1;
                    }
                    for d in &found {
                        let inside = d.left >= -0.5 && d.right <= width + 0.5;
                        assert!(inside, "{choice:?} {width} at {at:?}: {:?} {} to {}", d.text, d.left, d.right);
                    }
                }
                assert_eq!(hints, tabs.len());
            }
        }
    }

    /// [`drawn`] with the whole output of the last frame.
    fn drawn_all(view: &View, width: f32, points: i64, pointer: Option<Pos2>) -> (Output, Vec<Drawn>) {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, view.scheme);
        crate::apply_size(&ctx, points);
        ctx.all_styles_mut(|style| {
            style.interaction.tooltip_delay = 0.0;
            style.interaction.show_tooltips_only_when_still = false;
        });
        let (mut found, mut last) = (Vec::new(), Output::default());
        for _ in 0..4 {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 400.0))),
                ..Default::default()
            };
            input.events.extend(pointer.map(egui::Event::PointerMoved));
            let mut output = ctx.run_ui(input, |ui| {
                last = show(ui, view);
            });
            output.textures_delta.clear();
            found = output
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Text(text) => Some(Drawn {
                        text: text.galley.text().to_string(),
                        // A right-aligned text is laid out from its right end: its rect says where it stands.
                        left: text.pos.x + text.galley.rect.min.x,
                        right: text.pos.x + text.galley.rect.max.x,
                        top: text.pos.y,
                        cut: text.galley.elided,
                    }),
                    _ => None,
                })
                .collect();
        }
        (last, found)
    }

    /// The shard stands at the right of the first line in every text size and the narrowest window: whole and inside
    /// it. The status before it is cut where the room ends; its whole name shows on hover; without the game it goes.
    #[test]
    fn the_shard_stands_whole_at_the_right_of_the_first_line_in_every_size() {
        let scheme = theme::by_id("original").expect("scheme");
        let rows = rows();
        let status =
            Message::Plain("444 Baupläne · Log gelesen · geprüft 17:26:00 · nichts Neues seit dem Start".into());
        let (short, whole) = ("euw1b · 420 · FPS 41 · Server 19,5", "Shard: EU-West 12881860-420 · seit 17:26");
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.shard = Some(short);
        shown.shard_hint = Some(whole);
        let (low, high) = versekit_core::font_size::POINTS_RANGE;
        for points in low..=high {
            // The narrowest the overlay lets itself be made in this size: what its bar needs.
            let (bar, _) = drawn_with_width(&shown, 440.0, points, None);
            let narrowest = bar.max(versekit_core::overlay::MIN_BAR_WIDTH as f32).ceil();
            for width in [narrowest, 440.0] {
                let what = format!("Stufe {points}, {width} breit");
                let texts = drawn(&shown, width, points, None);
                let shard = texts.iter().find(|t| t.text == short).unwrap_or_else(|| panic!("{what}: no shard"));
                let (left, right, cut) = (shard.left, shard.right, shard.cut);
                assert!(
                    !cut && right <= width - PAD + 0.5,
                    "{what}: the shard is cut or sticks out: {left}..{right} {cut}"
                );
                assert!(right >= width - PAD - 2.0, "{what}: the shard stands at the right edge: {left}..{right}");
                let first = texts.iter().find(|t| t.text == status.render()).unwrap_or_else(|| panic!("{what}"));
                assert!((first.top - shard.top).abs() < 2.0, "{what}: status and shard share the first line");
                assert!(first.right <= shard.left + 0.5, "{what}: the status runs into the shard");
                if width == narrowest {
                    assert!(first.cut, "{what}: the status gives way, not the shard");
                }
            }
        }
        // On hover the whole name shows.
        let texts = drawn(&shown, 440.0, 1, None);
        assert!(!texts.iter().any(|t| t.text == whole));
        let shard = texts.iter().find(|t| t.text == short).expect("shard");
        let over = Pos2::new((shard.left + shard.right) / 2.0, shard.top + 4.0);
        assert!(drawn(&shown, 440.0, 1, Some(over)).iter().any(|t| t.text == whole), "the hint shows on hover");
        // Without the game the shard goes and the status has the line to itself.
        shown.game = false;
        let texts = drawn(&shown, 440.0, 1, None);
        assert!(!texts.iter().any(|t| t.text == short));
        assert!(texts.iter().any(|t| t.text == status.render() && !t.cut));
    }

    /// What the unit wants of the scanned ores stands whole under the signature line, and only with it.
    #[test]
    fn the_demand_of_the_unit_stands_under_the_signature_line_and_only_with_it() {
        let scheme = theme::by_id("original").expect("scheme");
        let rows = rows();
        let status = Message::Plain("12 Baupläne".into());
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        let (signature, wanted) = ("Signatur: 8,420 → 2× Agricium", "Die Einheit sucht: 40 SCU Agricium (ab Q 650)");
        shown.demand = Some(wanted);
        assert!(!drawn(&shown, 440.0, 1, None).iter().any(|t| t.text == wanted), "no signature line: no demand");
        shown.signature = Some(signature);
        let texts = drawn(&shown, 440.0, 1, None);
        let read = texts.iter().find(|t| t.text == signature).expect("the signature line");
        let line = texts.iter().find(|t| t.text == wanted).expect("the demand is drawn");
        assert!(line.top > read.top, "under the signature line: {} over {}", line.top, read.top);
        assert!(!line.cut, "whole");
    }

    /// Streamer mode: the lines of the overlay (status, hints, the signature line) hide a path, a
    /// learned handle and a mail address; with the mode off they stand as they are, in both languages.
    #[test]
    fn the_overlay_hides_private_values_in_streamer_mode() {
        let scheme = theme::by_id("original").expect("scheme");
        let handle = "Overlaypilot4711";
        streamer::learn(handle);
        let path = r"D:\Spiele\Privat\Starter.exe";
        let mail = "pilot@example.org";
        let status = Message::Plain(format!("Start nicht möglich: {path}, gemeldet von {mail}"));
        let mut rows = rows();
        rows.push(Row::Hint { text: Message::Plain(format!("Willkommen {handle}")), contract: None }, 20);
        let signature = format!("Signal von {handle} in {path}");
        let mut shown = view(scheme, &rows, &status, Shown::Open);
        shown.signature = Some(signature.as_str());
        let secrets = [path, mail, handle];
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            streamer::set_thread_active(Some(false));
            let (_, open) = frame(&shown, vec2(520.0, 320.0), None);
            let open = open.join("\n");
            streamer::set_thread_active(Some(true));
            let (_, covered) = frame(&shown, vec2(520.0, 320.0), None);
            let covered = covered.join("\n");
            streamer::set_thread_active(None);
            language::set_thread_language(language::Choice::Auto);
            for secret in secrets {
                assert!(open.contains(secret), "{choice:?}: without the mode the overlay shows {secret}\n{open}");
                assert!(
                    !covered.contains(secret),
                    "{choice:?}: the overlay shows {secret} in streamer mode\n{covered}"
                );
            }
            assert!(covered.contains(if choice == language::Choice::De { "[Geschwärzt]" } else { "[Redacted]" }));
        }
    }

    fn extras() -> Vec<Extra> {
        ["star", "circle", "info"]
            .into_iter()
            .map(|icon| Extra {
                action: Action::Extra(icon),
                icon,
                meaning: format!("Probe {icon}"),
                id: icon,
                tone: Tone::Normal,
            })
            .collect()
    }

    const FIXED: [Action; 6] =
        [Action::Quit, Action::Clear, Action::Fold, Action::Lock, Action::Rescan, Action::Overview];

    /// Nothing cut off: every button inside the bar, right of the title,
    /// none on another.
    fn nothing_cut_off(out: &Output, width: f32) -> Result<(), String> {
        let mut rects: Vec<Rect> = out.buttons.iter().map(|(_, r)| *r).chain(out.more).collect();
        rects.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        for r in &rects {
            if r.min.x < 0.0 || r.max.x > width + 0.5 {
                return Err(format!("{r:?} outside 0..{width}"));
            }
        }
        let right: Vec<&Rect> = rects.iter().filter(|r| r.min.x >= out.title_end - 0.5).collect();
        if right.len() + out.buttons.iter().filter(|(_, r)| r.max.x <= out.title_end + 0.5).count() != rects.len() {
            return Err(format!("a button on the title, which ends at {}", out.title_end));
        }
        if rects.windows(2).any(|w| w[0].max.x > w[1].min.x + 0.5) {
            return Err("two buttons on each other".into());
        }
        Ok(())
    }

    /// The colours of the icons painted inside `rect` of a frame of `view`: an icon is a textured rectangle of
    /// the size of a bar icon, filled with its tint (or a mesh with the tint at its corners).
    fn colours_in(view: &View, rect: Rect) -> Vec<Color32> {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, view.scheme);
        let mut colours = Vec::new();
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, BAR_HEIGHT))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui, view);
            });
            output.textures_delta.clear();
            colours = output
                .shapes
                .iter()
                .flat_map(|c| match &c.shape {
                    egui::Shape::Rect(icon)
                        if icon.rect.size() == Vec2::splat(BAR_ICON) && rect.contains_rect(icon.rect) =>
                    {
                        vec![icon.fill]
                    }
                    egui::Shape::Mesh(mesh) => {
                        mesh.vertices.iter().filter(|v| rect.contains(v.pos)).map(|v| v.color).collect()
                    }
                    _ => Vec::new(),
                })
                .collect();
        }
        colours
    }

    /// An extra stands in the colour of its tone: grey when normal, the accent when lit, yellow for a flash, red for a
    /// fault.
    #[test]
    fn an_extra_is_drawn_in_the_colour_of_its_tone() {
        let rows = rows();
        let status = Message::Plain(String::new());
        for scheme in theme::schemes() {
            let normal = scheme.icon(IconTint::Normal);
            let looks = [
                (Tone::Normal, normal),
                (Tone::Lit, scheme.accent),
                (Tone::Flash, scheme.yellow),
                (Tone::Fault, scheme.red),
            ];
            for (look, expected) in looks {
                let tone = look;
                assert_eq!(tone.tint(scheme, normal), expected, "{}: {look:?}", scheme.id);
                let extras = [Extra {
                    action: Action::Extra("probe"),
                    icon: "timer",
                    meaning: "probe".into(),
                    id: "probe",
                    tone,
                }];
                let mut v = view(scheme, &rows, &status, Shown::Bar);
                v.extras = &extras;
                let (out, _) = frame(&v, vec2(900.0, BAR_HEIGHT), None);
                let (_, rect) = *out.buttons.iter().find(|(a, _)| *a == Action::Extra("probe")).expect("the button");
                let colours = colours_in(&v, rect);
                assert!(!colours.is_empty(), "{}: the icon is painted", scheme.id);
                assert!(
                    colours.iter().all(|c| *c == color(expected)),
                    "{}: {look:?} wants {:?}, painted {:?}",
                    scheme.id,
                    color(expected),
                    colours.iter().map(|c| format!("{c:?}")).collect::<std::collections::BTreeSet<_>>()
                );
            }
        }
    }

    /// Narrow: the fixed buttons all there, the extras behind "⋯".
    /// Wide: every extra in the bar, no "⋯". Nothing cut off either way.
    #[test]
    fn extras_stand_in_the_bar_while_there_is_room() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let extras = extras();
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Bar);
            v.extras = &extras;
            let (first, _) = frame(&v, vec2(900.0, BAR_HEIGHT), None);
            let narrow = first.min_width;
            let (out, _) = frame(&v, vec2(narrow, BAR_HEIGHT), None);
            for action in FIXED {
                assert!(out.buttons.iter().any(|(a, _)| *a == action), "{}: {action:?} fehlt", scheme.id);
            }
            assert!(out.more.is_some(), "{}: no ⋯ at {narrow}", scheme.id);
            assert_eq!(out.in_menu.len(), 3, "{}: at the narrowest no extra fits", scheme.id);
            nothing_cut_off(&out, narrow).unwrap_or_else(|e| panic!("{} schmal: {e}", scheme.id));

            let (wide, _) = frame(&v, vec2(900.0, BAR_HEIGHT), None);
            assert!(wide.more.is_none() && wide.in_menu.is_empty(), "{}", scheme.id);
            for extra in &extras {
                assert!(wide.buttons.iter().any(|(a, _)| *a == extra.action), "{}", scheme.id);
            }
            nothing_cut_off(&wide, 900.0).unwrap_or_else(|e| panic!("{} breit: {e}", scheme.id));

            // One place more than the narrowest: one extra stands, two wait.
            let (between, _) = frame(&v, vec2(narrow + BAR_BUTTON, BAR_HEIGHT), None);
            assert_eq!(between.in_menu.len(), 2, "{}", scheme.id);
            nothing_cut_off(&between, narrow + BAR_BUTTON).unwrap_or_else(|e| panic!("{} dazwischen: {e}", scheme.id));
        }
        assert_eq!(extras_direct(300.0, 100.0, 6, 0), 0);
        assert_eq!(extras_direct(1000.0, 100.0, 6, 3), 3);
    }

    /// In a bar too narrow for the title and the buttons the title gives way: cut with "…", then gone; the buttons all
    /// stay, none on another or on the title, at the smallest and the largest size of the text, in both languages.
    #[test]
    fn a_narrow_bar_gives_the_title_way_and_keeps_every_button() {
        let _language = crate::language_lock();
        let rows = rows();
        let status = Message::Plain("Status".into());
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for scheme in theme::schemes() {
                for shown in [Shown::Bar, Shown::Open] {
                    for points in [0, 7] {
                        let ctx = egui::Context::default();
                        crate::install(&ctx);
                        crate::apply(&ctx, scheme);
                        ctx.set_zoom_factor(versekit_core::font_size::zoom_factor(points));
                        let mut titles = Vec::new();
                        for width in [160.0, 200.0, 264.0, 600.0] {
                            let v = view(scheme, &rows, &status, shown);
                            let mut out = Output::default();
                            for _ in 0..2 {
                                let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 300.0));
                                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                                let mut output = ctx.run_ui(input, |ui| out = show(ui, &v));
                                output.textures_delta.clear();
                            }
                            let what = format!("{choice:?} {} {shown:?} size {points} width {width}", scheme.id);
                            for action in FIXED {
                                assert!(out.buttons.iter().any(|(a, _)| *a == action), "{what}: {action:?} missing");
                            }
                            nothing_cut_off(&out, width).unwrap_or_else(|e| panic!("{what}: {e}"));
                            titles.push(out.title_end);
                        }
                        // The title shrinks with the window and stands whole where there is room.
                        assert!(
                            titles[0] <= titles[1] && titles[1] <= titles[2] && titles[2] <= titles[3],
                            "{titles:?}"
                        );
                        assert!(titles[0] <= 0.5, "no title at 160: {titles:?}");
                        assert!(titles[3] > 40.0, "the whole title at 600: {titles:?}");
                    }
                }
            }
        }
        language::set_thread_language(language::Choice::De);
    }

    /// "⋯" opens the hidden extras where the title was; a click on one
    /// acts and closes it again.
    /// The hint shown after the pointer rests at `at` for a while.
    fn hint_at(v: &View, at: Pos2) -> Option<String> {
        hinted(v, at).hint
    }

    /// What the frame says after the pointer rests at `at` for a while.
    fn hinted(v: &View, at: Pos2) -> Output {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, v.scheme);
        let mut out = Output::default();
        for n in 0..8 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 300.0))),
                time: Some(f64::from(n) * 0.3),
                events: if n == 0 { vec![egui::Event::PointerMoved(at)] } else { vec![] },
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| out = show(ui, v));
            output.textures_delta.clear();
        }
        out
    }

    /// The hint says where its symbol stands, for the window of the hint to keep clear of it, in both ways of
    /// showing hints, and says nothing while there is no hint.
    #[test]
    fn a_hint_tells_where_its_symbol_stands() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Open);
        let (out, _) = frame(&v, vec2(600.0, 300.0), None);
        let button = out.buttons.iter().find(|(a, _)| *a == Action::Rescan).map(|(_, r)| *r).expect("rescan");
        for outside in [false, true] {
            v.hints_outside = outside;
            let shown = hinted(&v, button.center());
            assert_eq!(shown.hint, Some(t("ov_h_neulesen")), "outside {outside}");
            let seen = shown.hint_rect.unwrap_or_else(|| panic!("outside {outside}: no place for the hint"));
            assert!(seen.contains(button.center()) && seen.width() <= button.width() + 1.0, "{seen:?} vs {button:?}");
            let idle = hinted(&v, pos2(300.0, 150.0));
            assert!(idle.hint.is_none() && idle.hint_rect.is_none(), "no hint and no place away from every symbol");
        }
    }

    /// Every button of the bar shows its own hint, as 4.12 did; the free bar
    /// the one for moving the window.
    #[test]
    fn every_button_shows_its_own_hint() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let scheme = theme::by_id("original").expect("original");
        let v = view(scheme, &rows, &status, Shown::Open);
        let (out, _) = frame(&v, vec2(600.0, 300.0), None);
        let own = [
            (Action::Quit, "hinweis_schliessen"),
            (Action::Clear, "ov_h_leeren"),
            (Action::Fold, "ov_h_einklappen"),
            (Action::Lock, "hinweis_schloss_zu"),
            (Action::Rescan, "ov_h_neulesen"),
            (Action::Overview, "hinweis_einstellungen"),
        ];
        for (action, key) in own {
            let at = out.buttons.iter().find(|(a, _)| *a == action).map(|(_, r)| r.center());
            let at = at.unwrap_or_else(|| panic!("{action:?} is drawn"));
            assert_eq!(hint_at(&v, at), Some(t(key)), "{action:?}");
        }
        let title = pos2(PAD + 4.0, BAR_HEIGHT / 2.0);
        assert_eq!(hint_at(&v, title), Some(t("hinweis_ziehen")), "the free bar");
    }

    /// The keys of the hints of every symbol the overlay shows: its bar, the buttons that other parts put into it
    /// (the eye, the graduation cap, the timer, the bell), its strip, its rows and its lamps.
    const SYMBOL_HINTS: &[&str] = &[
        "hinweis_ziehen",
        "hinweis_groesse",
        "hinweis_schliessen",
        "ov_h_leeren",
        "ov_h_einklappen",
        "hinweis_ausklappen",
        "hinweis_schloss",
        "hinweis_schloss_zu",
        "ov_h_neulesen",
        "hinweis_einstellungen",
        "s_sp_start",
        "ov_h_mehr",
        "ov_h_mehr_zu",
        "ov_streifen_h",
        "hinweis_scanner_an",
        "hinweis_scanner_tot",
        "hinweis_scanner_aus",
        "hinweis_anlernen",
        "hinweis_versionen",
        "hf_hinweis_update_da",
        "ov_auftrag_weg",
        "s_p9_rueckgaengig",
        "s_cz_lampen",
        "ov_h_hangar",
        "ov_h_ziel_offen",
        "ov_a_ziele_zeigen",
        "ov_a_ziele_verbergen",
        "ov_h_zeile_gefunden",
        "ov_h_zeile_hinweis",
        "ov_h_zeile_katalog",
        "ov_h_zeile_merkliste",
    ];

    /// No symbol is left without words: every hint exists in both language files itself (an empty English text
    /// would silently fall back to German) and is no bare key.
    #[test]
    fn every_symbol_of_the_overlay_has_a_hint_in_both_languages() {
        for (index, name) in [(0, "de"), (1, "en")] {
            let table = &language::tables()[index];
            for key in SYMBOL_HINTS {
                let text = table.texts.get(*key).map_or("", String::as_str).trim();
                assert!(!text.is_empty(), "{name}: the hint {key} is missing or empty");
                assert_ne!(text, *key, "{name}: the hint {key} is its own key");
            }
        }
        // The buttons themselves: whatever state the bar is in, each has a hint that is not empty.
        let scheme = theme::by_id("original").expect("original");
        let (rows, status) = (rows(), Message::Plain("x".into()));
        for lang in [language::Lang::De, language::Lang::En] {
            language::with_language(lang, || {
                for (open, locked, launcher) in [(true, false, false), (false, true, true)] {
                    let mut v = view(scheme, &rows, &status, if open { Shown::Open } else { Shown::Bar });
                    (v.locked, v.launcher) = (locked, launcher);
                    let buttons = bar_buttons(&v);
                    assert_eq!(buttons.len(), if launcher { 7 } else { 6 }, "{lang:?}: the buttons of the bar");
                    for (action, _, _, meaning, _) in buttons {
                        assert!(!meaning.trim().is_empty(), "{lang:?}: {action:?} has no hint");
                        assert!(
                            !meaning.starts_with("ov_") && !meaning.starts_with("hinweis_"),
                            "{lang:?}: {action:?} shows a key: {meaning}"
                        );
                    }
                }
            });
        }
    }

    /// The icons in front of the rows say what they mean on hover: the green tick, the grey "i", the blue circle
    /// and the gold star, each its own words.
    #[test]
    fn the_icons_of_the_rows_say_what_they_mean_on_hover() {
        let scheme = theme::by_id("original").expect("original");
        let mut rows = Rows::default();
        let catalog = |watch_title: Option<&str>| Row::Catalog {
            name: "Probe".into(),
            kind: "Kühler".into(),
            time: "12:00:00".into(),
            watch_title: watch_title.map(str::to_string),
        };
        rows.push(catalog(Some("Meine Liste")), 20);
        rows.push(catalog(None), 20);
        rows.push(Row::Hint { text: Message::Plain("Ein Hinweis".into()), contract: None }, 20);
        rows.push(
            Row::Found {
                name: "Ultra-Fine Kühler".into(),
                kind: "Kühler".into(),
                code: "S2".into(),
                time: "12:00:00".into(),
                caught_up: false,
            },
            20,
        );
        let status = Message::Plain("x".into());
        let mut v = view(scheme, &rows, &status, Shown::Open);
        // As a tooltip, and as the program shows its hints: in the window of their own (`hints_outside`).
        for outside in [false, true] {
            v.hints_outside = outside;
            let mut seen = std::collections::BTreeSet::new();
            for y in (30..300).step_by(4) {
                for x in [10.0, 16.0, 22.0] {
                    seen.extend(hint_at(&v, pos2(x, y as f32)));
                }
            }
            for key in ["ov_h_zeile_gefunden", "ov_h_zeile_hinweis", "ov_h_zeile_katalog", "ov_h_zeile_merkliste"] {
                assert!(seen.contains(&t(key)), "outside {outside}: the icon with {key} shows no hint: {seen:?}");
            }
        }
    }

    /// The circle before an open objective and the name of the server hint too, the way the program shows its
    /// hints (in the window of their own).
    #[test]
    fn the_open_objective_and_the_server_name_hint_in_the_window_of_their_own() {
        let scheme = theme::by_id("original").expect("original");
        let (rows, status) = (rows(), Message::Plain("x".into()));
        let lines = contract_lines();
        let mut v = view(scheme, &rows, &status, Shown::Open);
        v.hints_outside = true;
        v.contracts = &lines;
        let mut seen = std::collections::BTreeSet::new();
        for y in (60..260).step_by(4) {
            for x in (12..44).step_by(4) {
                seen.extend(hint_at(&v, pos2(x as f32, y as f32)));
            }
        }
        assert!(seen.contains(&t("ov_h_ziel_offen")), "the circle of an open objective: {seen:?}");
        let (short, whole) = ("euw1b · 420", "Shard: EU-West 12881860-420 · seit 17:26");
        v.contracts = &[];
        (v.shard, v.shard_hint) = (Some(short), Some(whole));
        let mut seen = std::collections::BTreeSet::new();
        for y in (30..52).step_by(4) {
            for x in (400..596).step_by(6) {
                seen.extend(hint_at(&v, pos2(x as f32, y as f32)));
            }
        }
        assert!(seen.contains(whole), "the name of the server: {seen:?}");
    }

    /// The grip in the corner and the lamps of the hangar hand their hint to the window of its own too: a
    /// tooltip there would be cut off at the edge of the overlay.
    #[test]
    fn the_grip_and_the_lamps_hint_like_the_buttons() {
        let scheme = theme::by_id("original").expect("original");
        let (rows, status) = (rows(), Message::Plain("x".into()));
        let mut v = view(scheme, &rows, &status, Shown::Open);
        v.hints_outside = true;
        let size = vec2(600.0, 300.0);
        let grip = hint_at(&v, pos2(size.x - 6.0, size.y - 6.0));
        assert_eq!(grip, Some(t("hinweis_groesse")), "the grip");
        let line = OverlayLine {
            label: "EH".into(),
            phase: Some(Phase::Open),
            lamps: [Lamp::Green, Lamp::Green, Lamp::Dark, Lamp::Dark, Lamp::Dark],
            text: "offen".into(),
        };
        v.hangar = Some(&line);
        let mut seen = std::collections::BTreeSet::new();
        for y in (30..120).step_by(3) {
            for x in (8..90).step_by(4) {
                seen.extend(hint_at(&v, pos2(x as f32, y as f32)));
            }
        }
        let lamps = tf("s_cz_lampen", &[("0", 2.into()), ("1", LAMPS.into())]);
        let meaning = tf("ov_h_hangar", &[("0", lamps.as_str().into())]);
        assert!(seen.contains(&meaning), "the lamps: {seen:?}");
    }

    /// The rocket and the locked lock, the two states the other test of the bar leaves out, say what they do.
    #[test]
    fn the_rocket_and_the_locked_lock_show_their_hints() {
        let scheme = theme::by_id("original").expect("original");
        let (rows, status) = (rows(), Message::Plain("x".into()));
        let mut v = view(scheme, &rows, &status, Shown::Open);
        (v.launcher, v.locked) = (true, true);
        let (out, _) = frame(&v, vec2(600.0, 300.0), None);
        for (action, key) in [(Action::Launch, "s_sp_start"), (Action::Lock, "hinweis_schloss")] {
            let at = out.buttons.iter().find(|(a, _)| *a == action).map(|(_, r)| r.center());
            let at = at.unwrap_or_else(|| panic!("{action:?} is drawn"));
            assert_eq!(hint_at(&v, at), Some(t(key)), "{action:?}");
        }
        // The fold button in the folded bar says the other thing.
        let folded = view(scheme, &rows, &status, Shown::Bar);
        let (out, _) = frame(&folded, vec2(600.0, BAR_HEIGHT), None);
        let at = out.buttons.iter().find(|(a, _)| *a == Action::Fold).map(|(_, r)| r.center()).expect("fold");
        assert_eq!(hint_at(&folded, at), Some(t("hinweis_ausklappen")), "unfold");
    }

    /// With the hints in a window of their own the folded bar names a button's hint once the pointer rests on it,
    /// and draws no tooltip of its own, which the window of the bar would cut off.
    #[test]
    fn the_hint_goes_out_of_the_window_when_asked() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Bar);
        v.hints_outside = true;
        let (out, _) = frame(&v, vec2(600.0, BAR_HEIGHT), None);
        let at = out.buttons.iter().find(|(a, _)| *a == Action::Rescan).map(|(_, r)| r.center()).expect("rescan");
        assert_eq!(hint_at(&v, at), Some(t("ov_h_neulesen")), "the hint for the window of its own");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let mut tooltip = false;
        for n in 0..8 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, BAR_HEIGHT))),
                time: Some(f64::from(n) * 0.3),
                events: if n == 0 { vec![egui::Event::PointerMoved(at)] } else { vec![] },
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui, &v);
                tooltip |= ui.ctx().memory(|m| m.layer_ids().any(|l| l.order == egui::Order::Tooltip));
            });
            output.textures_delta.clear();
        }
        assert!(!tooltip, "no tooltip in the window");
        // Counter-check: without the window of its own the tooltip is there.
        v.hints_outside = false;
        let mut tooltip = false;
        for n in 0..8 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, BAR_HEIGHT))),
                time: Some(10.0 + f64::from(n) * 0.3),
                events: if n == 0 { vec![egui::Event::PointerMoved(at)] } else { vec![] },
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui, &v);
                tooltip |= ui.ctx().memory(|m| m.layer_ids().any(|l| l.order == egui::Order::Tooltip));
            });
            output.textures_delta.clear();
        }
        assert!(tooltip, "the tooltip of egui");
    }

    #[test]
    fn the_menu_opens_in_the_bar_and_closes_after_a_click() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let extras = extras();
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Bar);
        v.extras = &extras;
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let mut size = vec2(900.0, BAR_HEIGHT);
        let run = |events: Vec<egui::Event>, size: Vec2| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut out = Output::default();
            let mut output = ctx.run_ui(input, |ui| out = show(ui, &v));
            output.textures_delta.clear();
            out
        };
        let click = |p: Pos2| {
            vec![
                egui::Event::PointerMoved(p),
                egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
                egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
            ]
        };
        size.x = run(vec![], size).min_width;
        let closed = run(vec![], size);
        let more = closed.more.expect("⋯ at the narrowest");
        run(click(more.center()), size);
        let open = run(vec![], size);
        assert!(open.in_menu.is_empty(), "the menu is open");
        let first = open.buttons.iter().find(|(a, _)| *a == Action::Extra("star")).map(|(_, r)| *r);
        let first = first.expect("the hidden extra stands where the title was");
        assert!(first.max.x <= open.title_end + 0.5);
        assert!(open.min_width <= size.x + 0.5, "the open menu fits where the title was");
        nothing_cut_off(&open, size.x).unwrap_or_else(|e| panic!("offen: {e}"));
        let acted = run(click(first.center()), size);
        assert_eq!(acted.actions, vec![Action::Extra("star")]);
        let again = run(vec![], size);
        assert_eq!(again.in_menu.len(), 3, "closed after the click");
    }

    #[test]
    fn an_open_overlay_shows_its_rows_and_buttons() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        for scheme in theme::schemes() {
            let (out, painted) = frame(&view(scheme, &rows, &status, Shown::Open), vec2(420.0, 500.0), None);
            for text in ["Ultra-Fine Kühler", "Ein Hinweis", "2 Baupläne"] {
                assert!(painted.iter().any(|p| p == text), "{}: {text} fehlt in {painted:?}", scheme.id);
            }
            assert!(out.lock.is_some(), "the lock is drawn");
            assert!(out.min_width > 150.0 && out.min_width < 420.0, "{}", out.min_width);
        }
    }

    #[test]
    fn a_folded_overlay_shows_only_its_bar() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let theme = theme::by_id("original").expect("original");
        let (out, painted) = frame(&view(theme, &rows, &status, Shown::Bar), vec2(320.0, BAR_HEIGHT), None);
        assert!(!painted.iter().any(|p| p == "Ultra-Fine Kühler"), "rows hidden while folded");
        assert!(out.drawn.is_empty());
        assert!(out.lock.is_some(), "the bar keeps its buttons");
    }

    /// The pop-up cycle drawn: waiting strip without rows, then open again with them.
    #[test]
    fn the_strip_is_an_eye_alone_and_the_rows_come_back() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let scheme = theme::by_id("krt").expect("krt");
        let mut v = view(scheme, &rows, &status, Shown::Open);
        let (open, _) = frame(&v, vec2(420.0, 500.0), None);
        assert!(open.drawn.iter().any(|d| d == "Ultra-Fine Kühler"));
        v.shown = Shown::Strip;
        let (strip, painted) = frame(&v, vec2(200.0, STRIP_HEIGHT), Some(pos2(10.0, 10.0)));
        assert!(painted.is_empty(), "the strip writes nothing beside the eye: {painted:?}");
        assert!(strip.drawn.is_empty(), "{:?}", strip.drawn);
        assert_eq!(strip.strip.x, PAD + BAR_ICON + PAD, "as wide as the eye");
        v.shown = Shown::Open;
        let (back, _) = frame(&v, vec2(420.0, 500.0), None);
        assert_eq!(back.drawn, open.drawn, "the same content after coming back");
    }

    /// The strip says what it does on hover, in a hint and as the name for screen readers.
    #[test]
    fn the_eye_of_the_strip_says_what_it_does_on_hover() {
        // The hint and the text it is compared with in one language, whatever other tests switch meanwhile.
        language::set_thread_language(language::Choice::De);
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Strip);
        v.hints_outside = true;
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut last = Output::default();
        for second in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(40.0, STRIP_HEIGHT))),
                events: if second == 0 { vec![egui::Event::PointerMoved(pos2(12.0, 10.0))] } else { Vec::new() },
                time: Some(f64::from(second)),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| last = show(ui, &v));
            // Headless: no renderer takes the textures.
            output.textures_delta.clear();
        }
        assert_eq!(last.hint, Some(t("ov_streifen_h")), "the hint of the eye");
        assert!(last.drawn.is_empty());
    }

    /// The lines that only told the state are gone: no "game not running", no countdown, no waiting placeholder.
    /// The update line stays while the game runs.
    #[test]
    fn the_overlay_draws_no_state_lines() {
        let rows = Rows::default();
        let status = Message::Plain("0".into());
        let scheme = theme::by_id("original").expect("original");
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.update = Some("5.0.1");
            let state_line = |painted: &[String]| -> Vec<String> {
                painted.iter().filter(|p| GONE_LINES.iter().any(|gone| p.contains(gone))).cloned().collect()
            };
            let (out, painted) = frame(&v, vec2(420.0, 400.0), None);
            assert!(painted.contains(&tf("ov_update", &[("0", "5.0.1".into())])), "{choice:?}: {painted:?}");
            assert!(out.drawn.is_empty(), "{choice:?}: no placeholder while empty: {:?}", out.drawn);
            assert_eq!(state_line(&painted), Vec::<String>::new(), "{choice:?}");
            v.game = false;
            let (_, painted) = frame(&v, vec2(420.0, 400.0), None);
            assert!(!painted.iter().any(|p| p.contains("5.0.1")), "no update hint without the game");
            assert_eq!(state_line(&painted), Vec::<String>::new(), "{choice:?}: no line about the game");
            assert!(painted.contains(&"0".to_string()), "{choice:?}: the status stays: {painted:?}");
            v.shown = Shown::Strip;
            let (_, painted) = frame(&v, vec2(200.0, STRIP_HEIGHT), Some(pos2(10.0, 10.0)));
            assert_eq!(state_line(&painted), Vec::<String>::new(), "{choice:?}: the strip");
        }
        language::set_thread_language(language::Choice::De);
    }

    /// The wordings of the state lines the overlay no longer draws, in both languages.
    const GONE_LINES: [&str; 12] = [
        "Overlay wartet",
        "Overlay waiting",
        "Star Citizen läuft nicht",
        "Star Citizen is not running",
        "Bleibt, solange",
        "Stays while the pointer",
        "Blendet in",
        "Hides in",
        "Klappt in",
        "Folds in",
        "Warte auf neue Baupläne",
        "Waiting for new blueprints",
    ];

    /// The default size shows 5 to 7 rows in every scheme and text size.
    #[test]
    fn the_default_size_shows_about_six_rows() {
        let mut many = Rows::default();
        for n in 0..12 {
            let name = format!("Bauplan {n}");
            many.push(
                Row::Found {
                    name,
                    kind: "Kühler".into(),
                    code: "S1 · A".into(),
                    time: "12:00".into(),
                    caught_up: false,
                },
                20,
            );
        }
        let status = Message::Plain("12 Baupläne".into());
        for scheme in theme::schemes() {
            for points in [0, 1, 4, 7] {
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                ctx.set_zoom_factor(versekit_core::font_size::zoom_factor(points));
                let mut size = Vec2::ZERO;
                let mut seen = 0;
                for round in 0..3 {
                    let screen = if round == 0 { vec2(800.0, 800.0) } else { size };
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        size = default_size(ui);
                        seen = show(ui, &view(scheme, &many, &status, Shown::Open)).visible_rows;
                    });
                    output.textures_delta.clear();
                }
                assert!((5..=7).contains(&seen), "{} Stufe {points}: {seen} Zeilen bei {size:?}", scheme.id);
            }
        }
    }

    /// The tabs hang at the bar wherever it stands: right under it on top, right over it at the bottom; the status
    /// line stands on the side of the content, not between the bar and the tabs.
    #[test]
    fn the_tabs_hang_at_the_bar_on_top_and_at_the_bottom() {
        let _language = crate::language_lock();
        let scheme = theme::by_id("original").expect("original");
        let (rows, status) = (rows(), Message::Plain("Status der Zeile".into()));
        let tabs = [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other];
        let size = vec2(460.0, 320.0);
        for bar in [BarSide::Top, BarSide::Bottom] {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.bar = bar;
            v.tabs = Some(&tabs);
            let (out, _) = frame(&v, size, None);
            let top = out.tab_rects.iter().map(|(_, r)| r.top()).fold(f32::MAX, f32::min);
            let low = out.tab_rects.iter().map(|(_, r)| r.bottom()).fold(0.0, f32::max);
            match bar {
                BarSide::Top => assert!(top - BAR_HEIGHT < 12.0, "{bar:?}: tabs from {top}, bar ends at {BAR_HEIGHT}"),
                BarSide::Bottom => {
                    let bar_top = size.y - BAR_HEIGHT;
                    assert!(bar_top - low < 12.0 && low <= bar_top, "{bar:?}: tabs end at {low}, bar from {bar_top}");
                }
            }
        }
    }

    #[test]
    fn the_grip_never_lies_in_the_bar_and_the_cross_says_quit_in_every_corner() {
        let scheme = theme::by_id("original").expect("original");
        let (rows, status) = (rows(), Message::Plain("x".into()));
        // The size `hint_at` draws in.
        let size = vec2(600.0, 300.0);
        for bar in [BarSide::Top, BarSide::Bottom] {
            for anchored in [(false, false), (false, true), (true, false), (true, true)] {
                let mut v = view(scheme, &rows, &status, Shown::Open);
                (v.bar, v.anchored) = (bar, anchored);
                let (out, _) = frame(&v, size, None);
                let what = format!("bar {bar:?}, anchored {anchored:?}");
                let grip = out.grip.unwrap_or_else(|| panic!("{what}: no grip"));
                assert!(
                    Rect::from_min_size(egui::Pos2::ZERO, size).contains_rect(grip),
                    "{what}: grip inside the window"
                );
                let bar_rect = match bar {
                    BarSide::Top => Rect::from_min_size(egui::Pos2::ZERO, vec2(size.x, BAR_HEIGHT)),
                    BarSide::Bottom => Rect::from_min_max(pos2(0.0, size.y - BAR_HEIGHT), pos2(size.x, size.y)),
                };
                assert!(!grip.intersects(bar_rect), "{what}: the grip {grip:?} lies in the bar {bar_rect:?}");
                for (action, button) in &out.buttons {
                    assert!(!grip.intersects(*button), "{what}: the grip covers {action:?} {button:?}");
                }
                // The pointer on the cross: its own hint, as a tooltip and in the window of its own.
                let quit = out.buttons.iter().find(|(a, _)| *a == Action::Quit).map(|(_, r)| r.center()).expect("quit");
                for outside in [false, true] {
                    v.hints_outside = outside;
                    assert_eq!(hint_at(&v, quit), Some(t("hinweis_schliessen")), "{what}, outside {outside}");
                }
            }
        }
    }

    /// With the bar on top the grip stands in the first line of the body (right under the bar) in the two corners at
    /// the top: the status and the shard of that line keep clear of it, in every text size and at the narrowest
    /// window, with and without the shard.
    #[test]
    fn the_grip_under_the_bar_does_not_cut_the_first_line() {
        let scheme = theme::by_id("original").expect("original");
        let rows = rows();
        let status = Message::Plain("444 Baupläne · Log gelesen · geprüft 17:26:00".into());
        let (short, whole) = ("euw1b · 420 · FPS 41", "Shard: EU-West 12881860-420");
        let (low, high) = versekit_core::font_size::POINTS_RANGE;
        for anchored in [(true, false), (true, true)] {
            for with_shard in [false, true] {
                for points in [low, high] {
                    let mut v = view(scheme, &rows, &status, Shown::Open);
                    (v.bar, v.anchored) = (BarSide::Top, anchored);
                    if with_shard {
                        (v.shard, v.shard_hint) = (Some(short), Some(whole));
                    }
                    let (narrowest, _) = drawn_with_width(&v, 440.0, points, None);
                    let width = narrowest.max(versekit_core::overlay::MIN_BAR_WIDTH as f32).ceil();
                    for width in [width, 440.0] {
                        let what = format!("anchored {anchored:?}, shard {with_shard}, size {points}, width {width}");
                        let ctx = egui::Context::default();
                        crate::install(&ctx);
                        crate::apply(&ctx, scheme);
                        crate::apply_size(&ctx, points);
                        let mut grip = None;
                        let mut texts = Vec::new();
                        for _ in 0..3 {
                            let input = egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 400.0))),
                                ..Default::default()
                            };
                            let mut output = ctx.run_ui(input, |ui| grip = show(ui, &v).grip);
                            output.textures_delta.clear();
                            texts = output
                                .shapes
                                .iter()
                                .filter_map(|c| match &c.shape {
                                    egui::Shape::Text(text) => Some((
                                        text.galley.text().to_string(),
                                        Rect::from_min_size(
                                            text.pos + text.galley.rect.min.to_vec2(),
                                            text.galley.rect.size(),
                                        ),
                                    )),
                                    _ => None,
                                })
                                .collect();
                        }
                        let grip = grip.unwrap_or_else(|| panic!("{what}: no grip"));
                        let first_line: Vec<_> =
                            texts.iter().filter(|(text, _)| text == &status.render() || text == short).collect();
                        assert!(!first_line.is_empty(), "{what}: the first line is drawn");
                        for (text, rect) in first_line {
                            assert!(!rect.intersects(grip), "{what}: the grip {grip:?} cuts {text:?} at {rect:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_grip_points_where_the_window_grows() {
        assert_eq!(grip_icon((false, false)), "arrow-down-right");
        assert_eq!(grip_icon((true, true)), "arrow-up-left");
        for anchored in [(false, false), (false, true), (true, false), (true, true)] {
            assert!(crate::icons::source(grip_icon(anchored)).is_some());
        }
    }

    #[test]
    fn a_click_on_a_bar_button_is_reported() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let scheme = theme::by_id("original").expect("original");
        let v = view(scheme, &rows, &status, Shown::Open);
        let size = vec2(420.0, 300.0);
        let (first, _) = frame(&v, size, None);
        let lock = first.lock.expect("lock drawn").center();
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut seen = Vec::new();
        let events = [
            vec![egui::Event::PointerMoved(lock)],
            vec![egui::Event::PointerButton {
                pos: lock,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
            vec![egui::Event::PointerButton {
                pos: lock,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            vec![],
        ];
        for events in events {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| seen.extend(show(ui, &v).actions));
            output.textures_delta.clear();
        }
        assert_eq!(seen, vec![Action::Lock]);
    }

    fn line(title: &str, text: &str, goals: &[&str], grey: bool) -> ContractLine {
        ContractLine {
            bounty: None,
            contract: None,
            title: title.into(),
            text: Message::Plain(text.into()),
            goals: goals.iter().map(|g| (*g).to_string()).collect(),
            steps: None,
            grey,
            count: 1,
            complete: false,
        }
    }

    /// Three lines: one with objectives (more than fit), a grey one, a bare one.
    fn contract_lines() -> Vec<ContractLine> {
        let many: Vec<String> = (1..=8).map(|n| format!("Ziel {n}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        vec![
            line("Eins", "Eins  →  Baupläne 1/3 · dir fehlt: Ein sehr langer Name eines Bauplans", &many, false),
            line("Zwei", "Zwei  →  Baupläne 0/2", &["Nicht gezeigt"], true),
            line("Drei", "Drei", &[], false),
        ]
    }

    #[test]
    fn the_refinery_jobs_stand_under_the_contracts_and_take_no_room_without_any() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let jobs = vec![("Gold · noch 1m 0s".to_string(), false), ("Iron · fertig, abholen".to_string(), true)];
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            let (_, without) = frame(&v, vec2(420.0, 400.0), None);
            assert!(!without.iter().any(|p| p.starts_with("Gold") || p.starts_with("Iron")), "{}", scheme.id);
            v.refinery = &jobs;
            let (_, painted) = frame(&v, vec2(420.0, 400.0), None);
            for (line, _) in &jobs {
                assert!(painted.contains(line), "{}: {line} in {painted:?}", scheme.id);
            }
        }
    }

    /// The contracts that wait to be taken again stand in the bar, alone or below the running ones, and only
    /// where the part of the contracts is shown.
    #[test]
    fn the_waiting_contracts_stand_in_the_bar_below_the_running_ones() {
        language::set_thread_language(language::Choice::De);
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = contract_lines();
        let waiting = vec!["Eins · verfügbar in: 25:00".to_string(), "Zwei · verfügbar in: 1:02:03".to_string()];
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            let (none, _) = frame(&v, vec2(420.0, 400.0), None);
            assert!(none.contract_texts.is_empty(), "{}: no line, no room", scheme.id);
            v.cooldowns = &waiting;
            let (alone, painted) = frame(&v, vec2(420.0, 400.0), None);
            assert_eq!(alone.contract_texts, waiting, "{}: no head without a running contract", scheme.id);
            for line in &waiting {
                assert!(painted.contains(line), "{}: {line} in {painted:?}", scheme.id);
            }
            v.contracts = &lines;
            let (both, _) = frame(&v, vec2(420.0, 400.0), None);
            let texts = &both.contract_texts;
            assert_eq!(texts[0], contracts_head(lines.len(), 10), "{}", scheme.id);
            assert_eq!(
                &texts[texts.len() - waiting.len()..],
                waiting.as_slice(),
                "{}: last, below the running ones",
                scheme.id
            );
            v.parts = Parts::only(Pane::Logs);
            let (other, painted) = frame(&v, vec2(420.0, 400.0), None);
            assert!(other.contract_texts.is_empty(), "{}: the part is on another tab", scheme.id);
            assert!(!painted.iter().any(|p| p.contains("verfügbar")), "{}", scheme.id);
        }
    }

    /// Two contracts of the same title stand in one line with their count, and the header counts contracts.
    #[test]
    fn a_title_that_runs_twice_shows_its_count_and_counts_twice() {
        language::set_thread_language(language::Choice::De);
        let rows = rows();
        let status = Message::Plain("x".into());
        let mut lines = contract_lines();
        lines[2].count = 2;
        for scheme in theme::schemes().iter().take(1) {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.contracts = &lines;
            let (out, _) = frame(&v, vec2(420.0, 400.0), None);
            assert_eq!(out.contract_texts[0], contracts_head(4, 10));
            assert!(out.contract_texts.contains(&"2× Drei".to_string()), "{:?}", out.contract_texts);
            assert_eq!(out.hide_buttons.len(), 3, "still one line, one button per title");
        }
    }

    /// The bar says what runs: header, a line each, the objectives indented
    /// and counted past the limit, the reason for a grey one, a button to hide
    /// each; and it takes no room when nothing runs.
    #[test]
    fn the_bar_of_running_contracts_shows_what_runs_and_nothing_else() {
        // The lines and the texts they are compared with in one language, whatever other tests switch meanwhile.
        language::set_thread_language(language::Choice::De);
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = contract_lines();
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            let (empty, _) = frame(&v, vec2(420.0, 400.0), None);
            assert!(empty.contract_texts.is_empty() && empty.hide_buttons.is_empty(), "{}", scheme.id);
            v.contracts = &lines;
            let (out, _) = frame(&v, vec2(420.0, 400.0), None);
            let texts = &out.contract_texts;
            assert_eq!(texts[0], contracts_head(lines.len(), 10), "{}", scheme.id);
            assert!(texts[0].ends_with(&format!("{}/10", lines.len())), "{}: {}", scheme.id, texts[0]);
            // The most the player set stands behind the count.
            v.contracts_max = 12;
            let (more, _) = frame(&v, vec2(420.0, 400.0), None);
            assert!(more.contract_texts[0].ends_with(&format!("{}/12", lines.len())), "{}", scheme.id);
            v.contracts_max = 10;
            assert!(texts.contains(&lines[0].text.render()) && texts.contains(&lines[2].text.render()));
            assert!(texts.contains(&t("ov_a_unklar")), "{}: the reason for the grey one", scheme.id);
            assert!(!texts.contains(&"Nicht gezeigt".to_string()), "{}: a grey one shows no objectives", scheme.id);
            let shown_goals = texts.iter().filter(|x| x.starts_with("Ziel ")).count();
            assert_eq!(shown_goals, OBJECTIVES_MAX, "{}", scheme.id);
            assert!(texts.contains(&tf("ov_ziele_mehr", &[("0", 2.into())])), "{}: the rest is counted", scheme.id);
            assert_eq!(out.hide_buttons.len(), 3, "{}", scheme.id);
        }
    }

    /// Nothing sticks out at the narrowest bar: the hide buttons lie inside the
    /// window and the long line wraps instead of pushing them away.
    #[test]
    fn the_hide_buttons_stay_inside_a_narrow_window() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = contract_lines();
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.contracts = &lines;
            let (first, _) = frame(&v, vec2(900.0, 500.0), None);
            for width in [first.min_width.max(260.0), 330.0, 420.0] {
                let (out, _) = frame(&v, vec2(width, 500.0), None);
                for r in &out.hide_buttons {
                    assert!(r.min.x >= 0.0 && r.max.x <= width + 0.5, "{} {width}: {r:?}", scheme.id);
                }
                // Each button stands right of the text of its line: no two on top of each other,
                // and all at the same place from the right edge, whatever the text is.
                assert!(out.hide_buttons.windows(2).all(|w| w[0].max.y <= w[1].min.y + 0.5), "{} {width}", scheme.id);
                assert!(
                    out.hide_buttons.windows(2).all(|w| (w[0].max.x - w[1].max.x).abs() < 0.5),
                    "{} {width}: the buttons do not stand in a column",
                    scheme.id
                );
            }
        }
    }

    /// Every size of the text, both languages, every scheme, the narrowest
    /// window that size allows: nothing of the bar sticks out, and the rows
    /// below keep their place even with four contracts of six objectives each.
    #[test]
    fn the_bar_of_contracts_holds_at_every_size_and_language() {
        let _language = crate::language_lock();
        let rows = {
            let mut rows = rows();
            for n in 0..6 {
                rows.push(
                    Row::Found {
                        name: format!("Bauplan {n}"),
                        kind: "Kühler".into(),
                        code: "S1 · A".into(),
                        time: "12:00:00".into(),
                        caught_up: false,
                    },
                    20,
                );
            }
            rows
        };
        let status = Message::Plain("x".into());
        let goals: Vec<String> = (1..=6).map(|n| format!("Ziel {n} mit einem etwas längeren Wortlaut")).collect();
        let goals: Vec<&str> = goals.iter().map(String::as_str).collect();
        let mut lines: Vec<ContractLine> = (1..=4)
            .map(|n| {
                line(&format!("Auftrag {n}"), &format!("Auftrag {n}  →  Baupläne 1/3 · dir fehlt: Name"), &goals, false)
            })
            .collect();
        // The first one with every blueprint had: it folds, with its arrow.
        lines[0].text = Message::Plain("Auftrag 1  →  Baupläne 3/3 · du hast alle".into());
        lines[0].complete = true;
        for choice in [versekit_core::language::Choice::De, versekit_core::language::Choice::En] {
            versekit_core::language::set_thread_language(choice);
            for scheme in theme::schemes() {
                // Folded and unfolded at the narrowest window, unfolded in a wide one.
                for (points, (unfold, wide)) in crate::test_sizes()
                    .into_iter()
                    .flat_map(|p| [(false, false), (true, false), (true, true)].map(|state| (p, state)))
                {
                    let (narrow, height) = versekit_core::font_size::min_window(points);
                    let width = if wide { narrow * 1.6 } else { narrow };
                    let mut v = view(scheme, &rows, &status, Shown::Open);
                    v.contracts = &lines;
                    v.hidden = Some("Ein Auftrag mit einem ziemlich langen Titel, der umbrechen muss");
                    let ctx = egui::Context::default();
                    crate::install(&ctx);
                    crate::apply(&ctx, scheme);
                    crate::apply_size(&ctx, points);
                    ctx.data_mut(|d| d.insert_temp(fold_id("Auftrag 1"), unfold));
                    let mut out = Output::default();
                    for _ in 0..3 {
                        let input = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height.max(254.0)))),
                            ..Default::default()
                        };
                        let mut output = ctx.run_ui(input, |ui| out = show(ui, &v));
                        output.textures_delta.clear();
                    }
                    let what = format!("{choice:?} {} Stufe {points} {width}x{height} offen {unfold}", scheme.id);
                    for r in &out.hide_buttons {
                        assert!(r.min.x >= 0.0 && r.max.x <= width + 0.5, "{what}: {r:?}");
                    }
                    assert!(out.hide_buttons.windows(2).all(|w| (w[0].max.x - w[1].max.x).abs() < 0.5), "{what}");
                    // The folding line stays left of its hide button, inside the window.
                    assert_eq!(out.fold_buttons.len(), 1, "{what}");
                    let (_, head) = &out.fold_buttons[0];
                    assert!(head.min.x >= 0.0 && head.max.x <= out.hide_buttons[0].min.x + 0.5, "{what}: {head:?}");
                    // The way back stands in the same column as the hide buttons and inside the window.
                    let back = out.unhide_button.expect("the line with the way back is drawn");
                    assert!(back.min.x >= 0.0 && back.max.x <= width + 0.5, "{what}: {back:?}");
                    assert!(out.hide_buttons.iter().all(|r| (r.max.x - back.max.x).abs() < 0.5), "{what}");
                    assert!(out.visible_rows >= 1, "{what}: the rows are pushed out of the window");
                }
            }
        }
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
    }

    /// The line with the way back stands there while a contract was just hidden, also when nothing
    /// else runs (then it is the only line), and says its title; a click on its button reports it.
    #[test]
    fn the_line_with_the_way_back_shows_the_hidden_contract_and_reports_the_click() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Open);
        let size = vec2(420.0, 500.0);
        let (none, _) = frame(&v, size, None);
        assert!(none.unhide_button.is_none() && none.contract_texts.is_empty(), "nothing hidden: no line");
        v.hidden = Some("Zwei");
        let (first, _) = frame(&v, size, None);
        let said = tf("ov_a_ausgeblendet", &[("0", "Zwei".into())]);
        assert_eq!(first.contract_texts, [said], "only the line with the way back, no header of an empty bar");
        let target = first.unhide_button.expect("the button of the way back").center();
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut taken_back = false;
        let press = |pressed| egui::Event::PointerButton {
            pos: target,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let steps = [vec![], vec![egui::Event::PointerMoved(target)], vec![press(true)], vec![press(false)], vec![]];
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| taken_back |= show(ui, &v).unhide);
            output.textures_delta.clear();
        }
        assert!(taken_back, "the click on the button reports the way back");
        // Beside running contracts the line stands above their header.
        let lines = contract_lines();
        v.contracts = &lines;
        let (both, _) = frame(&v, size, None);
        assert_eq!(both.contract_texts[1], contracts_head(lines.len(), 10));
        assert_eq!(both.hide_buttons.len(), 3);
    }

    /// An update that has waited a day or more shows in yellow with its days, with the game closed too, and its button
    /// installs it now; while the game runs the button stays grey and a click on it reports nothing. Below a day the
    /// line stays as it was: only in the game, without a button.
    #[test]
    fn an_update_waiting_for_days_shows_with_its_button_which_is_grey_in_the_game() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let scheme = theme::by_id("original").expect("original");
        let size = vec2(420.0, 500.0);
        let click = |v: &View, target: Pos2| -> bool {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            let press = |pressed| egui::Event::PointerButton {
                pos: target,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            let mut asked = false;
            let steps =
                [vec![], vec![egui::Event::PointerMoved(target)], vec![press(true)], vec![press(false)], vec![]];
            for events in steps {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| asked |= show(ui, v).update_now);
                output.textures_delta.clear();
            }
            asked
        };
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.update = Some("5.3.0");
            let waiting =
                tf("ov_update_wartet", &[("0", "5.3.0".into()), ("1", tf("zeit_tage", &[("0", 3.into())]).into())]);
            // Below a day: the old line in the game, nothing without it, no button.
            let (out, painted) = frame(&v, size, None);
            assert!(out.update_button.is_none() && !painted.contains(&waiting), "{choice:?}");
            assert!(painted.contains(&tf("ov_update", &[("0", "5.3.0".into())])), "{choice:?}");
            // Three days, game closed: the yellow line with a usable button, and a click asks for the update.
            v.update_days = Some(3);
            v.game = false;
            let (out, painted) = frame(&v, size, None);
            assert!(painted.contains(&waiting), "{choice:?}: {painted:?}");
            assert!(!painted.contains(&tf("ov_update", &[("0", "5.3.0".into())])), "{choice:?}: one line, not two");
            let (button, usable) = out.update_button.expect("the button of the line");
            assert!(usable && button.min.x >= 0.0 && button.max.x <= size.x, "{choice:?}: {button:?}");
            assert!(click(&v, button.center()), "{choice:?}: the click asks for the update");
            // In the game: the line stays, the button is grey and a click asks for nothing.
            v.game = true;
            let (out, painted) = frame(&v, size, None);
            assert!(painted.contains(&waiting), "{choice:?}");
            let (button, usable) = out.update_button.expect("the button of the line");
            assert!(!usable, "{choice:?}: grey in the game");
            assert!(!click(&v, button.center()), "{choice:?}: no update in the game");
        }
        language::set_thread_language(language::Choice::De);
    }

    /// The rocket stands in the bar only while a way to start the game is known, inside the window at
    /// the narrowest width the bar reports, and a click on it reports the start.
    #[test]
    fn the_rocket_stands_in_the_bar_only_while_a_way_to_start_is_known() {
        let rows = rows();
        let status = Message::Plain("x".into());
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            let (without, _) = frame(&v, vec2(420.0, 300.0), None);
            assert!(!without.buttons.iter().any(|(a, _)| *a == Action::Launch), "{}: no way, no rocket", scheme.id);
            v.launcher = true;
            let (with, _) = frame(&v, vec2(420.0, 300.0), None);
            let rocket: Vec<Rect> =
                with.buttons.iter().filter(|(a, _)| *a == Action::Launch).map(|(_, r)| *r).collect();
            assert_eq!(rocket.len(), 1, "{}", scheme.id);
            assert!(rocket[0].min.x >= 0.0 && rocket[0].max.x <= 420.0, "{}: {:?}", scheme.id, rocket[0]);
            assert!(with.min_width > without.min_width, "{}: the narrowest bar takes the rocket in", scheme.id);
            // At the narrowest width every button still stands inside the window.
            let (narrow, _) = frame(&v, vec2(with.min_width, 300.0), None);
            assert!(
                narrow.buttons.iter().all(|(_, r)| r.min.x >= -0.5 && r.max.x <= with.min_width + 0.5),
                "{}",
                scheme.id
            );
        }
        // The click.
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Open);
        v.launcher = true;
        let size = vec2(420.0, 300.0);
        let (first, _) = frame(&v, size, None);
        let target = first.buttons.iter().find(|(a, _)| *a == Action::Launch).expect("rocket").1.center();
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut actions = Vec::new();
        let press = |pressed| egui::Event::PointerButton {
            pos: target,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let steps = [vec![], vec![egui::Event::PointerMoved(target)], vec![press(true)], vec![press(false)], vec![]];
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| actions.extend(show(ui, &v).actions));
            output.textures_delta.clear();
        }
        assert_eq!(actions, vec![Action::Launch]);
    }

    /// A click on the button of a line reports the contract of that line.
    #[test]
    fn a_click_on_a_hide_button_hides_that_contract() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = contract_lines();
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Open);
        v.contracts = &lines;
        // Tall enough that the third line stands inside the window at the text sizes of the interface.
        let size = vec2(420.0, 800.0);
        let (first, _) = frame(&v, size, None);
        let target = first.hide_buttons[2].center();
        assert!(target.y < size.y, "the button of the third line lies outside the window: {target:?}");
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let mut hidden = Vec::new();
        let press = |pressed| egui::Event::PointerButton {
            pos: target,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let steps = [vec![], vec![egui::Event::PointerMoved(target)], vec![press(true)], vec![press(false)], vec![]];
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| hidden.extend(show(ui, &v).hide));
            output.textures_delta.clear();
        }
        assert_eq!(hidden, vec!["Drei".to_string()]);
    }

    /// Two contracts like in the game: one with every blueprint had (folds), one with one still open (stays open).
    fn complete_and_open() -> Vec<ContractLine> {
        let goals = ["Barge-Inverter abholen", "Barge-Inverter abliefern", "Zurückkehren"];
        let mut done = line("Fertig", "Fertig  →  Baupläne 3/3 · du hast alle", &goals, false);
        done.complete = true;
        vec![done, line("Offen", "Offen  →  Baupläne 2/3 · dir fehlt: Helm", &["Kisten bergen"], false)]
    }

    /// Clicks `target` in a running context and gives the outputs of the frames.
    fn click(ctx: &egui::Context, v: &View, size: Vec2, target: Pos2) -> Output {
        let press = |pressed| egui::Event::PointerButton {
            pos: target,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let mut out = Output::default();
        let steps = [vec![egui::Event::PointerMoved(target)], vec![press(true)], vec![press(false)], vec![], vec![]];
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| out = show(ui, v));
            output.textures_delta.clear();
        }
        out
    }

    /// A contract with every blueprint had stands in one line with its arrow; a click on it shows its objectives,
    /// a second hides them again, and the state stays for the session. A contract with a blueprint still open keeps
    /// its objectives without an arrow. Both languages say on hover and to screen readers what the click does.
    #[test]
    fn a_contract_with_every_blueprint_folds_to_its_line_and_opens_with_a_click() {
        let _language = crate::language_lock();
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = complete_and_open();
        let scheme = theme::by_id("original").expect("original");
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.contracts = &lines;
            let size = vec2(420.0, 600.0);
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let folded = click(&ctx, &v, size, pos2(1.0, 1.0));
            let texts = &folded.contract_texts;
            assert!(texts.contains(&lines[0].text.render()), "{choice:?}: {texts:?}");
            assert!(!texts.iter().any(|x| x.starts_with("Barge")), "{choice:?}: folded shows no objectives: {texts:?}");
            assert!(texts.contains(&"Kisten bergen".to_string()), "{choice:?}: the open one keeps its objectives");
            assert_eq!(folded.fold_buttons.len(), 1, "{choice:?}: only the complete one folds");
            let (title, head) = folded.fold_buttons[0].clone();
            assert_eq!(title, "Fertig");
            assert!(head.min.x >= 0.0 && head.max.x <= size.x, "{choice:?}: {head:?}");
            // Hover says what the click does, as a tooltip and in the window of its own.
            for outside in [false, true] {
                v.hints_outside = outside;
                let arrow = pos2(head.min.x + FOLD_ICON / 2.0, head.min.y + FOLD_ICON / 2.0);
                assert_eq!(hint_at(&v, arrow), Some(t("ov_a_ziele_zeigen")), "{choice:?} outside {outside}");
            }
            v.hints_outside = false;
            let opened = click(&ctx, &v, size, head.center());
            assert!(
                opened.contract_texts.contains(&"Barge-Inverter abholen".to_string()),
                "{choice:?}: a click shows the objectives: {:?}",
                opened.contract_texts
            );
            // Kept while the session runs: another frame without a click still shows them.
            let still = click(&ctx, &v, size, pos2(1.0, 1.0));
            assert!(still.contract_texts.contains(&"Zurückkehren".to_string()), "{choice:?}");
            let closed = click(&ctx, &v, size, still.fold_buttons[0].1.center());
            assert!(
                !closed.contract_texts.iter().any(|x| x.starts_with("Barge")),
                "{choice:?}: a second click hides them"
            );
            // The words of both states exist in this language and are no keys.
            for key in ["ov_a_ziele_zeigen", "ov_a_ziele_verbergen"] {
                let text = t(key);
                assert!(!text.is_empty() && text != key, "{choice:?}: {key}");
            }
            for key in ["ov_a_ziele_zeigen_name", "ov_a_ziele_verbergen_name"] {
                let name = tf(key, &[("0", "Fertig".into())]);
                assert!(name.contains("Fertig") && !name.starts_with("ov_"), "{choice:?}: {name}");
            }
        }
    }

    /// The shapes of the frame drawn with the pointer at `pointer` (a few frames, so hover is known).
    fn shapes_at(v: &View, size: Vec2, pointer: Pos2) -> (Output, Vec<egui::Shape>, Color32) {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, v.scheme);
        let mut out = Output::default();
        let mut shapes = Vec::new();
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events: vec![egui::Event::PointerMoved(pointer)],
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| out = show(ui, v));
            output.textures_delta.clear();
            shapes = output.shapes.into_iter().map(|c| c.shape).collect();
        }
        (out, shapes, ctx.global_style().visuals.widgets.hovered.bg_fill)
    }

    /// The line that folds shows a field under the pointer like the other buttons, in every scheme, and none
    /// without the pointer.
    #[test]
    fn the_line_that_folds_shows_its_field_under_the_pointer_in_every_scheme() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = complete_and_open();
        let size = vec2(420.0, 600.0);
        for scheme in theme::schemes() {
            let mut v = view(scheme, &rows, &status, Shown::Open);
            v.contracts = &lines;
            let (first, _, _) = shapes_at(&v, size, pos2(1.0, 1.0));
            let head = first.fold_buttons[0].1;
            let field = |shapes: &[egui::Shape], fill: Color32| {
                shapes.iter().any(|s| matches!(s, egui::Shape::Rect(r) if r.fill == fill && r.rect.intersects(head)))
            };
            let (_, away, fill) = shapes_at(&v, size, pos2(1.0, 1.0));
            assert!(!field(&away, fill), "{}: a field without the pointer", scheme.id);
            let (_, over, fill) = shapes_at(&v, size, head.center());
            assert!(field(&over, fill), "{}: no field under the pointer", scheme.id);
        }
    }

    /// The titles of the contracts stand in one column whether their line folds or not, and the objectives under
    /// them stand further in than the titles.
    #[test]
    fn the_titles_stand_in_one_column_with_and_without_an_arrow() {
        let rows = rows();
        let status = Message::Plain("x".into());
        let lines = complete_and_open();
        let scheme = theme::by_id("original").expect("original");
        let mut v = view(scheme, &rows, &status, Shown::Open);
        v.contracts = &lines;
        let (_, shapes, _) = shapes_at(&v, vec2(420.0, 600.0), pos2(1.0, 1.0));
        let left_of = |start: &str| {
            shapes
                .iter()
                .find_map(|s| match s {
                    egui::Shape::Text(t) if t.galley.text().starts_with(start) => Some(t.pos.x),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{start} not drawn"))
        };
        let (done, open, goal) = (left_of("Fertig"), left_of("Offen"), left_of("Kisten"));
        assert!((done - open).abs() < 0.5, "the titles do not stand in one column: {done} {open}");
        assert!(goal > open + 10.0, "the objective stands no further in than its title: {goal} {open}");
    }

    /// The bar of contracts says how much room it lacks: with two long contracts in a low window it lacks room,
    /// in a tall one it has room to spare, without contracts it says nothing; and a folded contract needs less.
    #[test]
    fn the_bar_of_contracts_tells_the_room_it_lacks() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let rows = rows();
        let status = Message::Plain("x".into());
        let scheme = theme::by_id("original").expect("original");
        let goals: Vec<String> = (1..=4).map(|n| format!("Ziel {n} mit einem etwas längeren Wortlaut")).collect();
        let goals: Vec<&str> = goals.iter().map(String::as_str).collect();
        let open: Vec<ContractLine> = (1..=2)
            .map(|n| {
                line(&format!("Auftrag {n}"), &format!("Auftrag {n}  →  Baupläne 1/3 · dir fehlt: Helm"), &goals, false)
            })
            .collect();
        let mut v = view(scheme, &rows, &status, Shown::Open);
        let (none, _) = frame(&v, vec2(420.0, 300.0), None);
        assert_eq!(none.contracts_need, None);
        v.contracts = &open;
        let (low, _) = frame(&v, vec2(420.0, 220.0), None);
        let lacks = low.contracts_need.expect("contracts stand");
        assert!(lacks > 20.0, "a low window lacks room: {lacks}");
        let (tall, _) = frame(&v, vec2(420.0, 220.0 + lacks + 40.0), None);
        let spare = tall.contracts_need.expect("contracts stand");
        assert!(spare < 0.0 && spare > -60.0, "grown by as much it fits, with what was added on top to spare: {spare}");
        // Folded, the same contracts need less.
        let mut folded = open.clone();
        for line in &mut folded {
            line.complete = true;
        }
        v.contracts = &folded;
        let (less, _) = frame(&v, vec2(420.0, 220.0), None);
        assert!(less.contracts_need.expect("contracts stand") < lacks - 40.0, "{less:?}");
    }

    /// The highest opacity the painted meshes give the point `p` (vertex colors only).
    fn cover_at(primitives: &[egui::ClippedPrimitive], p: Pos2) -> u8 {
        let mut most = 0u8;
        for clipped in primitives {
            let egui::epaint::Primitive::Mesh(mesh) = &clipped.primitive else { continue };
            if !clipped.clip_rect.contains(p) {
                continue;
            }
            for triangle in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = triangle.map(|i| mesh.vertices[i as usize]);
                let d = (b.pos.y - c.pos.y) * (a.pos.x - c.pos.x) + (c.pos.x - b.pos.x) * (a.pos.y - c.pos.y);
                if d.abs() < 1e-6 {
                    continue;
                }
                let wa = ((b.pos.y - c.pos.y) * (p.x - c.pos.x) + (c.pos.x - b.pos.x) * (p.y - c.pos.y)) / d;
                let wb = ((c.pos.y - a.pos.y) * (p.x - c.pos.x) + (a.pos.x - c.pos.x) * (p.y - c.pos.y)) / d;
                let wc = 1.0 - wa - wb;
                if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                    continue;
                }
                let alpha = wa * f32::from(a.color.a()) + wb * f32::from(b.color.a()) + wc * f32::from(c.color.a());
                most = most.max(alpha.round() as u8);
            }
        }
        most
    }

    /// Beside the rounded box nothing is painted: open with the bar on top or below and folded, the pixel
    /// next to each window corner stays transparent, in every rounded scheme. Square schemes cover their corners.
    #[test]
    fn the_corners_beside_the_rounded_box_stay_transparent() {
        let rows = rows();
        let status = Message::Plain("2 Baupläne".into());
        let mut covered = Vec::new();
        for scheme in theme::schemes() {
            for (shown, bar, size) in [
                (Shown::Open, BarSide::Top, vec2(420.0, 300.0)),
                (Shown::Open, BarSide::Bottom, vec2(420.0, 300.0)),
                (Shown::Bar, BarSide::Top, vec2(420.0, BAR_HEIGHT)),
                (Shown::Bar, BarSide::Bottom, vec2(420.0, BAR_HEIGHT)),
            ] {
                let mut v = view(scheme, &rows, &status, shown);
                v.bar = bar;
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let mut last = Vec::new();
                for _ in 0..2 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        show(ui, &v);
                    });
                    output.textures_delta.clear();
                    last = ctx.tessellate(output.shapes, output.pixels_per_point);
                }
                let corners = [
                    pos2(1.5, 1.5),
                    pos2(size.x - 1.5, 1.5),
                    pos2(1.5, size.y - 1.5),
                    pos2(size.x - 1.5, size.y - 1.5),
                ];
                let cover: Vec<u8> = corners.iter().map(|&p| cover_at(&last, p)).collect();
                let all_covered = cover.iter().all(|&a| a > 0);
                if scheme.square {
                    assert!(all_covered, "{} {shown:?} {bar:?}: square box, corners {cover:?}", scheme.id);
                } else if cover.iter().any(|&a| a > 0) {
                    covered.push(format!("{} {shown:?} {bar:?}: corners nw ne sw se {cover:?}", scheme.id));
                }
            }
        }
        assert!(covered.is_empty(), "painted beside the rounded box:\n{}", covered.join("\n"));
    }

    /// The choice a click at `target` makes, from whichever frame of the click tells it.
    fn chosen_by_a_click(v: &View, size: Vec2, target: Pos2) -> Option<Behind> {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, v.scheme);
        let press = |pressed| egui::Event::PointerButton {
            pos: target,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let mut chosen = None;
        for events in [vec![], vec![egui::Event::PointerMoved(target)], vec![press(true)], vec![press(false)], vec![]] {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| chosen = chosen.or(show(ui, v).behind));
            output.textures_delta.clear();
        }
        chosen
    }

    /// The head of the contracts chooses what stands behind each: the current objective in its wording with the rest
    /// counted, and no lines of objectives below. A narrow overlay puts the choice below the head, nothing cut off.
    #[test]
    fn the_head_of_the_contracts_chooses_what_stands_behind_each() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        for scheme in crate::test_picture::dark_and_light() {
            let (rows, status) = (rows(), Message::Plain("Status".into()));
            let lines = contract_lines();
            let mut shown = view(scheme, &rows, &status, Shown::Open);
            shown.contracts = &lines;
            shown.contracts_max = 10;
            let size = vec2(480.0, 600.0);
            let (out, texts) = frame(&shown, size, None);
            assert!(texts.iter().any(|t| t == "Ziel 2"), "the blueprints keep their objectives below: {texts:?}");
            let names: Vec<Behind> = out.behind_buttons.iter().map(|(behind, _)| *behind).collect();
            assert_eq!(names, Behind::ALL);
            let target = out.behind_buttons[1].1.center();
            assert_eq!(chosen_by_a_click(&shown, size, target), Some(Behind::Objective));
            let chosen = out.behind_buttons[0].1.center();
            assert_eq!(chosen_by_a_click(&shown, size, chosen), None, "the chosen one changes nothing");

            shown.behind = Behind::Objective;
            let (out, texts) = frame(&shown, size, None);
            assert!(out.contract_texts.contains(&"Eins  →  Ziel 1 (+7 weitere)".to_string()), "{texts:?}");
            assert!(out.contract_texts.contains(&"Zwei".to_string()), "a silent contract names no objective");
            assert!(out.contract_texts.contains(&"Drei".to_string()), "no objective named: the title alone");
            assert!(!texts.iter().any(|t| t.starts_with("Ziel ")), "no lines of objectives below: {texts:?}");

            for width in [480.0_f32, 280.0, 220.0] {
                let (out, _) = frame(&shown, vec2(width, 600.0), None);
                let [first, second] = [out.behind_buttons[0].1, out.behind_buttons[1].1];
                assert!(first.right() <= second.left() + 0.5 || first.bottom() <= second.top() + 0.5, "{width}");
                for rect in [first, second] {
                    assert!(rect.left() >= 0.0 && rect.right() <= width + 0.5, "{width}: {rect:?}");
                }
            }
        }
    }

    /// The pictures of both choices in the overlay, small and large, in both languages.
    #[test]
    fn the_contract_choice_in_pictures() {
        use crate::test_picture::{dark_and_light, frame, keep};
        let _language = crate::language_lock();
        let goals = ["Barge-Inverter in Shallow Frontier abholen", "Barge-Inverter abliefern"];
        for (language_choice, name) in [(language::Choice::De, "de"), (language::Choice::En, "en")] {
            language::set_thread_language(language_choice);
            let lines = vec![
                line(
                    "Rattennest ausräuchern",
                    "Rattennest ausräuchern  →  Baupläne 1/3 · dir fehlt: Helm",
                    &goals,
                    false,
                ),
                line("Frachtflug nach Ruin Station", "Frachtflug nach Ruin Station", &[], false),
            ];
            let scheme = dark_and_light()[0];
            let (rows, status) = (rows(), Message::Plain("Status".into()));
            for (size, scale) in [(vec2(260.0, 330.0), 1.5_f32), (vec2(520.0, 260.0), 2.0)] {
                for behind in Behind::ALL {
                    let ctx = egui::Context::default();
                    crate::install(&ctx);
                    crate::apply(&ctx, scheme);
                    let mut shown = view(scheme, &rows, &status, Shown::Open);
                    shown.contracts = &lines;
                    shown.behind = behind;
                    let picture = frame(&ctx, scheme, size, scale, |ui| {
                        show(ui, &shown);
                    });
                    let file = format!("auftraege-{}-{name}-{}.png", behind.saved(), size.x as u32);
                    if let Some(path) = keep(&picture, &file) {
                        eprintln!("picture: {}", path.display());
                    }
                }
            }
        }
    }
}
