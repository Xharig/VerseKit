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

//! Pictures of the Basetool's trade routes on the page "Routen", over the made-up Basetool of the tests: every part
//! in a tall window, and in the smallest window of the smallest and the largest text.
//!
//! `cargo run -p versekit-ui --example basetool_routen_bild -- <folder> [en]`
//!
//! The window is for the pictures only and has to run on an own desktop (`tools/eigener_desktop.py`), never on
//! the screen of whoever works. Nothing is read from or written to the data of the program.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{ColorImage, vec2};
use versekit_core::basetool::exchange_double::ExchangeDouble;
use versekit_core::basetool::scopes::SCOPES_ROUTES;
use versekit_core::font_size;
use versekit_core::language::{self, Choice};
use versekit_core::theme;
use versekit_ui::basetool_page::Wire;
use versekit_ui::sample::SamplePage;

/// Frames a page gets to settle before it is photographed.
const SETTLE: u32 = 14;
/// The parts of the page, for the names of the files.
const PARTS: [&str; 4] = ["suche", "gespeichert", "flug", "meldungen"];

/// One picture: the part, the size of the text, the window, and the name of the file.
struct Plan {
    part: usize,
    points: i64,
    window: egui::Vec2,
    name: String,
}

struct Shots {
    page: SamplePage,
    plan: Vec<Plan>,
    index: usize,
    frames: u32,
    asked: bool,
    folder: PathBuf,
    send: Sender<Arc<ColorImage>>,
    receive: Receiver<Arc<ColorImage>>,
    _double: Arc<ExchangeDouble>,
}

impl eframe::App for Shots {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let Some(plan) = self.plan.get(self.index) else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        self.page.size = plan.points;
        ctx.set_zoom_factor(font_size::zoom_factor(plan.points));
        let there = self.page.show_trade_routes(plan.part);
        self.page.show(ui);
        ctx.request_repaint();
        if self.frames == 0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(plan.window));
        }
        if !there && !self.asked {
            self.frames = 1;
            return;
        }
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
            let path = self.folder.join(format!("{}.png", plan.name));
            let [width, height] = image.resolution();
            let kind = image::ColorType::Rgba8;
            if let Err(error) = image::save_buffer(&path, image.as_raw(), width as u32, height as u32, kind) {
                eprintln!("{}: {error}", path.display());
            }
            self.index += 1;
            self.frames = 0;
            self.asked = false;
        }
    }
}

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("folder for the pictures"));
    let english = args.next().is_some_and(|word| word == "en");
    std::fs::create_dir_all(&folder).expect("folder");
    theme::set_current(theme::DEFAULT);
    let language = if english { "en" } else { "de" };
    let (low, high) = font_size::POINTS_RANGE;
    // Tall, so that much of a part stands in the picture without turning the wheel.
    let usual = vec2(1280.0, 1700.0);
    let mut plan = Vec::new();
    for (part, word) in PARTS.iter().enumerate() {
        let name = format!("handelsrouten_{language}_{word}");
        plan.push(Plan { part, points: 1, window: usual, name: name.clone() });
        for points in [low, high] {
            let (width, height) = font_size::min_window(points);
            plan.push(Plan { part, points, window: vec2(width, height), name: format!("{name}_klein{points}") });
        }
    }
    let double = Arc::new(ExchangeDouble::new());
    double.set_rights(SCOPES_ROUTES);
    let settings = folder.join("einstellungen");
    let wire = Wire::over_double(&double, &settings.to_string_lossy());
    let mut page = SamplePage::preview_still();
    page.connect_wire(wire);
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("basetool_routen_bild").with_inner_size(usual),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    let choice = if english { Choice::En } else { Choice::De };
    eframe::run_native(
        "versekit-basetool-routen-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            let (index, frames, asked) = (0, 0, false);
            Ok(Box::new(Shots { page, plan, index, frames, asked, folder, send, receive, _double: double }))
        }),
    )
}
