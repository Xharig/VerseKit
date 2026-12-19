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

//! A picture of what a test frame draws, for tests and for the eyes of the one who builds a page: the shapes of the
//! frame are cut into triangles as for the graphics card and painted on the processor, in a picture in memory. No
//! window opens and no graphics card is asked.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use egui::epaint::Primitive;
use egui_kittest::TestRenderer;

type Textures = HashMap<egui::TextureId, ([usize; 2], Vec<egui::Color32>)>;

/// Keeps the textures of the frames (the letters) for [`picture`]; give a clone of it to the harness as its renderer.
#[derive(Clone, Default)]
pub struct Atlas(Arc<Mutex<Textures>>);

impl TestRenderer for Atlas {
    fn handle_delta(&mut self, delta: &mut egui::TexturesDelta) {
        let mut textures = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        for (id, patch) in delta.set.iter().flat_map(|(id, patches)| patches.iter().map(move |patch| (id, patch))) {
            let egui::ImageData::Color(image) = &patch.image;
            let [width, height] = image.resolution();
            match patch.pos {
                None => {
                    textures.insert(*id, ([width, height], image.pixels().to_vec()));
                }
                Some([x, y]) => {
                    if let Some(([whole, _], pixels)) = textures.get_mut(id) {
                        for row in 0..height {
                            for column in 0..width {
                                pixels[(y + row) * *whole + x + column] = image.pixels()[row * width + column];
                            }
                        }
                    }
                }
            }
        }
        delta.clear();
    }
}

fn channels(color: egui::Color32) -> [f32; 4] {
    color.to_array().map(|c| f32::from(c) / 255.0)
}

/// The picture of `output`, `size` points large at `scale` pixels to the point, on `ground`.
pub fn picture(
    ctx: &egui::Context,
    output: &egui::FullOutput,
    atlas: &Atlas,
    size: egui::Vec2,
    scale: f32,
    ground: egui::Color32,
) -> image::RgbaImage {
    let (width, height) = ((size.x * scale).ceil() as usize, (size.y * scale).ceil() as usize);
    let mut buffer = vec![channels(ground); width * height];
    let textures = atlas.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    for clipped in ctx.tessellate(output.shapes.clone(), scale) {
        let Primitive::Mesh(mesh) = &clipped.primitive else { continue };
        let clip = clipped.clip_rect;
        let texture = textures.get(&mesh.texture_id);
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[triangle[i] as usize]);
            let area = (b.pos.x - a.pos.x) * (c.pos.y - a.pos.y) - (b.pos.y - a.pos.y) * (c.pos.x - a.pos.x);
            if area == 0.0 {
                continue;
            }
            let low = (a.pos.min(b.pos).min(c.pos)).max(clip.min).max(egui::Pos2::ZERO);
            let high = (a.pos.max(b.pos).max(c.pos)).min(clip.max).min(egui::pos2(width as f32, height as f32));
            for y in low.y.floor() as usize..high.y.ceil() as usize {
                for x in low.x.floor() as usize..high.x.ceil() as usize {
                    let at = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                    let edge = |p: egui::Pos2, q: egui::Pos2| (q.x - p.x) * (at.y - p.y) - (q.y - p.y) * (at.x - p.x);
                    let (w0, w1, w2) =
                        (edge(b.pos, c.pos) / area, edge(c.pos, a.pos) / area, edge(a.pos, b.pos) / area);
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let (ca, cb, cc) = (channels(a.color), channels(b.color), channels(c.color));
                    let mut source = [0.0; 4];
                    for k in 0..4 {
                        source[k] = ca[k] * w0 + cb[k] * w1 + cc[k] * w2;
                    }
                    if let Some(([tw, th], pixels)) = texture {
                        let u = (a.uv.x * w0 + b.uv.x * w1 + c.uv.x * w2) * *tw as f32;
                        let v = (a.uv.y * w0 + b.uv.y * w1 + c.uv.y * w2) * *th as f32;
                        let texel = channels(pixels[(v as usize).min(th - 1) * tw + (u as usize).min(tw - 1)]);
                        for k in 0..4 {
                            source[k] *= texel[k];
                        }
                    }
                    let below = &mut buffer[y * width + x];
                    for k in 0..4 {
                        below[k] = source[k] + below[k] * (1.0 - source[3]);
                    }
                }
            }
        }
    }
    let mut image = image::RgbaImage::new(width as u32, height as u32);
    for (pixel, value) in image.pixels_mut().zip(buffer) {
        *pixel = image::Rgba(
            [0, 1, 2]
                .map(|k| (value[k] * 255.0).round() as u8)
                .into_iter()
                .chain([255])
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or([0, 0, 0, 255]),
        );
    }
    image
}

/// Runs `add` for a few frames in a window of `size` points, the first ones to settle the layout, and gives the picture
/// of the last at `scale` pixels to the point on the background of `scheme`.
pub fn frame(
    ctx: &egui::Context,
    scheme: &versekit_core::theme::Scheme,
    size: egui::Vec2,
    scale: f32,
    mut add: impl FnMut(&mut egui::Ui),
) -> image::RgbaImage {
    let mut atlas = Atlas::default();
    ctx.set_pixels_per_point(scale);
    let mut last = None;
    for _ in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            egui::Frame::new().fill(crate::color(scheme.bg)).show(ui, |ui| {
                ui.set_min_size(size);
                add(ui);
            });
        });
        atlas.handle_delta(&mut output.textures_delta);
        last = Some(output);
    }
    let output = last.unwrap_or_default();
    picture(ctx, &output, &atlas, size, scale, crate::color(scheme.bg))
}

/// Keeps a picture as `name` in the folder the variable `VERSEKIT_PICTURES` names, where it is set; the path.
pub fn keep(image: &image::RgbaImage, name: &str) -> Option<std::path::PathBuf> {
    let folder = std::path::PathBuf::from(std::env::var_os("VERSEKIT_PICTURES")?);
    std::fs::create_dir_all(&folder).ok()?;
    let path = folder.join(name);
    image.save(&path).ok()?;
    Some(path)
}

/// The darkest and the lightest scheme, by their background.
pub fn dark_and_light() -> [&'static versekit_core::theme::Scheme; 2] {
    let shade = |s: &&versekit_core::theme::Scheme| u32::from(s.bg.r) + u32::from(s.bg.g) + u32::from(s.bg.b);
    let all = versekit_core::theme::schemes();
    [all.iter().min_by_key(shade), all.iter().max_by_key(shade)].map(|s| s.expect("a scheme"))
}
