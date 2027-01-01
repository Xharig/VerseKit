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

//! Sample messages of the stream, shaped like the ones the game sends (on foot in a station, in the pilot seat of a
//! fighter in flight, a crash), so pages, overlay and tests work without the game. The balance and the ids are
//! made up.

use super::wire::Writer;

/// The balance of the samples.
pub const BALANCE: i64 = 1_250_000;

fn gauge(current: f32, most: f32) -> Writer {
    Writer::new().float(1, current).float(2, most)
}

fn vitals(health: f32, pulse: f32) -> Writer {
    vitals_with(health, 82.0, 64.0, pulse)
}

fn vitals_with(health: f32, hunger: f32, thirst: f32, pulse: f32) -> Writer {
    let health = if health > 0.0 { gauge(health, 100.0) } else { Writer::new().float(2, 100.0) };
    Writer::new()
        .message(1, health)
        .message(2, gauge(1.0, 1.0))
        .message(3, gauge(hunger, 100.0))
        .message(4, gauge(thirst, 100.0))
        .message(5, gauge(36.5, 100.0))
        .float(7, pulse)
        .float(8, 1.0014)
        .float(9, 1.0)
}

fn actor(locomotion: i64, seat: &str, pulse: f32, health: f32) -> Writer {
    actor_with(locomotion, seat, vitals(health, pulse))
}

fn actor_with(locomotion: i64, seat: &str, vitals: Writer) -> Writer {
    let mut state = Writer::new().int(1, locomotion);
    if !seat.is_empty() {
        state = state.text(3, seat);
    }
    state = state.int(4, BALANCE);
    Writer::new().message(1, vitals).message(2, state).message(3, Writer::new().float(1, 21.0).flag(3, true))
}

/// On foot in a station.
pub fn on_foot() -> Vec<Vec<u8>> {
    vec![Writer::new().message(6, actor(1, "", 61.0, 100.0)).finish()]
}

/// On foot with the given health, hunger and thirst, each in per cent of its gauge (a health of 0 is the dead
/// player).
pub fn on_foot_with(health: f32, hunger: f32, thirst: f32) -> Vec<Vec<u8>> {
    vec![Writer::new().message(6, actor_with(1, "", vitals_with(health, hunger, thirst, 61.0))).finish()]
}

fn availability(enabled: bool, active: bool) -> Writer {
    Writer::new().flag(1, enabled).flag(2, active)
}

/// The ship of the samples; `of_5_0` adds what LIVE 4.10.3 does not send: shields, health and master mode, and the
/// quantum fuel (LIVE sends 0 for a full tank).
fn vehicle(of_5_0: bool) -> Writer {
    let annunciators = Writer::new()
        .int(1, 1)
        .int(2, 4)
        .int(3, 1)
        .int(4, 1)
        .int(5, 2)
        .int(6, 2)
        .int(7, 1)
        .int(8, 1)
        .int(9, 1)
        .int(10, 1);
    let flight_state = Writer::new().int(2, 3).int(3, 3);
    let settings = Writer::new()
        .message(2, availability(true, true))
        .message(3, availability(true, true))
        .message(7, availability(true, true))
        .message(8, availability(false, false))
        .message(9, availability(false, false))
        .message(10, availability(true, true))
        .message(11, availability(true, true))
        .flag(12, true)
        .flag(13, true)
        .flag(14, true)
        .flag(15, true)
        .message(16, availability(true, true))
        .message(18, availability(true, true));
    let quantum = if of_5_0 { 0.85 } else { 0.0 };
    let instruments = Writer::new()
        .float(1, 122.6)
        .float(2, 0.9992)
        .float(3, quantum)
        .message(4, gauge(6.37, 7.13))
        .message(5, Writer::new().flag(1, true).float(2, 0.036).float(3, 1.0))
        .float(6, f32::MAX)
        .float(7, f32::MAX)
        .float(9, 0.0)
        .float(10, 332.1);
    let flight = Writer::new().message(1, flight_state).message(2, settings).message(3, instruments);
    let power = Writer::new()
        .flag(1, true)
        .flag(2, true)
        .flag(3, true)
        // The coolers are switched off, their lamp is out.
        .flag(4, false)
        .flag(5, true)
        .flag(7, true)
        .flag(8, true)
        .flag(9, true);
    let mut state = Writer::new()
        .text(1, "ANVL_Lightning_F8C_100000000001")
        .text(2, "ANVL_Lightning_F8C")
        .int(4, 1)
        .message(7, annunciators)
        .message(8, flight)
        .message(9, power);
    if of_5_0 {
        state = state
            .message(13, quantum_travel())
            .message(10, Writer::new().float(1, 1.0).packed_floats(2, &[1.0, 1.0, 1.0, 1.0]))
            .float(11, 0.98)
            .message(12, Writer::new().int(1, 2).flag(2, true));
    }
    Writer::new().message(2, state)
}

fn weapons() -> Writer {
    let weapon = |name: &str| Writer::new().text(1, name).flag(2, true).flag(3, true).flag(4, true);
    Writer::new()
        .message(1, Writer::new().flag(2, true).flag(3, true).flag(4, true).flag(8, true))
        .message(4, weapon("KLWE_LaserRepeater_S3_100000000002"))
        .message(4, weapon("KLWE_LaserRepeater_S3_100000000003"))
        .message(4, weapon("GATS_BallisticCannon_S3_100000000004"))
        .message(4, weapon("GATS_BallisticCannon_S3_100000000005"))
        .message(5, Writer::new().int(1, 1).int(2, 48))
        .message(5, Writer::new().int(1, 2).int(2, 5))
}

/// The unix milliseconds the sample contract ends at: far enough ahead that its time never runs out in a test.
pub const CONTRACT_END: i64 = 4_102_444_800_000;

fn place(id: &str, name: &str) -> Writer {
    Writer::new().text(1, id).text(2, name)
}

/// What 5.0 adds to `ActorState`: the mode of the seat, the place, the tracked contract, the CrimeStat and the name.
fn actor_of_5_0() -> Writer {
    let location = Writer::new()
        .message(1, place("stanton", "Stanton"))
        .message(1, place("hurston", "Hurston"))
        .message(1, place("lorville", "Lorville"))
        .message(2, place("hurston_dynamics", "Hurston Dynamics"))
        .flag(3, true);
    let details = Writer::new()
        .text(1, "contract-1")
        .text(2, "Cargo run")
        .text(3, "Covalex")
        .message(4, Writer::new().text(1, "Deliver the boxes"))
        .int(5, 2)
        .int(6, 5)
        .int(7, CONTRACT_END);
    Writer::new()
        .int(5, 2)
        .message(6, location)
        .message(7, Writer::new().int(1, 3).message(2, details))
        .int(8, 1)
        .text(9, "Pilot_Example")
}

/// The quantum travel of 5.0 on the way.
fn quantum_travel() -> Writer {
    let mut distance = Vec::new();
    distance.push((6u8 << 3) | 1);
    distance.extend_from_slice(&12_500_000.0_f64.to_bits().to_le_bytes());
    Writer::new()
        .int(1, 4)
        .float(2, 1.0)
        .float(3, 0.5)
        .message(4, place("crusader", "Crusader"))
        .float(5, 95.0)
        .raw(&distance)
}

/// The game group of 5.0 with its numbers of performance and network.
fn game_frame() -> Writer {
    let vram = Writer::new().int(1, 7_800).int(2, 12_000);
    let network = Writer::new().float(1, 38.5).float(2, 0.4).int(3, 480_000).int(4, 96_000);
    let server = Writer::new().float(1, 28.0).float(2, 30.0).float(3, 90.0).int(4, 2);
    let debug = Writer::new()
        .float(1, 61.0)
        .float(2, 16.4)
        .float(3, 9.1)
        .float(4, 7.2)
        .float(5, 12.3)
        .message(6, vram)
        .message(7, network)
        .message(8, server)
        .text(10, "ptu_use1b_13459838_010");
    Writer::new().int(1, 3).flag(2, false).text(3, "SC_Default").message(5, debug)
}

/// In the pilot seat of a fighter, in flight, as the PTU of 5.0 sends it.
pub fn flying() -> Vec<Vec<u8>> {
    flying_as(true)
}

/// [`flying`] as LIVE 4.10.3 sends it: without shields, health and master mode of the ship, the quantum fuel 0.
pub fn flying_live() -> Vec<Vec<u8>> {
    flying_as(false)
}

fn flying_as(of_5_0: bool) -> Vec<Vec<u8>> {
    let seat = "ANVL_Lightning_F8_SCItem_Seat_Pilot_100000000006";
    let mut message = Writer::new();
    if of_5_0 {
        message = message.message(1, Writer::new().int(1, 1).int(2, 1_790_000_000_000));
    }
    message = message.message(3, vehicle(of_5_0)).message(4, weapons());
    let mut who = actor(3, seat, 92.0, 100.0);
    if of_5_0 {
        // A second `state` message of the actor: protobuf puts the fields of both together.
        let state = Writer::new().int(1, 3).text(3, seat).int(4, BALANCE).append(actor_of_5_0());
        who = Writer::new()
            .message(1, vitals(100.0, 92.0))
            .message(2, state)
            .message(3, Writer::new().float(1, 21.0).flag(3, true));
    }
    message = message.message(6, who);
    if of_5_0 {
        message = message.message(9, game_frame());
    }
    vec![message.finish()]
}

/// Seated with `crew_role` set (2 gunner) in a vehicle of `kind` (`VehicleState.type`: 1 ship, 2 ground vehicle), or
/// in no vehicle with `kind` 0. Made up from the fields of `telemetry.proto`: the game was not seen sending these.
pub fn seated(crew_role: i64, kind: i64) -> Vec<Vec<u8>> {
    seated_in("SEAT_100000000007", crew_role, kind)
}

/// [`seated`] in the seat named `seat`. In LIVE 4.10.3 the Constellation Mk V gave its pilot and copilot seats the
/// role 1 (pilot) and its remote turret seats (`…_Gunner_SeatDashboard_…`) the role 3 (crew), never 2.
pub fn seated_in(seat: &str, crew_role: i64, kind: i64) -> Vec<Vec<u8>> {
    let state = Writer::new().int(1, 3).int(2, crew_role).text(3, seat).int(4, BALANCE);
    let actor = Writer::new().message(1, vitals(100.0, 70.0)).message(2, state);
    let mut message = Writer::new();
    if kind > 0 {
        let vehicle = Writer::new().text(1, "VEHICLE_100000000008").text(2, "VEHICLE").int(4, kind).float(11, 1.0);
        message = message.message(3, Writer::new().message(2, vehicle));
    }
    vec![message.message(6, actor).finish()]
}

/// A crash: the seat is left, the player dies and is downed, all in one message.
pub fn crash() -> Vec<Vec<u8>> {
    let event = |kind: i64| Writer::new().int(1, kind);
    let events = Writer::new().message(1, event(4)).message(1, event(2)).message(1, event(6));
    vec![Writer::new().message(5, events).message(6, actor(1, "", 140.0, 0.0)).finish()]
}

/// The bytes the game sends for these messages on the stream: each one with its gRPC prefix.
pub fn grpc_data(messages: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    for message in messages {
        out.push(0);
        out.extend_from_slice(&(message.len() as u32).to_be_bytes());
        out.extend_from_slice(message);
    }
    out
}
