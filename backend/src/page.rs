//! The page view of a `.dakt` play. What is on the page is what is in the
//! file, so nothing stands in for anything: a mark only styles its range.
//! `sign` is a mark of the writing itself (`##`, `*`), faint and shown while
//! the cursor is on its line; `count` is what the page numbers by itself
//! ("Sahne 2"), before the heading's words.
//!
//! And the play as TeX, for what still reads that, with the way back.

use crate::view::{Block, Head, Mark, Person, Units, View, byte_at, unit_at};
use dactile::dakt::{self, Inline, Kind, Look, Play, disk, plain, read};
use dactile::lang;
use dactile::lex::Section;
use dactile::notes::{Index, Notes};
use dactile::outline::roman;
use dactile::render::Doc;
use dactile::shelf::{Unit, UnitKind};
use dactile::sidecar::Sidecar;
use std::borrow::Cow;
use std::ops::Range;
use std::path::Path;

struct Out<'a> {
    text: &'a str,
    marks: Vec<(Range<usize>, &'static str, Option<String>)>,
}

impl Out<'_> {
    fn put(&mut self, r: Range<usize>, cls: &'static str) {
        if r.start < r.end {
            self.marks.push((r, cls, None));
        }
    }

    fn words(&mut self, range: Range<usize>, speech: bool) {
        for p in dakt::inline(self.text, range, speech) {
            let (inner, cls) = match p.kind {
                Inline::Text | Inline::Break => continue,
                Inline::Letter => {
                    self.put(p.span.start..p.span.start + 1, "sign");
                    continue;
                }
                // Its parentheses are the page's own: always there.
                Inline::Aside { inner } => {
                    self.put(p.span, "dir");
                    self.words(inner, false);
                    continue;
                }
                Inline::Italic { inner } => (inner, "em"),
                Inline::Bold { inner } => (inner, "strong"),
                Inline::Under { inner } => (inner, "under"),
                Inline::Note { inner } => (inner, "wrap"),
            };
            self.put(p.span.start..inner.start, "sign");
            self.put(inner.clone(), cls);
            self.put(inner.end..p.span.end, "sign");
            self.words(inner, false);
        }
    }

    /// Everything before `words` in a block: its marks, and with no words
    /// yet the space after them.
    fn lead(&mut self, block: &Range<usize>, words: &Range<usize>) {
        let to = if words.is_empty() {
            block.end
        } else {
            words.start.min(block.end)
        };
        self.put(block.start..to, "sign");
    }

    fn count(&mut self, at: usize, label: String) {
        self.marks.push((at..at, "count", Some(label)));
    }
}

/// Numbers acts and scenes as the class does.
#[derive(Default)]
struct Count {
    acts: usize,
    scenes: usize,
    lines: usize,
}

impl Count {
    /// The next act's name.
    fn act(&mut self) -> String {
        self.acts += 1;
        self.scenes = 0;
        format!("{}. {}", roman(self.acts), lang::l("Perde", "Act"))
    }

    /// The next scene's, by its own number if it has one.
    fn scene(&mut self, own: Option<String>, prologue: bool) -> String {
        if prologue {
            return lang::l("Ön Sahne", "Prologue").to_string();
        }
        self.scenes += 1;
        let number = own.unwrap_or_else(|| self.scenes.to_string());
        format!("{} {number}", lang::l("Sahne", "Scene"))
    }
}

fn joined(label: String, title: &str) -> String {
    match plain(title.trim()) {
        t if t.is_empty() => label,
        t => format!("{label} · {t}"),
    }
}

/// `text` is the play's own, as a `.dakt` file holds it.
pub fn page(text: &str) -> View {
    let play = dakt::read(text);
    let u = Units::of(text);
    let mut out = Out {
        text,
        marks: Vec::new(),
    };
    let mut n = Count::default();
    let mut heads = Vec::new();
    let mut blocks = Vec::with_capacity(play.blocks.len());
    for b in &play.blocks {
        let (cls, who, number) = block(&mut out, &mut n, &mut heads, &play, b, &u);
        let marks = out.marks.drain(..).map(|(r, cls, label)| Mark {
            from: u.at(r.start),
            to: u.at(r.end),
            cls,
            label,
        });
        blocks.push(Block {
            from: u.at(b.span.start),
            to: u.at(b.span.end),
            cls,
            marks: marks.collect(),
            alias: who,
            number,
        });
    }
    View {
        cover: None,
        cast: play
            .people
            .iter()
            .map(|p| Person {
                alias: p.name.clone(),
                name: p.name.clone(),
            })
            .collect(),
        blocks,
        tail: None,
        scene_align: "center",
        play_font: String::new(),
        play_font_size: String::new(),
        heads,
    }
}

fn block(
    out: &mut Out,
    n: &mut Count,
    heads: &mut Vec<Head>,
    play: &Play,
    b: &dakt::Block,
    u: &Units,
) -> (&'static str, Option<String>, Option<usize>) {
    let text = out.text;
    let span = b.span.clone();
    let mut head = |depth, label| {
        heads.push(Head {
            from: u.at(span.start),
            depth,
            label,
            hidden: false,
        });
    };
    let mut line = || {
        n.lines += 1;
        Some(n.lines)
    };
    let cls = match &b.kind {
        Kind::Title { text: t } => {
            out.words(t.clone(), false);
            "title"
        }
        Kind::Field { name, text: t } => {
            out.put(span.start..t.start, "key");
            out.words(t.clone(), false);
            if *name == "author" { "author" } else { "field" }
        }
        Kind::People => "people",
        Kind::Person(i) => {
            let p = &play.people[*i];
            // From the line's start: a group's members are set in a little.
            let to = if p.listed { p.name_span.end } else { span.end };
            out.put(span.start..to, "name");
            return ("person", Some(p.name.clone()), None);
        }
        Kind::Group(_) => "group",
        Kind::Others { text: t } => {
            out.put(span.start..t.start, "key");
            "others"
        }
        Kind::Act { title } => {
            let label = n.act();
            out.lead(&span, title);
            out.count(span.start, label.clone());
            out.words(title.clone(), false);
            head(0, joined(label, &text[title.clone()]));
            "act"
        }
        Kind::Scene {
            label,
            place,
            prologue,
        } => {
            let named = n.scene(label.clone().map(|l| plain(&text[l])), *prologue);
            out.lead(&span, place);
            out.count(span.start, named.clone());
            out.words(place.clone(), false);
            head(1, joined(named, &text[place.clone()]));
            "scene"
        }
        Kind::Section { which, title } => {
            // `# Önsöz` alone: the word is the heading's own.
            let marks =
                text[span.clone()].len() - text[span.clone()].trim_start_matches(['#', ' ']).len();
            out.put(span.start..span.start + marks, "sign");
            let label = match plain(text[title.clone()].trim()) {
                t if !t.is_empty() => t,
                _ => match which {
                    Section::Preface => lang::l("Önsöz", "Preface"),
                    Section::Notes => lang::l("Rejisöre notlar", "Director's notes"),
                }
                .into(),
            };
            head(0, label);
            "section"
        }
        Kind::Line { who, text: t } => {
            let name = &text[span.start..t.start];
            // To the colon, and it with them.
            let to = span.start + name.trim_end().len();
            out.put(span.start..to, "name");
            out.words(t.clone(), true);
            return ("line", Some(play.people[*who].name.clone()), line());
        }
        Kind::Asks { name, text: t } => {
            out.put(name.clone(), "asks");
            out.words(t.clone(), true);
            "asks"
        }
        Kind::Action { text: t, .. } => {
            out.words(t.clone(), false);
            let pause = Look::default();
            let number = if text[t.clone()].trim() == pause.word("beattext") {
                None
            } else {
                line()
            };
            return ("direction", None, number);
        }
        Kind::Stage { text: t, right } => {
            out.lead(&span, t);
            out.words(t.clone(), false);
            out.put(t.end..span.end, "sign");
            return (if *right { "middir" } else { "stage" }, None, line());
        }
        Kind::NewPage => {
            out.put(span.clone(), "sign");
            "page"
        }
        Kind::Prose { text: t } => {
            out.words(t.clone(), false);
            "prose"
        }
        Kind::Blank => "blank",
    };
    (cls, None, None)
}

/// A play as TeX, whichever it is written in, and the way back from the
/// TeX's places to its own.
pub struct AsTex<'a> {
    pub tex: Cow<'a, str>,
    /// For each line of the TeX, where the play's line starts (UTF-16).
    back: Option<Vec<Option<usize>>>,
}

/// `text` as it stands on the page of the play at `path`, whose look and ids
/// go with it.
pub fn as_tex<'a>(text: &'a str, path: Option<&Path>) -> anyhow::Result<AsTex<'a>> {
    let Some(path) = path.filter(|p| disk::is(p)) else {
        return Ok(AsTex {
            tex: Cow::Borrowed(text),
            back: None,
        });
    };
    let made = disk::tex_of(path, text)?;
    let mut starts = vec![0];
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        at += line.encode_utf16().count();
        starts.push(at);
    }
    let back = made.lines.iter();
    Ok(AsTex {
        back: Some(
            back.map(|l| l.and_then(|l| starts.get(l).copied()))
                .collect(),
        ),
        tex: Cow::Owned(made.text),
    })
}

impl AsTex<'_> {
    /// UTF-16 `at` of the TeX in the play: its line there.
    pub fn back(&self, at: usize) -> usize {
        let Some(back) = &self.back else { return at };
        let byte = byte_at(&self.tex, at);
        let line = self.tex[..byte].matches('\n').count();
        // A line the class alone needs goes by the one before it.
        let known = back[..(line + 1).min(back.len())].iter().rev();
        known.flatten().next().copied().unwrap_or(0)
    }

    /// The other way: the line of the TeX that UTF-16 `at` of the play is on.
    pub fn there(&self, at: usize) -> usize {
        let Some(back) = &self.back else { return at };
        let on = |(_, from): &(usize, &Option<usize>)| from.is_some_and(|f| f <= at);
        let line = back.iter().enumerate().rfind(on).map_or(0, |(i, _)| i);
        let byte: usize = self
            .tex
            .split_inclusive('\n')
            .take(line)
            .map(str::len)
            .sum();
        unit_at(&self.tex, byte)
    }
}

/// The acts and scenes, each from its heading to its last line.
pub fn units(text: &str) -> Vec<Unit> {
    let play = read(text);
    let mut n = Count::default();
    // Where a unit ends: at a heading of any kind, an act at the next act or
    // section.
    let ends = |i: usize, act: bool| {
        let next = play.blocks[i + 1..].iter().position(|b| match b.kind {
            Kind::Act { .. } | Kind::Section { .. } => true,
            Kind::Scene { .. } => !act,
            _ => false,
        });
        let to = next.map_or(play.blocks.len(), |k| i + 1 + k);
        let mut body = play.blocks[i..to].iter().rev();
        body.find(|b| !matches!(b.kind, Kind::Blank))
            .map_or(i, |b| b.span.end)
    };
    let mut out = Vec::new();
    for (i, b) in play.blocks.iter().enumerate() {
        let (kind, label, title) = match &b.kind {
            Kind::Act { title } => (UnitKind::Act, n.act(), title),
            Kind::Scene {
                label,
                place,
                prologue,
            } => {
                let own = label.clone().map(|l| plain(&text[l]));
                (UnitKind::Scene, n.scene(own, *prologue), place)
            }
            _ => continue,
        };
        let span = b.span.start..ends(i, kind == UnitKind::Act);
        let said =
            |b: &&dakt::Block| span.contains(&b.span.start) && matches!(b.kind, Kind::Line { .. });
        out.push(Unit {
            kind,
            hidden: false,
            lines: if kind == UnitKind::Act {
                0
            } else {
                play.blocks.iter().filter(said).count()
            },
            label,
            title: plain(text[title.clone()].trim()),
            span,
        });
    }
    out
}

/// Who is who: the TeX's alias for each, and the name the page and what is
/// kept beside the text have. None in an old play, whose aliases are its own.
pub struct Names(Vec<(String, String)>);

impl Names {
    pub fn of(tex: &AsTex) -> Names {
        if tex.back.is_none() {
            return Names(Vec::new());
        }
        let cast = Doc::new(&tex.tex).cast.characters;
        Names(cast.into_iter().map(|c| (c.alias, c.script)).collect())
    }

    pub fn alias(&self, name: &str) -> String {
        let found = self.0.iter().find(|(_, n)| n == name);
        found.map_or(name, |(a, _)| a).to_string()
    }

    pub fn name(&self, alias: &str) -> String {
        let found = self.0.iter().find(|(a, _)| a == alias);
        found.map_or(alias, |(_, n)| n).to_string()
    }

    /// What is kept beside the play, by the TeX's aliases.
    pub fn side(&self, side: &Sidecar) -> Sidecar {
        let mut side = side.clone();
        for (alias, name) in &self.0 {
            side.rename(name, alias);
        }
        side
    }
}

/// The notes with their places as the play's TeX has them, for the copies
/// that are made of it.
pub fn notes_there(text: &str, tex: &AsTex, notes: &Notes) -> Notes {
    let mut notes = notes.clone();
    let index = Index::new(text);
    for n in &mut notes.list {
        n.line = index.anchor(n).map(|a| {
            let at = tex.there(unit_at(text, a.range.start));
            let to = byte_at(&tex.tex, at);
            tex.tex[..to].matches('\n').count() + 1
        });
    }
    notes
}

/// Where the line at UTF-16 `at` ends.
pub fn line_end(text: &str, at: usize) -> usize {
    let from = byte_at(text, at);
    let to = text[from..].find('\n').map_or(text.len(), |n| from + n);
    unit_at(text, to)
}

/// The id of the `.dakt` scene whose heading is at UTF-16 `at` of `text`, by
/// which what is kept beside the text finds it; with `make`, one without an
/// id is given it, in the file. The file may be a few letters behind `text`.
pub fn id_at(path: &Path, text: &str, at: usize, make: bool) -> anyhow::Result<Option<String>> {
    let at = byte_at(text, at);
    disk::change(path, |pack| {
        let there = disk::moved(text, &pack.text, &[at])[0];
        let Some(at) = there.filter(|p| pack.text[*p..].starts_with('#')) else {
            anyhow::ensure!(
                !make,
                "{}",
                lang::l(
                    "Sahne daha kaydedilmedi; bir an sonra yine dene.",
                    "The scene isn't saved yet; try again in a moment."
                )
            );
            return Ok(None);
        };
        let ids = &mut pack.data.ids;
        if let Some(t) = ids.iter().find(|t| t.at == at) {
            return Ok(Some(t.what.clone()));
        }
        if !make {
            return Ok(None);
        }
        let new = (1..)
            .map(|n| format!("k{n}"))
            .find(|id| ids.iter().all(|t| t.what != *id))
            .unwrap_or_default();
        ids.push(dakt::Tied {
            at,
            what: new.clone(),
        });
        ids.sort_by_key(|t| t.at);
        Ok(Some(new))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::view;

    const OLD: &str = include_str!("../../examples/ornek-oyun.tex");

    fn cut(text: &str, from: usize, to: usize) -> String {
        let s: Vec<u16> = text.encode_utf16().collect();
        String::from_utf16(&s[from..to]).unwrap()
    }

    /// The page says of the new play what it says of the old: the same
    /// lines, by the same people, with the PDF's numbers, under one outline.
    #[test]
    fn it_reads_as_the_old_page_does() {
        lang::set(lang::Lang::Tr);
        let new = dakt::from_tex(OLD);
        let (was, is) = (view(OLD), page(&new.text));
        let said = |v: &View| -> Vec<(Option<usize>, Option<String>)> {
            let who = |b: &Block| {
                let c = v.cast.iter().find(|c| Some(&c.alias) == b.alias.as_ref());
                c.map(|c| c.name.clone())
            };
            let lines = v.blocks.iter().filter(|b| b.number.is_some());
            lines.map(|b| (b.number, who(b))).collect()
        };
        assert_eq!(said(&was), said(&is));
        let heads = |v: &View| -> Vec<(u8, String)> {
            v.heads.iter().map(|h| (h.depth, h.label.clone())).collect()
        };
        assert_eq!(heads(&was), heads(&is));
    }

    #[test]
    fn nothing_stands_in_for_anything() {
        let text = "Kar\n\nKişiler:\nADA — Köy öğretmeni\n\n## Meydan\n\n(Rüzgâr.)\nADA: Kar *yine* yağıyor. (susar) 😀 \\*\nKEMAL: Kim o?\n";
        let v = page(text);
        for b in &v.blocks {
            for m in &b.marks {
                assert!(m.label.is_none() || m.cls == "count", "{m:?}");
                assert!(b.from <= m.from && m.to <= b.to, "{m:?} in {b:?}");
            }
        }
        let of = |cls: &str| -> Vec<String> {
            let marks = v.blocks.iter().flat_map(|b| &b.marks);
            marks
                .filter(|m| m.cls == cls)
                .map(|m| cut(text, m.from, m.to))
                .collect()
        };
        assert_eq!(of("name"), ["ADA", "ADA:"]);
        assert_eq!(of("asks"), ["KEMAL"]);
        assert_eq!(of("dir"), ["(susar)"]);
        assert_eq!(of("em"), ["yine"]);
        assert_eq!(of("sign"), ["## ", "*", "*", "\\"]);
    }

    #[test]
    fn places_come_back_from_the_tex() {
        let dir = std::env::temp_dir().join(format!("dactile-page-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("oyun.dakt");
        let new = dakt::from_tex(OLD);
        dactile::file::write_play(&path, &new.text).unwrap();
        let tex = as_tex(&new.text, Some(&path)).unwrap();
        let v = view(&tex.tex);
        let heads = page(&new.text).heads;
        assert_eq!(v.heads.len(), heads.len());
        for (a, b) in v.heads.iter().zip(&heads) {
            assert_eq!(tex.back(a.from), b.from, "{}", b.label);
            assert_eq!(tex.there(b.from), a.from, "{}", b.label);
        }
        // A scene's id is made once, and found by where it is.
        let at = heads.last().unwrap().from;
        assert_eq!(id_at(&path, &new.text, at, false).unwrap(), None);
        let id = id_at(&path, &new.text, at, true).unwrap();
        assert_eq!(id.as_deref(), Some("k1"));
        let on = format!("Yeni {}", new.text);
        assert_eq!(id_at(&path, &on, at + 5, false).unwrap(), id);
        // An old play is its own TeX.
        assert_eq!(as_tex(OLD, None).unwrap().back(77), 77);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The cards, moving one, the notes' places and the people's names.
    #[test]
    fn what_reads_tex_reads_it_by_the_page() {
        lang::set(lang::Lang::Tr);
        let text = "Kar\n\nKişiler:\nADA\nBARAN\n\n# Bir\n\n## Köprü\nADA: Kapı *açık*.\n\n## Yol\n(Kar.)\nBARAN: Rüzgâr.\n";
        let cards = crate::play::board(text);
        let said: Vec<_> = cards
            .iter()
            .map(|c| (c.label.as_str(), c.title.as_str(), c.lines))
            .collect();
        assert_eq!(
            said,
            [
                ("I. Perde", "Bir", 0),
                ("Sahne 1", "Köprü", 1),
                ("Sahne 2", "Yol", 1)
            ]
        );
        let c = crate::play::relocate(text, 2, 1).unwrap();
        let (from, to) = (byte_at(text, c.from), byte_at(text, c.to));
        let after = format!("{}{}{}", &text[..from], c.insert, &text[to..]);
        assert!(
            after.ends_with(
                "# Bir\n\n## Yol\n(Kar.)\nBARAN: Rüzgâr.\n\n## Köprü\nADA: Kapı *açık*.\n"
            ),
            "{after}"
        );

        let path = std::env::temp_dir().join(format!("dactile-yok-{}.dakt", std::process::id()));
        let tex = as_tex(text, Some(&path)).unwrap();
        let mut notes = Notes::default();
        crate::notes::add(&mut notes, text, 0, "Ada", "“Rüzgâr” az").unwrap();
        let line = notes_there(text, &tex, &notes).list[0].line.unwrap();
        assert!(tex.tex.lines().nth(line - 1).unwrap().ends_with("Rüzgâr."));

        let names = Names::of(&tex);
        let alias = names.alias("BARAN");
        assert_ne!(alias, "BARAN");
        assert_eq!(names.name(&alias), "BARAN");
        // A correction is words for words, never another shape.
        crate::notes::paste(
            &mut notes,
            "10: “Kapı” → “Kapı 100% (tam)”\n11: “Yol” → “Yol\\n# Son”",
            "Okur",
        );
        let made = crate::notes::fix(&mut notes, text, 1).unwrap();
        assert_eq!(made[0].insert, " 100% (tam)");
    }
}
