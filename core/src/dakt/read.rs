//! A `.dakt` text into the play's blocks, with their places in it.

use super::inline::{closing, escape, plain};
use super::{NEW_PAGE, NOTES, OTHERS, PEOPLE, PREFACE, PROLOGUE, field, one_of};
use crate::cast::{lower_tr, upper_tr};
use crate::lex::Section;
use crate::tex;
use std::collections::HashMap;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Title {
        text: Range<usize>,
    },
    /// `Yazan: …`, by the class's name for it.
    Field {
        name: &'static str,
        text: Range<usize>,
    },
    /// `Kişiler:`
    People,
    /// Index into `Play::people`.
    Person(usize),
    /// Index into `Play::groups`.
    Group(usize),
    Others {
        text: Range<usize>,
    },
    Act {
        title: Range<usize>,
    },
    Scene {
        label: Option<Range<usize>>,
        place: Range<usize>,
        prologue: bool,
    },
    Section {
        which: Section,
        title: Range<usize>,
    },
    Line {
        who: usize,
        text: Range<usize>,
    },
    /// `KEMAL: …`, and no KEMAL in the cast: prose until they are added.
    Asks {
        name: Range<usize>,
        text: Range<usize>,
    },
    /// `(…)`; still open while it is being written.
    Action {
        text: Range<usize>,
        open: bool,
    },
    /// `> … <` in the middle, `> …` on the right.
    Stage {
        text: Range<usize>,
        right: bool,
    },
    NewPage,
    Prose {
        text: Range<usize>,
    },
    Blank,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub kind: Kind,
    /// Whole lines, without the last one's ending.
    pub span: Range<usize>,
    /// Its first line, from 0.
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    /// As it stands before a line: "SELİN".
    pub name: String,
    pub name_span: Range<usize>,
    pub full: Option<String>,
    /// As written, marks and all.
    pub desc: Option<String>,
    pub star: bool,
    /// Whether the cast list has them.
    pub listed: bool,
    pub group: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Play {
    pub blocks: Vec<Block>,
    pub people: Vec<Person>,
    /// The groups' names, as written.
    pub groups: Vec<String>,
}

impl Play {
    /// The text of a field, as written.
    pub fn field<'a>(&self, text: &'a str, name: &str) -> Option<&'a str> {
        self.blocks.iter().find_map(|b| match &b.kind {
            Kind::Title { text: t } if name == "title" => Some(&text[t.clone()]),
            Kind::Field { name: n, text: t } if *n == name => Some(&text[t.clone()]),
            _ => None,
        })
    }
}

fn indented(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !line.trim().is_empty()
}

/// The first `:` that isn't escaped.
pub(super) fn colon(line: &str) -> Option<usize> {
    let mut i = 0;
    while i < line.len() {
        if let Some(n) = escape(line, i) {
            i += n;
            continue;
        }
        let c = line[i..].chars().next()?;
        if c == ':' {
            return Some(i);
        }
        i += c.len_utf8();
    }
    None
}

/// `KEMAL` as someone who may speak: capitals, and not a whole sentence.
pub(super) fn like_a_name(s: &str) -> bool {
    let s = s.trim();
    s.chars().filter(|c| c.is_alphabetic()).count() >= 2
        && s.chars().count() <= 40
        && upper_tr(s) == s
        && !s.starts_with(['#', '>', '(', '\\'])
}

struct Reader<'a> {
    text: &'a str,
    lines: Vec<Range<usize>>,
    play: Play,
    /// Lower-case names.
    names: HashMap<String, usize>,
}

/// `range` without the spaces around it.
fn trim(text: &str, r: Range<usize>) -> Range<usize> {
    let s = &text[r.clone()];
    let start = r.start + (s.len() - s.trim_start().len());
    start..(r.start + s.trim_end().len()).max(start)
}

impl Reader<'_> {
    fn line(&self, i: usize) -> &str {
        self.text.get(self.lines[i].clone()).unwrap_or_default()
    }

    fn push(&mut self, kind: Kind, from: usize, to: usize) {
        self.play.blocks.push(Block {
            kind,
            span: self.lines[from].start..self.lines[to].end,
            line: from,
        });
    }

    /// The last of the indented lines under line `i`.
    fn under(&self, i: usize) -> usize {
        let more = (i + 1..self.lines.len()).take_while(|&j| indented(self.line(j)));
        more.last().unwrap_or(i)
    }

    /// `Yazan: …` at line `i`: the word and where the rest starts.
    fn key(&self, i: usize) -> Option<(&str, usize)> {
        let line = self.line(i);
        let c = colon(line)?;
        Some((line[..c].trim(), self.lines[i].start + c + 1))
    }

    fn speaker(&self, i: usize) -> Option<(usize, usize)> {
        let (name, rest) = self.key(i)?;
        Some((*self.names.get(&lower_tr(&plain(name)))?, rest))
    }

    /// Whether line `i` starts something of its own, right under a speech.
    fn starts(&self, i: usize) -> bool {
        let line = self.line(i);
        if indented(line) {
            return false;
        }
        let t = line.trim();
        t.is_empty()
            || t.starts_with(['#', '>', '('])
            || t == NEW_PAGE
            || self.speaker(i).is_some()
            || self.key(i).is_some_and(|(name, _)| like_a_name(name))
    }

    /// The people's list from line `i` on, up to an empty line; the line
    /// after it.
    fn people(&mut self, mut i: usize) -> usize {
        let mut group = None;
        while i < self.lines.len() && !self.line(i).trim().is_empty() {
            let r = trim(self.text, self.lines[i].clone());
            let s = &self.text[r.clone()];
            if s.starts_with('#') {
                break;
            }
            let inside = indented(self.line(i));
            if !inside {
                group = None;
            }
            let key = colon(s).map(|c| (s[..c].trim(), trim(self.text, r.start + c + 1..r.end)));
            let mut to = i;
            let kind = match key {
                Some((word, rest)) if rest.is_empty() => {
                    self.play.groups.push(word.to_string());
                    group = Some(self.play.groups.len() - 1);
                    Kind::Group(self.play.groups.len() - 1)
                }
                Some((word, rest)) if one_of(word, &OTHERS) => {
                    to = self.under(i);
                    Kind::Others {
                        text: trim(self.text, rest.start..self.lines[to].end),
                    }
                }
                _ => {
                    let mut who = person(s, r.start);
                    who.group = group.filter(|_| inside);
                    let n = self.play.people.len();
                    self.names.entry(lower_tr(&who.name)).or_insert(n);
                    self.play.people.push(who);
                    Kind::Person(n)
                }
            };
            self.push(kind, i, to);
            i = to + 1;
        }
        i
    }

    /// What is before the play: its title, its fields, its people. The line
    /// where the play starts.
    fn front(&mut self) -> usize {
        let mut i = 0;
        let mut first = true;
        while i < self.lines.len() {
            let r = trim(self.text, self.lines[i].clone());
            if r.is_empty() {
                self.push(Kind::Blank, i, i);
                i += 1;
                continue;
            }
            let key = self.key(i).map(|(w, rest)| (w.to_string(), rest));
            if let Some((word, rest)) = &key {
                let empty = self.text[*rest..r.end.max(*rest)].trim().is_empty();
                if empty && one_of(word, &PEOPLE) {
                    self.push(Kind::People, i, i);
                    i = self.people(i + 1);
                    first = false;
                    continue;
                }
                if let Some(name) = field(word) {
                    let to = self.under(i);
                    let text = trim(self.text, *rest..self.lines[to].end);
                    self.push(Kind::Field { name, text }, i, to);
                    i = to + 1;
                    first = false;
                    continue;
                }
            }
            if !first || self.starts(i) {
                break;
            }
            let to = self.under(i);
            let text = trim(self.text, r.start..self.lines[to].end);
            self.push(Kind::Title { text }, i, to);
            i = to + 1;
            first = false;
        }
        i
    }

    fn heading(&self, r: Range<usize>) -> Kind {
        let s = &self.text[r.clone()];
        let rest = |n: usize| trim(self.text, r.start + n..r.end);
        // `Önsöz` or `Önsöz: a title`, after `n` marks.
        let named = |n: usize, words: &[&str]| {
            let t = rest(n);
            let s = &self.text[t.clone()];
            let c = colon(s).unwrap_or(s.len());
            one_of(&s[..c], words).then(|| trim(self.text, (t.start + c + 1).min(t.end)..t.end))
        };
        if s.starts_with("##") {
            if let Some(place) = named(2, &PROLOGUE) {
                return Kind::Scene {
                    label: None,
                    place,
                    prologue: true,
                };
            }
            let t = rest(2);
            let label = self.text[t.clone()]
                .strip_prefix('[')
                .and_then(|l| closing(l, 0, '[', ']'))
                .map(|n| t.start + 1..t.start + 1 + n);
            let place = match &label {
                Some(l) => trim(self.text, l.end + 1..t.end),
                None => t,
            };
            return Kind::Scene {
                label,
                place,
                prologue: false,
            };
        }
        for (which, words) in [
            (Section::Preface, &PREFACE[..]),
            (Section::Notes, &NOTES[..]),
        ] {
            if let Some(title) = named(1, words) {
                return Kind::Section { which, title };
            }
        }
        Kind::Act { title: rest(1) }
    }

    /// The end of the paragraph line `i` is in: its last line.
    fn paragraph(&self, i: usize) -> usize {
        (i..self.lines.len())
            .take_while(|&j| !self.line(j).trim().is_empty())
            .last()
            .unwrap_or(i)
    }

    /// One block of the play at line `i`; the line after it.
    fn block(&mut self, i: usize) -> usize {
        let text = self.text;
        let r = trim(text, self.lines[i].clone());
        let s = &text[r.clone()];
        let (kind, to) = if s.is_empty() {
            (Kind::Blank, i)
        } else if s == NEW_PAGE {
            (Kind::NewPage, i)
        } else if s.starts_with('#') {
            (self.heading(r), i)
        } else if let Some(rest) = s.strip_prefix('>') {
            let to = self.under(i);
            let all = trim(text, r.end - rest.len()..self.lines[to].end);
            let middle = text[all.clone()]
                .strip_suffix('<')
                .map(|m| all.start..all.start + m.len());
            let right = middle.is_none();
            let t = trim(text, middle.unwrap_or(all));
            (Kind::Stage { text: t, right }, to)
        } else if s.starts_with('(') {
            self.action(i, r)
        } else if let Some((who, rest)) = self.speaker(i) {
            let to = self.speech(i, rest);
            let t = trim(text, rest..self.lines[to].end);
            (Kind::Line { who, text: t }, to)
        } else if let Some((name, rest)) = self.key(i).filter(|(n, _)| like_a_name(n)) {
            let name = r.start..r.start + name.len();
            let t = trim(text, rest..r.end.max(rest));
            (Kind::Asks { name, text: t }, i)
        } else {
            let to = self.under(i);
            (
                Kind::Prose {
                    text: trim(text, r.start..self.lines[to].end),
                },
                to,
            )
        };
        self.push(kind, i, to);
        to + 1
    }

    /// `(…)` over its own lines. With words after it, it is prose.
    fn action(&self, i: usize, r: Range<usize>) -> (Kind, usize) {
        let last = self.paragraph(i);
        let within = &self.text[r.start + 1..self.lines[last].end];
        let Some(end) = closing(within, 0, '(', ')').map(|n| r.start + 1 + n) else {
            let text = trim(self.text, r.start + 1..r.end);
            return (Kind::Action { text, open: true }, i);
        };
        let to = (i..=last)
            .find(|&j| end < self.lines[j].end)
            .unwrap_or(last);
        if self.text[end + 1..self.lines[to].end].trim().is_empty() {
            let text = trim(self.text, r.start + 1..end);
            (Kind::Action { text, open: false }, to)
        } else {
            let to = to.max(self.under(to));
            let text = trim(self.text, r.start..self.lines[to].end);
            (Kind::Prose { text }, to)
        }
    }

    /// The last line of the speech that starts at line `i`.
    fn speech(&self, i: usize, from: usize) -> usize {
        let mut to = i;
        while to + 1 < self.lines.len() {
            let next = self.line(to + 1);
            // An aside may run over the line.
            let open = !next.trim().is_empty()
                && in_aside(&self.text[from..self.lines[to].end])
                && self.speaker(to + 1).is_none();
            if !open && self.starts(to + 1) {
                break;
            }
            to += 1;
        }
        to
    }
}

/// Whether a parenthesis is open at the end of `s`.
fn in_aside(s: &str) -> bool {
    let mut i = 0;
    while let Some(n) = s[i..].find('(') {
        let at = i + n;
        if s[..at].ends_with('\\') {
            i = at + 1;
            continue;
        }
        match closing(s, at + 1, '(', ')') {
            Some(end) => i = end + 1,
            None => return true,
        }
    }
    false
}

/// `SELİN* (Selin Hanım) — Köy öğretmeni`, or `(HERKES)`.
fn person(s: &str, at: usize) -> Person {
    let mut listed = true;
    let mut from = 0;
    let mut to = s.len();
    if s.starts_with('(') && closing(s, 1, '(', ')') == Some(s.len() - 1) {
        listed = false;
        (from, to) = (1, s.len() - 1);
    }
    let mut desc = None;
    if listed {
        let cut = [" — ", " – ", " - "]
            .iter()
            .filter_map(|d| s.find(d).map(|i| (i, i + d.len())))
            .chain(colon(s).map(|i| (i, i + 1)))
            .min();
        if let Some((a, b)) = cut {
            to = a;
            desc = Some(s[b..].trim().to_string()).filter(|d| !d.is_empty());
        }
    }
    let mut full = None;
    let head = s[from..to].trim_end();
    to = from + head.len();
    if head.ends_with(')')
        && let Some(i) = head.find(" (")
        && closing(head, i + 2, '(', ')') == Some(head.len() - 1)
    {
        full = Some(head[i + 2..head.len() - 1].trim().to_string()).filter(|f| !f.is_empty());
        to = from + head[..i].trim_end().len();
    }
    let star = s[from..to].ends_with('*') && !s[from..to].ends_with("\\*");
    if star {
        to = from + s[from..to - 1].trim_end().len();
    }
    from += s[from..to].len() - s[from..to].trim_start().len();
    Person {
        name: plain(&s[from..to]),
        name_span: at + from..at + to,
        full,
        desc,
        star,
        listed,
        group: None,
    }
}

pub fn read(text: &str) -> Play {
    let mut r = Reader {
        text,
        lines: tex::lines(text),
        play: Play::default(),
        names: HashMap::new(),
    };
    let mut i = r.front();
    while i < r.lines.len() {
        i = r.block(i);
    }
    r.play
}
