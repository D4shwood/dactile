// The first play of one's own, with a hand in it. What goes where is asked for
// a thing at a time in a box under the line, from the title to the first thing
// done on the stage; where they are is read from the page, so they may go in
// any order. Then a box points at each part of the screen they will use.
import { insertNewline } from "@codemirror/commands";
import type { EditorView } from "@codemirror/view";
import type { Block } from "./api";
import { enter, isStale, speakerOf } from "./dakt";
import { type Asked, ask, unask } from "./hint";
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

/// A part of the screen, pointed at.
export interface Spot extends Asked {
  /// Its selector.
  at: string;
}

const PARTS: [string, string, string][] = [
  ["[data-tour=bar]", "Yazmak yerine *basabilirsin*: kişilerin, yönerge ve yeni sahne burada.", "You can *press* instead of writing: your characters, a direction and a new scene are here."],
  ["nav.scene-list", "Sahnelerin burada durur. *Tıkla*, oraya git; *sürükle*, yerini değiştir.", "Your scenes stand here. *Click* to go to one, *drag* to move it."],
  ["[data-tour=people]", "Kim kimdir, kim ne kadar konuşur: *kişilerin* burada.", "Who is who, and how much they say: your *characters* are here."],
  ["[data-tour=pdf]", "Oyununun *kâğıttaki* hâli. Basınca açılır, oradan yazdırırsın.", "Your play *on paper*. Press to open it, and print from there."],
  ["[data-tour=share]", "Arkadaşına *bağlantı* gönder: okusun ya da seninle birlikte yazsın.", "Send a friend a *link*: to read it, or to write it with you."],
  ["[data-tour=home]", "Bütün *oyunlarına* buradan dönersin. Kaydetmeyi düşünme, kendiliğinden olur.", "Back to all your *plays*. Don't think of saving: it saves itself."],
];

/// How long nothing is written before it is offered to be.
const LONG = 12_000;
/// How long nothing is written before the screen is shown: never in the
/// middle of a line.
const REST = 2_000;

export class Beginning {
  /// The button of the writing bar that is asked for.
  button = $state("");
  /// The part of the screen pointed at.
  spot = $state.raw<Spot | null>(null);
  private over = false;
  private tour: [string, string, string][] | null = null;
  private soon: ReturnType<typeof setTimeout> | undefined;
  /// The text last looked at; whether it has stood so for long.
  private seen = "";
  private stuck = false;
  private clock: ReturnType<typeof setTimeout> | undefined;
  /// Nothing done on the stage, and that is all right.
  private passed = false;

  constructor(
    private d: {
      view: () => EditorView;
      tr: boolean;
      /// The writing bar is there.
      bar: () => boolean;
    },
  ) {}

  stop = () => {
    this.over = true;
    this.spot = null;
    clearTimeout(this.soon);
    clearTimeout(this.clock);
  };
  quit = () => {
    this.stop();
    this.button = "";
    this.d.view().dispatch({ effects: unask });
    this.d.view().focus();
  };

  look = () => {
    clearTimeout(this.soon);
    this.soon = setTimeout(this.now, 0);
  };

  private l = (t: string, e: string) => (this.d.tr ? t : e);

  /// What is asked for is all there: the screen next, once they rest.
  private rests = () => {
    this.button = "";
    this.d.view().dispatch({ effects: unask });
    clearTimeout(this.clock);
    this.clock = setTimeout(() => (this.d.view().hasFocus ? this.around() : this.rests()), REST);
  };
  /// Around the screen, its parts that are there.
  private around = () => {
    const there = (at: string) => !!document.querySelector(at)?.getClientRects().length;
    this.tour = PARTS.filter(([at]) => there(at));
    this.show(0);
  };
  private show(n: number) {
    const part = this.tour?.[n];
    if (!part || this.over) return this.quit();
    const last = n === this.tour!.length - 1;
    this.spot = {
      at: part[0],
      text: this.l(part[1], part[2]),
      count: `${n + 1} / ${this.tour!.length}`,
      does: last
        ? [{ label: this.l("Tamam, yazıyorum", "All right, I'm writing"), run: this.quit }]
        : [
            { label: this.l("Devam", "Next"), run: () => this.show(n + 1) },
            { label: this.l("Atla", "Skip"), run: this.quit },
          ],
    };
  }

  /// The example written for them, as they would have.
  private writes = (words: string, at: number | null) => {
    const view = this.d.view();
    const head = at ?? view.state.selection.main.head;
    view.dispatch({ changes: { from: head, insert: words }, selection: { anchor: head + words.length }, userEvent: "input" });
    if (!enter(view)) insertNewline(view);
    view.focus();
  };

  private now = () => {
    if (this.over || this.tour) return;
    const view = this.d.view();
    const { state } = view;
    const v = currentView(state);
    if (!v || isStale(state)) return;
    const { l } = this;
    const all = state.doc.toString();
    if (all !== this.seen) {
      this.seen = all;
      this.stuck = false;
      clearTimeout(this.clock);
      this.clock = setTimeout(() => ((this.stuck = true), this.look()), LONG);
    }
    const { head } = state.selection.main;
    const { blocks } = v;
    const on = blockAt(v, head);
    const words = (b: Block | null | undefined) => (b ? state.sliceDoc(Math.max(b.from, ...b.marks.filter((m) => ["sign", "key", "name"].includes(m.cls) && m.from === b.from).map((m) => m.to)), b.to).trim() : "");
    const title = blocks.find((b) => b.cls === "title");
    const scene = blocks.find((b) => b.cls === "scene");
    const said = blocks.filter((b) => b.cls === "line" && words(b));
    const left = said.filter((b) => b !== on);
    const done = blocks.some((b) => b !== on && ((b.cls === "direction" && /\p{L}/u.test(words(b))) || (b.cls === "line" && /\(.*\p{L}.*\)/u.test(words(b)))));
    const body = blocks.at(-1)!;
    /// The line is theirs to write on, empty but for the name Enter gave.
    const line = state.doc.lineAt(head);
    const free = !words(on) || !line.text.trim();

    let n: number;
    let text: string;
    /// What would be written here.
    let example = "";
    this.button = "";
    const does: Asked["does"] = [];
    /// Where it belongs, if the cursor isn't there.
    let to: number | null = null;
    if (!words(title) || on === title) {
      n = 1;
      text = l("Oyununun adı ne? Yaz, *Enter*'a bas. Sonra değiştirebilirsin.", "What is your play called? Write it and press *Enter*. You can change it later.");
      if (!words(title)) example = l("Kar Masalı", "A Tale of Snow");
      if (on !== title && head > (blocks[0]?.to ?? 0)) to = 0;
    } else if (new Set(left.map((b) => b.alias)).size > 1 || left.length > 3) {
      if (done || this.passed || left.length > 7) return this.rests();
      n = 6;
      text = l("Biri bir şey mi yapıyor, bir ses mi geliyor? *Parantez içinde* yaz: *(Kapı çalar.)*", "Does somebody do something, is there a sound? Write it *in parentheses*: *(A knock at the door.)*");
      example = l("(Kapı çalar.)", "(A knock at the door.)");
      if (this.d.bar()) this.button = "direction";
      does.push({ label: l("Şimdi değil", "Not now"), run: () => ((this.passed = true), this.look()) });
    } else if (headingOf(line.text)) [n, text] = [2, l("*Enter*'a bas, sahnen açılsın.", "Press *Enter*, and there is your scene.")];
    else if (scene && on === scene && !left.length) {
      n = 3;
      text = l("Burası neresi? *Mutfak, gece* gibi bir yer yaz, *Enter*'a bas.", "Where is this? Write a place, like *Kitchen, night*, and press *Enter*.");
      if (!words(scene)) example = l("Mutfak, gece", "Kitchen, night");
    } else if (left.length) {
      n = 5;
      text = l("Kim cevap veriyor? Yine adını yaz, iki nokta koy: *Ece: Sen uyudun mu?*", "Who answers? Again the name and a colon: *Ece: Did you sleep?*");
      if (speakerOf(state) && on && words(on)) text = l("*Enter*'a bas, söz ötekine geçsin.", "Press *Enter*, and it is the other's turn.");
      example = l("Ece: Sen uyudun mu?", "Ece: Did you sleep?");
    } else if (scene) {
      n = 4;
      text = speakerOf(state)
        ? l("Ne diyor? Yaz, sonra *Enter*'a bas.", "What do they say? Write it, then press *Enter*.")
        : l("Kim konuşuyor? Adını yaz, iki nokta koy, sözünü yaz: *Deniz: Uyumadın mı?*", "Who speaks? Write the name, a colon and the words: *Deniz: Still awake?*");
      example = speakerOf(state) ? l("Uyumadın mı?", "Still awake?") : l("Deniz: Uyumadın mı?", "Deniz: Still awake?");
    } else {
      n = 2;
      text = l("Bildiğin gibi yaz, gerisini Dactile dizer. *Sahne 1* yazıp *Enter*'a basarak başla.", "Write as you would anywhere; Dactile sets it out. Begin with *Scene 1* and *Enter*.");
      example = l("Sahne 1", "Scene 1");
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
    if (this.stuck && example && (free || to !== null)) does.push({ label: l("Benim yerime yaz", "Write it for me"), run: () => this.writes(example, to) });
    does.push({ label: l("Atla", "Skip"), run: this.quit });
    ask(view, Math.min(state.doc.lineAt(to ?? head).to + 1, state.doc.length), { text, count: `${n} / 6`, does });
  };
}
