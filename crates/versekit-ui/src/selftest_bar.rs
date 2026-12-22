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

//! The bar of the self-test after a patch (`versekit_core::selftest`): which list stands out and why, until the
//! player puts it away. Without findings there is nothing.

use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::selftest::{self, Report};
use versekit_core::theme::Scheme;

use crate::settings::{self, UpdateChoice, UpdateTexts};

/// How often the file of the findings is looked at, in seconds: the test runs behind the build of the catalog.
const EVERY: f64 = 5.0;
/// The most findings the bar writes out.
const SHOWN: usize = 4;

/// The findings shown and when the file was looked at last.
#[derive(Default)]
pub struct State {
    report: Option<Report>,
    looked: Option<f64>,
}

impl State {
    /// Reads the findings when it is time to.
    pub fn follow(&mut self, paths: &Paths, now: f64) {
        if self.looked.is_none_or(|before| now - before >= EVERY) {
            self.looked = Some(now);
            // Reads only the files written since the last look.
            selftest::watch(paths);
            self.report = selftest::notice(paths);
        }
    }

    /// The bar, where there are findings. Whether the player wants to report them.
    pub fn show(&mut self, ui: &mut egui::Ui, scheme: &Scheme, paths: &Paths) -> bool {
        let Some(report) = &self.report else { return false };
        let title = match report.build.as_str() {
            "" => t("s_stest_titel_dateien"),
            build => tf("s_stest_titel", &[("build", Arg::from(build))]),
        };
        let mut lines = vec![title];
        lines.extend(report.lines.iter().take(SHOWN).cloned());
        if report.lines.len() > SHOWN {
            lines.push(tf("s_stest_weitere", &[("zahl", Arg::from(report.lines.len() - SHOWN))]));
        }
        let message = lines.join("\n");
        let (report_word, seen_word) = (t("s_stest_melden"), t("s_stest_gesehen"));
        let texts = UpdateTexts {
            message: &message,
            update: &report_word,
            news: &seen_word,
            update_blocked: None,
            urgent: true,
        };
        let choice = settings::selftest_bar(ui, scheme, &texts);
        ui.add_space(4.0);
        match choice {
            Some(UpdateChoice::Update) => true,
            Some(UpdateChoice::News) => {
                selftest::seen(paths);
                self.report = None;
                false
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use versekit_core::envvars::ENV_HOME;
    use versekit_core::paths::Host;
    use versekit_core::pypath::Flavor;

    use super::*;

    /// The bar says which list and why, at a narrow and a wide window in both languages, and nothing without findings.
    #[test]
    fn the_bar_names_the_list_and_stays_away_without_findings() {
        use versekit_core::language::{Choice, set_thread_language};
        let _language = crate::language_lock();
        let dir = std::env::temp_dir().join(format!("versekit-selbsttestleiste-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::native(), &[(ENV_HOME, root.as_str())], &root));
        let scheme = versekit_core::theme::by_id("original").expect("scheme");
        let painted = |state: &mut State, width: f32| {
            let ctx = egui::Context::default();
            crate::install(&ctx);
            crate::apply(&ctx, scheme);
            let mut texts = Vec::new();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.0))),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    state.show(ui, scheme, &paths);
                });
                output.textures_delta.clear();
                texts = output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) => {
                            let right = text.pos.x + text.galley.rect.max.x;
                            assert!(!text.galley.elided && right <= width, "{:?} is cut", text.galley.text());
                            Some(text.galley.text().to_string())
                        }
                        _ => None,
                    })
                    .collect();
            }
            texts.join("\n")
        };
        for choice in [Choice::De, Choice::En] {
            set_thread_language(choice);
            let mut state = State::default();
            state.follow(&paths, 0.0);
            assert_eq!(painted(&mut state, 600.0), "", "no findings, no bar");
            let line = selftest::Finding::Fewer { list: "schiffe.ships".into(), now: 3, before: 300 }.text();
            state.report = Some(Report { build: "4.11".into(), lines: vec![line.clone()] });
            for width in [360.0, 1200.0] {
                let shown = painted(&mut state, width);
                for part in [line.as_str(), "4.11", &t("s_stest_melden"), &t("s_stest_gesehen")] {
                    assert!(shown.contains(part), "{choice:?} {width}: {part:?} missing in {shown:?}");
                }
            }
        }
        set_thread_language(Choice::De);
        let _ = std::fs::remove_dir_all(dir);
    }
}
