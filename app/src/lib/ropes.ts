// The corkboard's threads. Each is one curve from pin to pin whose two
// middle points sit on springs where the string would hang: a handful of
// sums a frame, whatever its length, and it swings when a card is moved, a
// hand goes by, or it is let go. Nothing runs while all of them hang still.

export type Point = { x: number; y: number };
/// A card's four corners on the wall, turned as it hangs.
export type Corners = Point[];

/// How fast it swings, and how soon that dies down.
const PULL = 9 * 9;
const DRAG = 4.2;
/// The two points draw each other along: a wave goes through.
const ALONG = 30;
const TICK = 1 / 120;
/// Where the string is looked at, from pin to pin.
const SPOTS = Array.from({ length: 21 }, (_, i) => i / 20);

const far = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);

export class Rope {
  /// Taken hold of: how far along, and where the hand is.
  held: { t: number; at: Point } | null = null;
  still = true;
  private c = [
    { x: 0, y: 0, vx: 0, vy: 0 },
    { x: 0, y: 0, vx: 0, vy: 0 },
  ];

  constructor(
    public a: Point,
    public b: Point,
  ) {
    this.settle();
  }

  private get long() {
    return far(this.a, this.b) * 1.03 + 14;
  }

  /// Where the two points hang: under a third and two thirds of the way. A
  /// string straight down has no belly.
  private rest(): [Point, Point] {
    const { a, b, long } = this;
    const d = far(a, b) || 1;
    const sag = Math.sqrt(0.375 * long * (long - d)) * (Math.abs(b.x - a.x) / d) * (4 / 3);
    const on = (t: number) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t + sag });
    return [on(1 / 3), on(2 / 3)];
  }

  /// Its pins moved; it follows.
  hang(a: Point, b: Point) {
    if (!far(a, this.a) && !far(b, this.b)) return;
    this.a = a;
    this.b = b;
    this.still = false;
  }

  hold(t: number, at: Point) {
    // No further than a string that long goes.
    const from = this.at(t);
    let p = at;
    for (let n = 0; n < 12 && far(p, this.a) + far(p, this.b) > this.long * 1.2; n++) p = { x: (p.x * 3 + from.x) / 4, y: (p.y * 3 + from.y) / 4 };
    this.held = { t, at: p };
    this.still = false;
  }
  letGo() {
    this.held = null;
  }

  /// `dt` seconds later.
  step(dt: number) {
    const rest = this.rest();
    const most = this.long * 0.4;
    for (let left = dt; left > 0; left -= TICK) {
      const h = Math.min(TICK, left);
      const off = this.c.map((c, i) => ({ x: c.x - rest[i].x, y: c.y - rest[i].y }));
      this.c.forEach((c, i) => {
        const o = off[i];
        const n = off[1 - i];
        c.vx += (-PULL * o.x - ALONG * (o.x - n.x) - DRAG * c.vx) * h;
        c.vy += (-PULL * o.y - ALONG * (o.y - n.y) - DRAG * c.vy) * h;
        c.x += c.vx * h;
        c.y += c.vy * h;
      });
      if (this.held) this.reach();
    }
    let calm = !this.held;
    this.c.forEach((c, i) => {
      const o = far(c, rest[i]);
      if (o > most) {
        c.x = rest[i].x + ((c.x - rest[i].x) * most) / o;
        c.y = rest[i].y + ((c.y - rest[i].y) * most) / o;
      }
      calm &&= o < 0.3 && Math.hypot(c.vx, c.vy) < 4;
    });
    if (this.held) this.reach();
    if (calm) this.settle();
  }

  /// The curve goes through the hand.
  private reach() {
    const { t, at } = this.held!;
    const p = this.at(t);
    const w = [3 * t * (1 - t) ** 2, 3 * t * t * (1 - t)];
    const all = w[0] ** 2 + w[1] ** 2;
    this.c.forEach((c, i) => {
      c.x += ((at.x - p.x) * w[i]) / all;
      c.y += ((at.y - p.y) * w[i]) / all;
      c.vx = c.vy = 0;
    });
  }

  /// Left to hang at once, without the swinging.
  settle() {
    this.c = this.rest().map((p) => ({ ...p, vx: 0, vy: 0 }));
    this.still = !this.held;
  }

  /// A hand going by at `at`, by so much.
  brush(at: Point, dx: number, dy: number) {
    const n = this.near(at, [], 22);
    if (!n) return;
    const push = (d: number) => Math.max(-14, Math.min(14, d)) * 16 * (1 - n.far / 22);
    this.c.forEach((c, i) => {
      const w = i ? n.t : 1 - n.t;
      c.vx += push(dx) * w;
      c.vy += push(dy) * w;
    });
    this.still = false;
  }

  /// The place `t` of the way along.
  at(t: number): Point {
    const { a, b, c } = this;
    const u = 1 - t;
    const on = (k: "x" | "y") => u * u * u * a[k] + 3 * u * u * t * c[0][k] + 3 * u * t * t * c[1][k] + t * t * t * b[k];
    return { x: on("x"), y: on("y") };
  }

  /// How far along `p` is nearest, within `by` of it; what `hid` covers is
  /// left out.
  near(p: Point, hid: Corners[], by: number): { t: number; far: number } | null {
    const { a, b, c } = this;
    for (const k of ["x", "y"] as const) {
      const all = [a[k], b[k], c[0][k], c[1][k]];
      if (p[k] < Math.min(...all) - by || p[k] > Math.max(...all) + by) return null;
    }
    let best: { t: number; far: number } | null = null;
    let q = a;
    for (const t of SPOTS.slice(1)) {
      const r = this.at(t);
      const [dx, dy] = [r.x - q.x, r.y - q.y];
      const s = Math.max(0, Math.min(1, ((p.x - q.x) * dx + (p.y - q.y) * dy) / (dx * dx + dy * dy || 1)));
      const on = { x: q.x + dx * s, y: q.y + dy * s };
      const d = far(on, p);
      if (d < (best?.far ?? by) && !hid.some((h) => within(on, h))) best = { t: Math.max(0.08, Math.min(0.92, t - (1 - s) / 20)), far: d };
      q = r;
    }
    return best;
  }

  /// Where its words go: the place nearest its middle that is over no card.
  middle(cards: Corners[]): Point {
    for (let n = 0; n < 9; n++)
      for (const t of [SPOTS[10 - n], SPOTS[10 + n]]) {
        const p = this.at(t);
        if (!cards.some((c) => within(p, c, 14))) return p;
      }
    return this.at(0.5);
  }

  /// As an SVG path.
  get path() {
    const p = (q: Point) => `${q.x.toFixed(1)} ${q.y.toFixed(1)}`;
    return `M${p(this.a)}C${p(this.c[0])} ${p(this.c[1])} ${p(this.b)}`;
  }
}

/// `p` is on the card, or as near it as `by`.
export function within(p: Point, c: Corners, by = 0): boolean {
  return c.every((a, i) => {
    const b = c[(i + 1) % c.length];
    return ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / far(a, b) >= -by;
  });
}

/// A card `w` by `h` hung at (x, y), turned by `deg` about its pin.
export function corners(x: number, y: number, w: number, h: number, deg: number, pin: Point): Corners {
  const r = (deg * Math.PI) / 180;
  const [s, c] = [Math.sin(r), Math.cos(r)];
  return [
    [0, 0],
    [w, 0],
    [w, h],
    [0, h],
  ].map(([px, py]) => {
    const dx = px - pin.x;
    const dy = py - pin.y;
    return { x: x + pin.x + dx * c - dy * s, y: y + pin.y + dx * s + dy * c };
  });
}
