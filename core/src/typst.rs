//! A play as Typst source, for the PDF the desktop makes of it: the same parts in the same order, in the class's look
//! (`typst/tiyatro.typ`). The play itself stays TeX; what of it is TeX this
//! has no word for is printed as it stands and named in `Made::left`.
//!
//! All of the play's text goes over as Typst strings, never as markup: a
//! play can't run anything here.

use crate::cast::{self, Cast, Row};
use crate::casting::{self, Presence, SCENES_LISTED, Sheet};
use crate::info::{self, Side};
use crate::lang;
use crate::lex::{self, Inline, Kind, Section};
use crate::notes::{self, Notes, Place, Printed};
use crate::outline::roman;
use crate::render::Doc;
use crate::sidecar::Sidecar;
use crate::tex;
use std::ops::Range;
use std::path::Path;
use std::sync::OnceLock;

const LOOK: &str = include_str!("typst/tiyatro.typ");
const BOOK: &str = include_str!("typst/book.typ");
const TABLE: &str = include_str!("typst/table.typ");
/// The class's fonts, the first one installed.
const FONTS: [&str; 4] = [
    "Times New Roman",
    "TeX Gyre Termes",
    "Liberation Serif",
    "DejaVu Serif",
];

/// What a play is read in on the screen, wider and rounder than the Times it
/// is printed in: URW's Century Schoolbook, built into the desktop.
const SCREEN: &str = "C059";

/// The source, and what it couldn't take over.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub source: String,
    /// The commands left as they are: each once, with its first line (from 1).
    pub left: Vec<(String, usize)>,
    /// Where in `source` what a line of the play prints starts.
    lines: Vec<(usize, From)>,
}

/// A line of the play, from 1.
#[derive(Debug, Clone, Copy, PartialEq)]
struct From {
    line: usize,
    /// The contents repeating a heading, not the heading itself.
    again: bool,
}

impl Made {
    /// The line of the play, from 1, behind a byte of the source; nothing for
    /// what the look prints by itself, for names taken from the cast, and for
    /// the contents.
    pub fn line(&self, at: usize) -> Option<usize> {
        let i = self.lines.partition_point(|(from, _)| *from <= at);
        let from = self.lines[i.checked_sub(1)?].1;
        (!from.again).then_some(from.line)
    }
}

/// Stands around a line's number in the code while it is being put together;
/// `strip` takes them out. A string of the play's can't hold one (`quoted`).
const MARK: char = '\u{2}';

fn mark(line: usize, again: bool) -> String {
    format!("{MARK}{}{line}{MARK}", if again { "-" } else { "" })
}

/// The code without its marks, and where each stood.
fn strip(code: &str) -> (String, Vec<(usize, From)>) {
    let mut out = String::with_capacity(code.len());
    let mut lines = Vec::new();
    for (i, part) in code.split(MARK).enumerate() {
        if i % 2 == 0 {
            out.push_str(part);
        } else if let Ok(line) = part.trim_start_matches('-').parse() {
            let again = part.starts_with('-');
            lines.push((out.len(), From { line, again }));
        }
    }
    (out, lines)
}

/// A Typst string.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A string that prints, as content: Typst keeps where content came from,
/// which a bare string loses.
fn printed(s: &str) -> String {
    format!("[#{}]", quoted(s))
}

/// A run of Typst code that prints: strings and calls, one after another.
struct Run {
    code: String,
    /// The text so far ends in a space (or nothing is printed yet): the next
    /// one isn't printed, as in TeX.
    spaced: bool,
    /// After a comment: TeX skips its line end and the next line's indent.
    joined: bool,
    /// The play's line it is at, and whether it only repeats it.
    from: From,
}

impl Run {
    fn new(from: From) -> Run {
        Run {
            code: String::new(),
            spaced: true,
            joined: false,
            from,
        }
    }

    fn print(&mut self, s: &str) {
        self.code.push_str(&mark(self.from.line, self.from.again));
        self.call(&printed(s));
    }

    fn call(&mut self, code: &str) {
        self.code.push_str(code);
        self.code.push(';');
        self.joined = false;
    }

    /// Characters as they are to be printed.
    fn literal(&mut self, s: &str) {
        if !s.is_empty() {
            self.print(s);
            self.spaced = false;
        }
    }

    /// Source text: its spaces and line ends as one space, its groups' braces
    /// gone, quotes as TeX's fonts join them.
    fn text(&mut self, s: &str) {
        let kept = if std::mem::take(&mut self.joined) {
            s.trim_start()
        } else {
            s
        };
        self.from.line += s[..s.len() - kept.len()].matches('\n').count();
        for (i, part) in kept.split_inclusive('\n').enumerate() {
            self.from.line += usize::from(i > 0);
            self.text_of_line(part);
        }
    }

    fn text_of_line(&mut self, s: &str) {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c.is_whitespace() && c != '\u{a0}' {
                if !self.spaced {
                    out.push(' ');
                }
                self.spaced = true;
                continue;
            }
            match c {
                '{' | '}' => continue,
                '`' if chars.next_if_eq(&'`').is_some() => out.push('“'),
                '\'' if chars.next_if_eq(&'\'').is_some() => out.push('”'),
                '`' => out.push('‘'),
                '\'' => out.push('’'),
                '"' => out.push('”'),
                c => out.push(c),
            }
            self.spaced = false;
        }
        if !out.is_empty() {
            self.print(&out);
        }
    }

    fn done(self) -> String {
        format!("{{{}}}", self.code)
    }
}

fn special(s: &str) -> &str {
    match s {
        "~" => "\u{a0}",
        "--" => "–",
        "---" => "—",
        "\\," => "\u{2009}",
        "\\-" => "\u{ad}",
        "\\ " | "\\\n" => " ",
        _ => s.trim_start_matches('\\'),
    }
}

/// A TeX length as Typst's, or nothing for one it can't read.
fn length(s: &str) -> Option<String> {
    let s = s.trim();
    let unit = s.find(|c: char| c.is_ascii_alphabetic())?;
    let (n, unit) = (s[..unit].trim().parse::<f64>().ok()?, s[unit..].trim());
    match unit {
        "cm" | "mm" | "in" | "em" => Some(format!("{n}{unit}")),
        "bp" => Some(format!("{n}pt")),
        "pt" => Some(format!("{n} * tp")),
        "ex" => Some(format!("{n} * ex")),
        _ => None,
    }
}

/// The preamble's commands this reads, and those that ask for nothing here.
pub(crate) const KNOWN: [&str; 30] = [
    "documentclass",
    "title",
    "author",
    "date",
    "editedby",
    "draft",
    "copyrightnotice",
    "address",
    "telephone",
    "email",
    "karakter",
    "sirkarakter",
    "secretcharacter",
    "gizlikarakter",
    "karaktergrubu",
    "chargroup",
    "gkarakter",
    "gcharacter",
    "digerkisiler",
    "othercast",
    "setinlinename",
    "dramatispersonae",
    "icindekiler",
    "playcontents",
    "playfont",
    "playfontsize",
    "scenetitleflush",
    "coverstyle",
    "caststyle",
    "begin",
];

/// The class's words a play can put its own in place of (`\renewcommand`).
pub(crate) const WORDS: [(&str, &str); 19] = [
    ("casttitlename", "KİŞİLER"),
    ("prefacename", "ÖNSÖZ"),
    ("notesname", "REJİSÖRE NOTLAR"),
    ("acttitlename", "Perde"),
    ("scenetitlename", "Sahne"),
    ("prologuename", "Ön Sahne"),
    ("curtainlocalizedtext", "Perde Sonu"),
    ("scriptendlocalizedtext", "Son"),
    ("draftlocalizedtext", "TASLAK"),
    ("editedbylocalizedtext", "Düzenleyen"),
    ("contentslocalizedtext", "İçindekiler"),
    ("latincasttitlename", "Dramatis Personae"),
    ("beattext", "Sus."),
    ("entertext", "girer"),
    ("enterpluraltext", "girerler"),
    ("exittext", "çıkar"),
    ("exitpluraltext", "çıkarlar"),
    ("andtext", "ile"),
    ("actseparator", ": "),
];

struct Writer<'a> {
    text: &'a str,
    doc: &'a Doc,
    left: Vec<(String, usize)>,
    /// The words the play has its own for.
    words: Vec<(String, String)>,
    /// The contents and the PDF's outline have no footnotes.
    bare: bool,
    /// An actor's copy: what it has of the play.
    sheet: Option<&'a Sheet<'a>>,
    /// A copy with notes: them, those beside a line first, and how many of
    /// them have their number in the play so far.
    notes: &'a [Printed<'a>],
    noted: usize,
}

impl Writer<'_> {
    fn leave(&mut self, what: &str, line: usize) {
        if !self.left.iter().any(|(w, _)| w == what) {
            self.left.push((what.to_string(), line));
        }
    }

    fn word(&self, name: &str) -> &str {
        self.words
            .iter()
            .rfind(|(n, _)| n == name)
            .map(|(_, w)| w.as_str())
            .or_else(|| WORDS.iter().find(|(n, _)| *n == name).map(|(_, w)| *w))
            .unwrap_or_default()
    }

    /// Where the next note's number goes in the play, if that is in `to`.
    fn next_note(&self, to: usize) -> Option<usize> {
        let at = self.notes.get(self.noted)?.at?;
        (at < to).then_some(at)
    }

    /// The numbers of the notes up to `to`, where the text stands.
    fn note_marks(&mut self, run: &mut Run, to: usize) {
        let first = self.noted;
        while self.next_note(to).is_some() {
            let n = &self.notes[self.noted];
            if self.noted > first {
                // 1 and 2, not 12.
                run.call("h(2pt)");
            }
            self.noted += 1;
            run.call(&format!(
                "note({}, {}, {}, {})",
                self.noted,
                quoted(n.color),
                quoted(n.who),
                quoted(&n.margin)
            ));
            run.spaced = false;
        }
    }

    /// Text of the play's own, with the notes in it: their numbers, and the
    /// words they are about in their colour.
    fn noted_text(&mut self, run: &mut Run, span: Range<usize>, line: usize) {
        let text = self.text;
        let mut at = span.start;
        let line_at = |at: usize| line + text[span.start..at].matches('\n').count();
        while let Some(next) = self.next_note(span.end) {
            run.text(&text[at..next.max(at)]);
            at = next.max(at);
            let from = self.noted;
            self.note_marks(run, at + 1);
            let lit = self.notes[from..self.noted]
                .iter()
                .find_map(|n| Some((n.color, n.lit.clone()?)));
            if let Some((color, lit)) = lit
                && lit.start == at
                && lit.end <= span.end
            {
                let mut words = self.run(line_at(at));
                words.spaced = run.spaced;
                // Another's note may start inside these.
                while let Some(next) = self.next_note(lit.end) {
                    words.text(&text[at..next.max(at)]);
                    at = next.max(at);
                    self.note_marks(&mut words, at + 1);
                }
                words.text(&text[at..lit.end]);
                run.spaced = words.spaced;
                run.call(&format!("lit({}, {})", quoted(color), words.done()));
                at = lit.end;
            }
            run.from.line = line_at(at);
        }
        run.text(&text[at..span.end]);
    }

    fn run(&self, line: usize) -> Run {
        Run::new(From {
            line,
            again: self.bare,
        })
    }

    /// `range` of `text` (the play, or a value out of it) as code; `line` is
    /// its first line, from 1.
    fn inline(&mut self, text: &str, range: Range<usize>, dialogue: bool, line: usize) -> String {
        let mut run = self.run(line);
        self.inline_to(&mut run, text, range, dialogue, line);
        run.done()
    }

    /// A value out of the play, such as a title.
    fn value(&mut self, s: &str, line: usize) -> String {
        let s = s.trim();
        self.inline(s, 0..s.len(), false, line)
    }

    /// `f(…)` around what `inner` prints, in the run it stands in.
    fn wrap(
        &mut self,
        run: &mut Run,
        f: &str,
        text: &str,
        inner: Range<usize>,
        dialogue: bool,
        line: usize,
    ) {
        let mut in_it = self.run(line);
        in_it.spaced = run.spaced;
        self.inline_to(&mut in_it, text, inner, dialogue, line);
        run.spaced = in_it.spaced;
        run.call(&format!("{f}({})", in_it.done()));
    }

    fn inline_to(
        &mut self,
        run: &mut Run,
        text: &str,
        range: Range<usize>,
        dialogue: bool,
        line: usize,
    ) {
        let mut at = range.start;
        // Not a value out of the play, which has places of its own.
        let own = std::ptr::eq(text, self.text) && !self.bare;
        // Again after a command whose group the pieces don't know as its own.
        'from: while at < range.end {
            for p in lex::inline(text, at..range.end, &self.doc.cast, dialogue) {
                let line = line + text[range.start..p.span.start].matches('\n').count();
                let s = &text[p.span.clone()];
                run.from.line = line;
                if own && !matches!(p.kind, Inline::Text) {
                    // One inside it goes there, if it prints its own words.
                    let to = match &p.kind {
                        Inline::Ic { inner }
                        | Inline::Under { inner }
                        | Inline::Wrap { inner, .. } => inner.start,
                        _ => p.span.end,
                    };
                    self.note_marks(run, to);
                }
                match p.kind {
                    Inline::Text if own => self.noted_text(run, p.span.clone(), line),
                    Inline::Text => run.text(s),
                    Inline::Ref(alias) => {
                        let name = self.doc.cast.inline_name(&alias).unwrap_or(alias);
                        run.text(&name);
                    }
                    Inline::Ic { inner } => {
                        let mut in_it = self.run(line);
                        self.inline_to(&mut in_it, text, inner, dialogue, line);
                        run.call(&format!("paren({})", in_it.done()));
                        run.spaced = false;
                    }
                    Inline::Under { inner } => {
                        self.wrap(run, "underline", text, inner, dialogue, line);
                    }
                    Inline::Wrap { name, inner } => match name.as_str() {
                        "dipnot" | "footnote" => {
                            if !self.bare {
                                let note = self.inline(text, inner, dialogue, line);
                                run.call(&format!("footnote({note})"));
                                run.spaced = false;
                            }
                        }
                        "textbf" => self.wrap(run, "strong", text, inner, dialogue, line),
                        "textit" => self.wrap(run, "it", text, inner, dialogue, line),
                        "emph" => self.wrap(run, "emph", text, inner, dialogue, line),
                        "underline" => self.wrap(run, "underline", text, inner, dialogue, line),
                        "textsc" => self.wrap(run, "smallcaps", text, inner, dialogue, line),
                        "textsuperscript" => self.wrap(run, "super", text, inner, dialogue, line),
                        "textsubscript" => self.wrap(run, "sub", text, inner, dialogue, line),
                        // Another language: the fonts have its letters.
                        _ => self.inline_to(run, text, inner, dialogue, line),
                    },
                    Inline::Special if s.starts_with("\\\\") => {
                        run.call("linebreak()");
                        run.spaced = true;
                    }
                    Inline::Special => run.literal(special(s)),
                    Inline::Raw if s.starts_with('%') => run.joined = true,
                    Inline::Raw => {
                        let name = &s[1..];
                        let around = match name {
                            "textnormal" | "textrm" | "textup" | "mbox" => Some(""),
                            _ => None,
                        };
                        if let Some(f) = around
                            && let Some(g) =
                                tex::group(text, p.span.end).filter(|g| g.span.end <= range.end)
                        {
                            self.wrap(run, f, text, g.inner_span, dialogue, line);
                            at = g.span.end;
                            continue 'from;
                        }
                        // `{\Large …}`: up to the end of the group it is in.
                        let on = match name {
                            "tiny" | "scriptsize" | "footnotesize" | "small" | "large"
                            | "Large" | "LARGE" | "huge" | "Huge" => {
                                Some(format!("sized.with({})", quoted(name)))
                            }
                            "normalsize" => Some("sized.with(\"normal\")".into()),
                            "bfseries" => Some("strong".into()),
                            "itshape" => Some("it".into()),
                            "scshape" => Some("smallcaps".into()),
                            _ => None,
                        };
                        if let Some(f) = on {
                            let end = group_end(text, p.span.end, range.end);
                            self.wrap(run, &f, text, p.span.end..end, dialogue, line);
                            at = end;
                            continue 'from;
                        }
                        match name {
                            "ldots" | "dots" | "textellipsis" => run.literal("…"),
                            "textbackslash" => run.literal("\\"),
                            "copyright" => run.literal("©"),
                            "quad" => run.literal("\u{2003}"),
                            "beat" => {
                                let beat = quoted(self.word("beattext"));
                                run.call(&format!("paren({beat})"));
                                run.spaced = false;
                            }
                            "newline" => {
                                run.call("linebreak()");
                                run.spaced = true;
                            }
                            "noindent" | "par" | "xspace" => {}
                            _ => {
                                self.leave(s, line);
                                run.literal(s);
                            }
                        }
                    }
                }
            }
            break;
        }
    }

    /// `(plain, shown)`: a heading's words without its footnotes, for the
    /// contents, and with them.
    fn both(&mut self, title: &str, line: usize) -> (String, String) {
        self.bare = true;
        let plain = self.value(title, line);
        self.bare = false;
        (plain, self.value(title, line))
    }

    /// What the preamble asks for that this knows nothing of.
    fn preamble(&mut self) {
        let text = self.text;
        let pre = self.doc.parts.preamble.clone();
        let mut done = 0;
        for c in tex::commands(text, pre) {
            if c.span.start < done {
                continue;
            }
            // Its arguments are its own.
            let mut end = tex::star(text, c.span.end).map_or(c.span.end, |s| s.end);
            let mut groups = Vec::new();
            loop {
                if let Some(o) = tex::optional(text, end) {
                    end = o.span.end;
                } else if let Some(g) = tex::group(text, end) {
                    end = g.span.end;
                    groups.push(g.inner);
                } else {
                    break;
                }
            }
            done = end;
            let line = line_of(text, c.span.start);
            if c.name == "renewcommand"
                && let [name, word] = groups[..]
                && let name = name.trim().trim_start_matches('\\')
                && WORDS.iter().any(|(n, _)| *n == name)
            {
                let word = tex::unescape_text(word).replace('~', "\u{a0}");
                self.words.push((name.to_string(), word));
            } else if !KNOWN.contains(&c.name)
                || c.name == "documentclass" && groups.first().is_none_or(|g| g.trim() != "tiyatro")
            {
                let what = match (c.name, groups.first()) {
                    ("documentclass" | "usepackage" | "renewcommand" | "newcommand", Some(g)) => {
                        format!("\\{}{{{}}}", c.name, g.trim())
                    }
                    _ => format!("\\{}", c.name),
                };
                self.leave(&what, line);
            }
        }
    }

    /// Who the play has: `#let people = (…)`.
    fn people(&mut self) -> String {
        let mut out = String::from("#let people = (:");
        let cast = &self.doc.cast;
        if !cast.characters.is_empty() {
            out.pop();
        }
        for c in &cast.characters {
            let line = line_of(self.text, c.span.start);
            let speaker = self.value(&cast::upper_tr(&c.script), line);
            let script = self.value(&c.script, line);
            out.push_str(&format!(
                "\n  {}: (speaker: {speaker}, script: {script}, star: {}),",
                quoted(&c.alias),
                c.star
            ));
        }
        out.push_str(")\n");
        out
    }

    /// A part of the cover or the cast page, in the play's look for it or
    /// the class's: side, size, style, before, after.
    fn part(&mut self, page: &str, part: &str, own: [&str; 5], body: &str) -> String {
        let look = info::part_look(self.text, page, part);
        let pick = |v: &str, own: &str| {
            if v.trim().is_empty() {
                own.to_string()
            } else {
                v.trim().to_string()
            }
        };
        let side = Side::parse(look.align.trim()).map_or(own[0], |s| s.word());
        let size = pick(&look.size, own[1]);
        let style = pick(&look.style, own[2]);
        let mut space = |v: &str, own: &str| {
            if v.trim().is_empty() {
                return own.to_string();
            }
            length(v).unwrap_or_else(|| {
                let what = format!("\\{page}{{{part}}}: {}", v.trim());
                self.leave(&what, 1);
                own.to_string()
            })
        };
        let before = space(&look.before, own[3]);
        let after = space(&look.after, own[4]);
        format!(
            "part({side}, {}, {}, {before}, {after}, {body})",
            quoted(&size),
            quoted(&style)
        )
    }

    fn cover(&mut self) -> String {
        const LINE: [&str; 5] = ["right", "small", "normal", "0pt", "0pt"];
        let text = self.text;
        let get = |name: &str| info::get(text, name).filter(|v| !v.trim().is_empty());
        let at: Vec<(&str, usize)> = tex::commands(text, self.doc.parts.preamble.clone())
            .into_iter()
            .map(|c| (c.name, line_of(text, c.span.start)))
            .collect();
        let line = |name: &str| at.iter().find(|(n, _)| *n == name).map_or(1, |(_, l)| *l);
        let mut parts = Vec::new();
        let title = self.value(&get("title").unwrap_or_default(), line("title"));
        let own = ["center", "Huge", "smallcaps", "0pt", "0.5cm - 2.4pt"];
        parts.push(self.part("coverstyle", "title", own, &title));
        let author = self.value(&get("author").unwrap_or_default(), line("author"));
        let own = ["center", "Large", "normal", "0pt", "0pt"];
        parts.push(self.part("coverstyle", "author", own, &author));
        if let Some(who) = get("editedby") {
            let by = quoted(&format!("{}: ", self.word("editedbylocalizedtext")));
            let body = format!("{{{by}; {}}}", self.value(&who, line("editedby")));
            let own = ["center", "normal", "normal", "0.3cm", "0pt"];
            parts.push(self.part("coverstyle", "editedby", own, &body));
        }
        if let Some(sheet) = self.sheet {
            parts.push(self.whose(sheet));
        }
        let stars: Vec<&cast::Character> = self
            .doc
            .cast
            .characters
            .iter()
            .filter(|c| c.star && matches!(c.kind, cast::Kind::Cast | cast::Kind::Member))
            .collect();
        if !info::is_final(text) {
            // "#0.2"; one with no number says it is a draft.
            let draft = get("draft").unwrap_or_default();
            let word = if info::draft_numbered(&draft) {
                quoted("#")
            } else {
                quoted(&format!("{} ", self.word("draftlocalizedtext")))
            };
            let draft = self.value(&draft, line("draft"));
            let own = ["center", "small", "normal", "0.5cm", "0pt"];
            parts.push(self.part("coverstyle", "draft", own, &format!("{{{word}; {draft}}}")));
        } else if !stars.is_empty() {
            let names: Vec<String> = stars
                .iter()
                .map(|c| self.value(c.display_name(), line_of(text, c.span.start)))
                .collect();
            let body = format!("({},).join(linebreak())", names.join(", "));
            let own = ["center", "Large", "bold", "0pt", "0pt"];
            parts.push("v(1fr)".into());
            parts.push(self.part("coverstyle", "starred", own, &body));
        }
        parts.push("v(1fr)".into());
        for (field, name) in [
            ("copyrightnotice", "copyright"),
            ("address", "address"),
            ("telephone", "telephone"),
            ("email", "email"),
        ] {
            if let Some(v) = get(field) {
                let mut body = self.value(&v, line(field));
                if name == "copyright" {
                    body = format!("{{\"© \"; {body}}}");
                }
                parts.push(self.part("coverstyle", name, LINE, &body));
            }
        }
        format!("#cover(\n  {},\n)\n", parts.join(",\n  "))
    }

    /// On an actor's copy's cover: whose it is, their scenes with pages, and
    /// how much they say.
    fn whose(&mut self, sheet: &Sheet) -> String {
        let doc = self.doc;
        let page = quoted(lang::l("s.", "p."));
        let mut scenes = String::new();
        for &s in &sheet.scenes {
            let scene = &doc.outline.scenes[s];
            let line = doc.blocks[doc.body.start + scene.block].line + 1;
            let place = self.value(&scene.place, line);
            scenes.push_str(&format!(
                "({}, {place}, {}),",
                quoted(&casting::scene_name(doc, s)),
                quoted(&format!("scene-{s}"))
            ));
        }
        let who: String = sheet
            .copy
            .aliases
            .iter()
            .filter(|a| doc.cast.get(a).is_some())
            .map(|a| format!("{},", quoted(a)))
            .collect();
        format!(
            "whose({}, ({who}), {}, {}, {page}, ({scenes}), {})",
            quoted(&sheet.copy.actor),
            quoted(sheet.what.unwrap_or_default()),
            sheet.scenes.len() <= SCENES_LISTED,
            quoted(&sheet.said)
        )
    }

    /// The notes at the end, on pages of their own, each with its line's
    /// number, scene and page, and what was answered.
    fn list_of_notes(&self) -> String {
        if self.notes.is_empty() {
            return String::new();
        }
        let last = notes::last_line(self.doc);
        let page = lang::l("s.", "p.");
        let said = |s: &str| {
            let mut out = String::from("{");
            for (part, line) in notes::line_refs(s, last) {
                out.push_str(&quoted(part));
                out.push(';');
                if let Some(n) = line {
                    let page = quoted(&format!("\u{a0}({page}\u{a0}"));
                    out.push_str(&format!("{page}; page-of(\"line-{n}\"); \")\";"));
                }
            }
            out + "}"
        };
        let mut items = String::new();
        for (k, n) in self.notes.iter().enumerate() {
            let place = match &n.place {
                Place::Line {
                    number,
                    scene,
                    heading,
                } => {
                    let line = number.map_or(String::new(), |n| {
                        format!("{}\u{a0}{n} · ", lang::l("Replik", "Line"))
                    });
                    let scene = scene.as_deref().map(tex::unescape_text);
                    let before = match scene {
                        Some(s) if *heading => {
                            format!("{}: {s} · {line}", lang::l("Sahne başı", "Scene heading"))
                        }
                        Some(s) => format!("{line}{s} · "),
                        None => line,
                    };
                    let before = quoted(&format!("{before}{page}\u{a0}"));
                    format!("{{{before}; page-of(\"note-{}\")}}", k + 1)
                }
                Place::Else(s) => quoted(s),
            };
            let answers: String = n
                .replies
                .iter()
                .map(|(c, who, s)| format!("({}, {}, {}),", quoted(c), quoted(who), said(s)))
                .collect();
            items.push_str(&format!(
                "\n  ({}, {}, {}, {place}, {}, ({answers})),",
                quoted(n.color),
                k + 1,
                quoted(n.who),
                said(n.text)
            ));
        }
        let title = quoted(lang::l("Notlar", "Notes"));
        format!("#notes-list({title}, ({items}))\n")
    }

    /// Whether this line or direction is the actor's own, or none of theirs;
    /// what isn't said stays as it is.
    fn whose_block(&self, b: usize) -> &'static str {
        let Some(sheet) = self.sheet else { return "" };
        let theirs = |a: &String| sheet.copy.aliases.contains(a);
        match &self.doc.blocks[b].kind {
            Kind::Line { alias, .. } if theirs(alias) => "own",
            _ if sheet.marks.contains(&b) => "own",
            Kind::Do { aliases, .. } if aliases.iter().any(theirs) => "",
            Kind::Line { .. }
            | Kind::Do { .. }
            | Kind::Action { .. }
            | Kind::Stage { .. }
            | Kind::Move { .. } => "faint",
            _ => "",
        }
    }

    /// The cast page's `names` or `stars`, or its descriptions: only their
    /// size and style, as they stand in a table.
    fn cast_look(&self, part: &str, size: &str, style: &str, body: &str) -> String {
        let look = info::part_look(self.text, "caststyle", part);
        let pick = |v: &str, own: &str| quoted(if v.trim().is_empty() { own } else { v.trim() });
        format!(
            "sized({}, styled({}, {body}))",
            pick(&look.size, size),
            pick(&look.style, style)
        )
    }

    fn cast_page(&mut self, own_page: bool) -> String {
        let cast: &Cast = &self.doc.cast;
        let latin = info::latin_cast(self.text);
        let title = quoted(self.word(if latin {
            "latincasttitlename"
        } else {
            "casttitlename"
        }));
        let own = ["center", "Large", "smallcaps", "0pt", "1cm + 4.4pt"];
        let title = self.part("caststyle", "title", own, &title);
        let full = |w: &mut Self, c: &cast::Character| {
            let name = w.value(c.display_name(), line_of(w.text, c.span.start));
            if c.star {
                w.cast_look("stars", "large", "boldsmallcaps", &name)
            } else {
                w.cast_look("names", "normal", "smallcaps", &name)
            }
        };
        let mut rows = String::new();
        for row in cast.rows() {
            let (names, desc, line, group) = match row {
                Row::Character(i) if cast.characters[i].kind == cast::Kind::Cast => {
                    let c = &cast.characters[i];
                    let line = line_of(self.text, c.span.start);
                    (
                        vec![full(self, c)],
                        c.desc.clone().unwrap_or_default(),
                        line,
                        false,
                    )
                }
                Row::Character(_) => continue,
                Row::Group(g) => {
                    let g = &cast.groups[g];
                    let names = g
                        .members
                        .iter()
                        .map(|&m| full(self, &cast.characters[m]))
                        .collect();
                    let line = line_of(self.text, g.span.start);
                    (names, g.desc.clone(), line, true)
                }
            };
            let desc = self.value(&desc, line);
            let desc = self.cast_look("descriptions", "normal", "normal", &desc);
            rows.push_str(&format!(
                "\n  (names: ({}), desc: {desc}, group: {group}),",
                names.iter().map(|n| format!("{n},")).collect::<String>()
            ));
        }
        let others = cast::others(self.text);
        let others = if others.trim().is_empty() {
            "none".to_string()
        } else {
            let body = self.value(&others, 1);
            let own = ["left", "normal", "normal", "1cm", "0pt"];
            self.part("caststyle", "others", own, &body)
        };
        format!("#kisiler({own_page}, {title}, ({rows}), {others})\n")
    }

    /// A line of dialogue: its source lines are lines in print too.
    fn said(&mut self, b: usize, said: Range<usize>) -> String {
        let text = self.text;
        let block = &self.doc.blocks[b];
        let mut run = self.run(line_of(text, said.start));
        let mut from = said.start;
        for at in lex::line_breaks(text, block)
            .into_iter()
            .filter(|at| said.contains(at))
        {
            self.inline_to(&mut run, text, from..at, true, line_of(text, from));
            run.call("linebreak()");
            run.spaced = true;
            from = at;
        }
        let end = from + text[from..said.end].trim_end().len();
        self.inline_to(&mut run, text, from..end, true, line_of(text, from));
        run.done()
    }

    /// The text of a direction.
    fn told(&mut self, t: Range<usize>, dialogue: bool) -> String {
        let text = self.text;
        let end = t.start + text[t.clone()].trim_end().len();
        self.inline(text, t.start..end, dialogue, line_of(text, t.start))
    }

    /// A block that isn't a play's own: one of the class's or TeX's commands
    /// alone on its line. Nothing if it is prose.
    fn command(&mut self, t: &str) -> Option<String> {
        let space = |s: &str| Some(format!("#v({s})\n"));
        Some(match t {
            "\\maketitle" => {
                let mut out = self.cover();
                if info::contents_page(self.text) {
                    let title = quoted(self.word("contentslocalizedtext"));
                    out.push_str(&format!("#contents({title})\n"));
                }
                out
            }
            "\\kisiler" => self.cast_page(true),
            "\\kisiler*" => self.cast_page(false),
            "\\tableofcontents" => {
                let title = quoted(self.word("contentslocalizedtext"));
                format!("#pagebreak(weak: true)\n#contents({title})\n")
            }
            "\\clearpage" | "\\newpage" | "\\pagebreak" | "\\cleardoublepage" => {
                "#pagebreak(weak: true)\n".into()
            }
            "\\noindent" | "\\par" => String::new(),
            "\\bigskip" => space("12 * tp")?,
            "\\medskip" => space("6 * tp")?,
            "\\smallskip" => space("3 * tp")?,
            _ => {
                let rest = t.strip_prefix("\\vspace")?;
                let rest = rest.strip_prefix('*').unwrap_or(rest);
                space(&length(rest.strip_prefix('{')?.strip_suffix('}')?)?)?
            }
        })
    }

    fn body(&mut self) -> String {
        let (text, doc) = (self.text, self.doc);
        let side = doc.scene_align.word();
        // A copy with notes names lines by their numbers.
        let is_final = info::is_final(text) && self.notes.is_empty();
        let without_notes = info::has_option(text, "nonotes");
        let mut out = String::new();
        // Prose: its source lines are one paragraph, up to a blank line.
        let mut prose = self.run(1);
        // The director's notes, left out of this copy.
        let mut hiding = false;
        let (mut acts, mut sections) = (0, 0);
        let end = |prose: &mut Run, out: &mut String| {
            let run = std::mem::replace(prose, Run::new(prose.from));
            if !run.code.is_empty() {
                out.push_str(&format!("#par({})\n", run.done()));
            }
        };
        for b in doc.body.clone() {
            let block = &doc.blocks[b];
            let line = block.line + 1;
            let number = doc.outline.numbers[b - doc.body.start]
                .filter(|_| !is_final)
                .map_or("none".to_string(), |n| n.to_string());
            let heading = matches!(
                block.kind,
                Kind::Act { .. } | Kind::Scene { .. } | Kind::Section { .. }
            );
            let own = text[block.span.clone()].trim();
            if heading || own.starts_with("\\kisiler") {
                hiding = false;
            }
            if hiding {
                // Its notes are in the list.
                self.noted += self.notes[self.noted..]
                    .iter()
                    .take_while(|n| n.at.is_some_and(|at| at < block.span.end))
                    .count();
                continue;
            }
            if self.sheet.is_some_and(|s| s.is_cut(block.span.start)) {
                continue;
            }
            let from = out.len();
            if !matches!(
                block.kind,
                Kind::Other | Kind::Unknown { .. } | Kind::Comment
            ) {
                end(&mut prose, &mut out);
                out.push_str(&mark(line, false));
            }
            match &block.kind {
                Kind::Line { alias, text: t } => {
                    let said = match self.sheet.and_then(|s| s.gaps.get(&b)) {
                        Some((head, lines)) => format!("room({}, {lines})", quoted(head)),
                        None => self.said(b, t.clone()),
                    };
                    out.push_str(&format!("#speak({}, {number}, {said})\n", quoted(alias)));
                }
                Kind::Do { aliases, text: t } => {
                    let who: Vec<String> = aliases
                        .iter()
                        .map(|a| doc.cast.inline_name(a).unwrap_or_else(|| a.clone()))
                        .collect();
                    let mut run = self.run(line);
                    run.text(&format!("{} ", who.join(", ")));
                    let told = self.told(t.clone(), true);
                    out.push_str(&format!("#direction({number}, {{{}{told}}})\n", run.code));
                }
                Kind::Action { text: t } => {
                    let told = self.told(t.clone(), false);
                    out.push_str(&format!("#direction({number}, {told})\n"));
                }
                Kind::Stage { text: t, right } => {
                    let told = self.told(t.clone(), false);
                    let f = if *right { "middir" } else { "stagedir" };
                    out.push_str(&format!("#{f}({number}, {told})\n"));
                }
                Kind::Move { enter, aliases } => {
                    let many = aliases.len() > 1;
                    let verb = self.word(match (enter, many) {
                        (true, false) => "entertext",
                        (true, true) => "enterpluraltext",
                        (false, false) => "exittext",
                        (false, true) => "exitpluraltext",
                    });
                    let verb = printed(&format!(" {verb}."));
                    let and = quoted(&format!(" {} ", self.word("andtext")));
                    let who: Vec<String> = aliases
                        .iter()
                        .filter(|a| doc.cast.get(a).is_some())
                        .map(|a| format!("cast-names(({},))", quoted(a)))
                        .collect();
                    if !who.is_empty() {
                        out.push_str(&format!(
                            "#direction({number}, {{({},).join(\", \", last: {and}); {verb}}})\n",
                            who.join(", ")
                        ));
                    }
                }
                Kind::Beat => {
                    out.push_str(&format!("#beat({})\n", printed(self.word("beattext"))));
                }
                Kind::Act { title, .. } => {
                    if acts > 0 {
                        let word = printed(self.word("curtainlocalizedtext"));
                        out.push_str(&format!("#curtain({word})\n"));
                    }
                    acts += 1;
                    let head = format!("{} {}", self.word("acttitlename"), roman(acts));
                    let again = mark(line, true);
                    let itself = mark(line, false);
                    if title.trim().is_empty() {
                        let head = printed(&head);
                        out.push_str(&format!("#perde({again}{head}, {itself}{head}, none)\n"));
                    } else {
                        let head = format!("{head}{}", self.word("actseparator"));
                        let (head, over) = (printed(&head), printed(head.trim_end()));
                        let (plain, shown) = self.both(title, line);
                        out.push_str(&format!(
                            "#perde({{{again}{head}; {plain}}}, {itself}{over}, {shown})\n"
                        ));
                    }
                }
                Kind::Scene { place, .. } => {
                    let Some(s) = doc.scene_of(b) else {
                        continue;
                    };
                    let scene = &doc.outline.scenes[s];
                    let head = if scene.prologue {
                        self.word("prologuename").to_string()
                    } else {
                        format!("{} {}", self.word("scenetitlename"), scene.label)
                    };
                    let (again, head) = self.both(&head, line);
                    let (plain, shown) = if place.trim().is_empty() {
                        (again, head)
                    } else {
                        let (plain, shown) = self.both(place, line);
                        (
                            format!("{{{again}; [#\" – \"]; {plain}}}"),
                            format!("{{{head}; [#\" – \"]; {shown}}}"),
                        )
                    };
                    let who: String = scene
                        .cast
                        .iter()
                        .filter(|a| doc.cast.get(a).is_some())
                        .map(|a| format!("{},", quoted(a)))
                        .collect();
                    let shown = if self.sheet.is_some() {
                        format!("{{spot(\"scene-{s}\"); {shown}}}")
                    } else {
                        shown
                    };
                    out.push_str(&format!("#sahne({side}, {plain}, {shown}, ({who}))\n"));
                }
                Kind::Section { which, title, .. } => {
                    if *which == Section::Notes && without_notes {
                        hiding = true;
                        continue;
                    }
                    sections += 1;
                    let (plain, shown) = if title.trim().is_empty() {
                        let word = printed(self.word(match which {
                            Section::Preface => "prefacename",
                            Section::Notes => "notesname",
                        }));
                        (
                            format!("{}{word}", mark(line, true)),
                            format!("{}{word}", mark(line, false)),
                        )
                    } else {
                        self.both(title, line)
                    };
                    out.push_str(&format!("#section({}, {plain}, {shown})\n", sections == 1));
                }
                Kind::Other | Kind::Unknown { .. } => {
                    if let Some(code) = self.command(own) {
                        end(&mut prose, &mut out);
                        out.push_str(&code);
                    } else {
                        self.inline_to(&mut prose, text, block.span.clone(), false, line);
                        // The line's end is a space.
                        prose.text(" ");
                    }
                }
                Kind::Comment | Kind::Blank => {}
            }
            let whose = self.whose_block(b);
            if !whose.is_empty()
                && let Some(at) = out[from..].find('#')
            {
                out.replace_range(from + at..from + at + 1, &format!("#{whose}("));
                out.truncate(out.trim_end().len());
                out.push_str(")\n");
            }
        }
        end(&mut prose, &mut out);
        for word in ["curtainlocalizedtext", "scriptendlocalizedtext"] {
            out.push_str(&format!("#curtain({})\n", printed(self.word(word))));
        }
        out + &self.list_of_notes()
    }
}

/// Where the group that holds `from` closes, or `to` if none does before it.
pub(crate) fn group_end(text: &str, from: usize, to: usize) -> usize {
    let mut depth = 0;
    for (i, c) in text[from..to].char_indices() {
        match c {
            '{' if !tex::is_escaped(text, from + i) => depth += 1,
            '}' if !tex::is_escaped(text, from + i) && depth == 0 => return from + i,
            '}' if !tex::is_escaped(text, from + i) => depth -= 1,
            _ => {}
        }
    }
    to
}

/// The line `at` is on, from 1.
fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// The play as Typst source, as it is printed.
pub fn source(text: &str) -> Made {
    set_in(text, &Doc::new(text), As::default())
}

/// The play as it is read on the screen; none for a play with a font of its
/// own, which is read as it is printed.
pub fn preview(text: &str) -> Option<Made> {
    let how = As {
        font: Some(SCREEN),
        ..As::default()
    };
    info::play_font(text)
        .is_empty()
        .then(|| set_in(text, &Doc::new(text), how))
}

/// An actor's copy of the play, as `casting::copy_tex` has it.
pub fn copy(
    text: &str,
    doc: &Doc,
    stage: &crate::stage::Stage,
    table: &[Vec<Presence>],
    wpm: u32,
    copy: &casting::ActorCopy,
) -> Made {
    let sheet = casting::sheet(text, doc, stage, table, wpm, copy);
    let how = As {
        sheet: Some(&sheet),
        ..As::default()
    };
    set_in(text, doc, how)
}

/// The play with its notes in the margin, as `notes::copy_tex` has it.
pub fn with_notes(text: &str, doc: &Doc, notes: &Notes, done: bool) -> Made {
    let notes = notes::printed(text, doc, notes, done);
    let how = As {
        notes: &notes,
        ..As::default()
    };
    set_in(text, doc, how)
}

/// Plays in one document, each given its title there: a cover, the contents,
/// the plays, their pages numbered through.
pub fn book(title: &str, author: &str, parts: &[(&str, &str)], lang: lang::Lang) -> Made {
    let fonts: String = FONTS.map(|f| format!("{},", quoted(f))).concat();
    let names: String = parts
        .iter()
        .map(|(name, _)| format!("{},", quoted(name)))
        .collect();
    let contents = match lang {
        lang::Lang::Tr => "İçindekiler",
        lang::Lang::En => "Contents",
    };
    let mut source = format!(
        "{BOOK}\n#front(({fonts}), {}, {}, {}, ({names}))\n",
        quoted(title),
        quoted(author),
        quoted(contents)
    );
    let mut left = Vec::new();
    for (i, &(name, text)) in parts.iter().enumerate() {
        let how = As {
            part: Some((i, name)),
            ..As::default()
        };
        let made = set_in(text, &Doc::new(text), how);
        // The look is in each part's own brackets: a play's words and size
        // are its own.
        source.push_str(&format!("#[\n{}]\n", made.source));
        left.extend(made.left);
    }
    Made {
        source,
        left,
        lines: Vec::new(),
    }
}

/// Who is on in which scene, as `casting::table_tex` has it.
pub fn table(doc: &Doc, text: &str, side: &Sidecar, table: &[Vec<Presence>]) -> Made {
    let plain = |s: &str| quoted(tex::unescape_text(s).trim());
    let people = &doc.cast.characters;
    let size = match people.len() {
        0..=10 => 10.0,
        11..=16 => 8.0,
        _ => 6.0,
    };
    let casting = side.current().map(|c| c.name.trim()).unwrap_or_default();
    let mut what = lang::l("sahne/rol tablosu", "scenes and roles").to_string();
    if !casting.is_empty() {
        what.push_str(&lang::f(" · {} dağıtımı", " · casting {}", &[&casting]));
    }
    let heads: String = people
        .iter()
        .map(|c| {
            let actor = side.actor(&c.alias).unwrap_or_default();
            format!("({}, {}),", plain(&c.script), quoted(actor))
        })
        .collect();
    let mut act = None;
    let mut rows = String::new();
    for (s, row) in table.iter().enumerate() {
        let scene = &doc.outline.scenes[s];
        let first = s > 0 && scene.act != act;
        act = scene.act;
        let on: String = row
            .iter()
            .map(|p| match p {
                Presence::Absent => "0,",
                Presence::On => "1,",
                Presence::Speaks => "2,",
            })
            .collect();
        rows.push_str(&format!(
            "\n  ({first}, {}, {}, ({on})),",
            quoted(&casting::scene_name(doc, s)),
            plain(&scene.place)
        ));
    }
    let fonts: String = FONTS.map(|f| format!("{},", quoted(f))).concat();
    let source = format!(
        "{TABLE}\n#roles(({fonts}), {size}pt, {}, {}, ({}, {}), ({}, {}), ({heads}), ({rows}))\n",
        plain(&doc.title(text).unwrap_or_default()),
        quoted(&what),
        quoted(lang::l("konuşur", "speaks")),
        quoted(lang::l("sahnede", "on stage")),
        quoted(lang::l("Sahne", "Scene")),
        quoted(lang::l("Yer", "Place")),
    );
    Made {
        source,
        left: Vec::new(),
        lines: Vec::new(),
    }
}

/// What a play is set as, when it isn't the play itself.
#[derive(Default)]
struct As<'a> {
    /// Before the class's own fonts.
    font: Option<&'a str>,
    sheet: Option<&'a Sheet<'a>>,
    notes: &'a [Printed<'a>],
    /// A part of a book: which, from 0, and its title there.
    part: Option<(usize, &'a str)>,
}

fn set_in(text: &str, doc: &Doc, how: As) -> Made {
    let mut w = Writer {
        text,
        doc,
        left: Vec::new(),
        words: Vec::new(),
        bare: false,
        sheet: how.sheet,
        notes: how.notes,
        noted: 0,
    };
    w.preamble();
    let size = info::play_font_size(text)
        .parse::<f64>()
        .ok()
        .filter(|s| (1.0..=200.0).contains(s))
        .unwrap_or(12.0);
    let own = info::play_font(text);
    let fonts: String = std::iter::once(own.as_str())
        .filter(|f| !f.is_empty())
        .chain(how.font)
        .chain(FONTS)
        .map(|f| format!("{},", quoted(f)))
        .collect();
    let plain = |name: &str| {
        let v = tex::unescape_text(&info::get(text, name).unwrap_or_default());
        quoted(v.replace("\\\\", " ").trim())
    };
    // A name is where it is said, not where the cast has it.
    let (people, _) = strip(&w.people());
    let (body, mut lines) = strip(&w.body());
    let mine: String = how
        .sheet
        .iter()
        .flat_map(|s| &s.copy.aliases)
        .map(|a| format!("{},", quoted(a)))
        .collect();
    let mut source = format!(
        "#let draft = {}\n#let body-size = {size}\n#let mine = ({mine})\n#let noted = {}\n#let part-of = {}\n{people}{LOOK}\n\
         #show: play.with(title: {}, author: {}, fonts: ({fonts}), lang: {})\n",
        !info::is_final(text),
        !how.notes.is_empty(),
        how.part.map_or("none".into(), |(i, name)| format!(
            "({i}, {})",
            quoted(name)
        )),
        plain("title"),
        plain("author"),
        quoted(if lang::of_text(text) == lang::Lang::En {
            "en"
        } else {
            "tr"
        }),
    );
    for (at, _) in &mut lines {
        *at += source.len();
    }
    source.push_str(&body);
    Made {
        source,
        left: w.left,
        lines,
    }
}

/// Sets a source as a PDF. The desktop has Typst built in and says so here as
/// it starts (`set_by`); the server and the browser have none.
pub type Setter = fn(&Made) -> Result<Vec<u8>, String>;
static SETTER: OnceLock<Setter> = OnceLock::new();

pub fn set_by(setter: Setter) {
    let _ = SETTER.set(setter);
}

/// A document made from `play` (an actor's copy, the scene table) set by
/// Typst at `out`. Nothing when it is XeLaTeX's to make: no Typst here, or
/// something in it that only TeX reads and a XeLaTeX to read it.
pub fn aside(play: &Path, made: impl FnOnce() -> Made, out: &Path) -> Option<Result<(), String>> {
    let setter = SETTER.get()?;
    let made = made();
    let tex = crate::build::has_tex();
    if tex && (!made.left.is_empty() || play.with_file_name("tiyatro.cls").exists()) {
        return None;
    }
    match setter(&made) {
        Err(_) if tex => None,
        Err(e) => Some(Err(e)),
        Ok(pdf) => Some(save(out, &pdf).map_err(|e| format!("{e:#}"))),
    }
}

fn save(out: &Path, pdf: &[u8]) -> anyhow::Result<()> {
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    crate::file::write_atomic_bytes(out, pdf)
}

/// What was left as it is, in a line for the person; nothing if nothing was.
pub fn said(left: &[(String, usize)]) -> String {
    const SHOWN: usize = 4;
    if left.is_empty() {
        return String::new();
    }
    let mut names: Vec<String> = left
        .iter()
        .take(SHOWN)
        .map(|(what, line)| lang::f("{} ({}. satır)", "{} (line {})", &[what, line]))
        .collect();
    if left.len() > SHOWN {
        names.push(lang::f("{} tane daha", "{} more", &[&(left.len() - SHOWN)]));
    }
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    fn small(body: &str) -> Made {
        source(&format!(
            "\\documentclass[final]{{tiyatro}}\n\\title{{Kar}}\n\\karakter[Bir kız]{{SELİN}}{{se}}\n\
             \\karakter[Usta]{{OZAN}}{{oz}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n"
        ))
    }

    /// The play's own part of the source, after the look.
    fn body(m: &Made) -> String {
        let b = m.source.split("#show: play.with").nth(1).unwrap();
        b.replace("[#\"", "\"").replace("\"]", "\"")
    }

    #[test]
    fn what_is_printed_knows_its_line() {
        let text = "\\documentclass{tiyatro}\n\\title{Kar}\n\\karakter{SELİN}{se}\n\\begin{document}\n\\maketitle\n#önsöz\nBir\niki\n\n#perde Buz\n#sahne Yer\n\\se Üç\ndört \\textbf{beş}\n\\beat\n\\end{document}\n";
        let m = source(text);
        let all = |s: &str| {
            m.source
                .match_indices(&format!("[#\"{s}\"]"))
                .map(|(i, _)| m.line(i + 2))
                .collect::<Vec<_>>()
        };
        assert_eq!(all("Kar"), [Some(2)]);
        assert_eq!(all("SELİN")[0], None);
        assert_eq!(all("ÖNSÖZ"), [None, Some(6)]);
        assert_eq!(all("Bir"), [Some(7)]);
        assert_eq!(all("iki"), [Some(8)]);
        assert_eq!(all("Buz"), [None, Some(10)]);
        assert_eq!(all("Sahne 1"), [None, Some(11)]);
        assert_eq!(all("Üç"), [Some(12)]);
        assert_eq!(all("dört "), [Some(13)]);
        assert_eq!(all("beş"), [Some(13)]);
        assert_eq!(all("Sus."), [Some(14)]);
        assert!(!m.source.contains(MARK));
    }

    #[test]
    fn another_class_is_named() {
        let m = source("\\documentclass{article}\n\\begin{document}\nBir.\n\\end{document}\n");
        assert_eq!(m.left[0].0, "\\documentclass{article}");
    }

    #[test]
    fn the_example_goes_over_whole() {
        let m = source(PLAY);
        assert_eq!(m.left, []);
        let b = body(&m);
        assert!(b.contains(r#"#speak("oz", 4, {"Durdu kızım. ";paren({"elini taşa koyar";});" Soğuk her şeyi durdurur.";})"#), "{b}");
        assert!(b.contains(r#"underline({"Hiç";})"#));
        assert!(b.contains(r#"("se","oz","ih",)"#));
        assert!(b.contains(r#"#sahne(center, {"Sahne 2.1";}"#));
        assert!(b.contains("#kisiler(true,"));
        assert!(b.contains("\"#\";\"3 numaralı\";"), "{b}");
    }

    #[test]
    fn a_play_cant_write_typst() {
        let m = small("\\se #sys \"tırnak\" $x$ [a] \\textbackslash read(\"/etc/passwd\")");
        let b = body(&m);
        assert!(b.contains(r#"#sys ”tırnak” $x$ [a] "#), "{b}");
        assert!(b.contains(r#""\\""#));
        assert!(b.contains("read(”/etc/passwd”)"));
    }

    #[test]
    fn what_isnt_known_is_named_and_printed() {
        let m = small("\\se Bir \\rotatebox{90}{söz}.\n\n\\begin{center}\nOrta\n\\end{center}");
        let names: Vec<&str> = m.left.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(names, ["\\rotatebox", "\\begin", "\\end"]);
        assert_eq!(m.left[0].1, 6);
        assert!(body(&m).contains(r#""\\rotatebox""#));
    }

    #[test]
    fn packages_are_named_and_words_replaced() {
        let text = PLAY.replacen(
            "\\begin{document}",
            "\\usepackage{tikz}\n\\renewcommand{\\acttitlename}{Act}\n\\begin{document}",
            1,
        );
        let m = source(&text);
        assert_eq!(m.left.len(), 1);
        assert_eq!(m.left[0].0, "\\usepackage{tikz}");
        assert!(m.source.contains("\"Act I: \""));
    }

    #[test]
    fn formatting_footnotes_and_line_ends() {
        let m = small(
            "#sahne Yer\\dipnot{Not.}\n\n\\se \\textsc{Küçük} \\textbf{kalın}% yorum\n  devam\nikinci satır ``söz''",
        );
        let b = body(&m);
        assert!(b.contains(r#"smallcaps({"Küçük";});" ";strong({"kalın";});"devam";linebreak();"ikinci satır “söz”";"#), "{b}");
        // Once on the page, not in the contents.
        assert_eq!(b.matches("footnote(").count(), 1);
        assert!(m.left.is_empty());
    }

    #[test]
    fn a_size_lasts_to_the_end_of_its_group() {
        let m = small("\\se Bir {\\Large iki \\textbf{üç}} dört.");
        let b = body(&m);
        assert!(
            b.contains(r#"sized.with("Large")({"iki ";strong({"üç";});});" dört.";"#),
            "{b}"
        );
        assert!(m.left.is_empty());
    }

    /// "#0.1" on the cover, as the class has it; a word without a number.
    #[test]
    fn the_cover_calls_a_draft_by_its_number() {
        assert!(source(PLAY).source.contains("{\"#\"; "));
        let named = PLAY.replacen("\\draft{0.1}", "\\draft{ilk}", 1);
        let made = source(&named).source;
        assert!(made.contains("{\"TASLAK \"; ") && !made.contains("{\"#\"; "));
    }

    #[test]
    fn notes_can_be_left_out() {
        let text = PLAY.replacen("[draft]", "[final,nonotes]", 1);
        let m = source(&text);
        assert!(!m.source.contains("Değirmen taşı sahnede"));
        assert!(m.source.contains("Kar Yağarken"));
        // A clean copy has no line numbers.
        assert!(m.source.contains(r#"#speak("se", none,"#));
    }

    #[test]
    fn an_actors_copy_and_one_with_notes() {
        let play = "\\documentclass{tiyatro}\n\\karakter{SELİN}{se}\n\\karakter{OZAN}{oz}\n\\begin{document}\n\\maketitle\n#perde\n#sahne Ev\n\\girer{se,oz}\n\\se Kar \\ic{usulca} yağıyor.\n\\oz Yağsın.\n#sahne Meydan\n\\oz Kimse yok.\n\\end{document}\n";
        let doc = Doc::new(play);
        let stage = crate::stage::read(play, &doc, &[]);
        let table = casting::table(play, &doc, &stage);
        let mut its = casting::ActorCopy {
            actor: "Deniz \"Ak\"".into(),
            aliases: vec!["se".into()],
            kind: casting::CopyKind::Rehearsal,
        };
        let made = copy(play, &doc, &stage, &table, 130, &its);
        assert_eq!(made.left, []);
        let b = body(&made);
        assert!(b.contains("#own(direction(1, "), "{b}");
        assert!(b.contains("#own(speak(\"se\", 2, "), "{b}");
        assert!(b.contains("#faint(speak(\"oz\", 3, room(\"\", 2)))"), "{b}");
        assert!(b.contains("Meydan") && !b.contains("Kimse yok"), "{b}");
        assert!(
            b.contains("whose(\"Deniz \\\"Ak\\\"\", (\"se\",), \"Prova"),
            "{b}"
        );
        its.kind = casting::CopyKind::Full;
        assert!(body(&copy(play, &doc, &stage, &table, 130, &its)).contains("Yağsın"));

        // On a word, inside an aside, and two on one place.
        let md = "- [ ] 9 · **Ece** · “yağıyor” güzel, R3 de\n  - **Can**: Evet #1\n- [ ] 9 · **Can** · “usulca” mı?\n- [ ] 10 · **Can** · bir\n- [ ] 10 · **Ece** · iki\n";
        let made = with_notes(play, &doc, &Notes::parse(md), false);
        assert_eq!(made.left, []);
        let b = body(&made);
        assert_eq!(b.matches("note(").count(), 4, "{b}");
        assert!(b.contains("lit(\"B0444A\", {\"yağıyor\";})"), "{b}");
        assert!(b.contains("h(2pt);note(4, "), "{b}");
        assert!(
            b.contains("güzel, R3\";\"\u{a0}(s.\u{a0}\"; page-of(\"line-3\"); \")\";"),
            "{b}"
        );
        assert!(b.contains("\"Evet #1\""), "{b}");
        // Without notes and without a copy, the play is as it was.
        assert!(!body(&source(play)).contains("note"));
    }
}
