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

//! The values beside the shard in the first line of the overlay and in the info bar: the frame rates, the server
//! frame time, the ping, the players and the shard, each with where it came from. The telemetry of the game comes
//! first; the reading of the picture ([`crate::fps_scan`]) fills only what the telemetry does not send, and the log
//! gives the shard where the telemetry names none. The game sends no count of players: those come from the picture
//! only.

use std::time::Instant;

use crate::fps_scan::{Players, Reading};
use crate::language::{Lang, t_in, tf_in};
use crate::shard::Show;
use crate::telemetry::State;
use crate::telemetry::catalog::Reading as Value;

/// Where a value came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The telemetry of the game.
    Telemetry,
    /// Read from the picture of the game.
    Scan,
    /// The `<Join PU>` line of the Game.log.
    Log,
}

impl Origin {
    fn text_key(self) -> &'static str {
        match self {
            Origin::Telemetry => "ov_quelle_telemetrie",
            Origin::Scan => "ov_quelle_scan",
            Origin::Log => "ov_quelle_log",
        }
    }

    /// The word for the start trail of the overlay.
    fn trail_word(self) -> &'static str {
        match self {
            Origin::Telemetry => "Telemetrie",
            Origin::Scan => "Scan",
            Origin::Log => "Log",
        }
    }
}

/// The values of the first line and the info bar, each with its origin; a value not sent or not read is `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rates {
    pub fps: Option<(f64, Origin)>,
    pub server: Option<(f64, Origin)>,
    /// The shortest and the longest time of a server frame in milliseconds (telemetry only).
    pub server_frame: Option<(f64, f64)>,
    /// The ping in milliseconds (telemetry only).
    pub ping: Option<f64>,
    pub players: Option<(Players, Origin)>,
    /// The whole name of the shard.
    pub shard: Option<(String, Origin)>,
}

impl Rates {
    /// What the telemetry sends at `now`.
    pub fn of_telemetry(state: &State, now: Instant) -> Rates {
        let number = |key: &str| match state.read_key(key, now) {
            Some(Value::Number(value)) if value.is_finite() => Some(value),
            Some(Value::Whole(value)) => Some(value as f64),
            _ => None,
        };
        let shard = match state.read_key("shard", now) {
            Some(Value::Text(name)) if !name.trim().is_empty() => Some((name, Origin::Telemetry)),
            _ => None,
        };
        Rates {
            fps: number("fps").map(|v| (v, Origin::Telemetry)),
            server: number("server_fps").map(|v| (v, Origin::Telemetry)),
            server_frame: number("server_bildzeit_min").zip(number("server_bildzeit_max")),
            ping: number("ping"),
            players: None,
            shard,
        }
    }

    /// What the reading of the picture gave.
    pub fn of_scan(reading: &Reading) -> Rates {
        Rates {
            fps: Some((reading.fps, Origin::Scan)),
            server: reading.server.map(|v| (v, Origin::Scan)),
            players: reading.players.map(|p| (p, Origin::Scan)),
            ..Rates::default()
        }
    }

    /// These values, with what they lack taken from `other`.
    pub fn or(self, other: Rates) -> Rates {
        Rates {
            fps: self.fps.or(other.fps),
            server: self.server.or(other.server),
            server_frame: self.server_frame.or(other.server_frame),
            ping: self.ping.or(other.ping),
            players: self.players.or(other.players),
            shard: self.shard.or(other.shard),
        }
    }

    /// Whether a part switched on in `show` lacks its value here, so that the picture of the game must be read for
    /// it: the own frame rate, the server frame rate, the players (never sent by the telemetry).
    pub fn needs_scan(&self, show: Show) -> bool {
        (show.own && self.fps.is_none()) || (show.server && self.server.is_none()) || show.players
    }

    /// One line for the start trail of the overlay: where each value shown comes from (`FPS Telemetrie · Spieler
    /// Scan`); `None` when nothing shows.
    pub fn trail(&self, show: Show) -> Option<String> {
        let mut parts = Vec::new();
        if show.own
            && let Some((_, origin)) = self.fps
        {
            parts.push(format!("FPS {}", origin.trail_word()));
        }
        if show.server
            && let Some((_, origin)) = self.server
        {
            parts.push(format!("Server-FPS {}", origin.trail_word()));
        }
        if show.server && self.ping.is_some() {
            parts.push("Ping Telemetrie".to_string());
        }
        if show.players
            && let Some((_, origin)) = self.players
        {
            parts.push(format!("Spieler {}", origin.trail_word()));
        }
        if let Some((_, origin)) = &self.shard {
            parts.push(format!("Shard {}", origin.trail_word()));
        }
        (!parts.is_empty()).then(|| format!("Infoleiste: {}", parts.join(" · ")))
    }

    /// The hint over these values: each value shown with where it came from, one per line, the server frame time and
    /// the whole name of the shard; `None` when nothing shows.
    pub fn hint(&self, show: Show, lang: Lang) -> Option<String> {
        let line = |text: String, origin: Origin| {
            tf_in(lang, "ov_quelle_zeile", &[("0", text.into()), ("1", t_in(lang, origin.text_key()).into())])
        };
        let mut lines = Vec::new();
        if show.own
            && let Some((fps, origin)) = self.fps
        {
            lines.push(line(fps_text(fps, lang), origin));
        }
        if show.server {
            if let Some((server, origin)) = self.server {
                lines.push(line(server_text(server, lang), origin));
            }
            if let Some((least, most)) = self.server_frame {
                let (least, most) = (crate::formats::fixed(lang, least, 1), crate::formats::fixed(lang, most, 1));
                let text = tf_in(lang, "ov_server_bildzeit", &[("0", least.into()), ("1", most.into())]);
                lines.push(line(text, Origin::Telemetry));
            }
            if let Some(ping) = self.ping {
                lines.push(line(ping_text(ping, lang), Origin::Telemetry));
            }
        }
        if show.players
            && let Some((players, origin)) = self.players
        {
            lines.push(line(players_text(players, lang), origin));
        }
        if let Some((name, origin)) = &self.shard {
            lines.push(line(tf_in(lang, "ov_shard", &[("0", name.clone().into())]), *origin));
        }
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

fn fps_text(fps: f64, lang: Lang) -> String {
    tf_in(lang, "ov_fps_allein", &[("0", format!("{fps:.0}").into())])
}

fn server_text(server: f64, lang: Lang) -> String {
    tf_in(lang, "ov_fps_server", &[("0", crate::formats::fixed(lang, server, 1).into())])
}

fn ping_text(ping: f64, lang: Lang) -> String {
    tf_in(lang, "ov_ping", &[("0", format!("{ping:.0}").into())])
}

fn players_text(players: Players, lang: Lang) -> String {
    let shard = i64::from(players.shard);
    match players.server {
        Some(server) => tf_in(lang, "ov_spieler", &[("0", shard.into()), ("1", i64::from(server).into())]),
        None => tf_in(lang, "ov_spieler_shard", &[("0", shard.into())]),
    }
}

/// The frame rates and the ping switched on as one part: `FPS 41 · Server-FPS 19,5 · Ping 38 ms`; the ping goes with
/// the server frame rate. `None` without one to show.
pub fn fps_part(rates: &Rates, show: Show, lang: Lang) -> Option<String> {
    let own = rates.fps.filter(|_| show.own).map(|(fps, _)| fps_text(fps, lang));
    let server = rates.server.filter(|_| show.server).map(|(server, _)| server_text(server, lang));
    let ping = rates.ping.filter(|_| show.server).map(|ping| ping_text(ping, lang));
    let parts: Vec<String> = own.into_iter().chain(server).chain(ping).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// The players as one part: `Shard 482 · Server 37`; `None` when they are off or not read.
pub fn players_part(rates: &Rates, show: Show, lang: Lang) -> Option<String> {
    rates.players.filter(|_| show.players).map(|(players, _)| players_text(players, lang))
}

#[cfg(test)]
mod tests;
