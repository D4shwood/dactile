import assert from "node:assert/strict";
import { test } from "node:test";
import { fileName } from "../src/lib/paths.ts";

test("a file's name is read from Linux's path and from Windows's", () => {
  assert.equal(fileName("/ev/Oyunlar/kar.pdf"), "kar.pdf");
  assert.equal(fileName("/ev/a\\b.pdf"), "a\\b.pdf");
  assert.equal(fileName("C:\\Users\\Ada\\Oyunlar\\kar.pdf"), "kar.pdf");
  assert.equal(fileName("\\\\ev\\ortak\\kar.pdf"), "kar.pdf");
  assert.equal(fileName("kar.pdf"), "kar.pdf");
});
