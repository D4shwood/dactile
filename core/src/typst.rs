//! A play as Typst source, for the PDF Typst makes of it (an experiment
//! beside XeLaTeX's): the same parts in the same order, in the class's look
//! (`typst/tiyatro.typ`). The play itself stays TeX; what of it is TeX this
//! has no word for is printed as it stands and named in `Made::left`.
//!
//! All of the play's text goes over as Typst strings, never as markup: a
//! play can't run anything here.

use crate::cast::{self, Cast, Row};
use crate::info::{self, Side};
use crate::lang;
use crate::lex::{self, Inline, Kind, Section};
use crate::outline::roman;
use crate::render::Doc;
use crate::tex;
use std::ops::Range;
use std::path::{Path, PathBuf};

const LOOK: &str = include_str!("typst/tiyatro.typ");
/// The class's fonts, the first one installed.
const FONTS: [&str; 4] = [
    "Times New Roman",
    "TeX Gyre Termes",
    "Liberation Serif",
    "DejaVu Serif",
];

/// The source, and what it couldn't take over.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub source: String,
    /// The commands left as they are: each once, with its first line (from 1).
    pub left: Vec<(String, usize)>,
}

/// Where its PDF goes: `oyun - typst.pdf` beside the play, never over
/// XeLaTeX's.
pub fn target(play: &Path) -> PathBuf {
    let stem = play.file_stem().unwrap_or_default().to_string_lossy();
    play.with_file_name(format!("{stem} - typst.pdf"))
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

/// A run of Typst code that prints: strings and calls, one after another.
struct Run {
    code: String,
    /// The text so far ends in a space (or nothing is printed yet): the next
    /// one isn't printed, as in TeX.
    spaced: bool,
    /// After a comment: TeX skips its line end and the next line's indent.
    joined: bool,
}

impl Run {
    fn new() -> Run {
        Run {
            code: String::new(),
            spaced: true,
            joined: false,
        }
    }

    fn call(&mut self, code: &str) {
        self.code.push_str(code);
        self.code.push(';');
        self.joined = false;
    }

    /// Characters as they are to be printed.
    fn literal(&mut self, s: &str) {
        if !s.is_empty() {
            self.call(&quoted(s));
            self.spaced = false;
        }
    }

    /// Source text: its spaces and line ends as one space, its groups' braces
    /// gone, quotes as TeX's fonts join them.
    fn text(&mut self, s: &str) {
        let s = if std::mem::take(&mut self.joined) {
            s.trim_start()
        } else {
            s
        };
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
            self.call(&quoted(&out));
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
const KNOWN: [&str; 30] = [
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
const WORDS: [(&str, &str); 19] = [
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

    /// `range` of `text` (the play, or a value out of it) as code; `line` is
    /// its first line, from 1.
    fn inline(&mut self, text: &str, range: Range<usize>, dialogue: bool, line: usize) -> String {
        let mut run = Run::new();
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
        let mut in_it = Run::new();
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
        // Again after a command whose group the pieces don't know as its own.
        'from: while at < range.end {
            for p in lex::inline(text, at..range.end, &self.doc.cast, dialogue) {
                let line = line + text[range.start..p.span.start].matches('\n').count();
                let s = &text[p.span.clone()];
                match p.kind {
                    Inline::Text => run.text(s),
                    Inline::Ref(alias) => {
                        let name = self.doc.cast.inline_name(&alias).unwrap_or(alias);
                        run.text(&name);
                    }
                    Inline::Ic { inner } => {
                        let mut in_it = Run::new();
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
            let line = text[..c.span.start].matches('\n').count() + 1;
            if c.name == "renewcommand"
                && let [name, word] = groups[..]
                && let name = name.trim().trim_start_matches('\\')
                && WORDS.iter().any(|(n, _)| *n == name)
            {
                let word = tex::unescape_text(word).replace('~', "\u{a0}");
                self.words.push((name.to_string(), word));
            } else if !KNOWN.contains(&c.name) {
                let what = match (c.name, groups.first()) {
                    ("usepackage" | "renewcommand" | "newcommand", Some(g)) => {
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
            let line = self.text[..c.span.start].matches('\n').count() + 1;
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
        let mut parts = Vec::new();
        let title = self.value(&get("title").unwrap_or_default(), 1);
        let own = ["center", "Huge", "smallcaps", "0pt", "0.5cm - 2.4pt"];
        parts.push(self.part("coverstyle", "title", own, &title));
        let author = self.value(&get("author").unwrap_or_default(), 1);
        let own = ["center", "Large", "normal", "0pt", "0pt"];
        parts.push(self.part("coverstyle", "author", own, &author));
        if let Some(who) = get("editedby") {
            let by = quoted(&format!("{}: ", self.word("editedbylocalizedtext")));
            let body = format!("{{{by}; {}}}", self.value(&who, 1));
            let own = ["center", "normal", "normal", "0.3cm", "0pt"];
            parts.push(self.part("coverstyle", "editedby", own, &body));
        }
        let stars: Vec<&cast::Character> = self
            .doc
            .cast
            .characters
            .iter()
            .filter(|c| c.star && matches!(c.kind, cast::Kind::Cast | cast::Kind::Member))
            .collect();
        if !info::is_final(text) {
            let word = quoted(&format!("{} ", self.word("draftlocalizedtext")));
            let draft = self.value(&get("draft").unwrap_or_default(), 1);
            let own = ["center", "small", "normal", "0.5cm", "0pt"];
            parts.push(self.part("coverstyle", "draft", own, &format!("{{{word}; {draft}}}")));
        } else if !stars.is_empty() {
            let names: Vec<String> = stars
                .iter()
                .map(|c| self.value(c.display_name(), 1))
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
                let mut body = self.value(&v, 1);
                if name == "copyright" {
                    body = format!("{{\"© \"; {body}}}");
                }
                parts.push(self.part("coverstyle", name, LINE, &body));
            }
        }
        format!("#cover(\n  {},\n)\n", parts.join(",\n  "))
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
            let name = w.value(c.display_name(), 1);
            if c.star {
                w.cast_look("stars", "large", "boldsmallcaps", &name)
            } else {
                w.cast_look("names", "normal", "smallcaps", &name)
            }
        };
        let mut rows = String::new();
        for row in cast.rows() {
            let (names, desc, group) = match row {
                Row::Character(i) if cast.characters[i].kind == cast::Kind::Cast => {
                    let c = &cast.characters[i];
                    (
                        vec![full(self, c)],
                        c.desc.clone().unwrap_or_default(),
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
                    (names, g.desc.clone(), true)
                }
            };
            let desc = self.value(&desc, 1);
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
        let mut run = Run::new();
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
        let is_final = info::is_final(text);
        let without_notes = info::has_option(text, "nonotes");
        let mut out = String::new();
        // Prose: its source lines are one paragraph, up to a blank line.
        let mut prose = Run::new();
        // The director's notes, left out of this copy.
        let mut hiding = false;
        let (mut acts, mut sections) = (0, 0);
        let end = |prose: &mut Run, out: &mut String| {
            let run = std::mem::replace(prose, Run::new());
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
                continue;
            }
            if !matches!(
                block.kind,
                Kind::Other | Kind::Unknown { .. } | Kind::Comment
            ) {
                end(&mut prose, &mut out);
            }
            match &block.kind {
                Kind::Line { alias, text: t } => {
                    let said = self.said(b, t.clone());
                    out.push_str(&format!("#speak({}, {number}, {said})\n", quoted(alias)));
                }
                Kind::Do { aliases, text: t } => {
                    let who: Vec<String> = aliases
                        .iter()
                        .map(|a| doc.cast.inline_name(a).unwrap_or_else(|| a.clone()))
                        .collect();
                    let mut run = Run::new();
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
                    let verb = quoted(&format!(" {verb}."));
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
                    out.push_str(&format!("#beat({})\n", quoted(self.word("beattext"))));
                }
                Kind::Act { title, .. } => {
                    if acts > 0 {
                        let word = quoted(self.word("curtainlocalizedtext"));
                        out.push_str(&format!("#curtain({word})\n"));
                    }
                    acts += 1;
                    let head = format!("{} {}", self.word("acttitlename"), roman(acts));
                    if title.trim().is_empty() {
                        let head = quoted(&head);
                        out.push_str(&format!("#perde({head}, {head}, none)\n"));
                    } else {
                        let head = format!("{head}{}", self.word("actseparator"));
                        let (head, over) = (quoted(&head), quoted(head.trim_end()));
                        let (plain, shown) = self.both(title, line);
                        out.push_str(&format!("#perde({{{head}; {plain}}}, {over}, {shown})\n"));
                    }
                }
                Kind::Scene { place, .. } => {
                    let Some(scene) = doc.scene_of(b).map(|s| &doc.outline.scenes[s]) else {
                        continue;
                    };
                    let head = if scene.prologue {
                        self.word("prologuename").to_string()
                    } else {
                        format!("{} {}", self.word("scenetitlename"), scene.label)
                    };
                    let head = self.value(&head, line);
                    let (plain, shown) = if place.trim().is_empty() {
                        (head.clone(), head)
                    } else {
                        let (plain, shown) = self.both(place, line);
                        (
                            format!("{{{head}; \" – \"; {plain}}}"),
                            format!("{{{head}; \" – \"; {shown}}}"),
                        )
                    };
                    let who: String = scene
                        .cast
                        .iter()
                        .filter(|a| doc.cast.get(a).is_some())
                        .map(|a| format!("{},", quoted(a)))
                        .collect();
                    out.push_str(&format!("#sahne({side}, {plain}, {shown}, ({who}))\n"));
                }
                Kind::Section { which, title, .. } => {
                    if *which == Section::Notes && without_notes {
                        hiding = true;
                        continue;
                    }
                    sections += 1;
                    let (plain, shown) = if title.trim().is_empty() {
                        let word = quoted(self.word(match which {
                            Section::Preface => "prefacename",
                            Section::Notes => "notesname",
                        }));
                        (word.clone(), word)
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
        }
        end(&mut prose, &mut out);
        for word in ["curtainlocalizedtext", "scriptendlocalizedtext"] {
            out.push_str(&format!("#curtain({})\n", quoted(self.word(word))));
        }
        out
    }
}

/// Where the group that holds `from` closes, or `to` if none does before it.
fn group_end(text: &str, from: usize, to: usize) -> usize {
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

/// The play as Typst source.
pub fn source(text: &str) -> Made {
    let doc = Doc::new(text);
    let mut w = Writer {
        text,
        doc: &doc,
        left: Vec::new(),
        words: Vec::new(),
        bare: false,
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
        .chain(FONTS)
        .map(|f| format!("{},", quoted(f)))
        .collect();
    let plain = |name: &str| {
        let v = tex::unescape_text(&info::get(text, name).unwrap_or_default());
        quoted(v.replace("\\\\", " ").trim())
    };
    let people = w.people();
    let body = w.body();
    let source = format!(
        "#let draft = {}\n#let body-size = {size}\n{people}{LOOK}\n\
         #show: play.with(title: {}, author: {}, fonts: ({fonts}), lang: {})\n{body}",
        !info::is_final(text),
        plain("title"),
        plain("author"),
        quoted(if lang::of_text(text) == lang::Lang::En {
            "en"
        } else {
            "tr"
        }),
    );
    Made {
        source,
        left: w.left,
    }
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
    fn body(m: &Made) -> &str {
        m.source.split("#show: play.with").nth(1).unwrap()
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

    #[test]
    fn notes_can_be_left_out() {
        let text = PLAY.replacen("[draft]", "[final,nonotes]", 1);
        let m = source(&text);
        assert!(!m.source.contains("Değirmen taşı sahnede"));
        assert!(m.source.contains("Kar Yağarken"));
        // A clean copy has no line numbers.
        assert!(m.source.contains(r#"#speak("se", none,"#));
    }
}
