/// What a draft is called on the cover and in the lists: "#0.2", as in the
/// PDF; one with no number says it is a draft.
export function draftName(draft: string | null | undefined, tr: boolean, word = tr ? "Taslak" : "Draft") {
  const d = (draft ?? "").trim();
  return /^\d/.test(d) ? `#${d}` : d ? `${word} ${d}` : word;
}
