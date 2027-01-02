// The page of a `.dakt` play. The text on it is the file's own: nothing
// stands in for a word. The marks of the writing itself (`##`, `*`) show
// faintly on the block the cursor is in and are out of sight elsewhere;
// parentheses and names are always there. What belongs in an empty place is
// said in grey, and is neither saved nor printed.

import "./dakt.css";
import { type ChangeSpec, EditorSelection, EditorState, type Extension, type Range, StateField } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, WidgetType, drawSelection, keymap } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { highlightSelectionMatches, search, searchKeymap } from "@codemirror/search";
import { acceptCompletion, autocompletion, startCompletion, type Completion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { Block, View } from "./api";
import { type Hooks, noteDots, noteMarks, setNumbers } from "./editor";
import { blockAt, currentView, playView, setView } from "./pageView";
import { WHO } from "./color";
import { findPanel } from "./find";
import { PAIRS, pairKeys } from "./pairs";
import { readNow } from "./reader";
import { taken } from "./shortcuts";
import { doubledName, leadLength } from "./speaker";

/// Whether a play is in the new format, by its file's name.
export const isDakt = (path: string) => /\.dakt$/i.test(path);

// ------------------------------------------------------------------ state

interface Sheet {
  view: View | null;
  /// The view is for an older text: marks move with it until a new one comes.
  stale: boolean;
  numbers: boolean;
}

const sheet = StateField.define<Sheet>({
  create: (s) => ({ view: readNow(s.doc.toString(), "page"), stale: false, numbers: true }),
  update(p, tr) {
    let next = p;
    if (tr.docChanged) {
      // Not while a word is being composed (a phone's keyboard).
      const now = tr.isUserEvent("input.type.compose") ? null : readNow(tr.newDoc.toString(), "page");
      next = { ...next, view: now ?? next.view, stale: !now };
    }
    for (const e of tr.effects) {
      if (e.is(setView)) next = { ...next, view: e.value, stale: false };
      if (e.is(setNumbers)) next = { ...next, numbers: e.value };
    }
    return next;
  },
  provide: (f) => playView.from(f, (p) => p.view),
});

export const isStale = (state: EditorState) => state.field(sheet).stale;

/// The view, when it is of the text as it stands.
function fresh(state: EditorState): View | null {
  const p = state.field(sheet);
  return p.stale ? null : p.view;
}

// ------------------------------------------------------------------ the page

class Words extends WidgetType {
  constructor(
    readonly text: string,
    readonly cls: string,
  ) {
    super();
  }
  eq(o: Words) {
    return o.text === this.text && o.cls === this.cls;
  }
  toDOM() {
    const s = document.createElement("span");
    s.className = this.cls;
    s.textContent = this.text;
    s.setAttribute("aria-hidden", "true");
    return s;
  }
  ignoreEvent() {
    return false;
  }
  /// The cursor stands before what is said in an empty place, not after it.
  coordsAt(dom: HTMLElement) {
    if (this.cls !== "cm-ghost") return null;
    const { left, top, bottom } = dom.getClientRects()[0] ?? dom.getBoundingClientRect();
    return { left, right: left, top, bottom };
  }
}

/// A name nobody in the cast has: whether it is someone new.
class NewName extends WidgetType {
  constructor(
    readonly name: string,
    readonly tr: boolean,
  ) {
    super();
  }
  eq(o: NewName) {
    return o.name === this.name && o.tr === this.tr;
  }
  toDOM(view: EditorView) {
    const s = document.createElement("span");
    s.className = "cm-new-name";
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = this.tr ? "kişilere ekle" : "add to the cast";
    b.title = "Tab";
    b.onmousedown = (e) => {
      e.preventDefault();
      addPerson(view, this.name);
    };
    s.append(this.tr ? "Kişilerde yok: " : "Not in the cast: ", b);
    return s;
  }
  ignoreEvent() {
    return true;
  }
}

let tr = true;
const l = (t: string, e: string) => (tr ? t : e);

/// An empty place and what belongs there, in the order they are filled.
interface Place {
  at: number;
  text: string;
  /// The line it stands on looks as it will with words on it.
  cls: string;
}

const SAID = new Set(["line", "direction", "stage", "middir", "prose", "asks"]);
const isBlank = (state: EditorState, b: Block) => state.sliceDoc(b.from, b.to).trim() === "";

function places(state: EditorState, v: View): Place[] {
  const out: Place[] = [];
  const { blocks } = v;
  const first = blocks[0];
  if (first && !blocks.some((b) => b.cls === "title") && isBlank(state, first)) out.push({ at: first.to, text: l("Başlık ya da proje adı", "A title, or a working name"), cls: "title" });
  // The words a heading or a field has after its marks.
  const words = (b: Block) => state.sliceDoc(Math.max(b.from, ...b.marks.filter((m) => m.cls === "sign" || m.cls === "key").map((m) => m.to)), b.to).trim();
  blocks.forEach((b, i) => {
    const next = blocks[i + 1];
    if (b.cls === "author" && !words(b)) out.push({ at: b.to, text: l("adın", "your name"), cls: "" });
    if (b.cls === "people" && !v.cast.length && next?.cls === "blank") out.push({ at: next.to, text: l("ADA — kim olduğu", "ADA — who she is"), cls: "" });
    if (b.cls === "act" && !words(b)) out.push({ at: b.to, text: l("Perdenin adı, varsa", "The act's name, if it has one"), cls: "" });
    if (b.cls === "scene" && !words(b)) out.push({ at: b.to, text: l("Yer — Zaman", "Place — Time"), cls: "" });
    if (b.cls === "scene" && next?.cls === "blank" && !blocks.some((o) => SAID.has(o.cls))) out.push({ at: next.to, text: l("(Ne görüyoruz?) ya da ADA: ne diyor", "(What do we see?) or ADA: what she says"), cls: "" });
  });
  return out;
}

function decorate(state: EditorState): DecorationSet {
  const { view: v, numbers } = state.field(sheet);
  if (!v) return Decoration.none;
  const { doc } = state;
  const out: Range<Decoration>[] = [];
  const { from: a, to: z } = state.selection.main;
  const who = new Map(v.cast.map((c, i) => [c.alias, `--who: var(--who-${i % WHO})`]));
  const empty = places(state, v);
  for (const b of v.blocks) {
    if (b.to > doc.length) break;
    // The cursor, or what is selected, is in it: its marks show.
    const open = a <= b.to && z >= b.from;
    const style = b.alias ? who.get(b.alias) : undefined;
    const place = empty.find((p) => p.at === b.to && p.cls);
    for (let pos = b.from; pos <= b.to; ) {
      const line = doc.lineAt(pos);
      const attributes: Record<string, string> = {};
      if (numbers && pos === b.from && b.number !== null) attributes["data-n"] = String(b.number);
      if (style) attributes.style = style;
      out.push(Decoration.line({ class: `cm-d-${place?.cls ?? b.cls}${open ? " cm-open" : ""}`, attributes }).range(line.from));
      pos = line.to + 1;
    }
    const count = b.marks.find((m) => m.cls === "count");
    let led = false;
    for (const m of b.marks) {
      if (m.cls === "count" || m.from >= m.to) continue;
      const lead = m.cls === "sign" && m.from === b.from && ["act", "scene", "section", "stage", "middir"].includes(b.cls);
      if (lead) {
        led = true;
        // In the margin where the names are: the words keep their place.
        if (open) out.push(Decoration.mark({ class: "cm-lead" }).range(m.from, m.to));
        else out.push(Decoration.replace({ widget: new Words(count?.label ?? "", "cm-lead cm-count") }).range(m.from, m.to));
      } else if (m.cls === "sign" && !open) out.push(Decoration.replace({}).range(m.from, m.to));
      else out.push(Decoration.mark({ class: "cm-m-" + m.cls }).range(m.from, m.to));
      if (m.cls === "name" && b.cls === "line") out.push(Decoration.mark({ class: "cm-colon" }).range(m.to - 1, m.to));
    }
    if (count && !led) out.push(Decoration.widget({ widget: new Words(count.label ?? "", "cm-lead cm-count"), side: -1 }).range(b.from));
    if (b.cls === "asks") {
      const name = b.marks.find((m) => m.cls === "asks");
      if (name && !state.readOnly) out.push(Decoration.widget({ widget: new NewName(state.sliceDoc(name.from, name.to), tr), side: 1 }).range(b.to));
    }
  }
  for (const p of empty) out.push(Decoration.widget({ widget: new Words(p.text, "cm-ghost"), side: 1 }).range(p.at));
  return Decoration.set(out, true);
}

const decorations = StateField.define<DecorationSet>({
  create: decorate,
  update(deco, t) {
    const [a, b] = [t.startState.field(sheet), t.state.field(sheet)];
    if (b.stale) return t.docChanged ? deco.map(t.changes) : deco;
    return a !== b || t.selection || t.docChanged ? decorate(t.state) : deco;
  },
  provide: (f) => EditorView.decorations.from(f),
});

// ------------------------------------------------------------------ dialogue

const upper = (s: string) => s.trim().toLocaleUpperCase("tr");

interface Speech {
  block: Block;
  /// Where what they say starts: after `ADA: `.
  words: number;
}

function speechAt(state: EditorState): Speech | null {
  const { head } = state.selection.main;
  const b = blockAt(fresh(state), head);
  if (b?.cls !== "line") return null;
  const name = b.marks.find((m) => m.cls === "name")!;
  return { block: b, words: name.to + /^ */.exec(state.sliceDoc(name.to, b.to))![0].length };
}

/// Who speaks where the cursor is.
export const speakerOf = (state: EditorState) => speechAt(state)?.block.alias ?? null;

/// Who else is in the exchange before `at`: they answer.
function other(state: EditorState, alias: string | null, at: number): string | null {
  const v = currentView(state)!;
  const before = v.blocks.filter((b) => b.to <= at);
  for (let i = before.length - 1; i >= 0 && !["scene", "act"].includes(before[i].cls); i--) {
    const { alias: a, cls } = before[i];
    if (cls === "line" && a !== alias) return a;
  }
  return v.cast.find((c) => c.alias !== alias)?.alias ?? alias;
}

function edit(view: EditorView, changes: ChangeSpec, anchor: number, userEvent = "input") {
  view.dispatch({ changes, selection: { anchor }, userEvent, scrollIntoView: true });
  return true;
}

/// Enter: at the end of what is said, the turn of the one who answers; with
/// nothing said, the end of the talk. In an empty play's places, on to the
/// next of them.
function enter(view: EditorView): boolean {
  const { state } = view;
  const { head, empty } = state.selection.main;
  const v = fresh(state);
  if (!empty || !v) return false;
  const b = blockAt(v, head);
  const line = state.doc.lineAt(head);
  const rest = state.sliceDoc(head, line.to);
  if (b && (["title", "author", "field", "act", "scene", "section"].includes(b.cls) || line.text.trim() === "")) {
    const next = rest.trim() === "" ? nextPlace(state, v, head) : null;
    if (next !== null) {
      // A line left empty on the way out of the cast goes.
      const spare = line.text.trim() === "" && line.number > 1 && line.number < state.doc.lines && state.doc.line(line.number + 1).text.trim() === "" && state.doc.line(line.number - 1).text.trim() !== "" && b.cls === "blank" && v.cast.length > 0;
      if (spare) return edit(view, { from: line.from, to: line.to + 1 }, next - (line.to + 1 - line.from));
      return edit(view, [], next, "select");
    }
  }
  const s = speechAt(state);
  if (s && head >= s.words) {
    const said = state.sliceDoc(s.words, s.block.to).trim();
    if (!said) {
      // What is right under a speech is more of it: an empty line between.
      const { from, to } = s.block;
      const under = from > 0 && state.doc.lineAt(from - 1).text.trim() !== "";
      return edit(view, { from, to, insert: under ? "\n" : "" }, from + (under ? 1 : 0), "delete");
    }
    const left = state.sliceDoc(head, s.block.to);
    if (/^[)\]"”»]*\s*$/.test(left)) {
      const insert = `\n${other(state, s.block.alias, s.block.from)}: `;
      return edit(view, { from: s.block.to, insert }, s.block.to + insert.length);
    }
    return false;
  }
  // Out of a direction of its own, over its parenthesis.
  if (b?.cls === "direction" && head > b.from && state.sliceDoc(head, b.to) === ")") return edit(view, { from: b.to, insert: "\n" }, b.to + 1);
  return false;
}

/// The next empty place after `at`, with nothing written on the way to it.
function nextPlace(state: EditorState, v: View, at: number): number | null {
  const next = places(state, v).find((p) => p.at > at);
  if (!next) return null;
  const between = v.blocks.filter((b) => b.from > at && b.from < state.doc.lineAt(next.at).from);
  const written = between.some((b) => SAID.has(b.cls) || b.cls === "person" || b.cls === "group");
  return written ? null : next.at;
}

/// Tab at the start of what is said: the next one in the cast says it. On a
/// name that is new: they are in the cast.
function turn(by: number) {
  return (view: EditorView): boolean => {
    const { state } = view;
    const b = blockAt(fresh(state), state.selection.main.head);
    if (b?.cls === "asks" && by > 0) {
      const m = b.marks.find((m) => m.cls === "asks")!;
      return addPerson(view, state.sliceDoc(m.from, m.to));
    }
    const s = speechAt(state);
    if (!s || !state.selection.main.empty || state.selection.main.head > s.words) return false;
    const { cast } = currentView(state)!;
    const i = cast.findIndex((c) => c.alias === s.block.alias);
    return speaks(view, s, cast[(i + by + cast.length) % cast.length].alias);
  };
}

function speaks(view: EditorView, s: Speech, name: string) {
  const insert = `${name}: `;
  const { head } = view.state.selection.main;
  return edit(view, { from: s.block.from, to: s.words, insert }, s.block.from + insert.length + Math.max(0, head - s.words));
}

/// The one named has the turn: this line is theirs, or a new one.
export function speakerIsNow(view: EditorView, name: string) {
  const s = speechAt(view.state);
  if (s) speaks(view, s, name);
  else {
    const line = view.state.doc.lineAt(view.state.selection.main.head);
    const free = line.text.trim() === "";
    const insert = `${free ? "" : "\n"}${name}: `;
    const from = free ? line.from : line.to;
    edit(view, { from, to: line.to, insert }, from + insert.length);
  }
  view.focus();
}

/// Words in a scene that are nobody's and on a line of their own become what
/// the button says: `before` and `after` go round them.
export function wordsInto(view: EditorView, before: string, after = ""): boolean {
  const { state } = view;
  const v = fresh(state);
  const b = blockAt(v, state.selection.main.head);
  if (!v || !b || state.readOnly || !["prose", "asks"].includes(b.cls) || state.sliceDoc(b.from, b.to).includes("\n")) return false;
  const under = v.blocks.filter((o) => o.from < b.from && ["scene", "act", "section"].includes(o.cls)).at(-1);
  if (under?.cls !== "scene") return false;
  const changes = [
    { from: b.from, insert: before },
    { from: b.to, insert: after },
  ];
  edit(view, changes, b.to + before.length);
  view.focus();
  return true;
}

/// A direction by its button: within what is said, or on its own line.
export function directionNow(view: EditorView) {
  const { state } = view;
  const s = speechAt(state);
  const line = state.doc.lineAt(state.selection.main.head);
  if (s) {
    const at = Math.max(state.selection.main.head, s.words);
    const lead = /[\s(]$/.test(state.sliceDoc(at - 1, at)) ? "" : " ";
    edit(view, { from: at, insert: `${lead}()` }, at + lead.length + 1);
  } else if (line.text.trim() === "") edit(view, { from: line.from, to: line.to, insert: "()" }, line.from + 1);
  else edit(view, { from: line.to, insert: "\n()" }, line.to + 2);
  view.focus();
}

export const headingNow = (view: EditorView, marks: string) => alone(view, marks + " ");

/// `words` on a line of their own, an empty one above it, and the cursor
/// `back` letters before their end.
function alone(view: EditorView, words: string, back = 0) {
  const { doc, selection } = view.state;
  const line = doc.lineAt(selection.main.head);
  const free = line.text.trim() === "";
  const above = line.number > 1 && doc.line(line.number - 1).text.trim() !== "";
  const insert = `${free ? (above ? "\n" : "") : "\n\n"}${words}`;
  edit(view, { from: free ? line.from : line.to, to: line.to, insert }, (free ? line.from : line.to) + insert.length - back);
  view.focus();
}

/// What the menu's buttons put in, by the old format's snippet.
export function insertNow(view: EditorView, snippet: string) {
  const name = /^[\\#]\p{L}+/u.exec(snippet)?.[0] ?? "";
  const within = (before: string, after: string) => {
    const { from, to } = view.state.selection.main;
    view.dispatch({
      changes: [
        { from, insert: before },
        { from: to, insert: after },
      ],
      selection: EditorSelection.range(from + before.length, to + before.length),
      userEvent: "input",
      scrollIntoView: true,
    });
    view.focus();
  };
  if (name === "\\dipnot") within("^[", "]");
  else if (name === "\\stagedir") alone(view, ">  <", 2);
  else if (name === "\\beat") {
    if (speechAt(view.state)) within(l("(Sus.) ", "(Beat.) "), "");
    else alone(view, l("(Sus.)", "(Beat.)"));
  } else if (name === "\\action" && speechAt(view.state)) alone(view, "()", 1);
  else if (name.startsWith("\\")) directionNow(view);
  else if (["#perde", "#act"].includes(name)) headingNow(view, "#");
  else if (["#sahne", "#scene"].includes(name)) headingNow(view, "##");
  else if (["#önsahne", "#prologue"].includes(name)) headingNow(view, l("## Önsahne:", "## Prologue:"));
  else if (name === "#önsöz" || name === "#preface") alone(view, l("# Önsöz", "# Preface"));
  else alone(view, l("# Notlar", "# Notes"));
}

/// Out of the selection, the marks that make it bold, italic or underlined.
export function plainNow(view: EditorView) {
  const { state } = view;
  const { from, to } = state.selection.main;
  const marks = (currentView(state)?.blocks ?? []).flatMap((b) => b.marks.filter((m) => m.cls === "sign" && m.from >= from - 2 && m.to <= to + 2 && /^[*_]+$/.test(state.sliceDoc(m.from, m.to))));
  if (marks.length) view.dispatch({ changes: marks.map((m) => ({ from: m.from, to: m.to })), userEvent: "input" });
  view.focus();
}

/// Someone new at the end of the cast list; a play without one gets it,
/// before what is played.
export function addPerson(view: EditorView, name: string): boolean {
  const { state } = view;
  const v = fresh(state);
  if (!v || state.readOnly) return false;
  const who = upper(name);
  if (!who || v.cast.some((c) => upper(c.name) === who)) return false;
  const list = v.blocks.filter((b) => b.cls === "people" || b.cls === "person");
  // Not a member of the last group: on a line of its own at the edge.
  const last = list.at(-1);
  let front = -1;
  for (const [i, b] of v.blocks.entries()) {
    if (["title", "author", "field"].includes(b.cls)) front = i;
    else if (b.cls !== "blank") break;
  }
  const change = last ? { from: last.to, insert: `\n${who}` } : front >= 0 ? { from: v.blocks[front].to, insert: `\n\n${l("Kişiler", "Characters")}:\n${who}` } : { from: 0, insert: `${l("Kişiler", "Characters")}:\n${who}\n\n` };
  view.dispatch({ changes: change, userEvent: "input.cast" });
  return true;
}

/// Backspace right after `ADA: `: the name goes, whole; with nothing said,
/// the line with it. After a heading's marks: they are words and no more.
function backspace(view: EditorView): boolean {
  const { state } = view;
  const { head, empty } = state.selection.main;
  if (!empty) return false;
  const s = speechAt(state);
  if (s && head === s.words) {
    const said = state.sliceDoc(s.words, s.block.to).trim();
    if (said || s.block.from === 0) return edit(view, { from: s.block.from, to: s.words }, s.block.from, "delete.backward");
    return edit(view, { from: s.block.from - 1, to: s.block.to }, s.block.from - 1, "delete.backward");
  }
  const b = blockAt(fresh(state), head);
  const lead = b && ["act", "scene"].includes(b.cls) ? b.marks.find((m) => m.cls === "sign" && m.from === b.from) : null;
  if (b && lead && head === lead.to) return edit(view, { from: b.from, to: lead.to }, b.from, "delete.backward");
  return false;
}

/// A screen's keyboard has no Tab: the name touched, with the cursor at the
/// start of what they say, is it.
const touched = EditorView.domEventHandlers({
  mousedown(e, view) {
    const name = (e.target as HTMLElement).closest?.(".cm-d-line .cm-m-name");
    if (!name || e.button !== 0 || !matchMedia("(pointer: coarse)").matches) return false;
    const b = blockAt(fresh(view.state), view.posAtDOM(name));
    const mark = b?.marks.find((m) => m.cls === "name");
    if (!b || !mark) return false;
    e.preventDefault();
    const at = Math.min(b.to, mark.to + 1);
    if (view.state.selection.main.head === at && !view.state.readOnly) return turn(1)(view);
    view.dispatch({ selection: { anchor: at } });
    view.focus();
    return true;
  },
});

const typing = EditorView.inputHandler.of((view, from, to, text) => {
  if (from !== to) return false;
  // Over the parenthesis a button closed, as over one closed while typing.
  if (text === ")" && view.state.sliceDoc(to, to + 1) === ")") {
    const before = view.state.sliceDoc(blockAt(fresh(view.state), from)?.from ?? view.state.doc.lineAt(from).from, from);
    if (before.split("(").length > before.split(")").length) return edit(view, [], from + 1, "select");
  }
  if (text !== ":") return false;
  // `ada:` is ADA, as the cast has them.
  const { state } = view;
  const line = state.doc.lineAt(from);
  if (from !== line.to) return false;
  // Enter wrote "BARAN: " already: a name typed after it is the speaker.
  const again = doubledName(line.text, currentView(state)?.cast.map((c) => c.name) ?? []);
  if (again) {
    const insert = `${again}:`;
    return edit(view, { from: line.from, to, insert }, line.from + insert.length, "input.type");
  }
  const who = currentView(state)?.cast.find((c) => upper(c.name) === upper(line.text));
  const b = blockAt(fresh(state), from);
  if (!who || (b && !["prose", "line", "blank"].includes(b.cls))) return false;
  const insert = `${who.name}:`;
  return edit(view, { from: line.from, to, insert }, line.from + insert.length, "input.type");
});

/// The selection between `mark`s, or out of them.
export function between(view: EditorView, mark: string) {
  const { state } = view;
  const { from, to } = state.selection.main;
  const n = mark.length;
  const text = state.sliceDoc(from, to);
  if (state.sliceDoc(from - n, from) === mark && state.sliceDoc(to, to + n) === mark) {
    view.dispatch({
      changes: [
        { from: from - n, to: from },
        { from: to, to: to + n },
      ],
      userEvent: "input",
    });
  } else if (text.length > 2 * n && text.startsWith(mark) && text.endsWith(mark)) {
    view.dispatch({ changes: { from, to, insert: text.slice(n, -n) }, selection: { anchor: from, head: to - 2 * n }, userEvent: "input" });
  } else {
    view.dispatch({
      changes: [
        { from, insert: mark },
        { from: to, insert: mark },
      ],
      selection: EditorSelection.range(from + n, to + n),
      userEvent: "input",
    });
  }
  view.focus();
}

// ------------------------------------------------------------------ names

/// Letters at a line's start: who they may be; a `#`: what may start.
function offers(ctx: CompletionContext): CompletionResult | null {
  const { state, pos } = ctx;
  const line = state.doc.lineAt(pos);
  const before = state.sliceDoc(line.from, pos);
  const b = blockAt(currentView(state), pos);
  if (/^#{1,2}$/.test(before) && line.to === pos) {
    const put = (label: string, detail: string, apply = label): Completion => ({ label, detail, apply });
    return {
      from: line.from,
      options: [
        put("##", l("Sahne", "Scene"), "## "),
        put("#", l("Perde", "Act"), "# "),
        put(l("## Önsahne", "## Prologue"), "", l("## Önsahne: ", "## Prologue: ")),
        put(l("# Önsöz", "# Preface"), ""),
        put(l("# Notlar", "# Notes"), l("rejisöre", "for the director")),
      ],
      filter: false,
    };
  }
  if (b && ["title", "author", "field", "people", "person", "group", "others", "act", "scene", "section"].includes(b.cls)) return null;
  if (!/^\p{L}[\p{L}\p{M}0-9 .']*$/u.test(before) && !(ctx.explicit && !before.trim())) return null;
  const typed = upper(before);
  const found = (currentView(state)?.cast ?? []).filter((c) => upper(c.name).startsWith(typed));
  if (!found.length) return null;
  // The scene's own first, the one who would answer before them.
  const next = other(state, null, line.from);
  return {
    from: line.from,
    options: found.map((c) => ({
      label: c.name,
      boost: c.alias === next ? 1 : 0,
      apply: (view: EditorView, _c: Completion, a: number, z: number) => {
        // The "NAME: " Enter wrote after the cursor is replaced, not kept.
        const after = view.state.sliceDoc(z, view.state.doc.lineAt(z).to);
        const end = z + leadLength(after, currentView(view.state)?.cast.map((n) => n.name) ?? []);
        void edit(view, { from: a, to: end, insert: `${c.name}: ` }, a + c.name.length + 2, "input.complete");
      },
    })),
    filter: false,
  };
}

/// Ctrl+K: who may speak here.
export function openNames(view: EditorView) {
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  if (line.text.trim() !== "") edit(view, { from: line.to, insert: "\n" }, line.to + 1);
  startCompletion(view);
}

// ------------------------------------------------------------------ setup

export function daktExtensions(hooks: Hooks & { tr: boolean }): Extension {
  tr = hooks.tr;
  return [
    sheet,
    decorations,
    noteMarks,
    noteDots,
    drawSelection({ cursorBlinkRate: 1100 }),
    hooks.shared ?? history(),
    search({ top: true, createPanel: findPanel }),
    highlightSelectionMatches(),
    touched,
    typing,
    PAIRS,
    autocompletion({ override: [offers], icons: false, interactionDelay: 0, tooltipClass: () => "dactile-menu" }),
    EditorView.lineWrapping,
    keymap.of([
      { key: "Mod-s", run: () => (hooks.save(), true), preventDefault: true },
      { key: "Tab", run: acceptCompletion },
      { key: "Enter", run: enter },
      { key: "Tab", run: turn(1), shift: turn(-1) },
      { key: "Backspace", run: backspace },
      ...pairKeys,
      ...[...searchKeymap.filter((b) => b.key !== "F3"), ...(hooks.shared ? [] : historyKeymap), ...defaultKeymap].filter((b) => !taken(b.key)),
      indentWithTab,
    ]),
    EditorView.updateListener.of((u) => {
      if (u.docChanged) hooks.changed(u.state);
    }),
  ];
}
