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

//! The page "Fehler melden", in two tabs. "Neue Meldung": what the player
//! writes, beside it exactly what becomes public and what stays private, and
//! the ways out: report it publicly, send it only privately, open the GitHub
//! form, copy the report, save it with its files as one ZIP. "Meine
//! Meldungen": the own reports with their state and the conversation with the
//! developer.
//!
//! Nothing leaves by itself: the click on one of the two buttons is the
//! consent, and the switch says whether the technical report and the images go
//! along privately. The program asks on its own only after answers to reports
//! the player sent, at most every few hours.
//!
//! The report is put together on a thread of its own, when the page opens and
//! a moment after the player stops typing, never on every showing of the page.
//! The box shows the last report finished; an action that finds it out of
//! date builds a fresh one first (sending then waits for the player to read
//! it).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use versekit_core::language::SpawnWithLanguage as _;

use egui::{RichText, Role, TextStyle, Ui, WidgetInfo};
use versekit_core::basetool::http::{HttpTransport, Transport};
use versekit_core::basetool::sync::SyncHandle;
use versekit_core::jsonio::Value;
use versekit_core::language::{self, Arg, Lang, t, tf};
use versekit_core::my_reports::{self as reports, Entry, Failure, List, Sent, Talk};
use versekit_core::paths::Paths;
use versekit_core::redact::Redactor;
use versekit_core::report::{self, ERRORS_SHOWN};
use versekit_core::report_facts::{self as facts_of, Environment, Request};
use versekit_core::report_public::{self as public, Kind, Often, PublicFields};
use versekit_core::report_send::{self as send, Attachment, ImageKind, SendFailure, Target};
use versekit_core::theme::Scheme;
use versekit_core::{browser, formats, writeguard};

use crate::layout::GAP;
use crate::widgets::{self, ButtonKind};
use crate::{color, file_dialog};

/// The switch "send the technical report and the images privately"; on until the player turns it off.
pub const PRIVATE_SETTING: &str = "bericht_privat_mitsenden";
/// Whether the group of the finished reports stands open.
pub const DONE_OPEN_SETTING: &str = "meldungen_erledigt_offen";
/// The switch "show my name in public too"; kept like the one above.
const NAME_PUBLIC_SETTING: &str = "bericht_name_oeffentlich";
/// Where that switch stands for a player who never touched it.
pub const NAME_PUBLIC_DEFAULT: bool = false;
/// How long after the last keystroke the report is put together again.
const DEBOUNCE_SECONDS: f64 = 0.4;
/// A gap this long between two drawings of the page counts as opening it again.
const REOPEN_SECONDS: f64 = 1.0;
/// So many lines the report box shows without scrolling.
const BOX_ROWS: f32 = 12.0;
/// The interface library the report names (exactly pinned in the workspace; a check holds it against the manifest).
const RUNTIME: &str = "Rust · egui 0.38";
/// The least width of a column of the page.
const COLUMN: f32 = 420.0;
/// The width of the names before the drop-downs.
const NAME_WIDTH: f32 = 110.0;
/// What stays free beside report and files for the fields of the request.
const ROOM_MARGIN: usize = 128 * 1024;

/// The sharp rendering for the screen line (`b_scharf` of 4.12): the window draws in the pixels of the screen,
/// with the factor of the system scaling; at 100 % (or unknown) there is nothing to sharpen.
fn sharp_text(native: Option<f32>) -> String {
    match native.filter(|factor| (factor - 1.0).abs() > 0.001) {
        Some(factor) => tf("b_scharf", &[("0", Arg::Float(f64::from(factor)))]),
        None => t("b_scharf_ohne"),
    }
}

/// The folder of the taught images of the signature scanner and the files of its templates.
type ScanFiles = (String, versekit_core::signature_scan::OwnFiles);

/// How a message under the buttons is colored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Bad,
    Quiet,
}

/// What the sending uses: the real network or a transport given (tests, previews).
#[derive(Clone)]
pub enum SendVia {
    Network,
    Transport(Arc<dyn Transport>),
}

/// A receiver on this computer for previews: it answers every report with
/// "ok" and writes down how much came. Nothing it receives leaves the
/// computer.
pub struct TestReceiver {
    address: String,
    seen: Arc<Mutex<Vec<(usize, usize)>>>,
}

impl TestReceiver {
    /// Listens on a free port of `127.0.0.1`; `None` if that fails.
    pub fn start() -> Option<TestReceiver> {
        let listener = TcpListener::bind("127.0.0.1:0").ok()?;
        let address = format!("http://127.0.0.1:{}/bericht", listener.local_addr().ok()?.port());
        let seen: Arc<Mutex<Vec<(usize, usize)>>> = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&seen);
        std::thread::Builder::new()
            .name("test-empfaenger".into())
            .spawn_with_language(move || {
                for stream in listener.incoming().filter_map(Result::ok) {
                    if let Some(request) = Self::read_request(stream)
                        && let Ok(mut list) = record.lock()
                    {
                        list.push(request);
                    }
                }
            })
            .ok()?;
        Some(TestReceiver { address, seen })
    }

    /// Reads one request, answers it with 200; (bytes of the body, files in it).
    fn read_request(mut stream: TcpStream) -> Option<(usize, usize)> {
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let mut data = Vec::new();
        let mut chunk = [0u8; 8192];
        let (mut start, mut wanted) = (None, 0usize);
        while let Ok(read) = stream.read(&mut chunk) {
            if read == 0 {
                break;
            }
            data.extend_from_slice(&chunk[..read]);
            if start.is_none()
                && let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n")
            {
                start = Some(at + 4);
                let head = String::from_utf8_lossy(&data[..at]).to_lowercase();
                wanted = head
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                    .unwrap_or(0);
            }
            if start.is_some_and(|s| data.len() >= s + wanted) {
                break;
            }
        }
        let body = &data[start?..];
        let files = body.windows(12).filter(|w| *w == b"name=\"files[").count();
        // The relay's answers: nothing known for a question after old reports, else a number for the new one.
        let question = data.windows(10).any(|w| w == b"/v2/status");
        let answer = if question { r#"{"reports":[]}"# } else { r#"{"number":"VK-TEST000000","published":false}"# };
        let _ =
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
        Some((body.len(), files))
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    /// (bytes, files) of every report that arrived.
    pub fn received(&self) -> Vec<(usize, usize)> {
        self.seen.lock().map(|l| l.clone()).unwrap_or_default()
    }
}

/// An image the player attached.
#[derive(Clone, Debug)]
pub struct Picture {
    pub name: String,
    data: Vec<u8>,
    kind: ImageKind,
}

/// What the report was made from; a change of one of them makes it out of date.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Inputs {
    reporter: String,
    message: String,
    wish: bool,
    lang: Lang,
}

/// A finished report.
struct Shown {
    text: String,
    inputs: Inputs,
    millis: u128,
}

/// A reply on its way: the number, the draft it was made from and where the outcome arrives.
type Replying = (String, String, Receiver<Result<(), Failure>>);

pub struct DiagnoseState {
    paths: Arc<Paths>,
    guard: writeguard::State,
    env: Environment,
    target: Target,
    via: SendVia,
    open_url: fn(&str) -> bool,
    reporter: String,
    /// The name the field got by itself (the game account); only a different
    /// one is stored.
    suggested: String,
    name_public: bool,
    kind: Kind,
    /// Position in [`public::AREAS`].
    area: usize,
    often: Option<Often>,
    title: String,
    message: String,
    /// The error message of a crash the player came from, and where it happened.
    crash: Option<(String, String)>,
    pictures: Vec<Picture>,
    /// The technical report and the images go along privately.
    send_private: bool,
    /// The secret of the report being written; its number follows from it.
    secret: String,
    shown: Option<Shown>,
    job: Option<Receiver<Shown>>,
    last_edit: f64,
    sending: Option<Receiver<Result<Sent, Failure>>>,
    /// A report did not go out: the archive is offered until one does.
    zip_offered: bool,
    notice: Option<(String, Tone)>,
    dialog: Option<file_dialog::Pending>,
    /// The report whose answer the image of the open dialog belongs to; `None` for a new report.
    reply_dialog: Option<String>,
    /// The opened report is brought to the top once (the way from the overlay).
    jump: Option<String>,
    /// The opened report stood among the finished ones when it was opened: it stays there while it is open.
    chosen_done: bool,
    /// The finished reports are unfolded.
    done_open: bool,
    /// Place and number of the images of the answer on its way.
    reply_note: Option<(u64, u64)>,
    /// The head that was clicked, with its height on screen: it stays there while other blocks open and close.
    hold: Option<(String, f32)>,
    receiver: Option<TestReceiver>,
    /// When the page was last drawn: a long gap means it was opened anew.
    last_shown: f64,
    /// The page was opened anew: the report in the box may be old and is made
    /// again (the log and the files may have changed meanwhile).
    stale: bool,
    /// How many images of the scanners there are, their size, and when they were counted.
    scan_count: usize,
    scan_bytes: u64,
    scan_counted: f64,
    /// The page runs on a copy of the data (`--daten`): why nothing is sent is said for the copy.
    copy: bool,
    /// The sync of the program, for the Basetool line of the report.
    basetool: Option<SyncHandle>,
    /// A button was clicked once with an empty description: the player was asked for one, the next click sends.
    asked_for_text: bool,
    /// The save dialog of the archive for the support, with the archive made on the click.
    archive: Option<(file_dialog::Pending, Vec<u8>)>,
    /// What shows the folder of the saved archive (tests show none).
    show_folder: fn(&str) -> bool,
    /// The line of the system, read once.
    system: Option<String>,
    /// The public text shown last, with what it was made from.
    preview: (String, String),
    /// 0: a new report, 1: the own reports.
    tab: usize,
    /// The own reports; `None` when their file cannot be read (then it is never written over).
    list: Option<List>,
    /// What the relay said last about each report, by number.
    talks: HashMap<String, Talk>,
    /// The number of the report opened in the list.
    chosen: Option<String>,
    asking: Option<Receiver<(Vec<Talk>, Option<Failure>)>>,
    /// The report that is asked for because it was opened without its conversation.
    fetching: Option<String>,
    /// The opened reports whose conversation could not be fetched, with the reason: asked again only on a click.
    unfetched: HashMap<String, String>,
    reply_text: String,
    reply_pictures: Vec<Picture>,
    /// The answers begun under other reports, by number: each report keeps its own.
    drafts: HashMap<String, (String, Vec<Picture>)>,
    replying: Option<Replying>,
    /// Drawn for a picture: looks ready although there is no target, so nothing leaves.
    preview_only: bool,
}

impl DiagnoseState {
    /// The page for a data folder. `target` decides where "send" goes:
    /// [`Target::from_host`] in the program, [`Target::off`] or
    /// [`Target::local`] in previews and tests.
    pub fn new(paths: Arc<Paths>, env: Environment, target: Target, via: SendVia) -> DiagnoseState {
        let reporter = facts_of::reporter_name(&paths);
        let send_private = paths.setting_bool(PRIVATE_SETTING, true);
        let done_open = paths.setting_bool(DONE_OPEN_SETTING, false);
        let name_public = paths.setting_bool(NAME_PUBLIC_SETTING, NAME_PUBLIC_DEFAULT);
        let list = List::load(&paths, &target);
        let mut state = DiagnoseState {
            guard: writeguard::state(),
            suggested: reporter.clone(),
            reporter,
            name_public,
            kind: Kind::Bug,
            area: public::AREAS.len() - 1,
            often: None,
            title: String::new(),
            send_private,
            secret: public::new_secret().unwrap_or_default(),
            paths,
            env,
            target,
            via,
            open_url: browser::open_in_browser,
            message: String::new(),
            crash: None,
            pictures: Vec::new(),
            shown: None,
            job: None,
            last_edit: f64::NEG_INFINITY,
            sending: None,
            zip_offered: false,
            notice: None,
            dialog: None,
            reply_dialog: None,
            jump: None,
            chosen_done: false,
            done_open,
            reply_note: None,
            hold: None,
            receiver: None,
            last_shown: f64::NEG_INFINITY,
            stale: false,
            scan_count: 0,
            scan_bytes: 0,
            scan_counted: f64::NEG_INFINITY,
            copy: false,
            basetool: None,
            asked_for_text: false,
            archive: None,
            show_folder: if cfg!(test) { |_| true } else { browser::show_folder },
            system: None,
            preview: (String::new(), String::new()),
            tab: 0,
            list,
            talks: HashMap::new(),
            chosen: None,
            asking: None,
            fetching: None,
            unfetched: HashMap::new(),
            reply_text: String::new(),
            reply_pictures: Vec::new(),
            drafts: HashMap::new(),
            replying: None,
            preview_only: false,
        };
        state.set_damaged_aside();
        state
    }

    /// Fills the page with made-up reports, conversations and a made-up technical report for the pictures of the
    /// website. Nothing is read from the computer, sent or stored; `chosen` is the number of the report that stands
    /// open, `system` the line of the system.
    pub fn preview(&mut self, entries: Vec<Entry>, talks: Vec<Talk>, chosen: Option<&str>, system: &str, report: &str) {
        self.preview_only = true;
        self.system = Some(system.to_string());
        self.shown = Some(Shown { text: report.to_string(), inputs: self.inputs(), millis: 12 });
        self.target = Target::off();
        self.list = Some(List { entries, asked: unix_now(), ..List::default() });
        self.talks = talks.into_iter().map(|talk| (talk.number.clone(), talk)).collect();
        self.chosen = chosen.map(str::to_string);
    }

    /// Whether the buttons that send stand ready.
    fn can_send(&self) -> bool {
        self.preview_only || self.target.available()
    }

    /// The page runs on a copy of the data (`--daten`).
    pub fn on_copy(mut self, copy: bool) -> DiagnoseState {
        self.copy = copy;
        self
    }

    /// Why nothing can be sent: on a copy of the data the copy, else the preview.
    fn off_text(&self) -> String {
        t(if self.copy { "s_div_ziel_kopie" } else { "s_div_ziel_aus" })
    }

    /// Sends to a test receiver on this computer instead of the target given
    /// (previews).
    pub fn with_receiver(mut self, receiver: TestReceiver) -> DiagnoseState {
        self.target = Target::local(receiver.address());
        self.list = List::load(&self.paths, &self.target);
        self.set_damaged_aside();
        self.receiver = Some(receiver);
        self
    }

    /// Replaces what opens an address (tests do not open a browser).
    pub fn with_opener(mut self, open_url: fn(&str) -> bool) -> DiagnoseState {
        self.open_url = open_url;
        self
    }

    /// Where "send" goes from now on; a test receiver set before stays.
    pub fn set_target(&mut self, target: Target) {
        if self.receiver.is_none() {
            self.list = List::load(&self.paths, &target);
            self.target = target;
            self.set_damaged_aside();
        }
    }

    /// Where "send" goes.
    pub fn target(&self) -> &Target {
        &self.target
    }

    /// The page was opened: the name follows the chosen game account as long
    /// as the player did not enter one of their own.
    pub fn opened(&mut self) {
        self.stale = true;
        if facts_of::own_reporter(&self.paths).is_some() || self.reporter.trim() != self.suggested {
            return;
        }
        self.suggested = facts_of::reporter_name(&self.paths);
        self.reporter.clone_from(&self.suggested);
    }

    /// The page the player came from preselects the area, as long as nothing is written yet.
    pub fn came_from(&mut self, page: &str) {
        if self.title.trim().is_empty() && self.message.trim().is_empty() {
            self.area = public::area_of_page(page);
        }
    }

    /// The player came from the note about a crash: the report is one, with its message.
    pub fn set_crash(&mut self, message: &str, place: &str) {
        self.kind = Kind::Crash;
        self.crash = Some((message.to_string(), place.to_string()));
        self.tab = 0;
        // A new report.
        self.zip_offered = false;
    }

    /// Whether the developer has written something the player has not seen.
    pub fn unread(&self) -> bool {
        self.list.as_ref().is_some_and(List::unread)
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn set_message(&mut self, text: &str) {
        self.message = text.to_string();
    }

    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
    }

    pub fn set_kind(&mut self, kind: Kind) {
        self.kind = kind;
    }

    pub fn set_reporter(&mut self, name: &str) {
        self.reporter = name.to_string();
    }

    pub fn show_tab(&mut self, tab: usize) {
        self.tab = tab.min(1);
    }

    pub fn pictures(&self) -> &[Picture] {
        &self.pictures
    }

    /// The report as the box shows it, once there is one.
    pub fn shown_text(&self) -> Option<&str> {
        self.shown.as_ref().map(|s| s.text.as_str())
    }

    pub fn notice(&self) -> Option<&(String, Tone)> {
        self.notice.as_ref()
    }

    pub fn is_sending(&self) -> bool {
        self.sending.is_some()
    }

    /// How many reports the test receiver got (tests of the window).
    #[cfg(test)]
    pub(crate) fn test_receiver_count(&self) -> usize {
        self.receiver.as_ref().map_or(0, |r| r.received().len())
    }

    fn inputs(&self) -> Inputs {
        Inputs {
            reporter: self.reporter.trim().to_string(),
            message: self.message.trim().to_string(),
            wish: self.kind == Kind::Wish,
            lang: language::current(),
        }
    }

    /// A damaged list of reports is put aside and a new one begun; the player is told once.
    fn set_damaged_aside(&mut self) -> bool {
        if !List::set_aside_damaged(&self.paths, &self.target) {
            return false;
        }
        self.list = List::load(&self.paths, &self.target);
        self.say(t("s_mel_liste_beschaedigt"), Tone::Bad);
        true
    }

    fn say(&mut self, text: String, tone: Tone) {
        self.notice = Some((text, tone));
    }

    // ---------------------------------------------------------- the report

    fn environment(&self, ctx: &egui::Context) -> Environment {
        let mut env = self.env.clone();
        env.runtime.get_or_insert_with(|| RUNTIME.to_string());
        env.packaging.get_or_insert_with(|| t(if cfg!(debug_assertions) { "b_v_quellcode" } else { "b_v_exe" }));
        let lang = language::current();
        if env.overlay.is_none() {
            env.overlay = Some(facts_of::overlay_line(&self.paths, lang));
        }
        if env.basetool.is_none() {
            env.basetool = facts_of::basetool_line(&self.paths, lang, self.basetool.as_ref());
        }
        let native = ctx.native_pixels_per_point();
        env.scale = env.scale.or(native.map(f64::from));
        if env.screen.is_none() {
            let (monitor, window) = ctx.input(|i| (i.viewport().monitor_size, i.viewport().inner_rect));
            // Sizes in pixels, as the screen has them: egui counts in points.
            let pixels = ctx.pixels_per_point();
            let system_scale = (native.unwrap_or(1.0) * 100.0).round() as i64;
            env.screen = monitor.map(|size| {
                let (width, height) = ((size.x * pixels).round() as i64, (size.y * pixels).round() as i64);
                let mut line = tf(
                    "b_skalierung",
                    &[("0", Arg::Int(width)), ("1", Arg::Int(height)), ("2", Arg::Int(system_scale))],
                );
                if let Some(window) = window.filter(|w| w.width() > 50.0 && w.height() > 50.0) {
                    let smallest = crate::base_size() * pixels;
                    line.push_str(&tf(
                        "b_fenstermass",
                        &[
                            ("0", Arg::Int((window.width() * pixels).round() as i64)),
                            ("1", Arg::Int((window.height() * pixels).round() as i64)),
                            ("2", Arg::Int(smallest.x.round() as i64)),
                            ("3", Arg::Int(smallest.y.round() as i64)),
                        ],
                    ));
                    if smallest.y.round() as i64 > height {
                        line.push_str(&t("bv_fenster_zu_hoch"));
                    }
                }
                line.push_str(&sharp_text(native));
                line
            });
        }
        env
    }

    /// The sync of the program the Basetool line of the report is read from; none: not connected.
    pub fn set_basetool(&mut self, sync: Option<SyncHandle>) {
        self.basetool = sync;
    }

    /// Puts the report together: gathers the facts and sets them together.
    fn make(paths: &Paths, env: &Environment, inputs: Inputs) -> Shown {
        let started = Instant::now();
        // The name the player gives as reporter is private for the streamer mode; the report keeps it.
        versekit_core::streamer::learn(&inputs.reporter);
        let request = Request {
            paths,
            lang: inputs.lang,
            env,
            reporter: Some(&inputs.reporter),
            message: &inputs.message,
            wish: inputs.wish,
            error_count: ERRORS_SHOWN,
        };
        let facts = facts_of::collect(&request);
        let text = report::build(&facts, &Redactor::new(paths));
        let text = versekit_core::report_send::capped(&text, inputs.lang).into_owned();
        Shown { text, inputs, millis: started.elapsed().as_millis() }
    }

    fn start_build(&mut self, ctx: &egui::Context) {
        let (paths, env, guard, inputs) =
            (Arc::clone(&self.paths), self.environment(ctx), self.guard.clone(), self.inputs());
        let (sender, receiver) = channel();
        let repaint = ctx.clone();
        self.stale = false;
        let started = std::thread::Builder::new().name("bericht-bauen".into()).spawn_with_language(move || {
            writeguard::adopt(&guard);
            let _ = sender.send(Self::make(&paths, &env, inputs));
            repaint.request_repaint();
        });
        if started.is_ok() {
            self.job = Some(receiver);
        }
    }

    /// The text an action works with: the box, or a fresh report when the box
    /// is out of date. The second value says the box was out of date.
    fn fresh_text(&mut self, ctx: &egui::Context) -> (String, bool) {
        let wanted = self.inputs();
        if let Some(shown) = self.shown.as_ref().filter(|s| !self.stale && s.inputs == wanted) {
            return (shown.text.clone(), false);
        }
        let shown = Self::make(&self.paths, &self.environment(ctx), wanted);
        let text = shown.text.clone();
        self.shown = Some(shown);
        self.job = None;
        self.stale = false;
        (text, true)
    }

    // ---------------------------------------------------------- frame upkeep

    fn tick(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.job {
            match job.try_recv() {
                Ok(shown) => {
                    self.shown = Some(shown);
                    self.job = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.job = None,
            }
        }
        if let Some(sending) = &self.sending {
            match sending.try_recv() {
                Ok(result) => {
                    self.sending = None;
                    self.sent(result);
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => {
                    // The sending thread ended without an answer: said like a failure, the text stays.
                    self.sending = None;
                    self.not_sent(tf("s_di_ab_weg", &[("0", Arg::from(t("s_di_ab_abgebrochen")))]));
                }
            }
        }
        if let Some(answer) = self.dialog.as_ref().and_then(file_dialog::Pending::take) {
            self.dialog = None;
            if let Some(path) = answer {
                match self.reply_dialog.clone() {
                    Some(number) => self.attach_to_reply(&number, &path),
                    None => self.attach_path(&path),
                }
            }
        }
        if let Some(answer) = self.archive.as_ref().and_then(|(pending, _)| pending.take())
            && let Some((_, bytes)) = self.archive.take()
        {
            // Cancelled: nothing is said.
            if let Some(target) = answer.filter(|path| !path.is_empty()) {
                self.write_archive(target, &bytes);
            }
        }
        let now = ctx.input(|i| i.time);
        let up_to_date = !self.stale && self.shown.as_ref().is_some_and(|s| s.inputs == self.inputs());
        if !self.preview_only && self.job.is_none() && !up_to_date {
            let wait = DEBOUNCE_SECONDS - (now - self.last_edit);
            if wait <= 0.0 {
                self.start_build(ctx);
            } else {
                ctx.request_repaint_after(Duration::from_secs_f64(wait));
            }
        }
    }

    /// What runs whether the page is open or not: takes answers that came, and asks for new ones when that is due
    /// (only with reports of one's own, at most every few hours).
    pub fn background(&mut self, ctx: &egui::Context) {
        if let Some(asking) = &self.asking {
            match asking.try_recv() {
                Ok((talks, failure)) => {
                    self.asking = None;
                    self.answered(talks, failure);
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(200)),
                Err(TryRecvError::Disconnected) => {
                    self.asking = None;
                    if let Some(number) = self.fetching.take() {
                        self.unfetched.insert(number, Failure::Unreachable.text(language::current()));
                    }
                }
            }
        }
        if let Some((_, _, replying)) = &self.replying {
            match replying.try_recv() {
                Ok(result) => {
                    if let Some((number, draft, _)) = self.replying.take() {
                        self.replied(ctx, &number, &draft, result);
                    }
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => self.replying = None,
            }
        }
        if self.asking.is_none() && self.list.as_ref().is_some_and(|list| list.due(unix_now())) {
            self.ask(ctx);
        }
    }

    // ---------------------------------------------------------- name, images

    /// Stores the name when it differs from the one the field got by itself;
    /// an emptied field is stored as emptied on purpose.
    fn commit_reporter(&mut self) {
        let name = self.reporter.trim().to_string();
        if name != self.suggested {
            // The mark first: if writing the name fails, the old state holds,
            // never an empty name without the mark.
            if name.is_empty() {
                self.paths.set_setting(facts_of::REPORTER_CLEARED, Value::Bool(true));
            }
            self.paths.set_setting(facts_of::REPORTER_SETTING, Value::str(&name));
            self.suggested = name;
        }
    }

    /// Checks an image the player chose against the ones already there: only real PNG and JPEG, hidden
    /// additions removed, at most four, all together within the budget.
    fn take_picture(there: &[Picture], path: &str) -> Result<Picture, String> {
        if there.len() >= send::IMAGE_LIMIT {
            return Err(tf("s_di_bild_voll", &[("0", Arg::from(send::IMAGE_LIMIT))]));
        }
        let used: usize = there.iter().map(|p| p.data.len()).sum();
        let too_large = || tf("s_div_bild_zugross", &[("0", Arg::from(send::IMAGE_BUDGET / (1024 * 1024)))]);
        match send::load_image(path) {
            Err("s_div_bild_zugross") => Err(too_large()),
            Err(key) => Err(t(key)),
            Ok((data, _)) if used + data.len() > send::IMAGE_BUDGET => Err(too_large()),
            Ok((data, kind)) => {
                let name = std::path::Path::new(path)
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                Ok(Picture { name, data, kind })
            }
        }
    }

    pub fn attach_path(&mut self, path: &str) {
        match Self::take_picture(&self.pictures, path) {
            Err(why) => self.say(why, Tone::Bad),
            Ok(picture) => {
                let text = tf("s_di_bild_dabei", &[("0", Arg::from(picture.name.as_str()))]);
                self.pictures.push(picture);
                // Choosing an image is the wish to send it: the switch turns on where the player sees it.
                self.set_private(true);
                self.say(text, Tone::Good);
            }
        }
    }

    /// An image for the answer of `number`: to the one being written if that report is still open, else to what
    /// waits under it.
    fn attach_to_reply(&mut self, number: &str, path: &str) {
        let open = self.chosen.as_deref() == Some(number);
        let there = if open { &self.reply_pictures } else { self.drafts.get(number).map_or(&[][..], |draft| &draft.1) };
        match Self::take_picture(there, path) {
            Err(why) => self.say(why, Tone::Bad),
            Ok(picture) if open => self.reply_pictures.push(picture),
            Ok(picture) => self.drafts.entry(number.to_string()).or_default().1.push(picture),
        }
    }

    fn set_private(&mut self, on: bool) {
        self.send_private = on;
        self.paths.set_setting(PRIVATE_SETTING, Value::Bool(on));
    }

    fn set_name_public(&mut self, on: bool) {
        self.name_public = on;
        self.paths.set_setting(NAME_PUBLIC_SETTING, Value::Bool(on));
    }

    fn remove_picture(&mut self, index: usize) {
        if index < self.pictures.len() {
            let gone = self.pictures.remove(index);
            let text = tf("s_di_bild_weg", &[("0", Arg::from(gone.name.as_str()))]);
            self.say(text, Tone::Quiet);
        }
    }

    fn choose_image(&mut self, ctx: &egui::Context, for_reply: bool) {
        let there = if for_reply { self.reply_pictures.len() } else { self.pictures.len() };
        if there >= send::IMAGE_LIMIT {
            self.say(tf("s_di_bild_voll", &[("0", Arg::from(send::IMAGE_LIMIT))]), Tone::Bad);
            return;
        }
        let filters: [(&str, &[&str]); 1] = [("PNG / JPG", &["png", "jpg", "jpeg"])];
        self.reply_dialog = self.chosen.clone().filter(|_| for_reply);
        self.dialog = Some(file_dialog::open_file(ctx, &t("s_di_bild_titel"), &filters, None));
    }

    // ---------------------------------------------------------- the public text

    fn fields(&mut self) -> PublicFields {
        let system = match &self.system {
            Some(system) => system.clone(),
            None => {
                let system = facts_of::system_line(&self.paths).unwrap_or_default();
                self.system = Some(system.clone());
                system
            }
        };
        PublicFields {
            lang: Some(language::current()),
            version: self.env.version.clone(),
            system,
            kind: self.kind,
            area: self.area,
            often: self.often,
            title: self.title.clone(),
            text: self.message.clone(),
            name: self.reporter.clone(),
            name_public: self.name_public,
            crash: self.crash.clone(),
        }
    }

    /// The fields as they leave the computer: the preview, the form of GitHub and the request all start here.
    fn outgoing(&self, fields: &PublicFields) -> public::Redacted {
        let redactor = Redactor::new(&self.paths).with_names(&[fields.name.as_str()]);
        public::redacted(fields, &redactor)
    }

    /// Takes the secret this content goes out with (see [`List::secret_for`]), so the number shown is the number sent.
    fn settle_secret(&mut self, out: &public::Redacted) {
        if self.sending.is_some() {
            return;
        }
        if let Some(secret) = self.list.as_ref().and_then(|list| list.secret_for(&self.secret, &out.content())) {
            self.secret = secret;
        }
    }

    /// Exactly what becomes public: title, labels and lines. Made again only when something changed.
    pub fn public_text(&mut self) -> &str {
        let fields = self.fields();
        let raw = format!("{fields:?}");
        if self.preview.0 != format!("{raw}{}", self.secret) {
            let out = self.outgoing(&fields);
            self.settle_secret(&out);
            let text = format!(
                "{}\n{}: {}\n\n{}",
                public::title(&out),
                t("s_mel_etiketten"),
                public::labels(out.fields()).join(" · "),
                public::lines(&out, &public::number_of_secret(&self.secret))
            );
            self.preview = (format!("{raw}{}", self.secret), text);
        }
        &self.preview.1
    }

    // ---------------------------------------------------------- the ways out

    /// The description is spent once the report went out by any way; the box
    /// stays as it is, so a second copy holds the same text.
    fn message_used(&mut self) {
        if self.message.trim().is_empty() {
            return;
        }
        self.message.clear();
        if let Some(shown) = &mut self.shown {
            shown.inputs.message.clear();
        }
    }

    /// The files that go with the report: the images the player attached and, with the switch on, the archive of the
    /// scan images; the same for sending and for the archive.
    fn attachments(
        images: &[(Vec<u8>, ImageKind)],
        scans: Option<(String, ScanFiles)>,
        refinery: &str,
        report: usize,
    ) -> Vec<Attachment> {
        let mut attachments: Vec<Attachment> = send::image_files(images);
        // The scan images take the place that is left, the newest first: they never make a report fail.
        let used: usize = attachments.iter().map(|a| a.data.len()).sum();
        let room = send::SEND_LIMIT.saturating_sub(report + used + ROOM_MARGIN);
        if let Some((who, (folder, own))) = scans
            && let Some(data) =
                versekit_core::signature_scan::sample_archive_within(&who, &folder, &own, refinery, room)
        {
            attachments.push(Attachment {
                // No name in the file name: the relay keeps the names of the files.
                name: versekit_core::signature_scan::ARCHIVE_NAME.to_string(),
                data,
                mime: "application/zip".to_string(),
            });
        }
        attachments
    }

    /// The report with its files as one ZIP for the support: asks where to save it, the Downloads folder first.
    /// It starts with title, kind, area and description; the technical report and the images are in it only with the
    /// switch on, as when sending.
    pub fn save_archive(&mut self, ctx: &egui::Context) {
        if self.archive.is_some() {
            return;
        }
        self.commit_reporter();
        let private = self.send_private;
        let report = if private {
            self.fresh_text(ctx).0
        } else {
            format!("VerseKit {}\n\n{}\n", self.env.version, t("s_mel_zip_ohne_bericht"))
        };
        let text = format!("{}\n\n{report}", self.public_text());
        let images: Vec<(Vec<u8>, ImageKind)> =
            if private { self.pictures.iter().map(|p| (p.data.clone(), p.kind)).collect() } else { Vec::new() };
        let scans = private.then(|| self.scan_files().map(|files| (self.folder_name(), files))).flatten();
        let refinery = versekit_core::refinery_scan::screen::keep_folder(&self.paths);
        let attachments = Self::attachments(&images, scans, &refinery, text.len());
        let stamp = stamp_now();
        let Some(bytes) = send::archive(&text, &stamp, &attachments, &Redactor::new(&self.paths)) else {
            self.say(t("s_di_zip_weg_schwaerzen"), Tone::Bad);
            return;
        };
        let downloads = std::path::Path::new(&self.paths.host.home()).join("Downloads");
        let start = downloads.is_dir().then(|| downloads.to_string_lossy().into_owned());
        let filters: file_dialog::Filters = &[("ZIP", &["zip"])];
        let name = send::archive_name(&stamp);
        let pending = file_dialog::save_file(ctx, &t("s_di_zip_titel"), filters, start.as_deref(), &name);
        self.archive = Some((pending, bytes));
    }

    /// Writes the archive to `target` (with `.zip` added where it lacks it), shows its folder and says so.
    fn write_archive(&mut self, mut target: String, bytes: &[u8]) {
        if !target.to_lowercase().ends_with(".zip") {
            target.push_str(".zip");
        }
        let path = std::path::Path::new(&target);
        let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        match send::save_archive(&target, bytes) {
            Ok(()) => {
                if let Some(folder) = path.parent() {
                    (self.show_folder)(&folder.to_string_lossy());
                }
                self.say(tf("s_di_zip_ok", &[("0", Arg::from(name.as_str()))]), Tone::Good);
            }
            Err(error) => {
                self.say(tf("s_di_zip_weg", &[("0", Arg::from(error.to_string().as_str()))]), Tone::Bad);
            }
        }
    }

    /// The name as it may stand in the archive of the scan images: keys, mail and IP addresses are replaced there too.
    fn folder_name(&self) -> String {
        Redactor::new(&self.paths).redact_name(&self.reporter)
    }

    /// The folder of the taught images of the signature scanner and the files of the templates taught.
    fn scan_files(&self) -> Option<ScanFiles> {
        use versekit_core::signature_scan as scan;
        let own = scan::OwnFiles::in_folder(|name| self.paths.app_file(name));
        let folder =
            std::path::Path::new(&own.shared).parent()?.join(scan::SAMPLE_FOLDER).to_string_lossy().into_owned();
        Some((folder, own))
    }

    /// How many images of the scanners there are (taught signatures, kept refinery readings) and how large they are;
    /// counted again at most every few seconds.
    fn scan_images(&mut self, now: f64) -> usize {
        if now - self.scan_counted >= 5.0 {
            self.scan_counted = now;
            let refinery = versekit_core::refinery_scan::screen::keep_folder(&self.paths);
            let taught = self.scan_files().map(|(folder, _)| {
                versekit_core::signature_scan::samples(&folder).iter().map(|f| format!("{folder}/{f}")).collect()
            });
            let mut all: Vec<String> = taught.unwrap_or_default();
            let kept = versekit_core::refinery_scan::screen::kept_images(&self.paths);
            all.extend(kept.iter().map(|f| format!("{refinery}/{f}")));
            self.scan_count = all.len();
            self.scan_bytes = all.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
        }
        self.scan_count
    }

    fn transport(via: SendVia, host: &versekit_core::paths::Host) -> Result<Arc<dyn Transport>, Failure> {
        match via {
            SendVia::Transport(transport) => Ok(transport),
            SendVia::Network => HttpTransport::new("", host)
                .map(|t| Arc::new(t) as Arc<dyn Transport>)
                .map_err(|_| Failure::Unreachable),
        }
    }

    /// Sends the report on a click: publicly (`publish`) or only to the developer. The click is the consent.
    pub fn send(&mut self, ctx: &egui::Context, publish: bool) {
        if self.sending.is_some() {
            return;
        }
        if !self.target.available() {
            self.not_sent(SendFailure::NoTarget.text(language::current()));
            return;
        }
        if self.title.trim().is_empty() && !(self.kind == Kind::Crash && self.crash.is_some()) {
            self.say(t("s_mel_ohne_titel"), Tone::Bad);
            return;
        }
        // Without a description the first click asks for one; the second sends all the same.
        if self.message.trim().is_empty() && !self.asked_for_text {
            self.asked_for_text = true;
            self.say(t("s_mel_ohne_text"), Tone::Bad);
            return;
        }
        if self.secret.is_empty() {
            self.not_sent(Failure::Unreachable.text(language::current()));
            return;
        }
        self.asked_for_text = false;
        self.commit_reporter();
        if self.list.is_none() && self.set_damaged_aside() {
            return;
        }
        let private = self.send_private;
        let report = if private {
            let (text, was_stale) = self.fresh_text(ctx);
            if was_stale {
                // The box did not show this text yet: let the player read it first.
                self.say(t("s_div_aktualisiert"), Tone::Quiet);
                return;
            }
            text
        } else {
            // The relay wants a report file; with the switch off it holds nothing of this computer.
            format!("VerseKit {}\n\n{}\n", self.env.version, t("s_mel_ohne_bericht"))
        };
        let fields = self.fields();
        let fields = self.outgoing(&fields);
        // Written down before it goes: should the program end now, the secret is not lost. Without that nothing
        // goes: the answers would never reach the player.
        let stored = self.list.clone().and_then(|mut list| {
            let at = list.prepare(&self.secret, &fields.content(), &public::title(&fields), &today())?;
            list.entries[at].text.clone_from(&fields.fields().text);
            list.entries[at].pictures = if private { self.pictures.len() as u64 } else { 0 };
            let secret = list.entries[at].secret.clone();
            list.save(&self.paths).map_err(|error| versekit_core::errors::record("reports.save", &error)).ok()?;
            Some((list, secret))
        });
        let Some((list, secret)) = stored else {
            self.not_sent(t("s_mel_liste_speichern"));
            return;
        };
        self.list = Some(list);
        self.secret = secret;
        let images: Vec<(Vec<u8>, ImageKind)> =
            if private { self.pictures.iter().map(|p| (p.data.clone(), p.kind)).collect() } else { Vec::new() };
        let scans = private.then(|| self.scan_files().map(|files| (self.folder_name(), files))).flatten();
        let refinery = versekit_core::refinery_scan::screen::keep_folder(&self.paths);
        let (target, via, secret, guard) =
            (self.target.clone(), self.via.clone(), self.secret.clone(), self.guard.clone());
        let host = self.paths.host.clone();
        let (sender, receiver) = channel();
        let repaint = ctx.clone();
        let started = std::thread::Builder::new().name("bericht-senden".into()).spawn_with_language(move || {
            writeguard::adopt(&guard);
            let attachments = Self::attachments(&images, scans, &refinery, report.len());
            let name = format!("bericht-{}.txt", stamp_now());
            let result = Self::transport(via, &host).and_then(|transport| {
                reports::send_report(
                    transport.as_ref(),
                    &target,
                    &fields,
                    &secret,
                    publish,
                    (name.as_str(), report.as_str()),
                    &attachments,
                )
            });
            let _ = sender.send(result.map(|mut sent| {
                // Whether it was meant to be public decides the words of the answer.
                sent.reason = sent.reason.or_else(|| (!publish).then(|| "privat".to_string()));
                sent
            }));
            repaint.request_repaint();
        });
        if started.is_ok() {
            self.sending = Some(receiver);
            self.say(t("s_di_ab_laeuft"), Tone::Quiet);
        } else {
            self.not_sent(Failure::Unreachable.text(language::current()));
        }
    }

    /// A report did not go out: says why and offers it as an archive.
    fn not_sent(&mut self, why: String) {
        self.zip_offered = true;
        self.say(why, Tone::Bad);
    }

    /// Whether the run keeps off the net: then only a receiver on this computer is reached.
    fn offline(&self) -> bool {
        let off = self.paths.host.var(versekit_core::envvars::ENV_NO_NET).is_some_and(|v| !v.is_empty() && v != "0");
        off && !self.target.address().is_some_and(|address| address.starts_with("http://"))
    }

    /// The archive stands under the buttons only where sending did not work or cannot work.
    fn offers_zip(&self) -> bool {
        // The pictures of the website are drawn with the net off: they show the usual view.
        self.zip_offered || !self.can_send() || (self.offline() && !self.preview_only)
    }

    fn sent(&mut self, result: Result<Sent, Failure>) {
        match result {
            Ok(sent) => {
                if let Some(list) = &mut self.list {
                    if let Some(at) = list.entries.iter().position(|e| e.secret == self.secret) {
                        list.arrived(at, &sent);
                    }
                    // Nothing can have been answered yet: the next question is due in a few hours.
                    list.asked = unix_now();
                    if let Err(error) = list.save(&self.paths) {
                        versekit_core::errors::record("reports.save", &error);
                    }
                }
                let key = match sent.reason.as_deref() {
                    _ if sent.duplicate => "s_mel_ok_doppelt",
                    Some("aus") => "s_mel_ok_aus",
                    Some("limit") => "s_mel_ok_limit",
                    _ if sent.published => "s_mel_ok_oeffentlich",
                    _ => "s_mel_ok_privat",
                };
                self.say(tf(key, &[("0", Arg::from(sent.number.as_str()))]), Tone::Good);
                self.zip_offered = false;
                // Only after success: if sending fails everything stays, the player may want to try again.
                self.message_used();
                self.title.clear();
                self.pictures.clear();
                self.often = None;
                if self.crash.take().is_some() {
                    self.kind = Kind::Bug;
                }
                self.secret = public::new_secret().unwrap_or_default();
            }
            Err(failure) => {
                let reason = failure.text(language::current());
                self.not_sent(tf("s_di_ab_weg", &[("0", Arg::from(reason.as_str()))]));
            }
        }
    }

    // ---------------------------------------------------------- the own reports

    /// The time until the program may ask on its own again; `None` without a sent report or a target.
    pub fn next_ask_in(&self) -> Option<Duration> {
        let list = self.list.as_ref().filter(|list| list.entries.iter().any(|e| e.sent && !e.gone))?;
        let wait = list.asked.saturating_add(reports::ASK_EVERY).saturating_sub(unix_now());
        self.target.available().then(|| Duration::from_secs(u64::try_from(wait).unwrap_or(0).max(60)))
    }

    /// Shows "Meine Meldungen", opened at the newest report with an unread answer.
    pub fn show_reports(&mut self) {
        self.tab = 1;
        let unread = self.list.as_ref().and_then(|list| list.entries.iter().find(|e| e.unread()));
        if let Some(number) = unread.map(|e| e.number.clone()) {
            self.open_report(&number);
            self.jump = Some(number);
        } else if self.list.as_ref().is_some_and(|list| list.entries.iter().any(is_finished)) {
            self.set_done_open(true);
        }
    }

    /// Asks the relay for state and answers of the own reports.
    fn ask(&mut self, ctx: &egui::Context) {
        let Some(list) = &mut self.list else { return };
        let wanted = list.to_ask(unix_now());
        if wanted.is_empty() || self.asking.is_some() || !self.target.available() {
            return;
        }
        // Noted before the answer: a relay that does not answer is not asked again at every frame.
        list.asked = unix_now();
        self.request(ctx, wanted);
    }

    /// Asks for the one report that stands open without its conversation (after a start of the program only the list
    /// is there). The time of the next look for all reports stays as it is.
    fn fetch(&mut self, ctx: &egui::Context, number: &str) {
        if self.asking.is_some() || !self.target.available() || self.unfetched.contains_key(number) {
            return;
        }
        let entry = self.list.as_ref().and_then(|list| list.entries.iter().find(|e| e.number == number));
        let Some(wanted) = entry.map(|e| vec![vec![(e.number.clone(), e.secret.clone())]]) else { return };
        self.fetching = Some(number.to_string());
        self.request(ctx, wanted);
    }

    fn request(&mut self, ctx: &egui::Context, wanted: Vec<Vec<(String, String)>>) {
        let (target, via, host) = (self.target.clone(), self.via.clone(), self.paths.host.clone());
        let (sender, receiver) = channel();
        let repaint = ctx.clone();
        let started = std::thread::Builder::new().name("meldungen-fragen".into()).spawn_with_language(move || {
            let result = match Self::transport(via, &host) {
                Ok(transport) => reports::status_all(transport.as_ref(), &target, &wanted),
                Err(failure) => (Vec::new(), Some(failure)),
            };
            let _ = sender.send(result);
            repaint.request_repaint();
        });
        if started.is_ok() {
            self.asking = Some(receiver);
        } else if let Some(number) = self.fetching.take() {
            self.unfetched.insert(number, Failure::Unreachable.text(language::current()));
        }
    }

    fn answered(&mut self, talks: Vec<Talk>, failure: Option<Failure>) {
        let fetched = self.fetching.take();
        if let Some(number) = &fetched
            && !talks.iter().any(|talk| talk.known && &talk.number == number)
        {
            let reason = failure.as_ref().map_or_else(String::new, |f| f.text(language::current()));
            self.unfetched.insert(number.clone(), reason);
        }
        if let Some(failure) = failure {
            // What was asked for one opened report is said in its card.
            if self.tab == 1 && fetched.is_none() {
                self.say(failure.text(language::current()), Tone::Bad);
            }
            if talks.is_empty() {
                return;
            }
        }
        if let Some(list) = &mut self.list {
            let looked = list.asked;
            list.take(&talks, unix_now());
            if fetched.is_some() {
                list.asked = looked;
            }
            if let Err(error) = list.save(&self.paths) {
                versekit_core::errors::record("reports.save", &error);
            }
        }
        for talk in talks.into_iter().filter(|talk| talk.known) {
            self.unfetched.remove(&talk.number);
            self.talks.insert(talk.number.clone(), talk);
        }
    }

    /// Sends the answer under the opened report.
    pub fn send_reply(&mut self, ctx: &egui::Context) {
        let text = self.reply_text.trim().to_string();
        if self.replying.is_some() || (text.is_empty() && self.reply_pictures.is_empty()) {
            return;
        }
        if !self.target.available() {
            self.say(Failure::NoTarget.text(language::current()), Tone::Bad);
            return;
        }
        let Some(number) = self.chosen.clone() else { return };
        let Some(list) = &mut self.list else { return };
        let Some(at) = list.entries.iter().position(|e| e.number == number) else { return };
        // The same id for a second attempt with the same text and images: it appears once.
        let data: Vec<Vec<u8>> = self.reply_pictures.iter().map(|p| p.data.clone()).collect();
        let Some(id) = list.reply_id(at, &text, &data) else { return };
        let secret = list.entries[at].secret.clone();
        // The answer will be the next own message of the conversation.
        let own = self.talks.get(&number).map(|talk| talk.messages.iter().filter(|m| !m.from_developer).count());
        self.reply_note = own.map(|place| (place as u64, self.reply_pictures.len() as u64));
        if let Err(error) = list.save(&self.paths) {
            versekit_core::errors::record("reports.save", &error);
        }
        let images: Vec<(Vec<u8>, ImageKind)> = self.reply_pictures.iter().map(|p| (p.data.clone(), p.kind)).collect();
        let (target, via, host) = (self.target.clone(), self.via.clone(), self.paths.host.clone());
        let lang = language::current();
        let redactor = Redactor::new(&self.paths).with_names(&[self.reporter.as_str()]);
        let sent_for = (number.clone(), text.clone());
        let (sender, receiver) = channel();
        let repaint = ctx.clone();
        let started = std::thread::Builder::new().name("antwort-senden".into()).spawn_with_language(move || {
            let images = send::image_files(&images);
            let result = Self::transport(via, &host).and_then(|transport| {
                let report = (number.as_str(), secret.as_str());
                reports::reply(transport.as_ref(), &target, report, (&id, &text), &images, lang, &redactor)
            });
            let _ = sender.send(result);
            repaint.request_repaint();
        });
        if started.is_ok() {
            self.replying = Some((sent_for.0, sent_for.1, receiver));
        }
    }

    fn replied(&mut self, ctx: &egui::Context, number: &str, draft: &str, result: Result<(), Failure>) {
        match result {
            Ok(()) => {
                if let Some(list) = &mut self.list
                    && let Some(at) = list.entries.iter().position(|e| e.number == number)
                {
                    list.replied(at);
                    if let Some((place, count)) = self.reply_note.take() {
                        list.entries[at].note_reply_pictures(place, count);
                    }
                    if let Err(error) = list.save(&self.paths) {
                        versekit_core::errors::record("reports.save", &error);
                    }
                }
                // Only the draft that went is spent: the player may have opened another report meanwhile.
                if self.chosen.as_deref() == Some(number) && self.reply_text.trim() == draft {
                    self.reply_text.clear();
                    self.reply_pictures.clear();
                } else if self.drafts.get(number).is_some_and(|(text, _)| text.trim() == draft) {
                    self.drafts.remove(number);
                }
                self.say(t("s_mel_antwort_ok"), Tone::Good);
                self.ask(ctx);
            }
            Err(failure) => {
                let reason = failure.text(language::current());
                self.say(tf("s_di_ab_weg", &[("0", Arg::from(reason.as_str()))]), Tone::Bad);
            }
        }
    }

    /// Opens a report of the list; an answer begun under the one left stays with it.
    fn open_report(&mut self, number: &str) {
        if self.chosen.as_deref() != Some(number) {
            self.close_report();
            self.chosen = Some(number.to_string());
            let entry = self.list.as_ref().and_then(|list| list.entries.iter().find(|e| e.number == number));
            self.chosen_done = entry.is_some_and(is_finished);
            if let Some((text, pictures)) = self.drafts.remove(number) {
                self.reply_text = text;
                self.reply_pictures = pictures;
            }
            self.notice = None;
        }
    }

    fn set_done_open(&mut self, open: bool) {
        self.done_open = open;
        self.paths.set_setting(DONE_OPEN_SETTING, Value::Bool(open));
    }

    /// Closes the opened report; its begun answer stays with it.
    fn close_report(&mut self) {
        let left = (std::mem::take(&mut self.reply_text), std::mem::take(&mut self.reply_pictures));
        if let Some(old) = self.chosen.take()
            && (!left.0.is_empty() || !left.1.is_empty())
        {
            self.drafts.insert(old, left);
        }
        self.notice = None;
    }

    /// The opened report is closed and the player has it in front: the overlay stops saying so.
    fn see_end(&mut self) {
        let (Some(list), Some(number)) = (&mut self.list, &self.chosen) else { return };
        if let Some(at) = list.entries.iter().position(|e| &e.number == number)
            && list.see_end(at)
            && let Err(error) = list.save(&self.paths)
        {
            versekit_core::errors::record("reports.save", &error);
        }
    }

    fn mark_read(&mut self) {
        let (Some(list), Some(number)) = (&mut self.list, &self.chosen) else { return };
        if let Some(at) = list.entries.iter().position(|e| &e.number == number)
            && list.entries[at].unread()
        {
            list.read(at);
            if let Err(error) = list.save(&self.paths) {
                versekit_core::errors::record("reports.save", &error);
            }
        }
    }
}

/// Seconds since 1970.
fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .unwrap_or(0)
}

/// `YYYY-MM-DD-HHMM` of now, for the file name of the report.
fn stamp_now() -> String {
    formats::local_time(unix_now()).map(|time| formats::strftime("%Y-%m-%d-%H%M", &time)).unwrap_or_default()
}

/// `YYYY-MM-DD` of today.
fn today() -> String {
    formats::local_time(unix_now()).map(|time| formats::strftime("%Y-%m-%d", &time)).unwrap_or_default()
}

/// `YYYY-MM-DD` as the language writes a date.
fn day(date: &str, lang: Lang) -> String {
    match date.split('-').collect::<Vec<_>>()[..] {
        [year, month, day] if lang == Lang::De => format!("{day}.{month}.{year}"),
        _ => date.to_string(),
    }
}

/// The time of a message (`2026-12-31T15:40:00Z`, UTC) in the time of this computer.
fn when(at: &str, lang: Lang) -> String {
    let parts: Vec<i64> = at.split(['-', 'T', ':', 'Z', '.']).filter_map(|p| p.parse().ok()).collect();
    let [year, month, day, hour, minute, second, ..] = parts[..] else { return at.to_string() };
    // Days since 1970 of a date of the Gregorian calendar.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second;
    formats::date_time(lang, seconds as f64)
}

/// A size in MB with one place.
fn megabytes(bytes: u64, lang: Lang) -> String {
    let text = format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0));
    if lang == Lang::De { text.replace('.', ",") } else { text }
}

// ------------------------------------------------------------ the page

fn small(ui: &mut Ui, text: &str, tone: egui::Color32) {
    widgets::reading(ui, RichText::new(text).small().color(tone));
}

/// A row with name and hint above, the control full width below.
fn wide_row<R>(ui: &mut Ui, scheme: &Scheme, name: &str, hint: &str, control: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add(egui::Label::new(name).wrap());
    if !hint.is_empty() {
        small(ui, hint, color(scheme.sub));
    }
    ui.add_space(4.0);
    let inner = control(ui);
    ui.add_space(GAP);
    inner
}

/// A drop-down behind its name; the position picked.
fn choice_row(ui: &mut Ui, salt: &str, name: &str, words: &[String], chosen: usize) -> usize {
    let mut picked = chosen.min(words.len().saturating_sub(1));
    ui.horizontal(|row| {
        let height = row.spacing().interact_size.y;
        row.allocate_ui_with_layout(
            egui::vec2(NAME_WIDTH, height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(NAME_WIDTH);
                ui.label(name);
            },
        );
        let shown = words.get(picked).cloned().unwrap_or_default();
        let answer = egui::ComboBox::from_id_salt(("meldung", salt))
            .selected_text(shown.as_str())
            .width(row.available_width() - crate::layout::SAFETY)
            .truncate()
            .show_ui(row, |list| {
                for (at, word) in words.iter().enumerate() {
                    list.selectable_value(&mut picked, at, word);
                }
            });
        widgets::name_combo(&answer.response, name, &shown);
    });
    ui.add_space(4.0);
    picked
}

/// The attached images with a button to take each away again; the position to take away.
fn picture_list(ui: &mut Ui, scheme: &Scheme, pictures: &[Picture]) -> Option<usize> {
    let mut gone = None;
    for (index, picture) in pictures.iter().enumerate() {
        // The button first: a long file name then takes what is left and is cut.
        ui.horizontal(|row| {
            let meaning = tf("s_di_bild_weg", &[("0", Arg::from(picture.name.as_str()))]);
            let remove = widgets::icon_button(row, scheme, "x", &meaning);
            remove.widget_info(|| WidgetInfo::labeled(Role::Button, true, &meaning));
            if remove.clicked() {
                gone = Some(index);
            }
            row.add(egui::Label::new(&picture.name).truncate());
        });
    }
    gone
}

fn notice_line(ui: &mut Ui, scheme: &Scheme, state: &DiagnoseState) {
    // The notice "sending" is the line beside the button while it lasts.
    let sending_line = state.is_sending().then(|| t("s_di_ab_laeuft"));
    if let Some((text, tone)) = state.notice.as_ref().filter(|(text, _)| sending_line.as_ref() != Some(text)) {
        let tone = match tone {
            Tone::Good => scheme.accent,
            Tone::Bad => scheme.red_text(),
            Tone::Quiet => scheme.sub,
        };
        small(ui, text, color(tone));
    }
}

/// The page.
pub fn show(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState) {
    let now = ui.input(|i| i.time);
    if now - state.last_shown > REOPEN_SECONDS {
        state.opened();
    }
    state.last_shown = now;
    state.tick(ui.ctx());
    state.background(ui.ctx());
    let sub = color(scheme.sub);
    let new = t("s_mel_reiter_neu");
    let mine = if state.unread() { format!("{} •", t("s_mel_reiter_meine")) } else { t("s_mel_reiter_meine") };
    if widgets::tab_bar(ui, scheme, &[&new, &mine], &mut state.tab) {
        state.notice = None;
    }
    ui.add_space(GAP);
    match (state.target.address(), state.can_send()) {
        (_, false) => small(ui, &state.off_text(), sub),
        (Some(address), true) if address.starts_with("http://") => small(ui, &t("s_div_ziel_lokal"), sub),
        (Some(address), true) if address != versekit_core::redact::RELAY => {
            small(ui, &tf("s_div_ziel_fremd", &[("0", Arg::from(address))]), color(scheme.red_text()));
        }
        _ => {}
    }
    if let Some(receiver) = &state.receiver {
        let seen = receiver.received();
        let line = match seen.last() {
            None => t("s_div_empfaenger_leer"),
            Some(&(bytes, files)) => {
                let args = [("0", Arg::from(seen.len())), ("1", Arg::from(bytes)), ("2", Arg::from(files))];
                tf("s_div_empfaenger", &args)
            }
        };
        small(ui, &line, sub);
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
    if state.tab == 0 {
        crate::layout::columns_or_stack_loose(ui, COLUMN, 2, |ui, column| {
            if column == 0 {
                input_card(ui, scheme, state);
                ui.add_space(GAP);
                send_card(ui, scheme, state);
            } else {
                public_card(ui, scheme, state);
                ui.add_space(GAP);
                private_card(ui, scheme, state);
            }
        });
    } else {
        reports_tab(ui, scheme, state);
    }
    ui.add_space(GAP);
}

/// The question over the description, its hint, for each kind.
fn text_words(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Bug => ("s_mel_text_fehler", "s_mel_text_fehler_h"),
        Kind::Data => ("s_mel_text_daten", "s_mel_text_daten_h"),
        Kind::Wish => ("s_mel_text_wunsch", "s_mel_text_wunsch_h"),
        Kind::Question => ("s_mel_text_frage", "s_mel_text_frage_h"),
        Kind::Translation => ("s_mel_text_uebersetzung", "s_mel_text_uebersetzung_h"),
        Kind::Crash => ("s_mel_text_absturz", "s_mel_text_absturz_h"),
    }
}

fn kind_word(kind: Kind) -> String {
    t(match kind {
        Kind::Bug => "s_mel_art_fehler",
        Kind::Data => "s_mel_art_daten",
        Kind::Wish => "s_mel_art_wunsch",
        Kind::Question => "s_mel_art_frage",
        Kind::Translation => "s_mel_art_uebersetzung",
        Kind::Crash => "s_mel_art_absturz",
    })
}

fn input_card(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState) {
    let now = ui.input(|i| i.time);
    widgets::card(ui, scheme, |ui| {
        widgets::card_title(ui, scheme, &t("s_mel_karte_angaben"));
        let mut kinds = Kind::CHOICES.to_vec();
        if state.crash.is_some() {
            kinds.push(Kind::Crash);
        }
        let words: Vec<String> = kinds.iter().map(|k| kind_word(*k)).collect();
        let at = kinds.iter().position(|k| *k == state.kind).unwrap_or(0);
        let picked = choice_row(ui, "art", &t("s_mel_art"), &words, at);
        if kinds[picked] != state.kind {
            state.kind = kinds[picked];
            state.last_edit = now;
        }
        let areas: Vec<String> = (0..public::AREAS.len()).map(|a| public::area_name(a, language::current())).collect();
        state.area = choice_row(ui, "bereich", &t("s_mel_bereich"), &areas, state.area);
        if state.kind == Kind::Bug {
            let mut words = vec![t("s_mel_oft_offen")];
            words.extend(["s_mel_oft_immer", "s_mel_oft_manchmal", "s_mel_oft_einmal"].map(t));
            let at = state.often.and_then(|o| Often::CHOICES.iter().position(|c| *c == o)).map_or(0, |p| p + 1);
            let picked = choice_row(ui, "wie-oft", &t("s_mel_wie_oft"), &words, at);
            state.often = picked.checked_sub(1).map(|p| Often::CHOICES[p]);
        }
        if let Some((message, _)) = &state.crash
            && state.kind == Kind::Crash
        {
            small(ui, &tf("s_mel_absturz", &[("0", Arg::from(message.as_str()))]), color(scheme.sub));
        }
        ui.add_space(4.0);
        let title_name = t("s_mel_titel");
        wide_row(ui, scheme, &title_name, "", |ui| {
            let hint = t("s_mel_titel_hint");
            let edit = widgets::text_field(&mut state.title, &hint, scheme)
                .char_limit(public::TITLE_MAX)
                .desired_width(f32::INFINITY);
            ui.add(edit);
        });
        let (question, hint) = text_words(state.kind);
        let question = t(question);
        wide_row(ui, scheme, &question, &t(hint), |ui| {
            let edit = widgets::text_area(&mut state.message, &question, scheme)
                .char_limit(public::TEXT_MAX)
                .desired_rows(4)
                .desired_width(f32::INFINITY);
            if ui.add(edit).changed() {
                state.last_edit = now;
            }
            if state.kind == Kind::Question && widgets::external_link(ui, scheme, &t("s_mel_faq")).clicked() {
                let page = if language::current() == Lang::En { "en/fragen/" } else { "fragen/" };
                (state.open_url)(&format!("https://versekit.xharig.com/{page}"));
            }
        });
        let name_hint = t("s_pl_melder");
        wide_row(ui, scheme, &t("s_melder"), "", |ui| {
            let before = state.reporter.clone();
            let response =
                ui.add(widgets::text_field(&mut state.reporter, &name_hint, scheme).desired_width(f32::INFINITY));
            if response.changed() && state.reporter != before {
                state.last_edit = now;
            }
            if response.lost_focus() {
                state.commit_reporter();
            }
            let mut name_public = state.name_public;
            if widgets::switch_row(ui, scheme, &t("s_mel_name_oeffentlich"), &mut name_public).changed() {
                state.set_name_public(name_public);
            }
            if state.name_public && public::claims_owner(&state.reporter) {
                small(ui, &t("s_mel_name_nicht"), color(scheme.sub));
            }
        });
        ui.horizontal_wrapped(|row| {
            let word = t("s_di_bild_waehlen");
            if row.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("image-plus")).clicked() {
                state.choose_image(row.ctx(), false);
            }
        });
        let hint = tf("s_mel_bild_hint", &[("0", Arg::from(send::IMAGE_LIMIT))]);
        small(ui, &hint, color(scheme.sub));
        if let Some(index) = picture_list(ui, scheme, &state.pictures) {
            state.remove_picture(index);
        }
    });
}

fn send_card(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState) {
    widgets::card(ui, scheme, |ui| {
        widgets::card_title(ui, scheme, &t("s_mel_karte_senden"));
        let mut private = state.send_private;
        if widgets::switch_row(ui, scheme, &t("s_mel_privat_schalter"), &mut private).changed() {
            state.set_private(private);
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|row| {
            // No target: the buttons are locked, with the reason, instead of answering only after a click.
            let off = (!state.can_send()).then(|| state.off_text());
            // While a report is on its way the buttons are locked too: a second click would be lost.
            let running = t("s_di_ab_laeuft");
            let blocked = off.as_deref().or(state.is_sending().then_some(running.as_str()));
            let public_word = t("s_mel_oeffentlich");
            let button = widgets::Button::new(&public_word, ButtonKind::Danger, scheme).icon("send").blocked(blocked);
            if row.add(button).clicked() {
                state.send(row.ctx(), true);
            }
            let private_word = t("s_mel_privat");
            let button =
                widgets::Button::new(&private_word, ButtonKind::Strong, scheme).icon("shield-check").blocked(blocked);
            if row.add(button).clicked() {
                state.send(row.ctx(), false);
            }
            // The line stands next to the button that was clicked.
            if state.is_sending() {
                widgets::loading(row, scheme, &t("s_di_ab_laeuft"));
            }
        });
        notice_line(ui, scheme, state);
        if state.offers_zip() && !state.is_sending() {
            ui.add_space(4.0);
            small(ui, &t("s_mel_zip_hinweis"), color(scheme.sub));
            let word = t("s_di_zip");
            if ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("download")).clicked() {
                state.save_archive(ui.ctx());
            }
        }
        ui.add_space(4.0);
        small(ui, &t("s_mel_unten"), color(scheme.sub));
    });
}

fn public_card(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState) {
    widgets::card(ui, scheme, |ui| {
        widgets::card_title(ui, scheme, &t("s_mel_karte_oeff"));
        small(ui, &t("s_mel_oeff_h"), color(scheme.sub));
        let mut text: &str = state.public_text();
        ui.add(
            egui::TextEdit::multiline(&mut text)
                .font(TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .lock_focus(false),
        );
    });
}

fn private_card(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState) {
    let scans = state.scan_images(ui.input(|i| i.time));
    widgets::card(ui, scheme, |ui| {
        widgets::card_title(ui, scheme, &t("s_mel_karte_privat"));
        let sub = color(scheme.sub);
        if !state.send_private {
            small(ui, &t("s_mel_privat_aus"), sub);
            return;
        }
        small(ui, &t("s_mel_privat_h"), sub);
        report_box(ui, scheme, state);
        let lang = language::current();
        if !state.pictures.is_empty() {
            let bytes: usize = state.pictures.iter().map(|p| p.data.len()).sum();
            let args = [("0", Arg::from(state.pictures.len())), ("1", Arg::from(megabytes(bytes as u64, lang)))];
            small(ui, &tf("s_mel_dabei_bilder", &args), sub);
        }
        if scans > 0 {
            let args = [("0", Arg::from(scans)), ("1", Arg::from(megabytes(state.scan_bytes, lang)))];
            small(ui, &tf("s_mel_dabei_scan", &args), sub);
        }
        ui.add_space(GAP);
        widgets::status_box(ui, scheme, scheme.accent, "shield-check", &t("s_di_sicher"), &t("s_div_sicher_h"));
    });
}

/// The report in a read-only box that scrolls both ways.
fn report_box(ui: &mut Ui, scheme: &Scheme, state: &DiagnoseState) {
    let font = TextStyle::Monospace.resolve(ui.style());
    let height = ui.fonts_mut(|f| f.row_height(&font)) * BOX_ROWS + 24.0;
    let name = t("s_div_bericht_name");
    let Some(shown) = &state.shown else {
        widgets::loading(ui, scheme, &t("s_div_wird_gebaut"));
        return;
    };
    let mut text: &str = &shown.text;
    crate::widgets::scroll_area(
        ui,
        scheme,
        egui::ScrollArea::both()
            .id_salt("bericht-kasten")
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false]),
        |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut text)
                    .font(TextStyle::Monospace)
                    .hint_text(RichText::new(&name))
                    .desired_width(f32::INFINITY)
                    .desired_rows(BOX_ROWS as usize)
                    .lock_focus(false),
            );
        },
    );
    small(ui, &tf("s_div_fertig_in", &[("0", Arg::Int(i64::try_from(shown.millis).unwrap_or(0)))]), color(scheme.sub));
}

/// The state of a report as a word and its color.
/// The word, the colour and the icon of the state of a report.
fn state_of(entry: &reports::Entry, scheme: &Scheme) -> (String, versekit_core::theme::Color, Option<&'static str>) {
    let (key, tone, icon) = if !entry.sent {
        ("s_mel_nicht_gesendet", scheme.red_text(), None)
    } else if entry.closed {
        ("s_mel_erledigt", scheme.good, Some("circle-check"))
    } else if entry.working {
        ("s_mel_arbeit", scheme.yellow, None)
    } else {
        ("s_mel_offen", scheme.red_text(), None)
    };
    (t(key), tone, icon)
}

/// Whether a report stands among the finished ones: done, and no answer waits to be read.
fn is_finished(entry: &reports::Entry) -> bool {
    entry.sent && entry.closed && !entry.unread()
}

/// "Meine Meldungen": the bar that asks for answers, below it the reports, each in its own block.
fn reports_tab(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState) {
    let sub = color(scheme.sub);
    let Some(list) = &state.list else {
        widgets::card(ui, scheme, |ui| small(ui, &t("s_mel_liste_unlesbar"), color(scheme.red_text())));
        return;
    };
    if list.entries.is_empty() {
        widgets::card(ui, scheme, |ui| widgets::empty_state(ui, scheme, "bug", &t("s_mel_liste_leer")));
        return;
    }
    // The opened report keeps its group while it is open, whatever happens to it meanwhile.
    let (done, current): (Vec<_>, Vec<_>) = list.entries.iter().partition(|entry| {
        if state.chosen.as_deref() == Some(entry.number.as_str()) { state.chosen_done } else { is_finished(entry) }
    });
    let numbers = |group: Vec<&reports::Entry>| group.into_iter().map(|e| e.number.clone()).collect::<Vec<_>>();
    let (current, done) = (numbers(current), numbers(done));
    let asked = list.asked;
    // The bar stands above the scrolling list, so it stays where it is.
    ui.horizontal_wrapped(|row| {
        let word = t("s_mel_nachsehen");
        // The row is as high as its button from the start, so the time stands at the middle of it.
        row.set_row_height(widgets::icon_button_size(row, scheme, ButtonKind::Normal, &word).y);
        if row.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("rotate-cw")).clicked() {
            state.ask(row.ctx());
        }
        if state.asking.is_some() {
            widgets::spinner(row, scheme, None);
        }
        if asked > 0 {
            let time = formats::date_time(language::current(), asked as f64);
            // One piece that moves to the next line as a whole, so it stands at the middle of the button.
            let line = RichText::new(tf("s_mel_zuletzt", &[("0", Arg::from(time))])).small().color(sub);
            row.add(egui::Label::new(line).extend());
        }
    });
    notice_line(ui, scheme, state);
    ui.add_space(GAP);
    let room = crate::layout::list_room(ui, ui.spacing().interact_size.y);
    let area = egui::ScrollArea::vertical()
        .id_salt("meine-meldungen")
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, true]);
    widgets::scroll_area(ui, scheme, area, |ui| {
        ui.set_max_width(ui.available_width() - crate::layout::SAFETY);
        report_blocks(ui, scheme, state, &current);
        if !done.is_empty() {
            let label = tf("s_mel_erledigt_gruppe", &[("0", Arg::from(done.len()))]);
            if done_head(ui, scheme, &label, state.done_open) {
                state.set_done_open(!state.done_open);
            }
            if state.done_open {
                ui.add_space(6.0);
                report_blocks(ui, scheme, state, &done);
            }
        }
    });
}

fn report_blocks(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState, numbers: &[String]) {
    // Looked up once more for every block: one of them may open another one.
    for number in numbers {
        let entry = state.list.as_ref().and_then(|list| list.entries.iter().find(|e| &e.number == number));
        if let Some(entry) = entry.cloned() {
            report_block(ui, scheme, state, &entry);
            ui.add_space(6.0);
        }
    }
}

/// The head of the finished reports: an arrow and "Erledigt (n)"; true when it was clicked.
fn done_head(ui: &mut Ui, scheme: &Scheme, label: &str, open: bool) -> bool {
    const ARROW: f32 = 14.0;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, color(scheme.fg));
    let size = egui::vec2(galley.size().x + ARROW + 8.0, galley.size().y + 8.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_expanded(open));
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect.expand(3.0), crate::control_radius(scheme), color(scheme.hover));
        }
        let arrow = if open { "chevron-down" } else { "chevron-right" };
        let place = egui::Rect::from_center_size(
            egui::pos2(rect.left() + ARROW / 2.0, rect.center().y),
            egui::Vec2::splat(ARROW),
        );
        if let Some(image) = crate::icons::themed(arrow, scheme, versekit_core::theme::IconTint::Normal, ARROW) {
            image.paint_at(ui, place);
        }
        let at = egui::pos2(rect.left() + ARROW + 8.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(at, galley, color(scheme.fg));
    }
    widgets::focus_ring(ui, &response, scheme, crate::control_radius(scheme));
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// One report: its head, and below it the conversation while it is open.
fn report_block(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState, entry: &reports::Entry) {
    let open = state.chosen.as_deref() == Some(entry.number.as_str());
    let stroke =
        if open { egui::Stroke::new(1.5, color(scheme.accent)) } else { egui::Stroke::new(1.0, color(scheme.line)) };
    let shown = egui::Frame::new()
        .fill(color(scheme.surface))
        .stroke(stroke)
        .corner_radius(crate::box_radius(scheme))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let head = report_head(ui, scheme, entry, open);
            if open {
                ui.add_space(GAP);
                conversation(ui, scheme, state, entry);
            }
            head
        });
    let head = shown.inner;
    if let Some((_, before)) = state.hold.take_if(|(number, _)| number == &entry.number) {
        // Blocks above it closed or opened: the list is moved so that the head has not moved.
        ui.scroll_with_delta_animation(egui::vec2(0.0, before - head.rect.top()), egui::style::ScrollAnimation::none());
    }
    if state.jump.as_deref() == Some(entry.number.as_str()) {
        state.jump = None;
        ui.scroll_to_rect_animation(shown.response.rect, Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
        ui.ctx().request_repaint();
    }
    if head.clicked() {
        if open {
            state.close_report();
        } else {
            state.open_report(&entry.number);
        }
        state.hold = Some((entry.number.clone(), head.rect.top()));
        ui.ctx().request_repaint();
    }
}

/// So much room a title keeps beside the marks of the state; below that they go under it.
const TITLE_ROOM: f32 = 180.0;

/// The head of a report, the whole of it one button: the arrow, the title with number, date and version below it,
/// and the state at the right end.
fn report_head(ui: &mut Ui, scheme: &Scheme, entry: &reports::Entry, open: bool) -> egui::Response {
    const ARROW: f32 = 14.0;
    const SPACE: f32 = 8.0;
    const MARK_ICON: f32 = 12.0;
    const PAD: egui::Vec2 = egui::vec2(6.0, 2.0);
    let (title, version) = entry.title_and_version();
    let mut meta = format!("{} · {}", entry.number, day(&entry.date, language::current()));
    if let Some(version) = version {
        meta = format!("{meta} · {version}");
    }
    let small_font = egui::TextStyle::Small.resolve(ui.style());
    let (state_word, tone, state_icon) = state_of(entry, scheme);
    // (word, colour, filled, icon), the state always last at the right. A new answer is filled and neutral, so it
    // is not taken for the green of a finished report.
    let mut marks = Vec::new();
    if entry.unread() {
        marks.push((t("s_mel_neu_antwort"), scheme.fg, true, Some("bell")));
    }
    if entry.sent && !entry.public {
        marks.push((t("s_mel_nur_privat"), scheme.sub, false, None));
    }
    marks.push((state_word, tone, false, state_icon));
    let spoken = std::iter::once(title.to_string())
        .chain(std::iter::once(meta.clone()))
        .chain(marks.iter().map(|m| m.0.clone()))
        .collect::<Vec<_>>()
        .join(", ");
    let galleys: Vec<_> = marks
        .into_iter()
        .map(|(word, tone, filled, icon)| {
            let ink = if filled { scheme.bg } else { tone };
            (ui.painter().layout_no_wrap(word, small_font.clone(), color(ink)), tone, filled, icon)
        })
        .collect();
    let width = ui.available_width();
    let icon_room = |icon: Option<&str>| if icon.is_some() { MARK_ICON + 4.0 } else { 0.0 };
    let marks_width: f32 = galleys.iter().map(|g| g.0.size().x + 2.0 * PAD.x + icon_room(g.3)).sum::<f32>()
        + SPACE * galleys.len().saturating_sub(1) as f32;
    let mark_height = galleys.iter().map(|g| g.0.size().y + 2.0 * PAD.y).fold(0.0, f32::max);
    let indent = ARROW + SPACE;
    let beside = width - indent - marks_width - SPACE >= TITLE_ROOM;
    let text_width = (width - indent - if beside { marks_width + SPACE } else { 0.0 }).max(1.0);
    let body_font = egui::TextStyle::Body.resolve(ui.style());
    let title = ui.painter().layout(title.to_string(), body_font, color(scheme.fg), text_width);
    let meta = ui.painter().layout(meta, small_font, color(scheme.sub), text_width);
    let mut height = title.size().y + meta.size().y + 2.0;
    if !beside {
        height += mark_height + 4.0;
    }
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height.max(mark_height)), egui::Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &spoken));
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_expanded(open));
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            ui.painter().rect_filled(rect.expand(3.0), crate::control_radius(scheme), color(scheme.hover));
        }
        let arrow = if open { "chevron-down" } else { "chevron-right" };
        let tint = if response.hovered() {
            versekit_core::theme::IconTint::Hover
        } else {
            versekit_core::theme::IconTint::Normal
        };
        let place = egui::Rect::from_min_size(
            rect.min + egui::vec2(0.0, (title.rows.first().map_or(ARROW, |row| row.height()) - ARROW) / 2.0),
            egui::Vec2::splat(ARROW),
        );
        if let Some(image) = crate::icons::themed(arrow, scheme, tint, ARROW) {
            image.paint_at(ui, place);
        }
        let mut at = rect.min + egui::vec2(indent, 0.0);
        let title_height = title.size().y;
        ui.painter().galley(at, title, color(scheme.fg));
        at.y += title_height + 2.0;
        let meta_height = meta.size().y;
        ui.painter().galley(at, meta, color(scheme.sub));
        // At the right end, on the line of the title, or on a line of their own where the room is short.
        let top = if beside { rect.top() } else { at.y + meta_height + 4.0 };
        let mut right = rect.right();
        for (galley, tone, filled, icon) in galleys.into_iter().rev() {
            let size = galley.size() + 2.0 * PAD + egui::vec2(icon_room(icon), 0.0);
            let mark = egui::Rect::from_min_size(egui::pos2(right - size.x, top), size);
            let radius = crate::control_radius(scheme);
            if filled {
                ui.painter().rect_filled(mark, radius, color(tone));
            } else {
                let line = egui::Stroke::new(1.0, color(tone));
                ui.painter().rect_stroke(mark, radius, line, egui::StrokeKind::Inside);
            }
            let ink = if filled { scheme.bg } else { tone };
            if let Some(image) = icon.and_then(|name| crate::icons::image(name, ink, MARK_ICON)) {
                let centre = egui::pos2(mark.left() + PAD.x + MARK_ICON / 2.0, mark.center().y);
                image.paint_at(ui, egui::Rect::from_center_size(centre, egui::Vec2::splat(MARK_ICON)));
            }
            ui.painter().galley(mark.min + PAD + egui::vec2(icon_room(icon), 0.0), galley, color(ink));
            right = mark.left() - SPACE;
        }
    }
    widgets::focus_ring(ui, &response, scheme, crate::control_radius(scheme));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One message in a frame of its own; those of the developer in the accent.
fn message_box(ui: &mut Ui, scheme: &Scheme, head: &str, text: &str, developer: bool, pictures: u64) -> egui::Rect {
    let line = if developer { scheme.accent } else { scheme.line };
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0, color(line)))
        .corner_radius(crate::box_radius(scheme))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(head).color(color(scheme.accent))).wrap());
            if !text.is_empty() {
                widgets::reading(ui, text);
            }
            if pictures > 0 {
                let line = match pictures {
                    1 => t("s_mel_bild_eins"),
                    _ => tf("s_mel_bild_viele", &[("0", Arg::from(pictures as usize))]),
                };
                ui.horizontal(|row| {
                    // A low row from the start, so the words stand at the middle of the symbol.
                    row.set_row_height(12.0);
                    if let Some(image) = crate::icons::image("image", scheme.sub, 12.0) {
                        row.add(image);
                    }
                    row.add(egui::Label::new(RichText::new(line).small().color(color(scheme.sub))).extend());
                });
            }
        })
        .response
        .rect
}

/// What stands in an opened report: the messages and the answer to them.
fn conversation(ui: &mut Ui, scheme: &Scheme, state: &mut DiagnoseState, entry: &reports::Entry) {
    let lang = language::current();
    let sub = color(scheme.sub);
    let talk = state.talks.get(&entry.number).cloned();
    if let Some(url) = &entry.url
        && widgets::external_link(ui, scheme, &t("s_mel_auf_github")).clicked()
    {
        (state.open_url)(url);
    }
    let mine = format!("{} · {}", t("s_mel_du"), day(&entry.date, lang));
    message_box(ui, scheme, &mine, &entry.text, false, entry.pictures);
    let mut answer_drawn = None;
    let mut own = 0;
    for message in talk.iter().flat_map(|talk| &talk.messages) {
        ui.add_space(4.0);
        let time = when(&message.at, lang);
        let head = if message.from_developer {
            tf("s_mel_antwort_von", &[("0", Arg::from("Xharig")), ("1", Arg::from(time))])
        } else {
            format!("{} · {time}", t("s_mel_du"))
        };
        let pictures = if message.from_developer { 0 } else { entry.pictures_of_reply(own) };
        let drawn = message_box(ui, scheme, &head, &message.text, message.from_developer, pictures);
        if message.from_developer {
            answer_drawn = Some(drawn);
        } else {
            own += 1;
        }
    }
    // Read only when the newest answer really stands before the player: drawn in sight, the window in front.
    let there = talk.as_ref().map_or(0, |talk| talk.messages.iter().filter(|m| m.from_developer).count() as u64);
    if entry.unread()
        && there >= entry.answers
        && answer_drawn.is_some_and(|rect| ui.is_rect_visible(rect))
        && ui.input(|i| i.focused)
    {
        state.mark_read();
        ui.ctx().request_repaint();
    }
    if entry.end_unseen() && ui.input(|i| i.focused) {
        state.see_end();
        ui.ctx().request_repaint();
    }
    if talk.is_none() && entry.sent && !entry.gone && !state.preview_only {
        ui.add_space(GAP);
        if let Some(reason) = state.unfetched.get(&entry.number) {
            let line = tf("s_mel_gespraech_fehlt", &[("0", Arg::from(reason.as_str()))]);
            small(ui, line.trim_end(), color(scheme.red_text()));
            let word = t("s_mel_nochmal");
            if ui.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("rotate-cw")).clicked() {
                state.unfetched.remove(&entry.number);
            }
        } else if state.target.available() {
            widgets::loading(ui, scheme, &t("s_mel_gespraech_laedt"));
            state.fetch(ui.ctx(), &entry.number);
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
    }
    ui.add_space(GAP);
    match &talk {
        Some(talk) if talk.others > 0 => {
            small(ui, &tf("s_mel_andere", &[("0", Arg::from(talk.others as usize))]), sub);
            if let Some(url) = &entry.url
                && widgets::external_link(ui, scheme, &t("s_mel_andere_lesen")).clicked()
            {
                (state.open_url)(url);
            }
        }
        Some(talk) if !talk.messages.iter().any(|m| m.from_developer) => small(ui, &t("s_mel_keine_antwort"), sub),
        _ => {}
    }
    if entry.gone {
        small(ui, &t("s_mel_geloescht"), sub);
        return;
    }
    if !entry.sent {
        return;
    }
    if talk.as_ref().is_some_and(|talk| talk.locked) {
        small(ui, &t("s_mel_zu"), sub);
        return;
    }
    ui.add_space(GAP);
    if entry.closed {
        small(ui, &t("s_mel_wieder_offen"), sub);
        ui.add_space(4.0);
    }
    let answer = t("s_mel_antwort");
    let note = if entry.public { "s_mel_antwort_oeff" } else { "s_mel_antwort_priv" };
    wide_row(ui, scheme, &answer, &t(note), |ui| {
        let hint = t("s_mel_antwort_hint");
        let edit = widgets::text_area(&mut state.reply_text, &hint, scheme)
            .id_salt(("antwort", entry.number.as_str()))
            .char_limit(reports::REPLY_MAX)
            .desired_rows(4)
            .desired_width(f32::INFINITY);
        let field = ui.add(edit);
        ui.ctx().accesskit_node_builder(field.id, |node| node.set_label(answer.as_str()));
    });
    ui.horizontal_wrapped(|row| {
        let off = (!state.can_send()).then(|| state.off_text());
        let running = t("s_di_ab_laeuft");
        let blocked = off.as_deref().or(state.replying.is_some().then_some(running.as_str()));
        let word = t("s_mel_antwort_senden");
        let button = widgets::Button::new(&word, ButtonKind::Danger, scheme).icon("send").blocked(blocked);
        if row.add(button).clicked() {
            state.send_reply(row.ctx());
        }
        let word = t("s_di_bild_waehlen");
        if row.add(widgets::Button::new(&word, ButtonKind::Normal, scheme).icon("image-plus")).clicked() {
            state.choose_image(row.ctx(), true);
        }
        // A large picture takes a while: it must be seen that the reply is on its way.
        if state.replying.is_some() {
            widgets::loading(row, scheme, &t("s_di_ab_laeuft"));
        }
    });
    if let Some(index) = picture_list(ui, scheme, &state.reply_pictures) {
        state.reply_pictures.remove(index);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use versekit_core::basetool::error::ApiError;
    use versekit_core::basetool::http::{Request as HttpRequest, Response};
    use versekit_core::paths::Host;
    use versekit_core::pypath::Flavor;

    /// The language is one for the whole process: German and held, so the
    /// texts the page shows are the ones the test asks for.
    fn german() -> crate::LanguageGuard {
        let guard = crate::language_lock();
        language::set_thread_language(language::Choice::De);
        guard
    }

    #[test]
    fn the_report_names_the_interface_library_the_workspace_pins() {
        let manifest = include_str!("../../../Cargo.toml");
        let pin = manifest.lines().find_map(|line| line.strip_prefix("egui = \"=")).expect("egui pin");
        let (major_minor, _) = pin.trim_end().trim_end_matches('"').rsplit_once('.').expect("version");
        assert_eq!(RUNTIME, format!("Rust · egui {major_minor}"));
    }

    /// A transport that only records and never reaches a network.
    struct Recording {
        seen: std::sync::Mutex<Vec<HttpRequest>>,
        status: u16,
        answer: std::sync::Mutex<String>,
    }

    impl Transport for Recording {
        fn send(&self, request: &HttpRequest) -> Result<Response, ApiError> {
            self.seen.lock().map(|mut s| s.push(request.clone())).ok();
            let body = self.answer.lock().map(|a| a.clone().into_bytes()).unwrap_or_default();
            Ok(Response { status: self.status, body, ..Default::default() })
        }
    }

    impl Recording {
        fn bodies(&self) -> Vec<String> {
            let seen = self.seen.lock().map(|s| s.clone()).unwrap_or_default();
            seen.iter().map(|r| String::from_utf8_lossy(r.body.as_deref().unwrap_or_default()).into_owned()).collect()
        }
    }

    fn state_in(name: &str, status: u16) -> (DiagnoseState, Arc<Recording>, std::path::PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("versekit-fehlerseite-{name}-{}", versekit_core::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("Ordner");
        let value = dir.to_string_lossy().to_string();
        // An empty game folder of its own: otherwise the report looks for the game on every drive of this computer (a minute and more).
        let game = dir.join("LIVE");
        std::fs::create_dir_all(&game).expect("Spielordner");
        std::fs::write(game.join("Game.log"), "").expect("Game.log");
        let game_text = game.to_string_lossy().to_string();
        let vars = [
            ("VERSEKIT_HOME", value.as_str()),
            ("HOME", "/home/spieler"),
            ("USERPROFILE", "/home/spieler"),
            (versekit_core::paths::ENV_INSTALL_DIR, game_text.as_str()),
        ];
        let paths = Arc::new(Paths::new(Host::new(Flavor::native(), &vars, "/")));
        let answer =
            r#"{"number":"VK-0123456789","published":true,"url":"https://github.com/Xharig/VerseKit/issues/1"}"#;
        let transport = Arc::new(Recording {
            seen: std::sync::Mutex::new(Vec::new()),
            status,
            answer: std::sync::Mutex::new(answer.into()),
        });
        let env = Environment { version: "5.0.0-test".into(), ..Default::default() };
        let mut state = DiagnoseState::new(
            paths,
            env,
            Target::local("http://127.0.0.1:9/bericht"),
            SendVia::Transport(transport.clone()),
        )
        .with_opener(|_| true);
        // A title and a description, so that one click sends; the empty cases have tests of their own.
        state.title = "Titel".into();
        state.message = "Probe".into();
        (state, transport, dir)
    }

    fn texts(output: &egui::FullOutput) -> Vec<String> {
        output
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_string()),
                _ => None,
            })
            .collect()
    }

    fn run_frame(ctx: &egui::Context, state: &mut DiagnoseState, events: Vec<egui::Event>) -> egui::FullOutput {
        let scheme = versekit_core::theme::current();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 3000.0))),
            time: Some(f64::from(events.len() as u32)),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| show(ui, scheme, state));
        output.textures_delta.clear();
        output
    }

    /// Frames until the report is there. It is made in a thread of its own: on a busy machine that takes seconds.
    fn wait_for_report(ctx: &egui::Context, state: &mut DiagnoseState) {
        let end = std::time::Instant::now() + Duration::from_secs(240);
        while std::time::Instant::now() < end {
            run_frame(ctx, state, Vec::new());
            if state.shown_text().is_some() && state.job.is_none() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the report did not come");
    }

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::install(&ctx);
        ctx
    }

    /// Whether the page offers the archive: its button and the sentence about it, both or neither.
    fn archive_offered(ctx: &egui::Context, state: &mut DiagnoseState) -> bool {
        run_frame(ctx, state, Vec::new());
        let painted = texts(&run_frame(ctx, state, Vec::new()));
        let button = painted.iter().any(|text| text == &t("s_di_zip"));
        assert_eq!(button, painted.iter().any(|text| text == &t("s_mel_zip_hinweis")), "{painted:?}");
        button
    }

    /// The page offers the archive only after a report that did not go out, whatever stopped it, and not any more
    /// once one went out or a new report began. The two other ways out are gone.
    #[test]
    fn the_archive_is_offered_only_where_sending_did_not_work() {
        let _german = german();
        let (mut state, _, dir) = state_in("zip-normal", 200);
        let ctx = context();
        wait_for_report(&ctx, &mut state);
        assert!(!archive_offered(&ctx, &mut state), "not in the usual view");
        let painted = texts(&run_frame(&ctx, &mut state, Vec::new()));
        let gone = |word: &str| !painted.iter().any(|text| text.starts_with(word));
        assert!(gone("GitHub-Formular") && gone("Angaben kopieren"), "{painted:?}");
        state.not_sent("x".into());
        assert!(archive_offered(&ctx, &mut state));
        send_and_wait(&ctx, &mut state, true);
        assert!(!archive_offered(&ctx, &mut state), "gone after a report that went out");
        state.not_sent("x".into());
        state.set_crash("Meldung", "Stelle");
        assert!(!archive_offered(&ctx, &mut state), "gone with a new report");
        let _ = std::fs::remove_dir_all(&dir);

        // Every answer of the receiver that is not a yes: unknown, busy, deleted, too large, locked, the limit of
        // the day, GitHub not reached, public writing stopped, no room, and anything else.
        let refused = [(404, ""), (409, ""), (410, ""), (413, ""), (423, ""), (429, ""), (500, ""), (502, "{}")];
        for (status, answer) in refused.into_iter().chain([(503, "aus"), (503, "voll")]) {
            let (mut state, transport, dir) = state_in(&format!("zip-{status}-{answer}"), status);
            *transport.answer.lock().expect("answer") = answer.to_string();
            send_and_wait(&ctx, &mut state, true);
            assert!(archive_offered(&ctx, &mut state), "{status} {answer}: {:?}", state.notice());
            assert_eq!(state.title, "Titel", "{status}: the report stays for another try");
            let _ = std::fs::remove_dir_all(&dir);
        }

        // A list that cannot be written: nothing goes out.
        let (mut state, transport, dir) = state_in("zip-liste", 200);
        std::fs::create_dir_all(state.paths.app_file(reports::TEST_FILE)).expect("a folder in the way");
        state.list = None;
        send_and_wait(&ctx, &mut state, true);
        assert!(transport.bodies().is_empty() && archive_offered(&ctx, &mut state), "{:?}", state.notice());
        let _ = std::fs::remove_dir_all(&dir);

        // No receiver, and a run that keeps off the net: offered without a click.
        let (mut state, _, dir) = state_in("zip-ohne-ziel", 200);
        state.target = Target::local("aus");
        assert!(archive_offered(&ctx, &mut state), "no receiver");
        let value = dir.to_string_lossy().into_owned();
        let vars = [("VERSEKIT_HOME", value.as_str()), (versekit_core::envvars::ENV_NO_NET, "1")];
        state.paths = Arc::new(Paths::new(Host::new(Flavor::native(), &vars, "/")));
        state.target = Target::from_host(&state.paths.host);
        assert!(state.can_send() && archive_offered(&ctx, &mut state), "off the net");
        state.preview_only = true;
        assert!(!archive_offered(&ctx, &mut state), "a picture shows the usual view");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Clicks a send button and waits for the answer.
    fn send_and_wait(ctx: &egui::Context, state: &mut DiagnoseState, publish: bool) {
        wait_for_report(ctx, state);
        state.send(ctx, publish);
        crate::wait_for(|| {
            run_frame(ctx, state, Vec::new());
            !state.is_sending()
        });
    }

    /// A sending thread that ends without an answer is said like a failure: the page does not stand on "läuft"
    /// and the buttons are free again.
    #[test]
    fn a_sending_that_ends_without_an_answer_is_said() {
        let _german = german();
        let (mut state, _transport, dir) = state_in("ohne-antwort", 200);
        let ctx = context();
        let (sender, receiver) = std::sync::mpsc::channel();
        state.sending = Some(receiver);
        assert!(state.is_sending());
        drop(sender);
        state.tick(&ctx);
        assert!(!state.is_sending(), "the button is free again");
        let said = state.notice().map(|n| n.0.clone()).unwrap_or_default();
        assert!(said.contains(&t("s_di_ab_abgebrochen")), "{said}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_title_is_needed_and_without_a_description_the_first_click_asks() {
        let _german = german();
        let (mut state, transport, dir) = state_in("pflicht", 200);
        let ctx = context();
        state.title.clear();
        wait_for_report(&ctx, &mut state);
        state.send(&ctx, true);
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(t("s_mel_ohne_titel")));
        state.title = "Titel".into();
        state.message.clear();
        wait_for_report(&ctx, &mut state);
        state.send(&ctx, true);
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(t("s_mel_ohne_text")));
        assert!(transport.bodies().is_empty(), "nothing went yet");
        send_and_wait(&ctx, &mut state, true);
        assert_eq!(transport.bodies().len(), 1, "the second click sends");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The two buttons differ in one field; the number is kept in the list and the text is spent.
    #[test]
    fn the_two_buttons_say_whether_the_report_is_public() {
        let _german = german();
        let ctx = context();
        for publish in [true, false] {
            let (mut state, transport, dir) = state_in(if publish { "offen" } else { "privat" }, 200);
            send_and_wait(&ctx, &mut state, publish);
            let body = transport.bodies().remove(0);
            assert!(body.contains(&format!("\"publish\":{publish}")), "{body}");
            assert!(state.title.is_empty() && state.message.is_empty(), "spent after success");
            let list = state.list.as_ref().expect("list");
            assert!(list.test, "a run with another target keeps its own list");
            assert_eq!((list.entries.len(), list.entries[0].sent), (1, true));
            assert_eq!(list.entries[0].text, "Probe");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn a_failed_send_keeps_everything_and_the_next_try_is_the_same_report() {
        let _german = german();
        let (mut state, transport, dir) = state_in("fehlschlag", 502);
        let ctx = context();
        send_and_wait(&ctx, &mut state, true);
        assert_eq!((state.title.as_str(), state.message.as_str()), ("Titel", "Probe"));
        let secret = state.secret.clone();
        send_and_wait(&ctx, &mut state, true);
        assert_eq!(state.secret, secret);
        assert_eq!(state.list.as_ref().expect("list").entries.len(), 1);
        let bodies = transport.bodies();
        assert_eq!(bodies.len(), 2);
        // What went over the wire names the same report both times: the relay takes it only once.
        assert!(!secret.is_empty() && bodies.iter().all(|b| b.contains(&secret)), "the same secret both times");
        // Another text under the same title is another report: it must not finish the old one.
        state.message = "Etwas ganz anderes".into();
        let shown = state.public_text().to_string();
        assert_ne!(state.secret, secret);
        assert!(shown.contains(&public::number_of_secret(&state.secret)), "{shown}");
        send_and_wait(&ctx, &mut state, true);
        let last = transport.bodies().pop().unwrap_or_default();
        assert!(last.contains(&state.secret) && !last.contains(&secret), "{last}");
        assert_eq!(state.list.as_ref().expect("list").entries.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The name of the player, a token and the own folder leave the computer redacted, and the list holds what went.
    #[test]
    fn what_is_shown_is_what_goes_and_what_is_kept() {
        let _german = german();
        let (mut state, transport, dir) = state_in("schwaerzen", 200);
        let ctx = context();
        state.set_reporter("Sternenfahrer");
        state.set_title("Sternenfahrer stürzt ab");
        state.set_message("Token kv_c3c3c3c3c3c3c3c3c3c3c3c3 in /home/spieler/x");
        state.set_crash("Sternenfahrer kv_c3c3c3c3c3c3c3c3c3c3c3c3", "src/a.rs:12:5");
        let shown = state.public_text().to_string();
        send_and_wait(&ctx, &mut state, true);
        let body = transport.bodies().remove(0);
        let meta = body.split("name=\"meta\"\r\n\r\n").nth(1).and_then(|r| r.split("\r\n--").next());
        let meta: serde_json::Value = serde_json::from_str(meta.expect("meta")).expect("json");
        for private in ["kv_c3", "/home/spieler"] {
            assert!(!body.contains(private) && !shown.contains(private), "{private}: {shown}\n{body}");
        }
        for key in ["title", "text"] {
            let value = meta[key].as_str().unwrap_or_default();
            assert!(!value.contains("Sternenfahrer") && shown.contains(value), "{key}: {value} / {shown}");
        }
        assert_eq!(meta["name"], "Sternenfahrer", "the name has a field of its own");
        assert_eq!(meta["crash"]["place"], "src/a.rs:12:5");
        assert!(shown.contains("src/a.rs:12:5"), "{shown}");
        let entry = &state.list.as_ref().expect("list").entries[0];
        assert_eq!(Some(entry.text.as_str()), meta["text"].as_str());
        assert!(!entry.title.contains("Sternenfahrer"), "{}", entry.title);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_list_that_cannot_be_saved_stops_the_sending() {
        let _german = german();
        let (mut state, transport, dir) = state_in("nicht-speicherbar", 200);
        let ctx = context();
        // A folder where the file of the list belongs: it cannot be written.
        std::fs::create_dir_all(state.paths.app_file(reports::TEST_FILE)).expect("folder");
        send_and_wait(&ctx, &mut state, true);
        assert!(transport.bodies().is_empty(), "nothing went");
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(t("s_mel_liste_speichern")));
        assert_eq!(state.title, "Titel", "everything stays");
        state.list = None;
        send_and_wait(&ctx, &mut state, true);
        assert!(transport.bodies().is_empty(), "nor with a list that cannot be read");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A name that looks like the developer's is said to stay private, and only when it would have been public.
    #[test]
    fn a_name_like_the_developers_is_said_to_stay_private() {
        let _german = german();
        let (mut state, _transport, dir) = state_in("name-hinweis", 200);
        let ctx = context();
        wait_for_report(&ctx, &mut state);
        let hint = t("s_mel_name_nicht");
        for (name, public, told) in
            [("Xharig", true, true), ("xh4r1g", true, true), ("Xharig", false, false), ("Sternenfahrer", true, false)]
        {
            state.reporter = name.into();
            state.name_public = public;
            let seen = texts(&run_frame(&ctx, &mut state, Vec::new()));
            assert_eq!(seen.contains(&hint), told, "{name} {public}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn unbase64(text: &str) -> Vec<u8> {
        let mut out = Vec::new();
        let (mut bits, mut have) = (0u32, 0u32);
        for byte in text.bytes() {
            let value = match byte {
                b'A'..=b'Z' => byte - b'A',
                b'a'..=b'z' => byte - b'a' + 26,
                b'0'..=b'9' => byte - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => continue,
            };
            bits = (bits << 6) | u32::from(value);
            have += 6;
            if have >= 8 {
                have -= 8;
                out.push((bits >> have) as u8);
            }
        }
        out
    }

    /// The folder in the archive of the scan images carries the name, without the address typed into the field.
    #[test]
    fn the_folder_in_the_archive_carries_no_address() {
        use versekit_core::signature_scan as scan;
        let _german = german();
        let ctx = context();
        let (mut state, transport, dir) = state_in("ordnername", 200);
        state.reporter = "a@example.de".into();
        wait_for_report(&ctx, &mut state);
        let (folder, _) = state.scan_files().expect("folder");
        assert!(scan::save_sample(&folder, &scan::Gray::new(4, 4, vec![9; 16]), "2000"));
        state.set_private(true);
        send_and_wait(&ctx, &mut state, true);
        let body = transport.bodies().remove(0);
        let part = body.split("filename=\"scan-bilder.zip\"").nth(1).expect("archive");
        let data = part.split_once("\r\n\r\n").and_then(|(_, rest)| rest.split("\r\n--").next()).expect("data");
        let zip = String::from_utf8_lossy(&unbase64(data)).into_owned();
        assert!(zip.contains("MAIL/bilder/"), "the folder");
        assert!(!zip.contains("b.de"), "no address");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A damaged list does not stop reports for good: it is put aside, the player is told and the next click sends.
    #[test]
    fn a_damaged_list_is_told_and_sending_goes_on() {
        let _german = german();
        let (mut state, transport, dir) = state_in("kaputt", 200);
        let ctx = context();
        let file = std::path::PathBuf::from(state.paths.app_file(reports::TEST_FILE));
        std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
        std::fs::write(&file, "kaputt").expect("write");
        state.list = None;
        send_and_wait(&ctx, &mut state, true);
        assert!(transport.bodies().is_empty(), "the player reads it first");
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(t("s_mel_liste_beschaedigt")));
        send_and_wait(&ctx, &mut state, true);
        assert_eq!(transport.bodies().len(), 1);
        std::fs::write(&file, "wieder kaputt").expect("write");
        let again =
            DiagnoseState::new(state.paths.clone(), Environment::default(), state.target.clone(), SendVia::Network);
        assert!(again.list.as_ref().is_some_and(|list| list.entries.is_empty()), "also when the page is opened");
        assert_eq!(again.notice().map(|n| n.0.clone()), Some(t("s_mel_liste_beschaedigt")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The answer on its way spends only its own draft, and a picture alone is an answer.
    #[test]
    fn an_answer_that_arrives_leaves_the_draft_of_another_report() {
        let _german = german();
        let (mut state, transport, dir) = state_in("entwurf", 200);
        let ctx = context();
        let list = state.list.as_mut().expect("list");
        for (secret, content) in [("a1", "x"), ("b2", "y")] {
            let at = list.prepare(secret, content, content, "2026-12-31").expect("entry");
            list.entries[at].sent = true;
        }
        let (first, second) = (list.entries[1].number.clone(), list.entries[0].number.clone());
        state.open_report(&first);
        state.reply_text = "an die erste".into();
        // An answer on its way shows that it runs.
        state.tab = 1;
        let (running, receiver) = channel();
        state.replying = Some((first.clone(), String::new(), receiver));
        assert!(texts(&run_frame(&ctx, &mut state, Vec::new())).contains(&t("s_di_ab_laeuft")));
        state.replying = None;
        drop(running);
        assert!(!texts(&run_frame(&ctx, &mut state, Vec::new())).contains(&t("s_di_ab_laeuft")));
        state.send_reply(&ctx);
        state.open_report(&second);
        state.reply_text = "noch nicht fertig".into();
        crate::wait_for(|| {
            run_frame(&ctx, &mut state, Vec::new());
            state.replying.is_none()
        });
        assert_eq!(state.reply_text, "noch nicht fertig");
        state.reply_text.clear();
        state.reply_pictures.push(Picture { name: "a.png".into(), data: vec![1, 2, 3], kind: ImageKind::Png });
        state.send_reply(&ctx);
        crate::wait_for(|| {
            run_frame(&ctx, &mut state, Vec::new());
            state.replying.is_none()
        });
        assert!(state.reply_pictures.is_empty(), "spent");
        assert!(transport.bodies().iter().any(|b| b.contains("bild-1.png")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_deleted_report_says_so_and_takes_no_answer() {
        let _german = german();
        let (mut state, _, dir) = state_in("geloescht", 200);
        let ctx = context();
        let list = state.list.as_mut().expect("list");
        let at = list.prepare("a1", "x", "Titel der Meldung", "2026-12-31").expect("entry");
        list.entries[at].sent = true;
        list.entries[at].gone = true;
        let number = list.entries[at].number.clone();
        state.tab = 1;
        state.open_report(&number);
        let said = texts(&run_frame(&ctx, &mut state, Vec::new())).join("\n");
        assert!(said.contains(&t("s_mel_geloescht")), "{said}");
        assert!(!said.contains(&t("s_mel_antwort_senden")), "{said}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Another receiver than the built-in one is said on the page, also with `https`.
    #[test]
    fn another_receiver_is_named_on_the_page() {
        let _german = german();
        let (mut state, _, dir) = state_in("fremd", 200);
        let ctx = context();
        let said = |state: &mut DiagnoseState| texts(&run_frame(&ctx, state, Vec::new())).join("\n");
        let other = "https://empfaenger.example.org/bericht";
        let vars = [(versekit_core::envvars::ENV_REPORT_TARGET, other)];
        state.set_target(Target::from_host(&Host::new(Flavor::native(), &vars, "/")));
        assert!(said(&mut state).contains(other));
        state.set_target(Target::from_host(&Host::new(Flavor::native(), &[], "/")));
        let own = said(&mut state);
        assert!(!own.contains(&tf("s_div_ziel_fremd", &[("0", Arg::from(versekit_core::redact::RELAY))])), "{own}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// With the switch off neither the report nor any image leaves the computer.
    #[test]
    fn the_switch_off_sends_neither_report_nor_images() {
        use versekit_core::signature_scan as scan;
        let _german = german();
        let ctx = context();
        let mut bodies = Vec::new();
        for private in [true, false] {
            let (mut state, transport, dir) = state_in(if private { "mit" } else { "ohne" }, 200);
            wait_for_report(&ctx, &mut state);
            let (folder, _) = state.scan_files().expect("folder");
            assert!(scan::save_sample(&folder, &scan::Gray::new(4, 4, vec![9; 16]), "2000"));
            assert_eq!(state.scan_images(1000.0), 1);
            state.pictures.push(Picture { name: "a.png".into(), data: vec![1, 2, 3], kind: ImageKind::Png });
            state.set_private(private);
            send_and_wait(&ctx, &mut state, true);
            bodies.push(transport.bodies().remove(0));
            let _ = std::fs::remove_dir_all(&dir);
        }
        assert!(bodies[0].contains("filename=\"scan-bilder.zip\""), "no name in the file name");
        for part in ["bild-1.png", "scan-bilder", "## System"] {
            assert!(bodies[0].contains(part), "with the switch on: {part}");
            assert!(!bodies[1].contains(part), "with the switch off: {part}");
        }
        assert!(bodies[1].contains("\"text\":\"Probe\""), "what the player wrote still goes");
    }

    /// A click on the switch of the row `label`, as the player does it.
    fn click_switch(state: &mut DiagnoseState, label: &str) {
        // A context of its own: the frames of `run_frame` take their time from the number of events, which would
        // move backwards for a context that has seen a click.
        let ctx = &context();
        wait_for_report(ctx, state);
        let output = run_frame(ctx, state, Vec::new());
        let line = output
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text.visual_bounding_rect()),
                _ => None,
            })
            .expect("the name of the switch");
        // The capsule of the switch on the same line, see `widgets::toggle_geometry`.
        let capsule =
            widgets::toggle_geometry(egui::Rect::from_min_size(egui::Pos2::ZERO, widgets::TOGGLE_SIZE), false);
        let size = capsule.0.size();
        let at = output
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Rect(r)
                    if (r.rect.size() - size).length() < 0.5 && (r.rect.center().y - line.center().y).abs() < 12.0 =>
                {
                    Some(r.rect.center())
                }
                _ => None,
            })
            .expect("the switch");
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        run_frame(ctx, state, vec![egui::Event::PointerMoved(at)]);
        run_frame(ctx, state, vec![button(true)]);
        run_frame(ctx, state, vec![button(false)]);
    }

    #[test]
    fn the_switch_for_the_public_name_is_kept_after_sending_and_for_the_next_start() {
        let _german = german();
        let (mut state, transport, dir) = state_in("name-schalter", 200);
        let ctx = context();
        assert_eq!(state.name_public, NAME_PUBLIC_DEFAULT, "never touched");
        let again = |state: &DiagnoseState| {
            DiagnoseState::new(state.paths.clone(), Environment::default(), Target::off(), SendVia::Network)
        };
        let label = t("s_mel_name_oeffentlich");
        for wanted in [!NAME_PUBLIC_DEFAULT, NAME_PUBLIC_DEFAULT] {
            click_switch(&mut state, &label);
            assert_eq!(state.name_public, wanted, "the click switches");
            state.title = "Titel".into();
            state.message = "Probe".into();
            send_and_wait(&ctx, &mut state, true);
            let body = transport.bodies().pop().expect("sent");
            assert!(body.contains(&format!("\"name_public\":{wanted}")), "{body}");
            assert!(state.title.is_empty(), "it went");
            assert_eq!(state.name_public, wanted, "kept after sending");
            assert_eq!(again(&state).name_public, wanted, "kept for the next start");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_switch_is_on_at_first_and_the_old_tick_does_not_turn_it_off() {
        let _german = german();
        let (state, _, dir) = state_in("schalter", 200);
        assert!(state.send_private);
        assert!(state.paths.set_setting("bericht_senden_bestaetigt", Value::Bool(false)));
        let again = DiagnoseState::new(state.paths.clone(), Environment::default(), Target::off(), SendVia::Network);
        assert!(again.send_private);
        let mut off = again;
        off.set_private(false);
        let kept = DiagnoseState::new(state.paths.clone(), Environment::default(), Target::off(), SendVia::Network);
        assert!(!kept.send_private, "the player's own choice is kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// More scan images than fit never make the report fail: only what has room goes.
    #[test]
    fn too_many_scan_images_leave_the_report_going() {
        let _german = german();
        let (mut state, transport, dir) = state_in("zu-viele", 200);
        let ctx = context();
        wait_for_report(&ctx, &mut state);
        let (folder, _) = state.scan_files().expect("folder");
        std::fs::create_dir_all(&folder).expect("folder");
        // Bytes that do not shrink in a ZIP (xorshift): together they are more than one report may carry.
        let mut seed = 0x9e37_79b9_u32;
        let noise: Vec<u8> = std::iter::repeat_with(|| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed.to_le_bytes()
        })
        .take(256 * 1024)
        .flatten()
        .collect();
        for at in 0..10 {
            std::fs::write(format!("{folder}/{at}000_bild.png"), &noise).expect("image");
        }
        send_and_wait(&ctx, &mut state, false);
        assert_eq!(transport.bodies().len(), 1, "{:?}", state.notice());
        assert!(transport.bodies()[0].contains("scan-bilder"));
        assert!(state.title.is_empty(), "it went");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The box "Das wird öffentlich" holds what the player wrote and never the technical report; the name only when
    /// asked for.
    #[test]
    fn the_public_text_holds_the_name_only_with_its_switch() {
        let _german = german();
        let (mut state, _, dir) = state_in("oeffentlich", 200);
        state.set_reporter("Sternenfahrer");
        state.came_from("seite_gibt_es_nicht");
        let text = state.public_text().to_string();
        assert!(text.contains("Probe") && text.contains("5.0.0-test") && !text.contains("## "), "{text}");
        assert!(!text.contains("Sternenfahrer"), "{text}");
        state.name_public = true;
        assert!(state.public_text().contains("Sternenfahrer"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn answers_show_with_a_dot_until_the_report_is_opened() {
        let _german = german();
        let (mut state, transport, dir) = state_in("antworten", 200);
        let ctx = context();
        send_and_wait(&ctx, &mut state, true);
        let answer = r#"{"reports":[{"number":"VK-0123456789","known":true,"public":true,"state":"open",
            "working":true,"messages":[{"from":"dev","at":"2026-12-31T15:40:00Z","text":"Danke"}],"others":2}]}"#;
        *transport.answer.lock().expect("answer") = answer.into();
        state.ask(&ctx);
        crate::wait_for(|| {
            state.background(&ctx);
            state.asking.is_none()
        });
        assert!(state.unread(), "a new answer");
        state.show_tab(1);
        let seen = texts(&run_frame(&ctx, &mut state, Vec::new()));
        assert!(seen.iter().any(|s| s.ends_with('•')), "the dot on the tab: {seen:?}");
        state.open_report("VK-0123456789");
        run_frame(&ctx, &mut state, Vec::new());
        let seen = texts(&run_frame(&ctx, &mut state, Vec::new()));
        assert!(!state.unread());
        for word in [t("s_mel_arbeit"), "Danke".to_string(), tf("s_mel_andere", &[("0", Arg::from(2usize))])] {
            assert!(seen.contains(&word), "{word}: {seen:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The click in the overlay opens "Meine Meldungen" at the report with the unread answer. The program asks on
    /// its own again after the time between two looks, also while no frame of the page runs.
    #[test]
    fn the_way_from_the_overlay_opens_the_answered_report_and_the_next_look_is_planned() {
        let _german = german();
        let (mut state, transport, dir) = state_in("aus-overlay", 200);
        let ctx = context();
        assert_eq!(state.next_ask_in(), None, "nothing sent: nothing to ask for");
        send_and_wait(&ctx, &mut state, true);
        let wait = state.next_ask_in().expect("a report is out");
        let between = Duration::from_secs(u64::try_from(reports::ASK_EVERY).expect("positive"));
        assert!(wait <= between && wait + Duration::from_secs(60) > between, "{wait:?}");
        let answer = r#"{"reports":[{"number":"VK-0123456789","known":true,"public":true,"state":"open",
            "working":false,"messages":[{"from":"dev","at":"2026-12-31T15:40:00Z","text":"Danke"}],"others":0}]}"#;
        *transport.answer.lock().expect("answer") = answer.into();
        state.ask(&ctx);
        crate::wait_for(|| {
            state.background(&ctx);
            state.asking.is_none()
        });
        state.show_reports();
        assert_eq!((state.tab, state.chosen.as_deref()), (1, Some("VK-0123456789")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    const ANSWERED: &str = r#"{"reports":[{"number":"VK-0123456789","known":true,"public":true,"state":"open",
        "working":false,"messages":[{"from":"dev","at":"2026-12-31T15:40:00Z","text":"Danke"}],"others":0}]}"#;

    /// A report was sent and answered, and then the program was started anew: only the list is there, unread.
    fn answered_and_started_anew(name: &str) -> (DiagnoseState, Arc<Recording>, std::path::PathBuf) {
        let (mut first, transport, dir) = state_in(name, 200);
        let ctx = context();
        send_and_wait(&ctx, &mut first, true);
        *transport.answer.lock().expect("answer") = ANSWERED.into();
        first.ask(&ctx);
        crate::wait_for(|| {
            first.background(&ctx);
            first.asking.is_none()
        });
        let state = DiagnoseState::new(first.paths.clone(), first.env.clone(), first.target.clone(), first.via.clone())
            .with_opener(|_| true);
        assert!(state.unread() && state.talks.is_empty(), "as after a start");
        (state, transport, dir)
    }

    /// One frame of the page on a window `height` high that has the focus or not.
    fn frame_with(ctx: &egui::Context, state: &mut DiagnoseState, height: f32, focused: bool) -> egui::FullOutput {
        let scheme = versekit_core::theme::current();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, height))),
            focused,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| show(ui, scheme, state));
        output.textures_delta.clear();
        output
    }

    /// Frames until nothing is asked for any more, then one more.
    fn settle(ctx: &egui::Context, state: &mut DiagnoseState) -> Vec<String> {
        frame_with(ctx, state, 3000.0, true);
        crate::wait_for(|| {
            frame_with(ctx, state, 3000.0, true);
            state.asking.is_none()
        });
        texts(&frame_with(ctx, state, 3000.0, true))
    }

    /// The click on the hint after a start: the conversation is fetched at once, with one request for this report
    /// alone, and the answer counts as read only when it stands there.
    #[test]
    fn after_a_start_the_opened_report_is_fetched_and_read_only_when_it_stands_there() {
        let _german = german();
        let (mut state, transport, dir) = answered_and_started_anew("neustart");
        let ctx = context();
        let before = transport.bodies().len();
        let looked = state.list.as_ref().expect("list").asked;
        state.show_reports();
        let (_hold, receiver) = channel();
        state.asking = Some(receiver);
        let seen = texts(&frame_with(&ctx, &mut state, 3000.0, true));
        assert!(state.unread(), "not read before it stands there: {seen:?}");
        state.asking = None;
        let seen = texts(&frame_with(&ctx, &mut state, 3000.0, true));
        assert!(seen.contains(&t("s_mel_gespraech_laedt")), "{seen:?}");
        let seen = settle(&ctx, &mut state);
        assert!(seen.iter().any(|s| s == "Danke"), "{seen:?}");
        assert!(!state.unread());
        assert_eq!(transport.bodies().len(), before + 1, "one request, once");
        assert!(transport.bodies()[before].contains("VK-0123456789"));
        assert_eq!(state.list.as_ref().expect("list").asked, looked, "the next look at all stays as planned");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A conversation that cannot be fetched is said with a button to try again; nothing is asked on its own again
    /// and the answer stays unread.
    #[test]
    fn a_conversation_that_cannot_be_fetched_is_asked_again_only_on_a_click() {
        let _german = german();
        let (mut state, transport, dir) = answered_and_started_anew("nochmal");
        let ctx = context();
        *transport.answer.lock().expect("answer") = "kaputt".into();
        state.show_reports();
        settle(&ctx, &mut state);
        let after = transport.bodies().len();
        let seen = settle(&ctx, &mut state);
        assert_eq!(transport.bodies().len(), after, "not asked again by itself");
        assert!(state.unread());
        let word = t("s_mel_nochmal");
        assert!(seen.contains(&word), "{seen:?}");
        let failed = t("s_mel_gespraech_fehlt").replace("{0}", "");
        assert!(seen.iter().any(|s| s.starts_with(failed.trim_end())), "{seen:?}");
        *transport.answer.lock().expect("answer") = ANSWERED.into();
        let output = frame_with(&ctx, &mut state, 3000.0, true);
        let at = output
            .shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(text) if text.galley.text() == word => Some(text.visual_bounding_rect().center()),
                _ => None,
            })
            .expect("the button");
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        run_frame(&ctx, &mut state, vec![egui::Event::PointerMoved(at)]);
        run_frame(&ctx, &mut state, vec![button(true)]);
        run_frame(&ctx, &mut state, vec![button(false)]);
        let seen = settle(&ctx, &mut state);
        assert!(seen.iter().any(|s| s == "Danke"), "{seen:?}");
        assert!(!state.unread());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Nothing counts as read while the window has no focus or the answer lies below what is in sight.
    #[test]
    fn an_answer_is_read_only_with_the_focus_and_in_sight() {
        let _german = german();
        let (mut state, _transport, dir) = answered_and_started_anew("fokus");
        let ctx = context();
        state.show_reports();
        frame_with(&ctx, &mut state, 3000.0, false);
        crate::wait_for(|| {
            frame_with(&ctx, &mut state, 3000.0, false);
            state.asking.is_none()
        });
        for _ in 0..2 {
            frame_with(&ctx, &mut state, 3000.0, false);
        }
        assert!(state.unread(), "no focus");
        frame_with(&ctx, &mut state, 60.0, true);
        assert!(state.unread(), "out of sight");
        frame_with(&ctx, &mut state, 3000.0, true);
        assert!(!state.unread());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An answer begun under one report stays with it while another is opened, also by the click in the overlay.
    #[test]
    fn a_begun_answer_stays_with_its_report() {
        let _german = german();
        let (mut state, _transport, dir) = state_in("entwurf-bleibt", 200);
        state.open_report("VK-A");
        state.reply_text = "halb".into();
        state.reply_pictures = vec![Picture { name: "a.png".into(), kind: ImageKind::Png, data: vec![1] }];
        state.open_report("VK-B");
        assert!(state.reply_text.is_empty() && state.reply_pictures.is_empty(), "B has its own");
        state.reply_text = "anderes".into();
        state.open_report("VK-A");
        assert_eq!((state.reply_text.as_str(), state.reply_pictures.len()), ("halb", 1));
        state.open_report("VK-B");
        assert_eq!((state.reply_text.as_str(), state.reply_pictures.len()), ("anderes", 0));
        // The answer of A went while B is open: only that draft is spent.
        state.replied(&context(), "VK-A", "halb", Ok(()));
        state.open_report("VK-A");
        assert!(state.reply_text.is_empty() && state.reply_pictures.is_empty(), "spent");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A relay that takes no further large report right now is said in words; the text stays and the next try is
    /// the same report.
    #[test]
    fn a_crowded_relay_keeps_the_draft_for_the_same_report() {
        let _german = german();
        let (mut state, transport, dir) = state_in("voll", 503);
        let ctx = context();
        *transport.answer.lock().expect("answer") = "voll".into();
        send_and_wait(&ctx, &mut state, true);
        let said = state.notice().map(|n| n.0.clone()).unwrap_or_default();
        assert!(said.contains(&t("s_mel_viel_los")), "{said}");
        assert_eq!((state.title.as_str(), state.message.as_str()), ("Titel", "Probe"));
        send_and_wait(&ctx, &mut state, true);
        let bodies = transport.bodies();
        let secret = |body: &str| body.split("\"secret\":\"").nth(1).map(|rest| rest[..64].to_string());
        assert_eq!(bodies.len(), 2);
        assert_eq!(secret(&bodies[0]), secret(&bodies[1]), "the same report");
        assert_eq!(state.list.as_ref().expect("list").entries.len(), 1, "once in the list");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// While the report is sent (and made), the page says so beside the button and in the box, once each.
    #[test]
    fn the_page_says_that_the_report_is_made_and_sent() {
        let _german = german();
        let (mut state, _transport, dir) = state_in("laeuft", 200);
        let ctx = context();
        let (building, sending) = (t("s_div_wird_gebaut"), t("s_di_ab_laeuft"));
        // The first frame starts the report: its box says it is made.
        let first = texts(&run_frame(&ctx, &mut state, Vec::new()));
        assert!(first.contains(&building), "{first:?}");
        wait_for_report(&ctx, &mut state);
        let seen = texts(&run_frame(&ctx, &mut state, Vec::new()));
        assert!(!seen.contains(&building) && !seen.contains(&sending), "{seen:?}");
        // A send is under way, with its notice as the click leaves it.
        let (_hold, receiver) = channel();
        state.sending = Some(receiver);
        state.say(sending.clone(), Tone::Quiet);
        let seen = texts(&run_frame(&ctx, &mut state, Vec::new()));
        assert_eq!(seen.iter().filter(|s| **s == sending).count(), 1, "{seen:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_report_gets_the_overlay_the_basetool_the_scaling_and_the_sharp_rendering_from_the_page() {
        let _german = german();
        let (mut state, _, dir) = state_in("umgebung", 200);
        let ctx = context();
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))),
            ..Default::default()
        };
        let info = egui::ViewportInfo {
            native_pixels_per_point: Some(1.25),
            monitor_size: Some(egui::vec2(1536.0, 864.0)),
            ..Default::default()
        };
        input.viewports.insert(egui::ViewportId::ROOT, info);
        let mut output = ctx.run_ui(input, |_| {});
        output.textures_delta.clear();
        let env = state.environment(&ctx);
        assert_eq!(env.scale, Some(1.25));
        let screen = env.screen.clone().unwrap_or_default();
        assert!(
            screen.contains("Skalierung 125 %") && screen.ends_with(" · scharfe Darstellung an (Faktor 1.25)"),
            "{screen}"
        );
        let overlay = env.overlay.clone().unwrap_or_default();
        assert!(overlay.starts_with("gemerkter Platz — · Ecke frei"), "{overlay}");
        assert_eq!(env.basetool, None, "no area switched on: no line");
        assert!(state.paths.set_setting(versekit_core::basetool::scopes::SETTING_SHIPS, Value::Bool(true)));
        state.set_basetool(None);
        assert_eq!(
            state.environment(&ctx).basetool.as_deref(),
            Some("Verbindung aus · Rechte — · zuletzt abgeglichen — · letzte Absage —")
        );
        assert_eq!(sharp_text(Some(1.5)), " · scharfe Darstellung an (Faktor 1.50)");
        assert_eq!(sharp_text(Some(1.0)), t("b_scharf_ohne"));
        assert_eq!(sharp_text(None), t("b_scharf_ohne"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_target_given_later_takes_over_but_never_from_a_test_receiver() {
        let _german = german();
        let (mut state, _, dir) = state_in("ziel-spaeter", 200);
        state.set_target(Target::off());
        assert!(!state.target().available());
        state.set_target(Target::local("http://127.0.0.1:9/neu"));
        assert_eq!(state.target().address(), Some("http://127.0.0.1:9/neu"));
        // A test receiver asked for at the start stays where it is.
        let Some(receiver) = TestReceiver::start() else { panic!("receiver") };
        let address = receiver.address().to_string();
        let mut state = state.with_receiver(receiver);
        state.set_target(Target::off());
        assert_eq!(state.target().address(), Some(address.as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn on_a_copy_of_the_data_the_page_says_the_copy_sends_nothing() {
        let _german = german();
        let (state, _, dir) = state_in("kopie-text", 200);
        let mut state = state.on_copy(true);
        state.set_target(Target::off());
        assert_eq!(state.off_text(), t("s_div_ziel_kopie"));
        let state = state.on_copy(false);
        assert_eq!(state.off_text(), t("s_div_ziel_aus"), "the preview keeps its own sentence");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_a_target_nothing_can_be_sent() {
        let _german = german();
        let (mut state, transport, dir) = state_in("ziel", 200);
        state.target = Target::off();
        let ctx = egui::Context::default();
        state.send(&ctx, true);
        assert!(transport.bodies().is_empty());
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(t("m_bericht_kein_ziel")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn images_are_checked_by_content_and_limited() {
        let _german = german();
        let (mut state, _, dir) = state_in("bilder", 200);
        let folder = dir.join("bilder");
        std::fs::create_dir_all(&folder).expect("Ordner");
        let mut png = send::PNG_SIGNATURE.to_vec();
        for (kind, body) in [(*b"IHDR", vec![0u8; 13]), (*b"tEXt", b"Ort=Zuhause".to_vec()), (*b"IEND", Vec::new())] {
            png.extend((body.len() as u32).to_be_bytes());
            png.extend(kind);
            png.extend(&body);
            png.extend([0, 0, 0, 0]);
        }
        let good = folder.join("so-gut.png");
        std::fs::write(&good, &png).expect("Bild");
        let text = folder.join("kein-bild.png");
        std::fs::write(&text, b"kein Bild").expect("Datei");
        state.set_private(false);
        state.attach_path(&text.to_string_lossy());
        assert!(state.pictures().is_empty());
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(t("s_di_bild_art")));
        assert!(!state.send_private, "a refused file does not turn the switch on");
        state.attach_path(&good.to_string_lossy());
        assert!(state.send_private, "an attached image turns the switch on");
        assert!(state.paths.setting_bool(PRIVATE_SETTING, false), "and it is kept like a click on the switch");
        for _ in 0..4 {
            state.attach_path(&good.to_string_lossy());
        }
        assert_eq!(state.pictures().len(), send::IMAGE_LIMIT);
        assert_eq!(
            state.notice().map(|n| n.0.clone()),
            Some(tf("s_di_bild_voll", &[("0", Arg::from(send::IMAGE_LIMIT))]))
        );
        assert!(!state.pictures()[0].data.windows(4).any(|w| w == b"tEXt"), "the hidden text chunk is gone");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// "Als ZIP speichern" asks where to save (a test never opens a dialog), writes the report and the images as one
    /// ZIP, shows the folder and says so; sending nothing. Cancelling the dialog writes nothing.
    #[test]
    fn the_report_is_saved_with_its_images_as_one_zip() {
        let _german = german();
        let (mut state, transport, dir) = state_in("zip", 200);
        let ctx = context();
        wait_for_report(&ctx, &mut state);
        state.pictures.push(Picture { name: "a.png".into(), data: vec![1, 2, 3], kind: ImageKind::Png });
        let answer = |state: &mut DiagnoseState, path: Option<String>| {
            file_dialog::stand_in::start();
            state.save_archive(&ctx);
            assert_eq!(file_dialog::stand_in::stop(), ["save"]);
            let (_, bytes) = state.archive.take().expect("the archive waits for the dialog");
            state.archive = Some((file_dialog::Pending::answered(path), bytes));
            state.tick(&ctx);
            assert!(state.archive.is_none(), "the answer is taken once");
        };
        answer(&mut state, Some(dir.join("analyse").to_string_lossy().into_owned()));
        let data = std::fs::read(dir.join("analyse.zip")).expect("written, with .zip added");
        let entries = versekit_core::zip::entries(&data).expect("an archive");
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(names[0].starts_with("bericht-") && names[0].ends_with(".txt"), "{names:?}");
        assert_eq!(names[1], "bild-1.png");
        let report = String::from_utf8(versekit_core::zip::read(&data, &entries[0]).unwrap()).unwrap();
        assert!(report.contains("Probe") && !report.contains("/home/spieler"), "{report}");
        let head = state.public_text().to_string();
        assert!(report.starts_with(head.lines().next().unwrap()), "title and area first: {report}");
        assert!(report.contains("bereich: ") && report.contains(Kind::Bug.label()), "{report}");
        assert!(report.contains("5.0.0-test") && !report.contains(&t("s_mel_zip_ohne_bericht")), "{report}");
        assert_eq!(state.notice().map(|n| n.0.clone()), Some(tf("s_di_zip_ok", &[("0", Arg::from("analyse.zip"))])));
        assert!(transport.bodies().is_empty(), "saving sends nothing");
        std::fs::remove_file(dir.join("analyse.zip")).unwrap();
        answer(&mut state, None);
        assert!(!dir.join("analyse.zip").exists(), "a cancelled dialog writes nothing");
        // The switch off: neither the technical report nor the images, the form stays.
        let technical = state.shown_text().unwrap().to_string();
        state.send_private = false;
        answer(&mut state, Some(dir.join("ohne").to_string_lossy().into_owned()));
        let data = std::fs::read(dir.join("ohne.zip")).expect("written");
        let entries = versekit_core::zip::entries(&data).expect("an archive");
        assert_eq!(entries.len(), 1, "no image");
        let report = String::from_utf8(versekit_core::zip::read(&data, &entries[0]).unwrap()).unwrap();
        assert!(report.contains("Titel") && report.contains("Probe") && report.contains("bereich: "), "{report}");
        assert!(report.contains(&t("s_mel_zip_ohne_bericht")), "{report}");
        let second = technical.lines().filter(|l| l.len() > 20).nth(1).expect("a line of the technical report");
        assert!(!report.contains(second), "{second}: {report}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_name_is_stored_only_when_it_differs_and_an_emptied_one_is_marked() {
        let _german = german();
        let (mut state, _, dir) = state_in("name", 200);
        state.set_reporter("Tester");
        state.commit_reporter();
        assert_eq!(facts_of::own_reporter(&state.paths), Some("Tester".to_string()));
        state.set_reporter("");
        state.commit_reporter();
        assert_eq!(facts_of::own_reporter(&state.paths), Some(String::new()), "emptied on purpose");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn times_are_read_from_the_form_of_github() {
        let _german = german();
        assert_eq!(when("1970-01-02T00:00:00Z", Lang::De), formats::date_time(Lang::De, 86_400.0));
        assert_eq!(when("2026-03-01T12:30:00Z", Lang::De), formats::date_time(Lang::De, 1_772_368_200.0));
        assert_eq!(when("kaputt", Lang::De), "kaputt");
        assert_eq!(day("2026-12-31", Lang::De), "31.12.2026");
    }

    /// Nothing sticks out of the page, in both languages, in the plain and the
    /// square scheme, at the smallest and the biggest size, narrow and wide,
    /// with a long title and description typed, in both tabs.
    /// `count` sent reports, the newest first in the list; the title of number `i` is "Meldung i" with a version.
    fn many(name: &str, count: usize) -> (DiagnoseState, std::path::PathBuf) {
        let (mut state, _, dir) = state_in(name, 200);
        let list = state.list.as_mut().expect("list");
        for i in 0..count {
            let text = format!("Text {i}");
            let title = format!("Bereich: Meldung {i} (5.15.0)");
            let at = list.prepare(&text, &text, &title, "2026-12-31").expect("entry");
            list.entries[at].sent = true;
        }
        state.preview_only = true;
        state.show_tab(1);
        (state, dir)
    }

    /// A screen with its own clock, for clicks and the wheel.
    struct Screen {
        ctx: egui::Context,
        time: f64,
        height: f32,
    }

    impl Screen {
        fn new(height: f32) -> Screen {
            Screen { ctx: context(), time: 0.0, height }
        }

        fn frame(&mut self, state: &mut DiagnoseState, events: Vec<egui::Event>) -> egui::FullOutput {
            self.time += 0.1;
            let scheme = versekit_core::theme::current();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, self.height))),
                focused: true,
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let mut output = self.ctx.run_ui(input, |ui| show(ui, scheme, state));
            output.textures_delta.clear();
            output
        }

        /// Frames until everything that moves has come to rest.
        fn rest(&mut self, state: &mut DiagnoseState) -> egui::FullOutput {
            for _ in 0..20 {
                self.frame(state, Vec::new());
            }
            self.frame(state, Vec::new())
        }

        /// Where `word` stands in sight.
        fn find(output: &egui::FullOutput, word: &str) -> Option<egui::Pos2> {
            output.shapes.iter().find_map(|c| match &c.shape {
                egui::Shape::Text(text) if text.galley.text() == word => {
                    let at = text.visual_bounding_rect().center();
                    c.clip_rect.contains(at).then_some(at)
                }
                _ => None,
            })
        }

        fn click(&mut self, state: &mut DiagnoseState, word: &str) {
            let output = self.rest(state);
            let at = Self::find(&output, word).unwrap_or_else(|| panic!("{word} is not in sight"));
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(state, vec![egui::Event::PointerMoved(at)]);
            self.frame(state, vec![button(true)]);
            self.frame(state, vec![button(false)]);
        }

        fn wheel(&mut self, state: &mut DiagnoseState, down: f32) {
            let over = egui::pos2(400.0, self.height / 2.0);
            let wheel = egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -down),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(state, vec![egui::Event::PointerMoved(over)]);
            self.frame(state, vec![wheel]);
            self.rest(state);
        }
    }

    fn number_of(state: &DiagnoseState, title: &str) -> String {
        let list = state.list.as_ref().expect("list");
        list.entries.iter().find(|e| e.title_and_version().0 == title).expect("report").number.clone()
    }

    /// A click opens a report in place, a second one closes it, never two are open, and a begun answer stays with
    /// its report through all of it.
    #[test]
    fn a_click_opens_a_report_in_place_and_a_second_one_closes_it() {
        let _german = german();
        let (mut state, dir) = many("klappen", 3);
        let mut screen = Screen::new(2000.0);
        let (two, one) = (number_of(&state, "Bereich: Meldung 2"), number_of(&state, "Bereich: Meldung 1"));
        let seen = texts(&screen.rest(&mut state));
        assert!(!seen.contains(&t("s_mel_antwort")) && !seen.iter().any(|s| s.contains("(5.15.0)")), "{seen:?}");
        screen.click(&mut state, "Bereich: Meldung 2");
        assert_eq!(state.chosen.as_deref(), Some(two.as_str()));
        let output = screen.rest(&mut state);
        let open = Screen::find(&output, &t("s_mel_antwort")).expect("the answer field");
        let below = Screen::find(&output, "Bereich: Meldung 1").expect("the next report");
        assert!(open.y < below.y, "inside its own block, above the next one");
        state.reply_text = "halb".into();
        screen.click(&mut state, "Bereich: Meldung 2");
        assert_eq!(state.chosen, None);
        assert!(!texts(&screen.rest(&mut state)).contains(&t("s_mel_antwort")));
        screen.click(&mut state, "Bereich: Meldung 1");
        assert_eq!(state.chosen.as_deref(), Some(one.as_str()));
        assert!(state.reply_text.is_empty(), "the other report has an answer of its own");
        screen.click(&mut state, "Bereich: Meldung 2");
        assert_eq!((state.chosen.as_deref(), state.reply_text.as_str()), (Some(two.as_str()), "halb"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The bar with "look for answers" stays while the list scrolls, and a head that is clicked stays where it is
    /// when the block above it closes.
    #[test]
    fn the_bar_stays_and_a_clicked_head_does_not_jump() {
        let _german = german();
        let (mut state, dir) = many("stehen", 30);
        let mut screen = Screen::new(700.0);
        screen.click(&mut state, "Bereich: Meldung 29");
        let bar = Screen::find(&screen.rest(&mut state), &t("s_mel_nachsehen")).expect("the bar");
        screen.wheel(&mut state, 400.0);
        let output = screen.rest(&mut state);
        assert_eq!(Screen::find(&output, &t("s_mel_nachsehen")), Some(bar), "the bar stays");
        assert_eq!(Screen::find(&output, "Bereich: Meldung 29"), None, "the list has moved");
        let (next, before) = (0..29)
            .rev()
            .find_map(|i| {
                let title = format!("Bereich: Meldung {i}");
                Screen::find(&output, &title).map(|at| (title, at))
            })
            .expect("a report in sight");
        screen.click(&mut state, &next);
        let after = Screen::find(&screen.rest(&mut state), &next).expect("still in sight");
        assert!((after.y - before.y).abs() < 1.5, "jumped from {} to {}", before.y, after.y);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The click on the hint of the overlay brings the answered report to the top of a long list.
    #[test]
    fn the_way_from_the_overlay_rolls_to_the_report() {
        let _german = german();
        let (mut state, dir) = many("rollen", 100);
        let list = state.list.as_mut().expect("list");
        list.entries[60].answers = 1;
        let title = list.entries[60].title_and_version().0.to_string();
        let mut screen = Screen::new(700.0);
        assert_eq!(Screen::find(&screen.rest(&mut state), &title), None, "far below");
        state.show_reports();
        let output = screen.rest(&mut state);
        let at = Screen::find(&output, &title).expect("in sight");
        assert!(at.y < 250.0, "at the top, not {}", at.y);
        assert!(texts(&output).contains(&t("s_mel_antwort")), "and open");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The head of a report is one button that says title, number, date, version and state and whether it is open.
    #[test]
    fn a_screen_reader_hears_the_whole_head() {
        let _german = german();
        let (mut state, dir) = many("vorlesen", 1);
        state.list.as_mut().expect("list").entries[0].answers = 1;
        let number = state.list.as_ref().expect("list").entries[0].number.clone();
        let mut screen = Screen::new(700.0);
        screen.ctx.enable_accesskit();
        let want = format!(
            "Bereich: Meldung 0, {number} · {} · 5.15.0, {}, {}, {}",
            day("2026-12-31", language::current()),
            t("s_mel_neu_antwort"),
            t("s_mel_nur_privat"),
            t("s_mel_offen")
        );
        let heard = |output: egui::FullOutput| {
            let update = output.platform_output.accesskit_update.expect("tree");
            let node = update.nodes.into_iter().find(|(_, node)| node.label() == Some(want.as_str()));
            node.expect("the head").1.is_expanded()
        };
        assert_eq!(heard(screen.frame(&mut state, Vec::new())), Some(false));
        state.open_report(&number);
        assert_eq!(heard(screen.frame(&mut state, Vec::new())), Some(true));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An image chosen for an answer goes to the report it was chosen for, also when another one is open by now.
    #[test]
    fn an_image_for_an_answer_never_lands_at_another_report() {
        let _german = german();
        let (mut state, _, dir) = state_in("antwortbild", 200);
        let mut png = send::PNG_SIGNATURE.to_vec();
        for (kind, body) in [(*b"IHDR", vec![0u8; 13]), (*b"IEND", Vec::new())] {
            png.extend((body.len() as u32).to_be_bytes());
            png.extend(kind);
            png.extend(&body);
            png.extend([0, 0, 0, 0]);
        }
        let path = dir.join("bild.png");
        std::fs::write(&path, &png).expect("image");
        state.open_report("VK-B");
        state.attach_to_reply("VK-A", &path.to_string_lossy());
        assert!(state.reply_pictures.is_empty(), "not under B");
        state.open_report("VK-A");
        assert_eq!(state.reply_pictures.len(), 1);
        state.attach_to_reply("VK-A", &path.to_string_lossy());
        assert_eq!(state.reply_pictures.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The head of a report is reached with the Tab key and opens with the Enter key.
    #[test]
    fn a_report_opens_with_the_keyboard() {
        let _german = german();
        let (mut state, dir) = many("tasten", 2);
        let wanted = number_of(&state, "Bereich: Meldung 0");
        let mut screen = Screen::new(900.0);
        screen.ctx.enable_accesskit();
        screen.rest(&mut state);
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let reached = (0..20).any(|_| {
            screen.frame(&mut state, vec![key(egui::Key::Tab)]);
            let output = screen.frame(&mut state, Vec::new());
            let update = output.platform_output.accesskit_update.expect("tree");
            let focus = update.focus;
            update.nodes.iter().any(|(id, node)| {
                *id == focus && node.label().is_some_and(|label| label.starts_with("Bereich: Meldung 0, "))
            })
        });
        assert!(reached, "the head takes the focus");
        screen.frame(&mut state, vec![key(egui::Key::Enter)]);
        assert_eq!(state.chosen.as_deref(), Some(wanted.as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Open red, in work yellow, done green with a tick, each with its word, and readable in every scheme. "Only
    /// private" is no state.
    #[test]
    fn the_states_have_their_colours_and_read_in_every_scheme() {
        let _german = german();
        let mut entry = reports::Entry { sent: true, ..reports::Entry::default() };
        for scheme in versekit_core::theme::schemes() {
            let mut look = |closed: bool, working: bool| {
                (entry.closed, entry.working) = (closed, working);
                state_of(&entry, scheme)
            };
            let [open, working, done] = [look(false, false), look(false, true), look(true, false)];
            assert_eq!(open, (t("s_mel_offen"), scheme.red_text(), None), "{}", scheme.id);
            assert_eq!(working, (t("s_mel_arbeit"), scheme.yellow, None), "{}", scheme.id);
            assert_eq!(done, (t("s_mel_erledigt"), scheme.good, Some("circle-check")), "{}", scheme.id);
            for tone in [open.1, working.1, done.1] {
                let read = tone.contrast(scheme.surface);
                assert!(read >= 4.5, "{}: {read:.1}", scheme.id);
            }
        }
    }

    /// Finished reports wait in their own group, shut at first and remembered. One with an unread answer stays
    /// above, and an opened one keeps its place until it is closed.
    #[test]
    fn finished_reports_wait_in_their_group() {
        let _german = german();
        let (mut state, dir) = many("gruppe", 3);
        let list = state.list.as_mut().expect("list");
        (list.entries[0].closed, list.entries[1].closed) = (true, true);
        list.entries[1].answers = 1;
        list.entries[1].public = true;
        let number = list.entries[1].number.clone();
        let message = reports::Message { from_developer: true, at: "2026-12-31T10:00:00Z".into(), text: "Ja".into() };
        state.talks.insert(number.clone(), Talk { number, known: true, messages: vec![message], ..Talk::default() });
        let mut screen = Screen::new(2000.0);
        let (read, unread) = ("Bereich: Meldung 2", "Bereich: Meldung 1");
        let head = tf("s_mel_erledigt_gruppe", &[("0", Arg::from(1_usize))]);
        let output = screen.rest(&mut state);
        assert_eq!(Screen::find(&output, read), None, "hidden in the shut group");
        let above = Screen::find(&output, unread).expect("unread stays above");
        assert!(above.y < Screen::find(&output, &head).expect("the group").y);
        screen.click(&mut state, unread);
        let output = screen.rest(&mut state);
        assert!(!state.list.as_ref().expect("list").entries[1].unread(), "read now");
        let stays = Screen::find(&output, unread).expect("still there");
        assert!(stays.y < Screen::find(&output, &head).expect("the group").y, "does not jump while open");
        screen.click(&mut state, unread);
        let head = tf("s_mel_erledigt_gruppe", &[("0", Arg::from(2_usize))]);
        screen.click(&mut state, &head);
        let output = screen.rest(&mut state);
        let head_at = Screen::find(&output, &head).expect("the group");
        for title in [read, unread] {
            assert!(Screen::find(&output, title).expect("in the group").y > head_at.y, "{title}");
        }
        let seen = texts(&output);
        assert!(seen.contains(&t("s_mel_nur_privat")) && seen.contains(&t("s_mel_erledigt")), "both: {seen:?}");
        assert!(state.paths.setting_bool(DONE_OPEN_SETTING, false), "remembered");
        screen.click(&mut state, &head);
        assert!(!state.paths.setting_bool(DONE_OPEN_SETTING, true));
        // The hint of the overlay about a finished report, with nothing unread: the group opens.
        state.show_reports();
        assert!(state.done_open);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// In a finished report that takes answers the page says that one opens it again; a locked one does not.
    #[test]
    fn a_finished_report_says_that_an_answer_opens_it_again() {
        let _german = german();
        let (mut state, dir) = many("wieder", 1);
        let number = state.list.as_ref().expect("list").entries[0].number.clone();
        state.open_report(&number);
        let mut screen = Screen::new(2000.0);
        let hint = t("s_mel_wieder_offen");
        assert!(!texts(&screen.rest(&mut state)).contains(&hint), "not while it is open");
        state.list.as_mut().expect("list").entries[0].closed = true;
        assert!(texts(&screen.rest(&mut state)).contains(&hint));
        let talk = Talk { number: number.clone(), known: true, closed: true, locked: true, ..Talk::default() };
        state.talks.insert(number, talk);
        assert!(!texts(&screen.rest(&mut state)).contains(&hint), "locked takes no answer");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Opening a closed report notes that its end was looked at, for that report only, and stores it.
    #[test]
    fn opening_a_finished_report_notes_that_its_end_was_seen() {
        let _german = german();
        let (mut state, dir) = many("ende", 2);
        for entry in &mut state.list.as_mut().expect("list").entries {
            entry.closed = true;
        }
        let number = state.list.as_ref().expect("list").entries[0].number.clone();
        let mut screen = Screen::new(2000.0);
        screen.rest(&mut state);
        let seen = |state: &DiagnoseState| -> Vec<bool> {
            state.list.as_ref().expect("list").entries.iter().map(|e| e.end_seen).collect()
        };
        assert_eq!(seen(&state), [false, false], "listed is not looked at");
        state.set_done_open(true);
        state.open_report(&number);
        screen.rest(&mut state);
        assert_eq!(seen(&state), [true, false]);
        let stored = std::fs::read_to_string(state.paths.app_file(reports::FILE)).unwrap_or_default()
            + &std::fs::read_to_string(state.paths.app_file(reports::TEST_FILE)).unwrap_or_default();
        assert_eq!(stored.matches("\"ende_gesehen\":true").count(), 1, "{stored}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The program notes how many images went with an answer and says it under that message, also under one that
    /// holds no words of the player; old entries say nothing.
    #[test]
    fn the_images_that_went_along_are_named_under_the_message() {
        let _german = german();
        let (mut state, _, dir) = state_in("mitgesendet", 200);
        state.show_tab(1);
        let ctx = context();
        send_and_wait(&ctx, &mut state, true);
        let entry = &state.list.as_ref().expect("list").entries[0];
        assert_eq!(entry.pictures, 0, "no image, no line");
        let number = entry.number.clone();
        let message = |developer, text: &str| reports::Message {
            from_developer: developer,
            at: "2026-12-31T10:00:00Z".into(),
            text: text.into(),
        };
        let mut talk = Talk { number: number.clone(), known: true, ..Talk::default() };
        talk.messages = vec![message(false, "alt"), message(true, "Danke")];
        state.talks.insert(number.clone(), talk.clone());
        state.open_report(&number);
        state.reply_pictures = vec![Picture { name: "a.png".into(), kind: ImageKind::Png, data: vec![1] }];
        state.send_reply(&ctx);
        crate::wait_for(|| {
            state.background(&ctx);
            state.replying.is_none() && state.asking.is_none()
        });
        assert_eq!(state.list.as_ref().expect("list").entries[0].reply_pictures, [(1, 1)]);
        talk.messages.push(message(false, "Bild privat mitgeschickt."));
        state.talks.insert(number, talk);
        let mut screen = Screen::new(2000.0);
        let output = screen.rest(&mut state);
        let one = t("s_mel_bild_eins");
        let at = Screen::find(&output, &one).expect("the line");
        assert!(at.y > Screen::find(&output, "Bild privat mitgeschickt.").expect("that answer").y);
        assert_eq!(texts(&output).iter().filter(|s| **s == one).count(), 1, "under no other message");
        state.list.as_mut().expect("list").entries[0].pictures = 3;
        let seen = texts(&screen.rest(&mut state));
        assert!(seen.contains(&tf("s_mel_bild_viele", &[("0", Arg::from(3_usize))])), "{seen:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_page_fits_at_every_size() {
        let _german = german();
        let (mut state, _, dir) = state_in("passt", 200);
        state.set_message(&"Ein langer Satz ohne Ende, der umbrechen muss. ".repeat(12));
        state.set_title(&"Ein sehr langer Titel ".repeat(5));
        state.pictures.push(Picture {
            name: "ein-sehr-langer-bildname".repeat(4),
            data: vec![1],
            kind: ImageKind::Png,
        });
        if let Some(list) = &mut state.list {
            let at = list.prepare("ab", "x", &"Ein sehr langer Titel ".repeat(5), "2026-12-31").expect("entry");
            list.entries[at].sent = true;
            state.chosen = Some(list.entries[at].number.clone());
            for i in 0..99 {
                let text = format!("Text {i}");
                let at = list.prepare(&text, &text, &"Langertitelohnepause".repeat(8), "2026-12-31").expect("entry");
                list.entries[at].sent = true;
                list.entries[at].answers = 1;
            }
        }
        if let Some(number) = state.chosen.clone() {
            let message = reports::Message {
                from_developer: true,
                at: "2026-12-31T10:00:00Z".into(),
                text: "Eine lange Antwort ohne Ende. ".repeat(20),
            };
            let talk =
                reports::Talk { number: number.clone(), messages: vec![message], others: 3, ..Default::default() };
            state.talks.insert(number, talk);
        }
        let mut findings = Vec::new();
        for choice in [language::Choice::De, language::Choice::En] {
            language::set_thread_language(choice);
            for id in ["original", "krt"] {
                versekit_core::theme::set_thread_current(id);
                for points in [0, 3, 7] {
                    for width in [400.0_f32, 880.0, 1800.0] {
                        let ctx = context();
                        crate::apply_size(&ctx, points);
                        let scheme = versekit_core::theme::current();
                        for tab in [0, 1] {
                            state.show_tab(tab);
                            let mut overflow = 0.0_f32;
                            for _ in 0..3 {
                                let input = egui::RawInput {
                                    screen_rect: Some(egui::Rect::from_min_size(
                                        egui::Pos2::ZERO,
                                        egui::vec2(width, 900.0),
                                    )),
                                    ..Default::default()
                                };
                                let mut output = ctx.run_ui(input, |ui| {
                                    let shown =
                                        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                                            ui.set_max_width(ui.available_width() - crate::layout::SAFETY);
                                            show(ui, scheme, &mut state);
                                        });
                                    overflow = (shown.content_size.x - shown.inner_rect.width()).max(0.0);
                                });
                                output.textures_delta.clear();
                                // Painted text takes no room: look that none of it leaves what it is drawn in.
                                for shape in &output.shapes {
                                    if tab == 1
                                        && let egui::Shape::Text(text) = &shape.shape
                                        && text.visual_bounding_rect().right() > shape.clip_rect.right() + 1.0
                                    {
                                        let word: String = text.galley.text().chars().take(30).collect();
                                        findings
                                            .push(format!("{choice:?} {id} {points} {width}: „{word}“ ragt hinaus"));
                                    }
                                }
                                std::thread::sleep(Duration::from_millis(5));
                            }
                            if overflow > 0.5 {
                                findings.push(format!(
                                    "{choice:?} {id} Größe {points} Breite {width} Reiter {tab}: {overflow:.0} zu breit"
                                ));
                            }
                        }
                    }
                }
            }
        }
        language::set_thread_language(language::Choice::De);
        versekit_core::theme::set_thread_current(versekit_core::theme::DEFAULT);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(findings.is_empty(), "abgeschnitten ({}):\n{}", findings.len(), findings.join("\n"));
    }
}
