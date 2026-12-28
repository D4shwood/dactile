//! What an agent may do with the plays.

use anyhow::{Context, Result, bail, ensure};
use dactile::cast::lower_tr;
use dactile::config::Config;
use dactile::dakt::{self, disk};
use dactile::file::{self, LockState};
use dactile::library::{self, Play};
use dactile::notes::{Index, Note, Notes, State};
use dactile::{build, lang};
use serde_json::{Value, json};
use std::fmt::Write;
use std::path::Path;

/// The tools, those that write only when they may.
pub fn list(writes: bool) -> Vec<Value> {
    let play = json!({ "type": "string", "description": "The play's title or its file name (kar-masali)" });
    let tool = |name: &str, says: &str, reads: bool, props: Value, needs: &[&str]| {
        json!({
            "name": name,
            "description": says,
            "inputSchema": { "type": "object", "properties": props, "required": needs },
            "annotations": { "readOnlyHint": reads, "destructiveHint": name == "edit_play", "openWorldHint": false },
        })
    };
    let mut all = vec![
        tool(
            "list_plays",
            "The plays: title, file name, author, acts, scenes, words, minutes, when last written. Newest first.",
            true,
            json!({}),
            &[],
        ),
        tool(
            "read_play",
            "A play's text with line numbers, as it reads on the page: `# act`, `## scene`, `NAME: speech`, `(direction)`. With source: true, the file's own text, which edit_play changes (TeX in a .tex play).",
            true,
            json!({
                "play": play,
                "source": { "type": "boolean", "description": "The file's own text instead" },
                "from": { "type": "integer", "description": "First line, from 1" },
                "to": { "type": "integer", "description": "Last line" },
            }),
            &["play"],
        ),
        tool(
            "list_notes",
            "The notes on a play, with what each is about, whether it is done, and its replies.",
            true,
            json!({ "play": play }),
            &["play"],
        ),
    ];
    if writes {
        all.extend([
            tool(
                "add_note",
                "Leaves a note on a play, beside the words it is about; it isn't printed. Works while the play is open in Dactile.",
                false,
                json!({
                    "play": play,
                    "about": { "type": "string", "description": "A few words exactly as they are in the play; leave out for a note on the whole play" },
                    "note": { "type": "string" },
                    "author": { "type": "string", "description": "Who the note is from; Claude if left out" },
                }),
                &["play", "note"],
            ),
            tool(
                "edit_play",
                "Replaces words of a play's own text (read_play with source: true). `old` has to be there once. The version before is kept in Dactile's history. Refused while the play is open in Dactile.",
                false,
                json!({ "play": play, "old": { "type": "string" }, "new": { "type": "string" } }),
                &["play", "old", "new"],
            ),
            tool(
                "create_play",
                "A new play in a folder of its own, from plain text: the title on the first line, `Yazan: name`, `Kişiler:` with a name on each line (`ADA — who she is`), `# act`, `## Place — Time`, `(direction)`, `ADA: speech` with an empty line after it. Only names in the cast list speak. Writes over nothing.",
                false,
                json!({ "text": { "type": "string" } }),
                &["text"],
            ),
            tool(
                "make_pdf",
                "Sets the play as a PDF beside it, and says where. Takes some seconds.",
                false,
                json!({ "play": play }),
                &["play"],
            ),
        ]);
    }
    all
}

pub fn call(name: &str, args: &Value, writes: bool) -> Result<String> {
    let said = |key: &str| args[key].as_str().map(str::trim).filter(|s| !s.is_empty());
    let need = |key: &str| said(key).with_context(|| format!("`{key}` is missing"));
    ensure!(
        writes || matches!(name, "list_plays" | "read_play" | "list_notes"),
        "this Dactile only reads (--read-only)"
    );
    let cfg = Config::read();
    let play = || find(&cfg, need("play")?);
    match name {
        "list_plays" => Ok(plays(&cfg)),
        "read_play" => {
            let source = args["source"].as_bool().unwrap_or(false);
            let line = |key: &str| args[key].as_u64().map(|n| n as usize);
            read(&play()?.path, source, line("from"), line("to"))
        }
        "list_notes" => notes(&play()?.path),
        "add_note" => {
            let author = said("author").unwrap_or("Claude");
            add_note(&play()?.path, said("about"), need("note")?, author)
        }
        "edit_play" => {
            // Not trimmed: spaces and line ends are part of what is changed.
            let text = |key: &str| {
                args[key]
                    .as_str()
                    .with_context(|| format!("`{key}` is missing"))
            };
            edit(&play()?.path, text("old")?, text("new")?)
        }
        "create_play" => create(&cfg, need("text")?),
        "make_pdf" => pdf(&play()?.path),
        _ => bail!("no such tool: {name}"),
    }
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The play by that name, among those Dactile lists: a path out of them is
/// no name.
fn find(cfg: &Config, name: &str) -> Result<Play> {
    let same = |s: &str| lower_tr(s) == lower_tr(name);
    let file = |p: &Play| {
        p.path
            .file_name()
            .is_some_and(|f| same(&f.to_string_lossy()))
    };
    let all = library::list(cfg);
    for by in [
        &file as &dyn Fn(&Play) -> bool,
        &|p| same(&stem(&p.path)),
        &|p| same(&p.title),
        &|p| p.path.display().to_string() == name,
    ] {
        let mut found: Vec<&Play> = all.iter().filter(|p| by(p)).collect();
        match found.len() {
            0 => {}
            1 => return Ok(found.remove(0).clone()),
            _ => {
                let paths: Vec<String> =
                    found.iter().map(|p| p.path.display().to_string()).collect();
                bail!(
                    "more than one play is called {name}; name it by its path:\n{}",
                    paths.join("\n")
                );
            }
        }
    }
    bail!("no play is called {name}; list_plays has them")
}

fn plays(cfg: &Config) -> String {
    let mut all = library::list(cfg);
    all.sort_by_key(|p| std::cmp::Reverse(p.modified));
    if all.is_empty() {
        return "No plays yet.".into();
    }
    let mut out = String::new();
    for p in all {
        let file = p.path.file_name().unwrap_or_default().to_string_lossy();
        let ago = p
            .modified
            .and_then(|m| m.elapsed().ok())
            .map_or(0, |t| t.as_secs() / 3600);
        let _ = write!(
            out,
            "{} [{file}] — {}; {} acts, {} scenes, {} characters, {} words, about {} min; written {}",
            p.title,
            if p.author.is_empty() {
                "no author"
            } else {
                &p.author
            },
            p.acts,
            p.scenes,
            p.characters,
            p.words,
            p.secs.div_ceil(60),
            if ago < 48 {
                format!("{ago} hours ago")
            } else {
                format!("{} days ago", ago / 24)
            },
        );
        if let Some(d) = &p.draft {
            let _ = write!(out, "; draft {d}");
        }
        out.push('\n');
    }
    out
}

/// The play as it reads on the page, and which line of the file each line of
/// it is (both from 1); none when they are the same.
fn page(path: &Path, text: &str) -> (String, Option<Vec<(usize, usize)>>) {
    if disk::is(path) {
        return (text.to_string(), None);
    }
    let made = dakt::from_tex(text);
    let lines = made.lines.iter().map(|(tex, at)| (at + 1, *tex)).collect();
    (made.text, Some(lines))
}

fn read(path: &Path, source: bool, from: Option<usize>, to: Option<usize>) -> Result<String> {
    let text = file::read(path)?;
    let shown = if source { text } else { page(path, &text).0 };
    let all = shown.lines().count();
    let (from, to) = (from.unwrap_or(1).max(1), to.unwrap_or(all).min(all));
    let mut out = format!(
        "{} ({}), lines {from}-{to} of {all}\n",
        path.file_name().unwrap_or_default().to_string_lossy(),
        if source {
            "the file's own text"
        } else {
            "as it reads"
        },
    );
    for (i, line) in shown.lines().enumerate().take(to).skip(from - 1) {
        let _ = writeln!(out, "{:>5}  {line}", i + 1);
    }
    Ok(out)
}

fn notes(path: &Path) -> Result<String> {
    let notes = Notes::load(path)?;
    let text = file::read(path)?;
    let index = Index::new(&text);
    let (_, lines) = page(path, &text);
    let mut out = String::new();
    for n in notes.list.iter().filter(|n| !n.archived) {
        let state = match n.state {
            State::Open => "open",
            State::Done => "done",
            State::Hidden => "hidden",
        };
        // Said in the page's lines, as read_play counts them.
        let at = index.anchor(n).map(|a| match &lines {
            None => a.line,
            Some(l) => l.iter().rfind(|(_, tex)| *tex <= a.line).map_or(1, |l| l.0),
        });
        let place = at.map_or("the whole play".into(), |l| format!("line {l}"));
        let _ = writeln!(
            out,
            "[{state}] {place}, {}: {}",
            n.author,
            n.text.replace('\n', "\n    ")
        );
        for r in &n.replies {
            let _ = writeln!(
                out,
                "    ↳ {}: {}",
                r.author,
                r.text.replace('\n', "\n      ")
            );
        }
    }
    Ok(if out.is_empty() {
        "No notes.".into()
    } else {
        out
    })
}

fn add_note(path: &Path, about: Option<&str>, says: &str, author: &str) -> Result<String> {
    let mut note = Note {
        author: author.replace(['\n', ':'], " "),
        text: says.to_string(),
        ..Note::default()
    };
    if let Some(words) = about {
        let words = words.replace(['“', '”', '"'], "").replace('\n', " ");
        let quoted = Note {
            text: format!("“{words}”"),
            ..Note::default()
        };
        let text = file::read(path)?;
        let at = Index::new(&text)
            .anchor(&quoted)
            .filter(|a| a.quoted)
            .with_context(|| format!("“{words}” isn't in the play; quote a few words exactly as they stand in one speech"))?;
        note.line = Some(at.line);
        note.text = format!("“{words}” — {says}");
    }
    Notes::change(path, |n| {
        n.list.push(note);
        Ok(())
    })?;
    Ok("The note is on the play.".into())
}

fn edit(path: &Path, old: &str, new: &str) -> Result<String> {
    ensure!(!old.is_empty() && old != new, "nothing to change");
    // Held while it is written: Dactile doesn't open it to write meanwhile.
    let _ours = match file::lock(path)? {
        LockState::Ours(l) => l,
        LockState::Taken(_) => {
            bail!("the play is open in Dactile: close it there first, or leave a note")
        }
    };
    let text = file::read(path)?;
    let at = match text.matches(old).count() {
        1 => text.find(old).unwrap_or(0),
        0 => bail!("`old` isn't in the file's own text; read it with source: true"),
        n => bail!("`old` is there {n} times; quote more around it"),
    };
    let after = text.replacen(old, new, 1);
    let history = file::history_dir(path);
    file::snapshot(&history, &text, true)
        .context("the version before couldn't be kept; nothing was changed")?;
    file::write_play(path, &after)?;
    file::snapshot(&history, &after, true)?;
    let line = text[..at].matches('\n').count() + 1;
    Ok(format!(
        "Changed at line {line}; the version before is in the play's history."
    ))
}

fn create(cfg: &Config, text: &str) -> Result<String> {
    lang::set(lang::of_text(text));
    let play = dakt::read(text);
    let title = play.field(text, "title").unwrap_or_default();
    let title = dakt::plain(title.lines().next().unwrap_or_default());
    ensure!(
        !title.is_empty(),
        "the first line has to be the play's title"
    );
    // The Dactile people have opens .tex.
    let tex = dakt::to_tex(&format!("{}\n", text.trim_end()), &dakt::Look::default()).text;
    let path = library::new_home(&cfg.plays_dir(), &library::file_name(&title))?;
    file::write_play(&path, &tex)?;
    Ok(format!("Written: {} ({})", title, path.display()))
}

fn pdf(path: &Path) -> Result<String> {
    ensure!(
        !disk::is(path),
        "a .dakt play's PDF is made in Dactile, with F5"
    );
    let made = build::build(path).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(format!(
        "{}, {} pages",
        made.pdf.display(),
        made.pages.unwrap_or(0)
    ))
}
