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

//! The smallest gRPC client the telemetry needs: plain HTTP/2 without TLS, one call per connection, then reading
//! its messages. [`call`] calls the server stream `TelemetryStream` with an empty request; [`call_method`] calls one
//! of the other paths of [`METHODS`] with a request of its own (the game actions of [`super::action`]). No other
//! path can be called.
//!
//! The headers are sent as literals without Huffman coding, so no HPACK table is needed, and every call carries the
//! passphrase where there is one. Of the headers of the answer only the end of the stream is noticed, and the
//! number of the gRPC status (`grpc-status`), so a refusal of the game can be told from no answer at all.

use std::io::{self, Read, Write};

use super::passphrase::Passphrase;

/// The path of the stream of values.
pub const STREAM_PATH: &str = "/sc.game.telemetry.v1.GameTelemetryService/TelemetryStream";
/// The path that triggers one game action.
pub const TRIGGER_PATH: &str = "/sc.game.telemetry.v1.GameTelemetryService/TriggerGameAction";
/// The path that lists the game actions the game lets trigger.
pub const LIST_PATH: &str = "/sc.game.telemetry.v1.GameTelemetryService/ListTriggerableActions";
/// Every path this client calls.
pub const METHODS: [&str; 3] = [STREAM_PATH, TRIGGER_PATH, LIST_PATH];

const PREFACE: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";
const DATA: u8 = 0;
const HEADERS: u8 = 1;
const RST_STREAM: u8 = 3;
const SETTINGS: u8 = 4;
const PING: u8 = 6;
const GOAWAY: u8 = 7;
const WINDOW_UPDATE: u8 = 8;
const END_STREAM: u8 = 0x1;
const ACK: u8 = 0x1;
const END_HEADERS: u8 = 0x4;
const PADDED: u8 = 0x8;
const PRIORITY: u8 = 0x20;
const STREAM: u32 = 1;
/// The largest frame accepted: more than a server sends to a client that announces no size, and a bound for the
/// buffer.
const MOST_FRAME: usize = 1 << 24;
/// The largest gRPC message accepted.
pub const MOST_MESSAGE: usize = 4 << 20;
/// The window the client opens at once, so the stream never waits for it.
const WINDOW: u32 = 1 << 30;

/// One HTTP/2 frame.
pub fn frame(kind: u8, flags: u8, stream: u32, payload: &[u8]) -> Vec<u8> {
    let length = payload.len() as u32;
    let mut out = Vec::with_capacity(9 + payload.len());
    out.extend_from_slice(&length.to_be_bytes()[1..]);
    out.push(kind);
    out.push(flags);
    out.extend_from_slice(&(stream & 0x7FFF_FFFF).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

/// A string of HPACK without Huffman coding: its length with a prefix of seven bits, then its bytes.
fn string(out: &mut Vec<u8>, text: &str) {
    let mut length = text.len();
    if length < 127 {
        out.push(length as u8);
    } else {
        out.push(127);
        length -= 127;
        while length >= 128 {
            out.push((length % 128) as u8 | 0x80);
            length /= 128;
        }
        out.push(length as u8);
    }
    out.extend_from_slice(text.as_bytes());
}

fn literal(out: &mut Vec<u8>, name: &str, value: &str) {
    out.push(0x00);
    string(out, name);
    string(out, value);
}

/// Everything the client sends first: preface, settings, the call of the stream with its empty request, and the
/// open windows. The `authorization` header goes only where there is a passphrase.
pub fn opening(authority: &str, passphrase: Option<&Passphrase>) -> Vec<u8> {
    opening_of(authority, STREAM_PATH, &[], passphrase)
}

/// [`opening`] for the method at `path` with the protobuf message `request`.
fn opening_of(authority: &str, path: &str, request: &[u8], passphrase: Option<&Passphrase>) -> Vec<u8> {
    let mut headers = Vec::new();
    literal(&mut headers, ":method", "POST");
    literal(&mut headers, ":scheme", "http");
    literal(&mut headers, ":path", path);
    literal(&mut headers, ":authority", authority);
    literal(&mut headers, "content-type", "application/grpc");
    literal(&mut headers, "te", "trailers");
    if let Some(passphrase) = passphrase {
        // "Never indexed": no table on the way keeps it.
        headers.push(0x10);
        string(&mut headers, "authorization");
        string(&mut headers, &passphrase.bearer());
    }
    // The message of the request: not compressed, its length, its bytes.
    let mut body = vec![0u8];
    body.extend_from_slice(&(request.len() as u32).to_be_bytes());
    body.extend_from_slice(request);
    let mut out = PREFACE.to_vec();
    out.extend(frame(SETTINGS, 0, 0, &[]));
    out.extend(frame(HEADERS, END_HEADERS, STREAM, &headers));
    out.extend(frame(DATA, END_STREAM, STREAM, &body));
    out.extend(frame(WINDOW_UPDATE, 0, 0, &WINDOW.to_be_bytes()));
    out.extend(frame(WINDOW_UPDATE, 0, STREAM, &WINDOW.to_be_bytes()));
    out
}

/// How a call ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The server closed the stream or the connection (game left, telemetry turned off).
    Closed,
    /// The caller asked to stop.
    Stopped,
    /// The server refused the call: the passphrase is missing or not the one it holds.
    Unauthenticated,
    /// The server locks calls out for a moment (`RESOURCE_EXHAUSTED`, after too many wrong passphrases; up to one
    /// second, also for the right one).
    Locked,
    /// The server has no passphrase yet (`UNAVAILABLE`).
    NotReady,
}

/// The gRPC status of a call without the right credentials.
pub const GRPC_UNAUTHENTICATED: u32 = 16;
/// The gRPC status of a call the server locks out for a moment.
pub const GRPC_RESOURCE_EXHAUSTED: u32 = 8;
/// The gRPC status of a call to a server that has no passphrase yet.
pub const GRPC_UNAVAILABLE: u32 = 14;
/// `grpc-status` in the Huffman code of HPACK, as a server may write it.
const STATUS_NAME_CODED: &[u8] = &[0x9a, 0xca, 0xc8, 0xb2, 0x12, 0x34, 0xda, 0x8f];

/// An integer of HPACK with a prefix of `bits` bits; moves `at` behind it.
fn integer(block: &[u8], at: &mut usize, bits: u32) -> Option<usize> {
    let most = (1usize << bits) - 1;
    let mut value = usize::from(*block.get(*at)?) & most;
    *at += 1;
    if value == most {
        let mut shift = 0;
        loop {
            let byte = *block.get(*at)?;
            *at += 1;
            value = value.checked_add(usize::from(byte & 0x7F) << shift)?;
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
            if shift > 21 {
                return None;
            }
        }
    }
    Some(value)
}

/// A string of HPACK: whether it is Huffman coded, and its bytes.
fn read_string<'a>(block: &'a [u8], at: &mut usize) -> Option<(bool, &'a [u8])> {
    let coded = block.get(*at)? & 0x80 != 0;
    let length = integer(block, at, 7)?;
    let bytes = block.get(*at..at.checked_add(length)?)?;
    *at += length;
    Some((coded, bytes))
}

/// `401` and `403` as values of `:status`, plain and in the Huffman code of HPACK; the name stands in the fixed table
/// at 8 to 14.
const REFUSING_STATUS: [&[u8]; 2] = [b"401", b"403"];
const REFUSING_STATUS_CODED: [&[u8]; 2] = [&[0x68, 0x01], &[0x68, 0x0C, 0xFF]];

/// A decimal number in the Huffman code of HPACK: digits only (5 bits for 0 to 2, 6 bits for 3 to 9), the rest of the
/// last byte filled with ones. `None` for anything else.
fn coded_number(bytes: &[u8]) -> Option<u32> {
    let total = bytes.len() * 8;
    let bit = |at: usize| u32::from((bytes[at / 8] >> (7 - at % 8)) & 1);
    let take = |at: usize, count: usize| (at..at + count).fold(0, |value, at| (value << 1) | bit(at));
    let (mut at, mut number, mut seen) = (0usize, 0u32, false);
    loop {
        if total - at < 8 && (at..total).all(|at| bit(at) == 1) {
            break;
        }
        if total - at < 5 {
            return None;
        }
        let first = take(at, 5);
        let digit = if first <= 2 {
            at += 5;
            first
        } else if first >= 10 && total - at >= 6 && (0x19..=0x1F).contains(&take(at, 6)) {
            at += 6;
            take(at - 6, 6) - 0x16
        } else {
            return None;
        };
        number = number.checked_mul(10)?.checked_add(digit)?;
        seen = true;
    }
    seen.then_some(number)
}

/// A decimal number of a header value, plain or in the Huffman code of HPACK.
fn number((coded, bytes): (bool, &[u8])) -> Option<u32> {
    if coded { coded_number(bytes) } else { std::str::from_utf8(bytes).ok()?.parse().ok() }
}

/// What a header block says of the end of the call.
#[derive(Default)]
struct Head {
    /// The number of `grpc-status`.
    grpc_status: Option<u32>,
    /// The HTTP status is 401 or 403.
    refused: bool,
}

/// What a header block carries of `grpc-status` and a `:status` of 401 or 403. For the first only literal fields with
/// a literal name are looked at: the status has no entry in the fixed table, and an answer of the game is the first
/// of a connection.
fn head(block: &[u8]) -> Head {
    let is = |(coded, bytes): (bool, &[u8]), plain: &str, huffman: &[u8]| {
        if coded { bytes == huffman } else { bytes == plain.as_bytes() }
    };
    let mut found = Head::default();
    let mut at = 0;
    while let Some(&first) = block.get(at) {
        let bits = match first {
            0x80.. => 7,
            0x40.. => 6,
            0x20.. => 5,
            _ => 4,
        };
        let Some(index) = integer(block, &mut at, bits) else { return found };
        // An indexed field, or a change of the size of the table.
        if bits == 7 || bits == 5 {
            continue;
        }
        let name = if index == 0 { read_string(block, &mut at).map(Some) } else { Some(None) };
        let (Some(name), Some(value)) = (name, read_string(block, &mut at)) else { return found };
        let statuses = if value.0 { REFUSING_STATUS_CODED } else { REFUSING_STATUS };
        if (8..=14).contains(&index) && statuses.contains(&value.1) {
            found.refused = true;
        }
        if name.is_some_and(|name| is(name, "grpc-status", STATUS_NAME_CODED)) {
            found.grpc_status = number(value);
        }
    }
    found
}

impl Head {
    /// What the head refuses with: `grpc-status` 16, 8 or 14, or `:status` 401 or 403 (both as 16).
    fn refusal(&self) -> Option<End> {
        if self.refused {
            return Some(End::Unauthenticated);
        }
        match self.grpc_status {
            Some(GRPC_UNAUTHENTICATED) => Some(End::Unauthenticated),
            Some(GRPC_RESOURCE_EXHAUSTED) => Some(End::Locked),
            Some(GRPC_UNAVAILABLE) => Some(End::NotReady),
            _ => None,
        }
    }
}

/// The header block of a HEADERS frame without its padding and priority.
fn header_block(flags: u8, payload: &[u8]) -> &[u8] {
    let mut block = payload;
    if flags & PADDED != 0 {
        let pad = usize::from(*block.first().unwrap_or(&0));
        block = block.get(1..block.len().saturating_sub(pad)).unwrap_or(&[]);
    }
    if flags & PRIORITY != 0 {
        block = block.get(5..).unwrap_or(&[]);
    }
    block
}

/// The gRPC messages in the DATA bytes; keeps an unfinished rest.
#[derive(Default)]
pub struct Messages {
    rest: Vec<u8>,
}

impl Messages {
    pub fn push(&mut self, data: &[u8]) -> io::Result<Vec<Vec<u8>>> {
        self.rest.extend_from_slice(data);
        let mut out = Vec::new();
        loop {
            if self.rest.len() < 5 {
                return Ok(out);
            }
            if self.rest[0] != 0 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "compressed message"));
            }
            let length = u32::from_be_bytes([self.rest[1], self.rest[2], self.rest[3], self.rest[4]]) as usize;
            if length > MOST_MESSAGE {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "message too long"));
            }
            if self.rest.len() < 5 + length {
                return Ok(out);
            }
            out.push(self.rest[5..5 + length].to_vec());
            self.rest.drain(..5 + length);
        }
    }
}

/// Calls the stream on `link` and hands each message to `take` until the server ends it, `take` returns `false`
/// or an error happens. A read that times out asks `go_on` whether to keep waiting.
pub fn call<L: Read + Write>(
    link: &mut L,
    authority: &str,
    passphrase: Option<&Passphrase>,
    take: &mut dyn FnMut(&[u8]) -> bool,
    go_on: &dyn Fn() -> bool,
) -> io::Result<End> {
    exchange(link, &opening(authority, passphrase), take, go_on).map(|(end, _)| end)
}

/// What the game answered to [`call_method`].
#[derive(Debug, PartialEq, Eq)]
pub struct Reply {
    /// The first message of the answer; `None` when the call ended without one.
    pub message: Option<Vec<u8>>,
    /// The number of the gRPC status the answer named (`16` is `UNAUTHENTICATED`); `None` when it named none.
    pub grpc_status: Option<u32>,
}

/// Calls the method at `path` (one of [`METHODS`]) with the message `request` and the passphrase, and gives the first
/// message of the answer with the status it named. A read that times out asks `go_on` whether to keep waiting.
///
/// # Errors
///
/// A path that is not one of [`METHODS`], and every error of the connection.
pub fn call_method<L: Read + Write>(
    link: &mut L,
    authority: &str,
    path: &str,
    request: &[u8],
    passphrase: Option<&Passphrase>,
    go_on: &dyn Fn() -> bool,
) -> io::Result<Reply> {
    if !METHODS.contains(&path) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a method of the telemetry"));
    }
    let mut message = None;
    let (_, grpc_status) = exchange(
        link,
        &opening_of(authority, path, request, passphrase),
        &mut |first| {
            message = Some(first.to_vec());
            false
        },
        go_on,
    )?;
    Ok(Reply { message, grpc_status })
}

/// Sends `opening` and reads the answer: how it ended, and the number of the gRPC status it named on the way.
fn exchange<L: Read + Write>(
    link: &mut L,
    opening: &[u8],
    take: &mut dyn FnMut(&[u8]) -> bool,
    go_on: &dyn Fn() -> bool,
) -> io::Result<(End, Option<u32>)> {
    link.write_all(opening)?;
    link.flush()?;
    let mut buffer: Vec<u8> = Vec::new();
    let mut messages = Messages::default();
    let mut chunk = [0u8; 16 * 1024];
    let mut status = None;
    loop {
        while buffer.len() >= 9 {
            let length = u32::from_be_bytes([0, buffer[0], buffer[1], buffer[2]]) as usize;
            if length > MOST_FRAME {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "frame too long"));
            }
            if buffer.len() < 9 + length {
                break;
            }
            let (kind, flags) = (buffer[3], buffer[4]);
            let stream = u32::from_be_bytes([buffer[5], buffer[6], buffer[7], buffer[8]]) & 0x7FFF_FFFF;
            let payload: Vec<u8> = buffer[9..9 + length].to_vec();
            buffer.drain(..9 + length);
            match kind {
                SETTINGS if flags & ACK == 0 => link.write_all(&frame(SETTINGS, ACK, 0, &[]))?,
                PING if flags & ACK == 0 => link.write_all(&frame(PING, ACK, 0, &payload))?,
                DATA if stream == STREAM => {
                    let data = if flags & PADDED != 0 {
                        let pad = usize::from(*payload.first().unwrap_or(&0));
                        payload.get(1..payload.len().saturating_sub(pad)).unwrap_or(&[])
                    } else {
                        &payload[..]
                    };
                    if length > 0 {
                        let grant = (length as u32).to_be_bytes();
                        link.write_all(&frame(WINDOW_UPDATE, 0, 0, &grant))?;
                        link.write_all(&frame(WINDOW_UPDATE, 0, STREAM, &grant))?;
                    }
                    for message in messages.push(data)? {
                        if !take(&message) {
                            return Ok((End::Stopped, status));
                        }
                    }
                    if flags & END_STREAM != 0 {
                        return Ok((End::Closed, status));
                    }
                }
                HEADERS if stream == STREAM => {
                    let head = head(header_block(flags, &payload));
                    status = head.grpc_status.or(status);
                    // An HTTP refusal may leave the stream open for a body; the head of an answer does not end it.
                    if let Some(end) = head.refusal() {
                        return Ok((end, status));
                    }
                    if flags & END_STREAM != 0 {
                        return Ok((End::Closed, status));
                    }
                }
                RST_STREAM if stream == STREAM => return Ok((End::Closed, status)),
                GOAWAY => return Ok((End::Closed, status)),
                _ => {}
            }
        }
        match link.read(&mut chunk) {
            Ok(0) => return Ok((End::Closed, status)),
            Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                if !go_on() {
                    return Ok((End::Stopped, status));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}
