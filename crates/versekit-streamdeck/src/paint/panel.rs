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

//! What the fields of the dials share with the dials that act: the stripe at the left edge. The fields of the dials
//! with tabs are drawn after the design page ([`crate::draft::dials`]).

use super::*;

/// The stripe at the left edge of a field of a dial, in the colour of the dial.
pub(super) fn stripe(pixmap: &mut Pixmap, colour: Color) {
    stroke_line(pixmap, (10.0, 14.0), (10.0, 86.0), 3.0, colour);
}
