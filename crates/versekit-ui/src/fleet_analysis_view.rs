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

//! The fleet analysis over the list of the hangar: a part, closed at
//! first and opened by a button in the head card of the page, that shows per archetype (combat, industry and supply, travel and
//! exploration) which gameplay loops the own ships cover. Loops without any
//! ship stand in one line "Not covered"; secondary roles are folded; below
//! come snubs without a mothership, the vehicles that come along with a ship,
//! the melt numbers, ships the data does not know and the source.
//!
//! The assignment of ships to loops is the assessment of the author of the
//! Fleetmanifest (Maluh, MIT), not game data.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::{RichText, Ui};
use versekit_core::browser;
use versekit_core::fleet_analysis::{self, Analysis, Archetype, Guess, Listed, SlotResult};
use versekit_core::hangar;
use versekit_core::jsonio::Map;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::ships::ErkulShips;
use versekit_core::theme::Scheme;

use crate::layout::GAP;
use crate::{color, widgets};

/// What the fold keeps: whether it is open, and the last analysis with the
/// fingerprint of the hangar it was made for.
#[derive(Default)]
pub struct FleetView {
    pub open: bool,
    /// The height the content of each row of cards had when it was last drawn, by its first card.
    heights: HashMap<String, f32>,
    cache: Option<(u64, Arc<Analysis>)>,
}

/// Everything the analysis reads from the entries, as one number. Typing in
/// the search or switching a ship ready changes nothing here.
fn fingerprint(entries: &[&Map]) -> u64 {
    let mut hasher = DefaultHasher::new();
    entries.len().hash(&mut hasher);
    for entry in entries {
        for key in ["name", "hersteller", "herkunft", "schmelz_wahl"] {
            hangar::field_text(entry, key).hash(&mut hasher);
        }
        hangar::melt_imported(entry).hash(&mut hasher);
        (hangar::ccu_stored(entry), hangar::kept(entry)).hash(&mut hasher);
    }
    hasher.finish()
}

impl FleetView {
    /// The fold, open or closed.
    pub fn with_open(open: bool) -> FleetView {
        FleetView { open, ..FleetView::default() }
    }

    /// The analysis of these entries without game data; made again only when they changed.
    #[cfg(test)]
    fn analysis(&mut self, entries: &[&Map]) -> Arc<Analysis> {
        self.analysis_with(entries, &ErkulShips::default())
    }

    /// The analysis of these entries, a ship the data lack placed by what `game` says of it; made again only
    /// when the entries or the game data changed.
    fn analysis_with(&mut self, entries: &[&Map], game: &ErkulShips) -> Arc<Analysis> {
        let print = fingerprint(entries) ^ u64::from(game.has_game_data());
        match &self.cache {
            Some((seen, analysis)) if *seen == print => Arc::clone(analysis),
            _ => {
                let guess = |entry: &Map| game_guess(game, entry);
                let analysis = Arc::new(fleet_analysis::analyse_guessing(fleet_analysis::data(), entries, &guess));
                self.cache = Some((print, Arc::clone(&analysis)));
                analysis
            }
        }
    }
}

/// What the game data say about the ship of a hangar entry: its career and role, where it is in them.
fn game_guess(game: &ErkulShips, entry: &Map) -> Option<Guess> {
    let stored = game.entry(versekit_core::erkul_slots::ship_id(entry))?;
    let values = stored.iter().find(|(k, _)| k == "werte")?.1.as_object()?;
    let field = |key: &str| values.iter().find(|(k, _)| k == key).and_then(|(_, v)| v.as_str()).unwrap_or("");
    let guess = Guess { career: field("karriere").to_string(), role: field("rolle").to_string() };
    (!guess.role.is_empty()).then_some(guess)
}

fn small(ui: &mut Ui, text: &str, tone: egui::Color32) {
    widgets::reading(ui, RichText::new(text).small().color(tone));
}

/// `2026-10-19` as `19.10.2026` or `19 Oct 2026`; what does not parse stays as it is.
fn shown_date(iso: &str, lang: Lang) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let parts: Vec<&str> = iso.split('-').collect();
    let [year, month, day] = parts[..] else { return iso.to_string() };
    let (Ok(month), Ok(day)) = (month.parse::<usize>(), day.parse::<u32>()) else { return iso.to_string() };
    if !(1..=12).contains(&month) {
        return iso.to_string();
    }
    match lang {
        Lang::De => format!("{day:02}.{month:02}.{year}"),
        Lang::En => format!("{day} {} {year}", MONTHS[month - 1]),
    }
}

/// How a listed ship reads: its name, and "incl." where it only comes along
/// with another ship.
fn listed_text(list: &[Listed]) -> String {
    let (included, concept, provisional) =
        (t("s_fav_inkl_marke"), t("s_fav_konzept_marke"), t("s_fav_vorlaeufig_marke"));
    list.iter()
        .map(|l| {
            let mut text = l.name.clone();
            for (on, mark) in [(l.included, &included), (l.concept, &concept), (l.provisional, &provisional)] {
                if on {
                    text.push_str(&format!(" ({mark})"));
                }
            }
            text
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// From this width the cards stand in two columns.
const TWO_COLUMNS: f32 = 520.0;
/// The room inside a card, around its content.
const PAD: i8 = 12;
const ICON: f32 = 18.0;

/// The icon of a gameplay loop.
fn loop_icon(id: &str) -> &'static str {
    match id {
        "fighter" => "crosshair",
        "interdiction" => "radar",
        "bomber" => "bomb",
        "gunship" => "swords",
        "capital" => "shield",
        "dropship" => "door-open",
        "cargo" => "package",
        "vehicle-transport" => "truck",
        "mining" => "pickaxe",
        "refining" => "factory",
        "salvage" => "recycle",
        "construction" => "hammer",
        "refuel" => "fuel",
        "support" => "wrench",
        "medical" => "heart-pulse",
        "exploration" => "compass",
        "recon" => "telescope",
        "passenger" => "users",
        "touring" => "bed",
        "racing" => "flag",
        "ground" => "car",
        "crafting" => "boxes",
        _ => "rocket",
    }
}

/// A card of `width`, at least `height` high inside, with a title in `tone` behind its icon and framed in `frame`.
/// Gives the height its content takes.
fn titled_card(
    ui: &mut Ui,
    scheme: &Scheme,
    (width, height): (f32, f32),
    (icon, title): (&str, &str),
    (tone, frame): (versekit_core::theme::Color, versekit_core::theme::Color),
    content: impl FnOnce(&mut Ui),
) -> f32 {
    let inner = width - 2.0 * f32::from(PAD) - 2.0;
    let shown = ui.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        egui::Frame::new()
            .fill(color(scheme.surface))
            .stroke(egui::Stroke::new(1.0, color(frame)))
            .corner_radius(crate::control_radius(scheme))
            .inner_margin(egui::Margin::same(PAD))
            .show(ui, |ui| {
                ui.set_width(inner);
                let top = ui.cursor().min.y;
                ui.horizontal_top(|line| {
                    if let Some(image) = crate::icons::image(icon, tone, ICON) {
                        line.add(image);
                    }
                    let font = crate::fonts::bold(egui::TextStyle::Body.resolve(line.style()).size);
                    line.add(egui::Label::new(RichText::new(title).font(font).color(color(tone))).wrap());
                });
                content(ui);
                let taken = ui.min_rect().bottom() - top;
                ui.add_space((height - taken).max(0.0));
                taken
            })
            .inner
    });
    shown.inner
}

/// The card of one place: the ships in a primary role, below them in grey those in a secondary or planned role.
/// A place without a ship in a primary role is a gap and says so, framed and titled in the warning colour; the
/// places of snubs and ground vehicles are never one.
fn slot_card(ui: &mut Ui, scheme: &Scheme, data: &fleet_analysis::Data, result: &SlotResult, size: (f32, f32)) -> f32 {
    let lop = result.slot.lop(data);
    let gap = !result.slot.multi && result.primary.is_empty();
    let colors = if gap { (scheme.gold, scheme.gold) } else { (scheme.accent, scheme.line) };
    let title = lop.name(language::current());
    titled_card(ui, scheme, size, (loop_icon(&lop.id), title), colors, |ui| {
        if gap {
            small(ui, &t("s_fav_luecke_karte"), color(scheme.gold));
        } else if !result.primary.is_empty() {
            let line = tf("s_fa_haupt", &[("namen", Arg::from(listed_text(&result.primary)))]);
            small(ui, &line, color(scheme.fg));
        }
        for (key, list) in [("s_fav_neben", &result.secondary), ("s_fa_geplant", &result.planned)] {
            if !list.is_empty() {
                small(ui, &tf(key, &[("namen", Arg::from(listed_text(list)))]), color(scheme.sub));
            }
        }
    })
}

/// The width of the cards and how many stand in a row.
fn grid(ui: &Ui) -> (f32, usize) {
    let width = ui.available_width() - crate::layout::SAFETY;
    if width >= TWO_COLUMNS { (((width - GAP) / 2.0).floor(), 2) } else { (width, 1) }
}

/// The cards of one row side by side, all as tall as the tallest one was when last drawn.
fn card_row(
    ui: &mut Ui,
    heights: &mut HashMap<String, f32>,
    key: String,
    count: usize,
    mut card: impl FnMut(&mut Ui, usize, f32) -> f32,
) {
    let height = heights.get(&key).copied().unwrap_or(0.0);
    let mut tallest = 0.0_f32;
    ui.horizontal_top(|row| {
        row.spacing_mut().item_spacing.x = GAP;
        for at in 0..count {
            tallest = tallest.max(card(row, at, height));
        }
    });
    if (tallest - height).abs() > 0.5 {
        heights.insert(key, tallest);
        ui.ctx().request_repaint();
    }
}

/// An archetype: its heading, the one line for the loops without a ship and the cards of the others.
fn archetype_section(
    ui: &mut Ui,
    scheme: &Scheme,
    analysis: &Analysis,
    archetype: Archetype,
    heights: &mut HashMap<String, f32>,
) {
    let data = fleet_analysis::data();
    let lang = language::current();
    ui.add_space(GAP);
    ui.label(RichText::new(t(archetype.key())).strong());
    ui.add_space(2.0);
    let (empty, filled): (Vec<&SlotResult>, Vec<&SlotResult>) = analysis.of(archetype).partition(|r| r.empty());
    if !empty.is_empty() {
        let names: Vec<&str> = empty.iter().map(|r| r.slot.lop(data).name(lang)).collect();
        let line = format!("{} {}", t("s_fav_nicht_abgedeckt"), names.join(", "));
        ui.add(egui::Label::new(RichText::new(line).small().color(color(scheme.gold))).wrap());
        ui.add_space(4.0);
    }
    let (width, columns) = grid(ui);
    for row in filled.chunks(columns) {
        let key = format!("{}/{columns}", row[0].slot.key(data));
        card_row(ui, heights, key, row.len(), |ui, at, height| slot_card(ui, scheme, data, row[at], (width, height)));
        ui.add_space(4.0);
    }
}

/// The two cards under the groups: the snubs whose mothership is missing, and the numbers of the three switches.
fn summary_cards(ui: &mut Ui, scheme: &Scheme, analysis: &Analysis, heights: &mut HashMap<String, f32>) {
    let (width, columns) = grid(ui);
    let colors = (scheme.accent, scheme.line);
    let snubs = |ui: &mut Ui, height: f32| {
        titled_card(ui, scheme, (width, height), ("rocket", &t("s_fav_snubs_titel")), colors, |ui| {
            if analysis.orphan_snubs.is_empty() {
                small(ui, &t("s_fav_snubs_keine"), color(scheme.sub));
            }
            for (snub, mothers) in &analysis.orphan_snubs {
                let args = [("snub", Arg::from(snub.as_str())), ("mutter", Arg::from(mothers.join(" / ")))];
                small(ui, &tf("s_fav_snub", &args), color(scheme.gold));
            }
        })
    };
    let numbers = |ui: &mut Ui, height: f32| {
        titled_card(ui, scheme, (width, height), ("recycle", &t("s_fa_schmelz_titel")), colors, |ui| {
            let m = analysis.melt;
            for (key, n) in [("s_hgl_schmelzen", m.melt), ("s_hgl_ccu", m.ccu), ("s_hgl_behalten", m.kept)] {
                widgets::reading(ui, RichText::new(format!("{}: {n}", t(key))).color(color(scheme.fg)));
            }
            small(ui, &t("s_fav_schmelz_hilfe"), color(scheme.sub));
        })
    };
    ui.add_space(GAP);
    if columns == 2 {
        card_row(
            ui,
            heights,
            "summary".to_string(),
            2,
            |ui, at, height| {
                if at == 0 { snubs(ui, height) } else { numbers(ui, height) }
            },
        );
    } else {
        snubs(ui, 0.0);
        ui.add_space(4.0);
        numbers(ui, 0.0);
    }
}

/// The body of the tab.
fn body(ui: &mut Ui, scheme: &Scheme, analysis: &Analysis, entries: &[&Map], heights: &mut HashMap<String, f32>) {
    let sub = color(scheme.sub);
    small(ui, &t("s_fav_text"), sub);
    if entries.is_empty() {
        ui.add_space(GAP);
        small(ui, &t("s_fav_leer"), sub);
        return;
    }
    for archetype in Archetype::ALL {
        archetype_section(ui, scheme, analysis, archetype, heights);
    }
    summary_cards(ui, scheme, analysis, heights);
    if !analysis.included.is_empty() {
        ui.add_space(GAP);
        ui.label(RichText::new(t("s_fav_inkl_titel")).strong());
        for vessel in &analysis.included {
            let parents = vessel.parents.join(", ");
            let line = tf(
                "s_fav_inkl_zeile",
                &[("name", Arg::from(vessel.name.as_str())), ("eltern", Arg::from(parents.as_str()))],
            );
            let shown =
                ui.add(egui::Label::new(RichText::new(line).small().color(sub)).wrap().sense(egui::Sense::hover()));
            shown.on_hover_text(tf("s_fav_inkl_hinweis", &[("eltern", Arg::from(parents.as_str()))]));
        }
    }
    if !analysis.unknown.is_empty() {
        ui.add_space(GAP);
        small(ui, &tf("s_fav_unbekannt", &[("namen", Arg::from(analysis.unknown.join(", ")))]), sub);
    }
    if analysis.slots.iter().any(|s| s.primary.iter().any(|l| l.provisional)) {
        ui.add_space(GAP);
        small(ui, &t("s_fav_vorlaeufig_hinweis"), sub);
    }
    ui.add_space(GAP);
    small(ui, &t("s_fav_quelle"), sub);
    let source = &fleet_analysis::data().source;
    let date = shown_date(&source.ships_updated, language::current());
    small(ui, &tf("s_fav_stand", &[("datum", Arg::from(date))]), sub);
    if widgets::external_link(ui, scheme, &t("s_fav_link")).clicked() && !source.repository.is_empty() {
        browser::open_in_browser(&source.repository);
    }
}

/// The fleet analysis, the second tab of the hangar page; built only while open.
pub fn show(ui: &mut Ui, scheme: &Scheme, view: &mut FleetView, entries: &[&Map], game: &ErkulShips) {
    if !view.open {
        return;
    }
    let analysis = view.analysis_with(entries, game);
    body(ui, scheme, &analysis, entries, &mut view.heights);
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::jsonio::{self, Value};
    use versekit_core::language::{Lang, with_language};

    const HANGAR: &str = r#"[
        {"name": "Carrack", "herkunft": "pledge", "schmelzbar": true},
        {"name": "Cutlass Black", "herkunft": "pledge", "schmelzbar": false},
        {"name": "Prospector", "herkunft": "pledge"},
        {"name": "Fury", "herkunft": "pledge"},
        {"name": "Mystery Boat", "herkunft": "ingame"}]"#;

    fn entries(text: &str) -> Vec<Map> {
        match jsonio::loads(text).expect("JSON") {
            Value::Array(items) => items.into_iter().filter_map(|v| v.as_object().cloned()).collect(),
            _ => panic!("array"),
        }
    }

    /// One frame of the fold in a page `width` wide; the texts of all nodes
    /// and how far the content reaches over the right edge.
    fn frame(ctx: &egui::Context, view: &mut FleetView, list: &[Map], width: f32) -> (Vec<String>, f32) {
        let scheme = versekit_core::theme::current();
        let refs: Vec<&Map> = list.iter().collect();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 6000.0))),
            ..Default::default()
        };
        let mut over = 0.0;
        let mut output = ctx.run_ui(input, |ui| {
            show(ui, scheme, view, &refs, &ErkulShips::default());
            over = (ui.min_rect().right() - ui.ctx().content_rect().right()).max(0.0);
        });
        output.textures_delta.clear();
        // A label shows up as a node and again as its text: each text once.
        let mut texts: Vec<String> = output
            .platform_output
            .accesskit_update
            .map(|u| u.nodes.iter().filter_map(|(_, n)| n.label().or(n.value()).map(str::to_owned)).collect())
            .unwrap_or_default();
        texts.sort();
        texts.dedup();
        (texts, over)
    }

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        ctx.enable_accesskit();
        ctx
    }

    fn settled(ctx: &egui::Context, view: &mut FleetView, list: &[Map], width: f32) -> (Vec<String>, f32) {
        let mut last = frame(ctx, view, list, width);
        for _ in 0..3 {
            last = frame(ctx, view, list, width);
        }
        last
    }

    #[test]
    fn the_data_date_reads_in_the_language() {
        assert_eq!(shown_date("2026-10-19", Lang::De), "19.10.2026");
        assert_eq!(shown_date("2026-10-09", Lang::En), "9 Oct 2026");
        assert_eq!(shown_date("garbled", Lang::De), "garbled");
        assert_eq!(shown_date("2026-13-01", Lang::En), "2026-13-01");
    }

    #[test]
    fn every_loop_of_the_data_has_an_icon_of_its_own() {
        let mut seen: HashMap<&str, &str> = HashMap::new();
        for lop in &fleet_analysis::data().loops {
            let icon = loop_icon(&lop.id);
            assert!(crate::icons::source(icon).is_some(), "{}: there is no icon {icon}", lop.id);
            // The snubs carry the rocket on purpose, as their summary card does.
            assert!(lop.id == "snub" || icon != "rocket", "{} has only the fallback icon", lop.id);
            if let Some(other) = seen.insert(icon, &lop.id) {
                panic!("{} and {other} share the icon {icon}", lop.id);
            }
        }
    }

    /// The bounds of the nodes that read `wanted`.
    fn bounds_of(
        ctx: &egui::Context,
        view: &mut FleetView,
        list: &[Map],
        width: f32,
        wanted: &str,
    ) -> Vec<egui::accesskit::Rect> {
        let mut found = Vec::new();
        for _ in 0..4 {
            let refs: Vec<&Map> = list.iter().collect();
            let scheme = versekit_core::theme::current();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 6000.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| show(ui, scheme, view, &refs, &ErkulShips::default()));
            output.textures_delta.clear();
            if let Some(update) = output.platform_output.accesskit_update {
                found = update
                    .nodes
                    .iter()
                    .filter(|(_, n)| n.value() == Some(wanted) || n.label() == Some(wanted))
                    .filter_map(|(_, n)| n.bounds())
                    .collect();
            }
        }
        found
    }

    /// The places stand as cards in two columns, one column in a narrow window; a place without a ship in a primary
    /// role says that it is a gap.
    #[test]
    fn the_places_are_cards_in_two_columns_and_a_gap_says_so() {
        // The Cutlass Black is only a secondary fighter and a secondary transporter and a primary cargo ship.
        let _language = crate::language_lock();
        let list =
            entries(r#"[{"name": "Cutlass Black", "herkunft": "pledge"}, {"name": "Carrack", "herkunft": "pledge"}]"#);
        let data = fleet_analysis::data();
        let lang = language::current();
        let name = |id: &str| data.loops.iter().find(|l| l.id == id).expect(id).name(lang).to_string();
        let ctx = context();
        let mut view = FleetView::with_open(true);
        let gap = t("s_fav_luecke_karte");
        assert!(!bounds_of(&ctx, &mut view, &list, 900.0, &gap).is_empty(), "a gap is said");
        let refs: Vec<&Map> = list.iter().collect();
        let analysis = view.analysis(&refs);
        let wide: Vec<egui::accesskit::Rect> = analysis
            .slots
            .iter()
            .filter(|r| !r.empty() && r.slot.group == Archetype::Supply)
            .take(2)
            .map(|r| bounds_of(&ctx, &mut view, &list, 900.0, r.slot.lop(data).name(lang))[0])
            .collect();
        assert_eq!(wide.len(), 2, "two places of supply are covered, {}", name("cargo"));
        assert!((wide[0].y0 - wide[1].y0).abs() < 1.0 && wide[1].x0 > wide[0].x0 + 300.0, "side by side: {wide:?}");
        let narrow: Vec<egui::accesskit::Rect> = analysis
            .slots
            .iter()
            .filter(|r| !r.empty() && r.slot.group == Archetype::Supply)
            .take(2)
            .map(|r| bounds_of(&ctx, &mut view, &list, 400.0, r.slot.lop(data).name(lang))[0])
            .collect();
        assert!(narrow[1].y0 > narrow[0].y1 && (narrow[0].x0 - narrow[1].x0).abs() < 1.0, "below: {narrow:?}");
    }

    #[test]
    fn closed_it_shows_nothing_and_builds_nothing() {
        let _language = crate::language_lock();
        let ctx = context();
        let list = entries(HANGAR);
        let mut view = FleetView::default();
        let (texts, _) = settled(&ctx, &mut view, &list, 900.0);
        assert!(texts.is_empty(), "{texts:?}");
        assert!(view.cache.is_none(), "nothing is analysed while closed");
    }

    #[test]
    fn open_it_shows_the_groups_the_one_not_covered_line_and_the_source() {
        let _language = crate::language_lock();
        let ctx = context();
        let list = entries(HANGAR);
        let mut view = FleetView { open: true, ..FleetView::default() };
        let (texts, _) = settled(&ctx, &mut view, &list, 900.0);
        for key in [
            "s_fav_gruppe_kampf",
            "s_fav_gruppe_versorgung",
            "s_fav_gruppe_reisen",
            "s_fav_quelle",
            "s_fav_schmelz_hilfe",
        ] {
            assert!(texts.contains(&t(key)), "{key}: {texts:?}");
        }
        assert!(!texts.iter().any(|x| x.starts_with("s_fa")), "a text key without a text: {texts:?}");
        let covered = t("s_fav_nicht_abgedeckt");
        assert_eq!(
            texts.iter().filter(|x| x.starts_with(&covered)).count(),
            3,
            "one line per group, not one per loop: {texts:?}"
        );
        assert!(texts.iter().any(|x| x.contains("Prospector")), "{texts:?}");
        // The orphan snub, the vehicles that come along, the unknown name.
        assert!(texts.iter().any(|x| x.contains("Fury") && x.contains("Starlancer TAC")), "{texts:?}");
        assert!(texts.iter().any(|x| x.contains("C8 Pisces") && x.contains("Carrack Expedition w/C8X")), "{texts:?}");
        assert!(texts.iter().any(|x| x.contains("Mystery Boat")), "{texts:?}");
    }

    /// An owned concept ship stands in the primary role, marked, and its card is no gap.
    #[test]
    fn a_concept_ship_closes_the_gap_and_is_marked() {
        let _language = crate::language_lock();
        let ctx = context();
        let list = entries(r#"[{"name": "Crucible", "herkunft": "pledge"}]"#);
        let mut view = FleetView { open: true, ..FleetView::default() };
        let (texts, _) = settled(&ctx, &mut view, &list, 900.0);
        let name = format!("Crucible ({})", t("s_fav_konzept_marke"));
        let line = tf("s_fa_haupt", &[("namen", Arg::from(name))]);
        assert!(texts.contains(&line), "{line}: {texts:?}");
        assert!(!texts.contains(&t("s_fav_luecke_karte")), "no gap: {texts:?}");
        assert!(!texts.iter().any(|x| x.starts_with(&tf("s_fa_geplant", &[("namen", Arg::from(""))]))), "{texts:?}");
    }

    #[test]
    fn a_secondary_role_stands_on_its_card() {
        let _language = crate::language_lock();
        let ctx = context();
        let list = entries(r#"[{"name": "Cutlass Black", "herkunft": "pledge"}]"#);
        let mut view = FleetView { open: true, ..FleetView::default() };
        let (texts, _) = settled(&ctx, &mut view, &list, 900.0);
        let line = tf("s_fav_neben", &[("namen", Arg::from("Cutlass Black"))]);
        assert!(texts.contains(&line), "{texts:?}");
        // The two cards under the groups.
        for key in ["s_fav_snubs_titel", "s_fav_snubs_keine", "s_fa_schmelz_titel"] {
            assert!(texts.contains(&t(key)), "{key}: {texts:?}");
        }
        for key in ["s_hgl_schmelzen", "s_hgl_ccu", "s_hgl_behalten"] {
            assert!(texts.contains(&format!("{}: 0", t(key))), "{key}: {texts:?}");
        }
    }

    #[test]
    fn the_analysis_is_made_again_only_when_the_hangar_changes() {
        let mut view = FleetView::default();
        let mut list = entries(HANGAR);
        let refs: Vec<&Map> = list.iter().collect();
        let first = view.analysis(&refs);
        assert!(Arc::ptr_eq(&first, &view.analysis(&refs)));
        // What the analysis does not read does not remake it.
        let mut ready = list.clone();
        versekit_core::jsonio::map_set(&mut ready[0], "einsatzbereit", Value::Bool(true));
        let refs_ready: Vec<&Map> = ready.iter().collect();
        assert!(Arc::ptr_eq(&first, &view.analysis(&refs_ready)));
        // A melt choice does.
        versekit_core::jsonio::map_set(&mut list[0], "schmelz_wahl", Value::str("nein"));
        let refs_changed: Vec<&Map> = list.iter().collect();
        let second = view.analysis(&refs_changed);
        assert!(!Arc::ptr_eq(&first, &second));
        assert_eq!(second.melt.melt, first.melt.melt - 1);
        // So do the name, the maker and the origin.
        for (key, value) in [("name", "Hammerhead"), ("hersteller", "Aegis"), ("herkunft", "ingame")] {
            let mut changed = list.clone();
            versekit_core::jsonio::map_set(&mut changed[2], key, Value::str(value));
            let refs: Vec<&Map> = changed.iter().collect();
            assert!(!Arc::ptr_eq(&second, &view.analysis(&refs)), "{key}");
            view.analysis(&refs_changed);
        }
    }

    #[test]
    fn an_empty_hangar_says_what_to_do() {
        let _language = crate::language_lock();
        let ctx = context();
        let mut view = FleetView { open: true, ..FleetView::default() };
        let (texts, _) = settled(&ctx, &mut view, &[], 900.0);
        assert!(texts.contains(&t("s_fav_leer")), "{texts:?}");
        assert!(!texts.contains(&t("s_fav_gruppe_kampf")), "{texts:?}");
    }

    #[test]
    fn open_it_sticks_out_nowhere_in_any_scheme_size_and_language() {
        let list = entries(HANGAR);
        let mut findings = Vec::new();
        for scheme in crate::test_schemes() {
            for lang in Lang::ALL {
                for points in crate::test_sizes() {
                    for width in [380.0, 880.0] {
                        let ctx = context();
                        crate::apply_size(&ctx, points);
                        let mut view = FleetView { open: true, ..FleetView::default() };
                        let refs: Vec<&Map> = list.iter().collect();
                        let over = with_language(lang, || {
                            let mut over = 0.0_f32;
                            for _ in 0..4 {
                                let input = egui::RawInput {
                                    screen_rect: Some(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        egui::vec2(width, 6000.0),
                                    )),
                                    ..Default::default()
                                };
                                let mut output = ctx.run_ui(input, |ui| {
                                    show(ui, scheme, &mut view, &refs, &ErkulShips::default());
                                    over = (ui.min_rect().right() - ui.ctx().content_rect().right()).max(0.0);
                                });
                                output.textures_delta.clear();
                            }
                            over
                        });
                        if over > 0.5 {
                            findings.push(format!(
                                "{} {lang:?} size {points} width {width}: {over:.0} too wide",
                                scheme.id
                            ));
                        }
                    }
                }
            }
        }
        assert!(findings.is_empty(), "{}", findings.join("\n"));
    }
}
