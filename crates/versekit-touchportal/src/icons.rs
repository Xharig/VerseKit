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

//! The symbols of the Stream Deck keys (Lucide and the symbols of the power of the ship) as square PNG pictures in
//! the brand colour: for the icon pack and for the states that change the look of a button.

use base64::Engine;
use resvg::{tiny_skia, usvg};

use crate::render::icon_body;

/// The green of VerseKit.
pub const BRAND: &str = "#9ce430";

/// A symbol as a PNG of `size` x `size` on nothing; `opacity` below 1 for „off“.
pub fn png(icon: &str, size: u32, opacity: f32) -> Option<Vec<u8>> {
    let body = icon_body(icon);
    if body.is_empty() {
        return None;
    }
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="-3 -3 30 30" fill="none" stroke="{BRAND}" color="{BRAND}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><g opacity="{opacity}">{body}</g></svg>"##
    );
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &usvg::Resolvers::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size)?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let straight: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    let picture = image::RgbaImage::from_raw(size, size, straight)?;
    let mut out = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// The picture as the value of a text state (base64 of the PNG without any prefix); empty where there is none.
pub fn state_value(icon: &str, opacity: f32) -> String {
    png(icon, 96, opacity).map_or_else(String::new, |bytes| base64::engine::general_purpose::STANDARD.encode(bytes))
}
