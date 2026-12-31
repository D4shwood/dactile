//! The plays several people share: projects and who is in them, a play of
//! one's own shared and its link, and the rooms they are written in live.

use super::*;
use axum::routing::{get, post};

pub(super) fn routes() -> Router<Shared> {
    Router::new()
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
}

/// How long a room's ticket lasts.
const TICKET: u64 = 30;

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
