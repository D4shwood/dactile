//! A linked computer keeps its plays in step with the site: the real gate,
//! a person's server behind it, and two computers, each a folder.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use dactile::site::{List, Put};
use dactile::sync::{Far, Fault, Near, Word};
use dactile::{archive, file, library};
use dactile_server::{gate, people};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower::ServiceExt;

const PLAY: &str = "Kar\nYazan: Ada\n\n# Bir\n## Meydan\nADA: Kar.\nBARAN: Evet.\n";

struct Wire {
    app: axum::Router,
    cookie: String,
    run: tokio::runtime::Handle,
}

impl Wire {
    fn ask(
        &self,
        method: &str,
        path: &str,
        with: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Result<Vec<u8>, Fault> {
        let mut r = Request::builder()
            .method(method)
            .uri(format!("/api{path}"))
            .header("x-dactile", "1")
            .header(header::COOKIE, &self.cookie)
            .header(header::CONTENT_TYPE, "application/json");
        for (k, v) in with {
            r = r.header(*k, *v);
        }
        let r = r.body(Body::from(body)).unwrap();
        self.run.block_on(async {
            let r = self.app.clone().oneshot(r).await.unwrap();
            let status = r.status();
            let body = r.into_body().collect().await.unwrap().to_bytes().to_vec();
            match status {
                StatusCode::OK => Ok(body),
                _ => Err(Fault::Here(format!(
                    "{status} {}",
                    String::from_utf8_lossy(&body)
                ))),
            }
        })
    }
}

impl Far for Wire {
    fn list(&self) -> Result<List, Fault> {
        let b = self.ask("GET", "/esle", &[], vec![])?;
        Ok(serde_json::from_slice(&b).unwrap())
    }
    fn get(&self, id: &str) -> Result<Vec<u8>, Fault> {
        self.ask("GET", &format!("/esle/{id}"), &[], vec![])
    }
    fn put(&self, id: &str, had: &str, at: &str, bytes: &[u8]) -> Result<Put, Fault> {
        let with = [("x-had", had), ("x-at", at)];
        let b = self.ask("POST", &format!("/esle/{id}"), &with, bytes.to_vec())?;
        Ok(serde_json::from_slice(&b).unwrap())
    }
    fn archive(&self, id: &str, on: bool) -> Result<(), Fault> {
        let body = json!({ "on": on }).to_string().into_bytes();
        self.ask("POST", &format!("/esle/{id}/arsiv"), &[], body)
            .map(drop)
    }
    fn erase(&self, id: &str) -> Result<(), Fault> {
        self.ask("POST", &format!("/esle/{id}/sil"), &[], b"{}".to_vec())
            .map(drop)
    }
}

impl Wire {
    fn call(&self, name: &str, args: Value) -> Value {
        let b = self
            .ask(
                "POST",
                &format!("/call/{name}"),
                &[],
                args.to_string().into(),
            )
            .unwrap();
        serde_json::from_slice(&b).unwrap_or(Value::Null)
    }
}

fn computer(home: &Path, who: &str) -> Near {
    let at = home.join(who);
    std::fs::create_dir_all(at.join("oyunlar")).unwrap();
    Near::new(
        &at.join("esleme"),
        "https://oyun.example ada",
        at.join("oyunlar"),
    )
}

fn home(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dactile-esle-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

async fn signed_in(gate: gate::Gate) -> (axum::Router, String) {
    let app = gate::router(Arc::new(gate), None);
    let r = Request::post("/api/giris")
        .header(header::CONTENT_TYPE, "application/json")
        .header("sec-fetch-site", "same-origin")
        .body(Body::from(
            json!({ "who": "ada", "password": "kar-masali-12" }).to_string(),
        ))
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let cookie = r.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_string();
    (app, cookie)
}

fn a_gate(home: &Path) -> gate::Gate {
    people::add(home, "ada", "Ada Yıldız", true, None).unwrap();
    people::set_password(home, "ada", "kar-masali-12").unwrap();
    let server = env!("CARGO_BIN_EXE_dactile-server").into();
    gate::Gate::new(home.to_path_buf(), server, false)
}

#[tokio::test(flavor = "multi_thread")]
async fn two_computers_and_the_browser_write_one_play() {
    let home = home("iki");
    let (app, cookie) = signed_in(a_gate(&home.join("site"))).await;
    let run = tokio::runtime::Handle::current();
    let wire = Wire { app, cookie, run };
    tokio::task::spawn_blocking(move || {
        let (a, b) = (computer(&home, "a"), computer(&home, "b"));
        let kar = a.plays.join("kar/kar.dakt");
        std::fs::create_dir_all(kar.parent().unwrap()).unwrap();
        file::write_play(&kar, PLAY).unwrap();
        a.round(&wire).unwrap();
        let other = b.round(&wire).unwrap().came.remove(0);
        assert_eq!(file::read(&other).unwrap(), PLAY);

        // The browser has it open; meanwhile a computer writes it.
        let home_there = wire.call("home", json!({}));
        let there = home_there["plays"][0]["path"].as_str().unwrap().to_string();
        wire.call("open", json!({ "path": there }));
        file::write_play(&kar, &PLAY.replace("Kar.", "Kar yağıyor.")).unwrap();
        a.round(&wire).unwrap();
        let said = wire.call(
            "save",
            json!({ "text": PLAY.replace("Evet.", "Hayır."), "force": false }),
        );
        assert_eq!(said["kind"], "merged", "{said}");
        let both = PLAY
            .replace("Kar.", "Kar yağıyor.")
            .replace("Evet.", "Hayır.");
        for (near, play) in [(&a, &kar), (&b, &other)] {
            assert_eq!(near.round(&wire).unwrap().changed.len(), 1);
            assert_eq!(file::read(play).unwrap(), both);
            assert_eq!(near.words()[0].1, Word::Online);
        }
        // Held open there, it isn't put in the archive under the page.
        let kept = archive::keep(&kar, &a.plays).unwrap();
        a.round(&wire).unwrap();
        assert_eq!(a.state().trouble.len(), 1);
        wire.call("close", json!({}));
        a.round(&wire).unwrap();
        assert!(a.state().trouble.is_empty());
        b.round(&wire).unwrap();
        assert!(library::files(&b.plays).is_empty());

        // Erased in the browser: gone there, and never taken again; the
        // computers keep theirs.
        let at = wire.call("archive", json!({}))[0]["path"].clone();
        wire.call("archive_erase", json!({ "path": at }));
        assert_eq!(wire.list().unwrap().erased.len(), 1);
        archive::bring_back(&kept.at).unwrap();
        a.round(&wire).unwrap();
        a.round(&wire).unwrap();
        assert!(kar.exists() && wire.list().unwrap().plays.is_empty());
        assert_eq!(a.words()[0].1, Word::Here(false));
        std::fs::remove_dir_all(&home).unwrap();
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_trial_site_keeps_nothing_in_step() {
    let home = home("deneme");
    let mut gate = a_gate(&home);
    gate.stage = "pbe".into();
    let (app, cookie) = signed_in(gate).await;
    let ask = |uri: &str| {
        let r = Request::get(uri).header(header::COOKIE, &cookie);
        app.clone().oneshot(r.body(Body::empty()).unwrap())
    };
    assert_eq!(
        ask("/api/esle").await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
    let door = ask("/api/door").await.unwrap().into_body().collect();
    let door: Value = serde_json::from_slice(&door.await.unwrap().to_bytes()).unwrap();
    assert_eq!(door["sync"], json!(0));
    std::fs::remove_dir_all(&home).unwrap();
}
