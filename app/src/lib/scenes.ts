// The scenes as the list and the strip show them: how long each runs, the colour it
// wears, and where in a play its writer left off.

/// The colours a scene can wear (core's `SCENE_COLORS`), and their names.
export const SCENE_COLORS: [string, string, string][] = [
  ["red", "Kırmızı", "Red"],
  ["orange", "Turuncu", "Orange"],
  ["yellow", "Sarı", "Yellow"],
  ["green", "Yeşil", "Green"],
  ["teal", "Camgöbeği", "Teal"],
  ["blue", "Mavi", "Blue"],
  ["purple", "Mor", "Purple"],
  ["pink", "Pembe", "Pink"],
];

/// Without one chosen, the colours come round in this order: no two alike
/// side by side.
const ROUND = ["blue", "orange", "purple", "green", "pink", "teal", "red", "yellow"];

/// The colour the play's `i`th scene wears, as a CSS value.
export const sceneColor = (chosen: string, i: number) => `var(--scene-${chosen || ROUND[i % ROUND.length]})`;

/// "45 sn", "6 dk".
export const sayTime = (secs: number, tr: boolean) =>
  secs < 60 ? `${secs} ${tr ? "sn" : "s"}` : `${Math.round(secs / 60)} ${tr ? "dk" : "min"}`;

// ------------------------------------------------------ where one left off

/// Kept on this device alone: each writer of a shared play has their own.
const KEY = "dactile:places";
const MOST = 60;

function places(): [string, number][] {
  try {
    const got = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(got) ? got : [];
  } catch {
    return [];
  }
}

export const placeIn = (path: string): number | null => places().find(([p]) => p === path)?.[1] ?? null;

export function keepPlace(path: string, at: number) {
  try {
    localStorage.setItem(KEY, JSON.stringify([[path, at], ...places().filter(([p]) => p !== path)].slice(0, MOST)));
  } catch {
    // No storage (a private window): the play opens at its first line.
  }
}
