// Between the play's lines and a PDF Typst made, as `synctex` does it for
// XeLaTeX's: the desktop sends where each line is along with the PDF.

/// A part of a line on a page: the line and the page, from 1, then x, y,
/// width and height in points from the page's top left.
export type Spots = [line: number, page: number, x: number, y: number, w: number, h: number][];

/// Where `line` is; for one that prints nothing, the nearest line that does:
/// the one after it before the one above, as a speaker's name can stand
/// alone over what is said.
export function placesOf(spots: Spots, line: number) {
  let near = Infinity;
  for (const [l] of spots) {
    const [far, least] = [Math.abs(l - line), Math.abs(near - line)];
    if (far < least || (far === least && l > near)) near = l;
  }
  return spots
    .filter(([l]) => l === near)
    .map(([, page, x, y, width, height]) => ({ page, x, y, width, height }));
}

/// The line at a point of a page, or the nearest one: up and down first, so
/// that a speaker's name is its own line's. Null on a page with none.
export function lineAt(spots: Spots, page: number, x: number, y: number): number | null {
  const off = (at: number, from: number, long: number) => Math.max(from - at, at - from - long, 0);
  let best: number | null = null;
  let least = [Infinity, Infinity];
  for (const [line, p, left, top, w, h] of spots) {
    if (p !== page) continue;
    const far = [off(y, top, h), off(x, left, w)];
    if (far[0] < least[0] || (far[0] === least[0] && far[1] < least[1])) {
      best = line;
      least = far;
    }
  }
  return best;
}
