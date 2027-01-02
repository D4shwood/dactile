// The rehearsal played on the page: the lines that write themselves, what is
// asked for under the line it is asked for on, and the house lights.
import { Annotation, EditorState, Prec, StateEffect, StateField, Transaction, type Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { isStale, speakerOf } from "./dakt";
import { currentView } from "./pageView";
import { touch } from "./pointer";
import { type Asked, type Guide, ask, hints, unask } from "./hint";
import { INSTEAD, LAST, OPENS, answered, asks, beat, playedIn, strayed, theirs, type Said } from "./rehearsal";

/// Its own writing. While it writes nobody else does.
const own = Annotation.define<true>();
const hold = StateEffect.define<boolean>();
const held = StateField.define<boolean>({
  create: () => false,
  update: (on, tr) => tr.effects.reduce((v, e) => (e.is(hold) ? e.value : v), on),
});

export const rehearsal: Extension = [
  hints,
  held,
  Prec.highest(EditorState.changeFilter.of((tr) => !tr.startState.field(held) || !!tr.annotation(own))),
];

/// The play's end, with the lines nobody has written on yet.
const REST = /(?:\s|(?<=^|\n)(?:(?:ADA|BARAN|CEM):|\(\))[ \t]*(?=\n|$))*$/;

/// How long nothing is written before they are told to go on, and before it
/// is offered to be written for them.
const [PAUSE, LONG] = [3_000, 15_000];

export class Rehearsing implements Guide {
  /// The button of the writing bar that is asked for.
  button = $state("");
  private busy = false;
  private arrived = false;
  private over = false;
  private built = false;
  /// The text last looked at, and how long it has stood: 0, 1 after PAUSE, 2
  /// after LONG.
  private seen = "";
  private stood = 0;
  private clock: ReturnType<typeof setTimeout> | undefined;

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
    clearTimeout(this.clock);
    this.d.lights(null);
  };

  /// Enough of it: the words go, what is written stays.
  quit = () => {
    this.stop();
    this.button = "";
    this.d.view().dispatch({ effects: [unask, hold.of(false)] });
    this.d.done();
  };

  /// The next beat, with what was asked for written for them if it isn't.
  private instead = async () => {
    const view = this.d.view();
    const { state } = view;
    const text = state.doc.toString();
    const n = playedIn(text, this.d.tr);
    if (this.busy || this.over || n < 0 || n >= LAST) return;
    if (!answered(n, currentView(state)!, text, this.d.tr)) {
      const words = INSTEAD[n][this.d.tr ? 0 : 1];
      this.put(words, /^(BARAN|CEM):/.test(words) ? "\n" : "\n\n", 0);
      this.d.refresh();
      await this.fresh();
    }
    if (!this.busy && !this.over) void this.play(n + 1);
  };

  /// Out of the parenthesis, on to the words.
  private past = () => {
    const view = this.d.view();
    const { head } = view.state.selection.main;
    const line = view.state.doc.lineAt(head);
    const at = line.text.indexOf(")", head - line.from);
    if (at < 0) return;
    const to = line.from + at + 1;
    const space = line.text[at + 1] === " ";
    view.dispatch({ changes: space ? [] : { from: to, insert: " " }, selection: { anchor: to + 1 }, userEvent: "input" });
    view.focus();
  };

  private waits(text: string) {
    if (text === this.seen) return;
    this.seen = text;
    this.stood = 0;
    clearTimeout(this.clock);
    const on = (stood: number, next: () => void) => () => {
      this.stood = stood;
      next();
      this.look();
    };
    this.clock = setTimeout(on(1, () => (this.clock = setTimeout(on(2, () => {}), LONG - PAUSE))), PAUSE);
  }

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
      this.d.view().dispatch({ selection: { anchor: Math.min(last.to + (free ? 2 : 0), this.end()) }, scrollIntoView: true });
      this.d.view().focus();
      return this.look();
    }
    this.waits(text);
    const wrote = answered(n, v, text, this.d.tr);
    const { head } = state.selection.main;
    if (wrote && (head < wrote.from || head > wrote.to)) void this.play(n + 1);
    else this.ask(n, !!wrote);
  };

  /// Where the play's text ends, and the last line with anything on it.
  private end = () => this.d.view().state.doc.length;
  private last() {
    const { doc } = this.d.view().state;
    return doc.lineAt(doc.toString().trimEnd().length);
  }

  /// `wrote`: it is written, and the cursor still on it.
  private ask(n: number, wrote: boolean) {
    const view = this.d.view();
    const { doc, selection } = view.state;
    const { head } = selection.main;
    const l = (t: string, e: string) => (this.d.tr ? t : e);
    const line = doc.lineAt(head);
    const end = this.end();
    const last = this.last();
    const stray = strayed(n, currentView(view.state)!, doc.toString(), this.d.tr);
    const before = doc.sliceString(line.from, head);
    const now = {
      speaker: speakerOf(view.state),
      line: line.text,
      inside: before.split("(").length > before.split(")").length,
      stray: stray?.kind ?? null,
      here: !!stray && head >= stray.block.from && head <= stray.block.to,
    };
    const { text, button } = asks(n, this.d.tr, touch(), now);
    this.button = button;
    let what: Asked = { text, does: [] };
    if (n === LAST)
      what = this.built
        ? { text: l("Oyunun kâğıtta.", "Your play is on paper."), does: [{ label: l("Kendi oyunuma başla", "Start my own play"), run: this.d.begin }] }
        : { text, does: [{ label: l("oyununu kâğıtta gör", "see your play on paper"), run: this.d.build }] };
    else if (n === 4 && now.inside && /\(.*\p{L}/u.test(line.text)) what.does.push({ label: l("Şimdi sözünü yaz", "Now his words"), run: this.past });
    else if (wrote && this.stood && !(n === 4 && /^BARAN:\s*\([^()]*\)\s*$/.test(line.text))) what = { text: l("Güzel. Şimdi *Enter*'a bas ya da", "Good. Now press *Enter*, or"), does: [{ label: l("devam et", "go on"), run: () => void this.instead() }] };
    else if (!wrote && (this.stood > 1 || (stray?.many ?? 0) > 1)) what.does.push({ label: l("Benim yerime yap", "Do it for me"), run: () => void this.instead() });
    // Under the line they are on, or the last one written.
    ask(view, Math.min((line.from > last.to && line.to < end ? line.to : last.to) + 1, end), what);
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
    view.dispatch({ effects: [unask, hold.of(true)] });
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
      if (who !== null) this.put(who ? `${who}: ` : "", who ? "\n" : "\n\n", 0);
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

  private source = (s: Said) => (s.who ? `${s.who}: ${s.text}` : `(${s.text})`);

  /// `block` at the play's end, in the place of what is empty there; the
  /// cursor `back` from its end. Where it begins.
  private put(block: string, gap: string, back: number): number {
    const view = this.d.view();
    const text = view.state.doc.toString();
    const from = REST.exec(text)!.index;
    const insert = gap + block;
    this.dispatch({ from, to: text.length, insert: insert + "\n" }, from + insert.length - back);
    return from + gap.length;
  }

  private dispatch(changes: { from: number; to?: number; insert: string }, head: number) {
    this.d.view().dispatch({
      changes,
      selection: { anchor: head },
      effects: EditorView.scrollIntoView(head, { y: "nearest", yMargin: 180 }),
      annotations: [own.of(true), Transaction.addToHistory.of(false)],
    });
  }

  /// A line, letter by letter, with a breath after each sentence.
  private async write(said: Said) {
    const view = this.d.view();
    const text = view.state.doc.toString();
    const before = text.replace(REST, "");
    const gap = said.who && /(?:^|\n)(?:ADA|BARAN|CEM): [^\n]*$/.test(before) ? "\n" : "\n\n";
    // At once where it holds marks of theirs, or where nothing moves.
    if (this.still || /[\\*_^\n]/.test(said.text)) {
      this.put(this.source(said), gap, said.who ? 0 : 1);
      this.d.refresh();
      return this.fresh();
    }
    this.put(said.who ? `${said.who}: ` : "()", gap, said.who ? 0 : 1);
    this.d.refresh();
    await this.fresh();
    for (const c of said.text) {
      if (this.over) return;
      const { head } = view.state.selection.main;
      this.dispatch({ from: head, insert: c }, head + 1);
      await this.wait(/[.?!]/.test(c) ? 130 : 20);
    }
    if (!said.who) await this.wait(500);
  }

  /// Until the page is read as it stands.
  private async fresh() {
    for (let i = 0; i < 200 && !this.over && isStale(this.d.view().state); i++) await new Promise((r) => setTimeout(r, 25));
  }
}
