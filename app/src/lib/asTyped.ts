// The line being written, as the page has it and not as its source: a
// heading is one while its place is typed, the # word before it small and
// faint, and gone once the cursor leaves. What a macro's name and braces are
// stands faint among the words. Read from the text itself, letter by letter:
// the page's view (Rust's reading) comes a moment later.

export type HeadKind = "act" | "scene" | "section";

export interface Heading {
  kind: HeadKind;
  /// Where its words begin and end in the line; the mark is before them.
  from: number;
  to: number;
  /// Where the line ends for who writes it: before the id a heading carries
  /// (`%@k3`), which the page doesn't show.
  end: number;
}

const WORDS: Record<string, HeadKind> = {
  perde: "act",
  act: "act",
  sahne: "scene",
  scene: "scene",
  önsahne: "scene",
  onsahne: "scene",
  prologue: "scene",
  önsöz: "section",
  onsoz: "section",
  preface: "section",
  notlar: "section",
  notes: "section",
};

/// With the one space before it: another is being typed after the words.
const ID = /[ \t]?(?<!\\)%@\w+.*$/;

/// The heading a line is, or null.
export function headingOf(text: string): Heading | null {
  const m = /^\s*(?:#[ \t]*(\p{L}+)[ \t]*|\\(\p{L}+)\*?[ \t]*([[{]?))/u.exec(text);
  const kind = m && WORDS[(m[1] ?? m[2]).toLocaleLowerCase("tr")];
  if (!m || !kind) return null;
  // The space after the mark stays, though an id follows at once.
  const end = Math.max(m[0].length, ID.exec(text)?.index ?? text.length);
  const close = m[3] ? text.lastIndexOf(m[3] === "[" ? "]" : "}", end) : -1;
  const from = m[0].length;
  return { kind, from, to: close >= from ? close : end, end };
}

/// The macros' names and the braces in a line: from, to.
export function codeIn(text: string): [number, number][] {
  return [...text.matchAll(/\\(?:\p{L}+\*?|.)|[{}]/gu)].map((m) => [m.index, m.index + (/^\\[^\p{L}]/u.test(m[0]) ? 1 : m[0].length)]);
}

/// Whether what is typed after `before` belongs to a macro: its name, or an
/// argument not yet closed.
export function inMacro(before: string): boolean {
  if (/\\\p{L}*\*?(\[[^\]]*\]?|\{[^{}]*\})*$/u.test(before) && !/\\(ic|action|stagedir|middir)\{[^{}]*\}$/.test(before)) return true;
  const plain = before.replace(/\\[^\p{L}]/gu, "  ");
  let depth = 0;
  for (let i = plain.length - 1; i >= 0; i--) {
    if (plain[i] === "}") depth++;
    else if (plain[i] === "{" && depth-- === 0) return !/\\(ic|action|stagedir|middir|text\w+|emph|underline)$/.test(plain.slice(0, i));
  }
  return false;
}

/// The brace that closes the one just before `from`; -1 when none does.
export function closing(text: string, from: number): number {
  let depth = 1;
  for (let i = from; i < text.length; i++) {
    if (text[i] === "\\") i++;
    else if (text[i] === "{") depth++;
    else if (text[i] === "}" && --depth === 0) return i;
  }
  return -1;
}
