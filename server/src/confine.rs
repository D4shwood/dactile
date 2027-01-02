//! The browser names files by path, as the desktop's window does. Here every
//! such path must stay inside the person's own folder, and names that become
//! part of a path must be plain names.

use dactile::archive;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};

/// `p`, if it is inside `root` once links and `..` are followed. A path that
/// isn't there yet counts by its nearest folder that is.
pub fn inside(root: &Path, p: &str) -> Result<PathBuf, String> {
    let p = Path::new(p);
    if !p.is_absolute() {
        return Err(refused());
    }
    let mut there = p.to_path_buf();
    let mut rest = Vec::new();
    let real = loop {
        match there.canonicalize() {
            Ok(r) => break r,
            Err(_) => {
                let Some(name) = there.file_name() else {
                    return Err(refused());
                };
                rest.push(name.to_owned());
                if !there.pop() {
                    return Err(refused());
                }
            }
        }
    };
    // What isn't there yet is plain names only.
    if rest
        .iter()
        .any(|n| !matches!(Path::new(n).components().next(), Some(Component::Normal(_))))
    {
        return Err(refused());
    }
    let full = rest.iter().rev().fold(real, |p, n| p.join(n));
    if full.starts_with(root) {
        Ok(full)
    } else {
        Err(refused())
    }
}

/// A file or folder name with no way out of its folder in it.
pub fn plain(name: &str) -> Result<(), String> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(_)), None) if !name.contains(['/', '\\']) => Ok(()),
        _ => Err(refused()),
    }
}

fn refused() -> String {
    dactile::lang::l(
        "Bu dosyaya buradan ulaşılamaz.",
        "That file can't be reached from here.",
    )
    .to_string()
}

/// The folders a person's server reaches: their own, and the plays'
/// folders of the projects they are in, some only to read.
#[derive(Debug, Clone, Default)]
pub struct Roots {
    /// Theirs, canonical.
    pub own: PathBuf,
    /// A project's plays, canonical, and whether they may write there.
    pub shared: Vec<(PathBuf, bool)>,
    /// Of those, the ones they only look at: no notes there either.
    pub looks: Vec<PathBuf>,
    /// Of those, the ones whose plays they may put in the archive and
    /// bring back: a project's writers, and of one play shared by itself
    /// its owner alone.
    pub archives: Vec<PathBuf>,
    /// The ones they may erase from: the admin's.
    pub erases: Vec<PathBuf>,
}

impl Roots {
    pub fn alone(own: PathBuf) -> Roots {
        Roots {
            own,
            shared: Vec::new(),
            looks: Vec::new(),
            archives: Vec::new(),
            erases: Vec::new(),
        }
    }

    /// Whether they may leave a note at a file known to be in one of them.
    pub fn notes_at(&self, p: &Path) -> bool {
        !self.looks.iter().any(|dir| p.starts_with(dir))
    }

    /// `p` if it is in one of the folders, and whether it may be written.
    /// What is in an archive is out of reach but for the archive's own
    /// commands: a play there is neither read nor written.
    pub fn place(&self, p: &str) -> Result<(PathBuf, bool), String> {
        let (full, writes) = self.anywhere(p)?;
        if archive::is_in(&full) {
            return Err(refused());
        }
        Ok((full, writes))
    }

    /// Whether the archive's command `name` may run at `p`.
    fn archive_at(&self, name: &str, p: &str) -> Result<(), String> {
        let full = if ["archive_back", "archive_erase"].contains(&name) {
            self.anywhere(p)?.0
        } else {
            self.place(p)?.0
        };
        let may = if name == "archive_erase" {
            &self.erases
        } else {
            &self.archives
        };
        if full.starts_with(&self.own) || may.iter().any(|d| full.starts_with(d)) {
            return Ok(());
        }
        Err(dactile::lang::l(
            "Bunu yalnızca oyunun sahibi yapabilir.",
            "Only the play's owner can do that.",
        )
        .to_string())
    }

    fn anywhere(&self, p: &str) -> Result<(PathBuf, bool), String> {
        if let Ok(full) = inside(&self.own, p) {
            return Ok((full, true));
        }
        for (dir, writes) in &self.shared {
            if let Ok(full) = inside(dir, p) {
                return Ok((full, *writes));
            }
        }
        Err(refused())
    }

    /// Whether a file already known to be in one of the folders may be
    /// written.
    pub fn writes_at(&self, p: &Path) -> bool {
        !self
            .shared
            .iter()
            .any(|(dir, writes)| !writes && p.starts_with(dir))
    }
}

/// The commands that write at the path they are given, beside it, or at
/// the open play: what someone who may only read a folder can't run there.
/// Every command is either here or in `READS` (a test says so).
pub const WRITES: &[&str] = &[
    "play_imported",
    "save",
    "clash_choose",
    "begin",
    "follow_title",
    "leave",
    "build",
    "note_add",
    "note_set",
    "note_set_many",
    "note_reply",
    "notes_paste",
    "note_fix",
    "note_fix_many",
    "learn",
    "character_edit",
    "summary_set",
    "scene_color",
    "play_cover_set",
    "corkboard_edit",
    "scene_split",
    "scene_join",
    "docx_export",
    "notes_pdf",
    "notes_docx",
    "casting_edit",
    "casting_csv",
    "casting_pdf",
    "casting_copies",
    "memo",
    "book_pdf",
    "fork_file",
    "play_make",
    "play_rename",
    "play_convert",
    "play_keep_old",
    "play_archive",
    "archive_back",
    "archive_erase",
    "play_throw",
    "play_restore",
    "play_wpm",
    "play_unlearn",
];

/// The commands that make a file that wasn't there, a play or something to
/// print or send: what stops when a person's space is full. What saves a
/// play, and what is beside it, never does.
pub const FILLS: &[&str] = &[
    "begin",
    "create",
    "example",
    "rehearsal",
    "import_write",
    "import_write_all",
    "book_gather",
    "play_make",
    "build",
    "docx_export",
    "notes_pdf",
    "notes_docx",
    "casting_csv",
    "casting_pdf",
    "casting_copies",
    "book_pdf",
    "save_template",
];

/// Of `WRITES`, those one who only reads a play still runs there: they
/// write its notes (a note, a reply; deleting one's own, which the
/// backend checks), never the play.
pub const NOTE_WRITES: &[&str] = &["note_add", "note_reply", "note_set", "note_set_many"];

/// The commands that write nothing where they are pointed: they read, or
/// write only in the person's own folder.
pub const READS: &[&str] = &[
    "play_cover",
    "home",
    "settings",
    "set_setting",
    "preview",
    "left_off",
    "create",
    "example",
    "rehearsal",
    "open",
    "close",
    "save_template",
    "notes_list",
    "note_authors",
    "misspelt",
    "suggest",
    "summaries",
    "scene_parts",
    "corkboard",
    "summary_here",
    "casting_roles",
    "casting_person",
    "import_sample",
    "import_stop",
    "import_edit",
    "import_doc",
    "import_write",
    "import_volume",
    "import_write_all",
    "import_drop",
    "book_gather",
    "fork_start",
    "copy_start",
    "rename_start",
    "play_drafts",
    "archive",
    "play_settings",
    "files",
    "sync_view",
    "sync_edit",
    "keys_view",
];

fn only_reads() -> String {
    dactile::lang::l(
        "Bu projede okursun: burada bir şey değiştiremezsin.",
        "You are a reader in this project: you can't change anything here.",
    )
    .to_string()
}

/// A command's arguments, checked before it runs: paths stay in the
/// folders, names stay names, the plays' folder is the server's to say,
/// and nothing is written where the person may only read. `open`: the play
/// they have open.
pub fn check(roots: &Roots, name: &str, args: &Value, open: Option<&Path>) -> Result<(), String> {
    let open_reads = open.is_some_and(|p| !roots.writes_at(p));
    let open_looks = open.is_some_and(|p| !roots.notes_at(p));
    if name == "set_setting" && args.get("key").and_then(Value::as_str) == Some("plays_dir") {
        return Err(refused());
    }
    let writes = WRITES.contains(&name);
    if writes && open_reads && (open_looks || !NOTE_WRITES.contains(&name)) {
        return Err(only_reads());
    }
    let Some(args) = args.as_object() else {
        return Ok(());
    };
    let at = |p: &str| -> Result<(), String> {
        let (_, may) = roots.place(p)?;
        if writes && !may {
            return Err(only_reads());
        }
        Ok(())
    };
    let archives = [
        "play_archive",
        "play_throw",
        "archive_back",
        "archive_erase",
    ]
    .contains(&name);
    for (key, v) in args {
        match (key.as_str(), v) {
            ("path", Value::String(p)) if archives => roots.archive_at(name, p)?,
            ("path" | "pdf", Value::String(p)) => at(p)?,
            ("paths", Value::Array(ps)) => {
                for p in ps {
                    at(p.as_str().ok_or_else(refused)?)?;
                }
            }
            // Where a new play goes: somewhere it may be written.
            ("folder", Value::String(p)) => {
                if !roots.place(p)?.1 {
                    return Err(only_reads());
                }
            }
            ("file" | "draft", Value::String(n)) => plain(n)?,
            ("path" | "pdf" | "paths" | "file" | "folder", Value::Null) => {}
            ("path" | "pdf" | "paths" | "file" | "folder", _) => return Err(refused()),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn root() -> PathBuf {
        let d = std::env::temp_dir().join(format!("dactile-confine-{}", std::process::id()));
        std::fs::create_dir_all(d.join("plays/Kar Masalı")).unwrap();
        std::fs::write(d.join("plays/Kar Masalı/kar-masali.tex"), "x").unwrap();
        d.canonicalize().unwrap()
    }

    #[test]
    fn paths_inside_pass_and_the_rest_do_not() {
        let r = root();
        let play = r.join("plays/Kar Masalı/kar-masali.tex");
        let s = |p: &Path| p.display().to_string();
        assert_eq!(inside(&r, &s(&play)).unwrap(), play);
        // Not there yet, but inside.
        assert!(inside(&r, &s(&r.join("plays/Yeni/yeni.tex"))).is_ok());
        for bad in [
            "/etc/passwd".to_string(),
            "plays/x.tex".to_string(),
            s(&r.join("plays/../../etc/passwd")),
            s(&r.join("plays/yok/../../../etc")),
            format!("{}/../{}", r.display(), "x"),
        ] {
            assert!(inside(&r, &bad).is_err(), "{bad}");
        }
        // A link out of the folder is outside.
        let link = r.join("plays/dışarı");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink("/etc", &link).unwrap();
        assert!(inside(&r, &s(&link.join("passwd"))).is_err());
    }

    #[test]
    fn commands_are_checked_by_their_arguments() {
        let r = root();
        let roots = Roots::alone(r.clone());
        let c = |name: &str, args: Value| check(&roots, name, &args, None);
        let play = r
            .join("plays/Kar Masalı/kar-masali.tex")
            .display()
            .to_string();
        assert!(c("open", json!({"path": play})).is_ok());
        assert!(c("open", json!({"path": "/etc/hosts"})).is_err());
        assert!(
            c(
                "book_gather",
                json!({"paths": [play, "/etc"], "title": "K"})
            )
            .is_err()
        );
        assert!(
            c(
                "play_make",
                json!({"path": play, "file": "yeni.tex", "draft": null})
            )
            .is_ok()
        );
        assert!(c("play_make", json!({"path": play, "file": "../yeni.tex"})).is_err());
        assert!(c("fork_file", json!({"path": play, "draft": "a/b"})).is_err());
        assert!(c("set_setting", json!({"key": "plays_dir", "value": "/"})).is_err());
        assert!(c("set_setting", json!({"key": "theme", "value": "paper"})).is_ok());
        assert!(c("view", json!({"text": "/etc/passwd"})).is_ok());
        assert!(c("create", json!({"folder": "/etc"})).is_err());
    }

    #[test]
    fn a_reader_reads_a_project_and_writes_nothing_there() {
        let r = root();
        let base = std::env::temp_dir().join(format!("dactile-shared-{}", std::process::id()));
        for d in ["yazar/plays/Prova", "okur/plays/Prova"] {
            std::fs::create_dir_all(base.join(d)).unwrap();
        }
        let base = base.canonicalize().unwrap();
        let (writes, reads) = (base.join("yazar/plays"), base.join("okur/plays"));
        std::fs::write(reads.join("Prova/prova.tex"), "x").unwrap();
        let roots = Roots {
            own: r.clone(),
            shared: vec![(writes.clone(), true), (reads.clone(), false)],
            looks: vec![],
            ..Roots::default()
        };
        let s = |p: PathBuf| p.display().to_string();
        let theirs = s(reads.join("Prova/prova.tex"));
        assert!(check(&roots, "open", &json!({"path": theirs}), None).is_ok());
        assert!(check(&roots, "preview", &json!({"path": theirs}), None).is_ok());
        assert!(check(&roots, "play_throw", &json!({"path": theirs}), None).is_err());
        assert!(
            check(
                &roots,
                "play_make",
                &json!({"path": theirs, "file": "b.tex"}),
                None
            )
            .is_err()
        );
        let play = reads.join("Prova/prova.tex");
        let there = Some(play.as_path());
        // With it open, nothing that writes at the open play.
        assert!(check(&roots, "save", &json!({"text": "", "force": false}), there).is_err());
        assert!(check(&roots, "build", &json!({}), there).is_err());
        assert!(check(&roots, "view", &json!({"text": ""}), there).is_ok());
        // A reader leaves notes; one who only looks doesn't.
        let note = json!({"text": "", "at": 0, "body": "x"});
        assert!(check(&roots, "note_add", &note, there).is_ok());
        let only_looks = Roots {
            looks: vec![reads.clone()],
            ..roots.clone()
        };
        assert!(check(&only_looks, "note_add", &note, there).is_err());
        assert!(check(&only_looks, "notes_list", &json!({"text": ""}), there).is_ok());
        // New plays go where they may be written.
        assert!(
            check(
                &roots,
                "create",
                &json!({"folder": s(writes.clone())}),
                None
            )
            .is_ok()
        );
        assert!(check(&roots, "create", &json!({"folder": s(reads.clone())}), None).is_err());
        assert!(!roots.writes_at(&reads.join("Prova/prova.tex")));
        assert!(roots.writes_at(&writes.join("x.tex")) && roots.writes_at(&r.join("plays/x.tex")));
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn every_command_says_whether_it_writes() {
        let names = dactile_backend::commands::NAMES;
        let text = dactile_backend::commands::TEXT_ONLY;
        for n in names.iter().filter(|n| !text.contains(n)) {
            assert!(
                WRITES.contains(n) != READS.contains(n),
                "{n}: in WRITES or READS, and in only one"
            );
        }
        for n in WRITES.iter().chain(READS).chain(FILLS) {
            assert!(names.contains(n), "{n} is no command");
        }
        for n in NOTE_WRITES {
            assert!(WRITES.contains(n), "{n} writes notes, and isn't in WRITES");
        }
    }

    type Rows = Vec<(String, String)>;

    /// The command table as it is written: each command's name and arguments,
    /// those of the text-only block first.
    fn table() -> (Rows, Rows) {
        let src = include_str!("../../backend/src/commands.rs");
        let all = src.split("\ncommands! {").nth(1).expect("the table");
        let (text, rest) = all.split_once("\n    rest {").expect("two blocks");
        let lines = |block: &str| -> Rows {
            block
                .lines()
                .filter_map(|l| l.trim().strip_suffix(");")?.split_once('('))
                .map(|(n, args)| (n.to_string(), args.to_string()))
                .collect()
        };
        (lines(text), lines(rest))
    }

    /// What `check` lets by unseen must be nothing: an argument that says
    /// where a file is has one of the names it looks at.
    #[test]
    fn no_command_takes_a_place_the_check_does_not_know() {
        const PLACES: &[&str] = &["path", "paths", "pdf", "folder", "file", "draft"];
        // Words, not places: a play's title, a person, a text, a setting.
        const WORDS: &[&str] = &[
            "text", "title", "today", "name", "query", "old", "new", "alias", "from", "into",
            "words", "author", "body", "state", "ids", "id", "reply", "word", "summary", "color",
            "role", "key", "details",
        ];
        let (text, rest) = table();
        assert_eq!(
            text.len() + rest.len(),
            dactile_backend::commands::NAMES.len()
        );
        for (n, args) in text.iter().chain(&rest) {
            for arg in args.split(", ").filter(|a| a.contains("String")) {
                // `BTreeMap<String, String>` is cut in two: its name is in
                // the first half.
                let Some((arg, _)) = arg.split_once(": ") else {
                    continue;
                };
                assert!(
                    PLACES.contains(&arg) || WORDS.contains(&arg),
                    "{n}: is `{arg}` a place? Then `check` must look at it"
                );
            }
        }
        for (n, args) in &text {
            for p in PLACES {
                assert!(
                    !args.split(", ").any(|a| a.starts_with(&format!("{p}:"))),
                    "{n} is text only, and takes a {p}"
                );
            }
        }
    }

    /// The text-only commands are in neither list, so nothing asks whether
    /// one may write: none may.
    #[test]
    fn the_text_only_commands_touch_no_file() {
        let (text, _) = table();
        let src = include_str!("../../backend/src/commands.rs");
        for (n, _) in &text {
            let body = src
                .split(&format!("\npub fn {n}("))
                .nth(1)
                .or_else(|| src.split(&format!("\nfn {n}(")).nth(1))
                .unwrap_or_else(|| panic!("{n} is not found"));
            let body = &body[..body.find("\n}\n").unwrap_or(body.len())];
            // A file's name made of a title is a word still.
            let body = body.replace("library::file_name(", "");
            for no in [" app: ", "(app: ", "fs::", "file::", "library::", "disk::"] {
                assert!(!body.contains(no), "{n} is text only, and has `{no}`");
            }
        }
    }

    /// Each command that makes a file is stopped by a full space.
    #[test]
    fn a_command_that_makes_a_file_is_in_fills() {
        // Of those that write, the ones that make no other file: they change
        // the play, what is kept beside it, or move it. (An old play turned
        // into the new format is one more file, once: no one is kept from it.)
        const SAME: &[&str] = &[
            "play_imported",
            "save",
            "clash_choose",
            "follow_title",
            "leave",
            "note_add",
            "note_set",
            "note_set_many",
            "note_reply",
            "notes_paste",
            "note_fix",
            "note_fix_many",
            "learn",
            "character_edit",
            "summary_set",
            "scene_color",
            "play_cover_set",
            "corkboard_edit",
            "scene_split",
            "scene_join",
            "casting_edit",
            "memo",
            "fork_file",
            "play_rename",
            "play_convert",
            "play_keep_old",
            "play_archive",
            "archive_back",
            "archive_erase",
            "play_throw",
            "play_restore",
            "play_wpm",
            "play_unlearn",
        ];
        for n in WRITES {
            assert!(
                FILLS.contains(n) != SAME.contains(n),
                "{n}: does it make a file? Then FILLS, else here"
            );
        }
        // And of those that write only in their own folder.
        for n in [
            "create",
            "example",
            "rehearsal",
            "import_write",
            "import_write_all",
            "book_gather",
            "save_template",
        ] {
            assert!(FILLS.contains(&n), "{n} makes a play");
        }
    }
}
