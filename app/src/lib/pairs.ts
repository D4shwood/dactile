// What opens closes by itself: ( [ { " “ and «, around the cursor or the
// words chosen, as editors of code do. In the play they mean something too:
// ( on an empty line is a direction, (( within what is said another. The
// closing one typed goes over the one that is there, and Enter does not
// mind it.

import { closeBrackets, closeBracketsKeymap } from "@codemirror/autocomplete";
import { EditorState, type Text } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";

/// No ' among them: in Turkish it stands inside words, Ada'nın.
export const PAIRS = [
  EditorState.languageData.of(() => [{ closeBrackets: { brackets: ["(", "[", "{", '"', "“", "«"], before: ")]}:;>,.!?…”»" } }]),
  closeBrackets(),
];
export const pairKeys = closeBracketsKeymap;

/// What closes a direction or a pair, and nothing else.
const CLOSERS = /^[)\]}"”»]+$/;
/// Only what is open is closed: the cursor is as good as at the line's end.
export const onlyCloses = (rest: string) => rest === "" || CLOSERS.test(rest);

/// Inside a direction with nothing after the cursor in it: its macro.
export function directionAt(before: string, after: string): string | null {
  return after.startsWith("}") ? (/\\(ic|action|stagedir|middir)\{[^{}]*$/.exec(before)?.[1] ?? null) : null;
}

function around(view: EditorView) {
  const { head, empty } = view.state.selection.main;
  const line = view.state.doc.lineAt(head);
  return { head, empty, line, before: line.text.slice(0, head - line.from), after: line.text.slice(head - line.from) };
}

/// A direction put in: at the cursor, in what is said, or on the empty line.
export function putDirection(view: EditorView, macro: "ic" | "action", from: number, to: number, lead = "") {
  const insert = `${lead}\\${macro}{}`;
  view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + insert.length - 1 }, userEvent: "input.type", scrollIntoView: true });
}

/// ( or ) typed: true where it was a direction's.
export function parenthesis(view: EditorView, text: string, said: boolean, free: boolean): boolean {
  const { head, empty, line, before, after } = around(view);
  if (!empty) return false;
  if (text === ")" && directionAt(before, after)) {
    view.dispatch({ selection: { anchor: head + 1 }, userEvent: "select", scrollIntoView: true });
    return true;
  }
  if (text !== "(") return false;
  if (free && line.text.trim() === "") return putDirection(view, "action", line.from, line.to), true;
  if (said && before.endsWith("(") && !before.endsWith("\\(")) {
    return putDirection(view, "ic", head - 1, head + (after.startsWith(")") ? 1 : 0)), true;
  }
  return false;
}

/// Backspace in a direction still empty takes all of it.
export function takeEmpty(view: EditorView): boolean {
  const { head, empty, before, after } = around(view);
  const m = /\\(?:ic|action|stagedir|middir)\{$/.exec(before);
  if (!empty || !m || !after.startsWith("}")) return false;
  view.dispatch({ changes: { from: head - m[0].length, to: head + 1 }, userEvent: "delete.backward" });
  return true;
}

/// Enter at the end of a direction of its own: out of it, to the next line.
export function leaveDirection(view: EditorView): boolean {
  const { empty, line, before, after } = around(view);
  if (!empty || after !== "}" || !/^\s*\\(action|stagedir|middir)\{/.test(before)) return false;
  view.dispatch({ changes: { from: line.to, insert: "\n" }, selection: { anchor: line.to + 1 }, userEvent: "input", scrollIntoView: true });
  return true;
}

/// Whether the line at `n` can take a direction by its own: nothing open
/// above it.
export function freeLine(doc: Text, pos: number): boolean {
  const n = doc.lineAt(pos).number;
  if (n === 1) return true;
  const above = doc.line(n - 1).text.replace(/\\./g, "");
  return above.split("{").length <= above.split("}").length;
}
