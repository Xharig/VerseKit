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

//! The one note that asks for a star on GitHub (`versekit_core::star_hint`): a small card in the lower right
//! corner, no dialog, so the page stays usable. It waits while the assistant, a backup or another note is open,
//! and it counts as shown when it is drawn the first time.

use versekit_core::language::t;
use versekit_core::star_hint;
use versekit_core::theme::Scheme;

use super::SamplePage;
use crate::widgets::{self, ButtonKind};

/// Widest the card gets.
const WIDTH: f32 = 340.0;

impl SamplePage {
    /// Takes the note when it is due (the main window asks at its start); true when there is one.
    pub fn open_star_hint(&mut self) -> bool {
        let Some(store) = &self.store else { return false };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |passed| i64::try_from(passed.as_secs()).unwrap_or(0));
        self.star_hint = star_hint::due_late(&store.paths, now);
        self.star_hint
    }

    /// Draws the card above the window (nothing without a due note).
    pub(super) fn show_star_hint(&mut self, ctx: &egui::Context, scheme: &Scheme) {
        if !self.star_hint
            || self.setup_open()
            || self.backup_open()
            || self.first_backup_hint_open()
            || self.crash_hint_open()
            || self.usage_question_open()
            || self.retired_notice_open()
        {
            return;
        }
        // Once: written down as soon as the player sees it, whatever is clicked or not.
        if !self.star_told {
            self.star_told = true;
            if let Some(store) = &self.store {
                star_hint::shown_late(&store.paths);
            }
        }
        let (open, never) = egui::Area::new(egui::Id::unique("stern-hinweis"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -16.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(WIDTH);
                widgets::card(ui, scheme, |ui| {
                    ui.add(egui::Label::new(t("s_stern_text")).wrap());
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        let open = ui
                            .add(widgets::Button::new(&t("s_stern_knopf"), ButtonKind::Strong, scheme).icon("star"))
                            .clicked();
                        let never =
                            ui.add(widgets::Button::new(&t("s_stern_weg"), ButtonKind::Normal, scheme)).clicked();
                        (open, never)
                    })
                    .inner
                })
                .inner
            })
            .inner;
        if open {
            self.open_star_page();
            self.star_hint = false;
        }
        if never {
            // The switch of the settings follows; stored with the other settings at the end of the frame.
            self.star_on = false;
            self.star_hint = false;
        }
    }

    /// Opens the page of the project; a test only notes it.
    fn open_star_page(&mut self) {
        #[cfg(test)]
        {
            self.folders_opened.push(star_hint::ADDRESS.to_string());
        }
        #[cfg(not(test))]
        {
            versekit_core::browser::open_in_browser(star_hint::ADDRESS);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use egui::Pos2;
    use versekit_core::jsonio::Value;
    use versekit_core::language;
    use versekit_core::paths::Paths;

    use super::super::controls::tests::Bench;
    use super::super::real_data::{folder, host_apart};
    use super::*;

    fn shows(texts: &[(String, Pos2)], part: &str) -> bool {
        texts.iter().any(|(text, _)| text.contains(part))
    }

    /// A data folder whose clock started long ago, and the page on it.
    fn due_page(name: &str) -> (std::path::PathBuf, SamplePage) {
        let dir = folder(name);
        assert!(Paths::new(host_apart(&dir)).set_setting(star_hint::SINCE, Value::int(1_000_000)));
        let page = page_on(&dir);
        (dir, page)
    }

    fn page_on(dir: &Path) -> SamplePage {
        versekit_core::theme::set_current("original");
        language::set_thread_language(language::Choice::De);
        SamplePage::with_settings(Paths::new(host_apart(dir)))
    }

    #[test]
    fn the_card_is_shown_once_and_its_button_leads_to_the_project() {
        let _language = crate::language_lock();
        let (dir, mut page) = due_page("stern-knopf");
        assert!(page.open_star_hint());
        let mut bench = Bench::new(page);
        let texts = bench.settle();
        assert!(shows(&texts, &language::t("s_stern_weg")), "{texts:?}");
        // Seen is used up, even without a click (written by the thread of the late writes).
        versekit_core::late_write::finish(std::time::Duration::from_secs(10));
        assert!(!page_on(&dir).open_star_hint(), "once");
        bench.click(&language::t("s_stern_knopf"));
        assert_eq!(bench.page.folders_opened, [star_hint::ADDRESS]);
        assert!(!shows(&bench.settle(), &language::t("s_stern_weg")), "gone");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn never_again_switches_it_off_in_the_settings() {
        let _language = crate::language_lock();
        let (dir, mut page) = due_page("stern-nie");
        assert!(page.open_star_hint());
        let mut bench = Bench::new(page);
        bench.click(&language::t("s_stern_weg"));
        assert!(!bench.page.star_on && !bench.page.star_hint);
        assert!(bench.page.folders_opened.is_empty());
        let values = bench.page.setting_values();
        assert!(values.iter().any(|(key, value)| *key == star_hint::SETTING && *value == Value::Bool(false)));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_card_waits_for_the_assistant_and_the_switch_keeps_it_away() {
        let _language = crate::language_lock();
        let (dir, mut page) = due_page("stern-warten");
        page.open_setup();
        assert!(page.open_star_hint());
        let mut bench = Bench::new(page);
        assert!(!shows(&bench.settle(), &language::t("s_stern_weg")), "not beside the assistant");
        assert!(page_on(&dir).open_star_hint(), "not used up while it waits");
        assert!(Paths::new(host_apart(&dir)).set_setting(star_hint::SETTING, Value::Bool(false)));
        assert!(!page_on(&dir).open_star_hint(), "switched off");
        assert!(!SamplePage::preview().open_star_hint(), "no data, no note");
        let _ = std::fs::remove_dir_all(dir);
    }
}
