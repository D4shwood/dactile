import test from "node:test";
import assert from "node:assert/strict";
import { headingOf, nameOf, pasted } from "../src/lib/natural.ts";

test("a scene and an act are known as people write them", () => {
  const scene = (number: number | null, rest = "") => ({ act: false, number, rest });
  const act = (number: number | null, rest = "") => ({ act: true, number, rest });
  for (const [line, is] of [
    ["Sahne 1", scene(1)],
    ["SAHNE 2", scene(2)],
    ["2. Sahne", scene(2)],
    ["2.SAHNE", scene(2)],
    ["Sahne 2: Mutfak, gece", scene(2, "Mutfak, gece")],
    ["2. Sahne - Mutfak", scene(2, "Mutfak")],
    ["İkinci Sahne", scene(2)],
    ["Sahne II", scene(2)],
    ["Sahne", scene(null)],
    ["I. PERDE", act(1)],
    ["Birinci Perde", act(1)],
    ["Perde 1", act(1)],
    ["Act II", act(2)],
    ["Scene 3 — A kitchen", scene(3, "A kitchen")],
    // Sentences.
    ["Sahne karanlık.", null],
    ["Sahne 2 kişilik.", null],
    ["Perde açılır.", null],
    ["İki sahne var.", null],
    ["Deniz: Sahne 1", null],
  ] as const)
    assert.deepEqual(headingOf(line), is, line);
});

test("a name is a name, and a note isn't", () => {
  for (const s of ["Deniz", "DENİZ", "Ada Yıldız", "Dr. Cem"]) assert.ok(nameOf(s), s);
  assert.equal(nameOf("Deniz"), "DENİZ");
  for (const s of ["Not", "Yer", "Saat 22", "Sonra dedi ki", "deniz", "A", "Sahne 1", "Kapıyı kim açtı"]) assert.equal(nameOf(s), null, s);
});

test("a play pasted from Word is the page's own", () => {
  const colon = pasted("SAHNE 1\nMutfak. Gece.\n\nDeniz:\tUyumadın mı?\nEce: Sen uyudun mu?\nDeniz: (gülerek) Hayır.\n(Işık söner.)\n\n2. Sahne: Bahçe\nEce: Kar yağıyor.\nNot: kar yağacak", []);
  assert.deepEqual(colon, {
    lines: ["## Mutfak. Gece.", "", "DENİZ: Uyumadın mı?", "ECE: Sen uyudun mu?", "DENİZ: (gülerek) Hayır.", "(Işık söner.)", "", "## Bahçe", "", "ECE: Kar yağıyor.", "Not: kar yağacak"],
    names: ["DENİZ", "ECE"],
  });
  const over = pasted("DENİZ\nUyumadın mı?\n\nECE\nSen uyudun mu?\n\nDENİZ\nHayır.", ["ECE"]);
  assert.deepEqual(over?.names, ["DENİZ"]);
  assert.equal(over?.lines.join("\n"), "DENİZ: Uyumadın mı?\n\nECE: Sen uyudun mu?\n\nDENİZ: Hayır.");
  assert.deepEqual(pasted("DENİZ\nBir.\n\nECE\nİki.\n\nDENİZ\nÜç.", [])?.names, ["DENİZ", "ECE"]);
  // Prose, and a piece of a play of the page's own, stay as they are.
  assert.equal(pasted("Bir.\nİki.\nÜç.", []), null);
  assert.equal(pasted("## Mutfak\n\nADA: Bir.\nBARAN: İki.", []), null);
});
