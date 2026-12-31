//! What the gate answers with no one signed in: the ways in to an account,
//! a play's link, a desktop asking to be linked, the site's text. All of
//! it, and only it, is in this file: what is added here is open to anyone
//! who has the site's address.

use super::*;
use axum::routing::{get, post};

pub(super) fn routes() -> Router<Shared> {
    Router::new()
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
}

/// The ones a browser goes to by itself.
pub(super) fn pages() -> Router<Shared> {
    Router::new()
        .route("/giris/google", get(to_google))
        .route("/giris/google/donus", get(from_google))
        // A link made before accounts: it sets a password now.
        .route("/giris/{code}", get(old_link))
        .route("/anahtar/{code}", get(key_in))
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

#[derive(serde::Deserialize)]
struct SignIn {
    /// A user name or an address.
    who: String,
    password: String,
}

/// A name and a password. A wrong one counts against the address it came
/// from and against the account: five, and both wait a quarter hour. But for
/// the browsers the account is known in, which have a count of their own.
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
    // From a browser that account was signed in from before, only its own
    // tries count: no one else's keep its person out.
    let known = cookie(&headers, KNOWN)
        .filter(|t| g.known.who(t).is_some_and(|id| account == format!("@{id}")))
        .map(|t| format!("{account}/{}", t.get(..door::SHORT).unwrap_or(&t)));
    // Counted before it is checked, and looked at with the same lock: a
    // crowd sent at once is counted as it comes, not after each is hashed.
    let counts = match &known {
        Some(browser) => vec![browser.clone()],
        None => vec![from, account],
    };
    if !counts.iter().all(|c| g.door.guess(c)) {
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
    for c in &counts {
        g.door.right(c);
    }
    signed_in_as(&g, &headers, &person)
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
    signed_in_as(&g, &headers, &person)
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
        Some(Trip::Join(Joining {
            code,
            id,
            name: b.name,
            agreed: b.agreed,
        })),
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
pub(super) struct Asked {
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
            g.sign_out_all(&person.id);
            g.door.right(&format!("@{}", person.id));
            signed_in_as(&g, &headers, &person)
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
        Some(person) => let_in(&g, &headers, &person),
        None => {
            g.door.wrong(&from);
            Redirect::to("/giris").into_response()
        }
    }
}

/// A sign-in link made before accounts: it sets a password now.
async fn old_link(Url(code): Url<String>) -> Redirect {
    let plain = code.chars().all(|c| c.is_ascii_alphanumeric());
    Redirect::to(&format!("/parola/{}", if plain { &code } else { "" }))
}

/// The cookie that remembers, for the few minutes of a trip to Google, what
/// must come back with the browser.
const TRIP: &str = "dactile-giris";

/// An invitation being taken up with Google: kept by the gate for the trip.
pub(super) struct Joining {
    code: String,
    id: String,
    name: String,
    agreed: String,
}

/// What a trip to Google is for, when it isn't to sign in.
pub(super) enum Trip {
    Join(Joining),
    /// Whoever set out, signed in as this one, says the address is theirs.
    Own(String),
}

/// A trip to Google: its cookie, and where the browser goes.
pub(super) fn set_out(g: &Gate, what: Option<Trip>) -> Result<(String, String), Box<Response>> {
    let Some(google) = &g.google else {
        return Err(Box::new(no_longer_good()));
    };
    let (Ok(state), Ok(nonce)) = (door::random(), door::random()) else {
        return Err(Box::new(fail(
            StatusCode::INTERNAL_SERVER_ERROR,
            "no randomness",
        )));
    };
    if let Some(what) = what {
        let mut trips = g.trips.lock().unwrap_or_else(|e| e.into_inner());
        let now = door::now();
        trips.retain(|_, (since, _)| now.saturating_sub(*since) < 600);
        if trips.len() > 1000 {
            trips.clear();
        }
        trips.insert(state.clone(), (now, what));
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
<body style="max-width:26rem;margin:18vh auto;padding:0 1.25rem;font:16px/1.5 system-ui,sans-serif;background:#fbfbfb;color:#111">
<h1 style="font-size:1.6rem;line-height:1.2;margin:0 0 1rem">{title}</h1>{body}</body></html>"#
    ))
}

fn not_on_the_list() -> Response {
    (
        StatusCode::FORBIDDEN,
        page(
            "Bu Google hesabıyla açılmış bir Dactile hesabı yok.",
            r#"<p>Dactile yalnızca davetle açılır. Davet aldıysan postadaki bağlantıdan hesabını aç; hesabın varsa <a href="/giris">kullanıcı adınla gir</a>.</p>"#,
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
            &format!(r#"<p>{why}</p><p><a href="/giris">Geri dön</a>.</p>"#),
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
    let trip = cookie(&headers, TRIP).and_then(|v| {
        let (state, nonce) = v.split_once('.')?;
        Some((state.to_string(), nonce.to_string()))
    });
    let Some((state, nonce)) = trip.filter(|(state, _)| door::same(state, &back.state)) else {
        return google_failed("");
    };
    let what = g
        .trips
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&state)
        .map(|(_, what)| what);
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
    let person = match what {
        // The one who set out, and still signed in here as them: their own
        // address from now on. No one is signed in by it.
        Some(Trip::Own(id)) => {
            let still = session(&headers)
                .and_then(|t| g.door.who(&t))
                .is_some_and(|who| who == id);
            if !still {
                return google_failed("");
            }
            let home = g.home.clone();
            let kept = tokio::task::spawn_blocking(move || people::own_address(&home, &id, &mail));
            return match kept.await {
                Ok(Ok(_)) => trip_over(Redirect::to("/").into_response()),
                Ok(Err(why)) => google_failed(&why),
                Err(_) => google_failed(""),
            };
        }
        Some(Trip::Join(j)) => {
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
    trip_over(let_in(&g, &headers, &person))
}

/// `answer`, with the trip's cookie taken back.
fn trip_over(mut answer: Response) -> Response {
    if let Ok(over) = HeaderValue::from_str(&format!("{TRIP}=; Path=/giris; Max-Age=0")) {
        answer.headers_mut().append(header::SET_COOKIE, over);
    }
    answer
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

// Linking a desktop: it asks for a code and opens this site's /cihaz/<code>
// in the browser; there someone signed in says yes (`account.rs`), and the
// desktop, waiting with a word only it knows, gets a token of its own. No
// password is typed into the desktop, and those who sign in with Google link
// one too.

/// How long a code waits for its yes.
const LINKING: u64 = 10 * 60;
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
    with_cookies(&g, &headers, &person, Json(at).into_response())
}
