//! The site's text on privacy and use, which whoever opens an account is
//! shown. It names who runs the site, so it is the owner's own and not in
//! the program: a folder of files (`DACTILE_TERMS`), each named for the day
//! it came into force, `2027-01-15.md`. The newest is the one that holds;
//! the ones before stay, to be read as they were agreed to.

use std::path::Path;

/// `2027-01-15`, and nothing that could be a way to another file.
fn is_day(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// The days there is a text of, the newest first.
pub fn days(dir: Option<&Path>) -> Vec<String> {
    let mut days: Vec<String> = dir
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let name = f.ok()?.file_name().into_string().ok()?;
            let day = name.strip_suffix(".md")?;
            is_day(day).then(|| day.to_string())
        })
        .collect();
    days.sort_by(|a, b| b.cmp(a));
    days
}

/// The text of `day`.
pub fn text(dir: Option<&Path>, day: &str) -> Option<String> {
    is_day(day)
        .then(|| std::fs::read_to_string(dir?.join(format!("{day}.md"))).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_holds_and_the_old_ones_stay() {
        let d = std::env::temp_dir().join(format!("dactile-terms-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for (name, words) in [
            ("2027-01-15.md", "ilk"),
            ("2027-03-02.md", "ikinci"),
            ("taslak.md", "olmaz"),
            ("2027-04-01.md~", "olmaz"),
        ] {
            std::fs::write(d.join(name), words).unwrap();
        }
        let dir = Some(d.as_path());
        assert_eq!(days(dir), ["2027-03-02", "2027-01-15"]);
        assert_eq!(text(dir, "2027-01-15").as_deref(), Some("ilk"));
        for no in ["taslak", "2027-05-01", "../../etc/", ""] {
            assert_eq!(text(dir, no), None, "{no}");
        }
        assert!(days(None).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
