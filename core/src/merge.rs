//! Two states of one play written apart (offline on a computer, and on the
//! site) put into one, by what they last had in common.
//!
//! The text goes by its lines, notes by their ids, the corkboard and the
//! settings by their fields. Where both sides changed the same thing the
//! play has one of them, or both one after the other, and a [`Clash`] says
//! what each side wrote, for its writer to choose. The play is a play all
//! along: no marks are put in it. Whoever calls keeps the two states whole
//! first (`file::keep_version`).

use crate::dakt::{Pack, Tied};
use crate::notes::{Note, Notes, Reply};
use crate::sidecar::{Corkboard, Sidecar};
use anyhow::Result;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use toml::{Table, Value};

/// Something both sides changed, each in its own way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct Clash {
    pub place: Place,
    pub mine: String,
    pub theirs: String,
    /// What the play has there.
    pub now: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "kind", content = "at", rename_all = "kebab-case")]
pub enum Place {
    /// The text, from this line on (from 0).
    Text(usize),
    /// A note's words, by its id.
    Note(String),
    /// A scene's summary, a character's card, a note on the corkboard…:
    /// its keys in `play.toml`.
    Field(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    pub pack: Pack,
    pub clashes: Vec<Clash>,
}

/// `mine` and `theirs`, both written on from `base`.
pub fn merge(base: &Pack, mine: &Pack, theirs: &Pack) -> Result<Merged> {
    if mine == theirs || mine == base {
        return Ok(done(theirs));
    }
    if theirs == base {
        return Ok(done(mine));
    }
    let mut lines = text(&base.text, &mine.text, &theirs.text);
    let mut clashes = std::mem::take(&mut lines.clashes);
    let merged = lines.out.join("\n");
    let starts = starts(&merged);

    let (ids, renamed) = ids(base, mine, theirs, &lines, &starts);
    let mut my_play = mine.data.play.clone();
    rename(&mut my_play, &renamed);
    let fresh = pins(
        &base.data.play.corkboard,
        &my_play.corkboard,
        &theirs.data.play.corkboard,
    );
    rename(&mut my_play, &fresh);
    let play = sidecar(&base.data.play, &my_play, &theirs.data.play, &mut clashes)?;

    let mut data = theirs.data.clone();
    data.format = data.format.max(mine.data.format);
    data.look = fields(
        &base.data.look,
        &mine.data.look,
        &theirs.data.look,
        &mut Vec::new(),
    )?;
    data.ids = ids;
    data.shelved = shelved(base, mine, theirs, &lines, &starts);
    data.play = play;
    let pack = Pack {
        id: if theirs.id.is_empty() {
            mine.id.clone()
        } else {
            theirs.id.clone()
        },
        data,
        notes: notes(base, mine, theirs, &lines, &mut clashes),
        rest: rest(base, mine, theirs),
        text: merged,
    };
    Ok(Merged { pack, clashes })
}

fn done(pack: &Pack) -> Merged {
    Merged {
        pack: pack.clone(),
        clashes: Vec::new(),
    }
}

impl Clash {
    /// Puts `words` where the play has `now`: one side's, or whatever its
    /// writer made of the two. False: it isn't there any more, as it was
    /// written over since, and nothing is changed.
    pub fn choose(&self, pack: &mut Pack, words: &str) -> Result<bool> {
        match &self.place {
            Place::Text(line) => {
                let was: Vec<&str> = pack.text.split('\n').collect();
                let now: Vec<&str> = match self.now.is_empty() {
                    true => Vec::new(),
                    false => self.now.split('\n').collect(),
                };
                let n = now.len();
                // The nearest place that says so: lines above may have come
                // or gone meanwhile.
                let found = if n == 0 {
                    (*line <= was.len()).then_some(*line)
                } else {
                    (0..=was.len().saturating_sub(n))
                        .filter(|i| was.get(*i..i + n) == Some(&now[..]))
                        .min_by_key(|i| i.abs_diff(*line))
                };
                let Some(at) = found else {
                    return Ok(false);
                };
                let new: Vec<&str> = match words.is_empty() {
                    true => Vec::new(),
                    false => words.split('\n').collect(),
                };
                let text = [&was[..at], &new, &was[at + n..]].concat().join("\n");
                pack.set_text(&text);
                Ok(true)
            }
            Place::Note(id) => {
                let note = pack.notes.list.iter_mut().find(|n| n.id == *id);
                let Some(note) = note.filter(|n| n.text == self.now) else {
                    return Ok(false);
                };
                note.text = words.to_string();
                Ok(true)
            }
            Place::Field(path) => {
                let mut all = keyed(Table::try_from(&pack.data.play)?);
                let Some((last, up)) = path.split_last() else {
                    return Ok(false);
                };
                let mut at = Some(&mut all);
                for key in up {
                    at = at.and_then(|t| t.get_mut(key)?.as_table_mut());
                }
                let now = at.as_ref().and_then(|t| t.get(last)?.as_str());
                if now != Some(self.now.as_str()) {
                    return Ok(false);
                }
                if let Some(t) = at {
                    t.insert(last.clone(), Value::String(words.to_string()));
                }
                let mut play: Sidecar = unkeyed(all).try_into()?;
                in_order(&mut play, &[&pack.data.play]);
                pack.data.play = play;
                Ok(true)
            }
        }
    }
}

// ------------------------------------------------------------------ text

/// Lines that went: `base` of the old were made `side` of the new.
#[derive(Debug, Clone, PartialEq)]
struct Hunk {
    base: Range<usize>,
    side: Range<usize>,
}

#[derive(Debug, Default)]
struct Lines {
    out: Vec<String>,
    /// Each line of a side, where it is in `out`.
    mine: Vec<Option<usize>>,
    theirs: Vec<Option<usize>>,
    clashes: Vec<Clash>,
}

impl Lines {
    fn put(&mut self, line: &str, mine: Option<usize>, theirs: Option<usize>) {
        let at = Some(self.out.len());
        if let Some(i) = mine {
            self.mine[i] = at;
        }
        if let Some(i) = theirs {
            self.theirs[i] = at;
        }
        self.out.push(line.to_string());
    }

    fn clash(&mut self, at: usize, mine: &[&str], theirs: &[&str]) {
        self.clashes.push(Clash {
            place: Place::Text(at),
            mine: mine.join("\n"),
            theirs: theirs.join("\n"),
            now: self.out[at..].join("\n"),
        });
    }
}

/// Where a side's lines for these of the base are, by its hunks among them.
fn side_of(all: &Range<usize>, hunks: &[Hunk], shift: &mut isize) -> Range<usize> {
    let start = all.start.saturating_add_signed(*shift);
    for h in hunks {
        *shift += h.side.len() as isize - h.base.len() as isize;
    }
    start..all.end.saturating_add_signed(*shift)
}

fn text(base: &str, mine: &str, theirs: &str) -> Lines {
    let b: Vec<&str> = base.split('\n').collect();
    let m: Vec<&str> = mine.split('\n').collect();
    let t: Vec<&str> = theirs.split('\n').collect();
    let (hm, ht) = (hunks(&b, &m), hunks(&b, &t));
    let mut out = Lines {
        mine: vec![None; m.len()],
        theirs: vec![None; t.len()],
        ..Lines::default()
    };
    let (mut i, mut j) = (0, 0);
    let mut at = 0;
    let (mut dm, mut dt) = (0isize, 0isize);
    loop {
        // The next change, and all that lies over it.
        let key = |h: &Hunk| (h.base.start, h.base.end);
        let next = match (hm.get(i), ht.get(j)) {
            (None, None) => break,
            (Some(x), None) => x.base.clone(),
            (None, Some(y)) => y.base.clone(),
            (Some(x), Some(y)) if key(x) <= key(y) => x.base.clone(),
            (_, Some(y)) => y.base.clone(),
        };
        let (i0, j0) = (i, j);
        let mut all = next;
        loop {
            // Side by side isn't over: two lines changed next to each other
            // are two changes. Both adding at one place is.
            let over =
                |h: &&Hunk| h.base == all || (h.base.start < all.end && all.start < h.base.end);
            if let Some(h) = hm.get(i).filter(over) {
                all = all.start.min(h.base.start)..all.end.max(h.base.end);
                i += 1;
            } else if let Some(h) = ht.get(j).filter(over) {
                all = all.start.min(h.base.start)..all.end.max(h.base.end);
                j += 1;
            } else {
                break;
            }
        }
        while at < all.start {
            let on = |d: isize| Some(at.saturating_add_signed(d));
            out.put(b[at], on(dm), on(dt));
            at += 1;
        }
        let rm = side_of(&all, &hm[i0..i], &mut dm);
        let rt = side_of(&all, &ht[j0..j], &mut dt);
        chunk(
            &mut out,
            &b[all.clone()],
            (&m[rm.clone()], rm.start),
            (&t[rt.clone()], rt.start),
        );
        at = all.end;
    }
    while at < b.len() {
        let on = |d: isize| Some(at.saturating_add_signed(d));
        out.put(b[at], on(dm), on(dt));
        at += 1;
    }
    out
}

/// One place where a side or both changed something, each with where its
/// lines start.
fn chunk(out: &mut Lines, b: &[&str], (m, m0): (&[&str], usize), (t, t0): (&[&str], usize)) {
    let same_length = m.len() == t.len() && (m == t || m.len() == b.len());
    if same_length {
        // Line by line; lines next to each other that clash are one clash.
        let mut open: Option<usize> = None;
        for k in 0..=m.len() {
            let clash = k < m.len() && m[k] != t[k] && m[k] != b[k] && t[k] != b[k];
            if let Some(from) = open.filter(|_| !clash) {
                let at = out.out.len() - (k - from);
                out.clash(at, &m[from..k], &t[from..k]);
                open = None;
            }
            if k == m.len() {
                break;
            }
            if clash {
                open = open.or(Some(k));
            }
            let line = if m[k] == t[k] || t[k] != b[k] {
                t[k]
            } else {
                m[k]
            };
            out.put(line, Some(m0 + k), Some(t0 + k));
        }
        return;
    }
    let at = out.out.len();
    let mine = |out: &mut Lines| {
        for (k, line) in m.iter().enumerate() {
            out.put(line, Some(m0 + k), None);
        }
    };
    let theirs = |out: &mut Lines| {
        for (k, line) in t.iter().enumerate() {
            out.put(line, None, Some(t0 + k));
        }
    };
    if t == b {
        mine(out);
    } else if m == b {
        theirs(out);
    } else {
        // Added at one place by both: both stay. One took out what the
        // other wrote on: what is written stays.
        if !t.is_empty() {
            theirs(out);
        }
        if b.is_empty() || t.is_empty() {
            mine(out);
        }
        out.clash(at, m, t);
    }
}

fn hunks(old: &[&str], new: &[&str]) -> Vec<Hunk> {
    let mut same = Vec::new();
    alike(old, new, 0, 0, &mut same);
    same.push((old.len(), new.len()));
    let mut out = Vec::new();
    let (mut o, mut n) = (0, 0);
    for (i, j) in same {
        if i > o || j > n {
            out.push(Hunk {
                base: o..i,
                side: n..j,
            });
        }
        (o, n) = (i + 1, j + 1);
    }
    out
}

/// What turns `old` into `new`, stretch by stretch: where in `old`, in
/// bytes, and what goes there.
pub fn changes(old: &str, new: &str) -> Vec<(Range<usize>, String)> {
    let o: Vec<&str> = old.split('\n').collect();
    let n: Vec<&str> = new.split('\n').collect();
    let at = starts(old);
    let change = |h: Hunk| {
        let side = &n[h.side];
        if h.base.end < o.len() {
            let words = side.iter().map(|l| format!("{l}\n")).collect();
            return (at[h.base.start]..at[h.base.end], words);
        }
        // To the end, where the last line has no end of its own.
        if h.base.start == 0 {
            return (0..old.len(), side.join("\n"));
        }
        let from = at.get(h.base.start).map_or(old.len(), |a| a - 1);
        let words = side.iter().map(|l| format!("\n{l}")).collect();
        (from..old.len(), words)
    };
    hunks(&o, &n).into_iter().map(change).collect()
}

/// The most lines a stretch may have, times the other's, to be compared one
/// by one where no line of it tells the place.
const MOST: usize = 4_000_000;

/// The lines the two have in common, in order: first by those that are
/// once in each (a play's empty lines and "ADA: Evet." say little of the
/// place), then between them.
fn alike(old: &[&str], new: &[&str], o: usize, n: usize, out: &mut Vec<(usize, usize)>) {
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    out.extend((0..head).map(|i| (o + i, n + i)));
    let (old, new, o, n) = (&old[head..], &new[head..], o + head, n + head);
    let back = old.iter().rev().zip(new.iter().rev());
    let tail = back.take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[..old.len() - tail], &new[..new.len() - tail]);
    if !old.is_empty() && !new.is_empty() {
        let anchors = anchors(old, new);
        if anchors.is_empty() {
            longest(old, new, o, n, out);
        } else {
            let (mut i, mut j) = (0, 0);
            for (a, b) in anchors {
                alike(&old[i..a], &new[j..b], o + i, n + j, out);
                out.push((o + a, n + b));
                (i, j) = (a + 1, b + 1);
            }
            alike(&old[i..], &new[j..], o + i, n + j, out);
        }
    }
    out.extend((0..tail).map(|i| (o + old.len() + i, n + new.len() + i)));
}

/// Lines that are once in each, the longest run of them in one order.
fn anchors(old: &[&str], new: &[&str]) -> Vec<(usize, usize)> {
    let mut seen: HashMap<&str, [(usize, usize); 2]> = HashMap::new();
    for (side, lines) in [old, new].into_iter().enumerate() {
        for (i, line) in lines.iter().enumerate() {
            let s = &mut seen.entry(line).or_default()[side];
            *s = (s.0 + 1, i);
        }
    }
    let mut once: Vec<(usize, usize)> = seen
        .iter()
        .filter(|(line, s)| !line.trim().is_empty() && s[0].0 == 1 && s[1].0 == 1)
        .map(|(_, s)| (s[0].1, s[1].1))
        .collect();
    once.sort_unstable();
    // The ends of the best runs of each length, each with what it follows.
    let mut ends: Vec<usize> = Vec::new();
    let mut before: Vec<Option<usize>> = vec![None; once.len()];
    for (k, &(_, j)) in once.iter().enumerate() {
        let at = ends.partition_point(|e| once[*e].1 < j);
        before[k] = at.checked_sub(1).map(|p| ends[p]);
        if at == ends.len() {
            ends.push(k);
        } else {
            ends[at] = k;
        }
    }
    let mut out = Vec::new();
    let mut k = ends.last().copied();
    while let Some(i) = k {
        out.push(once[i]);
        k = before[i];
    }
    out.reverse();
    out
}

/// The longest common run of lines, compared one by one.
fn longest(old: &[&str], new: &[&str], o: usize, n: usize, out: &mut Vec<(usize, usize)>) {
    let w = new.len() + 1;
    if (old.len() + 1) * w > MOST {
        return;
    }
    let mut len = vec![0u32; (old.len() + 1) * w];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            len[i * w + j] = if old[i] == new[j] {
                len[(i + 1) * w + j + 1] + 1
            } else {
                len[(i + 1) * w + j].max(len[i * w + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < old.len() && j < new.len() {
        if old[i] == new[j] {
            out.push((o + i, n + j));
            (i, j) = (i + 1, j + 1);
        } else if len[(i + 1) * w + j] >= len[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
}

// ---------------------------------------------------------------- places

/// Where each line of `text` starts, and one past the last.
fn starts(text: &str) -> Vec<usize> {
    let mut out = vec![0];
    out.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    out
}

fn line_of(text: &str, at: usize) -> usize {
    text.as_bytes()[..at.min(text.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
}

/// Where a side's line went, or the one before it that is still there.
fn near(map: &[Option<usize>], line: usize) -> usize {
    let line = line.min(map.len().saturating_sub(1));
    map[..=line].iter().rev().find_map(|l| *l).unwrap_or(0)
}

/// The headings' ids, and mine that need another name: each side gives new
/// ones by counting on, so both may have a k4 of their own.
fn ids(
    base: &Pack,
    mine: &Pack,
    theirs: &Pack,
    lines: &Lines,
    starts: &[usize],
) -> (Vec<Tied>, BTreeMap<String, String>) {
    let mut at: BTreeMap<usize, String> = BTreeMap::new();
    let heading = |line: usize| lines.out[line].starts_with('#');
    for t in &theirs.data.ids {
        let line = lines.theirs.get(line_of(&theirs.text, t.at));
        if let Some(line) = line.copied().flatten().filter(|l| heading(*l)) {
            at.insert(line, t.what.clone());
        }
    }
    let known = |p: &Pack, id: &str| {
        p.data.ids.iter().any(|t| t.what == id)
            || p.data.play.summaries.contains_key(id)
            || p.data.play.colors.contains_key(id)
            || p.data.play.corkboard.cards.contains_key(id)
    };
    let mut renamed: BTreeMap<String, String> = BTreeMap::new();
    let mut n = 0;
    for t in &mine.data.ids {
        let line = lines.mine.get(line_of(&mine.text, t.at));
        let line = line.copied().flatten().filter(|l| heading(*l));
        let old = known(base, &t.what);
        if let Some(other) = line.and_then(|l| at.get(&l)) {
            if *other != t.what {
                renamed.insert(t.what.clone(), other.clone());
            }
            continue;
        }
        let mut id = t.what.clone();
        if !old && known(theirs, &id) {
            id = loop {
                n += 1;
                let id = format!("k{n}");
                if [base, mine, theirs].iter().all(|p| !known(p, &id)) {
                    break id;
                }
            };
            renamed.insert(t.what.clone(), id.clone());
        }
        // Theirs has it at another heading: moved there.
        if let Some(line) = line.filter(|_| at.values().all(|v| *v != id)) {
            at.insert(line, id);
        }
    }
    let ids = at
        .into_iter()
        .map(|(line, what)| Tied {
            at: starts[line],
            what,
        })
        .collect();
    (ids, renamed)
}

/// Of the notes hung on the board, those of mine that need another key.
fn pins(base: &Corkboard, mine: &Corkboard, theirs: &Corkboard) -> BTreeMap<String, String> {
    let mut all = theirs.clone();
    all.notes
        .extend(mine.notes.iter().map(|(k, n)| (k.clone(), n.clone())));
    let mut out = BTreeMap::new();
    for (key, note) in &mine.notes {
        let other = theirs.notes.get(key);
        if !base.notes.contains_key(key) && other.is_some_and(|n| n != note) {
            let new = all.new_note();
            all.notes.insert(new.clone(), note.clone());
            out.insert(key.clone(), new);
        }
    }
    out
}

fn rename(play: &mut Sidecar, names: &BTreeMap<String, String>) {
    if names.is_empty() {
        return;
    }
    fn go<T>(map: &mut BTreeMap<String, T>, names: &BTreeMap<String, String>) {
        let old = std::mem::take(map);
        // One that is given another's name gives way to what that has.
        let (moved, stay): (Vec<_>, Vec<_>) =
            old.into_iter().partition(|(k, _)| names.contains_key(k));
        map.extend(stay);
        for (k, v) in moved {
            map.entry(names[&k].clone()).or_insert(v);
        }
    }
    go(&mut play.summaries, names);
    go(&mut play.colors, names);
    go(&mut play.corkboard.cards, names);
    go(&mut play.corkboard.notes, names);
    for t in &mut play.corkboard.threads {
        for end in [&mut t.a, &mut t.b] {
            if let Some(new) = names.get(end) {
                end.clone_from(new);
            }
        }
    }
}

/// What is put away, by its words: put away or taken out by either.
fn shelved(base: &Pack, mine: &Pack, theirs: &Pack, lines: &Lines, starts: &[usize]) -> Vec<Tied> {
    let has = |p: &Pack, t: &Tied| p.data.shelved.iter().any(|s| s.what == t.what);
    let sides = [(theirs, mine, &lines.theirs), (mine, theirs, &lines.mine)];
    let mut out: Vec<Tied> = Vec::new();
    for (side, other, map) in sides {
        for t in &side.data.shelved {
            let gone = has(base, t) && !has(other, t);
            // Two scenes put away may read the same; the other side's are
            // counted once.
            let second = std::ptr::eq(side, mine) && has(theirs, t);
            if !gone && !second {
                out.push(Tied {
                    at: starts[near(map, line_of(&side.text, t.at))],
                    what: t.what.clone(),
                });
            }
        }
    }
    out.sort_by_key(|t| t.at);
    out
}

// ----------------------------------------------------------------- notes

/// One value both may have changed; theirs if they did, unless only I did.
fn either<T: PartialEq + Clone>(base: Option<&T>, mine: &T, theirs: &T) -> T {
    if base == Some(theirs) { mine } else { theirs }.clone()
}

fn notes(
    base: &Pack,
    mine: &Pack,
    theirs: &Pack,
    lines: &Lines,
    clashes: &mut Vec<Clash>,
) -> Notes {
    let named = |p: &Pack| {
        let mut n = p.notes.clone();
        n.name_all();
        n
    };
    let (b, m, t) = (named(base), named(mine), named(theirs));
    let find = |notes: &Notes, id: &str| notes.find(id).map(|i| notes.list[i].clone());
    let place = |n: &Note, map: &[Option<usize>]| Note {
        line: n.line.map(|l| near(map, l.saturating_sub(1)) + 1),
        ..n.clone()
    };
    let mut list = Vec::new();
    for theirs in &t.list {
        let old = find(&b, &theirs.id);
        let Some(mine) = find(&m, &theirs.id) else {
            // Deleted here: it goes, unless they wrote on it.
            let same = old.is_some_and(|o| {
                o.text == theirs.text && o.replies == theirs.replies && o.state == theirs.state
            });
            if !same {
                list.push(place(theirs, &lines.theirs));
            }
            continue;
        };
        let was = old.as_ref();
        let words = either(was.map(|o| &o.text), &mine.text, &theirs.text);
        if mine.text != theirs.text
            && was.is_none_or(|o| o.text != mine.text && o.text != theirs.text)
        {
            clashes.push(Clash {
                place: Place::Note(theirs.id.clone()),
                mine: mine.text.clone(),
                theirs: theirs.text.clone(),
                now: words.clone(),
            });
        }
        let my_line = mine.line != was.and_then(|o| o.line) && theirs.line.is_none();
        let placed = if my_line {
            place(&mine, &lines.mine)
        } else {
            place(theirs, &lines.theirs)
        };
        list.push(Note {
            id: theirs.id.clone(),
            state: either(was.map(|o| &o.state), &mine.state, &theirs.state),
            archived: either(was.map(|o| &o.archived), &mine.archived, &theirs.archived),
            line: placed.line,
            author: either(was.map(|o| &o.author), &mine.author, &theirs.author),
            text: words,
            replies: replies(
                was.map_or(&[], |o| &o.replies),
                &mine.replies,
                &theirs.replies,
            ),
            group: either(was.map(|o| &o.group), &mine.group, &theirs.group),
        });
    }
    for mine in m.list.iter().filter(|n| t.find(&n.id).is_none()) {
        let same = find(&b, &mine.id).is_some_and(|o| {
            o.text == mine.text && o.replies == mine.replies && o.state == mine.state
        });
        if !same {
            list.push(place(mine, &lines.mine));
        }
    }
    let mut unread = t.unread;
    for line in m.unread {
        if !unread.contains(&line) && !b.unread.contains(&line) {
            unread.push(line);
        }
    }
    Notes { list, unread }
}

fn replies(base: &[Reply], mine: &[Reply], theirs: &[Reply]) -> Vec<Reply> {
    let mut out: Vec<Reply> = theirs
        .iter()
        .filter(|r| mine.contains(r) || !base.contains(r))
        .cloned()
        .collect();
    let new = |r: &&Reply| !base.contains(r) && !theirs.contains(r);
    out.extend(mine.iter().filter(new).cloned());
    out
}

// ---------------------------------------------------------------- fields

/// Members of the file this Dactile doesn't know, each whole.
fn rest(base: &Pack, mine: &Pack, theirs: &Pack) -> Vec<(String, Vec<u8>)> {
    let get = |p: &Pack, name: &str| {
        let found = p.rest.iter().find(|(n, _)| n == name);
        found.map(|(_, b)| b.clone())
    };
    let mut names: Vec<&String> = theirs.rest.iter().map(|(n, _)| n).collect();
    names.extend(mine.rest.iter().map(|(n, _)| n));
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for name in names {
        if out.iter().any(|(n, _)| n == name) {
            continue;
        }
        let (b, m, t) = (get(base, name), get(mine, name), get(theirs, name));
        let kept = if t == b { m } else { t.or(m) };
        out.extend(kept.map(|bytes| (name.clone(), bytes)));
    }
    out
}

fn fields<T: Serialize + DeserializeOwned>(
    base: &T,
    mine: &T,
    theirs: &T,
    clashes: &mut Vec<Clash>,
) -> Result<T> {
    let of = |v: &T| Table::try_from(v).map(Value::Table);
    let (b, m, t) = (of(base)?, of(mine)?, of(theirs)?);
    let all = three(Some(&b), Some(&m), Some(&t), &mut Vec::new(), clashes);
    let all = all.unwrap_or_else(|| Value::Table(Table::new()));
    Ok(all.try_into()?)
}

fn sidecar(
    base: &Sidecar,
    mine: &Sidecar,
    theirs: &Sidecar,
    clashes: &mut Vec<Clash>,
) -> Result<Sidecar> {
    let of = |s: &Sidecar| Table::try_from(s).map(|t| Value::Table(keyed(t)));
    let (b, m, t) = (of(base)?, of(mine)?, of(theirs)?);
    let all = match three(Some(&b), Some(&m), Some(&t), &mut Vec::new(), clashes) {
        Some(Value::Table(t)) => t,
        _ => Table::new(),
    };
    let mut out: Sidecar = unkeyed(all).try_into()?;
    in_order(&mut out, &[theirs, mine]);
    // The casting in use is said by its place among them.
    let used = if theirs.casting == base.casting {
        mine
    } else {
        theirs
    };
    out.casting = used
        .current()
        .and_then(|c| out.castings.iter().position(|o| o.name == c.name))
        .unwrap_or(0);
    Ok(out)
}

/// The lists in `play.toml` whose things have names, as tables by them, so
/// that each is merged with itself. Their order is `in_order`'s.
fn keyed(mut all: Table) -> Table {
    let by = |v: Value, key: &dyn Fn(&Value) -> String| match v {
        Value::Array(list) => {
            let mut t = Table::new();
            for v in list {
                let name = key(&v);
                let mut k = name.clone();
                let mut n = 2;
                while t.contains_key(&k) {
                    k = format!("{name}\0{n}");
                    n += 1;
                }
                t.insert(k, v);
            }
            Value::Table(t)
        }
        v => v,
    };
    let word = |v: &Value, k: &str| {
        let s = v.get(k).and_then(Value::as_str);
        s.unwrap_or_default().to_string()
    };
    if let Some(v) = all.remove("words") {
        let itself = |v: &Value| v.as_str().unwrap_or_default().to_string();
        all.insert("words".into(), by(v, &itself));
    }
    if let Some(v) = all.remove("castings") {
        all.insert("castings".into(), by(v, &|v| word(v, "name")));
    }
    if let Some(Value::Table(board)) = all.get_mut("corkboard")
        && let Some(v) = board.remove("threads")
    {
        let ends = |v: &Value| {
            let mut ends = [word(v, "a"), word(v, "b")];
            ends.sort();
            ends.join("\0")
        };
        board.insert("threads".into(), by(v, &ends));
    }
    all
}

/// The lists as the first of these had them, then what the next added.
fn in_order(play: &mut Sidecar, like: &[&Sidecar]) {
    let words: Vec<&String> = like.iter().flat_map(|s| &s.words).collect();
    play.words
        .sort_by_key(|w| words.iter().position(|o| *o == w));
    let castings: Vec<&str> = like
        .iter()
        .flat_map(|s| s.castings.iter().map(|c| c.name.as_str()))
        .collect();
    play.castings
        .sort_by_key(|c| castings.iter().position(|o| *o == c.name));
    let threads: Vec<_> = like.iter().flat_map(|s| &s.corkboard.threads).collect();
    play.corkboard
        .threads
        .sort_by_key(|t| threads.iter().position(|o| o.between(&t.a, &t.b)));
}

fn unkeyed(mut all: Table) -> Table {
    let list = |t: &mut Table, key: &str| {
        if let Some(Value::Table(named)) = t.remove(key) {
            let list = named.into_iter().map(|(_, v)| v).collect();
            t.insert(key.into(), Value::Array(list));
        }
    };
    list(&mut all, "words");
    list(&mut all, "castings");
    if let Some(Value::Table(board)) = all.get_mut("corkboard") {
        list(board, "threads");
    }
    all
}

/// Whether what is at `path` holds things of their own, so that one side
/// having none is each of them taken away, and not a thing left half made.
fn holds(path: &[String]) -> bool {
    let path: Vec<&str> = path.iter().map(String::as_str).collect();
    matches!(
        path[..],
        [] | [_] | ["corkboard", _] | ["castings", _, "actors"]
    )
}

/// Words someone wrote; of the rest (a colour, where a card hangs) either
/// side's will do, unasked.
fn written(path: &[String]) -> bool {
    let path: Vec<&str> = path.iter().map(String::as_str).collect();
    matches!(
        path[..],
        ["summaries", _]
            | ["cards", _, _]
            | ["castings", _, "actors", _]
            | ["corkboard", "notes" | "threads", _, "text"]
    )
}

fn three(
    base: Option<&Value>,
    mine: Option<&Value>,
    theirs: Option<&Value>,
    path: &mut Vec<String>,
    clashes: &mut Vec<Clash>,
) -> Option<Value> {
    if mine == theirs || mine == base {
        return theirs.cloned();
    }
    if theirs == base {
        return mine.cloned();
    }
    let empty = Table::new();
    let inside = |v: Option<&Value>| match v {
        Some(Value::Table(_)) => true,
        None => holds(path),
        _ => false,
    };
    if inside(mine) && inside(theirs) {
        let table = |v: Option<&'_ Value>| match v {
            Some(Value::Table(t)) => t.clone(),
            _ => empty.clone(),
        };
        let (b, m, t) = (table(base), table(mine), table(theirs));
        let mut keys: Vec<&String> = t.keys().chain(m.keys()).collect();
        keys.sort();
        keys.dedup();
        let mut out = Table::new();
        for k in keys {
            path.push(k.clone());
            if let Some(v) = three(b.get(k), m.get(k), t.get(k), path, clashes) {
                out.insert(k.clone(), v);
            }
            path.pop();
        }
        return Some(Value::Table(out));
    }
    let (Some(m), Some(t)) = (mine, theirs) else {
        // Taken away by one, changed by the other: it stays.
        return mine.or(theirs).cloned();
    };
    if let (Some(a), Some(b)) = (m.as_str(), t.as_str())
        && written(path)
    {
        clashes.push(Clash {
            place: Place::Field(path.clone()),
            mine: a.to_string(),
            theirs: b.to_string(),
            now: b.to_string(),
        });
    }
    Some(t.clone())
}

#[cfg(test)]
mod tests;
