//! Two computers and a site, each a folder.
use super::*;
use crate::notes::{Note, Notes};
use crate::sidecar::Sidecar;
use crate::site::Site;
use std::cell::{Cell, RefCell};

const PLAY: &str = "Kar\nYazan: Ece\n\nKişiler:\nADA\nBARAN\n\n# Bir\n## Meydan\nADA: Kar.\nBARAN: Evet.\n\n## Köprü\nADA: Yol.\n";

struct Wire {
    site: Site,
    away: Cell<bool>,
    /// Done just before the next play is put there.
    meanwhile: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl Wire {
    fn up(&self) -> Result<(), Fault> {
        match self.away.get() {
            true => Err(Fault::Away("yok".into())),
            false => Ok(()),
        }
    }
}

impl Far for Wire {
    fn list(&self) -> Result<List, Fault> {
        self.up()?;
        Ok(self.site.list())
    }
    fn get(&self, id: &str) -> Result<Vec<u8>, Fault> {
        self.up()?;
        Ok(self.site.get(id)?)
    }
    fn put(&self, id: &str, had: &str, at: &str, bytes: &[u8]) -> Result<Put, Fault> {
        self.up()?;
        if let Some(f) = self.meanwhile.take() {
            f();
        }
        Ok(self.site.put(id, had, at, bytes)?)
    }
    fn archive(&self, id: &str, on: bool) -> Result<(), Fault> {
        self.up()?;
        Ok(self.site.archive(id, on)?)
    }
    fn erase(&self, id: &str) -> Result<(), Fault> {
        self.up()?;
        Ok(self.site.erase(id)?)
    }
}

struct World {
    root: PathBuf,
    wire: Wire,
    a: Near,
    b: Near,
}

fn world(name: &str) -> World {
    let root = std::env::temp_dir().join(format!("dactile-sync-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in ["site/plays", "a/plays", "b/plays"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    let root = file::real(&root).unwrap();
    let near = |who: &str| {
        let at = root.join(who);
        Near::new(
            &at.join("sync"),
            "https://oyun.example ece",
            at.join("plays"),
        )
    };
    World {
        wire: Wire {
            site: Site {
                plays: root.join("site/plays"),
                erased: root.join("site/share/silinen.txt"),
                shared: vec![root.join("site/project")],
            },
            away: Cell::new(false),
            meanwhile: RefCell::new(None),
        },
        a: near("a"),
        b: near("b"),
        root,
    }
}

impl World {
    fn go(&self, near: &Near) -> Round {
        near.round(&self.wire).unwrap()
    }

    /// Both, until there is nothing left to do.
    fn settle(&self) {
        for _ in 0..3 {
            self.go(&self.a);
            self.go(&self.b);
        }
        assert_eq!(self.go(&self.a), Round::default());
        assert_eq!(self.go(&self.b), Round::default());
    }

    fn done(self) {
        std::fs::remove_dir_all(&self.root).unwrap();
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    file::write_play(path, text).unwrap();
}

fn text(path: &Path) -> String {
    file::read(path).unwrap()
}

fn only(near: &Near) -> PathBuf {
    let all = library::files(&near.plays);
    assert_eq!(all.len(), 1, "{all:?}");
    all[0].clone()
}

#[test]
fn a_play_goes_to_the_site_and_to_the_other_computer() {
    let w = world("goes");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    assert_eq!(w.a.words(), [(kar.clone(), Word::Waiting)]);
    w.go(&w.a);
    assert_eq!(w.a.words(), [(kar.clone(), Word::Online)]);
    let came = w.go(&w.b).came;
    assert_eq!(came, [w.b.plays.join("kar/kar.dakt")]);
    assert_eq!(
        std::fs::read(&came[0]).unwrap(),
        std::fs::read(&kar).unwrap()
    );
    // Written there, it comes back; then nothing more goes either way.
    let new = PLAY.replace("Evet.", "Hayır.");
    write(&came[0], &new);
    w.go(&w.b);
    assert_eq!(w.go(&w.a).changed, std::slice::from_ref(&kar));
    assert_eq!(text(&kar), new);
    w.settle();
    // On the site itself too, by hand of its own editor.
    let there = w.wire.site.plays.join("kar/kar.dakt");
    write(&there, &new.replace("Yol.", "Yol uzun."));
    w.settle();
    assert!(text(&kar).contains("Yol uzun.") && text(&came[0]).contains("Yol uzun."));
    w.done();
}

#[test]
fn written_apart_it_is_merged_and_both_states_are_kept() {
    let w = world("apart");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    let other = only(&w.b);
    // Offline here.
    w.wire.away.set(true);
    write(&kar, &PLAY.replace("ADA: Kar.", "ADA: Kar yağıyor."));
    Notes::change(&kar, |n| {
        n.list.push(Note {
            text: "Burası uzun.".into(),
            line: Some(13),
            ..Note::default()
        });
        Ok(())
    })
    .unwrap();
    assert!(matches!(w.a.round(&w.wire), Err(Fault::Away(_))));
    assert_eq!(w.a.words()[0].1, Word::Waiting);
    w.wire.away.set(false);
    write(
        &other,
        &PLAY.replace("ADA: Yol.", "ADA: Yol uzun.\nBARAN: Gel."),
    );
    let mut side = Sidecar::load(&other).unwrap();
    side.wpm = Some(120);
    side.save(&other).unwrap();
    w.go(&w.b);
    let before = file::versions(&file::history_dir(&kar)).len();
    assert_eq!(w.go(&w.a).changed, std::slice::from_ref(&kar));
    assert_eq!(file::versions(&file::history_dir(&kar)).len(), before + 2);
    w.settle();
    let want = PLAY
        .replace("ADA: Kar.", "ADA: Kar yağıyor.")
        .replace("ADA: Yol.", "ADA: Yol uzun.\nBARAN: Gel.");
    for path in [&kar, &other] {
        assert_eq!(text(path), want);
        assert_eq!(Notes::load(path).unwrap().list.len(), 1);
        assert_eq!(Sidecar::load(path).unwrap().wpm, Some(120));
    }
    assert!(w.a.state().clashes.is_empty());
    // The same line on both: what is there is one of them, the other said.
    write(&kar, &want.replace("Gel.", "Benim."));
    write(&other, &want.replace("Gel.", "Onların."));
    w.go(&w.b);
    w.go(&w.a);
    let id = disk::id(&kar).unwrap();
    let clash = w.a.state().clashes[&id][0].clone();
    assert_eq!(
        (&*clash.mine, &*clash.now),
        ("BARAN: Benim.", "BARAN: Onların.")
    );
    disk::change(&kar, |p| clash.choose(p, &clash.mine)).unwrap();
    w.settle();
    assert!(text(&other).contains("BARAN: Benim."));
    w.done();
}

/// Written on the site between our looking and our sending.
#[test]
fn nothing_put_there_meanwhile_is_written_over() {
    let w = world("meanwhile");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    write(&kar, &PLAY.replace("Kar.", "Buz."));
    let there = w.wire.site.plays.join("kar/kar.dakt");
    let at = there.clone();
    *w.wire.meanwhile.borrow_mut() = Some(Box::new(move || {
        write(&at, &PLAY.replace("Yol.", "Yol uzun."))
    }));
    assert!(w.go(&w.a).again);
    assert!(text(&there).contains("Yol uzun.") && text(&there).contains("ADA: Kar."));
    w.settle();
    for p in [&there, &kar, &only(&w.b)] {
        assert!(text(p).contains("Yol uzun.") && text(p).contains("ADA: Buz."));
    }
    w.done();
}

/// Stopped after the play is written here and before the base is.
#[test]
fn a_round_cut_off_is_gone_on_with() {
    let w = world("cut");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    let id = disk::id(&kar).unwrap();
    let old = w.a.base(&id).unwrap();
    let other = only(&w.b);
    write(&kar, &PLAY.replace("Kar.", "Buz."));
    write(&other, &format!("{PLAY}BARAN: Son.\n"));
    w.go(&w.b);
    w.wire
        .site
        .put(&id, "", "", &std::fs::read(&kar).unwrap())
        .unwrap();
    w.go(&w.a);
    let merged = text(&kar);
    w.a.set_base(&id, &old).unwrap();
    w.settle();
    assert_eq!(text(&kar), merged);
    assert_eq!(text(&other), merged);
    assert!(w.a.state().clashes.is_empty());
    w.done();
}

#[test]
fn the_archive_goes_along_and_a_play_in_use_does_not() {
    let w = world("archive");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    let kept = archive::keep(&kar, &w.a.plays).unwrap();
    w.settle();
    assert!(library::files(&w.b.plays).is_empty());
    assert_eq!(archive::list(&w.b.plays).len(), 1);
    assert_eq!(archive::list(&w.wire.site.plays).len(), 1);
    archive::bring_back(&kept.at).unwrap();
    w.settle();
    assert!(archive::list(&w.wire.site.plays).is_empty());
    let other = only(&w.b);
    // Put away here, written on there: it stays.
    archive::keep(&kar, &w.a.plays).unwrap();
    w.go(&w.a);
    write(&other, &format!("{PLAY}BARAN: Son.\n"));
    w.settle();
    assert!(text(&only(&w.a)).contains("Son.") && other.exists());
    w.done();
}

#[test]
fn erased_everywhere_it_does_not_come_back() {
    let w = world("erase");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    let id = disk::id(&kar).unwrap();
    let other = only(&w.b);
    let kept = archive::keep(&kar, &w.a.plays).unwrap();
    // Out of reach: done as soon as it can be.
    w.a.erase(&kept.at).unwrap();
    assert!(archive::list(&w.a.plays).is_empty());
    let _ = w.go(&w.a);
    let list = w.wire.site.list();
    assert_eq!((list.plays.len(), &list.erased), (0, &vec![id.clone()]));
    // The other computer's copy is its own from now on, and written on it
    // still doesn't go.
    assert_eq!(w.go(&w.b).erased, std::slice::from_ref(&other));
    write(&other, &format!("{PLAY}BARAN: Son.\n"));
    w.settle();
    assert_eq!(w.b.words(), [(other.clone(), Word::Here(false))]);
    assert!(w.wire.site.list().plays.is_empty());
    let bytes = std::fs::read(&other).unwrap();
    assert_eq!(
        w.wire.site.put(&id, "", "kar.dakt", &bytes).unwrap(),
        Put::Erased
    );
    // Asked for by its writer, it goes there again, as a new play.
    w.b.send(&other, &w.wire).unwrap();
    w.settle();
    assert_eq!(w.b.words(), [(other.clone(), Word::Online)]);
    assert_ne!(disk::id(&other).unwrap(), id);
    assert_eq!(w.wire.site.list().plays.len(), 1);
    w.done();
}

#[test]
fn a_file_taken_away_by_hand_goes_nowhere() {
    let w = world("hand");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    std::fs::remove_file(&kar).unwrap();
    w.settle();
    assert!(!kar.exists());
    assert_eq!(w.wire.site.list().plays.len(), 1);
    // The folder itself gone: nothing is done at all.
    std::fs::remove_dir_all(&w.a.plays).unwrap();
    assert_eq!(w.go(&w.a), Round::default());
    assert!(!w.a.plays.exists());
    w.done();
}

#[test]
fn what_is_here_alone_stays_here_until_it_is_let_go() {
    let w = world("here");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    let id = disk::id(&kar).unwrap();
    w.a.set_here(&id, true).unwrap();
    w.settle();
    assert!(w.wire.site.list().plays.is_empty());
    assert_eq!(w.a.words(), [(kar, Word::Here(false))]);
    w.a.set_here(&id, false).unwrap();
    w.settle();
    only(&w.b);
    w.done();
}

#[test]
fn two_files_of_one_play_are_not_merged() {
    let w = world("twins");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    // Copied by hand, and written on.
    let copy = w.a.plays.join("kar/kar - kopya.dakt");
    std::fs::copy(&kar, &copy).unwrap();
    write(&copy, &PLAY.replace("Kar.", "Kopya."));
    w.settle();
    assert_eq!(text(&only(&w.b)), PLAY);
    assert!(w.a.words().contains(&(copy.clone(), Word::Twin)));
    // Said to be a play of its own, it goes as one.
    disk::new_play(&copy).unwrap();
    w.settle();
    assert_eq!(library::files(&w.b.plays).len(), 2);
    w.done();
}

/// Linked anew, with nothing known of what they had in common.
#[test]
fn a_copy_put_on_the_site_by_hand_is_the_same_play() {
    let w = world("by-hand");
    let site = &w.wire.site.plays;
    // Copied before there were ids: each side gives its own.
    let (here, there) = (w.a.plays.join("kar/kar.dakt"), site.join("kar/kar.dakt"));
    let (deniz, theirs) = (w.a.plays.join("deniz.dakt"), site.join("deniz.dakt"));
    for (path, text) in [
        (&here, PLAY.to_string()),
        (&there, PLAY.to_string()),
        (&deniz, PLAY.replace("Kar.", "Deniz.")),
        (&theirs, PLAY.replace("Kar.", "Deniz, sonra.")),
    ] {
        write(path, &text);
        disk::new_play(path).unwrap();
    }
    w.settle();
    let id = disk::id(&there).unwrap();
    assert_eq!(disk::id(&here).unwrap(), id);
    // The two that differ are two plays, on every side.
    assert_eq!(library::files(&w.a.plays).len(), 3);
    assert_eq!(library::files(site).len(), 3);
    // From here on it is kept in step.
    write(&here, &PLAY.replace("Evet.", "Hayır."));
    w.settle();
    assert_eq!(text(&there), text(&here));
    w.done();
}

#[test]
fn with_nothing_in_common_both_are_kept() {
    let w = world("split");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    std::fs::remove_dir_all(&w.a.dir).unwrap();
    // The same on both: gone on with.
    assert_eq!(w.go(&w.a), Round::default());
    std::fs::remove_dir_all(&w.a.dir).unwrap();
    write(&kar, &PLAY.replace("Kar.", "Buz."));
    let round = w.go(&w.a);
    assert_eq!((round.split.len(), round.came.len()), (1, 1));
    assert_eq!(text(&round.came[0]), PLAY);
    assert!(text(&kar).contains("Buz."));
    w.settle();
    assert_eq!(library::files(&w.b.plays).len(), 2);
    w.done();
}

#[test]
fn a_play_shared_there_is_left_to_its_room() {
    let w = world("shared");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    w.settle();
    let project = w.root.join("site/project/kar");
    std::fs::create_dir_all(&project).unwrap();
    let there = w.wire.site.plays.join("kar/kar.dakt");
    std::fs::rename(&there, project.join("kar.dakt")).unwrap();
    write(&kar, &PLAY.replace("Kar.", "Buz."));
    w.settle();
    assert_eq!(text(&project.join("kar.dakt")), PLAY);
    let words = w.a.words();
    let [(path, Word::Shared(at))] = &words[..] else {
        panic!("{words:?}");
    };
    assert_eq!((path, Path::new(at)), (&kar, &*project.join("kar.dakt")));
    w.done();
}

#[test]
fn a_draft_goes_beside_its_play_and_a_begun_page_does_not_go() {
    let w = world("draft");
    let kar = w.a.plays.join("kar/kar.dakt");
    write(&kar, PLAY);
    let draft = w.a.plays.join("kar/kar-0.2.dakt");
    write(&draft, PLAY);
    let mut side = Sidecar::load(&draft).unwrap();
    side.parent = Some("kar.dakt".into());
    side.save(&draft).unwrap();
    w.settle();
    assert!(w.b.plays.join("kar/kar-0.2.dakt").exists());
    assert_eq!(w.wire.site.list().plays.len(), 2);
    w.done();
}

#[test]
fn a_name_from_the_site_stays_among_the_plays() {
    let w = world("names");
    let mut pack = Pack {
        text: PLAY.into(),
        ..Pack::default()
    };
    pack.id = "b".repeat(32);
    let bytes = pack.write().unwrap();
    for at in [
        "../../dis.dakt",
        "/etc/dis.dakt",
        "",
        "..",
        ".arsiv/x.dakt",
        "a/b/c/d.tex",
    ] {
        let to = put_new(&w.a.plays, at, &bytes).unwrap();
        let to = file::real(&to).unwrap();
        assert!(to.starts_with(&w.a.plays), "{at}: {}", to.display());
        assert!(!archive::is_in(&to) && disk::is(&to), "{at}");
    }
    w.done();
}
