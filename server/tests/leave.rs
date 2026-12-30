//! An account erased: only with a copy taken, thirty days later, and with
//! nothing of theirs left but what others write too.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use dactile_server::mail::Mail;
use dactile_server::projects::{self, Role};
use dactile_server::{gate, leave, people};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower::ServiceExt;

async fn ask(
    app: &axum::Router,
    how: &str,
    uri: &str,
    cookie: &str,
    body: Value,
) -> (StatusCode, Vec<u8>, String) {
    let r = Request::builder()
        .method(how)
        .uri(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .header("sec-fetch-site", "same-origin")
        .header("x-dactile", "1")
        .body(Body::from(body.to_string()))
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let status = r.status();
    let cookie = r
        .headers()
        .get(header::SET_COOKIE)
        .map(|c| c.to_str().unwrap().split(';').next().unwrap().to_string());
    let body = r.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, body, cookie.unwrap_or_default())
}

async fn enter(app: &axum::Router, who: &str) -> String {
    let who = json!({ "who": who, "password": format!("{who} için parola") });
    ask(app, "POST", "/api/giris", "", who).await.2
}

fn put(at: PathBuf, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

/// Everything mailed, together.
fn mailed(outbox: &Path) -> String {
    let mut all: Vec<PathBuf> = std::fs::read_dir(outbox)
        .map(|d| d.map(|f| f.unwrap().path()).collect())
        .unwrap_or_default();
    all.sort();
    all.iter()
        .map(|f| std::fs::read_to_string(f).unwrap())
        .collect()
}

/// `id`'s end moved to `ends`.
fn move_end(home: &Path, id: &str, ends: u64) {
    let file = home.join("gate/people.json");
    let mut all: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    for p in all.as_array_mut().unwrap() {
        if p["id"] == id {
            p["leaving"]["ends"] = json!(ends);
        }
    }
    std::fs::write(file, all.to_string()).unwrap();
}

struct Site {
    home: PathBuf,
    outbox: PathBuf,
    gate: Arc<gate::Gate>,
    app: axum::Router,
}

fn site(name: &str) -> Site {
    let dir = std::env::temp_dir().join(format!("dactile-leave-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let home = dir.canonicalize().unwrap();
    for (id, name, owner) in [
        ("ada", "Ada", true),
        ("baran", "Baran", false),
        ("cem", "Cem", false),
    ] {
        people::add(&home, id, name, owner, Some(&format!("{id}@example.com"))).unwrap();
        people::set_password(&home, id, &format!("{id} için parola")).unwrap();
    }
    let outbox = home.join("outbox");
    let mut g = gate::Gate::new(home.clone(), "/bin/false".into(), false);
    g.site = "http://site.example".into();
    g.mail = Some(Mail {
        url: format!("file://{}", outbox.display()),
        user: String::new(),
        pass: String::new(),
        from: "Dactile <d@example.com>".into(),
    });
    let gate = Arc::new(g);
    let app = gate::router(gate.clone(), None);
    Site {
        home,
        outbox,
        gate,
        app,
    }
}

#[tokio::test]
async fn erased_after_a_copy_and_thirty_days_and_not_before() {
    let s = site("erased");
    let own = people::folder(&s.home, "baran");
    put(own.join("plays/Kar/Kar.dakt"), "kar");
    put(own.join("plays/.arsiv/Eski/Eski.dakt"), "eski");
    put(own.join("share/dactile/history/Kar-1/1.dakt"), "önce");
    // One with a writer, one others only read, and one that isn't Baran's.
    let with = projects::create(&s.home, "Birlikte", "baran").unwrap();
    projects::let_in(&s.home, &with.id, "cem", Role::Writer).unwrap();
    put(
        projects::folder(&s.home, &with.id).join("Göl/Göl.dakt"),
        "göl",
    );
    let read = projects::create(&s.home, "Okunan", "baran").unwrap();
    projects::let_in(&s.home, &read.id, "cem", Role::Viewer).unwrap();
    put(
        projects::folder(&s.home, &read.id).join("Çay/Çay.dakt"),
        "çay",
    );
    let other = projects::create(&s.home, "Cem'in", "cem").unwrap();
    projects::let_in(&s.home, &other.id, "baran", Role::Viewer).unwrap();
    put(
        projects::folder(&s.home, &other.id).join("Giz/Giz.dakt"),
        "giz",
    );

    let me = enter(&s.app, "baran").await;
    let right = json!({ "password": "baran için parola" });
    let sil = "/api/hesap/sil";

    // No copy taken: refused, the password right or not.
    assert_eq!(
        ask(&s.app, "POST", sil, &me, right.clone()).await.0,
        StatusCode::BAD_REQUEST
    );
    // One begun and cut short is no copy.
    let r = Request::get("/api/hesap/indir")
        .header(header::COOKIE, &me)
        .body(Body::empty())
        .unwrap();
    drop(s.app.clone().oneshot(r).await.unwrap());
    assert_eq!(
        ask(&s.app, "POST", sil, &me, right.clone()).await.0,
        StatusCode::BAD_REQUEST
    );
    assert!(people::find(&s.home, "baran").unwrap().leaving.is_none());

    // The copy: theirs, the archive and the earlier versions too, what they
    // write with others, and not what they only read.
    let (ok, zip, _) = ask(&s.app, "GET", "/api/hesap/indir", &me, json!({})).await;
    assert_eq!(ok, StatusCode::OK);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().to_string()).collect();
    names.sort();
    assert_eq!(names.len(), 5, "{names:?}");
    for end in [
        "Kar/Kar.dakt",
        "Eski/Eski.dakt",
        "Kar-1/1.dakt",
        "Göl/Göl.dakt",
        "Çay/Çay.dakt",
    ] {
        assert!(names.iter().any(|n| n.ends_with(end)), "{end}: {names:?}");
    }
    let kar = names.iter().find(|n| n.ends_with("Kar.dakt")).unwrap();
    assert_eq!(
        std::io::read_to_string(zip.by_name(kar).unwrap()).unwrap(),
        "kar"
    );
    // Nothing of it is left on the site.
    let left = std::fs::read_dir(s.home.join("gate/secret")).unwrap();
    assert!(!left.into_iter().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("indir")
    }));

    // A wrong password, then the right one.
    assert_eq!(
        ask(&s.app, "POST", sil, &me, json!({ "password": "x" }))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        ask(&s.app, "POST", sil, &me, right.clone()).await.0,
        StatusCode::OK
    );
    let ends = people::find(&s.home, "baran")
        .unwrap()
        .leaving
        .unwrap()
        .ends;
    let mail = mailed(&s.outbox);
    assert!(
        mail.contains("To: baran@example.com") && mail.contains("/kal/"),
        "{mail}"
    );

    // Until then all is as it was; asked again, the end doesn't move.
    s.gate.see_off().await;
    assert_eq!(
        ask(&s.app, "GET", "/api/hesap", &me, json!({})).await.0,
        StatusCode::OK
    );
    assert!(own.join("plays/Kar/Kar.dakt").exists());
    ask(&s.app, "POST", sil, &me, right).await;
    assert_eq!(
        people::find(&s.home, "baran")
            .unwrap()
            .leaving
            .unwrap()
            .ends,
        ends
    );

    // Two days before the end they are told, once.
    move_end(
        &s.home,
        "baran",
        dactile_server::door::now() + 2 * people::DAYS,
    );
    let before = mailed(&s.outbox).matches("Subject").count();
    s.gate.see_off().await;
    s.gate.see_off().await;
    assert_eq!(mailed(&s.outbox).matches("Subject").count(), before + 1);

    // The end: out before anything is erased, then all of it goes.
    move_end(&s.home, "baran", dactile_server::door::now() - 1);
    assert_eq!(
        ask(&s.app, "GET", "/api/hesap", &me, json!({})).await.0,
        StatusCode::UNAUTHORIZED
    );
    s.gate.see_off().await;
    assert!(!own.exists());
    assert!(people::find(&s.home, "baran").is_none());
    assert!(!people::has_password(&s.home, "baran"));
    assert!(!s.home.join("projects").join(&read.id).exists());
    assert!(projects::find(&s.home, &read.id).is_none());
    // Cem goes on with what they wrote together, and has it.
    let with = projects::find(&s.home, &with.id).unwrap();
    assert_eq!(
        with.members.into_iter().collect::<Vec<_>>(),
        [("cem".to_string(), Role::Admin)]
    );
    assert!(
        projects::folder(&s.home, &with.id)
            .join("Göl/Göl.dakt")
            .exists()
    );
    assert!(
        projects::folder(&s.home, &other.id)
            .join("Giz/Giz.dakt")
            .exists()
    );
    assert!(
        !std::fs::read_to_string(s.home.join("gate/projects.json"))
            .unwrap()
            .contains("baran")
    );
    std::fs::remove_dir_all(&s.home).unwrap();
}

#[tokio::test]
async fn who_may_stay_and_who_says_so() {
    let s = site("stay");
    let me = enter(&s.app, "baran").await;
    let owner = enter(&s.app, "ada").await;
    let leaving = || people::find(&s.home, "baran").unwrap().leaving;

    // By the mail's link, with no one signed in; it works once.
    leave::took(&s.home, "baran").unwrap();
    ask(
        &s.app,
        "POST",
        "/api/hesap/sil",
        &me,
        json!({ "password": "baran için parola" }),
    )
    .await;
    assert!(leaving().is_some());
    let mail = mailed(&s.outbox);
    let at = mail.find("/kal/").unwrap();
    let kal = format!("/api{}", mail[at..].split_whitespace().next().unwrap());
    assert_eq!(
        ask(&s.app, "POST", &kal, "", json!({})).await.0,
        StatusCode::OK
    );
    assert!(leaving().is_none());
    assert_eq!(
        ask(&s.app, "POST", &kal, "", json!({})).await.0,
        StatusCode::NOT_FOUND
    );

    // Signed in.
    leave::ask(&s.home, "baran").unwrap();
    assert_eq!(
        ask(&s.app, "POST", "/api/hesap/kal", &me, json!({}))
            .await
            .0,
        StatusCode::OK
    );
    assert!(leaving().is_none());

    // Taken off by the owner: thirty days too, and only the owner stops it.
    assert_eq!(
        ask(&s.app, "POST", "/api/people/cem/remove", &me, json!({}))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        ask(
            &s.app,
            "POST",
            "/api/people/baran/remove",
            &owner,
            json!({})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert!(leaving().unwrap().sent);
    assert_eq!(
        ask(&s.app, "POST", "/api/hesap/kal", &me, json!({}))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        ask(&s.app, "POST", "/api/people/baran/keep", &owner, json!({}))
            .await
            .0,
        StatusCode::OK
    );
    assert!(leaving().is_none());

    // The owner's own account can't be erased, by them or by a slip.
    leave::took(&s.home, "ada").unwrap();
    assert!(leave::ask(&s.home, "ada").is_err());
    assert_eq!(
        ask(&s.app, "POST", "/api/people/ada/remove", &owner, json!({}))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    std::fs::remove_dir_all(&s.home).unwrap();
}
