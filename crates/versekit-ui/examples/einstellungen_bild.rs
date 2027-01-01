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

//! Pictures of every page of the settings over the sample contents: each in the smallest window of the usual size of
//! the text and in a large window, in German or English.
//!
//! `cargo run -p versekit-ui --example einstellungen_bild -- <folder> [en]`
//!
//! The window is for the pictures only and has to run on an own desktop (`tools/eigener_desktop.py`), never on
//! the screen of whoever works. Nothing is read from or written to the data of the program.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{ColorImage, vec2};
use versekit_core::font_size;
use versekit_core::language::{self, Choice};
use versekit_core::theme;
use versekit_ui::sample::SamplePage;

/// Frames a page gets to settle before it is photographed.
const SETTLE: u32 = 16;

/// The pages of the settings, in the order of the menu, then the second connection of the KRT.
const PAGES: [&str; 7] =
    ["hf_allgemein", "hf_toene", "hf_overlay", "hf_streamdeck", "hf_spieldaten", "hf_verbindungen", "s_kw_seite"];

/// One picture: the page, the window, and the name of the file.
struct Plan {
    page: &'static str,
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
        if self.frames == 0 {
            self.page.go_to(plan.page);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(plan.window));
        }
        ctx.set_zoom_factor(font_size::zoom_factor(self.page.size));
        self.page.show(ui);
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
    let page = SamplePage::preview();
    let (width, height) = font_size::min_window(page.size);
    let large = vec2(1920.0, 1600.0);
    let word = if english { "en" } else { "de" };
    let mut plan = Vec::new();
    for (n, key) in PAGES.into_iter().enumerate() {
        plan.push(Plan { page: key, window: vec2(width, height), name: format!("{:02}_{key}_{word}_klein", n + 1) });
        plan.push(Plan { page: key, window: large, name: format!("{:02}_{key}_{word}_gross", n + 1) });
    }
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("einstellungen_bild").with_inner_size(large),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    let choice = if english { Choice::En } else { Choice::De };
    eframe::run_native(
        "versekit-einstellungen-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            Ok(Box::new(Shots { page, plan, index: 0, frames: 0, asked: false, folder, send, receive }))
        }),
    )
}
