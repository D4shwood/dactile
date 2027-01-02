// The first play of one's own: what goes where is asked for a thing at a time,
// under the place it is written in, from the title to the first words said.
// Where they are is read from the page, so they may go in any order; nothing
// is written for them.
import type { EditorView } from "@codemirror/view";
import type { Block } from "./api";
import { isStale, speakerOf } from "./dakt";
import { type Asked, type Guide, ask, unask } from "./hint";
import { headingOf } from "./natural";
import { blockAt, currentView } from "./pageView";

/// The next play begun is someone's first.
let first = false;
export const beginFirst = () => void (first = true);
export function isFirst(text: string): boolean {
  const is = first && text.startsWith("\n");
  first = false;
  return is;
}

export class Beginning implements Guide {
  button = $state("");
  private over = false;
  private soon: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private d: {
      view: () => EditorView;
      tr: boolean;
      /// The writing bar is there.
      bar: () => boolean;
    },
  ) {}

  printed = () => {};
  stop = () => {
    this.over = true;
    clearTimeout(this.soon);
  };
  private quit = () => {
    this.stop();
    this.button = "";
    this.d.view().dispatch({ effects: unask });
    this.d.view().focus();
  };

  look = () => {
    clearTimeout(this.soon);
    this.soon = setTimeout(this.now, 0);
  };

  private now = () => {
    if (this.over) return;
    const view = this.d.view();
    const { state } = view;
    const v = currentView(state);
    if (!v || isStale(state)) return;
    const l = (t: string, e: string) => (this.d.tr ? t : e);
    const { head } = state.selection.main;
    const { blocks } = v;
    const on = blockAt(v, head);
    const words = (b: Block | undefined) => (b ? state.sliceDoc(Math.max(b.from, ...b.marks.filter((m) => ["sign", "key", "name"].includes(m.cls) && m.from === b.from).map((m) => m.to)), b.to).trim() : "");
    const title = blocks.find((b) => b.cls === "title");
    const scene = blocks.find((b) => b.cls === "scene");
    const said = blocks.filter((b) => b.cls === "line" && words(b));
    const left = said.filter((b) => b !== on);
    const body = blocks.at(-1)!;

    let text: string;
    this.button = "";
    const does: Asked["does"] = [];
    /// Where it belongs, if the cursor isn't there.
    let to: number | null = null;
    if (!words(title) || on === title) {
      text = l("Oyununun adı ne? Bulamadıysan uydur, sonra değişir. *Enter*'a bas.", "What is your play called? Make something up if you don't know yet; it can change. Press *Enter*.");
      if (on !== title && head > (blocks[0]?.to ?? 0)) to = 0;
    } else if (new Set(left.map((b) => b.alias)).size > 1 || left.length > 3) {
      if (left.length > 4) return this.quit();
      text = l("İşte oyunun. *Enter* sözü ötekine verir; biri bir şey yapınca *(parantez içine)* yaz. Kaydetmeyi düşünme, kendiliğinden olur.", "There is your play. *Enter* gives the turn to the other; what somebody does goes *(in parentheses)*. Don't think of saving: it saves itself.");
      does.push({ label: l("Tamam", "All right"), run: this.quit });
    } else if (headingOf(state.doc.lineAt(head).text)) text = l("*Enter*'a bas, sahnen açılsın.", "Press *Enter*, and there is your scene.");
    else if (scene && on === scene && !left.length) text = l("Burası neresi? *Mutfak, gece* gibi bir yer yaz, *Enter*'a bas.", "Where is this? Write a place, like *Kitchen, night*, and press *Enter*.");
    else if (speakerOf(state)) text = l("Ne diyor? Yaz, sonra *Enter*'a bas.", "What do they say? Write it, then press *Enter*.");
    else if (left.length) text = l("Kim cevap veriyor? Yine adını yaz, iki nokta koy: *Ece:*", "Who answers? Again the name and a colon: *Ece:*");
    else if (scene) text = l("Kim konuşuyor? Adını yaz, iki nokta koy, sözünü yaz: *Deniz: Uyumadın mı?*", "Who speaks? Write the name, a colon and the words: *Deniz: Still awake?*");
    else {
      text = l("Şimdi bildiğin gibi yaz, gerisini Dactile dizer. *Sahne 1* yazıp *Enter*'a basarak başla.", "Now write as you would anywhere; Dactile sets it out. Begin with *Scene 1* and *Enter*.");
      if (this.d.bar()) this.button = "scene";
      if (on && ["author", "field"].includes(on.cls)) to = body.to;
    }
    if (to !== null) {
      const at = to;
      does.push({
        label: l("Oraya git", "Go there"),
        run: () => {
          view.dispatch({ selection: { anchor: at }, scrollIntoView: true });
          view.focus();
        },
      });
    }
    if (!does.length || to !== null) does.push({ label: l("Atla", "Skip"), run: this.quit });
    ask(view, Math.min(state.doc.lineAt(to ?? head).to + 1, state.doc.length), { text, does });
  };
}
