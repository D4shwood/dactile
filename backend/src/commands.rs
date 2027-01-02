//! Every command the window sends, with no window to it: the desktop app
//! calls them through Tauri, the web server over HTTP. Each passes a call on
//! to `play`, `view` and the rest, holding one person's open play.

use crate::notes::NoteCard;
use crate::play::{BuildResult, Card, Change, Home, Open, Opened, Preview, Saved, Settings};
use crate::{
    casting, complete, corkboard, cover, importing, notes, page, people, play, plays, roll, scenes,
    shape, spell, summary, view,
};
use dactile::config::Config;
use dactile::dakt::is_text;
use dactile::merge::Clash;
use dactile::notes::Notes;
use std::path::PathBuf;
use std::sync::Mutex;

/// One person's Dactile: their open play and the spell checker.
pub struct Ctx {
    pub app: Mutex<App>,
    pub spell: spell::Shared,
}

impl Default for Ctx {
    fn default() -> Self {
        Ctx {
            app: Mutex::new(App::default()),
            spell: spell::Shared::default(),
        }
    }
}

impl Ctx {
    /// Their Dactile, to read or change. A command that panicked while it
    /// held this leaves it as it was at that moment: the next command goes
    /// on from there, where a poisoned lock would stop every one after it.
    pub fn lock(&self) -> std::sync::MutexGuard<'_, App> {
        self.app.lock().unwrap_or_else(|e| e.into_inner())
    }
}

type Shared = Ctx;

#[derive(Default)]
pub struct App {
    pub cfg: Config,
    pub open: Option<Open>,
    /// The command line's play was asked for.
    pub started: bool,
    /// The open play's notes.
    pub notes: Notes,
    /// When the notes file was last read or written: another time on disk
    /// means someone else wrote it.
    pub notes_time: Option<std::time::SystemTime>,
    /// The open play's own words, and the spell checker's answers.
    pub known: spell::Known,
    /// The draft kept before the play's shape first changed.
    pub kept: Option<PathBuf>,
    /// A document being imported, while its preview is open.
    pub importing: Option<(PathBuf, dactile::import::shape::Draft)>,
    /// The play last put in the archive by `play_throw`, to bring back.
    pub thrown: Option<PathBuf>,
    /// Folders whose plays open to read only, taking no lock: on the web,
    /// a shared project's, where the person is a reader. None on a desktop.
    pub reads_only: Vec<PathBuf>,
    /// Folders whose plays their rooms write, live: on the web, a shared
    /// project's, where the person writes. None on a desktop.
    pub live: Vec<PathBuf>,
}

impl App {
    /// The notes as the file has them now.
    fn read_notes(&mut self) {
        let Some(path) = self.open.as_ref().map(|o| o.path.clone()) else {
            return;
        };
        self.notes_time = dactile::file::modified(&dactile::notes::path_for(&path));
        self.notes = match Notes::load(&path) {
            Ok(n) => n,
            // What can't be read is not written over: one line stands for it.
            Err(e) => Notes {
                list: Vec::new(),
                unread: vec![format!("{e:#}")],
            },
        };
    }

    /// Reads the notes again if someone else wrote the file; whether they
    /// had changed.
    fn fresh_notes(&mut self) -> bool {
        let Some(path) = self.open.as_ref().map(|o| o.path.clone()) else {
            return false;
        };
        if dactile::file::modified(&dactile::notes::path_for(&path)) == self.notes_time {
            return false;
        }
        self.read_notes();
        true
    }

    /// Whether the open play is one this person only reads.
    fn open_reads_only(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|o| self.reads_only.iter().any(|d| o.path.starts_with(d)))
    }

    /// The notes read, changed and written back, with no one else's
    /// server writing them in between; the panel's copy is the new one.
    fn change_notes<T>(&mut self, f: impl FnOnce(&mut Notes) -> anyhow::Result<T>) -> Res<T> {
        let path = self.open.as_ref().ok_or("no play open")?.path.clone();
        let (notes, out) = Notes::change(&path, f).map_err(err)?;
        self.notes = notes;
        self.notes_time = dactile::file::modified(&dactile::notes::path_for(&path));
        Ok(out)
    }
}

pub type Res<T> = Result<T, String>;

pub fn err(e: anyhow::Error) -> String {
    format!("{e:#}")
}

pub fn home(app: &Shared) -> Home {
    let mut a = app.lock();
    a.cfg = play::load_config();
    play::home(&a.cfg)
}

/// The home screen's menu: a play's family to the imported tab, or back.
pub fn play_imported(app: &Shared, path: String, on: bool) -> Res<()> {
    let cfg = app.lock().cfg.clone();
    let plays = dactile::library::list(&cfg);
    dactile::library::set_imported(&plays, std::path::Path::new(&path), on).map_err(err)
}

pub fn settings(app: &Shared) -> Settings {
    play::settings(&app.lock().cfg)
}

pub fn set_setting(app: &Shared, key: String, value: serde_json::Value) -> Res<()> {
    play::set(&mut app.lock().cfg, &key, &value).map_err(err)
}

pub fn preview(_app: &Shared, path: String) -> Res<Preview> {
    play::preview(&PathBuf::from(path)).map_err(err)
}

pub fn left_off(_app: &Shared, path: String, at: Option<usize>) -> Res<shape::LeftOff> {
    let path = PathBuf::from(path);
    let text = dactile::file::read(&path).map_err(err)?;
    let tex = page::as_tex(&text, Some(&path)).map_err(err)?;
    Ok(shape::left_off(&tex.tex, at.map(|a| tex.there(a))))
}

pub fn create(
    app: &Shared,
    template: usize,
    title: String,
    details: std::collections::BTreeMap<String, String>,
    folder: Option<String>,
) -> Res<String> {
    let a = app.lock();
    let folder = folder.map(PathBuf::from);
    play::create(&a.cfg, template, &title, &details, folder.as_deref())
        .map(|p| p.display().to_string())
        .map_err(err)
}

/// A play to write from its first word: an empty page, no name yet.
pub fn begin(app: &Shared, folder: Option<String>) -> Res<String> {
    let folder = folder.map(PathBuf::from);
    play::begin(&app.lock().cfg, folder.as_deref())
        .map(|p| p.display().to_string())
        .map_err(err)
}

pub fn example(app: &Shared) -> Res<String> {
    play::example(&app.lock().cfg)
        .map(|p| p.display().to_string())
        .map_err(err)
}

pub fn rehearsal(app: &Shared) -> Res<String> {
    play::rehearsal(&app.lock().cfg)
        .map(|p| p.display().to_string())
        .map_err(err)
}

pub fn open(app: &Shared, path: String) -> Res<Opened> {
    let mut a = app.lock();
    // The play open before goes first, and its lock with it.
    a.open = None;
    let path = PathBuf::from(path);
    let how = if a.reads_only.iter().any(|d| path.starts_with(d)) {
        play::Opening::Read
    } else if a.live.iter().any(|d| path.starts_with(d)) {
        play::Opening::Live
    } else {
        play::Opening::Own
    };
    let (open, opened) = play::open(&mut a.cfg, &path, how).map_err(err)?;
    a.kept = None;
    let words = dactile::sidecar::Sidecar::load(&open.path)
        .map(|s| s.words)
        .unwrap_or_default();
    a.known.set_words(&words);
    a.open = Some(open);
    a.read_notes();
    Ok(opened)
}

/// A `.dakt` play's file takes the name written on its page: where it is
/// now, if it moved.
pub fn follow_title(app: &Shared) -> Res<Option<(String, String)>> {
    let mut a = app.lock();
    let a = &mut *a;
    let Some(open) = a.open.as_mut() else {
        return Ok(None);
    };
    if !plays::follow_title(open, &mut a.cfg)? {
        return Ok(None);
    }
    a.notes_time = dactile::file::modified(&dactile::notes::path_for(&open.path));
    let name = open.path.file_name().unwrap_or_default().to_string_lossy();
    Ok(Some((open.path.display().to_string(), name.into())))
}

pub fn close(app: &Shared) {
    app.lock().open = None;
}

/// `close`, by one going out of a play they wrote nothing in: if it was
/// only begun, it goes.
pub fn leave(app: &Shared) {
    if let Some(open) = app.lock().open.take() {
        open.leave();
    }
}

pub fn save(app: &Shared, text: String, force: bool) -> Res<Saved> {
    let mut a = app.lock();
    let open = a.open.as_mut().ok_or("no play open")?;
    if open.live {
        return Err(dactile::lang::l(
            "Ortak oyun canlı yazılır; kaydı odası yapar.",
            "A shared play is written live; its room saves it.",
        )
        .into());
    }
    open.save(&text, force).map_err(err)
}

/// One side's words, or others, where both had changed the play: in the
/// text, what the page has to change; in what is beside it, done in the
/// file. `found`: false when it isn't there any more.
#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Chosen {
    pub found: bool,
    pub changes: Vec<Change>,
}

pub fn clash_choose(app: &Shared, text: String, clash: Clash, words: String) -> Res<Chosen> {
    if let dactile::merge::Place::Text(_) = clash.place {
        let mut page = dactile::dakt::Pack {
            text: text.clone(),
            ..Default::default()
        };
        let found = clash.choose(&mut page, &words).map_err(err)?;
        return Ok(Chosen {
            found,
            changes: people::diffs(&text, &page.text),
        });
    }
    let found = dactile::dakt::disk::change(&open_path(app)?, |p| clash.choose(p, &words));
    Ok(Chosen {
        found: found.map_err(err)?,
        changes: Vec::new(),
    })
}

pub fn save_template(_app: &Shared, text: String, name: String) -> Res<String> {
    dactile::templates::save(&text, &name)
        .map(|p| p.display().to_string())
        .map_err(err)
}

pub fn view(_app: &Shared, text: String) -> view::View {
    view::view(&text)
}

/// `view`, of a play in the new format.
pub fn page(_app: &Shared, text: String) -> view::View {
    page::page(&text)
}

pub fn board(_app: &Shared, text: String) -> Vec<Card> {
    play::board(&text)
}

pub fn relocate(_app: &Shared, text: String, card: usize, to: usize) -> Option<Change> {
    play::relocate(&text, card, to)
}

/// XeLaTeX takes seconds: the caller runs this off its main thread.
pub fn build(app: &Shared) -> Res<BuildResult> {
    let path = open_path(app)?;
    Ok(play::build_pdf(&path))
}

pub fn notes_list(app: &Shared, text: String) -> Vec<NoteCard> {
    let mut a = app.lock();
    a.fresh_notes();
    notes::cards(&text, &a.notes)
}

pub fn note_add(
    app: &Shared,
    text: String,
    at: usize,
    author: String,
    body: String,
) -> Res<Vec<NoteCard>> {
    let mut a = app.lock();
    let author = notes::author(&author);
    a.change_notes(|n| notes::add(n, &text, at, &author, &body))?;
    Ok(notes::cards(&text, &a.notes))
}

/// "open", "done", "hidden", "archive", "unarchive" or "delete", of the
/// note `id` (or, from an older window, the `i`th).
pub fn note_set(
    app: &Shared,
    text: String,
    id: Option<String>,
    i: Option<usize>,
    state: String,
) -> Res<Vec<NoteCard>> {
    let mut a = app.lock();
    let reads_only = a.open_reads_only();
    a.change_notes(|n| {
        let i = notes::which(n, id.as_deref(), i)?;
        if reads_only {
            theirs_to_delete(n, &[i], &state)?;
        }
        notes::set_state(n, i, &state)
    })?;
    Ok(notes::cards(&text, &a.notes))
}

/// One who only reads a play deletes their own notes, and changes no one's.
fn theirs_to_delete(n: &Notes, which: &[usize], state: &str) -> anyhow::Result<()> {
    let me = notes::author("");
    anyhow::ensure!(
        state == "delete" && which.iter().all(|&i| n.list[i].author == me),
        "{}",
        dactile::lang::l(
            "Bu oyunu yalnızca okuyabiliyorsun: not düşüp yanıt yazabilir, kendi notunu silebilirsin.",
            "You may only read this play: you can add notes, reply, and delete your own.",
        )
    );
    Ok(())
}

/// `note_set` of several notes at once, in one write: all of them or none.
pub fn note_set_many(
    app: &Shared,
    text: String,
    ids: Vec<String>,
    state: String,
) -> Res<Vec<NoteCard>> {
    let mut a = app.lock();
    let reads_only = a.open_reads_only();
    a.change_notes(|n| {
        if reads_only {
            let which: Vec<usize> = ids.iter().filter_map(|id| n.find(id)).collect();
            theirs_to_delete(n, &which, &state)?;
        }
        notes::set_many(n, &ids, &state)
    })?;
    Ok(notes::cards(&text, &a.notes))
}

pub fn note_reply(
    app: &Shared,
    text: String,
    id: Option<String>,
    i: Option<usize>,
    author: String,
    reply: String,
) -> Res<Vec<NoteCard>> {
    let mut a = app.lock();
    let author = notes::author(&author);
    a.change_notes(|n| {
        let i = notes::which(n, id.as_deref(), i)?;
        notes::reply(n, i, &author, &reply)
    })?;
    Ok(notes::cards(&text, &a.notes))
}

/// A pasted reply's numbered items, or a notes file, taken in: what was
/// added and what was there already.
pub fn notes_paste(app: &Shared, reply: String, author: String) -> Res<dactile::notes::Merged> {
    let mut a = app.lock();
    a.change_notes(|n| Ok(notes::paste(n, &reply, &author)))
}

pub fn note_fix(
    app: &Shared,
    text: String,
    id: Option<String>,
    i: Option<usize>,
) -> Res<Vec<Change>> {
    let mut a = app.lock();
    a.change_notes(|n| {
        let i = notes::which(n, id.as_deref(), i)?;
        notes::fix(n, &text, i).map_err(|e| anyhow::anyhow!(e))
    })
}

pub fn note_fix_many(
    app: &Shared,
    text: String,
    which: Vec<usize>,
    ids: Option<Vec<String>>,
) -> Res<people::Made> {
    let mut a = app.lock();
    a.change_notes(|n| {
        let which = match &ids {
            Some(ids) => ids.iter().filter_map(|id| n.find(id)).collect(),
            None => which,
        };
        Ok(notes::fix_many(n, &text, &which))
    })
}

pub fn note_authors(app: &Shared) -> Vec<String> {
    let mut a = app.lock();
    a.fresh_notes();
    a.notes.authors()
}

/// The misspelt words between two places in the text.
pub fn misspelt(app: &Shared, text: String, from: usize, to: usize) -> spell::Checked {
    spell::misspelt(&app.spell, &mut app.lock().known, &text, from, to)
}

pub fn suggest(app: &Shared, word: String) -> Vec<String> {
    spell::suggest(&app.spell, &word)
}

/// A word the play keeps as spelt right, in its `.dactile.toml`.
pub fn learn(app: &Shared, word: String) -> Res<()> {
    let mut a = app.lock();
    let path = a.open.as_ref().ok_or("no play open")?.path.clone();
    let mut side = dactile::sidecar::Sidecar::load(&path).map_err(err)?;
    side.add_word(&word);
    side.save(&path).map_err(err)?;
    a.known.set_words(&side.words);
    Ok(())
}

/// The menu after a backslash (or a `#`, with `hash`).
pub fn complete(
    _app: &Shared,
    text: String,
    at: usize,
    query: String,
    hash: bool,
) -> Vec<complete::Item> {
    complete::items(&text, at, &query, hash)
}

pub fn verbs(_app: &Shared, text: String) -> Vec<String> {
    complete::verbs(&text)
}

pub fn cast(_app: &Shared, text: String, by_lines: bool) -> Vec<people::Row> {
    if is_text(&text) {
        return roll::list(&text, by_lines);
    }
    people::list(&text, by_lines)
}

pub fn suggest_alias(_app: &Shared, text: String, name: String) -> String {
    people::suggest_alias(&text, &name)
}

pub fn character_add(
    _app: &Shared,
    text: String,
    form: people::Form,
    at: Option<usize>,
) -> Res<people::Made> {
    if is_text(&text) {
        return roll::add(&text, &form);
    }
    people::add(&text, &form, at)
}

pub fn renames(_app: &Shared, text: String, old: String, new: String) -> usize {
    if is_text(&text) {
        return roll::renames(&text, &old);
    }
    people::renames(&text, &old, &new)
}

/// A character changed; its cards in `.dactile.toml` follow a new alias.
pub fn character_edit(
    app: &Shared,
    text: String,
    old: String,
    form: people::Form,
) -> Res<people::Made> {
    let (made, alias) = if is_text(&text) {
        roll::edit(&text, &old, &form)?
    } else {
        let made = people::edit(&text, &old, &form)?;
        (made, form.alias.trim().to_string())
    };
    if alias != old
        && let Some(open) = app.lock().open.as_ref()
        && let Ok(mut side) = dactile::sidecar::Sidecar::load(&open.path)
    {
        side.rename(&old, &alias);
        side.save(&open.path).map_err(err)?;
    }
    Ok(made)
}

pub fn character_remove(_app: &Shared, text: String, alias: String) -> Res<people::Made> {
    if is_text(&text) {
        return roll::remove(&text, &alias);
    }
    people::remove(&text, &alias)
}

pub fn character_merge(
    _app: &Shared,
    text: String,
    from: String,
    into: String,
) -> Res<people::Made> {
    if is_text(&text) {
        return roll::merge(&text, &from, &into);
    }
    people::merge(&text, &from, &into)
}

pub fn cast_others(_app: &Shared, text: String) -> String {
    if is_text(&text) {
        return roll::others(&text);
    }
    people::others(&text)
}

pub fn cast_others_set(_app: &Shared, text: String, words: String) -> Option<people::Made> {
    if is_text(&text) {
        return roll::set_others(&text, &words);
    }
    people::set_others(&text, &words)
}

pub fn character_shift(
    _app: &Shared,
    text: String,
    alias: String,
    up: bool,
) -> Option<people::Made> {
    if is_text(&text) {
        return roll::shift(&text, &alias, up);
    }
    people::shift(&text, &alias, up)
}

fn sidecar(app: &Shared) -> Res<(PathBuf, dactile::sidecar::Sidecar)> {
    let a = app.lock();
    let path = a.open.as_ref().ok_or("no play open")?.path.clone();
    let side = dactile::sidecar::Sidecar::load(&path).map_err(err)?;
    Ok((path, side))
}

pub fn summaries(app: &Shared, text: String) -> Res<Vec<summary::Summary>> {
    let (path, side) = sidecar(app)?;
    let tex = page::as_tex(&text, Some(&path)).map_err(err)?;
    let mut all = summary::list(&tex.tex, &side);
    if dactile::dakt::disk::is(&path) {
        for s in &mut all {
            s.at = tex.back(s.at);
            s.end = page::line_end(&text, s.at);
        }
    }
    Ok(all)
}

pub fn summary_here(app: &Shared, text: String, at: usize) -> Res<summary::Here> {
    let (path, side) = sidecar(app)?;
    let tex = page::as_tex(&text, Some(&path)).map_err(err)?;
    let mut here = summary::here(&tex.tex, tex.there(at), &side)?;
    here.at = tex.back(here.at);
    Ok(here)
}

pub fn summary_set(app: &Shared, text: String, at: usize, summary: String) -> Res<Option<Change>> {
    let (path, mut side) = sidecar(app)?;
    if !dactile::dakt::disk::is(&path) {
        return summary::set(&text, at, &summary, &path).map_err(err);
    }
    let summary = summary.trim();
    if let Some(id) = page::id_at(&path, &text, at, !summary.is_empty()).map_err(err)? {
        side.summaries.remove(&id);
        if !summary.is_empty() {
            side.summaries.insert(id, summary.into());
        }
        side.save(&path).map_err(err)?;
    }
    Ok(None)
}

pub fn scene_parts(app: &Shared, text: String) -> Res<Vec<shape::ScenePart>> {
    let (path, side) = sidecar(app)?;
    let tex = page::as_tex(&text, Some(&path)).map_err(err)?;
    let mut parts = shape::list(&tex.tex, &side);
    for p in &mut parts {
        p.at = tex.back(p.at);
    }
    Ok(parts)
}

pub fn scene_color(app: &Shared, text: String, at: usize, color: String) -> Res<Option<Change>> {
    let (path, mut side) = sidecar(app)?;
    if !dactile::dakt::disk::is(&path) {
        return shape::set_color(&text, at, &color, &path).map_err(err);
    }
    if !color.is_empty() && !dactile::sidecar::SCENE_COLORS.contains(&color.as_str()) {
        return Err(format!("no such colour: {color}"));
    }
    if let Some(id) = page::id_at(&path, &text, at, !color.is_empty()).map_err(err)? {
        side.colors.remove(&id);
        if !color.is_empty() {
            side.colors.insert(id, color);
        }
        side.save(&path).map_err(err)?;
    }
    Ok(None)
}

pub fn corkboard(app: &Shared, text: String) -> Res<corkboard::Wall> {
    let (path, side) = sidecar(app)?;
    let tex = page::as_tex(&text, Some(&path)).map_err(err)?;
    let mut wall = corkboard::wall(&tex.tex, &side);
    for c in &mut wall.cards {
        c.at = tex.back(c.at);
    }
    Ok(wall)
}

pub fn corkboard_edit(app: &Shared, text: String, edit: corkboard::Edit) -> Res<Vec<Change>> {
    let (path, _) = sidecar(app)?;
    corkboard::edit(&text, &edit, &path).map_err(err)
}

pub fn scene_split(app: &Shared, text: String, at: usize) -> Res<people::Made> {
    let mut a = app.lock();
    let path = a.open.as_ref().ok_or("no play open")?.path.clone();
    if is_text(&text) {
        return roll::split(&text, at);
    }
    scenes::split(&text, at, &path, &mut a.kept)
}

/// The play as it stands on the page, as a Word document beside it.
pub fn docx_export(_app: &Shared, path: String, text: String) -> Res<String> {
    let path = std::path::Path::new(&path);
    let tex = page::as_tex(&text, Some(path)).map_err(err)?;
    let out = dactile::word::export(path, &tex.tex).map_err(err)?;
    Ok(out.display().to_string())
}

/// The play and its open notes: the play as it stands, and its notes, or
/// what says there are none.
fn with_notes(app: &Shared) -> Res<(PathBuf, Notes)> {
    let mut a = app.lock();
    a.fresh_notes();
    let path = a.open.as_ref().ok_or("no play open")?.path.clone();
    let open = a
        .notes
        .list
        .iter()
        .any(|n| n.state == dactile::notes::State::Open && !n.archived);
    if !open {
        return Err(dactile::lang::l("Açık not yok.", "No open notes.").into());
    }
    Ok((path, a.notes.clone()))
}

/// The play as TeX, and its notes with their places there.
fn noted(path: &std::path::Path, text: &str, notes: Notes) -> Res<(String, Notes)> {
    let tex = page::as_tex(text, Some(path)).map_err(err)?;
    if !dactile::dakt::disk::is(path) {
        return Ok((tex.tex.into_owned(), notes));
    }
    let notes = page::notes_there(text, &tex, &notes);
    Ok((tex.tex.into_owned(), notes))
}

/// The play with its open notes in the margin and listed at the end, a PDF
/// of its own beside it: where it is.
pub fn notes_pdf(app: &Shared, text: String) -> Res<String> {
    let (path, notes) = with_notes(app)?;
    let (text, notes) = noted(&path, &text, notes)?;
    let doc = dactile::render::Doc::new(&text);
    let out = dactile::notes::copy_path(&path);
    let made = || dactile::typst::with_notes(&text, &doc, &notes, false);
    if let Some(done) = dactile::typst::aside(&path, made, &out) {
        return done.map(|()| out.display().to_string());
    }
    let tex = dactile::notes::copy_tex(&text, &doc, &notes, false);
    let aux = dactile::build::casts(&doc.outline);
    dactile::build::build_aside(&path, &tex, &aux, &out)
        .map(|b| b.pdf.display().to_string())
        .map_err(|e| e.message)
}

/// The play with its open notes as Word's comments, beside it: where it is.
pub fn notes_docx(app: &Shared, text: String) -> Res<String> {
    let (path, notes) = with_notes(app)?;
    let (text, notes) = noted(&path, &text, notes)?;
    dactile::word::export_with_notes(&path, &text, &notes)
        .map(|p| p.display().to_string())
        .map_err(err)
}

pub fn cover_read(_app: &Shared, text: String) -> cover::CoverForm {
    cover::read(&text)
}

pub fn cover_write(_app: &Shared, text: String, form: cover::CoverForm) -> people::Made {
    cover::write(&text, &form)
}

/// The cover of the open `.dakt` play, the look from its file.
pub fn play_cover(app: &Shared, text: String) -> Res<cover::CoverForm> {
    let pack = dactile::dakt::disk::load(&open_path(app)?).map_err(err)?;
    Ok(cover::read_dakt(&text, &pack.data.look))
}

/// The look goes into the file now, the words into the text on the page.
pub fn play_cover_set(app: &Shared, text: String, form: cover::CoverForm) -> Res<people::Made> {
    dactile::dakt::disk::change(&open_path(app)?, |p| {
        Ok(cover::write_dakt(&text, &form, &mut p.data.look))
    })
    .map_err(err)
}

pub fn scene_align_next(_app: &Shared, text: String) -> Res<people::Made> {
    scenes::next_align(&text)
}

pub fn scene_join(app: &Shared, text: String, at: usize) -> Res<people::Made> {
    let mut a = app.lock();
    let path = a.open.as_ref().ok_or("no play open")?.path.clone();
    if is_text(&text) {
        return roll::join(&text, at, &path);
    }
    scenes::join(&text, at, &path, &mut a.kept)
}

/// The open play as what is told of its people reads it: as TeX, with what is
/// kept beside it by the TeX's aliases.
struct Company<'a> {
    path: PathBuf,
    tex: page::AsTex<'a>,
    names: page::Names,
    side: dactile::sidecar::Sidecar,
}

impl Company<'_> {
    fn of<'a>(app: &Shared, text: &'a str) -> Res<Company<'a>> {
        let (path, side) = sidecar(app)?;
        let tex = page::as_tex(text, Some(&path)).map_err(err)?;
        let names = page::Names::of(&tex);
        let side = names.side(&side);
        Ok(Company {
            path,
            tex,
            names,
            side,
        })
    }
}

pub fn casting_roles(app: &Shared, text: String) -> Res<casting::Roles> {
    let default = app.lock().cfg.wpm;
    let c = Company::of(app, &text)?;
    let mut roles = casting::roles(&c.tex.tex, &c.side, casting::wpm(&c.side, default));
    for r in &mut roles.roles {
        r.alias = c.names.name(&r.alias);
    }
    for s in &mut roles.scenes {
        s.at = c.tex.back(s.at);
    }
    Ok(roles)
}

pub fn casting_person(app: &Shared, text: String, alias: String) -> Res<Option<casting::Person>> {
    let c = Company::of(app, &text)?;
    let mut person = casting::person(&c.tex.tex, &c.side, &c.names.alias(&alias));
    if let Some(p) = &mut person {
        p.alias = alias;
        for (who, _) in &mut p.with {
            *who = c.names.name(who);
        }
        for said in p.first.iter_mut().chain(&mut p.last) {
            said.at = c.tex.back(said.at);
        }
    }
    Ok(person)
}

pub fn casting_edit(app: &Shared, edit: casting::Edit) -> Res<()> {
    let (path, mut side) = sidecar(app)?;
    casting::edit(&mut side, edit)?;
    side.save(&path).map_err(err)
}

pub fn casting_csv(app: &Shared, text: String) -> Res<String> {
    let c = Company::of(app, &text)?;
    let out = casting::table_csv(&c.tex.tex, &c.side, &c.path).map_err(err)?;
    Ok(out.display().to_string())
}

pub fn casting_pdf(app: &Shared, text: String) -> Res<String> {
    let c = Company::of(app, &text)?;
    casting::table_pdf(&c.tex.tex, &c.side, &c.path).map(|p| p.display().to_string())
}

pub fn casting_copies(app: &Shared, text: String, kind: casting::Kind) -> Res<(String, usize)> {
    let default = app.lock().cfg.wpm;
    let c = Company::of(app, &text)?;
    let wpm = casting::wpm(&c.side, default);
    casting::copies(&c.tex.tex, &c.side, &c.path, wpm, kind)
        .map(|(dir, n)| (dir.display().to_string(), n))
}

pub fn memo(app: &Shared, text: String, role: String, at: usize) -> Res<casting::Memo> {
    let c = Company::of(app, &text)?;
    let role = c.names.alias(&role);
    Ok(casting::memo(&c.tex.tex, &role, c.tex.there(at), &c.side))
}

pub fn import_sample(app: &Shared, printed: bool) -> Res<importing::Shown> {
    let mut a = app.lock();
    let (file, draft) = importing::sample(printed, play::lang_of(&a.cfg))?;
    let shown = importing::shown(&file, &draft);
    a.importing = Some((file, draft));
    Ok(shown)
}

pub fn import_stop(_app: &Shared) {
    importing::STOP.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn import_edit(app: &Shared, edit: importing::Edit) -> Res<importing::Shown> {
    let mut a = app.lock();
    let (file, draft) = a.importing.as_mut().ok_or("no import open")?;
    importing::edit(draft, edit)?;
    Ok(importing::shown(file, draft))
}

pub fn import_doc(app: &Shared) -> Res<Vec<importing::Para>> {
    let a = app.lock();
    let (_, draft) = a.importing.as_ref().ok_or("no import open")?;
    Ok(importing::document(draft))
}

/// The play written: where it is, to open.
pub fn import_write(app: &Shared) -> Res<String> {
    let mut a = app.lock();
    let (file, draft) = a.importing.as_ref().ok_or("no import open")?;
    let path = importing::write(file, draft, &a.cfg, None).map_err(err)?;
    a.importing = None;
    Ok(path.display().to_string())
}

pub fn import_volume(app: &Shared) -> Res<Vec<importing::PlayLine>> {
    let a = app.lock();
    let (_, draft) = a.importing.as_ref().ok_or("no import open")?;
    Ok(importing::volume(draft))
}

/// The chosen plays of the volume written; the import stays open for the
/// list of what became of them.
pub fn import_write_all(
    app: &Shared,
    picked: Vec<usize>,
    book: Option<importing::Book>,
) -> Res<Vec<importing::Written>> {
    let a = app.lock();
    let (file, draft) = a.importing.as_ref().ok_or("no import open")?;
    Ok(importing::write_all(
        file,
        draft,
        &picked,
        book.as_ref(),
        &a.cfg,
    ))
}

/// The book as one PDF, a cover and contents before its plays: where it is.
pub fn book_pdf(app: &Shared, path: String) -> Res<String> {
    let setting = app.lock().cfg.lang.clone();
    dactile::book::pdf(std::path::Path::new(&path), &setting)
        .map(|p| p.display().to_string())
        .map_err(err)
}

/// These plays as the parts of a new book, in this order: where it is.
pub fn book_gather(app: &Shared, paths: Vec<String>, title: String) -> Res<String> {
    let a = app.lock();
    let first = paths.first().ok_or("no plays")?;
    let first = std::path::Path::new(first);
    let dir = first.parent().ok_or("no folder")?;
    let author = dactile::library::read(first, a.cfg.wpm).map_or(String::new(), |p| p.author);
    let book = dactile::book::make(dir, &title, &author, "", play::lang_of(&a.cfg)).map_err(err)?;
    for (at, p) in paths.iter().enumerate() {
        dactile::book::join(&book, std::path::Path::new(p), at).map_err(err)?;
    }
    Ok(book.display().to_string())
}

pub fn import_drop(app: &Shared) {
    app.lock().importing = None;
}

pub fn fork_start(
    _app: &Shared,
    path: String,
    draft: Option<String>,
    today: String,
) -> plays::Start {
    plays::fork_start(std::path::Path::new(&path), draft.as_deref(), &today)
}

pub fn fork_file(_app: &Shared, path: String, draft: String) -> String {
    dactile::library::fork_name(std::path::Path::new(&path), &draft)
}

pub fn copy_start(_app: &Shared, title: String) -> plays::Start {
    plays::copy_start(&title)
}

pub fn title_file(_app: &Shared, title: String) -> String {
    dactile::library::file_name(&title)
}

pub fn rename_start(_app: &Shared, path: String) -> plays::Start {
    plays::rename_start(std::path::Path::new(&path))
}

pub fn play_make(
    app: &Shared,
    path: String,
    title: Option<String>,
    draft: Option<String>,
    file: String,
) -> Res<String> {
    let cfg = &mut app.lock().cfg;
    plays::make(
        std::path::Path::new(&path),
        title.as_deref(),
        draft.as_deref(),
        &file,
        cfg,
    )
    .map(|p| p.display().to_string())
}

pub fn play_rename(app: &Shared, path: String, title: String, file: String) -> Res<String> {
    let cfg = &mut app.lock().cfg;
    plays::rename(std::path::Path::new(&path), &title, &file, cfg).map(|p| p.display().to_string())
}

pub fn play_convert(app: &Shared, path: String) -> Res<plays::Converted> {
    plays::convert(std::path::Path::new(&path), &mut app.lock().cfg)
}

pub fn play_keep_old(_app: &Shared, path: String) -> Res<()> {
    plays::keep_old(std::path::Path::new(&path))
}

pub fn play_drafts(app: &Shared, path: String) -> usize {
    plays::drafts(std::path::Path::new(&path), &app.lock().cfg)
}

/// Takes a play to the archive: what names it there.
pub fn play_archive(app: &Shared, path: String) -> Res<String> {
    let at = plays::put_away(std::path::Path::new(&path), &mut app.lock().cfg)?;
    Ok(at.display().to_string())
}

pub fn archive(app: &Shared) -> Vec<plays::Archived> {
    plays::archived(&app.lock().cfg.plays_dir())
}

/// Back from the archive: where the play is.
pub fn archive_back(app: &Shared, path: String) -> Res<String> {
    let play = plays::bring_back(std::path::Path::new(&path), &mut app.lock().cfg)?;
    Ok(play.display().to_string())
}

pub fn archive_erase(_app: &Shared, path: String) -> Res<()> {
    plays::erase(std::path::Path::new(&path))
}

/// The archive, as a desktop from before it asks a site for it: it knows a
/// trash with one way back.
pub fn play_throw(app: &Shared, path: String) -> Res<()> {
    let mut a = app.lock();
    let at = plays::put_away(std::path::Path::new(&path), &mut a.cfg)?;
    a.thrown = Some(at);
    Ok(())
}

pub fn play_restore(app: &Shared) -> Res<String> {
    let mut a = app.lock();
    let at = a.thrown.take().ok_or("nothing thrown away")?;
    let play = plays::bring_back(&at, &mut a.cfg)?;
    Ok(play.display().to_string())
}

/// The open play's own settings.
#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct PlaySettings {
    /// Its pace, if it has one of its own.
    wpm: Option<u32>,
    default_wpm: u32,
    /// The words its spell checker accepts.
    words: Vec<String>,
    /// The play it is a draft of.
    parent: Option<String>,
}

pub fn play_settings(app: &Shared) -> Res<PlaySettings> {
    let default_wpm = app.lock().cfg.wpm;
    let side = sidecar(app)?.1;
    Ok(PlaySettings {
        wpm: side.wpm,
        default_wpm,
        words: side.words,
        parent: side.parent,
    })
}

/// Its pace: none, the default again.
pub fn play_wpm(app: &Shared, wpm: Option<u32>) -> Res<()> {
    let (path, mut side) = sidecar(app)?;
    match wpm {
        Some(wpm) => casting::edit(&mut side, casting::Edit::Wpm { wpm })?,
        None => side.wpm = None,
    }
    side.save(&path).map_err(err)
}

/// A word out of the play's dictionary.
pub fn play_unlearn(app: &Shared, word: String) -> Res<()> {
    let (path, mut side) = sidecar(app)?;
    side.words.retain(|w| *w != word);
    side.save(&path).map_err(err)?;
    app.lock().known.set_words(&side.words);
    Ok(())
}

/// Where a play's things are. It reads the plays beside it.
pub fn files(_app: &Shared, path: String) -> Res<plays::Files> {
    Ok(plays::files(std::path::Path::new(&path)))
}

/// Where a line of the open play is in its PDF. Runs a program.
pub fn sync_view(app: &Shared, line: usize, column: usize) -> Res<Vec<dactile::synctex::Place>> {
    let path = open_path(app)?;
    dactile::synctex::view(&path, line, column).map_err(err)
}

/// The open play's line behind a point of its PDF, in points from the page's
/// top left.
pub fn sync_edit(app: &Shared, pdf: String, page: usize, x: f32, y: f32) -> Res<usize> {
    let path = open_path(app)?;
    let found = dactile::synctex::edit(std::path::Path::new(&pdf), page, x, y).map_err(err)?;
    // A class file's line is no use to the writer.
    if found.file.file_name() != path.file_name() {
        return Err(dactile::lang::l(
            "PDF'in bu yeri oyunun bir satırından gelmiyor.",
            "This place in the PDF doesn't come from a line of the play.",
        )
        .to_string());
    }
    Ok(found.line)
}

fn open_path(app: &Shared) -> Res<PathBuf> {
    let a = app.lock();
    Ok(a.open.as_ref().ok_or("no play open")?.path.clone())
}

/// The coloured keyboard, in this app's keys and the chosen layout.
pub fn keys_view(_app: &Shared) -> KeysView {
    use dactile::keys::{self, BINDS, Cat, FKEYS, Only};
    let layout = dactile::config::Config::load().map_or("q".to_string(), |c| c.keyboard);
    let [a, b, c] = keys::rows(&layout);
    KeysView {
        rows: vec![
            FKEYS.to_vec(),
            a.to_vec(),
            b.to_vec(),
            c.to_vec(),
            keys::special(Only::Desktop),
        ],
        binds: BINDS
            .iter()
            .filter(|b| b.only.fits(Only::Desktop))
            .map(|b| KeyView {
                cap: b.cap(&layout),
                ctrl: b.ctrl,
                alt: b.alt,
                cat: b.cat.id(),
                combo: b.combo(&layout),
                what: b.what(),
            })
            .collect(),
        cats: Cat::ALL.iter().map(|c| (c.id(), c.name())).collect(),
    }
}

#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct KeysView {
    rows: Vec<Vec<&'static str>>,
    binds: Vec<KeyView>,
    cats: Vec<(&'static str, &'static str)>,
}

#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct KeyView {
    cap: &'static str,
    ctrl: bool,
    alt: bool,
    cat: &'static str,
    combo: String,
    what: &'static str,
}

/// What the commands do, group by group.
pub fn guide_view(_app: &Shared) -> Vec<GuideGroup> {
    use dactile::guide::{ENTRIES, Group};
    Group::ALL
        .iter()
        .map(|g| GuideGroup {
            name: g.name(),
            entries: ENTRIES
                .iter()
                .filter(|e| e.group == *g)
                .map(|e| GuideEntry {
                    name: e.name,
                    what: e.what(),
                    example: e.example,
                })
                .collect(),
        })
        .collect()
}

#[derive(serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct GuideGroup {
    name: &'static str,
    entries: Vec<GuideEntry>,
}

#[derive(serde::Serialize, ts_rs::TS)]
pub struct GuideEntry {
    name: &'static str,
    what: &'static str,
    example: &'static str,
}

/// A command's answer as JSON, whether it can fail or not.
struct Answer<T>(T);

trait Fallible {
    fn json(&self) -> Res<serde_json::Value>;
}

impl<T: serde::Serialize> Fallible for Answer<Res<T>> {
    fn json(&self) -> Res<serde_json::Value> {
        match &self.0 {
            Ok(v) => serde_json::to_value(v).map_err(|e| e.to_string()),
            Err(e) => Err(e.clone()),
        }
    }
}

trait Plain {
    fn json(&self) -> Res<serde_json::Value>;
}

impl<T: serde::Serialize> Plain for &Answer<T> {
    fn json(&self) -> Res<serde_json::Value> {
        serde_json::to_value(&self.0).map_err(|e| e.to_string())
    }
}

/// One command's arm: its arguments out of the JSON object, its answer in.
macro_rules! run {
    ($app:ident, $args:ident, $name:ident ( $($arg:ident : $ty:ty),* )) => {{
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Args { $($arg: $ty,)* }
        let Args { $($arg,)* } = serde_json::from_value($args)
            .map_err(|e| format!("{}: {e}", stringify!($name)))?;
        (&Answer($name($app, $($arg),*))).json()
    }};
}

macro_rules! commands {
    (
        text { $( $t:ident ( $($targ:ident : $tty:ty),* ); )* }
        rest { $( $name:ident ( $($arg:ident : $ty:ty),* ); )* }
    ) => {
        /// The commands that read nothing but their arguments: no open play,
        /// no file, no settings. The browser runs these itself (`web-wasm`),
        /// with no server to wait for as the writer types.
        pub const TEXT_ONLY: &[&str] = &[$(stringify!($t)),*];

        /// The names `dispatch` answers to.
        pub const NAMES: &[&str] = &[$(stringify!($t),)* $(stringify!($name)),*];

        /// Runs a text-only command. It names no other command, so a program
        /// built with this alone carries none of the rest.
        pub fn dispatch_text(app: &Ctx, name: &str, args: serde_json::Value) -> Res<serde_json::Value> {
            match name {
                $(stringify!($t) => run!(app, args, $t($($targ: $tty),*)),)*
                _ => Err(format!("no text command {name}")),
            }
        }

        /// Runs the command `name` with its arguments, a JSON object.
        pub fn dispatch(app: &Ctx, name: &str, args: serde_json::Value) -> Res<serde_json::Value> {
            match name {
                $(stringify!($name) => run!(app, args, $name($($arg: $ty),*)),)*
                _ if TEXT_ONLY.contains(&name) => dispatch_text(app, name, args),
                _ => Err(format!("no command {name}")),
            }
        }
    };
}

// Every command, as the window names it: its arguments come as one JSON
// object in the window's camelCase, its answer goes back as JSON.
commands! {
    text {
        view(text: String);
        page(text: String);
        board(text: String);
        relocate(text: String, card: usize, to: usize);
        complete(text: String, at: usize, query: String, hash: bool);
        verbs(text: String);
        cast(text: String, by_lines: bool);
        suggest_alias(text: String, name: String);
        character_add(text: String, form: people::Form, at: Option<usize>);
        renames(text: String, old: String, new: String);
        character_remove(text: String, alias: String);
        character_merge(text: String, from: String, into: String);
        cast_others(text: String);
        cast_others_set(text: String, words: String);
        character_shift(text: String, alias: String, up: bool);
        cover_read(text: String);
        cover_write(text: String, form: cover::CoverForm);
        scene_align_next(text: String);
        title_file(title: String);
        guide_view();
    }
    rest {
        home();
        play_imported(path: String, on: bool);
        settings();
        set_setting(key: String, value: serde_json::Value);
        preview(path: String);
        left_off(path: String, at: Option<usize>);
        create(template: usize, title: String, details: std::collections::BTreeMap<String, String>, folder: Option<String>);
        example();
        rehearsal();
        open(path: String);
        close();
        leave();
        save(text: String, force: bool);
        clash_choose(text: String, clash: Clash, words: String);
        follow_title();
        begin(folder: Option<String>);
        save_template(text: String, name: String);
        build();
        notes_list(text: String);
        note_add(text: String, at: usize, author: String, body: String);
        note_set(text: String, id: Option<String>, i: Option<usize>, state: String);
        note_set_many(text: String, ids: Vec<String>, state: String);
        note_reply(text: String, id: Option<String>, i: Option<usize>, author: String, reply: String);
        notes_paste(reply: String, author: String);
        note_fix(text: String, id: Option<String>, i: Option<usize>);
        note_fix_many(text: String, which: Vec<usize>, ids: Option<Vec<String>>);
        note_authors();
        misspelt(text: String, from: usize, to: usize);
        suggest(word: String);
        learn(word: String);
        character_edit(text: String, old: String, form: people::Form);
        summaries(text: String);
        summary_here(text: String, at: usize);
        summary_set(text: String, at: usize, summary: String);
        scene_parts(text: String);
        play_cover(text: String);
        play_cover_set(text: String, form: cover::CoverForm);
        scene_color(text: String, at: usize, color: String);
        corkboard(text: String);
        corkboard_edit(text: String, edit: corkboard::Edit);
        scene_split(text: String, at: usize);
        docx_export(path: String, text: String);
        notes_pdf(text: String);
        notes_docx(text: String);
        scene_join(text: String, at: usize);
        casting_roles(text: String);
        casting_person(text: String, alias: String);
        casting_edit(edit: casting::Edit);
        casting_csv(text: String);
        casting_pdf(text: String);
        casting_copies(text: String, kind: casting::Kind);
        memo(text: String, role: String, at: usize);
        import_sample(printed: bool);
        import_stop();
        import_edit(edit: importing::Edit);
        import_doc();
        import_write();
        import_volume();
        import_write_all(picked: Vec<usize>, book: Option<importing::Book>);
        book_pdf(path: String);
        book_gather(paths: Vec<String>, title: String);
        import_drop();
        fork_start(path: String, draft: Option<String>, today: String);
        fork_file(path: String, draft: String);
        copy_start(title: String);
        rename_start(path: String);
        play_make(path: String, title: Option<String>, draft: Option<String>, file: String);
        play_rename(path: String, title: String, file: String);
        play_convert(path: String);
        play_keep_old(path: String);
        play_drafts(path: String);
        play_archive(path: String);
        archive();
        archive_back(path: String);
        archive_erase(path: String);
        play_throw(path: String);
        play_restore();
        play_settings();
        play_wpm(wpm: Option<u32>);
        play_unlearn(word: String);
        files(path: String);
        sync_view(line: usize, column: usize);
        sync_edit(pdf: String, page: usize, x: f32, y: f32);
        keys_view();
    }
}
