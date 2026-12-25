//! The PDF Typst makes of a play: an experiment beside XeLaTeX's, with
//! nothing to install, as Typst is built in. The core writes the source
//! (`dactile::typst`); here it is set and saved. It sees that one source and
//! the computer's fonts, and no other file.

use dactile::lang::l;
use dactile_backend::Res;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, Source};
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

/// Typst source as a PDF's bytes.
fn set(source: String) -> Result<Vec<u8>, String> {
    let world = Play {
        library: LazyHash::new(Library::default()),
        source: Source::detached(source),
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
    // What it remembers for the next time, not for ever.
    typst::comemo::evict(5);
    pdf
}

/// Where a site's play has its PDF here, as the site's own files do.
fn here(play: &Path) -> Result<PathBuf, String> {
    let dir = dactile::build::cache()
        .map_err(|e| e.to_string())?
        .join("site");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(play.file_name().unwrap_or_default()))
}

/// What the window is told: where the PDF is, and what of the play was left
/// as it is written.
#[derive(Debug, Serialize)]
pub struct Built {
    path: String,
    left: String,
}

fn build(play: &Path, text: &str) -> Res<Built> {
    let made = dactile::typst::source(text);
    let pdf = set(made.source)?;
    let out = dactile::typst::target(play);
    dactile::file::write_atomic_bytes(&out, &pdf).map_err(|e| format!("{e:#}"))?;
    Ok(Built {
        path: out.display().to_string(),
        left: dactile::typst::said(&made.left),
    })
}

/// That Typst is here; the browser's stand-in says it isn't.
#[tauri::command]
pub fn has_typst() -> bool {
    true
}

/// The play as it stands on the page, set by Typst and opened: beside the
/// play, or, for a site's (`site`), in this computer's cache.
#[tauri::command]
pub async fn typst_pdf(path: String, text: String, site: bool) -> Res<Built> {
    tauri::async_runtime::spawn_blocking(move || {
        let play = PathBuf::from(path);
        let play = if site { here(&play)? } else { play };
        // A fault in the typesetter is this PDF's, not the window's.
        let built = std::panic::catch_unwind(|| build(&play, &text)).map_err(|_| {
            l("Typst bu oyunda takıldı.", "Typst failed on this play.").to_string()
        })??;
        dactile::build::launch(Path::new(&built.path)).map_err(|e| e.to_string())?;
        Ok(built)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_is_set() {
        let text = include_str!("../../../examples/ornek-oyun.tex");
        let dir = std::env::temp_dir().join(format!("dactile-typst-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (mode, to) in [("draft", "[draft]"), ("final", "[final]")] {
            let play = dir.join(format!("{mode}.tex"));
            let built = build(&play, &text.replacen("[draft]", to, 1)).unwrap();
            assert_eq!(built.left, "");
            let pdf = std::fs::read(&built.path).unwrap();
            assert!(pdf.starts_with(b"%PDF"));
            assert!(built.path.ends_with(" - typst.pdf"));
        }
        std::fs::remove_dir_all(&dir).unwrap();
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
        assert!(set(made.source).unwrap().starts_with(b"%PDF"));
    }
}
