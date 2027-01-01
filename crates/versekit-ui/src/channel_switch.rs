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

//! The channel switch of the main window: the segments LIVE / PTU in the head bar, the question below it when the
//! game runs in another channel, and the window that offers to clear the data of a test channel. What the player is
//! asked comes from `versekit_core::channel_watch`; nothing is switched without a click.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{RichText, Sense, Ui, Vec2, vec2};
use versekit_core::channel_watch::{self, Look, Offer, Watch};
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;

use crate::color;
use crate::widgets::{self, ButtonKind};

/// How often the channels and the running game are looked at (seconds).
const LOOK_EVERY: f64 = 5.0;

/// Where the data of a test channel go: the recycle bin of the system.
type ToTrash = fn(&str) -> std::io::Result<()>;

/// What a frame learned from the switch.
#[derive(Debug, PartialEq, Eq)]
pub enum Wish {
    /// The player wants this channel.
    Switch(String),
}

pub struct ChannelSwitch {
    found: Arc<Mutex<Option<Look>>>,
    busy: Arc<AtomicBool>,
    next: f64,
    watch: Watch,
    look: Look,
    /// The channel the last look saw followed; `None` before the first look.
    known: Option<Option<String>>,
    offer: Option<Offer>,
    cleanup: Option<(&'static str, String)>,
    to_trash: ToTrash,
    /// Looks only when told ([`ChannelSwitch::take`]), never on its own.
    by_hand: bool,
}

impl Default for ChannelSwitch {
    fn default() -> Self {
        ChannelSwitch {
            found: Arc::default(),
            busy: Arc::default(),
            next: 0.0,
            watch: Watch::default(),
            look: Look::default(),
            known: None,
            offer: None,
            cleanup: None,
            to_trash: versekit_core::trash::to_trash,
            by_hand: cfg!(test),
        }
    }
}

impl ChannelSwitch {
    /// With another way to the recycle bin (tests).
    #[cfg(test)]
    pub(crate) fn set_trash(&mut self, to_trash: ToTrash) {
        self.to_trash = to_trash;
    }

    /// Looks again at the next frame (the channel was switched here).
    pub fn look_again(&mut self) {
        self.next = 0.0;
    }

    /// Takes what a look found. `true` when the channel followed is another one than at the look before (the game
    /// folder was changed here, by the overlay or by hand).
    pub fn take(&mut self, paths: &Paths, look: Look) -> bool {
        let changed = self.known.as_ref().is_some_and(|known| *known != look.current);
        self.known = Some(look.current.clone());
        self.offer = self.watch.step(paths, &look);
        self.look = look;
        self.cleanup = channel_watch::cleanup_offer(paths);
        changed
    }

    /// The channel the window follows from now on, known before the next look.
    pub fn switched(&mut self, channel: &str) {
        self.look.current = Some(channel.to_string());
        self.known = Some(Some(channel.to_string()));
        self.offer = None;
        self.cleanup = None;
        self.look_again();
    }

    /// Takes over a look that has ended and starts the next one when it is due. `true` as [`ChannelSwitch::take`].
    pub fn poll(&mut self, paths: &Paths, now: f64, ctx: &egui::Context) -> bool {
        let found = self.found.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        let changed = found.is_some_and(|look| self.take(paths, look));
        if self.by_hand {
            return changed;
        }
        if now >= self.next && !self.busy.swap(true, Ordering::SeqCst) {
            self.next = now + LOOK_EVERY;
            let own = paths.working_copy();
            let (found, busy, wake) = (Arc::clone(&self.found), Arc::clone(&self.busy), ctx.clone());
            let spawned = std::thread::Builder::new().name("kanal-blick".into()).spawn(move || {
                let look = Look::of(&own, channel_watch::process(&own));
                *found.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(look);
                busy.store(false, Ordering::SeqCst);
                wake.request_repaint();
            });
            if let Err(error) = spawned {
                versekit_core::errors::record("channel_switch.thread", &error);
                self.busy.store(false, Ordering::SeqCst);
            }
        }
        ctx.request_repaint_after(Duration::from_secs_f64(LOOK_EVERY));
        changed
    }

    /// What to ask now, if anything.
    pub fn offer(&self) -> Option<&Offer> {
        self.offer.as_ref()
    }

    /// The player does not want to be asked about this offer again.
    pub fn dismiss(&mut self, paths: &Paths) {
        if let Some(offer) = self.offer.take() {
            self.watch.dismiss(paths, &offer);
        }
    }

    /// Follows `channel` from now on: the game folder is written. `false` when that failed.
    pub fn switch_to(&mut self, paths: &Paths, channel: &str) -> bool {
        let done = channel_watch::switch(paths, channel);
        if done {
            self.switched(channel);
        }
        done
    }

    /// For a window that looks on its own only when told (`true`), as in the checks of the overlay.
    pub fn looking_by_hand(by_hand: bool) -> ChannelSwitch {
        ChannelSwitch { by_hand, ..ChannelSwitch::default() }
    }

    /// Whether the segments stand in the head bar: at least two channels installed and one of them followed.
    pub fn switchable(&self) -> bool {
        self.look.installed.len() >= 2 && self.look.current.is_some()
    }

    /// The segments, laid out from the right, so the last channel comes first. The channel clicked, if any. While a
    /// switch to `switching` still reads its pages the segments wait: grey, and their hint says why.
    pub fn segments(&self, right: &mut Ui, scheme: &Scheme, switching: Option<&str>) -> Option<Wish> {
        if !self.switchable() {
            return None;
        }
        let mut wish = None;
        right.spacing_mut().item_spacing.x = 2.0;
        for channel in self.look.installed.iter().rev() {
            let on = self.look.current.as_deref() == Some(channel.name.as_str());
            let hint = match switching {
                Some(target) => tf("kw_kanal_wartet_h", &[("0", Arg::from(target))]),
                None if on => tf("kw_kanal_aktiv_h", &[("0", Arg::from(channel.name.as_str()))]),
                None => tf("kw_kanal_h", &[("0", Arg::from(channel.name.as_str()))]),
            };
            if segment(right, scheme, &channel.name, on, switching.is_some(), &hint) && !on {
                wish = Some(Wish::Switch(channel.name.clone()));
            }
        }
        wish
    }

    /// The question below the head bar, while there is one.
    pub fn question(&mut self, ui: &mut Ui, scheme: &Scheme, paths: &Paths) -> Option<Wish> {
        let offer = self.offer.clone()?;
        let (said, yes, yes_help) = match &offer {
            Offer::Switch(channel) => (
                tf("kw_frage_laeuft", &[("0", Arg::from(channel.as_str()))]),
                t("kw_umschalten"),
                tf("kw_umschalten_h", &[("0", Arg::from(channel.as_str()))]),
            ),
            Offer::Back => (t("kw_frage_zurueck"), t("kw_zurueck"), t("kw_zurueck_h")),
        };
        let mut wish = None;
        egui::Frame::NONE.fill(color(scheme.bar)).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|row| {
                if let Some(image) = crate::icons::image("flask-conical", scheme.accent, 14.0) {
                    row.add(image);
                }
                row.add(egui::Label::new(RichText::new(said.as_str()).strong()).wrap());
                let button = widgets::Button::new(&yes, ButtonKind::Strong, scheme);
                if row.add(button).on_hover_text(yes_help.as_str()).clicked() {
                    wish = Some(Wish::Switch(offer.target().to_string()));
                }
                let never = t("kw_nicht_fragen");
                let button = widgets::Button::new(&never, ButtonKind::Normal, scheme);
                if row.add(button).on_hover_text(t("kw_nicht_fragen_h")).clicked() {
                    self.dismiss(paths);
                }
            });
        });
        wish
    }

    /// The window that offers to put the data of a test channel into the recycle bin, once LIVE has the build that
    /// channel had. The text of what happened, and whether it is a fault.
    pub fn cleanup_window(&mut self, ctx: &egui::Context, scheme: &Scheme, paths: &Paths) -> Option<(String, bool)> {
        let (channel, build) = self.cleanup.clone()?;
        let arg = || [("0", Arg::from(channel))];
        let ((remove, keep), close) = widgets::dialog(ctx, scheme, "kanal-daten", |d| {
            widgets::heading(d, scheme, &tf("kw_daten_titel", &arg()));
            d.add(egui::Label::new(tf("kw_daten_text", &arg())).wrap());
            d.add_space(8.0);
            d.horizontal_wrapped(|row| {
                let keep = row
                    .add(widgets::Button::new(&t("kw_daten_behalten"), ButtonKind::Normal, scheme))
                    .on_hover_text(tf("kw_daten_behalten_h", &arg()))
                    .clicked();
                let remove = row
                    .add(widgets::Button::new(&t("kw_daten_weg"), ButtonKind::Strong, scheme).icon("trash-2"))
                    .on_hover_text(tf("kw_daten_weg_h", &arg()))
                    .clicked();
                (remove, keep)
            })
            .inner
        });
        if !(remove || keep || close) {
            return None;
        }
        self.cleanup = None;
        if !remove {
            channel_watch::answered_cleanup(paths, channel, &build);
            return None;
        }
        Some(match paths.discard_test_data(channel, &self.to_trash) {
            Ok(_) => {
                channel_watch::answered_cleanup(paths, channel, &build);
                (tf("s_uc_verworfen", &arg()), false)
            }
            Err(error) => {
                (tf("s_uc_verwerfen_fehler", &[("0", Arg::from(channel)), ("1", Arg::from(error.to_string()))]), true)
            }
        })
    }
}

/// One channel of the switch in the head bar; a `waiting` one takes no click and is drawn grey.
fn segment(ui: &mut Ui, scheme: &Scheme, name: &str, on: bool, waiting: bool, hint: &str) -> bool {
    let response = segment_shape(ui, scheme, name, on, waiting).on_hover_text(hint);
    !waiting && response.clicked()
}

/// The width of [`segment_shape`] with `name` on it.
pub(crate) fn segment_width(ui: &Ui, scheme: &Scheme, name: &str) -> f32 {
    let font = egui::TextStyle::Small.resolve(ui.style());
    let widest = widgets::button_label(scheme, ButtonKind::Strong, name);
    ui.painter().layout_no_wrap(widest, font, color(scheme.fg)).size().x + 12.0
}

/// One segment of a switch between a few choices, without its hint: the chosen one stands out.
pub(crate) fn segment_shape(ui: &mut Ui, scheme: &Scheme, name: &str, on: bool, waiting: bool) -> egui::Response {
    let font = egui::TextStyle::Small.resolve(ui.style());
    // The channel followed looks like a chosen strong button; the others stay quiet like unchosen tabs.
    let shown = if on { widgets::button_label(scheme, ButtonKind::Strong, name) } else { name.to_string() };
    let word = ui.painter().layout_no_wrap(shown.clone(), font.clone(), color(scheme.fg)).size();
    let size: Vec2 = vec2(word.x + 12.0, widgets::BAR_HEIGHT - 8.0);
    let sense = if waiting { Sense::hover() } else { Sense::click() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let tones = segment_colors(scheme, on, response.hovered() && !waiting);
        let opacity = if waiting { 0.45 } else { 1.0 };
        let fill = color(tones.fill).gamma_multiply(opacity);
        let text = color(tones.text).gamma_multiply(opacity);
        ui.painter().rect_filled(rect, 4.0, fill);
        let border = color(tones.border).gamma_multiply(opacity);
        ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
        let galley = ui.painter().layout_no_wrap(shown, font, text);
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, text);
    }
    widgets::focus_ring(ui, &response, scheme, 4.0.into());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, !waiting, on, name));
    let cursor = if waiting { egui::CursorIcon::Wait } else { egui::CursorIcon::PointingHand };
    response.on_hover_cursor(cursor)
}

/// Colors of a segment: the channel followed in the colors of a chosen strong button, the others as unchosen tabs.
pub fn segment_colors(scheme: &Scheme, on: bool, hovered: bool) -> widgets::ButtonColors {
    if on {
        widgets::button_colors(scheme, ButtonKind::Strong, false)
    } else {
        widgets::tab_colors(scheme, false, hovered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_channel_followed_stands_out_in_every_scheme() {
        for (n, scheme) in versekit_core::theme::schemes().iter().enumerate() {
            let on = segment_colors(scheme, true, false);
            for hovered in [false, true] {
                let off = segment_colors(scheme, false, hovered);
                assert_ne!(on.fill, off.fill, "scheme {n}: fill of the chosen channel");
                assert_ne!(on.text, off.text, "scheme {n}: text of the chosen channel");
            }
            assert_eq!(
                on,
                widgets::button_colors(scheme, ButtonKind::Strong, false),
                "scheme {n}: a chosen strong button"
            );
        }
    }

    /// The segments of the head bar drawn with each channel followed in turn: the fill of the chosen strong button is
    /// in the picture of the followed channel on its side, and moves with the choice. With `VERSEKIT_PICTURES` set the
    /// pictures are kept in that folder, to be looked at.
    #[test]
    fn the_segments_in_pictures_show_the_channel_followed() {
        use crate::test_picture::{dark_and_light, frame, keep};
        use versekit_core::channel_watch::Installed;
        let _guard = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let installed: Vec<Installed> = ["LIVE", "PTU", "TECH-PREVIEW"]
            .iter()
            .map(|n| Installed { name: n.to_string(), folder: String::new() })
            .collect();
        for scheme in dark_and_light() {
            let mut halves = Vec::new();
            for current in ["LIVE", "PTU", "TECH-PREVIEW"] {
                let mut switch = ChannelSwitch::looking_by_hand(true);
                switch.look.installed.clone_from(&installed);
                switch.look.current = Some(current.to_string());
                let ctx = egui::Context::default();
                crate::install(&ctx);
                crate::apply(&ctx, scheme);
                let size = vec2(300.0, 40.0);
                let image = frame(&ctx, scheme, size, 2.0, |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |right| {
                        switch.segments(right, scheme, None);
                    });
                });
                let fill = widgets::button_colors(scheme, ButtonKind::Strong, false).fill;
                let tone = color(fill).to_array();
                let width = image.width() as usize;
                // Columns that hold the fill of the chosen button, from the left.
                let columns: Vec<usize> = (0..width)
                    .filter(|x| (0..image.height()).any(|y| image.get_pixel(*x as u32, y).0[..3] == tone[..3]))
                    .collect();
                assert!(!columns.is_empty(), "{} {current}: the chosen channel has the strong fill", scheme.id);
                halves.push(columns[0]);
                if let Some(path) = keep(&image, &format!("kanal-{}-{current}.png", scheme.id)) {
                    eprintln!("picture: {}", path.display());
                }
            }
            assert!(
                halves[0] < halves[1] && halves[1] < halves[2],
                "{}: the fill moves with the channel: {halves:?}",
                scheme.id
            );
        }
    }
}
