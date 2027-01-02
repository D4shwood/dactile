//! What the app does with plays, without the window: the home screen's
//! lists, opening a play under its lock, saving, building, and moving acts
//! and scenes on the board. The commands in `lib.rs` only pass these on.

use crate::page;
use crate::people::diffs;
use crate::view;
use dactile::build;
use dactile::config::{self, Config};
use dactile::dakt::{self, Pack, disk};
use dactile::file::{self, Lock, LockState};
use dactile::lang::{self, Lang};
use dactile::library;
use dactile::merge::{Clash, merge};
use dactile::render::Doc;
use dactile::shelf::{self, UnitKind};
use dactile::structure;
use dactile::templates::{self, From, Template};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct PlayCard {
    pub path: String,
    pub title: String,
    pub author: String,
    pub acts: usize,
    pub scenes: usize,
    pub minutes: u32,
    /// Each scene's seconds, and the colour chosen for it ("" for none).
    pub shape: Vec<(u32, String)>,
    pub characters: usize,
    pub words: usize,
    pub draft: Option<String>,
    /// Seconds since 1970.
    pub modified: Option<u64>,
    pub elsewhere: bool,
    /// How many plays deep in its family: a draft of a draft is 2.
    pub depth: usize,
    /// A book of plays: those under it are its parts.
    pub book: bool,
    /// Its family stands on the imported tab.
    pub imported: bool,
    /// The tree's lines left of it, one a level: "", "pipe", "mid" or "top".
    pub lead: Vec<&'static str>,
}

/// The tree grows upward: at each level a line where siblings stand above,
/// and at the last the branch.
fn lead(firsts: &[bool]) -> Vec<&'static str> {
    let last = firsts.len().saturating_sub(1);
    firsts
        .iter()
        .enumerate()
        .map(|(i, &first)| match (i == last, first) {
            (true, true) => "top",
            (true, false) => "mid",
            (false, true) => "",
            (false, false) => "pipe",
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct TemplateCard {
    pub index: usize,
    pub name: String,
    pub about: String,
    /// "blank", "built-in" or "own".
    #[ts(type = "\"blank\" | \"built-in\" | \"own\"")]
    pub kind: &'static str,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Settings {
    pub plays_dir: String,
    pub author: String,
    #[ts(type = "\"tr\" | \"en\"")]
    pub lang: &'static str,
    pub page_size: u16,
    pub line_spacing: u16,
    pub page_width: u16,
    pub animations: bool,
    pub character_colors: bool,
    pub page_zoom: u16,
    #[ts(type = "\"auto\" | \"day\" | \"night\"")]
    pub tone: String,
    pub day_theme: String,
    pub night_theme: String,
    #[ts(type = "\"sans\" | \"literata\"")]
    pub app_font: String,
    pub page_face: String,
    #[ts(type = "\"side\" | \"top\"")]
    pub names: String,
    #[ts(type = "\"cork\" | \"plain\"")]
    pub board: String,
    #[ts(type = "\"ruler\" | \"grey\" | \"lines\"")]
    pub band: String,
    pub scene_list: bool,
    pub scene_list_width: u16,
    pub line_numbers: bool,
    pub pdf_width: u16,
    pub cover_last: std::collections::BTreeMap<String, String>,
    /// The rehearsal is behind them.
    pub rehearsed: bool,
    /// The writing bar is there with a mouse too.
    pub write_bar: bool,
    pub viewer: config::Viewer,
    /// Plays opened lately, newest first.
    pub recent: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Home {
    pub plays: Vec<PlayCard>,
    pub templates: Vec<TemplateCard>,
    pub settings: Settings,
    pub folder: crate::plays::Folder,
    /// What went wrong with the settings file.
    pub notice: Option<String>,
}

pub fn lang_of(cfg: &Config) -> Lang {
    lang::resolve(&cfg.lang, None)
}

pub fn secs(t: Option<SystemTime>) -> Option<u64> {
    t?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

pub fn settings(cfg: &Config) -> Settings {
    Settings {
        plays_dir: cfg.plays_dir.clone(),
        author: cfg.author.clone(),
        lang: if lang::is_tr() { "tr" } else { "en" },
        page_size: cfg.page_size,
        line_spacing: cfg.line_spacing,
        page_width: cfg.page_width,
        animations: cfg.animations,
        character_colors: cfg.character_colors,
        page_zoom: cfg.page_zoom,
        tone: cfg.tone.clone(),
        day_theme: cfg.day_theme.clone(),
        night_theme: cfg.night_theme.clone(),
        app_font: cfg.app_font.clone(),
        page_face: cfg.page_face.clone(),
        names: cfg.names.clone(),
        board: cfg.board.clone(),
        band: cfg.band.clone(),
        scene_list: cfg.scene_list,
        scene_list_width: cfg.scene_list_width,
        line_numbers: cfg.line_numbers,
        pdf_width: cfg.pdf_width,
        cover_last: cfg.cover_last.clone(),
        rehearsed: cfg.rehearsed,
        write_bar: cfg.write_bar,
        viewer: cfg.viewer.clone(),
        recent: cfg.recent.clone(),
    }
}

pub fn home(cfg: &Config) -> Home {
    lang::set(lang_of(cfg));
    let (list, ups): (Vec<_>, Vec<_>) = library::tree(library::list(cfg)).into_iter().unzip();
    let imported = library::imported_families(&list);
    let plays = list
        .into_iter()
        .zip(ups)
        .zip(imported)
        .map(|((p, up), imported)| PlayCard {
            path: p.path.display().to_string(),
            title: p.title,
            author: p.author,
            acts: p.acts,
            scenes: p.scenes,
            minutes: p.secs.div_ceil(60),
            shape: p.shape,
            characters: p.characters,
            words: p.words,
            draft: p.draft,
            modified: secs(p.modified),
            elsewhere: p.elsewhere,
            depth: up.len(),
            book: p.book,
            imported,
            lead: lead(&up),
        })
        .collect();
    let templates = templates::all(lang_of(cfg))
        .into_iter()
        .enumerate()
        .map(|(index, t)| TemplateCard {
            index,
            kind: match t.from {
                From::Blank => "blank",
                From::BuiltIn(_) => "built-in",
                From::Own(_) => "own",
            },
            name: t.name,
            about: t.about,
        })
        .collect();
    Home {
        plays,
        templates,
        settings: settings(cfg),
        folder: crate::plays::folder(cfg),
        notice: notice(cfg),
    }
}

/// A settings file that didn't read, in words.
fn notice(cfg: &Config) -> Option<String> {
    let u = cfg.unread.as_ref()?;
    let copy = u.copy.as_deref().map_or_else(
        || lang::l("kopyalanamadı", "couldn't be copied").to_string(),
        config::tilde,
    );
    Some(if u.fields.is_empty() {
        lang::f(
            "Ayarlar dosyası okunamadı: varsayılanlarla çalışılıyor. Bir ayar değiştirmedikçe dosyaya dokunulmaz. Kopyası: {}",
            "The settings file can't be read: running on defaults. It stays as it is until you change a setting. Its copy: {}",
            &[&copy],
        )
    } else {
        lang::f(
            "Bazı ayarlar okunamadı ({}): yerlerine varsayılanlar kondu. Bir ayar değiştirmedikçe dosyaya dokunulmaz. Kopyası: {}",
            "Some settings can't be read ({}): defaults stand in for them. The file stays as it is until you change a setting. Its copy: {}",
            &[&u.fields.join(", "), &copy],
        )
    })
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Preview {
    pub title: String,
    pub author: String,
    pub cast: Vec<String>,
    /// Each act's heading and its scenes'.
    pub acts: Vec<(String, Vec<String>)>,
}

/// A play's cover and outline, for the home screen.
pub fn preview(path: &Path) -> anyhow::Result<Preview> {
    let text = file::read(path)?;
    let text = crate::page::as_tex(&text, Some(path))?.tex.into_owned();
    let v = view::view(&text);
    let doc = Doc::new(&text);
    let mut acts: Vec<(String, Vec<String>)> = Vec::new();
    for b in &v.blocks {
        let Some(label) = b.marks.first().and_then(|m| m.label.clone()) else {
            continue;
        };
        let head = label.lines().next().unwrap_or("").to_string();
        match b.cls {
            "act" => acts.push((label.replace('\n', " · "), Vec::new())),
            "scene" => match acts.last_mut() {
                Some(a) => a.1.push(head),
                None => acts.push((String::new(), vec![head])),
            },
            _ => {}
        }
    }
    let cover = v.cover.unwrap_or(view::Cover {
        from: 0,
        to: 0,
        title: String::new(),
        author: String::new(),
        cast: Vec::new(),
    });
    Ok(Preview {
        title: doc.title(&text).unwrap_or(cover.title),
        author: cover.author,
        cast: cover.cast.iter().map(view::CastRow::line).collect(),
        acts,
    })
}

/// A new play from template `index`, in the plays folder or `folder`: its
/// path.
pub fn create(
    cfg: &Config,
    index: usize,
    title: &str,
    details: &std::collections::BTreeMap<String, String>,
    folder: Option<&Path>,
) -> anyhow::Result<PathBuf> {
    let title = title.trim();
    anyhow::ensure!(
        !title.is_empty(),
        "{}",
        lang::l("Oyunun bir adı olmalı.", "The play needs a title.")
    );
    let all: Vec<Template> = templates::all(lang_of(cfg));
    let t = all
        .get(index)
        .ok_or_else(|| anyhow::anyhow!("no template {index}"))?;
    let mut text = templates::make(t, title, &cfg.author, lang_of(cfg))?;
    for (name, value) in details {
        let value = dactile::tex::escape_text(value.trim());
        if let Some(e) = dactile::info::fill(&text, name, &value) {
            text = dactile::tex::apply(&text, &[e]);
        }
    }
    let home = folder.map_or_else(|| cfg.plays_dir(), Path::to_path_buf);
    let path = library::new_home(&home, &library::file_name(title))?;
    file::write_atomic(&path, &text)?;
    Ok(path)
}

/// A play with nothing in it but where its parts go, in the new format: the
/// window shows in grey what belongs in each.
pub fn begin(cfg: &Config, folder: Option<&Path>) -> anyhow::Result<PathBuf> {
    let home = folder.map_or_else(|| cfg.plays_dir(), Path::to_path_buf);
    let path = library::new_home(&home, &library::named_after(""))?;
    // A page and no form: the people come onto it as they are written.
    let text = match cfg.author.trim() {
        "" => "\n\n".to_string(),
        author => format!("\n{}: {author}\n\n", lang::l("Yazan", "By")),
    };
    file::write_play(&path, &text)?;
    Ok(path)
}

/// The example play, copied into the plays folder.
pub fn example(cfg: &Config) -> anyhow::Result<PathBuf> {
    templates::copy_example(&cfg.plays_dir())
}

/// The rehearsal in the plays folder: the one left unfinished, or a new one.
pub fn rehearsal(cfg: &Config) -> anyhow::Result<PathBuf> {
    templates::copy_rehearsal(&cfg.plays_dir(), lang_of(cfg), &cfg.author)
}

/// The play being written.
pub struct Open {
    pub path: PathBuf,
    /// None: another Dactile has it, and this one only reads.
    lock: Option<Lock>,
    history: PathBuf,
    disk_time: Option<SystemTime>,
    /// The text as this Dactile last read or wrote it: the file may change
    /// without it (a `.dakt` holds its notes too).
    last: String,
    /// A `.dakt` play's title when its file was last named after it.
    title: String,
    /// Written by its room, not from here.
    pub live: bool,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Opened {
    pub path: String,
    pub name: String,
    /// What it is called while its page has no title.
    pub called: String,
    pub text: String,
    pub read_only: bool,
    /// Who holds the play when it is read only.
    pub holder: Option<String>,
    /// Their name, where their lock says it.
    pub writer: Option<String>,
    /// Opened to read only, as the person may only read here.
    pub reader: bool,
    /// A shared project's play: written live, through its room, by
    /// everyone who has it open; never saved from here.
    pub live: bool,
    /// On a site, the person signed in: their notes are theirs by name.
    pub who: Option<String>,
    /// An old play, to be asked once whether it takes the new format.
    pub ask_convert: bool,
}

/// How a play is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    /// Under its lock: one Dactile writes it at a time.
    Own,
    /// To read only, taking no lock: a shared project's, for its reader.
    Read,
    /// A shared project's, for one who writes it: its room writes it.
    Live,
}

/// Opens a play, as `how` says.
pub fn open(cfg: &mut Config, path: &Path, how: Opening) -> anyhow::Result<(Open, Opened)> {
    let opened = open_at(path, &cfg.lang, file::history_dir(path), how)?;
    cfg.opened(path);
    let _ = cfg.save_recent();
    Ok(opened)
}

/// Opens a play under its lock, keeping its versions in `history`.
fn open_at(
    path: &Path,
    lang_setting: &str,
    history: PathBuf,
    how: Opening,
) -> anyhow::Result<(Open, Opened)> {
    let text = file::read(path)?;
    lang::set(lang::resolve(lang_setting, Some(&text)));
    let (lock, holder) = match how {
        Opening::Own => match file::lock(path)? {
            LockState::Ours(l) => (Some(l), None),
            LockState::Taken(who) => (None, Some(who)),
        },
        Opening::Read | Opening::Live => (None, None),
    };
    let writer = holder.as_ref().and_then(|_| file::holder_name(path));
    let _ = file::keep_version(&history, path, true);
    let opened = Opened {
        path: path.display().to_string(),
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        called: library::title_of("", path),
        read_only: how == Opening::Read || (how == Opening::Own && lock.is_none()),
        holder,
        writer,
        reader: how == Opening::Read,
        live: how != Opening::Own,
        ask_convert: lock.is_some() && library::asks_to_convert(path, &text),
        who: Some(crate::notes::author("")).filter(|w| !w.is_empty()),
        text: text.clone(),
    };
    let open = Open {
        path: path.to_path_buf(),
        live: how != Opening::Own,
        lock,
        history,
        disk_time: file::modified(path),
        title: dakt::title(&text),
        last: text,
    };
    Ok((open, opened))
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Saved {
    Saved,
    ReadOnly,
    /// Changed on disk since it was opened or saved: not written over.
    ChangedElsewhere {
        text: String,
    },
    /// Written elsewhere too (by the site, or in another window), and both
    /// are on disk now: what the page has to change to say the same, and
    /// what both sides had changed.
    Merged {
        changes: Vec<Change>,
        clashes: Vec<Clash>,
    },
}

impl Open {
    /// The file takes the title's name (`library::follow_title`), once it is
    /// saved with it.
    pub fn follow_title(&mut self, drafts: &[PathBuf]) -> anyhow::Result<bool> {
        let now = dakt::title(&self.last);
        if self.lock.is_none() || !disk::is(&self.path) || now == self.title {
            return Ok(false);
        }
        // The lock has the file's name.
        self.lock = None;
        let moved = library::follow_title(&self.path, &self.title, &now, drafts);
        if let Ok(Some(to)) = &moved {
            // The history stays where it was asked for.
            if self.history == file::history_dir(&self.path) {
                self.history = file::history_dir(to);
            }
            self.path.clone_from(to);
            self.disk_time = file::modified(to);
        }
        if let LockState::Ours(l) = file::lock(&self.path)? {
            self.lock = Some(l);
        }
        self.title = now;
        Ok(moved?.is_some())
    }

    /// Closed for good; a play begun here and left with nothing written
    /// goes. One written by its room is the room's to take away.
    pub fn leave(self) {
        if self.lock.is_none() || self.live {
            return;
        }
        match library::drop_blank(&self.path) {
            // Windows may keep its folder while the lock in it is held.
            Ok(true) => {
                drop(self.lock);
                if let Some(dir) = self.path.parent() {
                    let _ = std::fs::remove_dir(dir);
                }
            }
            Ok(false) => {}
            Err(e) => eprintln!("{}: {e:#}", self.path.display()),
        }
    }

    pub fn save(&mut self, text: &str, force: bool) -> anyhow::Result<Saved> {
        if self.lock.is_none() {
            return Ok(Saved::ReadOnly);
        }
        if disk::is(&self.path) {
            return self.save_dakt(text);
        }
        let now = file::modified(&self.path);
        if !force && now.is_some() && now != self.disk_time {
            let theirs = file::read(&self.path)?;
            if theirs != text && theirs != self.last {
                return Ok(Saved::ChangedElsewhere { text: theirs });
            }
        }
        if force {
            // Theirs is kept in the history before it goes.
            let _ = file::keep_version(&self.history, &self.path, true);
        }
        file::write_play(&self.path, text)?;
        self.disk_time = file::modified(&self.path);
        self.last = text.to_string();
        let _ = file::keep_version(&self.history, &self.path, false);
        let _ = build::seed(&self.path, &build::casts(&build::outline_of(text)), false);
        Ok(Saved::Saved)
    }

    /// Another may have written the play since: a site's copy come in, a
    /// second window. The text goes in under the file's own lock, merged
    /// with theirs by what this page last had.
    fn save_dakt(&mut self, text: &str) -> anyhow::Result<Saved> {
        let there = self.path.exists();
        let elsewhere = |now: &str, last: &str| there && now != last && now != text;
        if there && elsewhere(&file::read(&self.path)?, &self.last) {
            // Both as they were before they are one.
            let _ = file::keep_version(&self.history, &self.path, true);
            let _ = file::snapshot(&self.history, text, true);
        }
        let last = self.last.as_str();
        let clashes = disk::change(&self.path, |p| {
            if !elsewhere(&p.text, last) {
                p.set_text(text);
                return Ok(None);
            }
            let of = |text: &str| Pack {
                text: text.to_string(),
                ..Pack::default()
            };
            let both = merge(&of(last), &of(text), &of(&p.text))?;
            p.set_text(&both.pack.text);
            Ok(Some((both.pack.text, both.clashes)))
        })?;
        self.disk_time = file::modified(&self.path);
        // Until the page says it has what came in, what it sent is what it
        // had: the next save is merged from there.
        self.last = text.to_string();
        let _ = file::keep_version(&self.history, &self.path, false);
        Ok(match clashes {
            Some((new, clashes)) if new != text || !clashes.is_empty() => Saved::Merged {
                changes: diffs(text, &new),
                clashes,
            },
            _ => Saved::Saved,
        })
    }
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum BuildResult {
    Built {
        pdf: String,
        pages: Option<usize>,
        seconds: f32,
    },
    Failed {
        line: Option<usize>,
        message: String,
    },
}

/// Builds the PDF from the play as it is on disk.
pub fn build_pdf(path: &Path) -> BuildResult {
    let made = if disk::is(path) {
        build::build_dakt(path)
    } else {
        build::build(path)
    };
    match made {
        Ok(b) => BuildResult::Built {
            pdf: b.pdf.display().to_string(),
            pages: b.pages,
            seconds: b.took.as_secs_f32(),
        },
        Err(f) => BuildResult::Failed {
            line: f.line,
            message: f.message,
        },
    }
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Card {
    pub act: bool,
    pub hidden: bool,
    pub label: String,
    pub title: String,
    pub lines: usize,
    /// Where it starts, in UTF-16 units: the editor goes there.
    pub at: usize,
    /// Where its last line with something on it ends.
    pub end: usize,
    /// The places it can be moved to (before card `p`; the count means
    /// after the last).
    pub places: Vec<usize>,
}

fn units(text: &str) -> Vec<shelf::Unit> {
    if dactile::dakt::is_text(text) {
        return page::units(text);
    }
    shelf::units(text, &Doc::new(text))
}

/// The acts and scenes, in order, for the board.
pub fn board(text: &str) -> Vec<Card> {
    let units = units(text);
    units
        .iter()
        .enumerate()
        .map(|(i, u)| Card {
            act: u.kind == UnitKind::Act,
            hidden: u.hidden,
            label: u.label.clone(),
            title: dactile::tex::unescape_text(u.title.trim()),
            lines: u.lines,
            at: view::unit_at(text, u.span.start),
            end: view::unit_at(text, u.span.end),
            places: structure::places(&units, i),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Change {
    pub from: usize,
    pub to: usize,
    pub insert: String,
    /// Where the moved card starts afterwards.
    pub at: usize,
}

/// Card `i` moved to place `to`: the one change to make, in UTF-16 units.
pub fn relocate(text: &str, i: usize, to: usize) -> Option<Change> {
    let units = units(text);
    let (edit, start) = structure::relocate(text, &units, i, to)?;
    let mut after = text.to_string();
    after.replace_range(edit.range.clone(), &edit.text);
    Some(Change {
        from: view::unit_at(text, edit.range.start),
        to: view::unit_at(text, edit.range.end),
        at: view::unit_at(&after, start),
        insert: edit.text,
    })
}

/// The settings the app changes.
pub fn set(cfg: &mut Config, key: &str, value: &serde_json::Value) -> anyhow::Result<()> {
    let apply = |c: &mut Config| -> anyhow::Result<()> {
        change(c, key, value)?;
        // The viewer keeps its layout by itself: nobody chose to write the file.
        // And a file with no copy beside it stays, whatever is chosen.
        c.unread.take_if(|u| key != "viewer" && u.copy.is_some());
        Ok(())
    };
    apply(cfg)?;
    if cfg.unread.is_some() {
        return Ok(());
    }
    Config::update(apply)
}

/// The choice `value` names, or the first.
fn one_of(value: &serde_json::Value, choices: &[&str]) -> String {
    let v = value.as_str().filter(|v| choices.contains(v));
    v.unwrap_or(choices[0]).to_string()
}

/// A font's name: it goes into a style between quotes.
fn font(value: &serde_json::Value) -> anyhow::Result<String> {
    let font = value.as_str().unwrap_or("");
    if font.contains(['"', '\\', ';', '\n']) {
        anyhow::bail!("no such font");
    }
    Ok(font.to_string())
}

fn change(cfg: &mut Config, key: &str, value: &serde_json::Value) -> anyhow::Result<()> {
    let number = |default: u16, least: u16, most: u16| {
        value.as_u64().map_or(default, |n| {
            n.clamp(u64::from(least), u64::from(most)) as u16
        })
    };
    match key {
        "page_zoom" => cfg.page_zoom = value.as_u64().unwrap_or(100).clamp(50, 300) as u16,
        "scene_list" => cfg.scene_list = value.as_bool().unwrap_or(true),
        "scene_list_width" => cfg.scene_list_width = value.as_u64().unwrap_or(0).min(1000) as u16,
        "line_numbers" => cfg.line_numbers = value.as_bool().unwrap_or(true),
        "tone" => cfg.tone = one_of(value, &["auto", "day", "night"]),
        "day_theme" => cfg.day_theme = value.as_str().unwrap_or("").to_string(),
        "night_theme" => cfg.night_theme = value.as_str().unwrap_or("").to_string(),
        "app_font" => cfg.app_font = one_of(value, &["sans", "literata"]),
        "names" => cfg.names = one_of(value, &["side", "top"]),
        "board" => cfg.board = one_of(value, &["plain", "cork"]),
        "band" => cfg.band = one_of(value, &["ruler", "grey", "lines"]),
        "pdf_width" => cfg.pdf_width = value.as_u64().unwrap_or(0).min(4000) as u16,
        "cover_last" => {
            cfg.cover_last = serde_json::from_value(value.clone()).unwrap_or_default();
        }
        "rehearsed" => cfg.rehearsed = value.as_bool().unwrap_or(false),
        "write_bar" => cfg.write_bar = value.as_bool().unwrap_or(false),
        "author" => cfg.author = value.as_str().unwrap_or("").to_string(),
        "plays_dir" => cfg.plays_dir = value.as_str().unwrap_or("~/Oyunlar").to_string(),
        "lang" => cfg.lang = value.as_str().unwrap_or("auto").to_string(),
        // Only what the window changed: another window's choices stay.
        "viewer" => {
            let mut now = serde_json::to_value(&cfg.viewer)?;
            if let (Some(now), Some(new)) = (now.as_object_mut(), value.as_object()) {
                now.extend(new.clone());
            }
            cfg.viewer = serde_json::from_value(now)?;
        }
        "page_face" => cfg.page_face = font(value)?,
        "page_size" => cfg.page_size = number(17, 12, 28),
        "line_spacing" => cfg.line_spacing = number(155, 120, 220),
        "page_width" => cfg.page_width = number(44, 32, 64),
        "animations" => cfg.animations = value.as_bool().unwrap_or(true),
        "character_colors" => cfg.character_colors = value.as_bool().unwrap_or(true),
        _ => anyhow::bail!("no setting {key}"),
    }
    cfg.normal();
    Ok(())
}

pub fn load_config() -> Config {
    Config::read()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = include_str!("../../examples/ornek-oyun.tex");

    fn apply(text: &str, c: &Change) -> String {
        let mut u: Vec<u16> = text.encode_utf16().collect();
        u.splice(c.from..c.to, c.insert.encode_utf16());
        String::from_utf16(&u).unwrap()
    }

    #[test]
    fn a_viewer_change_leaves_the_other_viewer_choices() {
        let mut c = Config::default();
        c.viewer.columns = 2;
        change(&mut c, "viewer", &serde_json::json!({ "invert": true })).unwrap();
        assert_eq!((c.viewer.columns, c.viewer.invert), (2, true));
    }

    #[test]
    fn the_look_keeps_its_choices() {
        let mut c = Config::default();
        let mut set = |k: &str, v: &str| change(&mut c, k, &serde_json::json!(v));
        for (k, v) in [
            ("tone", "night"),
            ("night_theme", "lavender"),
            ("app_font", "literata"),
            ("names", "top"),
        ] {
            set(k, v).unwrap();
        }
        assert!(set("page_face", "a\"; x").is_err());
        assert_eq!(c.tone, "night");
        assert_eq!(
            (c.day_theme.as_str(), c.night_theme.as_str()),
            ("", "lavender")
        );
        assert_eq!((c.app_font.as_str(), c.names.as_str()), ("literata", "top"));
        change(&mut c, "tone", &serde_json::json!("purple")).unwrap();
        assert_eq!(c.tone, "auto");
    }

    #[test]
    fn a_settings_file_that_did_not_read_is_told_and_kept() {
        let mut c = Config {
            unread: Some(config::Unread {
                copy: Some(PathBuf::from("/ev/config.toml.bad")),
                fields: vec!["page_size".into()],
            }),
            ..Config::default()
        };
        let told = notice(&c).unwrap();
        assert!(told.contains("page_size") && told.contains("config.toml.bad"));
        // The viewer saving its layout is no one's choice: still nothing written.
        let viewer = serde_json::to_value(config::Viewer::default()).unwrap();
        set(&mut c, "viewer", &viewer).unwrap();
        assert!(c.unread.is_some());
        assert_eq!(notice(&Config::default()), None);
    }

    #[test]
    fn the_look_stays_in_range() {
        use serde_json::json;
        let mut c = Config::default();
        change(&mut c, "page_size", &json!(99)).unwrap();
        change(&mut c, "line_spacing", &json!(10)).unwrap();
        change(&mut c, "page_width", &json!(52)).unwrap();
        assert_eq!((c.page_size, c.line_spacing, c.page_width), (28, 120, 52));
        change(&mut c, "page_face", &json!("Noto Serif")).unwrap();
        assert!(change(&mut c, "page_face", &json!("x\"; color: red")).is_err());
        assert_eq!(c.page_face, "Noto Serif");
        change(&mut c, "animations", &json!(false)).unwrap();
        assert!(!settings(&c).animations);
        change(&mut c, "character_colors", &json!(false)).unwrap();
        assert!(!settings(&c).character_colors);
        // The writing bar is there with a mouse only once it is asked for.
        assert!(!settings(&c).write_bar);
        change(&mut c, "write_bar", &json!(true)).unwrap();
        assert!(settings(&c).write_bar);
        let mut v = serde_json::to_value(config::Viewer::default()).unwrap();
        v["columns"] = json!(0);
        change(&mut c, "viewer", &v).unwrap();
        assert_eq!(c.viewer.columns, 1);
    }

    #[test]
    fn board_moves_a_scene() {
        lang::set(Lang::Tr);
        let cards = board(PLAY);
        assert!(cards.iter().any(|c| c.act));
        let i = cards.iter().position(|c| !c.act).unwrap();
        let to = *cards[i].places.iter().rfind(|&&p| p != i).unwrap();
        let c = relocate(PLAY, i, to).unwrap();
        let after = apply(PLAY, &c);
        assert_ne!(after, PLAY);
        // The same scenes, in another order: nothing lost, nothing added.
        let count = |t: &str| board(t).iter().filter(|c| !c.act).count();
        assert_eq!(count(&after), count(PLAY));
        assert_eq!(after.len(), PLAY.len());
        // The editor goes to the scene where it landed.
        let back = board(&after);
        let landed = back.iter().find(|b| b.at == c.at).unwrap();
        assert_eq!(landed.title, cards[i].title);
    }

    #[test]
    fn staying_put_is_no_change() {
        let cards = board(PLAY);
        let i = cards.iter().position(|c| !c.act).unwrap();
        assert!(relocate(PLAY, i, i).is_none());
    }

    #[test]
    fn a_new_play_takes_the_name_written_on_it() {
        lang::set(Lang::Tr);
        let dir = std::env::temp_dir().join(format!("dactile-begin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cfg = Config {
            plays_dir: dir.display().to_string(),
            author: "Ada Yıldız".into(),
            ..Config::default()
        };
        let path = begin(&cfg, None).unwrap();
        assert!(path.ends_with("adsiz-oyun/adsiz-oyun.dakt"), "{path:?}");
        let (mut open, opened) = open_at(&path, "tr", dir.join("h"), Opening::Own).unwrap();
        assert!(!open.follow_title(&[]).unwrap());
        let mut write = |text: &str| {
            assert!(matches!(open.save(text, false).unwrap(), Saved::Saved));
            open.follow_title(&[]).unwrap()
        };
        let text = format!("Kar Masalı{}", opened.text);
        assert!(write(&text));
        // Written on, and called something else.
        assert!(!write(&format!("{text}(Rüzgâr.)\n")));
        assert!(write(&text.replace("Kar Masalı", "Kar")));
        assert!(open.path.ends_with("kar/kar.dakt"), "{:?}", open.path);
        assert!(file::lock_path(&open.path).exists());
        assert_eq!(library::read(&open.path, 150).unwrap().author, "Ada Yıldız");
        // Notes written into the file are not someone else's writing.
        std::thread::sleep(std::time::Duration::from_millis(20));
        dactile::notes::Notes::change(&open.path, |_| Ok(())).unwrap();
        std::fs::write(&open.path, std::fs::read(&open.path).unwrap()).unwrap();
        assert!(matches!(open.save(&text, false).unwrap(), Saved::Saved));
        // One named by hand keeps its name.
        let own = dir.join("baska.dakt");
        drop(open);
        std::fs::rename(dir.join("kar/kar.dakt"), &own).unwrap();
        let (mut open, _) = open_at(&own, "tr", dir.join("h"), Opening::Own).unwrap();
        open.save(&text.replace("Kar Masalı", "Değirmen"), false)
            .unwrap();
        assert!(!open.follow_title(&[]).unwrap());
        drop(open);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_play_left_unwritten_goes() {
        lang::set(Lang::Tr);
        let dir = std::env::temp_dir().join(format!("dactile-blank-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cfg = Config {
            plays_dir: dir.display().to_string(),
            author: "Ada Yıldız".into(),
            ..Config::default()
        };
        let begun = || begin(&cfg, None).unwrap();
        let open = |path: &Path| {
            open_at(path, "tr", file::history_dir(path), Opening::Own)
                .unwrap()
                .0
        };
        let first = begun();
        let second = begun();
        assert_eq!(library::title_of("", &first), "Adsız oyun");
        assert_eq!(library::title_of("", &second), "Adsız oyun 2");
        open(&second).leave();
        assert!(!second.parent().unwrap().exists());
        assert!(!file::history_dir(&second).exists());

        // Someone else has it open: it stays.
        let held = open(&first);
        let mut other = open(&first);
        other.lock = None;
        other.leave();
        assert!(first.exists());
        // A letter, or only a note, and it stays.
        let mut o = held;
        let text = o.last.clone();
        o.save(&format!("K{text}"), false).unwrap();
        o.leave();
        assert!(first.exists());
        let noted = begun();
        let o = open(&noted);
        dactile::notes::Notes::change(&noted, |n| {
            crate::notes::add(n, "", 0, "Ada", "Karla başlasın.")
        })
        .unwrap();
        o.leave();
        assert!(noted.exists());
        // With another's name typed on it.
        let named = begun();
        let mut o = open(&named);
        o.save(&text.replace("Ada Yıldız", "Baran"), false).unwrap();
        o.leave();
        assert!(named.exists());
        // A PDF was made of it.
        let printed = begun();
        std::fs::write(printed.with_extension("pdf"), "%PDF").unwrap();
        open(&printed).leave();
        assert!(printed.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A site's copy written over the file while the page has the play.
    #[test]
    fn what_came_in_while_it_was_open_is_merged_as_it_is_saved() {
        let dir = std::env::temp_dir().join(format!("dactile-app-both-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("kar.dakt");
        let text = "Kar\n\n## Meydan\nADA: Kar 😀.\nBARAN: Evet.\nADA: Yol.\n";
        file::write_play(&path, text).unwrap();
        let (mut open, _) = open_at(&path, "tr", dir.join("history"), Opening::Own).unwrap();
        let theirs = text
            .replace("Yol.", "Yol uzun.")
            .replace("Kar\n", "Kar\nYazan: Ece\n");
        file::write_play(&path, &theirs).unwrap();
        let mine = text.replace("Evet.", "Hayır 😀.");
        let apply = |text: &str, changes: &[Change]| {
            let mut u: Vec<u16> = text.encode_utf16().collect();
            for c in changes.iter().rev() {
                u.splice(c.from..c.to, c.insert.encode_utf16());
            }
            String::from_utf16(&u).unwrap()
        };
        let Saved::Merged { changes, clashes } = open.save(&mine, false).unwrap() else {
            panic!()
        };
        assert!(clashes.is_empty());
        let both = theirs.replace("Evet.", "Hayır 😀.");
        assert_eq!(file::read(&path).unwrap(), both);
        assert_eq!(apply(&mine, &changes), both);
        // Written on before the page took them in: nothing is lost either.
        let on = mine.replace("Kar 😀.", "Kar yağıyor.");
        let Saved::Merged { changes, .. } = open.save(&on, false).unwrap() else {
            panic!()
        };
        let all = both.replace("Kar 😀.", "Kar yağıyor.");
        assert_eq!(apply(&on, &changes), all);
        assert!(matches!(open.save(&all, false).unwrap(), Saved::Saved));
        assert!(matches!(open.save(text, false).unwrap(), Saved::Saved));
        assert_eq!(file::read(&path).unwrap(), text);
        drop(open);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn open_save_and_lock() {
        let dir = std::env::temp_dir().join(format!("dactile-app-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("oyun.tex");
        std::fs::write(&path, PLAY).unwrap();
        let history = dir.join("history");
        let (mut open, opened) = open_at(&path, "tr", history.clone(), Opening::Own).unwrap();
        assert!(!opened.read_only);
        assert_eq!(opened.text, PLAY);
        let edited = PLAY.replacen("\\begin{document}", "\\begin{document}\n% bir not", 1);
        assert!(matches!(open.save(&edited, false).unwrap(), Saved::Saved));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), edited);
        // Written elsewhere meanwhile: not written over.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&path, PLAY).unwrap();
        assert!(matches!(
            open.save(&edited, false).unwrap(),
            Saved::ChangedElsewhere { .. }
        ));
        assert!(matches!(open.save(&edited, true).unwrap(), Saved::Saved));
        assert!(!file::versions(&history).is_empty());
        drop(open);
        assert!(!file::lock_path(&path).exists());
        // Open on another machine (a shared folder): this one only reads.
        std::fs::write(file::lock_path(&path), "1 elsewhere 2026-01-01T00:00 0\n").unwrap();
        let (mut second, opened) = open_at(&path, "tr", history.clone(), Opening::Own).unwrap();
        assert!(opened.read_only && opened.holder.is_some());
        assert!(matches!(second.save(PLAY, true).unwrap(), Saved::ReadOnly));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
