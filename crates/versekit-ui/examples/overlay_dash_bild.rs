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

//! Pictures of the tab "Dashboard" of the overlay as it ships, the small tiles without names: a narrow and a wide
//! window, and a low one whose tiles roll, in German or English.
//!
//! `cargo run -p versekit-ui --example overlay_dash_bild -- <folder> [en]`
//!
//! The window is for the pictures only and has to run on an own desktop (`tools/eigener_desktop.py`), never on
//! the screen of whoever works. Nothing is read from or written to the data of the program.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{ColorImage, vec2};
use versekit_core::language::{self, Choice, t};
use versekit_core::overlay::{BarSide, Message, Rows, Shown};
use versekit_core::theme;
use versekit_ui::overlay::{DashTile, Dashboard, Pane, Parts, View};

/// Frames a picture gets to settle before it is taken.
const SETTLE: u32 = 14;

/// One picture: the window and the name of the file.
struct Plan {
    window: egui::Vec2,
    name: String,
}

struct Shots {
    board: Dashboard,
    plan: Vec<Plan>,
    index: usize,
    frames: u32,
    asked: bool,
    folder: PathBuf,
    send: Sender<std::sync::Arc<ColorImage>>,
    receive: Receiver<std::sync::Arc<ColorImage>>,
}

impl eframe::App for Shots {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let Some(plan) = self.plan.get(self.index) else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let scheme = theme::by_id(theme::DEFAULT).expect("scheme");
        let (rows, status) = (Rows::default(), Message::Plain(t("tm_status_liest")));
        let tabs = [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other];
        let view = View {
            scheme,
            shown: Shown::Open,
            rows: &rows,
            contracts: &[],
            contracts_max: 10,
            behind: Default::default(),
            bounty_line: true,
            hidden: None,
            cooldowns: &[],
            refinery: &[],
            bank: &[],
            launcher: false,
            status: &status,
            location: None,
            shard: None,
            shard_hint: None,
            signature: None,
            demand: None,
            update: None,
            update_days: None,
            zone: None,
            channel: None,
            report_line: None,
            game: true,
            locked: false,
            bar: BarSide::Top,
            anchored: (false, false),
            opacity: 1.0,
            extras: &[],
            menu: true,
            drag_under_buttons: false,
            hangar: None,
            hints_outside: false,
            parts: Parts::only(Pane::Dashboard),
            tabs: Some(&tabs),
            tab: Pane::Dashboard,
            dashboard: Some(&self.board),
            telemetry: None,
            compass: None,
            compass_inside: false,
        };
        let out = versekit_ui::overlay::show(ui, &view);
        self.frames += 1;
        if self.frames == 1 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(plan.window));
        }
        if self.frames >= SETTLE && !self.asked {
            self.asked = true;
            println!("{}: lacks {:?}", plan.name, out.dashboard_need);
            let send = self.send.clone();
            let wake = ctx.clone();
            ctx.request_screenshot(move |image| {
                let _ = send.send(image);
                wake.request_repaint();
            });
        }
        if let Ok(image) = self.receive.try_recv() {
            let path = self.folder.join(format!("{}.png", plan.name));
            if let Err(error) = image::save_buffer(
                &path,
                image.as_raw(),
                image.resolution()[0] as u32,
                image.resolution()[1] as u32,
                image::ColorType::Rgba8,
            ) {
                eprintln!("{}: {error}", path.display());
            }
            self.index += 1;
            self.frames = 0;
            self.asked = false;
        }
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("folder for the pictures"));
    let english = args.next().is_some_and(|word| word == "en");
    std::fs::create_dir_all(&folder).expect("folder");
    theme::set_current(theme::DEFAULT);
    let choice = if english { Choice::En } else { Choice::De };
    language::set_language(choice);
    let lang = if english { "en" } else { "de" };
    let plan = [("schmal", 264.0, 420.0), ("breit", 560.0, 300.0), ("niedrig", 300.0, 220.0)]
        .into_iter()
        .map(|(what, w, h)| Plan { window: vec2(w, h), name: format!("PRUEFBILD-overlay-dash-{what}-{lang}") })
        .collect();
    let tiles = [
        ("konto", "wallet", "27,3M"),
        ("gesundheit", "heart-pulse", "100 %"),
        ("sauerstoff", "gauge", "100 %"),
        ("hunger", "utensils", "98 %"),
        ("durst", "glass-water", "97 %"),
        ("koerpertemperatur", "thermometer", "36,5 °C"),
        ("puls", "activity", "60 bpm"),
        ("schwerkraft", "weight", "1,00 g"),
        ("druck", "gauge", "0,00 atm"),
        ("rausch", "wine", "0"),
        ("aussentemperatur", "thermometer-sun", "-0,0 °C"),
        ("strahlung", "radiation", "0,00"),
        ("atemluft", "wind", "Nein"),
    ]
    .into_iter()
    .map(|(key, icon, value)| DashTile {
        row: None,
        icon,
        name: t(&format!("tm_w_{key}")),
        value: value.into(),
        gauge: None,
        lamps: None,
        whole: None,
        text: false,
    })
    .chain(
        [
            // The board of lamps: quiet, and with a small one on and every kind of warning.
            ("warn_tafel", [1u8; 10], t("tm_warn_tafel_ruhig")),
            (
                "warn_tafel",
                [1, 4, 1, 1, 2, 2, 3, 5, 6, 1],
                versekit_core::language::tf("tm_warn_tafel_an", &[("0", 4i64.into())]),
            ),
        ]
        .into_iter()
        .map(|(key, lamps, value)| DashTile {
            row: None,
            icon: "triangle-alert",
            name: t(&format!("tm_w_{key}")),
            value,
            gauge: None,
            lamps: Some(lamps),
            whole: None,
            text: false,
        }),
    )
    .collect();
    let board = Dashboard {
        presets: vec![(0, t("tm_preset_generell")), (1, t("tm_preset_flug")), (2, "FPS".into())],
        chosen: 1,
        tiles,
        waiting: None,
        names: false,
        rows: false,
    };
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("overlay_dash_bild").with_inner_size(vec2(560.0, 470.0)),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    eframe::run_native(
        "versekit-overlay-dash-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            versekit_ui::apply(&cc.egui_ctx, theme::by_id(theme::DEFAULT).expect("scheme"));
            Ok(Box::new(Shots { board, plan, index: 0, frames: 0, asked: false, folder, send, receive }))
        }),
    )
}
