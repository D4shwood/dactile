// How the app and its page look: the settings as theme.css's variables,
// and what the settings offer.
import type { Look } from "./api";
import { inked, palette, seedOf, themeSeed, type Seed } from "./color";

/// The new look's day or night; "own" is an earlier choice of one theme for
/// both, worn until another is picked.
function ownTone(s: Look): "day" | "night" | null {
  if (s.screen !== "new" || s.tone === "own") return null;
  return s.tone === "auto" ? (systemDark().matches ? "night" : "day") : s.tone;
}

/// The seed the settings wear.
export function lookSeed(s: Look): Seed {
  const tone = ownTone(s);
  return tone ? themeSeed(tone === "day" ? s.day_theme : s.night_theme, tone) : seedOf(s.theme, s.surprise, s.accent);
}

const systemDark = () => matchMedia("(prefers-color-scheme: dark)");

/// The look last put on, for when the system goes from day to night.
let worn: Look | null = null;
systemDark().addEventListener("change", () => worn?.tone === "auto" && applyLook(worn));

/// The new look's fonts, each with what stands in while it is missing.
const APP_FONTS = {
  sans: '"Dactile Sans", "Noto Sans", system-ui, sans-serif',
  literata: '"Dactile Literata", "Literata", Georgia, serif',
};

/// Fonts a desktop is likely to have; `installedFonts` keeps those it does.
const FONTS = [
  "EB Garamond",
  "Libertinus Serif",
  "Noto Serif",
  "Liberation Serif",
  "DejaVu Serif",
  "Georgia",
  "Times New Roman",
  "Noto Sans",
  "Liberation Sans",
  "DejaVu Sans",
  "Courier Prime",
  "Liberation Mono",
  "Noto Sans Mono",
  "DejaVu Sans Mono",
];

/// Whether a font is there: text in it, with a fallback behind, comes out
/// wider or narrower than in the fallback alone.
function installed(font: string): boolean {
  const c = document.createElement("canvas").getContext("2d");
  if (!c) return true;
  const width = (f: string) => {
    c.font = `72px ${f}`;
    return c.measureText("mmmwwiiİığş Oyun").width;
  };
  return ["monospace", "serif"].some((g) => width(`"${font}", ${g}`) !== width(g));
}

/// The fonts to offer. One chosen earlier stays on the list, gone or not:
/// the page falls back to the app's own.
export function installedFonts(chosen: string): string[] {
  const here = FONTS.filter(installed);
  return chosen && !here.includes(chosen) ? [chosen, ...here] : here;
}

export function pickLook(s: Look): Look {
  const { theme, surprise, saved_surprises, accent, page_font, page_size, line_spacing, page_width, page_zoom, animations, character_colors, screen, tone, day_theme, night_theme, app_font, page_face, names, board } = s;
  return { theme, surprise, saved_surprises, accent, page_font, page_size, line_spacing, page_width, page_zoom, animations, character_colors, screen, tone, day_theme, night_theme, app_font, page_face, names, board };
}

function paint(mode: Seed["mode"], colours: Record<string, string>) {
  const root = document.documentElement;
  root.dataset.mode = mode;
  for (const [key, value] of Object.entries(colours)) root.style.setProperty(key, value);
}

/// The new look in a theme that isn't chosen yet; null puts back the one
/// that is.
export function tryOn(seed: Seed | null) {
  if (seed) paint(seed.mode, inked(seed));
  else if (worn) applyLook(worn);
}

export function applyLook(s: Look) {
  worn = s;
  const root = document.documentElement;
  const seed = lookSeed(s);
  root.dataset.theme = s.theme || "paper";
  paint(seed.mode, s.screen === "new" ? inked(seed) : palette(seed));
  root.dataset.animations = s.animations ? "on" : "off";
  root.dataset.who = s.character_colors === false ? "off" : "on";
  root.dataset.screen = s.screen;
  root.dataset.names = s.names;
  if (s.screen === "new") {
    // One font: what the app says in serif or in sans is the same here.
    root.style.setProperty("--sans", APP_FONTS[s.app_font]);
    root.style.setProperty("--serif", APP_FONTS[s.app_font]);
    root.style.setProperty("--page-font", s.page_face ? `"${s.page_face}", var(--sans)` : "var(--sans)");
  } else {
    root.style.removeProperty("--sans");
    root.style.removeProperty("--serif");
    root.style.setProperty("--page-font", s.page_font ? `"${s.page_font}", var(--serif)` : "var(--serif)");
  }
  root.style.setProperty("--page-size", `${within(s.page_size, 12, 28)}px`);
  root.style.setProperty("--line-spacing", String(within(s.line_spacing, 120, 220) / 100));
  root.style.setProperty("--page-width", String(within(s.page_width, 32, 64)));
}

/// The limits are `Config::normal`'s in core.
const within = (n: number, least: number, most: number) => Math.min(most, Math.max(least, n || least));
