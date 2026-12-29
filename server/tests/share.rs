//! A play shared: with people, and by a link. Someone who comes by the link
//! with no account reads the play and reaches nothing else, and is told no
//! one's name.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use dactile::dakt::{Pack, disk};
use dactile_server::room::TEXT;
use dactile_server::{gate, people, projects};
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message as Ws;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tower::ServiceExt;
use yrs::sync::{AwarenessUpdate, Message, SyncMessage};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use yrs::{ClientID, Doc, GetString, ReadTxn, Text, TextRef, Transact, Update};

struct Site {
    home: PathBuf,
    gate: Arc<gate::Gate>,
    app: axum::Router,
    addr: String,
}

impl Site {
    async fn new(name: &str) -> Site {
        let dir = std::env::temp_dir().join(format!("dactile-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let home = dir.canonicalize().unwrap();
        for (id, name, owner) in [
            ("ada", "Ada Yıldız", true),
            ("baran", "Baran Deniz", false),
            ("cem", "Cem Ak", false),
        ] {
            people::add(&home, id, name, owner, None).unwrap();
            people::set_password(&home, id, &format!("{id} için parola")).unwrap();
        }
        let server = env!("CARGO_BIN_EXE_dactile-server").into();
        let gate = Arc::new(gate::Gate::new(home.clone(), server, false));
        let app = gate::router(gate.clone(), None);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let served = app.clone();
        tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
        Site {
            home,
            gate,
            app,
            addr,
        }
    }

    /// A play of `who`'s own, a note on it and all.
    fn play(&self, who: &str, name: &str, text: &str) -> String {
        let dir = people::folder(&self.home, who).join("plays").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let at = dir.join(format!("{name}.dakt"));
        let mut pack = Pack {
            text: text.to_string(),
            ..Pack::default()
        };
        pack.notes.list.push(dactile::notes::Note {
            author: "Ada Yıldız".into(),
            text: "Kar daha geç yağsın.".into(),
            line: Some(1),
            ..Default::default()
        });
        std::fs::write(&at, pack.write().unwrap()).unwrap();
        at.display().to_string()
    }

    async fn send(
        &self,
        method: &str,
        uri: &str,
        cookie: &str,
        body: Value,
    ) -> (StatusCode, Value, Option<String>) {
        let r = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .header("sec-fetch-site", "same-origin")
            .header("x-dactile", "1")
            .body(Body::from(body.to_string()))
            .unwrap();
        let r = self.app.clone().oneshot(r).await.unwrap();
        let s = r.status();
        let cookie = r
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|c| c.to_str().ok()?.split(';').next().map(String::from));
        let b = r.into_body().collect().await.unwrap().to_bytes();
        (s, serde_json::from_slice(&b).unwrap_or(Value::Null), cookie)
    }

    async fn post(&self, uri: &str, cookie: &str, body: Value) -> (StatusCode, Value) {
        let (s, v, _) = self.send("POST", uri, cookie, body).await;
        (s, v)
    }

    async fn get(&self, uri: &str, cookie: &str) -> (StatusCode, Value) {
        let (s, v, _) = self.send("GET", uri, cookie, Value::Null).await;
        (s, v)
    }

    async fn sign_in(&self, who: &str) -> String {
        let body = json!({ "who": who, "password": format!("{who} için parola") });
        let (s, _, c) = self.send("POST", "/api/giris", "", body).await;
        assert_eq!(s, StatusCode::OK, "{who} signs in");
        c.unwrap()
    }

    /// Ada's play shared, and where it is now.
    async fn shared(&self, cookie: &str, play: &str) -> (String, String) {
        let (s, v) = self
            .post("/api/paylas", cookie, json!({ "path": play }))
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        (
            v["path"].as_str().unwrap().to_string(),
            v["project"]["id"].as_str().unwrap().to_string(),
        )
    }

    /// The code of its link, opened as `role`.
    async fn link(&self, cookie: &str, path: &str, more: Value) -> String {
        let mut body = json!({ "path": path });
        body.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let (s, v) = self.post("/api/paylas/link", cookie, body).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let url = v["link"]["url"].as_str().unwrap();
        url.rsplit('/').next().unwrap().to_string()
    }
}

/// A page in a room, keeping every byte it was sent.
struct Page {
    doc: Doc,
    text: TextRef,
    ws: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    raw: Vec<u8>,
    closed: bool,
}

impl Page {
    async fn open(site: &Site, uri: &str, cookie: &str) -> Page {
        let mut req = format!("ws://{}{uri}", site.addr)
            .into_client_request()
            .unwrap();
        let h = req.headers_mut();
        h.insert("cookie", cookie.parse().unwrap());
        h.insert("sec-fetch-site", "same-origin".parse().unwrap());
        let (ws, _) = tokio_tungstenite::connect_async(req).await.unwrap();
        let doc = Doc::new();
        let text = doc.get_or_insert_text(TEXT);
        let mut page = Page {
            doc,
            text,
            ws,
            raw: vec![],
            closed: false,
        };
        let sv = page.doc.transact().state_vector();
        page.send(Message::Sync(SyncMessage::SyncStep1(sv))).await;
        page.listen().await;
        page
    }

    async fn send(&mut self, m: Message) {
        let _ = self.ws.send(Ws::Binary(m.encode_v1().into())).await;
    }

    async fn listen(&mut self) {
        let until = tokio::time::Instant::now() + Duration::from_millis(400);
        while let Ok(m) = tokio::time::timeout_at(until, self.ws.next()).await {
            let b = match m {
                Some(Ok(Ws::Binary(b))) => b,
                Some(Ok(Ws::Close(_))) | Some(Err(_)) | None => {
                    self.closed = true;
                    return;
                }
                _ => continue,
            };
            self.raw.extend_from_slice(&b);
            if let Message::Sync(SyncMessage::SyncStep2(u) | SyncMessage::Update(u)) =
                Message::decode_v1(&b).unwrap()
            {
                let u = Update::decode_v1(&u).unwrap();
                self.doc.transact_mut().apply_update(u).unwrap();
            }
        }
    }

    async fn change(&mut self, change: impl FnOnce(&TextRef, &mut yrs::TransactionMut)) {
        let u = {
            let mut t = self.doc.transact_mut();
            change(&self.text, &mut t);
            t.encode_update_v1()
        };
        self.send(Message::Sync(SyncMessage::Update(u))).await;
    }

    async fn cursor(&mut self, name: &str) {
        let entry = yrs::sync::awareness::AwarenessUpdateEntry {
            clock: 1,
            json: json!({ "user": { "name": name }, "cursor": { "head": 3 } })
                .to_string()
                .into(),
        };
        let clients = [(ClientID::new(self.doc.client_id().get()), entry)].into();
        self.send(Message::Awareness(AwarenessUpdate { clients }))
            .await;
    }

    fn now(&self) -> String {
        self.text.get_string(&self.doc.transact())
    }

    /// The room's own code (`epoch`) is left out: 64 random letters of a-f
    /// and digits, which now and then have "ada" in them.
    fn told(&self, what: &str) -> bool {
        self.raw
            .split(|b| !b.is_ascii_hexdigit())
            .filter(|run| run.len() == 64)
            .fold(self.raw.clone(), |raw, code| {
                let mut raw = raw;
                while let Some(at) = raw.windows(64).position(|w| w == code) {
                    raw.splice(at..at + 64, *b"-");
                }
                raw
            })
            .windows(what.len())
            .any(|w| w == what.as_bytes())
    }
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| format!("%{b:02X}")).collect()
}

const TEXT_OF: &str = "\nKar Masalı\n\n# Birinci Sahne\n\nADA: Kar yağıyor.\n";

#[tokio::test(flavor = "multi_thread")]
async fn a_play_moves_whole_when_it_is_shared() {
    let site = Site::new("share-move").await;
    let ada = site.sign_in("ada").await;
    let play = site.play("ada", "kar", TEXT_OF);
    let old = Path::new(&play);
    let text = disk::load(old).unwrap().text;
    // Its old `.tex` and its history go with it.
    std::fs::write(old.with_extension("tex"), "eski").unwrap();
    disk::change(old, |p| {
        p.data.play.was = Some("kar.tex".into());
        Ok(())
    })
    .unwrap();
    let history =
        dactile::file::history_under(&people::folder(&site.home, "ada").join("share"), old);
    std::fs::create_dir_all(&history).unwrap();
    std::fs::write(history.join("eski-hali"), "x").unwrap();

    // Not someone else's, and not a file that is no play.
    let baran = site.sign_in("baran").await;
    let (s, _) = site
        .post("/api/paylas", &baran, json!({ "path": play }))
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let tex = old.with_extension("tex").display().to_string();
    let (s, _) = site.post("/api/paylas", &ada, json!({ "path": tex })).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(old.is_file() && projects::list(&site.home).is_empty());

    let (path, id) = site.shared(&ada, &play).await;
    let new = Path::new(&path);
    assert!(!old.exists() && !old.parent().unwrap().exists());
    let pack = disk::load(new).unwrap();
    assert_eq!((pack.text, pack.notes.list.len()), (text, 1));
    assert!(new.with_extension("tex").is_file());
    assert!(
        dactile::file::history_dir(new).join("eski-hali").is_file(),
        "its history came"
    );
    let p = projects::find(&site.home, &id).unwrap();
    assert!(p.single && p.mode == projects::Mode::Together);
    // Asked twice, it is the same one.
    assert_eq!(site.shared(&ada, &path).await.1, id);
    // Ada opens it where it is, by its own server.
    let (s, v) = site
        .post("/api/call/open", &ada, json!({ "path": path }))
        .await;
    assert_eq!((s, v["live"].clone()), (StatusCode::OK, json!(true)), "{v}");

    // One that can't be moved stays where it was, and shared with no one.
    let play = site.play("ada", "buz", TEXT_OF);
    let list = site.home.join("gate/projects.json");
    let had = std::fs::read(&list).unwrap();
    std::fs::remove_file(&list).unwrap();
    std::fs::create_dir(&list).unwrap();
    let (s, _) = site
        .post("/api/paylas", &ada, json!({ "path": play }))
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(Path::new(&play).is_file(), "it stays");
    std::fs::remove_dir(&list).unwrap();
    std::fs::write(&list, had).unwrap();
    std::fs::remove_dir_all(&site.home).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn who_comes_by_a_link_reads_and_is_told_no_name() {
    let site = Site::new("share-guest").await;
    let ada = site.sign_in("ada").await;
    let play = site.play("ada", "kar", TEXT_OF);
    let (path, _) = site.shared(&ada, &play).await;
    let code = site.link(&ada, &path, json!({ "role": "viewer" })).await;

    // Nothing but the link's own, with no account.
    for uri in [
        "/api/me".to_string(),
        "/api/projects".into(),
        "/api/projects/people".into(),
        format!("/api/paylas?path={}", enc(&path)),
        format!("/api/file?path={}", enc(&path)),
    ] {
        assert_eq!(
            site.get(&uri, "").await.0,
            StatusCode::UNAUTHORIZED,
            "{uri}"
        );
    }
    for uri in [
        "/api/call/open".to_string(),
        "/api/paylas/link".into(),
        format!("/api/link/{code}/gir"),
    ] {
        let (s, _) = site.post(&uri, "", json!({ "path": path })).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{uri}");
    }
    let (s, v) = site.get(&format!("/api/link/{code}"), "").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["invites"], json!(false));
    assert!(!v.to_string().contains("Ada"), "{v}");
    // The notes aren't theirs unless the link says so; nor an account.
    let (_, v) = site.get(&format!("/api/link/{code}/notlar"), "").await;
    assert_eq!(v, json!([]));
    let account =
        json!({ "id": "deniz", "name": "Deniz", "mail": "", "password": "uzun bir parola" });
    let (s, _) = site
        .post(&format!("/api/link/{code}/hesap"), "", account)
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Written, and taken back before they came: they never get it.
    let room = format!("/api/oda?path={}", enc(&path));
    let mut a = Page::open(&site, &room, &ada).await;
    let text = a.now();
    a.change(|t, tx| t.insert(tx, 0, "GİZLİ SÖZ")).await;
    a.change(|t, tx| {
        let long = t.get_string(tx).len() - text.len();
        t.remove_range(tx, 0, long as u32);
    })
    .await;
    a.cursor("Ada Yıldız").await;
    a.listen().await;

    let mut m = Page::open(&site, &format!("/api/link/{code}/oda"), "").await;
    assert_eq!(m.now(), text);
    // They read as it is written, and what they send goes nowhere.
    a.change(|t, tx| t.insert(tx, 0, "Yeni. ")).await;
    a.cursor("Ada Yıldız").await;
    m.listen().await;
    assert!(m.now().starts_with("Yeni. "));
    m.change(|t, tx| t.insert(tx, 0, "Misafir. ")).await;
    m.cursor("Ada Yıldız").await;
    m.listen().await;
    a.listen().await;
    assert!(!a.now().contains("Misafir"));
    let (s, _) = site
        .post(
            "/api/call/note_add",
            &ada,
            json!({ "text": a.now(), "at": 0, "body": "Bir not." }),
        )
        .await;
    let _ = s;
    m.listen().await;
    for name in ["Ada", "Yıldız", "ada", "GİZLİ"] {
        // "ADA" speaks in the play; that is the play's own.
        assert!(!m.told(name), "a guest was told {name}");
    }
    assert!(m.told("cursor"), "where she writes, they see");

    // With the notes shown, no name on them either.
    let same = site
        .link(&ada, &path, json!({ "role": "viewer", "notes": true }))
        .await;
    assert_eq!(same, code, "changed, the link stays");
    m.listen().await;
    assert!(m.closed, "and those in by it come in again");
    let (_, v) = site.get(&format!("/api/link/{code}/notlar"), "").await;
    assert_eq!(v[0]["text"], json!("Kar daha geç yağsın."));
    assert!(!v.to_string().contains("Yıldız") && v[0]["author"] != json!(""));

    // Renewed, the old one is no longer good; closed, neither is.
    let mut m = Page::open(&site, &format!("/api/link/{code}/oda"), "").await;
    let new = site
        .link(&ada, &path, json!({ "role": "viewer", "fresh": true }))
        .await;
    assert_ne!(new, code);
    m.listen().await;
    assert!(m.closed);
    assert_eq!(
        site.get(&format!("/api/link/{code}"), "").await.0,
        StatusCode::NOT_FOUND
    );
    let mut m = Page::open(&site, &format!("/api/link/{new}/oda"), "").await;
    assert!(!m.closed);
    let (s, v) = site
        .post(
            "/api/paylas/link",
            &ada,
            json!({ "path": path, "role": null }),
        )
        .await;
    assert_eq!((s, v["link"].clone()), (StatusCode::OK, Value::Null));
    m.listen().await;
    assert!(m.closed);
    a.listen().await;
    assert!(!a.closed, "Ada writes on");
    // Guessing is slowed.
    for _ in 0..5 {
        site.get("/api/link/yanlis", "").await;
    }
    assert_eq!(
        site.get("/api/link/yanlis", "").await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
    site.gate.restart(&["ada".to_string()]).await;
    std::fs::remove_dir_all(&site.home).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_writing_link_opens_an_account_and_writers_bring_people() {
    let site = Site::new("share-writers").await;
    let ada = site.sign_in("ada").await;
    let play = site.play("ada", "kar", TEXT_OF);
    let (path, id) = site.shared(&ada, &play).await;
    let code = site.link(&ada, &path, json!({ "role": "writer" })).await;

    // Baran has an account: in, as a writer.
    let baran = site.sign_in("baran").await;
    let (s, v) = site
        .post(&format!("/api/link/{code}/gir"), &baran, json!({}))
        .await;
    assert_eq!((s, v["path"].clone()), (StatusCode::OK, json!(path)));
    // He opens no link, and gives no more than he has.
    let (s, _) = site
        .post(
            "/api/paylas/link",
            &baran,
            json!({ "path": path, "role": "viewer" }),
        )
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let member = format!("/api/projects/{id}/member");
    for (who, role) in [
        ("cem", json!("admin")),
        ("ada", Value::Null),
        ("ada", json!("viewer")),
        ("yok-boyle-biri", json!("viewer")),
    ] {
        let (s, v) = site
            .post(&member, &baran, json!({ "who": who, "role": role }))
            .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{who}: {v}");
    }
    let (s, _) = site
        .post(&member, &baran, json!({ "who": "cem", "role": "viewer" }))
        .await;
    assert_eq!(s, StatusCode::OK);
    // Cem reads, and leaves no note.
    let cem = site.sign_in("cem").await;
    let (s, _) = site
        .post("/api/call/open", &cem, json!({ "path": path }))
        .await;
    assert_eq!(s, StatusCode::OK);
    let note = json!({ "text": TEXT_OF, "at": 0, "author": "", "body": "Not." });
    let (s, _) = site.post("/api/call/note_add", &cem, note.clone()).await;
    assert_ne!(s, StatusCode::OK);
    // A reader, as before, does.
    let (s, _) = site
        .post(&member, &ada, json!({ "who": "cem", "role": "reader" }))
        .await;
    assert_eq!(s, StatusCode::OK);
    site.post("/api/call/open", &cem, json!({ "path": path }))
        .await;
    let (s, v) = site.post("/api/call/note_add", &cem, note).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    // Deniz has none: opens one on the link's own page, and is in.
    let account = json!({
        "id": "deniz", "name": "Deniz Er", "mail": "deniz@ornek.com", "password": "uzun bir parola"
    });
    let (s, v, deniz) = site
        .send("POST", &format!("/api/link/{code}/hesap"), "", account)
        .await;
    assert_eq!((s, v["path"].clone()), (StatusCode::OK, json!(path)), "{v}");
    let deniz = deniz.unwrap();
    let person = people::find(&site.home, "deniz").unwrap();
    assert!(person.by_link && !person.checked);
    let (_, v) = site.get("/api/projects", &deniz).await;
    assert_eq!(v[0]["role"], json!("writer"));
    // Offered: those she works with, not everyone here.
    people::add(&site.home, "ece", "Ece Su", false, None).unwrap();
    let (_, v) = site.get("/api/projects/people", &deniz).await;
    assert!(
        v.to_string().contains("Ada") && !v.to_string().contains("Ece"),
        "{v}"
    );
    // An address no one checked finds no one.
    let play = site.play("ada", "buz", TEXT_OF);
    let (_, other) = site.shared(&ada, &play).await;
    let member = format!("/api/projects/{other}/member");
    let by_mail = json!({ "who": "deniz@ornek.com", "role": "writer" });
    assert_eq!(
        site.post(&member, &ada, by_mail).await.0,
        StatusCode::BAD_REQUEST
    );

    // The link closed, she stays; it opens no more accounts.
    site.post(
        "/api/paylas/link",
        &ada,
        json!({ "path": path, "role": null }),
    )
    .await;
    assert_eq!(site.get("/api/me", &deniz).await.0, StatusCode::OK);
    let (s, _) = site
        .post(
            &format!("/api/link/{code}/hesap"),
            "",
            json!({ "id": "fikret", "name": "F", "mail": "", "password": "uzun bir parola" }),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // In a project of several plays, a link is to read one of them.
    let p = projects::create(&site.home, "Sezon", "ada").unwrap();
    let at = projects::folder(&site.home, &p.id).join("oyun.dakt");
    let pack = Pack {
        text: TEXT_OF.to_string(),
        ..Pack::default()
    };
    std::fs::write(&at, pack.write().unwrap()).unwrap();
    let at = at.display().to_string();
    let (s, _) = site
        .post(
            "/api/paylas/link",
            &ada,
            json!({ "path": at, "role": "writer" }),
        )
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let code = site.link(&ada, &at, json!({ "role": "viewer" })).await;
    let (_, v) = site
        .post(&format!("/api/link/{code}/gir"), &cem, json!({}))
        .await;
    assert_eq!(v["path"], Value::Null);
    assert_eq!(projects::find(&site.home, &p.id).unwrap().members.len(), 1);
    std::fs::remove_dir_all(&site.home).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shared_play_is_archived_by_its_owner_and_erased_with_its_sharing() {
    let site = Site::new("share-archive").await;
    let (ada, baran) = (site.sign_in("ada").await, site.sign_in("baran").await);
    let (path, id) = site.shared(&ada, &site.play("ada", "kar", TEXT_OF)).await;
    let code = site.link(&ada, &path, json!({ "role": "viewer" })).await;
    let (s, _) = site
        .post(
            &format!("/api/projects/{id}/member"),
            &ada,
            json!({ "who": "baran", "role": "writer" }),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let call = async |who: &str, name: &str, args: Value| {
        site.post(&format!("/api/call/{name}"), who, args).await
    };

    // A writer of it can't take it away from the others, in the old
    // desktop's way neither.
    for name in ["play_archive", "play_throw"] {
        let (s, _) = call(&baran, name, json!({ "path": path })).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{name}");
    }

    // Its owner does: the rooms close, and no one reaches it.
    let mut guest = Page::open(&site, &format!("/api/link/{code}/oda"), "").await;
    assert!(guest.now().contains("Kar yağıyor"));
    let (s, at) = call(&ada, "play_archive", json!({ "path": path })).await;
    assert_eq!(s, StatusCode::OK, "{at}");
    guest.listen().await;
    assert!(guest.closed);
    assert!(!Path::new(&path).exists());
    let (s, _) = site.get(&format!("/api/link/{code}"), "").await;
    assert_ne!(s, StatusCode::OK);
    let kept = format!("{}/kar.dakt", at.as_str().unwrap());
    assert!(Path::new(&kept).is_file());
    for who in [&ada, &baran] {
        for name in ["open", "preview"] {
            let (s, _) = call(who, name, json!({ "path": kept })).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{name}");
        }
        let (s, _) = site
            .get(&format!("/api/file?path={}", enc(&kept)), who)
            .await;
        assert_ne!(s, StatusCode::OK);
    }

    // It is in her archive alone, and hers alone to bring back or erase.
    let (_, hers) = call(&ada, "archive", json!({})).await;
    assert_eq!(
        (&hers[0]["title"], &hers[0]["shared"], &hers[0]["erases"]),
        (&json!("Kar Masalı"), &json!(true), &json!(true))
    );
    assert_eq!(call(&baran, "archive", json!({})).await.1, json!([]));
    for name in ["archive_back", "archive_erase"] {
        let (s, _) = call(&baran, name, json!({ "path": at })).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{name}");
    }

    // Back, it is shared as it was, its link too.
    let (s, back) = call(&ada, "archive_back", json!({ "path": at })).await;
    assert_eq!((s, back.as_str()), (StatusCode::OK, Some(path.as_str())));
    let (s, _) = site.get(&format!("/api/link/{code}"), "").await;
    assert_eq!(s, StatusCode::OK);
    let (s, o) = call(&baran, "open", json!({ "path": path })).await;
    assert_eq!(s, StatusCode::OK, "{o}");
    call(&baran, "close", json!({})).await;

    // Erased, nothing of it is left, the copy from before it was shared
    // and the link neither.
    let (_, at) = call(&ada, "play_archive", json!({ "path": path })).await;
    let (s, _) = call(&ada, "archive_erase", json!({ "path": at })).await;
    assert_eq!(s, StatusCode::OK);
    assert!(projects::list(&site.home).is_empty());
    assert!(!site.home.join("projects").join(&id).exists());
    let links = std::fs::read_to_string(site.home.join("gate/secret/links.json")).unwrap();
    assert!(!links.contains(&code));
    let (s, home) = call(&baran, "home", json!({})).await;
    assert_eq!((s, &home["projects"]), (StatusCode::OK, &json!([])));
    std::fs::remove_dir_all(&site.home).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_projects_writers_archive_its_plays_and_its_admin_erases_them() {
    let site = Site::new("project-archive").await;
    let (ada, baran) = (site.sign_in("ada").await, site.sign_in("baran").await);
    let p = projects::create(&site.home, "Prova", "ada").unwrap();
    projects::set_member(
        &site.home,
        &p.id,
        "ada",
        "baran",
        Some(projects::Role::Writer),
    )
    .unwrap();
    let dir = projects::folder(&site.home, &p.id).join("kar");
    std::fs::create_dir_all(&dir).unwrap();
    let play = dir.join("kar.dakt");
    std::fs::copy(site.play("ada", "kar", TEXT_OF), &play).unwrap();

    let (s, at) = site
        .post("/api/call/play_archive", &baran, json!({ "path": play }))
        .await;
    assert_eq!(s, StatusCode::OK, "{at}");
    let (_, his) = site.post("/api/call/archive", &baran, json!({})).await;
    assert_eq!(
        (&his[0]["project"], &his[0]["erases"]),
        (&json!("Prova"), &json!(false))
    );
    let (s, _) = site
        .post("/api/call/archive_erase", &baran, json!({ "path": at }))
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = site
        .post("/api/call/archive_erase", &ada, json!({ "path": at }))
        .await;
    assert_eq!(s, StatusCode::OK);
    // The project stays, with nothing in it.
    assert_eq!(projects::list(&site.home).len(), 1);
    std::fs::remove_dir_all(&site.home).unwrap();
}
