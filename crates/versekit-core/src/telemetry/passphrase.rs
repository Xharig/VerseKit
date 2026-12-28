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

//! The passphrase of the game telemetry. From 5.0 the game asks its clients for it as `authorization: Bearer …`. The
//! game makes it, offers it in its menu to copy and replaces it there on "Regenerate". VerseKit takes, in this order:
//! the one the player pasted into VerseKit ([`save`]), [`ATTRIBUTE`] in the profile of the player, [`CVAR`] in the
//! `user.cfg` of the channel. It makes none; a line an earlier build of VerseKit made is taken out again
//! ([`remove_own_line`]). It is a secret: the pasted one stands only in the store of secrets of the system, it goes
//! into the header of the call and nowhere else, so it has no `Display`, its `Debug` does not show it, the redaction
//! knows it and a backup leaves its lines out ([`without_in`], [`without_in_cfg`]).

use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};

use super::remote::Host;
use crate::basetool::secrets::{SecretError, SecretStore, SystemSecrets};
use crate::game_start::{self, RunState};
use crate::jsonio::Value;
use crate::paths::Paths;
use crate::{errors, usercfg};

/// The name of the attribute in `attributes.xml`.
pub const ATTRIBUTE: &str = "GameTelemetryPassphrase";

/// The name of the command in the `user.cfg`.
pub const CVAR: &str = "server.game.telemetry.passphrase";

/// The name of the pasted one in the store of secrets.
pub const SECRET: &str = "telemetry-passphrase";

/// The setting that changes with every [`save`] and [`forget`], so a running reader looks into the store again. It
/// holds a time, nothing of the passphrase.
pub const STAMP: &str = "telemetrie_kennwort_stand";

/// The length and the characters of the passphrases earlier builds of VerseKit made, to know their lines again.
const MADE: usize = 32;
const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";

/// The shortest one the redaction looks for as a bare word: a shorter one would replace common words.
const REDACTED_FROM: usize = 8;

/// The most characters the game takes.
const MOST: usize = 128;

/// A passphrase the game would take.
#[derive(Clone, PartialEq, Eq)]
pub struct Passphrase(String);

impl std::fmt::Debug for Passphrase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Passphrase(hidden)")
    }
}

impl Passphrase {
    /// `None` where the game would not take it: the rule of the game is up to 128 printable ASCII characters
    /// (0x20 to 0x7E), no blank at either end. A control character or a character outside ASCII is refused too, so
    /// no header can carry anything else.
    pub fn new(text: &str) -> Option<Passphrase> {
        let fits = !text.is_empty()
            && text.len() <= MOST
            && text.bytes().all(|byte| (b' '..=b'~').contains(&byte))
            && !text.starts_with(' ')
            && !text.ends_with(' ');
        fits.then(|| Passphrase(text.to_string()))
    }

    /// A passphrase as pasted from the menu of the game: blanks and line ends around it dropped.
    pub fn pasted(text: &str) -> Option<Passphrase> {
        Passphrase::new(text.trim())
    }

    /// The value of the `authorization` header; only for the call itself.
    pub(super) fn bearer(&self) -> String {
        format!("Bearer {}", self.0)
    }
}

fn find(text: &[u8], needle: &[u8]) -> Option<usize> {
    text.windows(needle.len()).position(|window| window == needle)
}

/// The next element at or after `from` that names the attribute, from its `<` to behind its `>`; a `>` between
/// quotes does not end it.
fn element(text: &[u8], from: usize) -> Option<Range<usize>> {
    let needle = format!("\"{ATTRIBUTE}\"");
    let at = from + find(&text[from..], needle.as_bytes())?;
    let start = text[..at].iter().rposition(|byte| *byte == b'<')?;
    let mut quoted = false;
    for (offset, byte) in text[start..].iter().enumerate() {
        match byte {
            b'"' => quoted = !quoted,
            b'>' if !quoted => return Some(start..start + offset + 1),
            _ => {}
        }
    }
    None
}

/// The text of an XML attribute value with its entities written out; an unknown one stays as it stands.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let known = rest.find(';').and_then(|end| {
            let name = &rest[1..end];
            let character = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => name
                    .strip_prefix("#x")
                    .map(|hex| u32::from_str_radix(hex, 16))
                    .or_else(|| name.strip_prefix('#').map(str::parse))
                    .and_then(Result::ok)
                    .and_then(char::from_u32),
            };
            character.map(|c| (c, end))
        });
        match known {
            Some((character, end)) => {
                out.push(character);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The passphrase in the text of an `attributes.xml`; `None` where there is none the game would take.
pub fn value_in(text: &str) -> Option<Passphrase> {
    let element = &text[element(text.as_bytes(), 0)?];
    let value_at = element.find("value=\"")? + "value=\"".len();
    let value = &element[value_at..value_at + element[value_at..].find('"')?];
    Passphrase::new(&unescape(value))
}

/// The bytes of an `attributes.xml` without the lines of the passphrase; every other byte stays.
pub fn without_in(mut content: Vec<u8>) -> Vec<u8> {
    let mut from = 0;
    while let Some(mut range) = element(&content, from) {
        // The whole line where the element stands alone on it.
        let indent = content[..range.start].iter().rev().take_while(|b| matches!(b, b' ' | b'\t')).count();
        let line_start = range.start - indent;
        if line_start == 0 || content[line_start - 1] == b'\n' {
            let after = &content[range.end..];
            let ending = if after.starts_with(b"\r\n") { 2 } else { usize::from(after.starts_with(b"\n")) };
            if ending > 0 {
                range = line_start..range.end + ending;
            }
        }
        from = range.start;
        content.drain(range);
    }
    content
}

/// The bytes of a `user.cfg` without the lines of the passphrase; every other byte stays.
pub fn without_in_cfg(content: Vec<u8>) -> Vec<u8> {
    let secret = |line: &&[u8]| {
        let text = String::from_utf8_lossy(line);
        usercfg::key(text.trim_start_matches('\u{feff}')).eq_ignore_ascii_case(CVAR)
    };
    content.split_inclusive(|byte| matches!(byte, b'\n')).filter(|line| !secret(line)).flatten().copied().collect()
}

/// Where the passphrase in use comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Pasted into VerseKit by the player.
    Pasted,
    /// The profile of the player: the one the menu of the game shows.
    Profile,
    /// A line of the `user.cfg` of the channel.
    UserCfg,
}

/// The values this process has seen, for the redaction of texts only.
static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn remember(passphrase: &Passphrase) {
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    if passphrase.0.len() >= REDACTED_FROM && !seen.contains(&passphrase.0) {
        seen.push(passphrase.0.clone());
    }
}

pub(crate) fn secrets_for_redaction() -> Vec<String> {
    SEEN.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn of_profile(paths: &Paths, folder: &str) -> Option<Passphrase> {
    let file = crate::graphics::attribute_file(paths, Some(folder))?;
    value_in(&String::from_utf8_lossy(&std::fs::read(file).ok()?))
}

/// The passphrase to use for `folder` (the channel VerseKit follows when `None`) and where it comes from: the
/// profile, else `pasted`, else the `user.cfg`. Read anew each time: the game can make a new one, and the one of the
/// profile is always the one the game holds, so a pasted one that "Regenerate" made old never stands in its way.
pub fn choose(paths: &Paths, folder: Option<&str>, pasted: Option<&Passphrase>) -> Option<(Passphrase, Source)> {
    let folder = folder.filter(|f| !f.is_empty()).map(str::to_string).or_else(|| paths.game_folder());
    let profile = folder.as_deref().and_then(|folder| of_profile(paths, folder)).map(|p| (p, Source::Profile));
    let found = profile.or_else(|| pasted.map(|p| (p.clone(), Source::Pasted))).or_else(|| {
        let set = usercfg::value(folder.as_deref()?, CVAR)?;
        Passphrase::new(set.trim_matches('"')).map(|p| (p, Source::UserCfg))
    })?;
    remember(&found.0);
    Some(found)
}

/// Why a source holds no passphrase. It carries nothing of what stands there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    NoFile,
    NoEntry,
    Empty,
    /// An entry the game would not take ([`Passphrase::new`]).
    Invalid,
    Unreadable,
}

/// What [`choose`] finds, for the error report: the source of the passphrase, or why each source holds none. It
/// never carries the passphrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Some(Source),
    /// `profile` and `cfg` are `None` where the game runs on another computer and only the pasted one counts.
    None {
        profile: Option<Lack>,
        pasted: Lack,
        cfg: Option<Lack>,
    },
}

/// The reason an entry with the text `value` is none, `Ok` where it is one.
fn judged(value: &str) -> Result<(), Lack> {
    if value.is_empty() { Err(Lack::Empty) } else { Passphrase::new(value).map(|_| ()).ok_or(Lack::Invalid) }
}

fn profile_holds(paths: &Paths, folder: Option<&str>) -> Result<(), Lack> {
    let file = folder.and_then(|folder| crate::graphics::attribute_file(paths, Some(folder))).ok_or(Lack::NoFile)?;
    let bytes = std::fs::read(file).map_err(|_| Lack::Unreadable)?;
    let text = String::from_utf8_lossy(&bytes);
    let element = &text[element(text.as_bytes(), 0).ok_or(Lack::NoEntry)?];
    let value_at = element.find("value=\"").ok_or(Lack::NoEntry)? + "value=\"".len();
    let length = element[value_at..].find('"').ok_or(Lack::Invalid)?;
    judged(&unescape(&element[value_at..value_at + length]))
}

fn pasted_holds(paths: &Paths, secrets: &dyn SecretStore) -> Result<(), Lack> {
    if crate::testmode::on_copy(paths) {
        return Err(Lack::NoEntry);
    }
    match secrets.load(SECRET) {
        Ok(Some(text)) => judged(text.trim()),
        Ok(None) => Err(Lack::NoEntry),
        Err(_) => Err(Lack::Unreadable),
    }
}

fn cfg_holds(folder: Option<&str>) -> Result<(), Lack> {
    let folder = folder.ok_or(Lack::NoFile)?;
    if !std::path::Path::new(folder).join(usercfg::FILE).is_file() {
        return Err(Lack::NoFile);
    }
    judged(usercfg::value(folder, CVAR).ok_or(Lack::NoEntry)?.trim_matches('"'))
}

/// Where the passphrase the reader would send comes from, or why there is none ([`Found`]); in the order of
/// [`choose`]. `elsewhere`: the game runs on another computer.
pub fn look_up(paths: &Paths, folder: Option<&str>, secrets: &dyn SecretStore, elsewhere: bool) -> Found {
    let folder = folder.filter(|f| !f.is_empty()).map(str::to_string).or_else(|| paths.game_folder());
    let profile = (!elsewhere).then(|| profile_holds(paths, folder.as_deref()));
    if profile == Some(Ok(())) {
        return Found::Some(Source::Profile);
    }
    let Err(pasted) = pasted_holds(paths, secrets) else { return Found::Some(Source::Pasted) };
    let cfg = (!elsewhere).then(|| cfg_holds(folder.as_deref()));
    if cfg == Some(Ok(())) {
        return Found::Some(Source::UserCfg);
    }
    Found::None { profile: profile.and_then(Result::err), pasted, cfg: cfg.and_then(Result::err) }
}

/// [`choose`] with the pasted one of the system's store, without its source.
pub fn read(paths: &Paths, folder: Option<&str>) -> Option<Passphrase> {
    let pasted = load(paths, &SystemSecrets::from_host(&paths.host));
    choose(paths, folder, pasted.as_ref()).map(|(passphrase, _)| passphrase)
}

/// The pasted passphrase, or `None` without one, for a copy of the data, or where the store fails (reported).
pub fn load(paths: &Paths, secrets: &dyn SecretStore) -> Option<Passphrase> {
    if crate::testmode::on_copy(paths) {
        return None;
    }
    match secrets.load(SECRET) {
        Ok(text) => text.as_deref().and_then(Passphrase::pasted).inspect(remember),
        Err(error) => {
            errors::record("telemetry.passphrase.load", &error);
            None
        }
    }
}

/// Makes the redaction of this process know the pasted passphrase: at the start of each process on the own data.
pub fn start(paths: &Paths) {
    let _ = load(paths, &SystemSecrets::from_host(&paths.host));
}

fn changed(paths: &Paths) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    paths.set_setting(STAMP, Value::int(now.as_millis() as i64));
}

/// Keeps the pasted passphrase in the store of secrets.
///
/// # Errors
///
/// When the store refuses; the one before stays.
pub fn save(paths: &Paths, secrets: &dyn SecretStore, passphrase: &Passphrase) -> Result<(), SecretError> {
    secrets.save(SECRET, &passphrase.0)?;
    remember(passphrase);
    changed(paths);
    Ok(())
}

/// Deletes the pasted passphrase.
///
/// # Errors
///
/// When the store cannot delete it.
pub fn forget(paths: &Paths, secrets: &dyn SecretStore) -> Result<(), SecretError> {
    let result = secrets.delete(SECRET);
    changed(paths);
    result
}

/// Whether `line` is one an earlier build of VerseKit wrote: exactly its spelling and a value of its making. A line
/// that repeats the passphrase of the profile is not taken for one: the player may have copied it there.
fn own_line(line: &[u8], profile: Option<&Passphrase>) -> bool {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let value = line.strip_prefix(CVAR.as_bytes()).and_then(|rest| rest.strip_prefix(b" = "));
    value.is_some_and(|value| {
        value.len() == MADE
            && value.iter().all(|byte| ALPHABET.contains(byte))
            && profile.is_none_or(|p| p.0.as_bytes() != value)
    })
}

/// Takes the line an earlier build of VerseKit wrote out of the `user.cfg` of `folder`; every other byte stays. Only
/// while the game is surely not running: a running game holds that value until it ends. Whether it was written.
///
/// # Errors
///
/// The copy or the writing failed.
pub fn remove_own_line(paths: &Paths, folder: &str) -> std::io::Result<bool> {
    if crate::testmode::on_copy(paths) {
        return Ok(false);
    }
    let Ok(bytes) = std::fs::read(std::path::Path::new(folder).join(usercfg::FILE)) else { return Ok(false) };
    let profile = of_profile(paths, folder);
    let own = |line: &[u8]| own_line(line, profile.as_ref());
    if !bytes.split_inclusive(|byte| *byte == b'\n').any(own) || game_start::run_state(paths) != RunState::Idle {
        return Ok(false);
    }
    usercfg::remove_lines(paths, folder, &own)
}

/// What a [`super::Reader`] gets before each connection.
#[derive(Clone, Debug, Default)]
pub struct Offer {
    pub passphrase: Option<Passphrase>,
    /// The port the game serves on when the `user.cfg` of the channel names one ([`super::port_in`]); else the
    /// standard port.
    pub port: Option<u16>,
    /// Where the game runs ([`super::remote`]).
    pub host: Host,
    /// Whether what was typed for this offer still stands, asked while its connection lasts.
    pub stands: Stands,
}

/// Looks whether the address and the passphrase the player set are still those of an [`Offer`]. They are set in the
/// settings, by this process of the program or by another one (the main window, while the overlay reads), so the
/// look reads the settings; [`super::remote::changed`] only reaches its own process. Without a look it stands.
#[derive(Clone, Default)]
pub struct Stands(Option<Arc<dyn Fn() -> bool + Send + Sync>>);

impl Stands {
    pub fn look(look: impl Fn() -> bool + Send + Sync + 'static) -> Stands {
        Stands(Some(Arc::new(look)))
    }

    pub fn holds(&self) -> bool {
        self.0.as_ref().is_none_or(|look| look())
    }
}

impl std::fmt::Debug for Stands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Stands(look)" } else { "Stands" })
    }
}

/// The pasted passphrase as last loaded, with the [`STAMP`] of that moment.
type Loaded = Option<(i64, Option<Passphrase>)>;

/// Gives the passphrase of the followed channel, asked before each connection.
pub struct Keeper {
    paths: Paths,
    secrets: Box<dyn SecretStore>,
    pasted: Mutex<Loaded>,
}

impl Keeper {
    pub fn new(paths: Paths) -> Keeper {
        let secrets = Box::new(SystemSecrets::from_host(&paths.host));
        Keeper::with_store(paths, secrets)
    }

    pub fn with_store(paths: Paths, secrets: Box<dyn SecretStore>) -> Keeper {
        Keeper { paths, secrets, pasted: Mutex::new(None) }
    }

    /// The store is asked only at first and after a change: asking can open a window of the system's wallet.
    fn pasted(&self) -> Option<Passphrase> {
        let stamp = self.paths.setting_int(STAMP, 0, None, None);
        let mut loaded = self.pasted.lock().unwrap_or_else(PoisonError::into_inner);
        if loaded.as_ref().is_none_or(|(at, _)| *at != stamp) {
            *loaded = Some((stamp, load(&self.paths, self.secrets.as_ref())));
        }
        loaded.as_ref().and_then(|(_, passphrase)| passphrase.clone())
    }

    pub fn offer(&self) -> Offer {
        let typed = self.paths.setting(super::remote::SETTING).unwrap_or_default();
        let (host, port) = super::remote::resolve(&typed);
        let stands = {
            let paths = self.paths.working_copy();
            let typed = typed.clone();
            let stamp = paths.setting_int(STAMP, 0, None, None);
            Stands::look(move || {
                paths.setting(super::remote::SETTING).unwrap_or_default() == typed
                    && paths.setting_int(STAMP, 0, None, None) == stamp
            })
        };
        // The game on another computer: what this one has of the game does not count, only the pasted passphrase.
        if host != Host::Here {
            return Offer { passphrase: self.pasted(), port, host, stands };
        }
        let folder = self.paths.game_folder();
        if let Some(folder) = &folder
            // The error names the file and the reason, never the line.
            && let Err(error) = remove_own_line(&self.paths, folder)
        {
            errors::record("telemetry.passphrase", &error);
        }
        let pasted = self.pasted();
        let found = choose(&self.paths, folder.as_deref(), pasted.as_ref());
        let port =
            folder.as_deref().and_then(|folder| super::port_in(usercfg::value(folder, super::PORT_CVAR).as_deref()));
        Offer { passphrase: found.map(|(passphrase, _)| passphrase), port, host, stands }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basetool::secrets::MemorySecrets;

    fn profile(line: &str) -> String {
        format!(
            "<Attributes Version=\"1\">\r\n <Attr name=\"FOV\" value=\"90\"/>\r\n{line} <Attr name=\"GameTelemetryEnabled\" value=\"1\"/>\r\n</Attributes>\r\n"
        )
    }

    fn line(value: &str) -> String {
        format!(" <Attr name=\"GameTelemetryPassphrase\" value=\"{value}\"/>\r\n")
    }

    #[test]
    fn the_passphrase_is_read_in_either_order_with_its_entities() {
        assert_eq!(value_in(&profile(&line("open-sesame"))), Passphrase::new("open-sesame"));
        assert_eq!(value_in("<A><Attr value=\"abc\" name=\"GameTelemetryPassphrase\"/></A>"), Passphrase::new("abc"));
        let entities = value_in(&profile(&line("a&amp;b&lt;c&gt;d&quot;e&apos;f&#33;&#x3f;&amp;lt;&x")));
        assert_eq!(entities, Passphrase::new("a&b<c>d\"e'f!?&lt;&x"));
        assert_eq!(value_in(&profile(&line("a>b"))), Passphrase::new("a>b"), "a bare > between quotes");
    }

    #[test]
    fn no_line_an_empty_one_or_one_the_game_would_not_send_is_none() {
        assert_eq!(value_in(&profile("")), None);
        assert_eq!(value_in(&profile(&line(""))), None);
        assert_eq!(value_in("<Attr name=\"GameTelemetryPassphraseX\" value=\"abc\"/>"), None);
        for bad in ["ab&#10;c", "ab&#127;c", "&#32;abc", "abc&#32;", "h&#228;us", &"x".repeat(129)] {
            assert_eq!(value_in(&profile(&line(bad))), None, "{}", bad.len());
        }
        assert!(value_in(&profile(&line(&"x".repeat(128)))).is_some());
    }

    #[test]
    fn the_rule_of_the_game_is_printable_ascii_up_to_128_and_no_blank_at_an_end() {
        // A dash at an end is fine; the game only refuses blanks there.
        for good in ["-abc", "abc-", "a b", "!~", "a&b"] {
            assert!(Passphrase::new(good).is_some(), "{good}");
        }
        assert!(Passphrase::new(&"x".repeat(128)).is_some());
        for bad in ["", " abc", "abc ", "tab\tinside", "line\nbreak", "del\u{7f}", "über", "日本", &"x".repeat(129)]
        {
            assert!(Passphrase::new(bad).is_none(), "{bad:?}");
        }
        // 128 characters outside ASCII are far more than 128 bytes and no passphrase either.
        assert!(Passphrase::new(&"ä".repeat(60)).is_none());
        // What was pasted loses the blanks and line ends around it, then the rule counts.
        assert_eq!(Passphrase::pasted("  -abc-\r\n"), Passphrase::new("-abc-"));
    }

    #[test]
    fn debug_does_not_show_it() {
        let secret = Passphrase::new("open-sesame").expect("takes it");
        let shown = format!("{secret:?} {:#?}", Some(&secret));
        assert!(!shown.contains("sesame"), "{shown}");
    }

    #[test]
    fn leaving_it_out_takes_its_line_and_nothing_else() {
        let with = profile(&line("a>b")).into_bytes();
        assert_eq!(without_in(with), profile("").into_bytes());
        assert_eq!(without_in(profile("").into_bytes()), profile("").into_bytes());
        let inline = b"<A><Attr value=\"s\" name=\"GameTelemetryPassphrase\"/><B/></A>".to_vec();
        assert_eq!(without_in(inline), b"<A><B/></A>".to_vec());
    }

    #[test]
    fn it_is_read_from_the_profile_of_the_channel_anew_each_time() {
        let root = std::env::temp_dir().join(format!("versekit-kennwort-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("PTU");
        let dir = game.join("user").join("client").join("0").join("Profiles").join("default");
        std::fs::create_dir_all(&dir).expect("folder");
        let paths = Paths::new(crate::paths::Host::current().contained(&root.to_string_lossy()));
        let folder = game.to_string_lossy().into_owned();
        assert_eq!(read(&paths, Some(&folder)), None, "no profile");
        for value in ["first", "second"] {
            std::fs::write(dir.join("attributes.xml"), profile(&line(value))).expect("profile");
            assert_eq!(read(&paths, Some(&folder)), Passphrase::new(value));
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A channel under a folder of its own: its branch, switch, and the age of its Game.log in seconds.
    fn channel(name: &str, branch: &str, on: bool, log_age: u64) -> (std::path::PathBuf, Paths, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("versekit-kennwort-{name}-{}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("PTU");
        let dir = game.join("user/client/0/Profiles/default");
        std::fs::create_dir_all(&dir).expect("folder");
        std::fs::write(game.join("build_manifest.id"), format!("{{\"Data\": {{\"Branch\": \"{branch}\"}}}}"))
            .expect("manifest");
        let switch = format!("<A><Attr name=\"GameTelemetryEnabled\" value=\"{}\"/></A>", u8::from(on));
        std::fs::write(dir.join("attributes.xml"), switch).expect("profile");
        let log = std::fs::File::create(game.join("Game.log")).expect("log");
        log.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(log_age)).expect("age");
        let folder = game.to_string_lossy().into_owned();
        let vars = [
            ("VERSEKIT_HOME", root.to_str().expect("path")),
            (crate::paths::ENV_INSTALL_DIR, folder.as_str()),
            (game_start::ENV_NO_PROCESS, "1"),
        ];
        let flavor = crate::pypath::Flavor::native();
        let paths = Paths::new(crate::paths::Host::new(flavor, &vars, &root.to_string_lossy()));
        (root, paths, game)
    }

    const OWN: &str = "abcdefghijklmnopqrstuvwxyz012345";

    fn put_profile(game: &std::path::Path, value: &str) {
        let file = game.join("user/client/0/Profiles/default/attributes.xml");
        let text = format!("<A><Attr name=\"{ATTRIBUTE}\" value=\"{value}\"/></A>");
        std::fs::write(file, text).expect("profile");
    }

    /// A store in memory the test and the keeper share.
    #[derive(Clone, Default)]
    struct Shared(std::sync::Arc<MemorySecrets>);

    impl SecretStore for Shared {
        fn save(&self, name: &str, text: &str) -> Result<(), SecretError> {
            self.0.save(name, text)
        }
        fn load(&self, name: &str) -> Result<Option<String>, SecretError> {
            self.0.load(name)
        }
        fn delete(&self, name: &str) -> Result<(), SecretError> {
            self.0.delete(name)
        }
        fn uses_file(&self) -> bool {
            false
        }
    }

    fn keeper(paths: &Paths, secrets: &Shared) -> Keeper {
        Keeper::with_store(Paths::new(paths.host.clone()), Box::new(secrets.clone()))
    }

    /// With the game on another computer, only the pasted passphrase counts and the port of the address.
    #[test]
    fn for_another_computer_only_the_pasted_one_counts() {
        let (root, paths, game) = channel("fern", "sc-alpha-5.0.0", true, 7200);
        put_profile(&game, "OfThisComputer");
        let secrets = Shared::default();
        let own = keeper(&paths, &secrets).offer();
        assert_eq!((own.host, own.passphrase), (Host::Here, Passphrase::new("OfThisComputer")));
        paths.set_setting(crate::telemetry::remote::SETTING, Value::str("10.0.0.20:2950"));
        let other = keeper(&paths, &secrets).offer();
        assert_eq!(other.host, Host::Other("10.0.0.20".parse().unwrap()));
        assert_eq!((other.passphrase, other.port), (None, Some(2950)));
        save(&paths, &secrets, &Passphrase::new("OfTheGameComputer").unwrap()).unwrap();
        assert_eq!(keeper(&paths, &secrets).offer().passphrase, Passphrase::new("OfTheGameComputer"));
        paths.set_setting(crate::telemetry::remote::SETTING, Value::str("8.8.8.8"));
        assert_eq!(keeper(&paths, &secrets).offer().host, Host::Nowhere);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn none_is_made_where_there_is_none() {
        let (root, paths, game) = channel("keins", "sc-alpha-5.0.0", true, 7200);
        assert_eq!(keeper(&paths, &Shared::default()).offer().passphrase, None);
        assert!(!game.join("user.cfg").exists(), "nothing is written");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_profile_goes_before_the_pasted_one_and_that_before_the_user_cfg() {
        let (root, paths, game) = channel("vorrang", "sc-alpha-5.0.0", true, 7200);
        let secrets = Shared::default();
        let keeper = keeper(&paths, &secrets);
        let source = |pasted: Option<&Passphrase>| choose(&paths, None, pasted).map(|(_, source)| source);
        std::fs::write(game.join("user.cfg"), format!("{CVAR} = fromcfg\n")).expect("cfg");
        assert_eq!(keeper.offer().passphrase, Passphrase::new("fromcfg"));
        assert_eq!(source(None), Some(Source::UserCfg));
        // Without one in the profile a pasted one is taken, before the user.cfg (the game on another computer).
        let pasted = Passphrase::pasted(" frompaste\r\n").expect("takes it");
        save(&paths, &secrets, &pasted).expect("saved");
        assert_eq!(keeper.offer().passphrase, Passphrase::new("frompaste"));
        assert_eq!(source(Some(&pasted)), Some(Source::Pasted));
        // The one of the profile is the one the game holds: it wins over an older pasted one.
        put_profile(&game, "fromprofile");
        assert_eq!(keeper.offer().passphrase, Passphrase::new("fromprofile"));
        assert_eq!(source(Some(&pasted)), Some(Source::Profile));
        std::thread::sleep(std::time::Duration::from_millis(5));
        forget(&paths, &secrets).expect("deleted");
        assert_eq!(keeper.offer().passphrase, Passphrase::new("fromprofile"));
        assert_eq!(source(None), Some(Source::Profile));
        // "Regenerate" in the menu of the game.
        put_profile(&game, "regenerated");
        assert_eq!(keeper.offer().passphrase, Passphrase::new("regenerated"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_port_comes_from_the_user_cfg_of_the_channel_each_time_and_a_bad_one_is_none() {
        let (root, paths, game) = channel("port", "sc-alpha-5.0.0", true, 7200);
        let keeper = keeper(&paths, &Shared::default());
        assert_eq!(keeper.offer().port, None, "no user.cfg");
        let cfg = game.join("user.cfg");
        for (line, wanted) in [
            ("grpc.client.server.port = 4000", Some(4000)),
            ("GRPC.client.server.PORT=65535", Some(65535)),
            ("grpc.client.server.port = 1023", None),
            ("grpc.client.server.port = 65536", None),
            ("grpc.client.server.port = abc", None),
        ] {
            std::fs::write(&cfg, format!("g_language = english\r\n{line}\r\n")).expect("cfg");
            assert_eq!(keeper.offer().port, wanted, "{line}");
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn only_the_line_versekit_made_is_taken_out() {
        let (root, paths, game) = channel("eigene", "sc-alpha-5.0.0", true, 7200);
        let cfg = game.join("user.cfg");
        let folder = game.to_string_lossy().into_owned();
        let theirs = [
            "g_language = english".to_string(),
            format!("{CVAR} = my-own-passphrase"),
            format!("{CVAR}={OWN}"),
            format!("{CVAR} = {}", "A".repeat(32)),
            format!("{CVAR} = {}", "a".repeat(31)),
            "broken line".to_string(),
        ]
        .join("\r\n");
        std::fs::write(&cfg, format!("{theirs}\r\n{CVAR} = {OWN}\r\n")).expect("cfg");
        assert!(remove_own_line(&paths, &folder).expect("written"));
        assert_eq!(std::fs::read_to_string(&cfg).expect("cfg"), format!("{theirs}\r\n"));
        assert!(game.join(usercfg::BACKUP).exists(), "the state before is kept");
        assert!(!remove_own_line(&paths, &folder).expect("nothing"));
        // The same shape, but the one the profile holds: the player may have copied it there.
        put_profile(&game, OWN);
        std::fs::write(&cfg, format!("{CVAR} = {OWN}\n")).expect("cfg");
        assert!(!remove_own_line(&paths, &folder).expect("kept"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_line_stays_while_the_game_runs() {
        let (root, paths, game) = channel("laeuft", "sc-alpha-5.0.0", true, 1);
        let text = format!("{CVAR} = {OWN}\n");
        std::fs::write(game.join("user.cfg"), &text).expect("cfg");
        assert_eq!(keeper(&paths, &Shared::default()).offer().passphrase, Passphrase::new(OWN), "still in use");
        assert_eq!(std::fs::read_to_string(game.join("user.cfg")).expect("cfg"), text);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_user_cfg_line_is_hidden_from_the_page_and_the_backup() {
        let cfg = format!("g_language = english\n{CVAR} = open-sesame\n");
        assert!(!usercfg::own_lines(&cfg).join("\n").contains("sesame"));
        assert!(usercfg::own_text(&cfg, &["a = 1".to_string()]).expect("valid").contains("sesame"));
        assert!(!usercfg::masked(&cfg).contains("sesame"));
        assert!(!String::from_utf8(without_in_cfg(cfg.into_bytes())).expect("text").contains("sesame"));
    }

    #[test]
    fn neither_the_report_nor_the_settings_show_the_pasted_one() {
        let (root, paths, _game) = channel("bericht", "sc-alpha-5.0.0", true, 7200);
        let pasted = Passphrase::new("Zq7-only-in-this-test").expect("takes it");
        save(&paths, &MemorySecrets::default(), &pasted).expect("saved");
        let shown = crate::redact::Redactor::new(&paths).redact("connect with Zq7-only-in-this-test failed");
        assert!(!shown.contains("only-in-this"), "{shown}");
        let settings = std::fs::read_to_string(paths.settings_file()).expect("settings");
        assert!(settings.contains(STAMP) && !settings.contains("only-in-this"), "only the stamp");
        let _ = std::fs::remove_dir_all(root);
    }
}
