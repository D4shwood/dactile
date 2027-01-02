//! The settings: `~/.config/dactile/config.toml`.

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// How many recently opened plays are remembered.
const RECENT: usize = 12;

/// The accent colours, by the name the settings keep.
pub const ACCENTS: [&str; 6] = ["claret", "blue", "green", "plum", "ochre", "clay"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Where plays live; the home screen lists the `.tex` files in it.
    pub plays_dir: String,
    /// The writer's name, for new plays.
    pub author: String,
    /// "auto" (from the play), "tr" or "en".
    pub lang: String,
    /// "auto": a backslash opens the suggestions; "manual": only ^K does.
    pub menu: String,
    /// Words per minute for running times, unless the play sets its own.
    pub wpm: u32,
    pub typewriter: bool,
    pub focus: bool,
    pub dim: bool,
    /// The play on a paper page; dark otherwise. Kept for older settings:
    /// `theme` says more.
    pub paper: bool,
    /// The terminal app's theme, by name; empty in older settings.
    pub theme: String,
    /// One of `ACCENTS`, the terminal app's too.
    pub accent: String,
    /// The desktop app's page: its size in pixels, its line spacing in
    /// percent, its width in ems.
    pub page_size: u16,
    pub line_spacing: u16,
    pub page_width: u16,
    /// Dactile Light's page, `#rrggbb`; empty: the theme's.
    pub page_bg: String,
    pub page_fg: String,
    /// Typing, scrolling and windows move; off, everything appears at once.
    /// The cursor blinks either way.
    pub animations: bool,
    /// Each character's name on the page in a colour of its own.
    pub character_colors: bool,
    /// Page view: A4-shaped sheets.
    pub pages: bool,
    /// The terminal app's ribbon folded to its tabs.
    pub ribbon_folded: bool,
    /// The app's colours: "auto" (the system's), "day" or "night".
    pub tone: String,
    /// The themes for the day and for the night: a name of
    /// `color.ts` THEMES, or a seed; empty is white by day, grey by night.
    pub day_theme: String,
    pub night_theme: String,
    /// The app's one font: "sans" (Noto Sans) or "literata".
    pub app_font: String,
    /// The page in another font; empty: the app's.
    pub page_face: String,
    /// The names: "side" of the speech, or on "top" of it.
    pub names: String,
    /// The board: a "plain" wall, or a "cork" one.
    pub board: String,
    /// The typewriter's band (F3): a typewriter's "ruler", plain "grey", or
    /// two thin "lines".
    pub band: String,
    /// The desktop app: the acts and scenes down the left of the writing.
    pub scene_list: bool,
    /// Its width in pixels, dragged by hand; 0 is its own.
    pub scene_list_width: u16,
    /// The desktop app: the PDF's draft line numbers beside the writing.
    pub line_numbers: bool,
    /// The PDF panel's width in pixels, dragged by hand; 0 is its own.
    pub pdf_width: u16,
    /// The cover details last filled in, offered for the next play.
    pub cover_last: std::collections::BTreeMap<String, String>,
    /// The rehearsal was played through or left: no more offered or guided.
    pub rehearsed: bool,
    /// The writing bar's buttons with a mouse too: on for who begins with no
    /// plays, until they close it. Under fingers it is always there.
    pub write_bar: bool,
    /// The desktop app's page, in percent: the text grows, the window doesn't.
    pub page_zoom: u16,
    /// The keyboard drawn on the help screen: "q" (Turkish Q), "f" (Turkish
    /// F) or "us".
    pub keyboard: String,
    /// Plays opened lately, newest first.
    pub recent: Vec<String>,
    /// The desktop app's PDF viewer.
    pub viewer: Viewer,
    /// What `read` couldn't read; while it is here, `save` writes nothing.
    #[serde(skip)]
    pub unread: Option<Unread>,
}

/// A settings file that didn't read, or not all of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Unread {
    /// The file as it was, kept beside it; none if it couldn't be copied.
    pub copy: Option<PathBuf>,
    /// The settings that fell back to their defaults; empty: all of them.
    pub fields: Vec<String>,
}

/// What the PDF viewer remembers between plays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
#[serde(default)]
pub struct Viewer {
    /// Side by side: one, or two.
    pub columns: u8,
    /// What is open: "thumbs", the small pages on the left, and "search";
    /// empty: closed.
    pub left: String,
    pub right: String,
    pub invert: bool,
    /// The PDF goes where the writer's cursor goes.
    pub follow_cursor: bool,
}

impl Default for Viewer {
    fn default() -> Viewer {
        Viewer {
            columns: 1,
            left: String::new(),
            right: String::new(),
            invert: false,
            follow_cursor: false,
        }
    }
}

impl Default for Config {
    fn default() -> Config {
        Config {
            plays_dir: "~/Oyunlar".into(),
            author: String::new(),
            lang: "auto".into(),
            menu: "auto".into(),
            wpm: crate::timing::WPM,
            typewriter: false,
            focus: false,
            dim: false,
            paper: true,
            theme: String::new(),
            accent: "claret".into(),
            page_size: 17,
            line_spacing: 155,
            page_width: 44,
            page_bg: String::new(),
            page_fg: String::new(),
            animations: true,
            character_colors: true,
            pages: false,
            ribbon_folded: false,
            tone: "auto".into(),
            day_theme: String::new(),
            night_theme: String::new(),
            app_font: "sans".into(),
            page_face: String::new(),
            names: "side".into(),
            board: "plain".into(),
            band: "ruler".into(),
            scene_list: true,
            scene_list_width: 0,
            line_numbers: true,
            pdf_width: 0,
            cover_last: Default::default(),
            rehearsed: false,
            write_bar: false,
            page_zoom: 100,
            keyboard: "q".into(),
            recent: Vec::new(),
            viewer: Viewer::default(),
            unread: None,
        }
    }
}

impl Config {
    /// The theme, from `paper` when the settings are older than themes.
    pub fn theme(&self) -> &str {
        match self.theme.as_str() {
            "" if self.paper => "paper",
            "" => "dark",
            t => t,
        }
    }
}

pub fn dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("dactile")
}

pub fn path() -> PathBuf {
    std::env::var_os("DACTILE_CONFIG").map_or_else(|| dir().join("config.toml"), PathBuf::from)
}

/// `~/x` → the home folder.
pub fn expand(p: &str) -> PathBuf {
    let own = p.strip_prefix("~/");
    let own = own.or_else(|| p.strip_prefix("~\\").filter(|_| cfg!(windows)));
    match own {
        Some(rest) => dirs::home_dir().unwrap_or_default().join(rest),
        None if p == "~" => dirs::home_dir().unwrap_or_default(),
        None => PathBuf::from(p),
    }
}

/// `/home/x/y` → `~/y`, for showing paths; `~\y` on Windows.
pub fn tilde(p: &Path) -> String {
    match dirs::home_dir().and_then(|h| p.strip_prefix(&h).ok().map(Path::to_path_buf)) {
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => p.display().to_string(),
    }
}

impl Config {
    pub fn exists() -> bool {
        path().is_file()
    }

    pub fn load() -> Result<Config> {
        let p = path();
        match std::fs::read_to_string(&p) {
            Ok(t) => {
                let mut cfg: Config =
                    toml::from_str(&t).with_context(|| format!("reading {}", p.display()))?;
                cfg.normal();
                Ok(cfg)
            }
            Err(_) => Ok(Config::default()),
        }
    }

    /// Brings every number back to what the page can show, whatever the
    /// file says: a size of 0 is no page.
    pub fn normal(&mut self) {
        self.page_size = self.page_size.clamp(12, 28);
        self.line_spacing = self.line_spacing.clamp(120, 220);
        self.page_width = self.page_width.clamp(32, 64);
        self.page_zoom = self.page_zoom.clamp(50, 300);
        // An earlier choice of one theme for both.
        if !["auto", "day", "night"].contains(&self.tone.as_str()) {
            self.tone = "auto".into();
        }
        let v = &mut self.viewer;
        v.columns = v.columns.clamp(1, 2);
    }

    /// `load` for a window, which can say what went wrong and go on: a bad
    /// value falls back alone, the rest stays. Whatever didn't read is in
    /// `unread`, with a copy of the file beside it.
    pub fn read() -> Config {
        Config::read_at(&path())
    }

    fn read_at(p: &Path) -> Config {
        let unreadable = |copy| Config {
            unread: Some(Unread {
                copy,
                fields: Vec::new(),
            }),
            ..Config::default()
        };
        let bytes = match std::fs::read(p) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Config::default(),
            Err(_) => return unreadable(None),
        };
        let table = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|t| t.parse::<toml::Table>().ok());
        let Some(mut table) = table else {
            return unreadable(aside(p, &bytes));
        };
        let mut fields = Vec::new();
        match table.remove("viewer") {
            Some(toml::Value::Table(v)) => {
                let v = readable::<Viewer>(v, "viewer.", &mut fields);
                table.insert("viewer".into(), toml::Value::Table(v));
            }
            Some(_) => fields.push("viewer".to_string()),
            None => {}
        }
        let table = readable::<Config>(table, "", &mut fields);
        let mut cfg: Config = toml::Value::Table(table).try_into().unwrap_or_default();
        if !fields.is_empty() {
            cfg.unread = Some(Unread {
                copy: aside(p, &bytes),
                fields,
            });
        }
        cfg.normal();
        cfg
    }

    /// Writes the settings, unless they didn't read: what the file holds is
    /// not ours to replace until someone changes a setting.
    pub fn save(&self) -> Result<()> {
        self.save_at(&path())
    }

    fn save_at(&self, p: &Path) -> Result<()> {
        if self.unread.is_some() {
            return Ok(());
        }
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        crate::file::write_atomic(p, &toml::to_string(self)?)
    }

    /// Changes what the file holds now, not what this window read a while
    /// ago: another window's settings stay.
    pub fn update(change: impl FnOnce(&mut Config) -> Result<()>) -> Result<()> {
        Config::update_at(&path(), change)
    }

    fn update_at(p: &Path, change: impl FnOnce(&mut Config) -> Result<()>) -> Result<()> {
        // Of two windows the second waits and reads what the first wrote.
        // Without the lock file it goes on: a setting matters more.
        let _held =
            std::fs::File::create(p.with_extension("lock")).and_then(|f| f.lock().map(|()| f));
        let mut now = Config::read_at(p);
        change(&mut now)?;
        now.save_at(p)
    }

    /// Writes the recent plays and nothing else.
    pub fn save_recent(&self) -> Result<()> {
        if self.unread.is_some() {
            return Ok(());
        }
        Config::update(|now| {
            now.recent = self.recent.clone();
            Ok(())
        })
    }

    pub fn plays_dir(&self) -> PathBuf {
        expand(&self.plays_dir)
    }

    /// Puts a play at the top of the recent list.
    pub fn opened(&mut self, play: &Path) {
        let p = crate::file::real(play)
            .unwrap_or_else(|_| play.to_path_buf())
            .display()
            .to_string();
        self.recent.retain(|r| *r != p);
        self.recent.insert(0, p);
        self.recent.truncate(RECENT);
    }
}

/// The settings of `file` that `T` can take, naming the others in `bad`.
fn readable<T: DeserializeOwned>(
    file: toml::Table,
    prefix: &str,
    bad: &mut Vec<String>,
) -> toml::Table {
    let takes = |t: &toml::Table| toml::Value::Table(t.clone()).try_into::<T>().is_ok();
    if takes(&file) {
        return file;
    }
    let mut good = toml::Table::new();
    for (key, value) in file {
        good.insert(key.clone(), value);
        if !takes(&good) {
            good.remove(&key);
            bad.push(format!("{prefix}{key}"));
        }
    }
    good
}

/// A copy of a file that didn't read, as `config.toml.bad`; an older copy
/// with something else in it stays, and this one gets the next number.
fn aside(p: &Path, bytes: &[u8]) -> Option<PathBuf> {
    let name = p.file_name()?.to_string_lossy().to_string();
    for n in 1..100 {
        let tail = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        let copy = p.with_file_name(format!("{name}.bad{tail}"));
        match std::fs::read(&copy) {
            Ok(old) if old == bytes => return Some(copy),
            Ok(_) => {}
            Err(_) => return std::fs::write(&copy, bytes).ok().map(|_| copy),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> (PathBuf, PathBuf) {
        let d = std::env::temp_dir().join(format!("dactile-cfg-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let p = d.join("config.toml");
        (d, p)
    }

    #[test]
    fn a_file_that_does_not_read_stays() {
        let (d, p) = tmp("broken");
        let broken = "plays_dir = \"~/Yazılar\"\nauthor = [oops\n";
        fs::write(&p, broken).unwrap();
        let c = Config::read_at(&p);
        assert_eq!(c.plays_dir, Config::default().plays_dir);
        let u = c.unread.clone().unwrap();
        assert!(u.fields.is_empty());
        let copy = d.join("config.toml.bad");
        assert_eq!(u.copy.as_ref(), Some(&copy));
        assert_eq!(fs::read_to_string(&copy).unwrap(), broken);
        // Saving changes nothing.
        c.save_at(&p).unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), broken);
        // The same file again makes no second copy; another keeps the first.
        Config::read_at(&p);
        assert!(!d.join("config.toml.bad-2").exists());
        fs::write(&p, "= başka").unwrap();
        let c = Config::read_at(&p);
        assert_eq!(c.unread.unwrap().copy, Some(d.join("config.toml.bad-2")));
        assert_eq!(fs::read_to_string(&copy).unwrap(), broken);
        // Not even text.
        fs::write(&p, [0xff, 0xfe, 0x00]).unwrap();
        assert!(Config::read_at(&p).unread.is_some());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn a_bad_value_falls_back_alone() {
        let (d, p) = tmp("field");
        let file = "plays_dir = \"~/Yazılar\"\nauthor = \"Ayşe Yılmaz\"\npage_size = \"iri\"\n[viewer]\ncolumns = \"iki\"\ninvert = true\n";
        fs::write(&p, file).unwrap();
        let c = Config::read_at(&p);
        assert_eq!(
            (c.plays_dir.as_str(), c.author.as_str()),
            ("~/Yazılar", "Ayşe Yılmaz")
        );
        assert_eq!(c.page_size, 17);
        assert_eq!((c.viewer.columns, c.viewer.invert), (1, true));
        let mut u = c.unread.clone().unwrap();
        u.fields.sort();
        assert_eq!(u.fields, ["page_size", "viewer.columns"]);
        assert_eq!(fs::read_to_string(u.copy.unwrap()).unwrap(), file);
        c.save_at(&p).unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), file);
        // A setting changed on purpose writes what did read.
        let c = Config { unread: None, ..c };
        c.save_at(&p).unwrap();
        let c = Config::read_at(&p);
        assert_eq!((c.author.as_str(), c.unread), ("Ayşe Yılmaz", None));
        // A viewer that isn't a table at all is a bad field like any other.
        let file = "author = \"Ayşe Yılmaz\"\nviewer = 3\n";
        fs::write(&p, file).unwrap();
        let c = Config::read_at(&p);
        assert_eq!(c.author, "Ayşe Yılmaz");
        assert_eq!(c.unread.clone().unwrap().fields, ["viewer"]);
        c.save_at(&p).unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), file);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn numbers_come_back_to_what_the_page_can_show() {
        let (d, p) = tmp("numbers");
        let file = "page_size = 0\nline_spacing = 65535\npage_width = 0\npage_zoom = 65535\n[viewer]\ncolumns = 0\n";
        // From the look before: gone without a word.
        let file = &format!(
            "screen = \"classic\"\ntoolbar = \"slim\"\ntone = \"own\"\n{file}zoom = nan\n"
        );
        fs::write(&p, file).unwrap();
        let c = Config::read_at(&p);
        assert_eq!(
            (c.page_size, c.line_spacing, c.page_width, c.page_zoom),
            (12, 220, 32, 300)
        );
        assert_eq!((c.viewer.columns, c.tone.as_str()), (1, "auto"));
        // Numbers out of range read fine: nothing to warn about.
        assert_eq!(c.unread, None);
        fs::write(&p, "page_size = 65535\n[viewer]\ncolumns = 9\n").unwrap();
        let c = Config::read_at(&p);
        assert_eq!((c.page_size, c.viewer.columns), (28, 2));
        let mut c = Config::default();
        c.normal();
        assert_eq!(c, Config::default());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn two_windows_keep_each_others_settings() {
        let (d, p) = tmp("windows");
        Config::default().save_at(&p).unwrap();
        // Both read the file, then each sets one thing.
        let (mut one, mut two) = (Config::read_at(&p), Config::read_at(&p));
        one.theme = "night".into();
        two.author = "Can Demir".into();
        Config::update_at(&p, |now| {
            now.theme = one.theme.clone();
            Ok(())
        })
        .unwrap();
        Config::update_at(&p, |now| {
            now.author = two.author.clone();
            Ok(())
        })
        .unwrap();
        let c = Config::read_at(&p);
        assert_eq!(
            (c.theme.as_str(), c.author.as_str()),
            ("night", "Can Demir")
        );
        // A file that broke meanwhile still stays.
        fs::write(&p, "= kırık").unwrap();
        Config::update_at(&p, |_| Ok(())).unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "= kırık");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn nothing_there_and_all_well() {
        let (d, p) = tmp("fine");
        assert_eq!(Config::read_at(&p), Config::default());
        assert!(!d.join("config.toml.bad").exists());
        fs::write(&p, "author = \"X\"\nunknown = 1\n").unwrap();
        let c = Config::read_at(&p);
        assert_eq!((c.author.as_str(), c.unread), ("X", None));
        assert!(!d.join("config.toml.bad").exists());
        // Dactile Light's `load` still refuses a bad value.
        assert!(toml::from_str::<Config>("page_size = \"iri\"").is_err());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn defaults_and_recent() {
        let c: Config = toml::from_str("author = \"X\"").unwrap();
        assert_eq!(c.author, "X");
        assert_eq!(c.menu, "auto");
        // Settings older than the page's look keep the look it had.
        assert_eq!(
            (c.accent.as_str(), c.page_size, c.line_spacing, c.page_width),
            ("claret", 17, 155, 44)
        );
        assert!(c.page_bg.is_empty() && c.page_fg.is_empty());
        let mut c = Config::default();
        for i in 0..15 {
            c.opened(Path::new(&format!("/tmp/o{i}.tex")));
        }
        c.opened(Path::new("/tmp/o3.tex"));
        assert_eq!(c.recent.len(), RECENT);
        assert_eq!(c.recent[0], "/tmp/o3.tex");
        let a = dirs::home_dir().unwrap().join("a");
        assert_eq!(expand("~/a"), a);
        // As it is shown, `~\a` on Windows, it is read back.
        assert_eq!(expand(&tilde(&a)), a);
    }

    #[test]
    fn older_settings_have_a_viewer_and_it_comes_back() {
        let c: Config = toml::from_str("author = \"X\"").unwrap();
        assert_eq!(c.viewer, Viewer::default());
        let c: Config = toml::from_str("[viewer]\ncolumns = 2").unwrap();
        assert_eq!(c.viewer.columns, 2);
        let mut c = Config::default();
        c.recent.push("/tmp/o.tex".into());
        c.viewer.invert = true;
        let back: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }
}
