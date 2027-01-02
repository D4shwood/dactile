//! The plays the home screen shows, and new plays.

use crate::cast::Cast;
use crate::config::Config;
use crate::dakt::disk;
use crate::info;
use crate::lang::{self, Lang};
use crate::lex;
use crate::outline::Outline;
use crate::source;
use crate::tex::unescape_text;
use crate::timing;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct Play {
    pub path: PathBuf,
    pub title: String,
    pub author: String,
    pub acts: usize,
    pub scenes: usize,
    pub secs: u32,
    /// Each scene's seconds, and the colour chosen for it ("" for none).
    pub shape: Vec<(u32, String)>,
    /// Characters declared, and words spoken.
    pub characters: usize,
    pub words: usize,
    /// `\draft{…}`, and whether the class is in final mode.
    pub draft: Option<String>,
    pub final_mode: bool,
    /// The starred characters, as the cover names them.
    pub starred: Vec<String>,
    pub modified: Option<SystemTime>,
    /// Only in the recent list, not in the plays folder.
    pub elsewhere: bool,
    /// The play this one is a draft of.
    pub parent: Option<PathBuf>,
    /// The `.tex` this one was made from, still beside it.
    pub was: Option<PathBuf>,
    /// A book of plays: those under it are its parts.
    pub book: bool,
    /// It came in through the import.
    pub imported: bool,
}

/// The top of a play's family, by index; a loop of links stops where it closes.
fn root_of(plays: &[Play], mut at: usize) -> usize {
    for _ in 0..plays.len() {
        let up = plays[at].parent.as_deref();
        match up.and_then(|u| plays.iter().position(|p| p.path == u)) {
            Some(u) => at = u,
            None => break,
        }
    }
    at
}

/// For each play, whether its family stands on the imported tab: a family
/// stays together, so one imported member takes the rest along.
pub fn imported_families(plays: &[Play]) -> Vec<bool> {
    let roots: Vec<usize> = (0..plays.len()).map(|i| root_of(plays, i)).collect();
    roots
        .iter()
        .map(|r| (0..plays.len()).any(|i| roots[i] == *r && plays[i].imported))
        .collect()
}

/// Moves a play's whole family to the imported tab, or back.
pub fn set_imported(plays: &[Play], play: &Path, on: bool) -> anyhow::Result<()> {
    let Some(at) = plays.iter().position(|p| p.path == play) else {
        return Ok(());
    };
    let root = root_of(plays, at);
    for (i, p) in plays.iter().enumerate() {
        // Marking the play itself is enough; clearing takes all of them.
        if root_of(plays, i) == root && (i == at || !on) {
            crate::sidecar::Sidecar::mark_imported(&p.path, on)?;
        }
    }
    Ok(())
}

/// Whether a file's name is a play's, in the old format or the new.
pub fn is_play_file(path: &Path) -> bool {
    path.extension().is_some_and(|x| x == "tex") || disk::is(path)
}

/// Whether a file is a play for the class.
pub fn is_play(text: &str) -> bool {
    text.contains("{tiyatro}")
}

pub fn read(path: &Path, wpm: u32) -> Option<Play> {
    let new = disk::is(path).then(|| disk::load(path)).transpose().ok()?;
    let text = match &new {
        Some(pack) => pack.tex().text,
        None => std::fs::read_to_string(path).ok()?,
    };
    if !is_play(&text) {
        return None;
    }
    let cast = Cast::of_play(&text);
    let blocks = lex::blocks(&text, source::split(&text).body, &cast);
    let o = Outline::of(&text, &blocks, &cast);
    let side = new.map_or_else(
        || crate::sidecar::Sidecar::load(path).unwrap_or_default(),
        |pack| pack.data.play,
    );
    let shape: Vec<(u32, String)> = o
        .scenes
        .iter()
        .map(|s| (timing::scene_secs(s, wpm), side.color(s.id.as_deref())))
        .collect();
    Some(Play {
        path: path.to_path_buf(),
        title: title_of(&text, path),
        author: info::get(&text, "author")
            .map(|a| unescape_text(&a))
            .unwrap_or_default(),
        acts: o.acts.len(),
        scenes: o.scenes.len(),
        secs: shape.iter().map(|(secs, _)| secs).sum(),
        shape,
        characters: cast.characters.len(),
        words: o.scenes.iter().map(|s| s.words).sum(),
        draft: info::get(&text, "draft")
            .map(|d| unescape_text(&d))
            .filter(|d| !d.trim().is_empty()),
        final_mode: info::is_final(&text),
        starred: cast
            .characters
            .iter()
            .filter(|c| c.star)
            .map(|c| c.display_name().to_string())
            .collect(),
        modified: crate::file::modified(path),
        elsewhere: false,
        parent: side.parent.map(|name| path.with_file_name(name)),
        was: side.was.map(|name| path.with_file_name(name)),
        book: side.book,
        imported: side.imported,
    })
}

/// The title on the cover's first line, or what the file is called.
pub fn title_of(text: &str, path: &Path) -> String {
    info::get(text, "title")
        .map(|t| unescape_text(t.split("\\\\").next().unwrap_or("").trim()))
        .filter(|t| !t.is_empty())
        .or_else(|| untitled(path))
        .unwrap_or_else(|| {
            path.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default()
        })
}

/// The plays' files in `dir`, and in its folders.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir()
            && !p
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        {
            for f in std::fs::read_dir(&p).into_iter().flatten().flatten() {
                paths.push(f.path());
            }
        } else {
            paths.push(p);
        }
    }
    paths.retain(|p| is_play_file(p));
    paths
}

/// The plays folder (one level of subfolders too) and the recent ones,
/// most recently changed first.
pub fn list(cfg: &Config) -> Vec<Play> {
    let paths = files(&cfg.plays_dir());
    let mut out: Vec<Play> = paths.iter().filter_map(|p| read(p, cfg.wpm)).collect();
    for r in &cfg.recent {
        let p = PathBuf::from(r);
        let canon = |x: &Path| x.canonicalize().unwrap_or_else(|_| x.to_path_buf());
        if out.iter().any(|x| canon(&x.path) == canon(&p)) {
            continue;
        }
        if let Some(mut play) = read(&p, cfg.wpm) {
            play.elsewhere = true;
            out.push(play);
        }
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.modified));
    link_old_drafts(&mut out);
    stand_for_old(&mut out);
    out
}

/// A play in the new format stands for the `.tex` it was made from: that
/// one leaves the list, and its drafts are the new one's.
fn stand_for_old(plays: &mut Vec<Play>) {
    let made: Vec<(PathBuf, PathBuf)> = plays
        .iter()
        .filter_map(|p| Some((p.was.clone()?, p.path.clone())))
        .collect();
    plays.retain(|p| !made.iter().any(|(old, _)| *old == p.path));
    for p in plays {
        if let Some((_, new)) = made.iter().find(|(old, _)| Some(old) == p.parent.as_ref()) {
            p.parent = Some(new.clone());
        }
    }
}

/// Whether a `.tex` play can be made a `.dakt` one: a book is printed from
/// its parts' TeX, and stays as it is with them.
fn can_convert(side: &crate::sidecar::Sidecar, text: &str) -> bool {
    is_play(text) && !side.book && side.book_at.is_none()
}

/// Whether to ask, as a play opens, for the new format.
pub fn asks_to_convert(path: &Path, text: &str) -> bool {
    !disk::is(path)
        && crate::sidecar::Sidecar::load(path).is_ok_and(|s| !s.stays_tex && can_convert(&s, text))
}

/// The `.tex` play at `path` as a `.dakt` one beside it, with all that goes
/// with it; the old files are not touched. Where the new one is, and what
/// didn't come over (with its line, from 1).
pub fn convert(path: &Path) -> anyhow::Result<(PathBuf, Vec<(String, usize)>)> {
    let text = crate::file::read(path)?;
    let side = crate::sidecar::Sidecar::load(path)?;
    if disk::is(path) || !can_convert(&side, &text) {
        anyhow::bail!(
            "{}",
            lang::l(
                "Bu dosya yeni biçime çevrilemiyor: kitaplar ve bölümleri eski biçimde kalır.",
                "This file can't be put into the new format: books and their parts stay in the old one.",
            )
        );
    }
    let notes = crate::notes::Notes::load(path)?;
    let (mut pack, left) = crate::dakt::Pack::from_tex(&text, &side, &notes);
    pack.data.play.was = path.file_name().map(|n| n.to_string_lossy().to_string());
    pack.data.play.stays_tex = false;
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let to = free_path(&dir, &format!("{stem}.{}", crate::dakt::EXTENSION));
    disk::begin(&to, pack)?;
    Ok((to, left))
}

/// `oyun-0.2.tex` → `oyun.tex`: what a draft from before the link was kept
/// would come from, if its title is the same.
pub fn old_parent(path: &Path) -> Option<PathBuf> {
    let stem = path.file_stem()?.to_string_lossy().to_string();
    let base = draft_base(&stem);
    (base != stem).then(|| path.with_file_name(format!("{base}.tex")))
}

/// Links the drafts made before the link was kept.
fn link_old_drafts(plays: &mut [Play]) {
    for i in 0..plays.len() {
        if plays[i].parent.is_some() {
            continue;
        }
        let Some(up) = old_parent(&plays[i].path) else {
            continue;
        };
        if plays
            .iter()
            .any(|p| p.path == up && p.title == plays[i].title)
        {
            plays[i].parent = Some(up);
        }
    }
}

/// A file name's stem without a draft number at its end:
/// `kar-masali-0.2` → `kar-masali`.
pub fn draft_base(stem: &str) -> &str {
    stem.rsplit_once('-')
        .filter(|(b, tail)| {
            !b.is_empty()
                && !tail.is_empty()
                && tail.chars().all(|c| c.is_ascii_digit() || c == '.')
        })
        .map_or(stem, |(b, _)| b)
}

/// A draft number as a file name ends with it: letters, digits and dots
/// stay, the rest becomes a dash (`İkinci el` → `ikinci-el`).
pub fn draft_tag(draft: &str) -> String {
    let tag: String = draft
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' {
                c.to_ascii_lowercase().to_string()
            } else {
                let f = crate::cast::fold_ascii(&c.to_string());
                if f.is_empty() { "-".into() } else { f }
            }
        })
        .collect();
    tag.trim_matches('-').to_string()
}

/// `kar-masali.tex` with draft 0.2 → `kar-masali-0.2.tex`; from
/// `kar-masali-0.2.tex`, 0.3 → `kar-masali-0.3.tex`.
pub fn fork_name(src: &Path, draft: &str) -> String {
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    // Without an earlier draft's number at its end.
    let base = draft_base(&stem).to_string();
    let draft = draft_tag(draft);
    let ext = if disk::is(src) {
        crate::dakt::EXTENSION
    } else {
        "tex"
    };
    if draft.is_empty() {
        format!("{base}-2.{ext}")
    } else {
        format!("{base}-{draft}.{ext}")
    }
}

/// A play made from the one at `src`, with `text` in it; a `.dakt` takes
/// along all else its file holds.
pub fn write_from(src: &Path, to: &Path, text: &str) -> anyhow::Result<()> {
    if !disk::is(src) {
        return crate::file::write_atomic(to, text);
    }
    let mut pack = disk::load(src)?;
    pack.set_text(text);
    disk::begin(to, pack)
}

/// What a play's cover says in `field` ("title", "draft"), without marks.
pub fn on_cover(text: &str, field: &str) -> String {
    if !crate::dakt::is_text(text) {
        return crate::tex::unescape_text(&info::get(text, field).unwrap_or_default());
    }
    let play = crate::dakt::read(text);
    let said = play.field(text, field).unwrap_or_default();
    crate::dakt::plain(said.lines().next().unwrap_or_default())
}

/// The play as it is now, kept as a draft of it next to it: the same text
/// under `play-0.2.tex` (its draft number), its cards and words along.
pub fn keep_draft(play: &Path, text: &str) -> anyhow::Result<PathBuf> {
    let draft = on_cover(text, "draft");
    let dir = play.parent().map(Path::to_path_buf).unwrap_or_default();
    let path = free_path(&dir, &fork_name(play, &draft));
    write_from(play, &path, text)?;
    let mut side = crate::sidecar::Sidecar::load(play).unwrap_or_default();
    side.was = None;
    side.parent = play.file_name().map(|n| n.to_string_lossy().to_string());
    side.save(&path)?;
    Ok(path)
}

/// The plays in the order of their tree, growing upward: each play's drafts
/// above it, the newest on top, and the families most recently changed
/// first. With each, whether it and every play it comes from is the topmost
/// of its siblings (empty for a play of its own).
pub fn tree(plays: Vec<Play>) -> Vec<(Play, Vec<bool>)> {
    let n = plays.len();
    let index = |p: &Path| plays.iter().position(|x| x.path == p);
    let mut up: Vec<Option<usize>> = plays
        .iter()
        .map(|p| p.parent.as_deref().and_then(index))
        .collect();
    // A loop of links (a draft of its own draft) breaks where it is found.
    for i in 0..n {
        let (mut at, mut steps) = (i, 0);
        while let Some(u) = up[at] {
            steps += 1;
            if u == i || steps > n {
                up[i] = None;
                break;
            }
            at = u;
        }
    }
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, u) in up.iter().enumerate() {
        if let Some(u) = *u {
            kids[u].push(i);
        }
    }
    // The newest change in a play's family.
    fn newest(i: usize, plays: &[Play], kids: &[Vec<usize>]) -> Option<SystemTime> {
        kids[i]
            .iter()
            .map(|&k| newest(k, plays, kids))
            .fold(plays[i].modified, |a, b| a.max(b))
    }
    let stamp: Vec<Option<SystemTime>> = (0..n).map(|i| newest(i, &plays, &kids)).collect();
    let by_newest = |v: &mut Vec<usize>| v.sort_by_key(|&i| std::cmp::Reverse(stamp[i]));
    for k in kids.iter_mut() {
        by_newest(k);
    }
    let mut roots: Vec<usize> = (0..n).filter(|&i| up[i].is_none()).collect();
    by_newest(&mut roots);
    let mut order: Vec<(usize, Vec<bool>)> = Vec::new();
    fn walk(i: usize, firsts: Vec<bool>, kids: &[Vec<usize>], out: &mut Vec<(usize, Vec<bool>)>) {
        for (j, &k) in kids[i].iter().enumerate() {
            let mut l = firsts.clone();
            l.push(j == 0);
            walk(k, l, kids, out);
        }
        out.push((i, firsts));
    }
    for r in roots {
        walk(r, Vec::new(), &kids, &mut order);
    }
    let mut slots: Vec<Option<Play>> = plays.into_iter().map(Some).collect();
    order
        .into_iter()
        .filter_map(|(i, l)| slots[i].take().map(|p| (p, l)))
        .collect()
}

/// The files that go with a play: its notes, its scene trash, the PDF and
/// what XeLaTeX leaves beside it.
pub fn companions(play: &Path) -> Vec<PathBuf> {
    // A `.dakt` holds all that but its PDF; and what is beside it may be of
    // the old play it was made from.
    if disk::is(play) {
        let pdf = play.with_extension("pdf");
        let its = pdf.is_file() && !play.with_extension("tex").exists();
        return its.then_some(pdf).into_iter().collect();
    }
    let mut out = vec![
        crate::sidecar::path_for(play),
        crate::shelf::trash_path(play),
        crate::notes::path_for(play),
    ];
    for ext in OUTPUTS {
        out.push(play.with_extension(ext));
    }
    out.retain(|p| p.is_file());
    out
}

const OUTPUTS: [&str; 6] = ["pdf", "aux", "log", "toc", "out", "synctex.gz"];

/// Moves a play and the files that go with it to `to`, next to it; its
/// history and its drafts' links follow.
pub fn rename(from: &Path, to: &Path, drafts: &[PathBuf]) -> anyhow::Result<()> {
    if to.exists() {
        anyhow::bail!("{} exists", to.display());
    }
    if let Some(who) = crate::file::holder(from) {
        anyhow::bail!("open in another Dactile ({who})");
    }
    let old_history = crate::file::history_dir(from);
    let side = companions(from);
    std::fs::rename(from, to)?;
    let lock = crate::file::lock_path(from);
    if lock.is_file() {
        let _ = std::fs::remove_file(lock);
    }
    for f in side {
        let name = f.to_string_lossy();
        let new = if f == crate::sidecar::path_for(from) {
            crate::sidecar::path_for(to)
        } else if f == crate::shelf::trash_path(from) {
            crate::shelf::trash_path(to)
        } else if f == crate::notes::path_for(from) {
            crate::notes::path_for(to)
        } else {
            let ext = OUTPUTS
                .iter()
                .find(|e| name.ends_with(&format!(".{e}")))
                .copied()
                .unwrap_or("pdf");
            to.with_extension(ext)
        };
        if !new.exists() {
            let _ = std::fs::rename(&f, &new);
        }
    }
    let new_history = crate::file::history_dir(to);
    if old_history.is_dir() && !new_history.exists() {
        let _ = std::fs::rename(&old_history, &new_history);
    }
    let name = to
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    for d in drafts {
        if let Ok(mut s) = crate::sidecar::Sidecar::load(d) {
            s.parent = Some(name.clone());
            let _ = s.save(d);
        }
    }
    Ok(())
}

/// A file name for a title, in plain letters (TeX and every system take
/// them): "Kar Masalı" → "kar-masali.tex".
pub fn file_name(title: &str) -> String {
    let words: Vec<String> = title
        .split_whitespace()
        .map(|w| {
            w.chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase().to_string()
                    } else {
                        crate::cast::fold_ascii(&c.to_string())
                    }
                })
                .collect::<String>()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let s = words.join("-");
    format!("{}.tex", if s.is_empty() { "oyun".to_string() } else { s })
}

/// The name of a play with no title yet.
const UNTITLED: [&str; 2] = ["adsiz-oyun", "untitled-play"];
/// What it was before 2.0.1: such a file still has no name of its own.
const WERE_UNTITLED: [&str; 2] = ["adsizproje", "untitled"];

/// The number after `stem` in a file's or folder's name, 1 without one;
/// None for another name.
fn number_of(name: &str, stem: &str) -> Option<u32> {
    let rest = name.strip_prefix(stem)?;
    if rest.is_empty() {
        return Some(1);
    }
    let n = rest.strip_prefix('-')?;
    let digits = !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
    digits.then(|| n.parse().ok()).flatten()
}

/// What a play with no title is called on the screen, by its file's name or
/// its folder's: "Adsız oyun", "Adsız oyun 2". None where the file has a
/// name of its own.
pub fn untitled(path: &Path) -> Option<String> {
    let number = |name: Option<&std::ffi::OsStr>| {
        let name = name?.to_string_lossy();
        let mut stems = UNTITLED.iter().chain(&WERE_UNTITLED);
        stems.find_map(|s| number_of(&name, s))
    };
    if !crate::dakt::disk::is(path) {
        return None;
    }
    let own = number(path.file_stem())?;
    let folder = number(path.parent().and_then(Path::file_name)).unwrap_or(1);
    let name = lang::l("Adsız oyun", "Untitled play");
    Some(match own.max(folder) {
        1 => name.to_string(),
        n => format!("{name} {n}"),
    })
}

/// A play as it was begun and no more: nothing is on its page but where the
/// parts go, and nothing in its file or beside it.
pub fn is_blank(path: &Path) -> anyhow::Result<bool> {
    use crate::dakt::{Pack, disk};
    if untitled(path).is_none() {
        return Ok(false);
    }
    let mut pack = disk::load(path)?;
    let text = std::mem::take(&mut pack.text);
    // The ids are the file's own, not the writer's.
    pack.id.clear();
    pack.data.ids.clear();
    pack.data.format = Pack::default().data.format;
    if pack != Pack::default() {
        return Ok(false);
    }
    // Every version it had says the same: the author's name on it is the
    // settings', and it was never written and emptied.
    let kept = crate::file::versions(&crate::file::history_dir(path));
    let same = |p: &PathBuf| crate::file::read(p).is_ok_and(|t| t == text);
    if kept.is_empty() || !kept.iter().all(same) {
        return Ok(false);
    }
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let by = |l: &str| ["Yazan:", "By:"].iter().any(|b| l.starts_with(b));
    Ok(match lines[..] {
        [] => true,
        [one] => by(one),
        // As they were begun before 2.1.
        [one, people, "#", "##"] => by(one) && ["Kişiler:", "Characters:"].contains(&people),
        _ => false,
    })
}

/// Takes away a play that was begun and left with nothing written, and the
/// folder it had to itself. Whether it went. Whoever calls has it alone.
pub fn drop_blank(path: &Path) -> anyhow::Result<bool> {
    if !is_blank(path)? {
        return Ok(false);
    }
    // A PDF or another play beside it: someone has a use for it.
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let beside: Vec<PathBuf> = std::fs::read_dir(&dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p != path)
        .collect();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let of_it = |p: &PathBuf| {
        let n = p.file_name().unwrap_or_default().to_string_lossy();
        n.starts_with(&format!(".{name}"))
    };
    // Only in a folder it was begun in, and has to itself.
    if !names_untitled(&dir) || !beside.iter().all(of_it) {
        return Ok(false);
    }
    let history = crate::file::history_dir(path);
    std::fs::remove_file(path)?;
    for p in crate::file::versions(&history).iter().chain(&beside) {
        let _ = std::fs::remove_file(p);
    }
    let _ = std::fs::remove_dir(&history);
    let _ = std::fs::remove_dir(&dir);
    Ok(true)
}

/// Whether the folder has the name one gets with a play with no title.
fn names_untitled(dir: &Path) -> bool {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let mut stems = UNTITLED.iter().chain(&WERE_UNTITLED);
    stems.any(|s| number_of(&name, s).is_some())
}

/// The file name of a `.dakt` play by its title; one with none yet is
/// `adsiz-oyun.dakt`.
pub fn named_after(title: &str) -> String {
    let stem = if title.trim().is_empty() {
        lang::l(UNTITLED[0], UNTITLED[1]).to_string()
    } else {
        let name = file_name(title);
        stem_and_format(&name).0.to_string()
    };
    format!("{stem}.{}", crate::dakt::EXTENSION)
}

/// Whether the file at `path` has the name its title gives it, or that name
/// with a number after it.
fn goes_by(path: &Path, title: &str) -> bool {
    let name = named_after(title);
    let name = stem_and_format(&name).0;
    // It may have been begun in the other language.
    let names = if title.trim().is_empty() {
        [UNTITLED, WERE_UNTITLED].concat()
    } else {
        vec![name]
    };
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    names.iter().any(|n| number_of(&stem, n).is_some())
}

/// The drafts of `play` in its folder.
pub fn drafts_beside(play: &Path) -> Vec<PathBuf> {
    let dir = play.parent().unwrap_or(play);
    let of_it = |p: &PathBuf| {
        let side = crate::sidecar::Sidecar::load(p).ok();
        side.and_then(|s| s.parent)
            .is_some_and(|name| play.file_name().is_some_and(|n| *n == *name))
    };
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p != play && is_play_file(p) && of_it(p))
        .collect()
}

/// A `.dakt` play whose title was `was` takes the name of its title now,
/// and so does the folder it has to itself. One that was named by hand
/// keeps its name. Where it is now, if it moved.
pub fn follow_title(
    path: &Path,
    was: &str,
    now: &str,
    drafts: &[PathBuf],
) -> anyhow::Result<Option<PathBuf>> {
    if now.trim().is_empty() || !goes_by(path, was) || goes_by(path, now) {
        return Ok(None);
    }
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let name = named_after(now);
    let to = free_path(&dir, &name);
    rename(path, &to, drafts)?;
    let its_own = goes_by(&dir.with_extension(""), was)
        && std::fs::read_dir(&dir)?
            .flatten()
            .all(|e| !is_play_file(&e.path()) || e.path() == to);
    let Some(home) = dir.parent().filter(|_| its_own) else {
        return Ok(Some(to));
    };
    let old_history = crate::file::history_dir(&to);
    let stem = stem_and_format(&name).0;
    let mut new = home.join(stem);
    let mut n = 2;
    while new.exists() {
        new = home.join(format!("{stem}-{n}"));
        n += 1;
    }
    // The folder's name is a nicety: without it the play is where it was.
    if std::fs::rename(&dir, &new).is_err() {
        return Ok(Some(to));
    }
    let to = new.join(to.file_name().unwrap_or_default());
    let new_history = crate::file::history_dir(&to);
    if old_history.is_dir() && !new_history.exists() {
        let _ = std::fs::rename(&old_history, &new_history);
    }
    Ok(Some(to))
}

/// Another play made from `text`: a copy under a new title, or a new draft
/// of the same play. Only the cover changes; the values are as typed in a
/// form and get escaped here.
pub fn derive(text: &str, title: Option<&str>, draft: Option<&str>) -> String {
    let mut t = text.to_string();
    let new = crate::dakt::is_text(text);
    for (cmd, v) in [("title", title), ("draft", draft)] {
        if let Some(v) = v
            && new
        {
            t = crate::dakt::set_field(&t, cmd, v);
        } else if let Some(v) = v
            && let Some(e) = info::set(&t, cmd, &crate::tex::escape_text(v))
        {
            t = crate::tex::apply(&t, &[e]);
        }
    }
    t
}

/// The draft number after `d`: 0.1 → 0.2, 1.9 → 1.10, 3 → 4; a date
/// (02.08.2024) becomes today's; anything else gets " (2)".
pub fn next_draft(d: &str, today: &str) -> String {
    let d = d.trim();
    if d.is_empty() {
        return "0.2".into();
    }
    let parts: Vec<&str> = d.split('.').collect();
    let date =
        parts.len() == 3 && parts.iter().all(|p| p.parse::<u32>().is_ok()) && parts[2].len() == 4;
    if date {
        return today.to_string();
    }
    if let Some(last) = parts.last()
        && let Ok(n) = last.parse::<u32>()
    {
        let mut out: Vec<String> = parts[..parts.len() - 1]
            .iter()
            .map(|p| p.to_string())
            .collect();
        out.push((n + 1).to_string());
        return out.join(".");
    }
    format!("{d} (2)")
}

/// A play's file name in two: its stem, and the format it is in.
pub fn stem_and_format(name: &str) -> (&str, &str) {
    for ext in ["tex", crate::dakt::EXTENSION] {
        if let Some(stem) = name.strip_suffix(ext).and_then(|s| s.strip_suffix('.')) {
            return (stem, ext);
        }
    }
    (name, "tex")
}

/// A file name next to `path` that is not taken: `name.tex`, `name-2.tex`…
pub fn free_path(dir: &Path, name: &str) -> PathBuf {
    let (stem, ext) = stem_and_format(name);
    let mut p = dir.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{stem}-{n}.{ext}"));
        n += 1;
    }
    p
}

/// A folder of its own for a new play in `dir`, named after its file; a
/// taken name gets a number.
pub fn new_folder(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    let (stem, _) = stem_and_format(name);
    let mut d = dir.join(stem);
    let mut n = 2;
    while d.exists() {
        d = dir.join(format!("{stem}-{n}"));
        n += 1;
    }
    std::fs::create_dir_all(&d)?;
    Ok(d)
}

/// Where a new play goes: in a folder of its own in `dir`.
pub fn new_home(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    Ok(free_path(&new_folder(dir, name)?, name))
}

/// A new play: the class, the cover, one act and one scene, and three lines
/// of help as comments.
pub fn template(title: &str, author: &str, lang: Lang) -> String {
    let title = crate::tex::escape_text(title);
    let author = crate::tex::escape_text(author);
    let (help, words, act, place, first, kw) = match lang {
        Lang::Tr => (
            "% Dactile ile yazılıyor. \\ yazınca öneriler açılır; \\kisaltma ve boşluk bir\n\
             % replik başlatır, \\kisaltmado bir yönerge; satır başında # başlıklar\n\
             % (#sahne, #perde, #önsöz, #notlar). F1 bütün tuşları gösterir.\n\
             % PDF: F5 (ya da elle xelatex; Dactile dışında yazılınca iki kez).\n",
            "",
            "Birinci Perde",
            "İç — Gece",
            "\\action{Işıklar yavaşça açılır.}",
            ("perde", "sahne"),
        ),
        Lang::En => (
            "% Written with Dactile. A backslash opens suggestions; \\alias and a space\n\
             % starts a line, \\aliasdo a direction; # at a line's start a heading\n\
             % (#scene, #act, #preface, #notes). F1 shows every key.\n\
             % PDF: F5 (or xelatex by hand; twice after editing outside Dactile).\n",
            "\\renewcommand{\\casttitlename}{CAST}\n\\renewcommand{\\acttitlename}{Act}\n\
             \\renewcommand{\\scenetitlename}{Scene}\n\\renewcommand{\\curtainlocalizedtext}{Curtain}\n\
             \\renewcommand{\\scriptendlocalizedtext}{The End}\n\\renewcommand{\\draftlocalizedtext}{DRAFT}\n\
             \\renewcommand{\\beattext}{Pause.}\n\\renewcommand{\\prefacename}{PREFACE}\n\
             \\renewcommand{\\notesname}{NOTES FOR THE DIRECTOR}\n\n",
            "Act One",
            "Interior — Night",
            "\\action{The lights come up slowly.}",
            ("act", "scene"),
        ),
    };
    format!(
        "{help}\n\\documentclass[draft]{{tiyatro}}\n\n\\title{{{title}}}\n\\author{{{author}}}\n\\editedby{{}}\n\\draft{{0.1}}\n\\copyrightnotice{{}}\n\\address{{}}\n\\email{{}}\n\\telephone{{}}\n\n{words}\
         \\begin{{document}}\n\n\\maketitle\n\\kisiler\n\n#{} {act}\n\n#{} {place}\n\n{first}\n\n\\end{{document}}\n",
        kw.0, kw.1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(path: &str, parent: Option<&str>, imported: bool) -> Play {
        Play {
            path: path.into(),
            title: String::new(),
            author: String::new(),
            acts: 0,
            scenes: 0,
            secs: 0,
            shape: Vec::new(),
            characters: 0,
            words: 0,
            draft: None,
            final_mode: false,
            starred: Vec::new(),
            modified: None,
            elsewhere: false,
            parent: parent.map(Into::into),
            was: None,
            book: false,
            imported,
        }
    }

    #[test]
    fn a_family_stays_on_one_tab() {
        let plays = [
            member("/a.tex", None, true),
            member("/a2.tex", Some("/a.tex"), false),
            member("/b.tex", None, false),
            member("/c.tex", Some("/d.tex"), true),
            member("/d.tex", None, false),
        ];
        assert_eq!(imported_families(&plays), [true, true, false, true, true]);
    }
    use crate::render::Doc;

    #[test]
    fn copies_and_drafts() {
        let play = include_str!("../../examples/ornek-oyun.tex");
        let copy = derive(play, Some("Kar & Masal"), None);
        assert_eq!(info::get(&copy, "title").as_deref(), Some("Kar \\& Masal"));
        assert_eq!(info::get(&copy, "draft").as_deref(), Some("0.1"));
        let fork = derive(play, None, Some("0.2"));
        assert_eq!(info::get(&fork, "title").as_deref(), Some("Kar Masalı"));
        assert_eq!(info::get(&fork, "draft").as_deref(), Some("0.2"));
        // Only the cover line changed.
        assert_eq!(fork.lines().count(), play.lines().count());
        assert_eq!(next_draft("0.1", "26.10.2026"), "0.2");
        assert_eq!(next_draft("1.9", "26.10.2026"), "1.10");
        assert_eq!(next_draft("3", "26.10.2026"), "4");
        assert_eq!(next_draft("02.08.2024", "26.10.2026"), "26.10.2026");
        assert_eq!(next_draft("ilk", "26.10.2026"), "ilk (2)");
        assert_eq!(next_draft("", "26.10.2026"), "0.2");
    }

    #[test]
    fn each_new_play_has_a_folder() {
        let d = std::env::temp_dir().join(format!("dactile-home-{}", std::process::id()));
        let a = new_home(&d, "kar-masali.tex").unwrap();
        assert_eq!(a, d.join("kar-masali").join("kar-masali.tex"));
        std::fs::write(&a, "").unwrap();
        let b = new_home(&d, "kar-masali.tex").unwrap();
        assert_eq!(b, d.join("kar-masali-2").join("kar-masali.tex"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn new_play() {
        let t = template("Kar Masalı", "Örnek Yazar", Lang::Tr);
        let doc = Doc::new(&t);
        assert_eq!(doc.title(&t).as_deref(), Some("Kar Masalı"));
        assert_eq!(doc.outline.acts.len(), 1);
        assert_eq!(doc.outline.scenes.len(), 1);
        assert!(is_play(&t));
        let t = template("Snow", "A. Writer", Lang::En);
        assert!(t.contains("\\renewcommand{\\acttitlename}{Act}"));
        assert_eq!(Doc::new(&t).outline.scenes[0].place, "Interior — Night");
        assert_eq!(file_name("Kar Masalı"), "kar-masali.tex");
        assert_eq!(file_name("  "), "oyun.tex");
        assert_eq!(file_name("Kar Masalı 2"), "kar-masali-2.tex");
        assert_eq!(file_name("Çay & Şeker"), "cay-seker.tex");
    }

    fn play(dir: &Path, name: &str, title: &str, age: u64) -> Play {
        Play {
            path: dir.join(name),
            title: title.into(),
            author: String::new(),
            acts: 0,
            scenes: 0,
            secs: 0,
            shape: Vec::new(),
            characters: 0,
            words: 0,
            draft: None,
            final_mode: false,
            starred: Vec::new(),
            modified: Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1000 - age)),
            elsewhere: false,
            parent: None,
            was: None,
            book: false,
            imported: false,
        }
    }

    #[test]
    fn drafts_stack_above_their_play() {
        let d = Path::new("/x");
        let mut a2 = play(d, "a-0.2.tex", "A", 1);
        a2.parent = Some(d.join("a.tex"));
        let mut a3 = play(d, "a-0.3.tex", "A", 5);
        a3.parent = Some(d.join("a.tex"));
        let mut a21 = play(d, "a-0.2.1.tex", "A", 2);
        a21.parent = Some(d.join("a-0.2.tex"));
        // A loop of links, and a parent gone.
        let mut l1 = play(d, "l1.tex", "L", 8);
        l1.parent = Some(d.join("l2.tex"));
        let mut l2 = play(d, "l2.tex", "L", 9);
        l2.parent = Some(d.join("l1.tex"));
        let mut lost = play(d, "lost-2.tex", "Z", 7);
        lost.parent = Some(d.join("gone.tex"));
        let all = vec![
            play(d, "b.tex", "B", 3),
            a3,
            l1,
            play(d, "a.tex", "A", 10),
            a21,
            lost,
            l2,
            a2,
        ];
        let t: Vec<(String, Vec<bool>)> = tree(all)
            .into_iter()
            .map(|(p, l)| (p.path.file_name().unwrap().to_string_lossy().into(), l))
            .collect();
        let names: Vec<&str> = t.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            [
                "a-0.2.1.tex",
                "a-0.2.tex",
                "a-0.3.tex",
                "a.tex",
                "b.tex",
                "lost-2.tex",
                "l2.tex",
                "l1.tex"
            ]
        );
        assert_eq!(t[0].1, [true, true]);
        assert_eq!(t[1].1, [true]);
        assert_eq!(t[2].1, [false]);
        assert!(t[3].1.is_empty() && t[4].1.is_empty());
        // The loop broke somewhere: one of the two is a root.
        assert!(t[7].1.is_empty());
        assert_eq!(draft_base("kar-masali-0.2"), "kar-masali");
        assert_eq!(draft_base("kar-masali"), "kar-masali");
        assert_eq!(draft_base("-2"), "-2");
    }

    #[test]
    fn renaming_takes_everything() {
        let d = std::env::temp_dir().join(format!("dactile-test-lib-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let a = d.join("a.tex");
        std::fs::write(&a, "x").unwrap();
        std::fs::write(d.join("a.pdf"), "pdf").unwrap();
        std::fs::write(d.join("a.synctex.gz"), "s").unwrap();
        std::fs::write(crate::shelf::trash_path(&a), "cop").unwrap();
        let mut side = crate::sidecar::Sidecar::default();
        side.words.push("söz".into());
        side.save(&a).unwrap();
        let draft = d.join("a-0.2.tex");
        std::fs::write(&draft, "y").unwrap();
        let b = d.join("b.tex");
        rename(&a, &b, std::slice::from_ref(&draft)).unwrap();
        assert!(!a.exists() && b.exists());
        assert_eq!(std::fs::read_to_string(d.join("b.pdf")).unwrap(), "pdf");
        assert!(d.join("b.synctex.gz").exists());
        assert!(crate::shelf::trash_path(&b).exists());
        assert_eq!(crate::sidecar::Sidecar::load(&b).unwrap().words, ["söz"]);
        assert_eq!(
            crate::sidecar::Sidecar::load(&draft)
                .unwrap()
                .parent
                .as_deref(),
            Some("b.tex")
        );
        assert!(rename(&b, &draft, &[]).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_list_reads_values_as_typed() {
        let t = "\\documentclass{tiyatro}\n\\title{Ada \\& Baran\\\\Kar}\n\\draft{Son \\#10}\n\\begin{document}\n\\end{document}\n";
        assert_eq!(title_of(t, Path::new("x.tex")), "Ada & Baran");
        let d = std::env::temp_dir().join(format!("dactile-typed-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let play = d.join("kar.tex");
        std::fs::write(&play, t).unwrap();
        let p = read(&play, 150).unwrap();
        assert_eq!(p.draft.as_deref(), Some("Son #10"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn kept_as_a_draft() {
        let d = std::env::temp_dir().join(format!("dactile-keep-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let play = d.join("kar.tex");
        let text = "\\title{Kar}\n\\draft{0.2}\n\\begin{document}\n\\end{document}\n";
        std::fs::write(&play, text).unwrap();
        let mut side = crate::sidecar::Sidecar::default();
        side.summaries.insert("k1".into(), "Kar yağar.".into());
        side.save(&play).unwrap();
        let kept = keep_draft(&play, text).unwrap();
        assert_eq!(kept, d.join("kar-0.2.tex"));
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), text);
        let s = crate::sidecar::Sidecar::load(&kept).unwrap();
        assert_eq!(s.parent.as_deref(), Some("kar.tex"));
        assert_eq!(s.summaries["k1"], "Kar yağar.");
        // Once more: a name of its own.
        assert_eq!(keep_draft(&play, text).unwrap(), d.join("kar-0.2-2.tex"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
