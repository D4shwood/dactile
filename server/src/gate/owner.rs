//! The list of people, which is the site owner's to see and change. Every
//! route here is behind `only_the_owner`: none has to ask for itself.

use super::*;
use axum::routing::{get, post};

pub(super) fn routes() -> Router<Shared> {
    Router::new()
        .route("/people", get(people_list))
        .route("/people/davet", post(person_invite))
        .route("/people/davet/geri", post(person_uninvite))
        .route("/people/{id}/reset", post(person_reset))
        .route("/people/{id}/remove", post(person_remove))
        .route("/people/{id}/keep", post(person_keep))
        .route_layer(middleware::from_fn(only_the_owner))
}

/// Run after `guard`, which says who asks; with no one said, no.
async fn only_the_owner(req: Request, next: Next) -> Response {
    if req.extensions().get::<Person>().is_some_and(Person::owner) {
        return next.run(req).await;
    }
    fail(
        StatusCode::FORBIDDEN,
        l(
            "Kişi listesi site sahibinindir.",
            "The list of people is the owner's.",
        ),
    )
}

async fn people_list(State(g): State<Shared>) -> Response {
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
    let code = match people::invite(&g.home, &i.mail, &i.name, &me.name) {
        Ok(c) => c,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    let path = format!("/davet/{code}");
    let to = people::address(&i.mail).unwrap_or_default();
    let sent = send(&g, &to, mail::say::invitation(&me.name, &link(&g, &path))).await;
    Json(json!({ "path": path, "sent": sent })).into_response()
}

async fn person_uninvite(State(g): State<Shared>, Json(i): Json<Invite>) -> Response {
    match people::uninvite(&g.home, &i.mail) {
        Ok(()) => Json(json!(true)).into_response(),
        Err(why) => fail(StatusCode::BAD_REQUEST, why),
    }
}

/// A link for a new password, for someone who can't get one by mail: good
/// for a week, for the owner to pass on by hand.
async fn person_reset(State(g): State<Shared>, Url(id): Url<String>) -> Response {
    match people::reset(&g.home, &id, 7 * people::DAYS) {
        Ok(code) => Json(json!({ "path": format!("/parola/{code}"), "days": 7 })).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}

/// Off the list, thirty days from now: they can take their plays until then.
async fn person_remove(State(g): State<Shared>, Url(id): Url<String>) -> Response {
    match leave::send_off(&g.home, &id, leave::WAIT) {
        Ok(p) => {
            g.tell_leaving(&p).await;
            Json(json!(true)).into_response()
        }
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}

/// Someone on their way off stays.
async fn person_keep(State(g): State<Shared>, Url(id): Url<String>) -> Response {
    match leave::stay(&g.home, &id, true) {
        Ok(_) => Json(json!(true)).into_response(),
        Err(e) => fail(StatusCode::BAD_REQUEST, e),
    }
}
