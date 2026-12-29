//! A person's plays on a site, as their own computers keep in step with
//! them (`sync.rs` is the computer's side): each play by its id, whole, and
//! told apart by a stamp of its file. What is asked of a play is done only
//! to the file the computer last saw, so nothing written here meanwhile is
//! written over.
//!
//! A play erased for good is remembered by its id: a computer that was off
//! for a year doesn't bring it back.

use crate::dakt::{Pack, disk, is_id};
use crate::{archive, file, library};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

/// A play the site has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub id: String,
    /// Its file among the plays (`kar/kar.dakt`); of a shared one, where it
    /// is on the site.
    pub at: String,
    pub stamp: String,
    pub archived: bool,
    /// In a shared project, written live there by everyone in it.
    pub shared: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct List {
    pub plays: Vec<Held>,
    /// The ids of the ones erased for good.
    pub erased: Vec<String>,
}

/// What came of putting a play here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Put {
    Stored,
    /// It isn't as the computer last saw it: written here, or by another.
    Changed,
    Erased,
    Shared,
}

/// A file's stamp: whether it is the same file, not a proof against anyone.
pub fn stamp(bytes: &[u8]) -> String {
    // FNV-1a.
    let h = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100000001b3)
    });
    format!("{h:016x}{:x}", bytes.len())
}

/// Where one person's plays are on the site.
pub struct Site {
    pub plays: PathBuf,
    /// The ids of what was erased, a line each.
    pub erased: PathBuf,
    /// The plays' folders of the projects they are in.
    pub shared: Vec<PathBuf>,
}

struct Found {
    path: PathBuf,
    archived: bool,
}

impl Site {
    fn erased(&self) -> Vec<String> {
        let text = std::fs::read_to_string(&self.erased).unwrap_or_default();
        text.lines().map(String::from).collect()
    }

    /// Theirs by id, the archive's last; of two files of one id the first.
    fn own(&self) -> Vec<(String, Found)> {
        let mut files: Vec<Found> = library::files(&self.plays)
            .into_iter()
            .map(|path| Found {
                path,
                archived: false,
            })
            .collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        files.extend(archive::list(&self.plays).into_iter().map(|k| Found {
            path: k.play,
            archived: true,
        }));
        let mut out: Vec<(String, Found)> = Vec::new();
        for f in files {
            if !disk::is(&f.path) || library::is_blank(&f.path).unwrap_or(true) {
                continue;
            }
            match disk::id(&f.path) {
                Ok(id) if out.iter().all(|(i, _)| *i != id) => out.push((id, f)),
                Ok(_) => {}
                Err(e) => eprintln!("{e:#}"),
            }
        }
        out
    }

    fn find(&self, id: &str) -> Option<Found> {
        let own = self.own().into_iter();
        own.into_iter().find(|(i, _)| i == id).map(|(_, f)| f)
    }

    fn is_shared(&self, id: &str) -> bool {
        self.shared
            .iter()
            .flat_map(|d| library::files(d))
            .any(|f| disk::is(&f) && disk::load(&f).is_ok_and(|p| p.id == id))
    }

    pub fn list(&self) -> List {
        let mut plays: Vec<Held> = Vec::new();
        for (id, f) in self.own() {
            let Ok(bytes) = std::fs::read(&f.path) else {
                continue;
            };
            let at = f.path.strip_prefix(&self.plays).unwrap_or(&f.path);
            plays.push(Held {
                id,
                at: match f.archived {
                    true => f.path.file_name().unwrap_or_default().to_string_lossy(),
                    false => at.to_string_lossy(),
                }
                .replace('\\', "/"),
                stamp: stamp(&bytes),
                archived: f.archived,
                shared: false,
            });
        }
        for f in self.shared.iter().flat_map(|d| library::files(d)) {
            let id = match disk::is(&f) {
                true => disk::load(&f).map(|p| p.id).unwrap_or_default(),
                false => continue,
            };
            if !id.is_empty() && plays.iter().all(|p| p.id != id) {
                plays.push(Held {
                    id,
                    at: f.display().to_string(),
                    stamp: String::new(),
                    archived: false,
                    shared: true,
                });
            }
        }
        List {
            plays,
            erased: self.erased(),
        }
    }

    pub fn get(&self, id: &str) -> Result<Vec<u8>> {
        let f = self.find(id).context("no such play")?;
        Ok(std::fs::read(f.path)?)
    }

    /// Keeps `bytes` as the play `id`, if what is here still has the stamp
    /// `had` ("": it isn't here yet). `at`: where to put a new one.
    pub fn put(&self, id: &str, had: &str, at: &str, bytes: &[u8]) -> Result<Put> {
        let pack = Pack::read(bytes)?;
        if !is_id(id.as_bytes()) || pack.id != id {
            bail!("not that play");
        }
        if self.erased().iter().any(|e| e == id) {
            return Ok(Put::Erased);
        }
        if self.is_shared(id) {
            return Ok(Put::Shared);
        }
        let Some(f) = self.find(id) else {
            if !had.is_empty() {
                return Ok(Put::Changed);
            }
            put_new(&self.plays, at, bytes)?;
            return Ok(Put::Stored);
        };
        let was = std::fs::read(&f.path)?;
        if stamp(&was) != had {
            return Ok(Put::Changed);
        }
        let _ = file::keep_version(&file::history_dir(&f.path), &f.path, false);
        Ok(match disk::replace(&f.path, &was, bytes)? {
            true => Put::Stored,
            false => Put::Changed,
        })
    }

    /// To the archive, or back from it.
    pub fn archive(&self, id: &str, on: bool) -> Result<()> {
        let f = self.find(id).context("no such play")?;
        match (f.archived, on) {
            (false, true) => drop(archive::keep_closed(&f.path, &self.plays)?),
            (true, false) => drop(archive::bring_back(folder(&f.path)?)?),
            _ => {}
        }
        Ok(())
    }

    /// Gone for good, with its earlier versions, wherever it is here.
    pub fn erase(&self, id: &str) -> Result<()> {
        if !is_id(id.as_bytes()) {
            bail!("not a play's id");
        }
        let at = match self.find(id) {
            None => None,
            Some(f) if f.archived => Some(folder(&f.path)?.to_path_buf()),
            // Held open: not erased, and not said to be.
            Some(f) => Some(archive::keep_closed(&f.path, &self.plays)?.at),
        };
        // Remembered first: stopped in between, it is still not taken again.
        self.remember(id)?;
        if let Some(at) = at {
            archive::erase(&at)?;
        }
        Ok(())
    }

    /// Never taken again.
    pub fn remember(&self, id: &str) -> Result<()> {
        let mut all = self.erased();
        if all.iter().all(|e| e != id) {
            all.push(id.to_string());
            if let Some(dir) = self.erased.parent() {
                std::fs::create_dir_all(dir)?;
            }
            file::write_atomic(&self.erased, &(all.join("\n") + "\n"))?;
        }
        Ok(())
    }
}

/// An archived play's own folder there.
pub fn folder(play: &Path) -> Result<&Path> {
    play.parent().context("no folder")
}

/// Writes a play that isn't here yet where it is elsewhere, `at` among the
/// plays, or in a folder of its own if that is taken. Where it is.
pub fn put_new(plays: &Path, at: &str, bytes: &[u8]) -> Result<PathBuf> {
    let parts: Vec<String> = Path::new(at)
        .components()
        .filter_map(|c| match c {
            Component::Normal(n) => {
                let n = n.to_string_lossy();
                let plain = |c: &char| !c.is_control() && !"\\/:*?\"<>|".contains(*c);
                let n: String = n.chars().filter(plain).collect();
                Some(n.trim_start_matches('.').to_string())
            }
            _ => None,
        })
        .collect();
    let name = parts.last().map(String::as_str).unwrap_or_default();
    let stem = library::stem_and_format(name).0.trim();
    let stem = if stem.is_empty() { "oyun" } else { stem };
    let name = format!("{stem}.{}", crate::dakt::EXTENSION);
    let beside = Pack::read(bytes)?.data.play.parent.is_some();
    std::fs::create_dir_all(plays)?;
    let to = match &parts[..] {
        [dir, _] if !dir.is_empty() => {
            let dir = plays.join(dir);
            let fresh = std::fs::create_dir(&dir).is_ok();
            let to = dir.join(&name);
            // A draft is found by its play beside it; anything else has a
            // folder to itself.
            ((fresh || beside) && dir.is_dir() && !to.exists()).then_some(to)
        }
        _ => None,
    };
    let to = match to {
        Some(to) => to,
        None => library::new_home(plays, &name)?,
    };
    file::write_atomic_bytes(&to, bytes)?;
    Ok(to)
}
