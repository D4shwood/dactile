//! The menu a backslash (or Ctrl+K, or a `#` at a line's start) opens: core's
//! `complete`, ranked for what has been typed, with offsets in UTF-16 units.

use dactile::complete::{self, Action, Group};
use dactile::render::Doc;
use dactile::{info, source};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Item {
    pub key: String,
    pub label: String,
    /// "scene" (characters in this scene), "character", "command", "macro".
    #[ts(type = "\"scene\" | \"character\" | \"command\" | \"macro\"")]
    pub group: &'static str,
    /// "insert", or a form to open: "character".
    #[ts(type = "\"insert\" | \"character\"")]
    pub action: &'static str,
    pub text: String,
    /// Where the cursor goes in `text`.
    pub cursor: usize,
}

fn group(g: Group) -> &'static str {
    match g {
        Group::InScene => "scene",
        Group::Character => "character",
        Group::Command => "command",
        Group::Macro => "macro",
    }
}

fn item(it: complete::Item) -> Item {
    let (action, text, cursor) = match it.action {
        Action::Insert { text, cursor } => {
            let cursor = text[..cursor].encode_utf16().count();
            ("insert", text, cursor)
        }
        Action::NewCharacter => ("character", String::new(), 0),
    };
    Item {
        key: it.key,
        label: it.label,
        group: group(it.group),
        action,
        text,
        cursor,
    }
}

/// What can follow `\` (or `#`, with `hash`) at UTF-16 offset `at`, for
/// `query`, best first.
pub fn items(text: &str, at: usize, query: &str, hash: bool) -> Vec<Item> {
    let all = if hash {
        complete::headings(source::line_ending(text))
    } else {
        let doc = Doc::new(text);
        let byte = crate::view::byte_at(text, at);
        complete::items(&doc, doc.block_at(byte))
    };
    let mut found: Vec<Item> = complete::filter(&all, query)
        .into_iter()
        .take(60)
        .map(item)
        .collect();
    // A play whose class reads no #: its macros, the words in brackets.
    if info::has_option(text, "nohash") {
        for it in &mut found {
            if it.text == "#sahne " || it.text == "#perde " {
                it.text = format!("\\{}[]", it.text[1..].trim_end());
                it.cursor = it.text.len() - 1;
            }
        }
    }
    found
}

/// The verbs a `\xdo` direction usually starts with.
pub fn verbs(text: &str) -> Vec<String> {
    complete::verbs(&Doc::new(text), text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    #[test]
    fn a_name_comes_first_for_its_letters() {
        let at = PLAY.find("Amca, yine").unwrap();
        let at = PLAY[..at].encode_utf16().count();
        let found = items(PLAY, at, "se", false);
        assert_eq!(found[0].key, "se");
        assert_eq!(found[0].action, "insert");
        assert_eq!(found[0].text, "\\se ");
        assert_eq!(found[0].cursor, 4);
        let scene = |text: &str| {
            let it = items(text, 0, "sahne", true).swap_remove(0);
            (it.text, it.cursor)
        };
        assert_eq!(scene(PLAY), ("#sahne ".into(), 7));
        let plain = PLAY.replacen("[draft]", "[draft,nohash]", 1);
        assert_eq!(scene(&plain), ("\\sahne[]".into(), 7));
    }
}
