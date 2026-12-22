// The PDF viewer's sums (pdf/layout.ts): zoom steps, the page grid, the
// print dialog's numbers. Run: `npm test` in app/.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  MAX_ZOOM,
  MIN_ZOOM,
  Trail,
  centimetres,
  clampZoom,
  fitAcross,
  printProblem,
  screenPages,
  screenStart,
  stepZoom,
} from "../src/lib/pdf/layout.ts";

test("zoom steps from stop to stop, and from between them", () => {
  assert.equal(stepZoom(100, true), 125);
  assert.equal(stepZoom(100, false), 75);
  assert.equal(stepZoom(110, true), 125);
  assert.equal(stepZoom(110, false), 100);
  // At the ends it stays.
  assert.equal(stepZoom(MAX_ZOOM, true), MAX_ZOOM);
  assert.equal(stepZoom(MIN_ZOOM, false), MIN_ZOOM);
  assert.equal(clampZoom(1000), MAX_ZOOM);
  assert.equal(clampZoom(1), MIN_ZOOM);
});

test("two pages side by side, the first alone on its right", () => {
  const g = { columns: 2, rows: 1, offset: 1, single: false };
  // Page 1 sits in the second place: its screen holds it alone.
  assert.equal(screenStart(1, g), 1);
  assert.deepEqual(screenPages(1, 10, g), [1, 1]);
  // Then 2–3, 4–5.
  assert.equal(screenStart(3, g), 2);
  assert.deepEqual(screenPages(2, 10, g), [2, 3]);
  assert.deepEqual(screenPages(10, 10, g), [10, 10]);
});

test("one page at a time moves one page", () => {
  const g = { columns: 2, rows: 2, offset: 0, single: true };
  assert.equal(screenStart(7, g), 7);
});

test("a fit leaves the padding and the gaps out", () => {
  // An A4 page is 595 points wide; at 100 % it is 595 × 96/72 pixels.
  const room = 595 * (96 / 72) + 2 * 16;
  assert.equal(Math.round(fitAcross(room, 595, 1)), 100);
});

test("centimetres from the bottom left", () => {
  assert.equal(centimetres(72, 0), "2.54 0.00");
});

test("the print dialog says what is wrong", () => {
  assert.equal(printProblem(1, 5, 1, 10), "");
  assert.equal(printProblem(null, 5, 1, 10), "first");
  assert.equal(printProblem(1, 11, 1, 10), "last");
  assert.equal(printProblem(6, 5, 1, 10), "order");
  assert.equal(printProblem(1, 5, 0, 10), "copies");
  assert.equal(printProblem(1.5, 5, 1, 10), "first");
});

test("back and forward through the jumps", () => {
  const t = new Trail<number>();
  t.jump(1);
  t.jump(2);
  assert.equal(t.back(3), 2);
  assert.equal(t.back(2), 1);
  assert.equal(t.back(1), undefined);
  assert.equal(t.forward(1), 2);
  // A new jump forgets what lay ahead.
  t.jump(2);
  assert.equal(t.forward(5), undefined);
});
