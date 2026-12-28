// How the page looks while the writer writes: the settings' look, the page's
// zoom and theme (which have keys of their own), and the play's own font.
import { api, type Look, type Settings } from "./api";
import { PRESETS } from "./color";
import { applyLook, lookSeed, pickLook } from "./look";
import type { Desk } from "./desk";

/// What the theme key cycles through: the ready themes.
const THEMES = PRESETS.map(([name]) => name);

export class PlayLook {
  zoom = $state(100);
  theme = $state("paper");
  /// The rest of the look.
  private rest: Look;
  /// The play's own font and size, "" when it has none.
  font = $state("");
  size = $state("");

  /// The rehearsal's light, over the one chosen and never kept.
  private light = $state<"day" | "night" | null>(null);

  constructor(
    private d: Desk,
    first: Settings,
  ) {
    this.zoom = Math.min(300, Math.max(50, first.page_zoom || 100));
    this.theme = first.theme || "paper";
    this.rest = $state(pickLook(first));
  }

  /// The settings' look, as the appearance panel shows it.
  get settings(): Look {
    return { ...this.rest, theme: this.theme, page_zoom: this.zoom };
  }

  /// The look put on. The play's own font, when it has one, wins on the page.
  apply = (slow = false) => applyLook({ ...this.settings, tone: this.tone, page_font: this.font || this.rest.page_font }, slow);

  /// Day or night chosen by hand stays, whatever the lights do.
  private get tone(): Look["tone"] {
    return this.rest.tone === "auto" ? (this.light ?? "auto") : this.rest.tone;
  }

  /// The house lights up or down; null, as they were.
  lit = (light: "day" | "night" | null) => {
    if (light === this.light) return;
    this.light = light;
    this.apply(light !== null);
  };

  /// The editor measures its lines again, their size having changed.
  private measure() {
    requestAnimationFrame(() => this.d.view.requestMeasure());
  }

  /// The font and size the play itself asks for.
  fromPlay = (font: string, size: string) => {
    this.size = size;
    if (this.font === font) return;
    this.font = font;
    this.apply();
    this.measure();
  };

  setZoom = (z: number) => {
    this.zoom = Math.round(Math.min(300, Math.max(50, z)) / 10) * 10;
    api.set("page_zoom", this.zoom);
    this.measure();
  };

  setTheme = (t: string) => {
    this.theme = t;
    this.apply();
    api.set("theme", t);
  };

  /// The look is a dark one now.
  get dark(): boolean {
    return lookSeed({ ...this.settings, tone: this.tone }).mode === "dark";
  }

  /// The new look from day to night and back.
  turnTone = () => this.set("tone", this.dark ? "day" : "night");

  nextTheme = () => this.setTheme(THEMES[(THEMES.indexOf(this.theme) + 1) % THEMES.length]);

  set = <K extends keyof Look>(key: K, value: Look[K]) => {
    if (key === "theme") this.setTheme(value as string);
    else if (key === "page_zoom") this.setZoom(value as number);
    else {
      this.rest[key] = value;
      this.apply();
      api.set(key, value).catch((e) => this.d.say(String(e), true));
      this.measure();
    }
  };
}
