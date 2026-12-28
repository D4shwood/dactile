//! What is inside a line.

use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Text,
    /// `(…)` in a speech.
    Aside {
        inner: Range<usize>,
    },
    Italic {
        inner: Range<usize>,
    },
    Bold {
        inner: Range<usize>,
    },
    Under {
        inner: Range<usize>,
    },
    /// `^[…]`, a footnote.
    Note {
        inner: Range<usize>,
    },
    /// `\*`: the mark as a letter, the piece's last character.
    Letter,
    /// A line end, with the next line's indent.
    Break,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub kind: Inline,
    pub span: Range<usize>,
}

/// Whether the byte at `at` starts an escape: `\` and a mark.
pub(super) fn escape(s: &str, at: usize) -> Option<usize> {
    let mut chars = s[at..].chars();
    (chars.next() == Some('\\'))
        .then(|| chars.next())
        .flatten()
        .filter(char::is_ascii_punctuation)
        .map(|c| 1 + c.len_utf8())
}

/// The first unescaped `close` from `from` on that isn't inside another
/// `open … close`.
pub(super) fn closing(s: &str, from: usize, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    let mut i = from;
    while i < s.len() {
        if let Some(n) = escape(s, i) {
            i += n;
            continue;
        }
        let c = s[i..].chars().next()?;
        if c == close {
            if depth == 0 {
                return Some(i);
            }
            depth -= 1;
        } else if c == open {
            depth += 1;
        }
        i += c.len_utf8();
    }
    None
}

/// Where the marked words that start at `from` end: before `mark`, right
/// after a letter. Of `***` the last two close `**`.
fn mark_end(s: &str, from: usize, mark: &str) -> Option<usize> {
    let c = mark.chars().next()?;
    let mut i = from;
    while i < s.len() {
        if let Some(n) = escape(s, i) {
            i += n;
            continue;
        }
        if s[i..].starts_with(c) {
            let run = s[i..].len() - s[i..].trim_start_matches(c).len();
            let after = s[i + run..].chars().next();
            let shuts = i > from
                && !s[..i].ends_with(char::is_whitespace)
                && (c != '_' || !after.is_some_and(char::is_alphanumeric));
            // `*a **b** c*`: two on their own are the bold's inside.
            if shuts && run >= mark.len() && !(mark.len() == 1 && run == 2) {
                return Some(i + run - mark.len());
            }
            i += run;
            continue;
        }
        i += s[i..].chars().next()?.len_utf8();
    }
    None
}

/// The pieces of `range`, covering it exactly. In a `speech` parentheses are
/// asides.
pub fn inline(text: &str, range: Range<usize>, speech: bool) -> Vec<Piece> {
    let s = &text[range.clone()];
    let at = |r: Range<usize>| r.start + range.start..r.end + range.start;
    let mut out: Vec<Piece> = Vec::new();
    let mut from = 0;
    let mut i = 0;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or_default();
        let marked = |mark: &str| {
            let inner = i + mark.len();
            let opens = s[inner..]
                .chars()
                .next()
                .is_some_and(|c| !c.is_whitespace())
                && (mark != "_" || !s[..i].ends_with(char::is_alphanumeric));
            opens
                .then(|| mark_end(s, inner, mark))
                .flatten()
                .map(|end| (inner..end, end + mark.len()))
        };
        let found = match c {
            '\\' => escape(s, i).map(|n| (Inline::Letter, i + n)),
            '\n' | '\r' if c == '\n' || s[i..].starts_with("\r\n") => {
                let rest = s[i..].trim_start_matches('\r');
                let next = rest[1..].trim_start_matches([' ', '\t']);
                Some((Inline::Break, s.len() - next.len()))
            }
            '(' if speech => closing(s, i + 1, '(', ')').map(|end| {
                (
                    Inline::Aside {
                        inner: at(i + 1..end),
                    },
                    end + 1,
                )
            }),
            '^' if s[i..].starts_with("^[") => closing(s, i + 2, '[', ']').map(|end| {
                (
                    Inline::Note {
                        inner: at(i + 2..end),
                    },
                    end + 1,
                )
            }),
            '*' if s[i..].starts_with("**") => {
                marked("**").map(|(r, end)| (Inline::Bold { inner: at(r) }, end))
            }
            '*' => marked("*").map(|(r, end)| (Inline::Italic { inner: at(r) }, end)),
            '_' => marked("_").map(|(r, end)| (Inline::Under { inner: at(r) }, end)),
            _ => None,
        };
        match found {
            Some((kind, end)) => {
                if from < i {
                    out.push(Piece {
                        kind: Inline::Text,
                        span: at(from..i),
                    });
                }
                out.push(Piece {
                    kind,
                    span: at(i..end),
                });
                i = end;
                from = end;
            }
            // A run of marks that opens nothing is letters, all of it.
            None if matches!(c, '*' | '_') => {
                i += s[i..].len() - s[i..].trim_start_matches(c).len()
            }
            None => i += c.len_utf8(),
        }
    }
    if from < s.len() {
        out.push(Piece {
            kind: Inline::Text,
            span: at(from..s.len()),
        });
    }
    out
}

/// The words alone, without marks and footnotes.
pub fn plain(s: &str) -> String {
    let mut out = String::new();
    for p in inline(s, 0..s.len(), false) {
        match p.kind {
            Inline::Text => out.push_str(&s[p.span]),
            Inline::Letter => out.push_str(&s[p.span.start + 1..p.span.end]),
            Inline::Break => out.push(' '),
            Inline::Note { .. } => {}
            Inline::Aside { inner }
            | Inline::Italic { inner }
            | Inline::Bold { inner }
            | Inline::Under { inner } => out.push_str(&plain(&s[inner])),
        }
    }
    out
}
