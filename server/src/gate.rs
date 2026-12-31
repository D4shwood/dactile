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
use crate::{COOKIE, GATE, address, fail, leave, links, session, share, terms};
use axum::body::Body;
use axum::extract::{Path as Url, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{any, get, post};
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
    /// Invitations being taken up with Google, for the trip: by its state.
    trips: std::sync::Mutex<HashMap<String, (u64, Joining)>>,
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
            self.door.sign_out_all(&p.id);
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

pub fn router(gate: Shared, web: Option<PathBuf>) -> Router {
    let inside = Router::new()
        .route("/me", get(me))
        .route("/version", get(version))
        .route("/logout", post(logout))
        .route("/hesap", get(account).post(account_rename))
        .route("/hesap/parola", post(account_password))
        .route("/hesap/eposta", post(account_mail))
        .route("/hesap/cik", post(account_out))
        .route("/hesap/indir", get(account_take))
        .route("/hesap/sil", post(account_leave))
        .route("/hesap/kal", post(account_stay))
        .route("/people", get(people_list))
        .route("/people/davet", post(person_invite))
        .route("/people/davet/geri", post(person_uninvite))
        .route("/people/{id}/reset", post(person_reset))
        .route("/people/{id}/remove", post(person_remove))
        .route("/people/{id}/keep", post(person_keep))
        .route("/projects", get(project_list).post(project_create))
        .route("/projects/people", get(project_people))
        .route("/projects/{id}/member", post(project_member))
        .route("/projects/{id}/mode", post(project_mode))
        .route("/projects/{id}/name", post(project_rename))
        .route("/projects/{id}/leave", post(project_leave))
        .route("/paylas", get(sharing).post(share_start))
        .route("/paylas/link", post(share_link))
        .route("/link/{code}/gir", post(link_enter))
        .route("/oda", get(room_join))
        .route("/oda/bilet", post(room_ticket))
        .route("/cihaz/bak/{code}", get(link_look))
        .route("/cihaz/onay/{code}", post(link_yes))
        .route("/cihaz/ret/{code}", post(link_no))
        .route("/cihazlar", get(devices))
        .route("/cihazlar/{id}/kaldir", post(device_off))
        // What isn't the gate's own is the person's server's.
        .route("/{*rest}", any(pass))
        .route_layer(middleware::from_fn_with_state(gate.clone(), guard));
    let api = Router::new()
        .route("/door", get(door_kind))
        .route("/login", post(no_such_way))
        .route("/giris", post(sign_in))
        .route("/davet/{code}", get(invitation).post(take_invitation))
        .route("/davet/{code}/google", post(invitation_by_google))
        .route("/kayit", post(sign_up))
        .route("/metin", get(terms_now))
        .route("/metin/{day}", get(terms_of))
        .route("/parola", post(forgot))
        .route("/parola/{code}", get(reset_page).post(reset))
        .route("/dogrula/{code}", post(check))
        .route("/kal/{code}", post(stay_by_mail))
        .route("/cihaz", post(link_start))
        .route("/cihaz/{poll}", get(link_wait))
        .route("/oda/bilet/{ticket}", get(room_by_ticket))
        // A play's link: all that someone with no account reaches.
        .route("/link/{code}", get(link_info))
        .route("/link/{code}/notlar", get(link_notes))
        .route("/link/{code}/oda", get(link_room))
        .route("/link/{code}/hesap", post(link_account))
        .merge(inside);
    let app = Router::new()
        .nest("/api", api)
        .route("/giris/google", get(to_google))
        .route("/giris/google/donus", get(from_google))
        // A link made before accounts: it sets a password now.
        .route("/giris/{code}", get(old_link))
        .route("/anahtar/{code}", get(key_in))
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

/// How one signs in here, for the page that asks.
async fn door_kind(State(g): State<Shared>) -> Json<Value> {
    Json(json!({
        "kind": "accounts",
        "google": g.google.is_some(),
        "mail": g.mail.is_some(),
        "joins": g.mail.is_some() && has_room(&g),
        "terms": terms::days(g.terms.as_deref()).first(),
        "stage": g.stage,
        "sync": if syncs(&g) { dactile::sync::SPEAKS } else { 0 },
        "version": env!("CARGO_PKG_VERSION"),
        "api": crate::API,
    }))
}

/// Whether people's computers keep their plays in step with this site: the
/// real one's alone. To the trial site a play goes only as it is sent there.
fn syncs(g: &Gate) -> bool {
    g.stage != "pbe"
}

/// The text on privacy and use that holds, and the days of all there were.
async fn terms_now(State(g): State<Shared>) -> Response {
    let days = terms::days(g.terms.as_deref());
    let day = days.first().cloned().unwrap_or_default();
    terms_page(&g, &day, days)
}

/// The text as it was from `day` on.
async fn terms_of(State(g): State<Shared>, Url(day): Url<String>) -> Response {
    terms_page(&g, &day, terms::days(g.terms.as_deref()))
}

fn terms_page(g: &Gate, day: &str, days: Vec<String>) -> Response {
    match terms::text(g.terms.as_deref(), day) {
        Some(text) => Json(json!({ "day": day, "days": days, "text": text })).into_response(),
        None => fail(
            StatusCode::NOT_FOUND,
            l("Böyle bir metin yok.", "There is no such text."),
        ),
    }
}

/// Whether who opens an account agreed to the text that holds now, where
/// there is one.
fn agreed(g: &Gate, day: &str) -> Result<(), Box<Response>> {
    match terms::days(g.terms.as_deref()).first() {
        Some(now) if now != day => Err(Box::new(fail(
            StatusCode::BAD_REQUEST,
            l(
                "Hesap açmak için yaşını ve kullanım koşullarını onayla. Onayladıysan metin az önce değişmiştir: sayfayı yenile.",
                "To open an account, confirm your age and the terms of use. If you did, the text has just changed: reload the page.",
            ),
        ))),
        _ => Ok(()),
    }
}

async fn no_such_way() -> Response {
    fail(StatusCode::NOT_FOUND, "one signs in at /api/giris here")
}

async fn me(Extension(p): Extension<Person>) -> Json<Value> {
    Json(json!({ "id": p.id, "name": p.name, "role": p.role }))
}

async fn version() -> Json<Value> {
    Json(json!({ "version": env!("CARGO_PKG_VERSION"), "api": crate::API }))
}

async fn logout(State(g): State<Shared>, headers: HeaderMap) -> Response {
    if let Some(t) = session(&headers) {
        g.door.sign_out(&t);
    }
    ([(header::SET_COOKIE, gone())], Json(json!(true))).into_response()
}

fn gone() -> String {
    format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

// ------------------------------------------------------------ signing in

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

/// The cookie of a new session for `person`.
fn cookie_for(g: &Gate, person: &Person) -> Option<HeaderValue> {
    let t = g.door.sign_in(&person.id).ok()?;
    let secure = if g.secure { "; Secure" } else { "" };
    let life = door::SESSION.as_secs();
    // Lax, not Strict: the first page after a trip to Google must carry it.
    HeaderValue::from_str(&format!(
        "{COOKIE}={t}; Path=/; HttpOnly; SameSite=Lax; Max-Age={life}{secure}"
    ))
    .ok()
}

/// Signed in, for a page that asked by script: it goes on to the start.
fn signed_in_as(g: &Gate, person: &Person) -> Response {
    match cookie_for(g, person) {
        Some(c) => ([(header::SET_COOKIE, c)], Json(json!({ "id": person.id }))).into_response(),
        None => fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness"),
    }
}

/// Signed in, for a browser coming back from Google: to the start.
fn let_in(g: &Gate, person: &Person) -> Response {
    match cookie_for(g, person) {
        Some(c) => ([(header::SET_COOKIE, c)], Redirect::to("/")).into_response(),
        None => fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness"),
    }
}

#[derive(serde::Deserialize)]
struct SignIn {
    /// A user name or an address.
    who: String,
    password: String,
}

/// A name and a password. A wrong one counts against the address it came
/// from and against the account: five, and both wait a quarter hour.
async fn sign_in(State(g): State<Shared>, headers: HeaderMap, Json(s): Json<SignIn>) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let from = address(&headers);
    // The account's own count, by name or by address alike. A name no one
    // has is counted too, as a name, so waiting tells no one who has an
    // account; such counts go first when there are too many.
    let account = match people::find_by_either(&g.home, &s.who) {
        Some(p) => format!("@{}", p.id),
        None => format!("?{}", s.who.trim().to_lowercase()),
    };
    // Counted before it is checked, and looked at with the same lock: a
    // crowd sent at once is counted as it comes, not after each is hashed.
    if !g.door.guess(&from) {
        return too_many();
    }
    if !g.door.guess(&account) {
        return too_many();
    }
    let home = g.home.clone();
    let checked =
        tokio::task::spawn_blocking(move || people::check_password(&home, &s.who, &s.password))
            .await
            .ok()
            .flatten();
    let Some(person) = checked else {
        return fail(
            StatusCode::UNAUTHORIZED,
            l(
                "Kullanıcı adı ya da parola yanlış.",
                "The user name or the password is wrong.",
            ),
        );
    };
    g.door.right(&from);
    g.door.right(&format!("@{}", person.id));
    signed_in_as(&g, &person)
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

/// What an invitation is: to whom, from whom. Looking uses nothing up.
async fn invitation(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    match people::peek(&g.home, &code) {
        Some(Errand::Davet {
            mail,
            name,
            by,
            own,
        }) => Json(json!({ "mail": mail, "name": name, "by": by, "own": own })).into_response(),
        _ => {
            g.door.wrong(&from);
            no_longer_good()
        }
    }
}

#[derive(serde::Deserialize)]
struct NewAccount {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    mail: String,
    password: String,
    /// The day of the text they agreed to.
    #[serde(default)]
    agreed: String,
}

/// The account an invitation was for, made: signed in, and an address
/// other than the invitation's sent a link to check it.
async fn take_invitation(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
    Json(a): Json<NewAccount>,
) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    let home = g.home.clone();
    if !still_open(&g, &code) {
        return no_room();
    }
    if let Err(no) = agreed(&g, &a.agreed) {
        return *no;
    }
    let made = tokio::task::spawn_blocking(move || {
        let _one = links::one_at_a_time();
        people::accept(
            &home,
            &code,
            Account {
                id: a.id.trim(),
                name: &a.name,
                mail: &a.mail,
                password: Some(&a.password),
                google: None,
                agreed: &a.agreed,
            },
        )
    })
    .await;
    let person = match made {
        Ok(Ok(p)) => p,
        Ok(Err(why)) => return fail(StatusCode::BAD_REQUEST, why),
        Err(_) => return fail(StatusCode::INTERNAL_SERVER_ERROR, "no account"),
    };
    g.door.right(&from);
    if !person.checked {
        send_check(&g, &person, &person.mail.clone()).await;
    }
    signed_in_as(&g, &person)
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

#[derive(serde::Deserialize)]
struct ByGoogle {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    agreed: String,
}

/// An invitation taken up with a Google account: the user name and the
/// name are chosen first, and kept for the trip; the account is made when
/// Google says whose it is.
async fn invitation_by_google(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
    Json(b): Json<ByGoogle>,
) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    if !matches!(people::peek(&g.home, &code), Some(Errand::Davet { .. })) {
        return no_longer_good();
    }
    if let Err(no) = agreed(&g, &b.agreed) {
        return *no;
    }
    let id = b.id.trim().to_string();
    if !people::valid_id(&id) {
        return fail(
            StatusCode::BAD_REQUEST,
            l(
                "Kullanıcı adı küçük harf, rakam ve tireden oluşur; en çok 32 karakter.",
                "A user name is small letters, digits and hyphens, 32 at the most.",
            ),
        );
    }
    if people::find(&g.home, &id).is_some() || people::folder(&g.home, &id).exists() {
        return fail(
            StatusCode::BAD_REQUEST,
            l(
                "Bu kullanıcı adı alınmış; başka birini seç.",
                "This user name is taken; choose another.",
            ),
        );
    }
    match set_out(
        &g,
        Some(Joining {
            code,
            id,
            name: b.name,
            agreed: b.agreed,
        }),
    ) {
        Ok((cookie, to)) => {
            ([(header::SET_COOKIE, cookie)], Json(json!({ "to": to }))).into_response()
        }
        Err(r) => *r,
    }
}

/// Accounts asked for in one day (UTC): how many mails went, and how many
/// each asker and each address has had.
#[derive(Default)]
struct Asked {
    day: u64,
    all: u32,
    each: HashMap<String, u32>,
}

/// Mail for new accounts in a day: a mail service's free plan sends a
/// hundred, and invitations and new passwords need theirs.
const MAILS: u32 = 80;
/// From one place in a day: a company in one room gets in.
const FROM_ONE: u32 = 15;
/// To one address in a day.
const TO_ONE: u32 = 3;

impl Asked {
    /// Counts one more, from `from` to `to`; `false` where that is too many.
    fn one_more(&mut self, from: &str, to: &str, day: u64) -> bool {
        if self.day != day {
            *self = Asked {
                day,
                ..Asked::default()
            };
        }
        let (from, to) = (format!("<{from}"), format!(">{to}"));
        let had = |k: &str| self.each.get(k).copied().unwrap_or(0);
        if self.all >= MAILS || had(&from) >= FROM_ONE || had(&to) >= TO_ONE {
            return false;
        }
        self.all += 1;
        for k in [from, to] {
            *self.each.entry(k).or_insert(0) += 1;
        }
        true
    }
}

/// Whether someone may make an account here with no invitation.
fn has_room(g: &Gate) -> bool {
    g.open > 0
        && people::list(&g.home).len() < g.open
        && !terms::days(g.terms.as_deref()).is_empty()
}

/// Whether `code` may still make an account: an invitation always, one's
/// own asking while there is room.
fn still_open(g: &Gate, code: &str) -> bool {
    !matches!(
        people::peek(&g.home, code),
        Some(Errand::Davet { own: true, .. })
    ) || has_room(g)
}

const NO_ROOM: (&str, &str) = (
    "Şu anda yeni hesap açılmıyor.",
    "No new accounts are being opened now.",
);

fn no_room() -> Response {
    fail(StatusCode::FORBIDDEN, l(NO_ROOM.0, NO_ROOM.1))
}

#[derive(serde::Deserialize)]
struct SignUp {
    mail: String,
}

/// An account asked for: a link to make it goes to the address, and to
/// someone who has one, word that they do. The answer is the same either
/// way: it says nothing of who is here.
async fn sign_up(State(g): State<Shared>, headers: HeaderMap, Json(s): Json<SignUp>) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    if g.mail.is_none() || !has_room(&g) {
        return no_room();
    }
    let to = match people::address(&s.mail) {
        Ok(m) => m,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    let counted = g.asked.lock().unwrap_or_else(|e| e.into_inner()).one_more(
        &address(&headers),
        &to,
        door::now() / people::DAYS,
    );
    if !counted {
        return fail(
            StatusCode::TOO_MANY_REQUESTS,
            l(
                "Bugün buradan çok istek geldi: yarın yine dene.",
                "Too many asked from here today: try again tomorrow.",
            ),
        );
    }
    let words = match people::find_by_mail(&g.home, &to).filter(|p| p.checked) {
        Some(p) => mail::say::joined(&p.name, &p.id, &g.site),
        None => match people::join(&g.home, &to) {
            Ok(code) => mail::say::join(&link(&g, &format!("/davet/{code}"))),
            Err(why) => {
                eprintln!("{why}");
                return fail(StatusCode::INTERNAL_SERVER_ERROR, "no code");
            }
        },
    };
    if send(&g, &to, words).await {
        Json(json!(true)).into_response()
    } else {
        fail(
            StatusCode::BAD_GATEWAY,
            l(
                "Posta gönderilemedi: biraz sonra yine dene.",
                "The mail could not be sent: try again in a while.",
            ),
        )
    }
}

#[derive(serde::Deserialize)]
struct Forgot {
    mail: String,
}

/// A link for a new password, sent to the address if it is someone's. The
/// answer is the same either way: it says nothing of who is here.
async fn forgot(State(g): State<Shared>, headers: HeaderMap, Json(f): Json<Forgot>) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    if g.mail.is_none() {
        return fail(
            StatusCode::SERVICE_UNAVAILABLE,
            l(
                "Bu site posta göndermiyor: yeni parola için site sahibine yaz.",
                "This site sends no mail: ask its owner for a new password.",
            ),
        );
    }
    // Each ask counts as a guess: no one fills a mailbox from here.
    g.door.wrong(&from);
    // Only to an address known to be theirs.
    let person = people::find_by_mail(&g.home, &f.mail).filter(|p| p.checked);
    if let Some(person) = person
        && let Ok(code) = people::reset(&g.home, &person.id, people::HOUR)
    {
        let words = mail::say::new_password(&person.name, &link(&g, &format!("/parola/{code}")));
        send(&g, &person.mail, words).await;
    }
    Json(json!(true)).into_response()
}

/// Whose new password a link is for, to greet them. Looking uses nothing up.
async fn reset_page(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    match people::peek(&g.home, &code) {
        Some(Errand::Parola { id }) => match people::find(&g.home, &id) {
            Some(p) => Json(json!({ "id": p.id, "name": p.name })).into_response(),
            None => no_longer_good(),
        },
        _ => {
            g.door.wrong(&from);
            no_longer_good()
        }
    }
}

#[derive(serde::Deserialize)]
struct NewPassword {
    password: String,
}

/// The new password: every other session of theirs ends, this one begins.
async fn reset(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
    Json(n): Json<NewPassword>,
) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    let home = g.home.clone();
    match tokio::task::spawn_blocking(move || people::new_password(&home, &code, &n.password)).await
    {
        Ok(Ok(person)) => {
            g.door.sign_out_all(&person.id);
            g.door.right(&format!("@{}", person.id));
            signed_in_as(&g, &person)
        }
        Ok(Err(why)) => fail(StatusCode::BAD_REQUEST, why),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, "no password"),
    }
}

/// An address checked: what was sent to it was opened.
async fn check(State(g): State<Shared>, headers: HeaderMap, Url(code): Url<String>) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    match people::checked(&g.home, &code) {
        Ok(p) => Json(json!({ "mail": p.mail })).into_response(),
        Err(why) => {
            g.door.wrong(&from);
            fail(StatusCode::NOT_FOUND, why)
        }
    }
}

/// The account not erased after all, by the link in the mail about it.
async fn stay_by_mail(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    match leave::stay_by(&g.home, &code) {
        Ok(p) => Json(json!({ "name": p.name })).into_response(),
        Err(why) => {
            g.door.wrong(&from);
            fail(StatusCode::NOT_FOUND, why)
        }
    }
}

/// A lasting way in (`people::key`): on the trial site alone, where it
/// spares typing a password. Elsewhere there is no such page.
async fn key_in(State(g): State<Shared>, headers: HeaderMap, Url(code): Url<String>) -> Response {
    if g.stage != "pbe" {
        return StatusCode::NOT_FOUND.into_response();
    }
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    match people::by_key(&g.home, &code) {
        Some(person) => let_in(&g, &person),
        None => {
            g.door.wrong(&from);
            Redirect::to("/").into_response()
        }
    }
}

/// A sign-in link made before accounts: it sets a password now.
async fn old_link(Url(code): Url<String>) -> Redirect {
    let plain = code.chars().all(|c| c.is_ascii_alphanumeric());
    Redirect::to(&format!("/parola/{}", if plain { &code } else { "" }))
}

// ------------------------------------------------------------ the account

async fn account(State(g): State<Shared>, Extension(p): Extension<Person>) -> Json<Value> {
    Json(json!({
        "id": p.id,
        "name": p.name,
        "role": p.role,
        "mail": p.mail,
        "checked": p.checked,
        "password": people::has_password(&g.home, &p.id),
        "google": g.google.is_some(),
        "sends": g.mail.is_some(),
        "took": p.took_all(),
        "leaves": p.leaving.as_ref().map(|l| l.ends),
        "sent": p.leaving.as_ref().is_some_and(|l| l.sent),
        // What others go on writing after them.
        "stays": leave::split(&g.home, &p.id).1.into_iter().map(|q| q.name).collect::<Vec<_>>(),
    }))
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

/// All their plays in one file, for them to keep. It counts as taken only
/// once the last of it is on its way.
async fn account_take(State(g): State<Shared>, Extension(p): Extension<Person>) -> Response {
    // One at a time: each is as big as all their plays.
    static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    g.rooms.save_for(&p.id);
    let made = {
        let _one = ONE.lock().await;
        let (home, id) = (g.home.clone(), p.id.clone());
        tokio::task::spawn_blocking(move || {
            let file = leave::pack(&home, &id)?;
            let long = file.metadata()?.len();
            anyhow::Ok((file, long))
        })
        .await
    };
    let (file, long) = match made {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => return fail(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")),
        Err(e) => return fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let name = format!("Dactile-{}.zip", p.id);
    let file = tokio::fs::File::from_std(file);
    let parts = futures_util::stream::try_unfold((file, long), move |(mut file, left)| {
        let (g, id) = (g.clone(), p.id.clone());
        async move {
            use tokio::io::AsyncReadExt;
            if left == 0 {
                return Ok::<_, std::io::Error>(None);
            }
            let mut part = vec![0; 64 * 1024];
            let n = file.read(&mut part).await?;
            if n == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            part.truncate(n);
            let left = left.saturating_sub(n as u64);
            if left == 0
                && let Err(e) = leave::took(&g.home, &id)
            {
                eprintln!("{id}: {e}");
            }
            Ok(Some((part, (file, left))))
        }
    });
    (
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (header::CONTENT_LENGTH, long.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        Body::from_stream(parts),
    )
        .into_response()
}

#[derive(serde::Deserialize)]
struct Leave {
    #[serde(default)]
    password: String,
}

/// The account to be erased, thirty days from now: with their password, and
/// a copy of their plays taken.
async fn account_leave(
    State(g): State<Shared>,
    Extension(p): Extension<Person>,
    Json(a): Json<Leave>,
) -> Response {
    let account = format!("@{}", p.id);
    if g.door.waiting(&account) {
        return too_many();
    }
    let (home, id) = (g.home.clone(), p.id.clone());
    let right = tokio::task::spawn_blocking(move || {
        !people::has_password(&home, &id)
            || people::check_password(&home, &id, &a.password).is_some()
    })
    .await
    .unwrap_or(false);
    if !right {
        g.door.wrong(&account);
        return fail(
            StatusCode::BAD_REQUEST,
            l("Parolan yanlış.", "Your password is wrong."),
        );
    }
    match leave::ask(&g.home, &p.id) {
        Ok(p) => {
            g.tell_leaving(&p).await;
            Json(json!({ "leaves": p.leaving.map(|l| l.ends) })).into_response()
        }
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

/// They changed their mind.
async fn account_stay(State(g): State<Shared>, Extension(p): Extension<Person>) -> Response {
    match leave::stay(&g.home, &p.id, false) {
        Ok(_) => Json(json!(true)).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

#[derive(serde::Deserialize)]
struct Rename {
    name: String,
}

async fn account_rename(
    State(g): State<Shared>,
    Extension(p): Extension<Person>,
    Json(r): Json<Rename>,
) -> Response {
    match people::rename(&g.home, &p.id, &r.name) {
        Ok(p) => Json(json!({ "name": p.name })).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

#[derive(serde::Deserialize)]
struct ChangePassword {
    #[serde(default)]
    old: String,
    new: String,
}

/// A new password: the old one first, where there was one. Every other
/// session of theirs ends.
async fn account_password(
    State(g): State<Shared>,
    Extension(p): Extension<Person>,
    Json(c): Json<ChangePassword>,
) -> Response {
    let account = format!("@{}", p.id);
    if g.door.waiting(&account) {
        return too_many();
    }
    let home = g.home.clone();
    let id = p.id.clone();
    let done = tokio::task::spawn_blocking(move || {
        if people::has_password(&home, &id) && people::check_password(&home, &id, &c.old).is_none()
        {
            return Err(None);
        }
        people::set_password(&home, &id, &c.new).map_err(Some)
    })
    .await;
    match done {
        Ok(Ok(())) => {
            // Elsewhere out; here, in again.
            g.door.sign_out_all(&p.id);
            signed_in_as(&g, &p)
        }
        Ok(Err(None)) => {
            g.door.wrong(&account);
            fail(
                StatusCode::BAD_REQUEST,
                l("Şimdiki parolan yanlış.", "Your password now is wrong."),
            )
        }
        Ok(Err(Some(why))) => fail(StatusCode::BAD_REQUEST, why),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, "no password"),
    }
}

#[derive(serde::Deserialize)]
struct NewMail {
    mail: String,
}

/// Another address: a link is sent to it, and it is theirs once opened.
async fn account_mail(
    State(g): State<Shared>,
    Extension(p): Extension<Person>,
    Json(m): Json<NewMail>,
) -> Response {
    let mail = match people::address(&m.mail) {
        Ok(m) => m,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    if g.mail.is_none() {
        return fail(
            StatusCode::SERVICE_UNAVAILABLE,
            l(
                "Bu site posta göndermiyor: adresini site sahibi değiştirebilir.",
                "This site sends no mail: its owner can change your address.",
            ),
        );
    }
    if let Err(why) = people::check_address(&g.home, &p.id, &mail) {
        return fail(StatusCode::BAD_REQUEST, why);
    }
    if send_check(&g, &p, &mail).await {
        Json(json!(true)).into_response()
    } else {
        fail(
            StatusCode::BAD_GATEWAY,
            l(
                "Posta gönderilemedi; biraz sonra yine dene.",
                "The mail couldn't be sent; try again in a moment.",
            ),
        )
    }
}

/// Out everywhere, this browser too.
async fn account_out(State(g): State<Shared>, Extension(p): Extension<Person>) -> Response {
    g.door.sign_out_all(&p.id);
    ([(header::SET_COOKIE, gone())], Json(json!(true))).into_response()
}

// ------------------------------------------------- the owner's list

/// The list is the owner's to see and change: the answer anyone else gets.
fn not_the_owner(p: &Person) -> Option<Response> {
    (!p.owner()).then(|| {
        fail(
            StatusCode::FORBIDDEN,
            l(
                "Kişi listesi site sahibinindir.",
                "The list of people is the owner's.",
            ),
        )
    })
}

async fn people_list(State(g): State<Shared>, Extension(me): Extension<Person>) -> Response {
    if let Some(no) = not_the_owner(&me) {
        return no;
    }
    let all: Vec<Value> = people::list(&g.home)
        .iter()
        .map(|p| {
            json!({
                "id": p.id, "name": p.name, "role": p.role, "mail": p.mail,
                "checked": p.checked, "password": people::has_password(&g.home, &p.id),
                "by_link": p.by_link, "leaves": p.leaving.as_ref().map(|l| l.ends),
            })
        })
        .collect();
    let invited: Vec<Value> = people::invitations(&g.home)
        .into_iter()
        .map(|(_, mail, name, ends)| json!({ "mail": mail, "name": name, "ends": ends }))
        .collect();
    Json(json!({ "people": all, "invited": invited, "sends": g.mail.is_some() })).into_response()
}

#[derive(serde::Deserialize)]
struct Invite {
    mail: String,
    #[serde(default)]
    name: String,
}

/// An invitation, mailed where the site can; its link either way, for the
/// owner to pass on by hand.
async fn person_invite(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Json(i): Json<Invite>,
) -> Response {
    if let Some(no) = not_the_owner(&me) {
        return no;
    }
    let code = match people::invite(&g.home, &i.mail, &i.name, &me.name) {
        Ok(c) => c,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    let path = format!("/davet/{code}");
    let to = people::address(&i.mail).unwrap_or_default();
    let sent = send(&g, &to, mail::say::invitation(&me.name, &link(&g, &path))).await;
    Json(json!({ "path": path, "sent": sent })).into_response()
}

async fn person_uninvite(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Json(i): Json<Invite>,
) -> Response {
    if let Some(no) = not_the_owner(&me) {
        return no;
    }
    match people::uninvite(&g.home, &i.mail) {
        Ok(()) => Json(json!(true)).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

/// A link for a new password, for someone who can't get one by mail: good
/// for a week, for the owner to pass on by hand.
async fn person_reset(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
) -> Response {
    if let Some(no) = not_the_owner(&me) {
        return no;
    }
    match people::reset(&g.home, &id, 7 * people::DAYS) {
        Ok(code) => Json(json!({ "path": format!("/parola/{code}"), "days": 7 })).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}

/// Off the list, thirty days from now: they can take their plays until then.
async fn person_remove(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
) -> Response {
    if let Some(no) = not_the_owner(&me) {
        return no;
    }
    match leave::send_off(&g.home, &id, leave::WAIT) {
        Ok(p) => {
            g.tell_leaving(&p).await;
            Json(json!(true)).into_response()
        }
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}

/// Someone on their way off stays.
async fn person_keep(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
) -> Response {
    if let Some(no) = not_the_owner(&me) {
        return no;
    }
    match leave::stay(&g.home, &id, true) {
        Ok(_) => Json(json!(true)).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}

// ----------------------------------------------------------------- Google

/// The cookie that remembers, for the few minutes of a trip to Google, what
/// must come back with the browser.
const TRIP: &str = "dactile-giris";

/// An invitation being taken up with Google: kept by the gate for the trip.
struct Joining {
    code: String,
    id: String,
    name: String,
    agreed: String,
}

/// A trip to Google: its cookie, and where the browser goes.
fn set_out(g: &Gate, joining: Option<Joining>) -> Result<(String, String), Box<Response>> {
    let Some(google) = &g.google else {
        return Err(Box::new(no_longer_good()));
    };
    let (Ok(state), Ok(nonce)) = (door::random(), door::random()) else {
        return Err(Box::new(fail(
            StatusCode::INTERNAL_SERVER_ERROR,
            "no randomness",
        )));
    };
    if let Some(j) = joining {
        let mut trips = g.trips.lock().unwrap_or_else(|e| e.into_inner());
        let now = door::now();
        trips.retain(|_, (since, _)| now.saturating_sub(*since) < 600);
        if trips.len() > 1000 {
            trips.clear();
        }
        trips.insert(state.clone(), (now, j));
    }
    let secure = if g.secure { "; Secure" } else { "" };
    let cookie =
        format!("{TRIP}={state}.{nonce}; Path=/giris; HttpOnly; SameSite=Lax; Max-Age=600{secure}");
    Ok((cookie, google.start(&state, &nonce)))
}

/// To Google, to choose an account.
async fn to_google(State(g): State<Shared>) -> Response {
    match set_out(&g, None) {
        Ok((cookie, to)) => ([(header::SET_COOKIE, cookie)], Redirect::to(&to)).into_response(),
        Err(r) => *r,
    }
}

#[derive(serde::Deserialize)]
struct Back {
    #[serde(default)]
    code: String,
    #[serde(default)]
    state: String,
}

fn page(title: &str, body: &str) -> Html<String> {
    Html(format!(
        r#"<!doctype html><html lang="tr"><head><meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0"><meta name="robots" content="noindex">
<title>Dactile</title></head>
<body style="max-width:22rem;margin:20vh auto;padding:0 1rem;font-family:system-ui,sans-serif;background:#f6f1e7;color:#2b2522">
<h1 style="font-family:monospace;letter-spacing:.4em;margin:0 0 1.5rem">DACTILE</h1>
<p style="font-size:1.1rem;margin:0 0 1rem">{title}</p>{body}</body></html>"#
    ))
}

fn not_on_the_list() -> Response {
    (
        StatusCode::FORBIDDEN,
        page(
            "Bu Google hesabıyla açılmış bir Dactile hesabı yok.",
            r#"<p>Dactile yalnızca davetle açılır. Davet aldıysan postadaki bağlantıdan hesabını aç; hesabın varsa <a href="/">kullanıcı adınla gir</a>.</p>"#,
        ),
    )
        .into_response()
}

fn google_failed(why: &str) -> Response {
    let why = why.replace(['<', '>', '&'], " ");
    (
        StatusCode::BAD_REQUEST,
        page(
            "Google ile giriş tamamlanamadı.",
            &format!(r#"<p>{why}</p><p><a href="/">Girişe dön</a>.</p>"#),
        ),
    )
        .into_response()
}

/// Back from Google with a code: whose it is, Google says. Coming to take
/// up an invitation, the account is made with Google's address; otherwise
/// whoever has that address comes in, and no one else.
async fn from_google(
    State(g): State<Shared>,
    headers: HeaderMap,
    axum::extract::Query(back): axum::extract::Query<Back>,
) -> Response {
    let Some(google) = g.google.clone() else {
        return no_longer_good();
    };
    let from = address(&headers);
    if g.door.waiting(&from) {
        return too_many();
    }
    // The trip this browser set out on, and no other.
    let trip = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().split_once('='))
        .find(|(k, _)| *k == TRIP)
        .and_then(|(_, v)| v.split_once('.'))
        .map(|(state, nonce)| (state.to_string(), nonce.to_string()));
    let Some((state, nonce)) = trip.filter(|(state, _)| door::same(state, &back.state)) else {
        return google_failed("");
    };
    let joining = g
        .trips
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&state)
        .map(|(_, j)| j);
    let asked = tokio::task::spawn_blocking(move || google.whose(&back.code, &nonce)).await;
    let mail = match asked {
        Ok(Ok(mail)) => mail,
        Ok(Err(why)) => {
            eprintln!("google: {why}");
            g.door.wrong(&from);
            return google_failed("");
        }
        Err(_) => return google_failed(""),
    };
    let person = match joining {
        Some(j) => {
            if !still_open(&g, &j.code) {
                return google_failed(NO_ROOM.0);
            }
            let home = g.home.clone();
            let _one = links::one_at_a_time();
            let made = people::accept(
                &home,
                &j.code,
                Account {
                    id: &j.id,
                    name: &j.name,
                    mail: "",
                    password: None,
                    google: Some(&mail),
                    agreed: &j.agreed,
                },
            );
            match made {
                Ok(p) => p,
                Err(why) => return google_failed(&why),
            }
        }
        // An address not checked yet could be anyone's typing.
        None => match people::find_by_mail(&g.home, &mail).filter(|p| p.checked) {
            Some(p) => p,
            // Google says the address is theirs: no mail has to.
            None if has_room(&g) => {
                return match people::join(&g.home, &mail) {
                    Ok(code) => Redirect::to(&format!("/davet/{code}")).into_response(),
                    Err(why) => google_failed(&why),
                };
            }
            None => {
                g.door.wrong(&from);
                return not_on_the_list();
            }
        },
    };
    g.door.right(&from);
    let mut answer = let_in(&g, &person);
    // The trip is over.
    if let Ok(over) = HeaderValue::from_str(&format!("{TRIP}=; Path=/giris; Max-Age=0")) {
        answer.headers_mut().append(header::SET_COOKIE, over);
    }
    answer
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

// ---------------------------------------------------------------- rooms

#[derive(serde::Deserialize)]
struct Play {
    path: String,
}

/// A project's play, written live: the page talks with its room.
async fn room_join(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    headers: HeaderMap,
    axum::extract::Query(play): axum::extract::Query<Play>,
    ws: axum::extract::WebSocketUpgrade,
) -> Response {
    // A page of another site can open a WebSocket here with our cookie.
    if !own_page(&headers) {
        return fail(StatusCode::FORBIDDEN, "not from this site");
    }
    let who = room::Who {
        id: me.id,
        name: me.name,
    };
    let rooms = g.rooms.clone();
    ws.max_message_size(room::MESSAGE)
        .max_frame_size(room::MESSAGE)
        .on_upgrade(move |socket| async move { rooms.join(&play.path, who, socket).await })
}

/// A linked desktop's ticket into a room: its WebSocket can't carry the
/// desktop's token, so it asks for a word good once, for a moment.
async fn room_ticket(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Json(play): Json<Play>,
) -> Response {
    let Ok(ticket) = door::random() else {
        return fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness");
    };
    let now = door::now();
    let mut all = g.tickets();
    all.retain(|_, (_, _, ends)| *ends > now);
    all.insert(ticket.clone(), (me.id, play.path, now + TICKET));
    Json(json!({ "ticket": ticket })).into_response()
}

/// A room, by a ticket: the person and the play are the ticket's.
async fn room_by_ticket(
    State(g): State<Shared>,
    Url(ticket): Url<String>,
    ws: axum::extract::WebSocketUpgrade,
) -> Response {
    let took = g.tickets().remove(&ticket);
    let Some((id, path, _)) = took.filter(|(_, _, ends)| *ends > door::now()) else {
        return fail(StatusCode::UNAUTHORIZED, "signed out");
    };
    let Some(me) = people::find(&g.home, &id) else {
        return fail(StatusCode::UNAUTHORIZED, "signed out");
    };
    let who = room::Who {
        id: me.id,
        name: me.name,
    };
    let rooms = g.rooms.clone();
    ws.max_message_size(room::MESSAGE)
        .max_frame_size(room::MESSAGE)
        .on_upgrade(move |socket| async move { rooms.join(&path, who, socket).await })
}

// ------------------------------------------------------ linking a desktop
//
// The desktop asks for a code and opens this site's /cihaz/<code> in the
// browser; there someone signed in says yes, and the desktop, waiting with
// a word only it knows, gets a token of its own. No password is typed into
// the desktop, and those who sign in with Google link one too.

/// How long a code waits for its yes.
const LINKING: u64 = 10 * 60;
/// How long a room's ticket lasts.
const TICKET: u64 = 30;
/// Codes waiting at once, at the most: a flood is told to wait.
const WAITING: usize = 200;

/// Eight letters and digits that can't be mistaken for one another.
fn short_code() -> std::io::Result<String> {
    const ABC: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let hex = door::random()?;
    Ok(hex
        .as_bytes()
        .chunks(2)
        .take(8)
        .map(|b| {
            let n = u8::from_str_radix(std::str::from_utf8(b).unwrap_or("0"), 16).unwrap_or(0);
            ABC[n as usize % ABC.len()] as char
        })
        .collect())
}

/// A code as typed or linked: no dashes, no spaces, any case.
fn plain_code(code: &str) -> String {
    code.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

#[derive(serde::Deserialize)]
struct LinkAsk {
    #[serde(default)]
    name: String,
}

async fn link_start(
    State(g): State<Shared>,
    headers: HeaderMap,
    Json(a): Json<LinkAsk>,
) -> Response {
    if g.door.waiting(&address(&headers)) {
        return too_many();
    }
    let (Ok(poll), Ok(code)) = (door::random(), short_code()) else {
        return fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness");
    };
    let now = door::now();
    let mut all = g.linking();
    all.retain(|_, w| w.ends > now);
    if all.len() >= WAITING {
        return too_many();
    }
    let name: String = a
        .name
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    all.insert(
        poll.clone(),
        Linking {
            code: code.clone(),
            name: name.trim().to_string(),
            ends: now + LINKING,
            by: None,
            denied: false,
        },
    );
    Json(json!({ "poll": poll, "code": code, "page": format!("/cihaz/{code}"), "ends": now + LINKING }))
        .into_response()
}

/// The desktop waiting: 202 until someone says yes, then its token, once.
async fn link_wait(State(g): State<Shared>, Url(poll): Url<String>) -> Response {
    let now = door::now();
    let mut all = g.linking();
    let Some(w) = all.get(&poll) else {
        return fail(
            StatusCode::NOT_FOUND,
            l("Kodun süresi doldu.", "The code has run out."),
        );
    };
    if w.ends <= now {
        all.remove(&poll);
        return fail(
            StatusCode::NOT_FOUND,
            l("Kodun süresi doldu.", "The code has run out."),
        );
    }
    if w.denied {
        all.remove(&poll);
        return fail(
            StatusCode::FORBIDDEN,
            l("Bağlanma reddedildi.", "Linking was refused."),
        );
    }
    let Some(id) = w.by.clone() else {
        return (StatusCode::ACCEPTED, Json(json!("waiting"))).into_response();
    };
    let Some(w) = all.remove(&poll) else {
        return fail(StatusCode::NOT_FOUND, "gone");
    };
    drop(all);
    let Some(person) = people::find(&g.home, &id) else {
        return fail(StatusCode::UNAUTHORIZED, "signed out");
    };
    match g.door.link(&person.id, &w.name) {
        Ok(token) => {
            Json(json!({ "token": token, "id": person.id, "name": person.name })).into_response()
        }
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness"),
    }
}

/// What the page asks before its yes: the computer's name.
async fn link_look(State(g): State<Shared>, Url(code): Url<String>) -> Response {
    let code = plain_code(&code);
    let now = door::now();
    let all = g.linking();
    match all
        .values()
        .find(|w| door::same(&w.code, &code) && w.ends > now && w.by.is_none() && !w.denied)
    {
        Some(w) => Json(json!({ "name": w.name, "code": w.code })).into_response(),
        None => fail(
            StatusCode::NOT_FOUND,
            l(
                "Bu kodun süresi dolmuş ya da kullanılmış.",
                "This code has run out or been used.",
            ),
        ),
    }
}

/// Yes, or no, from someone signed in, on a page of this site.
fn link_answer(g: &Gate, headers: &HeaderMap, me: &Person, code: &str, yes: bool) -> Response {
    if !own_page(headers) {
        return not_from_here();
    }
    let code = plain_code(code);
    let now = door::now();
    let mut all = g.linking();
    let Some(w) = all
        .values_mut()
        .find(|w| door::same(&w.code, &code) && w.ends > now && w.by.is_none() && !w.denied)
    else {
        return fail(
            StatusCode::NOT_FOUND,
            l(
                "Bu kodun süresi dolmuş ya da kullanılmış.",
                "This code has run out or been used.",
            ),
        );
    };
    if yes {
        w.by = Some(me.id.clone());
    } else {
        w.denied = true;
    }
    Json(json!(true)).into_response()
}

async fn link_yes(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    link_answer(&g, &headers, &me, &code, true)
}

async fn link_no(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    link_answer(&g, &headers, &me, &code, false)
}

/// The computers linked to one's account.
async fn devices(State(g): State<Shared>, Extension(me): Extension<Person>) -> Json<Value> {
    Json(json!(g.door.devices(&me.id)))
}

async fn device_off(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
) -> Response {
    if g.door.unlink(&me.id, &id) {
        Json(json!(true)).into_response()
    } else {
        fail(
            StatusCode::NOT_FOUND,
            l("Böyle bir bilgisayar yok.", "No such computer."),
        )
    }
}

// ------------------------------------------------------------- projects

/// A project as its members see it: who is in it, and their role.
fn project_json(g: &Gate, p: &projects::Project, me: &str) -> Value {
    let everyone = people::list(&g.home);
    let members: Vec<Value> = p
        .members
        .iter()
        .map(|(id, role)| {
            let person = everyone.iter().find(|x| &x.id == id);
            let name = person.map_or(id.as_str(), |x| x.name.as_str());
            let by_link = person.is_some_and(|x| x.by_link);
            json!({ "id": id, "name": name, "role": role, "by_link": by_link })
        })
        .collect();
    json!({
        "id": p.id, "name": p.name, "mode": p.mode,
        "role": p.members.get(me), "members": members, "single": p.single,
    })
}

fn project_answer(g: &Gate, done: Result<projects::Project, String>, me: &str) -> Response {
    match done {
        Ok(p) => Json(project_json(g, &p, me)).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

async fn project_list(State(g): State<Shared>, Extension(me): Extension<Person>) -> Response {
    let mine: Vec<Value> = projects::of(&g.home, &me.id)
        .iter()
        .map(|(p, _)| project_json(&g, p, &me.id))
        .collect();
    Json(json!(mine)).into_response()
}

/// Who is offered to be put in a project: those they already share one
/// with. Who else has an account here is no one's to list.
async fn project_people(State(g): State<Shared>, Extension(me): Extension<Person>) -> Response {
    let known = projects::known_to(&g.home, &me.id);
    let all: Vec<Value> = people::list(&g.home)
        .iter()
        .filter(|p| known.contains(&p.id))
        .map(|p| json!({ "id": p.id, "name": p.name }))
        .collect();
    Json(json!(all)).into_response()
}

#[derive(serde::Deserialize)]
struct Named {
    name: String,
}

async fn project_create(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Json(n): Json<Named>,
) -> Response {
    let made = projects::create(&g.home, &n.name, &me.id);
    if made.is_ok() {
        g.restart(std::slice::from_ref(&me.id)).await;
    }
    project_answer(&g, made, &me.id)
}

#[derive(serde::Deserialize)]
struct Member {
    who: String,
    role: Option<Role>,
}

async fn project_member(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
    Json(m): Json<Member>,
) -> Response {
    let mut who = m.who.trim().to_string();
    let member = projects::find(&g.home, &id).is_some_and(|p| p.members.contains_key(&who));
    // Someone new, as typed. Asking who has an account here, name after
    // name, is slowed as guessing a password is.
    if m.role.is_some() && !member {
        let count = format!("kim:{}", me.id);
        if g.door.waiting(&count) {
            return too_many();
        }
        match projects::someone(&g.home, &who) {
            Some(p) => who = p.id,
            None => {
                g.door.wrong(&count);
                return fail(
                    StatusCode::BAD_REQUEST,
                    l(
                        "Bu adla ya da adresle bir hesap bulunamadı. Hesabı yoksa ona link gönder.",
                        "No account with this name or address. If they have none, send them a link.",
                    ),
                );
            }
        }
    }
    let done = projects::set_member(&g.home, &id, &me.id, &who, m.role);
    if done.is_ok() {
        // What they reach changed: their server starts again with it.
        g.restart(std::slice::from_ref(&who)).await;
        g.rooms.project_changed(&id, Some(&me.id));
    }
    project_answer(&g, done, &me.id)
}

#[derive(serde::Deserialize)]
struct Writing {
    mode: Mode,
}

async fn project_mode(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
    Json(w): Json<Writing>,
) -> Response {
    let done = projects::set_mode(&g.home, &id, &me.id, w.mode);
    if done.is_ok() {
        g.rooms.project_changed(&id, Some(&me.id));
    }
    project_answer(&g, done, &me.id)
}

async fn project_rename(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
    Json(n): Json<Named>,
) -> Response {
    let done = projects::rename(&g.home, &id, &me.id, &n.name);
    if let Ok(p) = &done {
        let members: Vec<String> = p.members.keys().cloned().collect();
        g.restart(&members).await;
    }
    project_answer(&g, done, &me.id)
}

async fn project_leave(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Url(id): Url<String>,
) -> Response {
    match projects::leave(&g.home, &id, &me.id) {
        Ok(_) => {
            g.restart(std::slice::from_ref(&me.id)).await;
            g.rooms.project_changed(&id, None);
            Json(json!(true)).into_response()
        }
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

// -------------------------------------------------------------- sharing

/// Who a play is shared with, and its link: the link for its owner alone.
fn sharing_json(g: &Gate, me: &Person, play: &std::path::Path) -> Value {
    let Ok((play, project, role)) = g.rooms.find(&play.to_string_lossy(), &me.id) else {
        return json!({ "path": play, "project": null, "link": null });
    };
    let link = (role == Role::Admin)
        .then(|| links::of(&g.home, &project, &play))
        .flatten()
        .map(|x| {
            json!({
                "url": link(g, &format!("/p/{}", x.code)),
                "role": x.role, "notes": x.notes,
            })
        });
    json!({ "path": play, "project": project_json(g, &project, &me.id), "link": link })
}

async fn sharing(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    axum::extract::Query(play): axum::extract::Query<Play>,
) -> Response {
    Json(sharing_json(&g, &me, std::path::Path::new(&play.path))).into_response()
}

/// A play of one's own becomes a shared one; where it is now is in the
/// answer. The page has saved and closed it.
async fn share_start(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Json(play): Json<Play>,
) -> Response {
    // Shared already: from another tab, or asked twice.
    if g.rooms.find(&play.path, &me.id).is_ok() {
        return Json(sharing_json(&g, &me, std::path::Path::new(&play.path))).into_response();
    }
    let done = match share::own_play(&g.home, &me.id, &play.path) {
        Ok(p) => g.share(&me.id, p).await,
        Err(e) => Err(e),
    };
    match done {
        Ok((_, at)) => Json(sharing_json(&g, &me, &at)).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

#[derive(serde::Deserialize)]
struct LinkSet {
    path: String,
    /// None closes it.
    role: Option<Role>,
    #[serde(default)]
    notes: bool,
    /// A new one: the old one is no longer good.
    #[serde(default)]
    fresh: bool,
}

async fn share_link(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    Json(s): Json<LinkSet>,
) -> Response {
    let (play, project, role) = match g.rooms.find(&s.path, &me.id) {
        Ok(found) => found,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    if role != Role::Admin {
        return fail(
            StatusCode::FORBIDDEN,
            l(
                "Linki yalnızca oyunun sahibi açar.",
                "Only the play's owner opens its link.",
            ),
        );
    }
    let set = {
        let _one = links::one_at_a_time();
        links::set(&g.home, &project, &play, s.role, s.notes, s.fresh)
    };
    match set {
        Ok(_) => {
            // Those in by it go, and come back if it still lets them in.
            g.rooms.guests_out(&play);
            Json(sharing_json(&g, &me, &play)).into_response()
        }
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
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

/// Whether one opens an account by it, and what they are with it. A
/// project's play is only read.
fn invites(link: &links::Link, project: &projects::Project) -> bool {
    project.single && link.role != Role::Viewer
}

/// What the page needs before it opens the play: nobody's name.
async fn link_info(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    let (link, project, play) = match by_code(&g, &headers, &code) {
        Ok(found) => found,
        Err(no) => return no,
    };
    let text = g.rooms.text_of(&play).unwrap_or_default();
    let title = dactile::dakt::get_field(&text, "title");
    Json(json!({
        "title": title, "role": link.role, "notes": link.notes,
        "invites": invites(&link, &project),
    }))
    .into_response()
}

/// The play's notes, where its link shows them, with no name on them.
async fn link_notes(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    let (link, project, play) = match by_code(&g, &headers, &code) {
        Ok(found) => found,
        Err(no) => return no,
    };
    if !link.notes {
        return Json(json!([])).into_response();
    }
    let text = g.rooms.text_of(&play).unwrap_or_default();
    let notes = dactile::notes::Notes::load(&play).unwrap_or_default();
    // The same person keeps the same animal, told by nothing of theirs.
    let called = |name: &str| match name.trim() {
        "" => String::new(),
        name => room::animal(&format!(
            "{} {} {} {name}",
            room::salt(),
            link.code,
            project.id
        )),
    };
    let shown: Vec<Value> = dactile_backend::notes::cards(&text, &notes)
        .into_iter()
        .filter(|c| c.state == "open" && !c.archived)
        .map(|c| {
            let replies: Vec<Value> = c
                .replies
                .iter()
                .map(|(by, text)| json!([called(by), text]))
                .collect();
            json!({
                "id": c.id, "author": called(&c.author), "text": c.text,
                "replies": replies, "from": c.from, "to": c.to, "line": c.line,
            })
        })
        .collect();
    Json(json!(shown)).into_response()
}

/// The play's room, to read it as it is written.
async fn link_room(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
    ws: axum::extract::WebSocketUpgrade,
) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    if let Err(no) = by_code(&g, &headers, &code) {
        return no;
    }
    ws.max_message_size(room::MESSAGE)
        .max_frame_size(room::MESSAGE)
        .on_upgrade(move |socket| async move {
            // Asked again: it may have been closed on the way here.
            if let Some((link, project, play)) = links::find(&g.home, &code) {
                let guest = room::Guest { notes: link.notes };
                g.rooms.look(&play, &project, guest, socket).await;
            }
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

/// Someone with an account here comes in by a link.
async fn link_enter(
    State(g): State<Shared>,
    Extension(me): Extension<Person>,
    headers: HeaderMap,
    Url(code): Url<String>,
) -> Response {
    let (link, project, play) = match by_code(&g, &headers, &code) {
        Ok(found) => found,
        Err(no) => return no,
    };
    // One play of a project: its members open it, the others read it here.
    if !project.single && !project.members.contains_key(&me.id) {
        return Json(json!({ "path": null })).into_response();
    }
    if !project.single {
        return Json(json!({ "path": play })).into_response();
    }
    match come_in(&g, &link, &project, &play, &me.id).await {
        Ok(at) => Json(at).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

/// An account, opened by a link that says more than reading, and in.
async fn link_account(
    State(g): State<Shared>,
    headers: HeaderMap,
    Url(code): Url<String>,
    Json(a): Json<NewAccount>,
) -> Response {
    if !own_page(&headers) {
        return not_from_here();
    }
    let (link, project, play) = match by_code(&g, &headers, &code) {
        Ok(found) => found,
        Err(no) => return no,
    };
    if !invites(&link, &project) {
        return fail(
            StatusCode::FORBIDDEN,
            l(
                "Bu link yalnızca okumak için.",
                "This link is for reading only.",
            ),
        );
    }
    if let Err(no) = agreed(&g, &a.agreed) {
        return *no;
    }
    let home = g.home.clone();
    let made = tokio::task::spawn_blocking(move || {
        let _one = links::one_at_a_time();
        let account = Account {
            id: a.id.trim(),
            name: &a.name,
            mail: &a.mail,
            password: Some(&a.password),
            google: None,
            agreed: &a.agreed,
        };
        people::open_by_link(&home, account, || links::count(&home, &code))
    })
    .await;
    let person = match made {
        Ok(Ok(p)) => p,
        Ok(Err(why)) => return fail(StatusCode::BAD_REQUEST, why),
        Err(_) => return fail(StatusCode::INTERNAL_SERVER_ERROR, "no account"),
    };
    let at = match come_in(&g, &link, &project, &play, &person.id).await {
        Ok(at) => at,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    if !person.mail.is_empty() {
        send_check(&g, &person, &person.mail.clone()).await;
    }
    match cookie_for(&g, &person) {
        Some(c) => ([(header::SET_COOKIE, c)], Json(at)).into_response(),
        None => fail(StatusCode::INTERNAL_SERVER_ERROR, "no randomness"),
    }
}
