// The typewriter (F3): the line being written stays where it is, in the
// middle of the window, on a band of its own, and the paper moves under it.

import type { EditorView } from "@codemirror/view";

/// Puts the cursor's line on the band. A speech longer than the band may be
/// tall is kept by the row the cursor is on.
export function centre(view: EditorView, desk: HTMLElement, band: HTMLElement, smooth: boolean) {
  view.requestMeasure({
    key: centre,
    read() {
      const { head } = view.state.selection.main;
      const block = view.lineBlockAt(head);
      const room = desk.clientHeight;
      let top = view.documentTop + block.top;
      let height = block.height;
      const row = view.coordsAtPos(head);
      if (height > room * 0.6 && row) {
        top = row.top;
        height = row.bottom - row.top;
      }
      const text = view.contentDOM.getBoundingClientRect();
      const sheet = desk.getBoundingClientRect();
      const over = band.getBoundingClientRect();
      const line = view.domAtPos(head).node;
      const at = (line instanceof Element ? line : line.parentElement)?.closest(".cm-line");
      return {
        height,
        by: top + height / 2 - (sheet.top + room / 2),
        left: text.left - over.left + (at ? parseFloat(getComputedStyle(at).paddingLeft) : 0),
        right: over.right - text.right,
      };
    },
    write(m) {
      band.style.height = `${Math.round(m.height)}px`;
      band.style.setProperty("--from", `${Math.round(m.left)}px`);
      band.style.setProperty("--to", `${Math.round(m.right)}px`);
      if (Math.abs(m.by) >= 1) desk.scrollTo({ top: desk.scrollTop + m.by, behavior: smooth ? "smooth" : "instant" });
    },
  });
}
