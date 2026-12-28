// How the class sets each part of the cover and the cast page when the play
// doesn't say (tiyatro-theme.sty), and what a part's look can be made.
import type { PartLook } from "./api";

export const CLASS_LOOK: Record<string, PartLook> = Object.fromEntries(
  (
    [
      ["coverstyle/title", "center", "Huge", "smallcaps", "", "0.5cm"],
      ["coverstyle/author", "center", "Large", "normal", "", ""],
      ["coverstyle/editedby", "center", "normal", "normal", "0.3cm", ""],
      ["coverstyle/draft", "center", "small", "normal", "0.5cm", ""],
      ["coverstyle/starred", "center", "Large", "bold", "", ""],
      ["coverstyle/copyright", "right", "small", "normal", "", ""],
      ["coverstyle/address", "right", "small", "normal", "", ""],
      ["coverstyle/telephone", "right", "small", "normal", "", ""],
      ["coverstyle/email", "right", "small", "normal", "", ""],
      ["caststyle/title", "center", "Large", "smallcaps", "", ""],
      ["caststyle/names", "left", "normal", "smallcaps", "", ""],
      ["caststyle/stars", "left", "large", "boldsmallcaps", "", ""],
      ["caststyle/descriptions", "left", "normal", "normal", "", ""],
      ["caststyle/others", "left", "normal", "normal", "", ""],
    ] as const
  ).map(([key, align, size, style, before, after]) => [key, { align, size, style, before, after }]),
);

/// The sizes, smallest first. At 12pt `huge` is `Huge`: one step, not two.
export const SIZES = ["tiny", "small", "normal", "large", "Large", "LARGE", "Huge"];

/// The size a step up or down from `size`; itself at either end.
export function stepSize(size: string, by: 1 | -1): string {
  const i = SIZES.indexOf(size === "huge" ? "Huge" : size);
  return SIZES[Math.min(SIZES.length - 1, Math.max(0, (i < 0 ? 2 : i) + by))];
}

export type Face = "bold" | "italic" | "smallcaps";
export const has = (style: string, face: Face) => style.includes(face);

/// `style` with `face` put on or taken off. Italic and small capitals don't
/// go together in the class: the last one pressed stays.
export function turnFace(style: string, face: Face): string {
  const on = !has(style, face);
  const bold = face === "bold" ? on : has(style, "bold");
  const slant = face === "bold" ? (has(style, "italic") ? "italic" : has(style, "smallcaps") ? "smallcaps" : "") : on ? face : "";
  return (bold ? "bold" : "") + slant || "normal";
}
