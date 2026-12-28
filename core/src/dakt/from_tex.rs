//! A play written for the tiyatro class, as a `.dakt` one. What the new
//! format has no word for is named in `Converted::left`, for the writer to
//! look at; the words themselves are always kept.

use super::inline::closing;
use super::read::{colon, like_a_name};
use super::{FIELDS, Look, NEW_PAGE, NOTES, OTHERS, PEOPLE, PREFACE, PROLOGUE, field, one_of};
use crate::cast::{self, Cast, Row, lower_tr};
use crate::info::{self, CAST_PARTS, COVER_PARTS, Side};
use crate::lang::{self, Lang};
use crate::lex::{self, Inline, Kind, Section};
use crate::render::Doc;
use crate::typst::WORDS;
use crate::{shelf, structure, tex};
use std::ops::Range;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Converted {
    pub text: String,
    pub look: Look,
    /// The scenes' and acts' ids, each with where its heading starts in `text`.
    pub ids: Vec<(usize, String)>,
    /// The comments, each with where it stood in `text`.
    pub remarks: Vec<(usize, String)>,
    /// The scenes and acts put away, each with where it stood.
    pub shelved: Vec<(usize, String)>,
    /// The TeX's lines (from 1), each block's first, and where it is written
    /// from in `text` (from 0).
    pub lines: Vec<(usize, usize)>,
    /// What didn't come over: each once, with its first line in the TeX
    /// (from 1).
    pub left: Vec<(String, usize)>,
}

/// Words being written: one space between them, none at the start.
#[derive(Default)]
struct Run {
    out: String,
    /// The next space isn't written.
    spaced: bool,
}

impl Run {
    fn new() -> Run {
        Run {
            out: String::new(),
            spaced: true,
        }
    }

    fn put(&mut self, s: &str) {
        self.out.push_str(s);
        self.spaced = false;
    }

    /// `inner` between its marks, the spaces at its ends outside them.
    fn marked(&mut self, open: &str, inner: Run, close: &str) {
        let words = inner.out.trim_matches(' ');
        if inner.out.starts_with(' ') && !self.spaced {
            self.out.push(' ');
            self.spaced = true;
        }
        if !words.is_empty() {
            self.put(&format!("{open}{words}{close}"));
        }
        if inner.out.ends_with(' ') && !self.spaced {
            self.out.push(' ');
            self.spaced = true;
        }
    }
}

/// Where words are, for what has to be escaped there.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Speech,
    /// Inside parentheses.
    Paren,
    Prose,
    /// Inside a footnote.
    Note,
}

struct From<'a> {
    text: &'a str,
    doc: &'a Doc,
    out: Converted,
    names: Vec<String>,
    /// Which of the two words for a thing is written: 1 is the English one.
    en: usize,
}

impl From<'_> {
    fn leave(&mut self, what: &str, at: usize) {
        if !self.out.left.iter().any(|(w, _)| w == what) {
            let line = self.text[..at].matches('\n').count() + 1;
            self.out.left.push((what.to_string(), line));
        }
    }

    /// Source text: its spaces and line ends as one space, its quotes as TeX
    /// prints them, its marks as letters.
    fn text(&self, run: &mut Run, s: &str, place: Place) {
        let mut chars = s.chars().peekable();
        // Parentheses inside a direction stay when each has its pair.
        let paired = pairs(s);
        while let Some(c) = chars.next() {
            if c.is_whitespace() && c != '\u{a0}' {
                if !run.spaced {
                    run.out.push(' ');
                }
                run.spaced = true;
                continue;
            }
            run.spaced = false;
            match c {
                '{' | '}' => {}
                '`' if chars.next_if_eq(&'`').is_some() => run.out.push('“'),
                '\'' if chars.next_if_eq(&'\'').is_some() => run.out.push('”'),
                '`' => run.out.push('‘'),
                '*' | '_' => run.out.extend(['\\', c]),
                '(' | ')' if place == Place::Speech || place == Place::Paren && !paired => {
                    run.out.extend(['\\', c]);
                }
                '[' | ']' if place == Place::Note => run.out.extend(['\\', c]),
                c => run.out.push(c),
            }
        }
    }

    /// Letters as they are to be read.
    fn literal(&self, run: &mut Run, s: &str, place: Place) {
        for c in s.chars() {
            let mark = matches!(c, '*' | '_' | '\\')
                || matches!(c, '(' | ')') && matches!(place, Place::Speech | Place::Paren)
                || matches!(c, '[' | ']') && place == Place::Note;
            if mark {
                run.out.push('\\');
            }
            run.out.push(c);
        }
        run.spaced = false;
    }

    fn inline(&mut self, text: &str, range: Range<usize>, dialogue: bool, place: Place) -> String {
        let mut run = Run::new();
        self.inline_to(&mut run, text, range, dialogue, place);
        run.out.trim_end_matches(' ').to_string()
    }

    /// A value of the preamble.
    fn value(&mut self, s: &str) -> String {
        self.inline(s, 0..s.len(), false, Place::Prose)
    }

    /// In-line macros around `inner`.
    fn wrap(
        &mut self,
        run: &mut Run,
        mark: &str,
        text: &str,
        inner: Range<usize>,
        dialogue: bool,
        place: Place,
    ) {
        let mut in_it = Run::new();
        in_it.spaced = run.spaced;
        self.inline_to(&mut in_it, text, inner, dialogue, place);
        run.marked(mark, in_it, mark);
    }

    fn inline_to(
        &mut self,
        run: &mut Run,
        text: &str,
        range: Range<usize>,
        dialogue: bool,
        place: Place,
    ) {
        // Where the play is, for `left`; a value out of it is near its start.
        let base = if std::ptr::eq(text.as_ptr(), self.text.as_ptr()) {
            0
        } else {
            usize::MAX
        };
        let mut at = range.start;
        'from: while at < range.end {
            for p in lex::inline(text, at..range.end, &self.doc.cast, dialogue) {
                let s = &text[p.span.clone()];
                let here = if base == 0 { p.span.start } else { 0 };
                match p.kind {
                    Inline::Text => self.text(run, s, place),
                    Inline::Ref(alias) => {
                        let name = self.doc.cast.inline_name(&alias).unwrap_or(alias);
                        self.text(run, &name, place);
                    }
                    Inline::Ic { inner } => {
                        let mut in_it = Run::new();
                        self.inline_to(&mut in_it, text, inner, dialogue, Place::Paren);
                        let said = in_it.out.trim().to_string();
                        run.put(&format!("({said})"));
                    }
                    Inline::Under { inner } => self.wrap(run, "_", text, inner, dialogue, place),
                    Inline::Wrap { name, inner } => match name.as_str() {
                        "dipnot" | "footnote" => {
                            let mut note = Run::new();
                            self.inline_to(&mut note, text, inner, dialogue, Place::Note);
                            run.put(&format!("^[{}]", note.out.trim()));
                        }
                        "textbf" => self.wrap(run, "**", text, inner, dialogue, place),
                        "textit" | "emph" => self.wrap(run, "*", text, inner, dialogue, place),
                        "underline" => self.wrap(run, "_", text, inner, dialogue, place),
                        "ru" | "en" | "de" | "fr" | "el" => {
                            self.inline_to(run, text, inner, dialogue, place);
                        }
                        _ => {
                            self.leave(&format!("\\{name}"), here);
                            self.inline_to(run, text, inner, dialogue, place);
                        }
                    },
                    Inline::Special if s.starts_with("\\\\") => {
                        run.out.truncate(run.out.trim_end_matches(' ').len());
                        run.out.push('\n');
                        run.spaced = true;
                    }
                    Inline::Special => {
                        let sign = match s {
                            "~" => "\u{a0}",
                            "--" => "–",
                            "---" => "—",
                            "\\," => "\u{2009}",
                            "\\-" => "\u{ad}",
                            "\\ " | "\\\n" => " ",
                            _ => s.trim_start_matches('\\'),
                        };
                        self.literal(run, sign, place);
                    }
                    Inline::Raw if s.starts_with('%') => {
                        self.remark(s, run.out.len());
                        // TeX skips the line's end and the next one's indent.
                        let rest = &text[p.span.end..range.end];
                        at = range.end - rest.trim_start().len();
                        continue 'from;
                    }
                    Inline::Raw => {
                        let name = &s[1..];
                        let end = group_end(text, p.span.end, range.end);
                        let mark = match name {
                            "bfseries" => Some("**"),
                            "itshape" | "slshape" => Some("*"),
                            _ => None,
                        };
                        if let Some(m) = mark {
                            self.wrap(run, m, text, p.span.end..end, dialogue, place);
                            at = end;
                            continue 'from;
                        }
                        // A space after a macro's name only ends it.
                        let after = |n: usize| {
                            range.end - text[n..range.end].trim_start_matches([' ', '\t']).len()
                        };
                        match name {
                            "ldots" | "dots" | "textellipsis" => run.put("…"),
                            "textbackslash" => run.put("\\\\"),
                            "copyright" => run.put("©"),
                            "quad" => run.put("\u{2003}"),
                            "beat" => {
                                let beat = self.out.look.word("beattext").to_string();
                                run.put(&format!("({beat})"));
                            }
                            "newline" | "linebreak" => {
                                run.out.push('\n');
                                run.spaced = true;
                            }
                            "noindent" | "par" | "xspace" | "textnormal" | "textrm" | "textup"
                            | "mbox" | "normalsize" => {}
                            "tiny" | "scriptsize" | "footnotesize" | "small" | "large"
                            | "Large" | "LARGE" | "huge" | "Huge" | "scshape" | "centering" => {
                                self.leave(s, here);
                            }
                            _ => {
                                self.leave(s, here);
                                self.literal(run, s, place);
                                continue;
                            }
                        }
                        at = after(p.span.end);
                        continue 'from;
                    }
                }
            }
            break;
        }
    }

    /// A comment, but for the marks Dactile leaves for itself.
    fn remark(&mut self, s: &str, further: usize) {
        let words = s.trim_start_matches('%').trim();
        if !words.is_empty() && !s.starts_with(structure::MARK) {
            self.out
                .remarks
                .push((self.out.text.len() + further, words.to_string()));
        }
    }

    // -------------------------------------------------------------- blocks

    fn line(&mut self, s: &str) {
        self.out.text.push_str(s);
        self.out.text.push('\n');
    }

    /// An empty line, unless there is one or nothing is above.
    fn blank(&mut self) {
        if !self.out.text.is_empty() && !self.out.text.ends_with("\n\n") {
            self.out.text.push('\n');
        }
    }

    /// The first letter, or the colon, escaped when the line would read as
    /// something else.
    fn guard(&self, s: &str) -> String {
        if s.starts_with(['#', '>', '(', '=']) {
            return format!("\\{s}");
        }
        let line = s.split('\n').next().unwrap_or_default();
        if let Some(c) = colon(line) {
            let word = line[..c].trim();
            let known = self.names.contains(&lower_tr(word))
                || like_a_name(word)
                || field(word).is_some()
                || one_of(word, &PEOPLE);
            if known {
                return format!("{}\\{}", &s[..c], &s[c..]);
            }
        }
        s.to_string()
    }

    /// The lines after the first, indented where they would start anew.
    fn under(&self, s: &str, speech: bool) -> String {
        s.trim_start_matches('\n')
            .split('\n')
            .enumerate()
            // An empty line would end it.
            .filter(|(i, l)| *i == 0 || !l.trim().is_empty())
            .map(|(i, l)| {
                let l = if i == 0 { l } else { l.trim_start() };
                let safe = i == 0 || speech && self.guard(l) == l;
                if safe {
                    l.to_string()
                } else {
                    format!("  {l}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn front(&mut self) {
        let en = self.en;
        for (name, words) in FIELDS {
            let Some(v) = info::get(self.text, name) else {
                continue;
            };
            let v = self.value(&v);
            let v = self.under(&v, false);
            if name == "title" {
                let bare = !v.is_empty() && self.guard(&v) == v;
                let v = if bare {
                    v
                } else {
                    format!("{}: {v}", words[en])
                };
                self.line(v.trim_end());
            } else if !v.is_empty() {
                self.line(&format!("{}: {v}", words[en]));
            }
        }
        let cast = &self.doc.cast;
        let others = cast::others(self.text);
        if cast.characters.is_empty() && others.trim().is_empty() {
            return;
        }
        self.blank();
        self.line(&format!("{}:", PEOPLE[en]));
        let mut rows: Vec<(usize, Row)> = cast
            .characters
            .iter()
            .enumerate()
            .filter(|(_, c)| c.group.is_none())
            .map(|(i, c)| (c.span.start, Row::Character(i)))
            .chain(
                cast.groups
                    .iter()
                    .enumerate()
                    .map(|(i, g)| (g.span.start, Row::Group(i))),
            )
            .collect();
        rows.sort_by_key(|(at, _)| *at);
        for (_, row) in rows {
            match row {
                Row::Character(i) => {
                    let line = self.person(i);
                    self.line(&line);
                }
                Row::Group(g) => {
                    let g = &self.doc.cast.groups[g];
                    let name = self.value(&g.desc).replace(['\n', ':'], " ");
                    // A group with no name still is one.
                    let name = if name.is_empty() {
                        "–".to_string()
                    } else {
                        name
                    };
                    self.line(&format!("{name}:"));
                    for &m in &g.members {
                        let line = self.person(m);
                        self.line(&format!("  {line}"));
                    }
                }
            }
        }
        if !others.trim().is_empty() {
            let who = self.value(&tex::escape_text(&others));
            let who = self.under(&who, false);
            self.line(&format!("{}: {who}", OTHERS[en]));
        }
    }

    /// `script` as it stands before a line.
    fn name(&mut self, script: &str) -> String {
        self.value(script)
            .replace('\n', " ")
            .replace(':', "\\:")
            .replace('(', "\\(")
            .replace(')', "\\)")
    }

    fn person(&mut self, i: usize) -> String {
        let c = &self.doc.cast.characters[i];
        let mut out = self.name(&c.script);
        if matches!(c.kind, cast::Kind::Plain | cast::Kind::Hidden) {
            return format!("({out})");
        }
        if c.star {
            out.push('*');
        }
        if let Some(f) = &c.full {
            let f = self.value(f).replace('\n', " ");
            out.push_str(&format!(" ({f})"));
        }
        if let Some(d) = &c.desc {
            let d = self.value(d);
            if d.contains('\n') {
                self.leave("\\\\", c.span.start);
            }
            let d = d.replace('\n', " ");
            if !d.is_empty() {
                out.push_str(&format!(" — {d}"));
            }
        }
        out
    }

    /// The preamble's own commands, and those nothing here stands for.
    fn preamble(&mut self) {
        let text = self.text;
        let pre = self.doc.parts.preamble.clone();
        let mut done = 0;
        for c in tex::commands(text, pre) {
            if c.span.start < done {
                continue;
            }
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
            if c.name == "renewcommand"
                && let [name, word] = groups[..]
                && let name = name.trim().trim_start_matches('\\')
                && WORDS.iter().any(|(n, _)| *n == name)
            {
                let word = tex::unescape_text(word).replace('~', "\u{a0}");
                self.out
                    .look
                    .words
                    .insert(name.to_string(), word.trim().to_string());
            } else if !crate::typst::KNOWN.contains(&c.name)
                || c.name == "documentclass" && groups.first().is_none_or(|g| g.trim() != "tiyatro")
            {
                let what = match (c.name, groups.first()) {
                    ("documentclass" | "usepackage" | "renewcommand" | "newcommand", Some(g)) => {
                        format!("\\{}{{{}}}", c.name, g.trim())
                    }
                    _ => format!("\\{}", c.name),
                };
                self.leave(&what, c.span.start);
            }
        }
    }

    fn look(&mut self) {
        let text = self.text;
        let look = &mut self.out.look;
        look.clean = info::is_final(text);
        look.without_notes = info::has_option(text, "nonotes");
        look.contents = info::contents_page(text);
        look.latin_cast = info::latin_cast(text);
        look.cast_runs_on = !info::cast_own_page(text);
        look.scene_align = match info::scene_align(text) {
            Side::Center => String::new(),
            s => s.word().into(),
        };
        look.font = info::play_font(text);
        look.font_size = info::play_font_size(text);
        for (parts, command, into) in [
            (&COVER_PARTS[..], "coverstyle", &mut look.cover),
            (&CAST_PARTS[..], "caststyle", &mut look.cast),
        ] {
            for (part, _) in parts {
                let l = info::part_look(text, command, part);
                if !l.line().is_empty() {
                    into.insert(part.to_string(), l);
                }
            }
        }
        let body = self.doc.parts.body.clone();
        let list = tex::commands(text, body)
            .into_iter()
            .find(|c| c.name == "kisiler");
        look.without_cast = list.is_none();
        // Whether anything of the book's own is above it.
        look.cast_first = list.is_some_and(|l| {
            self.doc.blocks[self.doc.body.clone()]
                .iter()
                .take_while(|b| b.span.end <= l.span.start)
                .all(|b| {
                    matches!(b.kind, Kind::Blank | Kind::Comment)
                        || command(text[b.span.clone()].trim()).is_some()
                })
        });
    }

    /// A title, on its one line, as `# word: title` or `# title`.
    fn title(&mut self, title: &str) -> String {
        self.value(title).replace('\n', " ")
    }

    fn body(&mut self) {
        let text = self.text;
        let doc = self.doc;
        let en = self.en;
        // A paragraph's source lines are gathered into one.
        let mut prose: Option<Run> = None;
        let mut hidden = String::new();
        for b in doc.body.clone() {
            let block = &doc.blocks[b];
            let own = text[block.span.clone()].trim();
            if shelf::is_hidden(text, block) {
                hidden.push_str(&shelf::strip(&text[block.span.clone()]));
                hidden.push('\n');
                continue;
            }
            if !hidden.is_empty() && !matches!(block.kind, Kind::Blank) {
                self.shelve(std::mem::take(&mut hidden));
            }
            if !matches!(
                block.kind,
                Kind::Other | Kind::Unknown { .. } | Kind::Comment
            ) || command(own).is_some()
            {
                self.end(&mut prose);
            }
            if matches!(
                block.kind,
                Kind::Act { .. } | Kind::Scene { .. } | Kind::Section { .. }
            ) {
                self.blank();
                if let Some(id) = structure::id_in(own) {
                    self.out.ids.push((self.out.text.len(), id.to_string()));
                }
                let first = own.split('\n').next().unwrap_or_default();
                if let Some(c) = tex::comment_start(first).filter(|_| first.starts_with('#')) {
                    self.remark(&first[c..], 0);
                }
            }
            if !matches!(block.kind, Kind::Blank) {
                let to = self.out.text.matches('\n').count();
                self.out.lines.push((block.line + 1, to));
            }
            match &block.kind {
                Kind::Line { alias, text: t } => {
                    let said = self.said(block, t.clone());
                    let script = self.doc.cast.get(alias).map(|c| c.script.clone());
                    let name = self.name(&script.unwrap_or_default());
                    let said = self.under(&said, true);
                    self.line(format!("{name}: {said}").trim_end());
                }
                Kind::Do { aliases, text: t } => {
                    let who: Vec<String> = aliases
                        .iter()
                        .map(|a| doc.cast.inline_name(a).unwrap_or_else(|| a.clone()))
                        .collect();
                    let told = self.inline(text, t.clone(), true, Place::Paren);
                    let told = self.under(&told, false);
                    self.line(&format!("({} {told})", who.join(", ")));
                }
                Kind::Action { text: t } => {
                    let told = self.inline(text, t.clone(), false, Place::Paren);
                    let told = self.under(&told, false);
                    self.line(&format!("({told})"));
                }
                Kind::Stage { text: t, right } => {
                    let told = self.inline(text, t.clone(), false, Place::Prose);
                    let told = self.under(&told, false);
                    let end = if *right { "" } else { " <" };
                    self.line(&format!("> {told}{end}"));
                }
                Kind::Move { enter, aliases } => self.moves(*enter, aliases),
                Kind::Beat => {
                    let beat = self.out.look.word("beattext").to_string();
                    self.line(&format!("({beat})"));
                }
                Kind::Act { title, .. } => {
                    let t = self.title(title);
                    let word = t.split(':').next().unwrap_or_default();
                    if one_of(word, &PREFACE) || one_of(word, &NOTES) {
                        self.leave(&format!("#perde {t}"), block.span.start);
                    }
                    self.line(format!("# {t}").trim_end());
                }
                Kind::Scene {
                    place,
                    label,
                    prologue,
                    ..
                } => {
                    let place = self.title(place);
                    let s = if *prologue {
                        let after = if place.is_empty() { "" } else { ": " };
                        format!("## {}{after}{place}", PROLOGUE[en])
                    } else if let Some(l) = label {
                        format!("## [{}] {place}", self.title(l))
                    } else if place.starts_with('[') {
                        format!("## \\{place}")
                    } else {
                        format!("## {place}")
                    };
                    self.line(s.trim_end());
                }
                Kind::Section { which, title, .. } => {
                    let t = self.title(title);
                    let word = match which {
                        Section::Preface => PREFACE[en],
                        Section::Notes => NOTES[en],
                    };
                    let after = if t.is_empty() { "" } else { ": " };
                    self.line(&format!("# {word}{after}{t}"));
                }
                Kind::Comment => self.remark(own, 0),
                Kind::Blank => self.blank(),
                Kind::Other | Kind::Unknown { .. } => match command(own) {
                    Some(line) => {
                        if !line.is_empty() {
                            self.line(line);
                        } else if own.starts_with("\\vspace") || own.ends_with("skip") {
                            self.leave(own, block.span.start);
                        }
                    }
                    None => {
                        let run = prose.get_or_insert_with(Run::new);
                        let mut run = std::mem::replace(run, Run::new());
                        self.inline_to(&mut run, text, block.span.clone(), false, Place::Prose);
                        if !run.spaced {
                            run.out.push(' ');
                            run.spaced = true;
                        }
                        prose = Some(run);
                    }
                },
            }
        }
        self.end(&mut prose);
        if !hidden.is_empty() {
            self.shelve(hidden);
        }
    }

    /// Ends a paragraph of prose: a line of its own, not a speech's.
    fn end(&mut self, prose: &mut Option<Run>) {
        let Some(run) = prose.take() else { return };
        let words = run.out.trim();
        if words.is_empty() {
            return;
        }
        self.blank();
        let s = self.under(&self.guard(words), false);
        self.line(&s);
        self.blank();
    }

    /// A line of dialogue: its source lines are lines here too.
    fn said(&mut self, block: &lex::Block, said: Range<usize>) -> String {
        let text = self.text;
        let mut run = Run::new();
        let mut from = said.start;
        let ends = lex::line_breaks(text, block);
        for at in ends.into_iter().filter(|at| said.contains(at)) {
            self.inline_to(&mut run, text, from..at, true, Place::Speech);
            run.out.truncate(run.out.trim_end_matches(' ').len());
            run.out.push('\n');
            run.spaced = true;
            from = at;
        }
        self.inline_to(&mut run, text, from..said.end, true, Place::Speech);
        run.out.trim_end().to_string()
    }

    fn moves(&mut self, enter: bool, aliases: &[String]) {
        let cast: &Cast = &self.doc.cast;
        let scripts: Vec<String> = aliases
            .iter()
            .filter_map(|a| cast.get(a).map(|c| c.script.clone()))
            .collect();
        let look = &self.out.look;
        let verb = look.word(match (enter, scripts.len() > 1) {
            (true, false) => "entertext",
            (true, true) => "enterpluraltext",
            (false, false) => "exittext",
            (false, true) => "exitpluraltext",
        });
        let and = look.word("andtext");
        let Some((last, first)) = scripts.split_last() else {
            return;
        };
        let who = if first.is_empty() {
            last.clone()
        } else {
            format!("{} {and} {last}", first.join(", "))
        };
        let line = format!("({who} {verb}.)");
        self.line(&line);
    }

    /// A scene or an act that was put away, read as a play of its own with
    /// this one's people.
    fn shelve(&mut self, hidden: String) {
        let pre = &self.text[..self.doc.parts.body.start];
        let whole = format!("{pre}{hidden}\\end{{document}}\n");
        let doc = Doc::new(&whole);
        let mut f = From {
            text: &whole,
            doc: &doc,
            out: Converted {
                look: self.out.look.clone(),
                ..Converted::default()
            },
            names: self.names.clone(),
            en: self.en,
        };
        f.body();
        let at = self.out.text.len();
        self.out.shelved.push((at, f.out.text.trim().to_string()));
        for (what, _) in f.out.left {
            self.leave(&what, 0);
        }
    }
}

/// Whether every parenthesis has its other half, in order.
fn pairs(s: &str) -> bool {
    let mut i = 0;
    while let Some(n) = s[i..].find(['(', ')']) {
        if s[i + n..].starts_with(')') {
            return false;
        }
        match closing(s, i + n + 1, '(', ')') {
            Some(end) => i = end + 1,
            None => return false,
        }
    }
    true
}

/// One of the class's or TeX's commands alone on its line: what stands for
/// it here, or nothing at all.
fn command(t: &str) -> Option<&'static str> {
    Some(match t {
        "\\clearpage" | "\\newpage" | "\\pagebreak" | "\\cleardoublepage" => NEW_PAGE,
        "\\maketitle" | "\\kisiler" | "\\kisiler*" | "\\tableofcontents" | "\\noindent"
        | "\\par" | "\\bigskip" | "\\medskip" | "\\smallskip" => "",
        _ if t.starts_with("\\vspace") && t.ends_with('}') => "",
        _ => return None,
    })
}

/// Where the group that holds `from` closes, or `to` if none does before it.
fn group_end(text: &str, from: usize, to: usize) -> usize {
    crate::typst::group_end(text, from, to)
}

pub fn from_tex(text: &str) -> Converted {
    let doc = Doc::new(text);
    // The play's own language: a Turkish note over an English play isn't it.
    let en = usize::from(lang::of_text(&text[doc.parts.body.clone()]) == Lang::En);
    let mut f = From {
        text,
        doc: &doc,
        out: Converted::default(),
        names: Vec::new(),
        en,
    };
    f.look();
    f.preamble();
    let scripts: Vec<String> = doc
        .cast
        .characters
        .iter()
        .map(|c| c.script.clone())
        .collect();
    f.names = scripts
        .iter()
        .map(|s| lower_tr(&super::plain(&f.name(s))))
        .collect();
    f.front();
    f.blank();
    f.body();
    let kept = f.out.text.trim_end().len();
    f.out.text.truncate(kept);
    f.out.text.push('\n');
    f.out
}
