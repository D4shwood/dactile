//! A person's plays for their own computers, kept in step with them
//! (`dactile::sync` on their side, `dactile::site` here).
//!
//! - `GET /api/esle`: the plays here and the ids of the erased ones.
//! - `GET /api/esle/{id}`: a play's file.
//! - `POST /api/esle/{id}`: a play's file, over the one with the stamp in
//!   `x-had`; a new one goes to `x-at` among the plays.
//! - `POST /api/esle/{id}/arsiv` `{"on": bool}`, `POST /api/esle/{id}/sil`.

use crate::{Server, fail, fits, quota, too_full};
use axum::body::Bytes;
use axum::extract::{Path as Url, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use dactile::site::Site;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

type Shared = Arc<Server>;

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/esle", get(list))
        .route("/esle/{id}", get(take).post(give))
        .route("/esle/{id}/arsiv", post(archive))
        .route("/esle/{id}/sil", post(erase))
}

fn site(s: &Server) -> Site {
    Site {
        plays: s.plays(),
        erased: s.root.join("share/dactile/silinen.txt"),
        shared: s.projects.iter().map(|p| p.dir.clone()).collect(),
    }
}

/// The id of the play in the archive's folder `at`, one of their own.
pub fn id_at(s: &Server, at: &str) -> Option<String> {
    let own = dactile::archive::list(&s.plays());
    let kept = own.into_iter().find(|k| k.at == Path::new(at))?;
    let id = dactile::dakt::disk::load(&kept.play).ok()?.id;
    (!id.is_empty()).then_some(id)
}

/// Erased for good in the browser: no computer brings it back.
pub fn remember(s: &Server, id: &str) {
    if let Err(e) = site(s).remember(id) {
        eprintln!("{id}: {e:#}");
    }
}

async fn run<T: IntoResponse + Send + 'static>(
    s: Shared,
    f: impl FnOnce(&Site) -> anyhow::Result<T> + Send + 'static,
) -> Response {
    match tokio::task::spawn_blocking(move || f(&site(&s))).await {
        Ok(Ok(v)) => v.into_response(),
        Ok(Err(e)) => fail(StatusCode::BAD_REQUEST, format!("{e:#}")),
        Err(e) => fail(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn list(State(s): State<Shared>) -> Response {
    run(s, |site| Ok(Json(site.list()))).await
}

async fn take(State(s): State<Shared>, Url(id): Url<String>) -> Response {
    run(s, move |site| site.get(&id)).await
}

async fn give(
    State(s): State<Shared>,
    Url(id): Url<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Some(room) = quota()
        && !fits(&s.root, body.len() as u64, room)
    {
        return too_full();
    }
    let said = |name: &str| {
        let v = headers.get(name).and_then(|v| v.to_str().ok());
        percent_encoding::percent_decode_str(v.unwrap_or_default())
            .decode_utf8_lossy()
            .to_string()
    };
    let (had, at) = (said("x-had"), said("x-at"));
    run(s, move |site| site.put(&id, &had, &at, &body).map(Json)).await
}

#[derive(serde::Deserialize)]
struct On {
    on: bool,
}

async fn archive(State(s): State<Shared>, Url(id): Url<String>, Json(a): Json<On>) -> Response {
    run(s, move |site| {
        site.archive(&id, a.on)?;
        Ok(Json(json!(null)))
    })
    .await
}

async fn erase(State(s): State<Shared>, Url(id): Url<String>) -> Response {
    run(s, move |site| {
        site.erase(&id)?;
        Ok(Json(json!(null)))
    })
    .await
}
