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

//! The Touch Portal plugin of VerseKit: game actions on tiles. Touch Portal starts it as `entry.tp` says; it connects
//! to `127.0.0.1:12136` and pairs. `--paket <folder>` writes the plugin folder and the installable file instead.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod actions;
mod bridge;
mod events;
mod icons;
mod live;
mod pack;
mod pages;
mod vk;
/// The symbols of the Stream Deck keys: those of the Stream Deck plugin, not a copy of them.
#[path = "../../versekit-streamdeck/src/render.rs"]
#[allow(dead_code)]
mod render;
/// The client of the interface of VerseKit: the one of the Stream Deck plugin, not a copy of it.
#[path = "../../versekit-streamdeck/src/verse.rs"]
#[allow(dead_code)]
mod verse;

use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use versekit_core::paths::{Host, Paths};

use crate::bridge::{Bridge, Message};

/// The port of Touch Portal for plugins (https://www.touch-portal.com/api/, `communication_setup_connection`).
const TOUCH_PORTAL_PORT: u16 = 12136;
/// How often VerseKit is asked while it answers; below its limit of silence for held keys.
const POLL: Duration = Duration::from_secs(1);
/// How often while it does not answer.
const POLL_AWAY: Duration = Duration::from_secs(2);
/// How long after the empty values of [`Bridge::refresh`] the values themselves are told.
const REFRESH_GAP: Duration = Duration::from_millis(250);
/// The most bytes of one line of Touch Portal.
const MAX_LINE: u64 = 256 * 1024;
/// How long the main loop has to end by itself after Touch Portal says to close (it lets go of held keys). Touch
/// Portal waits about a second and then ends the process by force.
const CLOSE_GRACE: Duration = Duration::from_millis(300);

/// Reads the messages of Touch Portal. `closing` is called once at `closePlugin` or the end of the connection, from
/// this thread: the main loop may just be waiting for an answer of VerseKit, longer than Touch Portal waits.
fn read_lines(stream: TcpStream, known: &HashSet<String>, out: &mpsc::Sender<Message>, closing: impl FnOnce()) {
    let mut reader = BufReader::new(stream);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.by_ref().take(MAX_LINE).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => match bridge::parse(&String::from_utf8_lossy(&line), known) {
                Some(Message::Close) => break,
                Some(message) => {
                    if out.send(message).is_err() {
                        return;
                    }
                }
                None => {}
            },
        }
    }
    let _ = out.send(Message::Close);
    closing();
}

fn run() -> std::io::Result<()> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, TOUCH_PORTAL_PORT));
    // Touch Portal starts the plugin itself; should its port not be open yet, a few more tries.
    let mut tries = 0;
    let mut link = loop {
        match TcpStream::connect_timeout(&address, Duration::from_secs(5)) {
            Ok(link) => break link,
            Err(error) if tries >= 30 => return Err(error),
            Err(_) => {
                tries += 1;
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    };
    let send = |link: &mut TcpStream, lines: Vec<serde_json::Value>| -> std::io::Result<()> {
        for value in lines {
            link.write_all(format!("{value}\n").as_bytes())?;
        }
        Ok(())
    };
    send(&mut link, vec![bridge::pair()])?;
    let known: HashSet<String> = actions::all().into_iter().map(|a| a.id).collect();
    let (tx, rx) = mpsc::channel();
    let reader = link.try_clone()?;
    let end = || {
        std::thread::sleep(CLOSE_GRACE);
        std::process::exit(0);
    };
    std::thread::Builder::new().name("tp-lesen".into()).spawn(move || read_lines(reader, &known, &tx, end))?;
    let mut verse = verse::Http::watched(Paths::new(Host::current()), || Paths::new(Host::current()))
        .named(versekit_core::streamdeck::PLUGIN_TOUCH_PORTAL);
    let mut bridge = Bridge::default();
    let mut next_poll = Instant::now();
    loop {
        let wake = bridge.due().map_or(next_poll, |due| due.min(next_poll));
        match rx.recv_timeout(wake.saturating_duration_since(Instant::now())) {
            Ok(Message::Close) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(Message::Info | Message::PageChange) => {
                send(&mut link, bridge.refresh())?;
                // The values follow a moment later: Touch Portal handles the lines one by one, not always in order.
                next_poll = Instant::now() + REFRESH_GAP;
            }
            Ok(Message::Search(query)) => send(&mut link, bridge.on_search(&query, &mut verse))?,
            Ok(message) => bridge.on_message(&message, &mut verse, Instant::now()),
            Err(RecvTimeoutError::Timeout) => {}
        }
        bridge.tick(&mut verse, Instant::now());
        if Instant::now() >= next_poll {
            let out = bridge.poll(&mut verse);
            next_poll = Instant::now() + if bridge.connected() { POLL } else { POLL_AWAY };
            if send(&mut link, out).is_err() {
                break;
            }
        }
    }
    bridge.release_all(&mut verse);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--paket") {
        let Some(target) = args.get(i + 1) else {
            eprintln!("--paket <Ordner>");
            std::process::exit(2);
        };
        let written = std::env::current_exe()
            .and_then(std::fs::read)
            .and_then(|program| pack::write(std::path::Path::new(target), program));
        match written {
            Ok(file) => println!("{}", file.display()),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    if run().is_err() {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn close_plugin_ends_the_program_even_while_the_main_loop_hangs() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
        let plugin = TcpStream::connect(listener.local_addr().expect("address")).expect("connect");
        let (mut touch_portal, _) = listener.accept().expect("accept");
        let (tx, rx) = mpsc::channel();
        let (ended, was_ended) = mpsc::channel();
        std::thread::spawn(move || read_lines(plugin, &HashSet::new(), &tx, move || ended.send(()).expect("told")));
        let close = serde_json::json!({"type": "closePlugin", "pluginId": pack::PLUGIN_ID});
        touch_portal.write_all(format!("{close}\n").as_bytes()).expect("write");
        // Nobody takes the messages yet, and the connection stays open: the ending is called all the same.
        was_ended.recv_timeout(Duration::from_secs(1)).expect("ended within the grace of Touch Portal");
        assert_eq!(rx.try_recv(), Ok(Message::Close));
        assert!(CLOSE_GRACE < Duration::from_secs(1));
    }
}
