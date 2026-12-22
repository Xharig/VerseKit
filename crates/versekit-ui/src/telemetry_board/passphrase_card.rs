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

//! The card of the telemetry passphrase (`versekit_core::telemetry::passphrase`): where the game shows it, a covered
//! field to paste it into, the buttons to paste and delete, and which one counts right now.
//!
//! The field never holds the stored passphrase: a pasted text is stored at once and the field is empty again.

use std::time::{Duration, Instant};

use egui::{RichText, Ui};
use versekit_core::basetool::secrets::{SecretStore, SystemSecrets};
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::telemetry::passphrase::{self, Passphrase, Source};
use versekit_core::telemetry::remote;
use versekit_core::theme::Scheme;

use crate::color;
use crate::settings::CONTROL_WIDTH;
use crate::widgets::{self, ButtonKind};

/// How often the source in use is looked up again: the game can write a new one at any time.
const LOOK_AGAIN: Duration = Duration::from_secs(2);

/// The state of the card.
#[derive(Default)]
pub(super) struct PassphraseCard {
    /// What is typed or pasted into the field, until it is stored.
    typed: String,
    /// The pasted one as stored; `None` outer: not looked up yet.
    stored: Option<Option<Passphrase>>,
    /// The source in use and when it was looked up.
    source: Option<(Instant, Option<Source>)>,
    /// The address of the game computer as typed; `None`: not looked up yet.
    address: Option<String>,
    /// The last thing said: the text and whether it is bad news.
    said: Option<(String, bool)>,
    /// A store of its own instead of the system's, for the tests.
    #[cfg(test)]
    pub(super) store: Option<std::sync::Arc<versekit_core::basetool::secrets::MemorySecrets>>,
}

/// What a click asks for.
enum Wish {
    Save,
    Delete,
}

impl PassphraseCard {
    fn with_store<T>(&self, paths: &Paths, work: impl FnOnce(&dyn SecretStore) -> T) -> T {
        #[cfg(test)]
        if let Some(store) = &self.store {
            return work(store.as_ref());
        }
        work(&SystemSecrets::from_host(&paths.host))
    }

    /// `paths`: the program on its own data; the sample page stores and reads nothing. `refused`: the sentence of a
    /// refusal, where the page does not say it above.
    pub(super) fn show(&mut self, ui: &mut Ui, scheme: &Scheme, paths: Option<&Paths>, refused: Option<&str>) {
        let copy = paths.is_some_and(versekit_core::testmode::on_copy);
        self.look(paths);
        crate::settings::setting_group(ui, scheme, &t("tm_kennwort_titel"));
        let mut wish = None;
        widgets::card(ui, scheme, |ui| {
            ui.set_width(ui.available_width());
            if let Some(text) = refused {
                ui.add(egui::Label::new(RichText::new(text).color(color(scheme.red_text()))).wrap());
            }
            widgets::hint(ui, scheme, &t("tm_kennwort_wo"));
            if copy {
                widgets::hint(ui, scheme, &t("tm_kennwort_kopie"));
                return;
            }
            self.address_field(ui, scheme, paths);
            let stored = matches!(self.stored, Some(Some(_)));
            ui.horizontal_wrapped(|row| {
                let hint = t(if stored { "tm_kennwort_feld_gespeichert" } else { "tm_kennwort_feld" });
                let field = widgets::text_field(&mut self.typed, &hint, scheme)
                    .password(true)
                    .char_limit(512)
                    .desired_width(CONTROL_WIDTH.min(row.available_width()));
                let field = row.add(field);
                let spoken = t("tm_kennwort_titel");
                row.ctx().accesskit_node_builder(field.id, |node| node.set_label(spoken.as_str()));
                let pasted =
                    field.changed() && row.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))));
                let entered = field.lost_focus() && row.input(|i| i.key_pressed(egui::Key::Enter));
                if (pasted || entered) && !self.typed.trim().is_empty() {
                    wish = Some(Wish::Save);
                }
                let word = t("tm_kennwort_einfuegen");
                let button = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("clipboard-paste");
                if row.add(button).on_hover_text(t("tm_kennwort_einfuegen_h")).clicked() {
                    // The window answers with a paste into the field that has the focus.
                    self.typed.clear();
                    field.request_focus();
                    row.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                }
                let word = t("tm_kennwort_loeschen");
                let none = t("tm_kennwort_keins_gespeichert");
                let button = widgets::Button::new(&word, ButtonKind::Danger, scheme)
                    .icon("trash-2")
                    .blocked((!stored).then_some(none.as_str()));
                if row.add(button).on_hover_text(t("tm_kennwort_loeschen_h")).clicked() && stored {
                    wish = Some(Wish::Delete);
                }
            });
            let source = self.source.and_then(|(_, source)| source);
            widgets::hint(ui, scheme, &t(source_key(source)));
            if let Some((text, bad)) = &self.said {
                let tint = if *bad { scheme.red_text() } else { scheme.sub };
                ui.add(egui::Label::new(RichText::new(text).color(color(tint))).wrap());
            }
        });
        match wish {
            Some(Wish::Save) => self.save(paths),
            Some(Wish::Delete) => self.delete(paths),
            None => {}
        }
        ui.add_space(crate::layout::GAP);
    }

    /// The field for the address of the game computer; it is stored when the field is left.
    fn address_field(&mut self, ui: &mut Ui, scheme: &Scheme, paths: Option<&Paths>) {
        let typed = self
            .address
            .get_or_insert_with(|| paths.and_then(|paths| paths.setting(remote::SETTING)).unwrap_or_default());
        let title = t("tm_adresse_titel");
        ui.add(egui::Label::new(RichText::new(title.as_str()).color(color(scheme.fg))).wrap());
        let empty = t("tm_adresse_feld");
        let width = CONTROL_WIDTH.min(ui.available_width());
        let field = widgets::text_field(typed, &empty, scheme).char_limit(260).desired_width(width);
        let field = ui.add(field);
        ui.ctx().accesskit_node_builder(field.id, |node| node.set_label(title.as_str()));
        if field.lost_focus()
            && let Some(paths) = paths
        {
            *typed = typed.trim().to_string();
            paths.set_setting(remote::SETTING, versekit_core::jsonio::Value::str(typed.as_str()));
            remote::changed();
            self.source = None;
        }
        if !address_fits(typed) {
            ui.add(egui::Label::new(RichText::new(t("tm_adresse_ungueltig")).color(color(scheme.red_text()))).wrap());
        }
        widgets::hint(ui, scheme, &t("tm_adresse_h"));
    }

    fn look(&mut self, paths: Option<&Paths>) {
        let Some(paths) = paths else { return };
        if self.stored.is_none() {
            self.stored = Some(self.with_store(paths, |store| passphrase::load(paths, store)));
        }
        if self.source.is_none_or(|(at, _)| at.elapsed() >= LOOK_AGAIN) {
            let pasted = self.stored.as_ref().and_then(Option::as_ref);
            let elsewhere = paths.setting(remote::SETTING).is_some();
            let source = if elsewhere {
                pasted.map(|_| Source::Pasted)
            } else {
                passphrase::choose(paths, None, pasted).map(|(_, source)| source)
            };
            self.source = Some((Instant::now(), source));
        }
    }

    fn save(&mut self, paths: Option<&Paths>) {
        let found = Passphrase::pasted(&self.typed);
        self.typed.clear();
        let Some(found) = found else {
            self.said = Some((t("tm_kennwort_ungueltig"), true));
            return;
        };
        let saved = match paths {
            Some(paths) => self.with_store(paths, |store| passphrase::save(paths, store, &found)),
            None => Ok(()),
        };
        self.said = Some(match saved {
            Ok(()) => {
                self.stored = Some(Some(found));
                self.source = paths.is_none().then(|| (Instant::now(), Some(Source::Pasted)));
                (t("tm_kennwort_gespeichert"), false)
            }
            Err(error) => (tf("tm_kennwort_fehler", &[("0", Arg::from(error.code))]), true),
        });
    }

    fn delete(&mut self, paths: Option<&Paths>) {
        let deleted = match paths {
            Some(paths) => self.with_store(paths, |store| passphrase::forget(paths, store)),
            None => Ok(()),
        };
        self.stored = Some(None);
        self.source = None;
        self.said = Some(match deleted {
            Ok(()) => (t("tm_kennwort_entfernt"), false),
            Err(error) => (tf("tm_kennwort_fehler", &[("0", Arg::from(error.code))]), true),
        });
    }
}

/// Whether the typed address can be used: empty, a name, or a number of the home network.
fn address_fits(typed: &str) -> bool {
    typed.trim().is_empty()
        || remote::split(typed)
            .is_some_and(|(host, _)| host.parse().is_ok_and(remote::home_network) || !is_number(host))
}

fn is_number(host: &str) -> bool {
    host.parse::<std::net::IpAddr>().is_ok()
}

fn source_key(source: Option<Source>) -> &'static str {
    match source {
        Some(Source::Pasted) => "tm_kennwort_gilt_eingefuegt",
        Some(Source::Profile) => "tm_kennwort_gilt_profil",
        Some(Source::UserCfg) => "tm_kennwort_gilt_usercfg",
        None => "tm_kennwort_gilt_keins",
    }
}
