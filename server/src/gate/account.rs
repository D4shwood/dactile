//! One's own account: the name, the address, the password, all the plays in
//! one file, leaving, and the computers linked to it.

use super::*;
use axum::routing::{get, post};

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/me", get(me))
        .route("/version", get(version))
        .route("/logout", post(logout))
        .route("/hesap", get(account).post(account_rename))
        .route("/hesap/parola", post(account_password))
        .route("/hesap/eposta", post(account_mail))
        .route("/hesap/google", post(account_google))
        .route("/hesap/cik", post(account_out))
        .route("/hesap/indir", get(account_take))
        .route("/hesap/sil", post(account_leave))
        .route("/hesap/kal", post(account_stay))
        .route("/cihaz/bak/{code}", get(link_look))
        .route("/cihaz/onay/{code}", post(link_yes))
        .route("/cihaz/ret/{code}", post(link_no))
        .route("/cihazlar", get(devices))
        .route("/cihazlar/{id}/kaldir", post(device_off))
}

async fn me(
    State(g): State<Shared>,
    headers: HeaderMap,
    Extension(p): Extension<Person>,
) -> Response {
    let mut answer = Json(json!({ "id": p.id, "name": p.name, "role": p.role })).into_response();
    // One signed in since before browsers were known. (A linked desktop has
    // no cookies.)
    if !headers.contains_key(header::AUTHORIZATION) {
        make_known(&g, &headers, &p, &mut answer);
    }
    answer
}

/// Under what the wrong passwords of someone signed in are counted: apart
/// from those at the door, or anyone could keep them from their own account's
/// page.
fn inside_count(p: &Person) -> String {
    format!("@{}/in", p.id)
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

async fn account(State(g): State<Shared>, Extension(p): Extension<Person>) -> Json<Value> {
    Json(json!({
        "id": p.id,
        "name": p.name,
        "role": p.role,
        "mail": p.mail,
        "checked": p.checked,
        "checking": people::checking(&g.home, &p.id),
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
    let account = inside_count(&p);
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
    headers: HeaderMap,
    Extension(p): Extension<Person>,
    Json(c): Json<ChangePassword>,
) -> Response {
    let account = inside_count(&p);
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
            g.sign_out_all(&p.id);
            signed_in_as(&g, &headers, &p)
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

/// To Google, to say an address is theirs: no mail has to be sent for it.
async fn account_google(State(g): State<Shared>, Extension(p): Extension<Person>) -> Response {
    match outside::set_out(&g, Some(outside::Trip::Own(p.id))) {
        Ok((cookie, to)) => {
            ([(header::SET_COOKIE, cookie)], Json(json!({ "to": to }))).into_response()
        }
        Err(r) => *r,
    }
}

/// Out everywhere, this browser too.
async fn account_out(State(g): State<Shared>, Extension(p): Extension<Person>) -> Response {
    g.sign_out_all(&p.id);
    ([(header::SET_COOKIE, gone())], Json(json!(true))).into_response()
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

/// A code as typed or linked: no dashes, no spaces, any case.
fn plain_code(code: &str) -> String {
    code.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
