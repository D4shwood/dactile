import test from "node:test";
import assert from "node:assert/strict";
import { closing, codeIn, headingOf, inMacro } from "../src/lib/asTyped.ts";

const words = (t: string) => {
  const h = headingOf(t);
  return h && [h.kind, t.slice(h.from, h.to), t.slice(h.end)];
};

test("a heading's words are told from its mark and its id", () => {
  assert.deepEqual(words("#sahne Vagon %@k3"), ["scene", "Vagon", " %@k3"]);
  assert.deepEqual(words("#sahne "), ["scene", "", ""]);
  assert.deepEqual(words("#sahne %@k3"), ["scene", "", "%@k3"]);
  assert.deepEqual(words("#perde Yüzde 5\\%@ev"), ["act", "Yüzde 5\\%@ev", ""]);
  assert.deepEqual(words("\\sahne[Vagon] %@k1"), ["scene", "Vagon", " %@k1"]);
  assert.equal(words("#sah"), null);
  assert.equal(words("\\ad Selam"), null);
});

test("a macro's name and braces are code, its words are not", () => {
  const t = "Bir \\dipnot{iki 5\\%} üç";
  assert.deepEqual(codeIn(t).map(([a, b]) => t.slice(a, b)), ["\\dipnot", "{", "\\", "}"]);
});

test("what is typed in a macro stays as typed", () => {
  for (const t of ["\\", "\\dip", "\\dipnot{bir", "\\coverstyle{title}", "a \\sahne["]) assert.ok(inMacro(t), t);
  for (const t of ["", "bir", "\\ad bir", "\\ad \\ic{gül", "\\action{Kar", "\\ic{gülerek}", "\\dipnot{bir} iki"]) assert.ok(!inMacro(t), t);
});

test("the brace that closes", () => {
  assert.equal(closing("a{b}\\}c}d", 0), 7);
  assert.equal(closing("abc", 0), -1);
});
