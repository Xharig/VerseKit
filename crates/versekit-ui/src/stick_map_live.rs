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

//! What the player presses on a stick while the tab of the stick map is open: the control lights up in the map.
//!
//! It only reads, by Raw Input ([`versekit_core::stick_input`]: buttons, hat directions and axes, no winmm, no
//! focus, no contact with the game). The listener starts with the first frame of the tab and gives its
//! registration back by itself when the page has not asked for it for a few seconds; the page takes what came
//! once per frame.

use versekit_core::input_device;
use versekit_core::stick_input::{self, StickPress};

/// The variable of the host that keeps the tab from reading the sticks (pictures and tests set it).
pub const ENV_NO_STICK_READ: &str = "VERSEKIT_NO_STICK_READ";

/// How long a control stays lit after a press, in seconds.
pub const LIGHT: f64 = 1.4;
/// How often the question whether a stick is connected is asked again, in seconds.
const LOOK_EVERY: f64 = 5.0;

/// Where the presses come from: the listener of the system, or one of a test.
pub(crate) trait Source: Send {
    /// The presses since the last look.
    fn take(&mut self) -> Vec<StickPress>;
    /// Does the source still deliver (a listener nobody asked for ends by itself)?
    fn running(&self) -> bool;
}

impl Source for stick_input::Listener {
    fn take(&mut self) -> Vec<StickPress> {
        stick_input::Listener::take(self)
    }

    fn running(&self) -> bool {
        stick_input::Listener::running(self)
    }
}

/// Makes a source where none runs; `None` where it cannot start.
pub(crate) type Factory = Box<dyn Fn() -> Option<Box<dyn Source>> + Send + Sync>;

/// A press that lights a control: the vendor and the product of the device, the input, the time.
#[derive(Clone, Debug, PartialEq)]
struct Lit {
    device: (u16, u16),
    input: String,
    at: f64,
}

/// The presses of the sticks, as long as the tab is open.
#[derive(Default)]
pub struct Live {
    /// Reading is on: the real program reads, a picture or a test does not.
    reading: bool,
    source: Option<Box<dyn Source>>,
    lit: Vec<Lit>,
    /// The presses that came with the last [`Live::poll`].
    fresh: Vec<StickPress>,
    /// A stick is connected (asked every [`LOOK_EVERY`] seconds, not every frame).
    present: bool,
    looked_at: Option<f64>,
    /// What makes the source; a test puts its own in place of the listener of the system.
    factory: Option<Factory>,
}

impl Live {
    /// Reads the sticks (the listener starts with the first frame of the tab).
    pub fn reading() -> Live {
        Live { reading: true, ..Live::default() }
    }

    /// Reads through `factory` in place of the sticks of the system.
    #[cfg(test)]
    pub(crate) fn with_factory(factory: Factory) -> Live {
        Live { reading: true, factory: Some(factory), ..Live::default() }
    }

    /// Whether the sticks are read at all on this machine.
    pub fn available(&self) -> bool {
        self.reading && (self.factory.is_some() || self.present)
    }

    /// Called every frame the tab is drawn: keeps the listener alive, starts it when needed and takes what came.
    pub fn poll(&mut self, ctx: &egui::Context, now: f64) {
        if !self.reading {
            return;
        }
        if self.looked_at.is_none_or(|at| now - at >= LOOK_EVERY || now < at) {
            self.looked_at = Some(now);
            self.present = input_device::sticks_present();
        }
        self.fresh.clear();
        if let Some(source) = &mut self.source {
            self.fresh = source.take();
            for press in &self.fresh {
                self.lit.retain(|lit| !(lit.device == press.device && lit.input == press.input));
                self.lit.push(Lit { device: press.device, input: press.input.clone(), at: now });
            }
            if !source.running() {
                self.source = None;
            }
        }
        self.lit.retain(|lit| now - lit.at < LIGHT);
        if self.source.is_none() && self.available() {
            self.source = match &self.factory {
                Some(make) => make(),
                None => stick_input::Listener::start().map(|listener| Box::new(listener) as Box<dyn Source>),
            };
        }
        if self.source.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(if self.lit.is_empty() { 250 } else { 60 }));
        }
    }

    /// What was pressed since the frame before: each press is there for one frame.
    pub fn fresh(&self) -> &[StickPress] {
        &self.fresh
    }

    /// Whether the input `input` of the device `ident` (an id of the game) is lit at `now`.
    pub fn is_lit(&self, ident: &str, input: &str, now: f64) -> bool {
        let Some(device) = input_device::ids_from_ident(ident) else { return false };
        self.lit.iter().any(|lit| lit.device == device && lit.input == input && now - lit.at < LIGHT)
    }

    /// Whether anything is lit at `now`.
    pub fn any_lit(&self, now: f64) -> bool {
        self.lit.iter().any(|lit| now - lit.at < LIGHT)
    }

    /// Whether a listener is registered now.
    #[cfg(test)]
    pub(crate) fn listening(&self) -> bool {
        self.source.is_some()
    }

    /// A press by hand, for a test.
    #[cfg(test)]
    pub(crate) fn press(&mut self, ident: &str, input: &str, now: f64) {
        if let Some(device) = input_device::ids_from_ident(ident) {
            self.lit.push(Lit { device, input: input.to_string(), at: now });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use super::*;

    const RIGHT: &str = "{43F43344-0000-0000-0000-504944564944}";
    const OTHER: &str = "{0402231D-0000-0000-0000-504944564944}";

    #[test]
    fn a_press_lights_its_input_on_its_device_for_a_moment() {
        let mut live = Live::reading();
        live.press(RIGHT, "button8", 10.0);
        assert!(live.is_lit(RIGHT, "button8", 10.5));
        assert!(
            live.is_lit("43F43344-0000-0000-0000-504944564944", "button8", 10.5),
            "the writing of the id does not matter"
        );
        assert!(!live.is_lit(OTHER, "button8", 10.5), "another device");
        assert!(!live.is_lit(RIGHT, "button9", 10.5), "another input");
        assert!(!live.is_lit(RIGHT, "button8", 10.0 + LIGHT + 0.1), "it goes out");
        assert!(live.any_lit(10.5) && !live.any_lit(20.0));
    }

    /// A source of a test: what was pressed is handed over once; `ends` says it stopped; the flags tell how many
    /// were made and how many are gone.
    struct Fake {
        queue: Arc<Mutex<Vec<StickPress>>>,
        ends: Arc<AtomicBool>,
        alive: Arc<AtomicUsize>,
    }

    impl Source for Fake {
        fn take(&mut self) -> Vec<StickPress> {
            std::mem::take(&mut self.queue.lock().expect("lock"))
        }

        fn running(&self) -> bool {
            !self.ends.load(Ordering::SeqCst)
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.alive.fetch_sub(1, Ordering::SeqCst);
        }
    }

    struct Bench {
        live: Live,
        queue: Arc<Mutex<Vec<StickPress>>>,
        ends: Arc<AtomicBool>,
        alive: Arc<AtomicUsize>,
        made: Arc<AtomicUsize>,
    }

    fn bench() -> Bench {
        let queue = Arc::new(Mutex::new(Vec::new()));
        let ends = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(AtomicUsize::new(0));
        let made = Arc::new(AtomicUsize::new(0));
        let (q, e, a, m) = (Arc::clone(&queue), Arc::clone(&ends), Arc::clone(&alive), Arc::clone(&made));
        let factory: Factory = Box::new(move || {
            a.fetch_add(1, Ordering::SeqCst);
            m.fetch_add(1, Ordering::SeqCst);
            e.store(false, Ordering::SeqCst);
            Some(Box::new(Fake { queue: Arc::clone(&q), ends: Arc::clone(&e), alive: Arc::clone(&a) }))
        });
        Bench { live: Live::with_factory(factory), queue, ends, alive, made }
    }

    fn press(device: (u16, u16), handle: u64, input: &str) -> StickPress {
        StickPress { device, handle, input: input.to_string(), travel: 0 }
    }

    const IDS: (u16, u16) = (0x3344, 0x43F4);

    #[test]
    fn a_button_a_hat_and_an_axis_light_their_inputs_on_their_device() {
        let mut bench = bench();
        let ctx = egui::Context::default();
        bench.live.poll(&ctx, 1.0);
        assert!(bench.live.listening(), "the first frame of the tab starts the listener");
        bench.queue.lock().expect("lock").extend([
            press(IDS, 7, "button8"),
            press(IDS, 7, "hat1_up"),
            press(IDS, 7, "x"),
            press((0x231D, 0x0402), 9, "button8"),
        ]);
        bench.live.poll(&ctx, 1.1);
        assert!(bench.live.is_lit(RIGHT, "button8", 1.2), "a button");
        assert!(bench.live.is_lit(RIGHT, "hat1_up", 1.2), "a hat direction");
        assert!(bench.live.is_lit(RIGHT, "x", 1.2), "an axis");
        assert!(bench.live.is_lit(OTHER, "button8", 1.2), "the other stick has its own light");
        assert!(!bench.live.is_lit(RIGHT, "button9", 1.2), "nothing else");
        assert!(!bench.live.is_lit(RIGHT, "hat1_down", 1.2), "not the other direction");
        bench.live.poll(&ctx, 1.1 + LIGHT + 0.5);
        assert!(!bench.live.any_lit(1.1 + LIGHT + 0.5), "and it all goes out");
    }

    #[test]
    fn two_identical_sticks_light_together_as_the_page_says() {
        let mut bench = bench();
        let ctx = egui::Context::default();
        bench.live.poll(&ctx, 1.0);
        bench.queue.lock().expect("lock").extend([press(IDS, 7, "button3"), press(IDS, 9, "button4")]);
        bench.live.poll(&ctx, 1.1);
        assert!(
            bench.live.is_lit(RIGHT, "button3", 1.2) && bench.live.is_lit(RIGHT, "button4", 1.2),
            "the ids of the game are the same for both, so both light"
        );
    }

    #[test]
    fn a_closed_tab_registers_nothing_and_a_listener_that_ended_is_made_again() {
        let mut bench = bench();
        assert!(!bench.live.listening() && bench.made.load(Ordering::SeqCst) == 0, "no frame, no listener");
        let ctx = egui::Context::default();
        bench.live.poll(&ctx, 1.0);
        assert_eq!(bench.alive.load(Ordering::SeqCst), 1);
        bench.ends.store(true, Ordering::SeqCst);
        bench.live.poll(&ctx, 2.0);
        assert_eq!(bench.made.load(Ordering::SeqCst), 2, "a listener that ended is let go and made again");
        assert_eq!(bench.alive.load(Ordering::SeqCst), 1, "the old one gave its registration back, one is alive");
        assert!(bench.live.listening());
        drop(bench.live);
        assert_eq!(bench.alive.load(Ordering::SeqCst), 0, "a page that goes lets the listener go");
    }

    #[test]
    fn nothing_is_read_where_reading_is_off() {
        let mut live = Live::default();
        live.poll(&egui::Context::default(), 1.0);
        assert!(!live.listening() && !live.available());
    }
}
