import test from "node:test";
import assert from "node:assert/strict";
import { doneIn, says } from "../src/lib/rehearsal.ts";

/// The play as the screen has it: a block a line.
function read(text: string) {
  let at = 0;
  const blocks = text.split("\n").map((line) => {
    const from = at;
    at += line.length + 1;
    const alias = /^\\(\p{L}+) ?/u.exec(line)?.[1] ?? null;
    return { from, to: from + line.length, cls: line.startsWith("#") ? "scene" : alias ? "line" : "text", marks: [], alias, number: null };
  });
  return doneIn({ blocks }, text);
}
const play = (one = "", two = "") =>
  `#sahne Bir\n\\ba Merhaba.\n\\ad Enter'a bas.${one}\n#sahne İki\n\\ce Deniz.${two}\n#sahne Üç\n\\ba Kolay gelsin.`;

test("how far the rehearsal is, is read from the play", () => {
  assert.equal(read(play()), 0);
  // A name alone says nothing yet.
  assert.equal(read(play("\n\\ba ")), 0);
  assert.equal(read(play("\n\\ba Evet.")), 1);
  assert.equal(read(play("\n\\ba Evet.\n\\ce Ben de.")), 2);
  assert.equal(read(play("\n\\ba Evet.", "\n#sahne")), 1);
  // The scene opened first: the rest is not asked for any more.
  assert.equal(read(play("", "\n#sahne Deniz Kıyısı")), 3);
});

test("a phone is told of no key it hasn't got", () => {
  for (const tr of [true, false])
    for (const done of [0, 1, 2, 3, 4] as const) assert.doesNotMatch(says(tr, true, done === 2 ? 1 : done).join(" "), /Tab|F5/);
});
