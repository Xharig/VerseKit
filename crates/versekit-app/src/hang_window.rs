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

//! The window of the question about a VerseKit that does not answer (`--haenger-frage`): a second start or the
//! overlay (`versekit_overlay::hang_choice`) starts this file once more with the texts of the question, and the
//! exit code is the answer. The window is the centred question of the program with two buttons labelled in the
//! language of the program, not a message box of the system with the words of the language of Windows. Esc, the
//! close button and a click beside the window answer "wait", which ends nothing.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use versekit_overlay::hang_choice::{RESTART_CODE, SWITCH};

use versekit_core::{font_size, language, theme, writeguard};

/// The first size of the window, in points.
const SIZE: [f32; 2] = [520.0, 380.0];

/// The four texts of the question.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Question {
    title: String,
    text: String,
    wait: String,
    restart: String,
}

impl Question {
    /// The question from the four arguments after the switch; `None` when the switch or a text is missing.
    fn from_args(args: &[String]) -> Option<Question> {
        let at = args.iter().position(|a| a == SWITCH)?;
        let [title, text, wait, restart] = args.get(at + 1..at + 5)? else { return None };
        Some(Question { title: title.clone(), text: text.clone(), wait: wait.clone(), restart: restart.clone() })
    }
}

struct Window {
    question: Question,
    /// Set when the player chose to end the old one and start anew.
    restart: Arc<AtomicBool>,
    /// The title bar of the system, dark or light with the scheme.
    title_bar: versekit_ui::window_look::TitleBar,
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let scheme = theme::current();
        self.title_bar.follow(ui.ctx(), scheme);
        egui::Frame::NONE.fill(versekit_ui::color(scheme.bg)).show(ui, |ui| ui.set_min_size(ui.available_size()));
        let Question { title, text, wait, restart } = &self.question;
        let answer = versekit_ui::widgets::question_dialog_labelled(
            ui.ctx(),
            scheme,
            "haenger",
            title,
            text,
            true,
            wait,
            restart,
            None,
        );
        if let Some(yes) = answer {
            self.restart.store(yes, Ordering::SeqCst);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// The window as it opens: above the others (the game may be in front), with the class every window carries.
pub(crate) fn viewport(title: &str) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title(title)
        .with_app_id(versekit_core::paths::WM_CLASS)
        .with_inner_size(SIZE)
        .with_min_inner_size([360.0, 260.0])
        .with_always_on_top()
}

/// The exit code for an answer.
fn exit_code(restart: bool) -> i32 {
    if restart { RESTART_CODE } else { 0 }
}

/// Shows the question given after the switch in `args` and returns the exit code of the program: [`RESTART_CODE`]
/// for "end and start anew", 0 for everything else. The look (scheme, size of the text) comes from the settings of
/// the data of the run, read without writing.
pub fn run(args: &[String]) -> i32 {
    let Some(question) = Question::from_args(args) else { return 0 };
    let Some(paths) = crate::run_paths(crate::data_folder(args)) else { return 0 };
    writeguard::deny(true);
    writeguard::allow_under(crate::data_folder(args));
    let data = paths.settings();
    theme::set_current(theme::choice_of(&data).id);
    language::set_language(language::choice_of(&data));
    let points = font_size::font_points(&data, &paths.host);
    let restart = Arc::new(AtomicBool::new(false));
    let shared = Arc::clone(&restart);
    let options = crate::main_window::native_options(viewport(&question.title));
    let _ = versekit_ui::renderer::run_native(
        "versekit-haenger-frage",
        options,
        versekit_ui::renderer::Look::Opaque,
        Box::new(move |cc| {
            versekit_ui::install(&cc.egui_ctx);
            versekit_ui::apply(&cc.egui_ctx, theme::current());
            versekit_ui::apply_size(&cc.egui_ctx, points);
            Ok(Box::new(Window { question, restart: shared, title_bar: Default::default() }))
        }),
    );
    exit_code(restart.load(Ordering::SeqCst))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_string()).collect()
    }

    #[test]
    fn the_question_is_read_from_the_four_arguments_after_the_switch() {
        let question = Question::from_args(&args(&[SWITCH, "Titel", "Text", "Warten", "Neu", "--daten", "C:/k"]));
        assert_eq!(
            question,
            Some(Question { title: "Titel".into(), text: "Text".into(), wait: "Warten".into(), restart: "Neu".into() })
        );
        assert_eq!(Question::from_args(&args(&[SWITCH, "Titel", "Text", "Warten"])), None, "a text missing");
        assert_eq!(Question::from_args(&args(&["--hauptfenster"])), None, "no switch");
    }

    #[test]
    fn only_the_restart_answer_gives_the_restart_code() {
        assert_eq!(exit_code(true), RESTART_CODE);
        assert_eq!(exit_code(false), 0);
        use versekit_overlay::hang_choice::{Choice, choice_of_exit};
        assert_eq!(choice_of_exit(Some(exit_code(true))), Choice::Restart);
        assert_eq!(choice_of_exit(Some(exit_code(false))), Choice::Wait);
    }

    #[test]
    fn the_window_carries_the_class_of_the_program_and_stays_above_the_game() {
        let viewport = viewport("Titel");
        assert_eq!(viewport.app_id.as_deref(), Some("Versekit"));
        assert_eq!(viewport.window_level, Some(egui::WindowLevel::AlwaysOnTop));
    }
}
