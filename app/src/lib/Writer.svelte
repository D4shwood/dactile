<script lang="ts">
  import Logo from "./Logo.svelte";
  import { ask, notify } from "./asking.svelte";
  import { converted } from "./converted";
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { Annotation, Compartment, EditorState, Transaction, type Extension } from "@codemirror/state";
  import { EditorView, keymap } from "@codemirror/view";
  import * as Y from "yjs";
  import { yCollab, ySyncAnnotation, yUndoManagerKeymap } from "y-codemirror.next";
  import { Live, type Link, type RoomInfo } from "./live";
  import { redo, selectAll, undo } from "@codemirror/commands";
  import { openSearchPanel } from "@codemirror/search";
  import { beforeClose, type Head, api, type BoardEdit, type BuildResult, type Card, type Files, type Memo, type Opened, type ScenePart, type Settings, type View } from "./api";
  import { focus, neighbours, selectShown, setCards, setDim, setFocus, type Unit } from "./focus";
  import { readAnew, readIn } from "./reader";
  import Share from "./Share.svelte";
  import Clashes from "./Clashes.svelte";
  import type { Clash } from "./bindings/Clash";
  import type { Change } from "./bindings/Change";
  import { onStep, stepClashes, stepSettled } from "./site/step.svelte";
  import { keepSharing, takeSharing } from "./sharing";
  import { direction, speakerAt, speakerIs, extensions, insertSnippet, typeBackslash, coverClicked, openCover, pasteText, wrapSelection, unwrapSelection, setNumbers, setSource } from "./editor";
  import { centre } from "./band";
  import { arrived } from "./opening";
  import { between, daktExtensions, directionNow, headingNow, insertNow, isDakt, openNames, plainNow, speakerIsNow, speakerOf, wordsInto } from "./dakt";
  import { blockAt, currentView, setView } from "./pageView";
  import type { Act } from "./commands";
  import { closeMenu, nextWord, recheck, showMenu, spelling } from "./spelling";
  import { completion, openMenu } from "./completion";
  import { kept } from "./session";
  import { caretAt, mouse } from "./mouse";
  import CoverSide from "./CoverSide.svelte";
  import { findLang } from "./find";
  import Cast from "./Cast.svelte";
  import Casting from "./Casting.svelte";
  import Memorize from "./Memorize.svelte";
  import SummaryForm from "./SummaryForm.svelte";
  import { summaries } from "./summaries";
  import CharacterFormView from "./CharacterForm.svelte";
  import TopLine from "./TopLine.svelte";
  import { drag as dragPointer } from "./pointer";
  import KeyList from "./KeyList.svelte";
  import Guide from "./Guide.svelte";
  import SceneList from "./SceneList.svelte";
  import SceneNav from "./SceneNav.svelte";
  import SceneMap from "./SceneMap.svelte";
  import { keepPlace, placeIn } from "./scenes";
  import Pdf from "./Pdf.svelte";
  import type { Spots } from "./pdf/places";
  import Corkboard from "./Corkboard.svelte";
  import NoteMargin from "./NoteMargin.svelte";
  import FileList from "./FileList.svelte";
  import LookLines from "./LookLines.svelte";
  import SidePanel from "./SidePanel.svelte";
  import Temporary from "./Temporary.svelte";
  import Page from "./Page.svelte";
  import type { Desk, Side } from "./desk";
  import { PlayCast } from "./playCast.svelte";
  import { PlayNotes } from "./playNotes.svelte";
  import { PlayCover } from "./playCover.svelte";
  import { PlayLook } from "./playLook.svelte";
  import { PlaySummaries } from "./playSummaries.svelte";
  import { shortcut } from "./shortcuts";
  import Backstage from "./Backstage.svelte";
  import WriteBar from "./WriteBar.svelte";
  import { isRehearsal } from "./rehearsal";
  import { beginFirst, Beginning, isFirst } from "./beginning.svelte";
  import { rehearsal, Rehearsing } from "./rehearsing.svelte";
  import { backTo, touch } from "./pointer";
  import StatusBar from "./StatusBar.svelte";

  let {
    opened,
    settings,
    tr,
    close,
    moved,
  }: {
    opened: Opened;
    settings: Settings;
    tr: boolean;
    close: (next?: string, to?: "home" | "new") => void;
    /// The play's file has another name now.
    moved: (path: string, name: string) => void;
  } = $props();

  /// A play in the new format goes by the title on its page.
  let title = $state("");
  function named(v: View, text: string) {
    const b = dakt && v.blocks.find((b) => b.cls === "title");
    return b ? text.slice(b.from, b.to).replace(/\s*\n\s*/g, " ").trim() : "";
  }

  /// The new format: what is on the page is what is in the file.
  const dakt = untrack(() => isDakt(opened.path));

  let host = $state<HTMLDivElement>();
  let view: EditorView;
  let line: TopLine | undefined = $state();
  let version = $state("");
  let dirty = $state(false);
  /// A project's play, written live with the others: its room (`live.ts`).
  let live: Live | null = null;
  let undoLive: Y.UndoManager | null = null;
  let room = $state<RoomInfo | null>(null);
  let link = $state<Link>("connecting");
  /// Written here while cut off, when the play started anew without it.
  let lost = $state("");
  const ro = new Compartment();
  /// A change from the room, not the person: it comes in even when they
  /// can't write.
  const fromRoom = Annotation.define<boolean>();

  /// Read only, for real: the editor's own handlers (typing, pasting) go
  /// past `readOnly`, so a change the person makes is dropped here.
  function guard(no: boolean): Extension {
    if (!no) return [];
    return [
      EditorState.readOnly.of(true),
      EditorState.transactionFilter.of((t) =>
        t.docChanged && !t.annotation(ySyncAnnotation) && !t.annotation(fromRoom) ? [] : t,
      ),
    ];
  }
  const sharing = new Compartment();
  /// Nothing may be written here now.
  const locked = $derived(opened.live ? !room?.writes : opened.read_only);
  // Taken once: from here on the writer keeps them, and saves them.
  const first = untrack(() => settings);
  let pdfWidth = $state(first.pdf_width || 0);
  /// While the PDF's edge is dragged.
  let pdfDrag = $state(0);
  /// How wide it stands. A width chosen in a big window comes along to a
  /// smaller screen: the text keeps its room there.
  const pdfShown = $derived.by(() => {
    const w = pdfDrag || pdfWidth;
    return w ? `max(320px, min(${w}px, 100% - 360px))` : "";
  });
  /// The cover panel, at the part `part` (or the last one).
  function openCoverPanel(part: string | null) {
    board = false;
    void cover.open(part);
  }
  coverClicked.run = openCoverPanel;
  findLang.tr = untrack(() => tr);
  readIn(untrack(() => tr));
  readAnew();

  function dragPdf(e: PointerEvent) {
    const body = (e.currentTarget as HTMLElement).parentElement!;
    dragPointer(
      e,
      (m) => {
        const box = body.getBoundingClientRect();
        const most = Math.max(320, box.width - 360);
        pdfDrag = Math.round(Math.min(most, Math.max(320, box.right - m.clientX)));
      },
      () => {
        if (pdfDrag) {
          pdfWidth = pdfDrag;
          api.set("pdf_width", pdfWidth);
        }
        pdfDrag = 0;
        requestAnimationFrame(() => view.requestMeasure());
      },
    );
    e.preventDefault();
  }

  // svelte-ignore state_referenced_locally
  let sceneList = $state(first.scene_list);
  let sceneListWidth = $state(first.scene_list_width || 0);
  let numbers = $state(first.line_numbers);
  let heads = $state<Head[]>([]);
  let cursorAt = $state(0);
  let source = $state(false);
  /// Where the play's class option puts its scene headings.
  let sceneAlign = $state("center");
  let typewriter = $state(false);
  let paper = $state<HTMLDivElement>();
  let band = $state<HTMLDivElement>();
  /// What stands beside the page.
  let side = $state<Side>("");
  let pdf: Pdf | undefined = $state();
  let notesMargin: ReturnType<typeof NoteMargin> | undefined = $state();
  let files = $state<Files | null>(null);
  /// The temporary folder's warning, put away for this play.
  let tempSeen = $state(false);
  /// The page as a sheet on a desk (F7), or the text across the window.
  let sheet = $state(true);
  let building = $state(false);
  let built = $state<BuildResult | null>(null);
  // Where its lines are, if Typst made it.
  let spots = $state.raw<Spots | null>(null);
  /// The PDF on the screen, when it isn't the copy that is printed.
  let preview = $state.raw<{ path: string; copies: number } | null>(null);
  let board = $state(false);
  /// F4 and F8.
  let focused = $state(false);
  /// The scenes on either side of the only one on show.
  let near = $state<{ prev: Unit | null; next: Unit | null } | null>(null);
  /// F9.
  let casting = $state(false);
  let people = $state<Casting>();
  let memo = $state<Memo | null>(null);
  let dimmed = $state(false);
  let cards = $state<Card[]>([]);
  /// The scenes' lengths and colours.
  let parts = $state<ScenePart[]>([]);
  /// The list stands beside the page now (open, or folded to its strip).
  const listed = $derived(heads.length > 0 && !board && !casting && !memo);
  let backstage = $state(false);
  let page = $state("info");
  let message = $state<{ text: string; warn: boolean } | null>(null);
  let about = $state(false);
  /// A new scene's or act's form, from the menu: where it goes.
  let where = $state("");

  const l = (t: string, e: string) => (tr ? t : e);

  /// The writer as its parts see it.
  const desk: Desk = {
    get view() {
      return view;
    },
    get tr() {
      return tr;
    },
    get locked() {
      return locked;
    },
    get live() {
      return live;
    },
    get side() {
      return side;
    },
    set side(s) {
      side = s;
    },
    say: (text, warn) => say(text, warn),
    keepCursor: () => keepCursor(),
    sideMoved: () => {
      notes.show();
      keepCursor();
    },
  };
  const cast = new PlayCast(desk);
  const notes = new PlayNotes(desk, cast.call, untrack(() => opened.who) || first.author);
  const cover = new PlayCover(desk, cast.call, first.cover_last ?? {}, dakt);
  const look = new PlayLook(desk, first);
  const sums = new PlaySummaries(desk);
  /// The play's scenes down the right edge.
  const mapped = $derived(listed && parts.length > 1);
  const sceneNotes = $derived(Object.fromEntries(sums.all.map((s) => [s.at, s.text])));

  /// Why the play is read only: a reader of its project, or someone else
  /// writes it.
  function held() {
    if (opened.live) {
      if (link !== "live") return link === "offline" ? l("Bağlantı koptu; yeniden bağlanıyor…", "Cut off; connecting again…") : l("Bağlanıyor…", "Connecting…");
      if (room?.gone) return l("Oyun silinmiş.", "The play was deleted.");
      if (room?.role === "viewer") return l("Salt okunur: yazılanı canlı izliyorsun.", "Read only: you are watching it live.");
      if (room?.role === "reader") return l("Salt okunur: bu projede okursun; yazılanı canlı izliyorsun.", "Read only: you are a reader in this project, watching it live.");
      if (room?.alone && !room.alone_mine) return l(`${room.alone} sahneleri düzenliyor; bir an.`, `${room.alone} is rearranging scenes; a moment.`);
      if (room?.mode === "turns")
        return room.pen
          ? l(`Sırayla yazılıyor: şimdi ${room.pen} yazıyor.`, `Written in turns: ${room.pen} writes now.`)
          : l("Sırayla yazılıyor: kalem boşta.", "Written in turns: the pen is free.");
    }
    if (opened.reader) return l("Salt okunur: bu projede okursun.", "Read only: you are a reader in this project.");
    if (opened.writer)
      return l(`Salt okunur: ${opened.writer} yazıyor; o kapatınca yazabilirsin.`, `Read only: ${opened.writer} is writing it; you can once they close it.`);
    return l(`Salt okunur: ${opened.holder ?? "başka bir Dactile"} açık tutuyor.`, `Read only: held by ${opened.holder ?? "another Dactile"}.`);
  }

  function say(text: string, warn = false) {
    message = { text, warn };
    const m = message;
    setTimeout(() => {
      if (message === m) message = null;
    }, 4000);
  }

  // ------------------------------------------------------------ the view

  let viewTimer: ReturnType<typeof setTimeout> | undefined;
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let unclose: (() => void) | undefined;
  let unstep: (() => void) | undefined;

  /// Since when the view has waited: others typing on shouldn't keep the
  /// page from ever catching up.
  let waiting = 0;

  function refresh(now = false) {
    clearTimeout(viewTimer);
    const t = performance.now();
    waiting ||= t;
    if (t - waiting > 500) now = true;
    viewTimer = setTimeout(
      async () => {
        waiting = 0;
        const doc = view.state.doc;
        const text = doc.toString();
        // Together, so a heading and its scene's length say the same text.
        // Not the first time: the page is source until it is read, and the
        // lengths may come from a server.
        const lengths = api.sceneParts(text).catch(() => []);
        if (currentView(view.state)) await lengths;
        const v = await (dakt ? api.page(text) : api.view(text));
        void lengths.then((p) => view?.state.doc === doc && (parts = p));
        // Typed on meanwhile: the next one is on its way.
        sceneAlign = v.scene_align;
        heads = v.heads;
        title = named(v, text);
        if (view.state.doc === doc) view.dispatch({ effects: setView.of(v) });
        if (view.state.doc === doc) void cover.reread(doc, v.cover?.to ?? 0);
        if ((board || sceneList) && view.state.doc === doc) cards = await api.board(doc.toString());
        if (focused && view.state.doc === doc) await refocus();
        if (side === "notes" && view.state.doc === doc) await notes.refresh();
        if (side === "cast" && view.state.doc === doc) await cast.refresh();
        if (view.state.doc === doc) await sums.refresh();
        locate();
      },
      now ? 0 : 140,
    );
  }

  /// "Sahne 2 — İç, Değirmen" for the status bar.
  function locate() {
    const v = currentView(view.state);
    if (!v) return;
    const head = view.state.selection.main.head;
    cursorAt = head;
    who = v.cast;
    speaking = dakt ? speakerOf(view.state) : speakerAt(view.state);
    let act = "";
    let scene = "";
    for (const b of v.blocks) {
      if (b.from > head) break;
      const label = (dakt ? v.heads.find((h) => h.from === b.from)?.label : b.marks[0]?.label?.split("\n")[0]) ?? "";
      if (b.cls === "act") (act = label), (scene = "");
      if (b.cls === "scene") scene = label;
    }
    if (bar) lately = sceneSpeakers(v, head);
    guide?.look();
    where = [act, scene].filter(Boolean).join(" · ");
  }

  // ------------------------------------------------------------ my files

  async function loadFiles() {
    files = await api.files(opened.path).catch((e) => (say(String(e), true), files));
  }

  // What was just built shows in the open panel.
  $effect(() => {
    if (side === "files" && !building && !casting) void loadFiles();
  });

  // ------------------------------------------------------------ saving

  /// `again`: how many times in a row what came from elsewhere was put in.
  async function save(force = false, again = 0): Promise<boolean> {
    if (locked) {
      say(held(), true);
      return false;
    }
    clearTimeout(saveTimer);
    if (live) {
      const r = await live.save();
      if (!r.ok)
        say(r.error === "offline" ? l("Bağlantı yok: bağlanınca yazılanlar gider.", "Cut off: what you wrote goes once connected.") : String(r.error), true);
      return r.ok;
    }
    const text = view.state.doc.toString();
    try {
      const r = await api.save(text, force);
      if (r.kind === "saved") {
        if (view.state.doc.toString() === text) dirty = false;
        if (dakt) await rename();
        return true;
      }
      if (r.kind === "merged") {
        for (const c of r.clashes) clashes.push(c);
        // Typed on meanwhile: the next save is merged from here.
        if (view.state.doc.toString() === text) takeIn(r.changes);
        void notes.refresh().catch(() => {});
        say(l("Başka yerde yazılanlar da oyunda.", "What was written elsewhere is in the play too."));
        // The file and the page say the same now, and both know it.
        return again < 5 ? save(false, again + 1) : true;
      }
      if (r.kind === "changed-elsewhere") {
        const keep = await ask({
          title: l("Oyun bu arada başka bir yerde değişmiş.", "The play changed elsewhere meanwhile."),
          detail: l("Seninkini yazayım mı? Öbürü geçmişte kalır.", "Write yours? The other stays in the history."),
          yes: l("Benimkini yaz", "Write mine"),
          no: l("Yazma", "Don't"),
        });
        return keep ? save(true) : false;
      }
    } catch (e) {
      say(String(e), true);
    }
    return false;
  }

  /// Written elsewhere too, and put together in the file: spots where both
  /// had changed the same thing.
  let clashes = $state<Clash[]>([]);

  /// What the file has and the page doesn't. Not one's own doing, so not
  /// what Ctrl+Z takes back.
  function takeIn(changes: Change[]) {
    if (!changes.length) return;
    view.dispatch({
      changes: changes.map(({ from, to, insert }) => ({ from, to, insert })),
      annotations: [fromRoom.of(true), Transaction.addToHistory.of(false)],
    });
  }

  /// The file may have been written by another (a site's copy come in, a
  /// second window): saved, the page gets what it has.
  async function catchUp() {
    if (!dakt || locked || opened.live || !view) return;
    if (navigator.onLine === false && !dirty) return;
    await save();
  }

  async function choose(c: Clash, words: string) {
    try {
      await inFile();
      for (let n = 0; n < 5; n++) {
        const doc = view.state.doc;
        const got = await api.clashChoose(doc.toString(), c, words);
        if (view.state.doc !== doc) continue;
        if (!got.found) say(l("Orası bu arada yeniden yazılmış; olduğu gibi kaldı.", "It was written over meanwhile, and stays as it is."), true);
        if (got.changes.length)
          view.dispatch({ changes: got.changes.map(({ from, to, insert }) => ({ from, to, insert })), userEvent: "input.choose" });
        if (c.place.kind !== "text") {
          refresh(true);
          await notes.refresh();
        }
        return await chosen(c);
      }
    } catch (e) {
      say(String(e), true);
    }
  }

  async function chosen(c: Clash) {
    const plain = $state.snapshot(c);
    clashes = clashes.filter((x) => x !== c);
    await stepSettled(opened.path, plain).catch(() => {});
  }

  /// The file takes the name written on the page, once the cursor has left
  /// it: not each time a letter of it is saved.
  async function rename(leaving = false) {
    const on = blockAt(currentView(view.state), view.state.selection.main.head)?.cls === "title";
    if (on && !leaving) return;
    const to = await api.followTitle().catch((e) => (say(String(e), true), null));
    if (!to) return;
    moved(...to);
    void loadFiles();
  }

  /// F5: Typst's on the desktop, unless the play has TeX only XeLaTeX knows;
  /// `tex`: XeLaTeX's in any case.
  async function build(tex = false) {
    if (building) return;
    if (!(await save()) && !locked) return;
    side = "pdf";
    notes.show();
    keepCursor();
    building = true;
    try {
      const made = !tex && (await api.hasTypst()) ? await api.typstBuild(opened.path, view.state.doc.toString()) : null;
      if (made?.kind === "built") {
        const { kind, pdf, pages, seconds } = made;
        spots = made.spots;
        preview = made.shown === pdf ? null : { path: made.shown, copies: made.copies };
        built = { kind, pdf, pages, seconds };
        guide?.printed();
        if (made.left) say(l(`Typst şunları bilmiyor, yazıldığı gibi bastı: ${made.left}`, `Typst doesn't know these and printed them as written: ${made.left}`), true);
        return;
      }
      if (made) say(l(`XeLaTeX ile derleniyor, Typst şunu bilmiyor: ${made.left}`, `Building with XeLaTeX, as Typst doesn't know: ${made.left}`));
      const result = await api.build();
      spots = null;
      preview = null;
      built = result;
      if (built.kind === "failed") say(l("PDF çıkmadı.", "No PDF."), true);
      else guide?.printed();
    } catch (e) {
      say(String(e), true);
    } finally {
      building = false;
    }
  }

  /// The page's width changed (the PDF panel): the cursor stays in sight.
  function keepCursor() {
    const head = view.state.selection.main.head;
    requestAnimationFrame(() => view.dispatch({ effects: EditorView.scrollIntoView(head, { y: "center" }) }));
  }

  function goto(line: number, quiet = false) {
    const n = Math.min(Math.max(line, 1), view.state.doc.lines);
    const pos = view.state.doc.line(n).from;
    board = false;
    view.dispatch({ selection: { anchor: pos }, effects: EditorView.scrollIntoView(pos, { y: "center" }) });
    if (!quiet) backTo(view);
  }

  /// The place of a line in the PDF, shown there.
  async function showInPdf(pos = view.state.selection.main.head) {
    if (built?.kind !== "built") return say(l("Önce F5 ile derle.", "Build with F5 first."));
    const line = view.state.doc.lineAt(pos);
    if (side !== "pdf") {
      side = "pdf";
      notes.show();
      keepCursor();
      await tick();
    }
    await pdf?.reveal(line.number, pos - line.from);
  }

  /// Memorizing a role from its next line on; Esc goes back to where it
  /// was opened from.
  async function openMemo(alias: string) {
    memo = await api.memo(view.state.doc.toString(), alias, view.state.selection.main.head);
  }

  /// The role of the line the cursor is on.
  function memorizeHere() {
    const alias = blockAt(currentView(view.state), view.state.selection.main.head)?.alias;
    if (alias) return void openMemo(alias);
    say(l("İmleci bir rolün satırına götür ya da F9'dan bir rol seç.", "Put the cursor on a role's line, or pick a role on F9."));
    casting = true;
  }

  function at(pos: number) {
    board = false;
    casting = false;
    view.dispatch({ selection: { anchor: pos }, effects: EditorView.scrollIntoView(pos, { y: "start", yMargin: 60 }) });
    toPage();
  }

  /// The scenes for F4, as the board sees them.
  async function refocus() {
    const doc = view.state.doc;
    const c = await api.board(doc.toString());
    if (focused && view.state.doc === doc) view.dispatch({ effects: [setCards.of({ cards: c, tr }), setFocus.of(true)] });
  }

  // ------------------------------------------------------------ the board

  async function openBoard() {
    cards = await api.board(view.state.doc.toString());
    board = !board;
    if (!board) toPage();
  }

  /// In the new format what is kept beside the text (a scene's colour, its
  /// place on the corkboard) finds the scene in the file: the scene has to
  /// be there.
  async function inFile() {
    if (dakt && !locked && (dirty || live)) await save();
  }

  /// What is done on the corkboard. A scene it needs an id for is given one
  /// in the text; when others write meanwhile it is asked again of the play
  /// as it is now.
  async function hang(make: () => Promise<BoardEdit>) {
    try {
      await inFile();
      for (let n = 0; n < 5; n++) {
        const doc = view.state.doc;
        const changes = await api.corkboardEdit(doc.toString(), await make());
        if (!changes.length) return;
        if (view.state.doc !== doc) continue;
        for (const c of changes) view.dispatch({ changes: { from: c.from, to: c.to, insert: c.insert }, userEvent: "input.board" });
        return await refresh(true);
      }
    } catch (e) {
      say(String(e), true);
    }
  }

  async function move(card: number, to: number) {
    if (!(await cast.alone())) return;
    const before = view.state.doc;
    const c = await api.relocate(before.toString(), card, to).finally(() => live?.done());
    if (!c) return;
    if (view.state.doc !== before) return say(l("Oyun bu arada değişti; yeniden dene.", "The play changed meanwhile; try again."), true);
    // One change, so one undo puts it back.
    view.dispatch({ changes: { from: c.from, to: c.to, insert: c.insert }, userEvent: "move" });
    refresh(true);
    say(l("Taşındı. Ctrl+Z geri alır.", "Moved. Ctrl+Z puts it back."));
  }

  // ------------------------------------------------------------ settings

  /// A scene's colour, for everyone who writes the play.
  async function paint(at: number, color: string) {
    await inFile();
    const doc = view.state.doc;
    try {
      const c = await api.sceneColor(doc.toString(), at, color);
      // Typed on meanwhile: the heading may have moved.
      if (c && view.state.doc === doc) view.dispatch({ changes: { from: c.from, to: c.to, insert: c.insert }, userEvent: "input.color" });
      refresh(true);
    } catch (e) {
      say(String(e), true);
    }
  }

  /// A heading of the list beside the page: its top comes to the window's.
  function goHead(at: number) {
    view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: "start", yMargin: 60 }) });
    backTo(view);
  }

  /// The cursor's line back in the middle, what was above it having gone or
  /// come back.
  function toCursor() {
    view.dispatch({ effects: EditorView.scrollIntoView(view.state.selection.main.head, { y: "center" }) });
  }

  /// The scene before or after, with one on show: from its top, its act's
  /// heading too.
  function goUnit(u: Unit) {
    const at = u.card && !u.card.act ? u.card.at : (heads.find((h) => h.from >= u.from && h.from <= u.to)?.from ?? u.to);
    view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(u.from, { y: "start", yMargin: 60 }) });
    backTo(view);
  }

  // ------------------------------------------------------------ actions

  async function clip(what: "copy" | "cut" | "paste") {
    view.focus();
    if (what === "paste") {
      try {
        const text = await navigator.clipboard.readText();
        if (dakt) view.dispatch(view.state.replaceSelection(text), { userEvent: "input.paste", scrollIntoView: true });
        else pasteText(view, text);
      } catch {
        document.execCommand("paste");
      }
    } else document.execCommand(what);
  }

  /// A copy on its way to a file: said where, and opened.
  function written(copy: Promise<string>, what: string) {
    copy
      .then(async (p) => {
        say(`${what}: ${p}`);
        await api.launch(p);
      })
      .catch((e) => say(String(e), true));
  }

  /// What the new format has no way for (yet): these are the old one's.
  const LATER = new Set(["cover-source", "source", "xelatex-pdf", "smallcaps", "superscript", "save-template"]);

  /// The typewriter: the cursor's line on its band.
  function steady(smooth = look.settings.animations) {
    if (typewriter && paper && band && view) centre(view, paper, band, smooth && !matchMedia("(prefers-reduced-motion: reduce)").matches);
  }

  function key(id: string) {
    if (dakt && LATER.has(id)) return say(l("Bu, yeni biçimdeki oyunlarda henüz yok.", "Plays in the new format don't have this yet."));
    switch (id) {
      case "save":
        save().then((ok) => {
          if (!ok) return;
          if (files?.temporary) say(l("Kaydedildi, ama bu klasör geçici: bilgisayar yeniden başlayınca silinebilir.", "Saved, but this folder is temporary: it may be erased when the computer restarts."), true);
          else say(l("Kaydedildi.", "Saved."));
        });
        break;
      case "build":
        build();
        break;
      case "undo":
        if (undoLive) undoLive.undo();
        else undo(view);
        break;
      case "redo":
        if (undoLive) undoLive.redo();
        else redo(view);
        break;
      case "select-all":
        if (!selectShown(view)) selectAll(view);
        break;
      case "copy":
      case "cut":
      case "paste":
        clip(id);
        break;
      case "find":
        openSearchPanel(view);
        break;
      case "spelling":
        spellNext();
        break;
      case "search":
        view.focus();
        if (!locked && dakt) openNames(view);
        else if (!locked) openMenu(view, typeBackslash);
        break;
      case "commands":
        line?.focusSearch();
        break;
      case "page":
        sheet = !sheet;
        say(sheet ? l("Sayfa: masanın üstünde bir kâğıt.", "Page: a sheet on a desk.") : l("Sayfa kapalı: metin pencere boyunca.", "Page off: the text across the window."));
        requestAnimationFrame(() => view.requestMeasure());
        break;
      case "source":
        source = !source;
        view.dispatch({ effects: setSource.of(source) });
        break;
      case "docx":
        written(api.docxExport(opened.path, view.state.doc.toString()), l("Word belgesi yazıldı", "Word document written"));
        break;
      case "scene-align":
        if (locked) break;
        if (dakt) void cover.nextSide();
        else void cast.call(() => api.sceneAlignNext(view.state.doc.toString()));
        break;
      case "pdf-show":
        void showInPdf();
        break;
      case "pdf-panel":
        side = side === "pdf" ? "" : "pdf";
        // The notes' underlines go with their panel.
        notes.show();
        keepCursor();
        break;
      case "notes":
        notes.open();
        break;
      case "notes-list":
        // The keys go on in the list, not on the page.
        return notesMargin?.focusList();
      case "files":
      case "look":
        side = side === id ? "" : id;
        notes.show();
        keepCursor();
        break;
      case "cast":
        cast.open();
        break;
      case "summary":
        sums.here();
        break;
      case "focus":
        focused = !focused;
        if (focused) void refocus().then(toCursor);
        else {
          view.dispatch({ effects: setFocus.of(false) });
          toCursor();
        }
        say(focused ? l("Tek sahne: ötekiler gizli.", "One scene: the others are hidden.") : l("Bütün sahneler görünüyor.", "Every scene shows."));
        break;
      case "dim":
        dimmed = !dimmed;
        view.dispatch({ effects: setDim.of(dimmed) });
        say(dimmed ? l("Soldurma: yalnız imleçteki blok parlak.", "Dim: only the cursor's block lit.") : l("Soldurma kapalı.", "Dim off."));
        break;
      case "split":
      case "join":
        if (!locked) {
          const text = view.state.doc.toString();
          const at = view.state.selection.main.head;
          void inFile().then(() => cast.call(() => (id === "split" ? api.sceneSplit(text, at) : api.sceneJoin(text, at))));
        }
        break;
      case "new-character":
        cast.add();
        break;
      case "note-here":
        notes.here();
        break;
      case "notes-paste":
        notes.fromClipboard();
        break;
      case "notes-file":
        notes.fromFile();
        break;
      case "xelatex-pdf":
        void build(true);
        break;
      case "notes-pdf":
        say(l("Notlu PDF hazırlanıyor…", "Making the PDF with notes…"));
        written(api.notesPdf(view.state.doc.toString()), l("Notlu PDF yazıldı", "PDF with notes written"));
        break;
      case "notes-docx":
        written(api.notesDocx(view.state.doc.toString()), l("Notlu Word belgesi yazıldı", "Word document with notes written"));
        break;
      case "zoom-in":
        look.setZoom(look.zoom + 10);
        break;
      case "zoom-out":
        look.setZoom(look.zoom - 10);
        break;
      case "zoom-reset":
        look.setZoom(100);
        break;
      case "typewriter":
        typewriter = !typewriter;
        void tick().then(() => (typewriter ? steady(false) : view.dispatch({ effects: EditorView.scrollIntoView(view.state.selection.main.head, { y: "center" }) })));
        say(typewriter ? l("Daktilo: imleç ortada kalır.", "Typewriter: the cursor stays in the middle.") : l("Daktilo kapalı.", "Typewriter off."));
        break;
      case "theme":
        look.turnTone();
        break;
      case "names":
        look.set("names", look.settings.names === "top" ? "side" : "top");
        break;
      case "text":
        // Back to the page from whatever covers it.
        board = casting = false;
        memo = null;
        break;
      case "board":
        memo = null;
        openBoard();
        break;
      case "memorize":
        memorizeHere();
        break;
      case "casting":
        board = false;
        memo = null;
        casting = !casting;
        if (!casting) backTo(view);
        break;
      case "cover":
        if (side === "cover") side = "";
        else openCoverPanel(null);
        break;
      case "cover-look":
        openCoverPanel(cover.part?.startsWith("caststyle/") ? cover.part : "caststyle/names");
        break;
      case "cover-source":
        openCover(view);
        break;
      case "line-numbers":
        numbers = !numbers;
        api.set("line_numbers", numbers);
        view.dispatch({ effects: setNumbers.of(numbers) });
        break;
      case "scene-list":
        sceneList = !sceneList;
        api.set("scene_list", sceneList);
        requestAnimationFrame(() => view.requestMeasure());
        break;
      case "guide":
        side = side === "guide" ? "" : "guide";
        break;
      case "bold":
        if (dakt) between(view, "**");
        else wrapSelection(view, "\\textbf{", "}");
        break;
      case "italic":
        if (dakt) between(view, "*");
        else wrapSelection(view, "\\textit{", "}");
        break;
      case "underline":
        if (dakt) between(view, "_");
        else wrapSelection(view, "\\underline{", "}");
        break;
      case "smallcaps":
        wrapSelection(view, "\\textsc{", "}");
        break;
      case "superscript":
        wrapSelection(view, "\\textsuperscript{", "}");
        break;
      case "plain-text":
        if (dakt) plainNow(view);
        else unwrapSelection(view);
        break;
      case "keys":
        side = side === "keys" ? "" : "keys";
        notes.show();
        keepCursor();
        break;
      case "about":
        about = true;
        break;
      case "info":
        openBackstage("info");
        break;
      case "convert":
        void intoNewFormat();
        break;
      case "save-template":
        openBackstage("template");
        break;
      case "play-settings":
        openBackstage("settings");
        break;
      case "close":
      case "home":
        leave();
        break;
      case "back":
        // What is open on top of the play first, then the play itself.
        if (!closeTop()) {
          if (side === "cast") void cast.open(false);
          else if (side === "notes") void notes.open(false);
          else if (side) side = "";
          else leave();
        }
        break;
    }
    if (!["commands", "casting", "memorize", "find", "spelling", "search", "summary", "note-here", "notes-paste", "notes-file"].includes(id)) toPage();
  }

  /// The keyboard to the page: once it shows, if a board is closing over it.
  function toPage() {
    backTo(view);
    if (!view.hasFocus) void tick().then(() => view && backTo(view));
  }

  /// Closes what is open over the play, the topmost; false if nothing was.
  function closeTop(): boolean {
    if (about) return (about = false), true;
    if (backstage) return (backstage = false), true;
    if (board) return (board = false), toPage(), true;
    if (memo) return (memo = null), casting || toPage(), true;
    if (casting) return people?.back() || ((casting = false), toPage()), true;
    if (notes.draft !== null || notes.pasting !== null) return (notes.draft = null), (notes.pasting = null), true;
    return false;
  }

  function run(a: Act) {
    if (a.do === "key") key(a.id);
    else if (a.do === "insert") {
      board = false;
      if (dakt) insertNow(view, a.snippet);
      else insertSnippet(view, a.snippet, a.block);
    }
  }

  // Beside the page there is room for one: another opened takes its place.
  $effect(() => {
    void side;
    untrack(() => (backstage = false));
  });

  function openBackstage(p = "info") {
    backstage = true;
    page = p;
  }

  /// What is still unsaved gets saved; false if it couldn't be and the
  /// writer would rather stay.
  async function settled(): Promise<boolean> {
    keepPlace(opened.path, view.state.selection.main.head);
    if (live) {
      if (!live.unsent) return (await live.save(), true);
      return confirm(l("Bağlantı kopuk; kopukken yazdıkların henüz gitmedi. Yine de kapatayım mı?", "Cut off: what you wrote meanwhile hasn't gone yet. Close anyway?"));
    }
    if (!dirty || locked || (await save())) return true;
    return confirm(l("Kaydedilemedi. Yine de kapatayım mı?", "Couldn't save. Close anyway?"));
  }

  /// Out of sight (minimized, another tab, a tab about to close): what is
  /// unsaved is saved now, not in a few seconds.
  function saveHidden() {
    if (document.hidden && view) keepPlace(opened.path, view.state.selection.main.head);
    if (document.hidden && dirty && !locked && !live) void save();
  }

  /// Back to the start, or on to the play `next`.
  /// The play as it stands, in the new format; the old file stays.
  async function intoNewFormat() {
    if (dakt || locked) return;
    // The others would stay in the old one.
    if ((room?.people.length ?? 0) > 1)
      return say(l("Başkaları da bu oyunda. Herkes çıkınca yeni biçime çevrilir.", "Others have the play open. It goes into the new format once they are out."), true);
    await cover.settled();
    if (!(await settled())) return;
    try {
      const made = await api.playConvert(opened.path);
      await leave(made.path);
      notify(converted(made, tr));
    } catch (e) {
      say(String(e), true);
    }
  }

  async function leave(next?: string, to?: "home" | "new") {
    await cover.settled();
    if (!(await settled())) return;
    if (dakt && !locked) await rename(true);
    await out();
    close(next, to);
  }

  /// Nothing was written since it was opened: if it was only begun, it goes.
  async function out() {
    const same = dakt && !locked && !opened.read_only && view.state.doc.toString() === opened.text;
    live?.going();
    if (!same) return api.close();
    live?.leaving();
    await api.leave();
  }

  // --------------------------------------------------------- sharing

  /// Plays are shared on a site: in the browser, or from a desktop with a
  /// site's play open.
  let shares = $state(false);
  void api.door().then(
    (d) => (shares = !!d?.name && !untrack(() => opened.read_only && !opened.live)),
    () => {},
  );
  let shareOpen = $state(takeSharing(untrack(() => opened.path)));

  /// The play is shared for the first time: saved and closed here, moved by
  /// the site, `then` what was asked, and opened again where it is now, live.
  async function start(then: (path: string) => Promise<unknown>) {
    await cover.settled();
    if (!(await settled())) return;
    if (dakt && !locked) await rename(true);
    await api.close();
    let at = opened.path;
    try {
      at = (await api.shareStart(at)).path;
      await then(at);
    } catch (e) {
      notify({ text: String(e), warn: true });
    }
    keepSharing(at);
    close(at);
  }

  // ------------------------------------------------------- the rehearsal

  /// The play that is written together with someone new, until its end.
  const rehearsing = untrack(() =>
    dakt && isRehearsal(opened.text) && !settings.rehearsed && !opened.read_only && !opened.live
      ? new Rehearsing({
          view: () => view,
          tr,
          refresh: () => refresh(true),
          lights: look.lit,
          build: () => key("build"),
          done: () => void api.set("rehearsed", true),
          begin: () => (beginFirst(), void leave(undefined, "new")),
        })
      : null,
  );
  /// Who leads someone new through this play: the rehearsal, or what asks for
  /// the parts of their first one.
  const guide = untrack(() => rehearsing ?? (isFirst(opened.text) && dakt && !opened.live ? new Beginning({ view: () => view, tr, bar: () => bar }) : null));

  // ------------------------------------------------------- the writing bar

  /// With fingers always, over the screen's keyboard; with a mouse in the
  /// rehearsal, and for who began here until they close it.
  const fingers = touch();
  let bar = $state(untrack(() => fingers || settings.write_bar || !!rehearsing));
  let left = $state(false);
  function closeBar() {
    bar = false;
    void api.set("write_bar", false);
    guide?.look();
    view.focus();
  }

  /// The screen's keyboard takes half the page as it opens: the line being
  /// written stays in sight.
  $effect(() => {
    if (!fingers || !paper) return;
    const desk = paper;
    let tall = desk.clientHeight;
    const size = new ResizeObserver(() => {
      const less = desk.clientHeight < tall;
      tall = desk.clientHeight;
      if (!less || !view?.hasFocus) return;
      if (typewriter) steady(false);
      else view.dispatch({ effects: EditorView.scrollIntoView(view.state.selection.main.head, { y: "nearest", yMargin: 48 }) });
    });
    size.observe(desk);
    return () => size.disconnect();
  });
  let who = $state.raw<View["cast"]>([]);
  let speaking = $state<string | null>(null);
  let lately = $state.raw<string[]>([]);
  /// Who speaks in the cursor's scene.
  function sceneSpeakers(v: View, head: number): string[] {
    let found = new Set<string>();
    for (const b of v.blocks) {
      if (b.cls === "scene" || b.cls === "act") {
        if (b.from > head) break;
        found = new Set();
      }
      if (b.alias) found.add(b.alias);
    }
    return [...found];
  }

  function onkey(e: KeyboardEvent) {
    if (e.key === "Escape" && closeTop()) return;
    const id = shortcut(e);
    if (!id) return;
    // Pressed in the play, the editor has saved already.
    if (id === "save" && e.defaultPrevented) return;
    e.preventDefault();
    key(id);
  }

  /// A click on the page: a note's dot opens the notes at it.
  async function pageClick(e: MouseEvent) {
    const dot = (e.target as HTMLElement).closest("[data-note-dot]") as HTMLElement | null;
    if (!dot) return;
    if (side !== "notes") await notes.open(true);
    notes.pick(Number(dot.dataset.noteDot));
  }

  /// The marker draws the line anew under the press, and no
  /// click comes then. The button let go does, and the note is asked by place.
  function pageUp(e: MouseEvent) {
    steady();
    if (side !== "notes" || e.button || !view.state.selection.main.empty) return;
    if ((e.target as HTMLElement).closest("[data-note-dot]")) return;
    const i = notes.at(view.posAtCoords({ x: e.clientX, y: e.clientY }));
    if (i !== null) notes.marked(i);
    else notes.unpick();
  }

  function onwheel(e: WheelEvent) {
    if (!e.ctrlKey) return;
    // Ctrl+wheel: the page grows, the window doesn't.
    e.preventDefault();
    look.setZoom(look.zoom + (e.deltaY < 0 ? 10 : -10));
  }

  /// Alt+S: the next misspelt word, picked, with its suggestions.
  function spellNext() {
    const w = nextWord(view.state, view.state.selection.main.head);
    if (!w) return say(l("Yazım hatası görünmüyor.", "No misspelt words in sight."));
    view.dispatch({
      selection: { anchor: w.from, head: w.to },
      effects: EditorView.scrollIntoView(w.from, { y: "center" }),
    });
    requestAnimationFrame(() => {
      const c = view.coordsAtPos(w.from);
      if (c) void showMenu(view, w, c.left, c.bottom + 4, tr, true);
    });
  }

  // ------------------------------------------------------------ life

  /// Written live: the room's play comes into the editor, and the editor
  /// is bound to it.
  async function joinRoom() {
    live = new Live(opened.path, {
      info: (i) => (room = i),
      link: (k) => (link = k),
      bye: (why) => {
        say(why, true);
        setTimeout(() => close(), 2500);
      },
      lost: (text) => {
        if (text) lost = text;
        else close(opened.path);
      },
      notes: (by) => void notes.came(by),
      beside: () => view && refresh(true),
    });
    // Its name and colour are the gate's; the room fills them in.
    live.awareness.setLocalStateField("user", { name: "", color: "#888888", colorLight: "#88888833" });
    await live.synced;
    if (!view) return;
    undoLive = new Y.UndoManager(live.text);
    const theirs = live.text.toString();
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: theirs },
      effects: sharing.reconfigure([keymap.of(yUndoManagerKeymap), yCollab(live.text, live.awareness, { undoManager: undoLive })]),
      annotations: fromRoom.of(true),
    });
  }

  $effect(() => {
    const no = locked;
    view?.dispatch({ effects: ro.reconfigure(guard(no)) });
  });

  $effect(() => {
    if (opened.live) dirty = !(room?.saved ?? true);
  });

  /// A page closing with writing that never got to the room.
  function unsentWarning(e: BeforeUnloadEvent) {
    if (live?.unsent) e.preventDefault();
  }

  /// Where one left off, or the first line of dialogue, past
  /// the cover. In a play written live
  /// only once the room's text is in: that replaces the whole play, and the
  /// page would go back to the cover.
  function toFirst() {
    if (!view) return;
    const text = view.state.doc;
    const left = placeIn(opened.path);
    if (left !== null && left <= text.length) {
      view.dispatch({ selection: { anchor: left } });
      backTo(view);
      void bring(left, "center");
      return;
    }
    // A new play: from its title on.
    if (dakt && opened.text.startsWith("\n")) return view.focus(), arrived();
    void (dakt ? api.page : api.view)(text.toString()).then((v) => {
      if (!view) return;
      const first = v.blocks.find((b) => b.cls === "line" || b.cls === "scene");
      if (first && view.state.doc.eq(text)) view.dispatch({ selection: { anchor: first.to }, scrollIntoView: true });
      if (first) void bring(first.from, "start");
      else arrived();
      backTo(view);
    });
  }

  /// The page opened at `at`: scrolled to once it is drawn as a play, and
  /// its heights are the ones it keeps.
  async function bring(at: number, y: "start" | "center") {
    await scrolled(at, y);
    arrived();
  }

  async function scrolled(at: number, y: "start" | "center") {
    while (view && !currentView(view.state)) await new Promise(requestAnimationFrame);
    await document.fonts.ready;
    const put = view?.state.selection.main.head;
    for (let i = 0; i < 3; i++) {
      await new Promise(requestAnimationFrame);
      // Gone elsewhere already: the page stays with them.
      if (view?.state.selection.main.head !== put || at > view.state.doc.length) return;
      view.dispatch({ effects: EditorView.scrollIntoView(at, { y, yMargin: 40 }) });
    }
  }

  onMount(() => {
    look.apply();
    void loadFiles();
    view = new EditorView({
      parent: host!,
      state: EditorState.create({
        doc: opened.live ? opened.text : (kept.get(opened) ?? opened.text),
        extensions: [
          (dakt ? daktExtensions : extensions)({
            tr,
            changed: () => {
              refresh();
              // Written live, the room saves it.
              if (opened.live) return;
              dirty = true;
              clearTimeout(saveTimer);
              // Saved on its own a few seconds after the last keystroke.
              saveTimer = setTimeout(() => dirty && save(), 4000);
            },
            save: () => key("save"),
            shared: opened.live ? sharing.of([]) : undefined,
          }),
          dakt
            ? []
            : completion({
                tr: () => tr,
                form: (at) => void cast.add(at),
              }),
          summaries,
          focus,
          guide ? rehearsal : [],
          mouse,
          spelling({
            tr: () => tr,
            on: () => true,
            missing: (why) => say(why, true),
          }),
          ro.of(guard(untrack(() => locked))),
          // Ctrl+click: the place in the PDF.
          EditorView.domEventHandlers({
            mousedown(e, v) {
              if (e.button !== 0 || !(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey) return false;
              const pos = caretAt(v, e.clientX, e.clientY);
              if (pos === null) return false;
              e.preventDefault();
              void showInPdf(pos);
              return true;
            },
          }),
          EditorView.updateListener.of((u) => {
            if (u.docChanged || u.selectionSet || u.startState.field(focus) !== u.state.field(focus)) near = neighbours(u.state);
            if (u.selectionSet) {
              locate();
              if (view?.hasFocus) {
                const head = u.state.selection.main.head;
                const line = u.state.doc.lineAt(head);
                pdf?.cursorMoved(line.number, head - line.from);
              }
            }
            // Not under a mouse that may be selecting: once it is let go.
            if (typewriter && (u.docChanged || u.geometryChanged || (u.selectionSet && !u.transactions.some((t) => t.isUserEvent("select.pointer"))))) steady();
          }),
        ],
      }),
    });
    if (!numbers) view.dispatch({ effects: setNumbers.of(false) });
    // The notes' dots in the margin, from the start (a live play's once
    // the room's text is in).
    const dots = () => notes.refresh().catch(() => {});
    if (opened.live) void joinRoom().then(() => (toFirst(), dots()));
    else void dots();
    window.addEventListener("beforeunload", unsentWarning);
    refresh(true);
    void getVersion().then((v) => (version = v));
    // The window closed within the few seconds before the save of its own.
    void beforeClose(async () => (await settled()) && (await out().catch(() => {}), true)).then((off) => (unclose = off));
    document.addEventListener("visibilitychange", saveHidden);
    window.addEventListener("focus", catchUp);
    const unchosen = () => stepClashes(opened.path).then((all) => (clashes = all), () => {});
    void unchosen();
    void onStep((changed) => {
      if (!changed.length) return;
      void catchUp().then(unchosen);
      // Its notes and its corkboard may be what changed.
      refresh(true);
      void notes.refresh().catch(() => {});
    }).then((off) => (unstep = off));
    // For trying the app out from a script (DACTILE_DEV_EVAL).
    if (import.meta.env.DEV) (window as any).__dactile = { view, key, run, move, openBoard, build, setZoom: look.setZoom };
    if (!opened.live && !rehearsing) toFirst();
  });

  onDestroy(() => {
    unclose?.();
    unstep?.();
    window.removeEventListener("focus", catchUp);
    guide?.stop();
    if (view) keepPlace(opened.path, view.state.selection.main.head);
    document.removeEventListener("visibilitychange", saveHidden);
    window.removeEventListener("beforeunload", unsentWarning);
    live?.destroy();
    if (view && !live) kept.set(opened, view.state.doc.toString());
    closeMenu();
    clearTimeout(viewTimer);
    clearTimeout(saveTimer);
    view?.destroy();
  });

</script>

<svelte:window onkeydown={onkey} />

{#snippet writing()}
  {#if bar && !locked && !board && !casting && !memo && !backstage}
    <WriteBar
      {tr}
      cast={who}
      {lately}
      now={speaking}
      asked={guide?.button}
      speaker={(alias) => (dakt && wordsInto(view, `${alias}: `)) || (dakt ? speakerIsNow : speakerIs)(view, alias)}
      direction={() => (dakt && wordsInto(view, "(", ")")) || (dakt ? directionNow : direction)(view)}
      quit={rehearsing && !left ? () => ((left = true), rehearsing.quit(), (bar = fingers || settings.write_bar), void leave()) : null}
      close={fingers ? null : closeBar}
      scene={() => (dakt ? (guide && wordsInto(view, "## ")) || headingNow(view, "##") : run({ do: "insert", snippet: tr ? "#sahne ‸" : "#scene ‸", block: true }))}
    />
  {/if}
{/snippet}

<div class="writer">
    <TopLine
      bind:this={line}
      {tr}
      name={title || opened.called || opened.name.replace(/\.(tex|dakt)$/, "")}
      {dirty}
      section={board ? "board" : casting || memo ? "casting" : "text"}
      single={focused}
      onTop={look.settings.names === "top"}
      dark={look.dark}
      notes={notes.fresh}
      {side}
      {run}
      file={() => openBackstage("info")}
      old={!dakt && !locked}
      later={dakt ? LATER : null}
      share={shares ? () => (shareOpen = !shareOpen) : null}
      sharing={shareOpen}
    />
  {#if shareOpen}
    <Share {tr} path={opened.path} old={!dakt} {start} convert={() => void intoNewFormat()} close={() => ((shareOpen = false), toPage())} />
  {/if}

  {#if clashes.length && !locked}
    <Clashes {tr} {clashes} {choose} leave={chosen} />
  {/if}

  {#if files?.temporary && !tempSeen}
    <Temporary
      {tr}
      shown={files.folder.shown}
      label={l("Nerede?", "Where is it?")}
      act={() => side === "files" || key("files")}
      dismiss={() => (tempSeen = true)}
    />
  {/if}

  {#if !fingers}{@render writing()}{/if}
  <main class={["body", { split: side !== "" || backstage, noted: backstage || ["notes", "cover", "look", "keys"].includes(side) }]} style={side === "pdf" && pdfShown && !backstage ? `--pdf-col:${pdfShown}` : ""}>
    <div class={["left", { listed: listed && sceneList, railed: listed && !sceneList, mapped }]} style:--list-w="{sceneListWidth || 220}px">
      {#if listed}
        <SceneList
          {tr}
          {heads}
          {cards}
          {parts}
          notes={sceneNotes}
          {paint}
          sum={sums.of}
          at={cursorAt}
          open={sceneList}
          width={sceneListWidth}
          {locked}
          go={goHead}
          {move}
          toggle={() => key("scene-list")}
          resized={(w) => {
            sceneListWidth = w;
            api.set("scene_list_width", w);
            requestAnimationFrame(() => view.requestMeasure());
          }}
        />
      {/if}
      {#if mapped}<SceneMap {tr} {parts} {heads} at={cursorAt} go={goHead} />{/if}
      <Page
        bind:host
        bind:desk={paper}
        bind:band
        {dakt}
        bandLook={look.settings.band}
        gone={!!(board || casting || memo)}
        plain={!sheet}
        {source}
        {numbers}
        {typewriter}
        {sceneAlign}
        zoom={look.zoom}
        {onwheel}
        onclick={pageClick}
        onmouseup={pageUp}
      >
        {#snippet foot()}
          {#if near}<SceneNav {tr} {near} go={goUnit} />{/if}
        {/snippet}
      </Page>
      {#if board}
        <Corkboard
          {tr}
          {cards}
          {parts}
          {locked}
          {paint}
          summaries={sceneNotes}
          look={look.settings.board}
          wear={(b) => look.set("board", b)}
          load={() => api.corkboard(view.state.doc.toString())}
          edit={hang}
          sum={sums.of}
          open={at}
        />
      {:else if memo}
        <Memorize {tr} {memo} close={() => ((memo = null), casting || toPage())} />
      {:else if casting}
        <Casting
          {tr}
          text={() => view.state.doc.toString()}
          readOnly={locked}
          go={at}
          memorize={(alias) => openMemo(alias)}
          {say}
          bind:this={people}
          add={() => cast.add()}
          redo={(alias) => void cast.redo(alias)}
          asking={!!cast.form}
        />
      {/if}
    </div>
    {#if backstage}
      <Backstage {tr} readOnly={locked} {opened} bind:page text={() => view.state.doc.toString()} {say} recheck={() => recheck(view)} close={() => ((backstage = false), backTo(view))} />
    {:else if side === "pdf"}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="pdf-edge"
        style={`right:${pdfShown || "max(320px, 40%)"}`}
        title={l("Sürükle; çift tık: varsayılan", "Drag; double click: its own width")}
        onpointerdown={dragPdf}
        ondblclick={() => {
          pdfWidth = 0;
          api.set("pdf_width", 0);
          requestAnimationFrame(() => view.requestMeasure());
        }}
      ></div>
      <Pdf bind:this={pdf} {tr} rebuild={() => key("build")} result={built} {preview} {spots} {building} close={() => ((side = ""), backTo(view))} {goto} {say} />
    {:else if side === "files"}
      <aside class="files">
        <div class="head">
          <strong>{l("Dosyalarım", "My files")}</strong>
          <span class="grow"></span>
          <button title={l("Kapat", "Close")} onclick={() => key("files")}>✕</button>
        </div>
        {#if files}
          <div class="list"><FileList {tr} {files} open={leave} reload={loadFiles} /></div>
        {/if}
      </aside>
    {:else if side === "guide"}
      <Guide {tr} dakt={!!dakt} close={() => (side = "")} />
    {:else if side === "keys"}
      <SidePanel {tr} title={l("Tuşlar", "Keys")} close={() => key("keys")}>
        <KeyList {tr} all={() => key("commands")} />
      </SidePanel>
    {:else if side === "look"}
      <SidePanel {tr} title={l("Görünüm", "Look")} close={() => key("look")}>
        <LookLines {tr} look={look.settings} set={look.set} />
      </SidePanel>
    {:else if side === "cast"}
      <Cast
        {tr}
        byName={dakt}
        rows={cast.rows}
        others={cast.others}
        setOthers={(w) => cast.call(() => api.castOthersSet(view.state.doc.toString(), w))}
        bind:byLines={cast.byLines}
        add={() => cast.add()}
        edit={cast.edit}
        remove={(a) => cast.call(() => api.characterRemove(view.state.doc.toString(), a))}
        merge={(a, b) => cast.call(() => api.characterMerge(view.state.doc.toString(), a, b))}
        shift={(a, up) => cast.call(() => api.characterShift(view.state.doc.toString(), a, up))}
        find={cast.firstLine}
        close={() => cast.open(false)}
      />
    {:else if side === "cover" && cover.info}
      <CoverSide
        {tr}
        bind:form={cover.info}
        bind:part={cover.part}
        last={cover.last}
        {dakt}
        readOnly={locked}
        changed={cover.changed}
        pdf={() => void cover.settled().then(() => key("build"))}
        source={() => ((side = ""), openCover(view))}
        close={() => ((side = ""), backTo(view))}
      />
    {:else if side === "notes"}
      <NoteMargin
        {tr}
        play={() => view}
        cards={notes.cards}
        picked={notes.picked}
        authors={notes.authors}
        bind:draft={notes.draft}
        bind:pasting={notes.pasting}
        bind:me={notes.me}
        signedIn={!!opened.who}
        reader={opened.reader}
        looks={room?.role === "viewer"}
        pick={notes.pick}
        unpick={notes.unpick}
        set={notes.set}
        setMany={notes.setMany}
        add={notes.add}
        reply={notes.reply}
        fix={notes.fix}
        fixMany={notes.fixMany}
        back={() => backTo(view)}
        bind:this={notesMargin}
        paste={notes.paste}
        fromFile={notes.fromFile}
        close={() => notes.open(false)}
      />
    {/if}
  </main>

  {#if lost}
    <div class="lost" role="alertdialog">
      <p>
        {l(
          "Oyun sen yokken baştan kuruldu; bağlantı kopukken yazdıkların ona giremedi. Hepsi aşağıda: gerekeni kopyala, sonra oyunu yeniden aç.",
          "The play was set up anew while you were away; what you wrote while cut off couldn't go into it. It is all below: copy what you need, then open the play again.",
        )}
      </p>
      <textarea readonly value={lost}></textarea>
      <button class="primary" onclick={() => close(opened.path)}>{l("Oyunu yeniden aç", "Open the play again")}</button>
    </div>
  {/if}

  <StatusBar
    {tr}
    {opened}
    {where}
    {message}
    {locked}
    held={held()}
    {room}
    {link}
    {dirty}
    zoom={look.zoom}
    takePen={() => live?.takePen()}
    dropPen={() => live?.dropPen()}
    again={() => close(opened.path)}
    resetZoom={() => look.setZoom(100)}
  />

  {#if fingers}{@render writing()}{/if}

  {#if cast.form}
    <CharacterFormView
      {tr}
      byName={dakt}
      text={cast.form.text}
      old={cast.form.old}
      start={cast.form.start}
      done={cast.done}
      cancel={() => ((cast.form = null), backTo(view))}
    />
  {/if}

  {#if sums.form}
    <SummaryForm
      {tr}
      title={sums.form.title}
      start={sums.form.text}
      done={async (t) => (await inFile(), sums.done(t))}
      cancel={() => ((sums.form = null), backTo(view))}
    />
  {/if}


  {#if about}
    <div class="modal" role="dialog" tabindex="-1" onclick={() => (about = false)} onkeydown={() => {}}>
      <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
      <div class="sheet" onclick={(e) => e.stopPropagation()}>
        <div class="logo"><Logo height={44} /></div>
        <p>{l("Tiyatro oyunu yazmak için bir uygulama.", "An app for writing stage plays.")}</p>
        <p class="muted">{version} · GPL-3.0-or-later</p>
      </div>
    </div>
  {/if}
</div>

<style>
  .logo {
    margin: 10px 0 22px;
  }
  .lost {
    position: fixed;
    inset: 15% 20%;
    z-index: 50;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px;
    background: var(--page);
    color: inherit;
    border: 1px solid var(--claret);
  }
  .lost textarea {
    flex: 1;
    font: inherit;
  }
  .lost button {
    align-self: flex-end;
  }
  .writer {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  /* The words under the thumb (TopLine.svelte) keep their place. */
  @media (max-width: 900px) {
    .writer {
      padding-bottom: 44px;
    }
  }
  .body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr;
    /* One row the height of the window: each side scrolls on its own. */
    grid-template-rows: minmax(0, 1fr);
  }
  .body > :global(aside) {
    min-height: 0;
    overflow: hidden;
  }
  .body {
    position: relative;
  }
  .body.split {
    grid-template-columns: minmax(0, 1fr) var(--pdf-col, minmax(320px, 40%));
  }
  /* The notes, the cover and the look are the page's margin; on a
     phone they lie over its lower half. */
  .body.noted {
    --pdf-col: 320px;
  }
  /* Room for the last line's note to be read beside it. */
  .body.noted :global(.desk) {
    padding-bottom: 60vh;
  }
  @media (max-width: 900px) {
    .body.noted,
    .body.split:has(> :global(.pdf)) {
      grid-template-columns: minmax(0, 1fr);
    }
    .pdf-edge {
      display: none;
    }
    /* The PDF lies over the text: there is nothing to write in. */
    .writer:has(> .body > :global(.pdf)) > :global(.writebar) {
      display: none;
    }
  }
  .pdf-edge {
    position: absolute;
    top: 0;
    bottom: 0;
    z-index: 6;
    width: 7px;
    margin-right: -3px;
    cursor: col-resize;
    touch-action: none;
  }
  .pdf-edge:hover {
    background: var(--chrome-line);
  }
  .files {
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: var(--chrome);
    border-left: 1px solid var(--chrome-line);
  }
  .files .head {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 6px 10px;
    border-bottom: 1px solid var(--chrome-line);
  }
  .files .head button {
    border: 1px solid var(--chrome-line);
    background: var(--chrome);
    width: 28px;
    height: 24px;
    cursor: pointer;
  }
  .files .grow {
    flex: 1;
  }
  .files .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px 10px;
  }
  .left {
    position: relative;
    min-width: 0;
    min-height: 0;
    container-type: inline-size;
  }
  .left.listed > :global(.desk) {
    left: var(--list-w);
  }
  .left.railed > :global(.desk) {
    left: 18px;
  }
  /* The map of the scenes stands right of what scrolls. */
  .left.mapped > :global(.desk) {
    right: 46px;
  }
  @container (max-width: 620px) {
    .left.listed > :global(.desk),
    .left.railed > :global(.desk) {
      left: 0;
    }
    .left.mapped > :global(.desk) {
      right: 0;
    }
    .left > :global(.scene-list),
    .left > :global(.rail) {
      display: none;
    }
  }
  .left > :global(.board),
  .left > :global(.casting),
  .left > :global(.memo) {
    position: absolute;
    inset: 0;
  }
  .primary {
    background: var(--claret);
    color: var(--on-claret);
    border: 0;
    padding: 7px 16px;
    cursor: pointer;
  }
  .primary:disabled {
    opacity: 0.5;
  }
  .muted {
    color: var(--chrome-muted);
  }

  .modal {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgba(0, 0, 0, 0.35);
    display: grid;
    place-items: center;
  }
  .sheet {
    background: var(--chrome);
    padding: 20px 28px;
    min-width: 420px;
    border: 1px solid var(--chrome-fg);
  }
</style>
