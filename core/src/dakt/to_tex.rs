//! A `.dakt` play as TeX for the tiyatro class: how it is printed, and how
//! it leaves Dactile for those who set it themselves.

use super::inline::{Inline, inline, plain};
use super::read::{Kind, Play, read};
use super::{FIELDS, Look};
use crate::cast::{self, Cast, Character, declaration, title_case};
use crate::lex::Section;
use std::ops::Range;

/// The TeX, and which line of the play each of its lines came from (from 0);
/// nothing for what the play doesn't say.
#[derive(Debug, Clone, PartialEq)]
pub struct Tex {
    pub text: String,
    pub lines: Vec<Option<usize>>,
}

struct Out {
    text: String,
    lines: Vec<Option<usize>>,
}

impl Out {
    /// `s` on lines of its own, from the play's line `from` on.
    fn put(&mut self, s: &str, from: Option<usize>) {
        for (i, line) in s.split('\n').enumerate() {
            self.text.push_str(line);
            self.text.push('\n');
            self.lines.push(from.map(|f| f + i));
        }
    }
}

/// Which macro a letter's language needs, for its font.
fn script(c: char) -> Option<&'static str> {
    match c {
        '\u{370}'..='\u{3ff}' | '\u{1f00}'..='\u{1fff}' => Some("el"),
        '\u{400}'..='\u{52f}' => Some("ru"),
        _ => None,
    }
}

/// Plain letters as TeX prints them.
fn letters(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        if let Some(name) = script(c) {
            // The language's words, with the spaces between them.
            let end = rest
                .find(|c: char| c.is_alphabetic() && script(c) != Some(name))
                .unwrap_or(rest.len());
            let words = rest[..end].trim_end_matches(|c: char| script(c).is_none());
            out.push_str(&format!("\\{name}{{{}}}", signs(words)));
            rest = &rest[words.len()..];
        } else {
            let end = rest.find(|c| script(c).is_some()).unwrap_or(rest.len());
            out.push_str(&signs(&rest[..end]));
            rest = &rest[end..];
        }
    }
    out
}

fn signs(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '^' => out.push_str("\\^{}"),
            '~' => out.push_str("\\~{}"),
            '{' | '}' | '$' | '&' | '#' | '%' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '\u{a0}' => out.push('~'),
            '\u{2009}' => out.push_str("\\,"),
            '\u{ad}' => out.push_str("\\-"),
            // Not a dash, nor a closing quote: two of them.
            '-' | '\'' | '`' if out.ends_with(c) => {
                out.push_str("{}");
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

/// `range` of the play; its line ends are `\\`, each on a line of its own.
fn words(text: &str, range: Range<usize>, speech: bool) -> String {
    let mut out = String::new();
    for p in inline(text, range, speech) {
        match p.kind {
            Inline::Text => out.push_str(&letters(&text[p.span])),
            Inline::Letter => out.push_str(&letters(&text[p.span.start + 1..p.span.end])),
            Inline::Break => out.push_str("\\\\{}%\n"),
            Inline::Aside { inner } => wrap(&mut out, "ic", text, inner),
            Inline::Italic { inner } => wrap(&mut out, "textit", text, inner),
            Inline::Bold { inner } => wrap(&mut out, "textbf", text, inner),
            Inline::Under { inner } => wrap(&mut out, "underline", text, inner),
            Inline::Note { inner } => wrap(&mut out, "dipnot", text, inner),
        }
    }
    out
}

fn wrap(out: &mut String, name: &str, text: &str, inner: Range<usize>) {
    out.push_str(&format!("\\{name}{{{}}}", words(text, inner, false)));
}

/// On one line, for a place that takes no more.
fn one_line(text: &str, range: Range<usize>) -> String {
    words(text, range, false).replace("%\n", "")
}

/// A `[…]` argument that may hold a `]`.
fn optional(s: String) -> String {
    if s.contains([']', '[']) {
        format!("{{{s}}}")
    } else {
        s
    }
}

struct Printer<'a> {
    text: &'a str,
    play: &'a Play,
    /// As the class has them; the same places as `play.people`.
    cast: Cast,
    /// The names people have inside a direction, longest first.
    inside: Vec<(String, usize)>,
    look: &'a Look,
    out: Out,
}

impl Printer<'_> {
    /// The aliases, and the names in directions: "Selin", or the full name
    /// where the play's directions start with it.
    fn people(&mut self) {
        for p in &self.play.people {
            let alias = self.cast.suggest_alias(&p.name);
            self.cast.characters.push(Character {
                alias,
                script: p.name.clone(),
                full: p.full.clone(),
                desc: p.desc.clone(),
                star: p.star,
                kind: match (p.group, p.listed) {
                    (Some(_), _) => cast::Kind::Member,
                    (_, true) => cast::Kind::Cast,
                    _ => cast::Kind::Hidden,
                },
                group: p.group,
                span: p.name_span.clone(),
                alias_span: 0..0,
            });
        }
        let starts: Vec<&str> = self
            .play
            .blocks
            .iter()
            .filter_map(|b| match &b.kind {
                Kind::Action { text, .. } => Some(&self.text[text.clone()]),
                _ => None,
            })
            .collect();
        for (i, p) in self.play.people.iter().enumerate() {
            let short = title_case(&p.name);
            let full = p.full.as_deref().map(plain).filter(|f| {
                *f != short
                    && starts.iter().any(|s| {
                        // At its start, or after the others it starts with.
                        s.match_indices(f.as_str()).any(|(at, _)| {
                            (at == 0 || s[..at].ends_with(", "))
                                && after_name(&s[at..], f).is_some()
                        })
                    })
            });
            self.inside.push((full.unwrap_or(short), i));
        }
        self.inside.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    }

    fn declare(&self, i: usize) -> String {
        let p = &self.play.people[i];
        let c = &self.cast.characters[i];
        let whole = |s: &str| one_line(s, 0..s.len());
        declaration(&cast::Spec {
            alias: c.alias.clone(),
            script: letters(&p.name),
            full: optional(p.full.as_deref().map(whole).unwrap_or_default()),
            desc: optional(p.desc.as_deref().map(whole).unwrap_or_default()),
            star: c.star,
            kind: c.kind,
        })
    }

    fn preamble(&mut self, look: &Look) {
        let mut options = vec![if look.clean { "final" } else { "draft" }];
        if look.without_notes {
            options.push("nonotes");
        }
        self.out.put(
            &format!("\\documentclass[{}]{{tiyatro}}", options.join(",")),
            None,
        );
        for (name, _) in FIELDS {
            let found = self.play.blocks.iter().find_map(|b| match &b.kind {
                Kind::Title { text } if name == "title" => Some((text, b.line)),
                Kind::Field { name: n, text } if *n == name => Some((text, b.line)),
                _ => None,
            });
            if let Some((t, line)) = found {
                // The PDF's own title reads these two, and no `%`.
                let value = if matches!(name, "title" | "author") {
                    one_line(self.text, t.clone()).replace("\\\\{}", "\\\\ ")
                } else {
                    words(self.text, t.clone(), false)
                };
                self.out.put(&format!("\\{name}{{{value}}}"), Some(line));
            }
        }
        for line in settings(look) {
            self.out.put(&line, None);
        }
        let mut group = false;
        for b in &self.play.blocks {
            let line = Some(b.line);
            let member = matches!(b.kind, Kind::Person(i) if self.play.people[i].group.is_some());
            if group && !member {
                self.out.put("}", None);
                group = false;
            }
            match &b.kind {
                Kind::Group(g) => {
                    let name = &self.play.groups[*g];
                    let name = optional(one_line(name, 0..name.len()));
                    self.out.put(&format!("\\karaktergrubu[{name}]{{"), line);
                    group = true;
                }
                Kind::Person(i) => {
                    let tab = if member { "\t" } else { "" };
                    self.out.put(&format!("{tab}{}", self.declare(*i)), line);
                }
                Kind::Others { text } => {
                    let who = one_line(self.text, text.clone());
                    self.out.put(&format!("\\digerkisiler{{{who}}}"), line);
                }
                _ => {}
            }
        }
        if group {
            self.out.put("}", None);
        }
        for (name, i) in self.inside.clone() {
            if name != title_case(&self.play.people[i].name) {
                let alias = &self.cast.characters[i].alias;
                let line = format!("\\setinlinename{{{alias}}}{{{}}}", letters(&name));
                self.out.put(&line, None);
            }
        }
    }

    /// `Selin, Ozan bakışırlar.`: who the direction is about, and the rest.
    fn doers(&self, t: Range<usize>) -> (Vec<usize>, Range<usize>) {
        let mut who = Vec::new();
        let mut at = t.start;
        loop {
            let s = &self.text[at..t.end];
            let Some((i, n)) = self
                .inside
                .iter()
                .find_map(|(name, i)| after_name(s, name).map(|n| (*i, n)))
            else {
                // Nobody, or `Selin, sonra…`: a comma of the sentence's own.
                return (Vec::new(), t);
            };
            who.push(i);
            at += n;
            match self.text[at..t.end].strip_prefix(", ") {
                Some(_) => at += 2,
                None => {
                    let gap = self.text[at..t.end].len() - self.text[at..t.end].trim_start().len();
                    return (who, at + gap..t.end);
                }
            }
        }
    }

    /// `SELİN ile OZAN girerler.` as the class's own words for it.
    fn moves(&self, s: &str) -> Option<String> {
        let (who, verb) = s.strip_suffix('.')?.rsplit_once(' ')?;
        let (name, many) = [
            ("entertext", "girer", false),
            ("enterpluraltext", "girer", true),
            ("exittext", "cikar", false),
            ("exitpluraltext", "cikar", true),
        ]
        .iter()
        .find(|(word, _, _)| self.look.word(word) == verb)
        .map(|(_, name, many)| (*name, *many))?;
        let (first, last) = match who.rsplit_once(&format!(" {} ", self.look.word("andtext"))) {
            Some((f, l)) => (f, Some(l)),
            None => (who, None),
        };
        let aliases = first
            .split(", ")
            .chain(last)
            .map(|n| {
                let i = self.play.people.iter().position(|p| p.name == n)?;
                Some(self.cast.characters[i].alias.as_str())
            })
            .collect::<Option<Vec<_>>>()?;
        (many == (aliases.len() > 1)).then(|| format!("\\{name}{{{}}}", aliases.join(",")))
    }

    fn action(&self, t: Range<usize>, beat: &str) -> String {
        let s = &self.text[t.clone()];
        if s == beat {
            return "\\beat".into();
        }
        if let Some(m) = self.moves(s) {
            return m;
        }
        let (who, rest) = self.doers(t.clone());
        // `\sedo` needs something to say.
        if who.is_empty() || rest.is_empty() {
            return format!("\\action{{{}}}", words(self.text, t, false));
        }
        let mut out = String::new();
        for i in who {
            out.push_str(&format!("\\{}do", self.cast.characters[i].alias));
        }
        format!("{out} {}", guarded(words(self.text, rest, false)))
    }

    fn body(&mut self, look: &Look) {
        let beat = look.word("beattext").to_string();
        self.out.put("\n\\begin{document}\n\n\\maketitle\n", None);
        // The cast stands first, or before what is played: after the preface
        // and words of the book's own, such as whom it is for.
        let before = self.play.blocks.iter().position(|b| match &b.kind {
            Kind::Act { .. }
            | Kind::Scene { .. }
            | Kind::Line { .. }
            | Kind::Action { .. }
            | Kind::Stage { .. } => true,
            Kind::Section { which, .. } => look.cast_first || *which != Section::Preface,
            Kind::Prose { .. } | Kind::Asks { .. } => look.cast_first,
            _ => false,
        });
        let list = if look.cast_runs_on {
            "\\kisiler*\n"
        } else {
            "\\kisiler\n"
        };
        let list = (!look.without_cast).then_some(list);
        for (n, b) in self.play.blocks.iter().enumerate() {
            if before == Some(n)
                && let Some(l) = list
            {
                self.out.put(l, None);
            }
            let line = Some(b.line);
            let s = match &b.kind {
                Kind::Act { title } => head("#perde", None, one_line(self.text, title.clone())),
                Kind::Scene {
                    label,
                    place,
                    prologue,
                } => {
                    let word = if *prologue { "#önsahne" } else { "#sahne" };
                    let label = label.clone().map(|l| one_line(self.text, l));
                    head(word, label, one_line(self.text, place.clone()))
                }
                Kind::Section { which, title } => {
                    let word = match which {
                        Section::Preface => "#önsöz",
                        Section::Notes => "#notlar",
                    };
                    head(word, None, one_line(self.text, title.clone()))
                }
                Kind::Line { who, text } => {
                    let said = guarded(words(self.text, text.clone(), true));
                    let from = self.text[b.span.start..text.start].matches('\n').count();
                    let who = &self.cast.characters[*who].alias;
                    self.out
                        .put(&format!("\\{who} {said}"), Some(b.line + from));
                    continue;
                }
                Kind::Action { text, .. } => self.action(text.clone(), &beat),
                Kind::Stage { text, right } => {
                    let name = if *right { "middir" } else { "stagedir" };
                    format!("\\{name}{{{}}}", words(self.text, text.clone(), false))
                }
                Kind::NewPage => "\\clearpage".into(),
                Kind::Asks { name, text } => {
                    let all = name.start..text.end;
                    // A paragraph of its own, not the speech above going on.
                    format!("\n{}\n", prose(words(self.text, all, false)))
                }
                Kind::Prose { text } => {
                    format!("\n{}\n", prose(words(self.text, text.clone(), false)))
                }
                Kind::Blank => String::new(),
                _ => continue,
            };
            let paragraph = matches!(b.kind, Kind::Prose { .. } | Kind::Asks { .. });
            let line = if paragraph {
                line.map(|l| l.saturating_sub(1))
            } else {
                line
            };
            self.out.put(&s, line);
        }
        if before.is_none()
            && let Some(l) = list
        {
            self.out.put(l, None);
        }
        self.out.put("\\end{document}", None);
    }
}

/// How far `name` goes at the start of `s`, as a word of its own.
fn after_name(s: &str, name: &str) -> Option<usize> {
    s.strip_prefix(name)
        .filter(|rest| rest.starts_with([' ', ',']))
        .map(|rest| s.len() - rest.len())
}

fn head(word: &str, label: Option<String>, title: String) -> String {
    let label = label.map(|l| format!("[{l}]")).unwrap_or_default();
    let title = if title.starts_with('[') {
        format!("{{}}{title}")
    } else {
        title
    };
    format!("{word}{label} {title}").trim_end().to_string()
}

/// After a macro: a `[` or a `*` there would be the macro's.
fn guarded(s: String) -> String {
    if s.starts_with(['[', '*']) {
        format!("{{}}{s}")
    } else {
        s
    }
}

/// A paragraph that isn't read as anything else.
fn prose(s: String) -> String {
    format!("{{}}{s}")
}

fn settings(look: &Look) -> Vec<String> {
    let mut out = Vec::new();
    if look.latin_cast {
        out.push("\\dramatispersonae".to_string());
    }
    if look.contents {
        out.push("\\icindekiler".into());
    }
    if !look.scene_align.is_empty() {
        out.push(format!("\\scenetitleflush[{}]", look.scene_align));
    }
    for (name, value) in [("playfont", &look.font), ("playfontsize", &look.font_size)] {
        if !value.is_empty() {
            out.push(format!("\\{name}{{{value}}}"));
        }
    }
    for (page, parts) in [("coverstyle", &look.cover), ("caststyle", &look.cast)] {
        for (part, l) in parts {
            out.push(format!("\\{page}{{{part}}}{{{}}}", l.line()));
        }
    }
    for (name, word) in &look.words {
        out.push(format!("\\renewcommand{{\\{name}}}{{{}}}", letters(word)));
    }
    out
}

/// The play as TeX, printed as `look` says.
pub fn to_tex(text: &str, look: &Look) -> Tex {
    let play = read(text);
    let mut p = Printer {
        text,
        play: &play,
        cast: Cast::default(),
        inside: Vec::new(),
        look,
        out: Out {
            text: String::new(),
            lines: Vec::new(),
        },
    };
    p.people();
    p.preamble(look);
    p.body(look);
    Tex {
        text: p.out.text,
        lines: p.out.lines,
    }
}
