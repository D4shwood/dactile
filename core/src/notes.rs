//! Notes on a play from anyone (a reader, a workshop, an AI): kept beside it
//! in `oyun.notlar.md`, a Markdown task list that reads as well in any
//! editor (Obsidian too) as in Dactile:
//!
//! ```text
//! ## Spelling
//!
//! - [ ] 139 · **Claude** · “Gaztesi” → Gazetesi
//!   - **Deniz**: done in the second act too
//! - [x] 20 · **Workshop** · “loş bir bir ışığın”: “bir” twice
//! ```
//!
//! `[ ]` open, `[x]` done, `[-]` hidden; under `## Arşiv: …` archived. The
//! number is a line of the play; the note finds its place again by what it
//! quotes, the number only says where to look first.

use crate::dakt::disk;
use crate::tex::Edit;
use anyhow::{Context, Result};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// A quote this many lines from its note's number is still its place.
const NEAR: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Open,
    Done,
    Hidden,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reply {
    pub author: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Note {
    /// Its name for good (`n7k2qa`), written at the end of its line as
    /// `^n7k2qa`, which Obsidian reads as a block id and hides. A note with
    /// none is given one from what it says, so the same note read twice has
    /// the same one.
    pub id: String,
    pub state: State,
    pub archived: bool,
    /// The play's line it is about (from 1), as last seen.
    pub line: Option<usize>,
    pub author: String,
    pub text: String,
    pub replies: Vec<Reply>,
    /// The heading it came under ("Spelling"), or none.
    pub group: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notes {
    pub list: Vec<Note>,
    /// Lines of the file that read as no note, heading or reply: while there
    /// are any, the file is not written over, so nothing in it is lost.
    pub unread: Vec<String>,
}

/// `oyun.tex` → `oyun.notlar.md`; a `.dakt` play holds its own.
pub fn path_for(play: &Path) -> PathBuf {
    if disk::is(play) {
        return play.to_path_buf();
    }
    let stem = play
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    play.with_file_name(format!("{stem}.notlar.md"))
}

impl Notes {
    /// The play's notes, or none.
    pub fn load(play: &Path) -> Result<Notes> {
        if disk::is(play) {
            return Ok(disk::load(play)?.notes);
        }
        let path = path_for(play);
        match std::fs::read_to_string(&path) {
            Ok(t) => Ok(Notes::parse(&t)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Notes::default()),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        }
    }

    /// Writes them, or removes the file when there are none. A file with
    /// lines that didn't read stays as it is.
    pub fn save(&self, play: &Path) -> Result<()> {
        let path = path_for(play);
        if let Some(first) = self.unread.first() {
            anyhow::bail!(
                "{}",
                crate::lang::f(
                    "{} dosyasında okunamayan {} satır var (ilki: “{}”); dosyaya dokunulmadı. Satırları “- [ ] 120 · **Ad** · not” biçimine getirin.",
                    "{} has {} lines that don't read (the first: “{}”); the file is left as it is. Write them as “- [ ] 120 · **Name** · note”.",
                    &[
                        &path.file_name().unwrap_or_default().to_string_lossy(),
                        &self.unread.len(),
                        &first.chars().take(60).collect::<String>(),
                    ],
                )
            );
        }
        if disk::is(play) {
            return disk::change(play, |p| {
                p.notes = self.clone();
                Ok(())
            });
        }
        if self.list.is_empty() {
            if path.exists() {
                std::fs::remove_file(&path)?;
            }
            return Ok(());
        }
        let name = play
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        crate::file::write_atomic(&path, &self.to_markdown(&name))
    }

    pub fn parse(text: &str) -> Notes {
        let mut list: Vec<Note> = Vec::new();
        let mut group = String::new();
        let mut archived = false;
        // Whether the last thing read was a note or a reply, for the lines
        // that go on from it.
        let mut in_reply = false;
        let mut started = false;
        let mut unread = Vec::new();
        for raw in text.lines() {
            let line = raw.trim_end();
            if let Some(h) = line.strip_prefix("## ") {
                let h = h.trim();
                let (arch, rest) = archive_heading(h);
                archived = arch;
                group = rest.to_string();
                started = true;
                continue;
            }
            if line.starts_with("# ") || line.trim_start().starts_with("<!--") {
                continue;
            }
            let indent = line.len() - line.trim_start().len();
            let body = line.trim_start();
            if body.is_empty() {
                continue;
            }
            if indent == 0
                && let Some(rest) = body.strip_prefix("- ").or_else(|| body.strip_prefix("* "))
            {
                let (state, rest) = checkbox(rest);
                let (line_no, rest) = number(rest);
                let (author, rest) = author(rest);
                list.push(Note {
                    id: String::new(),
                    state,
                    archived,
                    line: line_no,
                    author,
                    text: rest.trim().to_string(),
                    replies: Vec::new(),
                    group: group.clone(),
                });
                in_reply = false;
                started = true;
                continue;
            }
            let Some(note) = list.last_mut().filter(|_| started && indent > 0) else {
                unread.push(line.to_string());
                continue;
            };
            if let Some(rest) = body.strip_prefix("- ").or_else(|| body.strip_prefix("* ")) {
                let (author, rest) = author(rest);
                note.replies.push(Reply {
                    author,
                    text: rest.trim().to_string(),
                });
                in_reply = true;
            } else {
                let to = if in_reply {
                    note.replies.last_mut().map(|r| &mut r.text)
                } else {
                    Some(&mut note.text)
                };
                if let Some(t) = to {
                    if !t.is_empty() {
                        t.push(' ');
                    }
                    t.push_str(body);
                }
            }
        }
        for n in &mut list {
            n.id = take_id(&mut n.text);
        }
        let mut notes = Notes { list, unread };
        notes.name_all();
        notes
    }

    /// Gives every note without an id one, from what it says; two that
    /// say the same get different ones.
    pub fn name_all(&mut self) {
        let mut taken: Vec<String> = self.list.iter().map(|n| n.id.clone()).collect();
        for i in 0..self.list.len() {
            if !self.list[i].id.is_empty() {
                continue;
            }
            let n = &self.list[i];
            let mut seed = format!("{}\0{}", n.author, one_line(&n.text));
            let id = loop {
                let id = short_hash(&seed);
                if !taken.contains(&id) {
                    break id;
                }
                seed.push('+');
            };
            taken.push(id.clone());
            self.list[i].id = id;
        }
    }

    /// Where the note of this id is.
    pub fn find(&self, id: &str) -> Option<usize> {
        self.list.iter().position(|n| n.id == id)
    }

    /// Notes from elsewhere (a file loaded, a reply pasted) taken in: one
    /// that is here already (by its id, or by who said what) only brings
    /// the replies it has that this one hasn't.
    pub fn merge(&mut self, new: Vec<Note>) -> Merged {
        let mut m = Merged::default();
        for n in new {
            let here = (!n.id.is_empty())
                .then(|| self.find(&n.id))
                .flatten()
                .or_else(|| {
                    self.list.iter().position(|h| {
                        h.author == n.author
                            && one_line(&h.text) == one_line(&n.text)
                            && (h.line.is_none() || n.line.is_none() || h.line == n.line)
                    })
                });
            match here {
                Some(i) => {
                    m.same += 1;
                    let h = &mut self.list[i];
                    for r in n.replies {
                        if !h.replies.contains(&r) {
                            h.replies.push(r);
                            m.replies += 1;
                        }
                    }
                }
                None => {
                    // Its id stays only if no other note has it.
                    let mut n = n;
                    if self.find(&n.id).is_some() {
                        n.id.clear();
                    }
                    m.added += 1;
                    self.list.push(n);
                }
            }
            self.name_all();
        }
        m
    }

    /// Reads the play's notes, changes them and writes them, with no one
    /// else (another person's server on a site) doing so in between.
    pub fn change<T>(play: &Path, f: impl FnOnce(&mut Notes) -> Result<T>) -> Result<(Notes, T)> {
        let _held = Held::take(&path_for(play))?;
        let mut notes = Notes::load(play)?;
        let out = f(&mut notes)?;
        notes.save(play)?;
        Ok((notes, out))
    }

    pub fn to_markdown(&self, play_name: &str) -> String {
        let tr = crate::lang::is_tr();
        let mut out = format!(
            "# {}: {play_name}\n\n<!-- {} -->\n",
            if tr { "Notlar" } else { "Notes" },
            if tr {
                "Dactile: [ ] açık, [x] çözüldü, [-] gizli; satır · **kimden** · not; cevaplar altında girintili."
            } else {
                "Dactile: [ ] open, [x] done, [-] hidden; line · **who** · note; replies indented below."
            }
        );
        let archive = if tr { "Arşiv" } else { "Archive" };
        // Live notes first, by group in the order they came; then the archive.
        for arch in [false, true] {
            let mut groups: Vec<&str> = Vec::new();
            for n in self.list.iter().filter(|n| n.archived == arch) {
                if !groups.contains(&n.group.as_str()) {
                    groups.push(&n.group);
                }
            }
            // Notes without a heading go before any: else they'd read as
            // under the one before them.
            groups.sort_by_key(|g| !g.is_empty());
            for g in groups {
                out.push('\n');
                match (arch, g.is_empty()) {
                    (false, true) => {}
                    (false, false) => out.push_str(&format!("## {g}\n\n")),
                    (true, true) => out.push_str(&format!("## {archive}\n\n")),
                    (true, false) => out.push_str(&format!("## {archive}: {g}\n\n")),
                }
                for n in self
                    .list
                    .iter()
                    .filter(|n| n.archived == arch && n.group == g)
                {
                    out.push_str(&n.to_markdown());
                }
            }
        }
        out
    }

    /// Who wrote notes, in the order they first did: each one's colour.
    pub fn authors(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let names = self
            .list
            .iter()
            .flat_map(|n| std::iter::once(&n.author).chain(n.replies.iter().map(|r| &r.author)));
        for a in names {
            if !a.is_empty() && !out.contains(a) {
                out.push(a.clone());
            }
        }
        out
    }
}

impl Note {
    pub fn to_markdown(&self) -> String {
        let mark = match self.state {
            State::Open => ' ',
            State::Done => 'x',
            State::Hidden => '-',
        };
        let mut s = format!("- [{mark}] ");
        if let Some(l) = self.line {
            s.push_str(&format!("{l} · "));
        }
        if !self.author.is_empty() {
            s.push_str(&format!("**{}** · ", self.author));
        }
        s.push_str(&one_line(&self.text));
        if !self.id.is_empty() {
            s.push_str(&format!(" ^{}", self.id));
        }
        s.push('\n');
        for r in &self.replies {
            if r.author.is_empty() {
                s.push_str(&format!("  - {}\n", one_line(&r.text)));
            } else {
                s.push_str(&format!("  - **{}**: {}\n", r.author, one_line(&r.text)));
            }
        }
        s
    }

    /// What it quotes of the play: “…”, "…", «…».
    pub fn quotes(&self) -> Vec<String> {
        quotes(&self.text)
    }

    /// The corrections it suggests: `“Gaztesi” → Gazetesi`.
    pub fn fixes(&self) -> Vec<Fix> {
        fixes(&self.text)
    }
}

/// What a merge did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Merged {
    pub added: usize,
    pub replies: usize,
    pub same: usize,
}

/// A note's `^id` at its end, taken off it.
fn take_id(text: &mut String) -> String {
    let t = text.trim_end();
    let (before, last) = t.rsplit_once(' ').unwrap_or(("", t));
    let Some(id) = last.strip_prefix('^') else {
        return String::new();
    };
    let good =
        (2..=24).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !good {
        return String::new();
    }
    let id = id.to_string();
    *text = before.trim_end().to_string();
    id
}

/// Six letters and digits from a text (FNV-1a), the same everywhere.
fn short_hash(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    (0..6)
        .map(|_| {
            let c = DIGITS[(h % 36) as usize] as char;
            h /= 36;
            c
        })
        .collect()
}

/// The notes file held for a change: a `.lock` file beside it, made only
/// if there is none. One left by a process that died goes after a while.
pub(crate) struct Held(PathBuf);

impl Held {
    pub(crate) fn take(notes: &Path) -> Result<Held> {
        let mut name = notes.as_os_str().to_owned();
        name.push(".lock");
        let path = PathBuf::from(name);
        for _ in 0..100 {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Ok(Held(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let old = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|d| d.as_secs() >= 10);
                    if old {
                        let _ = std::fs::remove_file(&path);
                    } else {
                        std::thread::sleep(std::time::Duration::from_millis(30));
                    }
                }
                Err(e) => {
                    return Err(e).with_context(|| format!("holding {}", path.display()));
                }
            }
        }
        anyhow::bail!(
            "{}",
            crate::lang::l(
                "Notlar şu an başkası tarafından yazılıyor; biraz sonra yine dene.",
                "Someone else is writing the notes; try again in a moment.",
            )
        )
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `Arşiv: Yazım` → (true, "Yazım"); any other heading is a group.
fn archive_heading(h: &str) -> (bool, &str) {
    for w in ["Arşiv", "Archive", "arşiv", "archive"] {
        if let Some(rest) = h.strip_prefix(w) {
            let rest = rest.trim_start();
            if rest.is_empty() {
                return (true, "");
            }
            if let Some(g) = rest.strip_prefix(':').or_else(|| rest.strip_prefix('—')) {
                return (true, g.trim());
            }
        }
    }
    (false, h)
}

fn checkbox(s: &str) -> (State, &str) {
    let b = s.as_bytes();
    if b.len() >= 3 && b[0] == b'[' && b[2] == b']' {
        let state = match b[1] {
            b'x' | b'X' => State::Done,
            b'-' | b'~' => State::Hidden,
            _ => State::Open,
        };
        return (state, s[3..].trim_start());
    }
    (State::Open, s)
}

/// `139 · rest` → (139, rest).
fn number(s: &str) -> (Option<usize>, &str) {
    let digits = s.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && digits <= 6 {
        let rest = s[digits..].trim_start();
        if let Some(r) = rest.strip_prefix('·') {
            return (s[..digits].parse().ok(), r.trim_start());
        }
    }
    (None, s)
}

/// `**Claude** · rest` or `**Claude**: rest` → ("Claude", rest).
fn author(s: &str) -> (String, &str) {
    if let Some(rest) = s.strip_prefix("**")
        && let Some(end) = rest.find("**")
    {
        let name = rest[..end].trim();
        let after = rest[end + 2..].trim_start();
        if let Some(r) = after.strip_prefix('·').or_else(|| after.strip_prefix(':')) {
            return (name.to_string(), r.trim_start());
        }
    }
    (String::new(), s)
}

// ------------------------------------------------------------- a reply pasted

/// Notes out of a reply pasted from somewhere (an AI's, a reader's mail):
/// `139: …`, `- **20:** …`, `• 68 (gazete metni): …` each a note, by
/// `author`; a short line before a run of them names their group. What is
/// neither is left out.
pub fn from_reply(text: &str, author: &str) -> Vec<Note> {
    // A notes file of Dactile's own (`- [ ] 120 · **Ece** · …`): its notes
    // as they are, each by its own author.
    if ours(text) {
        return Notes::parse(text).list;
    }
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut out: Vec<Note> = Vec::new();
    let mut group = String::new();
    // Whether the line before was a note's, so a line right under it goes on.
    let mut after_item = false;
    for (i, &l) in lines.iter().enumerate() {
        if l.is_empty() {
            after_item = false;
            continue;
        }
        if let Some((line, said)) = item(l) {
            out.push(Note {
                line,
                author: author.to_string(),
                text: said,
                group: group.clone(),
                ..Note::default()
            });
            after_item = true;
            continue;
        }
        let next_is_item = lines[i + 1..]
            .iter()
            .find(|l| !l.is_empty())
            .is_some_and(|l| item(l).is_some());
        if let Some(g) = group_line(l)
            && (next_is_item || l.starts_with('#'))
        {
            group = g;
            after_item = false;
            continue;
        }
        if after_item && let Some(n) = out.last_mut() {
            n.text.push(' ');
            n.text.push_str(&plain_md(l));
        }
    }
    out
}

/// Whether the text is a notes file as Dactile writes them.
fn ours(text: &str) -> bool {
    text.lines().any(|l| {
        let Some(rest) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) else {
            return false;
        };
        let b = rest.as_bytes();
        let boxed = b.len() >= 3 && b[0] == b'[' && b[2] == b']';
        boxed && author(number(rest[3..].trim_start()).1).0.chars().count() > 0
    })
}

/// A note's line in a reply: its line number, if it has one, and what it
/// says. Bullets without a number are notes too.
fn item(l: &str) -> Option<(Option<usize>, String)> {
    let mut s = l;
    let mut bullet = false;
    for b in ["- ", "* ", "• ", "– ", "+ "] {
        if let Some(r) = s.strip_prefix(b) {
            s = r.trim_start();
            bullet = true;
            break;
        }
    }
    // "- [ ] 120 …": a task list's box says nothing here.
    let s = match s.as_bytes() {
        [b'[', _, b']', ..] if bullet => s[3..].trim_start(),
        _ => s,
    };
    let s = s.strip_prefix("**").unwrap_or(s);
    let digits = s.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && digits <= 5 {
        let n: usize = s[..digits].parse().ok()?;
        let mut rest = &s[digits..];
        // 139-141, 139–141, 139, 141: the first is enough.
        loop {
            let t = rest.trim_start_matches(['-', '–', ',', ' ']);
            let more = t.chars().take_while(char::is_ascii_digit).count();
            if more > 0 && t.len() < rest.len() {
                rest = &t[more..];
            } else {
                break;
            }
        }
        let rest = rest.strip_prefix("**").unwrap_or(rest);
        // A note on it in brackets: "103 (gazete metni):".
        let (aside, rest) = match rest.trim_start().strip_prefix('(') {
            Some(r) => match r.find(')') {
                Some(end) => (Some(&r[..end]), &r[end + 1..]),
                None => (None, rest),
            },
            None => (None, rest),
        };
        let rest = rest.strip_prefix("**").unwrap_or(rest);
        let rest = rest.trim_start();
        for sep in [":**", ":", ".", ")", "—", "–", "-", "·"] {
            if let Some(r) = rest.strip_prefix(sep)
                && (sep != "." || r.starts_with(' '))
            {
                let r = r.strip_prefix("**").unwrap_or(r);
                let mut said = plain_md(r.trim());
                if let Some(a) = aside {
                    said = format!("({a}) {said}");
                }
                if said.is_empty() {
                    return None;
                }
                return Some((Some(n), said));
            }
        }
        // "74 “Ben gidiyorum” bir tekrar": a number, then a quote.
        if s[digits..].starts_with(char::is_whitespace) && rest.starts_with(OPEN) {
            return Some((Some(n), plain_md(rest)));
        }
        if bullet {
            return Some((None, plain_md(l.get(2..).unwrap_or("").trim())));
        }
        return None;
    }
    bullet.then(|| (None, plain_md(s.trim())))
}

/// A group's name: `## Spelling`, `**Spelling**`, or a short line on its
/// own.
fn group_line(l: &str) -> Option<String> {
    let t = l.trim_start_matches('#').trim();
    let t = t.trim_matches('*').trim().trim_end_matches(':').trim();
    if t.is_empty() || t.chars().count() > 70 {
        return None;
    }
    // A sentence is not a heading.
    if !l.starts_with('#') && (t.ends_with('.') && !t.ends_with("...")) {
        return None;
    }
    Some(t.to_string())
}

/// `**bold**` and `` `code` `` marks off: the words stay.
fn plain_md(s: &str) -> String {
    s.replace("**", "").replace("__", "")
}

// ------------------------------------------------------------- quotes, fixes

const OPEN: [char; 4] = ['“', '"', '«', '„'];

fn closing(c: char) -> char {
    match c {
        '“' | '„' => '”',
        '«' => '»',
        _ => '"',
    }
}

/// What a note quotes, in order; a quote cut short ("St. Peterb…") without
/// its dots.
pub fn quotes(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(OPEN) {
        let open = rest[i..].chars().next().unwrap_or('"');
        let after = &rest[i + open.len_utf8()..];
        let close = closing(open);
        // A straight quote closes with a straight one; a curly opening may
        // be closed straight by a careless hand.
        let end = after
            .find(close)
            .or_else(|| (open != '"').then(|| after.find('"')).flatten());
        let Some(end) = end else { break };
        let q = after[..end]
            .trim()
            .trim_end_matches('…')
            .trim_end_matches("...")
            .trim();
        if !q.is_empty() && q.chars().count() <= 300 {
            out.push(q.to_string());
        }
        let close_len = after[end..].chars().next().map_or(1, char::len_utf8);
        rest = &after[end + close_len..];
    }
    out
}

/// A correction a note suggests: these words of the play for those.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub from: String,
    pub to: String,
}

/// `“Gaztesi” → Gazetesi`, `"vatan’a" -> vatana;`, `dikeleniyo → dikleniyo`:
/// each arrow with what is before it (a quote, else a word) and after it (a
/// quote, else words up to a stop).
pub fn fixes(text: &str) -> Vec<Fix> {
    let mut out = Vec::new();
    let mut from_at = 0;
    loop {
        let rest = &text[from_at..];
        let found = ["→", "->", "⇒", "=>"]
            .iter()
            .filter_map(|a| rest.find(a).map(|i| (i, a.len())))
            .min();
        let Some((i, alen)) = found else { break };
        let at = from_at + i;
        let before = text[..at].trim_end();
        let after = text[at + alen..].trim_start();
        from_at = at + alen;
        let Some(from) = left_of(before) else {
            continue;
        };
        let Some(to) = right_of(after) else { continue };
        if from != to && !from.is_empty() && !to.is_empty() {
            out.push(Fix { from, to });
        }
    }
    out
}

fn left_of(before: &str) -> Option<String> {
    let last = before.chars().last()?;
    if let Some(open) = OPEN
        .iter()
        .find(|&&o| closing(o) == last || last == '"' && o == '"')
    {
        let inner = &before[..before.len() - last.len_utf8()];
        let start = inner.rfind(*open).or_else(|| inner.rfind(OPEN))?;
        let open_len = inner[start..].chars().next()?.len_utf8();
        let q = inner[start + open_len..].trim();
        return (!q.is_empty()).then(|| q.to_string());
    }
    let w = before
        .rsplit(char::is_whitespace)
        .next()?
        .trim_matches(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’'));
    (!w.is_empty()).then(|| w.to_string())
}

fn right_of(after: &str) -> Option<String> {
    let first = after.chars().next()?;
    if OPEN.contains(&first) {
        let inner = &after[first.len_utf8()..];
        let end = inner.find(closing(first)).or_else(|| inner.find('"'))?;
        let q = inner[..end].trim();
        return (!q.is_empty()).then(|| q.to_string());
    }
    // Bare words, up to a stop: a dot ends them unless it ends a short
    // abbreviation ("St. Petersburg").
    let mut end = after.len();
    for (i, c) in after.char_indices() {
        if matches!(c, ';' | ',' | '(' | ')' | '\n' | ':') {
            end = i;
            break;
        }
        if c == '.' {
            let word = after[..i].rsplit(' ').next().unwrap_or("");
            let next = after[i + 1..].chars().next();
            if next.is_none_or(char::is_whitespace) && word.chars().count() > 3 {
                end = i;
                break;
            }
        }
    }
    let to = after[..end].trim().trim_end_matches('.');
    let words = to.split_whitespace().count();
    (words > 0 && words <= 6).then(|| to.to_string())
}

// ------------------------------------------------------------- the play

/// The play's text made easy to look for quotes in: every run of spaces
/// and line ends one space, ’ an apostrophe, `~` a space; where each folded
/// byte came from.
pub struct Index {
    folded: String,
    starts: Vec<usize>,
    ends: Vec<usize>,
    lines: Vec<usize>,
    len: usize,
    /// It is a play for the class: a correction's `%` is written `\%`.
    tex: bool,
}

fn fold_char(c: char) -> char {
    match c {
        '’' | '‘' | '`' | '´' => '\'',
        '~' => ' ',
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

fn fold(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().map(fold_char) {
        if c == ' ' && (out.is_empty() || out.ends_with(' ')) {
            continue;
        }
        out.push(c);
    }
    out.trim_end().to_string()
}

/// Where a note is in the play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub range: Range<usize>,
    /// Found by what it quotes, not only by its line.
    pub quoted: bool,
    pub line: usize,
}

impl Index {
    pub fn new(text: &str) -> Index {
        let mut folded = String::with_capacity(text.len());
        let mut starts = Vec::with_capacity(text.len());
        let mut ends = Vec::with_capacity(text.len());
        let mut lines = vec![0];
        for (i, c) in text.char_indices() {
            if c == '\n' {
                lines.push(i + 1);
            }
            let f = fold_char(c);
            let end = i + c.len_utf8();
            if f == ' ' && folded.ends_with(' ') {
                // The run of spaces grows.
                if let Some(e) = ends.last_mut() {
                    *e = end;
                }
                continue;
            }
            folded.push(f);
            for _ in 0..f.len_utf8() {
                starts.push(i);
                ends.push(end);
            }
        }
        Index {
            folded,
            starts,
            ends,
            lines,
            len: text.len(),
            tex: !crate::dakt::is_text(text),
        }
    }

    /// The line (from 1) `byte` is on.
    pub fn line_of(&self, byte: usize) -> usize {
        self.lines.partition_point(|&s| s <= byte)
    }

    /// The bytes of line `n` (from 1), without its line end.
    pub fn line_range(&self, n: usize) -> Option<Range<usize>> {
        let start = *self.lines.get(n.checked_sub(1)?)?;
        let end = self.lines.get(n).map_or(self.len, |&e| e - 1);
        Some(start..end.max(start))
    }

    /// Every place `q` is, as byte ranges of the play.
    fn find(&self, q: &str) -> Vec<Range<usize>> {
        let q = fold(q);
        if q.is_empty() {
            return Vec::new();
        }
        self.folded
            .match_indices(&q)
            .map(|(i, m)| self.starts[i]..self.ends[i + m.len() - 1])
            .collect()
    }

    /// The place of `q` nearest line `near`, and how far it is in lines.
    fn nearest(&self, q: &str, near: Option<usize>) -> Option<(Range<usize>, usize)> {
        let all = self.find(q);
        match near {
            None => all.into_iter().next().map(|r| (r, 0)),
            Some(n) => all
                .into_iter()
                .map(|r| {
                    let d = self.line_of(r.start).abs_diff(n);
                    (r, d)
                })
                .min_by_key(|(_, d)| *d),
        }
    }

    /// Where the note is: the first thing it quotes that is near its line,
    /// else the first found anywhere, else its line.
    pub fn anchor(&self, note: &Note) -> Option<Anchor> {
        let mut far: Option<Range<usize>> = None;
        for q in note.quotes() {
            if let Some((r, d)) = self.nearest(&q, note.line) {
                if note.line.is_none() || d <= NEAR {
                    return Some(self.anchor_at(r, true));
                }
                far.get_or_insert(r);
            }
        }
        // A word fixed by an arrow without quotes: "dikeleniyo → dikleniyo".
        for f in note.fixes() {
            if let Some((r, d)) = self.nearest(&f.from, note.line)
                && (note.line.is_none() || d <= NEAR)
            {
                return Some(self.anchor_at(r, true));
            }
        }
        if let Some(r) = far {
            return Some(self.anchor_at(r, true));
        }
        let line = note.line?;
        let r = self.line_range(line.min(self.lines.len()))?;
        Some(Anchor {
            range: r,
            quoted: false,
            line,
        })
    }

    fn anchor_at(&self, range: Range<usize>, quoted: bool) -> Anchor {
        Anchor {
            line: self.line_of(range.start),
            range,
            quoted,
        }
    }

    /// Whether what the note points at seems put right: the words its
    /// arrows replace, else the first thing it quotes, no longer near its
    /// line.
    pub fn gone(&self, note: &Note) -> bool {
        let fixes = note.fixes();
        let near = |q: &str| {
            self.nearest(q, note.line)
                .is_some_and(|(_, d)| note.line.is_none() || d <= NEAR)
        };
        if !fixes.is_empty() {
            return fixes.iter().all(|f| !near(&f.from));
        }
        match note.quotes().first() {
            Some(q) => !near(q),
            None => false,
        }
    }

    /// The edits that make the note's corrections, each where its words are
    /// nearest the note's line. Only the words that differ change:
    /// `“kalbinin tamamen duyduğu işitilir” → “durduğu”` changes one word.
    pub fn fix_edits(&self, note: &Note) -> Vec<Edit> {
        let mut out: Vec<Edit> = Vec::new();
        for f in note.fixes() {
            let from = fold(&f.from);
            let Some((at, _)) = self.nearest(&from, note.line) else {
                continue;
            };
            // The match in folded bytes, to map words back.
            let fi = self.starts.partition_point(|&s| s < at.start);
            let (a, b, to) = narrow(&from, &f.to);
            let range = if b > a {
                self.starts[fi + a]..self.ends[fi + b - 1]
            } else if a > 0 {
                let p = self.ends[fi + a - 1];
                p..p
            } else {
                at.start..at.start
            };
            // A note quoting the source as it is (`\\ic{…}`, a brace) gives
            // its correction as source too: written as it stands. Plain
            // words get TeX's special characters escaped.
            let source = ['\\', '{', '}']
                .iter()
                .any(|c| f.from.contains(*c) || f.to.contains(*c));
            let to = if source || !self.tex {
                to
            } else {
                crate::buffer::escape_pasted(&to, true)
            };
            if !out
                .iter()
                .any(|e| e.range.start < range.end && range.start < e.range.end)
            {
                out.push(Edit::new(range, to));
            }
        }
        out
    }
}

/// Why a note's correction is not made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// It suggests none (no `→`).
    Nothing,
    /// The words to change aren't in the text.
    NotFound,
    /// Made, it would break the play: what would go wrong, and where.
    Breaks { what: String, line: usize },
}

/// The corrections of notes `which`, one after the other, each checked on the
/// text the one before left: the new text, how many went in, and how many
/// were left open because they would break the play or found nothing. A note
/// with no correction is passed over.
pub fn apply_fixes(text: &str, notes: &mut Notes, which: &[usize]) -> (String, usize, usize) {
    let mut text = text.to_string();
    let (mut done, mut left) = (0, 0);
    for &i in which {
        let Some(note) = notes.list.get(i).filter(|n| n.state == State::Open) else {
            continue;
        };
        match checked_fixes(&text, note) {
            Ok(edits) => {
                text = crate::tex::apply(&text, &edits);
                notes.list[i].state = State::Done;
                done += 1;
            }
            Err(Refused::Nothing) => {}
            Err(_) => left += 1,
        }
    }
    (text, done, left)
}

/// The note's corrections, only if the play comes out of them as sound as
/// it went in: no brace left open or astray, no command or character TeX
/// would stop at that wasn't there before, every speech, direction and
/// heading where it was. A correction is words for words; one that would
/// change what TeX reads is refused, never half made.
pub fn checked_fixes(text: &str, note: &Note) -> Result<Vec<Edit>, Refused> {
    if note.fixes().is_empty() {
        return Err(Refused::Nothing);
    }
    let edits = Index::new(text).fix_edits(note);
    if edits.is_empty() {
        return Err(Refused::NotFound);
    }
    let after = crate::tex::apply(text, &edits);
    let shape = || {
        let at = edits.iter().map(|e| e.range.start).min().unwrap_or(0);
        Err(Refused::Breaks {
            what: crate::lang::l(
                "oyunun yapısı değişirdi (bir replik, yönerge ya da başlık)",
                "the play's shape would change (a speech, a direction or a heading)",
            )
            .into(),
            line: text[..at].matches('\n').count() + 1,
        })
    };
    if crate::dakt::is_text(text) {
        let kinds = |t: &str| -> Vec<std::mem::Discriminant<crate::dakt::Kind>> {
            let play = crate::dakt::read(t);
            play.blocks
                .iter()
                .map(|b| std::mem::discriminant(&b.kind))
                .collect()
        };
        return if kinds(text) == kinds(&after) {
            Ok(edits)
        } else {
            shape()
        };
    }
    let sound = |t: &str| {
        let doc = crate::render::Doc::new(t);
        let known = crate::check::known(t, &doc);
        let problems = crate::check::problems(t, &doc, &known);
        let kinds: Vec<std::mem::Discriminant<crate::lex::Kind>> = doc
            .blocks
            .iter()
            .map(|b| std::mem::discriminant(&b.kind))
            .collect();
        (problems, kinds)
    };
    let (before_p, before_k) = sound(text);
    let (after_p, after_k) = sound(&after);
    // A problem of a kind there is more of now than before.
    let count = |ps: &[crate::check::Problem], w: &crate::check::What| {
        ps.iter()
            .filter(|p| std::mem::discriminant(&p.what) == std::mem::discriminant(w))
            .count()
    };
    if let Some(p) = after_p
        .iter()
        .find(|p| count(&after_p, &p.what) > count(&before_p, &p.what))
    {
        return Err(Refused::Breaks {
            what: p.message(),
            line: after[..p.span.start].matches('\n').count() + 1,
        });
    }
    if before_k != after_k {
        return shape();
    }
    Ok(edits)
}

/// The part of `from` (folded) that `to` changes, as folded byte offsets,
/// and what goes there.
fn narrow(from: &str, to: &str) -> (usize, usize, String) {
    let fw: Vec<(usize, &str)> = words(from);
    let tw: Vec<&str> = to.split_whitespace().collect();
    let mut p = 0;
    while p < fw.len() && p < tw.len() && fw[p].1 == tw[p] {
        p += 1;
    }
    let mut s = 0;
    while s < fw.len() - p && s < tw.len() - p && fw[fw.len() - 1 - s].1 == tw[tw.len() - 1 - s] {
        s += 1;
    }
    // One word for a phrase that shares none of it: the word most like it.
    if p == 0 && s == 0 && tw.len() == 1 && fw.len() > 1 {
        let core = |w: &str| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        };
        let want = core(tw[0]);
        let best = fw
            .iter()
            .enumerate()
            .map(|(i, (_, w))| (i, distance(&core(w), &want)))
            .min_by_key(|&(_, d)| d);
        if let Some((i, d)) = best
            && d * 2 <= want.chars().count().max(1)
        {
            let (at, w) = fw[i];
            // The word's letters, its punctuation kept.
            let lead = w.len() - w.trim_start_matches(|c: char| !c.is_alphanumeric()).len();
            let core_len = w.trim_matches(|c: char| !c.is_alphanumeric()).len();
            let word = tw[0].trim_matches(|c: char| !c.is_alphanumeric());
            return (at + lead, at + lead + core_len, word.to_string());
        }
    }
    let mid_to = tw[p..tw.len() - s].join(" ");
    let fe = fw.len() - s;
    if p < fe {
        let start = fw[p].0;
        let end = fw[fe - 1].0 + fw[fe - 1].1.len();
        (start, end, mid_to)
    } else {
        // Only added words: after the last shared one.
        let at = if p > 0 {
            fw[p - 1].0 + fw[p - 1].1.len()
        } else {
            0
        };
        let text = if p > 0 {
            format!(" {mid_to}")
        } else {
            format!("{mid_to} ")
        };
        (at, at, text)
    }
}

/// Each author's colour on paper, in the order they first wrote.
pub const COLORS: [&str; 6] = ["B0444A", "3F7F7A", "B0703A", "4F6AA8", "6B8540", "8A5E98"];

/// Where the notes copy of a play goes: `oyun - notlu.pdf` beside it.
pub fn copy_path(play: &Path) -> PathBuf {
    let stem = play
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let word = if crate::lang::is_tr() {
        "notlu"
    } else {
        "notes"
    };
    play.with_file_name(format!("{stem} - {word}.pdf"))
}

/// A few of a note's words for the margin: up to `max` characters, cut
/// at a word.
fn excerpt(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        return s;
    }
    let cut: String = s.chars().take(max).collect();
    let cut = match cut.rfind(' ') {
        Some(i) if i > max / 2 => &cut[..i],
        _ => cut.as_str(),
    };
    format!("{}…", cut.trim_end_matches([',', ';', ':', '.', ' ']))
}

/// Heights in points, as the class sets the notes copy at 12pt, single
/// spaced (a draft has more room): a line of text; a line of a margin note
/// and the gap between two notes (`\marginparpush`).
const TEXT_LINE: f32 = 14.5;
const NOTE_LINE: f32 = 9.5;
const NOTE_GAP: f32 = 2.0;
/// Characters on a line of the margin, and of a line of dialogue.
const MARGIN_CHARS: usize = 40;
const TEXT_CHARS: usize = 60;
/// At most this much of a note in the margin; the list has the rest.
const MARGIN_MAX: usize = 220;

/// Where the list at the end says a note is.
#[derive(Debug, PartialEq)]
pub(crate) enum Place {
    /// Beside a line of this number, in this scene (its name as the play has
    /// it); `heading` when it was on the scene's heading.
    Line {
        number: Option<usize>,
        scene: Option<String>,
        heading: bool,
    },
    Else(String),
}

/// A note as the copy with notes has it. Its words are as they were written:
/// each of the two that print them puts them its own way.
#[derive(Debug)]
pub(crate) struct Printed<'a> {
    /// Where in the play its number goes, beside a line.
    pub at: Option<usize>,
    pub color: &'static str,
    pub who: &'a str,
    /// What the margin has room for; empty for the number and name alone.
    pub margin: String,
    /// The play's words it is about, put in its colour.
    pub lit: Option<Range<usize>>,
    pub place: Place,
    pub text: &'a str,
    pub replies: Vec<(&'static str, &'a str, &'a str)>,
}

/// The highest line number in the play: a note can name one up to it (R468).
pub(crate) fn last_line(doc: &crate::render::Doc) -> usize {
    let numbers = doc.outline.numbers.iter().flatten();
    numbers.max().copied().unwrap_or(0)
}

/// The play's open notes (and the done ones, with `done`) as they are
/// printed, each beside its line and numbered by where it is. A note on a
/// heading or on text that is no line goes beside the next line; one on the
/// cover only in the list. Where notes crowd, the margin keeps only their
/// numbers and names, so it never runs off the page; the list has every word.
pub(crate) fn printed<'a>(
    text: &str,
    doc: &crate::render::Doc,
    notes: &'a Notes,
    done: bool,
) -> Vec<Printed<'a>> {
    use crate::lex::Kind;
    let ix = Index::new(text);
    let authors = notes.authors();
    let color = |a: &str| {
        let i = authors.iter().position(|x| x == a).unwrap_or(0);
        COLORS[i % COLORS.len()]
    };
    let who = |a: &'a str| if a.is_empty() { "?" } else { a };
    let body = &doc.parts.body;
    // A line's words: where a note can stand.
    let words_of = |b: usize| match &doc.blocks[b].kind {
        Kind::Line { text, .. }
        | Kind::Do { text, .. }
        | Kind::Action { text }
        | Kind::Stage { text, .. } => Some(text.clone()),
        _ => None,
    };
    struct Placed<'a> {
        /// Where in the text its mark goes, beside a line.
        at: Option<usize>,
        /// The block of that line.
        block: Option<usize>,
        /// It was on this scene's heading.
        heading: Option<usize>,
        anchor: Option<Anchor>,
        note: &'a Note,
    }
    let mut taken: Vec<Placed> = notes
        .list
        .iter()
        .filter(|n| !n.archived && (n.state == State::Open || done && n.state == State::Done))
        .map(|n| {
            let anchor = ix.anchor(n);
            let mut p = Placed {
                at: None,
                block: None,
                heading: None,
                anchor: anchor.clone(),
                note: n,
            };
            let Some(a) = anchor.filter(|a| (body.start..body.end).contains(&a.range.start)) else {
                return p;
            };
            let Some(b) = doc.block_at(a.range.start) else {
                return p;
            };
            if let Some(w) = words_of(b) {
                p.at = Some(if w.contains(&a.range.start) {
                    a.range.start
                } else {
                    w.start
                });
                p.block = Some(b);
                return p;
            }
            // A heading, prose, a mark like ????: beside the next line.
            if let Some((k, w)) = (b + 1..doc.body.end).find_map(|k| words_of(k).map(|w| (k, w))) {
                p.at = Some(w.start);
                p.block = Some(k);
                if matches!(doc.blocks[b].kind, Kind::Scene { .. }) {
                    p.heading = doc.scene_of(b);
                }
            }
            p
        })
        .collect();
    // Numbered as they come in the play, those on a heading before the
    // line's own; those not beside a line last.
    taken.sort_by_key(|p| {
        (
            p.at.is_none(),
            p.at,
            p.heading.is_none(),
            p.anchor.as_ref().map(|a| a.range.start),
        )
    });
    let scene_name = |s: usize| {
        let s = &doc.outline.scenes[s];
        if s.place.trim().is_empty() {
            s.title()
        } else {
            s.place.trim().to_string()
        }
    };
    // How tall the text is from one line with notes to the next, in lines:
    // the margin has that much room for the notes beside the first.
    let tall = |b: usize| -> f32 {
        let chars = |r: &Range<usize>| text[r.clone()].chars().count();
        match &doc.blocks[b].kind {
            Kind::Scene { .. } => 3.0,
            Kind::Act { .. } | Kind::Section { .. } => 4.0,
            Kind::Blank | Kind::Comment => 0.0,
            _ => {
                let r = words_of(b).unwrap_or_else(|| doc.blocks[b].span.clone());
                chars(&r).div_ceil(TEXT_CHARS).max(1) as f32 + 0.3
            }
        }
    };
    let blocks: Vec<Option<usize>> = taken.iter().map(|p| p.at.and(p.block)).collect();
    // For each note beside a line: how many characters of it the margin
    // shows. Every note gets its number and name; the first on a line gets
    // the room left, if a line of it fits.
    let shown: Vec<usize> = (0..taken.len())
        .map(|i| {
            let Some(b) = blocks[i] else { return 0 };
            if i > 0 && blocks[i - 1] == Some(b) {
                return 0;
            }
            let here = blocks.iter().filter(|x| **x == Some(b)).count();
            let next = blocks[i + 1..].iter().flatten().find(|x| **x != b).copied();
            let to = next.unwrap_or(doc.body.end).min(doc.body.end);
            let room = (b..to).map(&tall).sum::<f32>() * TEXT_LINE;
            // Each note's number and name, and the gap after it.
            let left = room - here as f32 * (NOTE_LINE + NOTE_GAP);
            let lines = (left / NOTE_LINE).max(0.0).floor() as usize;
            (lines * MARGIN_CHARS).min(MARGIN_MAX)
        })
        .collect();
    let mut lit: Vec<Range<usize>> = Vec::new();
    let mut out = Vec::new();
    for (k, p) in taken.iter().enumerate() {
        let n = p.note;
        let mut its = None;
        if let Some(at) = p.at {
            // The words themselves in its colour, when that is safe: on one
            // line, nothing TeX would read inside, not inside another's.
            if let Some(a) = p
                .anchor
                .as_ref()
                .filter(|a| a.quoted && a.range.start == at)
            {
                let words = &text[a.range.clone()];
                let plain =
                    !words.contains(['\n', '{', '}', '%', '\\', '#', '$', '&', '^', '_', '~']);
                let free = !lit
                    .iter()
                    .any(|r| r.start < a.range.end && a.range.start < r.end);
                if plain && free {
                    lit.push(a.range.clone());
                    its = Some(a.range.clone());
                }
            }
        }
        let place = match (p.at, p.block) {
            (Some(_), Some(b)) => Place::Line {
                number: doc.outline.numbers[b - doc.body.start],
                scene: p.heading.or(doc.scene_of(b)).map(scene_name),
                heading: p.heading.is_some(),
            },
            _ => Place::Else(match (p.anchor.as_ref(), n.line) {
                (Some(a), _) if a.range.start < body.start => {
                    crate::lang::l("Kapak", "Cover").to_string()
                }
                (Some(a), _) => crate::lang::f("kaynakta {}. satır", "source line {}", &[&a.line]),
                (None, Some(l)) => crate::lang::f(
                    "yeri bulunamadı (kaynakta {}. satırdı)",
                    "its place is gone (it was source line {})",
                    &[&l],
                ),
                (None, None) => String::new(),
            }),
        };
        out.push(Printed {
            at: p.at,
            color: color(&n.author),
            who: who(&n.author),
            margin: if p.at.is_some() && shown[k] >= MARGIN_CHARS {
                excerpt(&n.text, shown[k])
            } else {
                String::new()
            },
            lit: its,
            place,
            text: &n.text,
            replies: n
                .replies
                .iter()
                .map(|r| (color(&r.author), who(&r.author), r.text.as_str()))
                .collect(),
        });
    }
    out
}

/// The play with its notes (`printed`) in the margin; at the end all of them
/// with their replies, each with its line's number, scene and page as the PDF
/// has them.
pub fn copy_tex(text: &str, doc: &crate::render::Doc, notes: &Notes, done: bool) -> String {
    use crate::casting::tex_text;
    let taken = printed(text, doc, notes, done);
    let last = last_line(doc);
    let mut wanted = std::collections::BTreeSet::new();
    // R468 in a note's words: that printed line, with its page in the list.
    let mut refs = |s: &str| -> String {
        let page = crate::lang::l("s.", "p.");
        line_refs(s, last)
            .into_iter()
            .map(|(part, line)| match line {
                Some(n) => {
                    wanted.insert(n);
                    format!("{}~({page}~\\pageref{{tiyatroline:{n}}})", tex_text(part))
                }
                None => tex_text(part),
            })
            .collect()
    };
    let mut edits: Vec<Edit> = Vec::new();
    let mut list = String::new();
    for (k, p) in taken.iter().enumerate() {
        let (num, c, who) = (k + 1, p.color, tex_text(p.who));
        if let Some(at) = p.at {
            let margin = tex_text(&p.margin);
            let mut mark = format!("\\tiyatronote{{{c}}}{{{who}}}{{{num}}}{{{margin}}}");
            if let Some(lit) = &p.lit {
                mark.push_str(&format!("\\tiyatronoted{{{c}}}{{"));
                edits.push(Edit::new(lit.end..lit.end, "}"));
            }
            edits.push(Edit::new(at..at, mark));
        }
        let place = match &p.place {
            Place::Line { scene, heading, .. } => {
                let line = format!(
                    "{}~\\ref{{tiyatronote:{num}}}",
                    crate::lang::l("Replik", "Line")
                );
                let page = format!(
                    "{}~\\pageref{{tiyatronote:{num}}}",
                    crate::lang::l("s.", "p.")
                );
                match scene.as_deref().map(tex_text) {
                    Some(s) if *heading => format!(
                        "{}: {s} · {line} · {page}",
                        crate::lang::l("Sahne başı", "Scene heading")
                    ),
                    Some(s) => format!("{line} · {s} · {page}"),
                    None => format!("{line} · {page}"),
                }
            }
            Place::Else(s) => s.clone(),
        };
        let said = refs(p.text);
        list.push_str(&format!(
            "\\tiyatronoteitem{{{c}}}{{{num}}}{{{who}}}{{{place}}}{{{said}}}\n"
        ));
        for (c, who, said) in &p.replies {
            list.push_str(&format!(
                "\\tiyatronotereply{{{c}}}{{{}}}{{{}}}\n",
                tex_text(who),
                refs(said)
            ));
        }
    }
    if doc.parts.preamble.end > doc.parts.preamble.start {
        edits.push(Edit::new(
            doc.parts.preamble.end..doc.parts.preamble.end,
            if wanted.is_empty() {
                "\\tiyatronotes\n".to_string()
            } else {
                let w: Vec<String> = wanted.iter().map(|n| n.to_string()).collect();
                format!("\\tiyatronotes\n\\tiyatrolinelabels{{{}}}\n", w.join(","))
            },
        ));
    }
    if !list.is_empty() {
        let title = crate::lang::l("Notlar", "Notes");
        edits.push(Edit::new(
            doc.parts.body.end..doc.parts.body.end,
            format!("\n\\tiyatronoteslist{{{title}}}{{\n{list}}}\n"),
        ));
    }
    crate::tex::apply(text, &edits)
}

/// A note's words in pieces: each that ends in the number of a line there is
/// (R468, up to `last`) with that number.
pub(crate) fn line_refs(s: &str, last: usize) -> Vec<(&str, Option<usize>)> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    let mut from = 0;
    while i < b.len() {
        // An ASCII R: always a char boundary.
        let free = || {
            !s[..i]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '\\')
        };
        if b[i] == b'R' && free() {
            let end = (i + 1..b.len())
                .find(|&k| !b[k].is_ascii_digit())
                .unwrap_or(b.len());
            let after = s[end..].chars().next();
            if end > i + 1 && !after.is_some_and(|c| c.is_alphanumeric()) {
                if let Ok(n) = s[i + 1..end].parse::<usize>()
                    && (1..=last).contains(&n)
                {
                    out.push((&s[from..end], Some(n)));
                    from = end;
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out.push((&s[from..], None));
    out
}

fn words(s: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in s.char_indices() {
        match (c == ' ', start) {
            (true, Some(st)) => {
                out.push((st, &s[st..i]));
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(st) = start {
        out.push((st, &s[st..]));
    }
    out
}

fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests;
