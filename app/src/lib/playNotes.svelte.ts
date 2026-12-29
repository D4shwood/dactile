// The play's notes as the writer keeps them: the cards, their marks on the
// page, and what the notes panel does with them.
import { EditorView } from "@codemirror/view";
import { api, type Made, type Merged, type NoteCard, type NoteRef } from "./api";
import { pickNote, setNoteDots, setNotes } from "./editor";
import type { Desk } from "./desk";

export class PlayNotes {
  cards = $state<NoteCard[]>([]);
  picked = $state<number | null>(null);
  authors = $state<string[]>([]);
  draft = $state<string | null>(null);
  pasting = $state<string | null>(null);
  /// Who writes the notes: on a site, the person signed in.
  me = $state("");
  /// Notes come from the others since the panel was last open.
  fresh = $state(0);

  constructor(
    private d: Desk,
    /// A change to the play's shape (the cast's way).
    private call: (f: () => Promise<Made | null>) => Promise<void>,
    me: string,
  ) {
    this.me = me;
  }

  private l(t: string, e: string) {
    return this.d.tr ? t : e;
  }

  private text() {
    return this.d.view.state.doc.toString();
  }

  refresh = async () => {
    this.cards = await api.notes(this.text());
    this.show();
  };

  /// The notes' places underlined while the panel is open.
  show = () => {
    const on = this.d.side === "notes";
    const marks = on
      ? this.cards
          .filter((c) => c.from !== null && c.to !== null && !c.archived && c.state !== "hidden")
          .map((c) => ({ from: c.from!, to: c.to!, i: c.i, done: c.state === "done" }))
      : [];
    // The margin's dots stay, panel or no panel.
    const dots = this.cards
      .filter((c) => c.from !== null && !c.archived && c.state !== "hidden")
      .map((c) => ({ at: c.from!, i: c.i, title: `${c.author || "—"}: ${c.text.slice(0, 80)}`, done: c.state === "done" }));
    this.d.view.dispatch({ effects: [setNotes.of(marks), setNoteDots.of(dots), pickNote.of(on ? this.picked : null)] });
  };

  open = async (on = this.d.side !== "notes") => {
    this.d.side = on ? "notes" : "";
    this.d.keepCursor();
    if (on) {
      this.fresh = 0;
      this.authors = await api.noteAuthors();
      await this.refresh();
    } else this.show();
  };

  /// A note on the selection, or on the word at the cursor.
  here = async () => {
    const st = this.d.view.state;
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
    this.draft = quote ? `“${quote}” ` : "";
    this.unpick();
    if (this.d.side !== "notes") await this.open(true);
  };

  pick = (i: number) => {
    const view = this.d.view;
    this.picked = i;
    const c = this.cards.find((n) => n.i === i);
    view.dispatch({ effects: pickNote.of(i) });
    if (c?.from != null) {
      view.dispatch({
        selection: { anchor: c.from, head: c.to ?? c.from },
        // On a phone the notes cover the lower half.
        effects: EditorView.scrollIntoView(c.from, innerWidth > 900 ? { y: "center" } : { y: "start", yMargin: 80 }),
      });
    }
  };

  /// A click on a note's text on the page, with the panel open: its card.
  marked = (i: number) => {
    this.picked = i;
    this.d.view.dispatch({ effects: pickNote.of(i) });
  };

  /// The note whose words are at `pos`: of two, the one that says less of
  /// the text.
  at = (pos: number | null) => {
    const here = this.cards.filter((c) => pos !== null && c.from !== null && c.to !== null && c.from <= pos && pos <= c.to && !c.archived && c.state === "open");
    return here.sort((a, b) => a.to! - a.from! - (b.to! - b.from!))[0]?.i ?? null;
  };

  unpick = () => {
    this.picked = null;
    this.d.view.dispatch({ effects: pickNote.of(null) });
  };

  /// The card `i` as the commands find it.
  private ref = (i: number): NoteRef => ({ i, id: this.cards.find((n) => n.i === i)?.id ?? "" });

  set = async (i: number, state: string) => {
    this.cards = await api.noteSet(this.text(), this.ref(i), state).catch((e) => (this.d.say(String(e), true), api.notes(this.text())));
    if (state === "delete") this.picked = null;
    this.show();
  };

  setMany = async (ids: string[], state: string) => {
    this.cards = await api.noteSetMany(this.text(), ids, state).catch((e) => (this.d.say(String(e), true), api.notes(this.text())));
    this.unpick();
    this.show();
  };

  add = async (author: string, body: string) => {
    try {
      this.cards = await api.noteAdd(this.text(), this.d.view.state.selection.main.head, author, body);
      this.draft = null;
      this.picked = this.cards[this.cards.length - 1]?.i ?? null;
      this.authors = await api.noteAuthors();
      this.show();
    } catch (e) {
      this.d.say(String(e), true);
    }
  };

  reply = async (i: number, author: string, text: string) => {
    this.cards = await api.noteReply(this.text(), this.ref(i), author, text).catch((e) => (this.d.say(String(e), true), api.notes(this.text())));
  };

  fix = async (i: number) => {
    try {
      const changes = await api.noteFix(this.text(), this.ref(i));
      // One step: one Ctrl+Z puts the words back.
      this.d.view.dispatch({ changes: changes.map((c) => ({ from: c.from, to: c.to, insert: c.insert })), userEvent: "input" });
      this.d.say(this.l("Düzeltildi; not yapıldı sayıldı. Ctrl+Z geri alır.", "Fixed; the note is done. Ctrl+Z undoes it."));
      await this.refresh();
    } catch (e) {
      this.d.say(String(e), true);
      await this.refresh();
    }
  };

  fixMany = async (which: number[]) => {
    await this.call(() => api.noteFixMany(this.text(), which.map(this.ref)));
    await this.refresh();
  };

  /// "3 yeni not, 2 cevap eklendi; 5 not zaten vardı."
  private said(m: Merged) {
    const l = (t: string, e: string) => this.l(t, e);
    if (!m.added && !m.replies && !m.same) return l("Numaralı madde bulunamadı (“139: …”).", "No numbered items found (“139: …”).");
    const came = [
      m.added && l(`${m.added} yeni not`, `${m.added} new notes`),
      m.replies && l(`${m.replies} cevap`, `${m.replies} replies`),
    ].filter(Boolean);
    const said = came.length ? came.join(", ") + l(" eklendi", " added") : l("Yeni bir şey yok", "Nothing new");
    return m.same ? said + l(`; ${m.same} not zaten vardı.`, `; ${m.same} were there already.`) : said + ".";
  }

  /// Notes pasted or read from a file, put in with the ones there.
  paste = async (text: string, author: string) => {
    try {
      const m = await api.notesPaste(text, author);
      this.pasting = null;
      this.d.say(this.said(m), !m.added && !m.replies && !m.same);
      this.authors = await api.noteAuthors();
      await this.refresh();
    } catch (e) {
      this.d.say(String(e), true);
    }
  };

  /// The clipboard's notes, to look at before they go in.
  fromClipboard = async () => {
    if (this.d.side !== "notes") await this.open(true);
    this.pasting = await navigator.clipboard.readText().catch(() => "");
  };

  fromFile = async () => {
    const t = await api.pickText();
    if (t === null) return;
    if (this.d.side !== "notes") await this.open(true);
    this.pasting = t;
  };

  /// Someone in the room added a note.
  came = async (by: string) => {
    this.cards = await api.notes(this.text());
    this.show();
    if (this.d.side !== "notes") {
      this.fresh++;
      this.d.say(this.l(`${by || "Biri"} not düştü.`, `${by || "Someone"} added a note.`));
    }
  };
}
