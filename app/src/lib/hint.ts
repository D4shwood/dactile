// What someone new is told in their first play (beginning.svelte.ts): a box
// under the line it is about, pointing at it, with its buttons.
import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, type DecorationSet } from "@codemirror/view";

export interface Asked {
  /// Words between * are the ones to press or write.
  text: string;
  /// How far they are: `2 / 6`.
  count: string;
  /// The buttons after the words.
  does: { label: string; run: () => void }[];
}

class Hint extends WidgetType {
  constructor(readonly asked: Asked) {
    super();
  }
  eq(o: Hint) {
    return o.asked.count === this.asked.count && o.asked.text === this.asked.text && o.asked.does.map((d) => d.label).join() === this.asked.does.map((d) => d.label).join();
  }
  toDOM() {
    const row = document.createElement("div");
    row.className = "cm-asked";
    row.contentEditable = "false";
    const d = row.appendChild(document.createElement("div"));
    d.className = "coach";
    d.setAttribute("role", "status");
    const n = d.appendChild(document.createElement("small"));
    n.textContent = this.asked.count;
    const words = d.appendChild(document.createElement("p"));
    this.asked.text.split("*").forEach((part, i) => {
      if (!part) return;
      const k = i % 2 ? words.appendChild(document.createElement("b")) : words;
      k.append(part);
    });
    for (const does of this.asked.does) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = does.label;
      // The cursor stays where it was.
      b.onmousedown = (e) => e.preventDefault();
      b.onclick = does.run;
      d.append(b);
    }
    return row;
  }
  ignoreEvent() {
    return true;
  }
}

const setAsked = StateEffect.define<{ at: number; asked: Asked } | null>();
export const hints = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(deco, tr) {
    deco = deco.map(tr.changes);
    for (const e of tr.effects)
      if (e.is(setAsked)) deco = e.value ? Decoration.set(Decoration.widget({ widget: new Hint(e.value.asked), side: tr.state.doc.lineAt(e.value.at).from < e.value.at ? 1 : -1, block: true }).range(e.value.at)) : Decoration.none;
    return deco;
  },
  provide: (f) => EditorView.decorations.from(f),
});

/// `asked` under the line that ends before `at`.
export function ask(view: EditorView, at: number, asked: Asked) {
  let there = false;
  view.state.field(hints).between(at, at, (_a, _b, d) => void (there = (d.spec.widget as Hint).eq(new Hint(asked))));
  if (!there) view.dispatch({ effects: [setAsked.of({ at, asked }), EditorView.scrollIntoView(view.state.selection.main.head, { y: "nearest", yMargin: 120 })] });
}

export const unask = setAsked.of(null);
