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

//! A picture of the page "Geänderte Spielwerte" in the main window, 1560 × 1300 pixels.
//!
//! `cargo run -p versekit-ui --example spielwerte_bild -- <folder for the picture> <copy of a data folder> [en]`
//!
//! The data folder is a copy and writing is locked to it. The window is for the picture only and has to run on an
//! own desktop (`tools/eigener_desktop.py`) with `VERSEKIT_NO_NET=1`, never on the screen of whoever works.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use egui::{ColorImage, vec2};
use versekit_core::language::{self, Choice};
use versekit_core::paths::{Host, Paths};
use versekit_core::theme;
use versekit_ui::sample::SamplePage;

/// How long the page gets to work out its cards before the picture is taken.
const SETTLE: Duration = Duration::from_secs(20);

struct Shot {
    page: SamplePage,
    since: Instant,
    opened: bool,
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
        // One point is one pixel, whatever the scaling of the screen and the size the settings name.
        ctx.set_pixels_per_point(1.0);
        if !self.opened {
            self.opened = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(1560.0, 1300.0)));
            self.page.open_page(&ctx, "hf_patchaenderungen", "hf_gruppe_info");
        }
        self.page.show(ui);
        if self.since.elapsed() >= SETTLE && !self.asked {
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
                image.width() as u32,
                image.height() as u32,
                image::ColorType::Rgba8,
            ) {
                Ok(()) => println!("{}", self.path.display()),
                Err(error) => eprintln!("{}: {error}", self.path.display()),
            }
            self.done = true;
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("folder for the picture"));
    let data = args.next().expect("copy of a data folder");
    let english = args.next().is_some_and(|word| word == "en");
    std::fs::create_dir_all(&folder).expect("folder");
    versekit_core::writeguard::deny(true);
    versekit_core::writeguard::allow_under(Some(&data));
    let choice = if english { Choice::En } else { Choice::De };
    let word = if english { "en" } else { "de" };
    let path = folder.join(format!("spielwerte-{word}.png"));
    let (send, receive) = channel();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("spielwerte_bild")
            .with_decorations(false)
            .with_inner_size(vec2(1560.0, 1300.0)),
        ..Default::default()
    };
    versekit_ui::renderer::apply(&mut options);
    eframe::run_native(
        "versekit-spielwerte-bild",
        options,
        Box::new(move |cc| {
            theme::set_current(theme::DEFAULT);
            versekit_ui::install(&cc.egui_ctx);
            versekit_ui::apply(&cc.egui_ctx, theme::by_id(theme::DEFAULT).expect("scheme"));
            let paths = Paths::for_copy(Host::current(), &data).expect("the copy of the data");
            let page = SamplePage::with_settings(paths);
            language::set_language(choice);
            Ok(Box::new(Shot {
                page,
                since: Instant::now(),
                opened: false,
                asked: false,
                done: false,
                path,
                send,
                receive,
            }))
        }),
    )
}
