//! The archive: a play taken off the list with all that goes with it, to
//! come back as it was or go for good.
//!
//! It is `.arsiv/` in the plays' folder (a shared project's plays have one
//! of their own), where a backup finds it and the list doesn't look. Each
//! play there has a folder: its files, its earlier versions, and
//! `arsiv.toml`, which says where they were.

use crate::sidecar::Sidecar;
use crate::{casting, file, lang, library};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const FOLDER: &str = ".arsiv";
const NOTE: &str = "arsiv.toml";
/// The earlier versions of the files here, each under its file's name.
const HISTORY: &str = "gecmis";

#[derive(Debug, Serialize, Deserialize)]
struct Note {
    /// When, in seconds since 1970.
    at: u64,
    /// Where the files were, the play first: from the plays' folder, or in
    /// full if they weren't in it.
    was: Vec<PathBuf>,
}

/// A play in the archive.
#[derive(Debug, Clone)]
pub struct Kept {
    /// Its folder in the archive, which names it.
    pub at: PathBuf,
    /// The play's file there.
    pub play: PathBuf,
    pub when: u64,
}

/// Whether `path` is in an archive.
pub fn is_in(path: &Path) -> bool {
    path.components().any(|c| c.as_os_str() == FOLDER)
}

/// The folder of plays whose archive `play` goes to: its project's, if it
/// is a shared one's, or `plays`.
fn plays_of(play: &Path, plays: &Path) -> PathBuf {
    file::project_of(play).map_or_else(|| plays.to_path_buf(), |p| p.join("plays"))
}

/// Everything of a play's: the `.tex` it was made from too, which would
/// show as a play again without it.
fn all_of(play: &Path) -> Vec<PathBuf> {
    let old = Sidecar::load(play)
        .ok()
        .and_then(|s| s.was)
        .map(|n| play.with_file_name(n))
        .filter(|p| p.is_file() && p.parent() == play.parent());
    let mut out = vec![play.to_path_buf()];
    out.extend(library::companions(play));
    if let Some(old) = old {
        out.push(old.clone());
        out.extend(library::companions(&old));
    }
    for tr in [true, false] {
        let table = casting::table_path_in(play, "pdf", tr);
        if table.is_file()
            && !["tex", "dakt"]
                .iter()
                .any(|x| table.with_extension(x).exists())
        {
            out.push(table);
        }
        // Only what Dactile made in it: a folder with more is theirs.
        let copies = casting::copies_dir_in(play, tr);
        let made = |d: &Path| {
            fs::read_dir(d).is_ok_and(|mut f| {
                f.all(|e| e.is_ok_and(|e| e.path().extension().is_some_and(|x| x == "pdf")))
            })
        };
        if copies.is_dir() && made(&copies) {
            out.push(copies);
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.clone()));
    out
}

/// Takes `play` to the archive of `plays` (or of its own project).
pub fn keep(play: &Path, plays: &Path) -> Result<Kept> {
    // Asked again here: it may have been opened since the list was drawn.
    if let Some(who) = file::holder(play) {
        bail!(
            "{}",
            lang::f(
                "Başka bir Dactile'da açık ({}).",
                "Open in another Dactile ({}).",
                &[&who],
            )
        );
    }
    let play = std::path::absolute(play)?;
    if !play.is_file() || is_in(&play) {
        bail!("{}: not a play to archive", play.display());
    }
    let root = plays_of(&play, plays);
    let root = file::real(&root).unwrap_or(root);
    let beside = file::real(play.parent().context("no folder")?)?;
    let files = all_of(&play);
    let histories: Vec<(PathBuf, PathBuf)> = files
        .iter()
        .filter(|f| library::is_play_file(f))
        .filter_map(|f| {
            Some((
                file::history_dir(f),
                Path::new(HISTORY).join(f.file_name()?),
            ))
        })
        .filter(|(dir, _)| dir.is_dir())
        .collect();
    let at = new_place(&root.join(FOLDER), &play)?;
    let note = Note {
        at: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        was: files
            .iter()
            .map(|f| {
                let full = beside.join(f.file_name().unwrap_or_default());
                full.strip_prefix(&root)
                    .map(Path::to_path_buf)
                    .unwrap_or(full)
            })
            .collect(),
    };
    // Said before anything is moved: stopped midway, the files have their
    // way back.
    if let Err(e) = toml::to_string(&note)
        .map_err(anyhow::Error::from)
        .and_then(|t| file::write_atomic(&at.join(NOTE), &t))
    {
        let _ = fs::remove_dir_all(&at);
        return Err(e);
    }
    let mut done: Vec<(&PathBuf, PathBuf)> = Vec::new();
    for f in &files {
        let to = at.join(f.file_name().unwrap_or_default());
        if let Err(e) = move_to(f, &to) {
            let back = done
                .iter()
                .rev()
                .all(|(from, to)| move_to(to, from).is_ok());
            // Never with a file of theirs still in it.
            if back {
                let _ = fs::remove_dir_all(&at);
            }
            return Err(e).with_context(|| format!("archiving {}", f.display()));
        }
        done.push((f, to));
    }
    for (dir, to) in histories {
        let to = at.join(to);
        let _ = fs::create_dir_all(at.join(HISTORY));
        let _ = move_to(&dir, &to);
    }
    // What a room or a lock left beside it, and its folder if that was all.
    let _ = fs::remove_file(file::lock_path(&play));
    if let Some(name) = play.file_name() {
        let room = format!(".{}.dactile-y", name.to_string_lossy());
        let _ = fs::remove_file(play.with_file_name(room));
    }
    if beside != root {
        let _ = fs::remove_dir(&beside);
    }
    Ok(Kept {
        play: at.join(play.file_name().unwrap_or_default()),
        when: note.at,
        at,
    })
}

/// `keep`, by a site or another computer and not by one who is looking at
/// the play: not from under a page that has it open.
pub fn keep_closed(play: &Path, plays: &Path) -> Result<Kept> {
    if file::is_open(play) {
        bail!(
            "{}",
            lang::l(
                "Oyun şu an açık; kapanınca arşive gider.",
                "The play is open now; it goes to the archive once it is closed.",
            )
        );
    }
    keep(play, plays)
}

/// A folder of its own in the archive, named after the play.
fn new_place(archive: &Path, play: &Path) -> Result<PathBuf> {
    fs::create_dir_all(archive)?;
    let stem = play.file_stem().unwrap_or_default().to_string_lossy();
    let mut n = 1;
    loop {
        let name = if n == 1 {
            stem.to_string()
        } else {
            format!("{stem}-{n}")
        };
        let at = archive.join(name);
        match fs::create_dir(&at) {
            Ok(()) => return Ok(at),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

fn read(at: &Path) -> Result<(Note, Kept)> {
    // Only a folder of an archive: what is asked for here is erased.
    if at.parent().and_then(Path::file_name) != Some(FOLDER.as_ref())
        || !matches!(at.components().next_back(), Some(Component::Normal(_)))
    {
        bail!("{}: not in the archive", at.display());
    }
    let note: Note = toml::from_str(&fs::read_to_string(at.join(NOTE))?)?;
    let name = note
        .was
        .first()
        .and_then(|p| p.file_name())
        .context("an empty note")?;
    let kept = Kept {
        at: at.to_path_buf(),
        play: at.join(name),
        when: note.at,
    };
    Ok((note, kept))
}

/// What is in the archive of `plays`, the last put there first.
pub fn list(plays: &Path) -> Vec<Kept> {
    let mut out: Vec<Kept> = fs::read_dir(plays.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| read(&e.path()).ok())
        .map(|(_, k)| k)
        .filter(|k| k.play.is_file())
        .collect();
    out.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| b.at.cmp(&a.at)));
    out
}

/// Back where it was; if a place is taken by now, all of it together in a
/// folder of its own. Where the play is.
pub fn bring_back(at: &Path) -> Result<PathBuf> {
    let (note, kept) = read(at)?;
    let root = at
        .parent()
        .and_then(Path::parent)
        .context("no plays' folder")?;
    let mut ways: Vec<(PathBuf, PathBuf)> = note
        .was
        .iter()
        .filter_map(|w| Some((at.join(w.file_name()?), root.join(w))))
        .filter(|(from, _)| from.exists())
        .collect();
    let play = kept.play.file_name().context("no name")?.to_owned();
    if ways.first().is_none_or(|(from, _)| *from != kept.play) {
        bail!("{}: the play is not here", at.display());
    }
    let beside = ways[0].1.parent().context("no folder")?.to_path_buf();
    if ways.iter().any(|(_, to)| to.exists()) || fs::create_dir_all(&beside).is_err() {
        let fresh = library::new_folder(root, &play.to_string_lossy())?;
        for (from, to) in &mut ways {
            *to = fresh.join(from.file_name().unwrap_or_default());
        }
    }
    let mut done: Vec<&(PathBuf, PathBuf)> = Vec::new();
    for way in &ways {
        if let Err(e) = move_to(&way.0, &way.1) {
            for (from, to) in done.into_iter().rev() {
                let _ = move_to(to, from);
            }
            return Err(e).with_context(|| format!("bringing back {}", way.1.display()));
        }
        done.push(way);
    }
    for (from, to) in &ways {
        let kept = at.join(HISTORY).join(from.file_name().unwrap_or_default());
        if kept.is_dir() {
            let into = file::history_dir(to);
            if let Some(up) = into.parent() {
                let _ = fs::create_dir_all(up);
            }
            let _ = move_to(&kept, &into);
        }
    }
    // Empty but for the note and what couldn't go: versions stay behind
    // rather than be lost.
    let _ = fs::remove_dir(at.join(HISTORY));
    if !at.join(HISTORY).exists() {
        let _ = fs::remove_dir_all(at);
    }
    Ok(ways.swap_remove(0).1)
}

/// Gone for good, its earlier versions with it.
pub fn erase(at: &Path) -> Result<()> {
    read(at)?;
    fs::remove_dir_all(at).with_context(|| format!("erasing {}", at.display()))
}

/// A rename, or a copy and a removal across disks; never over anything.
fn move_to(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    match fs::rename(from, to) {
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {
            if from.is_dir() {
                copy_dir(from, to)?;
                fs::remove_dir_all(from)
            } else {
                fs::copy(from, to)?;
                fs::remove_file(from)
            }
        }
        r => r,
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let into = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &into)?;
        } else {
            fs::copy(e.path(), into)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Kar\n\nKişiler:\nADA\n\n## Köy\n\nADA: Kar.\n";

    /// A project's folder: its history is kept in it, off the real one.
    fn plays(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dactile-archive-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("plays/kar")).unwrap();
        fs::write(d.join(file::SHARED_MARK), "").unwrap();
        file::real(&d).unwrap().join("plays")
    }

    fn play(at: &Path, was: Option<&str>) {
        crate::dakt::disk::change(at, |p| {
            p.text = TEXT.into();
            p.data.play.was = was.map(String::from);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_play_goes_with_all_that_is_its_and_comes_back() {
        let d = plays("back");
        let kar = d.join("kar/kar.dakt");
        play(&kar, Some("kar.tex"));
        fs::write(d.join("kar/kar.tex"), "eski").unwrap();
        fs::write(d.join("kar/kar.pdf"), "pdf").unwrap();
        fs::write(d.join("kar/resim.png"), "onların").unwrap();
        let history = file::history_dir(&kar);
        file::snapshot(&history, "önceki", true).unwrap();
        let bytes = fs::read(&kar).unwrap();

        let kept = keep(&kar, &d).unwrap();
        assert!(!kar.exists() && !d.join("kar/kar.tex").exists() && !history.exists());
        assert!(
            d.join("kar/resim.png").exists(),
            "what isn't the play's stays"
        );
        assert!(is_in(&kept.play) && fs::read(&kept.play).unwrap() == bytes);
        let all = list(&d);
        assert_eq!((all.len(), &all[0].at), (1, &kept.at));

        assert_eq!(bring_back(&kept.at).unwrap(), kar);
        assert_eq!(fs::read(&kar).unwrap(), bytes);
        assert_eq!(fs::read_to_string(d.join("kar/kar.tex")).unwrap(), "eski");
        assert_eq!(file::versions(&file::history_dir(&kar)).len(), 1);
        assert!(list(&d).is_empty() && !kept.at.exists());
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_taken_place_is_left_alone() {
        let d = plays("taken");
        let kar = d.join("kar/kar.dakt");
        play(&kar, None);
        let first = keep(&kar, &d).unwrap();
        assert!(!d.join("kar").exists(), "its own folder goes with it");
        fs::create_dir_all(d.join("kar")).unwrap();
        fs::write(&kar, "yenisi").unwrap();
        let back = bring_back(&first.at).unwrap();
        assert_eq!(back, d.join("kar-2/kar.dakt"));
        assert_eq!(fs::read_to_string(&kar).unwrap(), "yenisi");
        // Two of one name are two in the archive.
        let (a, b) = (keep(&kar, &d).unwrap(), keep(&back, &d).unwrap());
        assert_ne!(a.at, b.at);
        assert_eq!(list(&d).len(), 2);
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }

    #[test]
    fn only_what_is_in_the_archive_is_erased() {
        let d = plays("erase");
        let kar = d.join("kar/kar.dakt");
        play(&kar, None);
        let kept = keep(&kar, &d).unwrap();
        for bad in [
            d.clone(),
            d.join(FOLDER),
            kept.at.join(".."),
            kept.play.clone(),
        ] {
            assert!(erase(&bad).is_err(), "{}", bad.display());
        }
        assert!(kept.play.exists());
        erase(&kept.at).unwrap();
        assert!(!kept.at.exists() && list(&d).is_empty());
        fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
