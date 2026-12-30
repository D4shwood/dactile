use super::*;
use crate::typst;

const OLD: &str = include_str!("../../../examples/ornek-oyun.tex");

/// What a play prints, whoever's aliases it uses: the Typst source without
/// the marks of where one run of words ends and the next begins.
fn printed(tex: &str) -> String {
    let made = typst::source(tex);
    let doc = crate::render::Doc::new(tex);
    let mut out = made
        .source
        .split("#show: play.with")
        .nth(1)
        .unwrap_or_default()
        .to_string();
    for c in &doc.cast.characters {
        out = out.replace(&format!("\"{}\"", c.alias), &format!("\"@{}\"", c.script));
    }
    out.replace("\"];[#\"", "")
        .replace("\"];{[#\"", "")
        .replace("{[#\" \"];", "{")
        .replace("\"];}})", "\"];})")
}

#[test]
fn the_example_reads_as_it_is_written() {
    let c = from_tex(OLD);
    assert_eq!(c.left, []);
    assert!(!c.text.contains('\\'), "{}", c.text);
    assert!(
        c.text.starts_with("Kar Masalı\nYazan: Örnek Yazar\n"),
        "{}",
        c.text
    );
    for line in [
        "SELİN* (Selin) — Köy öğretmeni",
        "OZAN (Ozan Usta) — Değirmenci, Selin'in amcası",
        "Köylüler:\n  KADIN (Birinci Kadın)\n  ÇOBAN\n",
        "(HERKES)",
        "# Kar Yağarken",
        "## İç, Değirmen — Akşam",
        "(Işıklar yavaşça açılır. Değirmen taşı durmuştur.)",
        "> Karlı bir dağ köyü. Pencereden ışık sızar. <",
        "OZAN: Durdu kızım. (elini taşa koyar) Soğuk her şeyi durdurur.",
        "SELİN: Ama Ozan Usta bu kış başka türlü diyordu.",
        "_Hiç_ hatırlamıyorum.",
        "(Selin, Ozan Usta Birbirlerine bakarlar.)",
        "SELİN: Добрый вечер, dedi yolcu, good evening.",
        "## [2.1]",
    ] {
        assert!(c.text.contains(line), "{line}\n---\n{}", c.text);
    }
}

#[test]
fn it_prints_as_it_did() {
    let c = from_tex(OLD);
    let new = to_tex(&c.text, &c.look);
    pretty(&printed(OLD), &printed(&new.text));
    assert_eq!(typst::source(&new.text).left, []);
}

fn pretty(a: &str, b: &str) {
    for (x, y) in a.lines().zip(b.lines()) {
        assert_eq!(x, y);
    }
    assert_eq!(a.lines().count(), b.lines().count());
}

#[test]
fn converting_again_changes_nothing() {
    let c = from_tex(OLD);
    let again = from_tex(&to_tex(&c.text, &c.look).text);
    assert_eq!(again.text, c.text);
    assert_eq!(again.look, c.look);
}

fn kinds(text: &str) -> Vec<String> {
    let p = read(text);
    let of = |r: &std::ops::Range<usize>| text[r.clone()].to_string();
    p.blocks
        .iter()
        .filter_map(|b| {
            Some(match &b.kind {
                Kind::Title { text } => format!("title {}", of(text)),
                Kind::Line { who, text } => format!("{}: {}", p.people[*who].name, of(text)),
                Kind::Asks { name, text } => format!("? {} {}", of(name), of(text)),
                Kind::Action { text, open } => {
                    format!("({}{}", of(text), if *open { "" } else { ")" })
                }
                Kind::Stage { text, right } => format!("> {} {right}", of(text)),
                Kind::Prose { text } => format!("prose {}", of(text)),
                Kind::Act { title } => format!("act {}", of(title)),
                Kind::Scene { place, .. } => format!("scene {}", of(place)),
                Kind::Section { title, .. } => format!("section {}", of(title)),
                _ => return None,
            })
        })
        .collect()
}

#[test]
fn only_who_is_in_the_cast_speaks() {
    let text = "Kar\n\nKişiler:\nADA\nBARAN — Usta\n\n## Ev\nADA: Geldin mi?\nBaran: Geldim.\n\
                devam\n(Durur.)\n\nNot: kar yağacak\nKEMAL: Ben de.\n";
    assert_eq!(
        kinds(text),
        [
            "title Kar",
            "scene Ev",
            "ADA: Geldin mi?",
            "BARAN: Geldim.\ndevam",
            "(Durur.)",
            "prose Not: kar yağacak",
            "? KEMAL Ben de.",
        ]
    );
}

#[test]
fn a_page_may_start_with_anything() {
    assert_eq!(kinds(""), Vec::<String>::new());
    assert_eq!(kinds("(Işık.)"), ["(Işık.)"]);
    assert_eq!(kinds("(Işık"), ["(Işık"]);
    assert_eq!(kinds("## Ev\nBir."), ["scene Ev", "prose Bir."]);
    assert_eq!(kinds("# Önsöz: Kar üstüne"), ["section Kar üstüne"]);
    assert_eq!(
        kinds("Ad\n\nBir\n\nİki"),
        ["title Ad", "prose Bir", "prose İki"]
    );
}

#[test]
fn nobody_is_lost_from_a_direction() {
    let text = "Kişiler:\nADA\nBARAN\nCEM\n\n(Ada, Baran bakışırlar.)\n(Ada, Baran, sonra Cem girer.)\n(ADA ile CEM girerler.)\n(Ada'nın sesi.)\n";
    let t = to_tex(text, &Look::default()).text;
    for line in [
        "\\addo\\bado bakışırlar.",
        "\\action{Ada, Baran, sonra Cem girer.}",
        "\\girer{ad,ce}",
        "\\action{Ada'nın sesi.}",
    ] {
        assert!(t.contains(line), "{line}\n{t}");
    }
}

#[test]
fn directions_and_asides_may_run_over_lines() {
    let text = "Kişiler:\nADA\n\nADA: Bir (susar,\nsonra güler) iki\n\n(Kapı\naçılır (yavaşça).)\nADA: Üç\n  (dört)\n";
    assert_eq!(
        kinds(text),
        [
            "ADA: Bir (susar,\nsonra güler) iki",
            "(Kapı\naçılır (yavaşça).)",
            "ADA: Üç\n  (dört)"
        ]
    );
}

#[test]
fn marks_inside_a_line() {
    let of = |s: &str| {
        inline(s, 0..s.len(), true)
            .into_iter()
            .map(|p| {
                format!("{:?}", p.kind)
                    .split(' ')
                    .next()
                    .unwrap_or_default()
                    .to_string()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        of("*a* **b** _c_ (d) ^[e]")
            .iter()
            .filter(|k| *k != "Text")
            .count(),
        5
    );
    assert_eq!(of("***a***"), ["Bold"]);
    assert_eq!(of("*a **b** c*"), ["Italic"]);
    assert_eq!(of("2 * 3 * 4 snake_case_ad ( ^ ["), ["Text"]);
    assert_eq!(of("\\*a\\*"), ["Letter", "Text", "Letter"]);
    assert_eq!(plain("*a* \\*b ^[c]d"), "a *b d");
}

#[test]
fn nothing_typed_reaches_tex_as_a_command() {
    let text = "Kişiler:\nADA\n\nADA: \\input{x} 50% #1 $a$ {b} a--b ~ ^ [c]\n";
    let t = to_tex(text, &Look::default()).text;
    let line = t.lines().find(|l| l.starts_with("\\ad ")).unwrap();
    assert_eq!(
        line,
        "\\ad \\textbackslash{}input\\{x\\} 50\\% \\#1 \\$a\\$ \\{b\\} a-{}-b \\~{} \\^{} [c]"
    );
}

#[test]
fn each_line_of_tex_knows_the_plays() {
    let text = "Ad\n\nKişiler:\nADA\n\n## Ev\nADA: Bir\niki\n(Işık.)\n";
    let t = to_tex(text, &Look::default());
    let of = |s: &str| {
        let i = t.text.lines().position(|l| l.contains(s)).unwrap();
        t.lines[i]
    };
    assert_eq!(t.text.lines().count(), t.lines.len());
    assert_eq!(of("\\title"), Some(0));
    assert_eq!(of("#sahne"), Some(5));
    assert_eq!(of("Bir"), Some(6));
    assert_eq!(of("iki"), Some(7));
    assert_eq!(of("Işık"), Some(8));
    assert_eq!(of("\\kisiler"), None);
}

#[test]
fn what_a_play_leaves_beside_it() {
    let tex = "\\documentclass{tiyatro}\n\\usepackage{tikz}\n\\karakter{ADA}{ad}\n\\begin{document}\n\
               #sahne Ev %@k3\n% burayı uzat\n\\ad (Bir) Not: \\rotatebox iki.\n\n%~ #sahne Yol\n%~ \\ad Üç.\n\n\\end{document}\n";
    let c = from_tex(tex);
    assert!(c.text.contains("## Ev\nADA: \\(Bir\\) Not: "), "{}", c.text);
    assert_eq!(c.ids, [(c.text.find("## Ev").unwrap(), "k3".to_string())]);
    assert_eq!(c.remarks[0].1, "burayı uzat");
    assert_eq!(c.shelved[0].1, "## Yol\nADA: Üç.");
    let names: Vec<&str> = c.left.iter().map(|(w, _)| w.as_str()).collect();
    assert_eq!(names, ["\\usepackage{tikz}", "\\rotatebox"]);
    assert!(c.look.without_cast);
}

#[test]
fn a_pack_holds_the_whole_play() {
    let mut side = crate::sidecar::Sidecar {
        wpm: Some(140),
        ..Default::default()
    };
    side.cards.insert(
        "se".into(),
        crate::sidecar::Card {
            wants: "Karın dinmesini".into(),
            ..Default::default()
        },
    );
    side.colors.insert("k3".into(), "teal".into());
    let old = OLD.replacen("— Akşam", "— Akşam %@k3", 1);
    let line = old.lines().position(|l| l.contains("Kim o?")).unwrap() + 1;
    let notes =
        crate::notes::Notes::parse(&format!("- [ ] {line} · **Deniz** · “Kim o?” uzasın\n"));
    let (mut pack, left) = Pack::from_tex(&old, &side, &notes);
    assert_eq!(left, []);
    assert_eq!(pack.data.play.cards["SELİN"].wants, "Karın dinmesini");
    let new = pack.notes.list[0].line.unwrap();
    assert_eq!(pack.text.lines().nth(new - 1), Some("SELİN: Kim o?"));
    let id = &pack.data.ids[0];
    assert_eq!(id.what, "k3");
    assert!(pack.text[id.at..].starts_with("## İç, Değirmen"));

    pack.rest.push(("history/1.txt".into(), b"eski".to_vec()));
    let bytes = pack.write().unwrap();
    let again = Pack::read(&bytes).unwrap();
    assert_eq!(again.text, pack.text);
    assert_eq!(again.data, pack.data);
    assert_eq!(again.rest, pack.rest);
    assert_eq!(again.notes.list[0].text, pack.notes.list[0].text);
    // Written again it is the same file.
    assert_eq!(again.write().unwrap(), bytes);
    // The text can be read out of the file without unpacking it.
    let whole = pack.text.as_bytes();
    assert!(bytes.windows(whole.len()).any(|w| w == whole));
}

#[test]
fn a_file_that_isnt_a_play_says_so() {
    assert!(Pack::read(b"").is_err());
    assert!(Pack::read(b"PK not really").is_err());
    let mut newer = Pack::default();
    newer.data.format = 9;
    // What this Dactile writes is of its own format.
    assert!(Pack::read(&newer.write().unwrap()).is_ok());
}

#[test]
fn a_play_opens_though_what_is_beside_it_is_damaged() {
    use std::io::Write;
    let build = |data: &str| {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        z.start_file("play.txt", o).unwrap();
        z.write_all("Kar\n".as_bytes()).unwrap();
        z.start_file("play.toml", o).unwrap();
        z.write_all(data.as_bytes()).unwrap();
        z.finish().unwrap().into_inner()
    };
    let p = Pack::read(&build("= bozuk =")).unwrap();
    assert_eq!(p.text, "Kar\n");
    assert_eq!(
        p.rest,
        [("play.toml.bozuk".to_string(), b"= bozuk =".to_vec())]
    );
    assert!(Pack::read(&build("format = 9")).is_err());
}

/// Real plays, read only and outside the repository, each converted and
/// printed again (`DACTILE_REAL_PLAYS=<folder> cargo test -p dactile --lib
/// real_plays_convert -- --ignored --nocapture`). It names no play: only how
/// much differs, and what TeX has no place in the new format.
#[test]
#[ignore]
fn real_plays_convert() {
    let root = std::env::var_os("DACTILE_REAL_PLAYS").expect("DACTILE_REAL_PLAYS");
    let mut dirs = vec![std::path::PathBuf::from(root)];
    let mut n = 0;
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p);
                continue;
            }
            let Some(old) = std::fs::read_to_string(&p)
                .ok()
                .filter(|t| t.contains("{tiyatro}") && p.extension().is_some_and(|x| x == "tex"))
            else {
                continue;
            };
            n += 1;
            let side = crate::sidecar::Sidecar::load(&p).unwrap_or_default();
            let notes = crate::notes::Notes::load(&p).unwrap_or_default();
            let had = notes.list.len();
            let (pack, left) = Pack::from_tex(&old, &side, &notes);
            let new = pack.tex().text;
            let (a, b) = (printed(&old), printed(&new));
            let (a, b): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
            let words = |s: &[&str]| {
                s.iter()
                    .map(|l| l.split_whitespace().count())
                    .sum::<usize>()
            };
            let differ: Vec<_> = a.iter().zip(&b).filter(|(x, y)| x != y).collect();
            println!(
                "{n}: {} bytes, lines {} -> {}, words {} -> {}, differ {}, notes {had} -> {}, ids {} colours {}, shelved {}, left {left:?}",
                old.len(),
                a.len(),
                b.len(),
                words(&a),
                words(&b),
                differ.len(),
                pack.notes.list.len(),
                pack.data.ids.len(),
                side.colors.len(),
                pack.data.shelved.len(),
            );
            if std::env::var_os("DACTILE_SHOW").is_some() {
                for (x, y) in &differ {
                    let same = x.chars().zip(y.chars()).take_while(|(a, b)| a == b).count();
                    let near = |s: &str| {
                        s.chars()
                            .skip(same.saturating_sub(24))
                            .take(60)
                            .collect::<String>()
                    };
                    println!("   - {}\n   + {}", near(x), near(y));
                }
            }
            let again = Pack::read(&pack.write().unwrap()).unwrap();
            assert_eq!(again.text, pack.text);
        }
    }
    assert!(n > 0);
}

/// Members that are each within bounds, and together are not.
#[test]
fn a_play_that_swells_is_refused() {
    use std::io::Write;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let how = zip::write::SimpleFileOptions::default();
    let much = vec![b'a'; 22 << 20];
    for name in ["a", "b", "c"] {
        z.start_file(name, how).unwrap();
        z.write_all(&much).unwrap();
    }
    let bytes = z.finish().unwrap().into_inner();
    let why = Pack::read(&bytes).err().unwrap().to_string();
    assert!(why.starts_with("c:"), "{why}");
}
