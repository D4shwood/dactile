//! A play's link: "anyone with it comes in", as what the play's owner says.
//!
//! Someone with no account reads by it, in the play's room and nowhere else
//! (`room.rs`, `Guest`). One that says more (notes, writing) is an
//! invitation too: whoever has it may open an account by it, and is in the
//! play as the link says. It lasts until its owner closes or renews it.
//!
//! Kept in `gate/secret/links.json`, which no backup takes: a link is a way
//! in, as a password is.

use crate::door;
use crate::people;
use crate::projects::{self, Project, Role};
use dactile::dakt::disk;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Accounts one link opens in a day, at the most.
const ACCOUNTS: usize = 20;
const DAY: u64 = 24 * 3600;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub code: String,
    pub project: String,
    /// The play, from the project's folder.
    pub file: PathBuf,
    /// What whoever comes by it is: never an admin.
    pub role: Role,
    /// Someone with no account sees the notes.
    #[serde(default)]
    pub notes: bool,
    /// When accounts were opened by it, within the day.
    #[serde(default)]
    pub accounts: Vec<u64>,
}

/// Held while the list changes: strangers open accounts at the same time.
pub fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn file(home: &Path) -> PathBuf {
    home.join("gate/secret/links.json")
}

fn list(home: &Path) -> Vec<Link> {
    std::fs::read_to_string(file(home))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn keep(home: &Path, all: &[Link]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(all).map_err(|e| e.to_string())?;
    people::write(&file(home), &text, true).map_err(|e| e.to_string())
}

/// Where the play of `link` is now. One shared by itself is found under a
/// new name too: it is the only one there.
pub fn play_of(home: &Path, link: &Link, project: &Project) -> Option<PathBuf> {
    let dir = projects::folder(home, &project.id);
    let at = dir.join(&link.file);
    if at.is_file() {
        return Some(at);
    }
    if !project.single {
        return None;
    }
    let mut plays = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .flat_map(|e| std::fs::read_dir(e.path()).into_iter().flatten().flatten())
        .map(|e| e.path())
        .filter(|p| disk::is(p));
    let one = plays.next()?;
    plays.next().is_none().then_some(one)
}

/// The link of `play`, a project's.
pub fn of(home: &Path, project: &Project, play: &Path) -> Option<Link> {
    let play = play.canonicalize().ok()?;
    list(home)
        .into_iter()
        .filter(|l| l.project == project.id)
        .find(|l| {
            play_of(home, l, project).is_some_and(|p| p.canonicalize().is_ok_and(|p| p == play))
        })
}

/// The link `code` is, the project it lets into and the play.
pub fn find(home: &Path, code: &str) -> Option<(Link, Project, PathBuf)> {
    let link = list(home).into_iter().find(|l| door::same(&l.code, code))?;
    let project = projects::find(home, &link.project)?;
    let play = play_of(home, &link, &project)?;
    Some((link, project, play))
}

/// Opens the link of `play`, or changes what it says; `fresh`: a new one,
/// and the old one is no longer good. With no `role` it is closed.
pub fn set(
    home: &Path,
    project: &Project,
    play: &Path,
    role: Option<Role>,
    notes: bool,
    fresh: bool,
) -> Result<Option<Link>, String> {
    let l = |tr: &str, en: &str| dactile::lang::f(tr, en, &[]);
    let had = of(home, project, play);
    let mut all = list(home);
    all.retain(|x| Some(&x.code) != had.as_ref().map(|h| &h.code));
    let Some(role) = role else {
        keep(home, &all)?;
        return Ok(None);
    };
    if role == Role::Admin {
        return Err(l(
            "Bir link kimseyi sahip yapmaz.",
            "A link makes no one the owner.",
        ));
    }
    if !disk::is(play) {
        return Err(l(
            "Linkle okunması için oyunun yeni biçimde olması gerekir.",
            "To be read by a link, the play must be in the new format.",
        ));
    }
    // Coming in is to the project: by one play's link, not to all of them.
    if !project.single && role != Role::Viewer {
        return Err(l(
            "Bir projenin oyunu linkle yalnızca okunur; yazacak kişiyi projeye ekle.",
            "A project's play is only read by its link; put who is to write in the project.",
        ));
    }
    let dir = projects::folder(home, &project.id)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let at = play.canonicalize().map_err(|e| e.to_string())?;
    let link = Link {
        code: match &had {
            Some(h) if !fresh => h.code.clone(),
            _ => door::code().map_err(|e| e.to_string())?,
        },
        project: project.id.clone(),
        file: at
            .strip_prefix(&dir)
            .map_err(|e| e.to_string())?
            .to_path_buf(),
        role,
        notes,
        accounts: had.map(|h| h.accounts).unwrap_or_default(),
    };
    all.push(link.clone());
    keep(home, &all)?;
    Ok(Some(link))
}

/// The links of `from`, another site's folder, whose projects came here:
/// the same links go on working.
pub fn take_in(home: &Path, from: &Path) -> Result<(), String> {
    let theirs = list(from);
    if theirs.is_empty() {
        return Ok(());
    }
    let mut all = list(home);
    all.extend(theirs);
    keep(home, &all)
}

/// The links of a project that is no more.
pub fn forget(home: &Path, project: &str) -> Result<(), String> {
    let mut all = list(home);
    all.retain(|l| l.project != project);
    keep(home, &all)
}

/// One more account by the link `code`, if the day has room for it.
pub fn count(home: &Path, code: &str) -> Result<(), String> {
    let mut all = list(home);
    let now = door::now();
    let link = all
        .iter_mut()
        .find(|l| door::same(&l.code, code))
        .ok_or_else(|| dactile::lang::f("Bu link kapatıldı.", "This link was closed.", &[]))?;
    link.accounts.retain(|t| now.saturating_sub(*t) < DAY);
    if link.accounts.len() >= ACCOUNTS {
        return Err(dactile::lang::f(
            "Bu linkle bugün çok hesap açıldı; yarın yine dene.",
            "Many accounts were opened by this link today; try again tomorrow.",
            &[],
        ));
    }
    link.accounts.push(now);
    keep(home, &all)
}
