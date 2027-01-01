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

//! A picture of the overlay with the tabs, the dot with the count at the tab of the hints and the waiting dashboard
//! (dimmed tiles, no line over them), 498 px wide, in German or English.
//!
//! `cargo run -p versekit-ui --example overlay_reiter_bild -- <folder> [en] [tab] [points]`
//!
//! `tab` shows the tab of the hints instead of the dashboard. The window is for the picture only and has to run on an
//! own desktop (`tools/eigener_desktop.py`), never on the screen of whoever works. Nothing is read from or written to
//! the data of the program.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{ColorImage, vec2};
use versekit_core::language::{self, Choice, Phrase, t};
use versekit_core::overlay::{BarSide, Message, Row, Rows, Shown};
use versekit_core::theme;
use versekit_ui::overlay::{DashTile, Dashboard, Pane, Parts, View};

/// Frames the picture gets to settle before it is taken.
const SETTLE: u32 = 14;

struct Shot {
    board: Dashboard,
    rows: Rows,
    shown: Pane,
    frames: u32,
    asked: bool,
    done: bool,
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
        let status = Message::Plain(t("tm_status_wartet"));
        let tabs = [Pane::Blueprints, Pane::Contracts, Pane::Dashboard, Pane::Logs, Pane::Other];
        let view = View {
            scheme,
            shown: Shown::Open,
            rows: &self.rows,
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
            parts: Parts::only(self.shown),
            tabs: Some(&tabs),
            tab: self.shown,
            dashboard: Some(&self.board),
            telemetry: None,
            compass: None,
            compass_inside: false,
        };
        versekit_ui::overlay::show(ui, &view);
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
    let english = rest.iter().any(|word| word == "en");
    let hints_tab = rest.iter().any(|word| word == "tab");
    // The size of the writing in points over `klein`; `normal` without a number.
    let points = rest.iter().find_map(|word| word.parse().ok()).unwrap_or(1);
    std::fs::create_dir_all(&folder).expect("folder");
    theme::set_current(theme::DEFAULT);
    let choice = if english { Choice::En } else { Choice::De };
    language::set_language(choice);
    let lang = if english { "en" } else { "de" };
    let what = if hints_tab { "hinweise" } else { "dashboard" };
    let tiles =
        [("gesundheit", "heart-pulse"), ("sauerstoff", "gauge"), ("hunger", "utensils"), ("durst", "glass-water")]
            .into_iter()
            .map(|(key, icon)| DashTile {
                row: None,
                icon,
                name: t(&format!("tm_w_{key}")),
                value: "–".into(),
                gauge: None,
                lamps: None,
                whole: None,
                text: false,
            })
            .collect();
    let board = Dashboard {
        presets: vec![(0, t("tm_preset_generell")), (1, t("tm_preset_flug"))],
        chosen: 0,
        tiles,
        // The telemetry has not come: the tiles stand dimmed, no line over them.
        waiting: Some(String::new()),
        names: false,
        rows: false,
    };
    let mut rows = Rows::default();
    rows.push(Row::Hint { text: Message::Plain("Die Datei wurde neu gelesen".into()), contract: None }, 9);
    rows.push(Row::Hint { text: Phrase::new("tm_status_dienst_aus_hinweis").into(), contract: None }, 9);
    rows.push(Row::Hint { text: Phrase::new("tm_status_spiel_aus_hinweis").into(), contract: None }, 9);
    rows.push(Row::Hint { text: Phrase::new("tm_status_kennwort_falsch_hinweis").into(), contract: None }, 9);
    let shown = if hints_tab {
        rows.mark_seen();
        Pane::Logs
    } else {
        Pane::Dashboard
    };
    let path = folder.join(format!("PRUEFBILD-overlay-reiter-{what}-{lang}-stufe{points}.png"));
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("overlay_reiter_bild")
            .with_inner_size(vec2(498.0, 260.0)),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    eframe::run_native(
        "versekit-overlay-reiter-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            versekit_ui::apply(&cc.egui_ctx, theme::by_id(theme::DEFAULT).expect("scheme"));
            cc.egui_ctx.set_zoom_factor(versekit_ui::window_zoom(points, 100));
            Ok(Box::new(Shot { board, rows, shown, frames: 0, asked: false, done: false, path, send, receive }))
        }),
    )
}
