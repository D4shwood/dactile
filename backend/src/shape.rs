//! A play's shape: its scenes with how long each runs and the colour it
//! wears, for the list beside the writing and the home screen; and the last
//! lines written, to go on from. A colour is kept as a summary is: in the
//! play's `.dactile.toml`, by the id at the scene's heading, never printed.

use crate::play::Change;
use crate::view::{byte_at, unit_at};
use dactile::cast::Cast;
use dactile::lex::{self, Inline, Kind};
use dactile::render::Doc;
use dactile::sidecar::{SCENE_COLORS, Sidecar};
use dactile::timing;
use serde::Serialize;
use std::ops::Range;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ScenePart {
    /// Where its heading starts, in UTF-16 units.
    pub at: usize,
    pub secs: u32,
    /// "3", or "Ön Sahne" for a prologue.
    pub label: String,
    pub place: String,
    /// The first line said in it.
    pub first: String,
    /// The colour chosen for it, "" for its own.
    pub color: String,
}

/// A stretch of the play as it is read: macros and marks left out.
fn plain(text: &str, range: Range<usize>, cast: &Cast) -> String {
    let mut out = String::new();
    for p in lex::inline(text, range, cast, true) {
        match p.kind {
            Inline::Text | Inline::Special | Inline::Raw => {
                out.push_str(&lex::printed(&text[p.span]));
            }
            Inline::Under { inner } | Inline::Wrap { inner, .. } => {
                out.push_str(&plain(text, inner, cast));
            }
            Inline::Ref(a) => out.push_str(&name(cast, &a)),
            Inline::Ic { inner } => {
                out.push('(');
                out.push_str(&plain(text, inner, cast));
                out.push(')');
            }
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The speaker's, as the page has it before the line.
fn script(cast: &Cast, alias: &str) -> String {
    cast.get(alias)
        .map_or_else(|| alias.to_string(), |c| c.script.clone())
}

/// A name inside a line or a direction.
fn name(cast: &Cast, alias: &str) -> String {
    cast.inline_name(alias).unwrap_or_else(|| alias.to_string())
}

pub fn list(text: &str, side: &Sidecar) -> Vec<ScenePart> {
    let doc = Doc::new(text);
    let wpm = side.wpm.unwrap_or(timing::WPM);
    doc.outline
        .scenes
        .iter()
        .map(|s| {
            let first = doc
                .blocks
                .iter()
                .take(doc.body.start + s.end)
                .skip(doc.body.start + s.block)
                .find_map(|b| match &b.kind {
                    Kind::Line { text: t, .. } => Some(plain(text, t.clone(), &doc.cast)),
                    _ => None,
                });
            ScenePart {
                at: unit_at(text, doc.blocks[doc.body.start + s.block].span.start),
                secs: timing::scene_secs(s, wpm),
                label: if s.prologue {
                    s.title()
                } else {
                    s.label.clone()
                },
                place: dactile::tex::unescape_text(s.place.trim()),
                first: first.unwrap_or_default(),
                color: side.color(s.id.as_deref()),
            }
        })
        .collect()
}

/// The colour for the scene whose heading is at `at`, "" for its own again:
/// the change to make when the heading had no id.
pub fn set_color(
    text: &str,
    at: usize,
    color: &str,
    play: &Path,
) -> anyhow::Result<Option<Change>> {
    anyhow::ensure!(
        color.is_empty() || SCENE_COLORS.contains(&color),
        "no such colour: {color}"
    );
    let Some((id, change)) = crate::summary::id_for(text, at, !color.is_empty()) else {
        return Ok(None);
    };
    let mut side = Sidecar::load(play)?;
    if color.is_empty() {
        side.colors.remove(&id);
    } else {
        side.colors.insert(id, color.to_string());
    }
    side.save(play)?;
    Ok(change)
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct LeftOff {
    /// "Sahne 2 — Meydan", "" outside the scenes.
    pub scene: String,
    /// Who, and what: no name for a direction. The last is where it stopped.
    pub lines: Vec<(String, String)>,
}

/// The few lines up to UTF-16 `at`, in its scene, or the scene's first ones
/// when it is at the heading; with no `at`, the play's first, where it opens.
pub fn left_off(text: &str, at: Option<usize>) -> LeftOff {
    const LINES: usize = 3;
    let doc = Doc::new(text);
    let to = at.map_or(0, |a| byte_at(text, a));
    let scenes = &doc.outline.scenes;
    let starts = |s: &dactile::outline::Scene| doc.blocks[doc.body.start + s.block].span.start;
    // Before the first scene (the cover, a preface) it is the first.
    let Some(scene) = scenes
        .iter()
        .rev()
        .find(|s| starts(s) <= to)
        .or(scenes.first())
    else {
        return LeftOff {
            scene: String::new(),
            lines: Vec::new(),
        };
    };
    let all: Vec<(usize, (String, String))> = doc
        .blocks
        .iter()
        .take(doc.body.start + scene.end)
        .skip(doc.body.start + scene.block)
        .filter_map(|b| {
            let (who, said) = match &b.kind {
                Kind::Line { alias, text: t } => {
                    (script(&doc.cast, alias), plain(text, t.clone(), &doc.cast))
                }
                Kind::Do { aliases, text: t } => {
                    let who: Vec<_> = aliases.iter().map(|a| name(&doc.cast, a)).collect();
                    let does = plain(text, t.clone(), &doc.cast);
                    (String::new(), format!("{} {does}", who.join(", ")))
                }
                Kind::Action { text: t } | Kind::Stage { text: t, .. } => {
                    (String::new(), plain(text, t.clone(), &doc.cast))
                }
                _ => return None,
            };
            (!said.is_empty()).then_some((b.span.start, (who, said)))
        })
        .collect();
    let before = all.iter().filter(|(start, _)| *start <= to).count();
    let end = if before == 0 {
        LINES.min(all.len())
    } else {
        before
    };
    LeftOff {
        scene: match scene.place.trim() {
            "" => scene.title(),
            place => format!("{} — {}", scene.title(), dactile::tex::unescape_text(place)),
        },
        lines: all[end.saturating_sub(LINES)..end]
            .iter()
            .map(|(_, l)| l.clone())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    #[test]
    fn a_new_plays_line_ends_are_spaces() {
        let dakt = "Kar Masalı\n\nKişiler:\nADA\n\n## Köprü\n\nADA: Kar yağıyor,\nyol -- kapalı.\n";
        let tex = dactile::dakt::to_tex(dakt, &Default::default()).text;
        assert_eq!(
            list(&tex, &Sidecar::default())[0].first,
            "Kar yağıyor, yol -- kapalı."
        );
    }

    #[test]
    fn scenes_have_a_length_a_first_line_and_a_colour() {
        let dir = std::env::temp_dir().join(format!("dactile-shape-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let play = dir.join("oyun.tex");
        std::fs::write(&play, PLAY).unwrap();
        let parts = list(PLAY, &Sidecar::default());
        assert_eq!(parts.len(), 3);
        assert_eq!((parts[0].label.as_str(), parts[0].secs), ("1", 18));
        assert_eq!(parts[0].first, "Amca, yine mi taş durdu?");
        assert!(parts.iter().all(|p| p.color.is_empty()));

        assert!(set_color(PLAY, parts[1].at, "mavi", &play).is_err());
        let c = set_color(PLAY, parts[1].at, "blue", &play)
            .unwrap()
            .unwrap();
        let (a, b) = (byte_at(PLAY, c.from), byte_at(PLAY, c.to));
        let new = format!("{}{}{}", &PLAY[..a], c.insert, &PLAY[b..]);
        let side = Sidecar::load(&play).unwrap();
        let colors: Vec<_> = list(&new, &side).into_iter().map(|p| p.color).collect();
        assert_eq!(colors, ["", "blue", ""]);

        // Back to its own: the id stays, the note goes.
        assert!(set_color(&new, parts[1].at, "", &play).unwrap().is_none());
        assert_eq!(Sidecar::load(&play).unwrap(), Sidecar::default());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_lines_one_left_off_at() {
        let at = unit_at(PLAY, PLAY.find("Kim o?").unwrap());
        let l = left_off(PLAY, Some(at));
        assert_eq!(l.lines.len(), 3);
        assert_eq!(l.lines[2].1, "Kim o?");
        assert_eq!(l.lines[1], (String::new(), "İhtiyar Kapıyı çalar.".into()));
        assert!(l.scene.contains("Değirmen"), "{}", l.scene);
        // On a scene's heading: that scene's first lines, not the last one's.
        let at = list(PLAY, &Sidecar::default())[1].at;
        let l = left_off(PLAY, Some(at));
        assert!(l.scene.contains("Meydan"), "{}", l.scene);
        assert_eq!(l.lines[0].1, "Kar dinmeyecek bu gece.");
        assert!(left_off(PLAY, None).scene.contains("Değirmen"));
        assert!(left_off("", None).lines.is_empty());
    }
}
