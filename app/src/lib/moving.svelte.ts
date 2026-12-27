// Scenes and acts dragged to another place, as the old board and the new
// look's cards both do it: what is held, where it would go, and the acts
// with their scenes. The move itself is Rust's (structure::relocate).
import type { Card } from "./api";

export class Moving {
  dragging = $state<number | null>(null);
  over = $state<number | null>(null);

  constructor(
    private cards: () => Card[],
    private move: (card: number, to: number) => void,
  ) {}

  /// The acts with their scenes; scenes before the first act go first.
  columns = $derived.by(() => {
    const cols: { act: number | null; scenes: number[] }[] = [];
    this.cards().forEach((c, i) => {
      if (c.act) cols.push({ act: i, scenes: [] });
      else {
        if (!cols.length) cols.push({ act: null, scenes: [] });
        cols[cols.length - 1].scenes.push(i);
      }
    });
    return cols;
  });

  /// Where a card can go: a place from its `places`.
  private can = (to: number) => this.dragging !== null && this.cards()[this.dragging].places.includes(to) && to !== this.dragging;

  /// The place after a column's last scene: before the next act's card, or
  /// after everything.
  endOf = (ci: number) => this.columns[ci + 1]?.act ?? this.cards().length;

  /// Onto an act's card: a scene goes to the act's start, an act before it.
  headTarget = (ci: number) => {
    const col = this.columns[ci];
    if (this.dragging !== null && this.cards()[this.dragging].act) return col.act!;
    return col.scenes[0] ?? this.endOf(ci);
  };

  /// What a card needs to be picked up.
  held = (i: number) => ({
    ondragstart: (e: DragEvent) => {
      this.dragging = i;
      e.dataTransfer?.setData("text/plain", String(i));
    },
    ondragend: () => (this.dragging = this.over = null),
  });

  zone = (at: (e: DragEvent) => number) => ({
    ondragover: (e: DragEvent) => {
      const to = at(e);
      if (this.can(to)) {
        e.preventDefault();
        this.over = to;
      }
    },
    ondragleave: () => (this.over = null),
    ondrop: (e: DragEvent) => {
      e.preventDefault();
      const to = at(e);
      if (this.dragging !== null && this.can(to)) this.move(this.dragging, to);
      this.dragging = this.over = null;
    },
  });

  /// Onto the scene's card at `n` of column `ci`: before it by its first
  /// half, after it by its second; the other side where that one is where
  /// the scene stands. Cards side by side are halved across.
  onCard = (ci: number, n: number, across = false) => (e: DragEvent) => {
    const { scenes } = this.columns[ci];
    const i = scenes[n];
    const after = scenes[n + 1] ?? this.endOf(ci);
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const second = across ? e.clientX > r.left + r.width / 2 : e.clientY > r.top + r.height / 2;
    const [near, far] = second ? [after, i] : [i, after];
    return this.can(near) ? near : far;
  };
}
