// The corkboard's threads: each a string of points that hangs from two
// pins, swings when a card is moved or a hand goes by, and can be taken
// hold of. The points move by Verlet integration; nothing runs while all of
// them hang still.

export type Point = { x: number; y: number };
/// A card's four corners on the wall, turned as it hangs.
export type Corners = Point[];

const LINKS = 18;
const STEP = 1 / 60;
const FALL = 1500 * STEP * STEP;
const DRAG = 0.982;
/// Slower than this for a while and it hangs still, in pixels a step.
const STILL = 0.02;

export class Rope {
  pts: { x: number; y: number; ox: number; oy: number }[] = [];
  /// Taken hold of: which point, and where the hand is.
  held: { i: number; at: Point } | null = null;
  private long: number;
  private calm = 0;

  constructor(
    readonly key: string,
    public a: Point,
    public b: Point,
  ) {
    this.long = this.wants();
    for (let i = 0; i <= LINKS; i++) {
      const t = i / LINKS;
      const x = a.x + (b.x - a.x) * t;
      const y = a.y + (b.y - a.y) * t + 4 * t * (1 - t) * 20;
      this.pts.push({ x, y, ox: x, oy: y });
    }
  }

  /// As long as the pins are apart, and some to hang by.
  private wants() {
    return Math.hypot(this.b.x - this.a.x, this.b.y - this.a.y) * 1.025 + 12;
  }

  get still() {
    return this.calm > 30 && !this.held;
  }
  wake() {
    this.calm = 0;
  }

  /// Its pins moved: the string is let out or taken in as it follows.
  hang(a: Point, b: Point) {
    if (a.x === this.a.x && a.y === this.a.y && b.x === this.b.x && b.y === this.b.y) return;
    this.a = a;
    this.b = b;
    this.wake();
  }

  step() {
    const { pts, held } = this;
    this.long += (this.wants() - this.long) * 0.2;
    let most = 0;
    for (const p of pts) {
      const vx = (p.x - p.ox) * DRAG;
      const vy = (p.y - p.oy) * DRAG;
      p.ox = p.x;
      p.oy = p.y;
      p.x += vx;
      p.y += vy + FALL;
    }
    const link = this.long / LINKS;
    for (let n = 0; n < 24; n++) {
      this.pin();
      for (let i = 0; i < LINKS; i++) {
        const p = pts[i];
        const q = pts[i + 1];
        const dx = q.x - p.x;
        const dy = q.y - p.y;
        const d = Math.hypot(dx, dy) || 1;
        // A string pulls; it does not push.
        if (d <= link) continue;
        const f = (d - link) / d / 2;
        p.x += dx * f;
        p.y += dy * f;
        q.x -= dx * f;
        q.y -= dy * f;
      }
    }
    this.pin();
    for (const p of pts) most = Math.max(most, Math.abs(p.x - p.ox), Math.abs(p.y - p.oy));
    this.calm = most < STILL && !held ? this.calm + 1 : 0;
  }

  private pin() {
    const { pts, a, b, held } = this;
    Object.assign(pts[0], a);
    Object.assign(pts[LINKS], b);
    if (held) Object.assign(pts[held.i], held.at);
  }

  /// Left to hang at once, without the swinging.
  settle() {
    for (let n = 0; n < 500 && !this.still; n++) {
      this.step();
      for (const p of this.pts) {
        p.ox += (p.x - p.ox) * 0.15;
        p.oy += (p.y - p.oy) * 0.15;
      }
    }
    this.calm = 31;
  }

  /// A hand going by at `at`, by so much.
  brush(at: Point, dx: number, dy: number) {
    const push = (n: number) => Math.max(-6, Math.min(6, n * 0.35));
    for (const p of this.pts.slice(1, -1)) {
      const near = 1 - Math.hypot(p.x - at.x, p.y - at.y) / 22;
      if (near <= 0) continue;
      p.ox -= push(dx) * near;
      p.oy -= push(dy) * near;
      this.wake();
    }
  }

  /// The point nearest `at`, and how far the string is from it, what `hid`
  /// covers left out.
  near(at: Point, hid: Corners[]): { i: number; far: number } {
    let best = { i: 1, far: Infinity };
    for (let i = 0; i < LINKS; i++) {
      const p = this.pts[i];
      const q = this.pts[i + 1];
      const dx = q.x - p.x;
      const dy = q.y - p.y;
      const t = Math.max(0, Math.min(1, ((at.x - p.x) * dx + (at.y - p.y) * dy) / (dx * dx + dy * dy || 1)));
      const c = { x: p.x + dx * t, y: p.y + dy * t };
      const far = Math.hypot(c.x - at.x, c.y - at.y);
      if (far < best.far && !hid.some((h) => within(c, h))) best = { i: Math.max(1, Math.min(LINKS - 1, i + Math.round(t))), far };
    }
    return best;
  }

  /// Where its words go: the point nearest its middle that is over no card.
  middle(cards: Corners[]): Point {
    const mid = LINKS / 2;
    for (let n = 0; n < mid - 1; n++)
      for (const i of [mid - n, mid + n]) if (!cards.some((c) => within(this.pts[i], c, 14))) return this.pts[i];
    return this.pts[mid];
  }

  trace(g: CanvasRenderingContext2D) {
    const { pts } = this;
    g.beginPath();
    g.moveTo(pts[0].x, pts[0].y);
    for (let i = 1; i < LINKS; i++) g.quadraticCurveTo(pts[i].x, pts[i].y, (pts[i].x + pts[i + 1].x) / 2, (pts[i].y + pts[i + 1].y) / 2);
    g.lineTo(pts[LINKS].x, pts[LINKS].y);
  }
}

/// `p` is on the card, or as near it as `by`.
export function within(p: Point, c: Corners, by = 0): boolean {
  return c.every((a, i) => {
    const b = c[(i + 1) % c.length];
    return ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / Math.hypot(b.x - a.x, b.y - a.y) >= -by;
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

export interface Drawn {
  rope: Rope;
  color: string;
  words: string;
  faint: boolean;
  /// The cards it passes behind.
  behind: Corners[];
}

/// Every thread on `g`, whose transform is already the wall's; on cork as
/// spun string with its shadow, on the plain wall as a line.
export function draw(g: CanvasRenderingContext2D, all: Drawn[], look: { cork: boolean; font: string; ink: string; ground: string; cards: Corners[]; view: DOMRect }) {
  g.lineCap = g.lineJoin = "round";
  for (const { rope, color, faint, behind } of all) {
    g.save();
    g.globalAlpha = faint ? 0.18 : 1;
    if (behind.length) {
      // All of the wall but those cards. One at a time: two may overlap.
      for (const c of behind) {
        g.beginPath();
        g.rect(look.view.x, look.view.y, look.view.width, look.view.height);
        c.forEach((p, i) => (i ? g.lineTo(p.x, p.y) : g.moveTo(p.x, p.y)));
        g.closePath();
        g.clip("evenodd");
      }
    }
    const line = (width: number, style: string, dash: number[] = [], shift = 0) => {
      g.lineWidth = width;
      g.strokeStyle = style;
      g.setLineDash(dash);
      g.lineDashOffset = shift;
      g.stroke();
    };
    if (look.cork) {
      g.save();
      g.translate(2, 5);
      rope.trace(g);
      line(6, "rgba(20, 10, 0, 0.12)");
      line(3.4, "rgba(20, 10, 0, 0.22)");
      g.restore();
      rope.trace(g);
      line(3.8, `color-mix(in srgb, ${color} 62%, #1a0c04)`);
      line(2.6, color);
      line(1.6, "rgba(255, 255, 255, 0.2)", [1.2, 3.6]);
      line(2.4, "rgba(30, 8, 0, 0.26)", [1, 3.8], 2.4);
    } else {
      rope.trace(g);
      line(2, color);
    }
    g.restore();
  }
  g.font = look.font;
  g.textAlign = "center";
  g.textBaseline = "middle";
  for (const { rope, words, faint } of all) {
    if (!words) continue;
    const at = rope.middle(look.cards);
    const w = g.measureText(words).width + 16;
    g.globalAlpha = faint ? 0.18 : 1;
    if (look.cork) {
      g.fillStyle = "rgba(20, 10, 0, 0.3)";
      g.fillRect(at.x - w / 2 + 1, at.y - 9, w, 22);
    }
    g.fillStyle = look.cork ? "#fbfaf5" : look.ground;
    g.fillRect(at.x - w / 2, at.y - 11, w, 22);
    g.fillStyle = look.cork ? "#161616" : look.ink;
    g.fillText(words, at.x, at.y + 1);
  }
  g.globalAlpha = 1;
}
