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

//! A name clicked anywhere on a page opens its entry through the jump, with the way back above it.

use egui::{Event, Pos2, Rect, vec2};
use versekit_core::language;

use super::SamplePage;
use crate::links::{self, Kind};

/// One frame with `events`; the texts it drew with their places.
fn frame(ctx: &egui::Context, page: &mut SamplePage, events: Vec<Event>) -> Vec<(String, Rect)> {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1300.0, 900.0))),
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        page.show(ui);
    });
    output.textures_delta.clear();
    fn collect(shape: &egui::Shape, into: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(text) => {
                into.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2())))
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
            _ => {}
        }
    }
    let mut texts = Vec::new();
    output.shapes.iter().for_each(|clipped| collect(&clipped.shape, &mut texts));
    texts
}

fn settle(ctx: &egui::Context, page: &mut SamplePage) -> Vec<(String, Rect)> {
    (0..4).map(|_| frame(ctx, page, Vec::new())).last().unwrap_or_default()
}

fn start() -> (egui::Context, SamplePage) {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    (ctx, SamplePage::preview())
}

#[test]
fn a_click_on_a_raw_material_of_the_refineries_opens_it_on_the_mining_page_with_the_way_back() {
    let _language = crate::language_lock();
    language::set_thread_language(language::Choice::De);
    let (ctx, mut page) = start();
    page.go_to("hf_bergbau");
    page.mining_refineries = true;
    let texts = settle(&ctx, &mut page);
    let (ores, _) = page.mining.link_words();
    let (name, at) = texts
        .iter()
        .find(|(text, _)| ores.contains(&versekit_core::stock_data::norm_material(text)))
        .cloned()
        .unwrap_or_else(|| panic!("no raw material drawn: {texts:?}"));
    let at = at.center();
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&ctx, &mut page, vec![Event::PointerMoved(at)]);
    frame(&ctx, &mut page, vec![button(true)]);
    frame(&ctx, &mut page, vec![button(false)]);
    settle(&ctx, &mut page);
    assert!(!page.mining_refineries, "the view of the mining after the click on {name:?}");
    assert_eq!(page.mining.opened(), Some(format!("erz:{name}").as_str()));
}

/// The pointer rests on a name of the refineries: the picture shows the link and where it leads.
#[test]
fn the_hover_of_a_name_stands_on_the_page_in_both_languages() {
    use egui_kittest::TestRenderer as _;
    let _language = crate::language_lock();
    for (choice, word) in [(language::Choice::De, "de"), (language::Choice::En, "en")] {
        language::set_thread_language(choice);
        let (ctx, mut page) = start();
        page.go_to("hf_bergbau");
        page.mining_refineries = true;
        let size = vec2(1100.0, 700.0);
        let mut atlas = crate::test_picture::Atlas::default();
        let mut time = 0.0;
        let mut run = |ctx: &egui::Context, page: &mut SamplePage, events: Vec<Event>| {
            time += 0.4;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                page.show(ui);
            });
            atlas.handle_delta(&mut output.textures_delta);
            output
        };
        let mut output = (0..4).map(|_| run(&ctx, &mut page, Vec::new())).last().expect("frames");
        let (ores, _) = page.mining.link_words();
        let at = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text)
                    if ores.contains(&versekit_core::stock_data::norm_material(text.galley.text())) =>
                {
                    Some(text.galley.rect.translate(text.pos.to_vec2()).center())
                }
                _ => None,
            })
            .expect("a raw material on the page");
        output = run(&ctx, &mut page, vec![Event::PointerMoved(at)]);
        for _ in 0..4 {
            output = run(&ctx, &mut page, Vec::new());
        }
        let said = versekit_core::language::t("ui_name_oeffnet");
        let said = said.split("{0}").next().unwrap_or_default().to_string();
        assert!(
            output
                .shapes
                .iter()
                .any(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text().starts_with(said.as_str()))),
            "{word}: no hover"
        );
        let ground = crate::color(versekit_core::theme::by_id(versekit_core::theme::DEFAULT).expect("scheme").bg);
        let image = crate::test_picture::picture(&ctx, &output, &atlas, size, 1.0, ground);
        crate::test_picture::keep(&image, &format!("verknuepfen-hover-{word}.png"));
    }
    language::set_thread_language(language::Choice::De);
}

/// Shops, trading posts, goods, own ships and played contracts open their page with the entry on screen.
#[test]
fn the_names_of_trade_hangar_and_contracts_open_their_page() {
    let _language = crate::language_lock();
    language::set_thread_language(language::Choice::De);
    let (ctx, mut page) = start();
    page.shops = crate::shops_page::ShopsState::with_a_shop();
    page.routes = crate::routes_page::RoutesState::with_a_post();
    page.selling = crate::selling_page::SellingState::sample();
    let [place, shop]: [String; 2] = page.shops.link_names().try_into().expect("a place and a shop");
    let ship = page.hangar.link_names().first().cloned().expect("a ship in the sample");
    let contract = page.contracts.missions.first().expect("a contract in the sample").name.clone();
    for (kind, name, key) in [
        (Kind::Shop, shop.as_str(), "hf_laeden"),
        (Kind::Shop, place.as_str(), "hf_laeden"),
        (Kind::Station, "Teasa Spaceport", "hf_verkauf"),
        (Kind::Good, "Iron", "hf_verkauf"),
        (Kind::Ship, ship.as_str(), "hf_hangar"),
        (Kind::Contract, contract.as_str(), "hf_auftragslog"),
    ] {
        page.go_to("hf_meinlager");
        settle(&ctx, &mut page);
        assert!(links::leads(&ctx, kind, name), "{kind:?} {name} is a link");
        assert!(!links::leads(&ctx, kind, "Cheese"), "{kind:?}");
        links::ask(&ctx, kind, name);
        settle(&ctx, &mut page);
        assert_eq!(page.page, key, "{kind:?} {name}");
        assert_eq!(page.came_from.as_ref().map(|(from, _)| from.as_str()), Some("hf_meinlager"), "{kind:?}");
        match kind {
            Kind::Shop if name == place => assert_eq!(page.shops.opened(), (Some(name), None)),
            Kind::Shop => assert_eq!(page.shops.opened(), (Some(place.as_str()), Some(name))),
            Kind::Station => assert!(page.trade_trips && page.routes.ends().0 == Some("8"), "{kind:?}"),
            Kind::Good => assert!(!page.trade_trips && page.selling.shows_good(name), "{kind:?}"),
            Kind::Ship => assert_eq!(page.hangar.search, name),
            Kind::Contract => assert!(page.contract_view.shows(name), "{name}"),
            _ => {}
        }
    }
}

/// Draws `add` until it stands, rests the pointer on the first text `wanted` and keeps the picture with the hover.
/// `true` when the hover said where the link leads.
fn picture_of_a_link(
    ctx: &egui::Context,
    size: egui::Vec2,
    wanted: &str,
    name: &str,
    mut add: impl FnMut(&mut egui::Ui),
) -> bool {
    use egui_kittest::TestRenderer as _;
    let mut atlas = crate::test_picture::Atlas::default();
    let mut time = 0.0;
    let mut run = |events: Vec<Event>| {
        time += 0.4;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, &mut add);
        atlas.handle_delta(&mut output.textures_delta);
        output
    };
    let mut output = (0..4).map(|_| run(Vec::new())).last().expect("frames");
    fn find(shape: &egui::Shape, wanted: &str) -> Option<Pos2> {
        match shape {
            egui::Shape::Text(text) if text.galley.text().contains(wanted) => {
                Some(text.galley.rect.translate(text.pos.to_vec2()).center())
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| find(shape, wanted)),
            _ => None,
        }
    }
    let at = output.shapes.iter().find_map(|clipped| find(&clipped.shape, wanted));
    if let Some(at) = at {
        output = run(vec![Event::PointerMoved(at)]);
        for _ in 0..4 {
            output = run(Vec::new());
        }
    }
    let scheme = versekit_core::theme::current();
    let image = crate::test_picture::picture(ctx, &output, &atlas, size, 1.0, crate::color(scheme.bg));
    crate::test_picture::keep(&image, &format!("{name}.png"));
    let said = versekit_core::language::t("ui_name_oeffnet");
    let said = said.split("{0}").next().unwrap_or_default().to_string();
    output.shapes.iter().any(|c| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text().starts_with(said.as_str())))
}

/// The links of trade and hangar on their pages, each with its hover; the pictures are kept for the eyes where
/// `VERSEKIT_PICTURES` names a folder.
#[test]
fn the_links_of_trade_and_hangar_stand_on_their_pages_with_the_hover() {
    let _language = crate::language_lock();
    for (choice, word) in [(language::Choice::De, "de"), (language::Choice::En, "en")] {
        language::set_thread_language(choice);
        let size = vec2(1100.0, 800.0);
        // Where goods go: the terminals of the places lead to the routes.
        let (ctx, mut page) = start();
        page.routes = crate::routes_page::RoutesState::with_a_post();
        page.selling = crate::selling_page::SellingState::sample();
        page.go_to("hf_verkauf");
        assert!(
            picture_of_a_link(&ctx, size, "TDD", &format!("verkauf-orte-{word}"), |ui| {
                page.show(ui);
            }),
            "{word}: no hover at the places"
        );
        // The route over two stations, below the settings of the page.
        let (ctx, mut page) = start();
        page.routes = crate::routes_page::RoutesState::with_a_post();
        page.selling = crate::selling_page::SellingState::sample();
        assert!(page.selling.show_route_sample());
        page.go_to("hf_verkauf");
        assert!(
            picture_of_a_link(&ctx, vec2(1100.0, 1600.0), "Teasa Spaceport", &format!("verkauf-route-{word}"), |ui| {
                page.show(ui);
            }),
            "{word}: no hover on the route"
        );
        // The own ships after a jump to one of them.
        let (ctx, mut page) = start();
        let ship = page.hangar.link_names().first().cloned().expect("a ship in the sample");
        page.go_to("hf_meinlager");
        // The jump is asked for within the frames of the picture: its letters stem from these frames alone.
        let mut asked = false;
        picture_of_a_link(&ctx, size, &ship, &format!("hangar-sprung-{word}"), |ui| {
            page.show(ui);
            if !std::mem::replace(&mut asked, true) {
                links::ask(ui.ctx(), Kind::Ship, &ship);
            }
        });
        // The cut link of a card of fixed width, and a title that is no name the log knows.
        let ctx = egui::Context::default();
        crate::install(&ctx);
        let title = "Recover the stolen cargo from the wreck near the outpost";
        let known = std::sync::Arc::new(links::Known { contracts: links::keys([title]), ..links::Known::default() });
        let scheme = versekit_core::theme::current();
        assert!(
            picture_of_a_link(&ctx, vec2(520.0, 200.0), "Recover", &format!("karte-gekuerzt-{word}"), |ui| {
                links::publish(ui.ctx(), known.clone());
                egui::Frame::new().fill(crate::color(scheme.field)).inner_margin(12).show(ui, |card| {
                    card.set_width(260.0);
                    links::name_link_cut(card, &[Kind::Contract], title, egui::RichText::new(title));
                    links::name_link_cut(card, &[Kind::Contract], "Unknown", egui::RichText::new("Unknown title"));
                });
            }),
            "{word}: no hover on the cut link"
        );
    }
    language::set_thread_language(language::Choice::De);
}

#[test]
fn every_kind_of_name_opens_its_page_in_the_right_view() {
    let _language = crate::language_lock();
    language::set_thread_language(language::Choice::De);
    let (ctx, mut page) = start();
    let blueprint = page.blueprints.catalog.blueprints.first().expect("a blueprint in the sample").name.clone();
    let (ores, places) = {
        let mining = page.mining.data();
        (mining.ores()[0].name.clone(), mining.places()[0].name.clone())
    };
    for (kind, name, key) in [
        (Kind::Ore, ores.as_str(), "hf_bergbau"),
        (Kind::Place, places.as_str(), "hf_bergbau"),
        (Kind::Blueprint, blueprint.as_str(), "hf_liste"),
        (Kind::Item, blueprint.as_str(), "hf_herstellung"),
    ] {
        page.go_to("hf_meinlager");
        (page.mining_refineries, page.list_scans, page.craft_farm) = (true, true, true);
        settle(&ctx, &mut page);
        links::ask(&ctx, kind, name);
        settle(&ctx, &mut page);
        assert_eq!(page.page, key, "{kind:?} {name}");
        assert_eq!(page.came_from.as_ref().map(|(from, _)| from.as_str()), Some("hf_meinlager"), "{kind:?}");
        match kind {
            Kind::Ore => assert_eq!(page.mining.opened(), Some(format!("erz:{name}").as_str())),
            Kind::Place => assert_eq!(page.mining.opened(), Some(format!("ort:{name}").as_str())),
            Kind::Blueprint => assert!(!page.list_scans && page.blueprint_view.search == name),
            Kind::Item => assert!(!page.craft_farm),
            Kind::Shop | Kind::Station | Kind::Ship | Kind::Contract | Kind::Good => unreachable!("not asked here"),
        }
        assert!(links::take(&ctx).is_none(), "the request is taken once");
    }
}
