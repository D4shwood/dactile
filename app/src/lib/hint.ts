// What someone new is told under the line it is about, with its buttons: in
// the rehearsal (rehearsing.svelte.ts) and in the first play of their own
// (beginning.svelte.ts).
import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, WidgetType, type DecorationSet } from "@codemirror/view";

export interface Asked {
  /// Words between * are the ones to press or write.
  text: string;
  /// The buttons after the words.
  does: { label: string; run: () => void }[];
}

/// What guides someone new through a play, as the writing screen has it.
export interface Guide {
  /// The button of the writing bar that is asked for: an alias, "direction"
  /// or "scene".
  readonly button: string;
  look: () => void;
  printed: () => void;
  stop: () => void;
}

class Hint extends WidgetType {
  constructor(readonly asked: Asked) {
    super();
  }
  eq(o: Hint) {
    return o.asked.text === this.asked.text && o.asked.does.map((d) => d.label).join() === this.asked.does.map((d) => d.label).join();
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
    for (const does of this.asked.does) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = does.label;
      // The cursor stays where it was.
      b.onmousedown = (e) => e.preventDefault();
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
