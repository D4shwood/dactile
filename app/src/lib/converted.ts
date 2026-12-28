// What is said once an old play is in the new format: what of it didn't come
// over, by its line in the old file.

import type { Converted } from "./api";

export function converted(made: Converted, tr: boolean): { text: string; warn?: boolean; ms: number } {
  if (!made.left.length) {
    return { text: tr ? "Oyun yeni biçimde. Eski dosya yanında duruyor." : "The play is in the new format. The old file is beside it.", ms: 8000 };
  }
  const line = (n: number) => (tr ? `${n}. satır` : `line ${n}`);
  const what = made.left.slice(0, 6).map(([w, n]) => `${w} (${line(n)})`).join(", ");
  const more = made.left.length > 6 ? (tr ? ` ve ${made.left.length - 6} şey daha` : ` and ${made.left.length - 6} more`) : "";
  return {
    text: tr
      ? `Oyun yeni biçimde; sözleri tamam. Yenisinde karşılığı olmayanlar: ${what}${more}. Eski dosya yanında duruyor.`
      : `The play is in the new format, all its words with it. What the new one has no way for: ${what}${more}. The old file is beside it.`,
    warn: true,
    ms: 30_000,
  };
}
