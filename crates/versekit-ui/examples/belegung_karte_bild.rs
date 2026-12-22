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

//! A picture of the card "Carry over missing bindings" on made-up bindings, in German or English.
//!
//! `cargo run -p versekit-ui --example belegung_karte_bild -- <folder> [en] [open] [narrow] [quiet]`
//!
//! `open` unfolds the lines that cannot go in, `narrow` draws the card in a narrow window, `quiet` is the card
//! where only another channel has something. The window is for the picture only and has to run on an own desktop
//! (`tools/eigener_desktop.py`), never on the screen of whoever works. Nothing is read from or written to the data
//! of the program.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{ColorImage, vec2};
use versekit_core::controls::{self, Profile};
use versekit_core::joysticks_carry::{Held, Origin, Source, diff};
use versekit_core::language::{self, Choice, Lang};
use versekit_core::theme;
use versekit_ui::joysticks_carry::CarryState;
use versekit_ui::joysticks_list::Names;
use versekit_ui::widgets;

/// Frames the picture gets to settle before it is taken.
const SETTLE: u32 = 16;

const PROFILE: &str = r#"<ActionMaps>
  <actionmap name="seat_general" UILabel="@ui_CGGeneral">
    <action name="v_toggle_all_doors" UILabel="@ui_CIDoors" keyboard=" "/>
    <action name="v_toggle_all_portlocks" UILabel="@ui_CIPorts" keyboard=" "/>
    <action name="v_eject" UILabel="@ui_CIEject" keyboard=" "/>
    <action name="v_wave" UILabel="@ui_CIWave" keyboard=" "/>
  </actionmap>
  <actionmap name="spaceship_general" UILabel="@ui_CGShip">
    <action name="v_self_destruct" UILabel="@ui_CIBoom" keyboard=" "/>
  </actionmap>
</ActionMaps>"#;

fn held(action: &str, group: &str, lines: &[&str]) -> Held {
    Held {
        action: action.into(),
        group: group.into(),
        lines: lines.iter().map(|l| (*l).to_string()).collect(),
        ..Held::default()
    }
}

fn names(profile: &Profile, german: bool) -> Names {
    let text = |key: &str| {
        let (de, en) = match key {
            "ui_CIDoors" => ("Türen umschalten", "Toggle doors"),
            "ui_CIPorts" => ("Landeklemmen umschalten", "Toggle port locks"),
            "ui_CIEject" => ("Auswerfen", "Eject"),
            "ui_CIWave" => ("Winken", "Wave"),
            "ui_CIBoom" => ("Selbstzerstörung", "Self destruct"),
            "ui_CGGeneral" => ("Allgemein", "General"),
            "ui_CGShip" => ("Schiff", "Ship"),
            _ => return None,
        };
        Some(if german { de } else { en }.to_string())
    };
    Names::fixed(profile.clone(), controls::build_labels(profile, &text), controls::build_group_labels(profile, &text))
}

fn state(quiet_card: bool) -> CarryState {
    let profile = Profile::from_xml(PROFILE).expect("profile");
    let target = vec![
        held("v_toggle_all_doors", "seat_general", &["kb1_rctrl+np_1"]),
        held("v_self_destruct", "spaceship_general", &["kb1_rctrl+8"]),
        held("v_wave", "seat_general", &["js2_button3"]),
    ];
    let kept = vec![
        held("v_toggle_all_doors", "spaceship_general", &["kb1_period", "js2_button10"]),
        held("v_toggle_all_portlocks", "spaceship_general", &["kb1_rctrl+np_1"]),
        held("v_toggle_all_portlocks", "vehicle_general", &["kb1_lalt+f3"]),
        held("v_eject", "spaceship_general", &["kb1_rctrl+8"]),
        held("v_dropped", "spaceship_general", &["kb1_x"]),
        held("v_wave", "spaceship_general", &["js1_button3"]),
    ];
    let (origin, own, channel) = if quiet_card {
        (Origin::Channel, false, "PTU")
    } else {
        (Origin::Remembered("10.12.2026".into()), true, "LIVE")
    };
    let source = Source {
        channel: channel.into(),
        origin,
        own,
        gaps: diff(&kept, &target, &profile),
        target: target.into(),
        deck: Vec::new(),
    };
    CarryState::with_sources(vec![source])
}

struct Shot {
    state: CarryState,
    names: Names,
    frames: u32,
    asked: bool,
    done: bool,
    quiet: Option<String>,
    path: PathBuf,
    send: Sender<std::sync::Arc<ColorImage>>,
    receive: Receiver<std::sync::Arc<ColorImage>>,
}

impl eframe::App for Shot {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.done {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let scheme = theme::by_id(theme::DEFAULT).expect("scheme");
        egui::CentralPanel::default_margins().show(ui, |ui| {
            widgets::card(ui, scheme, |ui| {
                ui.set_min_width(ui.available_width());
                versekit_ui::joysticks_carry::picture(
                    ui,
                    scheme,
                    &mut self.state,
                    Some(&self.names),
                    self.quiet.as_deref(),
                );
            });
        });
        self.frames += 1;
        if self.frames >= SETTLE && !self.asked {
            self.asked = true;
            let send = self.send.clone();
            let wake = ctx.clone();
            ctx.request_screenshot(move |image| {
                let _ = send.send(image);
                wake.request_repaint();
            });
        }
        if let Ok(image) = self.receive.try_recv() {
            match image::save_buffer(
                &self.path,
                image.as_raw(),
                image.resolution()[0] as u32,
                image.resolution()[1] as u32,
                image::ColorType::Rgba8,
            ) {
                Ok(()) => println!("{}", self.path.display()),
                Err(error) => eprintln!("{}: {error}", self.path.display()),
            }
            self.done = true;
        }
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("folder for the picture"));
    let rest: Vec<String> = args.collect();
    let has = |word: &str| rest.iter().any(|w| w == word);
    let (english, open, narrow, quiet_card, game_runs) =
        (has("en"), has("open"), has("narrow"), has("quiet"), has("running"));
    std::fs::create_dir_all(&folder).expect("folder");
    theme::set_current(theme::DEFAULT);
    let choice = if english { Choice::En } else { Choice::De };
    language::set_language(choice);
    let profile = Profile::from_xml(PROFILE).expect("profile");
    let names = names(&profile, !english);
    let mut state = state(quiet_card);
    if open {
        state.unfold();
    }
    let lang = if english { "en" } else { "de" };
    let what = format!(
        "{}{}{}{}",
        if quiet_card { "ruhig" } else { "karte" },
        if open { "-offen" } else { "" },
        if narrow { "-schmal" } else { "" },
        if game_runs { "-spiel" } else { "" }
    );
    let path = folder.join(format!("PRUEFBILD-belegung-{what}-{lang}.png"));
    let quiet = game_runs.then(|| match language::current() {
        Lang::De => "Das Spiel läuft. Schließe es, dann kannst du übernehmen.".to_string(),
        Lang::En => "The game is running. Close it, then you can carry over.".to_string(),
    });
    let (send, receive) = channel();
    let size = if narrow { vec2(420.0, 760.0) } else { vec2(860.0, if open { 760.0 } else { 520.0 }) };
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("belegung_karte_bild").with_inner_size(size),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    eframe::run_native(
        "versekit-belegung-karte-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            versekit_ui::apply(&cc.egui_ctx, theme::by_id(theme::DEFAULT).expect("scheme"));
            Ok(Box::new(Shot { state, names, frames: 0, asked: false, done: false, quiet, path, send, receive }))
        }),
    )
}
