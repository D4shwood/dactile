import test from "node:test";
import assert from "node:assert/strict";
import { doubts } from "../src/lib/doubts.ts";

const person = (name: string, lines: number) => ({ name, alias: name, lines, sample: "", not_character: false, merged: null as string | null });

test("a sound and a name written two ways are asked about, two people are not", () => {
  const people = [person("NİL", 5), person("KEREM", 6), person("SES", 2), person("NIL", 1), person("ALİ", 4), person("ALP", 4)];
  assert.deepEqual(doubts(people), [
    { kind: "nobody", i: 2 },
    { kind: "same", from: 3, into: 0 },
  ]);
  people[3].merged = "NİL";
  people[2].not_character = true;
  assert.deepEqual(doubts(people), []);
});
