// The first play of one's own: what goes where is asked for a thing at a time,
// under the place it is written in, from the title to the first words said.
// Where they are is read from the page, so they may go in any order; nothing
// is written for them.
import type { EditorView } from "@codemirror/view";
import type { Block } from "./api";
import { isStale, speakerOf } from "./dakt";
import { type Asked, type Guide, ask, unask } from "./hint";
import { blockAt, currentView } from "./pageView";
import { touch } from "./pointer";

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
    const press = touch() ? l("dokun", "tap") : l("bas", "press");
    const { head } = state.selection.main;
    const { blocks, cast } = v;
    const on = blockAt(v, head);
    const words = (b: Block | undefined) => (b ? state.sliceDoc(Math.max(b.from, ...b.marks.filter((m) => ["sign", "key", "name"].includes(m.cls) && m.from === b.from).map((m) => m.to)), b.to).trim() : "");

    const title = blocks.find((b) => b.cls === "title");
    const people = blocks.find((b) => b.cls === "people");
    const scene = blocks.find((b) => b.cls === "scene");
    const stage = blocks.find((b) => b.cls === "act" || b.cls === "scene");
    const said = blocks.filter((b) => b.cls === "line" && words(b));
    const persons = blocks.filter((b) => b.cls === "person");
    const listing = !!people && head > people.to && head < (stage?.from ?? state.doc.length + 1);
    const others = persons.filter((b) => b !== on).length;

    /// Where it belongs, if the cursor isn't there.
    let to: number | null = null;
    let text: string;
    let button = "";
    const does: Asked["does"] = [];
    const go = (at: number) => () => {
      view.dispatch({ selection: { anchor: at }, scrollIntoView: true });
      view.focus();
    };

    if (!words(title) || on === title) {
      text = l("Oyununun adı ne? Bulamadıysan uydur, sonra değişir. *Enter*'a bas.", "What is your play called? Make something up if you don't know yet; it can change. Press *Enter*.");
      if (on !== title && head > (blocks[0]?.to ?? 0)) to = 0;
    } else if (on?.cls === "author") text = l("Yazan sensin: adını yaz, *Enter*'a bas.", "You are writing it: put your name, press *Enter*.");
    else if (people && (listing || cast.length < 2)) {
      if (others === 0) text = l("Oyununda kim var? Bir ad yaz, *Enter*'a bas.", "Who is in your play? Write a name, press *Enter*.");
      else if (others === 1 || on?.cls === "person") text = l("Şimdi onunla konuşacak biri. Bir ad daha yaz, *Enter*'a bas.", "Now someone to talk to. Write another name, press *Enter*.");
      else text = l("Başka biri varsa onu da yaz. Yoksa", "Write anyone else there is. Or");
      if (others >= 2 && on?.cls === "person") text = l("Adını yazınca *Enter*'a bas.", "With the name written, press *Enter*.");
      if (!listing) to = persons.at(-1)?.to ?? Math.min(people.to + 1, state.doc.length);
      else if (cast.length >= 2 && others >= 2 && scene && on?.cls !== "person") does.push({ label: l("sahneye geç", "on to the scene"), run: this.toScene });
    } else if (on?.cls === "act" && !words(scene)) text = l("Perdenin adı varsa yaz. Yoksa *Enter*'a bas, geç.", "Write the act's name if it has one. If not, press *Enter* and go on.");
    else if (!scene || !words(scene) || on === scene) {
      if (scene) {
        text = l("İlk sahne nerede geçiyor? *Mutfak, gece* gibi bir yer yaz, *Enter*'a bas.", "Where is the first scene? Write a place, like *Kitchen, night*, and press *Enter*.");
        if (on !== scene) to = scene.to;
      } else {
        text = this.d.bar() ? l(`Aşağıdan *Sahne*'ye ${press}, yanına bir yer yaz.`, `Now ${press} *Scene* below and write a place beside it.`) : l("*##* ve bir yer yaz, *Enter*'a bas.", "Write *##* and a place, press *Enter*.");
        button = "scene";
      }
    } else if (!said.length || (said.length === 1 && on === said[0]) || (!said.length && speakerOf(state))) {
      if (speakerOf(state)) text = l("Ne diyor? Yaz, *Enter*'a bas: söz ötekine geçer.", "What do they say? Write it and press *Enter*: the other one answers.");
      else {
        const who = cast[0].name;
        const loose = on?.cls === "prose" && head > scene.to;
        text = this.d.bar()
          ? loose
            ? l(`Kimin sözü bu? Aşağıdan adına ${press}.`, `Whose words are these? Now ${press} their name below.`)
            : l(`Kim konuşuyor? Aşağıdan adına ${press}.`, `Who speaks? Now ${press} their name below.`)
          : l(`Kim konuşuyor? Adını ve iki nokta yaz: *${who}:*`, `Who speaks? Write the name and a colon: *${who}:*`);
        button = cast[0].alias;
        if (head < scene.from) to = Math.min(scene.to + 1, state.doc.length);
      }
    } else {
      if (said.length > 2) return this.quit();
      this.button = "";
      text = l("İşte oyunun başladı, böyle sürer. Kaydetmeyi düşünme, kendiliğinden olur.", "Your play has begun, and goes on like this. Don't think of saving: it saves itself.");
      does.push({ label: l("Tamam", "All right"), run: this.quit });
    }
    this.button = button;
    if (to !== null) does.push({ label: l("Oraya git", "Go there"), run: go(to) });
    if (!said.length || said.length === 1 && on === said[0]) does.push({ label: l("Atla", "Skip"), run: this.quit });
    ask(view, Math.min(state.doc.lineAt(to ?? head).to + 1, state.doc.length), { text, does });
  };

  /// On to the first scene, the line left empty under the names gone.
  private toScene = () => {
    const view = this.d.view();
    const { doc, selection } = view.state;
    const line = doc.lineAt(selection.main.head);
    const spare = line.number > 1 && line.number < doc.lines && !line.text.trim() && doc.line(line.number - 1).text.trim() && !doc.line(line.number + 1).text.trim();
    const at = currentView(view.state)!.blocks.find((b) => b.cls === "scene")!.to;
    const cut = spare ? line.to + 1 - line.from : 0;
    view.dispatch({ changes: cut ? { from: line.from, to: line.to + 1 } : [], selection: { anchor: at - cut }, userEvent: "delete", scrollIntoView: true });
    view.focus();
  };
}
