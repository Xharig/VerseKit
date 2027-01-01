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

//! The pictures of the plugin against the pictures of the design page: every case is drawn by the code of the page in
//! Firefox (`tools/streamdeck_draft_reference.py`, results in `tests/draft/`) and by this crate with resvg; the two
//! must agree pixel by pixel but for the smoothing of the edges.

use std::path::PathBuf;

use super::*;
use crate::render::icon_body;

/// How far a colour of the softened pictures may differ (of 255), and the share of pixels that may.
const FUZZ: u8 = 40;
const SHARE: f64 = 0.015;
/// A field of a dial carries more writing on less ground, so the smoothing of the edges weighs more.
pub(crate) const DIAL_SHARE: f64 = 0.025;
/// The share of differing pixels that a square of [`BLOCK`] pixels may have; a missing symbol or word exceeds it.
pub(crate) const BLOCK_SHARE: f64 = 0.5;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("draft")
}

/// The pixels of a picture that differ from the reference by more than the smoothing of an edge: `fuzz` is the largest
/// difference of a colour channel that still counts as the same.
fn differing(name: &str, svg: &str, fuzz: u8) -> (usize, usize) {
    let (count, all, _) = differing_full(name, svg, fuzz);
    (count, all)
}

/// [`differing`] with the largest local share of differing pixels.
fn differing_full(name: &str, svg: &str, fuzz: u8) -> (usize, usize, f64) {
    let reference = image::open(folder().join(format!("{name}.png"))).expect("reference picture").to_rgb8();
    let (width, height) = reference.dimensions();
    let mine = render(svg, width, height).expect("picture");
    if let Some(out) = std::env::var_os("VERSEKIT_DECK_BILDER") {
        let _ = std::fs::create_dir_all(&out);
        let _ = mine.save_png(PathBuf::from(out).join(format!("{name}.png")));
    }
    // resvg gives premultiplied colours on a transparent ground, which is the colour on black, as the reference.
    let (w, h) = (width as usize, height as usize);
    let ours: Vec<[u8; 3]> = mine.pixels().iter().map(|p| [p.red(), p.green(), p.blue()]).collect();
    let theirs: Vec<[u8; 3]> = reference.pixels().map(|p| [p[0], p[1], p[2]]).collect();
    compare_rgb(&ours, &theirs, w, h, fuzz)
}

/// The side of the squares in which the pictures are compared locally.
const BLOCK: usize = 16;

/// Compares two pictures of `w` × `h` pixels: the number of pixels that differ by more than `fuzz`, the number of all
/// pixels, and the largest share of differing pixels in any square of [`BLOCK`] pixels. A symbol or a word that is
/// missing is a few dozen pixels in one square: too few for the share of the whole picture, plenty for a square.
pub(crate) fn compare_rgb(ours: &[[u8; 3]], theirs: &[[u8; 3]], w: usize, h: usize, fuzz: u8) -> (usize, usize, f64) {
    // The two renderers smooth the edges of the writing differently (the browser draws it a little heavier): both
    // pictures are softened over three pixels before they are compared, so an edge counts, a hair of weight does not.
    let soften = |picture: &[[u8; 3]]| -> Vec<[u32; 3]> {
        let mut out = vec![[0u32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0u32; 3];
                let mut n = 0;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let p = picture[ny as usize * w + nx as usize];
                        for k in 0..3 {
                            sum[k] += p[k] as u32;
                        }
                        n += 1;
                    }
                }
                out[y * w + x] = [sum[0] / n, sum[1] / n, sum[2] / n];
            }
        }
        out
    };
    let (a, b) = (soften(ours), soften(theirs));
    let differs: Vec<bool> = a.iter().zip(&b).map(|(p, q)| (0..3).any(|k| p[k].abs_diff(q[k]) > fuzz as u32)).collect();
    let count = differs.iter().filter(|d| **d).count();
    let mut worst = 0usize;
    for top in (0..h.saturating_sub(BLOCK - 1)).step_by(BLOCK / 2) {
        for left in (0..w.saturating_sub(BLOCK - 1)).step_by(BLOCK / 2) {
            let n = (top..top + BLOCK)
                .map(|y| differs[y * w + left..y * w + left + BLOCK].iter().filter(|d| **d).count())
                .sum();
            worst = worst.max(n);
        }
    }
    (count, w * h, worst as f64 / (BLOCK * BLOCK) as f64)
}

/// The same trace as the reference script.
fn trace() -> Vec<f64> {
    (0..40).map(|i| 20.0 + 10.0 * (i as f64 / 5.0).sin() + i as f64).collect()
}

fn ctx() -> Ctx {
    Ctx { g: "#9ce430".to_string(), t: 7.0 }
}

/// Every case of the reference with the SVG this crate draws for it.
fn cases() -> Vec<(&'static str, String)> {
    let c = ctx();
    let c30 = Ctx { t: 30.0, ..ctx() };
    let c20 = Ctx { t: 20.0, ..ctx() };
    let g = c.g.clone();
    vec![
        ("tempo", trace_key(&c, "Tempo", "216", &trace())),
        ("schild-100", shield_key(&c, "Schilde", 100.0)),
        ("schild-50", shield_key(&c, "Schilde", 50.0)),
        ("huelle-100", bar_key(&c, "Hülle", 100.0)),
        ("wasserstoff-64", bar_key(&c, "Wasserstoff", 64.0)),
        ("quantum-82", bar_key(&c, "Quantum", 82.0)),
        ("balken-35", bar_key(&c, "Quantum", 35.0)),
        ("balken-12", bar_key(&c, "Quantum", 12.0)),
        ("boost-voll", boost_key(&c, 100.0, false, "voll")),
        ("boost-laedt", boost_key(&c, 60.0, false, "lädt auf")),
        ("boost-zuendet", boost_key(&c, 60.0, true, "zündet")),
        ("modus-scm", mode_key("Modus", "SCM")),
        ("modus-nav", mode_key("Modus", "NAV")),
        ("lampe-0", lamp_key(&c, "TREFFER", 0)),
        ("lampe-1", lamp_key(&c, "NÄHE", 1)),
        ("lampe-2", lamp_key(&c, "SCHILD", 2)),
        ("schalter-an", switch_key(&c, "Fahrwerk", true, "draußen")),
        ("schalter-aus", switch_key(&c, "Licht", false, "aus")),
        ("aktion-symbol", action_key("Karte", Some(icon_body("map")), &g, false)),
        ("aktion-text", action_key("Landung", None, &g, false)),
        ("aktion-rot", action_key("Ablehnen", Some(icon_body("x")), R, false)),
        ("wert-waffen", value_key_in(&c, "Waffen", "4 / 4", "bereit", W)),
        ("ring-41", ring_key(&c, "Sauerstoff", 41.0, "41 %", None)),
        ("skala-38", scale_key(&c, "Körper", "38,4°", (38.4 - 34.0) / (40.0 - 34.0))),
        ("puls-72", pulse_key(&c, 72.0, &Beats::steady(72.0))),
        ("halt-0", hold_key("Ausstieg!", Some(icon_body("x")), 0.0)),
        ("halt-halb", hold_key("Ausstieg!", Some(icon_body("x")), 0.5)),
        ("halt-voll", hold_key("Ausstieg!", Some(icon_body("x")), 1.0)),
        ("lampe-thruster", lamp_key(&c, "ANTRIEB", 1)),
        ("seite-hier", side_key(&c, "Flug", "Kampf", true, 4, 1)),
        ("seite-andere", side_key(&c, "Schiff", "Schiff", false, 1, 0)),
        ("quant-aus", quantum_key(&c, QuantumPhase::Off, 0.0, "aus", "Quantum")),
        ("quant-bereit", quantum_key(&c, QuantumPhase::Ready, 0.0, "", "Quantum")),
        // The picture shows 30/160 of the ring: that much of the time is left.
        ("quant-unterwegs", quantum_key(&c30, QuantumPhase::Travelling, 1.0 - 30.0 / 160.0, "2:08", "Quantum")),
        ("quant-kuehlt", quantum_key(&c20, QuantumPhase::Cooling, 20.0 / 70.0, "kühlt ab", "Quantum")),
    ]
}

fn tabs(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

/// The fields of the dials in the state the reference script puts the page in: calm, the clock at 7.
fn dial_cases() -> Vec<(String, String)> {
    use dials::*;
    let c = ctx();
    let t = c.t;
    let mut out: Vec<(String, String)> = Vec::new();
    let mut add = |name: &str, svg: String| out.push((format!("dial-{name}"), svg));
    let fps_series: Vec<f64> = (0..40).map(|i| round(68.0 + 6.0 * (i as f64 * 0.21).sin())).collect();
    let trace_units: Vec<f64> = (0..40).map(|i| 10.0 + 8.0 * (i as f64 / 6.0).sin()).collect();

    // The pilot.
    let pilot_tabs = tabs(&["Pilot", "Gesetz", "Sitz"]);
    let pilot_in = |crime: u8, armistice: bool, on_foot: bool| PilotIn {
        name: "Xharig".into(),
        crime: Some(crime),
        territory: "UEE".into(),
        armistice: Some(armistice),
        seat: "Pilot".into(),
        seat_line: "Platz 1 · Flugmodus".into(),
        on_foot,
    };
    let dial = |tabs: &[String], tab: usize, adjusts: bool| Dial {
        ctx: &c,
        tabs: Box::leak(tabs.to_vec().into_boxed_slice()),
        tab,
        adjusts,
    };
    add("pilot-pilot", pilot(&dial(&pilot_tabs, 0, false), &pilot_in(0, true, false), 0));
    add("pilot-leiter", pilot(&dial(&pilot_tabs, 0, false), &pilot_in(0, true, false), 1));
    add("pilot-gesetz", pilot(&dial(&pilot_tabs, 1, false), &pilot_in(0, true, false), 0));
    let wanted = pilot(&dial(&pilot_tabs, 0, false), &pilot_in(3, false, false), 0);
    assert!(wanted.contains("CS 3"), "{wanted}");
    add("pilot-gesucht", wanted);
    add("pilot-gesetz-gesucht", pilot(&dial(&pilot_tabs, 1, false), &pilot_in(3, false, false), 0));
    add("pilot-fuss", pilot(&dial(&pilot_tabs, 2, false), &pilot_in(0, true, true), 0));

    // The place and the travel.
    let place_tabs = tabs(&["Ort", "Reise"]);
    let place_in = |zoom: usize, armistice: bool, entered: bool| {
        let (name, line) =
            [("Seraphim", "Station · Crusader"), ("Crusader", "Planet · Stanton"), ("Stanton", "Sternsystem")][zoom];
        PlaceIn { name: name.into(), line: line.into(), zoom, armistice: Some(armistice), entered }
    };
    add("ort-station", place(&dial(&place_tabs, 0, false), &place_in(0, true, false)));
    add("ort-planet", place(&dial(&place_tabs, 0, false), &place_in(1, true, false)));
    add("ort-system", place(&dial(&place_tabs, 0, false), &place_in(2, true, false)));
    add("ort-betreten", place(&dial(&place_tabs, 0, false), &place_in(0, true, true)));
    add("ort-gefahr", place(&dial(&place_tabs, 0, false), &place_in(0, false, false)));
    let phases = [
        ("aus", QuantumPhase::Off, 60.0),
        ("laedt", QuantumPhase::Charging, 70.0),
        ("geladen", QuantumPhase::Charged, 35.0),
        ("bereit", QuantumPhase::Ready, 90.0),
        ("ausrichten", QuantumPhase::Aligning, 25.0),
        ("unterwegs", QuantumPhase::Travelling, 160.0),
        ("gleichda", QuantumPhase::Arriving, 45.0),
        ("angekommen", QuantumPhase::Arrived, 30.0),
        ("kuehlt", QuantumPhase::Cooling, 70.0),
    ];
    let travel_in = |phase: QuantumPhase, v: f64, zoom: usize| {
        let way = match phase {
            QuantumPhase::Travelling => Some(0.8 * v),
            QuantumPhase::Arriving => Some(0.8 + 0.2 * v),
            _ => None,
        };
        let left = match phase {
            QuantumPhase::Travelling => Some(134.0 * (1.0 - v) + 20.0),
            QuantumPhase::Arriving => Some(20.0 * (1.0 - v)),
            _ => None,
        };
        TravelIn {
            phase,
            v,
            destination: "Hurston".into(),
            left,
            way,
            zoom_lines: [format!("noch {} Mio. km", round(42.0 * (1.0 - v))), "Tempo 0,20 c".into(), String::new()],
            zoom,
            eta: "2:14 min".into(),
            charge: (v * 2.0).min(1.0),
            align: (v * 2.0 - 1.0).max(0.0),
            cool: Some(v),
        }
    };
    for (name, phase, length) in phases {
        let v = (0.55 + 0.1 * (t * 0.05).sin()).min(1.0);
        let _ = length;
        add(&format!("reise-{name}"), travel(&dial(&place_tabs, 1, false), &travel_in(phase, v, 0)));
    }
    add("reise-zoom1", travel(&dial(&place_tabs, 1, false), &travel_in(QuantumPhase::Travelling, 0.6, 1)));
    add("reise-zoom2", travel(&dial(&place_tabs, 1, false), &travel_in(QuantumPhase::Travelling, 0.6, 2)));

    // The contract.
    let contract_tabs = tabs(&["Auftrag", "Ziel"]);
    let contract_in = |urgent: bool| ContractIn {
        title: Some("Kopfgeld mittel".into()),
        giver: None,
        reward: None,
        goals: Some((3, 4)),
        left: if urgent { "0:48" } else { "12:40" }.into(),
        urgent,
        objective: "Finde das Bergungsteam".into(),
        since: 0.0,
        banner: None,
    };
    for (name, first, second, attention) in [
        ("neu", "Neues Ziel", "Bergungsteam finden", true),
        ("erledigt", "Ziel erledigt", "3 von 4", false),
        ("fertig", "Auftrag fertig", "+84.000 aUEC", false),
    ] {
        let banner = Banner { first: first.into(), second: second.into(), attention };
        add(
            &format!("auftrag-{name}"),
            contract(
                &dial(&tabs(&["Auftrag", "Ziel"]), 0, false),
                &ContractIn { banner: Some(banner), ..contract_in(false) },
            ),
        );
    }
    add("auftrag-0", contract(&dial(&contract_tabs, 0, false), &contract_in(false)));
    add("auftrag-ziel", contract(&dial(&contract_tabs, 1, false), &contract_in(false)));
    add("auftrag-knapp", contract(&dial(&contract_tabs, 0, false), &contract_in(true)));
    add("auftrag-kein", contract(&dial(&contract_tabs, 0, false), &ContractIn { title: None, ..contract_in(false) }));

    // The instruments.
    let instr_tabs = tabs(&["Alles", "Kurs", "Tempo", "Höhe", "Luft", "G-Kraft"]);
    let heading = (274.0 + 12.0 * (t * 0.04).sin() + 360.0) % 360.0;
    let instr_in = InstrIn {
        heading: Some(heading),
        speed: "216".into(),
        speed_note: "m/s · Limit 480".into(),
        speed_trace: trace_units.clone(),
        altitude: "12,4".into(),
        altitude_unit: "km".into(),
        climb: Some(18.0),
        climb_text: "+18".into(),
        density: "1,20".into(),
        density_share: 168.0 / 174.0,
        density_word: "dicht".into(),
        g: Some(1.0),
        g_text: "1,0".into(),
        g_most: "2,1".into(),
    };
    for (i, name) in ["alles", "kurs", "tempo", "hoehe", "luft", "g"].iter().enumerate() {
        add(&format!("instr-{name}"), instruments(&dial(&instr_tabs, i, false), &instr_in));
    }

    // The ship.
    let ship_tabs = tabs(&["Schiff", "Abwehr", "Tank", "Waffen"]);
    let ship_in = |shield: Option<f64>, sides: [f64; 4], hydrogen: f64, charging: bool, name: Option<&str>| ShipIn {
        name: name.map(String::from),
        shield,
        sides,
        hull: Some(100.0),
        hydrogen: Some(hydrogen),
        quantum: Some(82.0),
        charging,
        countermeasures: "24".into(),
        jammers: "6".into(),
        group: "Alle".into(),
        maker: None,
        weapons: Vec::new(),
    };
    let fine = ship_in(Some(100.0), [100.0; 4], 64.0, false, Some("Gladius"));
    for (i, name) in ["schiff", "abwehr", "tank", "waffen"].iter().enumerate() {
        add(&format!("schiff-{name}"), ship(&dial(&ship_tabs, i, false), &fine));
    }
    let gone = ship_in(Some(0.0), [0.0; 4], 64.0, false, Some("Gladius"));
    add("schiff-weg", ship(&dial(&ship_tabs, 0, false), &gone));
    add("schiff-weg-abwehr", ship(&dial(&ship_tabs, 1, false), &gone));
    let v = (t * 1.5) % 140.0;
    let charging = ship_in(Some(v), [v, v * 0.8, v * 0.9, v * 0.7], 64.0, true, Some("Gladius"));
    add("schiff-laedt", ship(&dial(&ship_tabs, 1, false), &charging));
    let low = ship_in(Some(100.0), [100.0; 4], 9.0, false, Some("Gladius"));
    add("schiff-leer", ship(&dial(&ship_tabs, 2, false), &low));
    add("schiff-kein", ship(&dial(&ship_tabs, 0, false), &ship_in(None, [0.0; 4], 0.0, false, None)));
    // With the maker and the weapons named, both stand on the field.
    let mut named = ship_in(Some(100.0), [100.0; 4], 64.0, false, Some("Gladius"));
    named.maker = Some("Aegis Dynamics".into());
    named.weapons = ["Panther", "Panther", "Tarantula", "Mantis"].map(String::from).to_vec();
    let front = ship(&dial(&ship_tabs, 0, false), &named);
    assert!(front.contains("Aegis Dynamics") && front.contains("Gladius"), "{front}");
    let guns = ship(&dial(&ship_tabs, 3, false), &named);
    assert!(guns.contains("2× Panther") && guns.contains("Tarantula +1") && !guns.contains("Mantis"), "{guns}");

    // The performance.
    let fps_tabs = tabs(&["FPS", "Last", "Netz", "Spiel"]);
    let performance_in = |game: Game| PerformanceIn {
        game,
        fps: Some(68.0),
        series: fps_series.clone(),
        load: vec![
            ("CPU".into(), "74".into(), 74.0),
            ("GPU".into(), "68".into(), 68.0),
            ("Speicher".into(), "75".into(), 75.0),
        ],
        ping: "34".into(),
        server: "28".into(),
        status_line: "Server 28 FPS · 34 ms".into(),
        note: None,
    };
    for (i, name) in ["fps", "last", "netz", "spiel"].iter().enumerate() {
        add(&format!("fps-{name}"), performance(&dial(&fps_tabs, i, false), &performance_in(Game::Running)));
    }
    add("fps-aus", performance(&dial(&fps_tabs, 0, false), &performance_in(Game::Off)));

    // VerseKit.
    let verse_tabs = tabs(&["Kontostand", "Exec-Hangar", "Raffinerie", "Bereit"]);
    let verse_in = [
        VerseIn { value: "27,1 M".into(), line: "heute +1,2 M".into(), tone: Tone::White },
        VerseIn { value: "8:30".into(), line: "bis er öffnet".into(), tone: Tone::Orange },
        VerseIn { value: "5:00".into(), line: "Laranit fertig".into(), tone: Tone::White },
        VerseIn { value: "Alles bereit".into(), line: "Spiel erkannt".into(), tone: Tone::Main },
    ];
    for (i, name) in ["konto", "exec", "raffinerie", "bereit"].iter().enumerate() {
        add(&format!("vk-{name}"), verse(&dial(&verse_tabs, i, false), &verse_in[i]));
    }

    // The dials that adjust or choose.
    let value = Adjust::Value { value: "41".into(), share: Some(0.41) };
    let choice = |names: &[&str]| Adjust::Choice { name: names[0].into(), position: Some((0, names.len())) };
    let power_tabs = tabs(&["Strom Waffen", "Strom Antrieb", "Strom Schilde", "Schild V/H", "Kühler"]);
    let target_tabs = tabs(&["Feinde", "Im Blick", "Unterziel"]);
    add("regler-strom", adjust(&dial(&power_tabs, 0, true), &value));
    add("regler-schild", adjust(&dial(&power_tabs, 3, true), &value));
    add("regler-feinde", adjust(&dial(&target_tabs, 0, true), &choice(&["Gladius", "Cutlass", "Buccaneer"])));
    add("regler-blick", adjust(&dial(&target_tabs, 1, true), &choice(&["Gladius", "Hull C"])));
    add("regler-unterziel", adjust(&dial(&target_tabs, 2, true), &choice(&["Antrieb", "Schild", "Waffe"])));
    add("regler-raketen", adjust(&dial(&tabs(&["Raketen"]), 0, true), &value));
    add(
        "regler-turm",
        adjust(&dial(&tabs(&["Fernturm", "Feinde"]), 0, true), &choice(&["Turm 1", "Turm 2", "Turm 3"])),
    );
    add("regler-waffe", adjust(&dial(&tabs(&["Waffe", "Visier"]), 0, true), &choice(&["P4-AR", "Arclight", "Messer"])));
    let laser = Adjust::Value { value: "52".into(), share: Some(0.52) };
    add("regler-laser", adjust(&dial(&tabs(&["Laser", "Kamera"]), 0, true), &laser));
    out
}

/// The pager (the page key named `›`) shows a mark of at least a quarter of the key, above its dots.
#[test]
fn the_pager_key_shows_a_large_arrow() {
    let picture = render(&side_key(&ctx(), "›", "", true, 6, 0), 144, 144).expect("picture");
    // The dark pixels of the mark: inside the frame, above the dots.
    let rows: Vec<u32> =
        (16..104).filter(|y| (40..104).any(|x| picture.pixel(x, *y).is_some_and(|p| p.green() < 120))).collect();
    let height = rows.last().map_or(0, |last| last - rows[0] + 1);
    assert!(height >= 36, "the arrow is {height} pixels high");
}

/// The dots of a page key, from left to right: centre, radius and opacity of each.
fn dots_of(svg: &str) -> Vec<(f64, f64, String)> {
    svg.split("<circle ")
        .skip(1)
        .map(|circle| {
            let of = |name: &str| circle.split(&format!("{name}=\"")).nth(1).and_then(|r| r.split('"').next());
            let number = |name: &str| of(name).and_then(|v| v.parse::<f64>().ok()).expect("number");
            (number("cx"), number("r"), of("opacity").expect("opacity").to_owned())
        })
        .collect()
}

/// The row of dots of a page key stays inside the key and clear of the corner bracket at the bottom right
/// (its stroke starts at 134), no dot covers another, and up to eight dots stand 16 apart.
#[test]
fn the_dots_of_a_page_key_stay_inside_the_key() {
    for count in 1..=12u8 {
        for here in 0..count {
            let dots = dots_of(&side_key(&ctx(), "Flug", "Kampf", true, count, here));
            assert_eq!(dots.len(), usize::from(count));
            for (at, (cx, r, opacity)) in dots.iter().enumerate() {
                assert!(
                    cx - r >= 11.0 && cx + r <= 133.0,
                    "{count} dots: dot {at} reaches from {} to {}",
                    cx - r,
                    cx + r
                );
                assert_eq!(opacity == "1", at == usize::from(here), "{count} dots: dot {at}");
                assert!(*r >= 3.4, "{count} dots: dot {at} is too small");
            }
            for pair in dots.windows(2) {
                assert!(pair[1].0 - pair[0].0 - pair[0].1 - pair[1].1 >= 1.5, "{count} dots touch");
            }
            let middle = (dots[0].0 + dots[dots.len() - 1].0) / 2.0;
            assert!((middle - 72.0).abs() < 0.1, "{count} dots: the row is centred at {middle}");
            assert_eq!(dots[usize::from(here)].1, 4.5, "the current dot keeps its size");
            if count <= 8 {
                assert!(dots.iter().all(|d| d.1 == 4.5));
                assert!(dots.windows(2).all(|p| (p[1].0 - p[0].0 - 16.0).abs() < 0.1));
            }
        }
    }
}

/// The fields of the dials are the fields of the page.
#[test]
fn the_fields_of_the_dials_are_the_fields_of_the_page() {
    let mut worst = Vec::new();
    // These fields stand apart from the page on purpose (more room between marks, names and numbers); the test
    // `the_texts_and_marks_of_the_contract_and_the_instruments_keep_apart` checks them. The wanted player field names
    // the level („CS 3“) where the page has the bare word.
    let own = ["dial-auftrag-0", "dial-auftrag-knapp", "dial-instr-alles", "dial-pilot-gesucht"];
    for (name, svg) in dial_cases().into_iter().filter(|(name, _)| !own.contains(&name.as_str())) {
        let (count, all, block) = differing_full(&name, &svg, FUZZ);
        let share = count as f64 / all as f64;
        println!(
            "{name:26} {count:5} of {all} pixels differ ({:.2} %), worst square {:.0} %",
            share * 100.0,
            block * 100.0
        );
        if share > DIAL_SHARE || block > BLOCK_SHARE {
            worst.push(format!("{name}: {count}, square {:.0} %", block * 100.0));
        }
    }
    assert!(worst.is_empty(), "fields that differ from the page: {worst:?}");
}

/// Names stay readable: never smaller than the smallest writing, two lines at a space, then „…“; readings have at
/// most two decimals, and the line of the balance takes the colour of its sign.
#[test]
fn a_long_name_takes_two_lines_and_the_balance_says_its_sign_in_colour() {
    use dials::*;
    assert_eq!(name_lines("Ada", 112.0, 34.0), (vec!["Ada".to_string()], 34.0));
    let (lines, size) = name_lines("People's Alliance of Levski and beyond", 80.0, 30.0);
    assert_eq!(lines.len(), 2);
    assert!(size >= 15.0, "{size}");
    assert!(lines[1].ends_with('…'), "{lines:?}");
    assert!(lines.iter().all(|l| l.chars().count() as f64 * 0.56 * size <= 80.0), "{lines:?}");

    // Another main colour: the green of money that came in stays.
    let c = Ctx { g: "#5bb8ff".to_string(), t: 0.0 };
    let tabs_in = tabs(&["Kontostand", "Exec-Hangar", "Raffinerie", "Bereit"]);
    let d = Dial { ctx: &c, tabs: &tabs_in, tab: 0, adjusts: false };
    let shown = |line: &str| verse(&d, &VerseIn { value: "27 M".into(), line: line.into(), tone: Tone::White });
    assert!(shown("heute +1,2 M").contains(&format!(r#"fill="{GAIN}""#)));
    assert!(shown("heute −1,2 M").contains(&format!(r#"fill="{R}""#)));
    for plain in ["heute 0", ""] {
        let svg = shown(plain);
        assert!(!svg.contains(&format!(r#"fill="{GAIN}""#)) && !svg.contains(&format!(r#"fill="{R}""#)), "{plain}");
    }

    let fps = tabs(&["FPS", "Last", "Netz", "Spiel"]);
    let performing = PerformanceIn {
        game: Game::Running,
        fps: Some(60.0),
        series: vec![53.012_345, 74.999],
        load: Vec::new(),
        ping: String::new(),
        server: String::new(),
        status_line: String::new(),
        note: None,
    };
    let svg = performance(&Dial { ctx: &c, tabs: &fps, tab: 0, adjusts: false }, &performing);
    assert!(svg.contains("min 53,01 · max 75<"), "{svg}");
}

/// A test that cannot fail checks nothing: a field in another colour and a field with another word must show.
#[test]
fn the_giver_of_a_contract_stands_only_under_a_title_of_one_line() {
    use dials::*;
    let c = ctx();
    let names = tabs(&["Auftrag", "Ziel"]);
    let field = |title: &str| {
        let shown = ContractIn {
            title: Some(title.into()),
            giver: Some("Covalex".into()),
            reward: None,
            goals: Some((1, 2)),
            left: "12:40".into(),
            urgent: false,
            objective: "Gehe".into(),
            since: 0.0,
            banner: None,
        };
        contract(&Dial { ctx: &c, tabs: &names, tab: 0, adjusts: false }, &shown)
    };
    assert!(field("Kopfgeld mittel").contains(">Covalex<"));
    assert!(!field("Eine sehr lange Lieferung nach Lorville und zurück").contains("Covalex"));
}

#[test]
fn a_changed_field_makes_the_comparison_fail() {
    use dials::*;
    let c = ctx();
    let tabs_in = tabs(&["Kontostand", "Exec-Hangar", "Raffinerie", "Bereit"]);
    let d = Dial { ctx: &c, tabs: &tabs_in, tab: 0, adjusts: false };
    let other = VerseIn { value: "27,2 M".into(), line: "heute +1,2 M".into(), tone: Tone::White };
    let (count, all) = differing("dial-vk-konto", &verse(&d, &other), FUZZ);
    assert!(count as f64 / all as f64 > 0.005, "a changed digit must show, not just {count} pixels");
    let main = Ctx { g: "#5bb8ff".to_string(), t: 7.0 };
    let d = Dial { ctx: &main, tabs: &tabs_in, tab: 0, adjusts: false };
    let same = VerseIn { value: "27,1 M".into(), line: "heute +1,2 M".into(), tone: Tone::White };
    let (count, all) = differing("dial-vk-konto", &verse(&d, &same), FUZZ);
    assert!(count as f64 / all as f64 > 0.002, "a changed colour must show, not just {count} pixels");
}

/// Past a few pixels of smoothing, a picture of the plugin is the picture of the page.
#[test]
fn the_pictures_of_the_plugin_are_the_pictures_of_the_page() {
    let mut worst = Vec::new();
    for (name, svg) in cases() {
        let (count, all, block) = differing_full(name, &svg, FUZZ);
        let share = count as f64 / all as f64;
        println!(
            "{name:18} {count:5} of {all} pixels differ ({:.2} %), worst square {:.0} %",
            share * 100.0,
            block * 100.0
        );
        if share > SHARE || block > BLOCK_SHARE {
            worst.push(format!("{name}: {count}, square {:.0} %", block * 100.0));
        }
    }
    assert!(worst.is_empty(), "pictures that differ from the page: {worst:?}");
}

/// A test that cannot fail checks nothing: another colour of the main field must show.
#[test]
fn a_changed_colour_makes_the_comparison_fail() {
    let other = Ctx { g: "#5bb8ff".to_string(), t: 7.0 };
    let (count, all) = differing("schalter-an", &switch_key(&other, "Fahrwerk", true, "draußen"), FUZZ);
    assert!(count as f64 / all as f64 > 0.05, "a changed colour must differ in many pixels, not {count}");
}

/// The same for a displacement: a line of writing four pixels lower must show.
#[test]
fn a_displaced_line_makes_the_comparison_fail() {
    let svg = value_key_in(&ctx(), "Waffen", "4 / 4", "bereit", W).replace(r#"y="94""#, r#"y="98""#);
    let (count, all) = differing("wert-waffen", &svg, FUZZ);
    assert!(count as f64 / all as f64 > SHARE * 2.0, "a displaced line must differ, not just {count} pixels");
}

/// The boxes of the ink of every text and of every small mark of the picture of a dial, in the units of the page.
fn inks(svg: &str) -> Vec<(String, [f32; 4])> {
    use resvg::usvg;
    let resolvers = usvg::Resolvers { font: resolver(), ..usvg::Resolvers::default() };
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers).expect("svg");
    fn walk(group: &usvg::Group, out: &mut Vec<(String, [f32; 4])>) {
        for node in group.children() {
            match node {
                usvg::Node::Group(inner) => walk(inner, out),
                usvg::Node::Text(text) => {
                    let name = text.chunks().iter().map(|c| c.text()).collect::<String>();
                    let Some(b) = text.flattened().abs_bounding_box() else { continue };
                    out.push((name, [b.left(), b.top(), b.right(), b.bottom()]));
                }
                usvg::Node::Path(path) => {
                    // The goal marks: low boxes; the ground of the field and its stripe are taller or wider.
                    let Some(b) = path.abs_bounding_box() else { continue };
                    if b.height() >= 12.0 && b.height() <= 20.0 && b.width() <= 70.0 {
                        out.push(("mark".to_string(), [b.left(), b.top(), b.right(), b.bottom()]));
                    }
                }
                usvg::Node::Image(_) => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(tree.root(), &mut out);
    out
}

/// Saves the picture of a field for looking at it, where `VERSEKIT_DECK_BILDER` names a folder.
fn keep(name: &str, svg: &str) {
    if let Some(out) = std::env::var_os("VERSEKIT_DECK_BILDER") {
        let _ = std::fs::create_dir_all(&out);
        let _ = render(svg, 444, 222).expect("picture").save_png(PathBuf::from(out).join(format!("{name}.png")));
    }
}

/// The pairs that come closer than 2 units; marks among each other are one row of marks and may stand tight.
fn crowded(svg: &str) -> Vec<String> {
    const GAP: f32 = 2.0;
    let inks = inks(svg);
    let mut found = Vec::new();
    for (i, (a, x)) in inks.iter().enumerate() {
        if x[3] > 96.0 {
            found.push(format!("{a} stands on the lower edge: {x:?}"));
        }
        for (b, y) in &inks[i + 1..] {
            if a == "mark" && b == "mark" {
                continue;
            }
            if x[0] < y[2] + GAP && y[0] < x[2] + GAP && x[1] < y[3] + GAP && y[1] < x[3] + GAP {
                found.push(format!("{a} {x:?} and {b} {y:?}"));
            }
        }
    }
    found
}

/// The fields "Auftrag" and "Alles": no text touches a mark, another text or the lower edge, in both languages.
#[test]
fn the_texts_and_marks_of_the_contract_and_the_instruments_keep_apart() {
    use dials::*;
    let c = ctx();
    let mut wrong = Vec::new();
    for english in [false, true] {
        set_english(english);
        let tab_names = tabs(&["Auftrag", "Ziel"]);
        for total in [1, 2, 3, 4, 9] {
            for left in ["0:48 min", "12:40 min", "1:12:40 h", "10:00:00 h"] {
                let shown = ContractIn {
                    title: Some("Kopfgeld mittel".into()),
                    giver: Some("Eckhart Security".into()),
                    reward: None,
                    goals: Some((total - 1, total)),
                    left: left.into(),
                    urgent: false,
                    objective: "Finde das Bergungsteam".into(),
                    since: 0.0,
                    banner: None,
                };
                let svg = contract(&Dial { ctx: &c, tabs: &tab_names, tab: 0, adjusts: false }, &shown);
                let marked = format!("auftrag-{total}-{}-{}", left.replace([':', ' '], "_"), u8::from(english));
                keep(&marked, &svg);
                let found = crowded(&svg);
                if !found.is_empty() {
                    wrong.push(format!("contract {total} {left} en={english}: {found:?}"));
                }
            }
        }
        // The reward stands in the head of the field, whole, however long the title and the amount are.
        let reward = if english { "approx. 12,345,000 aUEC" } else { "ca. 12.345.000 aUEC" };
        for (name, title) in
            [("kurz", "Kopfgeld mittel"), ("lang", "Eine sehr lange Lieferung nach Lorville und zurück")]
        {
            let shown = ContractIn {
                title: Some(title.into()),
                giver: Some("Eckhart Security".into()),
                reward: Some(reward.into()),
                goals: Some((8, 9)),
                left: "10:00:00 h".into(),
                urgent: false,
                objective: "Finde das Bergungsteam".into(),
                since: 0.0,
                banner: None,
            };
            let svg = contract(&Dial { ctx: &c, tabs: &tab_names, tab: 0, adjusts: false }, &shown);
            keep(&format!("auftrag-belohnung-{name}-{}", u8::from(english)), &svg);
            assert!(svg.contains(&format!(">{reward}<")), "the reward stands whole: {svg}");
            let found = crowded(&svg);
            if !found.is_empty() {
                wrong.push(format!("reward {name} en={english}: {found:?}"));
            }
        }
        // The ship with its maker and weapons named, long names and both counts of three figures.
        let ship_tabs = tabs(&["Schiff", "Abwehr", "Tank", "Waffen"]);
        let ship_in = ShipIn {
            name: Some("F8C Lightning Executive".into()),
            shield: Some(100.0),
            sides: [100.0; 4],
            hull: Some(100.0),
            hydrogen: Some(100.0),
            quantum: Some(100.0),
            charging: false,
            countermeasures: "240".into(),
            jammers: "100".into(),
            group: "Alle".into(),
            maker: Some("Anvil Aerospace".into()),
            weapons: ["CF-337 Panther Repeater", "CF-337 Panther Repeater", "Tarantula GT-870 Mk3", "Mantis GT-220"]
                .map(String::from)
                .to_vec(),
        };
        let dial = |tab: usize| Dial { ctx: &c, tab, tabs: &ship_tabs, adjusts: false };
        for (tab, what) in [(0, "schiff"), (3, "waffen")] {
            let svg = ship(&dial(tab), &ship_in);
            keep(&format!("schiff-{what}-{}", u8::from(english)), &svg);
            let found = crowded(&svg);
            if !found.is_empty() {
                wrong.push(format!("ship {what} en={english}: {found:?}"));
            }
        }
        let instr = InstrIn {
            heading: Some(286.0),
            speed: "228".into(),
            speed_note: "m/s".into(),
            speed_trace: Vec::new(),
            altitude: "1.234".into(),
            altitude_unit: "m".into(),
            climb: Some(216.0),
            climb_text: "+216".into(),
            density: "1,20".into(),
            density_share: 0.9,
            density_word: String::new(),
            g: Some(3.4),
            g_text: "3,4".into(),
            g_most: String::new(),
        };
        let tab_names = tabs(&["Alles", "Kurs", "Tempo", "Höhe", "Luft", "G-Kraft"]);
        let svg = instruments(&Dial { ctx: &c, tabs: &tab_names, tab: 0, adjusts: false }, &instr);
        keep(&format!("alles-{}", u8::from(english)), &svg);
        let found = crowded(&svg);
        if !found.is_empty() {
            wrong.push(format!("instruments en={english}: {found:?}"));
        }
    }
    set_english(false);
    assert!(wrong.is_empty(), "{wrong:#?}");
}
