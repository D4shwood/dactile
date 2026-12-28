//! The cover's fields, set from a form: a copy under a new title, a new
//! draft's number.

use super::read::{Kind, read};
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

/// The play with `value` in the cover's field `name` ("title" or "draft"):
/// in its place if it has one, else where it belongs.
pub fn set_field(text: &str, name: &str, value: &str) -> String {
    let value = words(value);
    let play = read(text);
    let (mut there, mut last) = (None, None);
    for b in &play.blocks {
        match &b.kind {
            Kind::Title { text } => {
                last = Some(b.span.end);
                if name == "title" {
                    there = Some(text.clone());
                }
            }
            Kind::Field { name: n, text } => {
                last = Some(b.span.end);
                if *n == name {
                    there = there.or(Some(text.clone()));
                }
            }
            _ => {}
        }
    }
    if let Some(r) = there {
        // Of a title on more lines, the first.
        let end = text[r.clone()].find('\n').map_or(r.end, |n| r.start + n);
        let gap = if name != "title" && text[..r.start].ends_with(':') {
            " "
        } else {
            ""
        };
        return format!("{}{gap}{value}{}", &text[..r.start], &text[end..]);
    }
    if value.is_empty() {
        return text.to_string();
    }
    if name == "title" {
        let gap = if text.starts_with('\n') || text.is_empty() {
            ""
        } else {
            "\n\n"
        };
        return format!("{value}{gap}{text}");
    }
    let line = format!("{}: {value}", lang::l("Taslak", "Draft"));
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
}
