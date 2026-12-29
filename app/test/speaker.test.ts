// The name a `.dakt` line starts with (speaker.ts). Run: `npm test` in app/.
import { test } from "node:test";
import assert from "node:assert/strict";
import { doubledName, leadLength } from "../src/lib/speaker.ts";

const cast = ["Ada", "Baran"];

test("a name typed after the one Enter wrote is the speaker", () => {
  assert.equal(doubledName("BARAN: BARAN", cast), "Baran");
  assert.equal(doubledName("BARAN: ada", cast), "Ada");
});

test("speech after a name is not a doubled name", () => {
  assert.equal(doubledName("BARAN: Ada, gel", cast), null);
  assert.equal(doubledName("BARAN: BARAN: x", cast), null);
  assert.equal(doubledName("Kar: Baran", cast), null);
});

test("the lead of a line is its name and colon, when the name is in the cast", () => {
  assert.equal(leadLength("BARAN: Gel.", cast), 7);
  assert.equal(leadLength("BARAN: ", cast), 7);
  assert.equal(leadLength("Kar: Gel.", cast), 0);
  assert.equal(leadLength("Gel.", cast), 0);
});
