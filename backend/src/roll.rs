//! The people of a `.dakt` play and its scenes' edges, changed from the
//! panels: each change is made to the text as one would write it. People go
//! by their names, so a name is what the window calls an alias.

use crate::page::id_at;
use crate::people::{Form, Made, Row, diff};
use crate::view::{byte_at, unit_at};
use dactile::cast::{lower_tr, upper_tr};
use dactile::dakt::{Block, Inline, Kind, Person, Play, inline, plain, read};
use dactile::lang;
use dactile::sidecar::Sidecar;
use std::ops::Range;
use std::path::Path;

fn same(a: &str, b: &str) -> bool {
    lower_tr(a.trim()) == lower_tr(b.trim())
}

/// How many words are said in a speech, its asides and footnotes left out.
fn spoken(text: &str, range: Range<usize>) -> usize {
    let mut said = String::new();
    for p in inline(text, range, true) {
        match p.kind {
            Inline::Aside { .. } | Inline::Note { .. } | Inline::Break => said.push(' '),
            _ => said.push_str(&plain(&text[p.span])),
        }
    }
    said.split_whitespace().count()
}

pub fn list(text: &str, by_lines: bool) -> Vec<Row> {
    let play = read(text);
    let mut said = vec![(0, 0); play.people.len()];
    for b in &play.blocks {
        if let Kind::Line { who, text: t } = &b.kind {
            said[*who].0 += 1;
            said[*who].1 += spoken(text, t.clone());
        }
    }
    let person = |i: usize| {
        let p = &play.people[i];
        Row {
            group: false,
            alias: p.name.clone(),
            name: p.name.clone(),
            full: plain(p.full.as_deref().unwrap_or("")),
            desc: p.desc.clone().unwrap_or_default(),
            star: p.star,
            kind: match (p.listed, p.group) {
                (false, _) => "plain",
                (_, Some(_)) => "member",
                _ => "cast",
            },
            lines: said[i].0,
            words: said[i].1,
        }
    };
    if by_lines {
        let mut all: Vec<Row> = (0..play.people.len()).map(person).collect();
        all.sort_by_key(|r| std::cmp::Reverse(r.lines));
        return all;
    }
    let mut out = Vec::new();
    for b in &play.blocks {
        match b.kind {
            Kind::Person(i) => out.push(person(i)),
            Kind::Group(g) => {
                let members = (0..said.len()).filter(|&i| play.people[i].group == Some(g));
                let (lines, words) =
                    members.fold((0, 0), |n, i| (n.0 + said[i].0, n.1 + said[i].1));
                out.push(Row {
                    group: true,
                    alias: format!("#{g}"),
                    name: play.groups[g].clone(),
                    full: String::new(),
                    desc: String::new(),
                    star: false,
                    kind: "group",
                    lines,
                    words,
                });
            }
            _ => {}
        }
    }
    out
}

/// A person as the list has them.
fn written(name: &str, f: &Form) -> String {
    let full = match f.full.trim() {
        "" => String::new(),
        full => format!(" ({full})"),
    };
    let star = if f.star { "*" } else { "" };
    if !f.in_table {
        return format!("({name}{star}{full})");
    }
    match f.desc.trim() {
        "" => format!("{name}{star}{full}"),
        desc => format!("{name}{star}{full} — {desc}"),
    }
}

/// The name in the form, as it can stand before a line.
fn name(play: &Play, f: &Form, old: Option<&str>) -> Result<String, String> {
    let name = f.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(lang::l("Bir ad yaz.", "Give a name.").into());
    }
    if old == Some(&name) {
        return Ok(name);
    }
    if name.contains([':', '(', ')', '*', '\\', '—']) || name.starts_with(['#', '>']) {
        return Err(lang::l(
            "Adda : ( ) * \\ — olamaz.",
            "A name can't have : ( ) * \\ — in it.",
        )
        .into());
    }
    let taken = |p: &&Person| same(&p.name, &name) && old.is_none_or(|o| !same(o, &p.name));
    if let Some(p) = play.people.iter().find(taken) {
        return Err(lang::f(
            "{} kişilerde var.",
            "{} is in the cast already.",
            &[&p.name],
        ));
    }
    Ok(upper_tr(&name))
}

fn made(text: &str, new: &str, message: String) -> Made {
    Made {
        change: diff(text, new),
        cursor: None,
        message,
    }
}

/// The edits made to `text`, whatever their order.
fn with(text: &str, mut edits: Vec<(Range<usize>, String)>) -> String {
    edits.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    let mut out = text.to_string();
    for (r, words) in edits {
        out.replace_range(r, &words);
    }
    out
}

/// Where a line goes in under the people's list, and what goes before it.
fn after_people(play: &Play) -> (usize, String) {
    let head = lang::l("Kişiler", "Characters");
    let listed = |b: &&Block| matches!(b.kind, Kind::People | Kind::Person(_));
    if let Some(b) = play.blocks.iter().rev().find(listed) {
        return (b.span.end, "\n".into());
    }
    let front = play
        .blocks
        .iter()
        .take_while(|b| {
            matches!(
                b.kind,
                Kind::Title { .. } | Kind::Field { .. } | Kind::Blank
            )
        })
        .filter(|b| !matches!(b.kind, Kind::Blank))
        .last();
    match front {
        Some(b) => (b.span.end, format!("\n\n{head}:\n")),
        None => (0, format!("{head}:\n")),
    }
}

pub fn add(text: &str, f: &Form) -> Result<Made, String> {
    let play = read(text);
    let name = name(&play, f, None)?;
    let (at, before) = after_people(&play);
    let after = if at == 0 { "\n\n" } else { "" };
    let line = format!("{before}{}{after}", written(&name, f));
    let new = with(text, vec![(at..at, line)]);
    let said = lang::f("{} eklendi.", "{} added.", &[&name]);
    Ok(made(text, &new, said))
}

fn index(play: &Play, name: &str) -> Result<usize, String> {
    let found = play.people.iter().position(|p| p.name == name);
    found.ok_or_else(|| lang::f("{} kişilerde yok.", "{} is not in the cast.", &[&name]))
}

/// The name before each thing `who` says.
fn before_lines(text: &str, play: &Play, who: usize) -> Vec<Range<usize>> {
    let lines = play.blocks.iter().filter_map(|b| match &b.kind {
        Kind::Line { who: w, text: t } if *w == who => {
            let name = text[b.span.start..t.start].trim_end();
            let name = name.strip_suffix(':').unwrap_or(name);
            let from = b.span.start + name.len() - name.trim_start().len();
            Some(from..b.span.start + name.trim_end().len())
        }
        _ => None,
    });
    lines.collect()
}

pub fn renames(text: &str, old: &str) -> usize {
    let play = read(text);
    index(&play, old).map_or(0, |i| before_lines(text, &play, i).len())
}

/// Someone's line in the list changed, and their name before all they say.
/// Also the name they go by now.
pub fn edit(text: &str, old: &str, f: &Form) -> Result<(Made, String), String> {
    let play = read(text);
    let i = index(&play, old)?;
    let name = name(&play, f, Some(old))?;
    let block = person_block(&play, i).ok_or("no such person")?;
    let line = &text[block.span.clone()];
    let indent = &line[..line.len() - line.trim_start().len()];
    let mut edits = vec![(block.span.clone(), format!("{indent}{}", written(&name, f)))];
    if name != old {
        let lines = before_lines(text, &play, i).into_iter();
        edits.extend(lines.map(|r| (r, name.clone())));
    }
    Ok((made(text, &with(text, edits), String::new()), name))
}

fn person_block(play: &Play, i: usize) -> Option<&Block> {
    play.blocks.iter().find(|b| b.kind == Kind::Person(i))
}

/// A block's lines with the line end before them.
fn whole(b: &Block) -> Range<usize> {
    b.span.start.saturating_sub(1)..b.span.end
}

pub fn remove(text: &str, who: &str) -> Result<Made, String> {
    let play = read(text);
    let i = index(&play, who)?;
    let lines = before_lines(text, &play, i).len();
    if lines > 0 {
        return Err(lang::f(
            "{} oyunda {} kez konuşuyor; önce o replikleri değiştir ya da birleştir.",
            "{} speaks {} times; change those lines first, or merge them.",
            &[&who, &lines],
        ));
    }
    let b = person_block(&play, i).ok_or("no such person")?;
    let new = with(text, vec![(whole(b), String::new())]);
    let said = lang::f(
        "{} silindi (Ctrl+Z geri alır).",
        "{} deleted (Ctrl+Z undoes).",
        &[&who],
    );
    Ok(made(text, &new, said))
}

/// What `from` says becomes `into`'s; `from` goes.
pub fn merge(text: &str, from: &str, into: &str) -> Result<Made, String> {
    let play = read(text);
    let i = index(&play, from)?;
    if index(&play, into)? == i {
        return Err(lang::l(
            "Birleştirilecek karakteri seç.",
            "Pick the character to merge into.",
        )
        .into());
    }
    let lines = before_lines(text, &play, i);
    let n = lines.len();
    let mut edits: Vec<_> = lines.into_iter().map(|r| (r, into.to_string())).collect();
    let b = person_block(&play, i).ok_or("no such person")?;
    edits.push((whole(b), String::new()));
    let said = lang::f(
        "{} → {}: {} replik geçti (Ctrl+Z geri alır).",
        "{} → {}: {} lines moved (Ctrl+Z undoes).",
        &[&from, &into, &n],
    );
    Ok(made(text, &with(text, edits), said))
}

pub fn others(text: &str) -> String {
    let play = read(text);
    let found = play.blocks.iter().find_map(|b| match &b.kind {
        Kind::Others { text: t } => Some(text[t.clone()].to_string()),
        _ => None,
    });
    found.unwrap_or_default()
}

pub fn set_others(text: &str, words: &str) -> Option<Made> {
    let play = read(text);
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let now = play
        .blocks
        .iter()
        .find(|b| matches!(b.kind, Kind::Others { .. }));
    let edit = match (now, words.is_empty()) {
        (None, true) => return None,
        (Some(b), true) => (whole(b), String::new()),
        (Some(b), false) => match &b.kind {
            Kind::Others { text: t } => (t.clone(), words),
            _ => return None,
        },
        (None, false) => {
            let (at, before) = after_people(&play);
            let after = if at == 0 { "\n\n" } else { "" };
            let key = lang::l("Diğerleri", "Others");
            (at..at, format!("{before}{key}: {words}{after}"))
        }
    };
    let said = lang::l("Diğer kişiler yazıldı.", "Others written.");
    Some(made(text, &with(text, vec![edit]), said.into()))
}

/// Someone, or a group by `#g` with all in it, a place up or down the list:
/// a member within the group.
pub fn shift(text: &str, who: &str, up: bool) -> Option<Made> {
    let play = read(text);
    let group = who.strip_prefix('#').and_then(|g| g.parse::<usize>().ok());
    let me = match group {
        Some(g) => Kind::Group(g),
        None => Kind::Person(index(&play, who).ok()?),
    };
    let within = match me {
        Kind::Person(i) => play.people[i].group,
        _ => None,
    };
    // What takes one place: a member, or someone or a whole group.
    let mut rows: Vec<(&Kind, Range<usize>)> = Vec::new();
    for b in &play.blocks {
        match b.kind {
            Kind::Person(i) if within.is_some() => {
                if play.people[i].group == within {
                    rows.push((&b.kind, b.span.clone()));
                }
            }
            Kind::Person(i) if play.people[i].group.is_some() => {
                if let Some((_, span)) = rows.last_mut() {
                    span.end = b.span.end;
                }
            }
            Kind::Person(_) | Kind::Group(_) if within.is_none() => {
                rows.push((&b.kind, b.span.clone()));
            }
            _ => {}
        }
    }
    let i = rows.iter().position(|(k, _)| **k == me)?;
    let (a, b) = if up {
        (i.checked_sub(1)?, i)
    } else {
        (i, i + 1)
    };
    let (a, b) = (rows[a].1.clone(), rows.get(b)?.1.clone());
    let new = with(
        text,
        vec![
            (a.clone(), text[b.clone()].to_string()),
            (b, text[a].to_string()),
        ],
    );
    Some(made(text, &new, String::new()))
}

/// A new scene from the line at UTF-16 `at` on: its heading, to be written.
pub fn split(text: &str, at: usize) -> Result<Made, String> {
    let play = read(text);
    let at = byte_at(text, at);
    let in_scene = play
        .blocks
        .iter()
        .take_while(|b| b.span.start <= at)
        .filter(|b| {
            matches!(
                b.kind,
                Kind::Scene { .. } | Kind::Act { .. } | Kind::Section { .. }
            )
        })
        .last();
    let here = play.blocks.iter().rev().find(|b| b.span.start <= at);
    let (Some(head), Some(here)) = (in_scene, here) else {
        return Err(no_split());
    };
    if !matches!(head.kind, Kind::Scene { .. }) || head.span == here.span {
        return Err(no_split());
    }
    let from = here.span.start;
    let gap = if text[..from].ends_with("\n\n") {
        ""
    } else {
        "\n"
    };
    let new = with(text, vec![(from..from, format!("{gap}## \n"))]);
    Ok(Made {
        change: diff(text, &new),
        cursor: Some(unit_at(&new, from + gap.len() + 3)),
        message: lang::l(
            "Sahne ikiye bölündü; yeni sahnenin yerini yaz.",
            "The scene is split in two; write the new one's place.",
        )
        .into(),
    })
}

fn no_split() -> String {
    lang::l(
        "Bölmek için imleci sahnenin içinde, yeni sahnenin başlayacağı satıra koy.",
        "To split, put the cursor in the scene, on the line the new one starts with.",
    )
    .into()
}

/// The cursor's scene and the one after it as one: the second's place is a
/// direction, its summary goes on the first's.
pub fn join(text: &str, at: usize, path: &Path) -> Result<Made, String> {
    let play = read(text);
    let at = byte_at(text, at);
    let mut heads = play.blocks.iter().filter(|b| {
        matches!(
            b.kind,
            Kind::Scene { .. } | Kind::Act { .. } | Kind::Section { .. }
        )
    });
    let first = heads.clone().take_while(|b| b.span.start <= at).last();
    let next = heads.find(|b| b.span.start > at);
    let place = |b: &Block| match &b.kind {
        Kind::Scene { place, .. } => Some(place.clone()),
        _ => None,
    };
    let (Some(first), Some((next, there))) = (
        first.filter(|b| place(b).is_some()),
        next.and_then(|b| Some((b, place(b)?))),
    ) else {
        return Err(lang::l(
            "Birleşecek bir sonraki sahne yok (aynı perdede, hemen ardından).",
            "No next scene to join (in the same act, right after it).",
        )
        .into());
    };
    let err = |e: anyhow::Error| format!("{e:#}");
    let mut side = Sidecar::load(path).map_err(err)?;
    let id = |b: &Block, make| id_at(path, text, unit_at(text, b.span.start), make).map_err(err);
    // Kept under its own id too: an undo brings the scene back.
    let theirs = id(next, false)?.and_then(|id| side.summaries.get(&id).cloned());
    if let Some(theirs) = theirs.filter(|s| !s.trim().is_empty())
        && let Some(id) = id(first, true)?
    {
        let mine = side.summaries.entry(id).or_default();
        *mine = format!("{} {}", mine.trim(), theirs.trim()).trim().into();
        side.save(path).map_err(err)?;
    }
    let words = text[there].trim();
    let direction = if words.is_empty() {
        String::new()
    } else {
        format!("({words})")
    };
    let new = with(text, vec![(next.span.clone(), direction)]);
    let said = lang::l(
        "Sahne sonrakiyle birleşti; ikincinin yeri yönerge oldu.",
        "The scene and the next are one; the second's place became a direction.",
    );
    Ok(made(text, &new, said.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAY: &str = "Kar\n\nKişiler:\nADA* (Ada Yıldız) — Öğretmen\nKöylüler:\n  BARAN\n  CEM\nDENİZ\n\n## Köprü\nADA: Kapı (güler) *açık*.^[Hep.]\nBARAN: Kar.\n\nADA : Peki.\n\n## Yol\nCEM: Dur.\n";

    fn form(name: &str) -> Form {
        serde_json::from_value(serde_json::json!({
            "name": name, "alias": "", "full": "", "desc": "", "star": false,
            "in_table": true, "hidden": false,
        }))
        .unwrap()
    }

    fn after(m: &Made) -> String {
        let c = &m.change;
        let (from, to) = (byte_at(PLAY, c.from), byte_at(PLAY, c.to));
        format!("{}{}{}", &PLAY[..from], c.insert, &PLAY[to..])
    }

    #[test]
    fn people_are_listed_and_changed_in_the_text() {
        lang::set(lang::Lang::Tr);
        let rows: Vec<_> = list(PLAY, false)
            .into_iter()
            .map(|r| (r.name, r.kind, r.lines, r.words))
            .collect();
        let row = |n: &str, k, l, w| (n.to_string(), k, l, w);
        assert_eq!(
            rows,
            [
                row("ADA", "cast", 2, 3),
                row("Köylüler", "group", 2, 2),
                row("BARAN", "member", 1, 1),
                row("CEM", "member", 1, 1),
                row("DENİZ", "cast", 0, 0),
            ]
        );
        let mut f = form("Işıl");
        f.desc = "Ebe".into();
        let (m, now) = edit(PLAY, "ADA", &f).unwrap();
        assert_eq!(now, "IŞIL");
        let new = after(&m);
        assert!(new.contains("Kişiler:\nIŞIL — Ebe\nKöylüler:"), "{new}");
        assert!(
            new.contains("\nIŞIL: Kapı") && new.contains("\nIŞIL : Peki."),
            "{new}"
        );
        assert!(edit(PLAY, "ADA", &form("cem")).is_err());
        assert!(add(PLAY, &form("baran")).is_err());
        assert!(after(&add(PLAY, &form("Kaya")).unwrap()).contains("\nDENİZ\nKAYA\n\n## Köprü"));
        assert!(remove(PLAY, "ADA").is_err());
        assert!(after(&remove(PLAY, "DENİZ").unwrap()).contains("  CEM\n\n## Köprü"));
        let new = after(&merge(PLAY, "CEM", "ADA").unwrap());
        assert!(
            new.contains("  BARAN\nDENİZ") && new.ends_with("\nADA: Dur.\n"),
            "{new}"
        );
        let new = after(&shift(PLAY, "#0", true).unwrap());
        assert!(
            new.contains("Kişiler:\nKöylüler:\n  BARAN\n  CEM\nADA*"),
            "{new}"
        );
        assert!(after(&shift(PLAY, "BARAN", false).unwrap()).contains("  CEM\n  BARAN\nDENİZ"));
        assert!(shift(PLAY, "CEM", false).is_none() && shift(PLAY, "ADA", true).is_none());
        let new = after(&set_others(PLAY, "Askerler").unwrap());
        assert!(new.contains("DENİZ\nDiğerleri: Askerler\n\n"), "{new}");
        assert_eq!(others(&new), "Askerler");
    }

    #[test]
    fn a_scene_is_split_and_joined_in_the_text() {
        let at = |what: &str| unit_at(PLAY, PLAY.find(what).unwrap());
        let m = split(PLAY, at("Kar.")).unwrap();
        assert!(after(&m).contains("*açık*.^[Hep.]\n\n## \nBARAN: Kar."));
        assert!(split(PLAY, at("Köprü")).is_err() && split(PLAY, 0).is_err());
        let path = std::env::temp_dir().join(format!("dactile-join-{}.dakt", std::process::id()));
        let mut pack = dactile::dakt::Pack::default();
        pack.set_text(PLAY);
        std::fs::write(&path, pack.write().unwrap()).unwrap();
        let new = after(&join(PLAY, at("Peki"), &path).unwrap());
        assert!(new.contains("Peki.\n\n(Yol)\nCEM: Dur."), "{new}");
        assert!(join(PLAY, at("Dur"), &path).is_err());
        std::fs::remove_file(&path).unwrap();
    }
}
