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

//! A picture of the page "Changed game values", tab "Changes", over made-up entries told by text keys: the plain
//! names in the list, the areas for the player, the line with the number of the entries without a name.
//!
//! `cargo run -p versekit-ui --example spielwerte_bild -- <folder> [en]`
//!
//! The window is for the picture only and has to run on an own desktop (`tools/eigener_desktop.py`), never on the
//! screen of whoever works. Nothing is read from or written to the data of the program.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{ColorImage, vec2};
use versekit_core::catalog_cache::CatalogCache;
use versekit_core::language::{self, Choice};
use versekit_core::theme;
use versekit_ui::patch_changes_page::{PatchChangesState, show_page};

/// Frames the picture gets to settle before it is taken.
const SETTLE: u32 = 14;

struct Shot {
    state: PatchChangesState,
    catalog: CatalogCache,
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
        egui::Frame::new().inner_margin(12.0).show(ui, |ui| {
            show_page(ui, scheme, &mut self.state, &self.catalog);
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
    let english = args.next().is_some_and(|word| word == "en");
    std::fs::create_dir_all(&folder).expect("folder");
    theme::set_current(theme::DEFAULT);
    let choice = if english { Choice::En } else { Choice::De };
    language::set_language(choice);
    let word = if english { "en" } else { "de" };
    let path = folder.join(format!("PRUEFBILD-spielwerte-{word}.png"));
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("spielwerte_bild").with_inner_size(vec2(900.0, 720.0)),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    eframe::run_native(
        "versekit-spielwerte-bild",
        options,
        Box::new(move |cc| {
            language::set_language(choice);
            versekit_ui::install(&cc.egui_ctx);
            versekit_ui::apply(&cc.egui_ctx, theme::by_id(theme::DEFAULT).expect("scheme"));
            let state = PatchChangesState::sample_keys();
            Ok(Box::new(Shot {
                state,
                catalog: CatalogCache::default(),
                frames: 0,
                asked: false,
                done: false,
                path,
                send,
                receive,
            }))
        }),
    )
}
