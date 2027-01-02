// What a line is, by how one would write it anywhere else: `Sahne 2` is a
// scene, `Deniz:` is who speaks, `DENİZ` alone on a line too. The page
// (dakt.ts) makes the play's own lines of them as they are left, so nobody has
// to know its marks; and so of a play pasted in from elsewhere.

const upper = (s: string) => s.trim().toLocaleUpperCase("tr");

const ONES = ["birinci", "ikinci", "üçüncü", "dördüncü", "beşinci", "altıncı", "yedinci", "sekizinci", "dokuzuncu", "onuncu"];
const FIRSTS = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
const ROMAN = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x"];

/// `2`, `2.`, `II`, `ikinci`, `second`: 2; else null.
function numbered(word: string): number | null {
  // `I` and `İ` both, as Turkish and English make them small.
  const w = word.replace(/\.$/, "");
  if (/^\d{1,3}$/.test(w)) return Number(w);
  const low = [w.toLocaleLowerCase("tr").replaceAll("ı", "i"), w.toLowerCase(), w.toLocaleLowerCase("tr")];
  for (const list of [ONES, FIRSTS, ROMAN]) {
    const i = list.findIndex((o) => low.includes(o));
    if (i >= 0) return i + 1;
  }
  return null;
}

export interface Heading {
  act: boolean;
  /// The number written, if one was.
  number: number | null;
  /// What is beside it: a place, an act's name.
  rest: string;
}

/// `Sahne 2`, `2. SAHNE: Mutfak`, `Birinci Perde`, `Scene II - A kitchen`.
/// With words right after it that no mark sets apart, it is a sentence.
export function headingOf(line: string): Heading | null {
  const t = line.trim();
  const what = (w: string) => (/^(perde|act)$/i.test(w) ? true : /^(sahne|scene)$/i.test(w) ? false : null);
  const beside = (s: string) => {
    const m = /^(?:\s*[.:–—-]+\s*(.*)|\s*)$/u.exec(s);
    return m ? (m[1] ?? "").trim() : null;
  };
  let m = /^(\p{L}+)(?:\s+(\d{1,3}|\p{L}+))?(.*)$/u.exec(t);
  if (m) {
    const act = what(m[1]);
    if (act !== null) {
      const number = m[2] ? numbered(m[2]) : null;
      if (m[2] && number === null) return null;
      const rest = beside(m[3]);
      return rest === null ? null : { act, number, rest };
    }
  }
  m = /^(\d{1,3}\.?|\p{L}+\.?)\s*(\p{L}+)(.*)$/u.exec(t);
  if (!m) return null;
  const [act, number, rest] = [what(m[2]), numbered(m[1]), beside(m[3])];
  return act === null || number === null || rest === null ? null : { act, number, rest };
}

/// What has a colon after it and is nobody.
const NOBODY = new Set(
  ["not", "notlar", "dikkat", "yer", "zaman", "tarih", "saat", "dekor", "müzik", "ışık", "ses", "kostüm", "aksesuar", "yazan", "yazar", "çeviren", "uyarlayan", "yöneten", "kişiler", "karakterler", "oyuncular", "diğerleri", "sahne", "perde", "önsöz", "önsahne", "son"]
    .concat(["note", "notes", "place", "time", "date", "set", "music", "light", "lights", "sound", "props", "costume", "by", "author", "written by", "directed by", "translated by", "characters", "cast", "others", "scene", "act", "prologue", "preface", "the end", "end"])
    .map(upper),
);

/// What the list of the people in a play has over it.
const PEOPLE = /^(kişiler|karakterler|oyuncular|characters|cast)\s*:?$/iu;
export const isPeople = (line: string) => PEOPLE.test(line.trim()) || upper(line.replace(/:\s*$/, "")) === "KİŞİLER";
/// `Not: …` and its like: a colon, and nobody who speaks.
export const isNobody = (words: string) => NOBODY.has(upper(words));

/// Who `words` may be: one to three words, each with a capital; as the cast
/// list has names, in capitals. Null if it is no name.
export function nameOf(words: string): string | null {
  const t = words.trim();
  const each = t.split(/\s+/);
  if (each.length > 3 || t.length > 40 || (t.match(/\p{L}/gu)?.length ?? 0) < 2) return null;
  if (!each.every((w) => /^\p{Lu}[\p{L}\p{M}.'’-]*$/u.test(w)) || isNobody(t) || headingOf(t)) return null;
  return upper(t);
}

/// It is written all in capitals.
export const inCapitals = (words: string) => upper(words) === words.trim();

/// `Name: words`, in two.
export function speechOf(line: string): { name: string; words: string } | null {
  const m = /^([^:()]{2,40}):\s*(.*)$/u.exec(line.trim());
  return m ? { name: m[1].trim(), words: m[2] } : null;
}

/// A play pasted in as plain text: its lines as the page has them, and who
/// speaks in it. Null for what is no play, or is the page's own already.
/// `cast`: who is in the play it goes into.
export function pasted(text: string, cast: string[]): { lines: string[]; names: string[] } | null {
  const lines = text.replace(/\r\n?/g, "\n").replace(/\u00a0/g, " ").split("\n").map((s) => s.replace(/\t+/g, " ").trim());
  const full = lines.filter(Boolean);
  if (full.length < 3 || full.some((s) => /^##? /.test(s))) return null;
  // Who speaks: in the cast, in capitals, or named so more than once.
  const times = new Map<string, number>();
  const known = new Set(cast.map(upper));
  const split = (s: string) => speechOf(s) ?? (/^(\p{Lu}[\p{Lu}\p{M} .'’]+?)\s+[–—-]\s+(.+)$/u.test(s) ? speechOf(s.replace(/\s+[–—-]\s+/, ": ")) : null);
  for (const s of full) {
    const said = split(s);
    const name = said && nameOf(said.name);
    if (name) times.set(name, (times.get(name) ?? 0) + (inCapitals(said.name) ? 2 : 1));
  }
  lines.forEach((s, i) => {
    const name = inCapitals(s) && lines[i + 1] && !inCapitals(lines[i + 1]) ? nameOf(s) : null;
    if (name) times.set(name, (times.get(name) ?? 0) + 1);
  });
  // Where names stand over what they say, one who speaks once does too.
  if ([...times.values()].some((n) => n > 1))
    lines.forEach((s, i) => {
      const name = !split(s) && !lines[i - 1] && lines[i + 1] && inCapitals(s) && !inCapitals(lines[i + 1]) ? nameOf(s) : null;
      if (name) times.set(name, 2);
    });
  const speaks = (name: string | null) => !!name && (known.has(upper(name)) || (times.get(upper(name)) ?? 0) > 1);

  const out: string[] = [];
  const names: string[] = [];
  const met = (name: string) => {
    const n = upper(name);
    if (!known.has(n) && !names.includes(n)) names.push(n);
    return cast.find((c) => upper(c) === n) ?? n;
  };
  const gap = () => out.length && out.at(-1) !== "" && out.push("");
  let found = false;
  // A list of the people in it stays one.
  let listing = false;
  for (let i = 0; i < lines.length; i++) {
    const s = lines[i];
    if (isPeople(s)) {
      gap();
      out.push(/^c/i.test(s) ? "Characters:" : "Kişiler:");
      listing = true;
      continue;
    }
    const h = headingOf(s);
    if (listing && s && !h) {
      const who = nameOf(s.split(/\s+[–—-]\s+|[:,(]/)[0]);
      if (who) known.add(who);
      out.push(s);
      continue;
    }
    listing = false;
    if (h) {
      found = true;
      gap();
      let { rest } = h;
      // The place on the line under it.
      const next = lines[i + 1];
      if (!h.act && !rest && next && next.length <= 60 && !headingOf(next) && !next.startsWith("(") && !split(next) && !speaks(nameOf(next))) (rest = next), i++;
      out.push(`${h.act ? "#" : "##"} ${rest}`.trimEnd(), "");
      continue;
    }
    const said = split(s);
    if (said && speaks(nameOf(said.name) ?? said.name)) {
      found = true;
      out.push(`${met(said.name)}: ${said.words}`);
    } else if (!said && inCapitals(s) && lines[i + 1] && speaks(nameOf(s))) {
      found = true;
      out.push(`${met(s)}: ${lines[++i]}`);
    } else if (s || out.at(-1) !== "") {
      // Under a speech it would be more of it.
      out.push(s);
    }
  }
  return found ? { lines: out, names } : null;
}
