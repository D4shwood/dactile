use super::*;
use crate::sidecar::{Casting, Thread};

const PLAY: &str = "Kar\n\n# Bir\n## Meydan\nADA: Kar.\nBARAN: Evet.\n\n## Değirmen\n(Rüzgâr.)\nADA: Evet.\n\n## Köprü\nCEM: Yol.\n";

fn play(text: &str) -> Pack {
    Pack {
        id: "a".repeat(32),
        text: text.into(),
        ..Pack::default()
    }
}

fn texts(mine: &str, theirs: &str) -> Merged {
    let out = merge(&play(PLAY), &play(mine), &play(theirs)).unwrap();
    // The other way round it is the same but for which is whose.
    let back = merge(&play(PLAY), &play(theirs), &play(mine)).unwrap();
    assert_eq!(out.clashes.len(), back.clashes.len());
    if out.clashes.is_empty() {
        assert_eq!(out.pack.text, back.pack.text);
    }
    out
}

fn ids(p: &mut Pack, what: &[(&str, &str)]) {
    for (heading, id) in what {
        p.data.ids.push(Tied {
            at: p.text.find(heading).unwrap(),
            what: (*id).into(),
        });
    }
}

fn id_at<'a>(p: &'a Pack, heading: &str) -> &'a str {
    let at = p.text.find(heading).unwrap();
    let found = p.data.ids.iter().find(|t| t.at == at);
    found.map_or("", |t| &t.what)
}

#[test]
fn what_each_wrote_is_there() {
    let mine = PLAY.replace("ADA: Kar.", "ADA: Kar yağıyor.\nBARAN: Bak.");
    let theirs = PLAY
        .replace("CEM: Yol.", "CEM: Yol uzun.")
        .replace("Kar\n\n", "Kar\nYazan: Ece\n\n");
    let out = texts(&mine, &theirs);
    assert!(out.clashes.is_empty());
    let want = mine
        .replace("CEM: Yol.", "CEM: Yol uzun.")
        .replace("Kar\n\n", "Kar\nYazan: Ece\n\n");
    assert_eq!(out.pack.text, want);
}

/// Speeches follow each other with no line between.
#[test]
fn lines_next_to_each_other_are_two_changes() {
    let out = texts(
        &PLAY.replace("ADA: Kar.", "ADA: Kar yağıyor.\nCEM: Hani?"),
        &PLAY.replace("BARAN: Evet.", "BARAN: Hayır."),
    );
    assert!(out.clashes.is_empty(), "{:?}", out.clashes);
    assert!(
        out.pack
            .text
            .contains("ADA: Kar yağıyor.\nCEM: Hani?\nBARAN: Hayır.\n")
    );
    // One changed both, the other the second of them.
    let out = texts(
        &PLAY.replace("Kar.\nBARAN: Evet.", "Buz.\nBARAN: Tamam."),
        &PLAY.replace("BARAN: Evet.", "BARAN: Hayır."),
    );
    assert!(out.pack.text.contains("ADA: Buz.\nBARAN: Hayır.\n"));
    assert_eq!(out.clashes.len(), 1);
    assert_eq!(out.clashes[0].mine, "BARAN: Tamam.");
}

#[test]
fn the_same_line_is_shown_side_by_side_and_chosen() {
    let mine = PLAY.replace("ADA: Kar.", "ADA: Mine.");
    let theirs = PLAY.replace("ADA: Kar.", "ADA: Theirs.");
    let out = texts(&mine, &theirs);
    assert_eq!(out.pack.text, theirs);
    let clash = &out.clashes[0];
    assert_eq!(clash.place, Place::Text(4));
    assert_eq!(
        (&*clash.mine, &*clash.theirs, &*clash.now),
        ("ADA: Mine.", "ADA: Theirs.", "ADA: Theirs.")
    );
    // Written on above it meanwhile.
    let mut pack = play(&theirs.replace("Kar\n\n", "Kar\nYazan: Ece\n\n"));
    assert!(clash.choose(&mut pack, &clash.mine).unwrap());
    assert_eq!(pack.text, mine.replace("Kar\n\n", "Kar\nYazan: Ece\n\n"));
    // It is not there any more.
    let was = pack.clone();
    assert!(!clash.choose(&mut pack, "ADA: Üç.").unwrap());
    assert_eq!(pack, was);
}

#[test]
fn both_going_on_from_the_end_are_both_there() {
    let mine = format!("{PLAY}ADA: Benim.\n");
    let theirs = format!("{PLAY}ADA: Onların.\nCEM: Onların.\n");
    let out = texts(&mine, &theirs);
    assert_eq!(out.pack.text, format!("{theirs}ADA: Benim.\n"));
    let clash = &out.clashes[0];
    let mut pack = out.pack.clone();
    assert!(clash.choose(&mut pack, &clash.mine).unwrap());
    assert_eq!(pack.text, mine);
    // The same words from both are there once.
    assert_eq!(texts(&mine, &mine).pack.text, mine);
}

/// Taken out by one while the other writes in it: nothing written is lost.
#[test]
fn a_scene_cut_and_written_in() {
    let scene = "## Değirmen\n(Rüzgâr.)\nADA: Evet.\n\n";
    let cut = PLAY.replace(scene, "");
    let written = PLAY.replace("(Rüzgâr.)", "(Rüzgâr diner.)");
    for (mine, theirs) in [(&cut, &written), (&written, &cut)] {
        let out = texts(mine, theirs);
        assert_eq!(out.pack.text, written);
        assert_eq!(out.clashes.len(), 1);
        let mut pack = out.pack;
        assert!(out.clashes[0].choose(&mut pack, "").unwrap());
        assert_eq!(pack.text, cut);
    }
    // Cut by one and left alone by the other, it goes.
    let elsewhere = PLAY.replace("CEM: Yol.", "CEM: Yol uzun.");
    assert_eq!(
        texts(&cut, &elsewhere).pack.text,
        elsewhere.replace(scene, "")
    );
}

#[test]
fn a_scene_moved_keeps_its_colour_given_elsewhere() {
    let mut base = play(PLAY);
    ids(&mut base, &[("## Değirmen", "k1")]);
    let mut mine = base.clone();
    mine.set_text(
        "Kar\n\n# Bir\n## Değirmen\n(Rüzgâr.)\nADA: Evet.\n\n## Meydan\nADA: Kar.\nBARAN: Evet.\n\n## Köprü\nCEM: Yol.\n",
    );
    let mut theirs = base.clone();
    theirs.data.play.colors.insert("k1".into(), "red".into());
    theirs.set_text(&PLAY.replace("CEM: Yol.", "CEM: Yol uzun."));
    let out = merge(&base, &mine, &theirs).unwrap();
    assert!(out.pack.text.contains("CEM: Yol uzun."));
    assert_eq!(id_at(&out.pack, "## Değirmen"), "k1");
    assert_eq!(out.pack.data.play.colors["k1"], "red");
}

/// Each gave its next id to another scene.
#[test]
fn new_ids_that_are_the_same_are_told_apart() {
    let base = play(PLAY);
    let mut mine = play(&PLAY.replace("ADA: Kar.", "ADA: Buz."));
    ids(&mut mine, &[("## Meydan", "k1"), ("## Köprü", "k2")]);
    let side = &mut mine.data.play;
    side.summaries.insert("k1".into(), "Meydan benim.".into());
    side.summaries.insert("k2".into(), "Köprü benim.".into());
    let mut theirs = play(&PLAY.replace("## Köprü", "## Köprü — Gece"));
    ids(&mut theirs, &[("## Köprü", "k1")]);
    theirs.data.play.colors.insert("k1".into(), "blue".into());
    let out = merge(&base, &mine, &theirs).unwrap();
    let (square, bridge) = (id_at(&out.pack, "## Meydan"), id_at(&out.pack, "## Köprü"));
    assert_eq!(bridge, "k1");
    assert!(!square.is_empty() && square != bridge);
    let side = &out.pack.data.play;
    assert_eq!(side.summaries[square], "Meydan benim.");
    assert_eq!(side.summaries[bridge], "Köprü benim.");
    assert_eq!(side.colors.len(), 1);
    assert_eq!(side.colors["k1"], "blue");
}

#[test]
fn notes_go_by_their_ids() {
    let note = |id: &str, text: &str, line: usize| Note {
        id: id.into(),
        text: text.into(),
        line: Some(line),
        ..Note::default()
    };
    let mut base = play(PLAY);
    base.notes.list = vec![
        note("nbir", "Uzun.", 5),
        note("niki", "Kısa.", 13),
        note("nuc", "Gitti.", 9),
    ];
    let reply = |who: &str| Reply {
        author: who.into(),
        text: "Olur.".into(),
    };
    let mut mine = base.clone();
    mine.set_text(&PLAY.replace("Kar\n\n", "Kar\nYazan: Ece\n\n"));
    mine.notes.list[0].replies.push(reply("Ada"));
    mine.notes.list[1].text = "Benim.".into();
    mine.notes.list.remove(2);
    mine.notes.list.push(note("nyeni", "Yeni.", 14));
    let mut theirs = base.clone();
    theirs.notes.list[0].replies.push(reply("Cem"));
    theirs.notes.list[0].state = crate::notes::State::Done;
    theirs.notes.list[1].text = "Onların.".into();
    let out = merge(&base, &mine, &theirs).unwrap();
    let n = &out.pack.notes.list;
    assert_eq!(n.len(), 3);
    assert_eq!((n[0].replies.len(), n[0].line), (2, Some(6)));
    assert_eq!(n[0].state, crate::notes::State::Done);
    assert_eq!((&*n[1].text, n[1].line), ("Onların.", Some(14)));
    assert_eq!((&*n[2].text, n[2].line), ("Yeni.", Some(14)));
    assert_eq!(out.clashes.len(), 1);
    let mut pack = out.pack.clone();
    assert!(out.clashes[0].choose(&mut pack, "Benim.").unwrap());
    assert_eq!(pack.notes.list[1].text, "Benim.");
    // One deleted there and answered here stays.
    theirs.notes.list.remove(0);
    let out = merge(&base, &mine, &theirs).unwrap();
    assert!(out.pack.notes.find("nbir").is_some());
}

#[test]
fn the_board_and_the_settings_go_field_by_field() {
    let mut base = play(PLAY);
    ids(&mut base, &[("## Meydan", "k1"), ("## Köprü", "k2")]);
    let side = &mut base.data.play;
    side.words = vec!["değirmen".into()];
    side.castings = vec![Casting {
        name: "Z".into(),
        actors: [("ADA".to_string(), "Deniz".to_string())].into(),
    }];
    side.corkboard.cards.insert("k1".into(), [0, 0]);
    let mut mine = base.clone();
    let side = &mut mine.data.play;
    side.words.push("kar".into());
    side.wpm = Some(120);
    side.summaries.insert("k1".into(), "Benim.".into());
    side.castings[0].actors.insert("CEM".into(), "Ece".into());
    side.castings.push(Casting {
        name: "B".into(),
        ..Casting::default()
    });
    side.casting = 1;
    side.corkboard.cards.clear();
    let hung = |text: &str| crate::sidecar::Note {
        text: text.into(),
        pos: [1, 2],
    };
    side.corkboard.notes.insert("note:1".into(), hung("Benim."));
    side.corkboard.threads.push(Thread {
        a: "k2".into(),
        b: "note:1".into(),
        ..Thread::default()
    });
    mine.data.look.clean = true;
    let mut theirs = base.clone();
    let side = &mut theirs.data.play;
    side.words = vec!["üç".into(), "buz".into()];
    side.summaries.insert("k1".into(), "Onların.".into());
    side.castings[0].actors.insert("ADA".into(), "Baran".into());
    side.corkboard.cards.insert("k2".into(), [5, 5]);
    side.corkboard
        .notes
        .insert("note:1".into(), hung("Onların."));
    theirs.data.look.font = "Literata".into();
    let out = merge(&base, &mine, &theirs).unwrap();
    let side = &out.pack.data.play;
    assert_eq!(side.words, ["üç", "buz", "kar"]);
    assert_eq!(side.wpm, Some(120));
    assert_eq!(side.castings[0].actors["ADA"], "Baran");
    assert_eq!(side.castings[0].actors["CEM"], "Ece");
    assert_eq!(side.current().unwrap().name, "B");
    let board = &side.corkboard;
    assert_eq!(board.cards, [("k2".to_string(), [5, 5])].into());
    assert_eq!(board.notes["note:1"].text, "Onların.");
    assert_eq!(board.notes["note:2"].text, "Benim.");
    assert_eq!(board.threads[0].b, "note:2");
    let look = &out.pack.data.look;
    assert!(look.clean && look.font == "Literata");
    // The summary is the one thing to choose.
    assert_eq!(out.clashes.len(), 1);
    let mut pack = out.pack.clone();
    assert!(out.clashes[0].choose(&mut pack, "Benim.").unwrap());
    assert_eq!(pack.data.play.summaries["k1"], "Benim.");
    assert_eq!(pack.data.play.corkboard, out.pack.data.play.corkboard);
    // It is a file as any other.
    pack.data.format = 1;
    assert_eq!(Pack::read(&pack.write().unwrap()).unwrap(), pack);
}

/// A note moved on the board by one and taken down by the other is whole.
#[test]
fn a_pin_taken_down_and_moved_stays_whole() {
    let mut base = play(PLAY);
    let hung = crate::sidecar::Note {
        text: "Kar.".into(),
        pos: [0, 0],
    };
    base.data.play.corkboard.notes = [("note:1".to_string(), hung)].into();
    let mut mine = base.clone();
    mine.data.play.corkboard.notes.clear();
    let mut theirs = base.clone();
    let there = &mut theirs.data.play.corkboard.notes;
    there.get_mut("note:1").unwrap().pos = [9, 9];
    let out = merge(&base, &mine, &theirs).unwrap();
    assert_eq!(out.pack, theirs);
}

#[test]
fn what_is_put_away_stays_put_away() {
    let away = |text: &str, at: usize| Tied {
        at,
        what: text.into(),
    };
    let mut base = play(PLAY);
    base.data.shelved = vec![away("## Eski\nADA: Eski.\n", 5)];
    let mut mine = base.clone();
    mine.set_text(&PLAY.replace("## Köprü\nCEM: Yol.\n", ""));
    let end = mine.text.len();
    mine.data.shelved.push(away("## Köprü\nCEM: Yol.\n", end));
    let mut theirs = base.clone();
    theirs.data.shelved.clear();
    theirs.set_text(&PLAY.replace("ADA: Kar.", "ADA: Kar yağıyor."));
    let out = merge(&base, &mine, &theirs).unwrap();
    assert_eq!(out.pack.data.shelved.len(), 1);
    let t = &out.pack.data.shelved[0];
    assert!(t.what.contains("Köprü") && t.at == out.pack.text.len());
}

/// Written at random on both sides, no line of either is lost, and every
/// place in it is one.
#[test]
fn nothing_written_is_lost() {
    let mut seed = 7u64;
    let mut dice = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    for round in 0..400 {
        let base: Vec<String> = (0..dice(30))
            .map(|i| match dice(5) {
                0 => String::new(),
                1 => "ADA: Evet.".into(),
                2 => format!("## Yer {i}"),
                _ => format!("CEM: {i}."),
            })
            .collect();
        let mut write = |who: &str| {
            let mut v = base.clone();
            for k in 0..dice(6) {
                let at = dice(v.len() + 1);
                match dice(3) {
                    0 => v.insert(at, format!("{who}: {k}.")),
                    1 if at < v.len() => v[at] = format!("{who}: {k}, yeniden."),
                    _ if at < v.len() => drop(v.remove(at)),
                    _ => {}
                }
            }
            v
        };
        let (mine, theirs) = (write("ECE"), write("DENİZ"));
        let (from, to) = (base.join("\n"), mine.join("\n"));
        let mut made = from.clone();
        for (range, words) in changes(&from, &to).into_iter().rev() {
            made.replace_range(range, &words);
        }
        assert_eq!(made, to, "{round}: {from:?}");
        let mut packs = [&base, &mine, &theirs].map(|v| play(&v.join("\n")));
        for p in &mut packs {
            let places: Vec<usize> = p.text.match_indices("## Yer").map(|(i, _)| i).collect();
            for (n, at) in places.into_iter().enumerate() {
                let what = format!("k{n}");
                p.data.ids.push(Tied { at, what });
            }
        }
        let out = merge(&packs[0], &packs[1], &packs[2]).unwrap();
        let said: Vec<&str> = out
            .pack
            .text
            .lines()
            .chain(out.clashes.iter().flat_map(|c| c.mine.lines()))
            .collect();
        for line in mine.iter().chain(&theirs) {
            if !base.contains(line) {
                assert!(said.contains(&line.as_str()), "{round}: {line}");
            }
        }
        let mut names = std::collections::HashSet::new();
        for t in &out.pack.data.ids {
            assert!(out.pack.text[t.at..].starts_with("## "), "{round}");
            assert!(names.insert(&t.what), "{round}: {} twice", t.what);
        }
        for c in &out.clashes {
            let Place::Text(line) = c.place else { panic!() };
            let there = out.pack.text.split('\n').skip(line);
            let there: Vec<&str> = there.take(c.now.split('\n').count()).collect();
            assert_eq!(there.join("\n"), c.now, "{round}");
        }
    }
}
