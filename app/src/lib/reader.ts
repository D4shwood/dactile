// The page is read here, in the window, as each letter is typed (web-wasm/,
// the same Rust the desktop and the server run): what is shown is always of
// the text as it stands, and never a macro waiting for its turn to be read.
// Until it has loaded, or for a play too long for a letter's time, the
// page's view comes a moment later, from the backend (Writer's `refresh`).

import init, { call, set_lang } from "../../web/wasm/dactile_wasm.js";
import type { View } from "./api";

/// Longer than this for one reading, and typing would be felt.
const MOST = 24;

let can = false;
let slow = 0;
let lang = "";

/// The WebAssembly is there to be called; the browser's own commands
/// (web/shim/core.ts) wait for it too. Once: a second start would forget
/// what the first was told.
export const loaded: Promise<unknown> = init().then(() => {
  if (lang) set_lang(lang);
  can = true;
});
loaded.catch((e) => console.warn("the page isn't read in the window", e));

/// The interface's language: the view has words of its own ("Sahne 2").
export function readIn(tr: boolean) {
  lang = tr ? "tr" : "en";
  if (can) set_lang(lang);
}

/// The text's view, now; null when it has to come from the backend. A play
/// in the new format is read by `page`.
export function readNow(text: string, how: "view" | "page" = "view"): View | null {
  if (!can || slow > 3) return null;
  const t = performance.now();
  try {
    const v = JSON.parse(call(how, JSON.stringify({ text }))) as View;
    // Several in a row: one alone may be the machine busy with other things.
    slow = performance.now() - t > MOST ? slow + 1 : 0;
    return v;
  } catch (e) {
    console.warn("the page isn't read in the window any more", e);
    can = false;
    return null;
  }
}

/// Another play is opened: it may be a shorter one.
export function readAnew() {
  slow = 0;
}

/// A `.dakt` play's view however long it takes, for a page with no backend
/// to ask (web/link/); null if it can't be read here at all.
export function readSlowly(text: string): View | null {
  if (!can) return null;
  try {
    return JSON.parse(call("page", JSON.stringify({ text }))) as View;
  } catch {
    return null;
  }
}
