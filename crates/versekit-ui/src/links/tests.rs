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

use std::sync::Arc;

use egui::{Event, Pos2, Rect, vec2};
use versekit_core::language::{Choice, set_thread_language};

use super::*;

/// Where each converted page draws its names, and how often.
const PLACES: [(&str, &str, usize); 29] = [
    ("basetool_routes.rs", include_str!("../basetool_routes.rs"), 1),
    ("blueprint_list.rs", include_str!("../blueprint_list.rs"), 3),
    ("hangar_loaners.rs", include_str!("../hangar_loaners.rs"), 2),
    ("stock_page/relocation.rs", include_str!("../stock_page/relocation.rs"), 1),
    ("stock_page/suggestions.rs", include_str!("../stock_page/suggestions.rs"), 1),
    ("contract_finder_page.rs", include_str!("../contract_finder_page.rs"), 3),
    ("rock_box.rs", include_str!("../rock_box.rs"), 1),
    ("contract_log.rs", include_str!("../contract_log.rs"), 1),
    ("crafting_page/history.rs", include_str!("../crafting_page/history.rs"), 2),
    ("crafting_page/list.rs", include_str!("../crafting_page/list.rs"), 1),
    ("crafting_page/plan.rs", include_str!("../crafting_page/plan.rs"), 1),
    ("demand_page.rs", include_str!("../demand_page.rs"), 1),
    ("dismantle_view.rs", include_str!("../dismantle_view.rs"), 1),
    ("equipment_box.rs", include_str!("../equipment_box.rs"), 2),
    ("equipment_box/blocks.rs", include_str!("../equipment_box/blocks.rs"), 1),
    ("job_orders_page.rs", include_str!("../job_orders_page.rs"), 1),
    ("mining_page.rs", include_str!("../mining_page.rs"), 1),
    ("mining_page/signature_table.rs", include_str!("../mining_page/signature_table.rs"), 1),
    ("org_data_orders_page.rs", include_str!("../org_data_orders_page.rs"), 2),
    ("org_data_stock_page.rs", include_str!("../org_data_stock_page.rs"), 1),
    ("org_stock_page.rs", include_str!("../org_stock_page.rs"), 1),
    ("patch_changes_page.rs", include_str!("../patch_changes_page.rs"), 3),
    ("routes_page.rs", include_str!("../routes_page.rs"), 8),
    ("salvage_page.rs", include_str!("../salvage_page.rs"), 1),
    ("selling_page.rs", include_str!("../selling_page.rs"), 4),
    ("selling_route.rs", include_str!("../selling_route.rs"), 4),
    ("shopping_page.rs", include_str!("../shopping_page.rs"), 9),
    ("stock_page.rs", include_str!("../stock_page.rs"), 1),
    ("wikelo_page.rs", include_str!("../wikelo_page.rs"), 4),
];

#[test]
fn the_names_of_the_converted_pages_are_links() {
    for (file, source, expected) in PLACES {
        assert_eq!(source.matches("links::name_link").count(), expected, "{file}");
    }
    assert_eq!(include_str!("../refineries_page.rs").matches("links::name_link").count(), 1);
}

/// One frame that draws `name`; the place of the first text.
fn frame(ctx: &egui::Context, name: &str, events: Vec<Event>) -> Rect {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
        events,
        ..Default::default()
    };
    let mut at = Rect::NOTHING;
    let mut output = ctx.run_ui(input, |ui| {
        publish(ui.ctx(), Arc::new(Known { ores: [norm_material("Quantanium")].into(), ..Known::default() }));
        at = name_link(ui, Kind::Ore, name).rect;
    });
    output.textures_delta.clear();
    at
}

fn click(name: &str) -> Option<(Kind, String)> {
    let ctx = egui::Context::default();
    crate::install(&ctx);
    let at = frame(&ctx, name, Vec::new()).center();
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&ctx, name, vec![Event::PointerMoved(at)]);
    frame(&ctx, name, vec![button(true)]);
    frame(&ctx, name, vec![button(false)]);
    take(&ctx)
}

#[test]
fn only_a_name_the_page_knows_leads_somewhere() {
    assert_eq!(click("Quantanium"), Some((Kind::Ore, "Quantanium".to_string())));
    assert_eq!(click("Cheese"), None);
}

#[test]
fn the_hover_says_where_the_link_leads_in_both_languages() {
    let _language = crate::language_lock();
    let said = |name: &str, page: &str| tf("ui_name_oeffnet", &[("0", Arg::from(name)), ("1", Arg::from(page))]);
    set_thread_language(Choice::De);
    let de = hover_text(Kind::Ore, "Quantanium");
    let de_said = said("Quantanium", &t("hf_bergbau"));
    set_thread_language(Choice::En);
    let en = hover_text(Kind::Blueprint, "Omnisky");
    let en_said = said("Omnisky", &t("hf_liste"));
    set_thread_language(Choice::De);
    assert_eq!(de, de_said);
    assert_eq!(en, en_said);
    assert_ne!(de.split(' ').next(), en.split(' ').next(), "{de} / {en}");
}
