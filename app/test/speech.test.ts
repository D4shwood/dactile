import assert from "node:assert/strict";
import { test } from "node:test";
import { Text } from "@codemirror/state";
import { speechAt } from "../src/lib/speech.ts";

const at = (text: string, cast = ["ad", "ba", "ce"]) => {
  const pos = text.indexOf("|");
  return speechAt(Text.of(text.replace("|", "").split("\n")), pos, cast);
};

test("the speaker, and who spoke before in the scene", () => {
  const s = at("#sahne Yol\n\\ad Gel.\n\\action{Kar yağar.}\n\\ba Geldim.|\n\n\\end{document}");
  assert.equal(s?.alias, "ba");
  assert.equal(s?.before, "ad");
  assert.equal(s!.name.to - s!.name.from, 3);
});

test("no one from the scene before", () => {
  assert.equal(at("\\ad Gel.\n#sahne Yol\n\\ba Geldim.|")?.before, null);
  assert.equal(at("\\ad Gel.\n\\sahne[Yol][2]\n\\ba Geldim.|")?.before, null);
});

test("not a speaker's line, or one that goes on below", () => {
  assert.equal(at("\\action{Kar.}|"), null);
  assert.equal(at("\\bado girer.|"), null);
  assert.equal(at("Düz yazı.|"), null);
  assert.equal(at("\\ba Geldim|\nve oturdum."), null);
  assert.equal(at("\\ba Geldim. \\ic{güler|"), null);
  assert.equal(at("\\ba Yüzde \\{on.|")?.alias, "ba");
});
