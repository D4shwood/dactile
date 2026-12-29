//! Spelling, as the terminal app checks it: the Turkish Hunspell
//! dictionary, the characters' names and the play's own words (kept in its
//! `.dactile.toml`). Only the words of the blocks in sight are checked.

use crate::view::{byte_at, unit_at};
use dactile::cast as dcast;
use dactile::render::Doc;
use dactile::spell::{self, Speller};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

/// The dictionary, loaded once in the background; why not, when it isn't.
pub type Shared = Arc<OnceLock<Result<Speller, String>>>;

/// The computer's own dictionary, or else `carried`: the zip the desktop has
/// in it.
pub fn load(into: Shared, carried: Option<&'static [u8]>) {
    std::thread::spawn(move || {
        let r = match (spell::find(), carried) {
            (Some((aff, dic)), _) => Speller::load(&aff, &dic).map_err(|e| format!("{e:#}")),
            (None, Some(zip)) => Speller::unpack(zip).map_err(|e| format!("{e:#}")),
            (None, None) => Err(dactile::lang::l(
                "Türkçe sözlük bulunamadı (tr_TR.aff/.dic): paru -S hunspell-tr ile kurulabilir.",
                "No Turkish dictionary (tr_TR.aff/.dic): install hunspell-tr.",
            )
            .to_string()),
        };
        let _ = into.set(r);
    });
}

/// What counts as spelt right besides the dictionary, and what was asked.
#[derive(Default)]
pub struct Known {
    /// The play's own words (`.dactile.toml`), lower case.
    pub words: HashSet<String>,
    cache: HashMap<String, bool>,
}

impl Known {
    pub fn set_words(&mut self, words: &[String]) {
        self.words = words.iter().map(|w| dcast::lower_tr(w)).collect();
        self.cache.clear();
    }
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Checked {
    Loading,
    Missing { why: String },
    Words { ranges: Vec<(usize, usize)> },
}

/// The misspelt words of the blocks between UTF-16 offsets `from` and `to`.
pub fn misspelt(sp: &Shared, known: &mut Known, text: &str, from: usize, to: usize) -> Checked {
    // The dictionary is Turkish: in an English play it would mark every word.
    if dactile::lang::of_text(text) == dactile::lang::Lang::En {
        return Checked::Words { ranges: Vec::new() };
    }
    let sp = match sp.get() {
        None => return Checked::Loading,
        Some(Err(why)) => return Checked::Missing { why: why.clone() },
        Some(Ok(s)) => s,
    };
    let (a, b) = (byte_at(text, from), byte_at(text, to));
    let sight = |span: &Range<usize>| span.end >= a && span.start <= b;
    let (names, words): (Vec<String>, Vec<Vec<Range<usize>>>) = if dactile::dakt::is_text(text) {
        let play = dactile::dakt::read(text);
        let names = play.people.iter().flat_map(|p| {
            let full = p.full.as_deref().unwrap_or("");
            format!("{} {full}", p.name)
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>()
        });
        let blocks = play.blocks.iter().filter(|b| sight(&b.span));
        (
            names.collect(),
            blocks.map(|b| spell::page_words(text, b)).collect(),
        )
    } else {
        let doc = Doc::new(text);
        let blocks = doc.body.clone().filter(|i| sight(&doc.blocks[*i].span));
        (
            spell::cast_words(&doc.cast).into_iter().collect(),
            blocks.map(|i| spell::words(text, &doc, i)).collect(),
        )
    };
    let names: HashSet<String> = names.iter().map(|w| dcast::lower_tr(w)).collect();
    let mut ranges = Vec::new();
    for words in words {
        for r in words {
            let w = &text[r.clone()];
            let ok = match known.cache.get(w) {
                Some(&ok) => ok,
                None => {
                    let lower = dcast::lower_tr(w);
                    let stem = lower.split(['\'', '’']).next().unwrap_or("");
                    let ok = names.contains(&lower)
                        || names.contains(stem)
                        || known.words.contains(&lower)
                        || known.words.contains(stem)
                        || sp.check(w);
                    // Names change with the play: only the dictionary's
                    // answers are kept.
                    if !names.contains(&lower) && !names.contains(stem) {
                        known.cache.insert(w.to_string(), ok);
                    }
                    ok
                }
            };
            if !ok {
                ranges.push((unit_at(text, r.start), unit_at(text, r.end)));
            }
        }
    }
    Checked::Words { ranges }
}

pub fn suggest(sp: &Shared, word: &str) -> Vec<String> {
    match sp.get() {
        Some(Ok(s)) => {
            // "durdu" and "Durdu" are one suggestion: the one first given.
            let mut seen = HashSet::new();
            s.suggest(word)
                .into_iter()
                .filter(|w| seen.insert(dcast::lower_tr(w)))
                .take(8)
                .collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    #[test]
    fn an_english_play_is_not_held_to_the_turkish_dictionary() {
        let text = "\\begin{document}\nThe snow has not stopped.\n\\end{document}\n";
        // No dictionary was looked for: a Turkish play would still wait.
        let sp = Shared::default();
        let got = misspelt(&sp, &mut Known::default(), text, 0, text.len());
        assert!(matches!(got, Checked::Words { ranges } if ranges.is_empty()));
        let got = misspelt(&sp, &mut Known::default(), PLAY, 0, 100);
        assert!(matches!(got, Checked::Loading));
    }

    #[test]
    #[ignore] // loads the dictionary: seconds
    fn a_made_up_word_is_marked_and_a_name_is_not() {
        let Some((aff, dic)) = spell::find() else {
            return; // no dictionary here
        };
        let sp: Shared = Default::default();
        let _ = sp.set(Ok(Speller::load(&aff, &dic).unwrap()));
        let text = PLAY.replacen("taş durdu", "taş dzrdu", 1);
        let units = text.encode_utf16().count();
        let mut known = Known::default();
        let Checked::Words { ranges } = misspelt(&sp, &mut known, &text, 0, units) else {
            panic!("not checked");
        };
        let all: Vec<u16> = text.encode_utf16().collect();
        let words: Vec<String> = ranges
            .iter()
            .map(|&(a, b)| String::from_utf16(&all[a..b]).unwrap())
            .collect();
        assert!(words.contains(&"dzrdu".to_string()), "{words:?}");
        known.set_words(&["dzrdu".into()]);
        let Checked::Words { ranges } = misspelt(&sp, &mut known, &text, 0, units) else {
            panic!("not checked");
        };
        assert_eq!(ranges.len(), words.len() - 1);
    }
}
