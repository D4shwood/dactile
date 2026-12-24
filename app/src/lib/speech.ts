// The line of dialogue at the cursor, read from the text itself: for keys
// pressed before the page's view (Rust's reading of the play) has caught up
// with what was just typed, or with what another writer just wrote.

import type { Text } from "@codemirror/state";

export interface Speech {
  alias: string;
  /// The line, and the speaker's macro at its head.
  from: number;
  to: number;
  name: { from: number; to: number };
  /// Who spoke before in the scene, other than the speaker.
  before: string | null;
}

const MACRO = /^\\(\p{L}+)/u;
const HEADING = /^(#\s*\p{L}|\\(perde|act|sahne|scene|onsahne|prologue)(?!\p{L}))/u;

/// Null where that isn't plain from the lines alone: a line that doesn't
/// begin with a speaker, one with a brace open, or one that goes on in the
/// next.
export function speechAt(doc: Text, pos: number, cast: string[]): Speech | null {
  const speaker = (text: string) => {
    const m = MACRO.exec(text);
    return m && cast.includes(m[1]) ? m[1] : null;
  };
  const line = doc.lineAt(pos);
  const alias = speaker(line.text);
  if (!alias) return null;
  if (line.number < doc.lines && !/^\s*($|[\\#%])/.test(doc.line(line.number + 1).text)) return null;
  // A brace still open: a macro is being written.
  const braces = line.text.replace(/\\./g, "");
  if (braces.split("{").length !== braces.split("}").length) return null;
  let before: string | null = null;
  for (let n = line.number - 1; n > 0 && !before; n--) {
    const text = doc.line(n).text;
    if (HEADING.test(text)) break;
    const who = speaker(text);
    if (who && who !== alias) before = who;
  }
  return { alias, from: line.from, to: line.to, name: { from: line.from, to: line.from + alias.length + 1 }, before };
}
