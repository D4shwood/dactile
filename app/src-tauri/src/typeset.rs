//! The desktop's PDF of a play, made by Typst: nothing to install, as it is
//! built in. The core writes the source (`dactile::typst`); here it is set
//! and saved. It sees that one source and the computer's fonts, and no other
//! file. A play with TeX that Typst has no word for is XeLaTeX's, where there
//! is one.

use dactile::lang::l;
use dactile_backend::Res;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::layout::{Frame, FrameItem, Point};
use typst::syntax::{FileId, Source, Span};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_kit::fonts::FontStore;

/// The computer's fonts, looked for once.
fn fonts() -> &'static FontStore {
    static FONTS: OnceLock<FontStore> = OnceLock::new();
    FONTS.get_or_init(|| {
        let mut store = FontStore::new();
        store.extend(typst_kit::fonts::system());
        // The preview's, the same on every computer.
        let own: [&'static [u8]; 4] = [
            include_bytes!("../fonts/C059-Roman.otf"),
            include_bytes!("../fonts/C059-Italic.otf"),
            include_bytes!("../fonts/C059-Bold.otf"),
            include_bytes!("../fonts/C059-BdIta.otf"),
        ];
        store.extend(
            own.into_iter()
                .flat_map(|f| Font::iter(Bytes::new(f)))
                .map(|f| {
                    let info = f.info().clone();
                    (f, info)
                }),
        );
        store
    })
}

struct Play {
    library: LazyHash<Library>,
    source: Source,
}

impl World for Play {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        fonts().book()
    }
    fn main(&self) -> FileId {
        self.source.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.source.id() {
            Ok(self.source.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }
    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }
    fn font(&self, index: usize) -> Option<Font> {
        fonts().font(index)
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// Where a line of the play is in the PDF, or a part of it: the line, the
/// page (both from 1), and x, y, width and height in points from the page's
/// top left.
type Spot = (usize, usize, f32, f32, f32, f32);

/// What a line of text reaches above its baseline and below it, in its size.
const ABOVE: f32 = 0.75;
const BELOW: f32 = 0.25;

/// Walks the pages for the play's lines: Typst keeps, for each letter, where
/// in the source it came from.
struct Finder<'a> {
    made: &'a dactile::typst::Made,
    source: &'a Source,
    known: HashMap<Span, Option<usize>>,
    spots: Vec<Spot>,
}

impl Finder<'_> {
    fn line(&mut self, span: Span) -> Option<usize> {
        *self.known.entry(span).or_insert_with(|| {
            let at = self.source.find(span)?.range().start;
            self.made.line(at)
        })
    }

    fn walk(&mut self, frame: &Frame, page: usize, at: Point) {
        for (pos, item) in frame.items() {
            let pos = at + *pos;
            match item {
                FrameItem::Group(g) => {
                    let moved = Point::new(g.transform.tx, g.transform.ty);
                    self.walk(&g.frame, page, pos + moved);
                }
                FrameItem::Text(t) => {
                    let size = t.size.to_pt() as f32;
                    let (mut x, y) = (pos.x.to_pt() as f32, pos.y.to_pt() as f32);
                    for g in &t.glyphs {
                        let wide = g.x_advance.at(t.size).to_pt() as f32;
                        if let Some(line) = self.line(g.span.0) {
                            self.add(
                                line,
                                page,
                                x,
                                y - ABOVE * size,
                                wide,
                                (ABOVE + BELOW) * size,
                            );
                        }
                        x += wide;
                    }
                }
                _ => {}
            }
        }
    }

    /// A letter: with the one before it, if it goes on from there.
    fn add(&mut self, line: usize, page: usize, x: f32, y: f32, w: f32, h: f32) {
        if let Some(last) = self.spots.last_mut()
            && (last.0, last.1, last.3, last.5) == (line, page, y, h)
            && (x - (last.2 + last.4)).abs() < h
        {
            last.4 = x + w - last.2;
        } else {
            self.spots.push((line, page, x, y, w, h));
        }
    }
}

struct Set {
    pdf: Vec<u8>,
    pages: usize,
    spots: Vec<Spot>,
}

/// The play's Typst source as a PDF.
fn set(made: &dactile::typst::Made) -> Result<Set, String> {
    let world = Play {
        library: LazyHash::new(Library::default()),
        source: Source::detached(made.source.as_str()),
    };
    let first = |errors: &[typst::diag::SourceDiagnostic]| {
        format!(
            "Typst: {}",
            errors.first().map_or("?", |e| e.message.as_str())
        )
    };
    let document = typst::compile::<typst_layout::PagedDocument>(&world)
        .output
        .map_err(|e| first(&e))?;
    let options = typst_pdf::PdfOptions {
        // The tags make a long play's file three times its size.
        tagged: false,
        ..Default::default()
    };
    let pdf = typst_pdf::pdf(&document, &options).map_err(|e| first(&e));
    let mut finder = Finder {
        made,
        source: &world.source,
        known: HashMap::new(),
        spots: Vec::new(),
    };
    for (i, page) in document.pages().iter().enumerate() {
        finder.walk(&page.frame, i + 1, Point::zero());
    }
    // What it remembers for the next time, not for ever.
    typst::comemo::evict(5);
    Ok(Set {
        pdf: pdf?,
        pages: document.pages().len(),
        spots: finder.spots,
    })
}

/// `set`, where a fault in the typesetter is this PDF's, not the window's.
fn safe(made: &dactile::typst::Made) -> Result<Set, String> {
    std::panic::catch_unwind(|| set(made)).unwrap_or_else(|_| {
        Err(l("Typst bu oyunda takıldı.", "Typst failed on this play.").to_string())
    })
}

/// What the backend makes from a play (the actors' copies, the one with
/// notes, the scene table) is set here too.
pub fn offer() {
    dactile::typst::set_by(|made| safe(made).map(|s| s.pdf));
}

/// A play's own place in the cache, in `of`: apart from another play of the
/// same name.
fn here(play: &Path, of: &str) -> Result<PathBuf, String> {
    use std::hash::{Hash, Hasher};
    let mut hash = std::hash::DefaultHasher::new();
    play.hash(&mut hash);
    let cache = if cfg!(test) {
        // The tests' plays stay out of the user's.
        std::env::temp_dir().join("dactile-test-cache")
    } else {
        dactile::build::cache().map_err(|e| e.to_string())?
    };
    let dir = cache.join(of).join(format!("{:016x}", hash.finish()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(play.file_name().unwrap_or_default()))
}

/// What the window is told.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Typeset {
    Built {
        /// The play's PDF, to print and to send: Times, for fewer pages.
        pdf: String,
        copies: usize,
        /// What the window shows, in the screen's font: `pdf` itself for a
        /// play with a font of its own. `pages` and `spots` are this one's.
        shown: String,
        pages: usize,
        seconds: f32,
        spots: Vec<Spot>,
        /// What of the play was left as it is written.
        left: String,
    },
    /// Not made: it is for XeLaTeX, because of `left`.
    Tex { left: String },
}

/// Sets `play` as it stands in `text`. `tex`: XeLaTeX can be had instead.
fn build(play: &Path, text: &str, tex: bool) -> Res<Typeset> {
    if !dactile::dakt::disk::is(play) {
        return build_tex(play, text, tex);
    }
    // Typst has a word for all that is in a `.dakt`.
    let its = dactile::dakt::disk::tex_of(play, text).map_err(|e| format!("{e:#}"))?;
    let mut made = build_tex(play, &its.text, false)?;
    if let Typeset::Built { spots, .. } = &mut made {
        // Its lines are the play's, not the TeX's.
        spots.retain_mut(|s| {
            let line = its.lines.get(s.0.wrapping_sub(1)).copied().flatten();
            s.0 = line.map_or(0, |l| l + 1);
            line.is_some()
        });
    }
    Ok(made)
}

fn build_tex(play: &Path, text: &str, tex: bool) -> Res<Typeset> {
    let start = Instant::now();
    let made = dactile::typst::source(text);
    let mut left = dactile::typst::said(&made.left);
    // A class of the play's own comes before Dactile's, and only TeX reads it.
    if left.is_empty() && play.with_file_name("tiyatro.cls").exists() {
        left = "tiyatro.cls".into();
    }
    if tex && !left.is_empty() {
        return Ok(Typeset::Tex { left });
    }
    let preview = dactile::typst::preview(text);
    let (set, preview) = std::thread::scope(|s| {
        let other = s.spawn(|| preview.as_ref().map(safe));
        (safe(&made), other.join().ok().flatten())
    });
    let set = match set {
        Ok(set) => set,
        Err(left) if tex => return Ok(Typeset::Tex { left }),
        Err(e) => return Err(e),
    };
    let pdf = dactile::build::pdf_path(play);
    dactile::file::write_atomic_bytes(&pdf, &set.pdf).map_err(|e| format!("{e:#}"))?;
    // The copy is what counts: without a preview, it is shown itself.
    let copies = set.pages;
    let (shown, set) = match preview {
        Some(Ok(p)) => {
            let to = dactile::build::pdf_path(&here(play, "preview")?);
            dactile::file::write_atomic_bytes(&to, &p.pdf).map_err(|e| format!("{e:#}"))?;
            (to, p)
        }
        _ => (pdf.clone(), set),
    };
    Ok(Typeset::Built {
        pdf: pdf.display().to_string(),
        copies,
        shown: shown.display().to_string(),
        pages: set.pages,
        seconds: start.elapsed().as_secs_f32(),
        spots: set.spots,
        left,
    })
}

/// That Typst is here; the browser's stand-in says it isn't.
#[tauri::command]
pub fn has_typst() -> bool {
    true
}

/// The play as it stands on the page, set by Typst: beside the play, or, for
/// a site's (`site`), in this computer's cache. The site always has XeLaTeX.
#[tauri::command]
pub async fn typst_build(path: String, text: String, site: bool) -> Res<Typeset> {
    tauri::async_runtime::spawn_blocking(move || {
        let play = PathBuf::from(path);
        let play = if site { here(&play, "site")? } else { play };
        build(&play, &text, site || dactile::build::has_tex())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../examples/ornek-oyun.tex");

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dactile-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_example_is_set() {
        let dir = folder("typst");
        // As many pages as the class makes of it: tex/test/run.sh asks XeLaTeX
        // for the same numbers, so the two looks don't part unseen.
        let class: HashMap<&str, &str> = include_str!("../../../tex/test/pages.txt")
            .lines()
            .filter_map(|l| l.split_once(' '))
            .collect();
        for (mode, to) in [("draft", "[draft]"), ("final", "[final]")] {
            let play = dir.join(format!("{mode}.tex"));
            let text = EXAMPLE.replacen("[draft]", to, 1);
            let Typeset::Built {
                pdf, left, copies, ..
            } = build(&play, &text, true).unwrap()
            else {
                panic!("not for XeLaTeX");
            };
            assert_eq!(left, "");
            assert_eq!(copies.to_string(), class[mode], "{mode}: pages");
            assert_eq!(Path::new(&pdf), dir.join(format!("{mode}.pdf")));
            assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A `.dakt` play is set too, and its places are its own lines.
    #[test]
    fn the_new_format_is_set_as_it_is_written() {
        let dir = folder("dakt");
        let play = dir.join("oyun.dakt");
        let text = "Kar Masalı\nYazan: Ada Yıldız\n\nKişiler:\nADA\nBARAN\n\n# \n## Değirmen\n\nADA: Kapıyı kim açtı?\nBARAN: (güler) Rüzgâr.\n";
        let Typeset::Built { spots, .. } = build(&play, text, true).unwrap() else {
            panic!("for TeX");
        };
        let said = |s: &str| text.lines().position(|l| l.starts_with(s)).unwrap() + 1;
        for line in [said("ADA: "), said("BARAN: ")] {
            assert!(
                format!("{spots:?}").contains(&line.to_string()),
                "{spots:?}"
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The screen's in Schoolbook, the copy to print in Times and no longer;
    /// a play with a font of its own is one PDF.
    #[test]
    fn the_preview_has_its_own_font() {
        let dir = folder("preview");
        let play = dir.join("oyun.tex");
        let made = |text: &str| match build(&play, text, true).unwrap() {
            Typeset::Built {
                pdf,
                copies,
                shown,
                pages,
                ..
            } => (pdf, copies, shown, pages),
            Typeset::Tex { left } => panic!("{left}"),
        };
        let names = |path: &str, font: &str| {
            let bytes = std::fs::read(path).unwrap();
            bytes.windows(font.len()).any(|w| w == font.as_bytes())
        };
        let (pdf, copies, shown, pages) = made(EXAMPLE);
        assert_ne!(pdf, shown);
        assert!(copies <= pages, "{copies} {pages}");
        assert!(names(&shown, "C059-Roman") && !names(&pdf, "C059"));
        std::fs::remove_dir_all(Path::new(&shown).parent().unwrap()).unwrap();

        let own = EXAMPLE.replacen(
            "\\begin{document}",
            "\\playfont{DejaVu Serif}\n\\begin{document}",
            1,
        );
        let (pdf, copies, shown, pages) = made(&own);
        assert_eq!((pdf, copies), (shown, pages));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn what_typst_doesnt_know_is_for_tex() {
        let dir = folder("for-tex");
        let play = dir.join("oyun.tex");
        let text = EXAMPLE.replacen(
            "\\end{document}",
            "\\rotatebox{90}{Yan}\n\\end{document}",
            1,
        );
        let Typeset::Tex { left } = build(&play, &text, true).unwrap() else {
            panic!("set by Typst");
        };
        assert!(left.contains("rotatebox"), "{left}");
        assert!(!dir.join("oyun.pdf").exists());
        // With no XeLaTeX about, it is made all the same.
        let made = build(&play, &text, false).unwrap();
        assert!(matches!(made, Typeset::Built { left, .. } if left.contains("rotatebox")));
        std::fs::write(dir.join("tiyatro.cls"), "").unwrap();
        assert!(matches!(
            build(&play, EXAMPLE, true).unwrap(),
            Typeset::Tex { .. }
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An actor's copies, one with notes and the scene table of the example:
    /// they are set, and `DACTILE_COPIES_OUT` keeps them to be looked at.
    #[test]
    fn what_is_made_from_a_play_is_set() {
        use dactile::casting::{self, CopyKind};
        let out = std::env::var("DACTILE_COPIES_OUT").map(PathBuf::from);
        let keep = |name: &str, made: dactile::typst::Made| {
            assert_eq!(made.left, []);
            let set = set(&made).unwrap_or_else(|e| panic!("{name}: {e}"));
            if let Ok(out) = &out {
                std::fs::create_dir_all(out).unwrap();
                std::fs::write(out.join(format!("{name}.pdf")), &set.pdf).unwrap();
            }
            set
        };
        let doc = dactile::render::Doc::new(EXAMPLE);
        let stage = dactile::stage::read(EXAMPLE, &doc, &[]);
        let table = casting::table(EXAMPLE, &doc, &stage);
        let mut side = dactile::sidecar::Sidecar::default();
        side.castings.push(dactile::sidecar::Casting {
            name: "A".into(),
            actors: [("oz".to_string(), "Deniz Ak".to_string())].into(),
        });
        keep("tablo", dactile::typst::table(&doc, EXAMPLE, &side, &table));
        for copy in &mut casting::copies(&doc, &side, &table) {
            for (kind, word) in [
                (CopyKind::Full, "tam"),
                (CopyKind::Rehearsal, "prova"),
                (CopyKind::Light, "hafif"),
            ] {
                copy.kind = kind;
                let made = dactile::typst::copy(EXAMPLE, &doc, &stage, &table, 130, copy);
                keep(&format!("{}-{word}", copy.aliases.join("-")), made);
            }
        }
        let mut md = String::from("- [ ] 5 · **Ece** · Kapakta bir not.\n");
        for (i, l) in EXAMPLE.lines().enumerate() {
            if ["\\se ", "\\oz ", "#sahne", "\\stagedir", "\\action"]
                .iter()
                .any(|a| l.starts_with(a))
            {
                md.push_str(&format!(
                    "- [ ] {} · **Deniz Ak** · Burada ritim düşüyor; R3'e bak, söz bir önceki replikle çakışıyor.\n  - **Ece**: Olur, R1 ile birlikte düşünelim.\n",
                    i + 1
                ));
            }
        }
        let listed = EXAMPLE.replacen("\\begin{document}", "\\icindekiler\n\\begin{document}", 1);
        let parts = [("Kar Masalı", EXAMPLE), ("İkinci Oyun", listed.as_str())];
        let book = dactile::typst::book(
            "Kış Oyunları",
            "Ada Yıldız",
            &parts,
            dactile::lang::Lang::Tr,
        );
        keep("kitap", book);
        let notes = dactile::notes::Notes::parse(&md);
        // Each line with three long ones: they stay on the page.
        let mut many = String::new();
        for (i, l) in EXAMPLE.lines().enumerate() {
            if ["\\se ", "\\oz ", "\\ih "].iter().any(|a| l.starts_with(a)) {
                let long = "Uzun bir not, satırlar boyunca sürer. ".repeat(9);
                for who in ["Ece", "Can", "Deniz Ak"] {
                    many.push_str(&format!("- [ ] {} · **{who}** · {long}\n", i + 1));
                }
            }
        }
        let many = dactile::notes::Notes::parse(&many);
        keep(
            "kalabalik",
            dactile::typst::with_notes(EXAMPLE, &doc, &many, false),
        );
        let set = keep(
            "notlu",
            dactile::typst::with_notes(EXAMPLE, &doc, &notes, false),
        );
        assert!(set.pages > 3);
    }

    /// Everything made from each play of a folder, read and not written; only
    /// numbers are said: `DACTILE_PLAYS=dir cargo test -p dactile-app -- --ignored
    /// each_play_of_a_folder --nocapture`.
    #[test]
    #[ignore]
    fn each_play_of_a_folder() {
        use dactile::{casting, dakt::disk, notes::Notes, sidecar::Sidecar};
        let dir = std::env::var("DACTILE_PLAYS").unwrap();
        let mut wrong = 0;
        let (mut folders, mut files) = (vec![PathBuf::from(dir)], Vec::new());
        while let Some(f) = folders.pop() {
            for p in std::fs::read_dir(f).unwrap().flatten().map(|e| e.path()) {
                if p.is_dir() {
                    folders.push(p);
                } else if dactile::library::is_play_file(&p) {
                    files.push(p);
                }
            }
        }
        assert!(!files.is_empty());
        for (n, play) in files.into_iter().enumerate() {
            let text = if disk::is(&play) {
                disk::load(&play).unwrap().tex().text
            } else {
                std::fs::read_to_string(&play).unwrap()
            };
            let doc = dactile::render::Doc::new(&text);
            let stage = dactile::stage::read(&text, &doc, &[]);
            let table = casting::table(&text, &doc, &stage);
            let side = Sidecar::default();
            let notes: String = text
                .lines()
                .enumerate()
                .filter(|(i, _)| i % 5 == 0)
                .map(|(i, _)| format!("- [ ] {} · **Ada** · Bir not, R3 gibi.\n", i + 1))
                .collect();
            let notes = Notes::parse(&notes);
            let mut all = vec![
                ("table", dactile::typst::table(&doc, &text, &side, &table)),
                (
                    "notes",
                    dactile::typst::with_notes(&text, &doc, &notes, false),
                ),
                (
                    "book",
                    dactile::typst::book(
                        "A",
                        "B",
                        &[("A", &text), ("B", &text)],
                        dactile::lang::Lang::Tr,
                    ),
                ),
            ];
            for copy in casting::copies(&doc, &side, &table).iter().take(3) {
                all.push((
                    "copy",
                    dactile::typst::copy(&text, &doc, &stage, &table, 130, copy),
                ));
            }
            for (what, made) in all {
                let start = Instant::now();
                match safe(&made) {
                    Ok(s) => println!(
                        "{n} {what}: {} pages, {} left, {:.1}s",
                        s.pages,
                        made.left.len(),
                        start.elapsed().as_secs_f32()
                    ),
                    Err(e) => {
                        wrong += 1;
                        println!("{n} {what}: {e}");
                    }
                }
            }
        }
        assert_eq!(wrong, 0);
    }

    /// Every line that is said is on a page, inside it and down it in order.
    #[test]
    fn the_lines_are_found_on_the_pages() {
        let made = dactile::typst::source(EXAMPLE);
        let set = set(&made).unwrap();
        let mut last = (0, 0.0);
        let mut found = 0;
        for (i, _) in EXAMPLE
            .lines()
            .enumerate()
            .skip_while(|(_, l)| !l.starts_with("#perde"))
            .filter(|(_, l)| ["\\se ", "\\oz ", "\\ih "].iter().any(|a| l.starts_with(a)))
        {
            let spot = set.spots.iter().find(|s| s.0 == i + 1);
            let spot = spot.unwrap_or_else(|| panic!("line {} isn't there", i + 1));
            assert!(spot.1 <= set.pages && spot.2 > 80.0 && spot.3 > 60.0 && spot.4 > 1.0);
            assert!((spot.1, spot.3) > last, "line {}: {spot:?} {last:?}", i + 1);
            last = (spot.1, spot.3);
            found += 1;
        }
        assert!(found > 5, "{found}");
    }

    /// Everything the look has a word for, at once: it must at least be set.
    #[test]
    fn a_play_with_all_of_it_is_set() {
        let text = r"\documentclass[draft]{tiyatro}
\title{Kar\\Masalı}
\author{Ada}
\editedby{Deniz}
\icindekiler
\dramatispersonae
\playfontsize{13}
\scenetitleflush[left]
\coverstyle{title}{align=left, size=LARGE, style=boldsmallcaps, before=1cm, after=12pt}
\karakter*[Ada][Bir kız]{ADA}{ad}
\karaktergrubu[Köylüler]{\gkarakter{BARAN}{ba}\gkarakter*{CEM}{ce}}
\digerkisiler{Çobanlar.}
\begin{document}
\maketitle
\kisiler*
#önsöz
Bir ``söz''.\dipnot{Not.}

\bigskip

#perde Bir\dipnot{Perde notu.}
#önsahne Yol
\girer{ad,ba}
\cikar{ad}
#sahne[1a] Ev\dipnot{Yer notu.}
\ad Birinci satır
ikinci satır \textbf{kalın} \textit{eğik} \textsc{küçük} x\textsuperscript{2} \beat
\addo\bado Gider.
\stagedir{Orta.}
\middir{Sağ \ic{iç}.}
\beat
\newpage
#notlar
Son.
\end{document}
";
        let made = dactile::typst::source(text);
        assert_eq!(made.left, []);
        assert!(set(&made).unwrap().pdf.starts_with(b"%PDF"));
    }
}
