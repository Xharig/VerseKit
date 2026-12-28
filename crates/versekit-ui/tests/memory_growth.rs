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

//! Whether the memory of the main window grows with every repetition of an action, after it has settled in.
//!
//! The window is the sample page on made-up data in a throwaway folder, drawn without a window. A counting
//! allocator gives the bytes in use. Every action runs in rounds of its own; the first rounds are the settling in
//! (caches fill, threads start), the growth is the difference of the last round to the one after the settling in,
//! per round. The test is ignored and runs alone, in a process of its own (the counter is one for the whole
//! process, a second test beside it would count too):
//!
//! ```text
//! cargo test --release -p versekit-ui --test memory_growth -- --ignored --nocapture
//! ```
//!
//! `VERSEKIT_GROWTH_ROUNDS` sets the rounds (default 40), `VERSEKIT_GROWTH_ONLY` runs only the series whose name
//! contains that text. With `VERSEKIT_GROWTH_TRACE` set, the places of what the rounds after the settling in left
//! behind are printed (slow: every allocation is noted with its backtrace).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use egui::{Pos2, Rect, vec2};
use versekit_core::envvars::{ENV_BASETOOL_KEYNAME, ENV_HOME, ENV_NO_NET};
use versekit_core::paths::{ENV_INSTALL_DIR, Host, Paths};
use versekit_core::pypath::Flavor;
use versekit_core::{overview, writeguard};
use versekit_ui::basetool_page::Wire;
use versekit_ui::sample::SamplePage;

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// The most bytes in use since it was last set to the bytes in use now (the peak of one series).
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// The switches of the channel that started (a switch to a channel with no folder starts nothing).
static SWITCHES_STARTED: AtomicUsize = AtomicUsize::new(0);

/// The system allocator that counts the bytes in use.
struct Counting;

/// While on (`VERSEKIT_GROWTH_TRACE`, for the rounds after the settling in of the series asked for), every
/// allocation is noted with its place; what is still there at the end is where the growth comes from.
static TRACING: AtomicBool = AtomicBool::new(false);

/// The round of the series now running, noted with every place.
static ROUND: AtomicUsize = AtomicUsize::new(0);

/// Only allocations of at least this many bytes are noted (`VERSEKIT_GROWTH_TRACE_MIN`): noting every one is too
/// slow for a copy of real data.
static TRACE_MIN: AtomicUsize = AtomicUsize::new(0);

type Places = HashMap<usize, (usize, usize, std::backtrace::Backtrace)>;

static NOTED: LazyLock<Mutex<Places>> = LazyLock::new(Mutex::default);

thread_local! {
    /// Set while this thread notes a place, so the notes of the note are not noted.
    static NOTING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` unless this thread is noting already.
fn noting(f: impl FnOnce()) {
    if NOTING.with(Cell::get) {
        return;
    }
    NOTING.with(|n| n.set(true));
    f();
    NOTING.with(|n| n.set(false));
}

fn note(ptr: *mut u8, size: usize) {
    if TRACING.load(Ordering::Relaxed) && !ptr.is_null() && size >= TRACE_MIN.load(Ordering::Relaxed) {
        noting(|| {
            let place = std::backtrace::Backtrace::force_capture();
            let round = ROUND.load(Ordering::Relaxed);
            NOTED.lock().unwrap_or_else(PoisonError::into_inner).insert(ptr as usize, (size, round, place));
        });
    }
}

fn forget(ptr: *mut u8) {
    if TRACING.load(Ordering::Relaxed) {
        noting(|| {
            NOTED.lock().unwrap_or_else(PoisonError::into_inner).remove(&(ptr as usize));
        });
    }
}

// SAFETY: every call goes to the system allocator unchanged; the counter is only a number beside it.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let now = CURRENT.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        note(ptr, layout.size());
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        forget(ptr);
        unsafe { System.dealloc(ptr, layout) };
        CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let moved = unsafe { System.realloc(ptr, layout, new_size) };
        if !moved.is_null() {
            CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
            let now = CURRENT.fetch_add(new_size, Ordering::SeqCst) + new_size;
            PEAK.fetch_max(now, Ordering::Relaxed);
            forget(ptr);
            note(moved, new_size);
        }
        moved
    }
}

/// What is still there of the noted allocations, the biggest places first: the frames of this workspace of each.
fn print_survivors() {
    TRACING.store(false, Ordering::SeqCst);
    let noted = std::mem::take(&mut *NOTED.lock().unwrap_or_else(PoisonError::into_inner));
    let mut places: HashMap<String, (usize, usize)> = HashMap::new();
    // The bytes of each place by the round that made them: what the rounds leave behind shows in several rounds.
    let mut by_round: HashMap<String, std::collections::BTreeMap<usize, usize>> = HashMap::new();
    for (size, round, place) in noted.into_values() {
        let text = place.to_string();
        let mut frames = Vec::new();
        let mut lines = text.lines().peekable();
        while let Some(line) = lines.next() {
            if let Some(at) = lines.peek().filter(|next| next.trim_start().starts_with("at ")) {
                let at = at.trim();
                if at.contains("\\crates\\versekit") {
                    frames.push(format!("{} {}", line.trim(), at));
                }
            }
        }
        let key = frames.into_iter().take(9).collect::<Vec<_>>().join("\n      ");
        *by_round.entry(key.clone()).or_default().entry(round).or_default() += size;
        let entry = places.entry(key).or_default();
        entry.0 += size;
        entry.1 += 1;
    }
    let mut places: Vec<_> = places.into_iter().collect();
    places.sort_by_key(|(_, (bytes, _))| std::cmp::Reverse(*bytes));
    let total: usize = places.iter().map(|(_, (bytes, _))| bytes).sum();
    println!("what the rounds left behind: {total} B in all (bytes, allocations, place):");
    // First the places that left something behind in more than one round (a leak), then the biggest of the rest.
    let several = |place: &String| by_round.get(place).is_some_and(|rounds| rounds.len() > 1);
    let (leaks, rest): (Vec<_>, Vec<_>) = places.into_iter().partition(|(place, _)| several(place));
    println!("-- in several rounds: {} places", leaks.len());
    for (place, (bytes, count)) in leaks.into_iter().take(14) {
        let rounds: Vec<String> =
            by_round.get(&place).into_iter().flatten().map(|(round, bytes)| format!("{round}:{bytes}")).collect();
        println!("  {bytes} B in {count} (round:bytes {})\n      {place}", rounds.join(" "));
    }
    println!("-- in one round only:");
    for (place, (bytes, count)) in rest.into_iter().take(4) {
        println!("  {bytes} B in {count}\n      {place}");
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn in_use() -> usize {
    CURRENT.load(Ordering::SeqCst)
}

/// The number of threads of this process (0 where it cannot be told).
#[cfg(windows)]
fn thread_count() -> usize {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    let mut count = 0;
    // SAFETY: a snapshot opened and closed here; the entry has its size set.
    unsafe {
        let pid = GetCurrentProcessId();
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return 0;
        }
        let mut entry: THREADENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        let mut more = Thread32First(snapshot, &mut entry) != 0;
        while more {
            if entry.th32OwnerProcessID == pid {
                count += 1;
            }
            more = Thread32Next(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
    }
    count
}

#[cfg(not(windows))]
fn thread_count() -> usize {
    0
}

/// The rounds after which a series counts as settled in.
fn settling() -> usize {
    std::env::var("VERSEKIT_GROWTH_SETTLING").ok().and_then(|n| n.parse().ok()).unwrap_or(10)
}

/// The seconds the window rests after each round, before the bytes are counted (`VERSEKIT_GROWTH_REST`, default a
/// quarter of a second): the reading threads end and let go of what they hold.
fn rest_after_round() -> Duration {
    Duration::from_secs_f64(std::env::var("VERSEKIT_GROWTH_REST").ok().and_then(|n| n.parse().ok()).unwrap_or(0.25))
}

/// The bytes in use above which a series is stopped (`VERSEKIT_GROWTH_LIMIT_MB`, default 8000): a copy of real data
/// is large, and a window that grows with every round must not eat the memory of the machine.
fn limit_bytes() -> usize {
    std::env::var("VERSEKIT_GROWTH_LIMIT_MB").ok().and_then(|n| n.parse::<usize>().ok()).unwrap_or(8000) * 1_048_576
}

/// A growth per round above this many bytes is reported as growth (a round of a series may differ by a little
/// from the last one, the counter holds what the threads of the window hold at that moment).
/// On a copy of real data (`VERSEKIT_GROWTH_COPY`) the data are large, the same share is 5 MB.
fn noise_per_round() -> f64 {
    if std::env::var_os("VERSEKIT_GROWTH_COPY").is_some() { 5.0 * 1_048_576.0 } else { 2048.0 }
}

/// The throwaway folder of a window: a game folder of two channels, each with a `Game.log`.
struct Bench {
    dir: PathBuf,
    ctx: egui::Context,
    page: SamplePage,
    /// The window stands on a copy of real data (`VERSEKIT_GROWTH_COPY`), not on made-up ones.
    copy: bool,
}

impl Bench {
    /// With `VERSEKIT_GROWTH_COPY` (a folder that holds a copy of a data folder as `VerseKit-Daten`, never the data
    /// folder itself) the window stands on that copy: every write goes there and only there, the game logs are only
    /// read. The series of the game log are left out then.
    fn new() -> Bench {
        if let Ok(copy) = std::env::var("VERSEKIT_GROWTH_COPY") {
            let copy = copy.replace('\\', "/");
            writeguard::deny(true);
            writeguard::allow_under(Some(&copy));
            versekit_core::theme::set_current("original");
            let ctx = egui::Context::default();
            versekit_ui::install(&ctx);
            let paths = Paths::for_copy(Host::current(), &copy).expect("a copy");
            let page =
                SamplePage::with_settings_using(paths.working_copy(), Arc::new(versekit_gamedata::list::Offline));
            return Bench { dir: PathBuf::from(&copy), ctx, page, copy: true };
        }
        let dir = std::env::temp_dir().join(format!("versekit-growth-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        for channel in ["LIVE", "PTU"] {
            let folder = dir.join(channel);
            std::fs::create_dir_all(&folder).expect("channel folder");
            std::fs::write(folder.join("Game.log"), "").expect("game log");
        }
        let home = dir.to_string_lossy().into_owned();
        let live = dir.join("LIVE").to_string_lossy().into_owned();
        let host = Host::new(
            Flavor::native(),
            &[
                (ENV_HOME, home.as_str()),
                ("HOME", home.as_str()),
                ("USERPROFILE", home.as_str()),
                (ENV_NO_NET, "1"),
                (ENV_BASETOOL_KEYNAME, "VerseKit Growth"),
                (ENV_INSTALL_DIR, live.as_str()),
            ],
            &home,
        );
        writeguard::deny(true);
        writeguard::allow_under(Some(&home.replace('\\', "/")));
        versekit_core::theme::set_current("original");
        let ctx = egui::Context::default();
        versekit_ui::install(&ctx);
        let page = SamplePage::with_settings_using(Paths::new(host), Arc::new(versekit_gamedata::list::Offline));
        Bench { dir, ctx, page, copy: false }
    }

    /// One frame of the window.
    fn frame(&mut self) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 820.0))),
            ..Default::default()
        };
        let page = &mut self.page;
        let mut output = self.ctx.run_ui(input, |ui| {
            page.show(ui);
        });
        output.textures_delta.clear();
    }

    /// Frames for `time`, so what the threads of the window answer is taken over.
    fn run_for(&mut self, time: Duration) {
        let end = std::time::Instant::now() + time;
        while std::time::Instant::now() < end {
            self.frame();
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn game_log(&self, channel: &str) -> PathBuf {
        self.dir.join(channel).join("Game.log")
    }
}

/// The pages of the window, by their keys.
/// `VERSEKIT_GROWTH_PAGES` (keys separated by commas) narrows them down to find the page that grows.
fn page_keys() -> Vec<&'static str> {
    let only = std::env::var("VERSEKIT_GROWTH_PAGES").unwrap_or_default();
    let wanted: Vec<&str> = only.split(',').filter(|key| !key.is_empty()).collect();
    overview::PAGES.iter().map(|(_, page)| *page).filter(|page| wanted.is_empty() || wanted.contains(page)).collect()
}

/// The page that stays open while the log changes (`VERSEKIT_GROWTH_LOG_PAGE`, default the overview).
fn log_page() -> String {
    std::env::var("VERSEKIT_GROWTH_LOG_PAGE").unwrap_or_default()
}

/// Appends lines to a log, as the game does.
fn append(path: &Path, text: &str) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().append(true).open(path).expect("log");
    file.write_all(text.as_bytes()).expect("append");
}

/// Writes once a second what the series holds (`VERSEKIT_GROWTH_SAMPLE`): the bytes in use, the catalog builds that
/// run, the threads that wait for one, and all threads.
struct Sampler {
    stop: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<()>,
    start: usize,
}

impl Sampler {
    fn start() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let start = in_use();
        println!("sample: start {} MB", start / 1_048_576);
        let flag = Arc::clone(&stop);
        let began = std::time::Instant::now();
        let thread = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                let (running, waiting) = versekit_gamedata::list::build_counts();
                println!(
                    "sample: {:>4} s {:>6} MB, builds {running}, waiting {waiting}, stand {}, threads {}",
                    began.elapsed().as_secs(),
                    in_use() / 1_048_576,
                    u8::from(versekit_gamedata::stand_read::reading_now()),
                    thread_count()
                );
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        Self { stop, thread, start }
    }

    /// Stops the writing and writes the three numbers that are compared.
    fn finish(self, rest: usize) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.thread.join();
        println!(
            "SUMMARY start {} MB, peak {} MB, rest {} MB",
            self.start / 1_048_576,
            PEAK.load(Ordering::Relaxed) / 1_048_576,
            rest / 1_048_576
        );
    }
}

/// One series: the bytes in use after every round of `action`.
fn series(name: &str, rounds: usize, bench: &mut Bench, mut action: impl FnMut(&mut Bench, usize)) -> Report {
    let only = std::env::var("VERSEKIT_GROWTH_ONLY").unwrap_or_default();
    if !name.contains(&only) || (bench.copy && name.contains("Game.log")) {
        return Report::of(name, Vec::new());
    }
    // The threads of the series before have time to end.
    bench.run_for(Duration::from_secs(3));
    // With `VERSEKIT_GROWTH_QUIET` the window rests before the first round too: a build it started itself is over.
    if std::env::var("VERSEKIT_GROWTH_QUIET").is_ok() {
        wait_until_quiet(bench);
    }
    let mut bytes = Vec::with_capacity(rounds);
    let mut threads = (0, 0);
    let mut series_peak = 0;
    PEAK.store(in_use(), Ordering::Relaxed);
    TRACE_MIN.store(
        std::env::var("VERSEKIT_GROWTH_TRACE_MIN").ok().and_then(|n| n.parse().ok()).unwrap_or(0),
        Ordering::Relaxed,
    );
    let sampler = std::env::var_os("VERSEKIT_GROWTH_SAMPLE").map(|_| Sampler::start());
    for round in 0..rounds {
        ROUND.store(round, Ordering::Relaxed);
        PEAK.store(in_use(), Ordering::Relaxed);
        let before = in_use();
        action(bench, round);
        // What threads of the window still do after the round (a reading ends, a buffer is let go).
        bench.run_for(rest_after_round());
        if std::env::var("VERSEKIT_GROWTH_QUIET").is_ok() {
            wait_until_quiet(bench);
        }
        bytes.push(in_use());
        let round_peak = PEAK.load(Ordering::Relaxed);
        series_peak = series_peak.max(round_peak);
        if std::env::var("VERSEKIT_GROWTH_EACH").is_ok() {
            println!(
                "  round {round}: {:.1} MB in use, {} threads, peak {} MB ({} MB above the {} MB before it)",
                in_use() as f64 / 1_048_576.0,
                thread_count(),
                round_peak / 1_048_576,
                round_peak.saturating_sub(before) / 1_048_576,
                before / 1_048_576
            );
        }
        if in_use() > limit_bytes() {
            println!("series {name} stopped in round {round}: more than the limit of bytes in use");
            break;
        }
        if round == settling() {
            threads.0 = thread_count();
        }
        // The places are noted from the second half of the rounds on, so what happens once while settling in is
        // not taken for growth.
        if round + 1 == rounds / 2 && std::env::var("VERSEKIT_GROWTH_TRACE").is_ok() {
            TRACING.store(true, Ordering::SeqCst);
        }
    }
    threads.1 = thread_count();
    if let Some(sampler) = sampler {
        // The window rests until what it holds stays put; that is the rest value the peak is compared with.
        wait_until_quiet(bench);
        sampler.finish(in_use());
    }
    if TRACING.load(Ordering::SeqCst) {
        // What threads of the window still read is let go before what stays is counted.
        bench.run_for(Duration::from_secs(4));
        println!("series {name}:");
        print_survivors();
    }
    Report { name: name.to_string(), bytes, threads, peak: series_peak.max(PEAK.load(Ordering::Relaxed)) }
}

/// Runs the window until the bytes in use stay within 2 MB for 12 seconds (at most four minutes): the reading
/// threads of a switch have ended and let go of what they held, so what is counted next is what lives.
fn wait_until_quiet(bench: &mut Bench) {
    let started = std::time::Instant::now();
    let mut samples: Vec<usize> = Vec::new();
    while started.elapsed() < Duration::from_secs(240) {
        bench.run_for(Duration::from_secs(2));
        samples.push(in_use());
        let last = &samples[samples.len().saturating_sub(6)..];
        let (low, high) = (last.iter().min().copied().unwrap_or(0), last.iter().max().copied().unwrap_or(0));
        if last.len() == 6 && high - low < 2 * 1_048_576 {
            break;
        }
    }
    println!(
        "  quiet after {:.0} s, {:.1} MB, {} threads",
        started.elapsed().as_secs_f64(),
        in_use() as f64 / 1_048_576.0,
        thread_count()
    );
}

/// The result of one series.
struct Report {
    name: String,
    bytes: Vec<usize>,
    /// The threads of the process after the settling in and at the end.
    threads: (usize, usize),
    /// The most bytes in use during the series.
    peak: usize,
}

impl Report {
    fn of(name: &str, bytes: Vec<usize>) -> Report {
        Report { name: name.to_string(), bytes, threads: (0, 0), peak: 0 }
    }

    /// Bytes per round after the settling in: the line through the last and the first round of the rest.
    fn growth_per_round(&self) -> f64 {
        let rest = &self.bytes[settling().min(self.bytes.len().saturating_sub(1))..];
        if rest.len() < 2 {
            return 0.0;
        }
        (rest[rest.len() - 1] as f64 - rest[0] as f64) / (rest.len() - 1) as f64
    }

    fn show(&self) -> bool {
        let mb = |bytes: usize| bytes as f64 / 1_048_576.0;
        let settled = self.bytes.get(settling().min(self.bytes.len().saturating_sub(1))).copied().unwrap_or(0);
        let last = *self.bytes.last().unwrap_or(&0);
        let growth = self.growth_per_round();
        let grows = growth > noise_per_round();
        println!(
            "| {} | {:.2} | {:.2} | {:.2} | {:+.0} | {} | {} auf {} |",
            self.name,
            mb(settled),
            mb(last),
            mb(self.peak),
            growth,
            if grows { "WÄCHST" } else { "ruhig" },
            self.threads.0,
            self.threads.1
        );
        grows
    }
}

#[test]
#[ignore = "a measurement of its own: run alone with --ignored"]
fn the_memory_of_the_window_stays_level_after_settling_in() {
    let rounds: usize = std::env::var("VERSEKIT_GROWTH_ROUNDS").ok().and_then(|n| n.parse().ok()).unwrap_or(40);
    assert!(rounds > settling() + 2, "more rounds than the settling in");
    let mut bench = Bench::new();
    bench.run_for(Duration::from_secs(2));
    let start = in_use();
    println!("window built and settled: {:.1} MB in use", start as f64 / 1_048_576.0);
    println!(
        "| Aktion | nach Einschwingen MB | am Ende MB | Spitze MB | Byte je Runde | | Fäden |\n|---|---|---|---|---|---|---|"
    );

    let mut reports = Vec::new();
    let pages = page_keys();
    // With one series asked for, the pages are visited once before it (as the series of the tour would have done).
    if std::env::var("VERSEKIT_GROWTH_ONLY").is_ok_and(|only| !only.is_empty() && !"Seitenwechsel".contains(&only)) {
        for page in &pages {
            bench.page.go_to(page);
            for _ in 0..3 {
                bench.frame();
            }
        }
        bench.page.go_to("");
    }
    reports.push(series("Seitenwechsel (alle Seiten)", rounds, &mut bench, |bench, _| {
        for page in &pages {
            bench.page.go_to(page);
            for _ in 0..3 {
                bench.frame();
            }
        }
    }));
    bench.page.go_to("");

    // The frames alone, on one page, without a change of page.
    bench.page.go_to("hf_liste");
    reports.push(series("Bilder ohne Seitenwechsel", rounds, &mut bench, |bench, _| {
        for _ in 0..pages.len() * 3 {
            bench.frame();
        }
    }));
    bench.page.go_to("");

    let log = bench.game_log("LIVE");
    let made_up = |round: usize| {
        let mut lines = String::new();
        for line in 0..200 {
            lines.push_str(&format!(
                "<2026-12-20T14:{:02}:{:02}.000Z> [Notice] <Made Up> round {round} line {line}\n",
                round % 60,
                line % 60
            ));
        }
        lines
    };
    // The same log written anew every round (a new start of the game): what it holds does not grow.
    bench.page.go_to(&log_page());
    reports.push(series("Game.log neu geschrieben (gleicher Inhalt)", rounds, &mut bench, |bench, _| {
        std::fs::write(&log, made_up(0)).expect("log");
        bench.run_for(Duration::from_millis(150));
    }));
    // A log that gets longer holds more with every round: what it holds is data, not a leak (not counted).
    reports.push(series(
        "Game.log erweitert (wächst mit den Daten, nicht gewertet)",
        rounds,
        &mut bench,
        |bench, round| {
            append(&log, &made_up(round));
            bench.run_for(Duration::from_millis(150));
        },
    ));

    reports.push(series("Einstellungen neu gelesen", rounds, &mut bench, |bench, _| {
        bench.page.reload_settings();
        bench.frame();
    }));

    reports.push(series("Kanalwechsel LIVE und PTU", rounds, &mut bench, |bench, round| {
        let started = std::time::Instant::now();
        bench.page.switch_channel(if round % 2 == 0 { "PTU" } else { "LIVE" });
        let click = started.elapsed();
        if bench.page.channel_switching().is_some() {
            SWITCHES_STARTED.fetch_add(1, Ordering::Relaxed);
        }
        // The longest frame is what the player feels: the pages are taken over in one of them.
        let mut longest = Duration::ZERO;
        let end = started + Duration::from_secs(120);
        while bench.page.channel_switching().is_some() && std::time::Instant::now() < end {
            let frame = std::time::Instant::now();
            bench.frame();
            longest = longest.max(frame.elapsed());
            std::thread::sleep(Duration::from_millis(10));
        }
        println!(
            "  switch {round}: click {} ms, longest frame {} ms, pages there after {} ms",
            click.as_millis(),
            longest.as_millis(),
            started.elapsed().as_millis()
        );
    }));

    reports.push(series("Basetool neu verbunden (erfundene Daten)", rounds, &mut bench, |bench, round| {
        let folder = bench.dir.join(format!("basetool-{}", round % 2));
        let wire = Wire::in_folder(&folder.to_string_lossy(), false);
        bench.page.connect_wire(wire);
        bench.page.go_to("hf_staffellager");
        bench.run_for(Duration::from_millis(200));
    }));

    bench.run_for(Duration::from_secs(3));
    reports.push(series("Einstellungen neu gelesen (zum zweiten Mal)", rounds, &mut bench, |bench, _| {
        bench.page.reload_settings();
        bench.frame();
    }));
    reports.retain(|report| !report.bytes.is_empty());
    println!();
    let grows: Vec<&Report> = reports
        .iter()
        .filter(|report| report.growth_per_round() > noise_per_round() && !report.name.contains("nicht gewertet"))
        .collect();
    for report in &reports {
        report.show();
    }
    println!("gestartete Kanalwechsel: {}", SWITCHES_STARTED.load(Ordering::Relaxed));
    println!("abgelehnte Schreibversuche: {:?}", writeguard::take_denied());
    if !bench.copy {
        let _ = std::fs::remove_dir_all(&bench.dir);
    }
    assert!(grows.is_empty(), "the memory grows with: {:?}", grows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>());
}

/// The most one catalog build holds above what the process held before it, on a copy of real data
/// (`VERSEKIT_GROWTH_COPY`): the build alone, no window beside it, `VERSEKIT_GROWTH_BUILDS` times in a row (default 2).
#[test]
#[ignore = "a measurement of its own: run alone with --ignored, needs VERSEKIT_GROWTH_COPY"]
fn one_catalog_build_holds_this_much_above_the_rest() {
    let Ok(copy) = std::env::var("VERSEKIT_GROWTH_COPY") else { return };
    let copy = copy.replace('\\', "/");
    writeguard::deny(true);
    writeguard::allow_under(Some(&copy));
    let paths = Paths::for_copy(Host::current(), &copy).expect("a copy");
    let archive = paths.archive_file().map(PathBuf::from);
    let cache_file = paths.app_file(versekit_gamedata::list::CACHE_FILE);
    let builds: usize = std::env::var("VERSEKIT_GROWTH_BUILDS").ok().and_then(|n| n.parse().ok()).unwrap_or(2);
    let before = in_use();
    println!("one build: {} MB in use before", before / 1_048_576);
    let sampler = Sampler::start();
    for number in 0..builds {
        PEAK.store(in_use(), Ordering::Relaxed);
        let held = in_use();
        let started = std::time::Instant::now();
        let supply: Arc<dyn versekit_gamedata::list::Supply> = Arc::new(versekit_gamedata::list::Offline);
        let catalog =
            versekit_gamedata::list::rebuild_now_archive(&paths, archive.as_deref(), &cache_file, supply).run();
        println!(
            "one build {number}: {} s, catalog {}, peak {} MB above the {} MB before it, {} MB after it",
            started.elapsed().as_secs(),
            catalog.is_some(),
            (PEAK.load(Ordering::Relaxed).saturating_sub(held)) / 1_048_576,
            held / 1_048_576,
            in_use() / 1_048_576
        );
        drop(catalog);
        std::thread::sleep(Duration::from_secs(3));
    }
    sampler.finish(in_use());
}
