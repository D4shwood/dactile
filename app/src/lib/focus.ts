// F4 and F8, as in the terminal app. Scene focus: the other scenes fold to
// one line each (a click opens one), and the cursor's scene stays. Dim:
// all but the block the cursor is in goes faint.
//
// In the new look the other scenes are gone altogether, not folded: what
// can't be seen can't be reached by the cursor or deleted by accident, and
// what goes to another scene (the search, the list, an undo) opens it.

import { EditorSelection, EditorState, Prec, StateEffect, StateField, Transaction, type ChangeSet, type Range } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, keymap, type DecorationSet } from "@codemirror/view";
import type { Card } from "./api";
import { blockAt, currentView } from "./editor";

interface Focus {
  on: boolean;
  /// The others are hidden, not folded.
  only: boolean;
  dim: boolean;
  tr: boolean;
  cards: Card[];
  /// The scene folds, kept to rebuild only when the cursor changes scene.
  scene: number;
  deco: DecorationSet;
  here: DecorationSet;
}

export const setFocus = StateEffect.define<boolean>();
export const setDim = StateEffect.define<boolean>();
/// The board's cards, for where the scenes are.
export const setCards = StateEffect.define<{ cards: Card[]; tr: boolean; only: boolean }>();

class Folded extends WidgetType {
  constructor(
    readonly text: string,
    readonly at: number,
  ) {
    super();
  }
  eq(o: Folded) {
    return o.text === this.text && o.at === this.at;
  }
  toDOM(view: EditorView) {
    const d = document.createElement("div");
    d.className = "cm-folded";
    d.textContent = this.text;
    d.onmousedown = (e) => {
      e.preventDefault();
      view.dispatch({ selection: { anchor: this.at }, scrollIntoView: true });
      view.focus();
    };
    return d;
  }
  ignoreEvent() {
    return true;
  }
}

/// Each scene's range, from its heading to its last line.
function scenes(state: EditorState, cards: Card[]) {
  const len = state.doc.length;
  return cards
    .filter((c) => !c.act && c.end <= len)
    .map((c) => ({ from: c.at, to: c.end, card: c }));
}

/// What shows at one time: a scene with the blank lines after it, and its
/// act's heading when it is the act's first. What comes before the first
/// scene (the cover, a preface) is one too, without a card.
export interface Unit {
  from: number;
  to: number;
  card: Card | null;
}

function units(state: EditorState, cards: Card[]): Unit[] {
  const len = state.doc.length;
  const out: Unit[] = [];
  let from = 0;
  let card: Card | null = null;
  // An act's heading waits for the scene after it.
  let act = false;
  for (const c of cards) {
    if (c.at > len) break;
    const at = state.doc.lineAt(c.at).from;
    if (!act && at > from) out.push({ from, to: at - 1, card });
    if (!act) from = at;
    act = c.act;
    card = c;
  }
  out.push({ from, to: len, card });
  return out;
}

const unitAt = (list: Unit[], at: number) => list.findIndex((u) => at >= u.from && at <= u.to);

/// The unit on show, while one is.
function shownUnit(state: EditorState): Unit | null {
  const f = state.field(focus, false);
  if (!f?.on || !f.only) return null;
  const list = units(state, f.cards);
  return list[unitAt(list, state.selection.main.head)] ?? null;
}

/// The scenes before and after the one on show.
export function neighbours(state: EditorState): { prev: Unit | null; next: Unit | null } | null {
  const f = state.field(focus, false);
  if (!f?.on || !f.only) return null;
  const list = units(state, f.cards);
  const i = unitAt(list, state.selection.main.head);
  return { prev: list[i - 1] ?? null, next: list[i + 1] ?? null };
}

function hideRest(state: EditorState, cards: Card[]): { deco: DecorationSet; scene: number } {
  const list = units(state, cards);
  const scene = unitAt(list, state.selection.main.head);
  const u = list[scene];
  const out: Range<Decoration>[] = [];
  const gone = Decoration.replace({ block: true });
  if (u && u.from > 0) out.push(gone.range(0, u.from - 1));
  if (u && u.to < state.doc.length) out.push(gone.range(u.to + 1, state.doc.length));
  return { deco: Decoration.set(out), scene };
}

const moved = (cards: Card[], ch: ChangeSet) => cards.map((c) => ({ ...c, at: ch.mapPos(c.at, -1), end: ch.mapPos(c.end, 1) }));

/// What is typed, pasted or deleted by hand, against what the app itself
/// changes elsewhere (a scene's id, a character's line in the preamble).
const BY_HAND = ["input", "input.type", "input.type.compose", "input.paste", "input.drop"];

const keepIn = EditorState.transactionFilter.of((tr) => {
  const event = tr.annotation(Transaction.userEvent) ?? "";
  const picks = tr.isUserEvent("select") && !tr.isUserEvent("select.search");
  const edits = tr.docChanged && (tr.isUserEvent("delete") || BY_HAND.includes(event));
  const u = picks || edits ? shownUnit(tr.startState) : null;
  if (!u) return tr;
  if (edits) {
    let out = false;
    tr.changes.iterChanges((from, to) => (out ||= to > from && (from < u.from || to > u.to)));
    return out ? [] : tr;
  }
  if (tr.docChanged || !tr.selection) return tr;
  const within = (n: number) => Math.min(u.to, Math.max(u.from, n));
  const { ranges, mainIndex } = tr.selection;
  if (ranges.every((r) => r.from >= u.from && r.to <= u.to)) return tr;
  return [tr, { selection: EditorSelection.create(ranges.map((r) => EditorSelection.range(within(r.anchor), within(r.head))), mainIndex), sequential: true }];
});

/// Ctrl+A with one scene on show: that scene, whatever is hidden left out.
export function selectShown(view: EditorView): boolean {
  const u = shownUnit(view.state);
  if (!u) return false;
  view.dispatch({ selection: { anchor: u.from, head: u.to }, userEvent: "select" });
  return true;
}

function fold(state: EditorState, f: Focus): { deco: DecorationSet; scene: number } {
  if (!f.on) return { deco: Decoration.none, scene: -1 };
  if (f.only) return hideRest(state, f.cards);
  const list = scenes(state, f.cards);
  const head = state.selection.main.head;
  const scene = list.findIndex((s) => head >= s.from && head <= s.to);
  const out: Range<Decoration>[] = [];
  list.forEach((s, i) => {
    if (i === scene || s.from >= s.to) return;
    const from = state.doc.lineAt(s.from).from;
    const to = state.doc.lineAt(s.to).to;
    const text = `▸ ${s.card.label}${s.card.title ? " — " + s.card.title : ""} · ${s.card.lines} ${f.tr ? "replik" : "lines"}`;
    out.push(Decoration.replace({ widget: new Folded(text, s.from), block: true }).range(from, to));
  });
  return { deco: Decoration.set(out, true), scene };
}

const hereLine = Decoration.line({ class: "cm-here" });

function here(state: EditorState, f: Focus): DecorationSet {
  if (!f.dim) return Decoration.none;
  const head = state.selection.main.head;
  const b = blockAt(currentView(state), head);
  const from = state.doc.lineAt(b ? Math.min(b.from, state.doc.length) : head).number;
  const to = state.doc.lineAt(b ? Math.min(b.to, state.doc.length) : head).number;
  const out: Range<Decoration>[] = [];
  for (let n = from; n <= to; n++) out.push(hereLine.range(state.doc.line(n).from));
  return Decoration.set(out);
}

const marker = Decoration.mark({ class: "cm-marker" });

/// The new look's highlighter: over what is said on the cursor's line, not
/// over the speaker's name, and not while something is selected.
export const markLine = StateField.define<DecorationSet>({
  create: (state) => marked(state),
  update: (deco, tr) => (tr.docChanged || tr.selection || currentView(tr.state) !== currentView(tr.startState) ? marked(tr.state) : deco),
  provide: (f) => EditorView.decorations.from(f),
});

function marked(state: EditorState): DecorationSet {
  const at = state.selection.main;
  if (!at.empty) return Decoration.none;
  const line = state.doc.lineAt(at.head);
  const cls = blockAt(currentView(state), at.head)?.cls;
  if (cls !== "line" && cls !== "direction") return Decoration.none;
  const from = line.from + (/^\s*\\[\p{L}]+\s*/u.exec(line.text)?.[0].length ?? 0);
  return from < line.to ? Decoration.set(marker.range(from, line.to)) : Decoration.none;
}

export const focus = StateField.define<Focus>({
  create: () => ({ on: false, only: false, dim: false, tr: true, cards: [], scene: -1, deco: Decoration.none, here: Decoration.none }),
  update(f, tr) {
    let next = f;
    // The cards follow the text until new ones come: the edges of the scene
    // on show are where they are now.
    if (f.on && f.only && tr.docChanged) next = { ...f, cards: moved(f.cards, tr.changes) };
    let refold = false;
    for (const e of tr.effects) {
      if (e.is(setFocus)) (next = { ...next, on: e.value }), (refold = true);
      if (e.is(setCards)) (next = { ...next, ...e.value }), (refold = true);
      if (e.is(setDim)) next = { ...next, dim: e.value };
    }
    if (!refold && tr.docChanged) next = { ...next, deco: next.deco.map(tr.changes) };
    if (next.on && !refold && (tr.selection || (next.only && tr.docChanged))) {
      // The cursor went to another scene: it opens, this one folds.
      const s = fold(tr.state, next);
      if (s.scene !== next.scene) refold = true;
    }
    if (refold) next = { ...next, ...fold(tr.state, next) };
    if (next.dim || f.dim) next = { ...next, here: here(tr.state, next) };
    return next;
  },
  provide: (f) => [
    keepIn,
    Prec.high(keymap.of([{ key: "Mod-a", run: selectShown }])),
    // Over the page's own: the cover starts where what is hidden does, and
    // of two that start together the first one stands.
    Prec.highest(EditorView.decorations.from(f, (v) => v.deco)),
    EditorView.decorations.from(f, (v) => v.here),
    EditorView.atomicRanges.of((v) => v.state.field(f).deco),
    EditorView.editorAttributes.from(f, (v) => ({ class: v.dim ? "cm-dimmed" : "" })),
  ],
});
