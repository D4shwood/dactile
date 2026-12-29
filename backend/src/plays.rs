//! What the start screen does to a play: a new draft of it, a copy, a new
//! name, the archive and back.

use dactile::config::{Config, tilde};
use dactile::dakt::{EXTENSION, disk};
use dactile::lang;
use dactile::library::{self, Play};
use dactile::outputs;
use dactile::{archive, file, sidecar::Sidecar};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A file or a folder, as the window shows it.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Spot {
    pub path: String,
    /// `~/…`.
    pub shown: String,
    /// Seconds since 1970.
    pub modified: Option<u64>,
}

fn spot(path: &Path, modified: Option<SystemTime>) -> Spot {
    Spot {
        path: path.display().to_string(),
        shown: tilde(path),
        modified: crate::play::secs(modified),
    }
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub struct CopiesSpot {
    #[serde(flatten)]
    pub at: Spot,
    pub pdfs: usize,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
pub struct DraftSpot {
    #[serde(flatten)]
    pub at: Spot,
    pub title: String,
    pub draft: Option<String>,
}

/// Where a play's things are, and whether it is somewhere temporary.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Files {
    pub folder: Spot,
    pub pdf: Option<Spot>,
    pub copies: Option<CopiesSpot>,
    pub table: Option<Spot>,
    pub drafts: Vec<DraftSpot>,
    pub temporary: bool,
}

pub fn files(play: &Path) -> Files {
    let o = outputs::of(play);
    let made = |m: outputs::Made| spot(&m.path, m.modified);
    Files {
        folder: spot(&o.folder, None),
        pdf: o.pdf.map(made),
        copies: o.copies.map(|c| CopiesSpot {
            at: spot(&c.path, c.modified),
            pdfs: c.pdfs,
        }),
        table: o.table.map(made),
        drafts: o
            .drafts
            .into_iter()
            .map(|d| DraftSpot {
                at: spot(&d.path, d.modified),
                title: d.title,
                draft: d.draft,
            })
            .collect(),
        temporary: outputs::is_temporary(play),
    }
}

/// The plays folder, as the start screen shows it.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Folder {
    pub path: String,
    pub shown: String,
    pub exists: bool,
    pub temporary: bool,
}

pub fn folder(cfg: &Config) -> Folder {
    let dir = cfg.plays_dir();
    Folder {
        path: dir.display().to_string(),
        shown: tilde(&dir),
        exists: dir.is_dir(),
        temporary: outputs::is_temporary(&dir),
    }
}

/// What a form starts from.
#[derive(Debug, Clone, Serialize)]
pub struct Start {
    pub title: String,
    pub draft: String,
    pub file: String,
}

pub fn fork_start(path: &Path, draft: Option<&str>, today: &str) -> Start {
    let draft = library::next_draft(draft.unwrap_or(""), today);
    Start {
        title: String::new(),
        file: library::fork_name(path, &draft),
        draft,
    }
}

pub fn copy_start(title: &str) -> Start {
    let title = lang::f("{} (kopya)", "{} (copy)", &[&title]);
    Start {
        file: library::file_name(&title),
        title,
        draft: String::new(),
    }
}

pub fn rename_start(path: &Path) -> Start {
    Start {
        title: file::read(path)
            .map(|t| library::on_cover(&t, "title"))
            .unwrap_or_default(),
        draft: String::new(),
        file: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
    }
}

/// `name` as a file next to `src`, with why it can't be.
fn beside(src: &Path, name: &str) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(lang::l("Dosya adı boş olamaz.", "The file name can't be empty.").into());
    }
    if name.contains('/') {
        return Err(lang::l(
            "Dosya adında / olamaz: yeni oyun öbürünün yanına yazılır.",
            "No / in the file name: the new play goes next to the other.",
        )
        .into());
    }
    // Whatever is typed, the play stays in the format it is in.
    let stem = library::stem_and_format(name).0;
    let ext = if disk::is(src) { EXTENSION } else { "tex" };
    Ok(src.with_file_name(format!("{stem}.{ext}")))
}

fn taken(path: &Path) -> String {
    lang::f("{} zaten var.", "{} already exists.", &[&tilde(path)])
}

fn held(path: &Path) -> Result<(), String> {
    match file::holder(path) {
        Some(who) => Err(lang::f(
            "Başka bir Dactile'da açık ({}).",
            "Open in another Dactile ({}).",
            &[&who],
        )),
        None => Ok(()),
    }
}

fn drafts_of(path: &Path, plays: &[Play]) -> Vec<PathBuf> {
    plays
        .iter()
        .filter(|p| p.parent.as_deref() == Some(path))
        .map(|p| p.path.clone())
        .collect()
}

/// Keeps a play outside the plays folder on the list.
fn listed(path: &Path, cfg: &mut Config) {
    if !library::list(cfg).iter().any(|p| p.path == path) {
        cfg.opened(path);
        keep(cfg);
    }
}

/// A draft (`draft` given: it remembers what it comes from) or a copy
/// (`title` given) of `src`, next to it. The character cards and the play's
/// own words go along.
pub fn make(
    src: &Path,
    title: Option<&str>,
    draft: Option<&str>,
    name: &str,
    cfg: &mut Config,
) -> Result<PathBuf, String> {
    let title = title.map(str::trim);
    if title == Some("") {
        return Err(lang::l("Başlık boş olamaz.", "The title can't be empty.").into());
    }
    let mut path = beside(src, name)?;
    // A draft goes next to its play; a copy is a play of its own, in a
    // folder of its own.
    if draft.is_none() {
        let file = path.file_name().unwrap_or_default().to_owned();
        path = library::new_folder(&cfg.plays_dir(), &file.to_string_lossy())
            .map_err(|e| format!("{e:#}"))?
            .join(file);
    }
    if path.exists() {
        return Err(taken(&path));
    }
    let text = file::read(src).map_err(|e| format!("{e:#}"))?;
    let text = library::derive(&text, title, draft.map(str::trim));
    library::write_from(src, &path, &text).map_err(|e| format!("{e:#}"))?;
    let mut side = Sidecar::load(src).unwrap_or_default();
    side.was = None;
    side.parent = draft
        .and(src.file_name())
        .map(|n| n.to_string_lossy().to_string());
    let _ = side.save(&path);
    listed(&path, cfg);
    Ok(path)
}

/// A new title and file name; its history and its drafts' links follow.
pub fn rename(from: &Path, title: &str, name: &str, cfg: &mut Config) -> Result<PathBuf, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err(lang::l("Başlık boş olamaz.", "The title can't be empty.").into());
    }
    held(from)?;
    let to = beside(from, name)?;
    if to != from {
        if to.exists() {
            return Err(taken(&to));
        }
        let drafts = drafts_of(from, &library::list(cfg));
        library::rename(from, &to, &drafts).map_err(|e| format!("{e:#}"))?;
        let (old, new) = (from.to_string_lossy(), to.to_string_lossy());
        for r in cfg.recent.iter_mut().filter(|r| **r == old) {
            *r = new.to_string();
        }
        keep(cfg);
    }
    let text = file::read(&to).map_err(|e| format!("{e:#}"))?;
    if library::on_cover(&text, "title") != title {
        file::write_play(&to, &library::derive(&text, Some(title), None))
            .map_err(|e| format!("{e:#}"))?;
    }
    Ok(to)
}

/// A play made one of the new format.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Converted {
    pub path: String,
    /// What didn't come over, each with its first line in the old play.
    pub left: Vec<(String, usize)>,
}

/// An old play in the new format, beside the old one, whose place it takes
/// on the start screen.
pub fn convert(from: &Path, cfg: &mut Config) -> Result<Converted, String> {
    let (to, left) = library::convert(from).map_err(|e| format!("{e:#}"))?;
    let (old, new) = (from.to_string_lossy(), to.to_string_lossy());
    for r in cfg.recent.iter_mut().filter(|r| **r == old) {
        *r = new.to_string();
    }
    keep(cfg);
    Ok(Converted {
        path: to.display().to_string(),
        left,
    })
}

/// The play stays in the old format, and isn't asked about again.
pub fn keep_old(path: &Path) -> Result<(), String> {
    let mut side = Sidecar::load(path).map_err(|e| format!("{e:#}"))?;
    side.stays_tex = true;
    side.save(path).map_err(|e| format!("{e:#}"))
}

/// The open `.dakt` play's file takes the name written on its page; whether
/// it moved.
pub fn follow_title(open: &mut crate::play::Open, cfg: &mut Config) -> Result<bool, String> {
    let from = open.path.clone();
    let drafts = drafts_of(&from, &library::list(cfg));
    if !open.follow_title(&drafts).map_err(|e| format!("{e:#}"))? {
        return Ok(false);
    }
    let (old, new) = (from.to_string_lossy(), open.path.to_string_lossy());
    for r in cfg.recent.iter_mut().filter(|r| **r == old) {
        *r = new.to_string();
    }
    keep(cfg);
    Ok(true)
}

/// How many drafts stay when the play goes.
pub fn drafts(path: &Path, cfg: &Config) -> usize {
    drafts_of(path, &library::list(cfg)).len()
}

/// A play in the archive, as the start screen shows it.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Archived {
    /// Its folder there, which names it.
    pub path: String,
    pub title: String,
    pub draft: Option<String>,
    /// When it was put there, in seconds since 1970.
    pub when: u64,
    /// The shared project it is of, on the web.
    pub project: Option<String>,
    /// Shared by itself: it comes back shared.
    pub shared: bool,
    /// Whether they may erase it.
    pub erases: bool,
}

/// What is in the archive of the plays in `plays`.
pub fn archived(plays: &Path) -> Vec<Archived> {
    archive::list(plays)
        .into_iter()
        .map(|k| {
            let play = library::read(&k.play, 150);
            Archived {
                path: k.at.display().to_string(),
                title: play
                    .as_ref()
                    .map_or_else(|| library::title_of("", &k.play), |p| p.title.clone()),
                draft: play.and_then(|p| p.draft),
                when: k.when,
                project: None,
                shared: false,
                erases: true,
            }
        })
        .collect()
}

/// The play and what goes with it to the archive: where it is there.
pub fn put_away(path: &Path, cfg: &mut Config) -> Result<PathBuf, String> {
    held(path)?;
    let kept = archive::keep(path, &cfg.plays_dir()).map_err(|e| format!("{e:#}"))?;
    let gone = path.to_string_lossy();
    cfg.recent.retain(|r| *r != gone);
    keep(cfg);
    Ok(kept.at)
}

/// Back from the archive: where the play is.
pub fn bring_back(at: &Path, cfg: &mut Config) -> Result<PathBuf, String> {
    let play = archive::bring_back(at).map_err(|e| format!("{e:#}"))?;
    if file::project_of(&play).is_none() {
        listed(&play, cfg);
    }
    Ok(play)
}

pub fn erase(at: &Path) -> Result<(), String> {
    archive::erase(at).map_err(|e| format!("{e:#}"))
}

/// The settings to disk; a test's stay in the test, off the real ones.
fn keep(cfg: &Config) {
    if !cfg!(test) {
        let _ = cfg.save_recent();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    #[test]
    fn a_new_plays_drafts_and_copies_hold_all_it_does() {
        let dir = std::env::temp_dir().join(format!("dactile-dakt-copies-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("kar.dakt");
        let text = "Kar\nYazan: Ada Yıldız\n\nKişiler:\nADA\n\n# \n## Köy\nADA: Kar.\n";
        disk::change(&src, |p| {
            p.text = text.into();
            p.data.look.clean = true;
            Ok(())
        })
        .unwrap();
        let mut cfg = Config {
            plays_dir: dir.display().to_string(),
            ..Config::default()
        };
        assert_eq!(fork_start(&src, None, "").file, "kar-0.2.dakt");
        let draft = make(&src, None, Some("0.2"), "kar-0.2.dakt", &mut cfg).unwrap();
        let pack = disk::load(&draft).unwrap();
        assert_eq!(library::on_cover(&pack.text, "draft"), "0.2");
        assert!(pack.data.look.clean);
        assert_eq!(pack.data.play.parent.as_deref(), Some("kar.dakt"));
        // Whatever ending is typed, it is the format it was.
        let copy = make(&src, Some("Kar (kopya)"), None, "kar-kopya.tex", &mut cfg).unwrap();
        assert!(copy.ends_with("kar-kopya/kar-kopya.dakt"), "{copy:?}");
        assert_eq!(rename_start(&copy).title, "Kar (kopya)");
        let moved = rename(&src, "Kar Masalı", "kar-masali", &mut cfg).unwrap();
        assert!(moved.ends_with("kar-masali.dakt") && !src.exists());
        let pack = disk::load(&moved).unwrap();
        assert_eq!(pack.text, text.replacen("Kar", "Kar Masalı", 1));
        assert!(pack.data.look.clean);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_old_play_takes_the_new_format_and_the_old_one_stays() {
        let dir = std::env::temp_dir().join(format!("dactile-convert-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("oyun.tex");
        std::fs::write(&src, PLAY).unwrap();
        let mut cfg = Config {
            plays_dir: dir.display().to_string(),
            recent: vec![src.display().to_string()],
            ..Config::default()
        };
        let draft = make(&src, None, Some("0.2"), "oyun-0.2.tex", &mut cfg).unwrap();
        let mut side = Sidecar::load(&src).unwrap();
        side.words = vec!["değirmenci".into()];
        side.save(&src).unwrap();
        let before = std::fs::read(dir.join("oyun.dactile.toml")).unwrap();
        assert!(library::asks_to_convert(&src, PLAY));

        let made = convert(&src, &mut cfg).unwrap();
        let new = PathBuf::from(&made.path);
        assert!(new.ends_with("oyun.dakt") && made.left.is_empty());
        assert_eq!(std::fs::read_to_string(&src).unwrap(), PLAY);
        assert_eq!(
            std::fs::read(dir.join("oyun.dactile.toml")).unwrap(),
            before
        );
        assert_eq!(Sidecar::load(&new).unwrap().words, ["değirmenci"]);
        assert_eq!(cfg.recent, std::slice::from_ref(&made.path));
        // On the list it stands for the old one, whose draft is now its own.
        let shown = |cfg: &Config| {
            let mut p: Vec<_> = library::list(cfg).into_iter().map(|p| p.path).collect();
            p.sort();
            p
        };
        assert_eq!(shown(&cfg), [draft.clone(), new.clone()]);
        assert_eq!(drafts(&new, &cfg), 1);
        assert_eq!(files(&new).drafts.len(), 1);
        // A draft of it doesn't stand for the old play too.
        let next = make(&new, None, Some("0.3"), "oyun-0.3", &mut cfg).unwrap();
        assert_eq!(Sidecar::load(&next).unwrap().was, None);
        // Gone, the old one is on the list again.
        std::fs::remove_file(&new).unwrap();
        assert!(shown(&cfg).contains(&src));

        // Kept old: not asked again, and still made new when wanted.
        keep_old(&src).unwrap();
        assert!(!library::asks_to_convert(&src, PLAY));
        assert!(convert(&src, &mut cfg).is_ok());
        // Never over one that is there, and a book stays as it is.
        assert!(
            convert(&src, &mut cfg)
                .unwrap()
                .path
                .ends_with("oyun-2.dakt")
        );
        let mut side = Sidecar::load(&src).unwrap();
        side.book = true;
        side.save(&src).unwrap();
        assert!(convert(&src, &mut cfg).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn where_things_are() {
        let dir = std::env::temp_dir().join(format!("dactile-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("oyun.tex");
        std::fs::write(&src, PLAY).unwrap();
        let mut cfg = Config {
            plays_dir: dir.display().to_string(),
            ..Config::default()
        };
        make(&src, None, Some("0.2"), "oyun-0.2.tex", &mut cfg).unwrap();
        std::fs::write(dir.join("oyun.pdf"), "x").unwrap();
        let f = files(&src);
        assert_eq!(f.folder.path, dir.display().to_string());
        assert_eq!(
            f.pdf.unwrap().path,
            dir.join("oyun.pdf").display().to_string()
        );
        assert!(f.copies.is_none());
        assert_eq!(f.drafts.len(), 1);
        assert_eq!(f.drafts[0].draft.as_deref(), Some("0.2"));
        assert!(f.temporary);
        let shown = folder(&cfg);
        assert!(shown.exists && shown.temporary);
        // The window reads a draft's path at the top of it.
        let json = serde_json::to_value(&f.drafts[0]).unwrap();
        assert!(json["path"].is_string() && json["modified"].is_number());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_draft_a_copy_and_a_new_name() {
        let dir = std::env::temp_dir().join(format!("dactile-plays-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("oyun.tex");
        std::fs::write(&src, PLAY).unwrap();
        let mut cfg = Config {
            plays_dir: dir.display().to_string(),
            ..Config::default()
        };
        let s = fork_start(&src, None, "05.11.2026");
        assert!(!s.draft.is_empty());
        let draft = make(&src, None, Some(&s.draft), &s.file, &mut cfg).unwrap();
        assert_eq!(
            Sidecar::load(&draft).unwrap().parent.as_deref(),
            Some("oyun.tex")
        );
        assert_eq!(drafts(&src, &cfg), 1);
        // Taken, and no way out of the folder.
        assert!(make(&src, None, Some("x"), &s.file, &mut cfg).is_err());
        assert!(make(&src, Some("X"), None, "a/b", &mut cfg).is_err());
        let copy = make(&src, Some("Öbür Oyun"), None, "obur", &mut cfg).unwrap();
        assert!(Sidecar::load(&copy).unwrap().parent.is_none());
        assert!(file::read(&copy).unwrap().contains("Öbür Oyun"));
        // A new name: the draft's link follows.
        let to = rename(&src, "Yeni Ad", "yeni.tex", &mut cfg).unwrap();
        assert!(!src.exists());
        assert!(file::read(&to).unwrap().contains("Yeni Ad"));
        assert_eq!(
            Sidecar::load(&draft).unwrap().parent.as_deref(),
            Some("yeni.tex")
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
