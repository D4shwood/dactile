// Every theme reads: each text colour on what it stands on, in the ready
// themes and in seeds made by chance. Run: `npm test` in app/.
import { test } from "node:test";
import assert from "node:assert/strict";
import { PRESETS, THEMES, WHO, inked, palette, parseSeed, ratio, seedText, type Harmony, type Seed } from "../src/lib/color.ts";

const HARMONIES: Harmony[] = ["mono", "analogous", "complementary", "split", "triadic"];

/// A seed by chance, never close to the last one: somebody may wear one of
/// their own.
function randomSeed(last: Seed | null): Seed {
  let base = Math.floor(Math.random() * 360);
  if (last && Math.abs(base - last.base) < 40) base = (base + 120) % 360;
  const harmony = HARMONIES[Math.floor(Math.random() * HARMONIES.length)];
  const accent = harmony === "mono" ? base : (base + [0, 30, 150, 180, 210][Math.floor(Math.random() * 5)]) % 360;
  return {
    mode: Math.random() < 0.5 ? "dark" : "light",
    base,
    warmth: 0.01 + Math.random() * 0.04,
    accent,
    vivid: 0.08 + Math.random() * 0.1,
    harmony,
    contrast: "normal",
    depth: Math.random() * 0.06,
  };
}

/// Text, what it stands on, the ratio it needs (in high contrast: 7).
const PAIRS: [string, string, number][] = [
  ["--fg", "--page", 4.5],
  ["--muted", "--page", 4.5],
  ["--heading", "--page", 4.5],
  ["--star", "--page", 4.5],
  ["--name-ref", "--page", 4.5],
  ["--warn", "--page", 4.5],
  ["--ok", "--page", 4.5],
  ["--danger", "--page", 4.5],
  ["--danger", "--chrome", 4.5],
  ["--fg", "--selection", 4.5],
  ["--fg", "--marker", 4.5],
  ["--chrome-fg", "--chrome", 4.5],
  ["--chrome-fg", "--chrome-2", 4.5],
  ["--chrome-fg", "--raised", 4.5],
  ["--chrome-muted", "--chrome", 4.5],
  ["--accent-ink", "--chrome", 4.5],
  ["--accent-ink", "--raised", 4.5],
  ...Array.from({ length: WHO }, (_, i) => [`--who-${i}`, "--page", 4.5] as [string, string, number]),
];

function reads(seed: Seed) {
  readsAs(palette(seed), seed.contrast === "high", seedText(seed));
}

function readsAs(p: Record<string, string>, high: boolean, name: string) {
  for (const [fg, bg, want] of PAIRS) {
    const r = ratio(p[fg], p[bg]);
    assert.ok(r >= (high && want >= 4.5 ? 7 : want) - 0.05, `${name}: ${fg} on ${bg} is ${r.toFixed(2)}`);
  }
  assert.ok(ratio(p["--on-claret"], p["--claret"]) >= 4.45, `${name}: text on --claret`);
}

test("the ready themes read", () => {
  for (const [, , , seed] of PRESETS) reads(seed);
});

test("every theme reads as worn, and high in contrast too", () => {
  const chance = Array.from({ length: 200 }, () => randomSeed(null));
  for (const seed of [...[...THEMES, ...PRESETS].map(([, , , s]) => s), ...chance]) {
    readsAs(inked(seed), seed.contrast === "high", seedText(seed));
    readsAs(inked({ ...seed, contrast: "high" }), true, `${seedText(seed)}, high contrast`);
  }
});

test("the mark for where one is shows on every ready page", () => {
  const parts = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
  for (const seed of [...THEMES, ...PRESETS].map(([, , , s]) => s)) {
    const p = inked(seed);
    const [page, marker] = [parts(p["--page"]), parts(p["--marker"])];
    const off = Math.hypot(...page.map((v, i) => v - marker[i]));
    assert.ok(off >= 40, `${seedText(seed)}: the mark is ${off.toFixed(0)} off the page`);
  }
});

test("seeds made by chance read", () => {
  let last: Seed | null = null;
  for (let i = 0; i < 300; i++) {
    last = randomSeed(last);
    reads(last);
    reads({ ...last, contrast: "high" });
  }
});

test("dark themes read down to black, and a light one stops at white", () => {
  for (const [, , , seed] of PRESETS) {
    if (seed.mode !== "dark") continue;
    for (const depth of [-0.15, -0.08, 0.1]) for (const warmth of [0, 0.08]) reads({ ...seed, depth, warmth });
  }
  const black = palette({ ...PRESETS[0][3], mode: "dark", warmth: 0, depth: -0.15 });
  assert.equal(black["--desk"], "#000000");
  assert.equal(parseSeed("light 75 0.014 20 0.130 analogous normal -0.15")?.depth, 0);
  assert.equal(parseSeed("dark 75 0.014 20 0.130 analogous normal -0.15")?.depth, -0.15);
});

test("a seed comes back as it was kept", () => {
  for (const [, , , seed] of PRESETS) assert.deepEqual(parseSeed(seedText(seed)), seed);
  assert.equal(parseSeed("123 dark")?.mode, "dark");
  assert.equal(parseSeed("nonsense"), null);
});
