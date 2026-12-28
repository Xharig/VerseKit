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

//! What a raw material costs: buy it or mine it (`prices.price` of 4.12). The one reader of the price list is
//! [`commodity_prices`](crate::commodity_prices); this is its name for the pages that buy.
//!
//! ⚠ A buying price of 0 means "cannot be bought", not "free". A terminal
//! sells every purchase at quality 500, the point where quality changes
//! nothing; better than that only comes from ore one mined oneself.

pub use crate::commodity_prices::{BUY_QUALITY, Price, Prices as RawPrices};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_two_forms_the_cheapest_that_can_be_bought_counts() {
        let prices = RawPrices::from_forms(&[("Iron", 2643.0, 2000.0), ("Iron (Ore)", 0.0, 1500.0)]);
        let price = prices.price("iron").unwrap();
        assert_eq!((price.buy, price.form.as_str()), (2643.0, "Iron"));
    }

    #[test]
    fn a_material_that_cannot_be_bought_has_a_buying_price_of_zero() {
        let prices = RawPrices::from_forms(&[("Quantainium", 0.0, 100.0), ("Quantainium (Ore)", 0.0, 140.0)]);
        let price = prices.price("Quantainium").unwrap();
        assert_eq!((price.buy, price.sell, price.form.as_str()), (0.0, 140.0, "Quantainium (Ore)"));
        assert!(prices.price("Gold").is_none());
    }
}
