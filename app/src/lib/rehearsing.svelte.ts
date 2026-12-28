// The rehearsal played on the page: the lines that write themselves, what is
// asked for under the line it is asked for on, and the house lights.
import { Annotation, EditorState, Prec, StateEffect, StateField, Transaction, type Extension } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, type DecorationSet } from "@codemirror/view";
import { isStale, openRaw, speakerAt } from "./editor";
import { currentView } from "./pageView";
import { touch } from "./pointer";
import { LAST, OPENS, answered, asks, beat, playedIn, theirs, type Said } from "./rehearsal";

interface Asked {
  text: string;
  /// A button after the words, and what it does.
  does?: { label: string; run: () => void };
}

class Hint extends WidgetType {
  constructor(readonly asked: Asked) {
    super();
  }
  eq(o: Hint) {
    return o.asked.text === this.asked.text && o.asked.does?.label === this.asked.does?.label;
  }
  toDOM() {
    const d = document.createElement("div");
    d.className = "cm-asked";
    d.setAttribute("role", "status");
    d.contentEditable = "false";
    this.asked.text.split("*").forEach((part, i) => {
      if (!part) return;
      const k = i % 2 ? d.appendChild(document.createElement("b")) : d;
      k.append(part);
    });
    const { does } = this.asked;
    if (does) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = does.label;
      b.onclick = does.run;
      d.append(" ", b);
    }
    return d;
  }
  ignoreEvent() {
    return true;
  }
}

const setAsked = StateEffect.define<{ at: number; asked: Asked } | null>();
const asked = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(deco, tr) {
    deco = deco.map(tr.changes);
    for (const e of tr.effects)
      if (e.is(setAsked)) deco = e.value ? Decoration.set(Decoration.widget({ widget: new Hint(e.value.asked), side: -1, block: true }).range(e.value.at)) : Decoration.none;
    return deco;
  },
  provide: (f) => EditorView.decorations.from(f),
});

/// Its own writing. While it writes nobody else does.
const own = Annotation.define<true>();
const hold = StateEffect.define<boolean>();
const held = StateField.define<boolean>({
  create: () => false,
  update: (on, tr) => tr.effects.reduce((v, e) => (e.is(hold) ? e.value : v), on),
});

export const rehearsal: Extension = [
  asked,
  held,
  Prec.highest(EditorState.changeFilter.of((tr) => !tr.startState.field(held) || !!tr.annotation(own))),
];

/// The play's end, with the lines nobody has written on yet.
const REST = /(?:\s|\\(?:ad|ba|ce)(?=\s*(?:\n|$))|\\action\{\})*$/;

export class Rehearsing {
  /// The button of the writing bar that is asked for.
  button = $state("");
  private busy = false;
  private arrived = false;
  private over = false;
  private built = false;

  constructor(
    private d: {
      view: () => EditorView;
      tr: boolean;
      /// The page read again now.
      refresh: () => void;
      lights: (light: "day" | "night" | null) => void;
      build: () => void;
      /// Through with it: no more offered.
      done: () => void;
      /// To a play of their own.
      begin: () => void;
    },
  ) {}

  /// Off the page: what is still being written stops.
  stop = () => {
    this.over = true;
    clearTimeout(this.soon);
    this.d.lights(null);
  };

  /// Its PDF was made.
  printed = () => {
    this.built = true;
    this.look();
  };

  /// After each reading of the play and each move of the cursor: the next
  /// beat, once what was asked for is written and left; else what is asked.
  /// Once what is going on in the editor is done: it takes no other change
  /// meanwhile.
  look = () => {
    clearTimeout(this.soon);
    this.soon = setTimeout(this.now, 0);
  };
  private soon: ReturnType<typeof setTimeout> | undefined;
  private now = () => {
    if (this.over) return;
    const { state } = this.d.view();
    const v = currentView(state);
    if (this.busy || !v || isStale(state)) return;
    const text = state.doc.toString();
    const n = playedIn(text, this.d.tr);
    if (n < 0) {
      if (!v.blocks.some((b) => b.cls === "line")) void this.play(0);
      return;
    }
    // Come back to midway, the light is as it was left.
    if (n < LAST) this.d.lights(n < 4 ? "night" : "day");
    if (!this.arrived) {
      this.arrived = true;
      const last = this.last();
      // An empty line of their own, when nobody's is open to write on.
      const free = OPENS[n] === "" && playedIn(last.text, this.d.tr) === n;
      this.d.view().dispatch({ selection: { anchor: Math.min(last.to + (free ? 2 : 0), this.end() - 1) }, scrollIntoView: true });
      this.d.view().focus();
      return this.look();
    }
    const wrote = answered(n, v, text, this.d.tr);
    const { head } = state.selection.main;
    if (wrote && (head < wrote.from || head > wrote.to)) void this.play(n + 1);
    else this.ask(n);
  };

  /// Where the play's text ends, and the last line with anything on it.
  private end = () => this.d.view().state.doc.toString().lastIndexOf("\\end{document}");
  private last() {
    const { doc } = this.d.view().state;
    return doc.lineAt(doc.sliceString(0, this.end()).trimEnd().length);
  }

  private ask(n: number) {
    const view = this.d.view();
    const { doc, selection } = view.state;
    const l = (t: string, e: string) => (this.d.tr ? t : e);
    const line = doc.lineAt(selection.main.head);
    const end = this.end();
    const last = this.last();
    const { text, button } = asks(n, this.d.tr, touch(), { speaker: speakerAt(view.state), line: line.text });
    this.button = button;
    let what: Asked = { text };
    if (n === LAST)
      what = this.built
        ? { text: l("Oyunun kâğıtta.", "Your play is on paper."), does: { label: l("Kendi oyunuma başla", "Start my own play"), run: this.d.begin } }
        : { text, does: { label: l("oyununu kâğıtta gör", "see your play on paper"), run: this.d.build } };
    // Under the line they are on, or the last one written.
    const at = Math.min((line.from > last.to && line.to < end ? line.to : last.to) + 1, end);
    let there = false;
    view.state.field(asked).between(at, at, (_a, _b, d) => void (there = (d.spec.widget as Hint).eq(new Hint(what))));
    if (!there) view.dispatch({ effects: [setAsked.of({ at, asked: what }), EditorView.scrollIntoView(selection.main.head, { y: "nearest", yMargin: 120 })] });
  }

  private wait = (ms: number) => new Promise((r) => setTimeout(r, this.still ? 0 : ms));
  private get still() {
    return document.documentElement.dataset.animations === "off" || matchMedia("(prefers-reduced-motion: reduce)").matches;
  }

  private async play(n: number) {
    this.busy = true;
    this.arrived = true;
    this.button = "";
    const view = this.d.view();
    const at = view.state;
    const lines = beat(n, this.d.tr, theirs(currentView(at)!, at.doc.toString(), this.d.tr));
    view.dispatch({ effects: [setAsked.of(null), hold.of(true)] });
    if (n === 0) this.d.lights("night");
    if (n === 4) this.d.lights("day");
    try {
      for (const said of lines) {
        await this.wait(n === 0 && said === lines[0] ? 700 : 450);
        if (this.over) return;
        // Left in the middle of it, it goes on from there. The last words
        // but one are the first ones again.
        const again = n === LAST && said === lines[3];
        const doc = view.state.doc.toString();
        if (!again && doc.includes(said.text) && doc.includes(this.source(said))) continue;
        await this.write(said);
        if (this.over) return;
      }
      if (n === LAST) {
        this.d.lights("night");
        this.d.done();
      }
      const who = OPENS[n];
      if (who !== null) this.put(who ? `\\${who} ` : "", who ? "\n" : "\n\n", 0);
      this.d.refresh();
      await this.fresh();
    } finally {
      this.busy = false;
      if (!this.over) {
        view.dispatch({ effects: hold.of(false) });
        view.focus();
        this.look();
      }
    }
  }

  private source = (s: Said) => (s.who ? `\\${s.who} ${s.text}` : `\\action{${s.text}}`);

  /// `block` at the play's end, in the place of what is empty there; the
  /// cursor `back` from its end. Where it begins.
  private put(block: string, gap: string, back: number): number {
    const view = this.d.view();
    const text = view.state.doc.toString();
    const end = text.lastIndexOf("\\end{document}");
    const from = REST.exec(text.slice(0, end))!.index;
    const insert = gap + block;
    this.dispatch({ from, to: end, insert: insert + "\n\n\n" }, from + insert.length - back, true);
    return from + gap.length;
  }

  private dispatch(changes: { from: number; to?: number; insert: string }, head: number, block = false) {
    this.d.view().dispatch({
      changes,
      selection: { anchor: head },
      effects: [...(block ? [openRaw.of(null)] : []), EditorView.scrollIntoView(head, { y: "nearest", yMargin: 180 })],
      annotations: [own.of(true), Transaction.addToHistory.of(false)],
    });
  }

  /// A line, letter by letter, with a breath after each sentence.
  private async write(said: Said) {
    const view = this.d.view();
    const text = view.state.doc.toString();
    const before = text.slice(0, text.lastIndexOf("\\end{document}")).replace(REST, "");
    const gap = said.who && /(?:^|\n)\\(?:ad|ba|ce) [^\n]*$/.test(before) ? "\n" : "\n\n";
    // At once where it holds TeX of theirs, or where nothing moves.
    if (this.still || said.text.includes("\\")) {
      this.put(this.source(said), gap, said.who ? 0 : 1);
      this.d.refresh();
      return this.fresh();
    }
    this.put(said.who ? `\\${said.who} ` : "\\action{}", gap, said.who ? 0 : 1);
    this.d.refresh();
    await this.fresh();
    for (const c of said.text) {
      if (this.over) return;
      const { head } = view.state.selection.main;
      this.dispatch({ from: head, insert: c }, head + 1);
      await this.wait(/[.?!]/.test(c) ? 170 : 26);
    }
    if (!said.who) await this.wait(500);
  }

  /// Until the page is read as it stands.
  private async fresh() {
    for (let i = 0; i < 200 && !this.over && isStale(this.d.view().state); i++) await new Promise((r) => setTimeout(r, 25));
  }
}
