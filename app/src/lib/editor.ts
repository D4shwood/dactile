// The page: CodeMirror over the play's own text. The Rust side says how each
// block reads (view.rs); here that becomes decorations. A chip covers a
// macro (`\se` shows as SELİN) and the cursor steps over it as one piece.
// A block opens as its source when its chip is clicked, when backspace
// reaches a chip, or when a backslash is typed; it closes again once the
// cursor leaves it. Typed characters are escaped as the terminal app does
// (core/src/buffer.rs), so a % prints as a %.

import { speechAt, type Speech } from "./speech";
import { touch } from "./pointer";
import { readNow } from "./reader";
import { closing, codeIn, headingOf, inMacro } from "./asTyped";
import { PAIRS, freeLine, leaveDirection, onlyCloses, pairKeys, parenthesis, putDirection, takeEmpty } from "./pairs";
import { WHO } from "./color";
import { taken } from "./shortcuts";
import { type ChangeDesc, EditorState, RangeSet, StateEffect, StateField, type Extension, type Line, type Range, type Text } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  GutterMarker,
  WidgetType,
  drawSelection,
  gutter,
  keymap,
} from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { highlightSelectionMatches, search, searchKeymap } from "@codemirror/search";
import { findPanel } from "./find";
import type { Block, Cover, CoverForm, View, Mark } from "./api";
import { CLASS_LOOK } from "./coverLooks";

// ------------------------------------------------------------------ state

/// A new view from the Rust side, for the document as it is now.
export const setView = StateEffect.define<View>();
/// Every block shown as its source.
export const setSource = StateEffect.define<boolean>();
/// The PDF's draft line numbers beside the writing, or not.
export const setNumbers = StateEffect.define<boolean>();
/// The block at a position, or a range as the change leaves it (the cover, a
/// block just put in), opened as its source; null closes it.
export const openRaw = StateEffect.define<number | { from: number; to: number } | null>();
/// The cover's details and looks, to draw it as it prints; and the part
/// picked in the cover panel, marked.
export interface CoverLook {
  form: CoverForm;
  picked: string | null;
  tr: boolean;
}
export const setCoverLook = StateEffect.define<CoverLook | null>();

interface Page {
  view: View | null;
  /// The view is for an older text: positions are mapped until a new one comes.
  stale: boolean;
  /// What changed since the text the view is for.
  since: ChangeDesc | null;
  source: boolean;
  numbers: boolean;
  /// The block open as its source: its range, mapped through edits.
  raw: { from: number; to: number } | null;
  look: CoverLook | null;
}

const HEADS = new Set(["act", "scene", "section"]);

const page = StateField.define<Page>({
  create: () => ({ view: null, stale: false, since: null, source: false, numbers: true, raw: null, look: null }),
  update(p, tr) {
    let next = p;
    if (tr.docChanged) {
      // Read at once, in the same frame. Not while a word is being composed
      // (a phone's keyboard): the marks around it stay until it is done.
      const now = p.view && !tr.effects.some((e) => e.is(setView)) && !tr.isUserEvent("input.type.compose") ? readNow(tr.newDoc.toString()) : null;
      next = {
        ...next,
        view: now ?? next.view,
        stale: !now,
        since: now ? null : p.since ? p.since.composeDesc(tr.changes) : tr.changes.desc,
        raw: next.raw && {
          from: tr.changes.mapPos(next.raw.from, -1),
          to: tr.changes.mapPos(next.raw.to, 1),
        },
      };
    }
    for (const e of tr.effects) {
      if (e.is(setView)) next = { ...next, view: e.value, stale: false, since: null };
      if (e.is(setSource)) next = { ...next, source: e.value };
      if (e.is(setNumbers)) next = { ...next, numbers: e.value };
      if (e.is(setCoverLook)) next = { ...next, look: e.value };
      if (e.is(openRaw)) {
        if (typeof e.value === "number" && !next.stale) {
          // The block it is in now, on its own line.
          const head = tr.newSelection.main.head;
          const line = tr.newDoc.lineAt(head);
          const b = blockAt(next.view, head);
          next = { ...next, raw: b && { from: Math.max(b.from, line.from), to: Math.min(b.to, line.to) } };
        } else if (typeof e.value === "number") {
          // The backslash that opened it is in it too, at the block's end as well.
          // In a line begun since the view, that line: the view still has it
          // in the block above.
          const line = tr.startState.doc.lineAt(e.value);
          const block = blockNow(p, e.value);
          const b = block && (p.since ? { from: Math.max(block.from, line.from), to: Math.min(block.to, line.to) } : block);
          next = { ...next, raw: b && { from: tr.changes.mapPos(b.from, -1), to: tr.changes.mapPos(b.to, 1) } };
        } else {
          next = { ...next, raw: e.value };
        }
      }
    }
    // One block is open, whatever was typed at its end: a line begun under
    // it is another.
    if (next.raw && !next.stale) {
      const b = blockAt(next.view, next.raw.from);
      if (b && (b.from !== next.raw.from || b.to !== next.raw.to)) next = { ...next, raw: { from: b.from, to: b.to } };
    }
    // The cursor left the raw block: it reads as the page again.
    const head = tr.state.selection.main.head;
    if (next.raw && !next.stale && (head < next.raw.from || head > next.raw.to)) {
      next = { ...next, raw: null };
    }
    // A heading is open while the cursor is in it: its words are written
    // where they stand.
    if (!next.raw && !next.stale && !next.source && tr.state.selection.main.empty) {
      const b = blockAt(next.view, head);
      if (b && HEADS.has(b.cls)) next = { ...next, raw: { from: b.from, to: b.to } };
    }
    return next;
  },
});

export function blockAt(v: View | null, pos: number): Block | null {
  if (!v) return null;
  let lo = 0;
  let hi = v.blocks.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    const b = v.blocks[mid];
    if (pos < b.from) hi = mid - 1;
    else if (pos > b.to) lo = mid + 1;
    else return b;
  }
  return null;
}

/// The block at `pos` in the text as it is now, also while the view is for
/// an older one: what was added since belongs to the block it was added to.
function blockNow(p: Page, pos: number): Block | null {
  const since = p.since;
  if (!since) return blockAt(p.view, pos);
  const b = blockAt(p.view, since.invertedDesc.mapPos(pos, -1));
  return (
    b && {
      ...b,
      from: since.mapPos(b.from, -1),
      to: since.mapPos(b.to, 1),
      marks: b.marks.map((m) => ({ ...m, from: since.mapPos(m.from, 1), to: since.mapPos(m.to, -1) })),
    }
  );
}

// ------------------------------------------------------------------ widgets

class Chip extends WidgetType {
  constructor(
    readonly label: string,
    readonly cls: string,
    readonly at: number,
  ) {
    super();
  }
  eq(o: Chip) {
    return o.label === this.label && o.cls === this.cls;
  }
  toDOM() {
    const s = document.createElement("span");
    s.className = "cm-chip " + this.cls.split(" ").map((c) => "cm-c-" + c).join(" ");
    s.textContent = this.label;
    s.dataset.at = String(this.at);
    return s;
  }
  ignoreEvent() {
    return false;
  }
}

// The class's cover (tiyatro-theme.sty's \maketitle): A4 at 12pt, each
// part as \coverstyle sets it, else as the class does.
const PT: Record<string, number> = { tiny: 6, small: 10.95, normal: 12, large: 14.4, Large: 17.28, LARGE: 20.74, huge: 24.88, Huge: 24.88 };
/// A4's width in points: lengths on the sheet are parts of it.
const SHEET_PT = 595.3;
const UNIT_PT: Record<string, number> = { pt: 1, bp: 1.00375, mm: 2.84528, cm: 28.4528, in: 72.27, em: 12, ex: 5.5 };

/// A TeX length as the sheet's: a share of its width.
function sheetLength(s: string): string {
  const m = /^\s*(-?\d*\.?\d+)\s*(pt|bp|mm|cm|in|em|ex)?\s*$/.exec(s);
  if (!m) return "0";
  const pt = parseFloat(m[1]) * UNIT_PT[m[2] ?? "pt"];
  return `calc(100cqw * ${pt / SHEET_PT})`;
}

/// Text on the cover, to be marked as far as it goes.
function coverText(text: string): HTMLElement {
  const s = document.createElement("span");
  s.className = "cm-cover-text";
  s.textContent = text;
  return s;
}

/// Small capitals, made of the font's capitals as Turkish has them: a font's
/// own may lack ğ, or take the dot from an i.
function smallCaps(text: string): HTMLElement {
  const all = coverText("");
  for (const run of text.match(/\p{Ll}+|\P{Ll}+/gu) ?? []) {
    if (!/^\p{Ll}/u.test(run)) {
      all.append(run);
      continue;
    }
    const s = document.createElement("span");
    s.className = "cm-cover-small";
    s.textContent = run.toLocaleUpperCase("tr");
    all.append(s);
  }
  return all;
}

function coverPart(look: CoverLook | null, name: string, text: string, picked: string | null): HTMLElement {
  const { align, size, style, before, after } = CLASS_LOOK[`coverstyle/${name}`];
  const own = look?.form.parts.find((p) => p.command === "coverstyle" && p.part === name)?.look;
  const el = document.createElement("div");
  el.className = "cm-cover-part";
  el.dataset.part = `coverstyle/${name}`;
  if (picked === el.dataset.part) el.classList.add("picked");
  const st = own?.style || style;
  el.append(st.includes("smallcaps") ? smallCaps(text) : coverText(text));
  // For the sheet (Page.svelte); the new look's page has one edge for all.
  el.style.setProperty("--align", own?.align || align);
  el.style.fontSize = `${(PT[own?.size || size] ?? 12) / 12}em`;
  el.style.fontWeight = st.includes("bold") ? "700" : "400";
  el.style.fontStyle = st.includes("italic") ? "italic" : "normal";
  el.style.marginTop = sheetLength(own?.before || before);
  el.style.marginBottom = sheetLength(own?.after || after);
  return el;
}

class CoverCard extends WidgetType {
  constructor(
    readonly c: Cover,
    readonly look: CoverLook | null,
  ) {
    super();
  }
  eq(o: CoverCard) {
    return JSON.stringify([o.c, o.look]) === JSON.stringify([this.c, this.look]);
  }
  toDOM() {
    const d = document.createElement("div");
    d.className = "cm-cover";
    const look = this.look;
    const f = look?.form.fields ?? {};
    const picked = look?.picked ?? null;
    const tr = look?.tr ?? true;
    const field = (k: string) => (f[k] ?? "").trim();

    // The cover's sheet: what it says in the middle, the rest at its foot.
    const box = document.createElement("div");
    box.className = "cm-cover-box";
    const sheet = document.createElement("div");
    sheet.className = "cm-cover-sheet";
    const middle = document.createElement("div");
    middle.className = "cm-cover-middle";
    const title = look ? field("title") : this.c.title;
    const t = coverPart(look, "title", title || (tr ? "Başlık" : "Title"), picked);
    if (!title) t.classList.add("empty");
    middle.append(t);
    const author = look ? field("author") : this.c.author;
    if (author) middle.append(coverPart(look, "author", author, picked));
    if (field("editedby")) middle.append(coverPart(look, "editedby", `${tr ? "Düzenleyen" : "Edited by"}: ${field("editedby")}`, picked));
    if (look && !look.form.final_copy) {
      middle.append(coverPart(look, "draft", [tr ? "TASLAK" : "DRAFT", field("draft")].filter(Boolean).join(" "), picked));
    }
    const foot = document.createElement("div");
    foot.className = "cm-cover-foot";
    if (field("copyrightnotice")) foot.append(coverPart(look, "copyright", `© ${field("copyrightnotice")}`, picked));
    for (const k of ["address", "telephone", "email"]) if (field(k)) foot.append(coverPart(look, k, field(k), picked));
    sheet.append(middle, foot);
    box.append(sheet);

    const list = document.createElement("ul");
    list.className = "cm-cover-cast";
    list.dataset.part = "caststyle/names";
    if (picked?.startsWith("caststyle/")) list.classList.add("picked");
    /// A piece of the list, that is marked and clicked for itself.
    const piece = (cls: string, part: string, text: string) => {
      const s = coverText(text);
      s.classList.add(cls);
      s.dataset.part = `caststyle/${part}`;
      if (picked === s.dataset.part) s.classList.add("marked");
      return s;
    };
    const head = document.createElement("div");
    head.className = "cm-cover-head";
    head.append(piece("cm-cover-title", "title", look?.form.latin ? "Dramatis Personae" : tr ? "Kişiler" : "Characters"));
    for (const r of this.c.cast) {
      const li = document.createElement("li");
      if (r.kind === "person") {
        const [name, desc] = [document.createElement("span"), document.createElement("span")];
        name.append(piece("cm-cover-name", "names", r.name));
        if (r.desc) desc.append(piece("cm-cover-desc", "descriptions", r.desc));
        li.append(name, desc);
      } else {
        // The members, a brace as tall as they are, and the group's name.
        li.className = "cm-cover-group";
        const members = document.createElement("div");
        members.className = "cm-cover-members";
        for (const m of r.members) {
          const n = document.createElement("div");
          n.append(piece("cm-cover-name", "names", m));
          members.append(n);
        }
        const brace = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        brace.setAttribute("class", "cm-cover-brace");
        brace.setAttribute("viewBox", "0 0 10 100");
        brace.setAttribute("preserveAspectRatio", "none");
        const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
        path.setAttribute("d", "M1 1 Q5 1 5 8 L5 42 Q5 50 9 50 Q5 50 5 58 L5 92 Q5 99 1 99");
        path.setAttribute("vector-effect", "non-scaling-stroke");
        brace.append(path);
        const name = document.createElement("div");
        name.className = "cm-cover-group-name";
        name.append(piece("cm-cover-desc", "descriptions", r.name));
        // The brace in a box of no height of its own: it takes the members'.
        const bbox = document.createElement("span");
        bbox.className = "cm-cover-brace-box";
        bbox.append(brace);
        li.append(members, bbox, name);
      }
      list.append(li);
    }
    const hint = document.createElement("div");
    hint.className = "cm-cover-hint";
    hint.textContent = tr ? "kapak · düzenlemek için bir yerine tıkla" : "cover · click a part to edit it";
    d.append(box);
    if (this.c.cast.length) d.append(head, list);
    d.append(hint);
    d.dataset.at = "0";
    return d;
  }
  ignoreEvent() {
    return false;
  }
}

// ------------------------------------------------------------------ decorations

function decorate(state: EditorState): DecorationSet {
  const p = state.field(page);
  const v = p.view;
  if (!v || p.source) return Decoration.none;
  const doc = state.doc;
  const out: Range<Decoration>[] = [];
  const head = state.selection.main.head;
  const len = doc.length;
  const ok = (n: number) => n >= 0 && n <= len;

  if (v.cover && ok(v.cover.to)) {
    const open = p.raw !== null && p.raw.from === 0 && p.raw.to >= v.cover.to;
    if (!open && v.cover.to > 0) {
      // To the end of the `\begin{document}` line, so no empty line is left.
      const to = doc.lineAt(v.cover.to).to;
      out.push(Decoration.replace({ widget: new CoverCard(v.cover, p.look), block: true }).range(0, Math.min(to, len)));
    }
  }
  if (v.tail && ok(v.tail.end) && v.tail.start < v.tail.end) {
    const from = doc.lineAt(v.tail.start).from;
    // From its own line on: with the line break before it, an empty line at
    // the play's end would go too, and the cursor stand nowhere.
    if (head <= from) out.push(Decoration.replace({ block: true }).range(from, v.tail.end));
  }

  // Each character's colour, by their place in the cast: a new one leaves
  // the others' colours be (color.ts says how they are made).
  const who = new Map(v.cast.map((c, i) => [c.alias, `--who: var(--who-${i % WHO})`]));
  for (const b of v.blocks) {
    if (!ok(b.to)) break;
    const raw = p.raw !== null && b.from <= p.raw.to && b.to >= p.raw.from;
    const text = raw ? doc.sliceString(b.from, b.to) : "";
    // What the cursor is on shows as it is written; the rest of the line,
    // the speaker and the parentheses with it, stays as the page has it.
    const open = (m: Mark) =>
      raw &&
      (m.cls.startsWith("name") || m.cls === "dir" || m.cls === "hide"
        ? m.to - m.from > 1 && head > m.from && head === m.to && /\p{L}/u.test(text[m.to - b.from - 1]) && text[m.to - b.from] !== " "
        : m.label !== null && head >= m.from && head <= m.to);
    const bare = raw && (HEADS.has(b.cls) || b.cls === "raw" || b.cls === "unknown" || b.marks.some((m) => open(m) && text.slice(0, m.from - b.from).trim() === ""));
    const cls = "cm-b-" + b.cls + (bare && !HEADS.has(b.cls) ? " cm-raw" : "");
    const style = b.alias ? who.get(b.alias) : undefined;
    for (let pos = b.from; pos <= b.to; ) {
      const line = doc.lineAt(pos);
      // The number the PDF prints, in the margin beside the block's first line.
      const attributes: Record<string, string> = {};
      if (p.numbers && pos === b.from && b.number !== null) attributes["data-n"] = String(b.number);
      if (style) attributes.style = style;
      // Who is in the scene, under its open heading too.
      const cast = raw && b.cls === "scene" ? b.marks[0]?.label?.split("\n")[1] : undefined;
      if (cast) attributes["data-cast"] = cast;
      // The empty line at a block's end is nobody's.
      const empty = pos > b.from && line.text.trim() === "";
      // A macro begun under what is said, not yet anything of its own.
      const begun = raw && pos > b.from && /^\s*\\/.test(line.text);
      out.push(Decoration.line(empty ? { class: "cm-b-blank" } : begun ? { class: "cm-raw" } : { class: cls, attributes }).range(line.from));
      pos = line.to + 1;
    }
    if (raw && HEADS.has(b.cls)) continue;
    for (const m of b.marks) {
      if (!ok(m.to) || open(m)) continue;
      if (m.label === null) {
        out.push(Decoration.mark({ class: "cm-m-" + m.cls }).range(m.from, m.to));
      } else if (m.cls === "hide" && m.label === "") {
        if (m.from < m.to) out.push(Decoration.replace({}).range(m.from, m.to));
      } else if (m.from < m.to) {
        // A direction with nothing in it yet: room for the cursor.
        const dir = m.cls === "dir";
        const bare = dir && (b.marks.some((o) => o.cls === "dir" && o.from === m.to) ? " opens" : b.marks.some((o) => o.cls === "dir" && o.to === m.from) ? " closes" : "");
        out.push(Decoration.replace({ widget: new Chip(m.label, m.cls + (bare || ""), m.from) }).range(m.from, m.to));
      } else {
        out.push(Decoration.widget({ widget: new Chip(m.label, m.cls, m.from), side: 1 }).range(m.from));
      }
    }
  }
  return Decoration.set(out, true);
}

const decorations = StateField.define<DecorationSet>({
  create: (s) => decorate(s),
  update(deco, tr) {
    const before = tr.startState.field(page);
    const after = tr.state.field(page);
    const rebuilt =
      before.view !== after.view ||
      before.source !== after.source ||
      before.numbers !== after.numbers ||
      before.raw !== after.raw ||
      before.look !== after.look ||
      (tr.selection && after.raw !== null) ||
      (tr.selection && !after.stale && coverOrTailMoved(tr.startState, tr.state));
    if (rebuilt && !after.stale) return decorate(tr.state);
    // Until the new view comes, the old marks move with the text.
    return tr.docChanged ? deco.map(tr.changes) : deco;
  },
  provide: (f) => [EditorView.decorations.from(f), EditorView.atomicRanges.of((v) => v.state.field(f))],
});

/// What was just put in, before the page is read again: a direction's
/// parentheses and a speaker's name are there from the first frame, and
/// their macros are never seen.
function atOnce(state: EditorState, p: Page, line: Line, out: Range<Decoration>[], hidden: Range<Decoration>[]) {
  const has = (from: number, to: number) => {
    let found = false;
    state.field(decorations).between(from, to, (a, b) => {
      if (a < b && a < to && b > from) found = true;
    });
    return found;
  };
  const chip = (label: string, cls: string, from: number, to: number) =>
    hidden.push(Decoration.replace({ widget: new Chip(label, cls, from) }).range(from, to));
  for (const m of line.text.matchAll(/\\(ic|action)\{/g)) {
    const from = line.from + m.index;
    const to = from + m[0].length;
    const close = closing(line.text, m.index + m[0].length);
    if (close < 0 || has(from, to)) continue;
    const bare = close === m.index + m[0].length;
    chip("(", bare ? "dir opens" : "dir", from, to);
    if (!bare) out.push(Decoration.mark({ class: "cm-m-dir" }).range(to, line.from + close));
    chip(")", bare ? "dir closes" : "dir", line.from + close, line.from + close + 1);
    if (m[1] === "action" && m.index === 0) out.push(Decoration.line({ class: "cm-b-direction" }).range(line.from));
  }
  const name = /^\\(\p{L}+)(?= )/u.exec(line.text);
  const i = name ? p.view!.cast.findIndex((c) => c.alias === name[1]) : -1;
  if (!name || i < 0 || has(line.from, line.from + name[0].length)) return;
  chip(p.view!.cast[i].name, "name", line.from, line.from + name[0].length);
  out.push(Decoration.line({ class: "cm-b-line", attributes: { style: `--who: var(--who-${i % WHO})` } }).range(line.from));
}

/// The line being written, from the text as it is: a heading's words, and
/// what is a macro's.
function written(state: EditorState): { deco: DecorationSet; hidden: DecorationSet } {
  const none = { deco: Decoration.none, hidden: Decoration.none };
  const p = state.field(page);
  if (!p.view || p.source) return none;
  const { head } = state.selection.main;
  const cover = p.view.cover?.to ?? 0;
  const { doc } = state;
  const raw = p.raw ?? { from: head, to: head };
  if (raw.from < cover) return none;
  const out: Range<Decoration>[] = [];
  const hidden: Range<Decoration>[] = [];
  if (p.stale) {
    const { number } = doc.lineAt(head);
    // Emptied, or just opened: no longer what it was.
    const line = doc.line(number);
    if (line.from > cover && line.text.trim() === "") out.push(Decoration.line({ class: "cm-empty" }).range(line.from));
    for (let n = Math.max(1, number - 3); n <= number; n++) if (doc.line(n).from > cover) atOnce(state, p, doc.line(n), out, hidden);
  }
  for (let pos = raw.from; pos <= Math.min(raw.to, doc.length); ) {
    const line = doc.lineAt(pos);
    pos = line.to + 1;
    const h = headingOf(line.text);
    if (h) {
      out.push(Decoration.line({ class: `cm-head cm-head-${h.kind}` }).range(line.from));
      if (h.from) out.push(Decoration.mark({ class: "cm-code" }).range(line.from, line.from + h.from));
      if (h.from < h.to) out.push(Decoration.mark({ class: "cm-head-words" }).range(line.from + h.from, line.from + h.to));
      for (const [a, b] of codeIn(line.text.slice(h.from, h.to))) out.push(Decoration.mark({ class: "cm-code" }).range(line.from + h.from + a, line.from + h.from + b));
      if (h.to < h.end) out.push(Decoration.mark({ class: "cm-code" }).range(line.from + h.to, line.from + h.end));
      if (h.end < line.text.length) hidden.push(Decoration.replace({}).range(line.from + h.end, line.to));
    } else if (p.raw) {
      if (/^\s*\\\p{L}*$/u.test(line.text)) out.push(Decoration.line({ class: "cm-naming" }).range(line.from));
      for (const [a, b] of codeIn(line.text)) out.push(Decoration.mark({ class: "cm-code" }).range(line.from + a, line.from + b));
    }
  }
  return { deco: Decoration.set(out, true), hidden: Decoration.set(hidden, true) };
}

const writing = StateField.define<{ deco: DecorationSet; hidden: DecorationSet }>({
  create: written,
  update: (v, tr) => (tr.docChanged || tr.selection || tr.startState.field(page) !== tr.state.field(page) ? written(tr.state) : v),
  provide: (f) => [
    EditorView.decorations.from(f, (v) => v.deco),
    EditorView.decorations.from(f, (v) => v.hidden),
    EditorView.atomicRanges.of((v) => v.state.field(f).hidden),
  ],
});

/// The cursor stays above the play's hidden end (`\\end{document}`).
const aboveEnd = EditorState.transactionFilter.of((tr) => {
  if (!tr.selection || tr.docChanged || !tr.selection.main.empty || !tr.isUserEvent("select")) return tr;
  const p = tr.startState.field(page);
  if (!p.view?.tail || p.stale || p.source) return tr;
  const end = tr.startState.doc.lineAt(Math.min(p.view.tail.start, tr.startState.doc.length)).from;
  const was = tr.startState.selection.main.head;
  return end > 0 && was < end && tr.selection.main.head >= end ? [tr, { selection: { anchor: end - 1 }, sequential: true }] : tr;
});

/// The heading at `pos`, by its line's own places.
function headingAt(state: EditorState, pos: number) {
  const p = state.field(page);
  if (!p.view || p.source || pos <= (p.view.cover?.to ?? 0)) return null;
  const line = state.doc.lineAt(pos);
  const h = headingOf(line.text);
  return h && { line, from: line.from + h.from, to: line.from + h.to, end: line.from + h.end };
}

/// The id at a heading's end is out of the cursor's way: what is typed goes
/// before it, not into it.
const beforeId = EditorState.transactionFilter.of((tr) => {
  if (!tr.selection || tr.docChanged || !tr.selection.main.empty) return tr;
  const { head } = tr.selection.main;
  const h = headingAt(tr.startState, head);
  if (!h || head <= h.end) return tr;
  return [tr, { selection: { anchor: h.end }, sequential: true }];
});

/// On from a heading's end, over its id: to the next line.
function overId(view: EditorView): boolean {
  const { head, empty } = view.state.selection.main;
  const h = empty ? headingAt(view.state, head) : null;
  if (!h || head !== h.end || h.end === h.line.to || h.line.to === view.state.doc.length) return false;
  view.dispatch({ selection: { anchor: h.line.to + 1 }, userEvent: "select", scrollIntoView: true });
  return true;
}

/// Enter in a heading: the line under it. Its words are not cut in two.
function leaveHeading(view: EditorView): boolean {
  const { head, empty } = view.state.selection.main;
  const h = empty ? headingAt(view.state, head) : null;
  if (!h || head <= h.line.from) return false;
  view.dispatch({ changes: { from: h.line.to, insert: "\n" }, selection: { anchor: h.line.to + 1 }, userEvent: "input", scrollIntoView: true });
  return true;
}

/// Backspace at the start of a heading's words: they are words and no more.
/// From the line under one: up into it.
function backInHeading(view: EditorView): boolean {
  const { state } = view;
  const { head, empty } = state.selection.main;
  if (!empty || head === 0) return false;
  const h = headingAt(state, head);
  if (h && head === h.from && /\s$/.test(state.doc.sliceString(h.line.from, head))) {
    view.dispatch({ changes: { from: h.line.from, to: h.line.to, insert: state.doc.sliceString(h.from, h.to) }, selection: { anchor: h.line.from }, userEvent: "delete.backward" });
    return true;
  }
  const line = state.doc.lineAt(head);
  const above = head === line.from ? headingAt(state, head - 1) : null;
  if (!above) return false;
  const blank = line.text.trim() === "";
  view.dispatch({ changes: blank ? { from: above.line.to, to: line.to } : [], selection: { anchor: above.end }, userEvent: "delete.backward" });
  return true;
}

/// Delete at a heading's end leaves what is under it, but for a blank line.
function deleteInHeading(view: EditorView): boolean {
  const { state } = view;
  const { head, empty } = state.selection.main;
  const h = empty ? headingAt(state, head) : null;
  if (!h || head < h.end) return false;
  if (h.line.number < state.doc.lines) {
    const next = state.doc.line(h.line.number + 1);
    if (next.text.trim() === "") view.dispatch({ changes: { from: h.line.to, to: next.to }, userEvent: "delete.forward" });
  }
  return true;
}

// ------------------------------------------------------------------ numbers

/// The source has no margin of its own: there the numbers go in a gutter.
class Num extends GutterMarker {
  constructor(readonly n: string) {
    super();
  }
  eq(o: Num) {
    return o.n === this.n;
  }
  toDOM() {
    return document.createTextNode(this.n);
  }
}

function numbersOf(state: EditorState): RangeSet<GutterMarker> {
  const p = state.field(page);
  const v = p.view;
  if (!v || !p.source || !p.numbers) return RangeSet.empty;
  const len = state.doc.length;
  const out: Range<GutterMarker>[] = [];
  for (const b of v.blocks) {
    if (b.from > len) break;
    if (b.number !== null) out.push(new Num(String(b.number)).range(state.doc.lineAt(b.from).from));
  }
  return RangeSet.of(out, true);
}

const numberMarks = StateField.define<RangeSet<GutterMarker>>({
  create: (s) => numbersOf(s),
  update(m, tr) {
    const a = tr.startState.field(page);
    const b = tr.state.field(page);
    if (!b.stale && (a.view !== b.view || a.source !== b.source || a.numbers !== b.numbers)) return numbersOf(tr.state);
    return tr.docChanged ? m.map(tr.changes) : m;
  },
});

const numberGutter = gutter({
  class: "cm-nums",
  markers: (v) => v.state.field(numberMarks),
  initialSpacer: () => new Num("000"),
});

/// The tail hides only while the cursor is above it.
function coverOrTailMoved(a: EditorState, b: EditorState) {
  const v = b.field(page).view;
  if (!v?.tail) return false;
  const before = a.selection.main.head >= v.tail.start;
  const now = b.selection.main.head >= v.tail.start;
  return before !== now;
}

// ------------------------------------------------------------------ notes

/// The notes' places in the text, underlined; the picked one stronger.
export const setNotes = StateEffect.define<{ from: number; to: number; i: number; done: boolean }[]>();
export const pickNote = StateEffect.define<number | null>();

const noteMarks = StateField.define<{ deco: DecorationSet; picked: number | null; list: { from: number; to: number; i: number; done: boolean }[] }>({
  create: () => ({ deco: Decoration.none, picked: null, list: [] }),
  update(v, tr) {
    let list = v.list;
    let picked = v.picked;
    let changed = false;
    for (const e of tr.effects) {
      if (e.is(setNotes)) (list = e.value), (changed = true);
      if (e.is(pickNote)) (picked = e.value), (changed = true);
    }
    if (!changed) return tr.docChanged ? { ...v, deco: v.deco.map(tr.changes) } : v;
    const len = tr.state.doc.length;
    const deco = Decoration.set(
      list
        .filter((n) => n.from < n.to && n.to <= len)
        .map((n) =>
          Decoration.mark({
            class: "cm-note" + (n.done ? " cm-note-done" : "") + (n.i === picked ? " cm-note-picked" : ""),
            attributes: { "data-note": String(n.i) },
          }).range(n.from, n.to),
        ),
      true,
    );
    return { deco, picked, list };
  },
  provide: (f) => EditorView.decorations.from(f, (v) => v.deco),
});

/// The lines with notes, marked in the margin whether the panel is open or
/// not: a dot that names the first note and opens it.
export type NoteDot = { at: number; i: number; title: string; done: boolean };
export const setNoteDots = StateEffect.define<NoteDot[]>();

class Dot extends WidgetType {
  constructor(
    readonly i: number,
    readonly title: string,
    readonly done: boolean,
  ) {
    super();
  }
  eq(o: Dot) {
    return o.i === this.i && o.title === this.title && o.done === this.done;
  }
  toDOM() {
    const d = document.createElement("span");
    d.className = "cm-note-dot" + (this.done ? " done" : "");
    d.dataset.noteDot = String(this.i);
    d.title = this.title;
    d.setAttribute("aria-label", this.title);
    return d;
  }
  ignoreEvent() {
    return false;
  }
}

const noteDots = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(deco, tr) {
    for (const e of tr.effects) {
      if (!e.is(setNoteDots)) continue;
      const doc = tr.state.doc;
      // One dot a line: its first note's, open ones first.
      const lines = new Map<number, NoteDot[]>();
      for (const d of e.value) {
        if (d.at < 0 || d.at > doc.length) continue;
        const from = doc.lineAt(d.at).from;
        lines.set(from, [...(lines.get(from) ?? []), d]);
      }
      return Decoration.set(
        [...lines].map(([from, ds]) => {
          const open = ds.filter((d) => !d.done);
          const first = open[0] ?? ds[0];
          const more = ds.length > 1 ? ` (+${ds.length - 1})` : "";
          return Decoration.widget({ widget: new Dot(first.i, first.title + more, !open.length), side: -1 }).range(from);
        }),
        true,
      );
    }
    return tr.docChanged ? deco.map(tr.changes) : deco;
  },
  provide: (f) => EditorView.decorations.from(f),
});

// ------------------------------------------------------------------ typing

function rendered(state: EditorState, pos: number) {
  const p = state.field(page);
  if (p.source || !p.view) return null;
  const b = blockNow(p, pos);
  if (p.raw && b && b.from <= p.raw.to && b.to >= p.raw.from) {
    const line = state.doc.lineAt(pos);
    if (b.cls === "raw" || b.cls === "unknown" || inMacro(line.text.slice(0, pos - line.from))) return null;
  }
  return b;
}

const ESCAPES: Record<string, string> = {
  "%": "\\%",
  "#": "\\#",
  $: "\\$",
  "&": "\\&",
  "{": "\\{",
  "}": "\\}",
  "^": "\\^{}",
  "~": "\\textasciitilde{}",
};

function escapeTyped(c: string, dialogue: boolean) {
  if (c === "_") return dialogue ? "_" : "\\_";
  return ESCAPES[c] ?? c;
}

function lineStart(state: EditorState, pos: number) {
  const line = state.doc.lineAt(pos);
  return state.doc.sliceString(line.from, pos).trim() === "";
}

/// A backslash typed at the cursor, as the keyboard would.
export function typeBackslash(view: EditorView) {
  const { from, to } = view.state.selection.main;
  view.dispatch({
    changes: { from, to, insert: "\\" },
    selection: { anchor: from + 1 },
    effects: openRaw.of(from),
    userEvent: "input.type",
  });
}

/// `\ad` typed by hand, a character's and nothing else on the line: with
/// what ends it (a space, Enter) it is the speaker's name, as if picked.
function nameTyped(view: EditorView): boolean {
  const { head, empty } = view.state.selection.main;
  const p = view.state.field(page);
  const line = view.state.doc.lineAt(head);
  if (!empty || !p.view || p.source || head !== line.to || !p.view.cast.some((c) => "\\" + c.alias === line.text)) return false;
  view.dispatch({ changes: { from: head, insert: " " }, selection: { anchor: head + 1 }, effects: openRaw.of(null), userEvent: "input.type" });
  return true;
}

/// `ADA:` typed by hand at a line's start, a character's name and nothing
/// else on the line: with a space, they are who speaks there.
function nameColon(view: EditorView): boolean {
  const { head, empty } = view.state.selection.main;
  const p = view.state.field(page);
  const line = view.state.doc.lineAt(head);
  if (!empty || !p.view || p.source || head !== line.to || head <= (p.view.cover?.to ?? 0) || !line.text.endsWith(":")) return false;
  const upper = (n: string) => n.trim().toLocaleUpperCase("tr");
  const who = p.view.cast.find((c) => upper(c.name) === upper(line.text.slice(0, -1)));
  if (!who) return false;
  const insert = `\\${who.alias} `;
  view.dispatch({ changes: { from: line.from, to: head, insert }, selection: { anchor: line.from + insert.length }, effects: openRaw.of(null), userEvent: "input.type" });
  return true;
}

const typing = EditorView.inputHandler.of((view, from, to, text) => {
  if (text === " " && from === to && (nameTyped(view) || nameColon(view))) return true;
  const b = rendered(view.state, from);
  const p = view.state.field(page);
  if (from === to && p.view && !p.source && (text === "(" || text === ")")) {
    const free = (!p.raw || from < p.raw.from || from > p.raw.to || !b) && from > (p.view.cover?.to ?? 0) && freeLine(view.state.doc, from);
    if (parenthesis(view, text, !!speechHere(view.state) || b?.cls === "line", free)) return true;
  }
  // The brace that closes a macro: over the one there. One that closes a
  // brace written as itself (`\\{`) is written as itself too.
  const before = text === "}" ? view.state.doc.sliceString(view.state.doc.lineAt(from).from, from) : "";
  const own = before.split("\\{").length > before.split("\\}").length;
  if (text === "}" && !own && from === to && p.raw && !p.source && view.state.doc.sliceString(from, from + 1) === "}") {
    view.dispatch({ selection: { anchor: from + 1 }, userEvent: "select" });
    return true;
  }
  // A % by itself would take the rest of the line, and more, for a comment.
  if (!b && text === "%" && p.raw && !p.source && from > (p.view?.cover?.to ?? 0) && !lineStart(view.state, from)) {
    view.dispatch({ changes: { from, to, insert: "\\%" }, selection: { anchor: from + 2 }, userEvent: "input.type" });
    return true;
  }
  if (!b || text.length === 0) return false;
  // A backslash opens the block as source: a macro is being written.
  if (text === "\\") {
    view.dispatch({
      changes: { from, to, insert: "\\" },
      selection: { anchor: from + 1 },
      effects: openRaw.of(from),
      userEvent: "input.type",
    });
    return true;
  }
  // `#perde` and `#sahne` start a line: a # there stays a #.
  if (text === "#" && lineStart(view.state, from)) return false;
  const dialogue = b.cls === "line" || b.cls === "direction";
  const out = [...text].map((c) => escapeTyped(c, dialogue)).join("");
  if (out === text) return false;
  view.dispatch({
    changes: { from, to, insert: out },
    selection: { anchor: from + out.length },
    userEvent: "input.type",
  });
  return true;
});

function escapePasted(s: string, dialogue: boolean) {
  return [...s.replace(/\r\n/g, "\n")]
    .map((c) => (c === "\\" ? "\\textbackslash{}" : c === "\t" ? " " : escapeTyped(c, dialogue)))
    .join("");
}

/// Text from elsewhere, put in as it reads: a % prints as a %.
export function pasteText(view: EditorView, text: string) {
  if (view.state.readOnly) return;
  const sel = view.state.selection.main;
  const b = rendered(view.state, sel.from);
  // Pasted TeX (it has macros in it) goes in as it is.
  const insert = !b || /\\[a-zA-Z]/.test(text) ? text : escapePasted(text, b.cls === "line" || b.cls === "direction");
  view.dispatch(view.state.replaceSelection(insert), { userEvent: "input.paste", scrollIntoView: true });
}

const pasting = EditorView.domEventHandlers({
  paste(e, view) {
    const text = e.clipboardData?.getData("text/plain");
    if (!text) return false;
    pasteText(view, text);
    e.preventDefault();
    return true;
  },
  mousedown(e, view) {
    // A chip or the cover clicked: its block opens as source.
    const t = (e.target as HTMLElement).closest("[data-at]") as HTMLElement | null;
    if (!t) return false;
    // Where it stands now: a chip stays while the text above it changes.
    const at = view.posAtDOM(t);
    const cover = view.state.field(page).view?.cover;
    if (cover && t.classList.contains("cm-cover")) {
      // The cover is not a block: its panel opens, at the part clicked.
      const part = (e.target as HTMLElement).closest("[data-part]") as HTMLElement | null;
      coverClicked.run(part?.dataset.part ?? null);
    } else if (t.classList.contains("cm-c-name")) {
      // The name: to the start of what they say, where Tab changes them.
      const { doc } = view.state;
      const name = /^\s*\\\p{L}+ ?/u.exec(doc.lineAt(at).text)?.[0].length ?? 0;
      const start = doc.lineAt(at).from + name;
      const there = view.state.selection.main.empty && view.state.selection.main.head === start;
      view.dispatch({ selection: { anchor: start } });
      view.focus();
      // A screen's keyboard has no Tab: the name touched once more is it.
      if (there && !view.state.readOnly && touch()) nextSpeaker(view);
    } else if (headingAt(view.state, at)) {
      // Into the heading's words, at the letter clicked.
      const h = headingAt(view.state, at)!;
      const spot = document.caretPositionFromPoint?.(e.clientX, e.clientY);
      const words = view.state.doc.sliceString(h.from, h.to).trim();
      const label = t.textContent ?? "";
      const inLabel = spot && t.contains(spot.offsetNode) ? spot.offset - label.lastIndexOf(words, words ? label.length : 0) : words.length;
      view.dispatch({ selection: { anchor: Math.min(h.to, h.from + Math.max(0, words ? inLabel : 0)) } });
      view.focus();
    } else if (t.classList.contains("cm-c-dir")) {
      // A parenthesis: into the words between them.
      const m = rendered(view.state, at)?.marks.find((m) => m.from === at && m.label !== null);
      view.dispatch({ selection: { anchor: m && t.textContent !== ")" ? m.to : at } });
      view.focus();
    } else {
      view.dispatch({ effects: openRaw.of(at), selection: { anchor: at } });
    }
    e.preventDefault();
    return true;
  },
});

/// Backspace or delete against a chip. The speaker's name goes, and what they
/// said with it to the line above; a direction's or a style's marks go and
/// its words stay; from outside, the cursor goes in. Anything else shows as
/// it is written.
/// Backspace in a line with a speaker and no words takes the line back.
function againstChip(view: EditorView, back: boolean) {
  const sel = view.state.selection.main;
  if (!sel.empty) return false;
  const s = back && !inSource(view.state) ? speechHere(view.state) : null;
  if (s && s.from > 0 && sel.head > s.name.from && view.state.doc.sliceString(s.name.to, s.to).trim() === "") {
    view.dispatch({ changes: { from: s.from - 1, to: s.to }, userEvent: "delete.backward" });
    return true;
  }
  const b = rendered(view.state, sel.head);
  if (!b) return false;
  const pos = sel.head;
  const hit = b.marks.find((m) => m.label !== null && (back ? m.to === pos : m.from === pos) && m.from < m.to);
  if (!hit) return false;
  const { doc } = view.state;
  const code = doc.sliceString(hit.from, hit.to);
  const event = back ? "delete.backward" : "delete.forward";
  if (hit.cls.startsWith("name") || (hit.cls === "dir" && back && /^\\\p{L}+do/u.test(code))) {
    const to = back ? pos : hit.to;
    view.dispatch({ changes: { from: hit.from, to: doc.sliceString(to, to + 1) === " " ? to + 1 : to }, userEvent: event });
  } else if ((hit.cls === "dir" || hit.cls === "hide") && /\{\s*$/.test(code)) {
    const close = back ? closing(doc.sliceString(hit.to, b.to), 0) : -1;
    if (!back) view.dispatch({ selection: { anchor: hit.to }, userEvent: "select" });
    else if (close < 0) view.dispatch({ effects: openRaw.of(pos) });
    else view.dispatch({ changes: [{ from: hit.from, to: hit.to }, { from: hit.to + close, to: hit.to + close + 1 }], userEvent: event });
  } else if ((hit.cls === "dir" || hit.cls === "hide") && code.trim() === "}") {
    view.dispatch({ selection: { anchor: back ? hit.from : hit.to }, userEvent: "select" });
  } else view.dispatch({ effects: openRaw.of(pos) });
  return true;
}

// ------------------------------------------------------------------ dialogue

/// The cursor is in the block open as its source.
function inSource(state: EditorState) {
  const { raw } = state.field(page);
  const { head } = state.selection.main;
  return raw !== null && head >= raw.from && head <= raw.to;
}

/// The line of dialogue at the cursor. From the view, or from the text while
/// the view is still for an older one: a key pressed right after a letter
/// does what it would a moment later. A speaker typed by hand (`\ad `)
/// speaks as well as any other.
function speechHere(state: EditorState): Speech | null {
  const p = state.field(page);
  const sel = state.selection.main;
  if (!sel.empty || !p.view || p.source) return null;
  const typed = inSource(state);
  if (p.stale || typed) {
    const s = speechAt(state.doc, sel.head, p.view.cast.map((c) => c.alias));
    // `\ad` may still be on its way to `\ada`.
    return s && typed && state.doc.sliceString(s.name.to, s.name.to + 1) !== " " ? null : s;
  }
  const b = rendered(state, sel.head);
  if (!b || b.cls !== "line" || !b.alias) return null;
  let before: string | null = null;
  for (let k = p.view.blocks.indexOf(b) - 1; k >= 0 && !before; k--) {
    const o = p.view.blocks[k];
    if (o.cls === "scene" || o.cls === "act") break;
    if (o.alias && o.alias !== b.alias) before = o.alias;
  }
  return { alias: b.alias, from: b.from, to: b.to, name: b.marks[0], before };
}

/// Enter at the end of a line of dialogue: a new line for the one who
/// answers, the other speaker of the exchange.
function newLine(view: EditorView) {
  if (nameTyped(view)) return true;
  const s = speechHere(view.state);
  const head = view.state.selection.main.head;
  if (!s || !onlyCloses(view.state.doc.sliceString(head, s.to))) return leaveDirection(view);
  // An empty line of dialogue: Enter ends the dialogue instead.
  if (view.state.doc.sliceString(s.name.to, s.to).trim() === "") {
    view.dispatch({ changes: { from: s.from, to: s.to, insert: "" }, userEvent: "delete" });
    return true;
  }
  const cast = view.state.field(page).view!.cast;
  const next = s.before ?? cast.find((c) => c.alias !== s.alias)?.alias ?? s.alias;
  const insert = `\n\\${next} `;
  view.dispatch({
    changes: { from: s.to, insert },
    selection: { anchor: s.to + insert.length },
    effects: openRaw.of(null),
    userEvent: "input",
  });
  return true;
}

/// Tab right after the speaker: the next character speaks this line.
function nextSpeaker(view: EditorView) {
  const s = speechHere(view.state);
  if (!s) return false;
  const rest = view.state.doc.sliceString(s.name.to, view.state.selection.main.head);
  if (rest.trim() !== "") return false;
  const cast = view.state.field(page).view!.cast;
  const i = cast.findIndex((c) => c.alias === s.alias);
  const next = cast[(i + 1) % cast.length];
  view.dispatch({
    changes: { from: s.name.from, to: s.name.to, insert: "\\" + next.alias },
    userEvent: "input",
  });
  return true;
}

/// The next one given the turn by their name: this line is theirs, or a new
/// one, where the cursor is in none.
export function speakerIs(view: EditorView, alias: string) {
  const s = speechHere(view.state);
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  if (s) {
    view.dispatch({ changes: { from: s.name.from, to: s.name.to, insert: "\\" + alias }, effects: openRaw.of(null), userEvent: "input" });
  } else {
    const at = line.text.trim() === "" ? line.from : line.to;
    const insert = `${at === line.from ? "" : "\n"}\\${alias} `;
    view.dispatch({ changes: { from: at, to: line.to, insert }, selection: { anchor: at + insert.length }, effects: openRaw.of(null), userEvent: "input", scrollIntoView: true });
  }
  view.focus();
}

/// A direction by its button: within what is said, or on a line of its own.
export function direction(view: EditorView) {
  const { head } = view.state.selection.main;
  const line = view.state.doc.lineAt(head);
  const s = speechHere(view.state);
  if (s) {
    const at = Math.max(head, Math.min(s.name.to + 1, s.to));
    const lead = /[\s{(]$/.test(view.state.doc.sliceString(at - 1, at)) ? "" : " ";
    putDirection(view, "ic", at, at, lead);
  } else if (line.text.trim() === "") putDirection(view, "action", line.from, line.to);
  else {
    view.dispatch({ changes: { from: line.to, insert: "\n" }, selection: { anchor: line.to + 1 }, userEvent: "input" });
    putDirection(view, "action", line.to + 1, line.to + 1);
  }
  view.focus();
}

/// Who speaks where the cursor is.
export const speakerAt = (state: EditorState) => speechHere(state)?.alias ?? null;

// ------------------------------------------------------------------ setup

export interface Hooks {
  /// The text changed: a new view is wanted.
  changed: (state: EditorState) => void;
  save: () => void;
  /// A play written live with others (`live.ts`): Yjs's binding, which
  /// brings its own undo, of one's own changes alone.
  shared?: Extension;
}

export function extensions(hooks: Hooks): Extension {
  return [
    page,
    decorations,
    writing,
    beforeId,
    aboveEnd,
    numberMarks,
    numberGutter,
    noteMarks,
    noteDots,
    // Our own caret: WebKit's blinks only if the desktop says so.
    drawSelection({ cursorBlinkRate: 1100 }),
    hooks.shared ?? history(),
    search({ top: true, createPanel: findPanel }),
    highlightSelectionMatches(),
    typing,
    PAIRS,
    pasting,
    EditorView.lineWrapping,
    keymap.of([
      { key: "Mod-s", run: () => (hooks.save(), true), preventDefault: true },
      { key: "Enter", run: leaveHeading },
      { key: "ArrowRight", run: overId },
      { key: "Mod-ArrowRight", run: overId },
      { key: "Enter", run: newLine },
      { key: "Tab", run: nextSpeaker },
      { key: "Backspace", run: backInHeading },
      { key: "Backspace", run: takeEmpty },
      { key: "Delete", run: deleteInHeading },
      ...pairKeys,
      { key: "Backspace", run: (v) => againstChip(v, true) },
      { key: "Delete", run: (v) => againstChip(v, false) },
      // F3 is the typewriter here, not CodeMirror's find-next (which opens
      // the search panel when there is nothing to find).
      ...[...searchKeymap.filter((b) => b.key !== "F3"), ...(hooks.shared ? [] : historyKeymap), ...defaultKeymap].filter((b) => !taken(b.key)),
      indentWithTab,
    ]),
    EditorView.updateListener.of((u) => {
      if (u.docChanged) hooks.changed(u.state);
    }),
  ];
}

export function isStale(state: EditorState) {
  return state.field(page).stale;
}

export function currentView(state: EditorState) {
  return state.field(page).view;
}

/// The selection between `open` and `close`; with none, the cursor between
/// them. Asked again it stops: off the selection it is on, or, in the midst
/// of writing, the cursor goes on after it.
export function wrapSelection(view: EditorView, open: string, close: string) {
  const { from, to } = view.state.selection.main;
  const doc = view.state.doc;
  const text = doc.sliceString(from, to);
  // On already, on its own or under others (\textbf{\textit{…}}): off.
  const on = looksAround(doc, from, to).find((l) => doc.sliceString(l.open.from, l.open.to) === open);
  if (on) {
    view.dispatch({ changes: [on.open, on.close], userEvent: "input" });
    view.focus();
    return;
  }
  if (text.startsWith(open) && /^[^{}]*\}$/.test(text.slice(open.length))) return unwrapSelection(view);
  if (from === to && doc.sliceString(to, to + 1) === close && groupAt(doc.lineAt(from).text.slice(0, from - doc.lineAt(from).from)).endsWith(open)) {
    view.dispatch({ selection: { anchor: to + 1 }, userEvent: "select" });
    view.focus();
    return;
  }
  view.dispatch({
    changes: [
      { from, insert: open },
      { from: to, insert: close },
    ],
    selection: { anchor: from + open.length, head: to + open.length },
    // Words already there show as they will read; an empty pair opens as
    // source, for the cursor to have a place in it.
    effects: from === to ? openRaw.of(from) : [],
    userEvent: "input",
  });
  view.focus();
}

/// `before` up to the brace still open at its end, and with it; "" with none.
function groupAt(before: string) {
  let depth = 0;
  for (let i = before.length - 1; i >= 0; i--) {
    if (before[i - 1] === "\\") continue;
    if (before[i] === "}") depth++;
    else if (before[i] === "{" && depth-- === 0) return before.slice(0, i + 1);
  }
  return "";
}

const LOOKS = /\\(?:textbf|textit|emph|underline|textsc|textsuperscript)\{$/;

/// The formatting right around a range, from the nearest out: each one's
/// opening and closing.
function looksAround(doc: Text, from: number, to: number) {
  const found: { open: { from: number; to: number }; close: { from: number; to: number } }[] = [];
  for (; doc.sliceString(to, to + 1) === "}"; to++) {
    const open = LOOKS.exec(doc.sliceString(Math.max(0, from - 20), from))?.[0];
    if (!open) break;
    found.push({ open: { from: from - open.length, to: from }, close: { from: to, to: to + 1 } });
    from -= open.length;
  }
  return found;
}

/// Takes off all the formatting around the selection, or the one it holds
/// whole.
export function unwrapSelection(view: EditorView) {
  const { from, to } = view.state.selection.main;
  const doc = view.state.doc;
  const around = looksAround(doc, from, to);
  if (around.length) {
    view.dispatch({ changes: around.flatMap((l) => [l.open, l.close]), userEvent: "input" });
  } else {
    const held = /^(\\[a-z]+\{)([^{}]*)\}$/.exec(doc.sliceString(from, to));
    if (held && LOOKS.test(held[1])) {
      view.dispatch({
        changes: { from, to, insert: held[2] },
        selection: { anchor: from, head: from + held[2].length },
        userEvent: "input",
      });
    }
  }
  view.focus();
}

/// Inserts a snippet with `‸` for the cursor: on a line of its own after
/// the cursor's line (`block`), or right at the cursor. Never in the cover.
export function insertSnippet(view: EditorView, s: string, block: boolean) {
  const state = view.state;
  const pos = state.selection.main.head;
  let at = pos;
  let text = s;
  if (block) {
    const line = state.doc.lineAt(pos);
    if (line.text.trim() === "") {
      at = line.from;
    } else {
      at = line.to;
      text = "\n\n" + s;
      // A line right below gets a blank line between.
      const below = line.number < state.doc.lines ? state.doc.line(line.number + 1).text : "";
      if (below.trim() !== "") text += "\n";
    }
    const cover = state.field(page).view?.cover;
    if (cover && at < cover.to) {
      at = state.doc.lineAt(Math.min(cover.to, state.doc.length)).to;
      text = "\n\n" + s;
    }
  }
  const mark = text.indexOf("‸");
  const insert = text.replace("‸", "");
  // A block of its own opens as source by itself, not the one beside it.
  const start = at + text.indexOf(s);
  const own = { from: start, to: start + s.replace("‸", "").length };
  view.dispatch({
    changes: { from: at, insert },
    selection: { anchor: at + (mark < 0 ? insert.length : mark) },
    effects: s.startsWith("\\") || s.startsWith("#") ? openRaw.of(block ? own : at) : [],
    userEvent: "input",
    scrollIntoView: true,
  });
  view.focus();
}

/// The cover opened as its source, the cursor at its start.
/// What a click on the cover does: set by the writer.
export const coverClicked = { run: (_part: string | null) => {} };

export function openCover(view: EditorView) {
  const cover = view.state.field(page).view?.cover;
  if (!cover) return;
  view.dispatch({ effects: openRaw.of({ from: 0, to: cover.to }), selection: { anchor: 0 }, scrollIntoView: true });
  view.focus();
}
