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

//! Names that lead to their page. A page draws a name with [`name_link`]; a click leaves a request that the main
//! window takes after the page is drawn and opens through its jump, so the way back stays. A name the page of its
//! kind does not know stays text. The window publishes what is known before it draws a page; where nothing is
//! published (the overlay, a window of its own) every name is text.

use std::collections::HashSet;
use std::sync::Arc;

use egui::{Context, CornerRadius, Id, Response, RichText, Stroke, StrokeKind, Ui};
use versekit_core::language::{Arg, t, tf};
use versekit_core::paths::name_key;
use versekit_core::stock_data::norm_material;
use versekit_core::streamer;

/// What a name stands for, and by that the page it leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A raw material, on the mining page.
    Ore,
    /// A place where it is mined, on the mining page.
    Place,
    /// A blueprint, in the blueprint list.
    Blueprint,
    /// An item or component with a recipe, on the crafting page.
    Item,
    /// A shop, or a place with shops, on the shops page.
    Shop,
    /// A trading post, as the start on the route page.
    Station,
    /// A ship of the own hangar, on the hangar page.
    Ship,
    /// A contract that was played, in the contract log.
    Contract,
    /// A good of the trade price list, on the selling page.
    Good,
}

impl Kind {
    /// The text key of the page the name leads to.
    pub fn page(self) -> &'static str {
        match self {
            Kind::Ore | Kind::Place => "hf_bergbau",
            Kind::Blueprint => "hf_liste",
            Kind::Item => "hf_herstellung",
            Kind::Shop => "hf_laeden",
            Kind::Station => "hf_routen",
            Kind::Ship => "hf_hangar",
            Kind::Contract => "hf_auftragslog",
            Kind::Good => "hf_verkauf",
        }
    }
}

/// A mark of what each page knows, in the order of [`Kind`]: when one of them changes, the names are read anew.
pub type Count = [u64; 8];

/// The names the pages know, each set under the key its kind is matched by.
#[derive(Debug, Default)]
pub struct Known {
    /// [`norm_material`] of every raw material and of every other word for one.
    pub ores: HashSet<String>,
    /// [`name_key`] of every place with ores.
    pub places: HashSet<String>,
    /// [`name_key`] of every blueprint of the catalog.
    pub blueprints: HashSet<String>,
    /// [`name_key`] of every item with a recipe.
    pub items: Arc<HashSet<String>>,
    /// [`name_key`] of every shop and every place with shops.
    pub shops: HashSet<String>,
    /// [`name_key`] of every trading post.
    pub stations: HashSet<String>,
    /// [`name_key`] of every ship of the own hangar.
    pub ships: HashSet<String>,
    /// [`name_key`] of every contract in the log.
    pub contracts: HashSet<String>,
    /// [`name_key`] of every good with a price.
    pub goods: HashSet<String>,
}

/// The keys the names of a page are matched by.
pub fn keys(names: impl IntoIterator<Item = impl AsRef<str>>) -> HashSet<String> {
    names.into_iter().map(|name| name_key(name.as_ref())).filter(|key| !key.is_empty()).collect()
}

impl Known {
    /// Whether the page of `kind` can open `name`.
    pub fn has(&self, kind: Kind, name: &str) -> bool {
        !name.is_empty()
            && match kind {
                Kind::Ore => self.ores.contains(&norm_material(name)),
                Kind::Place => self.places.contains(&name_key(name)),
                Kind::Blueprint => self.blueprints.contains(&name_key(name)),
                Kind::Item => self.items.contains(&name_key(name)),
                Kind::Shop => self.shops.contains(&name_key(name)),
                Kind::Station => self.stations.contains(&name_key(name)),
                Kind::Ship => self.ships.contains(&name_key(name)),
                Kind::Contract => self.contracts.contains(&name_key(name)),
                Kind::Good => self.goods.contains(&name_key(name)),
            }
    }
}

fn known_id() -> Id {
    Id::unique("versekit-links-known")
}

fn asked_id() -> Id {
    Id::unique("versekit-links-asked")
}

/// Tells the links which names there are. The window calls it every frame before it draws a page.
pub fn publish(ctx: &Context, known: Arc<Known>) {
    ctx.data_mut(|data| data.insert_temp(known_id(), known));
}

/// The name clicked since the last call, with its kind.
pub fn take(ctx: &Context) -> Option<(Kind, String)> {
    ctx.data_mut(|data| {
        let asked = data.get_temp::<(Kind, String)>(asked_id());
        data.remove::<(Kind, String)>(asked_id());
        asked
    })
}

/// Asks the window to open `name`, as a click on its link does: for a name a page paints by itself.
pub fn ask(ctx: &Context, kind: Kind, name: &str) {
    ctx.data_mut(|data| data.insert_temp(asked_id(), (kind, name.to_string())));
}

/// Whether `name` leads somewhere in this frame.
pub fn leads(ctx: &Context, kind: Kind, name: &str) -> bool {
    ctx.data(|data| data.get_temp::<Arc<Known>>(known_id())).is_some_and(|known| known.has(kind, name))
}

/// What the hover of a link says: where it leads.
pub fn hover_text(kind: Kind, name: &str) -> String {
    let (name, page) = (streamer::scrub(name), t(kind.page()));
    tf("ui_name_oeffnet", &[("0", Arg::from(name.as_str())), ("1", Arg::from(page.as_str()))])
}

/// `name` as a link to the first page of `kinds` that knows it; as plain text when none does. `name` is what the
/// page looks up, `text` what stands here (the same words, or a longer line that holds them). A `text` without a
/// colour of its own is accent as a link and `plain` as text; a warning keeps its colour in both.
pub fn name_link_text(
    ui: &mut Ui,
    kinds: &[Kind],
    name: &str,
    text: RichText,
    plain: Option<egui::Color32>,
) -> Response {
    let Some(kind) = kinds.iter().copied().find(|kind| leads(ui.ctx(), *kind, name)) else {
        return ui.label(match plain {
            Some(color) => text.color(color),
            None => text,
        });
    };
    let response = ui.add(egui::Link::new(text));
    if response.has_focus() {
        let stroke = Stroke::new(2.0, ui.visuals().hyperlink_color);
        ui.painter().rect_stroke(response.rect.expand(2.0), CornerRadius::same(3), stroke, StrokeKind::Outside);
    }
    if response.clicked() {
        ask(ui.ctx(), kind, name);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(hover_text(kind, name))
}

/// [`name_link_text`] for the name alone.
pub fn name_link(ui: &mut Ui, kind: Kind, name: &str) -> Response {
    let text = streamer::scrub(name);
    name_link_text(ui, &[kind], name, RichText::new(text), None)
}

/// [`name_link_text`] for a place of fixed width: a name too long is cut with an ellipsis. As a link the text is
/// accent, whatever colour it has as text.
pub fn name_link_cut(ui: &mut Ui, kinds: &[Kind], name: &str, text: RichText) -> Response {
    let Some(kind) = kinds.iter().copied().find(|kind| leads(ui.ctx(), *kind, name)) else {
        return ui.add(egui::Label::new(text).truncate());
    };
    let shown = text.color(ui.visuals().hyperlink_color);
    // The hover below names the entry in full, so the label brings none of its own.
    let label = egui::Label::new(shown).truncate().show_tooltip_when_elided(false);
    let response = ui.add(label.sense(egui::Sense::click()));
    if response.has_focus() {
        let stroke = Stroke::new(2.0, ui.visuals().hyperlink_color);
        ui.painter().rect_stroke(response.rect.expand(2.0), CornerRadius::same(3), stroke, StrokeKind::Outside);
    }
    if response.clicked() {
        ask(ui.ctx(), kind, name);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(hover_text(kind, name))
}

#[cfg(test)]
mod tests;
