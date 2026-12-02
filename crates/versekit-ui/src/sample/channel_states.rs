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

//! The game channels at the foot of the page „Installation & Pfade“ (`pages._channel_states` of 4.12): one
//! bubble per installation that is found, with the state of its `user.cfg`. Real data only.

use std::time::Duration;

use egui::{RichText, Ui};
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::Paths;
use versekit_core::theme::Scheme;
use versekit_core::usercfg::{self, Status};

use crate::color;
use crate::widgets::{self, ButtonKind};

/// How long a look at the files holds (the page is only drawn now and then, the files change rarely).
const LOOK_SECONDS: f64 = 2.0;

/// Where the data of a test channel go when they are discarded: the recycle bin of the system.
type ToTrash = fn(&str) -> std::io::Result<()>;

/// The channels with the state of their `user.cfg`, looked at now and then.
pub(super) struct ChannelStates {
    /// The time of the last look; `None` before the first.
    looked_at: Option<f64>,
    /// (channel, state), in the order of the channels.
    list: Vec<(String, Status)>,
    /// The test channels with data of their own, and the one the game folder follows now.
    test_data: Vec<&'static str>,
    following: Option<&'static str>,
    /// The test channel whose data the question asks to discard.
    asked: Option<&'static str>,
    /// What the last discarding said (text, is it a fault).
    said: Option<(String, bool)>,
    to_trash: ToTrash,
}

impl Default for ChannelStates {
    fn default() -> Self {
        ChannelStates {
            looked_at: None,
            list: Vec::new(),
            test_data: Vec::new(),
            following: None,
            asked: None,
            said: None,
            to_trash: versekit_core::trash::to_trash,
        }
    }
}

impl ChannelStates {
    fn look(&mut self, paths: &Paths, now: f64) {
        if self.looked_at.is_some_and(|at| now - at < LOOK_SECONDS) {
            return;
        }
        self.looked_at = Some(now);
        self.test_data = paths.test_channels_with_data();
        self.following = paths.test_channel();
        self.list = paths
            .installed_channels()
            .into_iter()
            .map(|(name, folder, _)| {
                let status = usercfg::status(&folder);
                (name, status)
            })
            .collect();
    }

    /// The text of the state, and the tone of its bubble: found and complete in the accent, a missing line or
    /// file in gold, no installation in grey.
    fn word(status: Status, scheme: &Scheme) -> (String, versekit_core::theme::Color) {
        match status {
            Status::Ok => (t("s_uc_ok"), scheme.accent),
            Status::NoLanguage => (t("s_uc_ohne_sprache"), scheme.gold),
            Status::NoFile => (t("s_uc_ohne_datei"), scheme.gold),
            Status::NoInstall => (t("s_uc_keine"), scheme.sub),
        }
    }

    /// The inside of the card, below its group title: a line of explanation and a line for each channel in the size
    /// of the rest of the page, one below the other (a row of them would run out of a narrow window). Without
    /// `paths` (the sample) nothing is looked at and the list stays as it is.
    pub(super) fn rows(&mut self, ui: &mut Ui, scheme: &Scheme, paths: Option<&Paths>) {
        if let Some(paths) = paths {
            let now = ui.input(|i| i.time);
            self.look(paths, now);
            ui.ctx().request_repaint_after(Duration::from_secs_f64(LOOK_SECONDS));
        }
        ui.add(egui::Label::new(RichText::new(t("s_uc_kanaele_h")).small().color(color(scheme.sub))).wrap());
        ui.add_space(6.0);
        if self.list.is_empty() {
            ui.add(egui::Label::new(RichText::new(t("s_uc_keine_kanaele")).color(color(scheme.sub))).wrap());
            return;
        }
        for (name, status) in &self.list {
            let (word, tone) = Self::word(*status, scheme);
            ui.add(egui::Label::new(RichText::new(format!("{name}: {word}")).color(color(tone))).wrap());
            ui.add_space(4.0);
        }
        if let Some(paths) = paths {
            self.test_data_rows(ui, scheme, paths);
        }
    }

    /// The data of the test channels apart from those of LIVE: a line for each channel that has some, a button that
    /// puts them into the recycle bin after a question, and what came of it.
    fn test_data_rows(&mut self, ui: &mut Ui, scheme: &Scheme, paths: &Paths) {
        for channel in self.test_data.clone() {
            let key = if self.following == Some(channel) { "s_uc_testdaten_aktiv" } else { "s_uc_testdaten" };
            let line = tf(key, &[("0", Arg::from(channel))]);
            ui.add(egui::Label::new(RichText::new(line).color(color(scheme.gold))).wrap());
            let label = tf("s_uc_testdaten_verwerfen", &[("0", Arg::from(channel))]);
            let button = widgets::Button::new(&label, ButtonKind::Normal, scheme).icon("trash-2");
            if ui.add(button).on_hover_text(tf("s_uc_testdaten_verwerfen_h", &[("0", Arg::from(channel))])).clicked() {
                self.asked = Some(channel);
            }
            ui.add_space(4.0);
        }
        if let Some((text, fault)) = &self.said {
            let shade = if *fault { scheme.red_text() } else { scheme.accent };
            ui.add(egui::Label::new(RichText::new(text.as_str()).color(color(shade))).wrap());
        }
        self.question(ui, scheme, paths);
    }

    /// The question before the data of a test channel go to the recycle bin.
    fn question(&mut self, ui: &mut Ui, scheme: &Scheme, paths: &Paths) {
        let Some(channel) = self.asked else { return };
        let arg = || [("0", Arg::from(channel))];
        let ((yes, no), close) = widgets::dialog(ui.ctx(), scheme, "testdaten-verwerfen", |d| {
            widgets::heading(d, scheme, &tf("s_uc_verwerfen_frage", &arg()));
            d.add(egui::Label::new(tf("s_uc_verwerfen_text", &arg())).wrap());
            d.add_space(8.0);
            d.horizontal(|row| {
                let no = row.add(widgets::Button::new(&t("e_nein"), ButtonKind::Normal, scheme)).clicked();
                let yes = row.add(widgets::Button::new(&t("e_ja"), ButtonKind::Strong, scheme)).clicked();
                (yes, no)
            })
            .inner
        });
        if no || close {
            self.asked = None;
            return;
        }
        if !yes {
            return;
        }
        self.asked = None;
        self.said = Some(match paths.discard_test_data(channel, &self.to_trash) {
            Ok(_) => (tf("s_uc_verworfen", &arg()), false),
            Err(error) => {
                (tf("s_uc_verwerfen_fehler", &[("0", Arg::from(channel)), ("1", Arg::from(error.to_string()))]), true)
            }
        });
        self.looked_at = None;
    }

    /// With another way to the recycle bin (tests).
    #[cfg(test)]
    fn with_trash(to_trash: ToTrash) -> ChannelStates {
        ChannelStates { to_trash, ..ChannelStates::default() }
    }

    /// The block alone in a card of its own, with its group title.
    #[cfg(test)]
    pub(super) fn show(&mut self, ui: &mut Ui, scheme: &Scheme, paths: &Paths) {
        widgets::card(ui, scheme, |ui| {
            ui.set_min_width(ui.available_width());
            crate::settings::setting_group(ui, scheme, &t("s_uc_kanaele"));
            self.rows(ui, scheme, Some(paths));
        });
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use versekit_core::language;
    use versekit_core::paths::Host;
    use versekit_core::pypath::Flavor;
    use versekit_core::theme;

    use super::*;

    /// A user with the game folder `<root>/StarCitizen/<channel>`; each channel is (name, Data.p4k there, user.cfg).
    fn world(name: &str, channels: &[(&str, bool, Option<&str>)]) -> (String, Paths) {
        let root = std::env::temp_dir()
            .join(format!("versekit-channelstates-{name}-{}", versekit_core::testdir::run_tag()))
            .to_string_lossy()
            .replace('\\', "/");
        let _ = fs::remove_dir_all(&root);
        for (channel, p4k, cfg) in channels {
            let folder = format!("{root}/StarCitizen/{channel}");
            fs::create_dir_all(&folder).unwrap();
            if *p4k {
                fs::write(format!("{folder}/Data.p4k"), "").unwrap();
            }
            if let Some(cfg) = cfg {
                fs::write(format!("{folder}/user.cfg"), cfg).unwrap();
            }
        }
        let first = format!("{root}/StarCitizen/{}", channels[0].0);
        let data = format!("{root}/data");
        fs::create_dir_all(&data).unwrap();
        let vars = [("HOME", root.as_str()), ("VERSEKIT_HOME", data.as_str()), ("SC_INSTALL_DIR", first.as_str())];
        let paths = Paths::new(Host::new(Flavor::Posix, &vars, &root));
        (root, paths)
    }

    /// The texts a frame draws.
    fn drawn(states: &mut ChannelStates, paths: &Paths, time: f64) -> Vec<String> {
        drawn_frames(states, paths, time, 1)
    }

    /// The texts the last of `frames` frames draws (a dialog shows from its second frame on).
    fn drawn_frames(states: &mut ChannelStates, paths: &Paths, time: f64, frames: usize) -> Vec<String> {
        fn collect(shape: &egui::Shape, into: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => into.push(text.galley.text().to_string()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, into)),
                _ => {}
            }
        }
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let scheme = theme::by_id("original").expect("original");
        let input = egui::RawInput { time: Some(time), ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| states.show(ui, scheme, paths));
        for _ in 1..frames {
            output.textures_delta.clear();
            let input = egui::RawInput { time: Some(time), ..Default::default() };
            output = ctx.run_ui(input, |ui| states.show(ui, scheme, paths));
        }
        output.textures_delta.clear();
        let mut texts = Vec::new();
        output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut texts));
        texts
    }

    #[test]
    fn each_channel_gets_a_bubble_with_the_state_of_its_user_cfg_and_a_look_holds_for_a_while() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let mut worlds = vec![
            ("LIVE", true, Some("g_language = german_(germany)\n")),
            ("HOTFIX", true, Some("sys_MaxFPS = 60\n")),
            ("PTU", true, None),
        ];
        let mut bubbles = vec![("LIVE", "s_uc_ok"), ("HOTFIX", "s_uc_ohne_sprache"), ("PTU", "s_uc_ohne_datei")];
        // The channel under the terms of confidentiality is known to the test build only.
        if versekit_core::edition::IS_TEST_BUILD {
            worlds.push(("EPTU", false, None));
            bubbles.push(("EPTU", "s_uc_keine"));
        }
        let (root, paths) = world("blasen", &worlds);
        let mut states = ChannelStates::default();
        let texts = drawn(&mut states, &paths, 10.0);
        for (channel, key) in bubbles {
            let bubble = format!("{channel}: {}", t(key));
            assert!(texts.contains(&bubble), "{bubble}: {texts:?}");
        }
        // The title stands as written, as the group titles of the cards above.
        let title = t("s_uc_kanaele");
        assert!(texts.contains(&title) && texts.contains(&t("s_uc_kanaele_h")), "{texts:?}");
        // The order of the channels is the one of the game.
        let at = |channel: &str| texts.iter().position(|text| text.starts_with(channel)).unwrap();
        assert!(at("LIVE") < at("HOTFIX") && at("HOTFIX") < at("PTU"));
        if versekit_core::edition::IS_TEST_BUILD {
            assert!(at("PTU") < at("EPTU"));
        }
        // A file changed a moment later is not looked at yet; after the time it is.
        fs::write(format!("{root}/StarCitizen/HOTFIX/user.cfg"), "g_language = english\n").unwrap();
        let texts = drawn(&mut states, &paths, 10.5);
        assert!(texts.contains(&format!("HOTFIX: {}", t("s_uc_ohne_sprache"))), "{texts:?}");
        let texts = drawn(&mut states, &paths, 13.0);
        assert!(texts.contains(&format!("HOTFIX: {}", t("s_uc_ok"))), "{texts:?}");
        let _ = fs::remove_dir_all(root);
    }

    /// The recycle bin of the tests: a folder beside the one handed to it.
    fn bin(folder: &str) -> std::io::Result<()> {
        fs::rename(folder, format!("{folder}.papierkorb"))
    }

    #[test]
    fn the_own_data_of_a_test_channel_are_named_and_offered_to_discard_after_a_question() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let (root, paths) = world("testdaten", &[("PTU", true, None), ("LIVE", true, None)]);
        fs::write(format!("{root}/StarCitizen/PTU/Game.log"), "start\n").unwrap();
        assert_eq!(paths.test_channel(), Some("PTU"));
        let mut states = ChannelStates::with_trash(bin);
        let texts = drawn(&mut states, &paths, 1.0);
        assert!(!texts.iter().any(|text| text.contains("PTU-Daten")), "nothing written yet: {texts:?}");
        // A session of PTU wrote something: the line and the button come.
        fs::write(paths.app_file("lagerjournal.json"), "[]").unwrap();
        let texts = drawn(&mut states, &paths, 5.0);
        assert!(texts.contains(&"PTU: eigene Daten, gerade in Gebrauch".to_string()), "{texts:?}");
        assert!(texts.contains(&"PTU-Daten verwerfen".to_string()), "{texts:?}");
        // The question before anything moves.
        states.asked = Some("PTU");
        let texts = drawn_frames(&mut states, &paths, 5.5, 2);
        assert!(texts.contains(&"PTU-Daten verwerfen?".to_string()), "{texts:?}");
        assert!(fs::exists(paths.app_file("lagerjournal.json")).unwrap(), "a question alone moves nothing");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn without_any_channel_the_block_says_so() {
        let _language = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        let (root, paths) = world("leer", &[("LIVE", true, None)]);
        // The game folder goes: no channel is left.
        fs::remove_dir_all(format!("{root}/StarCitizen")).unwrap();
        let mut states = ChannelStates::default();
        let texts = drawn(&mut states, &paths, 1.0);
        assert!(texts.contains(&t("s_uc_keine_kanaele")), "{texts:?}");
        let _ = fs::remove_dir_all(root);
    }
}
