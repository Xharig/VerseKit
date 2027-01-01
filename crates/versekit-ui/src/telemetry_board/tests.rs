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

use egui::accesskit::Role;
use versekit_core::language::{Choice, set_thread_language, tf};
use versekit_core::paths::Host;
use versekit_core::pypath::Flavor;

use super::*;

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    ctx.enable_accesskit();
    ctx
}

fn texts() -> [String; 9] {
    [
        "k_nadel_loesen",
        "s_ke_tausch",
        "s_ke_ecke",
        "s_ke_ausblenden",
        "s_ke_ausgeblendet",
        "s_kt_tasten",
        "s_ke_klein",
        "s_ke_breit",
        "s_ke_hoch",
    ]
    .map(t)
}

/// One frame of tabs and board; the accesskit nodes with role, label and the middle of their place.
fn frame(ctx: &egui::Context, board: &mut TelemetryBoard, events: Vec<egui::Event>) -> Vec<(Role, String, egui::Pos2)> {
    frame_of(ctx, board, events, true)
}

/// One frame of the board alone: the card of the settings names every tile of the preset once more.
fn board_frame(
    ctx: &egui::Context,
    board: &mut TelemetryBoard,
    events: Vec<egui::Event>,
) -> Vec<(Role, String, egui::Pos2)> {
    frame_of(ctx, board, events, false)
}

fn frame_of(
    ctx: &egui::Context,
    board: &mut TelemetryBoard,
    events: Vec<egui::Event>,
    settings: bool,
) -> Vec<(Role, String, egui::Pos2)> {
    let scheme = versekit_core::theme::current();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 8000.0))),
        events,
        ..Default::default()
    };
    let words = texts();
    let large = t("s_ke_gross");
    let tile_texts = TileTexts {
        unpin: &words[0],
        swap: &words[1],
        size: &words[2],
        hide: &words[3],
        hidden: &words[4],
        keys: &words[5],
        sizes: [&words[6], &words[7], &words[8], &large],
    };
    // Both tabs of the overview in one frame: the settings with the tabs of the presets, the board, the hidden values.
    let mut output = ctx.run_ui(input, |ui| {
        if settings {
            board.show_settings(ui, scheme);
        }
        board.show(ui, scheme, &tile_texts);
        board.show_hidden(ui, scheme);
    });
    output.textures_delta.clear();
    let Some(update) = output.platform_output.accesskit_update else { return Vec::new() };
    update
        .nodes
        .iter()
        .filter_map(|(_, n)| {
            let text = n.label().or(n.value())?.to_owned();
            let b = n.bounds()?;
            Some((n.role(), text, egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)))
        })
        .collect()
}

/// The page of the overview as a picture, with the sample body: kept where `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_page_in_pictures() {
    use crate::test_picture::{dark_and_light, frame, keep};
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    for scheme in dark_and_light() {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        let mut board = TelemetryBoard::sample();
        let words = texts();
        let large = t("s_ke_gross");
        let tile_texts = TileTexts {
            unpin: &words[0],
            swap: &words[1],
            size: &words[2],
            hide: &words[3],
            hidden: &words[4],
            keys: &words[5],
            sizes: [&words[6], &words[7], &words[8], &large],
        };
        let image = frame(&ctx, scheme, egui::vec2(1000.0, 900.0), 1.0, |ui| {
            board.show_settings(ui, scheme);
            board.show(ui, scheme, &tile_texts);
        });
        let bright = image.pixels().filter(|p| p.0[..3] != image.get_pixel(0, 0).0[..3]).count();
        assert!(bright > 5_000, "{}: the page is drawn ({bright} pixels differ from the ground)", scheme.id);
        if let Some(path) = keep(&image, &format!("telemetrie-seite-{}.png", scheme.id)) {
            eprintln!("picture: {}", path.display());
        }
    }
}

fn click(at: egui::Pos2) -> Vec<egui::Event> {
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    vec![egui::Event::PointerMoved(at), press(true), press(false)]
}

fn find(nodes: &[(Role, String, egui::Pos2)], role: Role, label: &str) -> Option<egui::Pos2> {
    nodes.iter().find(|(r, l, _)| *r == role && l == label).map(|(_, _, at)| *at)
}

fn has_text(nodes: &[(Role, String, egui::Pos2)], text: &str) -> bool {
    nodes.iter().any(|(_, l, _)| l.contains(text))
}

#[test]
fn the_sample_shows_the_tabs_the_values_of_the_chosen_preset_and_the_hidden_ones() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    for tab in ["tm_preset_generell", "tm_preset_flug", "tm_preset_zu_fuss"].map(t) {
        assert!(has_text(&nodes, &tab), "tab {tab} missing");
    }
    assert!(has_text(&nodes, "1.250.000 aUEC"), "the balance of the sample");
    assert!(has_text(&nodes, "Kontostand"));
    // A hidden value of the general preset stands as a button to add it.
    assert!(find(&nodes, Role::Button, "Tempo").is_some(), "speed is hidden on the general preset");

    let flight_name = t("tm_preset_flug");
    let flight = find(&nodes, Role::Tab, &flight_name)
        .or_else(|| nodes.iter().find(|(_, l, _)| *l == flight_name).map(|(_, _, at)| *at))
        .expect("tab of the flight preset");
    frame(&ctx, &mut board, click(flight));
    for _ in 0..2 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    assert_eq!(board.chosen, 1);
    assert!(has_text(&nodes, "123 m/s"), "the speed of the sample on the flight preset");
    // The compass, added to the preset, shows the heading with its direction.
    board.board.presets[1].show("kompass");
    for _ in 0..2 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    let heading = versekit_core::telemetry::compass::shown_in(versekit_core::language::current(), 332.1);
    assert!(has_text(&nodes, &heading), "the compass tile: {nodes:?}");
}

#[test]
fn a_hidden_value_comes_onto_the_preset_with_one_click_and_the_plus_adds_an_own_preset() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    let mut nodes = frame(&ctx, &mut board, Vec::new());
    nodes = if nodes.is_empty() { frame(&ctx, &mut board, Vec::new()) } else { nodes };
    let speed = find(&nodes, Role::Button, "Tempo").expect("speed among the hidden");
    frame(&ctx, &mut board, click(speed));
    assert!(board.board.presets[0].contains("tempo"));

    let nodes = frame(&ctx, &mut board, Vec::new());
    let plus = find(&nodes, Role::Button, &t("tm_neu_h")).expect("the plus");
    frame(&ctx, &mut board, click(plus));
    assert_eq!(board.board.presets.len(), 4);
    assert_eq!(board.chosen, 3);
    assert_eq!(board.board.presets[3].kind, Kind::Own);

    // Deleting the own preset can be taken back.
    let nodes = frame(&ctx, &mut board, Vec::new());
    let delete = find(&nodes, Role::Button, &t("tm_loeschen")).expect("the delete button");
    frame(&ctx, &mut board, click(delete));
    assert_eq!(board.board.presets.len(), 3);
    let nodes = frame(&ctx, &mut board, Vec::new());
    let back = find(&nodes, Role::Button, &t("tm_rueckgaengig")).expect("the way back");
    frame(&ctx, &mut board, click(back));
    assert_eq!(board.board.presets.len(), 4);
    assert_eq!(board.board.presets[3].kind, Kind::Own);
    assert_eq!(board.chosen, 3);
}

/// The biometrics card stands above the tiles: the figure named with the health, each piece with its name and the
/// bed it needs, the bed of the worst injury below, the strip of five fields under it; its switch takes it away.
#[test]
fn the_biometrics_card_shows_the_figure_its_injuries_and_the_values_beside_it() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = board_frame(&ctx, &mut board, Vec::new());
    }
    let figure_name = tf("tm_bio_figur", &[("0", Arg::from("100 %"))]);
    let hurt = |part: &str, tier: i64| tf("tm_bio_punkt", &[("0", Arg::from(t(part))), ("1", Arg::from(tier))]);
    assert!(find(&nodes, Role::Image, &figure_name).is_some(), "the figure: {nodes:?}");
    assert!(has_text(&nodes, &hurt("tm_bio_linker_arm", 3)), "the hurt arm");
    assert!(has_text(&nodes, &hurt("tm_bio_rumpf", 2)), "chest and belly are the torso");
    assert!(has_text(&nodes, &tf("tm_bio_heil", &[("0", Arg::from(t("tm_bio_kopf")))])), "an unhurt part says so");
    assert!(has_text(&nodes, &tf("tm_bio_bett", &[("0", Arg::from(2))])), "the worst injury below the figure");
    // The strip under the figure begins with health, body temperature, pulse, side by side; no large tiles from the
    // start.
    let figure = find(&nodes, Role::Image, &figure_name).unwrap();
    let field = |key: &str| {
        let name = t(key);
        nodes.iter().find(|(_, l, _)| l.starts_with(&format!("{name}: "))).map(|(_, _, at)| *at)
    };
    let (health, pulse, warmth) =
        (field("tm_w_gesundheit").unwrap(), field("tm_w_puls").unwrap(), field("tm_w_koerpertemperatur").unwrap());
    assert!(health.y > figure.y && (health.y - pulse.y).abs() < 1.0 && (pulse.y - warmth.y).abs() < 1.0);
    assert!(health.x < warmth.x && warmth.x < pulse.x, "{health:?} {warmth:?} {pulse:?}");
    assert!(board.card.left.is_empty() && board.card.right.is_empty());
    // Switched off, the card goes; switched on, it comes back.
    let nodes = frame(&ctx, &mut board, Vec::new());
    let nodes = if nodes.is_empty() { frame(&ctx, &mut board, Vec::new()) } else { nodes };
    let switch = find(&nodes, Role::CheckBox, &t("tm_bio_zeigen"))
        .or_else(|| nodes.iter().find(|(_, l, _)| *l == t("tm_bio_zeigen")).map(|(_, _, at)| *at))
        .expect("the switch of the card");
    frame(&ctx, &mut board, click(switch));
    let mut nodes = Vec::new();
    for _ in 0..2 {
        nodes = board_frame(&ctx, &mut board, Vec::new());
    }
    assert!(!board.card.on);
    assert!(find(&nodes, Role::Image, &figure_name).is_none(), "the card is gone");
}

/// The body of the figure keeps the colour of the scheme and warns only once the health is under its threshold; a
/// hurt part takes the colour of the bed it needs.
#[test]
fn the_figure_takes_the_colour_of_the_health_and_the_points_that_of_the_bed() {
    let scheme = versekit_core::theme::by_id("original").expect("scheme");
    let limits = Limits::default();
    let tint = |health| crate::biometrics_card::health_tint(scheme, health, &limits);
    let well = crate::biometrics_card::healthy_colour(scheme);
    assert_eq!(tint(Some(1.0)), well);
    assert_eq!(tint(Some(0.45)), well, "above the threshold");
    assert_eq!(tint(Some(0.2)), color(ORANGE));
    assert_eq!(tint(Some(0.1)), color(scheme.red));
    assert_eq!(tint(None), well);
    use crate::biometrics_card::tier_tone;
    assert_eq!((tier_tone(3), tier_tone(2), tier_tone(1)), (Tone::Yellow, Tone::Orange, Tone::Red));
}

/// A value that is well and the green end of a scale take the good green of the scheme, in every scheme; in a
/// scheme whose accent is no green (orange, red, yellow) that is not the accent, and it stands apart from every
/// warning the ring may show.
#[test]
fn a_good_value_takes_the_good_green_of_the_scheme() {
    for scheme in versekit_core::theme::schemes() {
        assert_eq!(tone_colour(scheme, Tone::Accent), scheme.good, "{}", scheme.id);
        assert_eq!(tone_colour(scheme, Tone::Green), scheme.good, "{}", scheme.id);
        let good = tone_colour(scheme, Tone::Accent);
        for warning in [Tone::Yellow, Tone::Orange, Tone::Red] {
            let apart = good.distance(tone_colour(scheme, warning));
            assert!(apart >= versekit_core::theme::GOOD_APART, "{}: good {apart:.1} from {warning:?}", scheme.id);
        }
        let well = scale_colour(scheme, &look::PRESSURE, 0.5);
        assert_eq!(well, scheme.good, "{}: the middle of the pressure is the good green", scheme.id);
    }
    for id in ["krt", "glut", "kontrast"] {
        let scheme = versekit_core::theme::by_id(id).expect("scheme");
        assert_ne!(tone_colour(scheme, Tone::Accent), scheme.accent, "{id}");
    }
}

/// A value the game does not send shows no tile while the switch is on (overview and overlay), stays on the preset,
/// and is back as soon as it comes; switched off, every tile shows.
#[test]
fn empty_tiles_are_left_out_while_the_switch_is_on_and_come_back_with_their_value() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    // On real data in a throwaway folder: the sample would fill its values again every frame.
    let folder = versekit_core::testdir::Dir::new("telemetrie-leer");
    let host = made_up_host(&folder);
    let mut board = TelemetryBoard::with_files(&Paths::new(host));
    assert!(board.board.hide_empty, "on as shipped");
    let balance = t("tm_w_konto");
    let keys: Vec<String> = board.board.presets[0].tiles.iter().map(|tile| tile.key.clone()).collect();
    // The game is read, but sends no value yet.
    board.reader = Some(Reader::quiet(Link::Reading));
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = board_frame(&ctx, &mut board, Vec::new());
    }
    assert!(has_text(&nodes, &t("tm_leer_wartet")), "one sentence instead of empty tiles: {nodes:?}");
    assert!(!has_text(&nodes, &balance), "no tile of the balance without its value");
    let kept: Vec<String> = board.board.presets[0].tiles.iter().map(|tile| tile.key.clone()).collect();
    assert_eq!(kept, keys, "the values stay on the preset");
    let (state, _) = board.snapshot();
    let overlay = |board: &TelemetryBoard| {
        dashboard_of(&board.board, 0, &state, Link::Reading, Instant::now(), &Limits::default(), false).tiles.len()
    };
    assert_eq!(overlay(&board), 0, "the overlay leaves them out too");
    // Switched off: every tile, with its dash.
    board.board.hide_empty = false;
    for _ in 0..3 {
        nodes = board_frame(&ctx, &mut board, Vec::new());
    }
    assert!(has_text(&nodes, &balance) && !has_text(&nodes, &t("tm_leer_wartet")), "{nodes:?}");
    assert_eq!(overlay(&board), keys.len());
    // Switched on again, the values come: the tiles are back.
    board.board.hide_empty = true;
    board.reader = Some(Reader::sample());
    for _ in 0..3 {
        // The values of the sample hold for a moment only: taken again before each frame, a slow run never sees them gone.
        board.reader.as_ref().expect("sample").refresh_sample(Instant::now());
        nodes = board_frame(&ctx, &mut board, Vec::new());
    }
    assert!(has_text(&nodes, "1.250.000 aUEC"), "the balance is back with its value: {nodes:?}");
    assert!(!has_text(&nodes, &t("tm_leer_wartet")));
}

/// Sitting down chooses the flight preset, getting up the one on foot; a preset chosen by hand stays until the seat
/// changes again; switched off, nothing follows.
#[test]
fn the_preset_follows_the_seat_and_a_preset_chosen_by_hand_stays_until_the_next_change() {
    let mut board = TelemetryBoard::sample();
    let at = |board: &TelemetryBoard, kind| board.board.presets.iter().position(|p| p.kind == kind).unwrap();
    let (flight, on_foot) = (at(&board, Kind::Flight), at(&board, Kind::OnFoot));
    let start = Instant::now();
    let step = |board: &mut TelemetryBoard, seat, seconds: u64| {
        board.follow_seat(Some(seat), start + std::time::Duration::from_secs(seconds));
    };
    // On foot from the start: the first seat seen changes nothing.
    step(&mut board, Seat::None, 0);
    step(&mut board, Seat::None, 1);
    assert_eq!(board.chosen, 0);
    step(&mut board, Seat::Ship, 2);
    step(&mut board, Seat::Ship, 3);
    assert_eq!(board.chosen, flight, "seated in a ship: the flight preset");
    // Chosen by hand: it stays while the seat stays.
    board.chosen = 0;
    step(&mut board, Seat::Ship, 4);
    assert_eq!(board.chosen, 0, "the own choice stays");
    step(&mut board, Seat::None, 5);
    step(&mut board, Seat::None, 6);
    assert_eq!(board.chosen, on_foot, "out of the seat: the preset on foot");
    // Switched off: the seat leads nowhere.
    board.board.follow_seat = false;
    step(&mut board, Seat::Ground, 7);
    step(&mut board, Seat::Ground, 8);
    assert_eq!(board.chosen, on_foot);
}

/// The biometrics card stands at the top left of the board and the tiles right of it; a smaller card lets them move
/// left, a card switched off gives them the whole width; a card smaller than a tile shows the figure alone.
#[test]
fn the_biometrics_card_stands_at_the_top_left_and_the_tiles_beside_it() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    let figure_name = tf("tm_bio_figur", &[("0", Arg::from("100 %"))]);
    let balance = t("tm_w_konto");
    // The figure and the name of the first tile of the general preset, after the layout settled.
    let places = |board: &mut TelemetryBoard| {
        let mut nodes = Vec::new();
        for _ in 0..4 {
            nodes = board_frame(&ctx, board, Vec::new());
        }
        let figure = find(&nodes, Role::Image, &figure_name);
        let named = format!("{balance}: ");
        let tile = nodes
            .iter()
            .find(|(_, l, _)| l.starts_with(&named))
            .map(|(_, _, at)| *at)
            .unwrap_or_else(|| panic!("the tile of the balance: {nodes:?}"));
        (figure, tile, nodes)
    };
    assert_eq!((board.card.width_halves, board.card.height_halves), (4, 6), "two cells wide, three rows high");
    let (figure, beside, nodes) = places(&mut board);
    let figure = figure.expect("the figure on the card");
    assert!(beside.x > figure.x, "the first tile stands right of the card: {figure:?} {beside:?}");
    assert!(
        (beside.y - figure.y).abs() < tiles::TILE_ROW_HEIGHT * 2.0,
        "in the rows of the card: {figure:?} {beside:?}"
    );
    let hurt = tf("tm_bio_punkt", &[("0", Arg::from(t("tm_bio_linker_arm"))), ("1", Arg::from(3))]);
    assert!(has_text(&nodes, &hurt), "a large card names each piece");
    // Half a cell wide and high: the figure alone, the tiles move left.
    board.card.width_halves = 1;
    board.card.height_halves = 1;
    let (small, nearer, nodes) = places(&mut board);
    assert!(small.is_some(), "the figure stays on a small card");
    assert!(nearer.x < beside.x, "the tiles move left beside a smaller card: {nearer:?} {beside:?}");
    assert!(!has_text(&nodes, &hurt), "a small card shows the figure alone");
    // Switched off: no card, the tiles begin at the left.
    board.card.on = false;
    let (none, left, _) = places(&mut board);
    assert!(none.is_none() && left.x < nearer.x, "{left:?} {nearer:?}");
}

/// One frame of the board alone, `width` wide; every text drawn with its place and size.
fn drawn_texts(ctx: &egui::Context, board: &mut TelemetryBoard, width: f32) -> Vec<(String, egui::Rect)> {
    fn collect(shape: &egui::Shape, into: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(text) => {
                into.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2())));
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    let scheme = versekit_core::theme::current();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 3000.0))),
        ..Default::default()
    };
    let words = texts();
    let large = t("s_ke_gross");
    let tile_texts = TileTexts {
        unpin: &words[0],
        swap: &words[1],
        size: &words[2],
        hide: &words[3],
        hidden: &words[4],
        keys: &words[5],
        sizes: [&words[6], &words[7], &words[8], &large],
    };
    // The tabs first: they keep the values of the sample fresh, also on a slow machine.
    let mut output = ctx.run_ui(input, |ui| {
        board.show_tabs(ui, scheme);
        board.show(ui, scheme, &tile_texts);
    });
    output.textures_delta.clear();
    let mut drawn = Vec::new();
    output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut drawn));
    drawn
}

/// Tiles of one cell: each shows its value whole and never a name cut with "…", in German and English; beside the
/// card of two cells by three they fill the rows of the card before any stands below it.
#[test]
fn the_smallest_tiles_show_their_value_whole_and_fill_the_rows_beside_the_card() {
    let _guard = crate::language_lock();
    let ctx = context();
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        let mut board = TelemetryBoard::sample();
        for tile in &mut board.board.presets[0].tiles {
            tile.cells = (1, 1);
        }
        // Every width from narrow to wide, so the cells take every width between their least and the next column.
        for width in (700..=1700).step_by(15).map(|w| w as f32) {
            let mut drawn = Vec::new();
            crate::tiles::drawn_tiles::take();
            for _ in 0..3 {
                drawn = drawn_texts(&ctx, &mut board, width);
            }
            // Read at one time, with the sample taken again at it: a slow run never finds the values gone.
            let now = Instant::now();
            board.reader.as_ref().expect("sample").refresh_sample(now);
            let (state, _) = board.snapshot();
            let tiles: Vec<egui::Rect> = crate::tiles::drawn_tiles::take().iter().map(|d| d.tile).collect();
            let tiles = &tiles[tiles.len() - board.board.presets[0].tiles.len()..];
            assert!(drawn.iter().all(|(text, _)| !text.contains('…')), "{choice:?} {width}: nothing cut: {drawn:?}");
            // Whatever a tile writes stands whole in it.
            for (text, place) in &drawn {
                if let Some(tile) = tiles.iter().find(|tile| tile.contains(place.center())) {
                    assert!(tile.expand(0.5).contains_rect(*place), "{choice:?} {width}: {text} out of its tile");
                }
            }
            for key in ["konto", "gesundheit", "aussentemperatur"] {
                let entry = catalog::entry(key).unwrap();
                // Whole where it fits, else short: either way not cut.
                let reading = state.read(entry, now).expect("the sample sends it");
                let (whole, short) = (catalog::shown(entry, &reading), short_value(entry, &reading));
                let found = drawn.iter().any(|(text, place)| {
                    (*text == whole || *text == short) && tiles.iter().any(|tile| tile.contains(place.center()))
                });
                assert!(found, "{choice:?} {width}: the value {whole} / {short} of {key} in its tile: {drawn:?}");
            }
            if width == 1200.0 {
                // The six tiles stand beside the card: none below its bottom.
                let top = tiles.iter().map(|t| t.top()).fold(f32::MAX, f32::min);
                let bottom = top + card_size(&board.card, 1150.0).y;
                assert!(tiles.iter().all(|tile| tile.top() < bottom), "{choice:?}: beside the card: {tiles:?}");
            }
        }
    }
    set_thread_language(Choice::De);
}

/// Where the whole value does not fit the tile, the tile takes the short one or smaller writing: what it writes stands
/// whole within it and is never cut with "…".
#[test]
fn a_value_too_wide_for_its_tile_falls_back_to_the_short_one_and_is_never_cut() {
    let _guard = crate::language_lock();
    let ctx = context();
    // One time for the whole test, the sample taken at it: a slow run never finds the values gone.
    let now = Instant::now();
    let reader = Reader::sample();
    reader.refresh_sample(now);
    let state = reader.snapshot().0;
    let entry = catalog::entry("konto").unwrap();
    let reading = state.read(entry, now).expect("the sample sends the balance");
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        let (whole, short) = (catalog::shown(entry, &reading), short_value(entry, &reading));
        for width in [56.0, 70.0, 90.0, 110.0, 140.0] {
            let scheme = versekit_core::theme::current();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
                ..Default::default()
            };
            let mut room = egui::Rect::NOTHING;
            let mut output = ctx.run_ui(input, |ui| {
                ui.allocate_ui(egui::vec2(width, 120.0), |tile| {
                    room = egui::Rect::from_min_size(tile.cursor().min, egui::vec2(width, 120.0));
                    value_tile(tile, scheme, entry, &state, now, &Limits::default());
                });
            });
            output.textures_delta.clear();
            let mut drawn: Vec<(String, egui::Rect)> = Vec::new();
            for clipped in &output.shapes {
                if let egui::Shape::Text(text) = &clipped.shape {
                    drawn.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2())));
                }
            }
            let value = drawn.iter().find(|(text, _)| *text == whole || *text == short);
            let (text, place) = value.unwrap_or_else(|| panic!("{choice:?} {width}: no value: {drawn:?}"));
            assert!(
                room.expand(0.5).contains_rect(*place),
                "{choice:?} {width}: {text} stands out of {room:?}: {place:?}"
            );
            assert!(drawn.iter().all(|(text, _)| !text.contains('…')), "{choice:?} {width}: cut: {drawn:?}");
        }
    }
    set_thread_language(Choice::De);
}

/// What the tile of `entry` with `reading` draws in a box of `width` by `height`: the box and each text of it, its
/// place and whether it ends in "…".
fn drawn_in_box(
    ctx: &egui::Context,
    entry: &Entry,
    reading: &Reading,
    (width, height): (f32, f32),
) -> (egui::Rect, Vec<(String, egui::Rect, bool)>) {
    let scheme = versekit_core::theme::current();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
        ..Default::default()
    };
    let mut room = egui::Rect::NOTHING;
    let mut output = ctx.run_ui(input, |ui| {
        ui.allocate_ui(egui::vec2(width, height), |tile| {
            room = egui::Rect::from_min_size(tile.cursor().min, egui::vec2(width, height));
            reading_tile(tile, scheme, entry, Some(reading.clone()), &Limits::default());
        });
    });
    output.textures_delta.clear();
    let mut drawn = Vec::new();
    for clipped in &output.shapes {
        if let egui::Shape::Text(text) = &clipped.shape {
            drawn.push((
                text.galley.text().to_string(),
                text.galley.rect.translate(text.pos.to_vec2()),
                text.galley.elided,
            ));
        }
    }
    (room, drawn)
}

/// A text as long as a name of the game can be, for a value of text: the path of a location as the game writes it,
/// else a long name.
fn long_reading(entry: &Entry) -> Reading {
    let path = ["Stanton System", "Hurston", "Lorville", "Teasa Spaceport Administration Office Level 3"];
    match entry.source {
        catalog::Source::Names(_) => Reading::Text(path.join(" › ")),
        _ => Reading::Text("Aegis Dynamics Idris-P Frigate Wardog Edition Without End".to_string()),
    }
}

/// Every value of text, as long as it can be, in every size of the tile from the smallest to the largest and in both
/// languages: what a tile writes stands within it (the reading `elided` marks a text that ends in "…"), never run out
/// of it left or right, and a place stands whole where the tile has room for it.
#[test]
fn a_long_text_value_stands_within_every_size_of_its_tile() {
    let _guard = crate::language_lock();
    let ctx = context();
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        for entry in catalog::CATALOG.iter().filter(|e| {
            matches!(
                e.source,
                catalog::Source::Text(_)
                    | catalog::Source::FirstText(..)
                    | catalog::Source::Names(_)
                    | catalog::Source::Progress(..)
            )
        }) {
            let reading = long_reading(entry);
            for width in [56.0, 70.0, 90.0, 110.0, 140.0, 220.0, 320.0] {
                for height in [56.0, 80.0, 120.0, 200.0, 300.0] {
                    let (room, drawn) = drawn_in_box(&ctx, entry, &reading, (width, height));
                    assert!(!drawn.is_empty(), "{choice:?} {} {width}x{height}: draws nothing", entry.key);
                    for (text, place, _) in &drawn {
                        assert!(
                            room.expand(0.5).contains_rect(*place),
                            "{choice:?} {} {width}x{height}: {text} stands out of {room:?}: {place:?}",
                            entry.key
                        );
                    }
                }
            }
        }
    }
    set_thread_language(Choice::De);
}

/// The location in a tile: the place alone, the last name of the path, large and whole; the system before it and the
/// whole path only on hover. Where the place does not fit one row it takes two, and where it does not fit two it ends
/// in "…".
#[test]
fn the_location_tile_writes_the_place_alone_whole_in_the_room_of_the_overview() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let entry = catalog::entry("ort").unwrap();
    let reading = Reading::Text("Nyx System › Nyx › People's Service Station Alpha".to_string());
    // Roomy: the place whole in one row, nothing of the path before it.
    let (room, drawn) = drawn_in_box(&ctx, entry, &reading, (320.0, 200.0));
    let (_, place, _) = drawn
        .iter()
        .find(|(text, _, _)| text == "People's Service Station Alpha")
        .unwrap_or_else(|| panic!("the place: {drawn:?}"));
    assert!(drawn.iter().all(|(text, _, _)| !text.contains('›') && !text.contains("Nyx")), "{drawn:?}");
    assert!(room.contains_rect(*place));
    // Narrow: two rows of the place, none cut where they fit.
    let (room, drawn) = drawn_in_box(&ctx, entry, &reading, (120.0, 200.0));
    let rows = drawn.iter().find(|(text, _, _)| text == "People's Service Station Alpha").expect("the place");
    assert!(room.expand(0.5).contains_rect(rows.1), "{drawn:?}");
    assert!(!rows.2, "two rows hold it without dots: {drawn:?}");
    // Too narrow for two rows: ends in dots, within the tile.
    let (room, drawn) = drawn_in_box(&ctx, entry, &reading, (56.0, 200.0));
    assert!(drawn.iter().any(|(_, _, elided)| *elided), "dots where nothing else fits: {drawn:?}");
    assert!(drawn.iter().all(|(_, place, _)| room.expand(0.5).contains_rect(*place)), "{drawn:?}");
}

/// The tile of the location in four sizes as a picture: kept where `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_location_tile_in_pictures() {
    use crate::test_picture::{dark_and_light, frame, keep};
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let scheme = dark_and_light()[0];
    let ctx = egui::Context::default();
    crate::install(&ctx);
    crate::apply(&ctx, scheme);
    let entry = catalog::entry("ort").unwrap();
    let reading = Reading::Text("Universe System › Nyx › People's Service Station".to_string());
    let image = frame(&ctx, scheme, egui::vec2(760.0, 260.0), 1.0, |ui| {
        ui.horizontal_top(|row| {
            for (width, height) in [(110.0, 110.0), (150.0, 150.0), (230.0, 150.0), (150.0, 230.0)] {
                let (rect, _) = row.allocate_exact_size(egui::vec2(width, height), Sense::hover());
                let line = Stroke::new(1.0, color(scheme.line));
                row.painter().rect_stroke(rect, 6.0, line, egui::StrokeKind::Inside);
                let mut tile = row.new_child(egui::UiBuilder::new().max_rect(rect.shrink(4.0)));
                reading_tile(&mut tile, scheme, entry, Some(reading.clone()), &Limits::default());
            }
        });
    });
    let bright = image.pixels().filter(|p| p.0[..3] != image.get_pixel(0, 0).0[..3]).count();
    assert!(bright > 1_000, "the tiles are drawn ({bright} pixels differ from the ground)");
    if let Some(path) = keep(&image, "standort-kachel.png") {
        eprintln!("picture: {}", path.display());
    }
}

/// The card snaps to halves of a cell across and down, within its steps.
#[test]
fn the_card_snaps_to_halves_of_a_cell() {
    let width = 1200.0;
    let (across, down) = card_units(width);
    let min = pos2(10.0, 10.0);
    for (halves, sixths) in [(1, 1), (4, 6), (3, 7), (8, 8)] {
        let size = card_size_of((halves, sixths), width);
        assert_eq!(snapped_card(min, min + size, width), (halves, sixths), "{halves} {sixths}");
    }
    assert_eq!(snapped_card(min, min + vec2(1.0, 1.0), width), (1, 1), "never below the smallest step");
    assert_eq!(snapped_card(min, min + vec2(9000.0, 9000.0), width), (8, 8), "never beyond the largest");
    let size = card_size_of((2, 2), width);
    assert!((size.x - size.y).abs() < 0.01 && size.x >= CELL, "two halves are one square cell: {size:?}");
    assert!(across > 0.0 && down > 0.0);
    assert_eq!(card_size_name(&Card { width_halves: 1, height_halves: 1, ..Card::default() }), "0.5 × 0.5");
}

/// The switches of the board are on the tab of the settings and do what they say.
#[test]
fn the_switches_of_the_settings_switch_the_board() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    let switch = |nodes: &[(Role, String, egui::Pos2)], key: &str| {
        find(nodes, Role::CheckBox, &t(key))
            .or_else(|| nodes.iter().find(|(_, l, _)| *l == t(key)).map(|(_, _, at)| *at))
            .unwrap_or_else(|| panic!("the switch {key}: {nodes:?}"))
    };
    assert!(has_text(&nodes, &tf("s_ub_dashboard", &[("0", Arg::from(t("tm_preset_generell")))])));
    for key in ["tm_leere_aus", "tm_sitz_folgen", "tm_im_overlay"] {
        let at = switch(&nodes, key);
        frame(&ctx, &mut board, click(at));
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    assert!(!board.board.hide_empty && !board.board.follow_seat && !board.board.presets[0].overlay, "all three off");
}

#[test]
fn with_the_telemetry_off_nothing_is_drawn_and_the_presets_are_saved_from_real_data() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let folder = versekit_core::testdir::Dir::new("telemetrie-uebersicht");
    let host = made_up_host(&folder);
    let paths = Paths::new(host);
    let mut board = TelemetryBoard::with_files(&paths);
    let ctx = context();
    let general = t("tm_preset_generell");
    // The player turned the telemetry off: the overview shows nothing of it.
    board.reader = Some(Reader::quiet(Link::Off));
    for _ in 0..2 {
        let nodes = frame(&ctx, &mut board, Vec::new());
        assert!(!has_text(&nodes, &general), "no tabs with the telemetry off: {nodes:?}");
    }
    assert!(!board.showing() && !board.visible());
    // Counter check in the same frames: with values coming, the tabs stand there.
    board.reader = Some(Reader::sample());
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    assert!(has_text(&nodes, &general), "with telemetry the tabs show");
    let values = board.setting_values();
    assert_eq!(values.len(), 5);
    assert_eq!(values[3], (board::SETTING_HIDE_EMPTY, Value::Bool(true)), "empty tiles hidden as shipped");
    assert_eq!(values[4], (board::SETTING_FOLLOW_SEAT, Value::Bool(true)), "the preset follows the seat as shipped");
    assert_eq!(values[0].0, board::SETTING);
    assert_eq!(values[2], (biometrics::SETTING, Card::default().to_value()), "the card is on from the start");
    assert!(TelemetryBoard::sample().setting_values().is_empty(), "the sample saves nothing");
}

/// The places and fills of the rectangles `add` draws in a window of `size`.
fn rectangles(size: egui::Vec2, add: impl FnOnce(&mut Ui)) -> Vec<(egui::Rect, egui::Color32)> {
    fn collect(shape: &egui::Shape, into: &mut Vec<(egui::Rect, egui::Color32)>) {
        match shape {
            // A picture is painted as a rectangle too: only the plain ones count here.
            egui::Shape::Rect(rect) if rect.brush.is_none() => into.push((rect.rect, rect.fill)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    let ctx = context();
    let input =
        egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
    let mut add = Some(add);
    let mut output = ctx.run_ui(input, |ui| {
        if let Some(add) = add.take() {
            add(ui);
        }
    });
    output.textures_delta.clear();
    let mut drawn = Vec::new();
    output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut drawn));
    drawn
}

/// The ten lamps stand in two columns of five on a tile as wide as it is tall, in five columns of two on a wide one;
/// each takes the colour of its state from the scheme: normal the good colour, small the yellow, large the red,
/// out the faint one; blinking ones change with the time, steady ones do not.
#[test]
fn the_warning_lamps_stand_in_one_grid_and_take_the_colours_of_their_states() {
    // Other tests switch the colour scheme under this lock: the scheme read here stays the one drawn.
    let _guard = crate::language_lock();
    let scheme = versekit_core::theme::current();
    let states = [1, 2, 3, 4, 5, 6, 0, 1, 4, 6];
    let draw = |size: egui::Vec2, time: f64| {
        rectangles(size, |ui| {
            let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), size - egui::vec2(20.0, 20.0));
            lamp_board(ui, scheme, rect, states, time, true);
        })
    };
    let lamps = |drawn: &[(egui::Rect, egui::Color32)]| -> Vec<(egui::Rect, egui::Color32)> {
        drawn.iter().copied().filter(|(rect, _)| rect.width() < 120.0 && rect.height() < 40.0).collect()
    };
    let square = lamps(&draw(egui::vec2(150.0, 150.0), 0.0));
    assert_eq!(square.len(), 10, "ten lamps");
    let columns = |lamps: &[(egui::Rect, egui::Color32)]| {
        let mut left: Vec<i32> = lamps.iter().map(|(rect, _)| rect.left().round() as i32).collect();
        left.sort_unstable();
        left.dedup();
        left.len()
    };
    assert_eq!(columns(&square), 2, "two columns on a square tile");
    let wide = lamps(&draw(egui::vec2(330.0, 150.0), 0.0));
    assert_eq!(wide.len(), 10);
    assert_eq!(columns(&wide), 5, "five columns on a wide tile");
    // The colours: lit at the time 0, dark half a period later for the blinking ones only.
    let lit = lamps(&draw(egui::vec2(330.0, 150.0), 0.0));
    let dark = lamps(&draw(egui::vec2(330.0, 150.0), 0.6));
    let fill = |lamps: &[(egui::Rect, egui::Color32)], i: usize| {
        let mut sorted = lamps.to_vec();
        sorted.sort_by(|a, b| (a.0.top().round(), a.0.left()).partial_cmp(&(b.0.top().round(), b.0.left())).unwrap());
        sorted[i].1
    };
    let (red, yellow, good) = (crate::color(scheme.red), crate::color(scheme.yellow), crate::color(scheme.good));
    assert_eq!(fill(&lit, 3), yellow, "small on");
    assert_eq!(fill(&lit, 5), red, "large on");
    assert_eq!(fill(&lit, 2), yellow, "small blinking, lit");
    assert_eq!(fill(&lit, 4), red, "large blinking, lit");
    assert_eq!(fill(&dark, 3), yellow, "steady stays");
    assert_eq!(fill(&dark, 5), red, "steady stays");
    assert_ne!(fill(&dark, 2), yellow, "small blinking, dark");
    assert_ne!(fill(&dark, 4), red, "large blinking, dark");
    assert_ne!(fill(&lit, 0), good, "a lamp that is well is dim, not the full colour");
    assert_ne!(fill(&lit, 0), fill(&lit, 1), "normal and off differ");
    assert_ne!(fill(&lit, 0), fill(&lit, 6), "normal and none differ");
}

/// The value tiles of the hidden values are small, all of one size, two lines high, and carry the symbol, the name and
/// an example reading; the hover tells what the value shows, the example and whether LIVE sends it.
#[test]
fn the_hidden_values_stand_as_compact_tiles_with_an_example_and_a_hover_sentence() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let scheme = versekit_core::theme::current();
    let mut preset = board::Preset::shipped(Kind::Own);
    let mut buttons = Vec::new();
    let drawn = rectangles(egui::vec2(1100.0, 4000.0), |ui| {
        let before = ui.cursor().min;
        hidden_values(ui, scheme, &mut preset);
        buttons.push(ui.min_rect().max.y - before.y);
    });
    let tiles: Vec<egui::Rect> = drawn
        .iter()
        .map(|(rect, _)| *rect)
        .filter(|r| r.width() > 30.0 && r.height() > 30.0 && r.height() < 50.0)
        .collect();
    assert!(
        tiles.len() >= catalog::CATALOG.len(),
        "one tile for each of the {} values: {}",
        catalog::CATALOG.len(),
        tiles.len()
    );
    let first = tiles[0];
    assert!(tiles.iter().all(|t| (t.height() - first.height()).abs() < 0.5), "one height");
    assert!(tiles.iter().any(|t| (t.width() - first.width()).abs() > 8.0), "each as wide as its text asks");
    let button = {
        let mut height = 0.0;
        rectangles(egui::vec2(300.0, 100.0), |ui| {
            height = ui.add(widgets::Button::new(&t("tm_w_tempo"), ButtonKind::Normal, scheme)).rect.height();
        });
        height
    };
    assert!(first.height() <= button * 2.0 + 1.0, "about two buttons high: {} against {button}", first.height());
    assert!(first.height() > button, "taller than a button: it holds two lines");
    // Whole page: all values in a few rows.
    assert!(buttons[0] < 1700.0, "compact: {}", buttons[0]);
    // The hover.
    let speed = catalog::entry("tempo").unwrap();
    let said = mini_help(speed, "216 m/s");
    assert!(said.contains(&t("tm_h_tempo")) && said.contains("216 m/s") && said.contains(&t("tm_live_ja")), "{said}");
    let shield = mini_help(catalog::entry("schilde").unwrap(), "78 %");
    assert!(shield.contains(&t("tm_live_50")), "{shield}");
    assert!(mini_help(catalog::entry("hunger").unwrap(), "78 %").contains(&t("tm_live_ungeprueft")));
}

/// The opacity of the texts a frame of the board draws, by text.
fn opacities(ctx: &egui::Context, board: &mut TelemetryBoard) -> Vec<(String, f32)> {
    fn collect(shape: &egui::Shape, into: &mut Vec<(String, f32)>) {
        match shape {
            egui::Shape::Text(text) => {
                into.push((text.galley.text().to_string(), f32::from(text.fallback_color.a()) / 255.0))
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    let scheme = versekit_core::theme::current();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 3000.0))),
        ..Default::default()
    };
    let words = texts();
    let large = t("s_ke_gross");
    let tile_texts = TileTexts {
        unpin: &words[0],
        swap: &words[1],
        size: &words[2],
        hide: &words[3],
        hidden: &words[4],
        keys: &words[5],
        sizes: [&words[6], &words[7], &words[8], &large],
    };
    let mut output = ctx.run_ui(input, |ui| board.show(ui, scheme, &tile_texts));
    output.textures_delta.clear();
    let mut drawn = Vec::new();
    output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut drawn));
    drawn
}

/// The host of a throwaway folder with a made-up game folder in it (no profile, no user.cfg): without one the game of
/// this machine is found and its passphrase read. The processes of the machine are not asked either.
fn made_up_host(folder: &versekit_core::testdir::Dir) -> Host {
    let home = folder.path().to_string_lossy().into_owned();
    let game = folder.path().join("StarCitizen").join("LIVE");
    std::fs::create_dir_all(&game).expect("game folder");
    std::fs::write(game.join("Game.log"), "").expect("log");
    std::fs::write(game.join("Data.p4k"), "").expect("archive");
    let game_text = game.to_string_lossy().into_owned();
    Host::new(
        Flavor::native(),
        &[
            (versekit_core::envvars::ENV_HOME, home.as_str()),
            (versekit_core::paths::ENV_INSTALL_DIR, game_text.as_str()),
            (versekit_core::game_start::ENV_NO_PROCESS, "1"),
        ],
        &home,
    )
}

/// A board of real data in a throwaway folder whose reader holds `link` and no value.
fn quiet_board(name: &str, link: Link) -> (TelemetryBoard, versekit_core::testdir::Dir) {
    let folder = versekit_core::testdir::Dir::new(name);
    let host = made_up_host(&folder);
    let mut board = TelemetryBoard::with_files(&Paths::new(host));
    board.reader = Some(Reader::quiet(link));
    (board, folder)
}

/// While the game serves nothing the tiles of the preset stand dimmed with a dash (with "Hide empty tiles" off, so
/// that only the dimming is looked at); with the game they stand at full strength.
#[test]
fn while_the_game_is_silent_the_tiles_stand_dimmed_with_a_dash() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let (mut board, _folder) = quiet_board("telemetrie-still-blass", Link::Waiting);
    board.board.hide_empty = false;
    let ctx = context();
    for _ in 0..3 {
        frame(&ctx, &mut board, Vec::new());
    }
    let dashes: Vec<f32> =
        opacities(&ctx, &mut board).into_iter().filter(|(text, _)| text == "–").map(|(_, o)| o).collect();
    assert!(!dashes.is_empty() && dashes.iter().all(|o| *o < 0.6), "dimmed dashes: {dashes:?}");
    // Counter check: with the game the texts stand at full strength.
    board.reader = Some(Reader::sample());
    board.reader.as_ref().expect("sample").refresh_sample(Instant::now());
    let drawn = opacities(&ctx, &mut board);
    let value = drawn.iter().find(|(text, _)| text.contains('%')).expect("a percentage of the sample");
    assert!(value.1 > 0.99, "full strength with the game: {value:?}");
}

/// While the game serves nothing every tile stands, also with "Hide empty tiles" on (as shipped), under the line that
/// says the board waits; one can be taken off the preset (Delete on the selected tile).
#[test]
fn while_the_game_is_silent_every_tile_stands_and_one_can_be_taken_off_the_preset() {
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let (mut board, _folder) = quiet_board("telemetrie-still-weg", Link::Waiting);
    let ctx = context();
    assert!(board.board.hide_empty, "on as shipped");
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    assert!(has_text(&nodes, &t("tm_status_wartet")), "the board says it waits: {nodes:?}");
    assert!(has_text(&nodes, &t("tm_w_konto")), "the tile of the balance stands without the game");
    assert!(!has_text(&nodes, &t("tm_leer_wartet")), "no sentence in place of the tiles");
    // Take a tile off: Tab selects one, Delete hides it (the keys of the tiles of the overview).
    let before = board.board.presets[0].tiles.len();
    let key = |key: egui::Key| egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for _ in 0..40 {
        frame(&ctx, &mut board, vec![key(egui::Key::Tab)]);
        frame(&ctx, &mut board, vec![key(egui::Key::Delete)]);
        frame(&ctx, &mut board, Vec::new());
        if board.board.presets[0].tiles.len() < before {
            break;
        }
    }
    assert_eq!(board.board.presets[0].tiles.len(), before - 1, "one tile less on the preset");
}

/// Where the game refuses, the board says so and offers the field; the paste button asks the window for the clipboard,
/// what comes is stored at once and never shown, and Delete takes it away again.
#[test]
fn a_refusal_offers_the_field_and_a_pasted_passphrase_is_stored_and_never_shown() {
    use versekit_core::basetool::secrets::{MemorySecrets, SecretStore};
    use versekit_core::telemetry::passphrase::SECRET;
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let (mut board, _folder) = quiet_board("telemetrie-kennwort-karte", Link::WrongPassphrase);
    let store = Arc::new(MemorySecrets::default());
    board.key.store = Some(Arc::clone(&store));
    let ctx = context();
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    assert!(has_text(&nodes, &t("tm_status_kennwort_falsch")), "{nodes:?}");
    assert!(has_text(&nodes, &t("tm_kennwort_gilt_keins")));
    let paste = find(&nodes, Role::Button, &t("tm_kennwort_einfuegen")).expect("the paste button");
    frame(&ctx, &mut board, click(paste));
    nodes = frame(&ctx, &mut board, vec![egui::Event::Paste("made-up-passphrase\n".into())]);
    nodes.extend(frame(&ctx, &mut board, Vec::new()));
    assert_eq!(store.load(SECRET).expect("store").as_deref(), Some("made-up-passphrase"));
    assert!(!has_text(&nodes, "made-up"), "never shown: {nodes:?}");
    let nodes = frame(&ctx, &mut board, Vec::new());
    assert!(has_text(&nodes, &t("tm_kennwort_gilt_eingefuegt")), "{nodes:?}");
    let delete = find(&nodes, Role::Button, &t("tm_kennwort_loeschen")).expect("the delete button");
    frame(&ctx, &mut board, click(delete));
    assert_eq!(store.load(SECRET).expect("store"), None);
}

/// No tile loses its title without saying so: every value, in every size of the board and in both languages, writes
/// it, and a warning lamp writes it whole.
#[test]
fn every_tile_writes_its_title_in_every_size_of_the_board_and_in_both_languages() {
    let _guard = crate::language_lock();
    let ctx = context();
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        for entry in catalog::CATALOG {
            for size in [(112.0, 112.0), (150.0, 150.0), (264.0, 112.0), (112.0, 264.0)] {
                let reading = match entry.is_lamp() {
                    true => Reading::Choice("tm_c_klein_an"),
                    false => long_reading(entry),
                };
                let (room, drawn) = drawn_in_box(&ctx, entry, &reading, size);
                let title = entry.title();
                let (_, place, elided) = drawn
                    .iter()
                    .find(|(text, _, _)| *text == title)
                    .unwrap_or_else(|| panic!("{choice:?} {} {size:?}: no title {title}: {drawn:?}", entry.key));
                assert!(room.expand(0.5).contains_rect(*place), "{choice:?} {} {size:?}: {place:?}", entry.key);
                assert!(!(entry.is_lamp() && *elided), "{choice:?} {} {size:?}: {title} is cut", entry.key);
            }
        }
    }
    set_thread_language(Choice::De);
}

/// The titles of the warning lamps: one writing on tiles of one size, in both languages, and on a tile with room that
/// of the value below.
#[test]
fn the_warning_lamps_write_their_titles_alike_and_as_large_as_the_value_where_there_is_room() {
    let _guard = crate::language_lock();
    let ctx = context();
    let scheme = versekit_core::theme::current();
    for choice in [Choice::De, Choice::En] {
        set_thread_language(choice);
        for width in [70.0, 90.0, 104.0, 112.0, 150.0, 264.0] {
            let sizes: Vec<f32> = catalog::LAMPS
                .iter()
                .map(|key| {
                    let entry = catalog::entry(key).unwrap();
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        ui.allocate_ui(egui::vec2(width, 150.0), |tile| {
                            let reading = Some(Reading::Choice("tm_c_klein_an"));
                            reading_tile(tile, scheme, entry, reading, &Limits::default());
                        });
                    });
                    output.textures_delta.clear();
                    let title = entry.title();
                    output
                        .shapes
                        .iter()
                        .find_map(|clipped| match &clipped.shape {
                            egui::Shape::Text(text) if text.galley.text() == title => {
                                Some(text.galley.job.sections[0].format.font_id.size)
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| panic!("{choice:?} {key} {width}: no title"))
                })
                .collect();
            assert!(sizes.iter().all(|size| *size == sizes[0]), "{choice:?} {width}: {sizes:?}");
            if width >= 150.0 {
                assert_eq!(sizes[0], crate::HEADING_SIZE, "{choice:?} {width}");
            }
        }
    }
    set_thread_language(Choice::De);
}

/// The colours of the pictures `add` paints.
fn tints(ctx: &egui::Context, add: impl FnOnce(&mut Ui)) -> Vec<egui::Color32> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))),
        ..Default::default()
    };
    let mut add = Some(add);
    let mut output = ctx.run_ui(input, |ui| {
        if let Some(add) = add.take() {
            add(ui);
        }
    });
    output.textures_delta.clear();
    fn collect(shape: &egui::Shape, into: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Rect(rect) if rect.brush.is_some() => into.push(rect.fill),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    let mut drawn = Vec::new();
    output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut drawn));
    drawn
}

/// A warning lamp has one colour in every state: the symbol of its tile, the lamp on the board of lamps and the key of
/// the Stream Deck. The board carries the ten symbols.
#[test]
fn a_warning_lamp_has_one_colour_on_its_tile_and_on_the_deck() {
    let _guard = crate::language_lock();
    let scheme = versekit_core::theme::current();
    let ctx = context();
    let words = ["tm_c_normal", "tm_c_klein_an", "tm_c_klein_blinkt", "tm_c_gross_an", "tm_c_gross_blinkt", "tm_c_aus"];
    for key in catalog::LAMPS {
        let entry = catalog::entry(key).unwrap();
        for word in words {
            let reading = Reading::Choice(word);
            let tone = look::lamp_tone(catalog::lamp_state_named(word));
            let drawn = tints(&ctx, |ui| {
                ui.allocate_ui(egui::vec2(150.0, 150.0), |tile| {
                    reading_tile(tile, scheme, entry, Some(reading.clone()), &Limits::default());
                });
            });
            assert_eq!(drawn, vec![crate::color(tone_colour(scheme, tone))], "{key} {word}");
            let field = versekit_core::streamdeck::telemetry_field(
                entry,
                &reading,
                versekit_core::language::Lang::De,
                &Limits::default(),
            );
            assert_eq!(field["stufe"].as_str(), Some(tone.saved()), "{key} {word}");
        }
    }
    let symbols = tints(&ctx, |ui| {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(310.0, 130.0));
        lamp_board(ui, scheme, rect, [1; 10], 0.0, true);
    });
    assert_eq!(symbols.len(), catalog::LAMPS.len(), "each lamp of the board carries its symbol");
}

/// A ship 96 metres over ground coming down with 12 metres per second.
fn coming_down() -> State {
    use versekit_core::telemetry::wire::Writer;
    let flight =
        Writer::new().message(1, Writer::new().flag(1, false)).message(3, Writer::new().float(7, 96.0).float(8, -12.0));
    let ship = Writer::new().message(2, Writer::new().int(4, 1).message(8, flight));
    let message = Writer::new().message(3, ship).finish();
    let mut state = State::default();
    assert!(state.take(&message, Instant::now()));
    state
}

#[test]
fn the_overlay_shows_the_landing_aid_as_the_page_writes_it_and_leaves_out_what_is_not_needed() {
    use versekit_core::telemetry::board::{Tile, When};
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let (state, now, limits) = (coming_down(), Instant::now(), Limits::default());
    let entry = catalog::entry("landehilfe").unwrap();
    let reading = state.read(entry, now).unwrap();
    let mut board = Board::shipped();
    board.presets[0].tiles = vec![Tile::new("landehilfe"), Tile { when: When::Warning, ..Tile::new("landehilfe") }];
    board.presets[0].tiles.truncate(1);
    let shown = dashboard_of(&board, 0, &state, Link::Reading, now, &limits, false);
    assert_eq!(shown.tiles[0].value, catalog::shown(entry, &reading));
    assert_eq!(shown.tiles[0].row, catalog::row_text(entry, &reading));
    assert_eq!(shown.tiles[0].whole, catalog::whole_text(entry, &reading));
    assert_eq!(shown.tiles[0].gauge, gauge_of(entry, Some(&reading), &limits));
    // 8 seconds warn; a speed tile that waits for a warning never stands.
    board.presets[0].tiles = vec![Tile { when: When::Warning, ..Tile::new("radarhoehe") }];
    let shown = dashboard_of(&board, 0, &state, Link::Reading, now, &limits, false);
    assert!(shown.tiles.is_empty());
    assert_eq!(shown.waiting, Some(t("tm_leer_bedarf")));
    let shown = dashboard_of(&board, 0, &state, Link::Waiting, now, &limits, false);
    assert_eq!(shown.tiles.len(), 1, "without the game every tile stands");
}

#[test]
fn when_a_tile_appears_is_chosen_in_the_settings_and_the_board_keeps_it() {
    use versekit_core::telemetry::board::When;
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    board.chosen = 1;
    let mut nodes = Vec::new();
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    let key = board.board.presets[1].tiles[0].key.clone();
    let name = catalog::entry(&key).unwrap().name();
    let at = find(&nodes, Role::ComboBox, &name).unwrap_or_else(|| panic!("{name}: {nodes:?}"));
    frame(&ctx, &mut board, click(at));
    for _ in 0..2 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    let choice = t("tm_wann_sinken");
    let at = find(&nodes, Role::Button, &choice).unwrap_or_else(|| panic!("{choice}: {nodes:?}"));
    frame(&ctx, &mut board, click(at));
    for _ in 0..3 {
        frame(&ctx, &mut board, Vec::new());
    }
    assert_eq!(board.board.presets[1].tiles[0].when, When::Sinking, "kept over the frames of the board");
    // The flight of the sample does not sink, so the tile left the board and stays on the preset.
    let drawn = board_frame(&ctx, &mut board, Vec::new());
    assert!(!drawn.iter().any(|(_, label, _)| label.starts_with(&format!("{name}: "))), "{drawn:?}");
    assert!(board.board.presets[1].tiles.iter().any(|tile| tile.key == key));
}

/// Saving writes the file of the chosen preset; opening it shows what it holds and adds it as a new preset.
#[test]
fn a_preset_is_saved_to_a_file_and_opened_again_after_a_look() {
    use crate::file_dialog::Pending;
    use versekit_core::telemetry::preset_file;
    let _guard = crate::language_lock();
    set_thread_language(Choice::De);
    let folder = versekit_core::testdir::Dir::new("preset-seite");
    let path = folder.path().join("flug.versekit-preset.json").to_string_lossy().into_owned();
    let ctx = context();
    let mut board = TelemetryBoard::sample();
    let mut nodes = frame(&ctx, &mut board, Vec::new());
    for key in ["tm_datei_speichern", "tm_datei_oeffnen"] {
        assert!(has_text(&nodes, &t(key)), "{key}: {nodes:?}");
    }
    let flight = board.board.presets[1].clone();
    board.share.saving = Some((flight.clone(), Pending::answered(Some(path.clone()))));
    frame(&ctx, &mut board, Vec::new());
    assert_eq!(preset_file::open(std::path::Path::new(&path)).unwrap().preset.tiles, flight.tiles);
    assert_eq!(board.share.said, Some((t("tm_datei_gespeichert"), false)));
    board.share.opening = Some(Pending::answered(Some(path.clone())));
    for _ in 0..3 {
        nodes = frame(&ctx, &mut board, Vec::new());
    }
    assert_eq!(board.board.presets.len(), 3, "nothing is added before the look");
    let add = find(&nodes, Role::Button, &t("tm_datei_hinzufuegen")).unwrap_or_else(|| panic!("{nodes:?}"));
    frame(&ctx, &mut board, click(add));
    frame(&ctx, &mut board, Vec::new());
    assert_eq!((board.board.presets.len(), board.chosen), (4, 3));
    assert_eq!(board.board.presets[3].tiles, flight.tiles);
    assert_eq!(board.board.presets[1], flight, "the preset saved from stays as it was");
    std::fs::write(&path, "kein preset").unwrap();
    board.share.opening = Some(Pending::answered(Some(path)));
    frame(&ctx, &mut board, Vec::new());
    assert_eq!(board.share.said, Some((t("tm_datei_kein_preset"), true)));
}

/// The landing tile in the sizes of the board, its row in the overlay, the settings with the choice of each tile and
/// the look into a file, in both languages: kept where `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_landing_aid_in_pictures() {
    use crate::test_picture::{dark_and_light, frame, keep};
    use versekit_core::telemetry::board::{Tile, When};
    use versekit_core::telemetry::catalog::Landing;
    use versekit_core::telemetry::preset_file::Opened;
    let _guard = crate::language_lock();
    let scheme = dark_and_light()[0];
    let entry = catalog::entry("landehilfe").unwrap();
    let fresh = || {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        crate::apply(&ctx, scheme);
        ctx
    };
    for (choice, word) in [(Choice::De, "de"), (Choice::En, "en")] {
        set_thread_language(choice);
        let sinking = |distance, speed| Some(Reading::Landing(Landing::Sinking { distance, speed }));
        let readings = [
            sinking(420.0, 14.0),
            sinking(96.0, 12.0),
            sinking(30.0, 9.0),
            Some(Reading::Landing(Landing::Level)),
            Some(Reading::Landing(Landing::Landed)),
        ];
        for (w, h) in [(130.0, 130.0), (268.0, 130.0), (268.0, 268.0)] {
            let image = frame(&fresh(), scheme, egui::vec2((w + 12.0) * 5.0, h + 12.0), 1.5, |ui| {
                ui.horizontal(|row| {
                    for reading in &readings {
                        let (rect, _) = row.allocate_exact_size(egui::vec2(w, h), Sense::hover());
                        let line = Stroke::new(1.0, color(scheme.line));
                        row.painter().rect_stroke(rect, 6.0, line, egui::StrokeKind::Inside);
                        let mut inner = row.new_child(egui::UiBuilder::new().max_rect(rect.shrink(6.0)));
                        reading_tile(&mut inner, scheme, entry, reading.clone(), &Limits::default());
                    }
                });
            });
            keep(&image, &format!("landehilfe-{word}-{}x{}.png", w as u32, h as u32));
        }
        let words = texts();
        let large = t("s_ke_gross");
        let tile_texts = TileTexts {
            unpin: &words[0],
            swap: &words[1],
            size: &words[2],
            hide: &words[3],
            hidden: &words[4],
            keys: &words[5],
            sizes: [&words[6], &words[7], &words[8], &large],
        };
        for width in [1000.0, 560.0] {
            let mut board = TelemetryBoard::sample();
            board.chosen = 1;
            board.board.presets[1].tiles[1] = Tile { when: When::Sinking, ..Tile::new("landehilfe") };
            let image = frame(&fresh(), scheme, egui::vec2(width, 900.0), 1.0, |ui| {
                board.show_settings(ui, scheme);
                board.show(ui, scheme, &tile_texts);
            });
            keep(&image, &format!("anpassen-{word}-{}.png", width as u32));
            let mut preset = board.board.presets[1].clone();
            preset.name = if word == "de" { "Anflug".into() } else { "Approach".into() };
            board.share.offered = Some(Opened { preset, skipped: vec!["warpkern".into()] });
            board.share.from = "anflug.versekit-preset.json".into();
            let image = frame(&fresh(), scheme, egui::vec2(width, 700.0), 1.0, |ui| {
                board.offered_dialog(ui.ctx(), scheme);
            });
            keep(&image, &format!("datei-{word}-{}.png", width as u32));
        }
    }
    set_thread_language(Choice::De);
}
