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

//! Reads one message of the game telemetry on this computer and prints the raw fields below a path, with every
//! field number the game sends there, known or not: `telemetrie_roh [path, for example 6.1]`.

use std::net::TcpStream;
use std::time::Duration;

use versekit_core::paths::{Host, Paths};
use versekit_core::telemetry::wire::{self, Raw};
use versekit_core::telemetry::{ADDRESS, PORT, http2, passphrase};

fn print(fields: &[(u32, Raw<'_>)], depth: usize) {
    for (number, raw) in fields {
        let indent = "  ".repeat(depth);
        match raw {
            Raw::Varint(v) => println!("{indent}{number}: varint {v}"),
            Raw::Fixed32(bits) => println!("{indent}{number}: fixed32 {} (u32 {bits})", f32::from_bits(*bits)),
            Raw::Fixed64(bits) => println!("{indent}{number}: fixed64 {} (u64 {bits})", f64::from_bits(*bits)),
            Raw::Bytes(bytes) => match wire::fields(bytes) {
                Some(inner) if !inner.is_empty() && depth < 6 => {
                    println!("{indent}{number}: message ({} bytes)", bytes.len());
                    print(&inner, depth + 1);
                }
                _ => println!("{indent}{number}: bytes {:?}", String::from_utf8_lossy(bytes)),
            },
        }
    }
}

fn main() {
    let path: Vec<u32> = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "6.1".into())
        .split('.')
        .filter_map(|p| p.parse().ok())
        .collect();
    let mut link = TcpStream::connect_timeout(&ADDRESS, Duration::from_secs(2)).expect("no telemetry on 127.0.0.1");
    link.set_read_timeout(Some(Duration::from_secs(2))).ok();
    let mut found = false;
    let _ = http2::call(
        &mut link,
        &format!("127.0.0.1:{PORT}"),
        passphrase::read(&Paths::new(Host::current()), None).as_ref(),
        &mut |message| {
            let Some(mut fields) = wire::fields(message) else { return true };
            for number in &path {
                let Some(Raw::Bytes(inner)) = wire::last(&fields, *number) else { return true };
                let Some(next) = wire::fields(inner) else { return true };
                fields = next;
            }
            print(&fields, 0);
            found = true;
            false
        },
        &|| true,
    );
    if !found {
        println!("no message with {path:?}");
    }
}
