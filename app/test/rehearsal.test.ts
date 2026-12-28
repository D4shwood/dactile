import test from "node:test";
import assert from "node:assert/strict";
import { LAST, OPENS, answered, asks, beat, playedIn, theirs, type Said } from "../src/lib/rehearsal.ts";

/// The play as the screen has it: a block a line.
function read(text: string) {
  let at = 0;
  const blocks = text.split("\n").map((line) => {
    const from = at;
    at += line.length + 1;
    const name = /^\\(\p{L}+) ?/u.exec(line)?.[1] ?? null;
    const cls = line.startsWith("#") ? "scene" : name === "action" ? "direction" : name ? "line" : "text";
    return { from, to: from + line.length, cls, marks: [], alias: cls === "line" ? name : null, number: null };
  });
  return { blocks };
}
const source = (said: Said[]) => said.map((s) => (s.who ? `\\${s.who} ${s.text}` : `\\action{${s.text}}`)).join("\n") + "\n";

for (const [tr, writes, place, how] of [
  [true, ["\\ba Geldim.", "\\ce Bendim.", "\\action{Baran durur.}", "#sahne ışıklı bir iskele.", "\\ba \\ic{gülerek} Islandım."], "Işıklı bir iskele", "gülerek"],
  [false, ["\\ba I'm here.", "\\ce It was me.", "\\action{Baran waits.}", "#scene a pier", "\\ba \\ic{laughing} I'm wet."], "A pier", "laughing"],
] as const)
  test(`the rehearsal is played to its end, ${tr ? "in Turkish" : "in English"}`, () => {
    let text = "";
    const all = () => theirs(read(text), text, tr);
    assert.equal(playedIn(text, tr), -1);
    for (let n = 0; n <= LAST; n++) {
      text += source(beat(n, tr, all()));
      assert.equal(playedIn(text, tr), n);
      if (n === LAST) break;
      // A name alone, or somebody else's line, answers nothing.
      const who = OPENS[n];
      assert.equal(answered(n, read(text + (who ? `\\${who} ` : "")), text + (who ? `\\${who} ` : ""), tr), null);
      assert.equal(answered(n, read(text + "\\ad Hm.\n"), text + "\\ad Hm.\n", tr), null);
      text += writes[n] + "\n";
      assert.ok(answered(n, read(text), text, tr));
    }
    assert.ok(text.includes(place + ". "));
    assert.ok(text.includes(how));
    // The first words are the last ones.
    assert.equal(text.split(writes[0].slice(4)).length, 3);
  });

test("Ada hears how the first line was said", () => {
  const ada = (first: string) => beat(1, true, { first, place: "", how: "" })[0].text;
  assert.match(ada("Kim o?"), /Soruları/);
  assert.match(ada("Buradayım."), /Kısa/);
  assert.match(ada("bir iki üç dört beş altı yedi sekiz dokuz on on bir on iki"), /Nefes/);
  assert.match(ada("Ben geldim ama geç."), /Sen mi ekledin/);
});

test("a phone is told of no key it hasn't got", () => {
  for (let n = 0; n <= LAST; n++)
    for (const tr of [true, false]) {
      const { text } = asks(n, tr, true, { speaker: "ba", line: "" });
      assert.doesNotMatch(text, /Tab\b|F5|\(\(|#/);
    }
});
