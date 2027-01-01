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

//! The public text of a report, as the player sees it before sending: the title, the lines of the issue and its
//! labels, and the number of a report.
//!
//! ⚠ The relay builds the same text again from the same fields (`tools/bericht-worker/lib/public.js`); what stands
//! here must be what stands on GitHub. `tools/bericht-worker/cases.json` holds both sides to one result.

use crate::basetool::jose::sha256;
use crate::language::{Lang, t_in};
use crate::redact::Redactor;

/// The limits of the fields, as the relay holds them.
pub const TITLE_MAX: usize = 100;
pub const TEXT_MAX: usize = 4000;
pub const NAME_MAX: usize = 40;
pub const SYSTEM_MAX: usize = 120;
pub const CRASH_MAX: usize = 300;
pub const PLACE_MAX: usize = 200;

/// The kind of a report. A crash is set by the program and is not in the list the player chooses from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Bug,
    Data,
    Wish,
    Question,
    Translation,
    Crash,
}

impl Kind {
    /// The kinds the player chooses from, in the order of the list.
    pub const CHOICES: [Kind; 5] = [Kind::Bug, Kind::Data, Kind::Wish, Kind::Question, Kind::Translation];

    /// The key the relay knows.
    pub fn key(self) -> &'static str {
        match self {
            Kind::Bug => "fehler",
            Kind::Data => "daten",
            Kind::Wish => "wunsch",
            Kind::Question => "frage",
            Kind::Translation => "uebersetzung",
            Kind::Crash => "absturz",
        }
    }

    /// The label on GitHub (German, as the developer reads them).
    pub fn label(self) -> &'static str {
        match self {
            Kind::Bug => "fehler",
            Kind::Data => "falsche daten",
            Kind::Wish => "wunsch",
            Kind::Question => "frage",
            Kind::Translation => "übersetzung",
            Kind::Crash => "absturz",
        }
    }
}

/// How often an error happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Often {
    Always,
    Sometimes,
    Once,
}

impl Often {
    pub const CHOICES: [Often; 3] = [Often::Always, Often::Sometimes, Often::Once];

    pub fn key(self) -> &'static str {
        match self {
            Often::Always => "immer",
            Often::Sometimes => "manchmal",
            Often::Once => "einmal",
        }
    }

    fn word(self, lang: Lang) -> &'static str {
        match (self, lang == Lang::En) {
            (Often::Always, false) => "jedes Mal",
            (Often::Sometimes, false) => "manchmal",
            (Often::Once, false) => "einmal",
            (Often::Always, true) => "every time",
            (Often::Sometimes, true) => "sometimes",
            (Often::Once, true) => "once",
        }
    }
}

/// The areas of the list: the key the relay knows and the text key of the name in the sidebar. The last two are
/// areas of their own.
pub const AREAS: [(&str, &str); 42] = [
    ("uebersicht", "hf_uebersicht"),
    ("notizen", "hf_notizen"),
    ("bauplaene", "hf_liste"),
    ("herstellung", "hf_herstellung"),
    ("bergbau", "hf_bergbau"),
    ("bergung", "hf_bergung"),
    ("shops", "hf_laeden"),
    ("handel", "hf_verkauf"),
    ("finanzen", "hf_finanzen"),
    ("bank", "hf_bank"),
    ("hangar", "hf_hangar"),
    ("lager", "hf_meinlager"),
    ("einheitslager", "hf_staffellager"),
    ("orgalager", "s_ol_seite"),
    ("auftragsfinder", "s_af_seite"),
    ("auftragsprotokoll", "hf_auftragslog"),
    ("wikelo", "hf_wikelo"),
    ("auftraege", "hf_auftraege_bt"),
    ("orgaauftraege", "s_oa_seite"),
    ("bedarf", "hf_bedarf"),
    ("einkaufsliste", "hf_einkaufsliste"),
    ("contested", "hf_contested"),
    ("statistik", "hf_st_uebersicht"),
    ("allgemein", "hf_allgemein"),
    ("toene", "hf_toene"),
    ("overlay", "hf_overlay"),
    ("streamdeck", "hf_streamdeck"),
    ("spieldaten", "hf_spieldaten"),
    ("verbindungen", "hf_verbindungen"),
    ("spiel", "hf_spiel"),
    ("uebersetzung", "hf_uebersetzung"),
    ("grafik", "hf_grafik"),
    ("blickwinkel", "hf_blickwinkel"),
    ("steuerung", "hf_joysticks"),
    ("achsen", "hf_achsen"),
    ("ueber", "hf_ueber"),
    ("patchaenderungen", "hf_patchaenderungen"),
    ("serverstatus", "hf_serverstatus"),
    ("handlesuche", "hf_handlesuche"),
    ("danke", "hf_danke"),
    ("installation", "s_mel_b_installation"),
    ("unbekannt", "s_mel_b_unbekannt"),
];

/// The position of the area of a page of the sidebar, else "I do not know".
pub fn area_of_page(page: &str) -> usize {
    AREAS.iter().position(|(_, text)| *text == page).unwrap_or(AREAS.len() - 1)
}

/// The name of an area in `lang`.
pub fn area_name(area: usize, lang: Lang) -> String {
    t_in(lang, AREAS[area.min(AREAS.len() - 1)].1)
}

/// What the public text is made of.
#[derive(Clone, Debug, Default)]
pub struct PublicFields {
    pub lang: Option<Lang>,
    pub version: String,
    pub system: String,
    pub kind: Kind,
    /// Position in [`AREAS`].
    pub area: usize,
    pub often: Option<Often>,
    pub title: String,
    pub text: String,
    pub name: String,
    pub name_public: bool,
    /// The one error message of a crash and where it happened.
    pub crash: Option<(String, String)>,
}

impl PublicFields {
    pub fn lang(&self) -> Lang {
        self.lang.unwrap_or(Lang::De)
    }
}

/// The fields as they leave the computer: cleaned, redacted and cut. The preview, the list of the own reports, the
/// form of GitHub and the request to the relay are all made from this one value, so none of them can show another
/// text than the one that goes out. The only way to make one is [`redacted`].
#[derive(Clone, Debug)]
pub struct Redacted(PublicFields);

impl Redacted {
    pub fn fields(&self) -> &PublicFields {
        &self.0
    }

    /// A fingerprint of what the player would send: the same content is the same report.
    pub fn content(&self) -> String {
        let f = &self.0;
        let all = format!(
            "{:?}\0{}\0{:?}\0{}\0{}\0{}\0{}\0{:?}",
            f.kind, f.area, f.often, f.title, f.text, f.name, f.name_public, f.crash
        );
        sha256(all.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
    }
}

/// Takes the personal data out of every free text. The name stays: it has a field and a switch of its own.
/// ⚠ Redacted before it is cut: a key cut in half would not be found.
pub fn redacted(fields: &PublicFields, redactor: &Redactor) -> Redacted {
    let line = |value: &str, max: usize| one_line(&redactor.redact(&one_line(value, usize::MAX)), max);
    let mut out = fields.clone();
    out.title = line(&fields.title, TITLE_MAX);
    out.text = block(&redactor.redact(&block(&fields.text, usize::MAX)), TEXT_MAX);
    out.system = line(&fields.system, SYSTEM_MAX);
    out.name = one_line(&redactor.redact_name(&one_line(&fields.name, usize::MAX)), NAME_MAX);
    out.crash = fields.crash.as_ref().map(|(message, place)| (line(message, CRASH_MAX), line(place, PLACE_MAX)));
    Redacted(out)
}

/// A reply as it leaves the computer, cleaned, redacted and cut to `max` characters.
pub fn redacted_reply(text: &str, redactor: &Redactor, max: usize) -> String {
    block(&redactor.redact(&block(text, usize::MAX)), max)
}

/// Characters that are not seen or change the reading direction: every format character and the empty fillers.
/// The list is the one of `UNSEEN` in the relay (`lib/text.js`).
fn unseen(c: char) -> bool {
    matches!(c,
        '\u{00AD}' | '\u{0600}'..='\u{0605}' | '\u{061C}' | '\u{06DD}' | '\u{070F}' | '\u{0890}' | '\u{0891}' | '\u{08E2}'
        | '\u{115F}' | '\u{1160}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{2028}' | '\u{2029}'
        | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{206F}' | '\u{3164}' | '\u{FEFF}'
        | '\u{FFA0}' | '\u{FFF9}'..='\u{FFFB}' | '\u{110BD}' | '\u{110CD}' | '\u{13430}'..='\u{1343F}'
        | '\u{1BCA0}'..='\u{1BCA3}' | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E007F}')
        || (c.is_control() && c != '\n' && c != '\t')
}

/// Cuts apart the start of a mark of the relay a player typed: only the relay writes those.
fn without_marks(text: String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find("<!--") {
        let (before, after) = rest.split_at(at);
        let after = &after[4..];
        let gap = after.chars().take_while(|c| *c == ' ' || *c == '\n').take(21).count();
        let mark = gap <= 20 && after[gap..].get(..2).is_some_and(|next| next.eq_ignore_ascii_case("vk"));
        out.push_str(before);
        out.push_str(if mark { "<! --" } else { "<!--" });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Letters that look like another one count as that one. The table of the relay (`lib/names.js`).
fn alike(c: char) -> char {
    match c {
        'х' | 'χ' | '×' => 'x',
        'һ' | 'η' | 'ħ' => 'h',
        'а' | 'α' | '@' | '4' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ą' => 'a',
        'г' | 'ř' | 'ŕ' => 'r',
        'і' | 'ι' | 'ї' | 'ӏ' | 'l' | '1' | '|' | '!' | 'ì' | 'í' | 'î' | 'ï' | 'ı' => 'i',
        'ɡ' | 'ց' | 'ǵ' | 'ğ' | '9' | '6' => 'g',
        other => other,
    }
}

/// The plain letter of a character written in full width or in the letters of mathematics.
fn plain(c: char) -> char {
    let at = u32::from(c);
    let found = match at {
        0xFF01..=0xFF5E => char::from_u32(at - 0xFEE0),
        0x1D400..=0x1D6A3 => {
            let letter = (at - 0x1D400) % 52;
            char::from_u32(if letter < 26 { 65 + letter } else { 97 + letter - 26 })
        }
        _ => None,
    };
    found.unwrap_or(c)
}

/// Whether a name passes for the developer: such a name never stands in public.
pub fn claims_owner(name: &str) -> bool {
    let letters: String =
        name.chars().flat_map(|c| plain(c).to_lowercase()).map(alike).filter(char::is_ascii_alphanumeric).collect();
    letters.contains("xharig")
}

/// The text without control, direction and invisible characters.
pub fn clean(value: &str) -> String {
    let plain = value.replace("\r\n", "\n").replace('\r', "\n").replace('\t', "  ");
    without_marks(plain.chars().filter(|c| !unseen(*c)).collect())
}

/// Cleaned, in one line, cut to `max` characters.
pub fn one_line(value: &str, max: usize) -> String {
    clean(value).split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// Cleaned, several lines, cut to `max` characters.
pub fn block(value: &str, max: usize) -> String {
    let cut: String = clean(value).trim().chars().take(max).collect();
    cut.trim_end().to_string()
}

/// Lines of at most `width` characters; words stay whole unless longer than the line.
pub fn wrap(text: &str, width: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split(' ').filter(|w| !w.is_empty()) {
            let mut word: Vec<char> = word.chars().collect();
            while word.len() > width {
                if !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                }
                out.push(word[..width].iter().collect());
                word.drain(..width);
            }
            let word: String = word.into_iter().collect();
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                out.push(std::mem::replace(&mut line, word));
            } else if line.is_empty() {
                line = word;
            } else {
                line.push(' ');
                line.push_str(&word);
            }
        }
        out.push(line);
    }
    let mut joined = out.join("\n");
    while joined.contains("\n\n\n") {
        joined = joined.replace("\n\n\n", "\n\n");
    }
    joined.trim().to_string()
}

fn column(label: &str, value: &str) -> String {
    format!("{label:<10}{value}")
}

/// `Area: title (version)`, for a crash without a title its message.
pub fn title(redacted: &Redacted) -> String {
    let fields = redacted.fields();
    let lang = fields.lang();
    let own = &fields.title;
    let version = format!(" ({})", fields.version);
    if let (true, Kind::Crash, Some((message, _))) = (own.is_empty(), fields.kind, &fields.crash) {
        let word = if lang == Lang::En { "Crash" } else { "Absturz" };
        return format!("{word}: {}{version}", one_line(message, TITLE_MAX));
    }
    format!("{}: {own}{version}", area_name(fields.area, lang))
}

/// The lines of the public issue, as the relay writes them into its block.
pub fn lines(redacted: &Redacted, number: &str) -> String {
    let fields = redacted.fields();
    let lang = fields.lang();
    let en = lang == Lang::En;
    let word = |de: &'static str, english: &'static str| if en { english } else { de };
    let mut text = wrap(&fields.text, 90);
    if text.is_empty() {
        text = word("(keine Beschreibung)", "(no description)").to_string();
    }
    let mut out = vec![text, String::new()];
    if let Some((message, place)) = &fields.crash {
        out.push(column(word("Absturz", "Crash"), message));
        if !place.is_empty() {
            out.push(column(word("Stelle", "Place"), place));
        }
    }
    out.push(column("Version", &fields.version));
    out.push(column("System", &fields.system));
    if let Some(often) = fields.often.filter(|_| fields.kind == Kind::Bug) {
        out.push(column(word("Wie oft", "How often"), often.word(lang)));
    }
    // Only what the player says about themselves, said as that; nobody passes for the developer.
    if fields.name_public && !fields.name.is_empty() && !claims_owner(&fields.name) {
        let own = word("Angabe des Melders", "as given by the sender");
        out.push(column("Name", &format!("{} ({own})", fields.name)));
    }
    out.push(column(word("Nummer", "Number"), number));
    out.join("\n")
}

/// The labels of the issue.
pub fn labels(fields: &PublicFields) -> Vec<String> {
    let area = area_name(fields.area, Lang::De).to_lowercase();
    let mut out = vec![fields.kind.label().to_string(), format!("bereich: {area}"), "aus dem Programm".to_string()];
    // Release candidates and betas are marked.
    if fields.version.contains('-') {
        out.push("Testversion".to_string());
    }
    out
}

/// The secret of one report: 32 random bytes as 64 hexadecimal digits. `None` without random numbers: then nothing
/// is sent, a guessable secret would open the conversation to others.
pub fn new_secret() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok()?;
    Some(hex(&bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `VK-` and ten characters (Crockford base32) of the hash of the secret; the number the relay gives the report.
pub fn number_of_secret(secret: &str) -> String {
    const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let hash = sha256(format!("versekit-report:{secret}").as_bytes());
    let value = hash.iter().take(7).fold(0u64, |acc, byte| (acc << 8) | u64::from(*byte));
    let chars = (0..10).map(|i| char::from(ALPHABET[((value >> (51 - 5 * i)) & 31) as usize]));
    format!("VK-{}", chars.collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::{Host, Paths};
    use crate::pypath::Flavor;

    fn redactor() -> Redactor {
        let data = crate::testdir::fresh("public-daten").to_string_lossy().into_owned();
        let vars = [("HOME", "/home/spieler"), ("VERSEKIT_HOME", data.as_str())];
        Redactor::new(&Paths::new(Host::new(Flavor::Posix, &vars, "/")))
    }

    const WORKER: &str = include_str!("../../../tools/bericht-worker/lib/catalog.js");
    const CASES: &str = include_str!("../../../tools/bericht-worker/cases.json");
    const REDACTION_CASES: &str = include_str!("../../../tools/bericht-worker/redaction-cases.json");

    /// The relay redacts a second time with the same patterns (`worker.test.mjs` reads the same file): what the
    /// player sees before sending is what stands on GitHub.
    #[test]
    fn the_program_replaces_what_the_relay_replaces() {
        let cases: Vec<(String, String)> = serde_json::from_str(REDACTION_CASES).expect("cases");
        assert!(cases.len() >= 15);
        let redactor = redactor();
        for (plain, expected) in cases {
            assert_eq!(redactor.redact(&plain), expected, "{plain}");
            assert_eq!(redactor.redact(&expected), expected, "again: {plain}");
        }
    }

    /// The number is the one the relay computes (the same value stands in `worker.test.mjs` through `cases`).
    #[test]
    fn the_number_follows_from_the_secret() {
        let secret = "a".repeat(64);
        let number = number_of_secret(&secret);
        assert_eq!(number.len(), 13);
        assert_ne!(number, number_of_secret(&"b".repeat(64)));
        let secret = new_secret().expect("random");
        assert!(secret.len() == 64 && secret.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(new_secret(), new_secret());
    }

    /// Kinds, areas and frequencies of the program are the fixed lists of the relay, with the same names.
    #[test]
    fn the_lists_of_the_program_and_of_the_relay_are_the_same() {
        for (area, (key, text)) in AREAS.iter().enumerate() {
            let de = area_name(area, Lang::De);
            let en = area_name(area, Lang::En);
            assert_ne!(&de, text, "{key} has a name");
            let line = format!("  {key}: ['{de}', '{en}'],");
            assert!(WORKER.contains(&line), "{line}");
        }
        for kind in [Kind::Bug, Kind::Data, Kind::Wish, Kind::Question, Kind::Translation, Kind::Crash] {
            assert!(WORKER.contains(&format!("  {}: ['{}', ", kind.key(), kind.label())), "{}", kind.key());
        }
        for often in Often::CHOICES {
            let line = format!("  {}: ['{}', '{}'],", often.key(), often.word(Lang::De), often.word(Lang::En));
            assert!(WORKER.contains(&line), "{line}");
        }
    }

    fn fields(meta: &serde_json::Value) -> PublicFields {
        let get = |key: &str, default: &str| meta.get(key).and_then(|v| v.as_str()).unwrap_or(default).to_string();
        let kind_key = get("kind", "fehler");
        let kind = [Kind::Bug, Kind::Data, Kind::Wish, Kind::Question, Kind::Translation, Kind::Crash]
            .into_iter()
            .find(|k| k.key() == kind_key)
            .expect("kind");
        let often_key = get("often", "immer");
        let area_key = get("area", "overlay");
        PublicFields {
            lang: Some(if get("lang", "de") == "en" { Lang::En } else { Lang::De }),
            version: get("version", "5.15.0"),
            system: get("system", "Windows 11 · Build 10.0.26200"),
            kind,
            area: AREAS.iter().position(|(k, _)| *k == area_key).expect("area"),
            often: Often::CHOICES.into_iter().find(|o| o.key() == often_key),
            title: get("title", "Karte bleibt schwarz"),
            text: get("text", "Nach dem Wechsel auf den zweiten Monitor bleibt die Karte schwarz."),
            name: get("name", "Sternenfahrer"),
            name_public: meta.get("name_public").and_then(serde_json::Value::as_bool).unwrap_or(false),
            crash: meta.get("crash").map(|c| {
                let part = |key: &str| c.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string();
                (part("message"), part("place"))
            }),
        }
    }

    #[test]
    fn the_public_text_is_the_one_of_the_relay() {
        let cases: serde_json::Value = serde_json::from_str(CASES).expect("cases");
        let redactor = redactor();
        let cases = cases.as_array().expect("list");
        assert!(cases.len() >= 3);
        for case in cases {
            let fields = fields(&case["meta"]);
            let number = case["number"].as_str().expect("number");
            let out = redacted(&fields, &redactor);
            assert_eq!(title(&out), case["title"].as_str().expect("title"));
            let expected: Vec<&str> =
                case["lines"].as_array().expect("lines").iter().filter_map(|l| l.as_str()).collect();
            assert_eq!(lines(&out, number), expected.join("\n"));
            let labels: Vec<&str> =
                case["labels"].as_array().expect("labels").iter().filter_map(|l| l.as_str()).collect();
            assert_eq!(super::labels(&fields), labels);
        }
    }

    /// Paths, mail addresses and keys never show in the preview.
    #[test]
    fn the_public_text_is_redacted() {
        let redactor = redactor();
        let mut fields = PublicFields { version: "5.15.0".into(), title: "x".into(), ..Default::default() };
        fields.text = format!("/home/spieler/x jemand@example.org ghp_{}", "A1".repeat(18));
        fields.system = "@ /home/spieler".into();
        let out = lines(&redacted(&fields, &redactor), "VK-0000000000");
        assert!(!out.contains("spieler") && !out.contains("example.org") && !out.contains("ghp_"), "{out}");
    }

    #[test]
    fn a_name_carries_no_secret_and_never_passes_for_the_developer() {
        for name in ["Xharig", "x h a r i g", "XHARIG (Entwickler)", "Хharig", "Ｘｈａｒｉｇ", "X-h.a.r.1.g", "Xhаrіg"]
        {
            assert!(claims_owner(name), "{name}");
        }
        assert!(!claims_owner("Sternenfahrer"));
        let redactor = redactor();
        let named = |name: &str| {
            let fields = PublicFields { name: name.into(), name_public: true, ..Default::default() };
            let out = redacted(&fields, &redactor);
            (out.fields().name.clone(), lines(&out, "VK-1"))
        };
        let (kept, shown) = named("Xharig");
        assert_eq!(kept, "Xharig", "the private part keeps it");
        assert!(!shown.contains("Xharig"), "{shown}");
        let (kept, shown) = named("ghp_A1A1A1A1A1A1A1A1A1A1A1A1A1A1A1A1A1"); // privacy-ok: made-up value
        assert!(!kept.contains("ghp_") && !shown.contains("ghp_"), "{kept} {shown}");
        assert!(named("Flieger").1.contains("Flieger (Angabe des Melders)"));
    }
}
