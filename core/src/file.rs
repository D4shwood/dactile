//! Reading and writing a play safely: atomic saves, a lock against a second
//! Dactile editing the same file, and a history of earlier versions.

use crate::dakt::disk;
use anyhow::{Context, Result};
use chrono::Local;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

/// The newest versions of a play, all kept.
const HISTORY_KEEP: usize = 100;
/// Of the older ones, the last of each day stays for this many days of
/// writing; before those, the last of each month.
const HISTORY_DAYS: usize = 60;
/// A version is kept at most this often while writing.
const HISTORY_EVERY: Duration = Duration::from_secs(5 * 60);

/// A play's text, whichever format it is in.
pub fn read(path: &Path) -> Result<String> {
    if disk::is(path) {
        return Ok(disk::load(path)?.text);
    }
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    String::from_utf8(bytes).with_context(|| format!("{} is not UTF-8 text", path.display()))
}

/// Writes a play's text; in a `.dakt` all else in the file stays.
pub fn write_play(path: &Path, text: &str) -> Result<()> {
    if disk::is(path) {
        return disk::change(path, |p| {
            p.set_text(text);
            Ok(())
        });
    }
    write_atomic(path, text)
}

/// Writes through a temporary file next to the play and renames it over,
/// so a crash never leaves half a file, and waits for the disk before the
/// rename, so a power cut doesn't leave an empty one. Keeps the file's
/// permissions; a link is written through, not replaced.
pub fn write_atomic(path: &Path, text: &str) -> Result<()> {
    write_atomic_bytes(path, text.as_bytes())
}

/// Where a file really is, links followed. Windows says it as `\\?\C:\…`,
/// which no one reads and no listing of a folder says: the plain way here.
pub fn real(path: &Path) -> std::io::Result<PathBuf> {
    let real = fs::canonicalize(path)?;
    if cfg!(windows)
        && let Some(plain) = real.to_str().and_then(|p| p.strip_prefix(r"\\?\"))
        && plain.as_bytes().get(1) == Some(&b':')
        // The long way is the only one past this many letters.
        && plain.encode_utf16().count() < 248
    {
        return Ok(PathBuf::from(plain));
    }
    Ok(real)
}

/// `write_atomic`, for what isn't text.
pub fn write_atomic_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let path = real.as_path();
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path.file_name().context("no file name")?.to_string_lossy();
    // A name of its own for each write, made new: two writes of one file at
    // once (a build and a save) never share it, and a link left in its place
    // is never followed.
    static WRITES: AtomicUsize = AtomicUsize::new(0);
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}-{n}.dactile-tmp", std::process::id()));
    let written = (|| {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()
    })();
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("writing {}", tmp.display()));
    }
    if let Ok(meta) = fs::metadata(path) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("saving {}", path.display()));
    }
    // The rename itself, on disk.
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

pub fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

// ------------------------------------------------------------------ lock

/// `.oyun.tex.dactile-lock` next to the play while it is open.
pub struct Lock {
    path: PathBuf,
    /// What we wrote in it: while it still says this, it is ours.
    line: String,
    /// Open, and locked by the system for as long as we live.
    _held: fs::File,
}

/// The locks this Dactile has now, as it wrote them.
static OURS: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());

fn ours() -> MutexGuard<'static, Vec<(PathBuf, String)>> {
    OURS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether some process has the lock file itself locked. It tells the living
/// from the gone where process numbers can't: the web's servers each count
/// theirs apart, in a box of their own.
#[cfg(not(windows))]
fn held_open(path: &Path) -> bool {
    fs::File::open(path)
        .is_ok_and(|f| matches!(f.try_lock_shared(), Err(fs::TryLockError::WouldBlock)))
}

/// On Windows a locked file can't be read by anyone else, so it isn't
/// locked: the one who has it open lets no other open it to write
/// (`new_lock_file`), and Windows closes it when they are gone.
#[cfg(windows)]
fn held_open(path: &Path) -> bool {
    const SHARING_VIOLATION: i32 = 32;
    let tried = fs::OpenOptions::new().write(true).open(path);
    tried.is_err_and(|e| e.raw_os_error() == Some(SHARING_VIOLATION))
}

/// Makes the lock file, which must not be there yet.
fn new_lock_file(path: &Path) -> std::io::Result<fs::File> {
    let mut how = fs::OpenOptions::new();
    how.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const SHARE_READ: u32 = 1;
        const SHARE_DELETE: u32 = 4;
        how.share_mode(SHARE_READ | SHARE_DELETE);
    }
    how.open(path)
}

#[derive(Debug, PartialEq)]
pub enum LockState {
    /// We hold the lock.
    Ours(Lock),
    /// Another Dactile has the file open: "pid host since".
    Taken(String),
}

impl std::fmt::Debug for Lock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Lock({})", self.path.display())
    }
}

impl PartialEq for Lock {
    fn eq(&self, other: &Lock) -> bool {
        self.path == other.path
    }
}

pub fn lock_path(play: &Path) -> PathBuf {
    let name = play
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    play.with_file_name(format!(".{name}.dactile-lock"))
}

/// Takes a lock file away, its name free at once. Windows may keep the name
/// of a deleted file for as long as someone has it open: it is deleted
/// under another.
fn remove_lock_file(path: &Path) {
    static GONE: AtomicUsize = AtomicUsize::new(0);
    let n = GONE.fetch_add(1, Ordering::Relaxed);
    let mut aside = path.as_os_str().to_owned();
    aside.push(format!("-{}-{n}", std::process::id()));
    let aside = PathBuf::from(aside);
    if cfg!(windows) && fs::rename(path, &aside).is_ok() {
        let _ = fs::remove_file(aside);
    } else {
        let _ = fs::remove_file(path);
    }
}

/// This computer's name, one word: the lock's line is read by its words.
fn host() -> String {
    let var = |k: &str| std::env::var(k).ok();
    let name = if cfg!(windows) {
        var("COMPUTERNAME")
    } else {
        fs::read_to_string("/etc/hostname")
            .ok()
            .or_else(|| var("HOSTNAME"))
    };
    let name: String = name.unwrap_or_default().split_whitespace().collect();
    if name.is_empty() { "-".into() } else { name }
}

/// Whether a lock left by `pid` on `host` is still held.
fn alive(pid: u32, lock_host: &str) -> bool {
    if lock_host != host() {
        // Another machine (a shared folder): trust it.
        return true;
    }
    if cfg!(target_os = "linux") {
        // The number alone may have gone to another program since a crash.
        fs::read_to_string(format!("/proc/{pid}/comm"))
            .is_ok_and(|name| name.trim().starts_with("dactile"))
    } else {
        true
    }
}

/// Who holds the play open, when another living Dactile does.
pub fn holder(play: &Path) -> Option<String> {
    let held = fs::read_to_string(lock_path(play)).ok()?;
    let mut parts = held.split_whitespace();
    let pid: u32 = parts.next()?.parse().ok()?;
    let lock_host = parts.next().unwrap_or("");
    let since = parts.next().unwrap_or("");
    let system = parts.next().is_some_and(|n| n.starts_with(HELD));
    let path = lock_path(play);
    let living = if system && lock_host == host() {
        !ours().iter().any(|(p, l)| *p == path && *l == held) && held_open(&path)
    } else {
        pid != std::process::id() && alive(pid, lock_host)
    };
    living.then(|| format!("{pid} {lock_host} {since}").trim().to_string())
}

/// Whether the play is open to be written, here or in another Dactile.
pub fn is_open(play: &Path) -> bool {
    let path = lock_path(play);
    ours().iter().any(|(p, _)| *p == path) || holder(play).is_some()
}

/// Locks a lock file just made (not on Windows). Someone looking at it (`held_open`) has it
/// for an instant; a folder on a network may not lock at all.
fn keep_locked(f: &fs::File) -> bool {
    (0..20).any(|_| {
        f.try_lock().is_ok() || {
            std::thread::sleep(Duration::from_millis(1));
            false
        }
    })
}

/// Before the count of a lock whose file the system keeps locked too.
const HELD: char = 'k';

/// "pid host since n name": n, a count of this run's locks, tells two of
/// them apart, `k7` where the file is locked as well; the name, where one is known (`DACTILE_WHO`, given by the
/// web's gate), says who writes.
fn lock_line(held: bool) -> String {
    static LOCKS: AtomicUsize = AtomicUsize::new(0);
    let who: String = std::env::var("DACTILE_WHO")
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!(
        "{} {} {} {}{} {}\n",
        std::process::id(),
        host(),
        Local::now().format("%Y-%m-%dT%H:%M"),
        if held {
            HELD.to_string()
        } else {
            String::new()
        },
        LOCKS.fetch_add(1, Ordering::Relaxed),
        who.trim()
    )
    .replace(" \n", "\n")
}

/// The name of who holds the play, where their lock says it.
pub fn holder_name(play: &Path) -> Option<String> {
    let held = fs::read_to_string(lock_path(play)).ok()?;
    let name = held.trim().splitn(5, ' ').nth(4)?.trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// Takes the lock, unless a living Dactile holds it. A stale lock (its
/// process gone) is taken over.
pub fn lock(play: &Path) -> Result<LockState> {
    let path = lock_path(play);
    // Made new, so of two Dactiles opening the play at once only one gets it.
    for _ in 0..2 {
        match new_lock_file(&path) {
            Ok(mut f) => {
                let held = cfg!(windows) || (cfg!(unix) && keep_locked(&f));
                let line = lock_line(held);
                f.write_all(line.as_bytes())
                    .with_context(|| format!("writing {}", path.display()))?;
                ours().push((path.clone(), line.clone()));
                return Ok(LockState::Ours(Lock {
                    path,
                    line,
                    _held: f,
                }));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if let Some(held) = holder(play) {
                    return Ok(LockState::Taken(held));
                }
                // Stale, or ours from before: away with it, and once more.
                remove_lock_file(&path);
            }
            Err(e) => return Err(e).with_context(|| format!("writing {}", path.display())),
        }
    }
    Ok(LockState::Taken(
        fs::read_to_string(&path)
            .unwrap_or_default()
            .trim()
            .to_string(),
    ))
}

/// Takes the lock whoever holds it: the writer asked for it twice.
pub fn take_over(play: &Path) -> Result<Lock> {
    remove_lock_file(&lock_path(play));
    match lock(play)? {
        LockState::Ours(l) => Ok(l),
        LockState::Taken(who) => anyhow::bail!("{who}"),
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        ours().retain(|(p, l)| *p != self.path || *l != self.line);
        // Only while it is still ours: another Dactile may have taken it over.
        if fs::read_to_string(&self.path).is_ok_and(|held| held == self.line) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

// ------------------------------------------------------------------ history

/// Beside a folder of plays several people share (`<project>/plays/`), in
/// `<project>/`: their history is the project's, whoever saved them.
pub const SHARED_MARK: &str = ".dactile-project";

/// Earlier versions of a play: `~/.local/share/dactile/history/<name>-<hash>/`,
/// or `<project>/history/<name>-<hash>/` for a play of a shared project.
pub fn history_dir(play: &Path) -> PathBuf {
    if let Some(project) = project_of(play) {
        return project.join("history").join(history_name(play));
    }
    history_under(
        &dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")),
        play,
    )
}

/// The shared project's folder `play` is in, if it is in one.
pub fn project_of(play: &Path) -> Option<PathBuf> {
    let full = play.canonicalize().unwrap_or_else(|_| play.to_path_buf());
    // A play sits in a folder of its own, or a few deep, under the plays.
    full.ancestors()
        .skip(1)
        .take(5)
        .find(|d| d.join(SHARED_MARK).exists())
        .map(Path::to_path_buf)
}

/// The same of a play of someone else's, whose data folder is `data`: the
/// web's gate, moving it.
pub fn history_under(data: &Path, play: &Path) -> PathBuf {
    data.join("dactile/history").join(history_name(play))
}

/// The name of the folder its earlier versions are in: it goes by where the
/// play is, so a play that is moved needs its history renamed.
pub fn history_name(play: &Path) -> String {
    let full = play.canonicalize().unwrap_or_else(|_| play.to_path_buf());
    let stem = play
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    // FNV-1a: the same folder for the same path on every run.
    let hash = full
        .to_string_lossy()
        .bytes()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
    format!("{stem}-{:08x}", hash as u32)
}

/// The versions kept, oldest first.
pub fn versions(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| disk::is(p) || p.extension().is_some_and(|e| e == "tex" || e == "txt"))
        .collect();
    out.sort();
    out
}

/// Keeps the play as it is on disk (`snapshot`), a `.dakt` whole: its notes,
/// its corkboard and all else in it, not its text alone.
pub fn keep_version(dir: &Path, play: &Path, force: bool) -> Result<bool> {
    if !disk::is(play) {
        return snapshot(dir, &read(play)?, force);
    }
    let bytes = fs::read(play)?;
    let pack = crate::dakt::Pack::read(&bytes)?;
    // The id alone, given it since, is no change.
    let same = |last: &Path| {
        disk::is(last)
            && disk::load(last).is_ok_and(|mut p| {
                p.id.clone_from(&pack.id);
                p == pack
            })
    };
    keep_one(dir, crate::dakt::EXTENSION, &bytes, force, same)
}

/// Keeps a play's file as it is in `bytes`, not on this disk: another
/// computer's, before it is merged.
pub fn keep_bytes(dir: &Path, bytes: &[u8]) -> Result<bool> {
    let same = |last: &Path| fs::read(last).is_ok_and(|b| b == bytes);
    keep_one(dir, crate::dakt::EXTENSION, bytes, true, same)
}

/// Keeps a version of `text` unless it is the newest one already, or
/// (unless `force`) the newest is younger than a few minutes. Returns
/// whether one was written.
pub fn snapshot(dir: &Path, text: &str, force: bool) -> Result<bool> {
    let ext = if crate::library::is_play(text) {
        "tex"
    } else {
        "txt"
    };
    let same = |last: &Path| fs::read_to_string(last).is_ok_and(|t| t == text);
    keep_one(dir, ext, text.as_bytes(), force, same)
}

fn keep_one(
    dir: &Path,
    ext: &str,
    bytes: &[u8],
    force: bool,
    same: impl Fn(&Path) -> bool,
) -> Result<bool> {
    let kept = versions(dir);
    if let Some(last) = kept.last() {
        let young = || {
            modified(last)
                .and_then(|m| m.elapsed().ok())
                .is_some_and(|age| age < HISTORY_EVERY)
        };
        if (!force && young()) || same(last) {
            return Ok(false);
        }
    }
    fs::create_dir_all(dir)?;
    // To the millisecond: two at once (theirs and ours, on a conflict) keep
    // both, and the names still sort by time.
    let mut name;
    loop {
        name = dir.join(format!(
            "{}.{ext}",
            Local::now().format("%Y%m%d-%H%M%S%.3f")
        ));
        if !name.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    write_atomic_bytes(&name, bytes)?;
    for old in outgrown(&kept) {
        let _ = fs::remove_file(old);
    }
    Ok(true)
}

/// The versions (oldest first, one more about to join them) that go: the
/// newest all stay, then one a day, then one a month, so a year's writing is
/// still a few hundred small files.
fn outgrown(kept: &[PathBuf]) -> Vec<&PathBuf> {
    // "20261115-021500.123.tex": its day is the first eight, its month six.
    let name = |p: &PathBuf| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut days: Vec<String> = Vec::new();
    let mut months: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for old in kept.iter().rev().skip(HISTORY_KEEP - 1) {
        let Some(n) = name(old).filter(|n| n.len() >= 8 && n.is_char_boundary(8)) else {
            continue;
        };
        let (day, month) = (n[..8].to_string(), n[..6].to_string());
        if days.len() < HISTORY_DAYS {
            if days.contains(&day) {
                out.push(old);
            } else {
                days.push(day);
                months.push(month);
            }
        } else if months.contains(&month) {
            out.push(old);
        } else {
            months.push(month);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("dactile-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    // Windows makes links for its administrators alone.
    #[cfg(unix)]
    #[test]
    fn atomic_write_through_a_link() {
        let d = tmp("link");
        let real = d.join("oyun.tex");
        let link = d.join("kisayol.tex");
        fs::write(&real, "eski").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write_atomic(&link, "yeni").unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_to_string(&real).unwrap(), "yeni");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn atomic_write_keeps_bytes() {
        let d = tmp("write");
        let p = d.join("oyun.tex");
        write_atomic(&p, "a\r\nb").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"a\r\nb");
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        fs::remove_dir_all(d).unwrap();
    }

    // Unix's own programs and process ids.
    #[cfg(unix)]
    #[test]
    fn locking() {
        let d = tmp("lock");
        let p = d.join("oyun.tex");
        fs::write(&p, "x").unwrap();
        let LockState::Ours(l) = lock(&p).unwrap() else {
            panic!()
        };
        assert!(lock_path(&p).exists());
        // Another living Dactile's lock is respected: a program of that name.
        let other = d.join("dactile-other");
        // A link, not a copy: a copy still open for writing when another
        // test's thread forks can't be run ("text file busy"); the name
        // run is what the process is called.
        std::os::unix::fs::symlink("/bin/sleep", &other).unwrap();
        let mut child = std::process::Command::new(&other)
            .arg("30")
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let living = format!("{} {} now", child.id(), host());
        fs::write(lock_path(&p), &living).unwrap();
        assert!(matches!(lock(&p).unwrap(), LockState::Taken(_)));
        // Any other program with the number is not one.
        fs::write(lock_path(&p), format!("1 {} now", host())).unwrap();
        assert!(matches!(lock(&p).unwrap(), LockState::Ours(_)));
        // A dead process's lock is taken over.
        fs::write(lock_path(&p), format!("4000000000 {} now", host())).unwrap();
        let LockState::Ours(l2) = lock(&p).unwrap() else {
            panic!()
        };
        // Taken over by hand from a living one, and the old holder's going
        // leaves it alone.
        fs::write(lock_path(&p), &living).unwrap();
        let l3 = take_over(&p).unwrap();
        let _ = child.kill();
        let _ = child.wait();
        drop(l);
        drop(l2);
        assert!(lock_path(&p).exists());
        drop(l3);
        assert!(!lock_path(&p).exists());
        // One the system keeps locked is alive whatever its number says, and
        // gone when nobody has it open: numbers mean nothing between boxes.
        let line = format!("{} {} now k0 Ada\n", std::process::id(), host());
        fs::write(lock_path(&p), &line).unwrap();
        let theirs = fs::File::open(lock_path(&p)).unwrap();
        theirs.lock().unwrap();
        assert!(matches!(lock(&p).unwrap(), LockState::Taken(_)));
        drop(theirs);
        assert!(matches!(lock(&p).unwrap(), LockState::Ours(_)));
        fs::remove_dir_all(d).unwrap();
    }

    /// This test run again as another Dactile, which is then cut off: its
    /// lock holds while it lives, and not after.
    #[test]
    fn a_crash_lets_the_play_go() {
        const PLAY: &str = "DACTILE_TEST_HOLDS";
        if let Some(p) = std::env::var_os(PLAY) {
            let _l = lock(Path::new(&p)).unwrap();
            std::thread::sleep(Duration::from_secs(60));
            return;
        }
        let d = tmp("crash");
        let p = d.join("oyun.dakt");
        fs::write(&p, "x").unwrap();
        let mut other = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "file::tests::a_crash_lets_the_play_go"])
            .env(PLAY, &p)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let written = || fs::read_to_string(lock_path(&p)).is_ok_and(|t| t.ends_with('\n'));
        for _ in 0..600 {
            if written() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let state = lock(&p);
        let who = holder(&p);
        other.kill().unwrap();
        other.wait().unwrap();
        let LockState::Taken(told) = state.unwrap() else {
            panic!("taken from one who lives")
        };
        assert!(told.starts_with(&format!("{} {}", other.id(), host())));
        assert_eq!(who, Some(told));
        // Cut off, it left its lock behind; the play opens to write.
        assert!(lock_path(&p).exists());
        assert_eq!(holder(&p), None);
        let LockState::Ours(l) = lock(&p).unwrap() else {
            panic!("held by no one")
        };
        // One's own from before, too.
        let LockState::Ours(l2) = lock(&p).unwrap() else {
            panic!("our own")
        };
        drop(l);
        assert!(lock_path(&p).exists());
        drop(l2);
        assert!(!lock_path(&p).exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_shared_project_keeps_its_plays_history() {
        let dir = std::env::temp_dir().join(format!("dactile-shared-{}", std::process::id()));
        let play = dir.join("plays/kar-masali/kar-masali.tex");
        fs::create_dir_all(play.parent().unwrap()).unwrap();
        fs::write(&play, "x").unwrap();
        assert!(!history_dir(&play).starts_with(&dir));
        fs::write(dir.join(SHARED_MARK), "").unwrap();
        let canon = dir.canonicalize().unwrap();
        assert!(history_dir(&play).starts_with(canon.join("history")));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn history_keeps_changes_only() {
        let d = tmp("history");
        assert!(snapshot(&d, "bir", false).unwrap());
        assert!(!snapshot(&d, "bir", true).unwrap());
        // Too soon after the last one, unless forced.
        assert!(!snapshot(&d, "iki", false).unwrap());
        std::thread::sleep(Duration::from_millis(1100));
        assert!(snapshot(&d, "iki", true).unwrap());
        // The same second: a second name, not over the first.
        assert!(snapshot(&d, "üç", true).unwrap());
        assert!(snapshot(&d, "dört", true).unwrap());
        assert_eq!(versions(&d).len(), 4);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_new_plays_version_is_the_whole_of_it() {
        let d = tmp("history-dakt");
        let (play, kept) = (d.join("kar.dakt"), d.join("history"));
        write_play(&play, "Kar\n\nADA: Kar.\n").unwrap();
        assert!(keep_version(&kept, &play, true).unwrap());
        assert!(!keep_version(&kept, &play, true).unwrap());
        crate::notes::Notes::change(&play, |n| {
            n.list.push(crate::notes::Note {
                text: "Burası uzun.".into(),
                ..Default::default()
            });
            Ok(())
        })
        .unwrap();
        assert!(!keep_version(&kept, &play, false).unwrap(), "too soon");
        assert!(keep_version(&kept, &play, true).unwrap());
        let all = versions(&kept);
        assert_eq!(all.len(), 2);
        let last = disk::load(&all[1]).unwrap();
        assert_eq!(last.notes.list[0].text, "Burası uzun.");
        assert_eq!(read(&all[0]).unwrap(), "Kar\n\nADA: Kar.\n");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn old_versions_thin_out_to_one_a_day_then_one_a_month() {
        // Three a day for 200 days of 2026, oldest first.
        let mut kept = Vec::new();
        for day in 0..200 {
            let date =
                chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::Duration::days(day);
            for hour in [9, 13, 21] {
                kept.push(PathBuf::from(format!(
                    "/h/{}-{hour:02}0000.000.tex",
                    date.format("%Y%m%d")
                )));
            }
        }
        let gone = outgrown(&kept);
        let stay: Vec<&PathBuf> = kept.iter().filter(|p| !gone.contains(p)).collect();
        // The newest 99 (one more is on its way), untouched.
        assert!(kept[kept.len() - 99..].iter().all(|p| stay.contains(&p)));
        let older = &stay[..stay.len() - 99];
        // Before them, the day's last one for 60 days...
        let daily = &older[older.len() - 60..];
        assert!(
            daily
                .iter()
                .all(|p| p.to_string_lossy().contains("-210000"))
        );
        // ...and before those one a month; April has its days above already.
        let monthly = &older[..older.len() - 60];
        let months: Vec<String> = monthly
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy()[..6].to_string())
            .collect();
        assert_eq!(months, ["202601", "202602", "202603"]);
        // What isn't a version by its name is left alone.
        assert!(outgrown(&[PathBuf::from("/h/x.tex")]).is_empty());
    }
}
