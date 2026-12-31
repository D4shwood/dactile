//! A project's play written live: pages talk with its room over a real
//! WebSocket, as Yjs does, and the room lets through only those who write.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use dactile_server::room::{ASK, BESIDE, BYE, INFO, NOTES, REFUSED, TEXT};
use dactile_server::{gate, people, projects};
use futures_util::{SinkExt, StreamExt};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message as Ws;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tower::ServiceExt;
use yrs::sync::awareness::AwarenessUpdateEntry;
use yrs::sync::{AwarenessUpdate, Message, SyncMessage};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use yrs::{ClientID, Doc, GetString, ReadTxn, Text, TextRef, Transact, Update};

type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn sign_in(app: &axum::Router, who: &str) -> String {
    let r = Request::post("/api/giris")
        .header(header::CONTENT_TYPE, "application/json")
        .header("sec-fetch-site", "same-origin")
        .body(Body::from(
            json!({ "who": who, "password": format!("{who} için parola") }).to_string(),
        ))
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    assert_eq!(r.status(), StatusCode::OK, "{who} signs in");
    r.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}

async fn post(app: &axum::Router, uri: &str, cookie: &str, body: Value) -> StatusCode {
    let r = Request::post(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-dactile", "1")
        .body(Body::from(body.to_string()))
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let s = r.status();
    let _ = r.into_body().collect().await;
    s
}

/// One of the backend's commands, through the gate: its status and answer.
async fn call(app: &axum::Router, cookie: &str, name: &str, args: Value) -> (StatusCode, Value) {
    let r = Request::post(format!("/api/call/{name}"))
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-dactile", "1")
        .body(Body::from(args.to_string()))
        .unwrap();
    let r = app.clone().oneshot(r).await.unwrap();
    let s = r.status();
    let b = r.into_body().collect().await.unwrap().to_bytes();
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

/// A page with the play open: its own copy of the document.
struct Page {
    doc: Doc,
    text: TextRef,
    ws: Socket,
    info: Value,
    /// Names on the others' cursors, as they came.
    names: Vec<String>,
    bye: Option<String>,
    refused: bool,
    /// Who changed the notes, each time the room said so.
    notes: Vec<String>,
    /// How often the room said what is beside the text changed.
    beside: usize,
}

impl Page {
    async fn open(addr: &str, cookie: &str, play: &str, doc: Option<Doc>) -> Page {
        let url = format!("ws://{addr}/api/oda?path={}", percent(play));
        let mut req = url.into_client_request().unwrap();
        req.headers_mut().insert("cookie", cookie.parse().unwrap());
        req.headers_mut()
            .insert("sec-fetch-site", "same-origin".parse().unwrap());
        let (ws, _) = tokio_tungstenite::connect_async(req).await.unwrap();
        let doc = doc.unwrap_or_default();
        let text = doc.get_or_insert_text(TEXT);
        let mut page = Page {
            doc,
            text,
            ws,
            info: Value::Null,
            names: vec![],
            bye: None,
            refused: false,
            notes: vec![],
            beside: 0,
        };
        let sv = page.doc.transact().state_vector();
        page.send(Message::Sync(SyncMessage::SyncStep1(sv))).await;
        page.listen(Duration::from_millis(300)).await;
        page
    }

    async fn send(&mut self, m: Message) {
        let _ = self.ws.send(Ws::Binary(m.encode_v1().into())).await;
    }

    async fn ask(&mut self, what: &str) {
        let body = json!({ "do": what }).to_string().into_bytes();
        self.send(Message::Custom(ASK, body)).await;
    }

    /// Takes in what comes for a while.
    async fn listen(&mut self, wait: Duration) {
        let until = tokio::time::Instant::now() + wait;
        while let Ok(Some(Ok(m))) = tokio::time::timeout_at(until, self.ws.next()).await {
            let Ws::Binary(b) = m else {
                if matches!(m, Ws::Close(_)) {
                    break;
                }
                continue;
            };
            match Message::decode_v1(&b).unwrap() {
                Message::Sync(SyncMessage::SyncStep1(sv)) => {
                    let u = self.doc.transact().encode_state_as_update_v1(&sv);
                    self.send(Message::Sync(SyncMessage::SyncStep2(u))).await;
                }
                Message::Sync(SyncMessage::SyncStep2(u) | SyncMessage::Update(u)) => {
                    let u = Update::decode_v1(&u).unwrap();
                    self.doc.transact_mut().apply_update(u).unwrap();
                }
                Message::Awareness(a) => {
                    for e in a.clients.values() {
                        if let Ok(v) = serde_json::from_str::<Value>(&e.json)
                            && let Some(n) = v["user"]["name"].as_str()
                        {
                            self.names.push(n.to_string());
                        }
                    }
                }
                Message::Custom(BESIDE, _) => self.beside += 1,
                Message::Custom(REFUSED, _) => self.refused = true,
                Message::Custom(NOTES, d) => {
                    let v: Value = serde_json::from_slice(&d).unwrap();
                    self.notes.push(v["by"].as_str().unwrap_or("").to_string());
                }
                Message::Custom(INFO, d) => self.info = serde_json::from_slice(&d).unwrap(),
                Message::Custom(BYE, d) => {
                    let v: Value = serde_json::from_slice(&d).unwrap();
                    self.bye = v["why"].as_str().map(String::from);
                }
                _ => {}
            }
        }
    }

    /// Types `what` at `at`, and sends it as Yjs would.
    async fn write(&mut self, at: u32, what: &str) {
        let before = self.doc.transact().state_vector();
        self.text.insert(&mut self.doc.transact_mut(), at, what);
        let u = self.doc.transact().encode_state_as_update_v1(&before);
        self.send(Message::Sync(SyncMessage::Update(u))).await;
    }

    /// Deletes `len` characters at `at`, and sends it as Yjs would: a
    /// deletion alone, with nothing new in it.
    async fn delete(&mut self, at: u32, len: u32) {
        let u = {
            let mut t = self.doc.transact_mut();
            self.text.remove_range(&mut t, at, len);
            t.encode_update_v1()
        };
        self.send(Message::Sync(SyncMessage::Update(u))).await;
    }

    fn now(&self) -> String {
        self.text.get_string(&self.doc.transact())
    }
}

fn percent(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"/-_.".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

async fn serve(g: Arc<gate::Gate>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let app = gate::router(g, None);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    addr
}

const SHORT: Duration = Duration::from_millis(400);

#[tokio::test(flavor = "multi_thread")]
async fn a_play_is_written_live_by_those_who_may() {
    let dir = std::env::temp_dir().join(format!("dactile-rooms-{}", std::process::id()));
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
    let p = projects::create(&home, "Kar Masalı", "ada").unwrap();
    projects::set_member(&home, &p.id, "ada", "baran", Some(projects::Role::Writer)).unwrap();
    projects::set_member(&home, &p.id, "ada", "cem", Some(projects::Role::Reader)).unwrap();
    projects::set_mode(&home, &p.id, "ada", projects::Mode::Together).unwrap();
    let play = projects::folder(&home, &p.id).join("kar.tex");
    std::fs::write(&play, "Kar yağıyor.\n").unwrap();
    let path = play.display().to_string();

    let server = env!("CARGO_BIN_EXE_dactile-server").into();
    let g = Arc::new(gate::Gate::new(home.clone(), server, false));
    let app = gate::router(g.clone(), None);
    let addr = serve(g.clone()).await;
    let ada = sign_in(&app, "ada").await;
    let baran = sign_in(&app, "baran").await;
    let cem = sign_in(&app, "cem").await;

    // Someone not in it, or a play outside it, gets no room.
    let a = Page::open(
        &addr,
        &ada,
        &home.join("people/x.tex").display().to_string(),
        None,
    )
    .await;
    assert!(a.bye.is_some());

    // Together: Ada and Baran write at once, Cem watches.
    let mut a = Page::open(&addr, &ada, &path, None).await;
    let mut b = Page::open(&addr, &baran, &path, None).await;
    let mut c = Page::open(&addr, &cem, &path, None).await;
    assert_eq!(a.now(), "Kar yağıyor.\n");
    assert_eq!(
        (a.info["writes"].clone(), c.info["writes"].clone()),
        (json!(true), json!(false))
    );
    a.write(0, "Işık söner. ").await;
    b.write(b.now().chars().count() as u32, "Çığlık: ğüşöç!\n")
        .await;
    for p in [&mut a, &mut b, &mut c] {
        p.listen(SHORT).await;
    }
    let both = a.now();
    assert!(
        both.contains("Işık söner.") && both.contains("Çığlık: ğüşöç!"),
        "{both}"
    );
    assert_eq!((b.now(), c.now()), (both.clone(), both.clone()));

    // What is deleted goes too: Ada takes back "Işık söner. ".
    a.delete(0, "Işık söner. ".len() as u32).await;
    for p in [&mut a, &mut b, &mut c] {
        p.listen(SHORT).await;
    }
    let both = a.now();
    assert!(
        both.starts_with("Kar yağıyor") && !both.contains("Işık"),
        "{both}"
    );
    assert_eq!((b.now(), c.now()), (both.clone(), both.clone()));

    // Both typing and deleting at once, here and there, many times over:
    // all three pages end up with the same play.
    let mut seed = 7u32;
    let mut roll = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % n.max(1)
    };
    for round in 0..60 {
        for p in [&mut a, &mut b] {
            let now = p.now();
            // Offsets are in bytes, on a character's edge.
            let edges: Vec<u32> = now
                .char_indices()
                .map(|(i, _)| i as u32)
                .chain([now.len() as u32])
                .collect();
            let from = edges[roll(edges.len() as u32) as usize];
            if roll(3) == 0 && now.len() > 20 {
                let to = edges
                    .iter()
                    .copied()
                    .filter(|&e| e > from)
                    .take(1 + roll(4) as usize)
                    .last();
                if let Some(to) = to {
                    p.delete(from, to - from).await;
                }
            } else {
                p.write(from, ["ş", "Ğ", "a ", "ı.", "\n"][roll(5) as usize])
                    .await;
            }
        }
        if round % 10 == 9 {
            for p in [&mut a, &mut b, &mut c] {
                p.listen(Duration::from_millis(50)).await;
            }
        }
    }
    for p in [&mut a, &mut b, &mut c] {
        p.listen(SHORT).await;
    }
    let both = a.now();
    assert_eq!((b.now(), c.now()), (both.clone(), both.clone()));

    // What Cem sends goes nowhere, and his page hears it must start again;
    // having only read, it never did.
    assert!(!c.refused);
    c.write(0, "Okur yazdı. ").await;
    a.listen(SHORT).await;
    c.listen(SHORT).await;
    assert!(!a.now().contains("Okur"));
    assert!(c.refused);

    // The name on a cursor is the gate's, whatever the page says.
    let fake = AwarenessUpdate {
        clients: [(
            ClientID::new(c.doc.client_id().get()),
            AwarenessUpdateEntry {
                clock: 1,
                json: r#"{"user":{"name":"Ada Yıldız"}}"#.into(),
            },
        )]
        .into(),
    };
    c.send(Message::Awareness(fake)).await;
    a.listen(SHORT).await;
    assert_eq!(a.names.last().map(String::as_str), Some("Cem Ak"));

    // A moment after the writing stops, the play is on the disk.
    tokio::time::sleep(Duration::from_millis(2600)).await;
    assert_eq!(std::fs::read_to_string(&play).unwrap(), both);
    assert!(play.with_file_name(".kar.tex.dactile-y").exists());

    // In turns: the pen is Ada's, who said so; Baran's typing goes nowhere.
    let at = |what: &str| format!("/api/projects/{}/{what}", p.id);
    assert_eq!(
        post(&app, &at("mode"), &ada, json!({"mode": "turns"})).await,
        StatusCode::OK
    );
    for p in [&mut a, &mut b] {
        p.listen(SHORT).await;
    }
    assert_eq!(
        (a.info["mine"].clone(), b.info["pen"].clone()),
        (json!(true), json!("Ada Yıldız"))
    );
    assert_eq!(b.info["writes"], false);
    b.write(0, "Sırasız. ").await;
    a.listen(SHORT).await;
    assert!(!a.now().contains("Sırasız"));
    // Baran can't take it while Ada has it; she gives it up, and it is his.
    b.ask("pen").await;
    b.listen(SHORT).await;
    assert_eq!(b.info["mine"], false);
    a.ask("drop").await;
    b.listen(SHORT).await;
    assert_eq!(b.info["mine"], true);
    // His page dropped what it typed without the pen: it starts again.
    let mut b = Page::open(&addr, &baran, &path, None).await;
    b.write(0, "Sıra bende. ").await;
    a.listen(SHORT).await;
    assert!(a.now().starts_with("Sıra bende. "), "{}", a.now());

    // Saved when asked.
    a.ask("save").await;
    a.listen(SHORT).await;
    assert!(
        std::fs::read_to_string(&play)
            .unwrap()
            .starts_with("Sıra bende. ")
    );

    // Taken out of the project, Baran is out of the room.
    assert_eq!(
        post(
            &app,
            &at("member"),
            &ada,
            json!({"who": "baran", "role": null})
        )
        .await,
        StatusCode::OK
    );
    b.listen(SHORT).await;
    assert!(b.bye.is_some());

    // The gate starts again: Ada's page, cut off, wrote meanwhile; back, it
    // merges, nothing twice.
    let epoch = a.info["epoch"].clone();
    drop(c);
    g.rooms.save_all();
    let mut kept = Page { ws: a.ws, ..a };
    let _ = kept.ws.close(None).await;
    kept.write(0, "Kopukken. ").await;
    let g2 = Arc::new(gate::Gate::new(
        home.clone(),
        env!("CARGO_BIN_EXE_dactile-server").into(),
        false,
    ));
    let app2 = gate::router(g2.clone(), None);
    let addr2 = serve(g2.clone()).await;
    let ada2 = sign_in(&app2, "ada").await;
    let mut back = Page::open(&addr2, &ada2, &path, Some(kept.doc)).await;
    assert_eq!(back.info["epoch"], epoch);
    back.listen(SHORT).await;
    let mut d = Page::open(&addr2, &ada2, &path, None).await;
    d.listen(SHORT).await;
    assert_eq!(d.now().matches("Kopukken.").count(), 1, "{}", d.now());
    assert_eq!(d.now().matches("Sıra bende.").count(), 1, "{}", d.now());
    drop((back, d));

    // Changed outside the room: the document starts anew, under a new name.
    tokio::time::sleep(Duration::from_millis(3000)).await;
    std::fs::write(&play, "Başka bir metin.\n").unwrap();
    let e = Page::open(&addr2, &ada2, &path, None).await;
    assert_ne!(e.info["epoch"], epoch);
    assert_eq!(e.now(), "Başka bir metin.\n");

    drop((app, app2, g, g2));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn notes_are_everyones_and_live() {
    let dir = std::env::temp_dir().join(format!("dactile-room-notes-{}", std::process::id()));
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
    let p = projects::create(&home, "Kar Masalı", "ada").unwrap();
    projects::set_member(&home, &p.id, "ada", "baran", Some(projects::Role::Writer)).unwrap();
    projects::set_member(&home, &p.id, "ada", "cem", Some(projects::Role::Reader)).unwrap();
    let play = projects::folder(&home, &p.id).join("kar.tex");
    let text = "Kar yağıyor.\nTaş durdu.\n";
    std::fs::write(&play, text).unwrap();
    let path = play.display().to_string();

    let server = env!("CARGO_BIN_EXE_dactile-server").into();
    let g = Arc::new(gate::Gate::new(home.clone(), server, false));
    let app = gate::router(g.clone(), None);
    let addr = serve(g.clone()).await;
    let ada = sign_in(&app, "ada").await;
    let baran = sign_in(&app, "baran").await;
    let cem = sign_in(&app, "cem").await;
    let mut a = Page::open(&addr, &ada, &path, None).await;
    let mut b = Page::open(&addr, &baran, &path, None).await;
    for who in [&ada, &cem] {
        let (s, _) = call(&app, who, "open", json!({ "path": path })).await;
        assert_eq!(s, StatusCode::OK);
    }

    // Ada's note is hers by the gate's name, whatever her window says;
    // Baran's page hears of it, hers doesn't.
    let (s, cards) = call(
        &app,
        &ada,
        "note_add",
        json!({ "text": text, "at": 0, "author": "Biri", "body": "“Kar” büyük harfle" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cards}");
    assert_eq!(cards[0]["author"], "Ada Yıldız");
    let id = cards[0]["id"].as_str().unwrap().to_string();
    assert!(!id.is_empty());
    b.listen(SHORT).await;
    a.listen(SHORT).await;
    assert_eq!(b.notes, ["Ada Yıldız"]);
    assert!(a.notes.is_empty());

    // Cem only reads: he replies and adds a note, closes no one's, and
    // deletes his own.
    let (s, cards) = call(
        &app,
        &cem,
        "note_reply",
        json!({ "text": text, "id": id, "author": "", "reply": "olur" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cards}");
    assert_eq!(cards[0]["replies"][0], json!(["Cem Ak", "olur"]));
    let (s, _) = call(
        &app,
        &cem,
        "note_set",
        json!({ "text": text, "id": id, "state": "done" }),
    )
    .await;
    assert_ne!(s, StatusCode::OK);
    let (s, _) = call(
        &app,
        &cem,
        "notes_paste",
        json!({ "reply": "1: x", "author": "Cem" }),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, cards) = call(
        &app,
        &cem,
        "note_add",
        json!({ "text": text, "at": 15, "author": "", "body": "“Taş” mı?" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cards}");
    let mine = cards[1]["id"].as_str().unwrap().to_string();
    let (s, _) = call(
        &app,
        &cem,
        "note_set",
        json!({ "text": text, "id": id, "state": "delete" }),
    )
    .await;
    assert_ne!(s, StatusCode::OK, "Ada's is not his to delete");
    // Nor with his own: then neither goes.
    let (s, _) = call(
        &app,
        &cem,
        "note_set_many",
        json!({ "text": text, "ids": [mine, id], "state": "delete" }),
    )
    .await;
    assert_ne!(s, StatusCode::OK, "Ada's is not his to delete");
    let (s, cards) = call(
        &app,
        &cem,
        "note_set",
        json!({ "text": text, "id": mine, "state": "delete" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cards}");
    assert_eq!(cards.as_array().unwrap().len(), 1);
    a.listen(SHORT).await;
    assert!(a.notes.iter().all(|n| n == "Cem Ak") && !a.notes.is_empty());

    // Ada, who writes, closes it; by its id.
    let (s, cards) = call(
        &app,
        &ada,
        "note_set",
        json!({ "text": text, "id": id, "state": "done" }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{cards}");
    assert_eq!(cards[0]["state"], "done");
    let file = std::fs::read_to_string(play.with_file_name("kar.notlar.md")).unwrap();
    assert!(file.contains(&format!("^{id}")), "{file}");

    drop((a, b, app, g));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A play in the new format: the room writes its text and leaves all else in
/// its file, and the others hear what of that changed, and only then.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_play_is_written_live_with_all_its_file_holds() {
    use dactile::dakt::disk;
    let dir = std::env::temp_dir().join(format!("dactile-room-dakt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let home = dir.canonicalize().unwrap();
    for (id, name, owner) in [("ada", "Ada Yıldız", true), ("baran", "Baran Deniz", false)] {
        people::add(&home, id, name, owner, None).unwrap();
        people::set_password(&home, id, &format!("{id} için parola")).unwrap();
    }
    let p = projects::create(&home, "Kar Masalı", "ada").unwrap();
    projects::set_member(&home, &p.id, "ada", "baran", Some(projects::Role::Writer)).unwrap();
    projects::set_mode(&home, &p.id, "ada", projects::Mode::Together).unwrap();
    let play = projects::folder(&home, &p.id).join("kar.dakt");
    let text = "Kar\n\nKişiler:\nADA\n\n# \n## Köy\nADA: Kar.\n\n## Köprü\nADA: Buz.\n";
    dactile::file::write_play(&play, text).unwrap();
    let path = play.display().to_string();

    let server = env!("CARGO_BIN_EXE_dactile-server").into();
    let g = Arc::new(gate::Gate::new(home.clone(), server, false));
    let app = gate::router(g.clone(), None);
    let addr = serve(g.clone()).await;
    let ada = sign_in(&app, "ada").await;
    let baran = sign_in(&app, "baran").await;
    for who in [&ada, &baran] {
        let (s, opened) = call(&app, who, "open", json!({ "path": path })).await;
        assert_eq!((s, &opened["live"]), (StatusCode::OK, &json!(true)));
    }
    let mut a = Page::open(&addr, &ada, &path, None).await;
    let mut b = Page::open(&addr, &baran, &path, None).await;
    assert_eq!(a.now(), text);

    // Ada colours the second scene; Baran's page hears of it.
    let units = |t: &str, what: &str| t[..t.find(what).unwrap()].encode_utf16().count();
    let red = dactile::sidecar::SCENE_COLORS[0];
    let args = json!({ "text": text, "at": units(text, "## Köprü"), "color": red });
    let (s, _) = call(&app, &ada, "scene_color", args).await;
    assert_eq!(s, StatusCode::OK);
    a.listen(SHORT).await;
    b.listen(SHORT).await;
    assert_eq!((a.beside, b.beside, b.notes.len()), (0, 1, 0));

    // Both write above it. Saved, its colour is still that scene's, and
    // nobody is told of a note.
    a.write(0, "Beyaz ").await;
    b.listen(SHORT).await;
    let at = b.now().find("## Köprü").unwrap() as u32;
    b.write(at, "## Göl\nADA: Su.\n\n").await;
    a.listen(SHORT).await;
    a.ask("save").await;
    a.listen(SHORT).await;
    let now = a.now();
    let (s, parts) = call(&app, &ada, "scene_parts", json!({ "text": now })).await;
    assert_eq!(s, StatusCode::OK);
    let pack = disk::load(&play).unwrap();
    assert_eq!(pack.text, now);
    assert!(now.starts_with("Beyaz Kar") && now.contains("## Göl"));
    assert_eq!(pack.data.ids.len(), 1);
    assert!(pack.text[pack.data.ids[0].at..].starts_with("## Köprü"));
    assert_eq!(pack.data.play.colors.values().collect::<Vec<_>>(), [red]);
    assert!(parts.to_string().contains(red), "{parts}");
    a.listen(SHORT).await;
    b.listen(SHORT).await;
    assert_eq!((b.beside, a.notes.len(), b.notes.len()), (1, 0, 0));

    // A note is in the file too, and stays there as they write on.
    let at = units(&now, "ADA: Buz.");
    let args = json!({ "text": now, "at": at, "author": "Baran Deniz", "body": "daha kısık" });
    let (s, said) = call(&app, &baran, "note_add", args).await;
    assert_eq!(s, StatusCode::OK, "{said}");
    a.listen(SHORT).await;
    assert_eq!(a.notes, ["Baran Deniz"]);
    a.write(0, "Bir ").await;
    a.ask("save").await;
    a.listen(SHORT).await;
    let pack = disk::load(&play).unwrap();
    assert!(pack.text.starts_with("Bir Beyaz Kar"));
    assert_eq!(pack.notes.list.len(), 1);

    drop((app, g));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Begun with no name, a project's play takes its title's once both are out
/// of it; one who was cut off keeps it where it is, and finds it again after.
#[tokio::test(flavor = "multi_thread")]
async fn a_play_begun_in_a_project_takes_its_title_for_a_name() {
    let dir = std::env::temp_dir().join(format!("dactile-rooms-name-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let home = dir.canonicalize().unwrap();
    for (id, name) in [("ada", "Ada Yıldız"), ("baran", "Baran Deniz")] {
        people::add(&home, id, name, id == "ada", None).unwrap();
        people::set_password(&home, id, &format!("{id} için parola")).unwrap();
    }
    let p = projects::create(&home, "Kış", "ada").unwrap();
    projects::set_member(&home, &p.id, "ada", "baran", Some(projects::Role::Writer)).unwrap();
    projects::set_mode(&home, &p.id, "ada", projects::Mode::Together).unwrap();
    let plays = projects::folder(&home, &p.id);
    let begun = plays.join("adsiz-oyun/adsiz-oyun.dakt");
    std::fs::create_dir_all(begun.parent().unwrap()).unwrap();
    dactile::file::write_play(&begun, "\nYazan: Ada\n").unwrap();
    let path = begun.display().to_string();

    let server = env!("CARGO_BIN_EXE_dactile-server").into();
    let g = Arc::new(gate::Gate::new(home.clone(), server, false));
    let app = gate::router(g.clone(), None);
    let addr = serve(g.clone()).await;
    let (ada, baran) = (sign_in(&app, "ada").await, sign_in(&app, "baran").await);

    let mut a = Page::open(&addr, &ada, &path, None).await;
    let b = Page::open(&addr, &baran, &path, None).await;
    a.write(0, "Kar Masalı").await;
    a.listen(SHORT).await;
    a.ask("out").await;
    drop(a);
    tokio::time::sleep(SHORT * 5).await;
    assert!(begun.exists(), "Baran is still in it");
    // Cut off, not gone.
    let kept = b.doc;
    drop(b.ws);
    tokio::time::sleep(SHORT * 8).await;
    assert!(begun.exists());

    let mut a = Page::open(&addr, &ada, &path, None).await;
    a.ask("out").await;
    a.listen(SHORT).await;
    drop(a);
    tokio::time::sleep(SHORT * 5).await;
    let named = plays.join("kar-masali/kar-masali.dakt");
    assert!(named.exists() && !begun.exists());
    let b = Page::open(&addr, &baran, &path, Some(kept)).await;
    assert_eq!(b.bye, None);
    assert_eq!(b.now(), "Kar Masalı\nYazan: Ada\n");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn no_page_swells_the_room() {
    let dir = std::env::temp_dir().join(format!("dactile-rooms-swell-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let home = dir.canonicalize().unwrap();
    for (id, name, owner) in [("ada", "Ada Yıldız", true), ("baran", "Baran Deniz", false)] {
        people::add(&home, id, name, owner, None).unwrap();
        people::set_password(&home, id, &format!("{id} için parola")).unwrap();
    }
    let p = projects::create(&home, "Kar Masalı", "ada").unwrap();
    projects::set_member(&home, &p.id, "ada", "baran", Some(projects::Role::Writer)).unwrap();
    projects::set_mode(&home, &p.id, "ada", projects::Mode::Together).unwrap();
    let play = projects::folder(&home, &p.id).join("kar.tex");
    std::fs::write(&play, "Kar yağıyor.\n").unwrap();
    let path = play.display().to_string();
    let server = env!("CARGO_BIN_EXE_dactile-server").into();
    let g = Arc::new(gate::Gate::new(home.clone(), server, false));
    let app = gate::router(g.clone(), None);
    let addr = serve(g.clone()).await;
    let ada = sign_in(&app, "ada").await;
    let baran = sign_in(&app, "baran").await;
    let mut a = Page::open(&addr, &ada, &path, None).await;
    let mut b = Page::open(&addr, &baran, &path, None).await;

    // Three million letters twice are taken; a third time the play would
    // be longer than any is, and it is not.
    let block = "BARAN: Kar.\n".repeat(250_000);
    for _ in 0..2 {
        let end = b.now().len() as u32;
        b.write(end, &block).await;
        a.listen(Duration::from_secs(2)).await;
    }
    let long = a.now().len();
    assert!(long > 6_000_000, "{long}");
    assert!(!b.refused);
    let end = b.now().len() as u32;
    b.write(end, &block).await;
    b.listen(Duration::from_secs(3)).await;
    a.listen(SHORT).await;
    assert!(b.refused);
    assert_eq!(a.now().len(), long);

    // Sent from a little before what the room has, with the new text after
    // it: what is beyond is counted, wherever the update starts.
    let mut c = Page::open(&addr, &baran, &path, None).await;
    c.listen(Duration::from_secs(2)).await;
    assert_eq!(c.now().len(), long);
    let bid = ClientID::new(b.doc.client_id().get());
    let known = c.doc.transact().state_vector().get(&bid);
    let sv = b.doc.transact().state_vector();
    let from = |back: u32| {
        let mut sv = sv.clone();
        sv.set_min(bid, known - back);
        sv
    };
    let u = b.doc.transact().encode_state_as_update_v1(&from(10));
    b.refused = false;
    b.send(Message::Sync(SyncMessage::Update(u))).await;
    b.listen(Duration::from_secs(3)).await;
    assert!(b.refused);
    // What the room has already, sent again in bulk near the end, is taken:
    // a page come back with all it had is not turned away.
    let u = c.doc.transact().encode_state_as_update_v1(&from(2_500_000));
    assert!(u.len() > 2_400_000);
    c.send(Message::Sync(SyncMessage::Update(u))).await;
    c.listen(Duration::from_secs(2)).await;
    assert!(!c.refused);
    a.listen(SHORT).await;
    assert_eq!(a.now().len(), long);

    // Making it shorter always is: Ada deletes, and it goes.
    a.delete(0, 3_000_000).await;
    tokio::time::sleep(SHORT).await;
    let mut a2 = Page::open(&addr, &ada, &path, None).await;
    a2.listen(SHORT).await;
    assert_eq!(a2.now().len(), long - 3_000_000);

    // Written beside the play, under another name, it counts the same: the
    // whole document is measured, not the play's text alone.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let mut d = Page::open(&addr, &baran, &path, None).await;
    d.listen(Duration::from_secs(2)).await;
    let other = d.doc.get_or_insert_text("x");
    for k in 0..2 {
        let before = d.doc.transact().state_vector();
        other.insert(&mut d.doc.transact_mut(), 0, &block);
        let u = d.doc.transact().encode_state_as_update_v1(&before);
        d.send(Message::Sync(SyncMessage::Update(u))).await;
        d.listen(Duration::from_secs(3)).await;
        assert_eq!(d.refused, k == 1, "{k}");
    }
    assert_eq!(a2.now().len(), long - 3_000_000);

    // A page says it has a few editors, and little of each: more than that
    // reaches no one.
    let me = d.doc.client_id().get();
    let many = AwarenessUpdate {
        clients: (0..40u64)
            .map(|k| {
                let json = if k == 0 {
                    format!(r#"{{"x":"{}"}}"#, "a".repeat(20_000))
                } else {
                    r#"{"cursor":null}"#.to_string()
                };
                (
                    ClientID::new(me + k),
                    AwarenessUpdateEntry {
                        clock: 1,
                        json: json.into(),
                    },
                )
            })
            .collect(),
    };
    a2.names.clear();
    d.send(Message::Awareness(many)).await;
    a2.listen(SHORT).await;
    assert!(
        !a2.names.is_empty() && a2.names.len() <= 8,
        "{}",
        a2.names.len()
    );

    // One message longer than a page ever sends closes that page alone.
    // Baran's page first reads what came meanwhile, as a browser does: with
    // megabytes unread both ends could wait for the other to read.
    b.listen(Duration::from_secs(2)).await;
    let huge = vec![b'x'; 5 << 20];
    let _ = b.ws.send(Ws::Binary(huge.into())).await;
    b.listen(SHORT).await;
    let mut b2 = Page::open(&addr, &baran, &path, None).await;
    b2.listen(SHORT).await;
    assert_eq!(b2.now().len(), long - 3_000_000);
    drop((a, b, b2, c, d));
    let _ = std::fs::remove_dir_all(&dir);
}
