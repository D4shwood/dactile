//! This computer's plays kept in step with the site it is linked to
//! (`dactile::sync`), once their writer has said yes to it: in a thread of
//! its own, a moment after something is written here and every little while
//! for what is written there. The window is told in one event, `sync`.

use crate::site::{self, Link};
use dactile::dakt::disk;
use dactile::merge::Clash;
use dactile::site::{List, Put};
use dactile::sync::{Far, Fault, Near, Round, Word};
use dactile_backend::{Ctx, Res, err};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// With nothing written here, the site is asked this often while the window
/// is in use, and this often behind others.
const EVERY: Duration = Duration::from_secs(45);
const SELDOM: Duration = Duration::from_secs(300);
/// Several things written one after the other go together.
const SOON: Duration = Duration::from_secs(2);
/// As the window closes, what was just written is given this long to go.
const LAST: Duration = Duration::from_secs(6);

#[derive(Default)]
pub struct Sync {
    inner: Mutex<Inner>,
    wake: Condvar,
}

#[derive(Default)]
struct Inner {
    woken: bool,
    /// The site that says it keeps plays in step, asked once.
    can: Option<String>,
    /// Why the last round couldn't be done.
    away: Option<String>,
    /// What the window was last told.
    told: Vec<(PathBuf, Word)>,
}

impl Sync {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A round soon.
    pub fn wake(&self) {
        self.lock().woken = true;
        self.wake.notify_all();
    }

    fn wait(&self, long: Duration) {
        let i = self.lock();
        let waited = self.wake.wait_timeout_while(i, long, |i| !i.woken);
        let (mut i, _) = waited.unwrap_or_else(|e| e.into_inner());
        if i.woken {
            i.woken = false;
            drop(i);
            std::thread::sleep(SOON);
        }
    }
}

/// The backend's commands after which there may be something to send.
pub fn writes(name: &str) -> bool {
    [
        "save",
        "leave",
        "close",
        "example",
        "rehearsal",
        "create",
        "begin",
        "import_write",
        "import_write_all",
        "follow_title",
        "learn",
    ]
    .contains(&name)
        || [
            "play_",
            "archive_",
            "note",
            "summary_set",
            "scene_",
            "corkboard_edit",
            "casting_edit",
        ]
        .iter()
        .any(|p| name.starts_with(p))
}

fn near(app: &AppHandle, link: &Link) -> Near {
    let plays = app.state::<Ctx>().lock().cfg.plays_dir();
    Near::new(
        &dactile::sync::root(),
        &format!("{} {}", link.url, link.id),
        plays,
    )
}

fn both(app: &AppHandle) -> Result<Near, String> {
    let link = site::read().ok_or_else(|| "signed out".to_string())?;
    Ok(near(app, &link))
}

// -------------------------------------------------------------- the site

impl Link {
    fn ask(
        &self,
        method: &str,
        path: &str,
        with: &[(&str, &str)],
        body: &[u8],
    ) -> Result<Vec<u8>, Fault> {
        let url = format!("{}/api/esle{path}", self.url);
        let mut r = ureq::http::Request::builder()
            .method(method)
            .uri(url)
            .header("authorization", format!("Bearer {}", self.token))
            .header("x-dactile", "1");
        let json = body.first() == Some(&b'{');
        if json {
            r = r.header("content-type", "application/json");
        }
        for (k, v) in with {
            r = r.header(*k, site::encode(v));
        }
        let a = site::agent();
        let sent = match method {
            "GET" => r.body(()).map_err(away)?.pipe(|r| a.run(r)),
            _ => r.body(body).map_err(away)?.pipe(|r| a.run(r)),
        };
        let got = sent.map_err(|e| Fault::Away(site::unreachable(e)))?;
        let status = got.status().as_u16();
        site::answer(got).map_err(|e| match status {
            // Signed out, or the site itself is down: no play's fault.
            200..=299 | 401 | 404 | 500.. => Fault::Away(e),
            _ => Fault::Here(e),
        })
    }
}

fn away(e: impl std::fmt::Display) -> Fault {
    Fault::Away(e.to_string())
}

trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl<T> Pipe for T {}

fn read<T: serde::de::DeserializeOwned>(b: &[u8]) -> Result<T, Fault> {
    serde_json::from_slice(b).map_err(away)
}

impl Far for Link {
    fn list(&self) -> Result<List, Fault> {
        read(&self.ask("GET", "", &[], &[])?)
    }
    fn get(&self, id: &str) -> Result<Vec<u8>, Fault> {
        self.ask("GET", &format!("/{id}"), &[], &[])
    }
    fn put(&self, id: &str, had: &str, at: &str, bytes: &[u8]) -> Result<Put, Fault> {
        let with = [("x-had", had), ("x-at", at)];
        read(&self.ask("POST", &format!("/{id}"), &with, bytes)?)
    }
    fn archive(&self, id: &str, on: bool) -> Result<(), Fault> {
        let body = json!({ "on": on }).to_string();
        self.ask("POST", &format!("/{id}/arsiv"), &[], body.as_bytes())
            .map(drop)
    }
    fn erase(&self, id: &str) -> Result<(), Fault> {
        self.ask("POST", &format!("/{id}/sil"), &[], b"{}")
            .map(drop)
    }
}

// ------------------------------------------------------------ the thread

/// What the window is told.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Told {
    changed: Vec<PathBuf>,
    came: Vec<PathBuf>,
    split: Vec<PathBuf>,
    erased: Vec<PathBuf>,
    words: Vec<(PathBuf, Word)>,
    away: Option<String>,
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            match round(&app) {
                // Something was written meanwhile: once more, not forever.
                Some(r) if r.again => app.state::<Sync>().wake(),
                _ => {}
            }
            let used = app
                .webview_windows()
                .values()
                .any(|w| w.is_focused().unwrap_or(true));
            app.state::<Sync>().wait(if used { EVERY } else { SELDOM });
        }
    });
}

/// The window is gone: what was written last goes too, if it can at once.
pub fn last(app: &AppHandle) {
    let (done, wait) = std::sync::mpsc::channel();
    let app = app.clone();
    std::thread::spawn(move || {
        round(&app);
        let _ = done.send(());
    });
    let _ = wait.recv_timeout(LAST);
}

/// Whether the site keeps plays in step: the real one does, the trial one
/// doesn't, and an old one says nothing of it.
fn can(app: &AppHandle, link: &Link) -> Result<bool, String> {
    let sync = app.state::<Sync>();
    if sync.lock().can.as_ref() == Some(&link.url) {
        return Ok(true);
    }
    let r = site::agent()
        .get(format!("{}/api/door", link.url))
        .call()
        .map_err(site::unreachable)?;
    let door: Value = serde_json::from_slice(&site::answer(r)?).map_err(|e| e.to_string())?;
    let yes = door["sync"] == json!(dactile::sync::SPEAKS);
    if yes {
        sync.lock().can = Some(link.url.clone());
    }
    Ok(yes)
}

fn round(app: &AppHandle) -> Option<Round> {
    let link = site::read()?;
    let near = near(app, &link);
    if !near.state().agreed {
        return None;
    }
    let done = match can(app, &link) {
        Ok(true) => near.round(&link).map_err(|e| match e {
            Fault::Away(e) | Fault::Here(e) => e,
        }),
        Ok(false) => return None,
        Err(e) => Err(e),
    };
    let sync = app.state::<Sync>();
    let mut told = Told {
        words: near.words(),
        ..Told::default()
    };
    let (round, failed) = match done {
        Ok(r) => (r, None),
        Err(e) => (Round::default(), Some(e)),
    };
    told.away.clone_from(&failed);
    told.changed.clone_from(&round.changed);
    told.came.clone_from(&round.came);
    told.split.clone_from(&round.split);
    told.erased.clone_from(&round.erased);
    let mut i = sync.lock();
    let news = round != Round::default() || i.told != told.words || i.away != failed;
    i.told.clone_from(&told.words);
    i.away = failed;
    drop(i);
    if news {
        let _ = app.emit("sync", told);
    }
    Some(round)
}

// -------------------------------------------------------------- commands

/// How it stands, for the window as it opens.
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    /// Linked to a site that keeps plays in step.
    can: bool,
    asked: bool,
    agreed: bool,
    away: Option<String>,
    words: Vec<(PathBuf, Word)>,
}

async fn off<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn sync_status(app: AppHandle) -> Res<Option<Status>> {
    off(move || {
        let Some(link) = site::read() else {
            return Ok(None);
        };
        let near = near(&app, &link);
        let state = near.state();
        let (can, away) = match can(&app, &link) {
            Ok(can) => (can, None),
            Err(e) => (state.agreed, Some(e)),
        };
        Ok(Some(Status {
            can,
            asked: state.asked,
            agreed: state.agreed,
            away,
            words: near.words(),
        }))
    })
    .await
}

/// Yes, or not now; or no longer: what is on the site stays there.
#[tauri::command]
pub async fn sync_agree(app: AppHandle, yes: bool) -> Res<()> {
    off(move || {
        both(&app)?
            .change(|s| (s.asked, s.agreed) = (true, yes))
            .map_err(err)?;
        app.state::<Sync>().wake();
        Ok(())
    })
    .await
}

#[tauri::command]
pub fn sync_now(app: AppHandle) {
    app.state::<Sync>().wake();
}

/// The play is kept on this computer alone, or goes to the site again.
#[tauri::command]
pub async fn sync_here(app: AppHandle, path: PathBuf, on: bool) -> Res<()> {
    off(move || {
        let link = site::read().ok_or("signed out")?;
        let near = near(&app, &link);
        if on {
            let id = disk::id(&path).map_err(err)?;
            near.set_here(&id, true).map_err(err)?;
        } else {
            near.send(&path, &link).map_err(err)?;
        }
        app.state::<Sync>().wake();
        Ok(())
    })
    .await
}

/// A second file of a play is a play of its own.
#[tauri::command]
pub async fn sync_own(app: AppHandle, path: PathBuf) -> Res<()> {
    off(move || {
        disk::new_play(&path).map_err(err)?;
        app.state::<Sync>().wake();
        Ok(())
    })
    .await
}

/// Erased for good from the archive here, and from the site.
#[tauri::command]
pub async fn sync_erase(app: AppHandle, at: PathBuf) -> Res<()> {
    off(move || {
        let near = both(&app)?;
        near.erase(&at).map_err(err)?;
        app.state::<Sync>().wake();
        Ok(())
    })
    .await
}

/// What both sides had changed in the play, still to be chosen from.
#[tauri::command]
pub async fn sync_clashes(app: AppHandle, path: PathBuf) -> Res<Vec<Clash>> {
    off(move || Ok(both(&app).map(|n| n.clashes(&path)).unwrap_or_default())).await
}

#[tauri::command]
pub async fn sync_settled(app: AppHandle, path: PathBuf, clash: Clash) -> Res<()> {
    off(move || match both(&app) {
        Ok(near) => near.settled(&path, &clash).map_err(err),
        Err(_) => Ok(()),
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_writes_a_play_wakes_it() {
        for name in [
            "save",
            "play_archive",
            "archive_back",
            "note_add",
            "corkboard_edit",
        ] {
            assert!(writes(name), "{name}");
        }
        for name in ["home", "page", "open", "corkboard", "suggest"] {
            assert!(!writes(name), "{name}");
        }
    }
}
