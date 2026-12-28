//! The cover's fields, set from a form: a copy under a new title, a new
//! draft's number.

use super::read::{Kind, colon, like_a_name, read};
use super::{FIELDS, PEOPLE, field, one_of, plain};
use crate::lang;

/// `value` as words and no marks.
fn words(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.trim().chars().peekable();
    while let Some(c) = chars.next() {
        let mark = match c {
            '\\' | '*' => true,
            '_' => !out.ends_with(char::is_alphanumeric),
            '^' => chars.peek() == Some(&'['),
            '#' | '>' | '(' => out.is_empty(),
            _ => false,
        };
        if mark {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The cover's field `name` as a form shows it: its words, on one line. Of a
/// title on more lines, the first.
pub fn get_field(text: &str, name: &str) -> String {
    let play = read(text);
    let mut lines = play.field(text, name).unwrap_or_default().lines();
    if name == "title" {
        return plain(lines.next().unwrap_or_default().trim());
    }
    lines
        .map(|l| plain(l.trim()))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The play with `value` in the cover's field `name` (the class's name for
/// it): in its place if it has one, else where it belongs. A field left
/// empty goes, but for the two every play has.
pub fn set_field(text: &str, name: &str, value: &str) -> String {
    let Some((_, labels)) = FIELDS.iter().find(|(n, _)| *n == name) else {
        return text.to_string();
    };
    let mut value = words(value);
    let title = name == "title";
    if title
        && let Some(c) = colon(&value)
        && (field(&value[..c]).is_some()
            || one_of(&value[..c], &PEOPLE)
            || like_a_name(&value[..c]))
    {
        // `KAR: …` would be someone's line.
        value.insert(c, '\\');
    }
    let play = read(text);
    let mut there = None;
    let mut last = None;
    for b in &play.blocks {
        let (n, t) = match &b.kind {
            Kind::Title { text } => ("title", text),
            Kind::Field { name, text } => (*name, text),
            _ => continue,
        };
        last = Some(b.span.end);
        if n == name && there.is_none() {
            there = Some((t.clone(), b.span.clone()));
        }
    }
    if let Some((r, span)) = there {
        if value.is_empty() && !title && name != "author" {
            let end = (span.end + 1).min(text.len());
            return format!("{}{}", &text[..span.start], &text[end..]);
        }
        let end = if title {
            text[r.clone()].find('\n').map_or(r.end, |n| r.start + n)
        } else {
            r.end
        };
        let gap = if !title && text[..r.start].ends_with(':') {
            " "
        } else {
            ""
        };
        return format!("{}{gap}{value}{}", &text[..r.start], &text[end..]);
    }
    if value.is_empty() {
        return text.to_string();
    }
    if title {
        let gap = if text.starts_with('\n') || text.is_empty() {
            ""
        } else {
            "\n\n"
        };
        return format!("{value}{gap}{text}");
    }
    let line = format!("{}: {value}", lang::l(labels[0], labels[1]));
    match last {
        Some(at) => {
            let at = text[..at].trim_end_matches('\n').len();
            format!("{}\n{line}{}", &text[..at], &text[at..])
        }
        None => format!("\n{line}\n\n{}", text.trim_start_matches('\n')),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::on_cover;

    const PLAY: &str = "Kar\nYazan: Ada Yıldız\n\nKişiler:\nADA\n\n# \n## Köy\nADA: Kar.\n";

    #[test]
    fn a_cover_takes_a_title_and_a_draft() {
        let t = set_field(PLAY, "title", "Kar Masalı");
        assert_eq!(t, PLAY.replacen("Kar\n", "Kar Masalı\n", 1));
        let t = set_field(PLAY, "draft", "0.2");
        assert_eq!(on_cover(&t, "draft"), "0.2", "{t}");
        assert_eq!(on_cover(&set_field(&t, "draft", "0.3"), "draft"), "0.3");
        assert!(t.contains("ADA: Kar.") && on_cover(&t, "title") == "Kar");
        for odd in [
            "*Kar*",
            "# Kar",
            "Kar: Bir Masal",
            "Kar_Masalı_",
            "(Kar)",
            "a\\b",
            "> Kar <",
            "KAR: Masal",
            "Telif: Masal",
        ] {
            for play in [
                PLAY,
                "\nYazan: \n\nKişiler:\n\n# \n## \n\n",
                "# Bir\n## Köy\n",
                "",
            ] {
                let t = set_field(play, "title", odd);
                assert_eq!(on_cover(&t, "title"), odd, "{t}");
                let d = set_field(&t, "draft", "0.2");
                assert_eq!(
                    (on_cover(&d, "title"), on_cover(&d, "draft")),
                    (odd.into(), "0.2".into()),
                    "{d}"
                );
            }
        }
    }

    #[test]
    fn every_line_of_the_cover_is_set_and_taken_away() {
        for name in FIELDS.map(|(n, _)| n) {
            let t = set_field(PLAY, name, "ada_yildiz@ornek.com");
            assert_eq!(get_field(&t, name), "ada_yildiz@ornek.com", "{t}");
            assert_eq!(read(&t).people.len(), 1, "{t}");
            if !["title", "author"].contains(&name) {
                assert_eq!(set_field(&t, name, ""), PLAY);
            }
        }
        let more = PLAY.replacen("\n\n", "\nAdres: Bir Sokak\n  Kars\n\n", 1);
        assert_eq!(get_field(&more, "address"), "Bir Sokak, Kars");
        let t = set_field(&more, "address", "İki Sokak");
        assert_eq!(t, more.replacen("Bir Sokak\n  Kars", "İki Sokak", 1));
    }
}
