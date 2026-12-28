// The cover's looks: a step or a press gives what the class knows.
import { test } from "node:test";
import assert from "node:assert/strict";
import { CLASS_LOOK, SIZES, stepSize, turnFace } from "../src/lib/coverLooks.ts";

test("a size steps by one and stops at the ends", () => {
  assert.equal(stepSize("normal", 1), "large");
  assert.equal(stepSize("tiny", -1), "tiny");
  assert.equal(stepSize("Huge", 1), "Huge");
  // The same size as Huge on the cover.
  assert.equal(stepSize("huge", -1), "LARGE");
});

test("faces go on and off, italic and small capitals one at a time", () => {
  assert.equal(turnFace("normal", "bold"), "bold");
  assert.equal(turnFace("bold", "bold"), "normal");
  assert.equal(turnFace("smallcaps", "bold"), "boldsmallcaps");
  assert.equal(turnFace("boldsmallcaps", "italic"), "bolditalic");
  assert.equal(turnFace("bolditalic", "italic"), "bold");
  assert.equal(turnFace("italic", "italic"), "normal");
});

test("the class's own looks are ones that can be picked", () => {
  for (const [part, k] of Object.entries(CLASS_LOOK)) {
    assert.ok(SIZES.includes(k.size), part);
    assert.ok(["left", "center", "right"].includes(k.align), part);
  }
});
