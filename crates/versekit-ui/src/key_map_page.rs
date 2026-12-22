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

//! The tab "Tastaturkarte" of the page "Steuerung": a drawn keyboard with its number block and a mouse, the keys
//! that do something in the chosen situation framed in green. A click on a key shows at the side what it does:
//! the keys pressed, the name of the action from the texts of the game, a sentence for newcomers, and the ways to
//! change it in the editor or to put it on the Stream Deck. The map only reads ([`versekit_core::key_map`]).
//!
//! The keyboard is one stop for the Tab key: the key chosen holds the focus, the arrow keys move to the next key in
//! their direction.

use std::collections::{BTreeMap, HashMap};

use egui::{Rect, RichText, Sense, Ui, vec2};
use versekit_core::controls::{self, Devices, Timing, View};
use versekit_core::joysticks::{Binding, Kind};
use versekit_core::key_map::{self, Cap, Layer, Scene, Use};
use versekit_core::keyboard_layout;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::theme::Scheme;

use crate::joysticks_carry::Mark;
use crate::joysticks_list::Names;
use crate::widgets::{self, ButtonKind};
use crate::{color, control_radius};

/// The space between the blocks of the tab, in points.
const GAP: f32 = 8.0;
/// The widest a key gets, in points.
const MOST_KEY: f32 = 44.0;
/// The narrowest a key gets, in points: below it the keyboard keeps this size and scrolls sideways.
const LEAST_KEY: f32 = 22.0;
/// A key at least this wide leaves room for the detail beside the keyboard.
const SIDE_BY_SIDE_KEY: f32 = 24.0;
/// The width of the part that tells what a key does, beside the keyboard.
const SIDE_WIDTH: f32 = 280.0;
/// The space between the keyboard and the mouse, in key widths.
const MOUSE_GAP: f32 = 0.5;
/// The share of a key width between two keys.
const KEY_GAP: f32 = 0.08;
/// The smallest size of the letters on a cap, in points.
const LEAST_POINTS: f32 = 6.0;
/// The key that holds the focus while none is chosen.
const FIRST_KEY: &str = "escape";

/// The width of the keyboard and the mouse together, in key widths.
fn board_units() -> f32 {
    key_map::KEYBOARD_WIDTH + MOUSE_GAP + key_map::MOUSE_SIZE.0
}

/// The margin and the frame of a card, left and right together, in points.
const CARD_SIDES: f32 = 26.0;

/// The widest the card gets: the keyboard and the mouse at the widest key, the detail beside them, the card around.
/// A wider window leaves the room right of the card free instead of an empty part inside it.
fn card_most() -> f32 {
    board_units() * MOST_KEY + GAP + SIDE_WIDTH + CARD_SIDES
}

/// The id of the key `name`: the same wherever the keyboard stands, so the focus stays when the layout changes.
fn key_id(name: &str) -> egui::Id {
    egui::Id::unique(("tastaturkarte", name))
}

/// What lies on each key, by the name the game gives it.
type Uses = BTreeMap<String, Vec<Use>>;
/// What the uses were worked out for: the reading of the files, the names, the scene and the layer.
type UsesKey = (u64, String, Scene, Layer);
/// The text on each cap and the name of each key, by the name the game gives it.
type Labels = HashMap<&'static str, (String, String)>;

/// What the tab keeps.
#[derive(Default)]
pub struct KeyMapState {
    pub scene: Scene,
    pub layer: Layer,
    /// The key chosen, by the name the game gives it.
    chosen: Option<&'static str>,
    /// The detail is brought into view once (after a click on a key).
    reveal: bool,
    /// The action whose way onto the Stream Deck is open.
    deck: Option<String>,
    /// The bindings as last joined: the reading of the files and the names they came from.
    built: Option<(u64, String, Devices)>,
    /// What lies on the keys as last worked out: for that joining, scene and layer.
    mapped: Option<(UsesKey, Uses)>,
    /// The text on each cap and the name of each key, for one language and one shape of the keyboard.
    labels: Option<(Lang, bool, Labels)>,
    /// The keys whose text did not fit their cap at the smallest size in the last frame.
    cut: Vec<&'static str>,
    /// Keys the player should look at ([`crate::joysticks_carry::CarryState::marks`]): (input of the key, why).
    pub(crate) marks: Vec<(String, Mark)>,
}

/// What the player asked for on the tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Open the editor at the action `action`, called `name`.
    Edit { action: String, name: String },
}

impl KeyMapState {
    /// The key shown at the side, by the name the game gives it.
    #[cfg(test)]
    pub(crate) fn chosen(&self) -> Option<&'static str> {
        self.chosen
    }

    /// What lies on the keys in the scene and the layer chosen: the bindings of the files `id` joined with the factory
    /// setting of `names`, worked out again only when one of them changed.
    fn uses(&mut self, names: &Names, id: u64, own: &[(String, Vec<Binding>)]) -> BTreeMap<String, Vec<Use>> {
        let fresh = self.built.as_ref().is_some_and(|(known, key, _)| *known == id && key == names.key());
        if !fresh {
            self.built = Some((id, names.key().to_string(), controls::view(View::All, own, names.profile())));
            self.mapped = None;
        }
        let key = (id, names.key().to_string(), self.scene, self.layer);
        if self.mapped.as_ref().is_none_or(|(known, _)| *known != key) {
            let devices = &self.built.as_ref().expect("just built").2;
            self.mapped = Some((key, key_map::map(devices, names.profile(), self.scene, self.layer)));
        }
        self.mapped.as_ref().expect("just mapped").1.clone()
    }

    /// The text on the cap and the name of the key `name`, read once per language and shape of the keyboard.
    fn label(&mut self, name: &'static str, iso: bool) -> (String, String) {
        let lang = language::current();
        if self.labels.as_ref().is_none_or(|(known, shape, _)| *known != lang || *shape != iso) {
            self.labels = Some((lang, iso, HashMap::new()));
        }
        let labels = &mut self.labels.as_mut().expect("just made").2;
        labels.entry(name).or_insert_with(|| (cap_label(name), key_name(name))).clone()
    }
}

/// What stands on the cap of the key `name`: the sign of the layout of the system where the key makes one, else a
/// short name.
pub fn cap_label(name: &str) -> String {
    cap_label_with(name, &keyboard_layout::system_char)
}

/// [`cap_label`] with the table of signs of the layout given (scan code to sign).
pub fn cap_label_with(name: &str, layout: &dyn Fn(u16) -> Option<char>) -> String {
    if name == key_map::ISO_KEY {
        return layout(key_map::ISO_SCAN)
            .filter(|sign| !sign.is_control())
            .map_or_else(|| t("s_tk_k_iso"), String::from);
    }
    if let Some(sign) = keyboard_layout::label(name, layout) {
        return sign;
    }
    if let Some(sign) = keyboard_layout::us_sign(name) {
        return sign.to_string();
    }
    let symbol = match name {
        "up" => Some("↑"),
        "down" => Some("↓"),
        "left" => Some("←"),
        "right" => Some("→"),
        "np_divide" => Some("/"),
        "np_multiply" => Some("*"),
        "np_subtract" => Some("-"),
        "np_add" => Some("+"),
        _ => None,
    };
    if let Some(symbol) = symbol {
        return symbol.to_string();
    }
    if let Some(figure) = name.strip_prefix("np_").filter(|rest| rest.len() == 1) {
        return figure.to_string();
    }
    if let Some(figure) = name.strip_prefix("mouse").filter(|rest| matches!(*rest, "4" | "5")) {
        return figure.to_string();
    }
    if name.len() <= 3 && name.starts_with('f') && name[1..].chars().all(|c| c.is_ascii_digit()) {
        return name.to_uppercase();
    }
    match name {
        "lshift" | "rshift" => t("s_tk_k_shift_kurz"),
        "lctrl" | "rctrl" => t("s_tk_k_strg"),
        "lwin" | "rwin" => t("s_tk_k_win"),
        "np_enter" => t("s_tk_k_enter"),
        other => t(&format!("s_tk_k_{other}")),
    }
}

/// The name of a key as a screen reader says it and the detail shows it: the name of the editor where it has one,
/// else what stands on the cap.
fn key_name(name: &str) -> String {
    let editor = format!("s_js_t_{name}");
    if language::text_in(language::current(), &editor).is_some() {
        return t(&editor);
    }
    if name.starts_with("np_") {
        return tf("s_js_t_np", &[("0", Arg::from(cap_label(name).as_str()))]);
    }
    if let Some(figure) = name.strip_prefix("mouse") {
        return tf("s_tk_k_maustaste", &[("0", Arg::from(figure))]);
    }
    cap_label(name)
}

/// The keys pressed for a use, as the editor writes them ("Umschalt links + W"); a modifier in its own layer is the
/// key alone.
fn combination(key: &str, layer: Layer, uses: &[Use]) -> String {
    if let Some(first) = uses.first() {
        return controls::input_readable(&first.input, Some(first.kind));
    }
    if Layer::of_modifier(key) == Some(layer) {
        return key_name(key);
    }
    let modifier = match layer {
        Layer::Plain => return key_name(key),
        Layer::Shift => t("s_tk_k_shift"),
        Layer::Ctrl => t("s_tk_k_strg"),
        Layer::Alt => t("s_tk_k_lalt"),
    };
    format!("{modifier} + {}", key_name(key))
}

/// How the game takes the key, as a short sentence; `None` where it simply follows the key.
fn timing_text(timing: Timing) -> Option<String> {
    match timing {
        Timing::Follow => None,
        Timing::AtLeast(ms) => {
            let seconds = format!("{:.1}", f64::from(ms) / 1000.0);
            let seconds = if language::current() == Lang::De { seconds.replace('.', ",") } else { seconds };
            Some(tf("s_tk_halten", &[("0", Arg::from(seconds.as_str()))]))
        }
        Timing::Within(_) => Some(t("s_tk_tippen")),
        Timing::Twice => Some(t("s_tk_zweimal")),
    }
}

/// The plain name of an action, where the game has one; else a readable form of its technical name.
pub(crate) fn action_name(names: &Names, action: &str) -> String {
    names.label(action).map_or_else(|| controls::technical_readable(action), |label| label.name.clone())
}

/// A row of buttons with a name in front, one button for each choice, the chosen one filled and told as chosen;
/// each with its hover text.
pub(crate) fn choice_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    scheme: &Scheme,
    title: &str,
    all: &[(T, &str, &str, &str)],
    chosen: &mut T,
) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|row| {
        row.label(RichText::new(t(title)).color(color(scheme.sub)));
        for (value, _, name, hover) in all {
            let on = *chosen == *value;
            let kind = if on { ButtonKind::Strong } else { ButtonKind::Normal };
            let word = t(name);
            let response = row.add(widgets::Button::new(&word, kind, scheme)).on_hover_text(t(hover));
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &word));
            if response.clicked() && !on {
                *chosen = *value;
                changed = true;
            }
        }
    });
    changed
}

/// Draws the tab: the choices of the situation and of the modifier held, then the keyboard with the mouse and what
/// the key chosen does. `names` are `None` while they are read; `own` is the binding file as read (`id` names that
/// reading).
pub fn show(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut KeyMapState,
    names: Option<&Names>,
    id: u64,
    own: &[(String, Vec<Binding>)],
) -> Option<Act> {
    widgets::hint(ui, scheme, &t("s_tk_lead"));
    ui.add_space(GAP);
    let mut act = None;
    crate::layout::capped(ui, card_most(), |ui| {
        widgets::card(ui, scheme, |ui| {
            ui.set_min_width(ui.available_width());
            if choice_row(ui, scheme, "s_tk_lage", &Scene::ALL, &mut state.scene) {
                state.deck = None;
            }
            if choice_row(ui, scheme, "s_tk_zusatz", &Layer::ALL, &mut state.layer) {
                state.deck = None;
            }
            ui.add_space(GAP);
            let Some(names) = names else {
                widgets::loading(ui, scheme, &t("s_tk_laedt"));
                return;
            };
            if names.profile().is_empty() {
                widgets::hint(
                    ui,
                    scheme,
                    &tf("s_tk_ohne_spieldaten", &[("0", Arg::from(t("hf_spieldaten").as_str()))]),
                );
                ui.add_space(GAP);
            }
            let uses = state.uses(names, id, own);
            let iso = key_map::is_iso(keyboard_layout::system_char);
            let width = ui.available_width();
            let beside = ((width - SIDE_WIDTH - GAP) / board_units()).min(MOST_KEY);
            if beside >= SIDE_BY_SIDE_KEY {
                ui.horizontal_top(|ui| {
                    board(ui, scheme, state, &uses, names, iso, beside);
                    ui.add_space(GAP);
                    ui.vertical(|ui| {
                        ui.set_width(SIDE_WIDTH.min(ui.available_width()));
                        act = detail(ui, scheme, state, &uses, names);
                    });
                });
            } else {
                let unit = (width / board_units()).min(MOST_KEY);
                if unit >= LEAST_KEY {
                    board(ui, scheme, state, &uses, names, iso, unit);
                } else {
                    egui::ScrollArea::horizontal().id_salt("tastaturkarte").show(ui, |ui| {
                        board(ui, scheme, state, &uses, names, iso, LEAST_KEY);
                    });
                }
                ui.add_space(GAP);
                act = detail(ui, scheme, state, &uses, names);
            }
        })
    });
    act
}

/// The keyboard and the mouse, `unit` points to a key width. The arrow keys move the focus from key to key.
fn board(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut KeyMapState,
    uses: &BTreeMap<String, Vec<Use>>,
    names: &Names,
    iso: bool,
    unit: f32,
) {
    state.cut.clear();
    let size = vec2(board_units() * unit, key_map::KEYBOARD_HEIGHT * unit);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let mouse_x = key_map::KEYBOARD_WIDTH + MOUSE_GAP;
    // The body of the mouse around its buttons.
    let (mw, mh) = key_map::MOUSE_SIZE;
    let top = key_map::KEYBOARD_HEIGHT - mh;
    let body = Rect::from_min_size(area.min + vec2(mouse_x * unit, top * unit), vec2(mw * unit, mh * unit));
    ui.painter().rect_stroke(
        body.shrink(unit * KEY_GAP / 2.0),
        egui::CornerRadius::same((unit * 0.9).min(255.0) as u8),
        egui::Stroke::new(1.0, color(scheme.line)),
        egui::StrokeKind::Inside,
    );
    let mouse = key_map::mouse().into_iter().map(|cap| Cap { x: cap.x + mouse_x, y: cap.y + top, ..cap });
    let caps: Vec<(Cap, Rect)> = key_map::keyboard(iso)
        .into_iter()
        .chain(mouse)
        .map(|cap| {
            let at = area.min + vec2(cap.x * unit, cap.y * unit);
            (cap, Rect::from_min_size(at, vec2(cap.w * unit, cap.h * unit)).shrink(unit * KEY_GAP / 2.0))
        })
        .collect();
    let stop = state.chosen.unwrap_or(FIRST_KEY);
    let mut focused = None;
    for (cap, rect) in &caps {
        let on = uses.get(cap.name).map_or(&[][..], Vec::as_slice);
        let response = key(ui, scheme, state, cap, *rect, on, names, iso);
        if cap.name == stop && response.has_focus() {
            focused = Some(response);
        }
    }
    // The ring of the focus over every key, so no neighbour hides it.
    let Some(response) = focused else { return };
    widgets::focus_ring(ui, &response, scheme, control_radius(scheme));
    let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
    let none = egui::Modifiers::NONE;
    let step = ui.input_mut(|i| {
        [
            (egui::Key::ArrowLeft, vec2(-1.0, 0.0)),
            (egui::Key::ArrowRight, vec2(1.0, 0.0)),
            (egui::Key::ArrowUp, vec2(0.0, -1.0)),
            (egui::Key::ArrowDown, vec2(0.0, 1.0)),
        ]
        .into_iter()
        .find(|(key, _)| i.consume_key(none, *key))
        .map(|(_, way)| way)
    });
    if let Some(way) = step
        && let Some(next) = next_key(&caps, response.rect, way)
    {
        state.chosen = Some(next);
        state.deck = None;
        ui.memory_mut(|m| m.request_focus(key_id(next)));
    }
}

/// The key next to the one at `from` in the direction `way`: the nearest whose middle lies that way, keys in line
/// with it counting nearer than those beside the line.
fn next_key(caps: &[(Cap, Rect)], from: Rect, way: egui::Vec2) -> Option<&'static str> {
    let start = from.center();
    caps.iter()
        .filter_map(|(cap, rect)| {
            let to = rect.center() - start;
            let ahead = to.x * way.x + to.y * way.y;
            let aside = (to.x * way.y - to.y * way.x).abs();
            (ahead > 1.0).then_some((cap.name, ahead + 2.0 * aside))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(name, _)| name)
}

/// The marks of the key `cap`, each with the name of the modifier it needs (empty without one).
fn marks_of(marks: &[(String, Mark)], cap: &str) -> Vec<(String, Mark)> {
    marks
        .iter()
        .filter_map(|(input, mark)| {
            let (key, _) = key_map::split(input)?;
            (key == cap).then(|| {
                let word = input.rsplit_once('+').map_or("", |(modifiers, _)| modifiers);
                (word.to_string(), mark.clone())
            })
        })
        .collect()
}

/// What a mark says in words.
fn mark_text(modifiers: &str, cap: &str, mark: &Mark, names: &Names) -> String {
    // The combination as everywhere else ("Umschalt + R"), never the raw names of the game (`lshift`).
    let with = if modifiers.is_empty() {
        String::new()
    } else {
        let combined = format!("{modifiers}+{cap}");
        format!("{}: ", versekit_core::controls::input_readable(&combined, Some(Kind::Keyboard)))
    };
    let said = match mark {
        Mark::Lost(action) => tf("s_tk_verloren", &[("0", Arg::from(action_name(names, action).as_str()))]),
        Mark::Moved { action, to } => {
            let to = if to.is_empty() { t("s_bs_keine") } else { to.clone() };
            let name = action_name(names, action);
            tf("s_tk_verschoben", &[("0", Arg::from(name.as_str())), ("1", Arg::from(to.as_str()))])
        }
    };
    format!("{with}{said}")
}

/// One key: framed in green where something lies on it, framed in the accent where it is chosen or under the mouse;
/// a click shows it at the side. Only the key chosen (else the first) takes the focus of the Tab key.
#[allow(clippy::too_many_arguments)]
fn key(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut KeyMapState,
    cap: &Cap,
    rect: Rect,
    uses: &[Use],
    names: &Names,
    iso: bool,
) -> egui::Response {
    let chosen = state.chosen == Some(cap.name);
    let stop = state.chosen.unwrap_or(FIRST_KEY) == cap.name;
    let sense = if stop { Sense::click() } else { Sense::CLICK };
    let response = ui.interact(rect, key_id(cap.name), sense).on_hover_cursor(egui::CursorIcon::PointingHand);
    let (label, name) = state.label(cap.name, iso);
    let marked = marks_of(&state.marks, cap.name);
    let mut spoken = match uses {
        [] => tf("s_tk_taste_frei", &[("0", Arg::from(name.as_str()))]),
        _ => {
            let actions: Vec<String> = uses.iter().map(|u| action_name(names, &u.action)).collect();
            let actions = actions.join(", ");
            tf("s_tk_taste_belegt", &[("0", Arg::from(name.as_str())), ("1", Arg::from(actions.as_str()))])
        }
    };
    for (layer_word, mark) in &marked {
        spoken.push_str(". ");
        spoken.push_str(&mark_text(layer_word, cap.name, mark, names));
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, &spoken));
    let hovered = response.hovered();
    let tone = color(if uses.is_empty() && !chosen && !hovered { scheme.sub } else { scheme.fg });
    let visible = ui.is_rect_visible(rect);
    if visible {
        let radius = control_radius(scheme);
        let fill = if chosen {
            scheme.selected
        } else if hovered {
            scheme.hover
        } else {
            scheme.field
        };
        let stroke = if uses.is_empty() {
            egui::Stroke::new(1.0, color(scheme.line))
        } else {
            egui::Stroke::new(2.0, color(scheme.good))
        };
        ui.painter().rect(rect, radius, color(fill), stroke, egui::StrokeKind::Inside);
        if !marked.is_empty() {
            // Orange frame and corner: something about this key is not as it was.
            let orange = color(versekit_core::theme::WARNING_ORANGE);
            ui.painter().rect_stroke(rect, radius, egui::Stroke::new(2.0, orange), egui::StrokeKind::Inside);
            let corner = rect.right_top() + vec2(-5.0, 5.0);
            ui.painter().circle_filled(corner, 3.0, orange);
        }
        if chosen || hovered {
            let width = if chosen { 2.0 } else { 1.0 };
            let ring = egui::Stroke::new(width, color(scheme.accent));
            ui.painter().rect_stroke(rect.shrink(3.0), radius, ring, egui::StrokeKind::Inside);
        }
    }
    match cap.name {
        "mwheel_up" | "mwheel_down" if visible => wheel_arrow(ui, rect, cap.name == "mwheel_up", tone),
        "mouse3" if visible => {
            ui.painter().circle_filled(rect.center(), (rect.width() * 0.18).max(1.5), tone);
        }
        "np_enter" if visible => enter_sign(ui, rect, tone),
        "mwheel_up" | "mwheel_down" | "mouse3" | "np_enter" => {}
        // Measured also where it lies out of view, so a text too wide is found wherever the keyboard stands.
        _ => cap_text(ui, state, cap.name, &label, rect, tone, visible),
    }
    if response.clicked() {
        state.chosen = Some(cap.name);
        state.deck = None;
        state.reveal = true;
    }
    response.on_hover_text(&spoken)
}

/// The text of a cap in the middle of `rect`, as large as fits, drawn where `visible`; where it does not fit even at the
/// smallest size it is cut at the edge of the cap (the hover text and the screen reader say it whole).
fn cap_text(
    ui: &Ui,
    state: &mut KeyMapState,
    name: &'static str,
    label: &str,
    rect: Rect,
    tone: egui::Color32,
    visible: bool,
) {
    let room = rect.width() - 4.0;
    let mut points = (rect.height().min(rect.width() * 1.6) * 0.36).clamp(7.0, 14.0);
    let mut galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(points), tone);
    while galley.size().x > room && points > LEAST_POINTS {
        points -= 0.5;
        galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(points), tone);
    }
    if galley.size().x > room {
        state.cut.push(name);
    }
    if visible {
        ui.painter().with_clip_rect(rect).galley(rect.center() - galley.size() / 2.0, galley, tone);
    }
}

/// A small triangle for the wheel of the mouse, pointing up or down.
fn wheel_arrow(ui: &Ui, rect: Rect, up: bool, tone: egui::Color32) {
    let half = (rect.width() * 0.28).max(2.0);
    let c = rect.center();
    let (tip, base) = if up { (-half, half * 0.6) } else { (half, -half * 0.6) };
    let points =
        vec![egui::pos2(c.x, c.y + tip), egui::pos2(c.x - half, c.y + base), egui::pos2(c.x + half, c.y + base)];
    ui.painter().add(egui::Shape::convex_polygon(points, tone, egui::Stroke::NONE));
}

/// The sign of the Enter key, drawn: a line down and back to the left, ending in an arrow head.
fn enter_sign(ui: &Ui, rect: Rect, tone: egui::Color32) {
    let size = (rect.width() * 0.5).max(6.0);
    let c = rect.center();
    let (right, left) = (c.x + size / 2.0, c.x - size / 2.0);
    let (top, bottom) = (c.y - size / 2.0, c.y + size / 4.0);
    let stroke = egui::Stroke::new(1.5, tone);
    ui.painter().line_segment([egui::pos2(right, top), egui::pos2(right, bottom)], stroke);
    ui.painter().line_segment([egui::pos2(right, bottom), egui::pos2(left, bottom)], stroke);
    let head = size * 0.3;
    let points = vec![
        egui::pos2(left - 1.0, bottom),
        egui::pos2(left + head, bottom - head),
        egui::pos2(left + head, bottom + head),
    ];
    ui.painter().add(egui::Shape::convex_polygon(points, tone, egui::Stroke::NONE));
}

/// What the key chosen does: the keys pressed, then each action on it with its group, the way the game takes it, a
/// sentence for newcomers and the two ways on.
fn detail(
    ui: &mut Ui,
    scheme: &Scheme,
    state: &mut KeyMapState,
    uses: &BTreeMap<String, Vec<Use>>,
    names: &Names,
) -> Option<Act> {
    let Some(key) = state.chosen else {
        widgets::hint(ui, scheme, &t("s_tk_waehle"));
        return None;
    };
    let on = uses.get(key).map_or(&[][..], Vec::as_slice);
    let title = combination(key, state.layer, on);
    let head = widgets::card_title(ui, scheme, &title);
    if std::mem::take(&mut state.reveal) {
        head.scroll_to_me(Some(egui::Align::TOP));
    }
    for (layer_word, mark) in marks_of(&state.marks, key) {
        let text = mark_text(&layer_word, key, &mark, names);
        widgets::reading(ui, RichText::new(text).color(color(versekit_core::theme::WARNING_ORANGE)));
    }
    if on.is_empty() {
        widgets::hint(ui, scheme, &tf("s_tk_nichts", &[("0", Arg::from(title.as_str()))]));
        return None;
    }
    let mut act = None;
    for (n, used) in on.iter().enumerate() {
        if n > 0 {
            ui.add_space(GAP / 2.0);
            ui.separator();
        }
        let name = action_name(names, &used.action);
        widgets::reading(ui, RichText::new(&name).strong());
        let group =
            names.group(&used.group).map_or_else(|| controls::technical_readable(&used.group), |l| l.name.clone());
        let source = if used.mine { t("s_tk_eigen") } else { t("s_tk_werk") };
        let mut facts = vec![group, source];
        // A second binding on the same key with other modifiers (left or right Alt) names its own keys.
        if n > 0 && used.input != on[0].input {
            facts.insert(0, controls::input_readable(&used.input, Some(used.kind)));
        }
        facts.extend(timing_text(used.timing));
        widgets::reading(ui, RichText::new(facts.join(" · ")).small().color(color(scheme.sub)));
        let explanation = key_map::explanation_key(&used.action);
        let said = match language::text_in(language::current(), &explanation) {
            Some(_) => t(&explanation),
            None => names.label(&used.action).map(|label| controls::one_line(&label.hint)).unwrap_or_default(),
        };
        if !said.is_empty() {
            widgets::reading(ui, said.as_str());
        }
        ui.add_space(GAP / 2.0);
        let (edit_word, deck_word) = (t("s_tk_editor"), t("s_tk_deck"));
        ui.horizontal_wrapped(|row| {
            let edit = widgets::Button::new(&edit_word, ButtonKind::Normal, scheme).icon("pencil");
            if row.add(edit).on_hover_text(t("s_tk_editor_h")).clicked() {
                act = Some(Act::Edit { action: used.action.clone(), name: name.clone() });
            }
            let deck = widgets::Button::new(&deck_word, ButtonKind::Normal, scheme).icon("layout-grid");
            if row.add(deck).on_hover_text(t("s_tk_deck_h")).clicked() {
                let open = state.deck.as_deref() == Some(used.action.as_str());
                state.deck = (!open).then(|| used.action.clone());
            }
        });
        if state.deck.as_deref() == Some(used.action.as_str()) {
            let lang = language::current();
            let own_text = names.label(&used.action).is_some_and(|label| label.real);
            let shown = versekit_core::streamdeck::game_action_name(&used.action, &name, own_text, lang);
            widgets::hint(ui, scheme, &tf("s_tk_deck_weg", &[("0", Arg::from(shown.as_str()))]));
            if used.kind == Kind::Mouse {
                let missing = t("sd_f_gruppe");
                widgets::hint(ui, scheme, &tf("s_tk_deck_maus", &[("0", Arg::from(missing.as_str()))]));
            }
        }
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_lands_on_its_key_with_the_modifier_it_needs() {
        let marks = vec![
            ("lalt+o".to_string(), Mark::Lost("v_doors".into())),
            ("n".to_string(), Mark::Moved { action: "v_gear".into(), to: "g".into() }),
        ];
        assert_eq!(marks_of(&marks, "o"), [("lalt".to_string(), marks[0].1.clone())]);
        assert_eq!(marks_of(&marks, "n"), [(String::new(), marks[1].1.clone())]);
        assert!(marks_of(&marks, "lalt").is_empty() && marks_of(&marks, "g").is_empty());
    }

    #[test]
    fn a_mark_names_the_combination_as_everywhere_and_not_the_raw_name_of_the_modifier() {
        let names = Names::fixed(Default::default(), OrderedMap::new(), OrderedMap::new());
        let lost = Mark::Lost("v_ammo".into());
        for modifiers in ["lshift", "lctrl+lshift", "ralt", "rctrl"] {
            let text = mark_text(modifiers, "r", &lost, &names);
            let combined = controls::input_readable(&format!("{modifiers}+r"), Some(Kind::Keyboard));
            assert!(text.starts_with(&format!("{combined}: ")), "{text}");
            for raw in ["lshift", "lctrl", "ralt", "rctrl"] {
                assert!(!text.contains(raw), "{raw} in {text}");
            }
        }
        assert!(!mark_text("", "r", &lost, &names).starts_with(':'), "a key alone has no prefix");
    }
    use egui_kittest::kittest::{NodeT as _, Queryable as _};
    use versekit_core::controls::{Label, Profile};
    use versekit_core::language::Choice;
    use versekit_core::ordered::OrderedMap;

    /// The names of a small game: quantum on B (held), decoupled on C, eject on Alt Gr + Y, fire on the left mouse
    /// button, walking on W; a German name for each, an explanation only where the language file has one.
    fn names() -> Names {
        let mut profile = Profile::default();
        let mut labels = OrderedMap::new();
        let actions = [
            ("v_toggle_quantum_mode", "spaceship_quantum", "keyboard", "b", "Quantenantrieb"),
            ("v_ifcs_vector_decoupling_toggle", "spaceship_movement", "keyboard", "c", "Entkoppelt"),
            ("v_eject", "seat_general", "keyboard", "ralt+y", "Schleudersitz"),
            ("v_weapon_fire_test", "spaceship_weapons", "mouse", "mouse1", "Feuern"),
            ("forward", "player", "keyboard", "w", "Vorwärts"),
        ];
        for (action, map, field, input, name) in actions {
            profile.labels.set(action, (format!("@ui_{action}"), String::new()));
            profile.groups.set(action, map.to_string());
            profile.homes.insert(action.to_string(), vec![map.to_string()]);
            profile.defaults.set(action, vec![(field.to_string(), input.to_string())]);
            labels.set(action, Label { name: name.to_string(), hint: String::new(), real: true });
        }
        profile.timings.set("v_toggle_quantum_mode", Timing::AtLeast(500));
        let mut groups = OrderedMap::new();
        groups.set("spaceship_quantum", Label { name: "Fliegen · Quantum".into(), hint: String::new(), real: true });
        Names::fixed(profile, labels, groups)
    }

    struct Bench {
        harness: egui_kittest::Harness<'static, (KeyMapState, Option<Act>)>,
    }

    impl Bench {
        fn new(width: f32) -> Bench {
            let names = names();
            let harness = egui_kittest::Harness::builder()
                .with_size(vec2(width, 900.0))
                .with_context_setup(crate::install)
                .build_ui_state(
                    move |ui, (state, act): &mut (KeyMapState, Option<Act>)| {
                        let scheme = versekit_core::theme::by_id("original").expect("scheme exists");
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            if let Some(asked) = show(ui, scheme, state, Some(&names), 1, &[]) {
                                *act = Some(asked);
                            }
                        });
                    },
                    (KeyMapState::default(), None),
                );
            Bench { harness }
        }

        fn click_key(&mut self, name: &str) {
            let spoken = self.spoken_of(name);
            self.harness.get_by_label(&spoken).click();
            self.harness.run();
        }

        /// The name a screen reader gives the key `name` now.
        fn spoken_of(&self, name: &str) -> String {
            let start = key_name(name);
            let node = self
                .harness
                .query_all_by_role(egui::accesskit::Role::Button)
                .find(|node| node.accesskit_node().label().is_some_and(|label| label.starts_with(&format!("{start},"))))
                .unwrap_or_else(|| panic!("no key {name}"));
            node.accesskit_node().label().unwrap_or_default()
        }

        /// Nothing lies on the key `name` now.
        fn is_free(&self, name: &str) -> bool {
            self.spoken_of(name) == tf("s_tk_taste_frei", &[("0", Arg::from(key_name(name).as_str()))])
        }

        fn shows(&self, text: &str) -> bool {
            self.harness.query_all_by_label_contains(text).next().is_some()
        }

        /// The keys of the board as the screen reader finds them.
        fn keys(&self) -> Vec<Rect> {
            self.harness
                .query_all_by_role(egui::accesskit::Role::Button)
                .filter(|node| node.accesskit_node().label().is_some_and(|l| l.contains(',')))
                .map(|node| node.rect())
                .collect()
        }
    }

    #[test]
    fn a_click_on_a_bound_key_says_what_it_does_and_how_long_to_hold_it() {
        let _language = crate::language_lock();
        language::set_thread_language(Choice::De);
        let mut bench = Bench::new(1400.0);
        bench.harness.run();
        assert!(bench.shows(&t("s_tk_waehle")), "before a click the side asks for one");
        assert!(bench.spoken_of("b").contains("Quantenantrieb"), "the screen reader hears the action");
        assert!(bench.is_free("w"), "walking is not a key of the cockpit");
        bench.click_key("b");
        assert_eq!(bench.harness.state().0.chosen(), Some("b"));
        assert!(bench.shows("Quantenantrieb"));
        assert!(bench.shows("Fliegen · Quantum"), "the group of the game");
        assert!(bench.shows(&tf("s_tk_halten", &[("0", Arg::from("0,5"))])), "the game wants it held");
        assert!(bench.shows(&t("s_tk_e_v_toggle_quantum_mode")), "the sentence for newcomers");
        assert!(bench.shows(&t("s_tk_werk")));
    }

    #[test]
    fn the_layers_and_scenes_change_what_lies_on_the_keys() {
        let _language = crate::language_lock();
        language::set_thread_language(Choice::De);
        let mut bench = Bench::new(1400.0);
        bench.harness.run();
        assert!(bench.is_free("y"), "without Alt the eject is not on the key");
        bench.harness.get_by_label(&t("s_tk_ebene_alt")).click();
        bench.harness.run();
        assert!(bench.spoken_of("y").contains("Schleudersitz"));
        bench.click_key("y");
        assert!(bench.shows(&controls::input_readable("ralt+y", Some(Kind::Keyboard))), "the whole combination");
        bench.click_key("lalt");
        assert!(bench.shows(&tf("s_tk_nichts", &[("0", Arg::from(key_name("lalt").as_str()))])), "no Alt + Alt");
        bench.harness.get_by_label(&t("s_tk_ebene_ohne")).click();
        bench.harness.get_by_label(&t("s_tk_zu_fuss")).click();
        bench.harness.run();
        assert!(bench.spoken_of("w").contains("Vorwärts"));
        assert!(bench.is_free("b"), "quantum is no key on foot");
        assert!(bench.is_free("mouse1"));
    }

    #[test]
    fn the_editor_button_asks_for_the_action_and_the_deck_button_tells_the_way() {
        let _language = crate::language_lock();
        language::set_thread_language(Choice::De);
        let mut bench = Bench::new(1400.0);
        bench.harness.run();
        bench.click_key("mouse1");
        assert!(bench.shows("Feuern"));
        bench.harness.get_by_label(&t("s_tk_deck")).click();
        bench.harness.run();
        assert!(bench.shows(&tf("s_tk_deck_weg", &[("0", Arg::from("Feuern"))])), "the name to choose in the app");
        let missing = tf("s_tk_deck_maus", &[("0", Arg::from(t("sd_f_gruppe").as_str()))]);
        assert!(bench.shows(&missing), "a mouse button needs a key for the deck");
        bench.harness.get_by_label(&t("s_tk_editor")).click();
        bench.harness.run();
        assert_eq!(
            bench.harness.state().1,
            Some(Act::Edit { action: "v_weapon_fire_test".into(), name: "Feuern".into() })
        );
    }

    #[test]
    fn a_free_key_says_so_and_the_key_map_changes_nothing() {
        let _language = crate::language_lock();
        language::set_thread_language(Choice::En);
        let mut bench = Bench::new(1400.0);
        bench.harness.run();
        bench.click_key("k");
        let title = key_name("k");
        assert!(bench.shows(&tf("s_tk_nichts", &[("0", Arg::from(title.as_str()))])));
        assert!(bench.harness.query_by_label(&t("s_tk_editor")).is_none(), "nothing to change on a free key");
    }

    /// The keyboard is one stop for Tab: only the key chosen (else Esc) takes the focus, and the arrow keys move it
    /// and the choice to the next key in their direction.
    #[test]
    fn the_arrow_keys_walk_over_the_keyboard() {
        let _language = crate::language_lock();
        language::set_thread_language(Choice::De);
        let mut bench = Bench::new(1400.0);
        bench.harness.run();
        bench.click_key("w");
        bench.harness.state_mut().0.chosen = Some("w");
        bench.harness.ctx.memory_mut(|m| m.request_focus(key_id("w")));
        bench.harness.run();
        for (key, to) in [(egui::Key::ArrowRight, "e"), (egui::Key::ArrowDown, "d"), (egui::Key::ArrowLeft, "s")] {
            bench.harness.key_press(key);
            bench.harness.run();
            assert_eq!(bench.harness.state().0.chosen(), Some(to), "{key:?}");
        }
        bench.harness.key_press(egui::Key::ArrowUp);
        bench.harness.run();
        assert_eq!(bench.harness.state().0.chosen(), Some("w"));
    }

    /// The keyboard, the mouse and the side fit the page in both languages: on a page wide enough no key leaves it, on a
    /// narrow one the keyboard keeps its least size, and on every page the text of every cap fits its cap.
    #[test]
    fn the_board_fits_the_page_and_every_cap_its_text_in_both_languages() {
        let _language = crate::language_lock();
        let least = LEAST_KEY * board_units();
        for choice in [Choice::De, Choice::En] {
            language::set_thread_language(choice);
            for width in [360.0, 520.0, 760.0, 1400.0] {
                let mut bench = Bench::new(width);
                bench.harness.run();
                bench.click_key("b");
                let keys = bench.keys();
                assert!(keys.len() > 100, "{width}: {}", keys.len());
                if width >= least {
                    for rect in &keys {
                        assert!(rect.max.x <= width + 0.5 && rect.min.x >= -0.5, "{width}: {rect:?}");
                    }
                } else {
                    let q = bench.harness.get_by_label(&bench.spoken_of("q")).rect();
                    assert!(q.width() >= LEAST_KEY * (1.0 - KEY_GAP) - 0.5, "{width}: a key of {}", q.width());
                }
                let editor = bench.harness.get_by_label(&t("s_tk_editor")).rect();
                assert!(editor.max.x <= width + 0.5, "{width}: {editor:?}");
                assert_eq!(bench.harness.state().0.cut, Vec::<&str>::new(), "{choice:?} {width}: texts cut");
            }
        }
    }

    #[test]
    fn the_caps_show_the_signs_of_the_layout() {
        let german = |scan: u16| match scan {
            0x15 => Some('z'),
            0x2C => Some('y'),
            0x27 => Some('ö'),
            0x56 => Some('<'),
            _ => None,
        };
        assert_eq!(cap_label_with("y", &german), "Z");
        assert_eq!(cap_label_with("z", &german), "Y");
        assert_eq!(cap_label_with("semicolon", &german), "Ö");
        assert_eq!(cap_label_with(key_map::ISO_KEY, &german), "<");
        assert_eq!(cap_label_with("w", &german), "W");
        assert_eq!(cap_label_with("f5", &german), "F5");
        assert_eq!(cap_label_with("np_7", &german), "7");
        assert_eq!(cap_label_with("up", &german), "↑");
        assert_eq!(cap_label_with("mouse4", &german), "4");
    }
}
