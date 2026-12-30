//! An account closed for good, with everything in it: asked for, waited
//! for, then done.
//!
//! No one is erased at once. Whoever asks takes a copy of all their plays
//! first (`pack`): with none taken in the last day, asking is refused. The
//! account then goes on as it was for thirty days, and they may change
//! their mind; the site's owner taking someone off the list starts the same
//! thirty days, which only the owner stops. After that `Gate::see_off`
//! erases it.
//!
//! A play they wrote with others stays with the others. One nobody else
//! writes goes, whoever it was being read by.

use crate::door::now;
use crate::people::{self, DAYS, Errand, Person};
use crate::projects::{self, Project};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Seek, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;

/// Between asking and erasing.
pub const WAIT: u64 = 30 * DAYS;
/// A copy taken this long ago still counts as one.
const FRESH: u64 = DAYS;
/// This long before the end, they are told again.
const SOON: u64 = 3 * DAYS;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leaving {
    /// The second the account is erased.
    pub ends: u64,
    /// The site's owner took them off: they can't stay by themselves.
    #[serde(default)]
    pub sent: bool,
    /// They were told it is near.
    #[serde(default)]
    pub told: bool,
}

fn lang(tr: &str, en: &str) -> String {
    dactile::lang::f(tr, en, &[])
}

impl Person {
    /// Their time is up: no way in any more, though not erased yet.
    pub fn over(&self) -> bool {
        self.leaving.as_ref().is_some_and(|l| l.ends <= now())
    }

    /// They have a copy of their plays, taken a short while ago.
    pub fn took_all(&self) -> bool {
        self.took + FRESH > now()
    }
}

/// The whole copy went to them.
pub fn took(home: &Path, id: &str) -> Result<(), String> {
    people::change(home, id, |p| {
        p.took = now();
        Ok(())
    })
    .map(|_| ())
}

/// `id` asks to be erased.
pub fn ask(home: &Path, id: &str) -> Result<Person, String> {
    people::change(home, id, |p| {
        if p.owner() {
            return Err(lang(
                "Site sahibinin hesabı silinmez.",
                "The site owner's account can't be erased.",
            ));
        }
        if !p.took_all() {
            return Err(lang(
                "Önce bütün oyunlarını indir.",
                "Download all your plays first.",
            ));
        }
        p.leaving.get_or_insert(Leaving {
            ends: now() + WAIT,
            sent: false,
            told: false,
        });
        Ok(())
    })
}

/// The owner takes `id` off, `wait` seconds from now.
pub fn send_off(home: &Path, id: &str, wait: u64) -> Result<Person, String> {
    people::change(home, id, |p| {
        if p.owner() {
            return Err(lang(
                "Site sahibi listeden çıkarılamaz.",
                "The site's owner can't be taken off the list.",
            ));
        }
        let ends = now() + wait;
        let had = p.leaving.take();
        p.leaving = Some(Leaving {
            ends: had.as_ref().map_or(ends, |l| l.ends.min(ends)),
            sent: true,
            told: had.is_some_and(|l| l.told),
        });
        Ok(())
    })
}

/// `id` stays after all; `by_owner`: the site's owner says so.
pub fn stay(home: &Path, id: &str, by_owner: bool) -> Result<Person, String> {
    people::change(home, id, |p| {
        if !by_owner && (p.over() || p.leaving.as_ref().is_some_and(|l| l.sent)) {
            return Err(lang(
                "Hesabını site sahibi kapatıyor; vazgeçmek onun elinde.",
                "The site's owner is closing your account; only they can stop it.",
            ));
        }
        p.leaving = None;
        Ok(())
    })
}

/// A way to stay by mail, without signing in: good until the end, once.
pub fn way_to_stay(home: &Path, p: &Person) -> Result<String, String> {
    let ends = p.leaving.as_ref().map_or(0, |l| l.ends);
    let errand = Errand::Kal { id: p.id.clone() };
    people::make(home, errand, ends.saturating_sub(now()))
}

/// Whoever has `code` from their mail stays.
pub fn stay_by(home: &Path, code: &str) -> Result<Person, String> {
    match people::take(home, code, |e| matches!(e, Errand::Kal { .. })) {
        Some(Errand::Kal { id }) => stay(home, &id, false),
        _ => Err(lang(
            "Bu bağlantı artık geçerli değil. Girebiliyorsan Ayarlar'daki Hesabım bölümünden vazgeçebilirsin.",
            "This link is no longer good. If you can sign in, you can stop it under My account in Settings.",
        )),
    }
}

/// Those whose end is near and who haven't been told; told now.
pub fn near(home: &Path) -> Vec<Person> {
    let soon = |p: &Person| {
        p.leaving
            .as_ref()
            .is_some_and(|l| !l.told && l.ends > now() && l.ends < now() + SOON)
    };
    people::list(home)
        .into_iter()
        .filter(soon)
        .filter_map(|p| {
            people::change(home, &p.id, |p| {
                if let Some(l) = &mut p.leaving {
                    l.told = true;
                }
                Ok(())
            })
            .ok()
        })
        .collect()
}

/// What becomes of the shared plays and projects `who` is in: those that go
/// with them, and those that stay with the others.
pub fn split(home: &Path, who: &str) -> (Vec<Project>, Vec<Project>) {
    projects::of(home, who)
        .into_iter()
        .map(|(p, _)| p)
        .partition(|p| !p.members.iter().any(|(id, r)| id != who && r.writes()))
}

/// Erases `who`: their shared plays that go, their folder, and last their
/// place on the list, so that one cut short is found and finished. Which
/// shared ones went, and which stayed. Their server must be stopped.
pub fn erase(home: &Path, who: &str) -> Result<(Vec<Project>, Vec<Project>), String> {
    let (go, stay) = split(home, who);
    for p in &go {
        gone(&home.join("projects").join(&p.id))?;
    }
    projects::without(home, who, &go)?;
    if !people::valid_id(who) {
        return Err(format!("{who} is no user name"));
    }
    gone(&people::folder(home, who))?;
    people::remove(home, who)?;
    Ok((go, stay))
}

fn gone(dir: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {e}", dir.display()))
        }
        _ => Ok(()),
    }
}

/// Everything `who` wrote, in one zip: their plays with the archive, the
/// earlier versions, and the shared plays they write in. It has no name on
/// the disk: nothing is left behind, however the download ends.
pub fn pack(home: &Path, who: &str) -> anyhow::Result<File> {
    let at = home.join(format!("gate/secret/indir-{}", crate::door::random()?));
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&at)?;
    std::fs::remove_file(&at)?;
    let mut zip = zip::ZipWriter::new(file);
    let own = people::folder(home, who);
    let (plays, old) = dactile::lang::l("Oyunlar|Eski sürümler", "Plays|Earlier versions")
        .split_once('|')
        .unwrap_or_default();
    put(&mut zip, &own.join("plays"), plays)?;
    put(&mut zip, &own.join("share/dactile/history"), old)?;
    let together = dactile::lang::l("Birlikte", "Together");
    for (p, role) in projects::of(home, who) {
        if !role.writes() {
            continue;
        }
        // Two projects may have one name: their folders' don't clash.
        let to = format!("{together}/{}", p.id);
        put(&mut zip, &projects::folder(home, &p.id), &to)?;
        let history = home.join("projects").join(&p.id).join("history");
        put(&mut zip, &history, &format!("{to}/{old}"))?;
    }
    let mut file = zip.finish()?;
    file.flush()?;
    file.rewind()?;
    Ok(file)
}

/// The files under `dir` into the zip, under `to`; links are not followed.
fn put(zip: &mut zip::ZipWriter<File>, dir: &Path, to: &str) -> anyhow::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let how = SimpleFileOptions::default().large_file(true);
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().to_string();
        // The archive is hidden on the site; here it is to be seen.
        let name = if name == dactile::archive::FOLDER {
            dactile::lang::l("Arşiv", "Archive")
        } else {
            &name
        };
        let to = format!("{to}/{name}");
        let kind = e.file_type()?;
        if kind.is_dir() {
            put(zip, &e.path(), &to)?;
        } else if kind.is_file() {
            zip.start_file(to, how)?;
            std::io::copy(&mut File::open(e.path())?, zip)?;
        }
    }
    Ok(())
}
