// The play's cast as the writer keeps it: the panel's rows, a character's
// form, and the changes to the play's shape made from them.
import { untrack } from "svelte";
import { EditorView } from "@codemirror/view";
import { api, type CastEntry, type CharacterForm, type Made } from "./api";
import { currentView } from "./pageView";
import type { Desk } from "./desk";
import { backTo } from "./pointer";

export class PlayCast {
  rows = $state<CastEntry[]>([]);
  others = $state("");
  byLines = $state(false);
  /// A character's form: who (null for a new one), and where its first
  /// line goes when it came from the menu.
  form = $state<{ old: string | null; start: CharacterForm; at: number | null; text: string } | null>(null);

  constructor(private d: Desk) {
    $effect(() => {
      void this.byLines;
      if (untrack(() => d.side) === "cast") void this.refresh();
    });
  }

  private l(t: string, e: string) {
    return this.d.tr ? t : e;
  }

  refresh = async () => {
    const text = this.d.view.state.doc.toString();
    [this.rows, this.others] = await Promise.all([api.cast(text, this.byLines), api.castOthers(text)]);
  };

  open = async (on = this.d.side !== "cast") => {
    this.d.side = on ? "cast" : "";
    this.d.sideMoved();
    if (on) await this.refresh();
  };

  /// Where the cursor is after `c`, a change about it: in its line still,
  /// as far from the end of it.
  private stays(c: Made["change"]) {
    const { doc, selection } = this.d.view.state;
    const head = selection.main.head;
    if (head <= c.from || head >= c.to) return undefined;
    const changes = this.d.view.state.changes({ from: c.from, to: c.to, insert: c.insert });
    const after = changes.apply(doc);
    if (after.lines !== doc.lines) return { anchor: changes.mapPos(head) };
    const was = doc.lineAt(head);
    const now = after.line(was.number);
    return { anchor: Math.max(now.from, now.to - (was.to - head)) };
  }

  /// A change from the cast panel or form: one undo step.
  apply = (m: Made) => {
    const c = m.change;
    this.d.view.dispatch({
      changes: { from: c.from, to: c.to, insert: c.insert },
      selection: m.cursor !== null ? { anchor: m.cursor } : this.stays(c),
      effects: m.cursor !== null ? EditorView.scrollIntoView(m.cursor, { y: "center" }) : [],
      userEvent: "input.cast",
    });
    if (m.message) this.d.say(m.message);
    if (this.d.side === "cast") void this.refresh();
  };

  /// A change to the play's shape, asked of the backend and made in one step;
  /// not when the play changed meanwhile.
  call = async (f: () => Promise<Made | null>) => {
    const view = this.d.view;
    const before = view.state.doc;
    if (!(await this.alone())) return;
    try {
      const m = await f();
      if (m && view.state.doc !== before) this.d.say(this.l("Oyun bu arada değişti; yeniden dene.", "The play changed meanwhile; try again."), true);
      else if (m) this.apply(m);
    } catch (e) {
      this.d.say(String(e), true);
    } finally {
      this.d.live?.done();
    }
  };

  /// Written live, together: a change to the play's shape (scenes moved,
  /// a character renamed) is made with the others waiting a moment, or
  /// their typing meanwhile lands in the wrong place.
  alone = async () => {
    const live = this.d.live;
    if (!live || (await live.alone())) return true;
    this.d.say(this.l("Şu an başkası sahneleri düzenliyor; birazdan yeniden dene.", "Someone else is rearranging scenes; try again in a moment."), true);
    return false;
  };

  add = (at: number | null = null) => {
    if (this.d.locked) return;
    this.form = {
      old: null,
      at,
      text: this.d.view.state.doc.toString(),
      start: { name: "", alias: "", full: "", desc: "", star: false, in_table: true, hidden: false },
    };
  };

  edit = (r: CastEntry) => {
    if (this.d.locked) return;
    this.form = {
      old: r.alias,
      at: null,
      text: this.d.view.state.doc.toString(),
      start: {
        name: r.name,
        alias: r.alias,
        full: r.full,
        desc: r.desc,
        star: r.star,
        in_table: r.kind === "cast" || r.kind === "member",
        hidden: r.kind === "hidden",
      },
    };
  };

  /// The form of one known only by alias.
  redo = async (alias: string) => {
    await this.refresh();
    const r = this.rows.find((x) => x.alias === alias);
    if (r) this.edit(r);
  };

  /// The form's answer: null when done, else why not.
  done = async (f: CharacterForm): Promise<string | null> => {
    const cf = this.form!;
    const text = this.d.view.state.doc.toString();
    try {
      const m = cf.old === null ? await api.characterAdd(text, f, cf.at) : await api.characterEdit(text, cf.old, f);
      this.form = null;
      this.apply(m);
      backTo(this.d.view);
      return null;
    } catch (e) {
      return String(e);
    }
  };

  /// A character's first line, picked.
  firstLine = (alias: string) => {
    const view = this.d.view;
    const b = currentView(view.state)?.blocks.find((b) => b.cls === "line" && b.alias === alias);
    if (!b) return this.d.say(this.l(`${alias} henüz konuşmuyor.`, `${alias} hasn't spoken yet.`));
    view.dispatch({ selection: { anchor: b.to }, effects: EditorView.scrollIntoView(b.from, { y: "center" }) });
    backTo(view);
  };
}
