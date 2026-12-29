//! This computer's plays kept in step with a site's (`site.rs`), over
//! whatever carries them (`Far`).
//!
//! For each play the site's file as both last had it is kept here, the
//! *base*: what isn't as the base is was written since, here or there. First
//! what the site has comes in (alone, or merged with what was written here:
//! `merge.rs`), and with it the base; then what is here goes out, if the
//! site still has that base. So a round cut off anywhere is only gone on
//! with, and nothing is written over that wasn't seen.
//!
//! A play that is here in two files, or that both have with nothing in
//! common, is never merged by guess. A file taken away by hand is not taken
//! away on the site: only the archive and erasing go there.

use crate::archive;
use crate::dakt::{Pack, disk};
use crate::merge::{Clash, merge};
use crate::notes::Held as Hold;
use crate::site::{List, Put, folder, put_new, stamp};
use crate::{file, library};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// How the two sides speak: a site says this at its door, and a computer of
/// another number leaves it alone until one of them is updated.
pub const SPEAKS: u32 = 1;

/// Where a computer keeps what it knows of its sites, beside the plays'
/// history.
pub fn root() -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    data.join("dactile/esleme")
}

/// The site, from here.
pub trait Far {
    fn list(&self) -> Result<List, Fault>;
    fn get(&self, id: &str) -> Result<Vec<u8>, Fault>;
    fn put(&self, id: &str, had: &str, at: &str, bytes: &[u8]) -> Result<Put, Fault>;
    fn archive(&self, id: &str, on: bool) -> Result<(), Fault>;
    fn erase(&self, id: &str) -> Result<(), Fault>;
}

#[derive(Debug)]
pub enum Fault {
    /// The site can't be reached, or no longer lets this computer in: the
    /// whole round waits.
    Away(String),
    /// This one play couldn't be done; the others go on.
    Here(String),
}

impl From<anyhow::Error> for Fault {
    fn from(e: anyhow::Error) -> Fault {
        Fault::Here(format!("{e:#}"))
    }
}

impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Fault {
        Fault::Here(e.to_string())
    }
}

/// What is known of one site and account, in `state.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Its writer was told their plays go there, and said yes.
    pub agreed: bool,
    /// They were asked, whatever they said.
    pub asked: bool,
    /// Those that were in the archive on both sides.
    pub archived: BTreeSet<String>,
    /// In a shared project there: where.
    pub shared: BTreeMap<String, String>,
    /// To be erased there as soon as it can be reached.
    pub erase: BTreeSet<String>,
    /// Why a play couldn't be done.
    pub trouble: BTreeMap<String, String>,
    /// What both sides changed, still to be chosen from.
    pub clashes: BTreeMap<String, Vec<Clash>>,
}

/// How a play stands, in a word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "kind", content = "why", rename_all = "kebab-case")]
pub enum Word {
    Online,
    /// Written here, not there yet.
    Waiting,
    /// Kept on this computer alone; `true`: the site has an older copy.
    Here(bool),
    /// Written live on the site by those it is shared with: where it is
    /// there.
    Shared(String),
    /// The same play in another file here too: that one is kept in step.
    Twin,
    Trouble(String),
}

/// What a round did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Round {
    /// Plays written here that weren't, or not so: the window reads them.
    pub changed: Vec<PathBuf>,
    /// Plays new here.
    pub came: Vec<PathBuf>,
    /// Two plays of one id with nothing in common: ours is one of its own
    /// now, the other came in beside it.
    pub split: Vec<PathBuf>,
    /// Erased elsewhere: ours stays, on this computer alone.
    pub erased: Vec<PathBuf>,
    /// Something was written meanwhile: another round is needed.
    pub again: bool,
}

/// This computer's side.
pub struct Near {
    /// Where the bases and `state.toml` of this site and account are.
    pub dir: PathBuf,
    /// The ids of the plays kept on this computer alone, whatever the site.
    pub here: PathBuf,
    pub plays: PathBuf,
}

struct Mine {
    path: PathBuf,
    archived: bool,
    bytes: Vec<u8>,
    pack: Pack,
}

impl Mine {
    fn read(path: PathBuf, archived: bool) -> Result<Mine> {
        disk::id(&path)?;
        let bytes = std::fs::read(&path)?;
        Ok(Mine {
            pack: Pack::read(&bytes).with_context(|| path.display().to_string())?,
            path,
            archived,
            bytes,
        })
    }
}

/// The round's lock, let go by itself: a program started meanwhile may
/// have the file open too, and closing ours would not be enough.
struct Alone(std::fs::File);

impl Drop for Alone {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl Near {
    /// `root`: Dactile's own folder for this; `site`: its address and the
    /// account.
    pub fn new(root: &Path, site: &str, plays: PathBuf) -> Near {
        Near {
            dir: root.join(stamp(site.as_bytes())),
            here: root.join("yalniz-burada.txt"),
            plays,
        }
    }

    fn state_file(&self) -> PathBuf {
        self.dir.join("state.toml")
    }

    pub fn state(&self) -> State {
        let text = std::fs::read_to_string(self.state_file()).unwrap_or_default();
        toml::from_str(&text).unwrap_or_default()
    }

    /// Changes what is known, one at a time.
    pub fn change<T>(&self, f: impl FnOnce(&mut State) -> T) -> Result<T> {
        std::fs::create_dir_all(&self.dir)?;
        let _held = Hold::take(&self.state_file())?;
        let was = self.state();
        let mut state = was.clone();
        let out = f(&mut state);
        if state != was {
            file::write_atomic(&self.state_file(), &toml::to_string(&state)?)?;
        }
        Ok(out)
    }

    /// The plays kept on this computer alone.
    pub fn only_here(&self) -> BTreeSet<String> {
        let text = std::fs::read_to_string(&self.here).unwrap_or_default();
        text.lines().map(String::from).collect()
    }

    pub fn set_here(&self, id: &str, on: bool) -> Result<()> {
        if let Some(dir) = self.here.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let _held = Hold::take(&self.here)?;
        let mut all = self.only_here();
        if on {
            all.insert(id.to_string());
        } else {
            all.remove(id);
        }
        let text: String = all.iter().map(|i| format!("{i}\n")).collect();
        file::write_atomic(&self.here, &text)
    }

    /// Kept here alone until now, it goes to the site from here on. One that
    /// was erased there doesn't come back as itself: it is a new play.
    pub fn send(&self, play: &Path, far: &dyn Far) -> Result<()> {
        let id = disk::id(play)?;
        let gone = far.list().is_ok_and(|l| l.erased.contains(&id));
        if gone {
            disk::new_play(play)?;
        }
        self.set_here(&id, false)
    }

    fn base_file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.dakt"))
    }

    fn base(&self, id: &str) -> Option<Vec<u8>> {
        std::fs::read(self.base_file(id)).ok()
    }

    fn set_base(&self, id: &str, bytes: &[u8]) -> Result<()> {
        file::write_atomic_bytes(&self.base_file(id), bytes)
    }

    /// The plays here by id, and those that are here twice.
    fn mine(&self) -> (BTreeMap<String, Mine>, Vec<PathBuf>) {
        let mut files: Vec<(PathBuf, bool)> = library::files(&self.plays)
            .into_iter()
            .map(|p| (p, false))
            .collect();
        // The one that has been there longest is the play, the copy another:
        // a copy made by hand mostly has the longer name.
        files.sort_by_key(|(p, _)| (p.as_os_str().len(), p.clone()));
        files.extend(
            archive::list(&self.plays)
                .into_iter()
                .map(|k| (k.play, true)),
        );
        let mut out: BTreeMap<String, Mine> = BTreeMap::new();
        let mut twins = Vec::new();
        for (path, archived) in files {
            if !disk::is(&path) || library::is_blank(&path).unwrap_or(true) {
                continue;
            }
            match Mine::read(path.clone(), archived) {
                Ok(m) if out.contains_key(&m.pack.id) => twins.push(m.path),
                Ok(m) => drop(out.insert(m.pack.id.clone(), m)),
                Err(e) => eprintln!("{e:#}"),
            }
        }
        (out, twins)
    }

    /// How each play here stands, with no word from the site.
    pub fn words(&self) -> Vec<(PathBuf, Word)> {
        let (mine, twins) = self.mine();
        let (state, here) = (self.state(), self.only_here());
        let mut out: Vec<(PathBuf, Word)> = twins.into_iter().map(|p| (p, Word::Twin)).collect();
        for (id, m) in mine.into_iter().filter(|(_, m)| !m.archived) {
            let base = self.base(&id);
            let word = if here.contains(&id) {
                Word::Here(base.is_some())
            } else if let Some(at) = state.shared.get(&id) {
                Word::Shared(at.clone())
            } else if let Some(why) = state.trouble.get(&id) {
                Word::Trouble(why.clone())
            } else if base.is_some_and(|b| Pack::read(&b).is_ok_and(|b| b == m.pack)) {
                Word::Online
            } else {
                Word::Waiting
            };
            out.push((m.path, word));
        }
        out
    }

    /// For good, here and on the site; the play is in the archive here. With
    /// the site out of reach, there as soon as it can be.
    pub fn erase(&self, at: &Path) -> Result<()> {
        let kept = archive::list(&self.plays).into_iter().find(|k| k.at == at);
        let id = kept
            .and_then(|k| disk::load(&k.play).ok())
            .map(|p| p.id)
            .filter(|id| !id.is_empty());
        if let Some(id) = &id
            && self.base(id).is_some()
        {
            self.change(|s| s.erase.insert(id.clone()))?;
        }
        archive::erase(at)
    }

    /// What is still to be chosen in the play at `path`.
    pub fn clashes(&self, path: &Path) -> Vec<Clash> {
        let id = disk::load(path).map(|p| p.id).unwrap_or_default();
        self.state().clashes.remove(&id).unwrap_or_default()
    }

    /// Chosen, or gone from the play since.
    pub fn settled(&self, path: &Path, clash: &Clash) -> Result<()> {
        let id = disk::load(path)?.id;
        self.change(|s| {
            if let Some(all) = s.clashes.get_mut(&id) {
                all.retain(|c| c != clash);
                if all.is_empty() {
                    s.clashes.remove(&id);
                }
            }
        })
    }

    /// One time over all the plays.
    pub fn round(&self, far: &dyn Far) -> Result<Round, Fault> {
        std::fs::create_dir_all(&self.dir)?;
        // Another window's round is as good as this one's.
        let one = std::fs::File::create(self.dir.join("kilit"))?;
        if one.try_lock().is_err() {
            return Ok(Round::default());
        }
        let _one = Alone(one);
        // With no folder of plays there is nothing to tell: a disk that
        // isn't in, not plays thrown away.
        if !self.plays.is_dir() {
            return Ok(Round::default());
        }
        for id in self.state().erase {
            far.erase(&id)?;
            let _ = std::fs::remove_file(self.base_file(&id));
            self.change(|s| {
                s.erase.remove(&id);
                s.clashes.remove(&id);
                s.archived.remove(&id);
            })?;
        }
        let list = far.list()?;
        let shared: BTreeMap<String, String> = list
            .plays
            .iter()
            .filter(|p| p.shared)
            .map(|p| (p.id.clone(), p.at.clone()))
            .collect();
        self.change(|s| s.shared.clone_from(&shared))?;
        let here = self.only_here();
        let (mut mine, _) = self.mine();
        if self.known_by_another_id(&mine, &list, &here, far)? {
            mine = self.mine().0;
        }
        let mut ids: BTreeSet<String> = mine.keys().cloned().collect();
        // Those of the site after ours, a play before its drafts.
        ids.retain(|id| !here.contains(id) && !shared.contains_key(id));
        let theirs = list.plays.iter().filter(|p| !p.shared);
        let mut new: Vec<&String> = theirs
            .filter(|p| !here.contains(&p.id) && !mine.contains_key(&p.id))
            .map(|p| &p.id)
            .collect();
        new.sort_by_key(|id| list.plays.iter().find(|p| p.id == **id).map(|p| p.at.len()));
        let mut out = Round::default();
        for id in ids.iter().chain(new) {
            let done = self.one(id, mine.remove(id), &list, far, &mut out);
            let why = match done {
                Ok(()) => None,
                Err(Fault::Away(e)) => return Err(Fault::Away(e)),
                Err(Fault::Here(e)) => Some(e),
            };
            self.change(|s| match why {
                Some(e) => drop(s.trouble.insert(id.clone(), e)),
                None => drop(s.trouble.remove(id)),
            })?;
        }
        Ok(out)
    }

    /// A play copied to the site by hand, before plays had ids, was given
    /// one there and another here. While the two still say the same they are
    /// one play, the site's; whether any was.
    fn known_by_another_id(
        &self,
        mine: &BTreeMap<String, Mine>,
        list: &List,
        here: &BTreeSet<String>,
        far: &dyn Far,
    ) -> Result<bool, Fault> {
        let there = |id: &String| {
            here.contains(id)
                || self.base_file(id).exists()
                || list.erased.contains(id)
                || list.plays.iter().any(|p| p.id == *id)
        };
        let mut lone: Vec<&Mine> = mine
            .iter()
            .filter(|(id, m)| !m.archived && !there(id))
            .map(|(_, m)| m)
            .collect();
        let theirs = list.plays.iter().filter(|p| {
            !p.shared
                && !p.archived
                && !here.contains(&p.id)
                && !mine.contains_key(&p.id)
                && !self.base_file(&p.id).exists()
        });
        let mut any = false;
        for p in theirs {
            if lone.is_empty() {
                break;
            }
            let bytes = match far.get(&p.id) {
                Ok(b) => b,
                Err(Fault::Away(e)) => return Err(Fault::Away(e)),
                Err(Fault::Here(_)) => continue,
            };
            let Ok(pack) = Pack::read(&bytes) else {
                continue;
            };
            let same = |m: &&Mine| {
                let mut ours = m.pack.clone();
                ours.id.clone_from(&pack.id);
                ours == pack
            };
            if let Some(i) = lone.iter().position(same) {
                disk::take_id(&lone.remove(i).path, &p.id)?;
                any = true;
            }
        }
        Ok(any)
    }

    fn one(
        &self,
        id: &str,
        mine: Option<Mine>,
        list: &List,
        far: &dyn Far,
        out: &mut Round,
    ) -> Result<(), Fault> {
        let theirs = list.plays.iter().find(|p| p.id == id);
        let base = self.base(id);
        let Some(mut mine) = mine else {
            // Had here once: its file was taken away by hand.
            if let Some(t) = theirs.filter(|t| !t.archived && base.is_none()) {
                let bytes = far.get(id)?;
                out.came.push(put_new(&self.plays, &t.at, &bytes)?);
                self.set_base(id, &bytes)?;
            }
            return Ok(());
        };
        if list.erased.iter().any(|e| e == id) {
            self.set_here(id, true)?;
            let _ = std::fs::remove_file(self.base_file(id));
            out.erased.push(mine.path);
            return Ok(());
        }
        let Some(theirs) = theirs else {
            // One put away here before it was ever there stays so.
            if mine.archived && base.is_none() {
                return Ok(());
            }
            let _ = std::fs::remove_file(self.base_file(id));
            match far.put(id, "", &self.at(&mine.path), &mine.bytes)? {
                Put::Stored => self.set_base(id, &mine.bytes)?,
                _ => out.again = true,
            }
            if mine.archived {
                far.archive(id, true)?;
            }
            self.archived(id, mine.archived)?;
            return Ok(());
        };
        let mut base = match base {
            Some(b) => b,
            None => {
                let bytes = far.get(id)?;
                if Pack::read(&bytes)? != mine.pack {
                    disk::new_play(&mine.path)?;
                    out.split.push(mine.path);
                    out.came.push(put_new(&self.plays, &theirs.at, &bytes)?);
                    self.set_base(id, &bytes)?;
                    return Ok(());
                }
                self.set_base(id, &bytes)?;
                bytes
            }
        };
        let was = Pack::read(&base)?;
        let written = mine.pack != was;
        if stamp(&base) != theirs.stamp {
            let bytes = far.get(id)?;
            let pack = Pack::read(&bytes)?;
            if pack != mine.pack && pack != was {
                let history = file::history_dir(&mine.path);
                // Both as they were, whole, whatever becomes of them.
                file::keep_version(&history, &mine.path, true)?;
                let (new, clashes) = if written {
                    file::keep_bytes(&history, &bytes)?;
                    let m = merge(&was, &mine.pack, &pack)?;
                    (m.pack.write()?, m.clashes)
                } else {
                    (bytes.clone(), Vec::new())
                };
                if !disk::replace(&mine.path, &mine.bytes, &new)? {
                    out.again = true;
                    return Ok(());
                }
                if !clashes.is_empty() {
                    self.change(|s| s.clashes.entry(id.into()).or_default().extend(clashes))?;
                }
                out.changed.push(mine.path.clone());
                mine = Mine::read(mine.path, mine.archived)?;
            }
            // What is here has all of theirs in it now.
            self.set_base(id, &bytes)?;
            base = bytes;
        }
        if mine.pack != Pack::read(&base)? {
            match far.put(id, &stamp(&base), &theirs.at, &mine.bytes)? {
                Put::Stored => self.set_base(id, &mine.bytes)?,
                _ => {
                    out.again = true;
                    return Ok(());
                }
            }
        }
        if mine.archived != theirs.archived {
            // They differ, so one side changed it since they were alike.
            let known = self.state().archived.contains(id);
            if mine.archived != known {
                far.archive(id, mine.archived)?;
            } else if theirs.archived && written {
                // Put away there, written on here: it is in use.
                far.archive(id, false)?;
            } else if theirs.archived {
                archive::keep_closed(&mine.path, &self.plays)?;
                mine.archived = true;
                out.changed.push(mine.path);
            } else {
                out.came.push(archive::bring_back(folder(&mine.path)?)?);
                mine.archived = false;
            }
        }
        self.archived(id, mine.archived)?;
        Ok(())
    }

    fn archived(&self, id: &str, on: bool) -> Result<()> {
        self.change(|s| {
            if on {
                s.archived.insert(id.to_string());
            } else {
                s.archived.remove(id);
            }
        })
    }

    /// Where a play is among the plays here.
    fn at(&self, path: &Path) -> String {
        let of = path
            .strip_prefix(&self.plays)
            .ok()
            .filter(|_| !archive::is_in(path))
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.file_name().unwrap_or_default().into());
        of.to_string_lossy().replace('\\', "/")
    }
}

#[cfg(test)]
mod tests;
