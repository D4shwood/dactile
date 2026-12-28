// The keys of the notes' list, the same in both looks and in Dactile Light:
// the arrows move, u applies, g its part, U all.
import type { NoteCard } from "./api";

export interface NoteDeeds {
  shown: NoteCard[];
  picked: number | null;
  /// One who only reads the play: moves and replies, nothing more.
  reader: boolean;
  pick: (i: number) => void;
  set: (i: number, state: string) => void;
  fix: (i: number) => void;
  fixMany: (which: number[]) => void;
  reply: (i: number) => void;
  draft: () => void;
  back: () => void;
}

/// The notes that suggest a change still to be made.
export const fixable = (list: NoteCard[]) => list.filter((c) => c.fixable && c.state === "open");

export function noteKeys(e: KeyboardEvent, d: NoteDeeds) {
  if (e.ctrlKey || e.altKey || e.metaKey) return;
  const { shown, reader } = d;
  const at = shown.findIndex((c) => c.i === d.picked);
  const c = shown[at];
  const step = (by: number) => {
    const next = shown[Math.max(0, Math.min(shown.length - 1, at + by))];
    if (next) d.pick(next.i);
  };
  const all = fixable(shown);
  const acts: Record<string, () => void> = {
    ArrowUp: () => step(-1),
    ArrowDown: () => step(1),
    PageUp: () => step(-8),
    PageDown: () => step(8),
    Home: () => shown[0] && d.pick(shown[0].i),
    End: () => shown.length && d.pick(shown[shown.length - 1].i),
    Escape: d.back,
    Enter: d.back,
    n: d.draft,
    U: () => !reader && all.length && d.fixMany(all.map((x) => x.i)),
  };
  if (c) acts.r = () => d.reply(c.i);
  if (c && !reader) {
    acts.u = () => c.fixable && c.state === "open" && d.fix(c.i);
    acts.g = () => {
      const part = all.filter((x) => x.group === c.group);
      if (part.length) d.fixMany(part.map((x) => x.i));
    };
    acts.a = () => d.set(c.i, c.archived ? "unarchive" : "archive");
    acts.h = () => d.set(c.i, c.state === "hidden" ? "open" : "hidden");
    acts[" "] = () => d.set(c.i, c.state === "done" ? "open" : "done");
  }
  const act = acts[e.key];
  if (act) {
    e.preventDefault();
    e.stopPropagation();
    act();
  }
}
