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

//! Markdown for the text of a memo, as signs that are typed, pasted and copied: `**bold**`, `*italic*`,
//! `~~struck through~~`, `- ` and `1. ` at the start of a line, and tables (pasted and copied only). The memo
//! itself keeps no signs: they turn into its look ([`Formatting`]) and back into signs for the clipboard.
//!
//! Only signs that are meant count. A star between letters or digits (`2*3*4`) or with a blank inside it
//! (`5 * 3`) stays a star, and so does everything inside `` `code` `` and between lines of ```` ``` ````.
//! Underlined letters have no sign in Markdown, so they are copied plain; headings and links stay as they are
//! written.

use std::ops::Range;

use super::format::{BOLD, Formatting, ITALIC, LineKind, STRIKE, line_of, starts_line};
use super::{Kind, Memo, table};

/// A text after its signs turned into its look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    pub text: String,
    pub look: Formatting,
    /// Where the cursor stands then (in letters).
    pub cursor: usize,
    /// The styles of the next letter typed, where they are not those of the letter before it.
    pub typing: Option<u8>,
}

/// The signs of a style as they were found: where they open, where they close, what they mean.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pair {
    open: Range<usize>,
    close: Range<usize>,
    style: u8,
}

/// How strictly signs are read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// While typing: a sign has to stand at the edge of a word, and a backslash is a backslash.
    Typed,
    /// In a pasted text: `**` and `~~` may also stand between letters, and `\*` is a star that means nothing.
    Pasted,
}

fn is_blank(c: char) -> bool {
    c.is_whitespace()
}

/// Which letters of a line stand inside `` `code` `` (its backticks included).
fn code_letters(line: &[char]) -> Vec<bool> {
    let mut code = vec![false; line.len()];
    let mut at = 0;
    while at < line.len() {
        if line[at] == '`'
            && let Some(end) = (at + 1..line.len()).find(|n| line[*n] == '`')
        {
            code[at..=end].fill(true);
            at = end;
        }
        at += 1;
    }
    code
}

/// Which letters of a line belong to a word that is a path of Windows (`C:\x`, `\\server\x`): a backslash there is
/// part of the path.
fn path_letters(line: &[char]) -> Vec<bool> {
    let mut path = vec![false; line.len()];
    let mut from = 0;
    while from < line.len() {
        let to = (from..line.len()).find(|n| is_blank(line[*n])).unwrap_or(line.len());
        let word = &line[from..to];
        path[from..to].fill(word.windows(2).any(|two| match two {
            [':', '\\'] => true,
            ['\\', next] => next.is_alphanumeric(),
            _ => false,
        }));
        from = to + 1;
    }
    path
}

/// The backslashes of a line that only keep the sign after them from meaning something, and the signs they keep.
struct Escapes {
    slashes: Vec<bool>,
    signs: Vec<bool>,
}

fn escapes(line: &[char], reading: Reading) -> Escapes {
    let mut found = Escapes { slashes: vec![false; line.len()], signs: vec![false; line.len()] };
    if reading == Reading::Typed {
        return found;
    }
    let (code, path) = (code_letters(line), path_letters(line));
    let mut at = 0;
    while at < line.len() {
        if line[at] != '\\' || code[at] || path[at] {
            at += 1;
            continue;
        }
        let end = (at..line.len()).find(|n| line[*n] != '\\').unwrap_or(line.len());
        let count = end - at;
        if end < line.len() && matches!(line[end], '*' | '~' | '|') {
            // Two backslashes are one, an odd one keeps the sign.
            (at..end).step_by(2).for_each(|n| found.slashes[n] = true);
            found.signs[end] = count % 2 == 1;
        }
        at = end;
    }
    found
}

/// The styles written in one line. `line` holds the letters of the line without its end.
fn pairs(line: &[char], reading: Reading) -> Vec<Pair> {
    struct Opener {
        sign: char,
        /// The signs of the run that are not used yet.
        left: Range<usize>,
        run: usize,
    }
    let (code, escaped) = (code_letters(line), escapes(line, reading));
    let mut found: Vec<Pair> = Vec::new();
    let mut openers: Vec<Opener> = Vec::new();
    let mut at = 0;
    while at < line.len() {
        let sign = line[at];
        if !matches!(sign, '*' | '~') || code[at] || escaped.signs[at] {
            at += 1;
            continue;
        }
        let end = (at..line.len()).find(|n| line[*n] != sign).unwrap_or(line.len());
        let (from, run) = (at, end - at);
        at = end;
        if (sign == '~' && run != 2) || run > 3 {
            continue;
        }
        let (before, after) = (from.checked_sub(1).map(|n| line[n]), line.get(end).copied());
        // Two signs between letters may be meant; between digits they are a power, and a single star is a product.
        let inside = |c: char| reading == Reading::Pasted && run >= 2 && c.is_alphabetic();
        let free_before = before.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '/' | '\\' | '_')) || inside(c));
        let free_after = after.is_none_or(|c| !(c.is_alphanumeric() || c == '_') || inside(c));
        let opens = after.is_some_and(|c| !is_blank(c)) && free_before;
        let closes = before.is_some_and(|c| !is_blank(c)) && free_after;
        let mut left = from..end;
        while closes && !left.is_empty() {
            let Some(n) = openers.iter().rposition(|o| o.sign == sign && (o.run == run || o.run == 3 || run == 3))
            else {
                break;
            };
            openers.truncate(n + 1);
            let Some(opener) = openers.last_mut() else { break };
            let used = if opener.left.len() >= 2 && left.len() >= 2 { 2 } else { 1 };
            let style = match (sign, used) {
                ('~', _) => STRIKE,
                (_, 2) => BOLD,
                _ => ITALIC,
            };
            found.push(Pair {
                open: opener.left.end - used..opener.left.end,
                close: left.start..left.start + used,
                style,
            });
            opener.left.end -= used;
            left.start += used;
            if opener.left.is_empty() {
                openers.pop();
            }
        }
        if opens && !left.is_empty() {
            openers.push(Opener { sign, left, run });
        }
    }
    found
}

/// Removes the letters of `gone` (in any order) from the text and its look; where the place `cursor` went.
fn remove(text: &mut String, look: &mut Formatting, mut gone: Vec<Range<usize>>, mut cursor: usize) -> usize {
    gone.sort_by_key(|range| range.start);
    for range in gone.into_iter().rev() {
        if range.end <= cursor {
            cursor -= range.len();
        } else if range.start < cursor {
            cursor = range.start;
        }
        look.replace(text, range, "");
    }
    cursor
}

/// The line the place `at` stands on: where it starts and its letters.
fn line_at(text: &str, at: usize) -> (usize, Vec<char>) {
    let letters: Vec<char> = text.chars().collect();
    let at = at.min(letters.len());
    let start = letters[..at].iter().rposition(|c| *c == '\n').map_or(0, |n| n + 1);
    let end = letters[at..].iter().position(|c| *c == '\n').map_or(letters.len(), |n| at + n);
    (start, letters[start..end].to_vec())
}

/// What the sign before the place `at` finishes.
fn finished(text: &str, look: &Formatting, at: usize) -> Option<Converted> {
    let (start, line) = line_at(text, at);
    let number = line_of(text, at);
    let inside = at.checked_sub(start)?;
    let last = *line.get(inside.checked_sub(1)?)?;
    let (mut text, mut look) = (text.to_string(), look.clone());
    if last == ' ' {
        let kind = match line[..inside] {
            ['-', ' '] => LineKind::Bullet,
            ['1', '.', ' '] => LineKind::Number,
            _ => return None,
        };
        if look.line_kind(number) != LineKind::Plain {
            return None;
        }
        look.replace(&mut text, start..at, "");
        look.set_lines(number..number + 1, kind);
        return Some(Converted { text, look, cursor: start, typing: None });
    }
    if !matches!(last, '*' | '~') {
        return None;
    }
    let all = pairs(&line, Reading::Typed);
    // The pair that ends here, and with three stars the one inside it.
    let mut end = inside;
    let mut done: Vec<&Pair> = Vec::new();
    while let Some(pair) = all.iter().find(|pair| pair.close.end == end) {
        done.push(pair);
        end = pair.close.start;
    }
    // Cells of a table do not share a style.
    done.retain(|pair| !line[pair.open.end..pair.close.start].contains(&'\t'));
    let outer = done.first()?;
    // A backtick still open before the signs: they are being typed into a piece of code.
    let code = code_letters(&line);
    if (0..outer.open.start).any(|n| line[n] == '`' && !code[n]) {
        return None;
    }
    let next = look.style_at(start + outer.open.start);
    for pair in &done {
        look.set_style(start + pair.open.end..start + pair.close.start, pair.style, true);
    }
    let gone = done
        .iter()
        .flat_map(|pair| [pair.open.clone(), pair.close.clone()])
        .map(|range| start + range.start..start + range.end)
        .collect();
    let cursor = remove(&mut text, &mut look, gone, at);
    Some(Converted { text, look, cursor, typing: Some(next) })
}

/// Turns the signs that were just finished into the look: `typed` letters were typed and end at `cursor`. `None`
/// where they finished nothing.
pub fn typed(text: &str, look: &Formatting, cursor: usize, typed: usize) -> Option<Converted> {
    let mut result: Option<Converted> = None;
    // The letters after the place looked at stay as many, so a place is told by them.
    let mut rest = typed.min(cursor);
    let mut after = 0;
    while rest > 0 {
        rest -= 1;
        let (now, look_now, end) = match &result {
            Some(done) => (done.text.as_str(), &done.look, done.cursor + after),
            None => (text, look, cursor),
        };
        let at = end - rest;
        if let Some(done) = finished(now, look_now, at) {
            after = rest;
            result = Some(done);
        }
    }
    let mut done = result?;
    if after > 0 {
        // Letters typed after the sign have the styles from before it.
        if let Some(style) = done.typing.take() {
            for one in [BOLD, ITALIC, STRIKE] {
                done.look.set_style(done.cursor..done.cursor + after, one, style & one != 0);
            }
        }
        done.cursor += after;
    }
    Some(done)
}

/// The cells of a line of a Markdown table; `None` for a line without an upright stroke.
fn cells(line: &[char]) -> Option<Vec<Vec<char>>> {
    let (code, escaped) = (code_letters(line), escapes(line, Reading::Pasted));
    let strokes: Vec<usize> = (0..line.len()).filter(|n| line[*n] == '|' && !code[*n] && !escaped.signs[*n]).collect();
    if strokes.is_empty() {
        return None;
    }
    let mut found = Vec::new();
    let mut from = 0;
    for to in strokes.into_iter().chain([line.len()]) {
        found.push(trimmed(&line[from..to]).to_vec());
        from = to + 1;
    }
    // The strokes at both ends of a row part nothing.
    if trimmed(line).first() == Some(&'|') {
        found.remove(0);
    }
    if found.len() > 1 && found.last().is_some_and(Vec::is_empty) && trimmed(line).last() == Some(&'|') {
        found.pop();
    }
    Some(found)
}

fn trimmed(letters: &[char]) -> &[char] {
    let from = letters.iter().position(|c| !is_blank(*c)).unwrap_or(letters.len());
    let to = letters.iter().rposition(|c| !is_blank(*c)).map_or(from, |n| n + 1);
    &letters[from..to]
}

/// Whether the line parts the head of a table from its rows: `|---|:--:|`.
fn is_table_rule(line: &[char]) -> Option<usize> {
    let cells = cells(line)?;
    let dashes = |cell: &Vec<char>| {
        let inner = cell.strip_prefix(&[':']).unwrap_or(cell);
        let inner = inner.strip_suffix(&[':']).unwrap_or(inner);
        !inner.is_empty() && inner.iter().all(|c| *c == '-')
    };
    cells.iter().all(dashes).then_some(cells.len())
}

/// A text being written with its look.
#[derive(Default)]
struct Out {
    text: String,
    letters: usize,
    look: Formatting,
    lines: usize,
    /// A sign was read somewhere.
    read: bool,
}

impl Out {
    fn push(&mut self, letters: &[char]) {
        self.text.extend(letters);
        self.letters += letters.len();
    }

    /// Writes `letters` with their signs turned into the look.
    fn styled(&mut self, letters: &[char]) {
        let pairs = pairs(letters, Reading::Pasted);
        let escaped = escapes(letters, Reading::Pasted).slashes;
        let mut gone = escaped.clone();
        self.read |= !pairs.is_empty() || escaped.contains(&true);
        for pair in &pairs {
            gone[pair.open.clone()].fill(true);
            gone[pair.close.clone()].fill(true);
        }
        for (at, letter) in letters.iter().enumerate().filter(|(at, _)| !gone[*at]) {
            for pair in pairs.iter().filter(|pair| (pair.open.end..pair.close.start).contains(&at)) {
                self.look.set_style(self.letters..self.letters + 1, pair.style, true);
            }
            self.push(&[*letter]);
        }
    }

    fn end_line(&mut self, kind: LineKind) {
        self.look.set_lines(self.lines..self.lines + 1, kind);
        self.lines += 1;
    }
}

/// The number at the start of a line (`12. `) and the letters it takes.
fn number_sign(line: &[char]) -> Option<(usize, usize)> {
    let digits = line.iter().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 9 || line.get(digits) != Some(&'.') || line.get(digits + 1) != Some(&' ') {
        return None;
    }
    let number = line[..digits].iter().collect::<String>().parse().ok()?;
    Some((number, digits + 2))
}

/// The backslash at the start of a line that keeps it from being a point of a list (`\- `, `1\. `).
fn escaped_point(line: &[char]) -> Option<usize> {
    let from = line.iter().position(|c| !is_blank(*c))?;
    let digits = line[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let at = from + digits;
    let signs: &[char] = if digits > 0 { &['.'] } else { &['-', '+'] };
    (line.get(at) == Some(&'\\')
        && line.get(at + 1).is_some_and(|c| signs.contains(c))
        && line.get(at + 2).is_none_or(|c| is_blank(*c)))
    .then_some(at)
}

/// A pasted text with its Markdown turned into the look; `None` where it has none, so that it is pasted as it is.
pub fn import(pasted: &str) -> Option<(String, Formatting)> {
    let pasted = pasted.replace("\r\n", "\n");
    let lines: Vec<Vec<char>> = pasted.split('\n').map(|line| line.chars().collect()).collect();
    let mut out = Out::default();
    let mut fenced = false;
    // The number the next point of a numbered list has to have.
    let mut next_number: Option<usize> = None;
    // The columns of the table being read.
    let mut columns: Option<usize> = None;
    let mut at = 0;
    while at < lines.len() {
        let line = &lines[at];
        if at > 0 {
            out.push(&['\n']);
        }
        at += 1;
        let fence = trimmed(line).starts_with(&['`', '`', '`']);
        if fence || fenced {
            (next_number, columns) = (None, None);
            fenced ^= fence;
            out.push(line);
            out.end_line(LineKind::Plain);
            continue;
        }
        // A table begins with its head over the rule, and goes on as long as there are strokes.
        let head = columns.is_none();
        let row = cells(line).filter(|row| {
            columns.is_some() || lines.get(at).and_then(|rule| is_table_rule(rule)).is_some_and(|n| n == row.len())
        });
        if let Some(row) = row {
            let wide = *columns.get_or_insert(row.len());
            for n in 0..wide.max(row.len()) {
                if n > 0 {
                    out.push(&['\t']);
                }
                let cell: Vec<char> =
                    row.get(n).into_iter().flatten().map(|c| if *c == '\t' { ' ' } else { *c }).collect();
                out.styled(&cell);
            }
            out.end_line(LineKind::Table);
            (out.read, next_number) = (true, None);
            // The rule has no line of its own.
            at += usize::from(head);
            continue;
        }
        columns = None;
        let from = line.iter().position(|c| !is_blank(*c)).unwrap_or(line.len());
        let rest = &line[from..];
        let (kind, sign) = match (rest, number_sign(rest)) {
            (['-' | '*' | '+', ' ', ..], _) => (LineKind::Bullet, 2),
            // A list starts with 1 and counts on (or writes 1 again): another number would be lost.
            (_, Some((number, sign)))
                if number == next_number.unwrap_or(1) || (number == 1 && next_number.is_some()) =>
            {
                (LineKind::Number, sign)
            }
            _ => (LineKind::Plain, 0),
        };
        next_number = (kind == LineKind::Number).then(|| next_number.unwrap_or(1) + 1);
        let content = if kind == LineKind::Plain { &line[..] } else { &rest[sign..] };
        match escaped_point(content) {
            Some(slash) => {
                out.read = true;
                out.push(&content[..slash]);
                out.styled(&content[slash + 1..]);
            }
            None => out.styled(content),
        }
        out.end_line(kind);
        out.read |= kind != LineKind::Plain;
    }
    out.read.then_some((out.text, out.look))
}

/// The text after `pasted` took the place of the letters `gone`, its Markdown turned into the look; `None` where the
/// text is to be pasted as it is. In a table only the styles of a single line are taken over.
pub fn paste(text: &str, look: &Formatting, gone: Range<usize>, pasted: &str) -> Option<Converted> {
    let (mut came, mut came_look) = import(pasted)?;
    let first = line_of(text, gone.start);
    let kind = look.line_kind(first);
    if table::in_table(look, text, gone.start) && (came.contains('\n') || came_look.line_kind(0) != LineKind::Plain) {
        return None;
    }
    // A point or a row has a line of its own.
    if came_look.line_kind(0) != LineKind::Plain && !starts_line(text, gone.start) {
        came_look.replace(&mut came, 0..0, "\n");
        came_look.set_lines(0..1, LineKind::Plain);
    }
    let last = came.split('\n').count() - 1;
    let more = text.chars().nth(gone.end).is_some_and(|c| c != '\n');
    if came_look.line_kind(last) != LineKind::Plain && more {
        let end = came.chars().count();
        came_look.replace(&mut came, end..end, "\n");
        came_look.set_lines(last + 1..last + 2, LineKind::Plain);
    }
    let (mut text, mut look) = (text.to_string(), look.clone());
    let end_kind = look.line_kind(line_of(&text, gone.end));
    look.replace(&mut text, gone.clone(), &came);
    let count = came.chars().count();
    for (letters, style) in came_look.runs(count) {
        for one in [BOLD, ITALIC, STRIKE].into_iter().filter(|one| style & one != 0) {
            look.set_style(gone.start + letters.start..gone.start + letters.end, one, true);
        }
    }
    let lines = came.split('\n').count();
    for line in 0..lines {
        let own = came_look.line_kind(line);
        let new = match own {
            // A plain line goes on with the list it is pasted into, as typing does.
            LineKind::Plain if line > 0 && line + 1 == lines && more => end_kind,
            LineKind::Plain => kind,
            _ => own,
        };
        look.set_lines(first + line..first + line + 1, new);
    }
    Some(Converted { text, look, cursor: gone.start + count, typing: Some(0) })
}

/// Writes backslashes before what would be read as a sign.
struct Signs {
    out: String,
}

impl Signs {
    /// Writes `sign` so that it means something, or with `literal` so that it does not.
    fn sign(&mut self, sign: &str, literal: bool, path: bool) {
        if !path {
            let slashes = self.out.chars().rev().take_while(|c| *c == '\\').count();
            self.out.extend(std::iter::repeat_n('\\', slashes));
            if literal {
                self.out.push('\\');
            }
        }
        self.out.push_str(sign);
    }
}

/// The letters `letters` of `text` (a line or a cell, its first letter at `start`) with the signs of their styles.
fn signed(letters: &[char], start: usize, look: &Formatting, in_table: bool) -> String {
    const SIGNS: [(u8, &str); 3] = [(STRIKE, "~~"), (BOLD, "**"), (ITALIC, "*")];
    let (code, path) = (code_letters(letters), path_letters(letters));
    let mut styles: Vec<u8> = (0..letters.len()).map(|n| look.style_at(start + n) & (BOLD | ITALIC | STRIKE)).collect();
    // A piece of code has one style: a sign inside it would be read as code.
    for n in 1..letters.len() {
        if code[n] && code[n - 1] && letters[n - 1..=n] != ['`', '`'] {
            styles[n] = styles[n - 1];
        }
    }
    // A sign has to touch a letter: blanks at the edge of a style stand outside it.
    for (style, _) in SIGNS {
        let mut n = 0;
        while n < letters.len() {
            if styles[n] & style == 0 {
                n += 1;
                continue;
            }
            let end = (n..letters.len()).find(|m| styles[*m] & style == 0).unwrap_or(letters.len());
            let inner = trimmed(&letters[n..end]);
            let from = (n..end).find(|m| !is_blank(letters[*m])).unwrap_or(end);
            for outside in (n..from).chain(from + inner.len()..end) {
                styles[outside] &= !style;
            }
            n = end;
        }
    }
    let mut signs = Signs { out: String::new() };
    let mut open: Vec<(u8, &str)> = Vec::new();
    for n in 0..=letters.len() {
        let style = styles.get(n).copied().unwrap_or(0);
        // What ends here closes, with everything opened inside it (which opens again if it goes on).
        if let Some(outer) = open.iter().position(|(one, _)| style & one == 0) {
            for (_, sign) in open.drain(outer..).rev() {
                signs.sign(sign, false, path[n - 1]);
            }
        }
        // The style that goes on longest opens first.
        let mut new: Vec<(u8, &str)> =
            SIGNS.into_iter().filter(|(one, _)| style & one != 0 && !open.iter().any(|(o, _)| o == one)).collect();
        new.sort_by_key(|(one, _)| std::cmp::Reverse((n..letters.len()).take_while(|m| styles[*m] & one != 0).count()));
        for (one, sign) in new {
            signs.sign(sign, false, false);
            open.push((one, sign));
        }
        let Some(letter) = letters.get(n).copied() else { break };
        let touches = |sign: Option<&char>| sign.is_some_and(|c| !is_blank(*c));
        let (before, after) = (n.checked_sub(1).and_then(|m| letters.get(m)), letters.get(n + 1));
        let meant = match letter {
            '*' => touches(before) || touches(after) || !open.is_empty(),
            '~' => before == Some(&'~') || after == Some(&'~'),
            '|' => in_table,
            _ => false,
        };
        if meant && !code[n] {
            signs.sign(letter.encode_utf8(&mut [0; 4]), true, path[n]);
        } else {
            signs.out.push(letter);
        }
    }
    signs.out
}

/// A line that would be read as a point of a list, kept from it.
fn no_point(line: String) -> String {
    let letters: Vec<char> = line.chars().collect();
    let from = letters.iter().position(|c| !is_blank(*c)).unwrap_or(letters.len());
    let rest = &letters[from..];
    let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    let ends = |at: usize| rest.get(at).is_none_or(|c| is_blank(*c));
    let at = match rest.first() {
        Some('-' | '+' | '*') if ends(1) => from,
        Some(_) if digits > 0 && rest.get(digits) == Some(&'.') && ends(digits + 1) => from + digits,
        _ => return line,
    };
    letters[..at].iter().chain(&['\\']).chain(&letters[at..]).collect()
}

/// The text of a memo as Markdown. Underlined letters are written plain.
pub fn export(text: &str, look: &Formatting) -> String {
    let lines: Vec<Vec<char>> = text.split('\n').map(|line| line.chars().collect()).collect();
    let mut out: Vec<String> = Vec::new();
    let (mut start, mut fenced, mut before) = (0, false, LineKind::Plain);
    let mut columns = 0;
    for (number, line) in lines.iter().enumerate() {
        let kind = look.line_kind(number);
        if kind != before && before != LineKind::Plain && !line.is_empty() {
            // Without an empty line between them a plain line would go on with the point or the table above it.
            out.push(String::new());
        }
        let fence = kind == LineKind::Plain && trimmed(line).starts_with(&['`', '`', '`']);
        match kind {
            LineKind::Plain if fence || fenced => {
                fenced ^= fence;
                out.push(line.iter().collect());
            }
            LineKind::Plain => out.push(no_point(signed(line, start, look, false))),
            LineKind::Bullet => out.push(format!("- {}", no_point(signed(line, start, look, false)))),
            LineKind::Number => {
                let count = look.number_of(number).unwrap_or(1);
                out.push(format!("{count}. {}", no_point(signed(line, start, look, false))));
            }
            LineKind::Table => {
                let head = before != LineKind::Table;
                if head {
                    let rows = table::rows_around(look, text, number).unwrap_or(number..number + 1);
                    columns = rows.map(|row| lines[row].split(|c| *c == '\t').count()).max().unwrap_or(1);
                }
                let mut cells: Vec<String> = Vec::new();
                let mut at = start;
                for cell in line.split(|c| *c == '\t') {
                    cells.push(signed(cell, at, look, true).trim().to_string());
                    at += cell.len() + 1;
                }
                cells.resize(columns, String::new());
                out.push(format!("| {} |", cells.join(" | ")));
                if head {
                    out.push(format!("|{}", " --- |".repeat(columns)));
                }
            }
        }
        before = kind;
        start += line.len() + 1;
    }
    out.join("\n")
}

/// What a memo shows, its text or its list with ticks, as Markdown.
pub fn export_memo(memo: &Memo) -> String {
    match memo.kind {
        Kind::Text => export(&memo.text, &memo.look),
        Kind::List => {
            let plain = Formatting::default();
            let line = |point: &super::Point| {
                let letters: Vec<char> = point.text.chars().collect();
                format!("- [{}] {}", if point.done { 'x' } else { ' ' }, signed(&letters, 0, &plain, false))
            };
            memo.points.iter().map(line).collect::<Vec<_>>().join("\n")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memo::Point;
    use crate::memo::format::UNDERLINE;

    /// Types `letters` one after the other at the end of an empty memo, as the field does.
    fn type_all(letters: &str) -> (String, Formatting) {
        let (mut text, mut look, mut pending) = (String::new(), Formatting::default(), None);
        for letter in letters.chars() {
            let mut next = text.clone();
            next.push(letter);
            let cursor = next.chars().count();
            look.follow_edit(&text, &next, Some(cursor), pending.take());
            text = next;
            if let Some(done) = typed(&text, &look, cursor, 1) {
                assert_eq!(done.cursor, done.text.chars().count(), "the cursor stays at the end");
                (text, look, pending) = (done.text, done.look, done.typing);
            }
        }
        (text, look)
    }

    /// The letters of each style in `text`: bold, italic, struck through.
    fn styled(text: &str, look: &Formatting) -> [String; 3] {
        [BOLD, ITALIC, STRIKE].map(|style| {
            text.chars().enumerate().filter(|(at, _)| look.style_at(*at) & style != 0).map(|(_, c)| c).collect()
        })
    }

    fn kinds(text: &str, look: &Formatting) -> Vec<LineKind> {
        (0..text.split('\n').count()).map(|line| look.line_kind(line)).collect()
    }

    #[test]
    fn signs_turn_into_the_look_while_they_are_typed() {
        for (typed, text, look) in [
            ("**fett** x", "fett x", ["fett", "", ""]),
            ("ein *kursiv* x", "ein kursiv x", ["", "kursiv", ""]),
            ("~~weg~~ x", "weg x", ["", "", "weg"]),
            ("***beides*** x", "beides x", ["beides", "beides", ""]),
            ("**fett *und* so** x", "fett und so x", ["fett und so", "und", ""]),
            ("(**fett**), x", "(fett), x", ["fett", "", ""]),
            ("**zwei Worte** *drei*.", "zwei Worte drei.", ["zwei Worte", "drei", ""]),
        ] {
            let (now, found) = type_all(typed);
            assert_eq!(now, text, "{typed}");
            assert_eq!(styled(&now, &found), look, "{typed}");
        }
    }

    #[test]
    fn single_stars_stay_stars() {
        for text in [
            "2*3*4",
            "2**3**4",
            "5 * 3 * 2",
            "a*b*c",
            "a**b**c",
            "* x *",
            "**",
            "****",
            "3* und 4*",
            "x ~ y ~ z",
            "~a~",
            "`*a*`",
            "C:\\*.*",
            "*offen",
            "zu*",
            "a_*b*",
            "pfad/*.log und pfad/*.txt",
        ] {
            let (now, look) = type_all(text);
            assert_eq!((now.as_str(), look.is_plain()), (text, true), "typed {text}");
            // Pasted, a star with a blank starts a list and two stars may stand inside a word.
            if !text.starts_with("* ") && text != "a**b**c" {
                assert_eq!(import(text), None, "pasted {text}");
            }
        }
    }

    #[test]
    fn a_dash_or_a_one_with_a_blank_starts_a_list() {
        let (text, look) = type_all("Titel\n- eins\nzwei");
        assert_eq!(text, "Titel\neins\nzwei");
        assert_eq!(kinds(&text, &look), [LineKind::Plain, LineKind::Bullet, LineKind::Bullet]);
        let (text, look) = type_all("Titel\n1. eins");
        assert_eq!(text, "Titel\neins");
        assert_eq!(look.line_kind(1), LineKind::Number);
        for text in ["a - b", "3. Oktober", "11. Januar", "-x", "1.5 SCU"] {
            let (now, look) = type_all(text);
            assert_eq!((now.as_str(), look.is_plain()), (text, true), "{text}");
        }
    }

    #[test]
    fn letters_typed_together_are_read_like_letters_typed_one_by_one() {
        let text = "**fett** und *so*";
        let done = typed(text, &Formatting::default(), text.chars().count(), text.chars().count()).expect("signs");
        assert_eq!(done.text, "fett und so");
        assert_eq!(styled(&done.text, &done.look), ["fett", "so", ""]);
        assert_eq!(done.cursor, 11);
        let done = typed("- x", &Formatting::default(), 3, 3).expect("a list");
        assert_eq!((done.text.as_str(), done.cursor, done.look.line_kind(0)), ("x", 1, LineKind::Bullet));
    }

    #[test]
    fn only_the_signs_just_finished_are_taken() {
        // The first pair was taken back before; typing on does not turn it again.
        let text = "**a** und *b*";
        let done = typed(text, &Formatting::default(), 13, 1).expect("the second pair");
        assert_eq!(done.text, "**a** und b");
        assert_eq!(typed("**a** x", &Formatting::default(), 7, 1), None);
    }

    #[test]
    fn a_pasted_text_gets_its_look_and_its_tables() {
        let pasted = "Einkauf\r\n- **Titanium** 12\r\n- *Gold*\r\n\r\n1. eins\r\n2. zwei\r\n\r\n| Erz | Menge |\r\n|:---|---:|\r\n| **Gold** | 3 |\r\n| Eisen |\r\nEnde";
        let (text, look) = import(pasted).expect("Markdown");
        assert_eq!(text, "Einkauf\nTitanium 12\nGold\n\neins\nzwei\n\nErz\tMenge\nGold\t3\nEisen\t\nEnde");
        use LineKind::{Bullet, Number, Plain, Table};
        assert_eq!(
            kinds(&text, &look),
            [Plain, Bullet, Bullet, Plain, Number, Number, Plain, Table, Table, Table, Plain]
        );
        assert_eq!(styled(&text, &look), ["TitaniumGold", "Gold", ""]);
    }

    #[test]
    fn a_pasted_text_without_markdown_loses_nothing() {
        for text in [
            "Text\nüber zwei Zeilen",
            "3. Oktober\n4. Oktober",
            "C:\\Spiele\\*.* und \\\\server\\*",
            "a | b",
            "a | b\nc | d",
            "```\n**x**\n- y\n```",
            "Preis: 5*",
            "--- Ende ---",
            "Name\tMenge",
            "# Titel",
        ] {
            assert_eq!(import(text), None, "{text}");
        }
        // The numbers of a list that does not count from one stay.
        let (text, look) = import("1. a\n3. c").expect("a list");
        assert_eq!(text, "a\n3. c");
        assert_eq!(kinds(&text, &look), [LineKind::Number, LineKind::Plain]);
    }

    #[test]
    fn a_paste_goes_in_at_the_cursor_and_points_get_their_own_line() {
        let done = paste("vor nach", &Formatting::default(), 4..4, "**x** ").expect("bold");
        assert_eq!((done.text.as_str(), done.cursor), ("vor x nach", 6));
        assert_eq!(styled(&done.text, &done.look), ["x", "", ""]);
        let done = paste("vornach", &Formatting::default(), 3..3, "- a\n- b").expect("a list");
        assert_eq!(done.text, "vor\na\nb\nnach");
        assert_eq!(
            kinds(&done.text, &done.look),
            [LineKind::Plain, LineKind::Bullet, LineKind::Bullet, LineKind::Plain]
        );
        // The marked letters go.
        let done =
            paste("alt\nEnde", &Formatting::default(), 0..3, "| a | b |\n|---|---|\n| c | d |").expect("a table");
        assert_eq!(done.text, "a\tb\nc\td\nEnde");
        assert_eq!(kinds(&done.text, &done.look), [LineKind::Table, LineKind::Table, LineKind::Plain]);
        // In a table only styles.
        let mut look = Formatting::default();
        look.set_lines(0..1, LineKind::Table);
        assert_eq!(paste("a\tb", &look, 1..1, "- x"), None);
        let done = paste("a\tb", &look, 1..1, "*x*").expect("a style");
        assert_eq!((done.text.as_str(), done.look.line_kind(0)), ("ax\tb", LineKind::Table));
        // A list goes on.
        let mut look = Formatting::default();
        look.set_lines(1..3, LineKind::Bullet);
        let done = paste("T\na\nb", &look, 3..3, " *x*").expect("a style");
        assert_eq!(kinds(&done.text, &done.look), [LineKind::Plain, LineKind::Bullet, LineKind::Bullet]);
    }

    #[test]
    fn the_copy_reads_as_markdown() {
        let text = "Einkauf\nTitanium und Gold\neins\nzwei\nErz\tMenge\nGold\t3\nEnde";
        let mut look = Formatting::default();
        look.set_style(8..17, BOLD, true);
        look.set_style(21..25, ITALIC | UNDERLINE, true);
        look.set_lines(1..2, LineKind::Bullet);
        look.set_lines(2..4, LineKind::Number);
        look.set_lines(4..6, LineKind::Table);
        assert_eq!(
            export(text, &look),
            "Einkauf\n- **Titanium** und *Gold*\n\n1. eins\n2. zwei\n\n| Erz | Menge |\n| --- | --- |\n| Gold | 3 |\n\nEnde"
        );
        assert_eq!(
            export("2*3*4\n- kein Punkt\n3. Oktober", &Formatting::default()),
            "2\\*3\\*4\n\\- kein Punkt\n3\\. Oktober"
        );
        assert_eq!(export("5 * 3, C:\\Spiele\\x", &Formatting::default()), "5 * 3, C:\\Spiele\\x");
        let memo = Memo {
            kind: Kind::List,
            points: vec![Point { text: "Erz".into(), done: true }, Point { text: "Gas".into(), done: false }],
            ..Memo::default()
        };
        assert_eq!(export_memo(&memo), "- [x] Erz\n- [ ] Gas");
    }

    /// Whatever stands in a memo comes back the same from its own Markdown, apart from the empty lines the copy puts
    /// after a list or a table, and from styles that end inside a word.
    #[test]
    fn a_copy_pasted_again_is_the_same_memo() {
        const WORDS: [&str; 16] =
            ["Gold", "2*3*4", "*", "**", "a*", "*b", "~~", "x\\", "\\*", "-", "1.", "|", "`k*`", "C:\\a\\b", "+", "3)"];
        const STYLES: [u8; 7] = [0, 0, BOLD, ITALIC, STRIKE, BOLD | ITALIC, BOLD | STRIKE];
        let mut seed: u32 = 7;
        let mut roll = |below: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as usize % below
        };
        for round in 0..4_000 {
            let (mut text, mut look) = (String::new(), Formatting::default());
            let mut kind = LineKind::Plain;
            for line in 0..1 + roll(4) {
                if line > 0 {
                    text.push('\n');
                }
                let new = [LineKind::Plain, LineKind::Bullet, LineKind::Number, LineKind::Table][roll(4)];
                if new != kind && kind != LineKind::Plain {
                    text.push('\n');
                    look.set_lines(text.split('\n').count() - 2..text.split('\n').count() - 1, LineKind::Plain);
                }
                kind = new;
                for word in 0..2 {
                    if word > 0 {
                        text.push(if kind == LineKind::Table { '\t' } else { ' ' });
                    }
                    let from = text.chars().count();
                    text.push_str(WORDS[roll(WORDS.len())]);
                    let style = STYLES[roll(STYLES.len())];
                    look.set_style(from..text.chars().count(), style, true);
                }
                let number = text.split('\n').count() - 1;
                look.set_lines(number..number + 1, kind);
            }
            let copied = export(&text, &look);
            let (again, look_again) = import(&copied).unwrap_or_else(|| (copied.clone(), Formatting::default()));
            assert_eq!(again, text, "round {round}: {copied:?}");
            assert_eq!(look_again, look, "round {round}: {copied:?}");
        }
    }
}
