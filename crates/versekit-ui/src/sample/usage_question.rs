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

//! The one question whether the daily usage report may go out (`versekit_core::usage`): a window with what is
//! counted and two buttons of the same size, "Ja, zählen" and "Nein", none of them preselected. Until it is
//! answered nothing is counted and nothing is sent. It is asked once: a new installation at its first start, an
//! installation that had the report on before 5.11 once after the update; whoever had it off is not asked. The
//! answer is kept (`usage::answer`) and changes later only in the settings.
//!
//! The window waits while the assistant, a backup or a note of the start is open. Esc and a click beside it do
//! not answer: the question stays until a button is pressed.

use versekit_core::language::t;
use versekit_core::theme::Scheme;
use versekit_core::usage;

use super::SamplePage;
use crate::widgets::{self, ButtonKind};

impl SamplePage {
    /// Takes the question when it is due (the main window asks at its start); true when there is one. Only for
    /// the player's own data.
    pub fn open_usage_question(&mut self) -> bool {
        let Some(store) = &self.store else { return false };
        self.usage_question = usage::needs_question(&store.paths);
        self.usage_question
    }

    /// Is the question waiting or open?
    pub fn usage_question_open(&self) -> bool {
        self.usage_question
    }

    /// Draws the question above the window (nothing without one, nothing while another window of the start is
    /// open).
    pub(super) fn show_usage_question(&mut self, ctx: &egui::Context, scheme: &Scheme) {
        if !self.usage_question
            || self.setup_open()
            || self.backup_open()
            || self.first_backup_hint_open()
            || self.crash_hint_open()
        {
            return;
        }
        let (answer, _close) = widgets::dialog(ctx, scheme, "nutzung-frage", |ui| {
            widgets::heading(ui, scheme, &t("s_nutzung_frage_titel"));
            ui.add(egui::Label::new(t("s_nutzung_frage_text")).wrap());
            ui.add_space(4.0);
            ui.add(egui::Label::new(egui::RichText::new(t("s_nutzung_frage_fuss")).small()).wrap());
            ui.add_space(8.0);
            // Both the same size and the same kind: no answer is made to look like the expected one.
            ui.columns(2, |columns| {
                let yes = columns[0]
                    .add(widgets::Button::new(&t("s_nutzung_frage_ja"), ButtonKind::Normal, scheme).wide())
                    .clicked();
                let no = columns[1]
                    .add(widgets::Button::new(&t("s_nutzung_frage_nein"), ButtonKind::Normal, scheme).wide())
                    .clicked();
                match (yes, no) {
                    (true, _) => Some(true),
                    (_, true) => Some(false),
                    _ => None,
                }
            })
        });
        let Some(agreed) = answer else { return };
        self.usage_question = false;
        self.usage_asked = true;
        self.usage_on = agreed;
        if let Some(store) = &self.store {
            usage::answer(&store.paths, agreed);
        }
        if agreed {
            // The counting of the open window starts now, not at the next start.
            self.count_window_again();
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

    fn page_on(dir: &Path) -> SamplePage {
        versekit_core::theme::set_current("original");
        language::set_thread_language(language::Choice::De);
        SamplePage::with_settings(Paths::new(host_apart(dir)))
    }

    fn paths_of(dir: &Path) -> Paths {
        Paths::new(host_apart(dir))
    }

    /// A data folder with the given old settings, and the page on it with the question taken as the start does.
    fn start(name: &str, old: &[(&str, Value)]) -> (std::path::PathBuf, SamplePage, bool) {
        let dir = folder(name);
        for (key, value) in old {
            assert!(paths_of(&dir).set_setting(key, value.clone()));
        }
        let mut page = page_on(&dir);
        let asked = page.open_usage_question();
        (dir, page, asked)
    }

    #[test]
    fn a_new_installation_asks_once_with_two_buttons_of_one_size_and_keeps_the_answer() {
        let _language = crate::language_lock();
        let (dir, page, asked) = start("nutzung-frage-neu", &[]);
        assert!(asked && !usage::enabled(&paths_of(&dir)), "nothing is on before the answer");
        let mut bench = Bench::new(page);
        let texts = bench.settle();
        for key in ["s_nutzung_frage_titel", "s_nutzung_frage_ja", "s_nutzung_frage_nein", "s_nutzung_frage_fuss"] {
            assert!(shows(&texts, &language::t(key)), "{key}: {texts:?}");
        }
        assert!(shows(&texts, "IP"), "the text says what happens with the IP address");
        assert!(!usage::enabled(&paths_of(&dir)), "no answer, no agreement");
        bench.click(&language::t("s_nutzung_frage_ja"));
        assert!(usage::enabled(&paths_of(&dir)) && !usage::needs_question(&paths_of(&dir)));
        assert!(bench.page.usage_on && !bench.page.usage_question_open());
        assert!(!shows(&bench.settle(), &language::t("s_nutzung_frage_ja")), "gone");
        // Never again: a later start on the same data does not ask.
        assert!(!page_on(&dir).open_usage_question());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Without a window: the two buttons of the question have the same size and stand in one line, in both
    /// languages and for the smallest window.
    #[test]
    fn the_two_buttons_are_equal_in_size_and_on_one_line_in_both_languages() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable as _;
        let _language = crate::language_lock();
        for choice in [language::Choice::De, language::Choice::En] {
            let (dir, page, asked) = start("nutzung-frage-gleich", &[]);
            assert!(asked);
            language::set_thread_language(choice);
            let mut harness = Harness::builder()
                .with_size(egui::vec2(900.0, 700.0))
                .with_context_setup(crate::install)
                .with_accessibility_check(false)
                .allow_missing_glyphs()
                .build_ui_state(
                    |ui, page: &mut SamplePage| {
                        let _ = page.show(ui);
                    },
                    page,
                );
            harness.run_steps(4);
            let yes = harness.get_by_label(&language::t("s_nutzung_frage_ja")).rect();
            let no = harness.get_by_label(&language::t("s_nutzung_frage_nein")).rect();
            assert!((yes.width() - no.width()).abs() < 0.5, "{choice:?}: same width {yes:?} {no:?}");
            assert!((yes.height() - no.height()).abs() < 0.5, "{choice:?}: same height {yes:?} {no:?}");
            assert!((yes.center().y - no.center().y).abs() < 0.5, "{choice:?}: one line {yes:?} {no:?}");
            assert!(yes.width() > 40.0, "{choice:?}: a real button {yes:?}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn no_is_kept_too_and_is_not_asked_again() {
        let _language = crate::language_lock();
        let (dir, page, asked) = start("nutzung-frage-nein", &[]);
        assert!(asked);
        let mut bench = Bench::new(page);
        bench.click(&language::t("s_nutzung_frage_nein"));
        let paths = paths_of(&dir);
        assert!(!usage::enabled(&paths) && !usage::needs_question(&paths));
        assert!(paths.setting_bool(usage::ASKED_SETTING, false), "the answer is marked as given");
        assert!(!bench.page.usage_on && !bench.page.usage_question_open());
        assert!(!page_on(&dir).open_usage_question(), "asked once");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_update_of_a_player_who_had_it_on_asks_once_and_one_who_had_it_off_is_not_asked() {
        let _language = crate::language_lock();
        // 5.10 with the switch on, as the settings page stored it.
        let (dir, page, asked) = start("nutzung-frage-alt-an", &[(usage::SETTING, Value::Bool(true))]);
        assert!(asked && !usage::enabled(&paths_of(&dir)) && !page.usage_on, "on before is no agreement");
        let _ = std::fs::remove_dir_all(dir);
        // 5.10 with the switch off: stays off, no question.
        let (dir, page, asked) = start("nutzung-frage-alt-aus", &[(usage::SETTING, Value::Bool(false))]);
        assert!(!asked && !page.usage_question_open() && !usage::enabled(&paths_of(&dir)));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn nothing_is_shown_without_the_question_and_it_waits_for_the_assistant() {
        let _language = crate::language_lock();
        let (dir, page, asked) = start("nutzung-frage-keine", &[(usage::SETTING, Value::Bool(false))]);
        assert!(!asked);
        let mut bench = Bench::new(page);
        assert!(!shows(&bench.settle(), &language::t("s_nutzung_frage_ja")));
        let _ = std::fs::remove_dir_all(dir);
        let (dir, mut page, _) = start("nutzung-frage-warten", &[]);
        page.open_setup();
        let mut bench = Bench::new(page);
        assert!(!shows(&bench.settle(), &language::t("s_nutzung_frage_ja")), "not beside the assistant");
        assert!(page_on(&dir).open_usage_question(), "still due while it waits");
        assert!(!SamplePage::preview().open_usage_question(), "no data, no question");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn switching_it_on_in_the_settings_is_an_agreement_and_off_stays_off() {
        let _language = crate::language_lock();
        let (dir, mut page, _) = start("nutzung-frage-schalter", &[(usage::SETTING, Value::Bool(false))]);
        page.save_changes();
        page.usage_on = true;
        page.save_changes();
        assert!(usage::enabled(&paths_of(&dir)), "the switch is the agreement");
        page.usage_on = false;
        page.save_changes();
        assert!(!usage::enabled(&paths_of(&dir)));
        assert!(!usage::needs_question(&paths_of(&dir)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
