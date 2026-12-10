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

//! The smallest gRPC client the telemetry needs: plain HTTP/2 without TLS, one call of the server stream
//! `TelemetryStream` with an empty request, then reading its messages. Nothing else can be called with it: the
//! path of the only method is fixed here.
//!
//! The headers are sent as literals without Huffman coding, so no HPACK table is needed. Of the headers of the
//! answer only the end of the stream is noticed, and whether it ends with the status `UNAUTHENTICATED`.

use std::io::{self, Read, Write};

use super::passphrase::Passphrase;

/// The path of the only method this client calls.
pub const STREAM_PATH: &str = "/sc.game.telemetry.v1.GameTelemetryService/TelemetryStream";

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
    let mut headers = Vec::new();
    literal(&mut headers, ":method", "POST");
    literal(&mut headers, ":scheme", "http");
    literal(&mut headers, ":path", STREAM_PATH);
    literal(&mut headers, ":authority", authority);
    literal(&mut headers, "content-type", "application/grpc");
    literal(&mut headers, "te", "trailers");
    if let Some(passphrase) = passphrase {
        // "Never indexed": no table on the way keeps it.
        headers.push(0x10);
        string(&mut headers, "authorization");
        string(&mut headers, &passphrase.bearer());
    }
    let mut out = PREFACE.to_vec();
    out.extend(frame(SETTINGS, 0, 0, &[]));
    out.extend(frame(HEADERS, END_HEADERS, STREAM, &headers));
    out.extend(frame(DATA, END_STREAM, STREAM, &[0, 0, 0, 0, 0]));
    out.extend(frame(WINDOW_UPDATE, 0, 0, &WINDOW.to_be_bytes()));
    out.extend(frame(WINDOW_UPDATE, 0, STREAM, &WINDOW.to_be_bytes()));
    out
}

/// How a call ended.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    /// The server closed the stream or the connection (game left, telemetry turned off).
    Closed,
    /// The caller asked to stop.
    Stopped,
    /// The server refused the call: the passphrase is missing or not the one it holds.
    Unauthenticated,
}

/// The gRPC status of a call without the right credentials.
const UNAUTHENTICATED: &str = "16";
/// `grpc-status` and [`UNAUTHENTICATED`] in the Huffman code of HPACK, as a server may write them.
const STATUS_NAME_CODED: &[u8] = &[0x9a, 0xca, 0xc8, 0xb2, 0x12, 0x34, 0xda, 0x8f];
const UNAUTHENTICATED_CODED: &[u8] = &[0x0b, 0x9f];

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

/// Whether a header block carries `grpc-status: 16` or `:status` 401 or 403. For the first only literal fields with a literal name are looked at: the
/// status has no entry in the fixed table, and a refusal is the first answer of a connection.
fn unauthenticated(block: &[u8]) -> bool {
    let is = |(coded, bytes): (bool, &[u8]), plain: &str, huffman: &[u8]| {
        if coded { bytes == huffman } else { bytes == plain.as_bytes() }
    };
    let mut at = 0;
    while let Some(&first) = block.get(at) {
        let bits = match first {
            0x80.. => 7,
            0x40.. => 6,
            0x20.. => 5,
            _ => 4,
        };
        let Some(index) = integer(block, &mut at, bits) else { return false };
        // An indexed field, or a change of the size of the table.
        if bits == 7 || bits == 5 {
            continue;
        }
        let name = if index == 0 { read_string(block, &mut at).map(Some) } else { Some(None) };
        let (Some(name), Some(value)) = (name, read_string(block, &mut at)) else { return false };
        let statuses = if value.0 { REFUSING_STATUS_CODED } else { REFUSING_STATUS };
        let refused_http = (8..=14).contains(&index) && statuses.contains(&value.1);
        if refused_http
            || name.is_some_and(|name| is(name, "grpc-status", STATUS_NAME_CODED))
                && is(value, UNAUTHENTICATED, UNAUTHENTICATED_CODED)
        {
            return true;
        }
    }
    false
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
    link.write_all(&opening(authority, passphrase))?;
    link.flush()?;
    let mut buffer: Vec<u8> = Vec::new();
    let mut messages = Messages::default();
    let mut chunk = [0u8; 16 * 1024];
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
                            return Ok(End::Stopped);
                        }
                    }
                    if flags & END_STREAM != 0 {
                        return Ok(End::Closed);
                    }
                }
                HEADERS if stream == STREAM => {
                    // An HTTP refusal may leave the stream open for a body; the head of an answer does not end it.
                    if unauthenticated(header_block(flags, &payload)) {
                        return Ok(End::Unauthenticated);
                    }
                    if flags & END_STREAM != 0 {
                        return Ok(End::Closed);
                    }
                }
                RST_STREAM if stream == STREAM => return Ok(End::Closed),
                GOAWAY => return Ok(End::Closed),
                _ => {}
            }
        }
        match link.read(&mut chunk) {
            Ok(0) => return Ok(End::Closed),
            Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                if !go_on() {
                    return Ok(End::Stopped);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}
