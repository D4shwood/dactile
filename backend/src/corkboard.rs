//! The corkboard: where each scene's card hangs, the notes pinned beside
//! them and the threads from pin to pin. Kept as a scene's colour is: in the
//! play's `.dactile.toml`, scenes by the id at their heading, never printed.
//! Nothing done on it moves a scene in the play.

use crate::play::Change;
use crate::view::{byte_at, unit_at};
use dactile::dakt::disk;
use dactile::render::Doc;
use dactile::sidecar::{Corkboard, Note, SCENE_COLORS, Sidecar, Thread};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// How far a card can hang from the wall's corner, in pixels.
const FAR: i32 = 20_000;
/// A note's length and a thread's, in letters.
const NOTE: usize = 2000;
const WORDS: usize = 120;

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct WallCard {
    /// The scene's heading, in UTF-16 units.
    pub at: usize,
    /// Its id, "" while it has none.
    pub key: String,
    /// Where it was hung; none, and it hangs in its turn.
    pub pos: Option<[i32; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct WallNote {
    pub key: String,
    pub text: String,
    pub pos: [i32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
pub struct WallThread {
    pub a: String,
    pub b: String,
    pub color: String,
    pub text: String,
    /// Over the cards it passes, not behind them.
    pub front: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Wall {
    pub cards: Vec<WallCard>,
    pub notes: Vec<WallNote>,
    /// Those with both ends on the wall.
    pub threads: Vec<WallThread>,
}

/// Each scene's heading, in bytes, and its id.
fn scenes(text: &str) -> Vec<(usize, Option<String>)> {
    let doc = Doc::new(text);
    doc.outline
        .scenes
        .iter()
        .map(|s| {
            let at = doc.blocks[doc.body.start + s.block].span.start;
            (at, s.id.clone())
        })
        .collect()
}

pub fn wall(text: &str, side: &Sidecar) -> Wall {
    let b = &side.corkboard;
    let cards: Vec<WallCard> = scenes(text)
        .into_iter()
        .map(|(at, id)| WallCard {
            at: unit_at(text, at),
            pos: id.as_ref().and_then(|id| b.cards.get(id)).copied(),
            key: id.unwrap_or_default(),
        })
        .collect();
    let there = |key: &String| b.notes.contains_key(key) || cards.iter().any(|c| c.key == *key);
    let threads = b
        .threads
        .iter()
        .filter(|t| there(&t.a) && there(&t.b))
        .map(|t| WallThread {
            a: t.a.clone(),
            b: t.b.clone(),
            color: if SCENE_COLORS.contains(&t.color.as_str()) {
                t.color.clone()
            } else {
                "red".into()
            },
            text: t.text.clone(),
            front: t.front,
        })
        .collect();
    let notes = b
        .notes
        .iter()
        .map(|(key, n)| WallNote {
            key: key.clone(),
            text: n.text.clone(),
            pos: n.pos,
        })
        .collect();
    Wall {
        cards,
        notes,
        threads,
    }
}

/// A card or a note: by its key, or a scene without an id by its heading.
#[derive(Debug, Clone, Deserialize)]
pub struct End {
    pub key: String,
    #[serde(default)]
    pub at: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Edit {
    /// Hung somewhere else.
    Hang {
        what: End,
        pos: [i32; 2],
    },
    /// A note written, with no key a new one; emptied, it goes.
    Note {
        key: String,
        text: String,
        pos: [i32; 2],
    },
    /// A thread between two, new or changed: there is one at most.
    Thread {
        a: End,
        b: End,
        color: String,
        text: String,
        front: bool,
    },
    Unthread {
        a: String,
        b: String,
    },
}

/// The keys of `ends`, headings without an id given one. The changes come
/// last heading first, so each stands where it says whatever went before.
fn keys(text: &str, ends: &[&End]) -> anyhow::Result<(Vec<String>, Vec<Change>)> {
    let heads: Vec<usize> = scenes(text).into_iter().map(|(at, _)| at).collect();
    let mut bare: Vec<usize> = ends
        .iter()
        .filter(|e| e.key.is_empty())
        .map(|e| {
            let at = byte_at(text, e.at.unwrap_or(usize::MAX));
            anyhow::ensure!(heads.contains(&at), "no scene there");
            Ok(at)
        })
        .collect::<anyhow::Result<_>>()?;
    bare.sort_unstable();
    bare.dedup();
    let mut now = text.to_string();
    let mut given = Vec::new();
    let mut changes = Vec::new();
    for at in bare.into_iter().rev() {
        let unit = unit_at(&now, at);
        let Some((id, change)) = crate::summary::id_for(&now, unit, true) else {
            continue;
        };
        if let Some(c) = change {
            let (from, to) = (byte_at(&now, c.from), byte_at(&now, c.to));
            now.replace_range(from..to, &c.insert);
            changes.push(c);
        }
        given.push((at, id));
    }
    let keys = ends
        .iter()
        .map(|e| {
            if !e.key.is_empty() {
                return e.key.clone();
            }
            let at = byte_at(text, e.at.unwrap_or(usize::MAX));
            given
                .iter()
                .find(|(g, _)| *g == at)
                .map(|(_, id)| id.clone())
                .unwrap_or_default()
        })
        .collect();
    Ok((keys, changes))
}

fn cut(s: &str, most: usize) -> String {
    s.trim().chars().take(most).collect()
}

impl Edit {
    fn apply(&self, b: &mut Corkboard, keys: &[String]) {
        let near = |p: [i32; 2]| p.map(|n| n.clamp(0, FAR));
        match self {
            Edit::Hang { pos, .. } => match b.notes.get_mut(&keys[0]) {
                Some(n) => n.pos = near(*pos),
                None if keys[0].starts_with(Corkboard::NOTE) => {}
                None => {
                    b.cards.insert(keys[0].clone(), near(*pos));
                }
            },
            Edit::Note { key, text, pos } => {
                let text = cut(text, NOTE);
                if text.is_empty() {
                    b.notes.remove(key);
                    b.threads.retain(|t| t.a != *key && t.b != *key);
                    return;
                }
                let key = if key.starts_with(Corkboard::NOTE) {
                    key.clone()
                } else {
                    b.new_note()
                };
                let pos = near(*pos);
                b.notes.insert(key, Note { text, pos });
            }
            Edit::Thread {
                color, text, front, ..
            } => {
                let (a, z) = (&keys[0], &keys[1]);
                if a == z {
                    return;
                }
                let t = Thread {
                    a: a.clone(),
                    b: z.clone(),
                    color: color.clone(),
                    text: cut(text, WORDS),
                    front: *front,
                };
                match b.threads.iter_mut().find(|t| t.between(a, z)) {
                    Some(old) => *old = t,
                    None => b.threads.push(t),
                }
            }
            Edit::Unthread { a, b: z } => b.threads.retain(|t| !t.between(a, z)),
        }
    }
}

/// Something done on the wall: kept beside the play, the headings it needs
/// by id given one first (the changes to make, in this order).
pub fn edit(text: &str, e: &Edit, play: &Path) -> anyhow::Result<Vec<Change>> {
    let ends: Vec<&End> = match e {
        Edit::Hang { what, .. } => vec![what],
        Edit::Thread { a, b, .. } => vec![a, b],
        Edit::Note { .. } | Edit::Unthread { .. } => Vec::new(),
    };
    let (keys, changes) = if disk::is(play) {
        let keys = ends.iter().map(|end| {
            if !end.key.is_empty() {
                return Ok(end.key.clone());
            }
            let at = end.at.unwrap_or(usize::MAX);
            let id = crate::page::id_at(play, text, at, true)?;
            id.ok_or_else(|| anyhow::anyhow!("no scene there"))
        });
        (keys.collect::<anyhow::Result<_>>()?, Vec::new())
    } else {
        keys(text, &ends)?
    };
    let mut side = Sidecar::load(play)?;
    e.apply(&mut side.corkboard, &keys);
    // What hangs by a scene no longer in the text stays kept: an undo
    // brings the scene back to its place.
    side.save(play)?;
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    fn made(text: &str, changes: &[Change]) -> String {
        let mut now = text.to_string();
        for c in changes {
            let (from, to) = (byte_at(&now, c.from), byte_at(&now, c.to));
            now.replace_range(from..to, &c.insert);
        }
        now
    }

    fn at(n: usize, text: &str) -> End {
        let c = &wall(text, &Sidecar::default()).cards[n];
        End {
            key: c.key.clone(),
            at: Some(c.at),
        }
    }

    #[test]
    fn a_thread_holds_its_scenes_as_they_move() {
        let dir = std::env::temp_dir().join(format!("dactile-cork-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let play = dir.join("oyun.tex");
        let load = || Sidecar::load(&play).unwrap();

        // Two scenes given ids at once, each at its heading.
        let e = Edit::Thread {
            a: at(0, PLAY),
            b: at(2, PLAY),
            color: "blue".into(),
            text: " bavul ".into(),
            front: true,
        };
        let changes = edit(PLAY, &e, &play).unwrap();
        assert_eq!(changes.len(), 2);
        let text = made(PLAY, &changes);
        let w = wall(&text, &load());
        let ids: Vec<&str> = w.cards.iter().map(|c| c.key.as_str()).collect();
        assert_eq!(ids[1], "");
        assert!(ids[0].starts_with('k') && ids[2].starts_with('k'));
        let t = &w.threads[0];
        assert_eq!((t.a.as_str(), t.b.as_str()), (ids[0], ids[2]));
        assert_eq!((t.text.as_str(), t.front), ("bavul", true));

        // The other way round it is the same thread, changed.
        let again = Edit::Thread {
            a: at(2, &text),
            b: at(0, &text),
            color: "no such".into(),
            text: String::new(),
            front: false,
        };
        assert!(edit(&text, &again, &play).unwrap().is_empty());
        let w = wall(&text, &load());
        assert_eq!((w.threads.len(), w.threads[0].color.as_str()), (1, "red"));

        // Hung, and still there; a scene that is gone takes its thread off
        // the wall, and brings it back.
        let hang = Edit::Hang {
            what: at(0, &text),
            pos: [340, -5],
        };
        edit(&text, &hang, &play).unwrap();
        assert_eq!(wall(&text, &load()).cards[0].pos, Some([340, 0]));
        assert!(wall(PLAY, &load()).threads.is_empty());
        assert_eq!(wall(&text, &load()).threads.len(), 1);

        // No heading there: nothing is written.
        let lost = Edit::Hang {
            what: End {
                key: String::new(),
                at: Some(1),
            },
            pos: [0, 0],
        };
        assert!(edit(&text, &lost, &play).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn notes_come_move_and_go_with_their_threads() {
        let mut b = Corkboard::default();
        let note = |key: &str, text: &str| Edit::Note {
            key: key.into(),
            text: text.into(),
            pos: [10, 20],
        };
        note("", "Bavulda ne var?").apply(&mut b, &[]);
        note("", "Kar").apply(&mut b, &[]);
        let keys: Vec<String> = b.notes.keys().cloned().collect();
        assert_eq!(keys.len(), 2);
        let end = |k: &str| End {
            key: k.into(),
            at: None,
        };
        let t = Edit::Thread {
            a: end(&keys[0]),
            b: end(&keys[1]),
            color: "red".into(),
            text: String::new(),
            front: false,
        };
        t.apply(&mut b, &keys);
        let hang = Edit::Hang {
            what: end(&keys[1]),
            pos: [70, 80],
        };
        hang.apply(&mut b, &keys[1..]);
        assert_eq!((b.notes[&keys[1]].pos, b.cards.len()), ([70, 80], 0));
        note(&keys[0], "  ").apply(&mut b, &[]);
        assert_eq!((b.notes.len(), b.threads.len()), (1, 0));
        // One another writer took down does not come back as a scene.
        hang_gone(&mut b, &keys[0]);
        assert!(b.cards.is_empty());
        // A new note never takes the place of one there.
        note("", "Yeni").apply(&mut b, &[]);
        assert_eq!(b.notes.len(), 2);
    }

    fn hang_gone(b: &mut Corkboard, key: &str) {
        let e = Edit::Hang {
            what: End {
                key: key.into(),
                at: None,
            },
            pos: [1, 1],
        };
        e.apply(b, &[key.to_string()]);
    }
}
