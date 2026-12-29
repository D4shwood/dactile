//! A `.dakt` play on disk. The text, the notes and what is kept beside the
//! text share the one file, so each is written by reading the file again and
//! putting its own part in, one writer at a time.

use super::pack::{EXTENSION, Pack, Tied, new_id};
use super::{Tex, to_tex};
use crate::file::write_atomic_bytes;
use crate::notes::Held;
use anyhow::{Context, Result};
use std::path::Path;

/// Whether a file is a play in the new format, by its name.
pub fn is(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == EXTENSION)
}

pub fn load(path: &Path) -> Result<Pack> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    Pack::read(&bytes).with_context(|| path.display().to_string())
}

/// Writes `pack` as a play of its own at `path`: a new one, or a copy or a
/// draft of another, which from now on is not that one.
pub fn begin(path: &Path, mut pack: Pack) -> Result<()> {
    pack.id = new_id();
    write_atomic_bytes(path, &pack.write()?)
}

/// Reads the play, changes it and writes it, with nobody else doing so in
/// between; a file that isn't there yet starts empty. One that doesn't read
/// is not written over.
pub fn change<T>(path: &Path, f: impl FnOnce(&mut Pack) -> Result<T>) -> Result<T> {
    let name = path.file_name().context("no file name")?.to_string_lossy();
    let _held = Held::take(&path.with_file_name(format!(".{name}")))?;
    let was = if path.exists() {
        load(path)?
    } else {
        Pack::default()
    };
    let mut pack = was.clone();
    let out = f(&mut pack)?;
    if pack != was || !path.exists() {
        if pack.id.is_empty() {
            pack.id = new_id();
        }
        write_atomic_bytes(path, &pack.write()?)?;
    }
    Ok(out)
}

/// The play's id; one written before there were ids is given one.
pub fn id(path: &Path) -> Result<String> {
    let id = load(path)?.id;
    if !id.is_empty() {
        return Ok(id);
    }
    set_id(path, |id| id.is_empty())
}

/// A play that turned out to be another one of the same id: it gets its own.
pub fn new_play(path: &Path) -> Result<String> {
    set_id(path, |_| true)
}

/// It is the play `id`, had elsewhere already.
pub fn take_id(path: &Path, id: &str) -> Result<()> {
    load(path)?;
    change(path, |p| {
        p.id = id.to_string();
        Ok(())
    })
}

fn set_id(path: &Path, new: impl Fn(&str) -> bool) -> Result<String> {
    // Not made here if it isn't there.
    load(path)?;
    change(path, |p| {
        if new(&p.id) {
            p.id = new_id();
        }
        Ok(p.id.clone())
    })
}

/// Puts `bytes` in the place of the play if it is still as `was`; false: it
/// was written meanwhile, or is gone, and is left as it is.
pub fn replace(path: &Path, was: &[u8], bytes: &[u8]) -> Result<bool> {
    let name = path.file_name().context("no file name")?.to_string_lossy();
    let _held = Held::take(&path.with_file_name(format!(".{name}")))?;
    if !std::fs::read(path).is_ok_and(|b| b == was) {
        return Ok(false);
    }
    write_atomic_bytes(path, bytes)?;
    Ok(true)
}

/// The play on disk with `text` as it stands on the page, as TeX; a play
/// that isn't here (a site's) has the look all begin with.
pub fn tex_of(path: &Path, text: &str) -> Result<Tex> {
    let mut pack = if path.exists() {
        load(path)?
    } else {
        Pack::default()
    };
    pack.set_text(text);
    Ok(pack.tex())
}

fn heading(text: &str, at: usize) -> Option<&str> {
    let line = text.get(at..)?.lines().next()?.trim();
    line.starts_with('#').then_some(line)
}

/// A heading and all under it, up to the next one.
fn section(text: &str, at: usize) -> &str {
    let rest = &text[at..];
    let end = rest.find("\n#").unwrap_or(rest.len());
    rest[..end].trim_end()
}

/// Where the headings of `text` that start within `range` start.
fn headings(text: &str, range: std::ops::Range<usize>) -> Vec<usize> {
    let mut at = 0;
    let mut out = Vec::new();
    for line in text.split_inclusive('\n') {
        if range.contains(&at) && line.starts_with('#') {
            out.push(at);
        }
        at += line.len();
    }
    out
}

/// Where the places of `old` are in `new`: a play written on from one to the
/// other. Around what changed they only shift; a heading inside it is the
/// one that reads the same there, or the one in its turn when there are as
/// many. None: it is gone.
pub fn moved(old: &str, new: &str, places: &[usize]) -> Vec<Option<usize>> {
    if old == new {
        return places.iter().map(|p| Some(*p)).collect();
    }
    let line = |s: &str, at: usize| s[..at].rfind('\n').map_or(0, |i| i + 1);
    let same = old
        .char_indices()
        .zip(new.chars())
        .find(|((_, a), b)| a != b)
        .map_or(old.len().min(new.len()), |((i, _), _)| i);
    // Whole lines, so a heading is inside or out.
    let start = line(old, same);
    let mut tail = old[start..]
        .chars()
        .rev()
        .zip(new[start..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    // The end starts at a line's start in both, or is empty.
    let rest = &old[old.len() - tail..];
    let whole = (old.len() - tail == start || old[..old.len() - tail].ends_with('\n'))
        && (new.len() - tail == start || new[..new.len() - tail].ends_with('\n'));
    if !whole {
        tail = rest.find('\n').map_or(0, |i| rest.len() - i - 1);
    }
    let (old_end, new_end) = (old.len() - tail, new.len() - tail);
    // From the heading the change is under: of two that read the same, what
    // they share is no sign that the first stayed.
    let head = headings(old, 0..start).pop().unwrap_or(start);
    let was = headings(old, head..old_end.max(start));
    let now = headings(new, head..new_end.max(start));
    let mut taken: Vec<usize> = Vec::new();
    let mut same_words: Vec<Option<usize>> = vec![None; was.len()];
    // First by all that is under it, so of two headings that read the same
    // each is itself; then by its own words.
    for alike in [
        (|o, w, n, a| section(o, w) == section(n, a)) as fn(&str, usize, &str, usize) -> bool,
        |o, w, n, a| heading(o, w) == heading(n, a),
    ] {
        for (w, found) in was.iter().zip(&mut same_words) {
            if found.is_none() {
                *found = now
                    .iter()
                    .copied()
                    .find(|n| !taken.contains(n) && alike(old, *w, new, *n));
                taken.extend(*found);
            }
        }
    }
    places
        .iter()
        .map(|&p| {
            if p < start && p != head {
                return Some(p);
            }
            if p >= old_end {
                return Some(p - old_end + new_end);
            }
            let i = was.iter().position(|w| *w == p)?;
            same_words[i].or_else(|| {
                let turn = now.get(i).filter(|_| was.len() == now.len())?;
                (!taken.contains(turn)).then_some(*turn)
            })
        })
        .collect()
}

impl Pack {
    /// The play written on: what is tied to a place goes along with it.
    pub fn set_text(&mut self, text: &str) {
        if self.text == text {
            return;
        }
        let go = |tied: &[Tied]| -> Vec<Option<usize>> {
            let places: Vec<usize> = tied.iter().map(|t| t.at).collect();
            moved(&self.text, text, &places)
        };
        let ids = go(&self.data.ids);
        let shelved = go(&self.data.shelved);
        let mut at = ids.into_iter();
        self.data.ids.retain_mut(|t| match at.next().flatten() {
            Some(n) => {
                t.at = n;
                true
            }
            None => false,
        });
        // What is put away is the writer's words: never dropped.
        for (t, at) in self.data.shelved.iter_mut().zip(shelved) {
            t.at = at.unwrap_or_else(|| {
                let mut near = t.at.min(text.len());
                while !text.is_char_boundary(near) {
                    near -= 1;
                }
                text[..near].rfind('\n').map_or(0, |i| i + 1)
            });
        }
        self.text = text.to_string();
    }

    /// The play as TeX, its headings with their ids (`%@k3`).
    pub fn tex(&self) -> Tex {
        let mut tex = to_tex(&self.text, &self.data.look);
        if self.data.ids.is_empty() {
            return tex;
        }
        let line_of = |at: usize| self.text.get(..at).map(|s| s.matches('\n').count());
        let ids: Vec<(usize, &str)> = self
            .data
            .ids
            .iter()
            .filter_map(|t| Some((line_of(t.at)?, t.what.as_str())))
            .collect();
        let mut out = String::with_capacity(tex.text.len() + ids.len() * 8);
        for (i, line) in tex.text.split_inclusive('\n').enumerate() {
            let words = line.trim_end_matches('\n');
            out.push_str(words);
            let from = tex.lines.get(i).copied().flatten();
            if let Some((_, id)) = ids.iter().find(|(l, _)| Some(*l) == from)
                && words.starts_with('#')
            {
                out.push_str(&format!(" {}{id}", crate::structure::MARK));
            }
            out.push_str(&line[words.len()..]);
        }
        tex.text = out;
        tex
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dakt::from_tex;
    use crate::notes::{Note, Notes};
    use crate::sidecar::Sidecar;

    const PLAY: &str = "Kar\n\n# Bir\n## Meydan\nADA: Kar.\n\n## Değirmen\n(Rüzgâr.)\n\n## Köprü\n";

    fn at(s: &str, what: &str) -> usize {
        s.find(what).unwrap()
    }

    fn follows(new: &str, what: &[(&str, Option<&str>)]) {
        let places: Vec<usize> = what.iter().map(|(w, _)| at(PLAY, w)).collect();
        let want: Vec<Option<usize>> = what.iter().map(|(_, w)| w.map(|w| at(new, w))).collect();
        assert_eq!(moved(PLAY, new, &places), want, "{new}");
    }

    /// Two scenes in one place: moved, each is still itself.
    #[test]
    fn scenes_that_read_the_same_are_told_apart() {
        let old = "## Köprü\nADA: Bir.\n\n## Köprü\nADA: İki.\n\n## Yol\n";
        let new = "## Köprü\nADA: İki.\n\n## Köprü\nADA: Bir.\n\n## Yol\n";
        let second = |s: &str| s.rfind("## Köprü").unwrap();
        assert_eq!(
            moved(old, new, &[0, second(old)]),
            [Some(second(new)), Some(0)]
        );
    }

    #[test]
    fn a_heading_keeps_its_id_as_the_play_is_written() {
        let all = [
            ("## Meydan", Some("## Meydan")),
            ("## Değirmen", Some("## Değirmen")),
            ("## Köprü", Some("## Köprü")),
        ];
        // Written above, between and below them.
        follows(&PLAY.replace("Kar\n\n", "Kar Masalı\nYazan: Ö\n\n"), &all);
        follows(&PLAY.replace("Kar.", "Kar yağıyor. 😀"), &all);
        follows(&format!("{PLAY}ADA: Son.\n"), &all);
        // Its own words changed.
        let new = PLAY.replace("## Değirmen", "## Eski değirmen — Gece");
        follows(
            &new,
            &[
                ("## Meydan", Some("## Meydan")),
                ("## Değirmen", Some("## Eski")),
                ("## Köprü", Some("## Köprü")),
            ],
        );
        // Two scenes changed places.
        let new = "Kar\n\n# Bir\n## Değirmen\n(Rüzgâr.)\n\n## Meydan\nADA: Kar.\n\n## Köprü\n";
        follows(new, &all);
        // One cut out, and one put in before it.
        let new = PLAY.replace("## Değirmen\n(Rüzgâr.)\n\n", "");
        follows(
            &new,
            &[("## Değirmen", None), ("## Köprü", Some("## Köprü"))],
        );
        follows(&PLAY.replace("## Değirmen", "## Han\n\n## Değirmen"), &all);
    }

    #[test]
    fn each_part_is_written_without_the_others() {
        let d = tempdir("dakt-disk");
        let path = d.join("kar.dakt");
        crate::file::write_play(&path, PLAY).unwrap();
        assert_eq!(crate::file::read(&path).unwrap(), PLAY);
        let id = Tied {
            at: at(PLAY, "## Köprü"),
            what: "k1".into(),
        };
        change(&path, |p| {
            p.data.ids.push(id);
            Ok(())
        })
        .unwrap();
        let mut side = Sidecar::load(&path).unwrap();
        side.colors.insert("k1".into(), "red".into());
        side.save(&path).unwrap();
        Notes::change(&path, |n| {
            n.list.push(Note {
                author: "Ada".into(),
                text: "Burası uzun.".into(),
                line: Some(5),
                ..Note::default()
            });
            Ok(())
        })
        .unwrap();
        crate::file::write_play(&path, &PLAY.replace("Kar\n", "Kar Masalı\n")).unwrap();
        assert_eq!(Sidecar::load(&path).unwrap(), side);
        assert_eq!(Notes::load(&path).unwrap().list[0].text, "Burası uzun.");
        let tex = load(&path).unwrap().tex();
        assert!(tex.text.contains("#sahne Köprü %@k1\n"), "{}", tex.text);
        // Nothing is left beside it.
        let left: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().collect();
        assert_eq!(left.len(), 1, "{left:?}");
        // The home screen has it with its scene's colour.
        let card = crate::library::read(&path, 150).unwrap();
        assert_eq!((card.title.as_str(), card.scenes), ("Kar Masalı", 3));
        assert_eq!(card.shape[2].1, "red");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Once given, its id is the play's; a copy is another play.
    #[test]
    fn a_play_is_itself_and_its_copy_is_not() {
        let d = tempdir("dakt-id");
        let path = d.join("kar.dakt");
        // Written before there were ids: read, it is left as it is.
        let old = Pack {
            text: PLAY.into(),
            ..Pack::default()
        };
        std::fs::write(&path, old.write().unwrap()).unwrap();
        change(&path, |_| Ok(())).unwrap();
        assert_eq!(load(&path).unwrap().id, "");
        crate::file::write_play(&path, "Kar\n").unwrap();
        let id = load(&path).unwrap().id;
        assert_eq!(id.len(), 32);
        crate::file::write_play(&path, PLAY).unwrap();
        assert_eq!(load(&path).unwrap().id, id);
        let copy = d.join("kar-2.dakt");
        crate::library::write_from(&path, &copy, PLAY).unwrap();
        let other = load(&copy).unwrap().id;
        assert!(other.len() == 32 && other != id);
        // What isn't an id is kept as something unknown.
        let mut odd = load(&path).unwrap();
        odd.id.clear();
        odd.rest.push(("id".into(), b"../kar".to_vec()));
        let back = Pack::read(&odd.write().unwrap()).unwrap();
        assert_eq!((back.id.as_str(), &back.rest), ("", &odd.rest));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_damaged_play_is_not_written_over() {
        let d = tempdir("dakt-bozuk");
        let path = d.join("kar.dakt");
        std::fs::write(&path, "yarım").unwrap();
        assert!(crate::file::write_play(&path, PLAY).is_err());
        assert!(Sidecar::default().save(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), "yarım".as_bytes());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn an_old_play_keeps_its_ids_in_the_tex() {
        let old = include_str!("../../../examples/ornek-oyun.tex").replace(
            "#sahne Dış, Meydan — Gece",
            "#sahne Dış, Meydan — Gece %@k7",
        );
        let (pack, _) = Pack::from_tex(&old, &Sidecar::default(), &Notes::default());
        assert_eq!(from_tex(&old).text, pack.text);
        let doc = crate::render::Doc::new(&pack.tex().text);
        let ids: Vec<_> = doc.outline.scenes.iter().map(|s| s.id.as_deref()).collect();
        assert_eq!(ids, [None, Some("k7"), None]);
    }

    fn tempdir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
}
