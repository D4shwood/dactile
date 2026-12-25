// The writer's keys (shortcuts.ts). Run: `npm test` in app/.
import { test } from "node:test";
import assert from "node:assert/strict";
import { shortcut, taken, type Press } from "../src/lib/shortcuts.ts";

const press = (key: string, held: Partial<Press> = {}) =>
  shortcut({ key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...held });

test("typing asks for nothing", () => {
  for (const k of ["n", "i", "0", "'", "Escape", "Enter"]) assert.equal(press(k), undefined);
});

test("function keys, and Ctrl+F1 for the ribbon", () => {
  assert.equal(press("F5"), "build");
  assert.equal(press("F1"), "keys");
  assert.equal(press("F1", { ctrlKey: true }), "fold");
});

test("Ctrl and Cmd are the same", () => {
  assert.equal(press("o", { ctrlKey: true }), "cast");
  assert.equal(press("o", { metaKey: true }), "cast");
});

test("notes: the panel, its list, and one here", () => {
  assert.equal(press("n", { ctrlKey: true }), "notes");
  assert.equal(press("N", { ctrlKey: true, shiftKey: true }), "notes-list");
  assert.equal(press("n", { altKey: true }), "note-here");
  assert.equal(press("N", { altKey: true, shiftKey: true }), "note-here");
});

test("Alt+I opens the cover on either keyboard", () => {
  for (const k of ["i", "ı", "I", "İ"]) assert.equal(press(k, { altKey: true }), "cover");
});

test("AltGr, which comes as Ctrl+Alt, types and does nothing else", () => {
  for (const k of ["n", "i", "e", "'"]) assert.equal(press(k, { ctrlKey: true, altKey: true }), undefined);
});

test("the editor's own keys give way to these, and only to these", () => {
  for (const k of ["Mod-u", "Mod-i", "Mod-g"]) assert.equal(taken(k), true, k);
  for (const k of ["Mod-z", "Mod-a", "Mod-f", "Mod-Enter", "Shift-Mod-k", "Enter", undefined]) assert.equal(taken(k), false, k);
});
