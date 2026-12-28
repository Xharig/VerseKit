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

//! What the Game.log says about the stock: the purchases and sales at a kiosk
//! and the moves of the inventory.
//!
//! ⚠ The log has no stock, only events. A purchase is certain: a request with
//! amount, class and total price, and an answer that says it went through. A
//! sale at a kiosk is the same request with `Sell` and an answer of the type
//! `Selling`. A move only says where a piece went; the stock before it is not
//! in the log, so the moves are a hint, never a sum.
//!
//! ⚠ A sale of goods at a commodity terminal has no answer line, only the
//! request (`SShopCommoditySellRequest`: shop, total, the GUID of the good, SCU
//! and its boxes). It is kept as `Requested`. The terminal lists the boxes of the
//! player (`AddPlayerCommodityItem`, a line per good with one or more pairs of box
//! size and count, all in one second) when it opens and again a few seconds after
//! a sale. A box names no good, so the boxes are counted per size: when the first
//! list after the requests (a later second than theirs) holds exactly as many
//! boxes of each size fewer as they sold, they are `BoxGone`; of fewer gone, the
//! oldest as far as the boxes reach; of more gone (boxes moved away besides), none.
//! A list that does not come (the terminal was closed, or the player had no box
//! left, which writes no line) leaves them `Requested`.
//! ⚠ The same request again within [`REPEAT_SECONDS`] of the first while that is
//! still `Requested` (the line twice, a second click) is the same sale; without
//! boxes only in the same second. ⚠ A request whose boxes are missing, cannot be
//! read or (with `transactionMode[ResourceContainer]`) do not hold its SCU is kept
//! as `Requested` and never proven by boxes. A request whose price or quantity
//! cannot be read is left out. Both are counted and noted once per run of the
//! program as a note (`Hinweis`) in the error log, never as an error.
//!
//! ⚠ With `transactionMode[Entities]` (goods carried by hand) the `quantity` is neither the pieces nor the SCU: six
//! keys of 0.01 SCU stand there as `1`. Such a sale keeps its total and has no amount (0), so nothing is taken out
//! of the stock for it and no price of one unit follows from it.
//!
//! A purchase of goods at a commodity terminal is a request alone as well (`SShopCommodityBuyRequest`: shop,
//! total as `price`, the GUID of the good, the amount in cSCU) and is kept as `Requested`; the same line twice is
//! one purchase. One whose price or amount cannot be read is left out.
//!
//! ⚠ A move is read from its `Queued` line alone: the `New` line is mostly
//! missing, often has source and target swapped and no usable class.
//! `Drop` stands in `Queued` as `Interaction`. The request number is a
//! counter that runs twice in a log (a second one for the queries starts at 1
//! again), so a result belongs to the move with the same number **and** kind,
//! never to the number alone.
//!
//! ⚠ Nothing that names the player goes into an event: no handle, no player
//! number, no `playerId`, `shopId` or `kioskId`. A place is a bare number.
//!
//! The events of every log are kept per session in `lagerjournal.json`, the
//! same way `play_stats` keeps its sessions: the key is the start of the
//! session, every log is read once (name and size), a log that grows is read
//! again and replaces its own session.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::sync::LazyLock;

use regex::Regex;

pub mod fill;
pub mod names;
pub mod suggestions;
pub mod transfers;

pub use fill::Fill;
pub use transfers::Transfer;

use crate::bounty::{self, Award, Words};
use crate::jsonio::{self, Map, Value, map_set};
use crate::location;
use crate::logread;
use crate::logsource::{LogSource, counts_own};
use crate::logtime::{Facts, candidate_lines, first_stamp, last_stamp, seconds, time_of};
use crate::mission_log::get;
use crate::mission_log::ini_files;
use crate::ordered::parallel_map;
use crate::paths::Paths;
use crate::playtime::{number, write_beside};
use crate::pypath::Flavor;
use crate::text::decode_replace;

pub const FILE: &str = "lagerjournal.json";
/// 2 holds the sales (`verkaeufe`), 3 also the sales at a commodity terminal (`nachweis`), 4 also those without
/// usable boxes, 5 also the transfers between players (`ueberweisungen`), 6 also the fill of the stock at a place
/// (`fuellstaende`), 7 also the purchases at a commodity terminal; an older journal reads every log once more.
pub const FORMAT: i64 = 8;
/// A request at a commodity terminal that equals one this many seconds before it, still unproven, is the same sale.
pub const REPEAT_SECONDS: i64 = 120;
/// The list of the boxes before a request counts when it is at most this old.
const LIST_BEFORE_SECONDS: i64 = 600;
/// The list of the boxes after a request counts when it starts at most this long after it.
const LIST_AFTER_SECONDS: i64 = 120;
/// The setting that switches the reading of the stock lines on (on by default).
pub const SETTING: &str = "lager_aus_log";

/// What a move does with a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Store,
    Interaction,
    Move,
    Split,
    Stack,
    StackAll,
}

impl Kind {
    pub const ALL: [Kind; 6] = [Kind::Store, Kind::Interaction, Kind::Move, Kind::Split, Kind::Stack, Kind::StackAll];

    /// The name the log gives it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Store => "Store",
            Kind::Interaction => "Interaction",
            Kind::Move => "Move",
            Kind::Split => "Split",
            Kind::Stack => "Stack",
            Kind::StackAll => "StackAll",
        }
    }

    /// The kind of a request type of the log; `None` for the queries and everything that moves nothing.
    pub fn from_log(name: &str) -> Option<Kind> {
        match name {
            "Drop" => Some(Kind::Interaction),
            _ => Kind::ALL.into_iter().find(|kind| kind.name() == name),
        }
    }
}

/// One end of a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Endpoint {
    /// `INVALID`: the piece comes from or goes to nowhere in the inventory (taken in the hand, put in from outside).
    Nowhere,
    /// A container of the player: backpack, crate, ship hold.
    Container,
    /// The stock at a place, with the number of the place.
    Location(String),
    Other,
}

impl Endpoint {
    fn parse(text: &str) -> Endpoint {
        if text == "INVALID" {
            return Endpoint::Nowhere;
        }
        match text.split(':').collect::<Vec<_>>().as_slice() {
            [_, "Container", _] => Endpoint::Container,
            [_, "Location", number] if !number.is_empty() => Endpoint::Location((*number).to_string()),
            _ => Endpoint::Other,
        }
    }

    /// The number of the place, when this end is the stock of a place.
    pub fn place(&self) -> Option<&str> {
        match self {
            Endpoint::Location(number) => Some(number),
            _ => None,
        }
    }
}

/// What says that a deal went through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// The shop answered with success (a kiosk).
    Answer,
    /// A commodity terminal: the sold box was gone from the next list of the player's boxes.
    BoxGone,
    /// A commodity terminal: only the request is in the log.
    Requested,
}

impl Proof {
    /// The word of the journal; an answered deal has none.
    fn word(self) -> Option<&'static str> {
        match self {
            Proof::Answer => None,
            Proof::BoxGone => Some("kiste_weg"),
            Proof::Requested => Some("angefragt"),
        }
    }

    /// The proof of a word of the journal: none is an answer, a word nobody knows counts as a request.
    fn from_word(word: Option<&str>) -> Proof {
        match word {
            None => Proof::Answer,
            Some("kiste_weg") => Proof::BoxGone,
            Some(_) => Proof::Requested,
        }
    }

    /// Does the log show that it went through?
    pub fn confirmed(self) -> bool {
        self != Proof::Requested
    }
}

/// A purchase or a sale: confirmed by the shop, or at a commodity terminal as its [`Proof`] says.
#[derive(Clone, Debug, PartialEq)]
pub struct Deal {
    /// Seconds since 1970 (UTC), the stamp of the request.
    pub time: i64,
    /// The class of the item (`behr_lmg_ballistic_01_mag`), not the name shown in the game; empty for goods.
    pub class: String,
    /// The entity GUID the shop lists the item under; for goods the GUID of their `ResourceType`.
    pub guid: String,
    /// Pieces; for goods SCU. 0 where the log does not state it.
    pub quantity: u32,
    /// The price of the request for all pieces together: paid for a purchase, received for a sale.
    pub price_total: f64,
    /// The number of the landing place at the request; `None` while the player was in flight.
    pub place: Option<String>,
    /// The name of the shop (`SCShop_CargoOfficePyroStation`).
    pub shop: String,
    pub proof: Proof,
}

/// A purchase the shop confirmed.
pub type Purchase = Deal;
/// A sale the shop confirmed or a commodity terminal was asked for.
pub type Sale = Deal;

impl Deal {
    /// The price of one piece (of one SCU for goods); a fraction when the total does not divide, 0 where the amount
    /// is not known.
    pub fn unit_price(&self) -> f64 {
        if self.quantity == 0 { 0.0 } else { self.price_total / f64::from(self.quantity) }
    }

    /// Goods of a commodity terminal, counted in SCU?
    pub fn goods(&self) -> bool {
        self.proof != Proof::Answer
    }
}

/// A move of the inventory, from its `Queued` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    pub time: i64,
    pub kind: Kind,
    /// The class of the piece; empty when the line does not name one.
    pub class: String,
    pub from: Endpoint,
    pub to: Endpoint,
    /// The amount of the source as the line gives it (the size of the moved stack, not proven to be a count).
    pub amount: i64,
    /// `Some(true)` for `Succeed`, `Some(false)` for any other result, `None` while no result line was seen.
    pub ok: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Purchase(Purchase),
    Sale(Sale),
    Movement(Movement),
    Transfer(Transfer),
    Fill(Fill),
    /// A payment per kill of a standing contract.
    Award(Award),
}

static QUEUED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"<(?:InventoryManagementRequest|Inventory Mgmt Request Queued)> Queued Request\[(\d+)\] Type\[(\w+)\] ",
        r"for '([^']*)' \[(\d+)\] Source Inventory\[([^\]]*)\] Target Inventory\[([^\]]*)\]\. ",
        r"Source\[([^\]]*)\] amount\[(-?\d+)\].*?Item\[([^\]]*)\] action\["
    ))
    .expect("pattern")
});
static COMPLETE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"<Player Inventory Request Complete> Request\[(\d+)\] for '([^']*)' \[(\d+)\] Type\[(\w+)\] Result\[(\w+)\]",
    )
    .expect("pattern")
});
static BUY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"<CEntityComponent(ShopUI|Shopping)Provider::Send(?:Shop|StandardItem)BuyRequest> Sending SShopBuyRequest - ",
        r"playerId\[(\d+)\] shopId\[[^\]]*\] shopName\[([^\]]*)\] kioskId\[[^\]]*\] client_price\[([^\]]*)\] ",
        r"itemClassGUID\[([^\]]*)\] itemName\[([^\]]*)\] quantity\[(\d+)\]"
    ))
    .expect("pattern")
});
static SELL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"<CEntityComponentShopUIProvider::SendShopSellRequest> Sending SShopSellRequest - ",
        r"playerId\[(\d+)\] shopId\[[^\]]*\] shopName\[([^\]]*)\] kioskId\[[^\]]*\] client_price\[([^\]]*)\] ",
        r"itemClassGUID\[([^\]]*)\] itemName\[([^\]]*)\] quantity\[(\d+)\]"
    ))
    .expect("pattern")
});
static ANSWER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<CEntityComponent(ShopUI|Shopping)Provider::RmShopFlowResponse>.*?result\[(\w+)\]").expect("pattern")
});
static ANSWER_TYPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"type\[(\w+)\]").expect("pattern"));
static COMMODITY_SELL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"<CEntityComponentCommodityUIProvider::SendCommoditySellRequest> Sending SShopCommoditySellRequest - ",
        r"playerId\[(\d+)\] shopId\[[^\]]*\] shopName\[([^\]]*)\] kioskId\[[^\]]*\] amount\[([^\]]*)\] ",
        r"resourceGUID\[([^\]]*)\] autoLoading\[[^\]]*\] quantity\[([^\]]*)\] transactionMode\[(\w*)\]"
    ))
    .expect("pattern")
});
static COMMODITY_BUY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"<CEntityComponentCommodityUIProvider::SendCommodityBuyRequest> Sending SShopCommodityBuyRequest - ",
        r"playerId\[(\d+)\] shopId\[[^\]]*\] shopName\[([^\]]*)\] kioskId\[[^\]]*\] price\[([^\]]*)\] ",
        r"shopPricePerCentiSCU\[[^\]]*\] resourceGUID\[([^\]]*)\] autoLoading\[[^\]]*\] quantity\[([^\]]*?) cSCU\]"
    ))
    .expect("pattern")
});
static PLAYER_BOX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"<CEntityComponentCommodityUIProvider::AddPlayerCommodityItem> AddingCommodityBox - ",
        r"playerId\[(\d+)\] shopId\[[^\]]*\] shopName\[([^\]]*)\]"
    ))
    .expect("pattern")
});
/// One kind of box in the cargo box data of a terminal line; a line may hold several.
static BOX_PAIR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"boxSize\[([^\]]*)\] \| unitAmount\[([^\]]*)\]").expect("pattern"));
/// The number at the end of the name of a single entity: `Fuse_subItem_standard_468366566217` → `Fuse_subItem_standard`.
static SERIAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"_\d{6,}$").expect("pattern"));

/// The lines worth a look; every other line cannot change anything.
static MARKERS: LazyLock<Regex> = LazyLock::new(|| {
    let literals = [
        "Queued Request[",
        "<Player Inventory Request Complete>",
        "SShopBuyRequest",
        "SShopSellRequest",
        "SShopCommoditySellRequest",
        "SShopCommodityBuyRequest",
        "AddPlayerCommodityItem",
        "RmShopFlowResponse",
        "<Update Inventory Location>",
        fill::MARK,
        "Added notification \"",
        " aUEC",
        "CSessionManager::RequestFrontEnd]",
        "<EndMission>",
    ];
    let escaped: Vec<String> = literals.iter().map(|l| regex::escape(l)).collect();
    Regex::new(&escaped.join("|")).expect("built from escaped parts")
});

/// The class a move names: the item for a store, the source for every other kind.
fn class_of(kind: Kind, source: &str, item: &str) -> String {
    let raw = if kind == Kind::Store { item } else { source };
    match raw {
        "" | "NULL" | "NONE" => String::new(),
        _ => SERIAL.replace(raw, "").into_owned(),
    }
}

/// A buy or sell request waiting for its answer.
struct Pending {
    deal: Deal,
    /// Only to tell whose request it is; never leaves this module.
    player: String,
}

/// The boxes of a terminal line: per size in SCU (as bits of the number) how many boxes, sorted by size. The
/// terminal names no good for a box, only its size.
type Boxes = Vec<(u64, u64)>;

/// The boxes of the cargo box data of `text`; `None` when a size or a number cannot be read.
fn boxes_in(text: &str) -> Option<Boxes> {
    let mut boxes: Boxes = Vec::new();
    for c in BOX_PAIR.captures_iter(text) {
        let size: f64 = c[1].trim().parse().ok().filter(|s: &f64| s.is_finite() && *s > 0.0)?;
        let count: u64 = c[2].trim().parse().ok()?;
        match boxes.iter_mut().find(|(known, _)| *known == size.to_bits()) {
            Some((_, n)) => *n += count,
            None => boxes.push((size.to_bits(), count)),
        }
    }
    boxes.sort_unstable_by(|a, b| f64::from_bits(a.0).total_cmp(&f64::from_bits(b.0)));
    Some(boxes)
}

/// The SCU of `boxes`.
fn scu_of(boxes: &Boxes) -> f64 {
    boxes.iter().map(|(size, count)| f64::from_bits(*size) * *count as f64).sum()
}

/// One list of the player's boxes at a commodity terminal: per size how many boxes in all its lines.
struct Listing {
    shop: String,
    player: String,
    first: i64,
    last: i64,
    boxes: HashMap<u64, u64>,
}

impl Listing {
    fn count(&self, size: u64) -> u64 {
        self.boxes.get(&size).copied().unwrap_or(0)
    }
}

/// A sale at a commodity terminal that waits for the next list of the player's boxes.
struct Awaiting {
    /// Index into `events`.
    index: usize,
    time: i64,
    shop: String,
    player: String,
    boxed: Boxes,
    /// Per size of its boxes, how many boxes of that size the list before the request held.
    before: Vec<(u64, u64)>,
}

/// A request at a commodity terminal, to know it again when it comes once more.
struct Asked {
    /// Index into `events`.
    index: usize,
    time: i64,
    player: String,
    shop: String,
    guid: String,
    quantity: u32,
    price: u64,
    boxed: Boxes,
}

#[derive(Default)]
struct Reading {
    events: Vec<(Event, Option<String>)>,
    /// The move of each (request number, kind) that has no result yet, as an index into `events`.
    open: HashMap<(String, Kind), usize>,
    /// Player number → handle in lower case, from the lines that carry both.
    handles: HashMap<String, String>,
    /// The requests waiting for an answer, one queue per way of buying.
    waiting: [VecDeque<Pending>; 2],
    /// The sell requests waiting for an answer.
    selling: VecDeque<Pending>,
    landing: Option<String>,
    /// The list of the player's boxes being read now.
    listing: Option<Listing>,
    /// The last complete list of the player's boxes, by shop and player number.
    listed: HashMap<(String, String), Listing>,
    /// The sales at a commodity terminal waiting for the next list of boxes.
    awaiting: Vec<Awaiting>,
    /// The recent requests at a commodity terminal.
    asked: Vec<Asked>,
    odd: Odd,
    /// The first line of a transfer notification seen last, waiting for its amount: its stamp and its way.
    transfer_head: Option<(String, bool)>,
    /// The index into `events` of the last transfer.
    last_transfer: Option<usize>,
    /// Place number → index into `events` of the fill of that place.
    fill_at: HashMap<String, usize>,
    /// Which standing contract that pays per kill runs, for its payments.
    bounty: bounty::Counter,
}

/// The sell requests at a commodity terminal of a log that do not have the usual form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Odd {
    /// Kept as `Requested` without a check by boxes: the boxes are missing, unreadable or do not hold the SCU.
    pub unboxed: usize,
    /// Left out: the price or the quantity cannot be read or is out of range.
    pub unreadable: usize,
    /// The first [`ODD_EXAMPLES`] of these lines as the log has them.
    pub examples: Vec<String>,
}

/// So many odd lines are kept as examples.
pub const ODD_EXAMPLES: usize = 3;

impl Odd {
    fn is_empty(&self) -> bool {
        self.unboxed == 0 && self.unreadable == 0
    }

    /// Counts `line` as left out (`unreadable`) or as kept without boxes.
    fn count(&mut self, line: &str, unreadable: bool) {
        if unreadable {
            self.unreadable += 1;
        } else {
            self.unboxed += 1;
        }
        if self.examples.len() < ODD_EXAMPLES {
            self.examples.push(crate::text::py_strip(line).to_string());
        }
    }
}

impl Reading {
    fn line(&mut self, line: &str, own: &dyn Fn(&str) -> bool) {
        if let Some(award) = self.bounty.line(line) {
            self.events.push((Event::Award(award), None));
        }
        if line.contains("Queued Request[") {
            self.queued(line, own);
        } else if line.contains("<Player Inventory Request Complete>") {
            self.complete(line, own);
        } else if line.contains("SShopBuyRequest") {
            self.buy(line);
        } else if line.contains("SShopSellRequest") {
            self.sell(line);
        } else if line.contains("SShopCommoditySellRequest") {
            self.commodity_sell(line);
        } else if line.contains("SShopCommodityBuyRequest") {
            self.commodity_buy(line);
        } else if line.contains("AddPlayerCommodityItem") {
            self.player_box(line);
        } else if line.contains("RmShopFlowResponse") {
            self.answer(line);
        } else if line.contains("<Update Inventory Location>")
            && let Some((_, now)) = location::change_in(line)
        {
            self.landing = Some(now).filter(|n| n != location::NOWHERE);
        } else if line.contains(fill::MARK) {
            self.fill(line);
        } else if line.contains("Added notification \"") {
            self.transfer_head = transfers::head(line).map(|incoming| (time_of(line).to_string(), incoming));
        } else if let Some((stamp, incoming)) = self.transfer_head.take_if(|(stamp, _)| time_of(line) == stamp.as_str())
            && let Some(amount) = transfers::amount(line)
            && let Some(time) = seconds(&stamp)
        {
            self.transfer(Transfer { time, incoming, amount });
        }
    }

    /// Keeps the fill of the places a drag line names; a later line of a place replaces the one before it.
    fn fill(&mut self, line: &str) {
        let Some(time) = seconds(time_of(line)) else { return };
        for fill in fill::fills_in(line, time) {
            match self.fill_at.get(&fill.place) {
                Some(&index) => self.events[index].0 = Event::Fill(fill),
                None => {
                    self.fill_at.insert(fill.place.clone(), self.events.len());
                    self.events.push((Event::Fill(fill), None));
                }
            }
        }
    }

    /// Keeps a transfer unless the one before it is the same one (the game notifies twice).
    fn transfer(&mut self, transfer: Transfer) {
        let same = |index: &usize| matches!(&self.events[*index].0, Event::Transfer(last) if *last == transfer);
        if self.last_transfer.as_ref().is_some_and(same) {
            return;
        }
        self.last_transfer = Some(self.events.len());
        self.events.push((Event::Transfer(transfer), None));
    }

    fn queued(&mut self, line: &str, own: &dyn Fn(&str) -> bool) {
        let Some(c) = QUEUED.captures(line) else { return };
        self.handles.insert(c[4].to_string(), c[3].to_lowercase());
        let Some(kind) = Kind::from_log(&c[2]) else { return };
        let Some(time) = seconds(time_of(line)) else { return };
        if !own(&c[3]) {
            return;
        }
        let movement = Movement {
            time,
            kind,
            class: class_of(kind, &c[7], &c[9]),
            from: Endpoint::parse(&c[5]),
            to: Endpoint::parse(&c[6]),
            amount: c[8].parse().unwrap_or(0),
            ok: None,
        };
        let key = (c[1].to_string(), kind);
        // The same line twice (both marks of the log naming one request) is one move.
        if let Some(&index) = self.open.get(&key)
            && matches!(&self.events[index].0, Event::Movement(earlier) if earlier == &movement)
        {
            return;
        }
        self.open.insert(key, self.events.len());
        self.events.push((Event::Movement(movement), None));
    }

    fn complete(&mut self, line: &str, own: &dyn Fn(&str) -> bool) {
        let Some(c) = COMPLETE.captures(line) else { return };
        self.handles.insert(c[3].to_string(), c[2].to_lowercase());
        let Some(kind) = Kind::from_log(&c[4]) else { return };
        if !own(&c[2]) {
            return;
        }
        if let Some(index) = self.open.remove(&(c[1].to_string(), kind))
            && let Event::Movement(movement) = &mut self.events[index].0
        {
            movement.ok = Some(&c[5] == "Succeed");
        }
    }

    /// The request of a line from the captures player, shop, price, GUID, class and amount, in this order from
    /// `first` on; `None` for a request of no piece or a price that is no number.
    fn request(&self, line: &str, c: &regex::Captures<'_>, first: usize) -> Option<Pending> {
        let time = seconds(time_of(line))?;
        let field = |n: usize| &c[first + n];
        let (Ok(price_total), Ok(quantity)) = (field(2).parse::<f64>(), field(5).parse::<u32>()) else { return None };
        if quantity == 0 || !price_total.is_finite() || price_total < 0.0 {
            return None;
        }
        let deal = Deal {
            time,
            class: field(4).to_string(),
            guid: field(3).to_string(),
            quantity,
            price_total,
            place: self.landing.clone(),
            shop: field(1).to_string(),
            proof: Proof::Answer,
        };
        Some(Pending { deal, player: field(0).to_string() })
    }

    /// A sell request at a commodity terminal: kept at once as `Requested`, or added to the same request a moment
    /// before it. A request without usable boxes is kept without them (counted in `unboxed`); one whose price or
    /// quantity cannot be read is left out (counted in `unreadable`).
    fn commodity_sell(&mut self, line: &str) {
        self.close_listing();
        let Some(c) = COMMODITY_SELL.captures(line) else { return };
        let Some(time) = seconds(time_of(line)) else { return };
        let entities = &c[6] == "Entities";
        let scu = if entities { Ok(0.0) } else { c[5].trim().parse::<f64>() };
        let (Ok(price_total), Ok(scu)) = (c[3].trim().parse::<f64>(), scu) else {
            return self.odd.count(line, true);
        };
        let amount_odd = !entities && (!scu.is_finite() || scu < 1.0 || scu.fract() != 0.0);
        if !price_total.is_finite() || price_total < 0.0 || amount_odd {
            return self.odd.count(line, true);
        }
        let boxed = boxes_in(&line[c.get(0).map_or(0, |m| m.end())..])
            .filter(|b| &c[6] != "ResourceContainer" || (!b.is_empty() && (scu_of(b) - scu).abs() <= 1e-6));
        let unboxed = boxed.is_none();
        let boxed = boxed.unwrap_or_default();
        let quantity = scu as u32;
        let (player, shop, guid) = (c[1].to_string(), c[2].to_string(), c[4].to_string());
        self.asked.retain(|a| time - a.time <= REPEAT_SECONDS);
        let price = price_total.to_bits();
        // The window counts from the first request; a request without boxes is the same only in the same second.
        let repeated = self.asked.iter().find(|a| {
            (&a.player, &a.shop, &a.guid, a.quantity, a.price, &a.boxed)
                == (&player, &shop, &guid, quantity, price, &boxed)
                && (!boxed.is_empty() || a.time == time)
                && matches!(&self.events[a.index].0, Event::Sale(deal) if deal.proof == Proof::Requested)
        });
        let index = match repeated {
            Some(earlier) => earlier.index,
            None => {
                let deal = Deal {
                    time,
                    class: String::new(),
                    guid: guid.clone(),
                    quantity,
                    price_total,
                    place: self.landing.clone(),
                    shop: shop.clone(),
                    proof: Proof::Requested,
                };
                self.events.push((Event::Sale(deal), Some(player.clone())));
                if unboxed {
                    self.odd.count(line, false);
                }
                let index = self.events.len() - 1;
                self.asked.push(Asked {
                    index,
                    time,
                    player: player.clone(),
                    shop: shop.clone(),
                    guid,
                    quantity,
                    price,
                    boxed: boxed.clone(),
                });
                index
            }
        };
        if boxed.is_empty() || self.awaiting.iter().any(|a| a.index == index) {
            return;
        }
        let Some(list) = self.listed.get(&(shop.clone(), player.clone())) else { return };
        if time - list.last > LIST_BEFORE_SECONDS {
            return;
        }
        let before: Vec<(u64, u64)> = boxed.iter().map(|(size, _)| (*size, list.count(*size))).collect();
        // A list that did not hold the boxes sold can prove nothing about them.
        if before.iter().zip(&boxed).all(|((_, held), (_, sold))| held >= sold) {
            self.awaiting.push(Awaiting { index, time, shop, player, boxed, before });
        }
    }

    /// A buy request at a commodity terminal: kept at once as `Requested`; the same line again is the same purchase.
    /// One whose price or amount cannot be read is left out.
    fn commodity_buy(&mut self, line: &str) {
        self.close_listing();
        let Some(c) = COMMODITY_BUY.captures(line) else { return };
        let Some(time) = seconds(time_of(line)) else { return };
        let (Ok(price_total), Ok(cscu)) = (c[3].trim().parse::<f64>(), c[5].trim().parse::<f64>()) else { return };
        if !price_total.is_finite() || price_total < 0.0 || !cscu.is_finite() || cscu <= 0.0 {
            return;
        }
        let deal = Deal {
            time,
            class: String::new(),
            guid: c[4].to_string(),
            quantity: ((cscu / 100.0).round() as u32).max(1),
            price_total,
            place: self.landing.clone(),
            shop: c[2].to_string(),
            proof: Proof::Requested,
        };
        let player = c[1].to_string();
        let repeated = self.events.last().is_some_and(|(event, by)| {
            by.as_deref() == Some(player.as_str()) && matches!(event, Event::Purchase(last) if *last == deal)
        });
        if !repeated {
            self.events.push((Event::Purchase(deal), Some(player)));
        }
    }

    /// One line of the player's list at a commodity terminal, with all its boxes; a line of another shop, player or
    /// second starts a new list.
    fn player_box(&mut self, line: &str) {
        let Some(c) = PLAYER_BOX.captures(line) else { return };
        let Some(time) = seconds(time_of(line)) else { return };
        let Some(boxed) = boxes_in(&line[c.get(0).map_or(0, |m| m.end())..]).filter(|b| !b.is_empty()) else {
            return;
        };
        let (player, shop) = (&c[1], &c[2]);
        if self.listing.as_ref().is_some_and(|l| l.shop != shop || l.player != player || time - l.last > 1) {
            self.close_listing();
        }
        let listing = self.listing.get_or_insert_with(|| Listing {
            shop: shop.to_string(),
            player: player.to_string(),
            first: time,
            last: time,
            boxes: HashMap::new(),
        });
        listing.last = time;
        for (size, count) in boxed {
            *listing.boxes.entry(size).or_default() += count;
        }
    }

    /// Ends the list being read and settles the sales of its shop and player from a second before it on: per size,
    /// the boxes gone since the list before them must not be more than these sales asked for, or something else
    /// took boxes away and none of them is proven. Of fewer boxes gone, the oldest sales are `BoxGone` as far as the
    /// boxes reach. A list in the second of a request may come before its answer: the sale waits on.
    fn close_listing(&mut self) {
        let Some(list) = self.listing.take() else { return };
        let (mut settled, waiting): (Vec<Awaiting>, Vec<Awaiting>) = std::mem::take(&mut self.awaiting)
            .into_iter()
            .partition(|a| a.shop == list.shop && a.player == list.player && a.time < list.first);
        self.awaiting = waiting;
        settled.retain(|a| list.first - a.time <= LIST_AFTER_SECONDS);
        settled.sort_by_key(|a| (a.time, a.index));
        let mut asked: HashMap<u64, u64> = HashMap::new();
        let mut held: HashMap<u64, u64> = HashMap::new();
        for a in &settled {
            for (size, count) in &a.boxed {
                *asked.entry(*size).or_default() += count;
            }
            for (size, before) in &a.before {
                held.entry(*size).or_insert(*before);
            }
        }
        let mut gone: HashMap<u64, u64> =
            held.iter().map(|(size, before)| (*size, before.saturating_sub(list.count(*size)))).collect();
        let unclear = gone.iter().any(|(size, n)| *n > asked.get(size).copied().unwrap_or(0));
        if !unclear {
            for a in &settled {
                if !a.boxed.iter().all(|(size, count)| gone.get(size).copied().unwrap_or(0) >= *count) {
                    break;
                }
                for (size, count) in &a.boxed {
                    if let Some(left) = gone.get_mut(size) {
                        *left -= count;
                    }
                }
                if let Event::Sale(deal) = &mut self.events[a.index].0 {
                    deal.proof = Proof::BoxGone;
                }
            }
        }
        self.listed.insert((list.shop.clone(), list.player.clone()), list);
    }

    fn buy(&mut self, line: &str) {
        let Some(c) = BUY.captures(line) else { return };
        let Some(pending) = self.request(line, &c, 2) else { return };
        let way = usize::from(&c[1] == "Shopping");
        self.waiting[way].push_back(pending);
    }

    fn sell(&mut self, line: &str) {
        let Some(c) = SELL.captures(line) else { return };
        if let Some(pending) = self.request(line, &c, 1) {
            self.selling.push_back(pending);
        }
    }

    fn answer(&mut self, line: &str) {
        let Some(c) = ANSWER.captures(line) else { return };
        let way = usize::from(&c[1] == "Shopping");
        let (queue, sale) = match ANSWER_TYPE.captures(line).as_ref().map(|t| &t[1]) {
            None | Some("Buying") => (&mut self.waiting[way], false),
            // Only the kiosk way is known to sell.
            Some("Selling") if way == 0 => (&mut self.selling, true),
            // A flow that is neither takes no request with it.
            Some(_) => return,
        };
        let Some(done) = queue.pop_front() else { return };
        if &c[2] == "Success" {
            let event = if sale { Event::Sale(done.deal) } else { Event::Purchase(done.deal) };
            self.events.push((event, Some(done.player)));
        }
    }
}

/// The events of one log's text, in the order of the log: every move the player's inventory queued (with its
/// result when the log has one) and every purchase and sale the shop confirmed.
///
/// `account` is the player of this log; only its own lines count. A deal names the player by number only,
/// so it counts unless that number is known to belong to another handle. Without an account everyone counts.
pub fn parse_text(text: &str, account: Option<&str>) -> Vec<Event> {
    parse_text_odd(text, account).0
}

/// [`parse_text`] and the sell requests at a commodity terminal of the text that do not have the usual form.
pub fn parse_text_odd(text: &str, account: Option<&str>) -> (Vec<Event>, Odd) {
    parse_with(text, account, &Words::default())
}

/// [`parse_text_odd`] with the wording of the language files for the payments per kill.
fn parse_with(text: &str, account: Option<&str>, words: &Words) -> (Vec<Event>, Odd) {
    let account = account.filter(|a| !a.is_empty()).map(str::to_lowercase);
    let own = |handle: &str| account.as_deref().is_none_or(|a| handle.to_lowercase() == a);
    let mut reading = Reading { bounty: bounty::Counter::new(words.clone()), ..Reading::default() };
    for line in candidate_lines(text, &MARKERS) {
        reading.line(line, &own);
    }
    reading.close_listing();
    let Reading { events, handles, odd, .. } = reading;
    let events = events
        .into_iter()
        .filter(|(_, player)| player.as_ref().and_then(|number| handles.get(number)).is_none_or(|handle| own(handle)))
        .map(|(event, _)| event)
        .collect();
    (events, odd)
}

/// The place in the error log of the note on odd sell requests at a commodity terminal.
pub const ODD_LABEL: &str = "stock_journal.terminal_sale";

/// The text of the note on `odd`, in the current language: the counts, then the example lines, one per line;
/// `None` when there is nothing to note.
pub fn odd_note(odd: &Odd) -> Option<String> {
    if odd.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    if odd.unboxed > 0 {
        parts.push(crate::language::tf("s_lj_ohne_kisten", &[("anzahl", odd.unboxed.into())]));
    }
    if odd.unreadable > 0 {
        parts.push(crate::language::tf("s_lj_unlesbar", &[("anzahl", odd.unreadable.into())]));
    }
    let mut text = parts.join(" ");
    if !odd.examples.is_empty() {
        text.push('\n');
        text.push_str(&crate::language::t("s_lj_beispiele"));
        for line in &odd.examples {
            text.push('\n');
            text.push_str(line);
        }
    }
    Some(text)
}

/// Per log file, what was already noted in this run of the program.
static NOTED: std::sync::Mutex<Option<HashMap<String, Odd>>> = std::sync::Mutex::new(None);

/// What `read` (per log file what its reading found) adds to what `noted` holds for the same files; `noted` takes
/// the new counts.
fn odd_new_since(noted: &mut HashMap<String, Odd>, read: &[(String, Odd)]) -> Odd {
    let mut new = Odd::default();
    for (path, odd) in read {
        let before = noted.insert(path.clone(), odd.clone()).unwrap_or_default();
        let (unboxed, unreadable) =
            (odd.unboxed.saturating_sub(before.unboxed), odd.unreadable.saturating_sub(before.unreadable));
        if unboxed + unreadable == 0 {
            continue;
        }
        new.unboxed += unboxed;
        new.unreadable += unreadable;
        let room = ODD_EXAMPLES - new.examples.len();
        new.examples.extend(odd.examples.iter().filter(|line| !before.examples.contains(line)).take(room).cloned());
    }
    new
}

/// Writes one note (`Hinweis`, which the button "Fehler melden" does not count) for what `read` found beyond what
/// this run of the program noted already; true if a note was written. The error log redacts the example lines.
pub fn note_odd(
    log: &crate::error_log::ErrorLog<'_>,
    noted: &mut HashMap<String, Odd>,
    read: &[(String, Odd)],
) -> bool {
    match odd_note(&odd_new_since(noted, read)) {
        Some(text) => log.record(ODD_LABEL, None, &text),
        None => false,
    }
}

impl Endpoint {
    fn to_text(&self) -> String {
        match self {
            Endpoint::Nowhere => "kein".into(),
            Endpoint::Container => "behaelter".into(),
            Endpoint::Location(number) => format!("ort:{number}"),
            Endpoint::Other => "anderes".into(),
        }
    }

    fn from_text(text: &str) -> Endpoint {
        match text {
            "kein" => Endpoint::Nowhere,
            "behaelter" => Endpoint::Container,
            _ => match text.strip_prefix("ort:") {
                Some(number) if !number.is_empty() => Endpoint::Location(number.to_string()),
                _ => Endpoint::Other,
            },
        }
    }
}

fn int_of(value: &Value, key: &str) -> Option<i64> {
    match value.get(key)? {
        Value::Int(text) => text.parse().ok(),
        _ => None,
    }
}

fn text_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key)?.as_str()
}

impl Deal {
    /// The entry of the journal: `zeit`, `klasse`, `guid`, `menge`, `preis` (the total), `ort` (empty in flight),
    /// `laden` and, for a commodity terminal, `nachweis` (`angefragt` or `kiste_weg`).
    pub fn to_value(&self) -> Value {
        let mut fields = vec![
            ("zeit".into(), Value::int(self.time)),
            ("klasse".into(), Value::str(&self.class)),
            ("guid".into(), Value::str(&self.guid)),
            ("menge".into(), Value::int(i64::from(self.quantity))),
            ("preis".into(), Value::Float(self.price_total)),
            ("ort".into(), Value::str(self.place.clone().unwrap_or_default())),
            ("laden".into(), Value::str(&self.shop)),
        ];
        if let Some(word) = self.proof.word() {
            fields.push(("nachweis".into(), Value::str(word)));
        }
        Value::Object(fields)
    }

    /// The deal of an entry of the journal; `None` when a field is missing.
    pub fn from_value(value: &Value) -> Option<Deal> {
        let price_total = match value.get("preis")? {
            Value::Float(price) => *price,
            Value::Int(text) => text.parse().ok()?,
            _ => return None,
        };
        Some(Deal {
            time: int_of(value, "zeit")?,
            class: text_of(value, "klasse")?.to_string(),
            guid: text_of(value, "guid")?.to_string(),
            quantity: u32::try_from(int_of(value, "menge")?).ok()?,
            price_total,
            place: Some(text_of(value, "ort")?.to_string()).filter(|p| !p.is_empty()),
            shop: text_of(value, "laden")?.to_string(),
            proof: Proof::from_word(text_of(value, "nachweis")),
        })
    }
}

impl Movement {
    /// The entry of the journal: `zeit`, `art`, `klasse`, `quelle`, `ziel`, `menge` and `ok` (`null` without a
    /// result line).
    pub fn to_value(&self) -> Value {
        Value::Object(vec![
            ("zeit".into(), Value::int(self.time)),
            ("art".into(), Value::str(self.kind.name())),
            ("klasse".into(), Value::str(&self.class)),
            ("quelle".into(), Value::str(self.from.to_text())),
            ("ziel".into(), Value::str(self.to.to_text())),
            ("menge".into(), Value::int(self.amount)),
            ("ok".into(), self.ok.map_or(Value::Null, Value::Bool)),
        ])
    }

    /// The move of an entry of the journal; `None` when a field is missing.
    pub fn from_value(value: &Value) -> Option<Movement> {
        let ok = match value.get("ok")? {
            Value::Bool(b) => Some(*b),
            Value::Null => None,
            _ => return None,
        };
        Some(Movement {
            time: int_of(value, "zeit")?,
            kind: Kind::from_log(text_of(value, "art")?)?,
            class: text_of(value, "klasse")?.to_string(),
            from: Endpoint::from_text(text_of(value, "quelle")?),
            to: Endpoint::from_text(text_of(value, "ziel")?),
            amount: int_of(value, "menge")?,
            ok,
        })
    }
}

/// The session entry of one log's text and its events: `von`, `bis` (seconds, UTC), `kaeufe`, `verkaeufe`,
/// `bewegungen`, `ueberweisungen`, `fuellstaende`, and `praemien` where a payment per kill came.
/// `None` without an event, or when the stamps make no session.
pub fn session_entry(text: &str, events: &[Event]) -> Option<Map> {
    if events.is_empty() {
        return None;
    }
    let facts = Facts::of(text);
    entry_between(facts.first.as_deref(), facts.last.as_deref(), events)
}

/// The session entry of the events of a log with its first and its last stamp.
fn entry_between(first: Option<&str>, last: Option<&str>, events: &[Event]) -> Option<Map> {
    if events.is_empty() {
        return None;
    }
    let start = seconds(first.unwrap_or("")).filter(|s| *s != 0)?;
    let end = seconds(last.unwrap_or("")).filter(|s| *s != 0)?;
    if end < start {
        return None;
    }
    let mut bought = Vec::new();
    let mut sold = Vec::new();
    let mut moved = Vec::new();
    let mut transferred = Vec::new();
    let mut filled = Vec::new();
    let mut awarded = Vec::new();
    for event in events {
        match event {
            Event::Purchase(purchase) => bought.push(purchase.to_value()),
            Event::Sale(sale) => sold.push(sale.to_value()),
            Event::Movement(movement) => moved.push(movement.to_value()),
            Event::Transfer(transfer) => transferred.push(transfer.to_value()),
            Event::Fill(fill) => filled.push(fill.to_value()),
            Event::Award(award) => awarded.push(Value::Object(vec![
                ("zeit".into(), Value::int(award.time)),
                ("betrag".into(), Value::int(award.amount)),
            ])),
        }
    }
    let mut entry: Map = vec![
        ("von".into(), Value::int(start)),
        ("bis".into(), Value::int(end)),
        ("kaeufe".into(), Value::Array(bought)),
        ("verkaeufe".into(), Value::Array(sold)),
        ("bewegungen".into(), Value::Array(moved)),
        ("ueberweisungen".into(), Value::Array(transferred)),
        ("fuellstaende".into(), Value::Array(filled)),
    ];
    if !awarded.is_empty() {
        entry.push(("praemien".into(), Value::Array(awarded)));
    }
    Some(entry)
}

/// The session entry of one log's text; see [`parse_text`] for `account`.
pub fn read_log_text(text: &str, account: Option<&str>) -> Option<Map> {
    session_entry(text, &parse_text(text, account))
}

/// What [`read_log`] keeps of a log it read: the lines worth a look so far, each ended by `\n`, and the first
/// and the last stamp.
#[derive(Default)]
struct Journaled {
    lines: String,
    first: Option<String>,
    last: Option<String>,
}

impl Journaled {
    fn piece(&mut self, text: &str) {
        if self.first.is_none() {
            self.first = first_stamp(text).map(str::to_string);
        }
        if let Some(last) = last_stamp(text) {
            self.last = Some(last.to_string());
        }
        for line in candidate_lines(text, &MARKERS) {
            self.lines.push_str(line);
            self.lines.push('\n');
        }
    }

    /// The session entry of what was read, with `rest` (the last line, not yet ended) after it, and its odd sell
    /// requests at a commodity terminal.
    fn entry(&self, rest: &str, account: Option<&str>, words: &Words) -> (Option<Map>, Odd) {
        let first = self.first.as_deref().or_else(|| first_stamp(rest));
        // Like `Facts::of`: a log without a first stamp has no last one either.
        let last = first.and(last_stamp(rest).or(self.last.as_deref()));
        let mut lines = std::borrow::Cow::Borrowed(self.lines.as_str());
        for line in candidate_lines(rest, &MARKERS) {
            let all = lines.to_mut();
            all.push_str(line);
            all.push('\n');
        }
        let (events, odd) = parse_with(&lines, account, words);
        (entry_between(first, last, &events), odd)
    }
}

/// The logs [`read_log`] read last.
static JOURNALED: logread::Kept<Journaled> = logread::Kept::new();

/// [`read_log_text`] of a log file; an unreadable one has none.
///
/// ⚠ The file is read a piece at a time and only the lines worth a look are kept; a log read before in the
/// same session is read on from where the last reading stopped.
pub fn read_log(path: &str, account: Option<&str>) -> Option<Map> {
    read_log_odd(path, account, &Words::default()).0
}

/// [`read_log`] and the odd sell requests at a commodity terminal of the whole log.
fn read_log_odd(path: &str, account: Option<&str>, words: &Words) -> (Option<Map>, Odd) {
    let read = || {
        let mut opened = logread::open(path).ok()?;
        let (mut seen, start) = match JOURNALED.take(&opened) {
            Some(followed) => (followed.state, followed.next),
            None => (Journaled::default(), 0),
        };
        let next = logread::read_lines(&mut opened.file, start, opened.size, false, |b| seen.piece(&decode_replace(b)))
            .ok()?;
        let rest = logread::read_rest(&mut opened.file, next, opened.size).ok()?;
        let found = seen.entry(&decode_replace(&rest), account, words);
        JOURNALED.put(logread::Followed { session: opened.session, next, state: seen });
        Some(found)
    };
    read().unwrap_or_default()
}

/// One session of the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// Seconds since 1970 (UTC) of the first stamp of the log.
    pub start: i64,
    pub purchases: Vec<Purchase>,
    pub sales: Vec<Sale>,
    pub movements: Vec<Movement>,
    pub transfers: Vec<Transfer>,
    /// The payments per kill of standing contracts.
    pub awards: Vec<Award>,
}

/// The sessions of the journal, oldest first.
pub fn sessions(data: &Map) -> Vec<Session> {
    let Some(Value::Object(entries)) = get(data, "sitzungen") else { return Vec::new() };
    let mut found: Vec<Session> = entries
        .iter()
        .filter_map(|(_, entry)| {
            let list = |key: &str| match entry.get(key) {
                Some(Value::Array(items)) => items.clone(),
                _ => Vec::new(),
            };
            Some(Session {
                start: int_of(entry, "von")?,
                purchases: list("kaeufe").iter().filter_map(Deal::from_value).collect(),
                sales: list("verkaeufe").iter().filter_map(Deal::from_value).collect(),
                movements: list("bewegungen").iter().filter_map(Movement::from_value).collect(),
                transfers: list("ueberweisungen").iter().filter_map(Transfer::from_value).collect(),
                awards: list("praemien")
                    .iter()
                    .filter_map(|a| {
                        let number = |key: &str| match a.get(key)? {
                            Value::Int(text) => text.parse::<i64>().ok(),
                            _ => None,
                        };
                        Some(Award { time: number("zeit")?, amount: number("betrag").filter(|n| *n > 0)? })
                    })
                    .collect(),
            })
        })
        .collect();
    found.sort_by_key(|session| session.start);
    found
}

/// Is the reading of the stock lines switched on? On unless the setting says no.
pub fn enabled(paths: &Paths) -> bool {
    paths.setting_bool(SETTING, true)
}

/// Switches the reading of the stock lines on or off; false when the setting could not be written.
pub fn set_enabled(paths: &Paths, on: bool) -> bool {
    paths.set_setting(SETTING, Value::Bool(on))
}

/// `{'format':…, 'sitzungen': {von: {…}}, 'gelesen': {name: size}}`.
///
/// ⚠ An older format keeps its sessions but loses the read position, so every log still there is read once
/// with the new rules.
pub fn load(paths: &Paths) -> Map {
    let valid = |d: &Value| matches!(d, Value::Object(_));
    match jsonio::load_json(&paths.app_file(FILE), Some(&valid), "stock_journal.load") {
        Some(Value::Object(mut map)) if matches!(get(&map, "sitzungen"), Some(Value::Object(_))) => {
            if number(get(&map, "format")) != Some(FORMAT as f64) {
                map_set(&mut map, "gelesen", Value::Object(Vec::new()));
            }
            if get(&map, "gelesen").is_none() {
                map.push(("gelesen".into(), Value::Object(Vec::new())));
            }
            map
        }
        _ => vec![
            ("format".into(), Value::int(FORMAT)),
            ("sitzungen".into(), Value::Object(Vec::new())),
            ("gelesen".into(), Value::Object(Vec::new())),
        ],
    }
}

/// Writes first beside, then renames; reports a failure.
pub fn save(paths: &Paths, data: &mut Map) -> bool {
    write_beside(paths, FILE, data, FORMAT, "stock_journal.save")
}

/// Reads the logs that are new or have grown and writes their sessions into `lagerjournal.json`; returns the
/// number of newly recorded sessions. Does nothing while the setting is off.
///
/// ⚠ Its own read position (name and size). ⚠ The key is the start of the session, not the file name: the
/// running `Game.log` is renamed at the next start and would count a second time. ⚠ A log of another account
/// than the own one is marked as read and records nothing.
pub fn catch_up(src: &LogSource<'_>, files: &[String]) -> usize {
    let paths = src.paths;
    if !enabled(paths) {
        return 0;
    }
    let known = match get(&load(paths), "gelesen") {
        Some(Value::Object(map)) => map.clone(),
        _ => Vec::new(),
    };
    let own = src.own_identity(Some(files));
    let mut marks: Vec<(String, i64)> = Vec::new();
    let mut jobs: Vec<(&String, Option<String>)> = Vec::new();
    for path in files {
        let Ok(meta) = fs::metadata(path) else { continue };
        let size = i64::try_from(meta.len()).unwrap_or(i64::MAX);
        let name = Flavor::native().basename(path);
        if number(get(&known, &name)) == Some(size as f64) {
            continue;
        }
        marks.push((name, size));
        let identity = src.identity_of_file(path);
        if counts_own(own.as_ref(), &identity) {
            jobs.push((path, identity.handle));
        }
    }
    let words = Words::build(&ini_files(paths));
    let found =
        parallel_map(&jobs, |(path, account)| ((*path).clone(), read_log_odd(path, account.as_deref(), &words)));
    let mut odd: Vec<(String, Odd)> = Vec::new();
    let mut entries: Vec<Map> = Vec::new();
    for (path, (entry, counted)) in found {
        odd.push((path, counted));
        entries.extend(entry);
    }
    if let (Some(log), Ok(mut noted)) = (crate::diagnostics::error_log(), NOTED.lock()) {
        note_odd(log, noted.get_or_insert_with(HashMap::new), &odd);
    }
    if marks.is_empty() {
        return 0;
    }
    // ⚠ The reading above takes long and runs without the lock; what is written is loaded anew under it.
    let _guard = jsonio::lock_saves();
    let mut data = load(paths);
    let mut recorded: Map = match get(&data, "sitzungen") {
        Some(Value::Object(map)) => map.clone(),
        _ => Vec::new(),
    };
    let mut read: Map = match get(&data, "gelesen") {
        Some(Value::Object(map)) => map.clone(),
        _ => Vec::new(),
    };
    for (name, size) in &marks {
        map_set(&mut read, name, Value::int(*size));
    }
    let mut added = 0;
    for entry in entries {
        let key = get(&entry, "von").map_or_else(String::new, |v| jsonio::dumps(v, None, false));
        if get(&recorded, &key).is_none() {
            added += 1;
        }
        map_set(&mut recorded, &key, Value::Object(entry));
    }
    map_set(&mut data, "sitzungen", Value::Object(recorded));
    map_set(&mut data, "gelesen", Value::Object(read));
    save(paths, &mut data);
    added
}

/// "Read everything anew": every log there is is read once more. ⚠ Only the read position is dropped, not the
/// sessions: what has long since vanished from the logs keeps its entry.
pub fn rescan(src: &LogSource<'_>, files: &[String]) -> usize {
    {
        let _guard = jsonio::lock_saves();
        let mut data = load(src.paths);
        map_set(&mut data, "gelesen", Value::Object(Vec::new()));
        save(src.paths, &mut data);
    }
    catch_up(src, files)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHO: &str = "Spieler";

    /// A log line with a stamp; `n` counts the seconds.
    fn at(n: u32, body: &str) -> String {
        format!("<2026-10-01T10:{:02}:{:02}.000Z> {body}\n", n / 60, n % 60)
    }

    fn queued(n: u32, kind: &str, from: &str, to: &str, source: &str, amount: u32, item: &str) -> String {
        format!(
            "[Notice] <Inventory Mgmt Request Queued> Queued Request[{n}] Type[{kind}] for '{WHO}' [4711] \
             Source Inventory[{from}] Target Inventory[{to}]. Source[{source}] amount[{amount}] rank[x]. \
             Target[NULL] amount[0] rank[]. Item[{item}] action[None]. RequestInProgress[0] CurrentProcess[] [Team][Inventory]"
        )
    }

    fn done(n: u32, kind: &str, result: &str) -> String {
        format!(
            "[Notice] <Player Inventory Request Complete> Request[{n}] for '{WHO}' [4711] Type[{kind}] \
             Result[{result}] Item[0] CanLockQueue[Yes]. [Team][Inventory]"
        )
    }

    fn buy_way_one(price: &str, class: &str, quantity: u32) -> String {
        format!(
            "[Notice] <CEntityComponentShopUIProvider::SendShopBuyRequest> Sending SShopBuyRequest - \
             playerId[4711] shopId[99] shopName[SCShop_Kiosk] kioskId[77] client_price[{price}] \
             itemClassGUID[72b91153-5a3e-4d71-af5c-f6c57ea2891a] itemName[{class}] quantity[{quantity}]  [Team][Shops]"
        )
    }

    const ANSWER_ONE: &str = "[Notice] <CEntityComponentShopUIProvider::RmShopFlowResponse> Received ShopFlowResponse - \
         playerId[4711] shopId[99] shopName[SCShop_Kiosk] kioskId[77] kioskState[BuyRequestProcessing] \
         result[Success] type[Buying] [Team][Shops]";

    /// A sell request at a kiosk, built after the form of the game (the numbers are made up).
    fn sell_line(price: &str, class: &str, quantity: u32) -> String {
        format!(
            "[Notice] <CEntityComponentShopUIProvider::SendShopSellRequest> Sending SShopSellRequest - \
             playerId[4711] shopId[99] shopName[SCShop_Pharmacy] kioskId[77] client_price[{price}] \
             itemClassGUID[0b6c7d2e-1f3a-4c5b-9d8e-7a6b5c4d3e2f] itemName[{class}] quantity[{quantity}]  [Team][Shops][UI]"
        )
    }

    const ANSWER_SOLD: &str = "[Notice] <CEntityComponentShopUIProvider::RmShopFlowResponse> Received ShopFlowResponse - \
         playerId[4711] shopId[99] shopName[SCShop_Pharmacy] kioskId[77] kioskState[SellRequestProcessing] \
         result[Success] type[Selling] [Team][Shops][UI]";

    /// A sell request of goods at a commodity terminal; the game writes no answer for it.
    const COMMODITY_SOLD: &str = "[Notice] <CEntityComponentCommodityUIProvider::SendCommoditySellRequest> Sending \
         SShopCommoditySellRequest - playerId[4711] shopId[99] shopName[SCShop_CommEx] kioskId[77] amount[15710.000000] \
         resourceGUID[1a2b3c4d-0000-4000-8000-000000000001] autoLoading[0] quantity[2] transactionMode[ResourceContainer] \
         Cargo Box Data:  [boxSize[1] | unitAmount[2]] [Team][Shops][UI]";

    /// A buy request of goods at a commodity terminal; the game writes no answer for it.
    const COMMODITY_BOUGHT: &str = "[Notice] <CEntityComponentCommodityUIProvider::SendCommodityBuyRequest> Sending \
         SShopCommodityBuyRequest - playerId[4711] shopId[833924996091] shopName[SCShop_Admin_lt_base_g] \
         kioskId[833924996090] price[115710.000000] shopPricePerCentiSCU[289.274994] \
         resourceGUID[21825507-7923-4683-9bf3-9cfe316940e3] autoLoading[0] quantity[400.000000 cSCU] Cargo Box Data: \
         boxSize[1.000000] | unitAmount[4] [Team_CoreGameplayFeatures][Shops][UI]";

    fn movements(events: &[Event]) -> Vec<&Movement> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Movement(m) => Some(m),
                _ => None,
            })
            .collect()
    }

    fn purchases(events: &[Event]) -> Vec<&Purchase> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Purchase(p) => Some(p),
                _ => None,
            })
            .collect()
    }

    fn sales(events: &[Event]) -> Vec<&Sale> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Sale(s) => Some(s),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_sale_at_the_kiosk_is_read_with_its_answer_and_its_place() {
        let landing = "[Notice] <Update Inventory Location> Player [Spieler] is changing location. Landing [0] -> [1105]. Location [0] -> [1105]. Pending [0]";
        let text =
            [at(1, landing), at(2, &sell_line("62.000000", "nvtc_ubarrel_lasr_s1", 1)), at(3, ANSWER_SOLD)].concat();
        let events = parse_text(&text, Some(WHO));
        assert!(purchases(&events).is_empty(), "a sale is no purchase");
        let sold = sales(&events);
        assert_eq!(sold.len(), 1);
        let sale = sold[0];
        assert_eq!(
            (sale.class.as_str(), sale.quantity, sale.place.as_deref()),
            ("nvtc_ubarrel_lasr_s1", 1, Some("1105"))
        );
        assert!((sale.price_total - 62.0).abs() < f64::EPSILON);
        assert_eq!(sale.shop, "SCShop_Pharmacy");
        assert_eq!(sale.guid, "0b6c7d2e-1f3a-4c5b-9d8e-7a6b5c4d3e2f");
        // The price of the request is the total, like for a purchase.
        let two = [at(1, &sell_line("124.000000", "mag", 2)), at(2, ANSWER_SOLD)].concat();
        assert!((sales(&parse_text(&two, Some(WHO)))[0].unit_price() - 62.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_sale_and_a_purchase_take_their_own_answers() {
        // Buy, then sell, then the answer of the sale comes before the one of the purchase.
        let text = [
            at(1, &buy_way_one("10.000000", "bought", 1)),
            at(2, &sell_line("20.000000", "sold", 1)),
            at(3, ANSWER_SOLD),
            at(4, ANSWER_ONE),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let bought: Vec<&str> = purchases(&events).iter().map(|p| p.class.as_str()).collect();
        let sold: Vec<&str> = sales(&events).iter().map(|s| s.class.as_str()).collect();
        assert_eq!((bought, sold), (vec!["bought"], vec!["sold"]));
        // A purchase answer never books a sale, a sale answer never books a purchase.
        let crossed = [at(1, &sell_line("20.000000", "sold", 1)), at(2, ANSWER_ONE)].concat();
        assert!(parse_text(&crossed, Some(WHO)).is_empty());
    }

    #[test]
    fn a_sale_without_an_answer_or_with_a_failed_one_is_not_booked() {
        let failed = ANSWER_SOLD.replace("result[Success]", "result[Failure]");
        let text = [
            at(1, &sell_line("10.000000", "failed", 1)),
            at(2, &failed),
            at(3, &sell_line("20.000000", "went", 1)),
            at(4, ANSWER_SOLD),
            at(5, &sell_line("30.000000", "unanswered", 1)),
        ]
        .concat();
        let sold: Vec<String> = sales(&parse_text(&text, Some(WHO))).iter().map(|s| s.class.clone()).collect();
        assert_eq!(sold, ["went"]);
        // A sale of no piece is no request.
        let none = [at(1, &sell_line("10.000000", "zero", 0)), at(2, ANSWER_SOLD)].concat();
        assert!(parse_text(&none, Some(WHO)).is_empty());
    }

    /// A sell request at a commodity terminal in the form of the game.
    fn terminal_sell(
        player: &str,
        amount: &str,
        guid: &str,
        quantity: &str,
        mode: &str,
        size: &str,
        count: u32,
    ) -> String {
        format!(
            "[Notice] <CEntityComponentCommodityUIProvider::SendCommoditySellRequest> Sending SShopCommoditySellRequest - \
             playerId[{player}] shopId[99] shopName[SCShop_AdminOffice_GrimHex] kioskId[77] amount[{amount}] \
             resourceGUID[{guid}] autoLoading[0] quantity[{quantity}] transactionMode[{mode}] Cargo Box Data:  \
             [boxSize[{size}] | unitAmount[{count}]] [Team_CoreGameplayFeatures][Shops][UI]"
        )
    }

    const GOLD: &str = "21825507-7923-4683-9bf3-9cfe316940e3";
    const STIMS: &str = "f4c68747-fa77-4c42-aff5-c3d72b8c8388";

    fn gold_sold() -> String {
        terminal_sell("4711", "1810296.000000", GOLD, "68", "ResourceContainer", "2", 34)
    }

    fn stims_sold() -> String {
        terminal_sell("4711", "664687.000000", STIMS, "154", "Location", "2", 77)
    }

    /// One box of the player's list at the terminal.
    fn player_box(size: &str, count: u32) -> String {
        player_boxes(&format!("[boxSize[{size}] | unitAmount[{count}]]"))
    }

    /// One line of the player's list at the terminal with this cargo box data.
    fn player_boxes(data: &str) -> String {
        format!(
            "[Notice] <CEntityComponentCommodityUIProvider::AddPlayerCommodityItem> AddingCommodityBox - playerId[4711] \
             shopId[99] shopName[SCShop_AdminOffice_GrimHex] commodityName[] Cargo Box Data:  \
             {data} [Team_CoreGameplayFeatures][Shops][UI]"
        )
    }

    /// A sell request of the player with this cargo box data in place of the one box of [`terminal_sell`].
    fn sell_with(amount: &str, guid: &str, quantity: &str, mode: &str, data: &str) -> String {
        let one = terminal_sell("4711", amount, guid, quantity, mode, "1", 1);
        one.replace("[boxSize[1] | unitAmount[1]]", data)
    }

    fn proofs(events: &[Event]) -> Vec<(&str, u32, Proof)> {
        sales(events).iter().map(|s| (s.guid.as_str(), s.quantity, s.proof)).collect()
    }

    #[test]
    fn a_sale_at_a_terminal_is_read_as_requested_with_good_scu_total_and_place() {
        let landing = "[Notice] <Update Inventory Location> Player [Spieler] is changing location. Landing [0] -> [1105]. Location [0] -> [1105]. Pending [0]";
        let text = [at(1, landing), at(2, &gold_sold())].concat();
        let events = parse_text(&text, Some(WHO));
        let sold = sales(&events);
        assert_eq!(sold.len(), 1);
        let sale = sold[0];
        assert_eq!((sale.guid.as_str(), sale.class.as_str(), sale.quantity), (GOLD, "", 68));
        assert_eq!((sale.place.as_deref(), sale.shop.as_str()), (Some("1105"), "SCShop_AdminOffice_GrimHex"));
        assert_eq!(sale.proof, Proof::Requested);
        assert!(sale.goods() && !sale.proof.confirmed());
        assert!((sale.price_total - 1_810_296.0).abs() < f64::EPSILON);
        assert!((sale.unit_price() - 26_622.0).abs() < 1e-9, "the price of one SCU");
    }

    #[test]
    fn a_purchase_at_a_terminal_is_read_as_requested_with_good_scu_total_and_place() {
        let landing = "[Notice] <Update Inventory Location> Player [Spieler] is changing location. Landing [0] -> [1105]. Location [0] -> [1105]. Pending [0]";
        let text = [at(1, landing), at(2, COMMODITY_BOUGHT)].concat();
        let events = parse_text(&text, Some(WHO));
        assert!(sales(&events).is_empty(), "a purchase is no sale");
        let bought = purchases(&events);
        assert_eq!(bought.len(), 1);
        let purchase = bought[0];
        // 400 cSCU are 4 SCU.
        assert_eq!((purchase.guid.as_str(), purchase.class.as_str(), purchase.quantity), (GOLD, "", 4));
        assert_eq!((purchase.place.as_deref(), purchase.shop.as_str()), (Some("1105"), "SCShop_Admin_lt_base_g"));
        assert_eq!(purchase.proof, Proof::Requested);
        assert!(purchase.goods() && !purchase.proof.confirmed());
        assert!((purchase.price_total - 115_710.0).abs() < f64::EPSILON);
    }

    #[test]
    fn the_same_purchase_line_twice_is_one_purchase_and_a_later_one_is_another() {
        let twice = [at(10, COMMODITY_BOUGHT), at(10, COMMODITY_BOUGHT)].concat();
        assert_eq!(purchases(&parse_text(&twice, Some(WHO))).len(), 1);
        let again = [at(10, COMMODITY_BOUGHT), at(20, COMMODITY_BOUGHT)].concat();
        assert_eq!(purchases(&parse_text(&again, Some(WHO))).len(), 2);
    }

    #[test]
    fn a_purchase_of_another_player_or_with_an_unreadable_number_is_left_out() {
        // The number 4711 is known to belong to another handle.
        let handle = "[Notice] <Player Inventory Request Complete> Request[1] for 'Fremder' [4711] Type[Move] \
             Result[Succeed]";
        let other = [at(1, handle), at(2, COMMODITY_BOUGHT)].concat();
        assert!(purchases(&parse_text(&other, Some(WHO))).is_empty());
        for (from, to) in [("quantity[400.000000 cSCU]", "quantity[x cSCU]"), ("price[115710.000000]", "price[x]")] {
            let line = COMMODITY_BOUGHT.replace(from, to);
            assert!(parse_text(&at(1, &line), Some(WHO)).is_empty(), "{to}");
        }
        let none = COMMODITY_BOUGHT.replace("quantity[400.000000 cSCU]", "quantity[0.000000 cSCU]");
        assert!(parse_text(&at(1, &none), Some(WHO)).is_empty());
    }

    #[test]
    fn a_purchase_line_of_a_log_file_reaches_the_journal_entry() {
        let dir = crate::testdir::Dir::new("warenkauf-log");
        let path = dir.path().join("Game.log");
        std::fs::write(&path, [at(1, COMMODITY_BOUGHT), at(2, "[Notice] <Nothing> happens")].concat()).expect("log");
        let entry = read_log(path.to_str().expect("path"), Some(WHO)).expect("a session");
        let bought = entry.iter().find(|(key, _)| key == "kaeufe").map(|(_, value)| value);
        let Some(Value::Array(bought)) = bought else { panic!("no purchases: {entry:?}") };
        assert_eq!(bought.len(), 1);
        let deal = Deal::from_value(&bought[0]).expect("a deal");
        assert_eq!((deal.quantity, deal.proof), (4, Proof::Requested));
    }

    #[test]
    fn a_kiosk_answer_takes_no_terminal_sale_and_a_terminal_sale_takes_no_answer() {
        let text =
            [at(1, COMMODITY_SOLD), at(2, ANSWER_SOLD), at(3, &sell_line("5.000000", "kiosk", 1)), at(4, ANSWER_SOLD)]
                .concat();
        let events = parse_text(&text, Some(WHO));
        let sold: Vec<(&str, Proof)> = sales(&events).iter().map(|s| (s.class.as_str(), s.proof)).collect();
        assert_eq!(sold, [("", Proof::Requested), ("kiosk", Proof::Answer)]);
    }

    #[test]
    fn a_box_gone_from_the_next_list_proves_the_sale_and_a_box_still_there_or_no_list_does_not() {
        // The log of the 9th of November: two boxes listed, gold sold, the list again without it, then the stims
        // sold and no list after them (the player had no box left).
        let real = [
            at(1, &player_box("2", 34)),
            at(1, &player_box("2", 77)),
            at(40, &gold_sold()),
            at(44, &player_box("2", 77)),
            at(59, &stims_sold()),
        ]
        .concat();
        assert_eq!(proofs(&parse_text(&real, Some(WHO))), [(GOLD, 68, Proof::BoxGone), (STIMS, 154, Proof::Requested)]);
        // The box still in the list: only requested.
        let kept = [at(1, &player_box("2", 34)), at(40, &gold_sold()), at(44, &player_box("2", 34))].concat();
        assert_eq!(proofs(&parse_text(&kept, Some(WHO))), [(GOLD, 68, Proof::Requested)]);
        // Two boxes of the kind before, one after: one went.
        let two = [
            at(1, &player_box("2", 34)),
            at(1, &player_box("2", 34)),
            at(40, &gold_sold()),
            at(44, &player_box("2", 34)),
        ]
        .concat();
        assert_eq!(proofs(&parse_text(&two, Some(WHO))), [(GOLD, 68, Proof::BoxGone)]);
        // No list before the request: nothing to compare.
        let blind = [at(40, &gold_sold()), at(44, &player_box("2", 77))].concat();
        assert_eq!(proofs(&parse_text(&blind, Some(WHO))), [(GOLD, 68, Proof::Requested)]);
        // A list long after the request does not count.
        let late = [at(1, &player_box("2", 34)), at(40, &gold_sold()), at(40 + 180, &player_box("2", 77))].concat();
        assert_eq!(proofs(&parse_text(&late, Some(WHO))), [(GOLD, 68, Proof::Requested)]);
    }

    #[test]
    fn the_same_request_twice_is_one_sale_and_another_box_of_the_kind_is_another() {
        // The line twice and a second click a few seconds later: one sale.
        let twice = [at(10, &gold_sold()), at(10, &gold_sold()), at(25, &gold_sold())].concat();
        assert_eq!(proofs(&parse_text(&twice, Some(WHO))), [(GOLD, 68, Proof::Requested)]);
        // The repeat that took the box proves the one sale.
        let proven = [
            at(1, &player_box("2", 34)),
            at(10, &gold_sold()),
            at(14, &player_box("2", 34)),
            at(20, &gold_sold()),
            at(24, &player_box("1", 5)),
        ]
        .concat();
        assert_eq!(proofs(&parse_text(&proven, Some(WHO))), [(GOLD, 68, Proof::BoxGone)]);
        // Long after the first: a sale of its own.
        let later = [at(10, &gold_sold()), at(10 + REPEAT_SECONDS as u32 + 1, &gold_sold())].concat();
        assert_eq!(proofs(&parse_text(&later, Some(WHO))).len(), 2);
        // The first proven, the same request again sells the second box of that kind.
        let second_box = [
            at(1, &player_box("2", 34)),
            at(1, &player_box("2", 34)),
            at(10, &gold_sold()),
            at(14, &player_box("2", 34)),
            at(20, &gold_sold()),
            at(24, &player_box("1", 5)),
        ]
        .concat();
        assert_eq!(
            proofs(&parse_text(&second_box, Some(WHO))),
            [(GOLD, 68, Proof::BoxGone), (GOLD, 68, Proof::BoxGone)]
        );
        // The window counts from the first request and does not slide with the repeats.
        let sliding = [at(10, &gold_sold()), at(100, &gold_sold()), at(200, &gold_sold())].concat();
        assert_eq!(proofs(&parse_text(&sliding, Some(WHO))).len(), 2);
        // A request without boxes is the same only in the same second.
        let bare = sell_with("100.000000", STIMS, "5", "Location", "");
        assert_eq!(proofs(&parse_text(&[at(10, &bare), at(10, &bare)].concat(), Some(WHO))).len(), 1);
        assert_eq!(proofs(&parse_text(&[at(10, &bare), at(15, &bare)].concat(), Some(WHO))).len(), 2);
    }

    #[test]
    fn several_sales_of_one_size_are_proven_only_as_far_as_the_boxes_gone_reach() {
        let other_gold = terminal_sell("4711", "1810000.000000", GOLD, "68", "ResourceContainer", "2", 34);
        let before =
            [at(1, &player_box("2", 34)), at(1, &player_box("2", 34)), at(10, &gold_sold()), at(12, &other_gold)];
        // One of the two kinds of 34 boxes gone: the older sale is proven, the younger only requested.
        let one_gone = [before.concat(), at(16, &player_box("2", 34))].concat();
        assert_eq!(
            proofs(&parse_text(&one_gone, Some(WHO))),
            [(GOLD, 68, Proof::BoxGone), (GOLD, 68, Proof::Requested)]
        );
        // Both gone: both proven.
        let both_gone = [before.concat(), at(16, &player_box("1", 5))].concat();
        assert_eq!(
            proofs(&parse_text(&both_gone, Some(WHO))),
            [(GOLD, 68, Proof::BoxGone), (GOLD, 68, Proof::BoxGone)]
        );
        // More boxes gone than sold (boxes moved away besides): nothing is proven.
        let moved = [
            at(1, &player_box("2", 34)),
            at(1, &player_box("2", 34)),
            at(10, &gold_sold()),
            at(14, &player_box("1", 5)),
        ]
        .concat();
        assert_eq!(proofs(&parse_text(&moved, Some(WHO))), [(GOLD, 68, Proof::Requested)]);
    }

    #[test]
    fn a_line_of_several_boxes_counts_all_of_them_and_a_list_in_the_second_of_the_request_waits() {
        // A box of 1 SCU four times and of 4 SCU twice: 12 SCU, in the list as one line.
        let mixed = "[boxSize[1] | unitAmount[4]] [boxSize[4] | unitAmount[2]]";
        let sold = sell_with("1200.000000", GOLD, "12", "ResourceContainer", mixed);
        let text = [at(1, &player_boxes(mixed)), at(10, &sold), at(14, &player_box("8", 1))].concat();
        assert_eq!(proofs(&parse_text(&text, Some(WHO))), [(GOLD, 12, Proof::BoxGone)]);
        // A box that cannot be read: the request stays requested, also when its boxes are gone after it.
        let unreadable = sell_with("1200.000000", GOLD, "12", "ResourceContainer", "[boxSize[x] | unitAmount[4]]");
        let text = [at(1, &player_boxes(mixed)), at(10, &unreadable), at(14, &player_box("8", 1))].concat();
        let (events, odd) = parse_text_odd(&text, Some(WHO));
        assert_eq!(proofs(&events), [(GOLD, 12, Proof::Requested)]);
        assert_eq!((odd.unboxed, odd.unreadable), (1, 0));
        // The terminal lists the boxes once more in the second of the request, before the sale took them: the sale
        // waits for the next list.
        let early = [
            at(1, &player_box("2", 34)),
            at(10, &gold_sold()),
            at(10, &player_box("2", 34)),
            at(14, &player_box("1", 5)),
        ]
        .concat();
        assert_eq!(proofs(&parse_text(&early, Some(WHO))), [(GOLD, 68, Proof::BoxGone)]);
    }

    #[test]
    fn a_container_sale_whose_scu_is_not_its_boxes_stays_requested_and_a_location_sale_needs_no_boxes() {
        let wrong = terminal_sell("4711", "100.000000", GOLD, "70", "ResourceContainer", "2", 34);
        let (events, odd) = parse_text_odd(&at(1, &wrong), Some(WHO));
        assert_eq!(proofs(&events), [(GOLD, 70, Proof::Requested)]);
        assert_eq!((odd.unboxed, odd.unreadable), (1, 0));
        let location = terminal_sell("4711", "100.000000", STIMS, "5", "Location", "2", 77);
        let (events, odd) = parse_text_odd(&at(1, &location), Some(WHO));
        assert_eq!(proofs(&events), [(STIMS, 5, Proof::Requested)]);
        assert!(odd.is_empty(), "the usual form of a sale from the stock of the place");
        for quantity in ["0", "2.5", "x"] {
            let unreadable = terminal_sell("4711", "100.000000", STIMS, quantity, "Location", "2", 77);
            let (events, odd) = parse_text_odd(&at(1, &unreadable), Some(WHO));
            assert!(events.is_empty(), "{quantity}");
            assert_eq!((odd.unboxed, odd.unreadable), (0, 1), "{quantity}");
        }
    }

    #[test]
    fn a_sale_of_goods_carried_by_hand_keeps_its_total_and_no_amount() {
        let line = "<2026-12-25T02:10:48.842Z> [Notice] <CEntityComponentCommodityUIProvider::SendCommoditySellRequest> \
             Sending SShopCommoditySellRequest - playerId[4711] shopId[99] \
             shopName[SCShop_Levski_CargoOffice_Commodities] kioskId[77] amount[14520.000000] \
             resourceGUID[0a3d65cd-c563-45e2-a7d5-d65bc58986b3] autoLoading[0] quantity[1] \
             transactionMode[Entities] Cargo Box Data:  [Team_CoreGameplayFeatures][Shops][UI]\n";
        let (events, odd) = parse_text_odd(line, Some(WHO));
        let sold = sales(&events);
        assert_eq!(sold.len(), 1);
        assert_eq!((sold[0].quantity, sold[0].price_total), (0, 14_520.0));
        assert!(sold[0].unit_price().abs() < f64::EPSILON, "no price of one unit");
        assert!(odd.is_empty(), "the usual form of such a sale: {odd:?}");
        assert_eq!(Deal::from_value(&sold[0].to_value()).as_ref(), Some(sold[0]), "kept in the journal");
        // What was stored with an amount before stays as it is.
        let mut stored = sold[0].clone();
        stored.quantity = 1;
        assert_eq!(Deal::from_value(&stored.to_value()), Some(stored));
    }

    /// A sell request of 30 SCU of gold from boxes whose cargo box data is `data` (empty: none at all).
    fn unboxed_sold(data: &str) -> String {
        sell_with("90000.000000", GOLD, "30", "ResourceContainer", data)
    }

    #[test]
    fn a_container_sale_without_boxes_stays_requested_even_when_boxes_are_gone_after_it() {
        let bare = unboxed_sold("");
        let (events, odd) = parse_text_odd(&at(1, &bare), Some(WHO));
        assert_eq!(proofs(&events), [(GOLD, 30, Proof::Requested)]);
        assert!(!sales(&events)[0].proof.confirmed());
        assert_eq!((odd.unboxed, odd.unreadable), (1, 0));
        // A list before with 15 boxes of 2 SCU and none after: still no proof, the request named no box.
        let text = [at(1, &player_box("2", 15)), at(10, &bare), at(14, &player_box("8", 1))].concat();
        assert_eq!(proofs(&parse_text(&text, Some(WHO))), [(GOLD, 30, Proof::Requested)]);
        // Boxes that hold less than the SCU, with the same list before and after: no proof either.
        let short = unboxed_sold("[boxSize[2] | unitAmount[5]]");
        let text = [at(1, &player_box("2", 15)), at(10, &short), at(14, &player_box("2", 10))].concat();
        let (events, odd) = parse_text_odd(&text, Some(WHO));
        assert_eq!(proofs(&events), [(GOLD, 30, Proof::Requested)]);
        assert_eq!((odd.unboxed, odd.unreadable), (1, 0));
        // The same line twice in one second is one sale, counted once.
        let (events, odd) = parse_text_odd(&[at(10, &bare), at(10, &bare)].concat(), Some(WHO));
        assert_eq!((sales(&events).len(), odd.unboxed), (1, 1));
    }

    /// The error log of a fresh folder.
    fn error_log_in(tag: &str) -> (std::path::PathBuf, Paths) {
        let dir = std::env::temp_dir().join(format!("versekit-lager-hinweis-{tag}-{}", crate::testdir::run_tag()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("folder");
        let text = dir.to_string_lossy().into_owned();
        let host = crate::paths::Host::new(Flavor::native(), &[(crate::envvars::ENV_HOME, text.as_str())], "/");
        (dir, Paths::new(host))
    }

    #[test]
    fn fifty_odd_terminal_sales_are_requested_and_give_one_note_and_no_error() {
        crate::language::set_thread_language(crate::language::Choice::De);
        let reported: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::default();
        let sink = std::sync::Arc::clone(&reported);
        crate::errors::set_sink(move |label, _| {
            if label.starts_with("stock_journal") {
                sink.lock().expect("sink").push(label.to_string());
            }
        });
        let mut text = String::new();
        for n in 0..50 {
            let data = if n % 2 == 0 { "" } else { "[boxSize[4] | unitAmount[3]]" };
            text.push_str(&at(n * 5, &unboxed_sold(data)));
        }
        text.push_str(&at(300, &unboxed_sold("").replace("quantity[30]", "quantity[x]")));
        let (events, odd) = parse_text_odd(&text, Some(WHO));
        let sold = sales(&events);
        assert_eq!(sold.len(), 50);
        assert!(sold.iter().all(|s| s.proof == Proof::Requested));
        assert_eq!((odd.unboxed, odd.unreadable), (50, 1));
        assert_eq!(odd.examples.len(), ODD_EXAMPLES);
        assert!(odd.examples[0].starts_with("<2026-10-01T10:00:00.000Z> [Notice]"), "{:?}", odd.examples);
        assert!(reported.lock().expect("sink").is_empty(), "no error for a sale of another form");

        let (dir, paths) = error_log_in("fuenfzig");
        let log = crate::error_log::ErrorLog::new(&paths, "5.2.8");
        let mut noted = HashMap::new();
        let read = vec![("a.log".to_string(), odd.clone())];
        assert!(note_odd(&log, &mut noted, &read));
        // The same log read again (it grew, or the next scan) notes nothing new; a new odd line does.
        assert!(!note_odd(&log, &mut noted, &read));
        let entries = log.latest(10);
        assert_eq!(entries.len(), 1, "{entries:?}");
        let field = |key: &str| entries[0].get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        assert_eq!(field("art"), "Hinweis");
        assert_eq!(field("stelle"), ODD_LABEL);
        let message = field("meldung");
        assert!(message.contains(": 50.") && message.contains(": 1."), "{message}");
        // Three example lines, without the player number and the numbers of shop and kiosk.
        assert_eq!(message.matches("SShopCommoditySellRequest").count(), ODD_EXAMPLES, "{message}");
        for gone in ["playerId[4711]", "shopId[99]", "kioskId[77]"] {
            assert!(!message.contains(gone), "{gone} in {message}");
        }
        assert!(message.contains("playerId[<SPIELERNR>]") && message.contains("<KENNUNG>"), "{message}");
        assert_eq!(log.unseen(), 0, "the button does not count a note");
        let grown = vec![("a.log".to_string(), Odd { unboxed: 51, ..odd })];
        assert!(note_odd(&log, &mut noted, &grown));
        assert_eq!(log.latest(10).len(), 2);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_terminal_sale_of_another_player_counts_nothing() {
        // The queued line of the other player tells whose number 999 is.
        let other = [
            at(0, &queued(1, "Store", "INVALID", "4711:Container:0", "NULL", 0, "x"))
                .replace(&format!("for '{WHO}'"), "for 'Zweit'")
                .replace("[4711]", "[999]"),
            at(5, &terminal_sell("999", "100.000000", STIMS, "5", "Location", "2", 77)),
            at(6, &stims_sold()),
        ]
        .concat();
        assert_eq!(proofs(&parse_text(&other, Some(WHO))), [(STIMS, 154, Proof::Requested)]);
    }

    #[test]
    fn a_terminal_sale_reads_back_with_its_proof_and_an_old_entry_is_an_answered_one() {
        let text = [
            at(1, &player_box("2", 34)),
            at(1, &player_box("2", 77)),
            at(40, &gold_sold()),
            at(44, &player_box("2", 77)),
            at(59, &stims_sold()),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let entry = session_entry(&text, &events).expect("entry");
        let written = jsonio::dumps(&Value::Object(entry.clone()), None, false);
        assert!(written.contains("\"nachweis\": \"kiste_weg\"") && written.contains("\"nachweis\": \"angefragt\""));
        for secret in [WHO, "4711", "shopId", "kioskId", "playerId", "[99]", "[77]"] {
            assert!(!written.contains(secret), "{secret} is in {written}");
        }
        let start = seconds("2026-10-01T10:00:01").expect("stamp");
        let data: Map = vec![("sitzungen".into(), Value::Object(vec![(start.to_string(), Value::Object(entry))]))];
        assert_eq!(sessions(&data)[0].sales.iter().collect::<Vec<_>>(), sales(&events));
        // A sale of the journal before the terminal was read has no `nachweis`: the kiosk answered it.
        let old = jsonio::loads(
            r#"{"zeit": 5, "klasse": "mag", "guid": "g", "menge": 1, "preis": 9.0, "ort": "", "laden": "SCShop_Kiosk"}"#,
        )
        .expect("json");
        let deal = Deal::from_value(&old).expect("deal");
        assert_eq!(deal.proof, Proof::Answer);
        assert!(!deal.goods() && deal.proof.confirmed());
        assert_eq!(deal.to_value(), old, "written back unchanged");
    }

    #[test]
    fn a_sale_keeps_nothing_that_names_the_player_and_reads_back_the_same() {
        let text = [at(1, &sell_line("62.500000", "sold", 3)), at(2, ANSWER_SOLD)].concat();
        let events = parse_text(&text, Some(WHO));
        let entry = session_entry(&text, &events).expect("entry");
        let written = jsonio::dumps(&Value::Object(entry.clone()), None, false);
        for secret in [WHO, "4711", "shopId", "kioskId", "playerId", "[99]", "[77]"] {
            assert!(!written.contains(secret), "{secret} is in {written}");
        }
        assert!(written.contains("\"verkaeufe\""));
        let start = seconds("2026-10-01T10:00:01").expect("stamp");
        let data: Map = vec![("sitzungen".into(), Value::Object(vec![(start.to_string(), Value::Object(entry))]))];
        let read = sessions(&data);
        assert!(read[0].purchases.is_empty());
        assert_eq!(read[0].sales.iter().collect::<Vec<_>>(), sales(&events));
    }

    #[test]
    fn a_drop_stands_in_queued_as_an_interaction() {
        let text = [
            at(1, "[Notice] <Add Inventory Management Move> New Request[7] Player[Spieler] Type[Drop] SourceInventory[4711:Container:0] TargetInventory[INVALID] ItemClass[nvtc_optics_rdot_x1_s1] StoredEntity[NULL]"),
            at(2, &queued(7, "Interaction", "4711:Container:0", "INVALID", "nvtc_optics_rdot_x1_s1", 1, "NONE")),
            at(3, &done(7, "Interaction", "Succeed")),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let found = movements(&events);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, Kind::Interaction);
        assert_eq!(found[0].class, "nvtc_optics_rdot_x1_s1");
        assert_eq!(found[0].ok, Some(true));
        // The New line alone makes no move: it is no `Queued` line.
        let only_new = at(
            1,
            "[Notice] <Add Inventory Management Move> New Request[7] Player[Spieler] Type[Drop] SourceInventory[INVALID] TargetInventory[INVALID] ItemClass[x]",
        );
        assert!(parse_text(&only_new, Some(WHO)).is_empty());
    }

    #[test]
    fn the_direction_comes_from_queued_not_from_the_swapped_new_line() {
        let text = [
            at(1, "[Notice] <Add Inventory Management Move> New Request[27] Player[Spieler] Type[Store] SourceInventory[4711:Container:0] TargetInventory[INVALID] ItemClass[Fuse_subItem_standard] StoredEntity[Fuse_subItem_standard_468366566217]"),
            at(2, &queued(27, "Store", "INVALID", "4711:Location:3170699229", "NULL", 0, "Fuse_subItem_standard_468366566217")),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let found = movements(&events);
        assert_eq!(found[0].from, Endpoint::Nowhere);
        assert_eq!(found[0].to, Endpoint::Location("3170699229".into()));
        assert_eq!(found[0].to.place(), Some("3170699229"));
        assert_eq!(found[0].class, "Fuse_subItem_standard", "the serial of the entity falls away");
    }

    #[test]
    fn the_same_number_with_two_kinds_gives_two_moves_with_their_own_results() {
        let text = [
            at(1, &queued(4, "Store", "INVALID", "4711:Container:0", "NULL", 0, "a_class_100000")),
            at(2, &queued(4, "QueryInventory", "INVALID", "INVALID", "NULL", 0, "NONE")),
            at(3, &done(4, "QueryInventory", "Failed")),
            at(4, &done(4, "Store", "Succeed")),
            at(5, &queued(4, "Move", "4711:Container:0", "4711:Location:9", "second_class", 1, "NONE")),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let found = movements(&events);
        assert_eq!(found.len(), 2, "the query is no move");
        assert_eq!((found[0].kind, found[0].ok), (Kind::Store, Some(true)));
        assert_eq!((found[1].kind, found[1].ok), (Kind::Move, None));
    }

    #[test]
    fn two_open_moves_with_one_number_get_their_own_results() {
        let text = [
            at(1, &queued(4, "Store", "INVALID", "4711:Container:0", "NULL", 0, "a_class_100000")),
            at(2, &queued(4, "Move", "4711:Container:0", "4711:Location:9", "second_class", 1, "NONE")),
            at(3, &done(4, "Move", "Failed")),
            at(4, &done(4, "Store", "Succeed")),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let found = movements(&events);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].kind, found[0].ok), (Kind::Store, Some(true)));
        assert_eq!((found[1].kind, found[1].ok), (Kind::Move, Some(false)));
    }

    #[test]
    fn a_log_of_the_early_form_has_no_result_and_counts_as_unconfirmed() {
        let text = at(
            1,
            "[Notice] <InventoryManagementRequest> Queued Request[1] Type[Store] for 'Spieler' [4711] Source Inventory[INVALID] Target Inventory[4711:Container:0]. Source[NULL] amount[0] rank[]. Target[NULL] amount[0] rank[]. Item[x_class_2000000] action[None]. RequestInProgress[0] CurrentProcess[] [Team]",
        );
        let events = parse_text(&text, Some(WHO));
        let found = movements(&events);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].ok, None, "no result line: not a success");
        assert_eq!(found[0].class, "x_class");
    }

    #[test]
    fn a_line_with_a_second_level_mark_reads_like_any_other() {
        let line = queued(5, "Move", "4711:Location:9", "4711:Container:0", "arma_barrel_flhd_s2", 1, "NONE");
        let text = at(1, &line.replace("[Notice]", "[SPAM 36][Notice]"));
        let events = parse_text(&text, Some(WHO));
        assert_eq!(movements(&events).len(), 1);
        assert_eq!(movements(&events)[0].from, Endpoint::Location("9".into()));
        assert_eq!(movements(&events)[0].to, Endpoint::Container);
    }

    #[test]
    fn queries_and_repooling_make_nothing() {
        let text = [
            at(1, &queued(1, "QueryInventory", "INVALID", "INVALID", "NULL", 0, "NONE")),
            at(2, &queued(2, "QueryOrCreate", "INVALID", "INVALID", "NULL", 0, "NONE")),
            at(3, &queued(3, "AmmoRepool", "INVALID", "INVALID", "NULL", 0, "NONE")),
            at(4, &queued(4, "OpenNestedInventory", "INVALID", "INVALID", "NULL", 0, "NONE")),
            at(5, &done(3, "AmmoRepool", "Succeed")),
        ]
        .concat();
        assert!(parse_text(&text, Some(WHO)).is_empty());
    }

    #[test]
    fn every_kind_is_read_with_its_ends_and_amount() {
        let text = [
            at(1, &queued(1, "Split", "4711:Location:9", "4711:Location:9", "behr_lmg_ballistic_01_mag", 20, "NONE")),
            at(2, &queued(2, "Stack", "4711:Container:0", "4711:Container:0", "ksar_gren_frag_01", 1, "NONE")),
            at(3, &queued(3, "StackAll", "4711:Location:9", "4711:Location:9", "NULL", 0, "NONE")),
            at(4, &queued(4, "Interaction", "4711:Container:0", "INVALID", "Fuse_subItem_standard", 1, "NONE")),
            at(5, &queued(5, "Move", "4711:Container:0", "elsewhere", "crlf_medgun_01", 3, "NONE")),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let kinds: Vec<Kind> = movements(&events).iter().map(|m| m.kind).collect();
        assert_eq!(kinds, [Kind::Split, Kind::Stack, Kind::StackAll, Kind::Interaction, Kind::Move]);
        assert_eq!(movements(&events)[0].amount, 20);
        assert_eq!(movements(&events)[2].class, "");
        assert_eq!(movements(&events)[4].to, Endpoint::Other);
    }

    #[test]
    fn a_failed_result_is_no_success() {
        let text = [
            at(1, &queued(8, "Store", "INVALID", "4711:Container:0", "NULL", 0, "x_class")),
            at(2, &done(8, "Store", "Failed")),
            at(3, &queued(9, "Store", "INVALID", "4711:Container:0", "NULL", 0, "x_class")),
            at(4, &done(9, "Store", "Succeed")),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let oks: Vec<Option<bool>> = movements(&events).iter().map(|m| m.ok).collect();
        assert_eq!(oks, [Some(false), Some(true)]);
    }

    #[test]
    fn the_price_is_for_all_pieces_and_the_total_stays() {
        let text = [at(1, &buy_way_one("1560.000000", "Drink_bottle_cruz_01_lux_a", 3)), at(2, ANSWER_ONE)].concat();
        let events = parse_text(&text, Some(WHO));
        let found = purchases(&events);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].quantity, 3);
        assert!((found[0].price_total - 1560.0).abs() < f64::EPSILON, "the total stays");
        assert!((found[0].unit_price() - 520.0).abs() < f64::EPSILON);
        assert_eq!(found[0].class, "Drink_bottle_cruz_01_lux_a");
        assert_eq!(found[0].shop, "SCShop_Kiosk");
        assert_eq!(found[0].time, seconds("2026-10-01T10:00:01").expect("stamp"));
        // A price that does not divide stays a fraction.
        let odd = [at(1, &buy_way_one("100.000000", "x", 3)), at(2, ANSWER_ONE)].concat();
        let events = parse_text(&odd, Some(WHO));
        assert!((purchases(&events)[0].unit_price() - 100.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn two_purchases_take_two_answers_and_the_second_way_answers_without_a_type() {
        let way_two = "[Notice] <CEntityComponentShoppingProvider::SendStandardItemBuyRequest> Sending SShopBuyRequest - \
             playerId[4711] shopId[99] shopName[SCShop_Item] kioskId[77] client_price[450.000000] \
             itemClassGUID[03b3db91-0063-4da2-99f7-16b20ede4209] itemName[grin_multitool_01_tractorbeam] quantity[1] currencyType[UEC] [Team][Shops]";
        let answer_two = "[Notice] <CEntityComponentShoppingProvider::RmShopFlowResponse> Shop Flow Response - playerId[4711] result[Success] [Team][Shops]";
        let text = [
            at(1, &buy_way_one("10.000000", "first", 1)),
            at(2, &buy_way_one("20.000000", "second", 2)),
            at(3, ANSWER_ONE),
            at(4, way_two),
            at(5, ANSWER_ONE),
            at(6, answer_two),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let found = purchases(&events);
        let classes: Vec<&str> = found.iter().map(|p| p.class.as_str()).collect();
        assert_eq!(classes, ["first", "second", "grin_multitool_01_tractorbeam"]);
        assert!((found[2].price_total - 450.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_purchase_without_an_answer_or_with_a_failed_one_is_not_booked() {
        let failed = ANSWER_ONE.replace("result[Success]", "result[Failure]");
        let text = [
            at(1, &buy_way_one("10.000000", "lost", 1)),
            at(2, &buy_way_one("20.000000", "failed", 1)),
            at(3, &failed),
            at(4, ANSWER_ONE),
            at(5, &buy_way_one("30.000000", "unanswered", 1)),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        // The first answer belongs to the first request (in order): it failed, the second one went through.
        let classes: Vec<&str> = purchases(&events).iter().map(|p| p.class.as_str()).collect();
        assert_eq!(classes, ["failed"]);
        // An answer to something that is no purchase takes no request with it.
        let selling = ANSWER_ONE.replace("type[Buying]", "type[Selling]");
        let text = [at(1, &buy_way_one("10.000000", "kept", 1)), at(2, &selling), at(3, ANSWER_ONE)].concat();
        let events = parse_text(&text, Some(WHO));
        assert_eq!(purchases(&events).len(), 1);
        // An answer without a request books nothing.
        assert!(parse_text(&at(1, ANSWER_ONE), Some(WHO)).is_empty());
    }

    #[test]
    fn a_purchase_takes_the_place_of_the_last_landing() {
        let change = |from: &str, to: &str| {
            format!(
                "[Notice] <Update Inventory Location> Player [Spieler] is changing location. Landing [{from}] -> [{to}]. Location [0] -> [1]. Pending [0]"
            )
        };
        let text = [
            at(1, &change("0", "815")),
            at(2, &change("815", "0")),
            at(3, &change("0", "4711")),
            at(4, &buy_way_one("10.000000", "here", 1)),
            at(5, ANSWER_ONE),
            at(6, &change("4711", "0")),
            at(7, &buy_way_one("10.000000", "flying", 1)),
            at(8, ANSWER_ONE),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        let places: Vec<Option<&str>> = purchases(&events).iter().map(|p| p.place.as_deref()).collect();
        assert_eq!(places, [Some("4711"), None]);
    }

    #[test]
    fn a_foreign_account_counts_nothing() {
        let text = [
            at(1, &queued(1, "Store", "INVALID", "4711:Container:0", "NULL", 0, "x_class")),
            at(2, &done(1, "Store", "Succeed")),
            at(3, &buy_way_one("10.000000", "bought", 1)),
            at(4, ANSWER_ONE),
        ]
        .concat();
        assert_eq!(parse_text(&text, Some("spieler")).len(), 2, "the handle is compared in lower case");
        // Another account: its moves do not count, and the purchase is known by number to belong to Spieler.
        assert!(parse_text(&text, Some("Zweit")).is_empty());
        // Without an account everyone counts.
        assert_eq!(parse_text(&text, None).len(), 2);
        // A purchase whose number no line ties to a handle counts for the log's player.
        let alone = [at(1, &buy_way_one("10.000000", "bought", 1)), at(2, ANSWER_ONE)].concat();
        assert_eq!(parse_text(&alone, Some("Zweit")).len(), 1);
    }

    #[test]
    fn nothing_that_names_the_player_is_kept() {
        let text = [
            at(1, &queued(1, "Store", "INVALID", "4711:Container:0", "NULL", 0, "x_class_1234567")),
            at(2, &done(1, "Store", "Succeed")),
            at(3, &buy_way_one("10.000000", "bought", 1)),
            at(4, ANSWER_ONE),
        ]
        .concat();
        let events = parse_text(&text, Some(WHO));
        assert_eq!(events.len(), 2);
        let shown = format!("{events:?}");
        for secret in [WHO, "4711", "shopId", "kioskId", "playerId", "[99]", "[77]"] {
            assert!(!shown.contains(secret), "{secret} is in {shown}");
        }
        // Nor does the entry of the journal, as it is written to the file.
        let entry = session_entry(&text, &events).expect("entry");
        let written = jsonio::dumps(&Value::Object(entry), None, false);
        for secret in [WHO, "4711", "shopId", "kioskId", "playerId", "[99]", "[77]"] {
            assert!(!written.contains(secret), "{secret} is in {written}");
        }
    }

    #[test]
    fn the_entries_of_the_journal_read_back_the_same() {
        let text = [
            at(1, &queued(1, "Store", "INVALID", "4711:Location:900", "NULL", 0, "x_class_1234567")),
            at(2, &done(1, "Store", "Succeed")),
            at(3, &queued(2, "Move", "4711:Location:900", "4711:Container:0", "y_class", 2, "NONE")),
            at(4, &queued(3, "StackAll", "elsewhere", "INVALID", "NULL", 0, "NONE")),
            at(5, &buy_way_one("1560.500000", "bought", 3)),
            at(6, ANSWER_ONE),
        ]
        .concat();
        let events = parse_text(&text, None);
        let entry = session_entry(&text, &events).expect("entry");
        let (start, end) =
            (seconds("2026-10-01T10:00:01").expect("stamp"), seconds("2026-10-01T10:00:06").expect("stamp"));
        assert_eq!(entry[0], ("von".to_string(), Value::int(start)));
        assert_eq!(entry[1], ("bis".to_string(), Value::int(end)));
        let data: Map = vec![("sitzungen".into(), Value::Object(vec![(start.to_string(), Value::Object(entry))]))];
        let sessions = sessions(&data);
        assert_eq!(sessions.len(), 1);
        let back: Vec<Event> = sessions[0]
            .movements
            .iter()
            .cloned()
            .map(Event::Movement)
            .chain(sessions[0].purchases.iter().cloned().map(Event::Purchase))
            .collect();
        let mut expected = events.clone();
        expected.sort_by_key(|e| matches!(e, Event::Purchase(_)));
        assert_eq!(back, expected, "moves with and without a result, a purchase with a fractional price");
        // No event, no entry; stamps that make no session, no entry.
        assert!(session_entry(&text, &[]).is_none());
        assert!(session_entry("no stamp at all", &events).is_none());
    }

    mod file {
        use super::*;
        use crate::paths::Host;

        fn login(handle: &str) -> String {
            at(0, &format!("[Notice] <Legacy login response> [CIG-net] User Login Success - Handle[{handle}] - Time"))
        }

        fn store_line(n: u32, second: u32) -> String {
            at(second, &queued(n, "Store", "INVALID", "4711:Container:0", "NULL", 0, "x_class_1234567"))
        }

        struct Setup {
            root: std::path::PathBuf,
            paths: Paths,
        }

        impl Setup {
            fn new(tag: &str) -> Setup {
                let root =
                    std::env::temp_dir().join(format!("versekit-lagerjournal-{tag}-{}", crate::testdir::run_tag()));
                let _ = fs::remove_dir_all(&root);
                fs::create_dir_all(root.join("home")).expect("folder");
                fs::create_dir_all(root.join("logs")).expect("folder");
                let host = Host::new(
                    Flavor::native(),
                    &[(crate::envvars::ENV_HOME, root.join("home").to_str().expect("path"))],
                    root.to_str().expect("path"),
                );
                Setup { paths: Paths::new(host), root }
            }

            fn log(&self, name: &str, text: &str) -> String {
                let path = self.root.join("logs").join(name);
                fs::write(&path, text).expect("file");
                path.to_str().expect("path").to_string()
            }

            fn journal(&self) -> String {
                fs::read_to_string(self.paths.app_file(FILE)).unwrap_or_default()
            }

            fn sessions(&self) -> Vec<Session> {
                sessions(&load(&self.paths))
            }
        }

        impl Drop for Setup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.root);
            }
        }

        #[test]
        fn reading_twice_gives_the_same_file() {
            let setup = Setup::new("zweimal");
            let file = setup.log("a.log", &[login(WHO), store_line(1, 5), store_line(2, 9)].concat());
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 1);
            let first = setup.journal();
            assert_eq!(setup.sessions()[0].movements.len(), 2);
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0, "known by name and size");
            assert_eq!(setup.journal(), first, "the file is untouched");
            // Reading it again from scratch gives the same file as well.
            assert_eq!(rescan(&src, std::slice::from_ref(&file)), 0, "no new session");
            assert_eq!(setup.journal(), first);
        }

        #[test]
        fn a_renamed_game_log_counts_once_and_a_grown_one_replaces_its_session() {
            let setup = Setup::new("umbenannt");
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            let early = [login(WHO), store_line(1, 5)].concat();
            let running = setup.log("Game.log", &early);
            assert_eq!(catch_up(&src, std::slice::from_ref(&running)), 1);
            // The log grows: its session is replaced, not added.
            let grown = [early.clone(), store_line(2, 9)].concat();
            setup.log("Game.log", &grown);
            assert_eq!(catch_up(&src, std::slice::from_ref(&running)), 0);
            assert_eq!(setup.sessions().len(), 1);
            assert_eq!(setup.sessions()[0].movements.len(), 2);
            // At the next start the game renames it; the same session under another name is not a second one.
            let backup =
                setup.log("Game Build(1) 01 Oct 26 (10 00 00).log", &[grown.clone(), at(30, "[Notice] end")].concat());
            assert_eq!(catch_up(&src, &[backup]), 0);
            assert_eq!(setup.sessions().len(), 1);
            assert_eq!(setup.sessions()[0].movements.len(), 2);
        }

        #[test]
        fn a_log_of_another_account_is_read_but_records_nothing() {
            let setup = Setup::new("konto");
            let own_a =
                setup.log("a.log", &[login(WHO), at(0, "x"), store_line(1, 5)].concat().replace("T10:00:", "T11:00:"));
            let own_b =
                setup.log("b.log", &[login(WHO), store_line(1, 5)].concat().replace("2026-10-01", "2026-10-02"));
            // The moves of the foreign log name the foreign handle, as in a real log of another account.
            let foreign = setup.log(
                "c.log",
                &[login("Zweit"), store_line(1, 5)]
                    .concat()
                    .replace("2026-10-01", "2026-10-03")
                    .replace(&format!("for '{WHO}'"), "for 'Zweit'"),
            );
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            let files = [own_a, own_b, foreign];
            assert_eq!(catch_up(&src, &files), 2);
            assert_eq!(setup.sessions().len(), 2);
            assert_eq!(catch_up(&src, &files), 0, "the foreign log is marked as read");
            assert!(!setup.journal().contains("Zweit") && !setup.journal().contains(WHO), "no handle in the file");
        }

        #[test]
        fn nothing_is_read_while_the_setting_is_off_and_a_new_format_reads_again() {
            let setup = Setup::new("schalter");
            let file = setup.log("a.log", &[login(WHO), store_line(1, 5)].concat());
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            setup.paths.set_setting(SETTING, Value::Bool(false));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0);
            assert!(setup.journal().is_empty(), "no file written");
            setup.paths.set_setting(SETTING, Value::Bool(true));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 1);
            // Another format keeps the sessions and drops only the read position.
            let mut data = load(&setup.paths);
            map_set(&mut data, "format", Value::int(FORMAT + 1));
            fs::write(setup.paths.app_file(FILE), jsonio::dumps(&Value::Object(data), None, false)).expect("file");
            let reloaded = load(&setup.paths);
            assert_eq!(get(&reloaded, "gelesen"), Some(&Value::Object(Vec::new())));
            assert_eq!(sessions(&reloaded).len(), 1);
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0, "read again, the session was there");
            assert_eq!(number(get(&load(&setup.paths), "format")), Some(FORMAT as f64));
        }

        #[test]
        fn a_journal_of_version_5_2_6_reads_its_logs_again_and_gets_the_terminal_sales() {
            let setup = Setup::new("format2");
            let text = [login(WHO), at(1, &sell_line("62.000000", "mag", 1)), at(2, ANSWER_SOLD), at(9, &gold_sold())]
                .concat();
            let file = setup.log("a.log", &text);
            let size = fs::metadata(&file).expect("log").len();
            // The journal as 5.2.6 left it: format 2, the log read, its session with the kiosk sale only.
            let start = seconds("2026-10-01T10:00:00").expect("stamp");
            let old = format!(
                r#"{{"format": 2, "sitzungen": {{"{start}": {{"von": {start}, "bis": {}, "kaeufe": [], "verkaeufe": [
                {{"zeit": {}, "klasse": "mag", "guid": "0b6c7d2e-1f3a-4c5b-9d8e-7a6b5c4d3e2f", "menge": 1,
                  "preis": 62.0, "ort": "", "laden": "SCShop_Pharmacy"}}], "bewegungen": []}}}},
                  "gelesen": {{"a.log": {size}}}}}"#,
                start + 9,
                start + 1
            );
            fs::write(setup.paths.app_file(FILE), old).expect("file");
            let before = setup.sessions();
            assert_eq!(before[0].sales.len(), 1);
            assert_eq!(before[0].sales[0].proof, Proof::Answer, "an old sale reads as answered");
            assert_eq!(get(&load(&setup.paths), "gelesen"), Some(&Value::Object(Vec::new())), "read again");
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0, "the same session, replaced");
            let after = setup.sessions();
            let sold: Vec<(&str, Proof)> = after[0].sales.iter().map(|s| (s.class.as_str(), s.proof)).collect();
            assert_eq!(sold, [("mag", Proof::Answer), ("", Proof::Requested)]);
            assert_eq!(number(get(&load(&setup.paths), "format")), Some(FORMAT as f64));
            assert_eq!(FORMAT, 8);
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0);
        }

        #[test]
        fn a_journal_of_format_4_reads_its_logs_again_and_gets_the_transfers() {
            let setup = Setup::new("format4");
            let notification = |first: &str, amount: &str| {
                at(
                    5,
                    &format!(
                        "[Notice] <SHUDEvent_OnNotification> Added notification \"{first}\n<2026-10-01T10:00:05.000Z> {amount} aUEC\n\
                         <2026-10-01T10:00:05.000Z>  : \" [7] to queue. New queue size: 1, MissionId: [0], ObjectiveId: []"
                    ),
                )
            };
            let text = [login(WHO), notification("Du hast Bob gesendet:", "1,200,000")].concat();
            let file = setup.log("a.log", &text);
            let size = fs::metadata(&file).expect("log").len();
            // The journal as format 4 left it: the log read, no transfers in it.
            let old = format!(r#"{{"format": 4, "sitzungen": {{}}, "gelesen": {{"a.log": {size}}}}}"#);
            fs::write(setup.paths.app_file(FILE), old).expect("file");
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 1, "read again");
            let after = setup.sessions();
            let moved: Vec<(bool, i64)> = after[0].transfers.iter().map(|t| (t.incoming, t.amount)).collect();
            assert_eq!(moved, [(false, 1_200_000)]);
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0, "read once");
        }

        #[test]
        fn a_journal_of_version_5_2_7_reads_its_logs_again_and_gets_the_sales_without_boxes() {
            let setup = Setup::new("format3");
            let text = [login(WHO), at(9, &unboxed_sold(""))].concat();
            let file = setup.log("a.log", &text);
            let size = fs::metadata(&file).expect("log").len();
            // The journal as 5.2.7 left it: format 3, the log read, the sale without boxes left out.
            let start = seconds("2026-10-01T10:00:00").expect("stamp");
            let old = format!(r#"{{"format": 3, "sitzungen": {{}}, "gelesen": {{"a.log": {size}}}}}"#);
            fs::write(setup.paths.app_file(FILE), old).expect("file");
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 1);
            let after = setup.sessions();
            assert_eq!(after[0].start, start);
            let sold: Vec<(u32, Proof)> = after[0].sales.iter().map(|s| (s.quantity, s.proof)).collect();
            assert_eq!(sold, [(30, Proof::Requested)]);
        }

        #[test]
        fn a_journal_from_before_the_bounties_reads_its_old_logs_again_and_books_them_once() {
            let setup = Setup::new("praemien-rueckwirkend");
            let note = |n: u32, text: &str, mission: &str| {
                at(
                    n,
                    &format!(
                        "[Notice] <SHUDEvent_OnNotification> Added notification \"{text}\" [54] to queue. \
                         New queue size: 1, MissionId: [{mission}], ObjectiveId: [] [Team_CoreGameplayFeatures][Missions][Comms]"
                    ),
                )
            };
            let none = crate::contracts::NULL_ID;
            let text = [
                login(WHO),
                note(5, "Auftrag angenommen:  A Call to Arms: ", "238f4b37-6f7d-464e-909a-8f4a735b0bb2"),
                note(20, "500 aUEC erhalten: ", none),
                note(30, "500 aUEC erhalten: ", none),
            ]
            .concat();
            let file = setup.log("a.log", &text);
            let size = fs::metadata(&file).expect("log").len();
            // The journal as the version before the bounties left it: the log read, no payments in it.
            let old = format!(r#"{{"format": {}, "sitzungen": {{}}, "gelesen": {{"a.log": {size}}}}}"#, FORMAT - 1);
            fs::write(setup.paths.app_file(FILE), old).expect("file");
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 1, "read again");
            let amounts =
                || setup.sessions().iter().flat_map(|s| s.awards.iter().map(|a| a.amount)).collect::<Vec<_>>();
            assert_eq!(amounts(), [500, 500]);
            assert_eq!(catch_up(&src, std::slice::from_ref(&file)), 0, "read once");
            assert_eq!(rescan(&src, std::slice::from_ref(&file)), 0);
            assert_eq!(amounts(), [500, 500], "a rescan replaces the session and books nothing twice");
        }

        #[test]
        fn the_switch_is_on_without_a_setting_and_is_stored_by_the_setter() {
            let setup = Setup::new("setter");
            assert!(enabled(&setup.paths), "on by default");
            assert!(set_enabled(&setup.paths, false));
            assert!(!enabled(&setup.paths));
            assert!(!setup.paths.setting_bool(SETTING, true), "the key `lager_aus_log` holds it");
            assert!(set_enabled(&setup.paths, true));
            assert!(enabled(&setup.paths));
        }

        #[test]
        fn a_rescan_keeps_the_session_of_a_log_that_is_gone() {
            let setup = Setup::new("neu");
            let src = LogSource::new(&setup.paths, LogSource::sources_of(&setup.paths));
            let gone = setup.log("gone.log", &[login(WHO), store_line(1, 5)].concat());
            let stays =
                setup.log("stays.log", &[login(WHO), store_line(1, 5)].concat().replace("2026-10-01", "2026-10-02"));
            assert_eq!(catch_up(&src, &[gone, stays.clone()]), 2);
            assert_eq!(rescan(&src, std::slice::from_ref(&stays)), 0);
            assert_eq!(setup.sessions().len(), 2, "the session of the vanished log stays");
        }
    }
}
