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

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use super::super::passphrase::Passphrase;
use super::*;
use crate::language::{Lang, text_in};

/// Names of the official list of triggerable actions (`actions.toml` of the Stream Deck plugin of the publisher of
/// the game, read on 2026-12-18), the ones VerseKit is concerned with, and the ones it must never send.
const OFFICIAL: [&str; 26] = [
    "v_lights",
    "v_lights_on",
    "v_lights_off",
    "v_open_all_doors",
    "v_close_all_doors",
    "v_toggle_all_doors",
    "v_lock_all_doors",
    "v_unlock_all_doors",
    "v_toggle_all_doorlocks",
    "v_lock_all_ports",
    "v_atc_request",
    "v_atc_loading_area_request",
    "v_toggle_landing_system",
    "v_deploy_landing_system",
    "v_retract_landing_system",
    "v_toggle_docking_request",
    "v_flightready",
    "v_eject",
    "v_emergency_exit",
    "visor_wipe",
    "toggleEquipHelmet",
    "toggle_flashlight",
    "mobiglas",
    "emote_wave",
    "v_weapon_gimbals_state_set_locked",
    "pc_pit_inventory",
];

fn secret() -> Passphrase {
    Passphrase::new("open-sesame").expect("takes it")
}

fn key(with_passphrase: bool) -> Key {
    Key { passphrase: with_passphrase.then(secret), ..Key::default() }
}

#[test]
fn the_list_of_versekit_holds_only_what_it_needs_and_never_a_forbidden_name() {
    let names: std::collections::HashSet<&str> = GameAction::ALL.iter().map(|a| a.name()).collect();
    assert_eq!(names.len(), GameAction::ALL.len(), "no name twice");
    for action in GameAction::ALL {
        assert!(!forbidden(action.name()), "{action:?}");
        assert_eq!(GameAction::of_name(action.name()), Some(action));
        assert!(OFFICIAL.contains(&action.name()), "{action:?} is a name of the official list");
        assert!(trigger_request(action.name(), None).is_some(), "{action:?}");
    }
    for name in HELD {
        assert!(!forbidden(name), "{name}: sent after the key was held");
        assert_eq!(GameAction::of_name(name), None, "{name}");
    }
    // The wish: lights, doors, landing request and landing gear are all there; the visor is not an action of VerseKit.
    for wanted in ["v_lights", "v_open_all_doors", "v_lock_all_doors", "v_atc_request", "v_toggle_landing_system"] {
        assert!(GameAction::of_name(wanted).is_some(), "{wanted}");
    }
    assert_eq!(GameAction::of_name("visor_wipe"), None);
}

#[test]
fn the_names_stand_exactly_as_the_game_writes_them_also_in_upper_and_lower_case() {
    assert_eq!(GameAction::of_name("V_LIGHTS"), None);
    assert_eq!(GameAction::of_name("v_Lights"), None);
    assert_eq!(trigger_request("V_LIGHTS", None), None);
    // A name of the game with capitals stays as it is where it is read, and a list in other case takes nothing.
    assert_eq!(read_list(&list_message(&["toggleEquipHelmet", "v_lights"])), ["toggleEquipHelmet", "v_lights"]);
    assert!(!Listing::On(vec!["V_LIGHTS".into()]).takes(GameAction::Lights));
    assert!(Listing::On(vec!["toggleEquipHelmet".into(), "v_lights".into()]).takes(GameAction::Lights));
}

#[test]
fn any_firing_and_names_not_written_as_the_game_writes_them_can_never_be_sent() {
    for name in [
        "V_SELF_DESTRUCT",
        "v_fire_weapon_group_1",
        "v_weapon_launch_missile",
        "v_attack1",
        "",
        "v_lights ",
        "vehicle_general.v_lights",
        "toggleequiphelmeT",
    ] {
        assert_eq!(trigger_request(name, None), None, "{name}");
        assert_eq!(trigger_request(name, Some(500)), None, "{name}");
    }
    // What the game lists and the Stream Deck holds a key for goes out: the plugin sends it after the hold.
    for name in ["v_self_destruct", "v_eject", "v_emergency_exit", "mobiglas", "visor_wipe", "v_power_toggle_weapons"] {
        assert!(trigger_request(name, None).is_some(), "{name}");
    }
    // Whatever the game lists: every name that is no firing counts as taken by name; firing never does.
    let listing =
        Listing::On(OFFICIAL.iter().map(|n| n.to_string()).chain(["v_fire_weapon_group_1".to_string()]).collect());
    assert!(listing.takes_name("v_power_toggle_weapons") || !OFFICIAL.contains(&"v_power_toggle_weapons"));
    assert!(listing.takes_name("v_lights"));
    assert!(!listing.takes_name("v_fire_weapon_group_1"));
    assert!(!listing.takes_name("v_not_listed"));
    assert!(!listing.names().iter().any(|n| forbidden(n)));
    let taken: Vec<&str> = listing.taken().iter().map(|a| a.name()).collect();
    assert_eq!(taken.len(), GameAction::ALL.len());
}

#[test]
fn the_request_carries_the_name_and_a_hold_only_when_asked() {
    let plain = trigger_request("v_lights", None).expect("request");
    assert_eq!(plain, Writer::new().text(1, "v_lights").finish());
    let held = trigger_request("v_lights", Some(300)).expect("request");
    let fields = wire::fields(&held).expect("message");
    assert_eq!(wire::last(&fields, 1), Some(Raw::Bytes(b"v_lights")));
    assert_eq!(wire::last(&fields, 2), Some(Raw::Varint(300)));
}

#[test]
fn every_status_and_every_way_a_call_can_end_has_its_words_in_both_languages() {
    let statuses = [
        (0, Status::Other(0)),
        (1, Status::Ok),
        (2, Status::UnknownAction),
        (3, Status::MapInactive),
        (4, Status::RateLimited),
        (5, Status::Failed),
        (6, Status::HoldNotAllowed),
        (7, Status::Filtered),
        (9, Status::Other(9)),
    ];
    let mut keys: Vec<&str> = Vec::new();
    for (code, status) in statuses {
        assert_eq!(Status::of_code(code), status);
        keys.push(status.text_key());
    }
    let failures = [
        Failure::Unauthenticated { had_key: false },
        Failure::Unauthenticated { had_key: true },
        Failure::Busy,
        Failure::NoGameKey,
        Failure::NotEnabled,
        Failure::Error(3),
        Failure::NoAnswer,
    ];
    keys.extend(failures.iter().map(|failure| failure.text_key()));
    keys.extend([Fired::Done, Fired::NoServer].iter().map(Fired::text_key));
    keys.extend([Listing::NoServer, Listing::Off, Listing::On(Vec::new())].iter().map(Listing::text_key));
    // Every word has its short form for a key of the Stream Deck, and a key tells the way (via the game).
    let short: Vec<String> = keys.iter().map(|key| short_key(key)).filter(|key| key != "s_sp_aktionen_an").collect();
    for lang in [Lang::De, Lang::En] {
        for key in keys.iter().copied().chain(short.iter().map(String::as_str)).chain(["sd_ga_ueber_spiel"]) {
            assert!(text_in(lang, key).is_some_and(|t| !t.is_empty()), "{lang:?} {key}");
        }
    }
    // The ways of one kind do not share words: a refusal is not told like silence or like "off in the game".
    let mut unique: Vec<&str> = failures.iter().map(|failure| failure.text_key()).collect();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), failures.len(), "every way has words of its own");
    assert_ne!(Failure::NoAnswer.text_key(), Failure::NotEnabled.text_key());
}

#[test]
fn where_the_actions_are_off_the_words_name_the_way_through_the_menu_of_the_game_in_both_languages() {
    let de = text_in(Lang::De, Failure::NotEnabled.text_key()).expect("german");
    let en = text_in(Lang::En, Failure::NotEnabled.text_key()).expect("english");
    for (text, words) in [
        (de, ["Esc", "Optionen", "Spieltelemetrie-Aktionen", "Game Telemetry Actions"]),
        (en, ["Esc", "Options", "Game Telemetry Actions", "Comms, FOIP, VR & Head Tracking"]),
    ] {
        for word in words {
            assert!(text.contains(word), "{word} in {text}");
        }
    }
}

#[test]
fn a_status_of_grpc_is_told_apart_from_no_answer() {
    assert_eq!(Failure::of(Some(16), false), Failure::Unauthenticated { had_key: false });
    assert_eq!(Failure::of(Some(16), true), Failure::Unauthenticated { had_key: true });
    assert_eq!(Failure::of(Some(8), true), Failure::Busy);
    assert_eq!(Failure::of(Some(14), true), Failure::NoGameKey);
    for code in [7, 9, 12] {
        assert_eq!(Failure::of(Some(code), true), Failure::NotEnabled, "{code}");
    }
    assert_eq!(Failure::of(Some(5), true), Failure::Error(5));
    assert_eq!(Failure::of(Some(13), true), Failure::Error(13));
    // Silence is not "off in the game".
    assert_eq!(Failure::of(None, true), Failure::NoAnswer);
    assert_eq!(Failure::of(Some(0), true), Failure::NoAnswer);
}

#[test]
fn what_the_game_usually_lists_stays_direct_while_it_has_not_said_and_push_to_talk_stays_a_key() {
    let probe = Probe::at(SocketAddr::from(([127, 0, 0, 1], 9)), Key::default, || false);
    let names = probe.direct_names();
    for name in ["v_lights", "v_toggle_landing_system", "v_ifcs_toggle_esp", "v_atc_request"] {
        assert!(names.iter().any(|n| n == name), "{name}");
    }
    for name in HELD_DOWN {
        assert!(!names.iter().any(|n| n == name), "{name}");
    }
    assert!(names.iter().all(|n| !forbidden(n)));
}

/// The actions of the plugin of the game maker: each goes over the game, also the staggered fire (a setting of the
/// weapons, no shot) and whatever the list of the game leaves out. Only push to talk stays a key: the plugin of the
/// game maker sends it when the key comes up, which opens the microphone after the words.
#[test]
fn every_action_of_the_plugin_of_the_game_maker_goes_over_the_game() {
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../streamdeck-plugin/stardeck-aktionen.json")).expect("list");
    let probe = Probe::at(SocketAddr::from(([127, 0, 0, 1], 9)), Key::default, || false);
    let direct = probe.direct_names();
    let listed = reference["aktionen"].as_object().expect("actions");
    assert!(listed.len() > 100);
    for name in listed.keys() {
        if HELD_DOWN.contains(&name.as_str()) {
            continue;
        }
        assert!(!forbidden(name), "{name}");
        assert!(direct.iter().any(|n| n == name), "{name} must go over the game");
        assert!(trigger_request(name, None).is_some(), "{name}");
    }
    for name in NOT_FIRING {
        assert!(direct.iter().any(|n| n == name), "{name}");
    }
    assert!(forbidden("v_weapon_fire_group_1"), "firing stays blocked");
    for name in HOLDABLE {
        assert!(direct.iter().any(|n| n == name), "{name}");
    }
}

#[test]
fn what_came_of_a_press_is_logged_with_the_name_of_the_game() {
    assert_eq!(Fired::Done.log_word(), "OK");
    for (status, word) in [
        (Status::UnknownAction, "UNKNOWN_ACTION"),
        (Status::MapInactive, "MAP_INACTIVE"),
        (Status::RateLimited, "RATE_LIMITED"),
        (Status::Failed, "FAILED"),
        (Status::HoldNotAllowed, "HOLD_NOT_ALLOWED"),
        (Status::Filtered, "FILTERED"),
    ] {
        assert_eq!(Fired::Refused(status, String::new()).log_word(), word);
    }
    assert_eq!(Fired::Refused(Status::Other(9), "new".into()).log_word(), "OTHER 9 new");
    assert_eq!(Fired::NoServer.log_word(), "NO_SERVER");
}

/// A server of the telemetry on this computer that takes one call, keeps what came and answers with `answer`.
fn server(answer: Vec<u8>) -> (SocketAddr, std::thread::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    let handle = std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().expect("accept");
        peer.set_read_timeout(Some(Duration::from_millis(150))).expect("timeout");
        let mut came = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match peer.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => came.extend_from_slice(&chunk[..n]),
                Err(_) if !came.is_empty() => break,
                Err(_) => {}
            }
        }
        let _ = peer.write_all(&answer);
        let _ = peer.flush();
        let _ = std::io::copy(&mut peer, &mut std::io::sink());
        came
    });
    (address, handle)
}

/// An answer of the server with one message and the trailers of a good end.
fn answer(message: &[u8]) -> Vec<u8> {
    let mut out = http2::frame(4, 0, 0, &[]);
    out.extend(http2::frame(1, 0x4, 1, &[0x88]));
    let mut data = vec![0u8];
    data.extend_from_slice(&(message.len() as u32).to_be_bytes());
    data.extend_from_slice(message);
    out.extend(http2::frame(0, 0, 1, &data));
    out.extend(http2::frame(1, 0x5, 1, &[0x88]));
    out
}

/// An answer without a message that ends with the status of gRPC `status` (the "trailers only" of a call that fails),
/// its value as plain text.
fn error_answer(status: u32) -> Vec<u8> {
    let digits = status.to_string();
    let mut block = vec![0x88, 0x00, 11];
    block.extend_from_slice(b"grpc-status");
    block.push(digits.len() as u8);
    block.extend_from_slice(digits.as_bytes());
    let mut out = http2::frame(4, 0, 0, &[]);
    out.extend(http2::frame(1, 0x5, 1, &block));
    out
}

/// An answer that ends at once without any status.
fn silent_answer() -> Vec<u8> {
    let mut out = http2::frame(4, 0, 0, &[]);
    out.extend(http2::frame(1, 0x5, 1, &[0x88]));
    out
}

fn has(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn press() -> Press {
    Press::by_player()
}

#[test]
fn a_trigger_goes_to_its_method_with_the_name_and_the_passphrase_and_the_answer_is_read() {
    for (code, wanted) in [
        (1, Fired::Done),
        (3, Fired::Refused(Status::MapInactive, "not seated".into())),
        (4, Fired::Refused(Status::RateLimited, "not seated".into())),
        (6, Fired::Refused(Status::HoldNotAllowed, "not seated".into())),
        (7, Fired::Refused(Status::Filtered, "not seated".into())),
    ] {
        let response = Writer::new().int(1, code).text(2, "not seated").finish();
        let (address, came) = server(answer(&response));
        let fired = fire_at(address, &key(true), GameAction::Lights, press());
        let came = came.join().expect("server");
        assert_eq!(fired, wanted, "{code}");
        assert!(has(&came, http2::TRIGGER_PATH.as_bytes()));
        assert!(has(&came, &trigger_request("v_lights", None).expect("request")));
        assert!(has(&came, b"authorization"), "the header of the passphrase");
        assert!(has(&came, b"Bearer open-sesame"), "the passphrase with its word");
        assert!(!has(&came, http2::STREAM_PATH.as_bytes()) && !has(&came, b"self_destruct") && !has(&came, b"eject"));
    }
}

#[test]
fn every_answer_of_grpc_ends_in_its_own_word_and_silence_is_not_off() {
    let cases = [
        (error_answer(16), true, Fired::Failed(Failure::Unauthenticated { had_key: true })),
        (error_answer(16), false, Fired::Failed(Failure::Unauthenticated { had_key: false })),
        (error_answer(8), true, Fired::Failed(Failure::Busy)),
        (error_answer(14), true, Fired::Failed(Failure::NoGameKey)),
        (error_answer(7), true, Fired::Failed(Failure::NotEnabled)),
        (error_answer(9), true, Fired::Failed(Failure::NotEnabled)),
        (error_answer(12), true, Fired::Failed(Failure::NotEnabled)),
        (error_answer(13), true, Fired::Failed(Failure::Error(13))),
        (silent_answer(), true, Fired::Failed(Failure::NoAnswer)),
    ];
    for (reply, with_passphrase, wanted) in cases {
        let (address, came) = server(reply);
        assert_eq!(fire_at(address, &key(with_passphrase), GameAction::Lights, press()), wanted);
        came.join().expect("server");
    }
    // The same for the question what the game lets trigger.
    let (address, came) = server(error_answer(12));
    assert_eq!(list_at(address, &key(true)), Listing::Failed(Failure::NotEnabled));
    came.join().expect("server");
    let (address, came) = server(silent_answer());
    assert_eq!(list_at(address, &key(true)), Listing::Failed(Failure::NoAnswer));
    came.join().expect("server");
}

#[test]
fn a_call_that_names_its_status_in_the_huffman_code_is_read_too() {
    // "grpc-status" coded (8 bytes) and the numbers 7, 12 and 14 coded.
    for (value, wanted) in [(vec![0x77], 7), (vec![0x08, 0xBF], 12), (vec![0x0B, 0x5F], 14)] {
        let mut block = vec![0x88, 0x40, 0x88, 0x9a, 0xca, 0xc8, 0xb2, 0x12, 0x34, 0xda, 0x8f];
        block.push(0x80 | value.len() as u8);
        block.extend(&value);
        let mut reply = http2::frame(4, 0, 0, &[]);
        reply.extend(http2::frame(1, 0x5, 1, &block));
        let (address, came) = server(reply);
        let fired = fire_at(address, &key(true), GameAction::Lights, press());
        came.join().expect("server");
        assert_eq!(fired, Fired::Failed(Failure::of(Some(wanted), true)), "{wanted}");
    }
}

#[test]
fn no_server_is_no_server_and_never_another_computer() {
    // A port nobody listens on (not one just given back, which another test may take for its server).
    let free: SocketAddr = "127.0.0.1:1".parse().expect("address");
    assert_eq!(fire_at(free, &key(true), GameAction::Lights, press()), Fired::NoServer);
    assert_eq!(list_at(free, &key(true)), Listing::NoServer);
    // Never another computer, not even asked.
    let elsewhere: SocketAddr = "192.0.2.1:2942".parse().expect("address");
    let started = Instant::now();
    assert_eq!(fire_at(elsewhere, &key(true), GameAction::Lights, press()), Fired::NoServer);
    assert!(started.elapsed() < Duration::from_millis(100), "no connection was tried");
}

fn list_message(names: &[&str]) -> Vec<u8> {
    let mut writer = Writer::new();
    for name in names {
        writer = writer.message(1, Writer::new().text(1, name).text(2, "spaceship_general").flag(3, false));
    }
    writer.finish()
}

#[test]
fn the_list_of_the_game_is_read_and_an_empty_list_counts_as_off() {
    let (address, came) = server(answer(&list_message(&OFFICIAL)));
    let listing = list_at(address, &key(true));
    let came = came.join().expect("server");
    assert!(has(&came, http2::LIST_PATH.as_bytes()));
    assert!(has(&came, b"Bearer open-sesame"), "the list is asked with the passphrase too");
    assert!(!has(&came, http2::TRIGGER_PATH.as_bytes()), "asking triggers nothing");
    assert_eq!(listing, Listing::On(OFFICIAL.iter().map(|n| n.to_string()).collect()));
    assert!(listing.takes(GameAction::AtcRequest));
    let (address, came) = server(answer(&list_message(&[])));
    assert_eq!(list_at(address, &key(true)), Listing::Off);
    came.join().expect("server");
    let only_lights = Listing::On(vec!["v_lights".into()]);
    assert!(only_lights.takes(GameAction::Lights) && !only_lights.takes(GameAction::LockAllDoors));
}

#[test]
fn the_client_calls_no_path_but_its_three_and_sends_the_passphrase_with_each() {
    let mut link = std::io::Cursor::new(Vec::new());
    let refused = http2::call_method(
        &mut link,
        "127.0.0.1:2942",
        "/sc.game.editor.vqlengine.v1.VqlEngineService/Query",
        &[],
        Some(&secret()),
        &|| true,
    );
    assert!(refused.is_err());
    assert!(link.get_ref().is_empty(), "nothing was written");
    for path in http2::METHODS {
        let mut link = std::io::Cursor::new(Vec::new());
        let _ = http2::call_method(&mut link, "127.0.0.1:2942", path, &[], Some(&secret()), &|| true);
        assert!(has(link.get_ref(), b"Bearer open-sesame"), "{path}");
    }
}

#[test]
fn the_probe_asks_in_the_background_and_holds_the_actions_off_after_the_game_said_they_are_off() {
    let (address, came) = server(answer(&list_message(&["v_lights", "v_eject"])));
    let probe = Probe::at(address, || key(true), || true);
    let until = Instant::now() + Duration::from_secs(10);
    while probe.listing() == Listing::NoServer && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    came.join().expect("server");
    assert!(probe.takes(GameAction::Lights));
    assert_eq!(probe.listing().taken(), [GameAction::Lights], "ejecting is not an action of VerseKit");
    // The game listed it, but says now that the actions are off: off for a while.
    let (other, came) = server(error_answer(12));
    let refusing = Probe { address: other, ..probe.clone() };
    assert_eq!(refusing.fire(GameAction::Lights, press()), Fired::Failed(Failure::NotEnabled));
    came.join().expect("server");
    assert_eq!(probe.listing(), Listing::Off, "the same store");
    // Turned off in VerseKit: nothing is asked, nothing is sent.
    let quiet = Probe::at(address, || key(true), || false);
    assert_eq!(quiet.listing(), Listing::NoServer);
    assert_eq!(quiet.fire(GameAction::Lights, press()), Fired::NoServer);
}

#[test]
fn looking_at_the_list_triggers_nothing_however_often_it_is_asked() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    let triggers = Arc::new(AtomicUsize::new(0));
    let (counted, stop) = (Arc::clone(&triggers), Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let halt = Arc::clone(&stop);
    listener.set_nonblocking(true).expect("nonblocking");
    let thread = std::thread::spawn(move || {
        while !halt.load(Ordering::Relaxed) {
            let Ok((mut peer, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            peer.set_nonblocking(false).expect("blocking");
            peer.set_read_timeout(Some(Duration::from_millis(100))).expect("timeout");
            let mut came = Vec::new();
            let mut chunk = [0u8; 4096];
            while let Ok(n) = peer.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                came.extend_from_slice(&chunk[..n]);
            }
            if has(&came, http2::TRIGGER_PATH.as_bytes()) {
                counted.fetch_add(1, Ordering::SeqCst);
            }
            let _ = peer.write_all(&answer(&list_message(&["v_lights"])));
        }
    });
    let probe = Probe::at(address, || key(true), || true);
    let until = Instant::now() + Duration::from_millis(600);
    while Instant::now() < until {
        let _ = probe.listing();
        let _ = probe.takes(GameAction::Lights);
        std::thread::sleep(Duration::from_millis(10));
    }
    stop.store(true, Ordering::Relaxed);
    thread.join().expect("server");
    assert_eq!(triggers.load(Ordering::SeqCst), 0, "no trigger without a press");
}

/// Every `.rs` file below `folder` whose path (with `/`) is relative to `base`.
fn sources(base: &Path, folder: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(base, &path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let relative = path.strip_prefix(base).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            out.push((relative, path));
        }
    }
}

/// The `.rs` files of every crate (sources, examples, tests) that hold `needle`.
fn files_with(needle: &str) -> Vec<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("crates folder");
    let mut all = Vec::new();
    for entry in std::fs::read_dir(crates).expect("crates").flatten() {
        for part in ["src", "examples", "tests", "benches"] {
            sources(crates, &entry.path().join(part), &mut all);
        }
    }
    let mut found: Vec<String> = all
        .into_iter()
        .filter(|(_, path)| std::fs::read_to_string(path).is_ok_and(|text| text.contains(needle)))
        .map(|(relative, _)| relative)
        .collect();
    found.sort();
    found
}

#[test]
fn only_the_handling_of_a_press_of_the_player_makes_a_press_and_nothing_else_reaches_the_actions() {
    // The licence of the game lets an action out only on the press of the player: the one place that makes the proof
    // of a press is where a key of the Stream Deck is handled: in VerseKit, and in the plugin while VerseKit does not
    // answer. The anti-AFK, the readings and every timer have none.
    let maker = concat!("Press::", "by_player");
    assert_eq!(
        files_with(maker),
        [
            "versekit-core/src/telemetry/action/tests.rs",
            "versekit-overlay/src/streamdeck_host.rs",
            "versekit-streamdeck/src/own.rs",
        ],
        "a new place that makes a Press must be decided on, not slipped in"
    );
    let constructor = concat!("Press(", "())");
    assert_eq!(files_with(constructor), ["versekit-core/src/telemetry/action.rs"]);
    // The module of the actions is used by the deck host, the plugin (for words) and the page of settings (a look).
    let users = files_with(concat!("telemetry::", "action"));
    for file in &users {
        assert!(
            [
                "versekit-core/src/telemetry/action/tests.rs",
                "versekit-overlay/src/streamdeck_host.rs",
                "versekit-streamdeck/src/plugin.rs",
                "versekit-streamdeck/src/own.rs",
                "versekit-streamdeck/src/plugin/tests.rs",
                "versekit-ui/src/game_texts_page.rs",
            ]
            .contains(&file.as_str()),
            "{file} must not reach the game actions"
        );
    }
    assert!(!users.iter().any(|file| file.contains("anti_afk")), "the anti-AFK never triggers an action");
}
