//! The `.dakt` file: a zip that holds a play and all that goes with it, so
//! the one file is the whole play wherever it is sent.
//!
//! - `mimetype`: what it is, first and as it stands, as in an e-book.
//! - `play.txt`: the text, not compressed: it can be read out of a damaged
//!   file, or without Dactile.
//! - `play.toml`: how it is printed, the scenes' ids, summaries and colours,
//!   the corkboard, the castings, what is put away.
//! - `notes.md`: the notes.
//! - `id`: which play this is, wherever a copy of the file is and whatever it
//!   is called. A member of its own, as a Dactile that doesn't know of it
//!   writes it back as it was.
//!
//! Members it doesn't know (a newer Dactile's) are written back as they were.

use super::{Look, from_tex, plain, read};
use crate::cast::Cast;
use crate::lang;
use crate::notes::{Note, Notes};
use crate::sidecar::Sidecar;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub const EXTENSION: &str = "dakt";
const MIME: &str = "application/vnd.dactile.play+zip";
/// Raised when an older Dactile would lose something by writing the file.
const FORMAT: u32 = 1;
/// No play unpacked is near this, all its members together; a file that says
/// so is not one.
const MOST: u64 = 64 * 1024 * 1024;

const TEXT: &str = "play.txt";
const DATA: &str = "play.toml";
const NOTES: &str = "notes.md";
const ID: &str = "id";

/// Something tied to a place in the text, in bytes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tied {
    pub at: usize,
    pub what: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub format: u32,
    pub look: Look,
    /// The scenes' and acts' ids, at their headings.
    pub ids: Vec<Tied>,
    /// The scenes and acts put away, where they stood.
    pub shelved: Vec<Tied>,
    /// People in it go by their names, not by an alias.
    pub play: Sidecar,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pack {
    /// Empty: written before plays had one; it gets one as it is next written
    /// (`disk::change`).
    pub id: String,
    pub text: String,
    pub data: Data,
    pub notes: Notes,
    /// What this Dactile has no use for, kept.
    pub rest: Vec<(String, Vec<u8>)>,
}

impl Pack {
    pub fn read(bytes: &[u8]) -> Result<Pack> {
        let mut zip = ZipArchive::new(Cursor::new(bytes)).context(lang::l(
            "Bu dosya bir Dactile oyunu değil ya da bozulmuş",
            "This file is not a Dactile play, or it is damaged",
        ))?;
        let mut pack = Pack::default();
        let mut found = false;
        let mut left = MOST;
        for i in 0..zip.len() {
            let member = zip.by_index(i)?;
            if member.is_dir() {
                continue;
            }
            let name = member.name()?.to_string();
            let mut bytes = Vec::new();
            member.take(left + 1).read_to_end(&mut bytes)?;
            left = left
                .checked_sub(bytes.len() as u64)
                .with_context(|| format!("{name}: {}", lang::l("fazla büyük", "too big")))?;
            match name.as_str() {
                "mimetype" => {}
                TEXT => {
                    pack.text = String::from_utf8(bytes).context(TEXT)?;
                    found = true;
                }
                // The play opens without them; they stay in the file.
                DATA => match std::str::from_utf8(&bytes).map(toml::from_str::<Data>) {
                    Ok(Ok(data)) => pack.data = data,
                    _ => pack.rest.push((format!("{DATA}.bozuk"), bytes)),
                },
                NOTES => match String::from_utf8(bytes) {
                    Ok(t) => pack.notes = Notes::parse(&t),
                    Err(e) => pack.rest.push((format!("{NOTES}.bozuk"), e.into_bytes())),
                },
                ID if is_id(&bytes) => pack.id = String::from_utf8(bytes)?,
                _ => pack.rest.push((name, bytes)),
            }
        }
        if !found {
            bail!(lang::l(
                "Bu dosyanın içinde oyun yok",
                "There is no play in this file"
            ));
        }
        if pack.data.format > FORMAT {
            bail!(lang::l(
                "Bu oyun daha yeni bir Dactile ile yazılmış; açmak için Dactile'ı güncelleyin",
                "This play was written with a newer Dactile; update Dactile to open it"
            ));
        }
        Ok(pack)
    }

    pub fn write(&self) -> Result<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let packed = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let as_is = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let mut put = |name: &str, opts, bytes: &[u8]| -> Result<()> {
            zip.start_file(name, opts)?;
            zip.write_all(bytes)?;
            Ok(())
        };
        put("mimetype", as_is, MIME.as_bytes())?;
        put(TEXT, as_is, self.text.as_bytes())?;
        let data = Data {
            format: FORMAT,
            ..self.data.clone()
        };
        put(DATA, packed, toml::to_string(&data)?.as_bytes())?;
        if !self.notes.list.is_empty() || !self.notes.unread.is_empty() {
            let title = read(&self.text)
                .field(&self.text, "title")
                .map(plain)
                .unwrap_or_default();
            let mut notes = self.notes.to_markdown(&title);
            for line in &self.notes.unread {
                notes.push_str(line);
                notes.push('\n');
            }
            put(NOTES, packed, notes.as_bytes())?;
        }
        if !self.id.is_empty() {
            put(ID, as_is, self.id.as_bytes())?;
        }
        for (name, bytes) in &self.rest {
            put(name, packed, bytes)?;
        }
        Ok(zip.finish()?.into_inner())
    }

    /// An old play with what lay beside it, and what of it didn't come over
    /// (with its line in the TeX, from 1).
    pub fn from_tex(text: &str, side: &Sidecar, notes: &Notes) -> (Pack, Vec<(String, usize)>) {
        let new = from_tex(text);
        let tied = |v: Vec<(usize, String)>| {
            v.into_iter()
                .map(|(at, what)| Tied { at, what })
                .collect::<Vec<_>>()
        };
        let mut notes = notes.clone();
        for n in &mut notes.list {
            n.line = n.line.map(|l| {
                let i = new.lines.partition_point(|(old, _)| *old <= l);
                // The block that line is in, or the first one.
                i.checked_sub(1).map_or(1, |i| new.lines[i].1 + 1)
            });
        }
        for (at, words) in &new.remarks {
            notes.list.push(Note {
                line: Some(new.text[..(*at).min(new.text.len())].matches('\n').count() + 1),
                text: words.clone(),
                group: lang::l("Metindeki yorumlar", "Comments in the text").into(),
                ..Note::default()
            });
        }
        if !new.remarks.is_empty() {
            // Each gets its own name for good, as when they are read.
            let unread = std::mem::take(&mut notes.unread);
            notes = Notes::parse(&notes.to_markdown(""));
            notes.unread = unread;
        }
        let pack = Pack {
            id: String::new(),
            data: Data {
                format: FORMAT,
                look: new.look,
                ids: tied(new.ids),
                shelved: tied(new.shelved),
                play: named(side, &Cast::of_play(text)),
            },
            text: new.text,
            notes,
            rest: Vec::new(),
        };
        (pack, new.left)
    }
}

/// 32 of a hex number's digits.
pub fn is_id(bytes: &[u8]) -> bool {
    bytes.len() == 32 && bytes.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A new play's id. Not a secret, only no other play's: the standard
/// library's hashers are keyed at random, here with the time as well.
pub fn new_id() -> String {
    use std::hash::{BuildHasher, RandomState};
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let part = || RandomState::new().hash_one((now, std::process::id()));
    format!("{:016x}{:016x}", part(), part())
}

/// What is kept about people, by their names instead of their aliases.
fn named(side: &Sidecar, cast: &Cast) -> Sidecar {
    let mut side = side.clone();
    let mut taken: Vec<&str> = Vec::new();
    let names: Vec<(&str, String)> = cast
        .characters
        .iter()
        .map(|c| {
            // Of two of one name the second keeps its own things apart.
            let name = if taken.contains(&c.script.as_str()) {
                format!("{} ({})", c.script, c.alias)
            } else {
                c.script.clone()
            };
            taken.push(&c.script);
            (c.alias.as_str(), name)
        })
        .collect();
    let name = |alias: String| {
        let found = names.iter().find(|(a, _)| *a == alias);
        found.map_or(alias, |(_, n)| n.clone())
    };
    side.cards = side.cards.into_iter().map(|(a, c)| (name(a), c)).collect();
    for c in &mut side.castings {
        let actors = std::mem::take(&mut c.actors);
        c.actors = actors.into_iter().map(|(a, who)| (name(a), who)).collect();
    }
    side
}
