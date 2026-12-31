//! The gate: one site for many people, each with a Dactile of their own.
//!
//! The backend keeps one person's settings, cache and open play for a whole
//! process. So a person gets a process: a `dactile-server` of their own, on
//! a port only this machine reaches, over their own folder
//! (`people/<id>/`). The gate is what the browser talks to. It knows who is
//! signed in, starts their server when they come, passes their requests on
//! with a word only it and that server know, and stops the server when they
//! have been away a while.
//!
//! People have accounts (`people.rs`): a user name and a password, or the
//! Google account of their address. No one makes one of their own: the
//! owner invites them by mail (`mail.rs`), and the invitation's link is the
//! way to an account. A forgotten password is set anew by a link mailed to
//! the address, or one the owner makes and passes on.

use crate::door::{self, Door};
use crate::google::Google;
use crate::mail::{self, Mail};
use crate::people::{self, Account, Errand, Person};
use crate::projects::{self, Mode, Role};
use crate::room::{self, Rooms};
use crate::{COOKIE, GATE, address, cookie, fail, leave, links, session, share, terms};
use axum::body::Body;
use axum::extract::{Path as Url, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::any;
use axum::{Extension, Json, Router};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

mod account;
mod outside;
mod owner;
mod plays;

use outside::{Asked, Trip};

/// A person's server, while it runs.
struct Theirs {
    port: u16,
    /// What the gate says to it with every request: its only way in.
    word: String,
    process: std::sync::Mutex<std::process::Child>,
    /// The second it was last asked something.
    asked: AtomicU64,
}

impl Theirs {
    fn running(&self) -> bool {
        let mut p = self.process.lock().unwrap_or_else(|e| e.into_inner());
        matches!(p.try_wait(), Ok(None))
    }
}

impl Theirs {
    /// Stopped now, whoever is still waiting for an answer from it.
    fn stop(&self) {
        let mut p = self.process.lock().unwrap_or_else(|e| e.into_inner());
        let _ = p.kill();
        let _ = p.wait();
        // Boxed, what was waited for is the box: the server in it goes with
        // it, a moment later. Nothing of its is touched before that.
        let at = std::net::SocketAddr::from(([127, 0, 0, 1], self.port));
        for _ in 0..200 {
            if std::net::TcpStream::connect_timeout(&at, Duration::from_millis(50)).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Theirs {
    fn drop(&mut self) {
        self.stop();
    }
}

/// What someone who came by a link may keep, in megabytes.
const BY_LINK_MB: &str = "200";

pub struct Gate {
    /// Everything: `gate/` (the list, the sessions, the links) and
    /// `people/<id>/` (each person's own).
    pub home: PathBuf,
    /// The cookie gets `Secure` behind HTTPS.
    pub secure: bool,
    /// The `dactile-server` program each person gets.
    pub server: PathBuf,
    /// A server nobody has asked anything this long is stopped.
    pub idle: Duration,
    /// Signing in with Google, where it is set up.
    pub google: Option<Google>,
    /// Sending mail, where it is set up.
    pub mail: Option<Mail>,
    /// The site as browsers reach it, for links in mail:
    /// `https://oyun.example`.
    pub site: String,
    /// `pbe` on the site friends try things on before the real one gets
    /// them: the page then says it is a trial. Empty on the real site.
    pub stage: String,
    /// Each person's server runs in a box (`boxed.rs`).
    pub boxed: bool,
    /// Anyone may make an account of their own until the site has this many
    /// people; at 0, only who is invited.
    pub open: usize,
    /// The site's text on privacy and use (`terms.rs`). With none, no one
    /// opens an account uninvited, whatever `open` says.
    pub terms: Option<PathBuf>,
    /// Who asked for an account today, against mail sent without end.
    asked: std::sync::Mutex<Asked>,
    door: Door,
    /// The browsers accounts were signed in from (`KNOWN`).
    known: Door,
    /// What trips to Google were set out on for, by their state; one that
    /// only signs in isn't here.
    trips: std::sync::Mutex<HashMap<String, (u64, Trip)>>,
    running: tokio::sync::Mutex<HashMap<String, Arc<Theirs>>>,
    client: Client<HttpConnector, Body>,
    /// The projects' plays open now, written live (`room.rs`).
    pub rooms: Arc<Rooms>,
    /// Desktops asking to be linked, by the word they wait with.
    linking: std::sync::Mutex<HashMap<String, Linking>>,
    /// A linked desktop's way into a room, used once: whose, which play,
    /// the second it ends.
    tickets: std::sync::Mutex<HashMap<String, (String, String, u64)>>,
}

/// A desktop asking to be linked: the code it shows, its name, and who
/// said yes to it.
struct Linking {
    code: String,
    name: String,
    ends: u64,
    by: Option<String>,
    denied: bool,
}

type Shared = Arc<Gate>;

impl Gate {
    pub fn new(home: PathBuf, server: PathBuf, secure: bool) -> Gate {
        Gate {
            door: Door::open(home.join("gate/secret/sessions")),
            known: Door::open(home.join("gate/secret/known")),
            home: home.clone(),
            secure,
            server,
            idle: Duration::from_secs(20 * 60),
            google: None,
            mail: None,
            site: "http://127.0.0.1:1430".into(),
            stage: String::new(),
            boxed: false,
            open: 0,
            terms: None,
            asked: std::sync::Mutex::new(Asked::default()),
            trips: std::sync::Mutex::new(HashMap::new()),
            running: tokio::sync::Mutex::new(HashMap::new()),
            client: Client::builder(TokioExecutor::new()).build(HttpConnector::new()),
            rooms: Rooms::new(home.clone()),
            linking: std::sync::Mutex::new(HashMap::new()),
            tickets: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// The person's server, started if it isn't running.
    async fn theirs(&self, id: &str) -> Result<Arc<Theirs>, String> {
        let mut running = self.running.lock().await;
        if let Some(t) = running.get(id) {
            if t.running() {
                t.asked.store(door::now(), Ordering::Relaxed);
                return Ok(t.clone());
            }
            running.remove(id);
        }
        // Someone erased a moment ago gets no new folder.
        let person = people::find(&self.home, id)
            .filter(|p| !p.over())
            .ok_or_else(|| format!("{id} is not on the list"))?;
        let folder = people::folder(&self.home, id);
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        // A port nobody has: asked for, looked at, given back.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .map_err(|e| e.to_string())?
            .port();
        let word = door::random().map_err(|e| e.to_string())?;
        let reach = serde_json::to_string(&projects::reach(&self.home, id)).unwrap_or_default();
        let (by_link, who) = (person.by_link, person.name);
        let mut c = if self.boxed {
            self.in_box(&folder, id)?
        } else {
            std::process::Command::new(&self.server)
        };
        c.env("DACTILE_DATA", &folder)
            .env("DACTILE_PROJECTS", reach)
            .env("DACTILE_WHO", who)
            .env("DACTILE_ADDR", format!("127.0.0.1:{port}"))
            .env("DACTILE_GATE_WORD", &word)
            // The gate serves the pages itself, and has no password to give.
            .env_remove("DACTILE_WEB")
            .env_remove("DACTILE_PASSWORD")
            // What is the gate's alone stays with the gate.
            .env_remove("DACTILE_GOOGLE_SECRET")
            .env_remove("DACTILE_GOOGLE_ID")
            .env_remove("DACTILE_MAIL_PASS")
            .env_remove("DACTILE_MAIL_USER")
            // Held open for as long as the gate lives: the server leaves
            // when it closes, however the gate went.
            .stdin(std::process::Stdio::piped());
        // Someone who came by a link and nobody invited gets less room.
        if by_link {
            c.env("DACTILE_QUOTA_MB", BY_LINK_MB);
        }
        let process = c
            .spawn()
            .map_err(|e| format!("{}: {e}", self.server.display()))?;
        let theirs = Arc::new(Theirs {
            port,
            word,
            process: std::sync::Mutex::new(process),
            asked: AtomicU64::new(door::now()),
        });
        // It answers once it has read its settings: a moment.
        for _ in 0..200 {
            if tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .is_ok()
            {
                running.insert(id.to_string(), theirs.clone());
                return Ok(theirs);
            }
            if !theirs.running() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Err(format!("the server for {id} didn't start"))
    }

    /// A person's server in a box with their folder and their projects.
    fn in_box(&self, folder: &Path, id: &str) -> Result<std::process::Command, String> {
        let real = |p: &Path| {
            p.canonicalize()
                .map_err(|e| format!("{}: {e}", p.display()))
        };
        let mut writes = vec![real(folder)?];
        for r in projects::reach(&self.home, id) {
            // The whole project's: its plays' history is beside them.
            writes.push(real(r.dir.parent().unwrap_or(&r.dir))?);
        }
        // How the backup went, which the start screen says, and the words.
        let backup = std::env::var_os("DACTILE_BACKUP").map(PathBuf::from);
        let dict = std::env::var_os("DACTILE_DICT").map(PathBuf::from);
        let reads: Vec<&Path> = [backup.as_deref().and_then(Path::parent), dict.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        let writes: Vec<&Path> = writes.iter().map(PathBuf::as_path).collect();
        let mut c = crate::boxed::server(&real(&self.server)?, &writes, &reads);
        c.env("DACTILE_SANDBOX", "bwrap");
        for name in ["DACTILE_BACKUP", "DACTILE_DICT", "DACTILE_QUOTA_MB"] {
            if let Some(v) = std::env::var_os(name) {
                c.env(name, v);
            }
        }
        Ok(c)
    }

    /// Stops the servers nobody has asked anything for `idle`, and those of
    /// people taken off the list.
    pub async fn rest(&self) {
        let listed: Vec<String> = people::list(&self.home).into_iter().map(|p| p.id).collect();
        let before = door::now().saturating_sub(self.idle.as_secs());
        self.running.lock().await.retain(|id, t| {
            listed.contains(id) && t.asked.load(Ordering::Relaxed) > before && t.running()
        });
    }

    /// Tells those whose account ends soon, and erases those whose time is
    /// up (`leave.rs`).
    pub async fn see_off(&self) {
        for p in leave::near(&self.home) {
            self.tell_leaving(&p).await;
        }
        for p in people::list(&self.home).into_iter().filter(Person::over) {
            self.sign_out_all(&p.id);
            // What the rooms have goes to the disk: others keep their plays.
            self.rooms.save_for(&p.id);
            let done = {
                // Held to the end: no server of theirs starts meanwhile.
                let mut running = self.running.lock().await;
                if let Some(t) = running.remove(&p.id) {
                    t.stop();
                }
                let (home, id) = (self.home.clone(), p.id.clone());
                tokio::task::spawn_blocking(move || leave::erase(&home, &id)).await
            };
            let (went, stayed) = match done {
                Ok(Ok(all)) => all,
                Ok(Err(e)) => {
                    eprintln!("{} not erased: {e}", p.id);
                    continue;
                }
                Err(e) => {
                    eprintln!("{} not erased: {e}", p.id);
                    continue;
                }
            };
            self.rooms.check_gone();
            for q in &went {
                let _one = links::one_at_a_time();
                if let Err(e) = links::forget(&self.home, &q.id) {
                    eprintln!("{}: {e}", q.id);
                }
            }
            let others: Vec<String> = went
                .iter()
                .chain(&stayed)
                .flat_map(|q| q.members.keys().cloned())
                .collect();
            self.restart(&others).await;
            for q in went.iter().chain(&stayed) {
                self.rooms.project_changed(&q.id, None);
            }
            self.rooms.people_changed();
            if p.checked {
                send(self, &p.mail, mail::say::left(&p.name)).await;
            }
        }
    }

    /// A mail to someone whose account is to be erased, if their address is
    /// known to be theirs.
    async fn tell_leaving(&self, p: &Person) {
        if let Some(l) = p.leaving.as_ref().filter(|_| p.checked) {
            // Who asked for it themselves stops it by the mail too.
            let stay = (!l.sent)
                .then(|| leave::way_to_stay(&self.home, p).ok())
                .flatten()
                .map(|code| link(self, &format!("/kal/{code}")));
            let words = mail::say::leaving(&p.name, &day(l.ends), stay.as_deref(), &self.site);
            send(self, &p.mail, words).await;
        }
    }

    /// Out everywhere, and no browser known as theirs any more: whoever has
    /// one of them is guessing like anyone else.
    fn sign_out_all(&self, who: &str) {
        self.door.sign_out_all(who);
        self.known.sign_out_all(who);
    }

    /// Stops `who`'s servers, for them to start again with what changed:
    /// the projects they reach, their name.
    pub async fn restart(&self, who: &[String]) {
        self.running.lock().await.retain(|id, _| !who.contains(id));
    }

    /// Shares `who`'s own `play` (`share.rs`). Their server is stopped
    /// first and none starts until it is done: it would hold the play.
    async fn share(
        &self,
        who: &str,
        play: PathBuf,
    ) -> Result<(projects::Project, PathBuf), String> {
        let mut running = self.running.lock().await;
        if let Some(t) = running.remove(who) {
            t.stop();
        }
        let (home, who) = (self.home.clone(), who.to_string());
        tokio::task::spawn_blocking(move || share::start(&home, &who, &play))
            .await
            .map_err(|e| e.to_string())?
    }

    /// The port of a person's server, if it runs.
    pub async fn port_of(&self, id: &str) -> Option<u16> {
        self.running.lock().await.get(id).map(|t| t.port)
    }

    fn linking(&self) -> std::sync::MutexGuard<'_, HashMap<String, Linking>> {
        self.linking.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn tickets(&self) -> std::sync::MutexGuard<'_, HashMap<String, (String, String, u64)>> {
        self.tickets.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// How many people's servers are running.
    pub async fn awake(&self) -> usize {
        self.running.lock().await.len()
    }
}

/// Every way in is one of these files': `outside.rs` has the ones for which
/// no one need be signed in, and there are no others; behind `guard`, one's
/// own account (`account.rs`), the plays shared (`plays.rs`), and the owner's
/// list (`owner.rs`), which has a guard more.
pub fn router(gate: Shared, web: Option<PathBuf>) -> Router {
    let inside = account::routes()
        .merge(plays::routes())
        .merge(owner::routes())
        // What isn't the gate's own is the person's server's.
        .route("/{*rest}", any(pass))
        .route_layer(middleware::from_fn_with_state(gate.clone(), guard));
    let app = Router::new()
        .nest("/api", outside::routes().merge(inside))
        .merge(outside::pages())
        .with_state(gate);
    match web {
        Some(dir) => app.fallback_service(crate::pages(&dir)),
        None => app,
    }
    .layer(axum::middleware::map_response(newest))
}

/// A page is asked for again each time it is opened: a browser keeping its
/// own would go on showing the Dactile from before the site was updated.
/// What the page names has its version in its name, and is kept.
async fn newest(mut r: Response) -> Response {
    let h = r.headers_mut();
    let page = h
        .get(header::CONTENT_TYPE)
        .is_some_and(|k| k.as_bytes().starts_with(b"text/html"));
    if page && !h.contains_key(header::CACHE_CONTROL) {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    }
    r
}

/// Only a signed-in browser of someone still on the list gets through, and
/// a write must carry the interface's own header.
async fn guard(State(g): State<Shared>, mut req: Request, next: Next) -> Response {
    let person = session(req.headers())
        .and_then(|t| g.door.who(&t))
        .and_then(|id| people::find(&g.home, &id))
        .filter(|p| !p.over());
    let Some(person) = person else {
        return fail(StatusCode::UNAUTHORIZED, "signed out");
    };
    let reads = [Method::GET, Method::HEAD].contains(req.method());
    if !reads && !req.headers().contains_key("x-dactile") {
        return fail(StatusCode::FORBIDDEN, "no x-dactile header");
    }
    req.extensions_mut().insert(person);
    next.run(req).await
}

fn l(tr: &'static str, en: &'static str) -> &'static str {
    dactile::lang::l(tr, en)
}

/// Whether people's computers keep their plays in step with this site: the
/// real one's alone. To the trial site a play goes only as it is sent there.
fn syncs(g: &Gate) -> bool {
    g.stage != "pbe"
}

fn gone() -> String {
    format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

/// Whether a request came from a page of this site. Browsers of today say
/// so themselves (`Sec-Fetch-Site`); older ones give the page's origin. A
/// browser that says nothing is let through: they all do say, sending to
/// another site. (Behind the site's `Referrer-Policy: no-referrer`, Firefox
/// gives the origin "null" even for our own page; it says Sec-Fetch-Site
/// too, so it never gets that far.)
fn own_page(headers: &HeaderMap) -> bool {
    let said = |name: &str| {
        headers
            .get(name)
            .and_then(|v: &HeaderValue| v.to_str().ok())
    };
    if let Some(site) = said("sec-fetch-site") {
        return site == "same-origin";
    }
    let (Some(origin), Some(host)) = (said("origin"), said("host")) else {
        return true;
    };
    origin
        .split_once("://")
        .is_some_and(|(_, from)| from == host)
}

fn too_many() -> Response {
    fail(
        StatusCode::TOO_MANY_REQUESTS,
        l(
            "Çok fazla deneme: on beş dakika sonra yine dene.",
            "Too many tries: try again in fifteen minutes.",
        ),
    )
}

fn not_from_here() -> Response {
    fail(StatusCode::FORBIDDEN, "not from this site")
}

/// The cookie of a browser an account was signed in from: with it, others'
/// wrong guesses at that account's password don't keep its person out. It
/// signs no one in.
const KNOWN: &str = "dactile-taninan";

/// Lax, not Strict: the first page after a trip to Google must carry it.
fn cookie_of(g: &Gate, name: &str, token: &str, life: Duration) -> Option<HeaderValue> {
    let secure = if g.secure { "; Secure" } else { "" };
    let life = life.as_secs();
    HeaderValue::from_str(&format!(
        "{name}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={life}{secure}"
    ))
    .ok()
}

/// `answer`, with a new session for `person` in it, and the browser known
/// as theirs from now on.
fn with_cookies(g: &Gate, had: &HeaderMap, person: &Person, mut answer: Response) -> Response {
    let session = g.door.sign_in(&person.id).ok();
    let Some(session) = session.and_then(|t| cookie_of(g, COOKIE, &t, door::SESSION)) else {
        return fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness");
    };
    answer.headers_mut().append(header::SET_COOKIE, session);
    make_known(g, had, person, &mut answer);
    answer
}

/// The browser known as `person`'s, if it isn't yet.
fn make_known(g: &Gate, had: &HeaderMap, person: &Person, answer: &mut Response) {
    let known = cookie(had, KNOWN).and_then(|t| g.known.who(&t));
    if known.as_ref() == Some(&person.id) {
        return;
    }
    if let Ok(t) = g.known.know(&person.id)
        && let Some(c) = cookie_of(g, KNOWN, &t, door::DEVICE)
    {
        answer.headers_mut().append(header::SET_COOKIE, c);
    }
}

/// Signed in, for a page that asked by script: it goes on to the start.
fn signed_in_as(g: &Gate, had: &HeaderMap, person: &Person) -> Response {
    let answer = Json(json!({ "id": person.id })).into_response();
    with_cookies(g, had, person, answer)
}

/// Signed in, for a browser coming back from Google: to the start.
fn let_in(g: &Gate, had: &HeaderMap, person: &Person) -> Response {
    with_cookies(g, had, person, Redirect::to("/").into_response())
}

/// Sends mail where the site has a way to; `false` where it hasn't, or it
/// went wrong (said in the log).
async fn send(g: &Gate, to: &str, (subject, text): (String, String)) -> bool {
    let Some(mail) = g.mail.clone() else {
        return false;
    };
    let to = to.to_string();
    match tokio::task::spawn_blocking(move || mail.send(&to, &subject, &text)).await {
        Ok(Ok(())) => true,
        Ok(Err(e)) => {
            eprintln!("{e}");
            false
        }
        Err(_) => false,
    }
}

fn link(g: &Gate, path: &str) -> String {
    format!("{}{path}", g.site)
}

fn no_longer_good() -> Response {
    fail(
        StatusCode::NOT_FOUND,
        l(
            "Bu bağlantı artık geçerli değil: kullanılmış ya da süresi dolmuş.",
            "This link is no longer good: used, or ended.",
        ),
    )
}

/// A link to check `mail` is `person`'s, sent to it.
async fn send_check(g: &Gate, person: &Person, mail: &str) -> bool {
    match people::check_address(&g.home, &person.id, mail) {
        Ok(code) => {
            let words = mail::say::check(&person.name, &link(g, &format!("/dogrula/{code}")));
            send(g, mail, words).await
        }
        Err(e) => {
            eprintln!("{}: {e}", person.id);
            false
        }
    }
}

/// A day in words, for a mail: "29 Ocak 2027".
fn day(secs: u64) -> String {
    const MONTHS: [&str; 12] = [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
        "Kasım", "Aralık",
    ];
    // Days since 1970 to a date (Hinnant's civil_from_days). In Turkey it is
    // three hours later.
    let z = (secs + 3 * 3600) / people::DAYS + 719_468;
    let of_era = z % 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let m = (5 * of_year + 2) / 153;
    let d = of_year - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = year + z / 146_097 * 400 + u64::from(month <= 2);
    format!("{d} {} {year}", MONTHS[month as usize - 1])
}

/// A request of the person's, passed on to their server as it came, less
/// what is the gate's own: the cookie stays here, the word goes instead.
async fn pass(
    State(g): State<Shared>,
    Extension(person): Extension<Person>,
    mut req: Request,
) -> Response {
    let theirs = match g.theirs(&person.id).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return fail(
                StatusCode::SERVICE_UNAVAILABLE,
                dactile::lang::l(
                    "Dactile'ın başlatılamadı; biraz sonra yine dene.",
                    "Your Dactile couldn't be started; try again in a moment.",
                ),
            );
        }
    };
    if req.uri().path().starts_with("/esle") && !syncs(&g) {
        return fail(StatusCode::NOT_FOUND, "no plays are kept in step here");
    }
    // Under /api here, under /api there.
    let rest = req
        .uri()
        .path_and_query()
        .map_or("/", |p| p.as_str())
        .to_string();
    let Ok(uri) = format!("http://127.0.0.1:{}/api{rest}", theirs.port).parse::<Uri>() else {
        return fail(StatusCode::BAD_REQUEST, "no such address");
    };
    *req.uri_mut() = uri;
    let h = req.headers_mut();
    h.remove(header::COOKIE);
    h.remove(header::AUTHORIZATION);
    h.remove(header::HOST);
    h.remove(GATE);
    match HeaderValue::from_str(&theirs.word) {
        Ok(word) => h.insert(GATE, word),
        Err(_) => return fail(StatusCode::INTERNAL_SERVER_ERROR, "no word"),
    };
    // Their server reads the plays from the disk: what the rooms have goes
    // there first.
    let call = rest.starts_with("/call/");
    if call {
        g.rooms.save_for(&person.id);
    }
    match g.client.request(req).await {
        Ok(answer) => {
            if call {
                // A play deleted or moved: its room closes.
                g.rooms.check_gone();
                if rest == "/call/archive_erase" && answer.status().is_success() {
                    swept(&g, &person.id).await;
                }
                // Notes written: the others with the play open see them.
                g.rooms.check_notes(&room::Who {
                    id: person.id.clone(),
                    name: person.name.clone(),
                });
            }
            answer.map(Body::new).into_response()
        }
        Err(e) => {
            eprintln!("{}: {e}", person.id);
            fail(
                StatusCode::BAD_GATEWAY,
                dactile::lang::l(
                    "Dactile'ın yanıt vermedi; biraz sonra yine dene.",
                    "Your Dactile didn't answer; try again in a moment.",
                ),
            )
        }
    }
}

/// A shared play erased from the archive takes its sharing with it: who it
/// was shared with, its link, and the copy kept as it was first shared.
async fn swept(g: &Gate, who: &str) {
    let gone = match projects::sweep(&g.home, who) {
        Ok(gone) => gone,
        Err(e) => return eprintln!("{who}: {e}"),
    };
    for p in gone {
        {
            let _one = links::one_at_a_time();
            if let Err(e) = links::forget(&g.home, &p.id) {
                eprintln!("{}: {e}", p.id);
            }
        }
        let members: Vec<String> = p.members.keys().cloned().collect();
        g.restart(&members).await;
        g.rooms.project_changed(&p.id, None);
    }
}

/// The link `code`, for whoever has it. A wrong one counts as a wrong
/// password does.
#[allow(clippy::result_large_err)]
fn by_code(
    g: &Gate,
    headers: &HeaderMap,
    code: &str,
) -> Result<(links::Link, projects::Project, PathBuf), Response> {
    let from = address(headers);
    if g.door.waiting(&from) {
        return Err(too_many());
    }
    links::find(&g.home, code).ok_or_else(|| {
        g.door.wrong(&from);
        fail(
            StatusCode::NOT_FOUND,
            l(
                "Bu link kapatılmış ya da değiştirilmiş. Yenisini gönderenden iste.",
                "This link was closed or changed. Ask whoever sent it for a new one.",
            ),
        )
    })
}

/// In the play, with the link's role; where it is, for the page to open.
async fn come_in(
    g: &Gate,
    link: &links::Link,
    project: &projects::Project,
    play: &std::path::Path,
    who: &str,
) -> Result<Value, String> {
    let had = project.members.get(who).copied();
    let now = projects::let_in(&g.home, &project.id, who, link.role)?;
    if now.members.get(who).copied() != had {
        g.restart(&[who.to_string()]).await;
        g.rooms.project_changed(&project.id, None);
    }
    Ok(json!({ "path": play }))
}
