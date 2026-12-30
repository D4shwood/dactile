//! Rooms: a project's play, written live by everyone who has it open.
//!
//! The first to open a project's play opens its room, here in the gate:
//! the play as a Yjs document (`yrs`), which the browsers keep in step with
//! over a WebSocket, in Yjs's own protocol. The gate knows who each is and
//! their role in the project, so the room takes changes only from those who
//! may write: in a project written **together**, every writer; in one
//! written **in turns**, whoever holds the pen. Readers watch.
//!
//! The play stays its file, `.dakt` or `.tex`: the room writes it a moment after the
//! writing stops, when asked (before a PDF), when the last one leaves and
//! when the gate stops, with its history as ever. Beside it,
//! `.<name>.dactile-y` keeps the document as Yjs has it, so editors cut off
//! by a restart come back and merge. When the play changed outside the room
//! (that file no longer says the same), the document starts anew under a
//! new name (its `epoch`): an editor of the old one starts again from it
//! rather than merge two histories, which would write everything twice.
//!
//! Besides Yjs's messages, the room and the page say a few things of their
//! own, as JSON: the room tells each who writes and who holds the pen
//! (`INFO`), and the page asks for the pen, to save, or for a moment alone
//! with the play while it moves scenes around (`ASK`).

use crate::door;
use crate::projects::{self, Mode, Project, Role};
use axum::extract::ws::{Message as Ws, WebSocket};
use dactile::dakt::{Look, disk};
use dactile::notes::Notes;
use dactile::sidecar::Sidecar;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use yrs::sync::awareness::AwarenessUpdateEntry;
use yrs::sync::{AwarenessUpdate, Message, SyncMessage};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use yrs::{ClientID, Doc, GetString, ReadTxn, StateVector, Text, TextRef, Transact, Update};

/// The page asks: `{"do": "pen" | "drop" | "save" | "alone" | "done"}`.
pub const ASK: u8 = 100;
/// The room says who writes: see `Room::info`.
pub const INFO: u8 = 101;
/// The play is on the disk: `{"ok": true}`, or `{"ok": false, "error"}`.
pub const SAVED: u8 = 102;
/// The room is closing on this page: `{"why": "..."}`.
pub const BYE: u8 = 103;
/// What the page wrote was not taken: its copy is no longer the room's,
/// and it loads the play again.
pub const REFUSED: u8 = 104;
/// The play's notes changed: `{"by": "Ada"}`; the page reads them again.
/// Not said to whoever changed them.
pub const NOTES: u8 = 105;
/// What a `.dakt` keeps beside its text changed (a scene's colour, the
/// corkboard, a summary): the page reads it again. Not said to whoever
/// changed it.
pub const BESIDE: u8 = 106;

/// The play is written this long after the writing stops.
const QUIET: Duration = Duration::from_secs(2);
/// A pen whose holder has been gone this long is free again.
const PEN_AWAY: Duration = Duration::from_secs(30);
/// Moving scenes around keeps the others out at most this long.
const ALONE: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(500);

/// How a guest's id starts: no account's does.
const GUEST: &str = "~";
/// Those reading one play by its link at once, at the most.
const GUESTS: usize = 60;

/// The name of the shared text in the document; the page uses the same.
pub const TEXT: &str = "play";

/// One message from a page, at the most: a long play pasted in whole fits.
pub const MESSAGE: usize = 4 << 20;
/// A play written in a room grows no longer than this: what would make it
/// longer is not taken. The longest plays are a tenth of it.
const LONGEST: usize = 8 << 20;
/// The editors one page says it has, and how much each says of itself.
const CURSORS: usize = 8;
const CURSOR: usize = 8 << 10;

/// What the animals are drawn from beside what a guest knows, so they
/// can't be told back to a name. Anew each time the gate starts.
pub fn salt() -> &'static str {
    static SALT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SALT.get_or_init(|| {
        door::random().unwrap_or_else(|_| format!("{:?}", std::time::SystemTime::now()))
    })
}

fn l(tr: &str, en: &str) -> String {
    dactile::lang::f(tr, en, &[])
}

/// Someone in a room, as the gate knows them.
#[derive(Clone)]
pub struct Who {
    pub id: String,
    pub name: String,
}

struct Conn {
    who: Who,
    role: Role,
    /// Someone in by the play's link, with no account: they read, are told
    /// no one's name, and whether the notes are theirs to see.
    guest: Option<Guest>,
    /// Their editors' ids in Yjs, for their cursors.
    clients: HashSet<ClientID>,
    /// They said they are going.
    out: bool,
}

/// What a link shows someone who came by it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Guest {
    pub notes: bool,
}

#[derive(Clone)]
enum Out {
    /// For everyone but `from`; `masked` instead, for a guest, where it has
    /// a name in it.
    Data {
        from: u64,
        bytes: Arc<Vec<u8>>,
        masked: Option<Arc<Vec<u8>>>,
    },
    /// The room closes on those in by the link.
    Closed,
    /// Who writes changed: everyone is told again.
    Info,
    /// The room closes on `who`, or on everyone.
    Bye { who: Option<String>, why: String },
    /// The notes changed, by the person `id`, named `name`.
    Notes { id: String, name: String },
    /// What is kept beside the text changed, by the person `id`.
    Beside { id: String },
}

struct Inner {
    doc: Doc,
    text: TextRef,
    epoch: String,
    conns: HashMap<u64, Conn>,
    /// The cursors: by editor, its clock, its state as said to all, and the
    /// connection it came on.
    cursors: HashMap<ClientID, (u32, Arc<str>, u64)>,
    mode: Mode,
    /// Who writes, in turns, and their name.
    pen: Option<Who>,
    /// Since when the pen's holder has had no connection here.
    pen_away: Option<Instant>,
    /// Someone moving scenes around, alone for a moment.
    alone: Option<(u64, Instant)>,
    /// The last change not yet on the disk.
    changed: Option<Instant>,
    /// The text as it was last written, or read.
    written: String,
    /// The play is gone from the disk.
    gone: bool,
    /// Someone was cut off and may come back to where the play is.
    cut_off: bool,
    /// How long the whole document is, at the most: measured, then each
    /// update taken added whole (what it brings is no longer than it is).
    size: usize,
    /// When `size` was last measured.
    sized: Instant,
}

pub struct Room {
    pub path: PathBuf,
    pub project: String,
    /// The project is this one play, shared.
    single: bool,
    inner: Mutex<Inner>,
    tx: broadcast::Sender<Out>,
    seen: Mutex<Seen>,
}

/// The rooms open now, by their play.
pub struct Rooms {
    home: PathBuf,
    all: Mutex<HashMap<PathBuf, Arc<Room>>>,
    /// Where a play begun with no name is, now that it has one.
    named: Mutex<HashMap<PathBuf, PathBuf>>,
    next: std::sync::atomic::AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What was last seen of what others change while the room writes the text.
struct Seen {
    /// When the notes' file changed.
    time: Option<std::time::SystemTime>,
    /// A `.dakt` has it all in the one file, which the room writes too: what
    /// is in it tells what changed.
    pack: Option<(Notes, Look, Sidecar)>,
}

impl Seen {
    fn of(play: &Path) -> Seen {
        Seen {
            time: dactile::file::modified(&dactile::notes::path_for(play)),
            pack: disk::is(play)
                .then(|| disk::load(play).ok())
                .flatten()
                .map(|p| (p.notes, p.data.look, p.data.play)),
        }
    }
}

/// `.<name>.dactile-y` beside the play.
fn state_file(play: &Path) -> PathBuf {
    let name = play
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    play.with_file_name(format!(".{name}.dactile-y"))
}

/// A colour for someone's cursor, the same for them every time.
fn colour(id: &str) -> &'static str {
    const ALL: [&str; 8] = [
        "#8a2a2a", "#1f5a7a", "#2f6b3a", "#7a4f1f", "#5a2f7a", "#1f6b6b", "#7a1f5a", "#4a5a1f",
    ];
    let h = id
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    ALL[h as usize % ALL.len()]
}

/// What a guest is called, and calls the others: never a name of anyone's.
/// The same one for as long as the room's document lasts, told by `seed`.
pub fn animal(seed: &str) -> String {
    const HOW: [&str; 16] = [
        "Meraklı",
        "Sessiz",
        "Uykulu",
        "Neşeli",
        "Dalgın",
        "Çevik",
        "Sabırlı",
        "Gezgin",
        "Cesur",
        "Nazik",
        "Kıvrak",
        "Sakin",
        "Tatlı",
        "Şen",
        "Uyanık",
        "Düşünceli",
    ];
    const WHAT: [&str; 24] = [
        "Kirpi",
        "Baykuş",
        "Tilki",
        "Sincap",
        "Martı",
        "Kaplumbağa",
        "Karaca",
        "Leylek",
        "Kedi",
        "Porsuk",
        "Yunus",
        "Serçe",
        "Vaşak",
        "Kunduz",
        "Turna",
        "Ahtapot",
        "Penguen",
        "Zürafa",
        "Flamingo",
        "Panda",
        "Kanguru",
        "Koala",
        "Rakun",
        "Balina",
    ];
    // FNV-1a.
    let h = seed.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    });
    let h = (h ^ (h >> 32)) as usize;
    format!(
        "{} {}",
        HOW[h % HOW.len()],
        WHAT[h / HOW.len() % WHAT.len()]
    )
}

fn encode(m: &Message) -> Vec<u8> {
    m.encode_v1()
}

fn said(tag: u8, v: Value) -> Vec<u8> {
    encode(&Message::Custom(tag, v.to_string().into_bytes()))
}

impl Inner {
    /// The play from the disk, and the document Yjs had of it if it still
    /// says the same.
    fn load(path: &Path) -> Result<Inner, String> {
        let text = dactile::file::read(path).map_err(|e| format!("{e:#}"))?;
        let kept = std::fs::read(state_file(path)).ok().and_then(|b| {
            let at = b.iter().position(|c| *c == b'\n')?;
            let epoch = String::from_utf8(b[..at].to_vec()).ok()?;
            let doc = Doc::new();
            let t = doc.get_or_insert_text(TEXT);
            let update = Update::decode_v1(&b[at + 1..]).ok()?;
            doc.transact_mut().apply_update(update).ok()?;
            let same = t.get_string(&doc.transact()) == text;
            same.then_some((epoch, doc, t))
        });
        let (epoch, doc, t) = match kept {
            Some(k) => k,
            None => {
                let doc = Doc::new();
                let t = doc.get_or_insert_text(TEXT);
                t.insert(&mut doc.transact_mut(), 0, &text);
                (door::random().map_err(|e| e.to_string())?, doc, t)
            }
        };
        Ok(Inner {
            doc,
            text: t,
            epoch,
            conns: HashMap::new(),
            cursors: HashMap::new(),
            mode: Mode::Turns,
            pen: None,
            pen_away: None,
            alone: None,
            changed: None,
            written: text,
            gone: false,
            cut_off: false,
            size: 0,
            sized: Instant::now(),
        })
        .map(|mut i: Inner| {
            i.size = i.measured();
            i
        })
    }

    /// The whole document's length as Yjs writes it: every root, not the
    /// play's text alone.
    fn measured(&self) -> usize {
        self.doc
            .transact()
            .encode_state_as_update_v1(&StateVector::default())
            .len()
    }

    fn current(&self) -> String {
        self.text.get_string(&self.doc.transact())
    }

    /// Writes the play, if it changed, and the document beside it.
    fn write(&mut self, path: &Path) -> Result<(), String> {
        if self.gone {
            return Err(l("Oyun silinmiş.", "The play was deleted."));
        }
        if !path.exists() {
            self.gone = true;
            return Err(l("Oyun silinmiş.", "The play was deleted."));
        }
        let text = self.current();
        if text != self.written {
            dactile::file::write_play(path, &text).map_err(|e| format!("{e:#}"))?;
            let _ = dactile::file::keep_version(&dactile::file::history_dir(path), path, false);
        }
        let mut state = self.epoch.clone().into_bytes();
        state.push(b'\n');
        state.extend(
            self.doc
                .transact()
                .encode_state_as_update_v1(&StateVector::default()),
        );
        dactile::file::write_atomic_bytes(&state_file(path), &state).map_err(|e| e.to_string())?;
        self.written = text;
        self.changed = None;
        Ok(())
    }

    fn here(&self, id: &str) -> bool {
        self.conns.values().any(|c| c.who.id == id)
    }

    fn writes(&self, conn: u64) -> bool {
        let Some(c) = self.conns.get(&conn) else {
            return false;
        };
        if self.gone || !c.role.writes() {
            return false;
        }
        if self.alone.is_some_and(|(by, _)| by != conn) {
            return false;
        }
        match self.mode {
            Mode::Together => true,
            Mode::Turns => self.pen.as_ref().is_some_and(|p| p.id == c.who.id),
        }
    }

    /// In turns, a free pen goes to the first writer who comes.
    fn give_pen(&mut self) {
        if self.mode != Mode::Turns || self.pen.is_some() {
            return;
        }
        let first = self.conns.values().find(|c| c.role.writes());
        if let Some(c) = first {
            self.pen = Some(c.who.clone());
            self.pen_away = None;
        }
    }

    /// What the room says to `conn`: who writes, and whether they do.
    fn info(&self, conn: u64) -> Value {
        let c = self.conns.get(&conn);
        let guest = c.is_some_and(|c| c.guest.is_some());
        let named = |w: &Who| self.called(w, guest);
        let mine = |w: &Option<Who>| w.as_ref().zip(c).is_some_and(|(p, c)| p.id == c.who.id);
        let mut people: Vec<String> = self.conns.values().map(|c| named(&c.who)).collect();
        people.sort();
        people.dedup();
        let role = c.map(|c| c.role);
        let take = role.is_some_and(Role::writes)
            && self.mode == Mode::Turns
            && !mine(&self.pen)
            && (self.pen.is_none() || role == Some(Role::Admin) || self.pen_away.is_some());
        json!({
            "epoch": self.epoch,
            "mode": self.mode,
            "role": role,
            "writes": self.writes(conn),
            "pen": self.pen.as_ref().map(named),
            "mine": mine(&self.pen),
            "take": take,
            "people": people,
            "alone": self.alone.and_then(|(by, _)| self.conns.get(&by)).map(|c| named(&c.who)),
            "alone_mine": self.alone.is_some_and(|(by, _)| by == conn),
            "saved": self.changed.is_none(),
            "gone": self.gone,
        })
    }

    /// What `who` is called: to a guest, never by name.
    fn called(&self, who: &Who, to_guest: bool) -> String {
        if to_guest && !who.id.starts_with(GUEST) {
            animal(&format!("{} {} {}", salt(), self.epoch, who.id))
        } else {
            who.name.clone()
        }
    }

    /// A cursor's state as a guest gets it: where it is, and no name.
    fn masked(&self, json: &str, by: u64) -> Arc<str> {
        let Ok(Value::Object(state)) = serde_json::from_str(json) else {
            return "null".into();
        };
        let Some(c) = self.conns.get(&by) else {
            return "null".into();
        };
        let name = self.called(&c.who, true);
        let c = colour(&name);
        let mut out =
            json!({ "user": { "name": name, "color": c, "colorLight": format!("{c}33") } });
        if let Some(at) = state.get("cursor") {
            out["cursor"] = at.clone();
        }
        out.to_string().into()
    }

    /// Every cursor, as one awareness message; `guest`: for one.
    fn cursors(&self, guest: bool) -> Option<Vec<u8>> {
        if self.cursors.is_empty() {
            return None;
        }
        let clients = self
            .cursors
            .iter()
            .map(|(id, (clock, json, by))| {
                (
                    *id,
                    AwarenessUpdateEntry {
                        clock: *clock,
                        json: if guest {
                            self.masked(json, *by)
                        } else {
                            json.clone()
                        },
                    },
                )
            })
            .collect();
        Some(encode(&Message::Awareness(AwarenessUpdate { clients })))
    }
}

impl Room {
    fn inner(&self) -> MutexGuard<'_, Inner> {
        lock(&self.inner)
    }

    fn tell(&self, out: Out) {
        let _ = self.tx.send(out);
    }

    /// The play as the room has it now.
    pub fn text(&self) -> String {
        self.inner().current()
    }

    /// Writes the play now.
    pub fn save(&self) -> Result<(), String> {
        let r = self.inner().write(&self.path);
        self.tell(Out::Info);
        r
    }

    /// One message from `conn`; what goes back to it alone.
    fn hear(&self, conn: u64, bytes: &[u8]) -> Vec<Vec<u8>> {
        let Ok(msg) = Message::decode_v1(bytes) else {
            return vec![];
        };
        let mut i = self.inner();
        match msg {
            Message::Sync(SyncMessage::SyncStep1(sv)) => {
                let update = i.doc.transact().encode_state_as_update_v1(&sv);
                vec![encode(&Message::Sync(SyncMessage::SyncStep2(update)))]
            }
            Message::Sync(SyncMessage::SyncStep2(u) | SyncMessage::Update(u)) => {
                if !i.writes(conn) {
                    // Nothing goes on from them. A page that wrote anyway
                    // has a copy of its own now: it starts again.
                    let empty = Update::decode_v1(&u).is_ok_and(|u| u.is_empty());
                    let mut back = vec![said(INFO, i.info(conn))];
                    if !empty {
                        back.push(said(REFUSED, json!({})));
                    }
                    return back;
                }
                let Ok(update) = Update::decode_v1(&u) else {
                    return vec![];
                };
                // What would make the document too long is not taken. Near
                // the end, what brings nothing beyond what the room has (a
                // deletion, a page come back with all it had) still is.
                if i.size.saturating_add(u.len()) > LONGEST {
                    // Measured again at most once a second: a page can't
                    // keep the room measuring.
                    if i.sized.elapsed() >= Duration::from_secs(1) {
                        i.size = i.measured();
                        i.sized = Instant::now();
                    }
                    let sv = i.doc.transact().state_vector();
                    let beyond = update
                        .insertions(true)
                        .iter()
                        .any(|(c, r)| r.iter().any(|r| r.end > sv.get(c)));
                    if beyond && i.size.saturating_add(u.len()) > LONGEST {
                        return vec![said(REFUSED, json!({}))];
                    }
                }
                // What the play took from it: new text, and what was
                // deleted (a deletion leaves the state vector as it was),
                // with anything held back earlier that this let in.
                let took = {
                    let mut t = i.doc.transact_mut();
                    if t.apply_update(update).is_err() {
                        return vec![];
                    }
                    if t.insert_set().is_empty() && t.delete_set().is_empty() {
                        return vec![];
                    }
                    t.encode_update_v1()
                };
                i.size = i.size.saturating_add(u.len());
                let was_saved = i.changed.is_none();
                i.changed = Some(Instant::now());
                drop(i);
                let bytes = Arc::new(encode(&Message::Sync(SyncMessage::Update(took))));
                self.tell(Out::Data {
                    from: conn,
                    bytes,
                    masked: None,
                });
                if was_saved {
                    self.tell(Out::Info);
                }
                vec![]
            }
            Message::Awareness(update) => {
                // A guest only watches: no cursor of theirs either.
                let Some(who) = i
                    .conns
                    .get(&conn)
                    .filter(|c| c.guest.is_none())
                    .map(|c| c.who.clone())
                else {
                    return vec![];
                };
                let mut out = HashMap::new();
                let mut masked = HashMap::new();
                for (id, entry) in update.clients {
                    // An editor's cursor is said only by the page it is on.
                    if i.cursors.get(&id).is_some_and(|(_, _, by)| *by != conn) {
                        continue;
                    }
                    // A page has an editor or two, and says little of each:
                    // what is more is not kept, nor passed on.
                    let theirs = i.conns.get(&conn).map_or(0, |c| c.clients.len());
                    if entry.json.len() > CURSOR
                        || (!i.cursors.contains_key(&id) && theirs >= CURSORS)
                    {
                        continue;
                    }
                    if i.cursors.get(&id).is_some_and(|(c, _, _)| *c > entry.clock) {
                        continue;
                    }
                    let json: Arc<str> = match serde_json::from_str::<Value>(&entry.json) {
                        Ok(Value::Object(mut state)) => {
                            // The name is the gate's, not what the page says.
                            let c = colour(&who.id);
                            state.insert(
                                "user".into(),
                                json!({ "name": who.name, "color": c, "colorLight": format!("{c}33") }),
                            );
                            Value::Object(state).to_string().into()
                        }
                        _ => "null".into(),
                    };
                    if &*json == "null" {
                        i.cursors.remove(&id);
                        if let Some(c) = i.conns.get_mut(&conn) {
                            c.clients.remove(&id);
                        }
                    } else {
                        i.cursors.insert(id, (entry.clock, json.clone(), conn));
                        if let Some(c) = i.conns.get_mut(&conn) {
                            c.clients.insert(id);
                        }
                    }
                    masked.insert(
                        id,
                        AwarenessUpdateEntry {
                            clock: entry.clock,
                            json: i.masked(&json, conn),
                        },
                    );
                    out.insert(
                        id,
                        AwarenessUpdateEntry {
                            clock: entry.clock,
                            json,
                        },
                    );
                }
                drop(i);
                if !out.is_empty() {
                    let bytes = Arc::new(encode(&Message::Awareness(AwarenessUpdate {
                        clients: out,
                    })));
                    let masked = Arc::new(encode(&Message::Awareness(AwarenessUpdate {
                        clients: masked,
                    })));
                    self.tell(Out::Data {
                        from: conn,
                        bytes,
                        masked: Some(masked),
                    });
                }
                vec![]
            }
            Message::AwarenessQuery => {
                let guest = i.conns.get(&conn).is_none_or(|c| c.guest.is_some());
                i.cursors(guest).into_iter().collect()
            }
            Message::Custom(ASK, data) => {
                let asked: Value = serde_json::from_slice(&data).unwrap_or_default();
                drop(i);
                self.asked(conn, asked["do"].as_str().unwrap_or(""))
            }
            _ => vec![],
        }
    }

    fn asked(&self, conn: u64, what: &str) -> Vec<Vec<u8>> {
        let mut i = self.inner();
        // Nothing is a guest's to ask for.
        let Some(c) = i.conns.get(&conn).filter(|c| c.guest.is_none()) else {
            return vec![];
        };
        let (who, role) = (c.who.clone(), c.role);
        match what {
            "pen" => {
                let free = i.pen.is_none() || i.pen_away.is_some() || role == Role::Admin;
                if i.mode == Mode::Turns && role.writes() && free {
                    i.pen = Some(who);
                    i.pen_away = None;
                }
            }
            "drop" => {
                if i.pen.as_ref().is_some_and(|p| p.id == who.id) {
                    i.pen = None;
                    // Someone else waiting gets it.
                    let next = i
                        .conns
                        .values()
                        .find(|c| c.role.writes() && c.who.id != who.id)
                        .map(|c| c.who.clone());
                    i.pen = next;
                }
            }
            "save" => {
                let r = i.write(&self.path);
                drop(i);
                self.tell(Out::Info);
                return vec![said(
                    SAVED,
                    match r {
                        Ok(()) => json!({ "ok": true }),
                        Err(e) => json!({ "ok": false, "error": e }),
                    },
                )];
            }
            "alone" => {
                if i.alone.is_none() && i.writes(conn) {
                    i.alone = Some((conn, Instant::now()));
                }
            }
            // Back to the start, or on to another play.
            "out" => {
                if let Some(c) = i.conns.get_mut(&conn) {
                    c.out = true;
                }
                return vec![];
            }
            // Out for good, with no one else here: a play begun in the
            // project and left with nothing written goes.
            "leaving" => {
                let only = i.conns.len() == 1 && i.writes(conn) && !i.gone;
                if only && !self.single && i.current() == i.written {
                    match dactile::library::drop_blank(&self.path) {
                        Ok(went) => i.gone = went,
                        Err(e) => eprintln!("{}: {e:#}", self.path.display()),
                    }
                }
                return vec![];
            }
            "done" => {
                if i.alone.is_some_and(|(by, _)| by == conn) {
                    i.alone = None;
                }
            }
            _ => return vec![],
        }
        drop(i);
        self.tell(Out::Info);
        vec![]
    }

    /// `conn` is gone: its cursors with it, and the pen in a while.
    fn leave(&self, conn: u64) {
        let mut i = self.inner();
        let Some(c) = i.conns.remove(&conn) else {
            return;
        };
        if i.alone.is_some_and(|(by, _)| by == conn) {
            i.alone = None;
        }
        i.cut_off |= !c.out && c.guest.is_none();
        let mut out = HashMap::new();
        for id in c.clients {
            if let Some((clock, _, _)) = i.cursors.remove(&id) {
                out.insert(
                    id,
                    AwarenessUpdateEntry {
                        clock: clock + 1,
                        json: "null".into(),
                    },
                );
            }
        }
        if i.pen.as_ref().is_some_and(|p| p.id == c.who.id) && !i.here(&c.who.id) {
            i.pen_away = Some(Instant::now());
        }
        drop(i);
        if !out.is_empty() {
            let bytes = Arc::new(encode(&Message::Awareness(AwarenessUpdate {
                clients: out,
            })));
            // Only that they are gone: no name in it.
            self.tell(Out::Data {
                from: conn,
                bytes,
                masked: None,
            });
        }
        self.tell(Out::Info);
    }

    /// Every half second: writes the play once the writing stopped, frees
    /// a pen left behind. Says whether the room is empty and done.
    fn tick(&self) -> bool {
        let mut i = self.inner();
        let mut told = false;
        if i.changed.is_some_and(|t| t.elapsed() >= QUIET) && !i.gone {
            if let Err(e) = i.write(&self.path) {
                eprintln!("{}: {e}", self.path.display());
            }
            told = true;
        }
        if i.pen_away.is_some_and(|t| t.elapsed() >= PEN_AWAY) {
            i.pen = None;
            i.pen_away = None;
            i.give_pen();
            told = true;
        }
        if i.alone.is_some_and(|(_, t)| t.elapsed() >= ALONE) {
            i.alone = None;
            told = true;
        }
        let done = i.conns.is_empty() && (i.changed.is_none() || i.gone);
        drop(i);
        if told {
            self.tell(Out::Info);
        }
        done
    }

    /// A play begun with no name takes its title's once everyone is out of
    /// it. Not from under someone cut off, nor from under its link.
    fn follow_title(&self, home: &Path) -> Option<PathBuf> {
        let i = self.inner();
        if i.gone || i.cut_off || self.single || !disk::is(&self.path) {
            return None;
        }
        let project = projects::find(home, &self.project)?;
        if crate::links::of(home, &project, &self.path).is_some() {
            return None;
        }
        let title = dactile::dakt::title(&i.written);
        let drafts = dactile::library::drafts_beside(&self.path);
        match dactile::library::follow_title(&self.path, "", &title, &drafts) {
            Ok(to) => {
                let to = to?;
                let left = to.with_file_name(state_file(&self.path).file_name()?);
                let _ = std::fs::rename(left, state_file(&to));
                Some(to)
            }
            Err(e) => {
                eprintln!("{}: {e:#}", self.path.display());
                None
            }
        }
    }

    /// The project's members, roles or way of writing changed.
    fn project_is(&self, p: Option<&Project>, by: Option<&str>) {
        let mut i = self.inner();
        let Some(p) = p else {
            drop(i);
            self.tell(Out::Bye {
                who: None,
                why: l("Proje yok artık.", "The project is gone."),
            });
            return;
        };
        let was = i.mode;
        i.mode = p.mode;
        let mut out = vec![];
        // Those in by a link aren't its members: the link lets them in.
        for c in i.conns.values_mut().filter(|c| c.guest.is_none()) {
            match p.members.get(&c.who.id) {
                Some(r) => c.role = *r,
                None => out.push(c.who.id.clone()),
            }
        }
        if was != p.mode {
            i.pen = None;
            i.pen_away = None;
            // Into turns: the pen is theirs who said so, if they are here.
            if p.mode == Mode::Turns
                && let Some(by) = by
                && let Some(c) = i.conns.values().find(|c| c.who.id == by && c.role.writes())
            {
                i.pen = Some(c.who.clone());
            }
        }
        if let Some(pen) = i.pen.clone()
            && !p.members.get(&pen.id).is_some_and(|r| r.writes())
        {
            i.pen = None;
        }
        i.give_pen();
        drop(i);
        for who in out {
            self.tell(Out::Bye {
                who: Some(who),
                why: l(
                    "Artık bu projede değilsin.",
                    "You are no longer in this project.",
                ),
            });
        }
        self.tell(Out::Info);
    }

    /// Talks with one page until it goes.
    async fn serve(
        self: Arc<Self>,
        conn: u64,
        mut ws: WebSocket,
        mut rx: broadcast::Receiver<Out>,
    ) {
        let (me, guest) = match self.inner().conns.get(&conn) {
            Some(c) => (Some(c.who.id.clone()), c.guest),
            None => (None, None),
        };
        let first = {
            let i = self.inner();
            let mut first = vec![said(INFO, i.info(conn))];
            let sv = i.doc.transact().state_vector();
            first.push(encode(&Message::Sync(SyncMessage::SyncStep1(sv))));
            first.extend(i.cursors(guest.is_some()));
            first
        };
        let mut open = true;
        for b in first {
            open &= ws.send(Ws::Binary(b.into())).await.is_ok();
        }
        while open {
            tokio::select! {
                got = ws.recv() => match got {
                    Some(Ok(Ws::Binary(b))) => {
                        // A message Yjs breaks on closes this page, and the
                        // room still lets it go.
                        let heard = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            self.hear(conn, &b)
                        }));
                        let heard = heard.unwrap_or_else(|_| {
                            open = false;
                            vec![]
                        });
                        for back in heard {
                            if ws.send(Ws::Binary(back.into())).await.is_err() {
                                open = false;
                            }
                        }
                    }
                    Some(Ok(Ws::Close(_))) | None | Some(Err(_)) => open = false,
                    Some(Ok(_)) => {}
                },
                out = rx.recv() => match out {
                    Ok(Out::Data { from, bytes, masked }) if from != conn => {
                        let bytes = match masked {
                            Some(m) if guest.is_some() => m,
                            _ => bytes,
                        };
                        open = ws.send(Ws::Binary(bytes.to_vec().into())).await.is_ok();
                    }
                    Ok(Out::Data { .. }) => {}
                    Ok(Out::Info) => {
                        let info = self.inner().info(conn);
                        open = ws.send(Ws::Binary(said(INFO, info).into())).await.is_ok();
                    }
                    Ok(Out::Bye { who, why }) if who.is_none() || who == me => {
                        let _ = ws.send(Ws::Binary(said(BYE, json!({ "why": why })).into())).await;
                        let _ = ws.send(Ws::Close(None)).await;
                        open = false;
                    }
                    Ok(Out::Bye { .. }) => {}
                    Ok(Out::Closed) if guest.is_some() => {
                        let why = l("Bu link kapatıldı.", "This link was closed.");
                        let _ = ws.send(Ws::Binary(said(BYE, json!({ "why": why })).into())).await;
                        let _ = ws.send(Ws::Close(None)).await;
                        open = false;
                    }
                    Ok(Out::Closed) => {}
                    // The notes are a guest's only where the link says so,
                    // and what is beside the text never is.
                    Ok(Out::Notes { .. }) if guest.is_some_and(|g| !g.notes) => {}
                    Ok(Out::Notes { .. }) if guest.is_some() => {
                        open = ws.send(Ws::Binary(said(NOTES, json!({})).into())).await.is_ok();
                    }
                    Ok(Out::Beside { .. }) if guest.is_some() => {}
                    Ok(Out::Notes { id, name }) if me.as_ref() != Some(&id) => {
                        let by = json!({ "by": name });
                        open = ws.send(Ws::Binary(said(NOTES, by).into())).await.is_ok();
                    }
                    Ok(Out::Notes { .. }) => {}
                    Ok(Out::Beside { id }) if me.as_ref() != Some(&id) => {
                        open = ws.send(Ws::Binary(said(BESIDE, json!({})).into())).await.is_ok();
                    }
                    Ok(Out::Beside { .. }) => {}
                    // Fell behind: what it missed is lost to it. It comes
                    // back and catches up.
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        let _ = ws.send(Ws::Close(None)).await;
                        open = false;
                    }
                    Err(broadcast::error::RecvError::Closed) => open = false,
                },
            }
        }
        self.leave(conn);
    }
}

impl Rooms {
    pub fn new(home: PathBuf) -> Arc<Rooms> {
        Arc::new(Rooms {
            home,
            all: Mutex::new(HashMap::new()),
            named: Mutex::new(HashMap::new()),
            next: std::sync::atomic::AtomicU64::new(1),
        })
    }

    /// The play at `path`, if it is a project's `who` is in: the play, the
    /// project and their role there.
    pub fn find(&self, path: &str, who: &str) -> Result<(PathBuf, Project, Role), String> {
        let not = || {
            l(
                "Bu oyun senin projelerinden birinde değil.",
                "This play isn't in a project of yours.",
            )
        };
        let at = Path::new(path);
        let named = (!at.exists()).then(|| lock(&self.named).get(at).cloned());
        let at = named.flatten().unwrap_or_else(|| at.to_path_buf());
        let play = at.canonicalize().map_err(|_| not())?;
        if dactile::archive::is_in(&play)
            || !disk::is(&play) && play.extension().is_none_or(|e| e != "tex")
        {
            return Err(not());
        }
        for (p, role) in projects::of(&self.home, who) {
            let Ok(dir) = projects::folder(&self.home, &p.id).canonicalize() else {
                continue;
            };
            if play.starts_with(&dir) {
                return Ok((play, p, role));
            }
        }
        Err(not())
    }

    /// Opens the room of `path` (or comes into the one open) for `who`, and
    /// talks with their page until it goes.
    pub async fn join(self: &Arc<Self>, path: &str, who: Who, ws: WebSocket) {
        let into = self
            .find(path, &who.id)
            .and_then(|(play, p, role)| self.enter(play, &p, role, who, None));
        self.talk(into, ws).await;
    }

    /// Someone by the link of `play`, a project's: they read it live.
    pub async fn look(
        self: &Arc<Self>,
        play: &Path,
        project: &Project,
        guest: Guest,
        ws: WebSocket,
    ) {
        let into = (|| {
            let play = play.canonicalize().map_err(|e| e.to_string())?;
            let here = lock(&self.all).get(&play).map_or(0, |r| {
                r.inner()
                    .conns
                    .values()
                    .filter(|c| c.guest.is_some())
                    .count()
            });
            if here >= GUESTS {
                return Err(l(
                    "Şu an çok kişi okuyor; biraz sonra yine dene.",
                    "Many are reading now; try again in a while.",
                ));
            }
            let id = format!("{GUEST}{}", door::random().map_err(|e| e.to_string())?);
            let who = Who {
                name: animal(&id),
                id,
            };
            self.enter(play, project, Role::Viewer, who, Some(guest))
        })();
        self.talk(into, ws).await;
    }

    #[allow(clippy::type_complexity)]
    async fn talk(
        &self,
        into: Result<(Arc<Room>, u64, broadcast::Receiver<Out>), String>,
        ws: WebSocket,
    ) {
        let (room, conn, rx) = match into {
            Ok(r) => r,
            Err(why) => {
                let mut ws = ws;
                let _ = ws
                    .send(Ws::Binary(said(BYE, json!({ "why": why })).into()))
                    .await;
                let _ = ws.send(Ws::Close(None)).await;
                return;
            }
        };
        room.serve(conn, ws, rx).await;
    }

    #[allow(clippy::type_complexity)]
    fn enter(
        self: &Arc<Self>,
        play: PathBuf,
        project: &Project,
        role: Role,
        who: Who,
        guest: Option<Guest>,
    ) -> Result<(Arc<Room>, u64, broadcast::Receiver<Out>), String> {
        let mut all = lock(&self.all);
        // A play may be begun where one just went: its room is another.
        let known = all.get(&play).filter(|r| !r.inner().gone || !play.exists());
        let room = match known {
            Some(r) => r.clone(),
            None => {
                let mut inner = Inner::load(&play)?;
                inner.mode = project.mode;
                let room = Arc::new(Room {
                    path: play.clone(),
                    project: project.id.clone(),
                    single: project.single,
                    inner: Mutex::new(inner),
                    tx: broadcast::channel(1024).0,
                    seen: Mutex::new(Seen::of(&play)),
                });
                all.insert(play.clone(), room.clone());
                let (rooms, r) = (self.clone(), room.clone());
                tokio::spawn(async move {
                    loop {
                        tokio::time::sleep(TICK).await;
                        let mut all = lock(&rooms.all);
                        if r.tick() {
                            if all.get(&r.path).is_some_and(|x| Arc::ptr_eq(x, &r)) {
                                all.remove(&r.path);
                                if let Some(to) = r.follow_title(&rooms.home) {
                                    lock(&rooms.named).insert(r.path.clone(), to);
                                }
                            }
                            break;
                        }
                    }
                });
                room
            }
        };
        let conn = self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let rx = room.tx.subscribe();
        {
            let mut i = room.inner();
            if i.gone {
                return Err(l("Oyun silinmiş.", "The play was deleted."));
            }
            i.conns.insert(
                conn,
                Conn {
                    who: who.clone(),
                    role,
                    guest,
                    clients: HashSet::new(),
                    out: false,
                },
            );
            if i.pen.as_ref().is_some_and(|p| p.id == who.id) {
                i.pen_away = None;
            }
            i.give_pen();
        }
        drop(all);
        room.tell(Out::Info);
        Ok((room, conn, rx))
    }

    /// The room of a play, if it is open.
    pub fn open(&self, play: &Path) -> Option<Arc<Room>> {
        let play = play.canonicalize().ok()?;
        lock(&self.all).get(&play).cloned()
    }

    fn of(&self, project: Option<&str>) -> Vec<Arc<Room>> {
        lock(&self.all)
            .values()
            .filter(|r| project.is_none_or(|p| r.project == p))
            .cloned()
            .collect()
    }

    /// A project changed (its members, their roles, how it is written; or
    /// it is gone): its rooms hear of it. `by` changed it.
    pub fn project_changed(&self, id: &str, by: Option<&str>) {
        let p = projects::find(&self.home, id);
        for r in self.of(Some(id)) {
            r.project_is(p.as_ref(), by);
        }
    }

    /// The play's text now: its room's while it is open, or the file's.
    pub fn text_of(&self, play: &Path) -> Option<String> {
        match self.open(play) {
            Some(r) => Some(r.text()),
            None => disk::load(play).ok().map(|p| p.text),
        }
    }

    /// The link of `play` was closed, or changed: those in by it go.
    pub fn guests_out(&self, play: &Path) {
        if let Some(r) = self.open(play) {
            r.tell(Out::Closed);
        }
    }

    /// Someone left the site: every room hears it.
    pub fn people_changed(&self) {
        for r in self.of(None) {
            let p = projects::find(&self.home, &r.project);
            r.project_is(p.as_ref(), None);
        }
    }

    /// Someone's call may have changed a play's notes, or what else a
    /// `.dakt` keeps beside its text: the others in its room hear of it.
    pub fn check_notes(&self, who: &Who) {
        for r in self.of(None) {
            let mut seen = lock(&r.seen);
            if seen.time == dactile::file::modified(&dactile::notes::path_for(&r.path)) {
                continue;
            }
            let now = Seen::of(&r.path);
            let (notes, beside) = match (&seen.pack, &now.pack) {
                (Some((n, l, s)), Some((n2, l2, s2))) => (n != n2, l != l2 || s != s2),
                // One that doesn't read now is looked at again.
                _ if disk::is(&r.path) => (false, false),
                _ => (true, false),
            };
            *seen = Seen {
                pack: now.pack.or(seen.pack.take()),
                time: now.time,
            };
            if notes {
                r.tell(Out::Notes {
                    id: who.id.clone(),
                    name: who.name.clone(),
                });
            }
            if beside {
                r.tell(Out::Beside { id: who.id.clone() });
            }
        }
    }

    /// Plays may have gone (deleted, moved): their rooms close.
    pub fn check_gone(&self) {
        for r in self.of(None) {
            if !r.path.exists() {
                r.inner().gone = true;
                r.tell(Out::Bye {
                    who: None,
                    why: l(
                        "Oyun arşivlendi ya da taşındı.",
                        "The play was archived or moved.",
                    ),
                });
            }
        }
    }

    /// Writes what `who` and the others wrote in the rooms they are in,
    /// before their server reads the plays from the disk (for a PDF).
    pub fn save_for(&self, who: &str) {
        for r in self.of(None) {
            let mut i = r.inner();
            if i.changed.is_some() && i.here(who) {
                if let Err(e) = i.write(&r.path) {
                    eprintln!("{}: {e}", r.path.display());
                }
                drop(i);
                r.tell(Out::Info);
            }
        }
    }

    /// Writes every open play, as the gate stops.
    pub fn save_all(&self) {
        for r in self.of(None) {
            if let Err(e) = r.inner().write(&r.path) {
                eprintln!("{}: {e}", r.path.display());
            }
        }
    }
}
