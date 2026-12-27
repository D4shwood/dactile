import assert from "node:assert/strict";
import { test } from "node:test";
import { lineAt, placesOf, type Spots } from "../src/lib/pdf/places.ts";

// Line 10 goes on to the next page; 12 and 14 are on page 2, 12 in two parts.
const spots: Spots = [
  [10, 1, 150, 700, 300, 12],
  [10, 2, 150, 80, 100, 12],
  [12, 2, 150, 110, 60, 12],
  [12, 2, 220, 110, 60, 12],
  [14, 2, 150, 140, 200, 12],
];

test("a line's places, the first one first", () => {
  assert.deepEqual(placesOf(spots, 10).map((p) => p.page), [1, 2]);
  assert.deepEqual(placesOf(spots, 12)[1], { page: 2, x: 220, y: 110, width: 60, height: 12 });
});

test("a line that prints nothing goes to the nearest, sooner the next", () => {
  assert.equal(placesOf(spots, 13)[0].y, 140);
  assert.equal(placesOf(spots, 99)[0].y, 140);
  assert.equal(placesOf(spots, 1)[0].y, 700);
  assert.deepEqual(placesOf([], 1), []);
});

test("the line under a point, or beside it", () => {
  assert.equal(lineAt(spots, 2, 160, 85), 10);
  // The speaker's name, left of the line.
  assert.equal(lineAt(spots, 2, 90, 145), 14);
  assert.equal(lineAt(spots, 2, 160, 800), 14);
  assert.equal(lineAt(spots, 3, 160, 85), null);
});
