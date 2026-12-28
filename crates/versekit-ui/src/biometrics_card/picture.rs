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

//! The drawing of the figure: a skeleton in a faint body, two grey pictures whose brightness is the opacity. Every
//! pixel belongs to one of the six parts; the program gives each part its colour, scales the drawing to the pixels of
//! its place and keeps the finished texture until the size or a colour changes.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use image::GrayImage;
use image::imageops::{FilterType, resize};

use super::Piece;

/// The part of the drawings both pictures are cut to: left, top, width and height in the drawing of 1024 × 1536. The
/// zones and the places on the figure are given in the coordinates of that drawing.
pub const CUT: [f32; 4] = [147.0, 9.0, 724.0, 1498.0];
/// The drawing mirrors around this column (times two).
pub const MIRROR: f32 = 1018.0;
/// Below this height in points the simplified drawing is used.
pub const SMALL_BELOW: f32 = 100.0;
/// The head with the neck: its lower edge is rounded at the root of the neck.
const HEAD: [(f32, f32); 11] = [
    (380.0, 0.0),
    (638.0, 0.0),
    (638.0, 160.0),
    (566.0, 175.0),
    (558.0, 214.0),
    (537.0, 236.0),
    (509.0, 243.0),
    (481.0, 236.0),
    (460.0, 214.0),
    (452.0, 175.0),
    (380.0, 160.0),
];
/// How far bright pixels reach to close the dim inside of a bone, as a share of the height of a picture.
const MARROW: f32 = 0.005;
/// How wide the outline of the body is, as a share of the height of a picture.
const RIM: f32 = 0.0075;
/// The textures kept at once; more sizes and colours than that start the store anew.
const KEPT: usize = 8;
/// How long the size of a place has to stand before the drawing is composed for it.
const SETTLE: f64 = 0.15;

/// One of the two drawings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drawing {
    Large,
    Small,
}

impl Drawing {
    /// The drawing for a figure `height` points high.
    pub fn for_height(height: f32) -> Drawing {
        if height < SMALL_BELOW { Drawing::Small } else { Drawing::Large }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Drawing::Large => include_bytes!("../../assets/figure/skeleton-large.webp"),
            Drawing::Small => include_bytes!("../../assets/figure/skeleton-small.webp"),
        }
    }

    /// The grey from which a pixel begins to be bone and from which it is bone wholly: the body of the large drawing
    /// is nearly dark, that of the simplified one a flat grey.
    fn bone_levels(self) -> (f32, f32) {
        match self {
            Drawing::Large => (38.0, 62.0),
            Drawing::Small => (90.0, 150.0),
        }
    }

    /// The arm on the left of the screen, with the whole ball of the shoulder. It reaches into the empty room between
    /// the arm and the body.
    fn arm(self) -> &'static [(f32, f32)] {
        match self {
            Drawing::Large => &[
                (0.0, 222.0),
                (345.0, 222.0),
                (366.0, 248.0),
                (377.0, 268.0),
                (380.0, 290.0),
                (376.0, 308.0),
                (367.0, 325.0),
                (364.0, 392.0),
                (372.0, 430.0),
                (362.0, 560.0),
                (340.0, 680.0),
                (300.0, 760.0),
                (275.0, 850.0),
                (0.0, 850.0),
            ],
            Drawing::Small => &[
                (0.0, 222.0),
                (350.0, 222.0),
                (378.0, 250.0),
                (393.0, 272.0),
                (394.0, 300.0),
                (386.0, 320.0),
                (374.0, 335.0),
                (366.0, 400.0),
                (372.0, 430.0),
                (362.0, 560.0),
                (340.0, 680.0),
                (300.0, 760.0),
                (275.0, 850.0),
                (0.0, 850.0),
            ],
        }
    }

    /// The leg on the left of the screen, with the whole ball of the hip.
    fn leg(self) -> &'static [(f32, f32)] {
        match self {
            Drawing::Large => &[
                (250.0, 618.0),
                (372.0, 652.0),
                (420.0, 673.0),
                (434.0, 677.0),
                (444.0, 685.0),
                (448.0, 697.0),
                (446.0, 708.0),
                (440.0, 713.0),
                (436.0, 722.0),
                (441.0, 745.0),
                (458.0, 760.0),
                (509.0, 764.0),
                (509.0, 1536.0),
                (250.0, 1536.0),
            ],
            Drawing::Small => &[
                (250.0, 626.0),
                (372.0, 664.0),
                (400.0, 688.0),
                (418.0, 692.0),
                (432.0, 701.0),
                (447.0, 712.0),
                (449.0, 730.0),
                (462.0, 752.0),
                (484.0, 763.0),
                (509.0, 764.0),
                (509.0, 1536.0),
                (250.0, 1536.0),
            ],
        }
    }

    /// Where the large drawing has a bright contour of the body inside the body, at the armpits: only what is very
    /// bright is bone there.
    pub fn contour_at(self, x: f32, y: f32) -> bool {
        let across = x.min(MIRROR - x);
        self == Drawing::Large && (350.0..391.0).contains(&across) && (335.0..440.0).contains(&y)
    }

    /// The part the point of the drawing belongs to; every point belongs to exactly one.
    pub fn piece_at(self, x: f32, y: f32) -> Piece {
        let mirrored = MIRROR - x;
        if inside(self.arm(), x, y) {
            Piece::RightArm
        } else if inside(self.arm(), mirrored, y) {
            Piece::LeftArm
        } else if inside(self.leg(), x, y) {
            Piece::RightLeg
        } else if inside(self.leg(), mirrored, y) {
            Piece::LeftLeg
        } else if inside(&HEAD, x, y) {
            Piece::Head
        } else {
            Piece::Torso
        }
    }
}

/// Whether the point lies in the polygon (even and odd crossings).
fn inside(polygon: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut within = false;
    let mut from = polygon.len() - 1;
    for (to, &(tx, ty)) in polygon.iter().enumerate() {
        let (fx, fy) = polygon[from];
        if (ty > y) != (fy > y) && x < (fx - tx) * (y - ty) / (fy - ty) + tx {
            within = !within;
        }
        from = to;
    }
    within
}

/// The grey picture, its outline (255 along the edge of the body) and the inside of its bones (255), 0 elsewhere.
pub struct Decoded {
    pub grey: GrayImage,
    pub rim: GrayImage,
    pub marrow: GrayImage,
    /// The place of the part of each pixel in [`Piece::ALL`].
    pub part: GrayImage,
}

/// The picture of `drawing`, decoded on the first call; `None` where the built-in file cannot be read.
pub fn decoded(drawing: Drawing) -> Option<&'static Decoded> {
    static LARGE: OnceLock<Option<Decoded>> = OnceLock::new();
    static SMALL: OnceLock<Option<Decoded>> = OnceLock::new();
    let store = match drawing {
        Drawing::Large => &LARGE,
        Drawing::Small => &SMALL,
    };
    store
        .get_or_init(|| {
            let picture = image::load_from_memory_with_format(drawing.bytes(), image::ImageFormat::WebP).ok()?;
            let grey = picture.to_luma8();
            let reach = |share: f32| (grey.height() as f32 * share).round().max(1.0) as i64;
            let rim = outline(&grey, reach(RIM));
            let marrow = marrow(&grey, &rim, reach(MARROW));
            let (width, height) = grey.dimensions();
            let (mut rim, mut marrow) = (rim, marrow);
            let part = GrayImage::from_fn(width, height, |x, y| {
                let (px, py) = point_of(x, y, width, height);
                if drawing.contour_at(px, py) {
                    rim.put_pixel(x, y, image::Luma([255]));
                    marrow.put_pixel(x, y, image::Luma([0]));
                }
                let piece = drawing.piece_at(px, py);
                image::Luma([Piece::ALL.iter().position(|p| *p == piece).unwrap_or(0) as u8])
            });
            Some(Decoded { grey, rim, marrow, part })
        })
        .as_ref()
}

/// A mask grown (`all` false) or shrunk (`all` true) by `reach` pixels, along the rows and then the columns. What lies
/// outside the picture is not set.
fn spread(mask: &[bool], width: i64, reach: i64, all: bool) -> Vec<bool> {
    let height = mask.len() as i64 / width;
    let pass = |from: &[bool], step: (i64, i64)| -> Vec<bool> {
        let at = |x: i64, y: i64| x >= 0 && y >= 0 && x < width && y < height && from[(y * width + x) as usize];
        (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| {
                let mut near = (-reach..=reach).map(|d| at(x + d * step.0, y + d * step.1));
                if all { near.all(|set| set) } else { near.any(|set| set) }
            })
            .collect()
    };
    pass(&pass(mask, (1, 0)), (0, 1))
}

fn drawn(grey: &GrayImage, mask: impl Fn(usize) -> bool) -> GrayImage {
    let width = grey.width();
    GrayImage::from_fn(width, grey.height(), |x, y| image::Luma([if mask((y * width + x) as usize) { 255 } else { 0 }]))
}

/// The pixels of the body that lie within `reach` of the background.
fn outline(grey: &GrayImage, reach: i64) -> GrayImage {
    let width = i64::from(grey.width());
    let lit: Vec<bool> = grey.pixels().map(|p| p[0] > 9).collect();
    // The thin dark lines beside the bones are body too, not an edge of it.
    let body = spread(&spread(&lit, width, reach / 2, false), width, reach / 2, true);
    let core = spread(&body, width, reach, true);
    drawn(grey, |at| lit[at] && !core[at])
}

/// The bright pixels away from the outline and the dim spots they enclose: grown by `reach` and shrunk again.
fn marrow(grey: &GrayImage, rim: &GrayImage, reach: i64) -> GrayImage {
    let width = i64::from(grey.width());
    let bright: Vec<bool> = grey.pixels().zip(rim.pixels()).map(|(p, r)| p[0] >= 62 && r[0] == 0).collect();
    let closed = spread(&spread(&bright, width, reach, false), width, reach, true);
    drawn(grey, |at| closed[at])
}

/// How one part is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Paint {
    pub bone: Color32,
    pub hull: Color32,
    /// Hurt: the body of the part is filled.
    pub filled: bool,
}

/// The least opacity of the body of a filled part.
const FILL: f32 = 0.34;

fn step(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One pixel of grey `value`, on the outline or inside a bone or neither, painted with `paint`.
pub fn painted(drawing: Drawing, paint: Paint, value: u8, rim: u8, marrow: u8) -> Color32 {
    if value < 7 {
        return Color32::TRANSPARENT;
    }
    let v = f32::from(value);
    let rim = f32::from(rim) / 255.0;
    // Along the outline only the very bright pixels are bone (the tips of the fingers and toes).
    let inside = f32::from(marrow) / 255.0 * step(18.0, 34.0, v);
    let (low, high) = drawing.bone_levels();
    let bone = step(low + (140.0 - low) * rim, high + (180.0 - high) * rim, v).max(inside);
    let mut alpha = (v / 235.0).min(1.0).powf(0.75);
    if paint.filled {
        alpha = (alpha * 1.25).min(1.0).max(FILL * step(6.0, 16.0, v));
    }
    let tone = paint.hull.lerp_to_gamma(paint.bone, bone);
    Color32::from_rgba_unmultiplied(tone.r(), tone.g(), tone.b(), (alpha * 255.0).round() as u8)
}

/// The pixel of the picture as a point of the drawing.
pub fn point_of(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    (CUT[0] + (x as f32 + 0.5) * CUT[2] / width as f32, CUT[1] + (y as f32 + 0.5) * CUT[3] / height as f32)
}

/// The drawing scaled to one size: grey, outline, inside of the bones and the part of each pixel.
pub struct Layers {
    width: u32,
    height: u32,
    grey: GrayImage,
    rim: GrayImage,
    marrow: GrayImage,
    part: GrayImage,
}

/// The layers of `drawing` `height` pixels high.
pub fn layers(drawing: Drawing, height: u32) -> Option<Layers> {
    let source = decoded(drawing)?;
    let height = height.max(1);
    let width = (height as f32 * CUT[2] / CUT[3]).round().max(1.0) as u32;
    let scaled = |picture: &GrayImage| resize(picture, width, height, FilterType::Triangle);
    Some(Layers {
        width,
        height,
        grey: scaled(&source.grey),
        rim: scaled(&source.rim),
        marrow: scaled(&source.marrow),
        part: resize(&source.part, width, height, FilterType::Nearest),
    })
}

/// The layers with each part in its paint (in the order of [`Piece::ALL`]). Nearly every pixel lies clearly on the
/// outline, inside a bone or in neither, so those three are looked up by their grey.
pub fn paint(drawing: Drawing, layers: &Layers, paints: &[Paint; 6]) -> ColorImage {
    const PLAIN: [(u8, u8); 3] = [(0, 0), (255, 0), (0, 255)];
    let table: Vec<Color32> = paints
        .iter()
        .flat_map(|paint| PLAIN.map(|(rim, marrow)| (*paint, rim, marrow)))
        .flat_map(|(paint, rim, marrow)| (0..=255u8).map(move |value| painted(drawing, paint, value, rim, marrow)))
        .collect();
    let pixels = layers
        .grey
        .as_raw()
        .iter()
        .zip(layers.part.as_raw())
        .zip(layers.rim.as_raw().iter().zip(layers.marrow.as_raw()))
        .map(|((&value, &part), (&rim, &marrow))| match PLAIN.iter().position(|p| *p == (rim, marrow)) {
            Some(kind) => table[(usize::from(part) * PLAIN.len() + kind) * 256 + usize::from(value)],
            None => painted(drawing, paints[usize::from(part)], value, rim, marrow),
        })
        .collect();
    ColorImage::new([layers.width as usize, layers.height as usize], pixels)
}

/// The drawing `height` pixels high with each part in its paint.
#[cfg(test)]
pub fn compose(drawing: Drawing, height: u32, paints: &[Paint; 6]) -> Option<ColorImage> {
    layers(drawing, height).map(|made| paint(drawing, &made, paints))
}

/// The height in pixels of the texture for a figure of `pixels` on the screen: in steps of eight above 256, so a
/// card dragged larger does not compose a new picture at every pixel.
pub fn texture_height(pixels: f32) -> u32 {
    let exact = pixels.round().max(1.0) as u32;
    let height = if exact > 256 { exact.div_ceil(8) * 8 } else { exact };
    height.min(2048)
}

type Key = (Drawing, u32, [Paint; 6]);

/// What one place shows and which size it has been asking for since when.
#[derive(Default)]
struct Place {
    shown: Option<(Key, TextureHandle)>,
    wanted: u32,
    since: f64,
}

#[derive(Default)]
struct Kept {
    textures: HashMap<Key, TextureHandle>,
    /// The layers of the last sizes, so a change of colour only paints anew.
    layers: Vec<(Drawing, u32, Arc<Layers>)>,
    places: HashMap<egui::Id, Place>,
}

type Store = Arc<Mutex<Kept>>;

/// The texture for the figure of the place `place`, composed once and kept with the context. While the size of a place
/// keeps changing (a card or the window dragged) it gets the texture it has, to be stretched; the new size is composed
/// once it has stood for [`SETTLE`] seconds.
pub fn texture(
    ctx: &egui::Context,
    place: egui::Id,
    drawing: Drawing,
    height: u32,
    paints: [Paint; 6],
) -> Option<TextureHandle> {
    let id = egui::Id::unique("biometrics-figure");
    let store: Store = ctx.data_mut(|data| data.get_temp_mut_or_default::<Store>(id).clone());
    let now = ctx.input(|input| input.time);
    let mut store = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Kept { textures, layers: scaled, places } = &mut *store;
    let place = places.entry(place).or_default();
    let key = (drawing, height, paints);
    if let Some(found) = textures.get(&key) {
        place.shown = Some((key, found.clone()));
        return Some(found.clone());
    }
    if let Some((shown, old)) = &place.shown
        && shown.0 == drawing
        && shown.2 == paints
    {
        if place.wanted != height {
            (place.wanted, place.since) = (height, now);
        }
        if now - place.since < SETTLE {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(SETTLE));
            return Some(old.clone());
        }
    }
    let made = match scaled.iter().find(|(d, h, _)| *d == drawing && *h == height) {
        Some((_, _, made)) => made.clone(),
        None => {
            let made = Arc::new(layers(drawing, height)?);
            if scaled.len() >= 2 {
                scaled.remove(0);
            }
            scaled.push((drawing, height, made.clone()));
            made
        }
    };
    if textures.len() >= KEPT {
        textures.clear();
    }
    let texture = ctx.load_texture("biometrics-figure", paint(drawing, &made, &paints), TextureOptions::LINEAR);
    textures.insert(key, texture.clone());
    place.shown = Some((key, texture.clone()));
    Some(texture)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWINGS: [Drawing; 2] = [Drawing::Large, Drawing::Small];

    /// Every pixel of the figure belongs to one part, and each part has a fair share of both drawings; the left limbs
    /// stand on the right.
    #[test]
    fn every_pixel_of_the_figure_belongs_to_one_part() {
        for drawing in DRAWINGS {
            let source = decoded(drawing).expect("the built-in picture");
            let (width, height) = source.grey.dimensions();
            let mut counted = [0u32; 6];
            let mut columns = [0.0f64; 6];
            let mut all = 0;
            for (x, y, value) in source.grey.enumerate_pixels() {
                if value[0] < 7 {
                    continue;
                }
                let (px, py) = point_of(x, y, width, height);
                let piece = drawing.piece_at(px, py);
                let at = Piece::ALL.iter().position(|p| *p == piece).expect("one of the six");
                counted[at] += 1;
                columns[at] += f64::from(px);
                all += 1;
            }
            assert_eq!(counted.iter().sum::<u32>(), all);
            for (at, piece) in Piece::ALL.into_iter().enumerate() {
                let share = f64::from(counted[at]) / f64::from(all);
                assert!(share > 0.05, "{drawing:?} {piece:?}: {share}");
                let column = columns[at] / f64::from(counted[at]);
                match piece {
                    Piece::LeftArm | Piece::LeftLeg => assert!(column > 540.0, "{drawing:?} {piece:?} at {column}"),
                    Piece::RightArm | Piece::RightLeg => assert!(column < 480.0, "{drawing:?} {piece:?} at {column}"),
                    Piece::Head | Piece::Torso => {
                        assert!((column - 509.0).abs() < 8.0, "{drawing:?} {piece:?} at {column}")
                    }
                }
            }
        }
    }

    /// The ball of a shoulder belongs wholly to its arm, the ball of a hip wholly to its leg.
    #[test]
    fn the_joints_are_not_cut_through() {
        let balls = [
            (Drawing::Large, (356.0, 291.0, 18.0), (429.0, 694.0, 14.0)),
            (Drawing::Small, (361.0, 293.0, 27.0), (418.0, 708.0, 11.0)),
        ];
        for (drawing, shoulder, hip) in balls {
            for ((x, y, radius), right, left) in
                [(shoulder, Piece::RightArm, Piece::LeftArm), (hip, Piece::RightLeg, Piece::LeftLeg)]
            {
                for turn in 0..36 {
                    let angle = (turn as f32 * 10.0).to_radians();
                    for share in [0.0, 0.5, 1.0] {
                        let (px, py) = (x + angle.cos() * radius * share, y + angle.sin() * radius * share);
                        assert_eq!(drawing.piece_at(px, py), right, "{drawing:?} at {px} {py}");
                        assert_eq!(drawing.piece_at(MIRROR - px, py), left, "{drawing:?} mirrored at {px} {py}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_small_drawing_is_only_for_very_small_figures() {
        assert_eq!(Drawing::for_height(50.0), Drawing::Small);
        assert_eq!(Drawing::for_height(99.9), Drawing::Small);
        assert_eq!(Drawing::for_height(100.0), Drawing::Large);
        assert_eq!(Drawing::for_height(600.0), Drawing::Large);
        assert_eq!(texture_height(50.4), 50);
        assert_eq!(texture_height(257.0), 264);
        assert_eq!(texture_height(1125.0), 1128);
        let size = |drawing| decoded(drawing).expect("picture").grey.dimensions();
        assert_eq!(size(Drawing::Large), (580, 1200));
        assert_eq!(size(Drawing::Small), (203, 420));
    }

    /// The bright pixels are bone and take the colour of the bones, the dim ones the colour of the body; the body of
    /// a filled part is clearly stronger.
    #[test]
    fn bones_and_body_take_their_own_colour() {
        let paint = Paint { bone: Color32::from_rgb(0, 255, 0), hull: Color32::from_rgb(255, 0, 0), filled: false };
        let bone = painted(Drawing::Large, paint, 230, 0, 0).to_srgba_unmultiplied();
        assert!(bone[1] > 240 && bone[0] < 10 && bone[3] > 240, "{bone:?}");
        let body = painted(Drawing::Large, paint, 40, 0, 0).to_srgba_unmultiplied();
        assert!(body[0] > 240 && body[1] < 10, "{body:?}");
        let rim = painted(Drawing::Large, paint, 110, 255, 0).to_srgba_unmultiplied();
        assert!(rim[0] > 240 && rim[1] < 10, "the outline is body: {rim:?}");
        assert_eq!(painted(Drawing::Large, paint, 3, 0, 0), Color32::TRANSPARENT);
        let flat = painted(Drawing::Small, paint, 60, 0, 0).to_srgba_unmultiplied();
        assert!(flat[0] > 240 && flat[1] < 10, "the grey of the simplified drawing is body: {flat:?}");
        let filled = Paint { filled: true, ..paint };
        assert!(painted(Drawing::Large, filled, 20, 0, 0).a() > painted(Drawing::Large, paint, 20, 0, 0).a() + 40);
        let dim = painted(Drawing::Large, paint, 40, 0, 255).to_srgba_unmultiplied();
        assert!(dim[1] > 240 && dim[0] < 10, "a dim spot inside a bone is bone: {dim:?}");
    }
}
