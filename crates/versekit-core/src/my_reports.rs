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

//! "My reports": sending a report to the relay, asking for answers and replying, and the list of the own reports.
//!
//! The list is `meldungen.json` in the data folder. It holds the secret of every report: whoever has it reads and
//! answers that one conversation, so it is stored before the first request and never shown.
//!
//! ⚠ A report that did not arrive keeps its secret. The relay derives the number from the secret, so sending the
//! same report again finishes what is missing instead of creating a second one.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::basetool::http::{Request, Transport};
use crate::basetool::jose::sha256;
use crate::language::{Arg, Lang, t_in, tf_in};
use crate::paths::Paths;
use crate::redact::Redactor;
use crate::report_public::{Kind, Redacted, new_secret, number_of_secret};
use crate::report_send::{Attachment, FILES_MAX, SEND_LIMIT, Target, capped};

pub const FILE: &str = "meldungen.json";
/// The list of a run whose reports go to another receiver than the built-in one: test reports stay apart.
pub const TEST_FILE: &str = "meldungen-test.json";
/// So many reports the list keeps; the oldest goes first.
pub const KEEP: usize = 100;
/// So many reports the relay answers for in one request.
pub const ASK_AT_ONCE: usize = 15;
/// The longest a reply is.
pub const REPLY_MAX: usize = 4000;
/// The program asks on its own at most this often (seconds).
pub const ASK_EVERY: i64 = 6 * 60 * 60;
/// The text keys of the rows the overlay shows about own reports: one answer, several, a report done.
pub const HINT_KEYS: [&str; 3] = ["ov_meldung_antwort", "ov_meldung_antworten", "ov_meldung_erledigt"];

/// Why a request did not work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// No target in this version or switched off.
    NoTarget,
    TooLarge,
    /// Too many from this computer or for this report.
    TooMany,
    /// The same report is being sent at this moment.
    Busy,
    /// GitHub did not answer. `private`: the report itself is already with the developer.
    GitHub {
        private: bool,
    },
    /// The conversation is closed for comments.
    Locked,
    /// Public writing is switched off at the moment.
    Stopped,
    /// The relay takes no further large report right now: a moment later it does.
    Crowded,
    /// The relay does not know the report, or the secret does not fit.
    Unknown,
    /// The issue of the report was deleted.
    Gone,
    /// The relay answered and did not take the request (the status code).
    Rejected(u16),
    Unreachable,
}

impl Failure {
    pub fn text(self, lang: Lang) -> String {
        if let Failure::Rejected(status) = self {
            return tf_in(lang, "s_mel_abgelehnt", &[("0", Arg::from(status.to_string().as_str()))]);
        }
        t_in(
            lang,
            match self {
                Failure::NoTarget => "m_bericht_kein_ziel",
                Failure::TooLarge => "m_berichtv_zugross",
                Failure::TooMany => "m_berichtv_zuviel",
                Failure::Busy => "s_mel_laeuft",
                Failure::Crowded => "s_mel_viel_los",
                Failure::GitHub { private: true } => "s_mel_github_privat",
                Failure::GitHub { private: false } => "s_mel_github",
                Failure::Locked => "s_mel_gesperrt",
                Failure::Stopped => "s_mel_angehalten",
                Failure::Unknown => "s_mel_unbekannt",
                Failure::Gone => "s_mel_geloescht",
                Failure::Rejected(_) => "s_mel_abgelehnt",
                Failure::Unreachable => "m_berichtv_weg",
            },
        )
    }
}

/// The address of one path of the relay: `…/bericht` of the target becomes `…/v2/<path>`.
fn address(target: &Target, path: &str) -> Option<String> {
    let base = target.address()?.trim_end_matches('/');
    let base = base.strip_suffix("/bericht").unwrap_or(base);
    Some(format!("{base}/v2/{path}"))
}

/// A file of a form: name, type, content.
type Part<'a> = (&'a str, &'a str, Vec<u8>);

/// Pictures and archives as the relay takes them: in Base64, so it has nothing to encode (`"encoding": "base64"`).
fn encoded(files: &[Attachment]) -> Result<Vec<Part<'_>>, Failure> {
    if files.iter().map(|a| a.data.len()).sum::<usize>() > SEND_LIMIT {
        return Err(Failure::TooLarge);
    }
    Ok(files.iter().map(|a| (a.name.as_str(), a.mime.as_str(), STANDARD.encode(&a.data).into_bytes())).collect())
}

/// A form with the fields of the request in `meta` and the files after it.
fn form(meta: &Value, files: &[(&str, &str, &[u8])]) -> (String, Vec<u8>) {
    // The boundary must not occur in the parts: a hash of them, which they cannot contain.
    let mut seed = meta.to_string().into_bytes();
    for (_, _, data) in files {
        seed.extend_from_slice(&sha256(data));
    }
    let boundary: String = sha256(&seed).iter().take(16).map(|b| format!("{b:02x}")).collect();
    let mut body =
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"meta\"\r\n\r\n{meta}\r\n").into_bytes();
    for (index, (name, mime, data)) in files.iter().enumerate() {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"files[{index}]\"; filename=\"{name}\"\r\nContent-Type: {mime}\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// The longest request: the files of [`SEND_LIMIT`] bytes in Base64, and the fields.
const BODY_LIMIT: usize = SEND_LIMIT / 3 * 4 + 64 * 1024;

/// How long a report or a reply may take: the files have to get there, and the relay stores them one by one before
/// it answers.
pub const UPLOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// One POST; the answer as JSON (`Null` for an empty one). `limit` for an upload, `None` for the usual limit.
fn post(
    transport: &dyn Transport,
    url: String,
    kind: String,
    body: Vec<u8>,
    limit: Option<std::time::Duration>,
) -> Result<Value, Failure> {
    if body.len() > BODY_LIMIT {
        return Err(Failure::TooLarge);
    }
    let request = Request {
        method: "POST".into(),
        url,
        headers: vec![("Content-Type".into(), kind), ("User-Agent".into(), "VerseKit".into())],
        body: Some(body),
    };
    let sent = match limit {
        Some(limit) => transport.send_within(&request, limit),
        None => transport.send(&request),
    };
    let answer = sent.map_err(|error| {
        crate::errors::record("reports.send", &error.code);
        Failure::Unreachable
    })?;
    let value: Value = serde_json::from_slice(&answer.body).unwrap_or(Value::Null);
    if (200..300).contains(&answer.status) {
        return Ok(value);
    }
    crate::errors::record("reports.send", &format!("HTTP {}", answer.status));
    Err(match answer.status {
        404 => Failure::Unknown,
        410 => Failure::Gone,
        409 => Failure::Busy,
        413 => Failure::TooLarge,
        423 => Failure::Locked,
        429 => Failure::TooMany,
        502 => Failure::GitHub { private: value["private"].as_bool().unwrap_or(false) },
        503 if String::from_utf8_lossy(&answer.body).trim() == "aus" => Failure::Stopped,
        503 if String::from_utf8_lossy(&answer.body).trim() == "voll" => Failure::Crowded,
        status => Failure::Rejected(status),
    })
}

/// What the relay did with a report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sent {
    pub number: String,
    pub published: bool,
    pub url: Option<String>,
    /// Why a report meant to be public is only with the developer: `aus` or `limit`.
    pub reason: Option<String>,
    /// The same crash was already there and was counted up.
    pub duplicate: bool,
}

/// The fields of a report as the relay reads them.
fn meta_of(redacted: &Redacted, secret: &str, publish: bool) -> Value {
    let fields = redacted.fields();
    let lang = if fields.lang() == Lang::En { "en" } else { "de" };
    let mut meta = json!({
        "secret": secret,
        "version": fields.version,
        "system": fields.system,
        "kind": fields.kind.key(),
        "area": crate::report_public::AREAS[fields.area.min(crate::report_public::AREAS.len() - 1)].0,
        "title": fields.title,
        "text": fields.text,
        "name": fields.name,
        "name_public": fields.name_public,
        "publish": publish,
        "lang": lang,
    });
    if let Some(often) = fields.often.filter(|_| fields.kind == Kind::Bug) {
        meta["often"] = json!(often.key());
    }
    if let Some((message, place)) = &fields.crash
        && fields.kind == Kind::Crash
    {
        meta["crash"] = json!({ "message": message, "place": place });
    }
    meta
}

/// Sends one report. `report` is the technical report as file name and text; images and the scan archive follow.
pub fn send_report(
    transport: &dyn Transport,
    target: &Target,
    fields: &Redacted,
    secret: &str,
    publish: bool,
    report: (&str, &str),
    attachments: &[Attachment],
) -> Result<Sent, Failure> {
    let url = address(target, "report").ok_or(Failure::NoTarget)?;
    let attached = encoded(&attachments[..attachments.len().min(FILES_MAX)])?;
    // Rather cut than turned away: the head and the start of the report say the most.
    let text = capped(report.1, fields.fields().lang.unwrap_or_else(crate::language::current));
    let mut files: Vec<(&str, &str, &[u8])> = vec![(report.0, "text/plain; charset=utf-8", text.as_bytes())];
    files.extend(attached.iter().map(|(name, mime, data)| (*name, *mime, data.as_slice())));
    let mut meta = meta_of(fields, secret, publish);
    meta["encoding"] = json!("base64");
    let (kind, body) = form(&meta, &files);
    let value = post(transport, url, kind, body, Some(UPLOAD_TIMEOUT))?;
    let word = |key: &str| value[key].as_str().map(str::to_string);
    Ok(Sent {
        number: word("number").ok_or(Failure::Unreachable)?,
        published: value["published"].as_bool().unwrap_or(false),
        url: github_url(value["url"].as_str()),
        reason: word("reason"),
        duplicate: value["duplicate"].as_bool().unwrap_or(false),
    })
}

/// An address the page may open: only one of GitHub, wherever it comes from (the relay or the stored file).
fn github_url(value: Option<&str>) -> Option<String> {
    value.filter(|url| url.starts_with("https://github.com/")).map(str::to_string)
}

/// One message of a conversation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub from_developer: bool,
    /// ISO 8601, as GitHub gives it.
    pub at: String,
    pub text: String,
}

/// The state of one report on the other side.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Talk {
    pub number: String,
    pub known: bool,
    /// The issue was deleted on GitHub.
    pub gone: bool,
    pub public: bool,
    pub closed: bool,
    pub locked: bool,
    /// The developer works on it (label "in Arbeit").
    pub working: bool,
    pub url: Option<String>,
    pub messages: Vec<Message>,
    /// Comments of other people: only counted, read on GitHub.
    pub others: u64,
}

fn talk_of(value: &Value) -> Talk {
    let flag = |key: &str| value[key].as_bool().unwrap_or(false);
    let messages = value["messages"].as_array().map(|list| {
        list.iter()
            .map(|m| Message {
                from_developer: m["from"].as_str() == Some("dev"),
                at: m["at"].as_str().unwrap_or_default().to_string(),
                text: crate::report_public::clean(m["text"].as_str().unwrap_or_default()),
            })
            .collect()
    });
    Talk {
        number: value["number"].as_str().unwrap_or_default().to_string(),
        known: flag("known"),
        gone: flag("gone"),
        public: flag("public"),
        closed: value["state"].as_str() == Some("closed"),
        locked: flag("locked"),
        working: flag("working"),
        url: github_url(value["url"].as_str()),
        messages: messages.unwrap_or_default(),
        others: value["others"].as_u64().unwrap_or(0),
    }
}

/// Asks for the state and answers of at most [`ASK_AT_ONCE`] reports (number and secret).
pub fn status(transport: &dyn Transport, target: &Target, reports: &[(String, String)]) -> Result<Vec<Talk>, Failure> {
    let url = address(target, "status").ok_or(Failure::NoTarget)?;
    let asked: Vec<Value> =
        reports.iter().take(ASK_AT_ONCE).map(|(number, secret)| json!({"number": number, "secret": secret})).collect();
    let body = json!({ "reports": asked }).to_string().into_bytes();
    let value = post(transport, url, "application/json".into(), body, None)?;
    let list = value["reports"].as_array().ok_or(Failure::Unreachable)?;
    Ok(list.iter().map(talk_of).collect())
}

/// [`status`] for several groups of reports, one request after the other. What came before a failure stays.
pub fn status_all(
    transport: &dyn Transport,
    target: &Target,
    groups: &[Vec<(String, String)>],
) -> (Vec<Talk>, Option<Failure>) {
    let mut talks = Vec::new();
    for group in groups {
        match status(transport, target, group) {
            Ok(more) => talks.extend(more),
            Err(failure) => return (talks, Some(failure)),
        }
    }
    (talks, None)
}

/// Sends a reply. `id` (32 hexadecimal digits) stays the same for a repeated attempt, so it appears once.
pub fn reply(
    transport: &dyn Transport,
    target: &Target,
    (number, secret): (&str, &str),
    (id, text): (&str, &str),
    images: &[Attachment],
    lang: Lang,
    redactor: &Redactor,
) -> Result<(), Failure> {
    let url = address(target, "reply").ok_or(Failure::NoTarget)?;
    let meta = json!({
        "number": number,
        "secret": secret,
        "id": id,
        "text": crate::report_public::redacted_reply(text, redactor, REPLY_MAX),
        "lang": if lang == Lang::En { "en" } else { "de" },
        "encoding": "base64",
    });
    let attached = encoded(images)?;
    let files: Vec<(&str, &str, &[u8])> =
        attached.iter().map(|(name, mime, data)| (*name, *mime, data.as_slice())).collect();
    let (kind, body) = form(&meta, &files);
    post(transport, url, kind, body, Some(UPLOAD_TIMEOUT)).map(|_| ())
}

// ---------------------------------------------------------------- The list

/// One own report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub number: String,
    pub secret: String,
    pub title: String,
    /// What the player wrote, the first message of the conversation, as it went out.
    pub text: String,
    /// [`Redacted::content`] of the report: only the same content finishes a report that did not arrive.
    pub content: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Arrived at the relay. Else it waits for another attempt with the same secret.
    pub sent: bool,
    pub public: bool,
    pub closed: bool,
    /// The player has opened the report since it was closed; forgotten when it is open again.
    pub end_seen: bool,
    pub working: bool,
    /// Deleted on the other side: there is nothing to ask and nothing to answer.
    pub gone: bool,
    pub url: Option<String>,
    /// Messages of the developer the player has seen, and how many there are.
    pub seen: u64,
    pub answers: u64,
    /// The id of a reply that did not arrive yet, with the fingerprint of its text.
    pub reply: Option<(String, String)>,
    /// Images that went with the report.
    pub pictures: u64,
    /// For each answer with images: its place among the player's own messages of the conversation, and how many.
    pub reply_pictures: Vec<(u64, u64)>,
}

impl Entry {
    /// Images that went with the player's own message number `place` of the conversation.
    pub fn pictures_of_reply(&self, place: u64) -> u64 {
        self.reply_pictures.iter().find(|(at, _)| *at == place).map_or(0, |(_, count)| *count)
    }

    /// Notes the images of an answer that arrived at `place`; an earlier note for the place gives way.
    pub fn note_reply_pictures(&mut self, place: u64, count: u64) {
        self.reply_pictures.retain(|(at, _)| *at != place);
        if count > 0 {
            self.reply_pictures.push((place, count));
        }
    }

    /// Closed and not yet looked at: the overlay says so.
    pub fn end_unseen(&self) -> bool {
        self.closed && !self.end_seen && !self.gone
    }

    /// The developer has written something new: the dot on the page.
    pub fn unread(&self) -> bool {
        self.answers > self.seen
    }

    /// The title as the list shows it and, apart from it, the version the public title ends with ([`title`]).
    ///
    /// [`title`]: crate::report_public::title
    pub fn title_and_version(&self) -> (&str, Option<&str>) {
        let is_version = |word: &str| {
            let numbers: Vec<&str> = word.split('-').next().unwrap_or_default().split('.').collect();
            numbers.len() == 3 && numbers.iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        };
        match self.title.strip_suffix(')').and_then(|title| title.rsplit_once(" (")) {
            Some((name, version)) if is_version(version) => (name, Some(version)),
            _ => (&self.title, None),
        }
    }
}

/// The own reports, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    pub entries: Vec<Entry>,
    /// When the relay was last asked (seconds since 1970).
    pub asked: i64,
    /// The list of test reports ([`TEST_FILE`]).
    pub test: bool,
}

fn fingerprint(text: &str, images: &[Vec<u8>]) -> String {
    let mut all = sha256(text.as_bytes()).to_vec();
    for image in images {
        all.extend_from_slice(&sha256(image));
    }
    sha256(&all).iter().take(8).map(|b| format!("{b:02x}")).collect()
}

impl List {
    /// The list that belongs to `target`: the one of the player for the built-in relay (and without any target),
    /// else the one of the test reports.
    fn file(test: bool) -> &'static str {
        if test { TEST_FILE } else { FILE }
    }

    /// A list that cannot be understood would stop every further report: it is renamed, never deleted, and the next
    /// load starts an empty one. A file that only cannot be read right now stays where it is. The new name ends like
    /// the old one, so the backup leaves it out as well: it holds the secrets.
    pub fn set_aside_damaged(paths: &Paths, target: &Target) -> bool {
        let test = target.address().is_some_and(|address| address != crate::redact::RELAY);
        let file = std::path::PathBuf::from(paths.app_file(List::file(test)));
        let Ok(bytes) = std::fs::read(&file) else { return false };
        let understood = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
            .is_some_and(|value| value["meldungen"].is_array());
        if understood {
            return false;
        }
        let seconds = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_secs());
        let aside = file.with_file_name(format!("beschaedigt-{seconds}-{}", List::file(test)));
        match std::fs::rename(&file, aside) {
            Ok(()) => true,
            Err(error) => {
                crate::errors::record("reports.aside", &error);
                false
            }
        }
    }

    /// The stored list; an empty one if there is none. `None` if the file is there and unreadable: then it is not
    /// written over, it holds the secrets.
    pub fn load(paths: &Paths, target: &Target) -> Option<List> {
        let test = target.address().is_some_and(|address| address != crate::redact::RELAY);
        let text = match std::fs::read_to_string(paths.app_file(List::file(test))) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Some(List { test, ..List::default() });
            }
            Err(error) => {
                crate::errors::record("reports.load", &error);
                return None;
            }
        };
        let value: Value = serde_json::from_str(&text).map_err(|e| crate::errors::record("reports.load", &e)).ok()?;
        let entries = value["meldungen"].as_array()?.iter().map(|e| {
            let word = |key: &str| e[key].as_str().unwrap_or_default().to_string();
            let flag = |key: &str| e[key].as_bool().unwrap_or(false);
            Entry {
                number: word("nummer"),
                secret: word("geheimnis"),
                title: word("titel"),
                text: word("text"),
                content: word("inhalt"),
                date: word("datum"),
                sent: flag("gesendet"),
                public: flag("oeffentlich"),
                closed: flag("erledigt"),
                end_seen: flag("ende_gesehen"),
                working: flag("in_arbeit"),
                gone: flag("geloescht"),
                url: github_url(e["adresse"].as_str()),
                seen: e["gelesen"].as_u64().unwrap_or(0),
                answers: e["antworten"].as_u64().unwrap_or(0),
                reply: e["antwort"]["id"]
                    .as_str()
                    .map(|id| (id.to_string(), e["antwort"]["pruefsumme"].as_str().unwrap_or_default().to_string())),
                pictures: e["bilder"].as_u64().unwrap_or(0),
                reply_pictures: e["antwort_bilder"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|pair| Some((pair[0].as_u64()?, pair[1].as_u64()?)))
                    .collect(),
            }
        });
        Some(List { entries: entries.collect(), asked: value["nachgesehen"].as_i64().unwrap_or(0), test })
    }

    pub fn save(&self, paths: &Paths) -> std::io::Result<()> {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|e| {
                json!({
                    "nummer": e.number,
                    "geheimnis": e.secret,
                    "titel": e.title,
                    "text": e.text,
                    "inhalt": e.content,
                    "datum": e.date,
                    "gesendet": e.sent,
                    "oeffentlich": e.public,
                    "erledigt": e.closed,
                    "ende_gesehen": e.end_seen,
                    "in_arbeit": e.working,
                    "geloescht": e.gone,
                    "adresse": e.url,
                    "gelesen": e.seen,
                    "antworten": e.answers,
                    "antwort": e.reply.as_ref().map(|(id, sum)| json!({"id": id, "pruefsumme": sum})),
                    "bilder": e.pictures,
                    "antwort_bilder": e.reply_pictures,
                })
            })
            .collect();
        let text = json!({"meldungen": entries, "nachgesehen": self.asked}).to_string();
        let file = paths.app_file(List::file(self.test));
        crate::jsonio::write_text_atomic(&file, &text, crate::jsonio::Newline::Keep)
    }

    /// The secret a report with this content goes out with: the one of the report still waiting with the same content
    /// (a second attempt then creates nothing twice, also after a restart), else `current` if no report has it, else
    /// a new one. `None` without random numbers.
    pub fn secret_for(&self, current: &str, content: &str) -> Option<String> {
        if let Some(entry) = self.entries.iter().find(|e| !e.sent && e.content == content) {
            return Some(entry.secret.clone());
        }
        if self.entries.iter().any(|e| e.secret == current) { new_secret() } else { Some(current.to_string()) }
    }

    /// The entry for a report about to be sent, with the secret of [`List::secret_for`]. Returns its position.
    pub fn prepare(&mut self, current: &str, content: &str, title: &str, date: &str) -> Option<usize> {
        let secret = self.secret_for(current, content)?;
        if let Some(found) = self.entries.iter().position(|e| e.secret == secret) {
            return Some(found);
        }
        let entry = Entry {
            content: content.to_string(),
            number: number_of_secret(&secret),
            secret,
            title: title.to_string(),
            date: date.to_string(),
            ..Entry::default()
        };
        self.entries.insert(0, entry);
        self.entries.truncate(KEEP);
        Some(0)
    }

    /// Notes that a report arrived.
    pub fn arrived(&mut self, index: usize, sent: &Sent) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.sent = true;
            entry.number.clone_from(&sent.number);
            entry.public = sent.published;
            entry.url.clone_from(&sent.url);
        }
    }

    /// The id for a reply with this text and these images: the one of the attempt that did not arrive, else a new one.
    pub fn reply_id(&mut self, index: usize, text: &str, images: &[Vec<u8>]) -> Option<String> {
        let entry = self.entries.get_mut(index)?;
        let sum = fingerprint(text, images);
        match &entry.reply {
            Some((id, known)) if *known == sum => Some(id.clone()),
            _ => {
                let id: String = new_secret()?.chars().take(32).collect();
                entry.reply = Some((id.clone(), sum));
                Some(id)
            }
        }
    }

    /// The reply arrived.
    pub fn replied(&mut self, index: usize) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.reply = None;
        }
    }

    /// The reports to ask for, in groups of [`ASK_AT_ONCE`], one request each: every open one, and in the places
    /// left in the last group closed ones, others at every time (`now`). At most seven requests for [`KEEP`]
    /// reports, the relay takes ten in a minute.
    pub fn to_ask(&self, now: i64) -> Vec<Vec<(String, String)>> {
        let pair = |e: &Entry| (e.number.clone(), e.secret.clone());
        let mut wanted: Vec<(String, String)> =
            self.entries.iter().filter(|e| e.sent && !e.closed && !e.gone).map(pair).collect();
        // A deleted one is asked in turns like a closed one: should it be there after all, it comes back.
        let mut closed: Vec<(String, String)> =
            self.entries.iter().filter(|e| e.sent && (e.closed || e.gone)).map(pair).collect();
        // With the last group full the closed ones get a group of their own, or they would never be asked for.
        let free = ASK_AT_ONCE - wanted.len() % ASK_AT_ONCE;
        if !closed.is_empty() {
            // As many further each time as there is room for, so that every one has its turn.
            let turn = usize::try_from(now / ASK_EVERY).unwrap_or(0) % closed.len().div_ceil(free);
            let start = (turn * free) % closed.len();
            closed.rotate_left(start);
        }
        wanted.extend(closed.into_iter().take(free));
        wanted.chunks(ASK_AT_ONCE).map(<[_]>::to_vec).collect()
    }

    /// Whether the program may ask on its own now: only with a sent report, and not before [`ASK_EVERY`].
    pub fn due(&self, now: i64) -> bool {
        self.entries.iter().any(|e| e.sent) && now.saturating_sub(self.asked) >= ASK_EVERY
    }

    /// Takes over what the relay said.
    pub fn take(&mut self, talks: &[Talk], now: i64) {
        self.asked = now;
        for talk in talks.iter().filter(|t| t.known) {
            if let Some(entry) = self.entries.iter_mut().find(|e| e.number == talk.number) {
                entry.public = talk.public;
                entry.closed = talk.closed;
                entry.end_seen &= talk.closed;
                entry.working = talk.working;
                entry.gone = talk.gone;
                entry.url.clone_from(&talk.url);
                entry.answers = talk.messages.iter().filter(|m| m.from_developer).count() as u64;
            }
        }
    }

    /// The player has a closed report in front of them; `true` when that is new.
    pub fn see_end(&mut self, index: usize) -> bool {
        match self.entries.get_mut(index) {
            Some(entry) if entry.end_unseen() => {
                entry.end_seen = true;
                true
            }
            _ => false,
        }
    }

    /// The player has the conversation in front of them.
    pub fn read(&mut self, index: usize) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.seen = entry.answers;
        }
    }

    /// Any answer not read yet: the dot.
    pub fn unread(&self) -> bool {
        self.entries.iter().any(Entry::unread)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basetool::error::ApiError;
    use crate::basetool::http::Response;
    use crate::paths::Host;
    use crate::pypath::Flavor;
    use crate::report_public::{PublicFields, redacted};
    use crate::report_send::REPORT_MAX;
    use std::sync::Mutex;

    #[test]
    fn the_images_of_an_answer_are_kept_for_its_place() {
        let mut entry = Entry::default();
        entry.note_reply_pictures(1, 2);
        entry.note_reply_pictures(3, 1);
        assert_eq!([0, 1, 3].map(|place| entry.pictures_of_reply(place)), [0, 2, 1]);
        entry.note_reply_pictures(1, 0);
        assert_eq!(entry.reply_pictures, [(3, 1)]);
    }

    /// Looking at a closed report is noted once, and an answer of the relay that says open again forgets it.
    #[test]
    fn the_end_of_a_report_is_seen_once_per_closing() {
        let mut list = List {
            entries: vec![Entry { number: "VK-1".into(), closed: true, ..Entry::default() }],
            ..List::default()
        };
        assert!(list.entries[0].end_unseen());
        assert!(list.see_end(0));
        assert!(!list.see_end(0), "once");
        let talk = |closed| Talk { number: "VK-1".into(), known: true, closed, ..Talk::default() };
        list.take(&[talk(true)], 1);
        assert!(list.entries[0].end_seen, "still closed: still seen");
        list.take(&[talk(false)], 2);
        assert!(!list.entries[0].end_seen && !list.entries[0].end_unseen(), "open again");
        list.take(&[talk(true)], 3);
        assert!(list.entries[0].end_unseen(), "closed once more");
    }

    #[test]
    fn the_version_is_taken_off_the_title_and_nothing_else() {
        for (title, name, version) in [
            ("Overlay: Karte (HUD) (5.15.0)", "Overlay: Karte (HUD)", Some("5.15.0")),
            ("Overlay: Karte (5.16.0-dev)", "Overlay: Karte", Some("5.16.0-dev")),
            ("Overlay: Karte (5.15.0-rc1)", "Overlay: Karte", Some("5.15.0-rc1")),
            ("Overlay: Karte (HUD)", "Overlay: Karte (HUD)", None),
            ("Overlay: Karte (1.2)", "Overlay: Karte (1.2)", None),
            ("Overlay: Karte", "Overlay: Karte", None),
        ] {
            let entry = Entry { title: title.into(), ..Entry::default() };
            assert_eq!(entry.title_and_version(), (name, version), "{title}");
        }
    }

    struct Relay {
        answers: Mutex<Vec<(u16, &'static str)>>,
        seen: Mutex<Vec<Request>>,
        limits: Mutex<Vec<std::time::Duration>>,
    }

    impl Relay {
        fn new(answers: &[(u16, &'static str)]) -> Relay {
            Relay { answers: Mutex::new(answers.to_vec()), seen: Mutex::default(), limits: Mutex::default() }
        }
    }

    impl Transport for Relay {
        fn send_within(&self, request: &Request, limit: std::time::Duration) -> Result<Response, ApiError> {
            self.limits.lock().unwrap().push(limit);
            self.send(request)
        }

        fn send(&self, request: &Request) -> Result<Response, ApiError> {
            self.seen.lock().unwrap().push(request.clone());
            let (status, body) = self.answers.lock().unwrap().remove(0);
            if status == 0 {
                return Err(ApiError::network("x"));
            }
            Ok(Response { status, body: body.as_bytes().to_vec(), ..Default::default() })
        }
    }

    fn target() -> Target {
        Target::local("http://127.0.0.1:9/bericht")
    }

    fn redactor() -> Redactor {
        let data = crate::testdir::fresh("meldungen-schwaerzen").to_string_lossy().into_owned();
        let vars = [("HOME", "/home/spieler"), ("VERSEKIT_HOME", data.as_str()), ("COMPUTERNAME", "ROCHENBASIS")];
        Redactor::new(&Paths::new(Host::new(Flavor::Posix, &vars, "/"))).with_names(&["Sternenfahrer"])
    }

    fn fields() -> Redacted {
        let plain =
            PublicFields { version: "5.15.0".into(), title: "Karte".into(), text: "leer".into(), ..Default::default() };
        redacted(&plain, &redactor())
    }

    fn body_of(relay: &Relay) -> String {
        let seen = relay.seen.lock().unwrap();
        String::from_utf8_lossy(seen.last().and_then(|r| r.body.as_deref()).unwrap_or_default()).into_owned()
    }

    /// The fields of the request, as the relay reads them.
    fn meta_in(body: &str) -> Value {
        let json = body.split("name=\"meta\"\r\n\r\n").nth(1).and_then(|rest| rest.split("\r\n--").next());
        serde_json::from_str(json.expect("meta")).expect("json")
    }

    const PRIVATE: [&str; 4] = ["kv_c3c3c3c3c3c3c3c3c3c3c3c3", "Sternenfahrer", "ROCHENBASIS", "/home/spieler"];

    /// A report and a reply may take as long as an upload needs, the asking keeps the usual limit; and the limit
    /// given to the network is the one that ends the request.
    #[test]
    fn an_upload_has_its_own_time_limit() {
        let relay = Relay::new(&[(200, r#"{"number":"VK-1"}"#), (200, "{}"), (200, r#"{"reports":[]}"#)]);
        send_report(&relay, &target(), &fields(), "s", false, ("b.txt", "text"), &[]).expect("sent");
        reply(&relay, &target(), ("VK-1", "s"), ("i", "Hallo"), &[], Lang::De, &redactor()).expect("replied");
        status(&relay, &target(), &[("VK-1".into(), "s".into())]).expect("asked");
        assert_eq!(*relay.limits.lock().unwrap(), [UPLOAD_TIMEOUT; 2]);
        assert!(UPLOAD_TIMEOUT > crate::basetool::http::TIMEOUT);

        let server = std::net::TcpListener::bind("127.0.0.1:0").expect("server");
        let url = format!("http://{}/", server.local_addr().expect("address"));
        let answering = std::thread::spawn(move || {
            for stream in server.incoming().take(2) {
                let mut stream = stream.expect("connection");
                std::thread::sleep(std::time::Duration::from_millis(600));
                let mut head = [0_u8; 1024];
                let _ = std::io::Read::read(&mut stream, &mut head);
                let _ = std::io::Write::write_all(&mut stream, b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
            }
        });
        let network = crate::basetool::http::HttpTransport::new("", &Host::new(Flavor::Posix, &[], "/")).expect("tls");
        let request = Request { method: "GET".into(), url, headers: Vec::new(), body: None };
        assert!(network.send_within(&request, std::time::Duration::from_millis(100)).is_err(), "too slow");
        assert_eq!(network.send_within(&request, std::time::Duration::from_secs(20)).expect("answer").status, 204);
        answering.join().expect("server");
    }

    /// Nothing personal goes out, whatever field it stands in: a report, a crash and a reply.
    #[test]
    fn a_report_a_crash_and_a_reply_go_out_redacted() {
        let secret_text = format!("Zeile {}", PRIVATE.join(" und "));
        let mut plain = PublicFields {
            version: "5.15.0".into(),
            system: secret_text.clone(),
            title: secret_text.clone(),
            text: secret_text.clone(),
            ..Default::default()
        };
        let check = |body: &str| {
            for private in PRIVATE {
                assert!(!body.contains(private), "{private} in {body}");
            }
        };
        for kind in [Kind::Bug, Kind::Crash] {
            plain.kind = kind;
            plain.crash = (kind == Kind::Crash).then(|| (secret_text.clone(), format!("{secret_text}:12:5")));
            let relay = Relay::new(&[(200, r#"{"number":"VK-1"}"#)]);
            let out = redacted(&plain, &redactor());
            send_report(&relay, &target(), &out, "s", true, ("bericht-x.txt", "VerseKit 5"), &[]).expect("sent");
            let body = body_of(&relay);
            check(&body);
            assert!(body.contains("Zeile"), "{body}");
            assert_eq!(body.contains("\"place\":\"Zeile"), kind == Kind::Crash, "{body}");
        }
        let relay = Relay::new(&[(200, "{}")]);
        reply(&relay, &target(), ("VK-1", "s"), ("i", &secret_text), &[], Lang::De, &redactor()).expect("sent");
        let body = body_of(&relay);
        check(&body);
        assert!(body.contains("Zeile"), "{body}");
    }

    /// Every line of the preview comes from what is sent: made again from the body, it is the same text.
    #[test]
    fn the_preview_is_made_from_the_body_that_goes() {
        let plain = PublicFields {
            version: "5.15.0".into(),
            system: "Windows 11 ROCHENBASIS".into(),
            kind: Kind::Crash,
            title: "Absturz bei Sternenfahrer".into(),
            text: "Datei /home/spieler/x.txt".into(),
            name: "Sternenfahrer".into(),
            name_public: true,
            crash: Some(("kv_c3c3c3c3c3c3c3c3c3c3c3c3".into(), "src\\a.rs:1:2".into())),
            ..Default::default()
        };
        let out = redacted(&plain, &redactor());
        let secret = "a".repeat(64);
        let number = number_of_secret(&secret);
        let relay = Relay::new(&[(200, r#"{"number":"VK-1"}"#)]);
        send_report(&relay, &target(), &out, &secret, true, ("bericht-x.txt", "VerseKit 5"), &[]).expect("sent");
        let meta = meta_in(&body_of(&relay));
        let word = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let sent = PublicFields {
            version: word(&meta["version"]),
            system: word(&meta["system"]),
            kind: Kind::Crash,
            title: word(&meta["title"]),
            text: word(&meta["text"]),
            name: word(&meta["name"]),
            name_public: meta["name_public"] == true,
            crash: Some((word(&meta["crash"]["message"]), word(&meta["crash"]["place"]))),
            ..plain.clone()
        };
        // Redacting what was sent changes nothing, so the text built from it is the preview's.
        let again = redacted(&sent, &redactor());
        assert_eq!(again.fields().title, sent.title);
        assert_eq!(again.fields().text, sent.text);
        assert_eq!(crate::report_public::title(&again), crate::report_public::title(&out));
        assert_eq!(crate::report_public::lines(&again, &number), crate::report_public::lines(&out, &number));
        let lines = crate::report_public::lines(&out, &number);
        for value in [&sent.system, &sent.text, &sent.name] {
            assert!(lines.contains(value.as_str()), "{value} in {lines}");
        }
    }

    #[test]
    fn a_report_goes_out_with_its_fields_and_files() {
        let relay =
            Relay::new(&[(200, r#"{"number":"VK-1","published":false,"url":"javascript:x","reason":"limit"}"#)]);
        let images = [Attachment { name: "bild-1.png".into(), data: vec![1], mime: "image/png".into() }];
        let sent = send_report(&relay, &target(), &fields(), "s", true, ("bericht-x.txt", "VerseKit 5"), &images);
        let sent = sent.expect("sent");
        assert_eq!((sent.number.as_str(), sent.published, sent.reason.as_deref()), ("VK-1", false, Some("limit")));
        assert_eq!(sent.url, None, "only an address of GitHub");
        let seen = relay.seen.lock().unwrap();
        assert_eq!(seen[0].url, "http://127.0.0.1:9/v2/report");
        let body = String::from_utf8_lossy(seen[0].body.as_deref().unwrap_or_default()).into_owned();
        for part in [
            "name=\"meta\"",
            "\"encoding\":\"base64\"",
            "\r\nAQ==\r\n",
            "\"publish\":true",
            "\"kind\":\"fehler\"",
            "name=\"files[0]\"; filename=\"bericht-x.txt\"",
            "name=\"files[1]\"",
        ] {
            assert!(body.contains(part), "{part} in {body}");
        }
    }

    #[test]
    fn every_answer_of_the_relay_has_its_failure() {
        let cases: [(u16, &str, Failure); 13] = [
            (0, "", Failure::Unreachable),
            (404, "unbekannt", Failure::Unknown),
            (409, "läuft schon", Failure::Busy),
            (413, "", Failure::TooLarge),
            (423, "gesperrt", Failure::Locked),
            (429, "", Failure::TooMany),
            (502, r#"{"error":"github","private":true}"#, Failure::GitHub { private: true }),
            (503, "aus", Failure::Stopped),
            (503, "voll", Failure::Crowded),
            (503, "nicht eingerichtet: X", Failure::Rejected(503)),
            (400, "text", Failure::Rejected(400)),
            (403, "Nummer vergeben", Failure::Rejected(403)),
            (500, "Fehler beim Empfänger", Failure::Rejected(500)),
        ];
        for (status, body, expected) in cases {
            let relay = Relay::new(&[(status, body)]);
            let got = reply(&relay, &target(), ("VK-1", "s"), ("i", "Text"), &[], Lang::De, &redactor());
            assert_eq!(got, Err(expected), "{status}");
        }
        let said = Failure::Rejected(403).text(Lang::De);
        assert!(said.contains("403") && said != Failure::Unreachable.text(Lang::De), "{said}");
        let relay = Relay::new(&[]);
        assert_eq!(status(&relay, &Target::off(), &[]), Err(Failure::NoTarget));
        assert!(relay.seen.lock().unwrap().is_empty());
    }

    #[test]
    fn answers_are_read_and_only_github_addresses_are_kept() {
        let relay = Relay::new(&[(
            200,
            r#"{"reports":[{"number":"VK-1","known":true,"public":true,"state":"closed","locked":false,
                "url":"https://example.org/x","others":2,
                "messages":[{"from":"dev","at":"2026-12-31T10:00:00Z","text":"Danke"},{"from":"you","at":"a","text":"b"}]}]}"#,
        )]);
        let talks = status(&relay, &target(), &[("VK-1".into(), "s".into())]).expect("talks");
        assert_eq!((talks[0].closed, talks[0].others, talks[0].url.clone()), (true, 2, None));
        assert_eq!(talks[0].messages.len(), 2);
        let entry = Entry { number: "VK-1".into(), sent: true, ..Entry::default() };
        let mut list = List { entries: vec![entry], ..List::default() };
        assert!(list.due(ASK_EVERY));
        list.take(&talks, ASK_EVERY);
        assert!(list.unread() && !list.due(ASK_EVERY + 1));
        list.read(0);
        assert!(!list.unread());
    }

    /// Forty open reports are three requests, closed ones fill up and take turns.
    #[test]
    fn a_damaged_list_is_put_aside_and_an_unreadable_one_stays() {
        let data = crate::testdir::fresh("reports-aside").to_string_lossy().into_owned();
        let paths = Paths::new(Host::new(Flavor::Posix, &[("HOME", "/home/spieler"), ("VERSEKIT_HOME", &data)], "/"));
        let own = Target::from_host(&paths.host);
        let file = std::path::PathBuf::from(paths.app_file(FILE));
        std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
        assert!(!List::set_aside_damaged(&paths, &own), "there is none");
        List::default().save(&paths).expect("saved");
        assert!(!List::set_aside_damaged(&paths, &own), "a good one stays");
        for broken in [&b"kaputt"[..], b"{}", b"\xff\xfe", b""] {
            std::fs::write(&file, broken).expect("write");
            assert!(List::set_aside_damaged(&paths, &own), "{broken:?}");
            assert!(!file.exists() && List::load(&paths, &own).expect("new one").entries.is_empty());
            let kept: Vec<_> = std::fs::read_dir(file.parent().expect("folder"))
                .expect("list")
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with("beschaedigt-"))
                .collect();
            assert!(kept.iter().any(|e| std::fs::read(e.path()).is_ok_and(|b| b == broken)), "kept as it was");
            assert!(kept.iter().all(|e| e.file_name().to_string_lossy().ends_with(FILE)), "out of the backup");
            for entry in kept {
                std::fs::remove_file(entry.path()).expect("remove");
            }
        }
        std::fs::create_dir_all(&file).expect("a folder cannot be read");
        assert!(!List::set_aside_damaged(&paths, &own) && file.is_dir());
    }

    #[test]
    fn every_open_report_is_asked_for() {
        let entry =
            |n: usize, closed: bool| Entry { number: format!("VK-{n}"), sent: true, closed, ..Entry::default() };
        let mut list = List { entries: (0..40).map(|n| entry(n, false)).collect(), ..List::default() };
        list.entries.extend((40..100).map(|n| entry(n, true)));
        let numbers = |now: i64| -> Vec<String> { list.to_ask(now).concat().into_iter().map(|p| p.0).collect() };
        let groups = list.to_ask(0);
        assert!(groups.len() == 3 && groups.iter().all(|g| g.len() <= ASK_AT_ONCE), "{}", groups.len());
        let mut seen = std::collections::HashSet::new();
        // Five places beside forty open ones: sixty closed ones take twelve turns.
        for turn in 0..12 {
            let asked = numbers(turn * ASK_EVERY);
            assert!((0..40).all(|n| asked.contains(&format!("VK-{n}"))), "every open one, every time");
            seen.extend(asked);
        }
        assert_eq!(seen.len(), 100, "the closed ones in turns");
        let full: Vec<Entry> = (0..30).map(|n| entry(n, n >= 15)).collect();
        let full = List { entries: full, ..List::default() };
        assert_eq!(full.to_ask(0).len(), 2, "a closed group of its own behind a full one");
        let relay = Relay::new(&[(200, r#"{"reports":[{"number":"VK-0","known":true}]}"#), (429, "")]);
        let (talks, failure) = status_all(&relay, &target(), &groups);
        assert_eq!((talks.len(), failure), (1, Some(Failure::TooMany)), "what came stays");
        assert_eq!(relay.seen.lock().unwrap().len(), 2);
    }

    #[test]
    fn a_report_that_did_not_arrive_keeps_its_secret_and_survives_the_restart() {
        let data = crate::testdir::fresh("meldungen-daten").to_string_lossy().into_owned();
        let vars = [("HOME", "/home/spieler"), ("VERSEKIT_HOME", data.as_str())];
        let paths = Paths::new(Host::new(Flavor::Posix, &vars, "/"));
        let own = Target::from_host(&paths.host);
        // A list written before newer fields existed is read as before.
        let older = r#"{"meldungen":[{"nummer":"VK-1","gesendet":true,"erledigt":true}]}"#;
        std::fs::create_dir_all(&data).expect("folder");
        std::fs::write(paths.app_file(FILE), older).expect("written");
        let entry = &List::load(&paths, &own).expect("older list").entries[0];
        assert!(entry.closed && !entry.end_seen && entry.end_unseen() && entry.pictures == 0);
        std::fs::remove_file(paths.app_file(FILE)).expect("removed");
        let mut list = List::load(&paths, &own).expect("empty");
        let first = list.prepare("aa", "inhalt-1", "Karte", "2026-12-31").expect("entry");
        list.save(&paths).expect("saved");
        let mut again = List::load(&paths, &own).expect("read");
        let test = List::load(&paths, &target()).expect("test list");
        assert!(test.test && test.entries.is_empty(), "test reports are a list of their own");
        test.save(&paths).expect("saved");
        assert_eq!(List::load(&paths, &own).expect("read"), list, "and leave the own one alone");
        assert_eq!(again, list);
        let other = again.prepare("aa", "inhalt-2", "Karte", "2027-01-01").expect("entry");
        assert_ne!(again.entries[other].secret, "aa", "the same title with other content is another report");
        assert_eq!(again.entries.len(), 2);
        let same = again.prepare("bb", "inhalt-1", "Karte", "2027-01-01").expect("entry");
        assert_eq!(again.entries[same].secret, list.entries[first].secret);
        assert!(again.to_ask(0).is_empty(), "nothing to ask before it arrived");
        again.arrived(same, &Sent { number: again.entries[same].number.clone(), ..Sent::default() });
        let next = again.prepare("cc", "inhalt-1", "Karte", "2027-01-01").expect("entry");
        assert_ne!(again.entries[next].secret, list.entries[first].secret, "a report that arrived is done");
        let id = again.reply_id(next, "Hallo", &[vec![1]]).expect("id");
        assert_eq!(again.reply_id(next, "Hallo", &[vec![1]]).as_deref(), Some(id.as_str()));
        assert_ne!(again.reply_id(next, "Hallo", &[vec![2]]).as_deref(), Some(id.as_str()), "other images");
        assert_ne!(again.reply_id(next, "Anders", &[vec![2]]).as_deref(), Some(id.as_str()));
        again.entries[next].url = Some("file:///x".into());
        again.save(&paths).expect("saved");
        let read = List::load(&paths, &own).expect("read");
        assert!(read.entries.iter().all(|e| e.url.is_none()), "only an address of GitHub is taken from the file");
        std::fs::write(paths.app_file(FILE), "kaputt").expect("write");
        assert!(List::load(&paths, &own).is_none(), "an unreadable file is not taken for an empty one");
    }

    #[test]
    fn a_report_text_is_cut_below_what_the_relay_takes() {
        let relay = Relay::new(&[(200, r#"{"number":"VK-1"}"#)]);
        let long = format!("VerseKit 5\n{}", "ä".repeat(400 * 1024));
        send_report(&relay, &target(), &fields(), "s", true, ("bericht-x.txt", &long), &[]).expect("sent");
        let body = body_of(&relay);
        let part = body.split("filename=\"bericht-x.txt\"").nth(1).and_then(|p| p.split("\r\n--").next());
        let sent = part.and_then(|p| p.split_once("\r\n\r\n")).expect("file").1;
        assert!(sent.len() <= REPORT_MAX && sent.len() > REPORT_MAX - 8, "{}", sent.len());
        let (head, mark) = sent.trim_end().rsplit_once('\n').expect("last line");
        assert!(mark == "gekürzt" || mark == "shortened", "{mark}");
        assert!(long.starts_with(head));
        assert_eq!(capped(sent, Lang::De), sent, "what was cut once is not cut again");
        assert_eq!(capped("kurz", Lang::De), "kurz");
    }

    #[test]
    fn a_deleted_report_is_kept_as_gone_and_asked_for_no_more() {
        let relay = Relay::new(&[
            (200, r#"{"reports":[{"number":"VK-1","known":true,"gone":true,"state":"closed","locked":true}]}"#),
            (410, "gelöscht"),
        ]);
        let talks = status(&relay, &target(), &[("VK-1".into(), "s".into())]).expect("talks");
        assert!(talks[0].gone);
        let mut list = List::default();
        list.entries.push(Entry { number: "VK-1".into(), sent: true, ..Entry::default() });
        list.take(&talks, 1);
        assert!(list.entries[0].gone);
        // Asked again in turns; there after all, it comes back.
        assert_eq!(list.to_ask(1).concat().len(), 1);
        let mut back = list.clone();
        back.take(&[Talk { number: "VK-1".into(), known: true, ..Talk::default() }], 2);
        assert!(!back.entries[0].gone);
        let data = crate::testdir::fresh("meldungen-weg").to_string_lossy().into_owned();
        let vars = [("HOME", "/home/spieler"), ("VERSEKIT_HOME", data.as_str())];
        let paths = Paths::new(Host::new(Flavor::Posix, &vars, "/"));
        list.save(&paths).expect("saved");
        assert!(List::load(&paths, &Target::from_host(&paths.host)).expect("read").entries[0].gone);
        let said = reply(&relay, &target(), ("VK-1", "s"), ("i", "Hallo"), &[], Lang::De, &redactor());
        assert_eq!(said, Err(Failure::Gone));
    }
}
