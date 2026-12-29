//! One play shared: it leaves its writer's own folder for a project of its
//! own (`Project::single`), where others reach it and it is written live.

use crate::projects::{self, Mode, Project};
use crate::{confine, people};
use dactile::dakt::disk;
use dactile::sidecar::Sidecar;
use std::path::{Path, PathBuf};

fn l(tr: &str, en: &str) -> String {
    dactile::lang::f(tr, en, &[])
}

/// `path`, if it is a play of `who`'s own that can be shared.
pub fn own_play(home: &Path, who: &str, path: &str) -> Result<PathBuf, String> {
    let plays = people::folder(home, who)
        .join("plays")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let play = confine::inside(&plays, path)?;
    if !play.is_file() || !disk::is(&play) {
        return Err(l(
            "Paylaşmak için oyunun yeni biçimde olması gerekir: önce yeni biçime çevir.",
            "To be shared, the play must be in the new format: convert it first.",
        ));
    }
    Ok(play)
}

/// Moves `who`'s own `play` to a project of its own, with its history, and
/// says where it is. If a step of it fails the play is where it was.
///
/// To be called while `who`'s server is stopped: it would hold the play.
pub fn start(home: &Path, who: &str, play: &Path) -> Result<(Project, PathBuf), String> {
    let pack = disk::load(play).map_err(|e| format!("{e:#}"))?;
    let title = dactile::dakt::get_field(&pack.text, "title");
    let stem = play
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let title = if title.trim().is_empty() {
        stem.clone()
    } else {
        title
    };
    let mut project = projects::blank(home, &title, who)?;
    project.single = true;
    project.mode = Mode::Together;
    let base = home.join("projects").join(&project.id);
    let dir = projects::folder(home, &project.id).join(&stem);
    let to = dir.join(play.file_name().unwrap_or_default());
    let history = dactile::file::history_under(&people::folder(home, who).join("share"), play);
    // The old `.tex` it was made from is hidden behind it, and goes along:
    // left alone it would show as a play again.
    let old = pack
        .data
        .play
        .was
        .as_ref()
        .map(|n| play.with_file_name(n))
        .filter(|p| p.is_file() && p.parent() == play.parent());

    let done = (|| -> Result<(), String> {
        let e = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(&dir).map_err(e)?;
        // The whole of it as it was, whatever becomes of the rest.
        std::fs::copy(play, base.join("paylasilmadan-once.dakt")).map_err(e)?;
        dactile::library::rename(play, &to, &[]).map_err(|e| format!("{e:#}"))?;
        if let Err(why) = projects::add(home, project.clone()) {
            dactile::library::rename(&to, play, &[]).map_err(|e| format!("{e:#}"))?;
            return Err(why);
        }
        Ok(())
    })();
    if let Err(why) = done {
        // Only what was made here, and never with the play in it.
        if !to.exists() {
            let _ = std::fs::remove_dir_all(&base);
        }
        return Err(why);
    }

    // It is shared now; what is left is tidying, and stops nothing.
    if history.is_dir() {
        let into = dactile::file::history_dir(&to);
        if let Some(up) = into.parent() {
            let _ = std::fs::create_dir_all(up);
        }
        let _ = std::fs::rename(&history, &into);
    }
    if let Some(old) = &old
        && let Some(name) = old.file_name()
    {
        let _ = dactile::library::rename(old, &dir.join(name), &[]);
    }
    // On its own there: what it was a draft of stays behind. Its own drafts
    // stay too, as plays of their own.
    let _ = disk::change(&to, |p| {
        p.data.play.parent = None;
        Ok(())
    });
    let names: Vec<String> = [Some(play), old.as_deref()]
        .into_iter()
        .flatten()
        .filter_map(|p| Some(p.file_name()?.to_string_lossy().to_string()))
        .collect();
    if let Some(beside) = play.parent() {
        for e in std::fs::read_dir(beside).into_iter().flatten().flatten() {
            let p = e.path();
            if (disk::is(&p) || p.extension().is_some_and(|x| x == "tex"))
                && let Ok(mut s) = Sidecar::load(&p)
                && s.parent.as_ref().is_some_and(|x| names.contains(x))
            {
                s.parent = None;
                let _ = s.save(&p);
            }
        }
        // Its folder, if nothing is left in it; never the plays' own.
        if beside.parent().is_some_and(|p| p.ends_with("plays")) {
            let _ = std::fs::remove_dir(beside);
        }
    }
    Ok((project, to.canonicalize().unwrap_or(to)))
}
