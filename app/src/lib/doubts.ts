// What may be wrong in who a document's reading took for its people, as
// questions to answer with a button: somebody who is nobody, a name written
// two ways.

import type { ImportPerson } from "./bindings/ImportPerson";
import { isNobody } from "./natural.ts";

export type Doubt = { kind: "nobody"; i: number } | { kind: "same"; from: number; into: number };

const PLAIN: Record<string, string> = { Ç: "C", Ğ: "G", İ: "I", Ö: "O", Ş: "S", Ü: "U", Â: "A", Î: "I", Û: "U" };
const fold = (s: string) => s.toLocaleUpperCase("tr").replace(/[ÇĞİÖŞÜÂÎÛ]/g, (c) => PLAIN[c]).replace(/[^\p{L}\p{N}]/gu, "");

/// One letter more, less or other.
function oneOff(a: string, b: string): boolean {
  if (a.length > b.length) [a, b] = [b, a];
  if (b.length - a.length > 1) return false;
  let i = 0;
  while (i < a.length && a[i] === b[i]) i++;
  return a.slice(a.length === b.length ? i + 1 : i) === b.slice(i + 1);
}

/// What to call one that was answered, so that it isn't asked again.
export const doubtKey = (d: Doubt, people: ImportPerson[]) => (d.kind === "nobody" ? people[d.i].name : `${people[d.from].name}=${people[d.into].name}`);

export function doubts(people: ImportPerson[]): Doubt[] {
  const here = people.map((p, i) => ({ p, i, name: fold(p.name) })).filter(({ p }) => !p.merged && !p.not_character);
  const out: Doubt[] = here.filter(({ p }) => isNobody(p.name)).map(({ i }) => ({ kind: "nobody", i }));
  for (const a of here)
    for (const b of here) {
      // The one who says less is the slip.
      if (a.i === b.i || a.p.lines > b.p.lines || (a.p.lines === b.p.lines && a.i < b.i)) continue;
      const slip = a.p.lines <= 2 && b.p.lines >= 2 * a.p.lines && Math.min(a.name.length, b.name.length) > 2 && oneOff(a.name, b.name);
      if (a.name === b.name || slip) out.push({ kind: "same", from: a.i, into: b.i });
    }
  return out;
}
