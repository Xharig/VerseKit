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

//! The game on another computer of the home network: where the player says it runs.
//!
//! The game serves the telemetry there when "Local Services Access" is set to "External"
//! (`grpc.client.server.external`). The connection is not encrypted, so only an address of the home network (or of a
//! private tunnel) is taken; the passphrase never goes to an address of the internet.

use std::net::{IpAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicU64, Ordering};

/// The setting with the address of the game computer: `host` or `host:port`; empty means this computer.
pub const SETTING: &str = "telemetrie_adresse";

static CHANGES: AtomicU64 = AtomicU64::new(0);

/// Says that the address or the passphrase for it was set anew: an open connection of this program ends.
pub fn changed() {
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

/// How often [`changed`] was called.
pub fn generation() -> u64 {
    CHANGES.load(Ordering::Relaxed)
}

/// Where the game runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Host {
    /// On this computer.
    #[default]
    Here,
    /// On another computer of the home network.
    Other(IpAddr),
    /// An address is set that leads nowhere (not found, or not of the home network): nothing is asked.
    Nowhere,
}

/// The name and the port of an address as typed; `None` for text that is no address.
pub fn split(text: &str) -> Option<(&str, Option<u16>)> {
    let text = text.trim();
    let (host, port) = if let Some(rest) = text.strip_prefix('[') {
        let (host, rest) = rest.split_once(']')?;
        (host, if rest.is_empty() { None } else { Some(rest.strip_prefix(':')?) })
    } else {
        match text.split_once(':') {
            // More than one colon is an IPv6 address without a port.
            Some((_, rest)) if rest.contains(':') => (text, None),
            Some((host, port)) => (host, Some(port)),
            None => (text, None),
        }
    };
    let fits = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '%'));
    let port = match port {
        Some(port) => Some(super::port_in(Some(port))?),
        None => None,
    };
    fits.then_some((host, port))
}

/// Whether the address belongs to this computer, the home network or a private tunnel.
pub fn home_network(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_loopback() || v4.is_private() || v4.is_link_local() || (a == 100 && (64..128).contains(&b))
        }
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => home_network(IpAddr::V4(v4)),
            None => v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local(),
        },
    }
}

/// The computer and the port the address `text` stands for; an empty text is this computer. A name is looked up and
/// the first address of the home network counts, an IPv4 one before the others.
pub fn resolve(text: &str) -> (Host, Option<u16>) {
    if text.trim().is_empty() {
        return (Host::Here, None);
    }
    let Some((name, port)) = split(text) else { return (Host::Nowhere, None) };
    let mut found: Vec<IpAddr> = match name.parse() {
        Ok(address) => vec![address],
        Err(_) => (name, 0).to_socket_addrs().map(|all| all.map(|a| a.ip()).collect()).unwrap_or_default(),
    };
    found.retain(|address| home_network(*address));
    found.sort_by_key(|address| !address.is_ipv4());
    (found.first().map_or(Host::Nowhere, |address| Host::Other(*address)), port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_with_and_without_a_port() {
        assert_eq!(split(" 10.0.0.20 "), Some(("10.0.0.20", None)));
        assert_eq!(split("game-pc:2950"), Some(("game-pc", Some(2950))));
        assert_eq!(split("[fd00::5]:2942"), Some(("fd00::5", Some(2942))));
        assert_eq!(split("fd00::5"), Some(("fd00::5", None)));
        for bad in ["", "host:", "host:80", "host:abc", "a b", "http://host", "[fd00::5]x"] {
            assert_eq!(split(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn only_the_home_network_is_taken() {
        for good in ["127.0.0.1", "10.0.0.4", "172.16.9.1", "192.168.0.10", "169.254.3.3", "100.99.1.2", "fd00::5"] {
            assert!(matches!(resolve(good), (Host::Other(_), None)), "{good}");
        }
        for bad in ["8.8.8.8", "100.128.0.1", "172.32.0.1", "2001:db8::1", "::ffff:8.8.8.8", "not a name"] {
            assert_eq!(resolve(bad), (Host::Nowhere, None), "{bad}");
        }
        assert_eq!(resolve("  "), (Host::Here, None));
        assert_eq!(resolve("10.0.0.20:3000").1, Some(3000));
    }
}
