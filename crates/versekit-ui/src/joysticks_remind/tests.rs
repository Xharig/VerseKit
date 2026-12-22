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

use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use versekit_core::language::{Choice, set_thread_language};
use versekit_core::paths::Host;
use versekit_core::pypath::Flavor;

use super::*;

fn world(name: &str) -> (String, Paths) {
    let home = std::env::temp_dir().join(format!("versekit-remind-{}-{name}", versekit_core::testdir::run_tag()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("folder");
    let home = home.to_string_lossy().replace('\\', "/");
    let vars = [("VERSEKIT_HOME", home.as_str()), ("HOME", home.as_str())];
    let paths = Paths::new(Host::new(Flavor::native(), &vars, &home));
    (home, paths)
}

fn notice() -> Notice {
    Notice { lost: 3, changed: 2, channel: "LIVE".into(), mark: "one".into() }
}

/// Clicks the button labelled `word` in the window; gives the answer.
fn answered(paths: &Paths, word: &str) -> Option<Answer> {
    let mut reminder = Reminder::default();
    reminder.ask(notice());
    let paths = paths.working_copy();
    let mut harness = Harness::builder()
        .with_size(vec2(700.0, 600.0))
        .with_context_setup(crate::install)
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .build_ui_state(
            move |ui, answer: &mut Option<Answer>| {
                let scheme = versekit_core::theme::current();
                if let Some(given) = reminder.show(ui.ctx(), scheme, &paths) {
                    *answer = Some(given);
                }
            },
            None,
        );
    harness.run_steps(2);
    harness.get_by_label(word).click();
    harness.run_steps(2);
    *harness.state()
}

#[test]
fn each_button_answers_and_the_archive_counts_as_told_while_only_one_switches_off() {
    let _language = crate::language_lock();
    set_thread_language(Choice::De);
    for (key, expected, on) in [
        ("s_be_ansehen", Answer::Look, true),
        ("s_be_spaeter", Answer::Close, true),
        ("s_be_nicht_mehr", Answer::Off, false),
    ] {
        let (home, paths) = world(key);
        assert!(memory::untold(&paths, "LIVE", "one"));
        assert_eq!(answered(&paths, &t(key)), Some(expected), "{key}");
        assert!(!memory::untold(&paths, "LIVE", "one"), "{key}: told once");
        assert_eq!(paths.setting_bool(SETTING, true), on, "{key}");
        let _ = std::fs::remove_dir_all(home);
    }
    set_thread_language(Choice::Auto);
}

#[test]
fn switched_off_the_look_says_nothing() {
    let (home, paths) = world("off");
    paths.set_setting(SETTING, versekit_core::jsonio::Value::Bool(false));
    assert_eq!(look(&paths), None);
    let _ = std::fs::remove_dir_all(home);
}
