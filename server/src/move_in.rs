//! One site's people and plays moved into another's: the trial site's, when
//! it closes, into the real one. `dactile-gate move-in <the other's folder>`
//! with neither site running.
//!
//! The other folder is only read. Everything is copied beside its place
//! first, put right there, and compared; only then does it go in. Sessions,
//! sign-in links and codes stay behind: those are ways in, of that site.

use crate::people::{self, Person};
use crate::{links, projects};
use anyhow::{Context, Result, bail};
use dactile::{file, library};
use std::fs;
use std::path::{Path, PathBuf};

/// Where it waits until all of it is right.
const COMING: &str = "gelen";
/// What was here in the folder of someone who comes: kept.
const BEFORE: &str = "onceki";

#[derive(Debug, Default, PartialEq)]
pub struct Moved {
    pub people: Vec<String>,
    pub projects: Vec<String>,
    pub plays: usize,
    /// Plays whose earlier versions came with them.
    pub histories: usize,
    /// Earlier versions of plays that are no longer there: they came too,
    /// and nothing asks for them, as before.
    pub left: usize,
}

/// Moves all of `from` into `home`; with `look`, only says what it would.
pub fn move_in(home: &Path, from: &Path, look: bool) -> Result<Moved> {
    let home = home.canonicalize()?;
    let from = from
        .canonicalize()
        .with_context(|| format!("{}", from.display()))?;
    if from.starts_with(&home) || home.starts_with(&from) {
        bail!("one of the two folders is in the other");
    }
    let coming = people::list(&from);
    let shared = projects::list(&from);
    if coming.is_empty() {
        bail!("{}: no one is on its list", from.display());
    }
    fits(&home, &from, &coming, &shared)?;

    let mut said = Moved {
        people: coming.iter().map(|p| p.id.clone()).collect(),
        projects: shared.iter().map(|p| p.id.clone()).collect(),
        ..Moved::default()
    };
    let folders: Vec<PathBuf> = coming
        .iter()
        .map(|p| Path::new("people").join(&p.id))
        .chain(shared.iter().map(|p| Path::new("projects").join(&p.id)))
        .filter(|f| from.join(f).is_dir())
        .collect();
    for f in &folders {
        said.plays += plays(&from.join(f))?.len();
    }
    if look {
        return Ok(said);
    }

    let wait = home.join(COMING);
    if wait.exists() {
        fs::remove_dir_all(&wait)?;
    }
    let done = folders.iter().try_for_each(|f| {
        copy(&from.join(f), &wait.join(f))?;
        same(&from.join(f), &wait.join(f))?;
        let (with, left) = histories(&from, &home, &wait, f)?;
        said.histories += with;
        said.left += left;
        paths(&wait.join(f), &from, &home)
    });
    if let Err(e) = done {
        let _ = fs::remove_dir_all(&wait);
        return Err(e);
    }

    // From here on it goes in: folders first, then the lists that name them.
    let before = home.join(BEFORE);
    for f in &folders {
        let to = home.join(f);
        if to.exists() {
            let aside = before.join(f);
            fs::create_dir_all(aside.parent().context("no folder")?)?;
            fs::rename(&to, &aside).with_context(|| format!("{}", aside.display()))?;
        }
        fs::create_dir_all(to.parent().context("no folder")?)?;
        fs::rename(wait.join(f), &to).with_context(|| format!("{}", to.display()))?;
    }
    fs::remove_dir_all(&wait)?;
    let said_so = |r: Result<(), String>| r.map_err(|e| anyhow::anyhow!(e));
    said_so(people::take_in(&home, &from))?;
    for p in shared {
        said_so(projects::add(&home, p))?;
    }
    said_so(links::take_in(&home, &from))?;
    Ok(said)
}

/// Whether all of it can go in, asked before anything is written.
fn fits(home: &Path, from: &Path, coming: &[Person], shared: &[projects::Project]) -> Result<()> {
    let here = people::list(home);
    for p in coming {
        // Someone on both lists is one person, if what is here is empty.
        if !plays(&people::folder(home, &p.id))?.is_empty() {
            bail!("{} has plays here already", p.id);
        }
        if home.join(BEFORE).join("people").join(&p.id).exists() {
            bail!("{} was moved in before", p.id);
        }
        if let Some(other) = here
            .iter()
            .find(|h| !p.mail.is_empty() && h.mail == p.mail && h.id != p.id)
        {
            bail!("{} and {} here have one address", p.id, other.id);
        }
    }
    for p in shared {
        if projects::find(home, &p.id).is_some() || home.join("projects").join(&p.id).exists() {
            bail!("there is a project {} here already", p.id);
        }
    }
    for top in ["people", "projects"] {
        for f in plays(&from.join(top))? {
            if let Some(who) = file::holder(&f) {
                bail!("{} is open ({who}): stop the site first", f.display());
            }
        }
    }
    Ok(())
}

/// Every play in `dir`, the archive's too; none where there is no folder.
fn plays(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    each(dir, &mut |f| {
        if library::is_play_file(f) && !f.ancestors().any(is_history) {
            out.push(f.to_path_buf());
        }
        Ok(())
    })?;
    Ok(out)
}

/// `what` for every file in `dir`, but for what is only a cache.
fn each(dir: &Path, what: &mut impl FnMut(&Path) -> Result<()>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for e in fs::read_dir(dir).with_context(|| format!("{}", dir.display()))? {
        let e = e?;
        let (path, kind) = (e.path(), e.file_type()?);
        if kind.is_symlink() {
            bail!("{} is a link: not taken", path.display());
        }
        if !kind.is_dir() {
            what(&path)?;
        } else if !is_cache(&path) {
            each(&path, what)?;
        }
    }
    Ok(())
}

/// `people/<id>/cache`, and not a play's folder that is called so.
fn is_cache(dir: &Path) -> bool {
    let mut up = dir.iter().rev();
    up.next().is_some_and(|n| n == "cache") && up.nth(1).is_some_and(|n| n == "people")
}

/// Where earlier versions are kept, a project's or a person's, and not a
/// play's folder that is called so.
fn is_history(dir: &Path) -> bool {
    let mut up = dir.iter().rev();
    let is = |n: Option<&std::ffi::OsStr>, what: &str| n.is_some_and(|n| n == what);
    if !is(up.next(), "history") {
        return false;
    }
    let (over, above) = (up.next(), up.next());
    is(above, "projects") || (is(over, "dactile") && is(above, "share"))
}

/// The folder and all in it, each file with the time it was written: the
/// list of plays goes by it.
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    each(from, &mut |f| {
        let into = to.join(f.strip_prefix(from)?);
        fs::create_dir_all(into.parent().context("no folder")?)?;
        fs::copy(f, &into).with_context(|| format!("copying {}", f.display()))?;
        let when = fs::metadata(f)?.modified()?;
        fs::File::options()
            .write(true)
            .open(&into)
            .and_then(|o| o.set_modified(when))
            .with_context(|| format!("{}", into.display()))
    })
}

/// That nothing is missing or other than it was.
fn same(from: &Path, to: &Path) -> Result<()> {
    each(from, &mut |f| {
        if fs::read(f)? != fs::read(to.join(f.strip_prefix(from)?))? {
            bail!("{} did not copy as it is", f.display());
        }
        Ok(())
    })
}

/// A play's earlier versions are in a folder named after where the play is:
/// under the new place's name, or they would be there and never found. How
/// many were renamed, and how many folders are of no play.
fn histories(from: &Path, home: &Path, wait: &Path, folder: &Path) -> Result<(usize, usize)> {
    let kept = if folder.starts_with("projects") {
        folder.join("history")
    } else {
        folder.join("share/dactile/history")
    };
    let all = wait.join(&kept);
    let count = |d: &Path| fs::read_dir(d).map_or(0, |d| d.count());
    let before = count(&all);
    let mut with = 0;
    for play in plays(&from.join(folder))? {
        let old = file::history_name(&play);
        let new = file::history_name(&home.join(play.strip_prefix(from)?));
        if !all.join(&old).is_dir() {
            continue;
        }
        if all.join(&new).exists() {
            bail!("{}: two histories of one name", play.display());
        }
        fs::rename(all.join(&old), all.join(&new))?;
        with += 1;
    }
    Ok((with, before - with))
}

/// The old place's name in the settings (which folder, the plays opened
/// lately) and in the trash's notes becomes the new one's. A play's own
/// files don't say where they are, and are left as they came.
fn paths(folder: &Path, from: &Path, home: &Path) -> Result<()> {
    let old = format!("{}/", from.display());
    let new = format!("{}/", home.display());
    let own = folder.to_path_buf();
    let mut change = Vec::new();
    each(folder, &mut |f| {
        let at = f.strip_prefix(&own)?;
        if at.starts_with("config") || at.starts_with("share/Trash/info") {
            change.push(f.to_path_buf());
        }
        Ok(())
    })?;
    for f in change {
        let Ok(text) = fs::read_to_string(&f) else {
            continue;
        };
        if text.contains(&old) {
            fs::write(&f, text.replace(&old, &new))?;
        }
    }
    Ok(())
}
