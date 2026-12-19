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

//! The one note for a player who used the feature that pressed a key by itself (`versekit_core::retired`): a small
//! card in the lower right corner, no dialog, so the page stays usable. It waits while the assistant, a backup or
//! another note is open, and it counts as shown when it is drawn the first time.

use versekit_core::language::t;
use versekit_core::retired;
use versekit_core::theme::Scheme;

use super::SamplePage;
use crate::widgets::{self, ButtonKind};

/// Widest the card gets.
const WIDTH: f32 = 360.0;

impl SamplePage {
    /// Takes away what the removed feature left on this computer (the main window asks at its start) and takes the
    /// note when it is due; true when there is one.
    pub fn open_retired_notice(&mut self) -> bool {
        let Some(store) = &self.store else { return false };
        retired::clean_up(&store.paths);
        self.retired_notice = retired::notice_due(&store.paths);
        self.retired_notice
    }

    /// Is the note on the screen (or waiting for its turn)?
    pub(super) fn retired_notice_open(&self) -> bool {
        self.retired_notice
    }

    /// Draws the card above the window (nothing without a due note).
    pub(super) fn show_retired_notice(&mut self, ctx: &egui::Context, scheme: &Scheme) {
        if !self.retired_notice
            || self.setup_open()
            || self.backup_open()
            || self.first_backup_hint_open()
            || self.crash_hint_open()
            || self.usage_question_open()
        {
            return;
        }
        // Once: written down as soon as the player sees it, whatever is clicked or not.
        if !self.retired_told {
            self.retired_told = true;
            if let Some(store) = &self.store {
                retired::notice_shown(&store.paths);
            }
        }
        let ok = egui::Area::new(egui::Id::unique("hinweis-entfernt"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -16.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(WIDTH);
                widgets::card(ui, scheme, |ui| {
                    ui.add(egui::Label::new(t("s_entfernt_tastenautomatik")).wrap());
                    ui.add_space(8.0);
                    ui.add(widgets::Button::new(&t("e_ok"), ButtonKind::Strong, scheme)).clicked()
                })
                .inner
            })
            .inner;
        if ok {
            self.retired_notice = false;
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

    #[test]
    fn a_player_who_used_it_gets_the_note_once_and_its_settings_are_gone() {
        let _language = crate::language_lock();
        let dir = folder("entfernt-hinweis");
        let paths = Paths::new(host_apart(&dir));
        assert!(paths.set_setting("anti_afk_sekunden", Value::int(200)));
        let mut page = page_on(&dir);
        assert!(page.open_retired_notice());
        let mut bench = Bench::new(page);
        let note = language::t("s_entfernt_tastenautomatik");
        assert!(shows(&bench.settle(), &note), "the note stands there");
        assert!(Paths::new(host_apart(&dir)).setting("anti_afk_sekunden").is_none(), "its setting is gone");
        assert!(!page_on(&dir).open_retired_notice(), "once");
        bench.click(&language::t("e_ok"));
        assert!(!shows(&bench.settle(), &note), "gone after OK");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_player_who_never_used_it_sees_nothing() {
        let _language = crate::language_lock();
        let dir = folder("entfernt-nie");
        let mut page = page_on(&dir);
        assert!(!page.open_retired_notice());
        let mut bench = Bench::new(page);
        assert!(!shows(&bench.settle(), &language::t("s_entfernt_tastenautomatik")));
        assert!(!SamplePage::preview().open_retired_notice(), "no data, no note");
        let _ = std::fs::remove_dir_all(dir);
    }
}
