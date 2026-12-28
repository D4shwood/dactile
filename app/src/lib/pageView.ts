// How the Rust side reads the play as it stands (view.rs, page.rs): whichever
// editor the play is in gives it, and what lies over the page asks for it here.

import { Facet, StateEffect, type EditorState } from "@codemirror/state";
import type { Block, View } from "./api";

/// A new view from the Rust side, for the document as it is now.
export const setView = StateEffect.define<View>();

export const playView = Facet.define<View | null, View | null>({ combine: (all) => all[0] ?? null });

export const currentView = (state: EditorState) => state.facet(playView);

export function blockAt(v: View | null, pos: number): Block | null {
  if (!v) return null;
  let lo = 0;
  let hi = v.blocks.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    const b = v.blocks[mid];
    if (pos < b.from) hi = mid - 1;
    else if (pos > b.to) lo = mid + 1;
    else return b;
  }
  return null;
}
