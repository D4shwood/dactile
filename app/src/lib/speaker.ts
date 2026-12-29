// The name a line of a `.dakt` play starts with: Enter writes the next
// speaker's "NAME: " there, and what is typed after it must not write it again.

const upper = (s: string) => s.trim().toLocaleUpperCase("tr");

/// The cast's name for `who`, as the cast spells it, or null.
function castName(who: string, cast: string[]): string | null {
  return cast.find((c) => upper(c) === upper(who)) ?? null;
}

/// The length of "NAME: " at a line's start when NAME is in the cast; else 0.
export function leadLength(line: string, cast: string[]): number {
  const m = /^([^:]+): ?/.exec(line);
  return m && castName(m[1], cast) ? m[0].length : 0;
}

/// The line is "NAME: OTHER" with both in the cast: OTHER's name, or null.
export function doubledName(line: string, cast: string[]): string | null {
  const m = /^([^:]+): (.+)$/.exec(line);
  if (!m || !castName(m[1], cast)) return null;
  return castName(m[2], cast);
}
