//! The `.dakt` play: what is on the page is what is in the file. No macros;
//! TeX and Typst are only ways of printing it.
//!
//! ```text
//! Kar Masalı
//! Yazan: Örnek Yazar
//!
//! Kişiler:
//! SELİN* — Köy öğretmeni            * a leading part, on the cover
//! OZAN (Ozan Usta) — Değirmenci     the name in the cast list
//! Köylüler:                         a group, its members indented
//!   KADIN
//! (HERKES)                          speaks, isn't in the cast list
//! Diğerleri: Askerler, köylüler
//!
//! # Önsöz                           # Notlar; both take `: a title`
//! # Kar Yağarken                    an act
//! ## Değirmen — Akşam               a scene; `## [2.1] Değirmen`
//! ## Önsahne: Meydan                a prologue
//!
//! (Işıklar açılır.)                 a direction
//! > Karlı bir dağ köyü. <           in the middle
//! > Rüzgârın sesi artar.            on the right
//!
//! SELİN: Amca, *yine* mi (susar) taş durdu?
//! Bir satır daha.                   her speech, up to an empty line
//! ===                               a new page
//! ```
//!
//! In a line `*italic*`, `**bold**`, `_underlined_`, `^[a footnote]` and, in
//! a speech, `(an aside)`. A line end is a line end; an indented line goes on
//! the block above it whatever it starts with. `\` before a mark makes it a
//! letter. Only who is in the cast list speaks: `Not: kar yağacak` is prose.

mod cover;
pub mod disk;
mod from_tex;
mod inline;
mod pack;
mod read;
mod to_tex;

pub use cover::{get_field, set_field};
pub use from_tex::{Converted, from_tex};
pub use inline::{Inline, Piece, inline, plain};
pub use pack::{Data, EXTENSION, Pack, Tied, is_id};
pub use read::{Block, Kind, Person, Play, read};
pub use to_tex::{Tex, to_tex};

use crate::info::PartLook;
use crate::typst::WORDS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a play calls itself: the first line of its title.
pub fn title(text: &str) -> String {
    let play = read(text);
    let title = play.field(text, "title").unwrap_or_default();
    plain(title.lines().next().unwrap_or_default())
}

/// Whether a play's text is in this format, not TeX: where the file's name
/// isn't at hand.
pub fn is_text(text: &str) -> bool {
    !text.contains("\\documentclass") && !text.contains("\\begin{document}")
}

/// How the play is printed: what a writer sets, not writes. Kept beside the
/// text in the package.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    /// A clean copy: no draft number, no line numbers.
    pub clean: bool,
    pub without_notes: bool,
    pub contents: bool,
    pub latin_cast: bool,
    pub without_cast: bool,
    /// The cast list stands before the preface and what else is above the play.
    pub cast_first: bool,
    /// The play goes on under the cast list, on its page.
    pub cast_runs_on: bool,
    /// left or right; empty is the middle.
    pub scene_align: String,
    pub font: String,
    pub font_size: String,
    pub cover: BTreeMap<String, PartLook>,
    pub cast: BTreeMap<String, PartLook>,
    /// The printed words the play has its own for ("acttitlename").
    pub words: BTreeMap<String, String>,
}

impl Look {
    /// One of the class's printed words, in the play's own if it has one.
    pub fn word(&self, name: &str) -> &str {
        self.words
            .get(name)
            .map(String::as_str)
            .or_else(|| WORDS.iter().find(|(n, _)| *n == name).map(|(_, w)| *w))
            .unwrap_or_default()
    }
}

/// The fields under the title: the class's name, then the words that ask for
/// it. The first two are what Dactile writes, in Turkish and in English.
const FIELDS: [(&str, &[&str]); 8] = [
    ("title", &["Oyun", "Play", "Başlık", "Title"]),
    ("author", &["Yazan", "By", "Yazar", "Author"]),
    ("editedby", &["Düzenleyen", "Edited by"]),
    ("draft", &["Taslak", "Draft"]),
    ("copyrightnotice", &["Telif", "Copyright"]),
    ("address", &["Adres", "Address"]),
    ("email", &["E-posta", "Email"]),
    ("telephone", &["Telefon", "Phone"]),
];
const PEOPLE: [&str; 3] = ["Kişiler", "Characters", "Cast"];
const OTHERS: [&str; 2] = ["Diğerleri", "Others"];
const PREFACE: [&str; 2] = ["Önsöz", "Preface"];
const NOTES: [&str; 4] = [
    "Notlar",
    "Notes",
    "Rejisöre Notlar",
    "Notes for the Director",
];
const PROLOGUE: [&str; 2] = ["Önsahne", "Prologue"];
const NEW_PAGE: &str = "===";

fn same(a: &str, b: &str) -> bool {
    crate::cast::lower_tr(a.trim()) == crate::cast::lower_tr(b)
        || a.trim().to_lowercase() == b.to_lowercase()
}

fn one_of(word: &str, words: &[&str]) -> bool {
    words.iter().any(|w| same(word, w))
}

fn field(word: &str) -> Option<&'static str> {
    FIELDS
        .iter()
        .find(|(_, words)| one_of(word, words))
        .map(|(name, _)| *name)
}

#[cfg(test)]
mod tests;
