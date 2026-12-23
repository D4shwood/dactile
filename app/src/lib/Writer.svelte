<script lang="ts">
  import { ask } from "./asking.svelte";
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { Annotation, Compartment, EditorState, type Extension } from "@codemirror/state";
  import { EditorView, keymap } from "@codemirror/view";
  import * as Y from "yjs";
  import { yCollab, ySyncAnnotation, yUndoManagerKeymap } from "y-codemirror.next";
  import { Live, type Link, type RoomInfo } from "./live";
  import { redo, selectAll, undo } from "@codemirror/commands";
  import { openSearchPanel } from "@codemirror/search";
  import { beforeClose, type Head, api, type BuildResult, type Card, type CastEntry, type CharacterForm, type Files, type Look, type Made, type Memo, type Summary, type NoteCard, type NoteRef, type Merged, type Opened, type Settings } from "./api";
  import { focus, setCards, setDim, setFocus } from "./focus";
  import { blockAt, currentView, extensions, insertSnippet, typeBackslash, coverClicked, openCover, pickNote, setNoteDots, setCoverLook, wrapSelection, unwrapSelection, setNotes, setNumbers, setSource, setView } from "./editor";
  import type { Act } from "./ribbon";
  import { closeMenu, nextWord, recheck, showMenu, spelling } from "./spelling";
  import { completion, openMenu } from "./completion";
  import { kept } from "./session";
  import { caretAt, mouse } from "./mouse";
  import HeadingForm from "./HeadingForm.svelte";
  import CoverPanel from "./CoverPanel.svelte";
  import { findLang } from "./find";
  import Cast from "./Cast.svelte";
  import Casting from "./Casting.svelte";
  import Memorize from "./Memorize.svelte";
  import SummaryForm from "./SummaryForm.svelte";
  import { setSummaries, summaries } from "./summaries";
  import CharacterFormView from "./CharacterForm.svelte";
  import Ribbon from "./Ribbon.svelte";
  import { PRESETS } from "./color";
  import { drag as dragPointer } from "./pointer";
  import Keys from "./Keys.svelte";
  import Guide from "./Guide.svelte";
  import SceneList from "./SceneList.svelte";
  import Pdf from "./Pdf.svelte";
  import Board from "./Board.svelte";
  import Notes from "./Notes.svelte";
  import FileList from "./FileList.svelte";
  import LookForm from "./LookForm.svelte";
  import { applyLook, installedFonts, pickLook } from "./look";
  import Temporary from "./Temporary.svelte";
  import Page from "./Page.svelte";
  import Backstage from "./Backstage.svelte";
  import StatusBar from "./StatusBar.svelte";

  let {
    opened,
    settings,
    tr,
    close,
  }: { opened: Opened; settings: Settings; tr: boolean; close: (next?: string) => void } = $props();

  /// What the theme key cycles through: the ready themes.
  const THEMES = PRESETS.map(([name]) => name);

  let host = $state<HTMLDivElement>();
  let view: EditorView;
  let ribbon: Ribbon | undefined = $state();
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
  let folded = $state(first.ribbon_folded);
  let ribbonHeight = $state(first.ribbon_height || 0);
  let slim = $state(first.toolbar === "slim");
  let pdfWidth = $state(first.pdf_width || 0);
  /// While the PDF's edge is dragged.
  let pdfDrag = $state(0);
  const pdfShown = $derived(pdfDrag || pdfWidth);
  let coverLast = $state(first.cover_last ?? {});
  /// The cover's details and looks, as the play has them, drawn on the page;
  /// while the panel changes them, as it has them.
  let coverInfo = $state<import("./api").CoverForm | null>(null);
  /// The part picked in the cover panel.
  let coverPart = $state<string | null>(null);
  /// The cover's text the details were read from.
  let coverRead = "";
  /// The panel's changes, not yet in the play.
  let coverTimer: ReturnType<typeof setTimeout> | undefined;
  let coverWriting: Promise<void> | null = null;
  async function openCoverPanel(part: string | null) {
    board = false;
    coverPart = part ?? coverPart ?? "coverstyle/title";
    // Clicked before the play's details were read: read them first.
    coverInfo ??= await api.coverRead(view.state.doc.toString());
    side = "cover";
  }
  coverClicked.run = (part) => void openCoverPanel(part);
  findLang.tr = untrack(() => tr);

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

  /// The cover as drawn on the page: the details, and the part picked.
  function showCover() {
    view?.dispatch({
      effects: setCoverLook.of(coverInfo ? { form: $state.snapshot(coverInfo), picked: side === "cover" ? coverPart : null, tr } : null),
    });
  }
  $effect(() => {
    void [side, coverPart];
    untrack(showCover);
  });
  /// The play's cover changed (or the play came): its details again, unless
  /// the panel's own are on their way into it.
  async function readCover(doc: import("@codemirror/state").Text, to: number) {
    const text = doc.sliceString(0, to);
    if (text === coverRead || coverTimer || coverWriting) return;
    const f = await api.coverRead(doc.toString());
    if (view.state.doc !== doc) return;
    coverRead = text;
    if (JSON.stringify(f) === JSON.stringify($state.snapshot(coverInfo))) return;
    coverInfo = f;
    showCover();
  }
  /// The panel changed something: on the page now, in the play in a moment.
  function coverChanged() {
    showCover();
    if (locked) return;
    clearTimeout(coverTimer);
    coverTimer = setTimeout(() => void writeCover(), 600);
  }
  async function writeCover() {
    clearTimeout(coverTimer);
    coverTimer = undefined;
    if (!coverInfo || locked) return;
    const f = $state.snapshot(coverInfo);
    const kept = Object.fromEntries(
      ["editedby", "copyrightnotice", "address", "email", "telephone"]
        .map((k) => [k, (f.fields[k] ?? "").trim()])
        .filter(([, v]) => v),
    );
    if (Object.keys(kept).length && JSON.stringify({ ...coverLast, ...kept }) !== JSON.stringify(coverLast)) {
      coverLast = { ...coverLast, ...kept };
      api.set("cover_last", coverLast);
    }
    // The cursor stays where it was: the writing goes on in the panel.
    coverWriting = castCall(async () => {
      const m = await api.coverWrite(view.state.doc.toString(), f);
      // Quietly: it is written as it is typed.
      return m && { ...m, cursor: null, message: "" };
    });
    await coverWriting;
    coverWriting = null;
  }
  /// What the panel changed goes in before anything else happens to the play.
  async function coverSettled() {
    if (coverTimer) await writeCover();
    else if (coverWriting) await coverWriting;
  }
  $effect(() => {
    if (side !== "cover") untrack(() => void coverSettled());
  });
  let zoom = $state(Math.min(300, Math.max(50, first.page_zoom || 100)));
  let theme = $state(first.theme || "paper");
  /// The rest of the look; the page's zoom and theme have keys of their own.
  let look = $state(pickLook(first));
  let playFont = $state("");
  let playSize = $state("");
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
  /// What stands beside the page.
  let side = $state<"" | "pdf" | "notes" | "cast" | "files" | "look" | "guide" | "cover">("");
  let pdf: Pdf | undefined = $state();
  let notesPanel: ReturnType<typeof Notes> | undefined = $state();
  let files = $state<Files | null>(null);
  /// The temporary folder's warning, put away for this play.
  let tempSeen = $state(false);
  let castRows = $state<CastEntry[]>([]);
  let castOthers = $state("");
  let sums = $state<Summary[]>([]);
  /// Alt+E: the scene being summed up.
  let summaryForm = $state<{ at: number; title: string; text: string } | null>(null);
  let byLines = $state(false);
  /// A character's form: who (null for a new one), and where its first
  /// line goes when it came from the menu.
  let characterForm = $state<{ old: string | null; start: CharacterForm; at: number | null; text: string } | null>(null);
  /// The page as a sheet on a desk (F7), or the text across the window.
  let sheet = $state(true);
  let noteCards = $state<NoteCard[]>([]);
  let picked = $state<number | null>(null);
  let authors = $state<string[]>([]);
  let draft = $state<string | null>(null);
  let pasting = $state<string | null>(null);
  /// Who writes the notes: on a site, the person signed in.
  let me = $state(untrack(() => opened.who) || first.author);
  /// Notes come from the others since the panel was last open.
  let notesNew = $state(0);
  let building = $state(false);
  let built = $state<BuildResult | null>(null);
  let board = $state(false);
  /// F4 and F8.
  let focused = $state(false);
  /// F9.
  let casting = $state(false);
  let memo = $state<Memo | null>(null);
  let dimmed = $state(false);
  let cards = $state<Card[]>([]);
  /// The list stands beside the page now (open, or folded to its strip).
  const listed = $derived(heads.length > 0 && !board && !casting && !memo);
  let backstage = $state(false);
  let page = $state("info");
  let message = $state<{ text: string; warn: boolean } | null>(null);
  let help = $state<"" | "keys" | "about">("");
  /// A new scene's or act's form, from the menu: where it goes.
  let headingForm = $state<{ act: boolean; at: number; places: string[]; times: string[] } | null>(null);
  let where = $state("");

  const l = (t: string, e: string) => (tr ? t : e);

  /// Why the play is read only: a reader of its project, or someone else
  /// writes it.
  function held() {
    if (opened.live) {
      if (link !== "live") return link === "offline" ? l("Bağlantı koptu; yeniden bağlanıyor…", "Cut off; connecting again…") : l("Bağlanıyor…", "Connecting…");
      if (room?.gone) return l("Oyun silinmiş.", "The play was deleted.");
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
        const v = await api.view(doc.toString());
        // Typed on meanwhile: the next one is on its way.
        sceneAlign = v.scene_align;
        playSize = v.play_font_size;
        heads = v.heads;
        if (playFont !== v.play_font) {
          playFont = v.play_font;
          applyLook(shownLook());
          requestAnimationFrame(() => view.requestMeasure());
        }
        if (view.state.doc === doc) view.dispatch({ effects: setView.of(v) });
        if (view.state.doc === doc) void readCover(doc, v.cover?.to ?? 0);
        if ((board || sceneList) && view.state.doc === doc) cards = await api.board(doc.toString());
        if (focused && view.state.doc === doc) await refocus();
        if (side === "notes" && view.state.doc === doc) await refreshNotes();
        if (side === "cast" && view.state.doc === doc) await refreshCast();
        if (view.state.doc === doc) await refreshSummaries();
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
    let act = "";
    let scene = "";
    for (const b of v.blocks) {
      if (b.from > head) break;
      const label = b.marks[0]?.label?.split("\n")[0] ?? "";
      if (b.cls === "act") (act = label), (scene = "");
      if (b.cls === "scene") scene = label;
    }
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

  async function save(force = false): Promise<boolean> {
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
        return true;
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

  async function build() {
    if (building) return;
    if (!(await save()) && !locked) return;
    side = "pdf";
    showNotes();
    keepCursor();
    building = true;
    try {
      built = await api.build();
      if (built.kind === "failed") say(l("PDF çıkmadı.", "No PDF."), true);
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
    if (!quiet) view.focus();
  }

  /// The place of a line in the PDF, shown there.
  async function showInPdf(pos = view.state.selection.main.head) {
    if (built?.kind !== "built") return say(l("Önce F5 ile derle.", "Build with F5 first."));
    const line = view.state.doc.lineAt(pos);
    if (side !== "pdf") {
      side = "pdf";
      showNotes();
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

  /// The ribbon's button: the role of the line the cursor is on.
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
    view.focus();
  }

  // ------------------------------------------------------------ summaries

  async function refreshSummaries() {
    const doc = view.state.doc;
    const s = await api.summaries(doc.toString()).catch(() => [] as Summary[]);
    if (view.state.doc !== doc) return;
    sums = s;
    view.dispatch({ effects: setSummaries.of(s) });
  }

  /// Alt+E: the summary of the cursor's scene.
  async function summaryHere() {
    if (locked) return;
    try {
      summaryForm = await api.summaryHere(view.state.doc.toString(), view.state.selection.main.head);
    } catch (e) {
      say(String(e));
    }
  }

  async function summaryDone(text: string) {
    const f = summaryForm!;
    summaryForm = null;
    try {
      const c = await api.summarySet(view.state.doc.toString(), f.at, text);
      // The heading's id (%@k3), when it had none: hidden on the page.
      if (c) view.dispatch({ changes: { from: c.from, to: c.to, insert: c.insert }, userEvent: "input.summary" });
      await refreshSummaries();
      say(text.trim() ? l("Özet kaydedildi (PDF'e girmez).", "Summary kept (never printed).") : l("Özet silindi.", "Summary removed."));
    } catch (e) {
      say(String(e), true);
    }
    view.focus();
  }

  // ------------------------------------------------------------ the cast

  async function refreshCast() {
    const text = view.state.doc.toString();
    [castRows, castOthers] = await Promise.all([api.cast(text, byLines), api.castOthers(text)]);
  }

  async function openCast(on = side !== "cast") {
    side = on ? "cast" : "";
    showNotes();
    keepCursor();
    if (on) await refreshCast();
  }

  $effect(() => {
    byLines;
    if (untrack(() => side) === "cast") void refreshCast();
  });

  /// A change from the cast panel or form: one undo step.
  function applyMade(m: Made) {
    const c = m.change;
    view.dispatch({
      changes: { from: c.from, to: c.to, insert: c.insert },
      selection: m.cursor !== null ? { anchor: m.cursor } : undefined,
      effects: m.cursor !== null ? EditorView.scrollIntoView(m.cursor, { y: "center" }) : [],
      userEvent: "input.cast",
    });
    if (m.message) say(m.message);
    if (side === "cast") void refreshCast();
  }

  async function castCall(f: () => Promise<Made | null>) {
    const before = view.state.doc;
    if (!(await alone())) return;
    try {
      const m = await f();
      if (m && view.state.doc !== before) say(l("Oyun bu arada değişti; yeniden dene.", "The play changed meanwhile; try again."), true);
      else if (m) applyMade(m);
    } catch (e) {
      say(String(e), true);
    } finally {
      live?.done();
    }
  }

  /// Written live, together: a change to the play's shape (scenes moved,
  /// a character renamed) is made with the others waiting a moment, or
  /// their typing meanwhile lands in the wrong place.
  async function alone() {
    if (!live || (await live.alone())) return true;
    say(l("Şu an başkası sahneleri düzenliyor; birazdan yeniden dene.", "Someone else is rearranging scenes; try again in a moment."), true);
    return false;
  }

  function newCharacter(at: number | null = null) {
    if (locked) return;
    characterForm = {
      old: null,
      at,
      text: view.state.doc.toString(),
      start: { name: "", alias: "", full: "", desc: "", star: false, in_table: true, hidden: false },
    };
  }

  function editCharacter(r: CastEntry) {
    if (locked) return;
    characterForm = {
      old: r.alias,
      at: null,
      text: view.state.doc.toString(),
      start: {
        name: r.name,
        alias: r.alias,
        full: r.full,
        desc: r.desc,
        star: r.star,
        in_table: r.kind === "cast" || r.kind === "member",
        hidden: r.kind === "hidden",
      },
    };
  }

  /// The form's answer: null when done, else why not.
  async function characterDone(f: CharacterForm): Promise<string | null> {
    const cf = characterForm!;
    const text = view.state.doc.toString();
    try {
      const m = cf.old === null ? await api.characterAdd(text, f, cf.at) : await api.characterEdit(text, cf.old, f);
      characterForm = null;
      applyMade(m);
      view.focus();
      return null;
    } catch (e) {
      return String(e);
    }
  }

  /// A character's first line, picked.
  function firstLine(alias: string) {
    const b = currentView(view.state)?.blocks.find((b) => b.cls === "line" && b.alias === alias);
    if (!b) return say(l(`\${alias} henüz konuşmuyor.`, `\${alias} hasn't spoken yet.`));
    view.dispatch({ selection: { anchor: b.to }, effects: EditorView.scrollIntoView(b.from, { y: "center" }) });
    view.focus();
  }

  // ------------------------------------------------------------ notes

  async function refreshNotes() {
    noteCards = await api.notes(view.state.doc.toString());
    showNotes();
  }

  /// The notes' places underlined while the panel is open.
  function showNotes() {
    const on = side === "notes";
    const marks = on
      ? noteCards
          .filter((c) => c.from !== null && c.to !== null && !c.archived && c.state !== "hidden")
          .map((c) => ({ from: c.from!, to: c.to!, i: c.i, done: c.state === "done" }))
      : [];
    // The margin's dots stay, panel or no panel.
    const dots = noteCards
      .filter((c) => c.from !== null && !c.archived && c.state !== "hidden")
      .map((c) => ({ at: c.from!, i: c.i, title: `${c.author || "—"}: ${c.text.slice(0, 80)}`, done: c.state === "done" }));
    view.dispatch({ effects: [setNotes.of(marks), setNoteDots.of(dots), pickNote.of(on ? picked : null)] });
  }

  async function openNotes(on = side !== "notes") {
    side = on ? "notes" : "";
    keepCursor();
    if (on) {
      notesNew = 0;
      authors = await api.noteAuthors();
      await refreshNotes();
    } else showNotes();
  }

  /// A note on the selection, or on the word at the cursor.
  async function noteHere() {
    const st = view.state;
    const sel = st.selection.main;
    let quote = "";
    if (!sel.empty) {
      const t = st.sliceDoc(sel.from, sel.to).trim();
      if (!t.includes("\n") && t.length <= 120) quote = t;
    } else {
      const line = st.doc.lineAt(sel.head);
      const at = sel.head - line.from;
      const word = /[\p{L}\p{N}'’]/u;
      let a = at;
      let b = at;
      while (a > 0 && word.test(line.text[a - 1])) a--;
      while (b < line.text.length && word.test(line.text[b])) b++;
      if (b > a && line.text[a - 1] !== "\\") quote = line.text.slice(a, b);
    }
    draft = quote ? `“${quote}” ` : "";
    if (side !== "notes") await openNotes(true);
  }

  function pickCard(i: number) {
    picked = i;
    const c = noteCards.find((n) => n.i === i);
    view.dispatch({ effects: pickNote.of(i) });
    if (c?.from != null) {
      view.dispatch({
        selection: { anchor: c.from, head: c.to ?? c.from },
        effects: EditorView.scrollIntoView(c.from, { y: "center" }),
      });
    }
  }

  /// The card `i` as the commands find it.
  const noteRef = (i: number): NoteRef => ({ i, id: noteCards.find((n) => n.i === i)?.id ?? "" });

  async function noteSet(i: number, state: string) {
    noteCards = await api.noteSet(view.state.doc.toString(), noteRef(i), state).catch((e) => (say(String(e), true), api.notes(view.state.doc.toString())));
    if (state === "delete") picked = null;
    showNotes();
  }

  async function noteAdd(author: string, body: string) {
    try {
      noteCards = await api.noteAdd(view.state.doc.toString(), view.state.selection.main.head, author, body);
      draft = null;
      picked = noteCards[noteCards.length - 1]?.i ?? null;
      authors = await api.noteAuthors();
      showNotes();
    } catch (e) {
      say(String(e), true);
    }
  }

  async function noteReply(i: number, author: string, text: string) {
    noteCards = await api.noteReply(view.state.doc.toString(), noteRef(i), author, text).catch((e) => (say(String(e), true), api.notes(view.state.doc.toString())));
  }

  async function noteFix(i: number) {
    try {
      const changes = await api.noteFix(view.state.doc.toString(), noteRef(i));
      // One step: one Ctrl+Z puts the words back.
      view.dispatch({ changes: changes.map((c) => ({ from: c.from, to: c.to, insert: c.insert })), userEvent: "input" });
      say(l("Düzeltildi; not yapıldı sayıldı. Ctrl+Z geri alır.", "Fixed; the note is done. Ctrl+Z undoes it."));
      await refreshNotes();
    } catch (e) {
      say(String(e), true);
      await refreshNotes();
    }
  }

  async function noteFixMany(which: number[]) {
    await castCall(() => api.noteFixMany(view.state.doc.toString(), which.map(noteRef)));
    await refreshNotes();
  }

  /// "3 yeni not, 2 cevap eklendi; 5 not zaten vardı."
  function mergedSaid(m: Merged) {
    if (!m.added && !m.replies && !m.same) return l("Numaralı madde bulunamadı (“139: …”).", "No numbered items found (“139: …”).");
    const came = [
      m.added && l(`${m.added} yeni not`, `${m.added} new notes`),
      m.replies && l(`${m.replies} cevap`, `${m.replies} replies`),
    ].filter(Boolean);
    const said = came.length ? came.join(", ") + l(" eklendi", " added") : l("Yeni bir şey yok", "Nothing new");
    return m.same ? said + l(`; ${m.same} not zaten vardı.`, `; ${m.same} were there already.`) : said + ".";
  }

  async function notesPaste(text: string, author: string) {
    try {
      const m = await api.notesPaste(text, author);
      pasting = null;
      say(mergedSaid(m), !m.added && !m.replies && !m.same);
      authors = await api.noteAuthors();
      await refreshNotes();
    } catch (e) {
      say(String(e), true);
    }
  }

  async function pasteNotes() {
    if (side !== "notes") await openNotes(true);
    pasting = await navigator.clipboard.readText().catch(() => "");
  }

  async function notesFromFile() {
    const t = await api.pickText();
    if (t === null) return;
    if (side !== "notes") await openNotes(true);
    pasting = t;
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
  }

  async function move(card: number, to: number) {
    if (!(await alone())) return;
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

  function setZoom(z: number) {
    zoom = Math.round(Math.min(300, Math.max(50, z)) / 10) * 10;
    api.set("page_zoom", zoom);
    requestAnimationFrame(() => view.requestMeasure());
  }

  /// The play's own font, when it has one, wins on the page.
  const shownLook = () => ({ ...look, page_font: playFont || look.page_font, theme, page_zoom: zoom });

  function setPlayFont(f: string) {
    if (locked) return;
    void castCall(() => api.playFontWrite(view.state.doc.toString(), f));
  }

  /// A heading of the list beside the page: its top comes to the window's.
  function goHead(at: number) {
    view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: "start", yMargin: 60 }) });
    view.focus();
  }

  function setPlaySize(s: string) {
    if (locked) return;
    void castCall(() => api.playFontSizeWrite(view.state.doc.toString(), s));
  }

  function setTheme(t: string) {
    theme = t;
    applyLook(shownLook());
    api.set("theme", t);
  }

  function setLook<K extends keyof Look>(key: K, value: Look[K]) {
    if (key === "theme") setTheme(value as string);
    else if (key === "page_zoom") setZoom(value as number);
    else {
      look[key] = value;
      applyLook(shownLook());
      api.set(key, value).catch((e) => say(String(e), true));
      requestAnimationFrame(() => view.requestMeasure());
    }
  }

  // ------------------------------------------------------------ actions

  async function clip(what: "copy" | "cut" | "paste") {
    view.focus();
    if (what === "paste") {
      try {
        const text = await navigator.clipboard.readText();
        view.dispatch(view.state.replaceSelection(text));
      } catch {
        document.execCommand("paste");
      }
    } else document.execCommand(what);
  }

  function key(id: string) {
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
        selectAll(view);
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
        if (!locked) openMenu(view, typeBackslash);
        break;
      case "commands":
        ribbon?.focusSearch();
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
        api
          .docxExport(opened.path, view.state.doc.toString())
          .then(async (p) => {
            say(l(`Word belgesi yazıldı: ${p}`, `Word document written: ${p}`));
            await api.launch(p);
          })
          .catch((e) => say(String(e), true));
        break;
      case "scene-align":
        if (!locked) void castCall(() => api.sceneAlignNext(view.state.doc.toString()));
        break;
      case "pdf-show":
        void showInPdf();
        break;
      case "pdf-panel":
        side = side === "pdf" ? "" : "pdf";
        // The notes' underlines go with their panel.
        showNotes();
        keepCursor();
        break;
      case "notes":
        openNotes();
        break;
      case "files":
      case "look":
        side = side === id ? "" : id;
        showNotes();
        keepCursor();
        break;
      case "cast":
        openCast();
        break;
      case "summary":
        summaryHere();
        break;
      case "focus":
        focused = !focused;
        if (focused) void refocus();
        else view.dispatch({ effects: setFocus.of(false) });
        say(focused ? l("Sahne odağı: yalnız bu sahne.", "Scene focus: this scene only.") : l("Sahne odağı kapalı.", "Scene focus off."));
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
          void castCall(() => (id === "split" ? api.sceneSplit(text, at) : api.sceneJoin(text, at)));
        }
        break;
      case "new-character":
        newCharacter();
        break;
      case "note-here":
        noteHere();
        break;
      case "notes-paste":
        pasteNotes();
        break;
      case "notes-file":
        notesFromFile();
        break;
      case "notes-pdf":
        say(l("Notlu PDF hazırlanıyor…", "Making the PDF with notes…"));
        api
          .notesPdf(view.state.doc.toString())
          .then(async (p) => {
            say(l(`Notlu PDF yazıldı: ${p}`, `PDF with notes written: ${p}`));
            await api.launch(p);
          })
          .catch((e) => say(String(e), true));
        break;
      case "notes-docx":
        api
          .notesDocx(view.state.doc.toString())
          .then(async (p) => {
            say(l(`Notlu Word belgesi yazıldı: ${p}`, `Word document with notes written: ${p}`));
            await api.launch(p);
          })
          .catch((e) => say(String(e), true));
        break;
      case "zoom-in":
        setZoom(zoom + 10);
        break;
      case "zoom-out":
        setZoom(zoom - 10);
        break;
      case "zoom-reset":
        setZoom(100);
        break;
      case "typewriter":
        typewriter = !typewriter;
        say(typewriter ? l("Daktilo: imleç ortada kalır.", "Typewriter: the cursor stays in the middle.") : l("Daktilo kapalı.", "Typewriter off."));
        break;
      case "theme":
        setTheme(THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length]);
        break;
      case "fold":
        folded = !folded;
        api.set("ribbon_folded", folded);
        break;
      case "toolbar":
        slim = !slim;
        api.set("toolbar", slim ? "slim" : "ribbon");
        requestAnimationFrame(() => view.requestMeasure());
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
        if (!casting) view.focus();
        break;
      case "cover":
        if (side === "cover") side = "";
        else void openCoverPanel(null);
        break;
      case "cover-look":
        void openCoverPanel(coverPart?.startsWith("caststyle/") ? coverPart : "caststyle/names");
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
        wrapSelection(view, "\\textbf{", "}");
        break;
      case "italic":
        wrapSelection(view, "\\textit{", "}");
        break;
      case "underline":
        wrapSelection(view, "\\underline{", "}");
        break;
      case "smallcaps":
        wrapSelection(view, "\\textsc{", "}");
        break;
      case "superscript":
        wrapSelection(view, "\\textsuperscript{", "}");
        break;
      case "plain-text":
        unwrapSelection(view);
        break;
      case "keys":
        help = "keys";
        break;
      case "about":
        help = "about";
        break;
      case "info":
        openBackstage("info");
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
          if (side === "cast") void openCast(false);
          else if (side === "notes") void openNotes(false);
          else if (side) side = "";
          else leave();
        }
        break;
    }
    if (!["commands", "casting", "memorize", "find", "spelling", "search", "summary", "note-here", "notes-paste", "notes-file"].includes(id)) view.focus();
  }

  /// Closes what is open over the play, the topmost; false if nothing was.
  function closeTop(): boolean {
    if (help) return (help = ""), true;
    if (backstage) return (backstage = false), true;
    if (board) return (board = false), true;
    if (memo) return (memo = null), casting || view.focus(), true;
    if (casting) return (casting = false), view.focus(), true;
    if (draft !== null || pasting !== null) return (draft = null), (pasting = null), true;
    return false;
  }

  function run(a: Act) {
    if (a.do === "key") key(a.id);
    else if (a.do === "insert") {
      board = false;
      insertSnippet(view, a.snippet, a.block);
    }
  }

  function openBackstage(p = "info") {
    backstage = true;
    page = p;
  }

  /// What is still unsaved gets saved; false if it couldn't be and the
  /// writer would rather stay.
  async function settled(): Promise<boolean> {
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
    if (document.hidden && dirty && !locked && !live) void save();
  }

  /// Back to the start, or on to the play `next`.
  async function leave(next?: string) {
    await coverSettled();
    if (!(await settled())) return;
    await api.close();
    close(next);
  }

  function onkey(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const keys: Record<string, string> = {
      F1: mod ? "fold" : "keys",
      F2: "source",
      F3: "typewriter",
      F4: "focus",
      F5: "build",
      F6: "theme",
      F7: "page",
      F8: "dim",
      F9: "casting",
      F12: "pdf-panel",
    };
    let id = keys[e.key];
    if (mod && !e.altKey) {
      if (e.key === "=" || e.key === "+") id = "zoom-in";
      if (e.key === "-") id = "zoom-out";
      if (e.key === "0") id = "zoom-reset";
      if (e.key === "g") id = "board";
      if (e.key === "p") id = "commands";
      if (e.key === "w") id = "close";
      if (e.key === "n") id = "notes";
      if (e.key === "k") id = "search";
      if (e.key === "o") id = "cast";
      if (e.key === "'") id = "pdf-show";
      if (e.key === "N" && e.shiftKey) {
        e.preventDefault();
        notesPanel?.focusList();
        return;
      }
      if (e.key === "b") id = "bold";
      if (e.key === "i") id = "italic";
      if (e.key === "u") id = "underline";
    }
    if (e.altKey && !mod && /^[iıİI]$/.test(e.key)) id = "cover";
    if (e.altKey && !mod && (e.key === "p" || e.key === "P")) id = "cover-source";
    if (e.altKey && !mod && (e.key === "n" || e.key === "N")) id = "note-here";
    if (e.altKey && !mod && (e.key === "s" || e.key === "S")) id = "spelling";
    if (e.altKey && !mod && (e.key === "e" || e.key === "E")) id = "summary";
    if (e.altKey && !mod && (e.key === "b" || e.key === "B")) id = "split";
    if (e.altKey && !mod && (e.key === "j" || e.key === "J")) id = "join";
    if (e.key === "Escape" && closeTop()) return;
    if (id) {
      e.preventDefault();
      key(id);
    }
  }

  /// A click on the page: a note's dot opens the notes at it; with the notes
  /// open, a note's text picks its card.
  async function pageClick(e: MouseEvent) {
    const dot = (e.target as HTMLElement).closest("[data-note-dot]") as HTMLElement | null;
    if (dot) {
      if (side !== "notes") await openNotes(true);
      pickCard(Number(dot.dataset.noteDot));
      return;
    }
    const n = (e.target as HTMLElement).closest("[data-note]") as HTMLElement | null;
    if (n && side === "notes") picked = Number(n.dataset.note);
    if (n && side === "notes") view.dispatch({ effects: pickNote.of(picked) });
  }

  function onwheel(e: WheelEvent) {
    if (!e.ctrlKey) return;
    // Ctrl+wheel: the page grows, the window and the ribbon don't.
    e.preventDefault();
    setZoom(zoom + (e.deltaY < 0 ? 10 : -10));
  }

  /// A suggestion that is a form: a new scene or act (characters: soon).
  async function openForm(kind: "scene" | "act" | "character", at: number) {
    if (kind === "character") return newCharacter(at);
    const f = await api.fields(view.state.doc.toString());
    headingForm = { act: kind === "act", at, ...f };
  }

  async function writeHeading(a: string, b: string) {
    const f = headingForm!;
    headingForm = null;
    const c = await api.heading(view.state.doc.toString(), f.at, f.act, a, b);
    view.dispatch({
      changes: { from: c.from, to: c.to, insert: c.insert },
      selection: { anchor: c.at },
      scrollIntoView: true,
      userEvent: "input.complete",
    });
    view.focus();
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
      notes: async (by) => {
        noteCards = await api.notes(view.state.doc.toString());
        showNotes();
        if (side !== "notes") {
          notesNew++;
          say(l(`${by || "Biri"} not düştü.`, `${by || "Someone"} added a note.`));
        }
      },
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

  onMount(() => {
    applyLook(shownLook());
    void loadFiles();
    view = new EditorView({
      parent: host!,
      state: EditorState.create({
        doc: opened.live ? opened.text : (kept.get(opened) ?? opened.text),
        extensions: [
          extensions({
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
          completion({
            tr: () => tr,
            form: (kind, at) => void openForm(kind, at),
          }),
          summaries,
          focus,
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
            if (u.selectionSet) {
              locate();
              if (view?.hasFocus) {
                const head = u.state.selection.main.head;
                const line = u.state.doc.lineAt(head);
                pdf?.cursorMoved(line.number, head - line.from);
              }
              if (typewriter) {
                const head = u.state.selection.main.head;
                requestAnimationFrame(() =>
                  view.dispatch({ effects: EditorView.scrollIntoView(head, { y: "center" }) }),
                );
              }
            }
          }),
        ],
      }),
    });
    if (!numbers) view.dispatch({ effects: setNumbers.of(false) });
    // The notes' dots in the margin, from the start (a live play's once
    // the room's text is in).
    const dots = () => refreshNotes().catch(() => {});
    if (opened.live) void joinRoom().then(dots);
    else void dots();
    window.addEventListener("beforeunload", unsentWarning);
    refresh(true);
    void getVersion().then((v) => (version = v));
    // The window closed within the few seconds before the save of its own.
    void beforeClose(settled).then((off) => (unclose = off));
    document.addEventListener("visibilitychange", saveHidden);
    // For trying the app out from a script (DACTILE_DEV_EVAL).
    if (import.meta.env.DEV) (window as any).__dactile = { view, key, run, move, openBoard, build, setZoom };
    // To the first line of dialogue, past the cover.
    api.view(opened.text).then((v) => {
      const first = v.blocks.find((b) => b.cls === "line" || b.cls === "scene");
      if (first) view.dispatch({ selection: { anchor: first.to }, scrollIntoView: true });
      view.focus();
    });
  });

  onDestroy(() => {
    unclose?.();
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

<div class="writer">
  <Ribbon
    font={playFont}
    fonts={installedFonts(playFont)}
    setFont={setPlayFont}
    size={playSize}
    setSize={setPlaySize}
    bind:this={ribbon}
    {tr}
    {folded}
    {slim}
    {dirty}
    counts={{ notes: notesNew }}
    title={`${opened.name}${locked ? l(" (salt okunur)", " (read only)") : ""} — Dactile`}
    {run}
    file={() => openBackstage("info")}
    height={ribbonHeight}
    resized={(h) => {
      ribbonHeight = h;
      api.set("ribbon_height", h);
      requestAnimationFrame(() => view.requestMeasure());
    }}
  />

  {#if files?.temporary && !tempSeen}
    <Temporary
      {tr}
      shown={files.folder.shown}
      label={l("Nerede?", "Where is it?")}
      act={() => side === "files" || key("files")}
      dismiss={() => (tempSeen = true)}
    />
  {/if}

  <main class={["body", { split: side !== "" }]} style={side === "pdf" && pdfShown ? `--pdf-col:${pdfShown}px` : ""}>
    <div class={["left", { listed: listed && sceneList, railed: listed && !sceneList }]} style:--list-w="{sceneListWidth || 220}px">
      {#if listed}
        <SceneList
          {tr}
          {heads}
          {cards}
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
      <Page
        bind:host
        gone={!!(board || casting || memo)}
        plain={!sheet}
        {source}
        {numbers}
        {typewriter}
        {sceneAlign}
        {zoom}
        {onwheel}
        onclick={pageClick}
      />
      {#if board}
        <Board {tr} {cards} {move} open={at} close={() => (board = false)} summaries={Object.fromEntries(sums.map((s) => [s.at, s.text]))} />
      {:else if memo}
        <Memorize {tr} {memo} close={() => ((memo = null), casting || view.focus())} />
      {:else if casting}
        <Casting
          {tr}
          text={() => view.state.doc.toString()}
          readOnly={locked}
          go={at}
          memorize={(alias) => openMemo(alias)}
          {say}
          close={() => ((casting = false), view.focus())}
        />
      {/if}
    </div>
    {#if side === "pdf"}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="pdf-edge"
        style={`right:${pdfShown ? pdfShown + "px" : "max(320px, 40%)"}`}
        title={l("Sürükle; çift tık: varsayılan", "Drag; double click: its own width")}
        onpointerdown={dragPdf}
        ondblclick={() => {
          pdfWidth = 0;
          api.set("pdf_width", 0);
          requestAnimationFrame(() => view.requestMeasure());
        }}
      ></div>
      <Pdf bind:this={pdf} {tr} result={built} {building} close={() => ((side = ""), view.focus())} {goto} {say} />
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
      <Guide {tr} close={() => (side = "")} />
    {:else if side === "look"}
      <aside class="files">
        <div class="head">
          <strong>{l("Görünüş ayarları", "Appearance")}</strong>
          <span class="grow"></span>
          <button title={l("Kapat", "Close")} onclick={() => key("look")}>✕</button>
        </div>
        <div class="list"><LookForm {tr} look={{ ...look, theme, page_zoom: zoom }} set={setLook} /></div>
      </aside>
    {:else if side === "cast"}
      <Cast
        {tr}
        rows={castRows}
        others={castOthers}
        setOthers={(w) => castCall(() => api.castOthersSet(view.state.doc.toString(), w))}
        bind:byLines
        add={() => newCharacter()}
        edit={editCharacter}
        remove={(a) => castCall(() => api.characterRemove(view.state.doc.toString(), a))}
        merge={(a, b) => castCall(() => api.characterMerge(view.state.doc.toString(), a, b))}
        shift={(a, up) => castCall(() => api.characterShift(view.state.doc.toString(), a, up))}
        find={firstLine}
        close={() => openCast(false)}
      />
    {:else if side === "cover" && coverInfo}
      <CoverPanel
        {tr}
        bind:form={coverInfo}
        bind:part={coverPart}
        last={coverLast}
        readOnly={locked}
        changed={coverChanged}
        pdf={() => void coverSettled().then(() => key("build"))}
        source={() => ((side = ""), openCover(view))}
        close={() => ((side = ""), view.focus())}
      />
    {:else if side === "notes"}
      <Notes
        {tr}
        cards={noteCards}
        {picked}
        {authors}
        bind:draft
        bind:pasting
        bind:me
        signedIn={!!opened.who}
        reader={opened.reader}
        pick={pickCard}
        set={noteSet}
        add={noteAdd}
        reply={noteReply}
        fix={noteFix}
        fixMany={noteFixMany}
        back={() => view.focus()}
        bind:this={notesPanel}
        paste={notesPaste}
        fromFile={notesFromFile}
        close={() => openNotes(false)}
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
    {zoom}
    {theme}
    takePen={() => live?.takePen()}
    dropPen={() => live?.dropPen()}
    again={() => close(opened.path)}
    resetZoom={() => setZoom(100)}
  />

  {#if backstage}
    <Backstage {tr} {opened} bind:page text={() => view.state.doc.toString()} {say} recheck={() => recheck(view)} {key} close={() => (backstage = false)} />
  {/if}

  {#if characterForm}
    <CharacterFormView
      {tr}
      text={characterForm.text}
      old={characterForm.old}
      start={characterForm.start}
      done={characterDone}
      cancel={() => ((characterForm = null), view.focus())}
    />
  {/if}

  {#if summaryForm}
    <SummaryForm
      {tr}
      title={summaryForm.title}
      start={summaryForm.text}
      done={summaryDone}
      cancel={() => ((summaryForm = null), view.focus())}
    />
  {/if}


  {#if headingForm}
    <HeadingForm
      {tr}
      act={headingForm.act}
      places={headingForm.places}
      times={headingForm.times}
      done={writeHeading}
      cancel={() => ((headingForm = null), view.focus())}
    />
  {/if}

  {#if help}
    <div class="modal" role="dialog" tabindex="-1" onclick={() => (help = "")} onkeydown={() => {}}>
      <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
      <div class={["sheet", { wide: help === "keys" }]} onclick={(e) => e.stopPropagation()}>
        {#if help === "keys"}
          <h2>{l("Tuşlar", "Keys")}</h2>
          <Keys {tr} close={() => (help = "")} />
        {:else}
          <h2>Dactile</h2>
          <p>{l("Tiyatro oyunu yazmak için masaüstü uygulaması. Terminal sürümü: Dactile Light.", "A desktop app for writing stage plays. The terminal one: Dactile Light.")}</p>
          <p class="muted">{version} · GPL-3.0-or-later</p>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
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
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.3);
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
    border-radius: 4px;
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
  @container (max-width: 620px) {
    .left.listed > :global(.desk),
    .left.railed > :global(.desk) {
      left: 0;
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
    border-radius: 4px;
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
    border-radius: 8px;
    padding: 20px 28px;
    min-width: 420px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
  }
  .sheet.wide {
    max-width: min(760px, 94vw);
  }
  .sheet h2 {
    margin-top: 0;
    color: var(--accent-ink);
  }
</style>
