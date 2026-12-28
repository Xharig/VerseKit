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

//! The tab "Touch Portal" of the page of keys: the switch of the interface (the one of the tab Stream Deck), whether
//! the Touch Portal plugin asks, and the setting up: one click puts the plugin, the icon pack and the ready made pages
//! into Touch Portal ([`versekit_core::touchportal::install`]).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Role, Ui, WidgetInfo};
use versekit_core::language::{Arg, Lang, t, tf};
use versekit_core::theme::Scheme;
use versekit_core::touchportal::{self, Failure, MainButton};

use super::{StreamDeckState, lock};
use crate::settings;
use crate::widgets::{self, ButtonKind};

/// How often the page looks again whether Touch Portal is there.
const LOOK_EVERY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(super) struct TouchPortalState {
    /// Whether Touch Portal is on this computer, and when that was looked at.
    installed: Option<(Instant, bool)>,
    /// The look under way, beside the window: it may walk the process list.
    looking: Option<std::sync::mpsc::Receiver<bool>>,
    message: Option<(String, bool)>,
}

impl StreamDeckState {
    /// For the example state of the website pictures: Touch Portal counts as installed, so the tab offers the setup.
    pub(super) fn assume_touch_portal(&mut self) {
        self.touch_portal.installed = Some((Instant::now(), true));
    }

    fn touch_portal_status(&self) -> String {
        if self.copy {
            return t("sd_s_kopie");
        }
        if !self.on {
            return t("sd_s_aus");
        }
        let report = lock(&self.report).clone();
        let mut text = if !report.reachable {
            t("sd_s_antwortet_nicht")
        } else if report.touch_portal {
            t("sd_s_verbunden")
        } else {
            t("sd_s_wartet")
        };
        if report.failures > 0 {
            text.push_str("  ·  ");
            text.push_str(&tf("sd_s_fehlversuche", &[("0", Arg::from(report.failures as usize))]));
        }
        text
    }

    /// The last answer whether Touch Portal is on this computer, `None` before the first; asked beside the window.
    fn touch_portal_there(&mut self, ctx: &egui::Context) -> Option<bool> {
        if let Some(looking) = &self.touch_portal.looking
            && let Ok(there) = looking.try_recv()
        {
            self.touch_portal.installed = Some((Instant::now(), there));
            self.touch_portal.looking = None;
        }
        let stale = self.touch_portal.installed.is_none_or(|(at, _)| at.elapsed() >= LOOK_EVERY);
        if stale
            && self.touch_portal.looking.is_none()
            && let Some(paths) = &self.paths
        {
            let (host, ctx) = (paths.host.clone(), ctx.clone());
            let (sender, receiver) = std::sync::mpsc::channel();
            versekit_core::language::spawn_with_language(move || {
                let _ = sender.send(touchportal::installed(&host));
                ctx.request_repaint();
            });
            self.touch_portal.looking = Some(receiver);
        }
        self.touch_portal.installed.map(|(_, there)| there)
    }

    /// The click on the setting up: the files of `source` into the data folder `data` of Touch Portal, the interface
    /// on, and what is left to do.
    fn set_up_touch_portal(&mut self, source: Option<PathBuf>, data: Option<&Path>) {
        let message = |key: &str, value: &str| tf(key, &[("0", Arg::from(value))]);
        let Some(source) = source else {
            let files = format!("{}, {}", touchportal::PLUGIN_FILE, touchportal::ICON_FILE);
            self.touch_portal.message = Some((message("tp_s_keine_datei", &files), false));
            return;
        };
        let Some(data) = data else {
            self.touch_portal.message = Some((t("tp_s_nie_gestartet"), false));
            return;
        };
        let german = versekit_core::language::current() == Lang::De;
        self.touch_portal.message = Some(match touchportal::install(&source, data, german) {
            Ok(done) => {
                if !self.on {
                    self.set_on(true);
                }
                let mut text = if done.pages.is_empty() {
                    t("tp_s_fertig_ohne_seiten")
                } else {
                    message("tp_s_fertig", &done.pages.join(", "))
                };
                if !done.kept.is_empty() {
                    text.push_str("\n\n");
                    text.push_str(&message("tp_s_behalten", &done.kept.join(", ")));
                }
                let main = match done.main_button {
                    MainButton::Added => Some("tp_s_main_angelegt"),
                    MainButton::NoRoom => Some("tp_s_main_voll"),
                    MainButton::Unreadable => Some("tp_s_main_unlesbar"),
                    MainButton::Untouched => None,
                };
                if let Some(key) = main {
                    text.push_str("\n\n");
                    text.push_str(&t(key));
                }
                text.push_str("\n\n");
                text.push_str(&t("tp_s_selbst"));
                (text, true)
            }
            Err(Failure::Foreign(folder)) => (message("tp_s_fremd", &folder), false),
            Err(Failure::Source(file)) => (message("tp_s_datei_kaputt", &file), false),
            Err(Failure::Write(file)) => (message("tp_s_schreiben", &file), false),
        });
    }
}

/// Draws the tab.
pub fn show_touch_portal_page(ui: &mut Ui, scheme: &Scheme, state: &mut StreamDeckState) {
    state.keep_asking(ui);
    // Nothing is called missing before the first answer.
    let there = state.touch_portal_there(ui.ctx()).unwrap_or(true);
    if let Some((text, ok)) = state.touch_portal.message.clone() {
        let (tone, icon) = if ok { (scheme.accent, "circle-check") } else { (scheme.yellow, "triangle-alert") };
        widgets::status_box(ui, scheme, tone, icon, &t("s_reiter_touchportal"), &text);
        ui.add_space(6.0);
    }
    let group = t("tp_s_gruppe");
    let copy = state.copy;
    let windows = cfg!(windows);
    let mut switched = None;
    let mut set_up = false;
    let mut website = false;
    settings::settings_page_capped(ui, scheme, "touchportal", &[(group.as_str(), 4)], &mut |ui, _, r| match r {
        0 => {
            let name = t("sd_s_an");
            settings::setting_row(ui, scheme, &name, &t("tp_s_an_h"), false, |row| {
                let mut on = state.on;
                let switch = row.add_enabled(!copy, widgets::Toggle::new(&mut on, scheme));
                let enabled = switch.enabled();
                switch.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, &name));
                if switch.changed() {
                    switched = Some(on);
                }
            });
        }
        1 => {
            let status = state.touch_portal_status();
            settings::setting_row(ui, scheme, &t("sd_s_status"), "", false, |row| {
                row.add(egui::Label::new(status.as_str()).wrap());
            });
        }
        2 if windows && !there => {
            settings::setting_row(ui, scheme, &t("tp_s_fehlt"), &t("tp_s_fehlt_h"), false, |row| {
                let word = t("tp_s_webseite");
                let button = widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("external-link");
                website = row.add(button).clicked();
            });
        }
        2 => {
            settings::setting_row(ui, scheme, &t("tp_s_einrichten"), &t("tp_s_einrichten_h"), false, |row| {
                let word = t("tp_s_einrichten_knopf");
                let reason = if !windows { Some(t("tp_s_nur_windows")) } else { copy.then(|| t("sd_s_kopie")) };
                let button =
                    widgets::Button::new(&word, ButtonKind::Strong, scheme).icon("plug-zap").blocked(reason.as_deref());
                set_up = row.add(button).clicked() && reason.is_none();
            });
        }
        _ => {
            // What is needed stands in the row itself, not only behind the symbol `info`.
            settings::setting_row(ui, scheme, &t("tp_s_braucht"), "", false, |row| {
                row.add(egui::Label::new(t("tp_s_braucht_text")).wrap());
            });
        }
    });
    if let Some(on) = switched {
        state.set_on(on);
    }
    if set_up {
        let data = state.paths.as_ref().and_then(|paths| touchportal::data_folder(&paths.host));
        state.set_up_touch_portal(touchportal::shipped_folder(), data.as_deref());
    }
    if website {
        versekit_core::browser::open_in_browser(touchportal::WEBSITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    use super::super::Report;

    fn asked(report: Report) -> StreamDeckState {
        StreamDeckState { on: true, report: Arc::new(Mutex::new(report)), ..StreamDeckState::default() }
    }

    #[test]
    fn the_status_means_the_plugin_of_touch_portal_and_the_other_tab_its_own() {
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let deck = asked(Report { reachable: true, connected: true, ..Report::default() });
        assert_eq!(deck.touch_portal_status(), t("sd_s_wartet"), "the Stream Deck asking is not Touch Portal");
        assert_eq!(deck.status_text(), t("sd_s_verbunden"));
        let portal = asked(Report { reachable: true, touch_portal: true, ..Report::default() });
        assert_eq!(portal.touch_portal_status(), t("sd_s_verbunden"));
        assert_eq!(portal.status_text(), t("sd_s_wartet"));
        assert_eq!(StreamDeckState::default().touch_portal_status(), t("sd_s_aus"));
    }

    #[test]
    fn setting_up_without_the_files_or_a_started_touch_portal_does_nothing_and_says_why() {
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        let dir = versekit_core::testdir::Dir::new("tp-reiter");
        let mut state = StreamDeckState::default();
        for (source, data) in [
            (None, Some(dir.path())),
            (Some(dir.path().to_path_buf()), None),
            (Some(dir.path().to_path_buf()), Some(dir.path())),
        ] {
            state.set_up_touch_portal(source, data);
            let (text, ok) = state.touch_portal.message.clone().expect("a message");
            assert!(!ok && !state.on, "{text}");
        }
        assert_eq!(std::fs::read_dir(dir.path()).expect("folder").count(), 0, "nothing written");
    }

    #[test]
    fn the_tab_shows_the_button_with_touch_portal_and_the_website_without() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable as _;
        if !cfg!(windows) {
            return;
        }
        let _language = crate::language_lock();
        versekit_core::language::set_thread_language(versekit_core::language::Choice::De);
        for (there, shown, hidden) in
            [(true, "tp_s_einrichten_knopf", "tp_s_webseite"), (false, "tp_s_webseite", "tp_s_einrichten_knopf")]
        {
            let mut state = StreamDeckState::default();
            state.touch_portal.installed = Some((Instant::now(), there));
            let scheme = versekit_core::theme::by_id("original").expect("scheme exists");
            let mut harness = Harness::builder()
                .with_size(egui::vec2(1000.0, 700.0))
                .with_context_setup(crate::install)
                .build_ui_state(
                    move |ui, state: &mut StreamDeckState| show_touch_portal_page(ui, scheme, state),
                    state,
                );
            harness.run_steps(3);
            assert!(harness.query_by_label(&t(shown)).is_some(), "{there}: {shown}");
            assert!(harness.query_by_label(&t(hidden)).is_none(), "{there}: {hidden}");
            assert!(harness.query_by_label(&t("tp_s_braucht_text")).is_some(), "{there}: the hint");
        }
    }
}
