// The rehearsal: the play that shows someone new how Dactile is written in.
// How far they are is read from the play itself, so that leaving it, undoing
// or doing the third thing first is no trouble.
import type { View } from "./api";

/// The first line of the rehearsal's file (core's `templates.rs`).
export const isRehearsal = (text: string) => text.startsWith("% dactile: rehearsal");

/// Its keys are said otherwise, and Tab left out, where there is no keyboard.
export const onPhone = () => matchMedia("(pointer: coarse)").matches;

/// How many scenes it comes with.
const SCENES = 3;

/// What was done last: 0 nothing yet, 1 Baran was given a line, 2 Cem too,
/// 3 a scene was opened.
export function doneIn(view: Pick<View, "blocks">, text: string): 0 | 1 | 2 | 3 {
  const words = (b: View["blocks"][number]) => text.slice(b.from, b.to).replace(/^\s*(\\\p{L}+|#\p{L}+)/u, "").trim();
  const scenes = view.blocks.filter((b) => b.cls === "scene");
  if (scenes.filter(words).length > SCENES) return 3;
  const end = scenes[1]?.from ?? Infinity;
  const first = view.blocks.filter((b) => b.cls === "line" && b.from < end);
  // What Ada asks for is asked in her last line that speaks of Enter.
  const asked = first.map((b) => b.alias === "ad" && words(b).includes("Enter")).lastIndexOf(true);
  const after = first.slice(asked + 1).filter(words);
  if (asked < 0) return 0;
  if (after.some((b) => b.alias === "ce")) return 2;
  return after.some((b) => b.alias === "ba") ? 1 : 0;
}

/// What the line under the page says, one after the other: the first tells
/// what was done, the second what comes next, a while later.
export function says(tr: boolean, phone: boolean, done: 0 | 1 | 2 | 3 | 4): [string, string?] {
  const l = (t: string, e: string) => (tr ? t : e);
  const scene = l(
    "Ada'nın sözünün sonunda iki kez Enter'a bas. Boş satıra #sahne Deniz Kıyısı yaz.",
    "At the end of Ada's line, press Enter twice. On the empty line, write #scene By the Sea.",
  );
  switch (done) {
    case 0:
      return [
        l(
          "Ada'nın son sözünün sonuna tıkla, Enter'a bas, Baran'a bir şey söylet.",
          "Click at the end of Ada's last line, press Enter, and give Baran something to say.",
        ),
      ];
    case 1:
      if (phone) return [l("Oldu, Baran konuştu. Sahne 2'yi oku.", "Done, Baran has spoken. Read on to Scene 2."), scene];
      return [
        l(
          "Oldu, Baran konuştu. Yine Enter'a bas. Bir şey yazmadan, Cem'in adı çıkana kadar Tab'a bas.",
          "Done, Baran has spoken. Press Enter again. Before you write anything, press Tab until Cem's name comes up.",
        ),
      ];
    case 2:
      return [
        l(
          "Oldu. Enter sırayı verir, Tab konuşanı değiştirir. Sahne 2'yi oku.",
          "Done. Enter passes the turn, Tab changes who speaks. Read on to Scene 2.",
        ),
        scene,
      ];
    case 3:
      return [
        l(
          "Oldu, Cem'in denizi var artık. İstersen orada biraz konuşsunlar. Sonra son sahneyi oku.",
          "Done, Cem has the sea at last. Let them talk there a while if you like. Then read the last scene.",
        ),
        phone ? l("PDF'e dokun.", "Tap PDF.") : l("F5'e bas.", "Press F5."),
      ];
    case 4:
      return [l("Oldu, oyunun kâğıtta. Prova bitti.", "Done, your play is on paper. The rehearsal is over.")];
  }
}
