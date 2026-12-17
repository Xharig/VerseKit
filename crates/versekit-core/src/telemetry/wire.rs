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

//! The protobuf wire format, as far as the telemetry needs it: reading the fields of one message without a schema,
//! and writing messages for the sample frames and the tests.

/// One field as it stands on the wire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Raw<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

/// Reads a varint at `at`; the value and the position after it, `None` when the bytes end or it is longer than ten.
pub fn varint(data: &[u8], mut at: usize) -> Option<(u64, usize)> {
    let mut value = 0u64;
    for shift in (0..70).step_by(7) {
        let byte = *data.get(at)?;
        at += 1;
        value |= u64::from(byte & 0x7F).checked_shl(shift).unwrap_or(0);
        if byte & 0x80 == 0 {
            return Some((value, at));
        }
    }
    None
}

/// Every field of the message `data` in the order it stands; `None` when the bytes are not a message.
pub fn fields(data: &[u8]) -> Option<Vec<(u32, Raw<'_>)>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        let (key, next) = varint(data, at)?;
        at = next;
        let number = u32::try_from(key >> 3).ok().filter(|n| *n > 0)?;
        let raw = match key & 7 {
            0 => {
                let (value, next) = varint(data, at)?;
                at = next;
                Raw::Varint(value)
            }
            1 => {
                let bytes: [u8; 8] = data.get(at..at + 8)?.try_into().ok()?;
                at += 8;
                Raw::Fixed64(u64::from_le_bytes(bytes))
            }
            2 => {
                let (length, next) = varint(data, at)?;
                let end = next.checked_add(usize::try_from(length).ok()?)?;
                let bytes = data.get(next..end)?;
                at = end;
                Raw::Bytes(bytes)
            }
            5 => {
                let bytes: [u8; 4] = data.get(at..at + 4)?.try_into().ok()?;
                at += 4;
                Raw::Fixed32(u32::from_le_bytes(bytes))
            }
            _ => return None,
        };
        out.push((number, raw));
    }
    Some(out)
}

/// The last occurrence of field `number` (proto3: the last one wins).
pub fn last<'a>(fields: &[(u32, Raw<'a>)], number: u32) -> Option<Raw<'a>> {
    fields.iter().rev().find(|(n, _)| *n == number).map(|(_, raw)| *raw)
}

/// Every occurrence of field `number`, for repeated fields.
pub fn all<'a>(fields: &[(u32, Raw<'a>)], number: u32) -> Vec<Raw<'a>> {
    fields.iter().filter(|(n, _)| *n == number).map(|(_, raw)| *raw).collect()
}

/// A repeated float field: packed or one by one.
pub fn floats(fields: &[(u32, Raw<'_>)], number: u32) -> Vec<f32> {
    let mut out = Vec::new();
    for raw in all(fields, number) {
        match raw {
            Raw::Fixed32(bits) => out.push(f32::from_bits(bits)),
            Raw::Bytes(bytes) if bytes.len() % 4 == 0 => {
                out.extend(bytes.as_chunks::<4>().0.iter().map(|c| f32::from_bits(u32::from_le_bytes(*c))))
            }
            _ => {}
        }
    }
    out
}

/// Writes one message field by field.
#[derive(Default, Clone, Debug)]
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    fn push_varint(&mut self, mut value: u64) {
        loop {
            let byte = (value & 0x7F) as u8;
            value >>= 7;
            if value == 0 {
                self.bytes.push(byte);
                return;
            }
            self.bytes.push(byte | 0x80);
        }
    }

    fn key(&mut self, number: u32, wire: u64) {
        self.push_varint((u64::from(number) << 3) | wire);
    }

    /// A varint field (bool, enum, int32, int64, uint32); negative numbers as ten bytes, as protobuf does.
    pub fn int(mut self, number: u32, value: i64) -> Self {
        self.key(number, 0);
        self.push_varint(value as u64);
        self
    }

    pub fn flag(self, number: u32, on: bool) -> Self {
        self.int(number, i64::from(on))
    }

    pub fn float(mut self, number: u32, value: f32) -> Self {
        self.key(number, 5);
        self.bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        self
    }

    pub fn bytes(mut self, number: u32, value: &[u8]) -> Self {
        self.key(number, 2);
        self.push_varint(value.len() as u64);
        self.bytes.extend_from_slice(value);
        self
    }

    pub fn text(self, number: u32, value: &str) -> Self {
        self.bytes(number, value.as_bytes())
    }

    pub fn message(self, number: u32, inner: Writer) -> Self {
        self.bytes(number, &inner.bytes)
    }

    /// A packed repeated float field.
    pub fn packed_floats(self, number: u32, values: &[f32]) -> Self {
        let packed: Vec<u8> = values.iter().flat_map(|v| v.to_bits().to_le_bytes()).collect();
        self.bytes(number, &packed)
    }

    /// Bytes that are fields already (a `double`, which has no method of its own).
    pub(crate) fn raw(mut self, fields: &[u8]) -> Self {
        self.bytes.extend_from_slice(fields);
        self
    }

    /// The fields of `other` after these.
    pub(crate) fn append(self, other: Writer) -> Self {
        self.raw(&other.bytes)
    }

    pub fn finish(self) -> Vec<u8> {
        self.bytes
    }
}
