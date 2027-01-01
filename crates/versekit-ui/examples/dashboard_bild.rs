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

//! Pictures of the dashboard of the overview and of very wide windows: the tiles with the game running and without
//! it, the tab "Anpassen" with the hidden values as small tiles, and single-card pages in a wide window, in German or
//! English.
//!
//! `cargo run -p versekit-ui --example dashboard_bild -- <folder> [en]`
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
const SETTLE: u32 = 18;

/// What a picture shows.
#[derive(Clone, Copy)]
enum Scene {
    /// The overview: on the tab "Anpassen" or not, the game serving the telemetry or not, the preset chosen.
    Overview { customize: bool, game: bool, preset: usize },
    /// A page of the settings.
    Page(&'static str),
}

/// One picture: the scene, the window, and the name of the file.
struct Plan {
    scene: Scene,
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
            match plan.scene {
                Scene::Overview { customize, game, preset } => self.page.show_overview(customize, game, preset),
                Scene::Page(key) => self.page.show_part(key),
            }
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
    let page = SamplePage::preview_still();
    let word = if english { "en" } else { "de" };
    let normal = vec2(1280.0, 1000.0);
    let wide = vec2(2560.0, 1200.0);
    let plan_of = |scene, window, name: &str| Plan { scene, window, name: format!("dashboard_{name}_{word}") };
    let mut plan = vec![
        plan_of(Scene::Overview { customize: false, game: true, preset: 0 }, normal, "uebersicht_spiel"),
        plan_of(Scene::Overview { customize: false, game: false, preset: 0 }, normal, "uebersicht_ohne_spiel"),
        plan_of(Scene::Overview { customize: false, game: true, preset: 1 }, normal, "uebersicht_flug_lampen"),
        plan_of(Scene::Overview { customize: false, game: false, preset: 1 }, normal, "uebersicht_flug_ohne_spiel"),
        plan_of(Scene::Overview { customize: true, game: true, preset: 0 }, normal, "anpassen"),
        plan_of(Scene::Overview { customize: true, game: false, preset: 0 }, normal, "anpassen_ohne_spiel"),
    ];
    let wide_pages = [
        "hf_allgemein",
        "hf_toene",
        "hf_overlay",
        "hf_streamdeck",
        "s_reiter_streamdeck",
        "s_reiter_touchportal",
        "hf_spieldaten",
        "hf_startprogramme",
        "hf_sichern",
        "hf_verbindungen",
        "s_os_seite",
        "s_kw_seite",
        "s_dienste",
        "hf_tastenkuerzel",
    ];
    for key in wide_pages {
        plan.push(plan_of(Scene::Page(key), wide, &format!("breit_{key}")));
    }
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("dashboard_bild").with_inner_size(wide),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    let choice = if english { Choice::En } else { Choice::De };
    eframe::run_native(
        "versekit-dashboard-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            Ok(Box::new(Shots { page, plan, index: 0, frames: 0, asked: false, folder, send, receive }))
        }),
    )
}
