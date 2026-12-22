// What Ctrl+F finds (query.ts): Turkish's i's either way, the user's text
// taken as text. Run: `npm test` in app/.
import { test } from "node:test";
import assert from "node:assert/strict";
import { EditorState } from "@codemirror/state";
import { queryOf, type FindOptions } from "../src/lib/query.ts";

const plain: FindOptions = { text: "", replace: "", caseSensitive: false, wholeWord: false, regexp: false };

/// Where the matches start.
function found(doc: string, o: Partial<FindOptions>): number[] {
  const q = queryOf({ ...plain, ...o });
  const c = q.getCursor(EditorState.create({ doc })) as Iterator<{ from: number }>;
  const at: number[] = [];
  for (let m = c.next(); !m.done; m = c.next()) at.push(m.value.from);
  return at;
}

test("i, ı, I and İ find one another when case doesn't count", () => {
  assert.deepEqual(found("Işık ışık", { text: "ışık" }), [0, 5]);
  assert.deepEqual(found("İnci inci", { text: "inci" }), [0, 5]);
  assert.deepEqual(found("KIŞ kış", { text: "Kış" }), [0, 4]);
});

test("case counts when asked", () => {
  assert.deepEqual(found("Işık ışık", { text: "ışık", caseSensitive: true }), [5]);
});

test("the user's text is text, not a pattern", () => {
  assert.deepEqual(found("a.b axb (ADA)", { text: "a.b" }), [0]);
  assert.deepEqual(found("(ADA) ada", { text: "(ada)" }), [0]);
});

test("a pattern when asked", () => {
  assert.deepEqual(found("a.b axb", { text: "a.b", regexp: true }), [0, 4]);
});

test("whole words alone when asked", () => {
  assert.deepEqual(found("Ada Adana", { text: "ada", wholeWord: true }), [0]);
});

test("a $ in the replacement is put in as it is", () => {
  // The editor reads $ in a pattern's replacement as JavaScript's replace
  // does: what it is given must come out as the user typed it.
  const q = queryOf({ ...plain, text: "fiyat", replace: "$1 $&" });
  assert.equal("fiyat".replace(new RegExp(q.search, "u"), q.replace), "$1 $&");
});
