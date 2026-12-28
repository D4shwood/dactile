// How the page looks while the writer writes: the settings' look, and the
// page's zoom, which has keys of its own.
import { api, type Look, type Settings } from "./api";
import { applyLook, lookSeed, pickLook } from "./look";
import type { Desk } from "./desk";

export class PlayLook {
  zoom = $state(100);
  /// The rest of the look.
  private rest: Look;

  /// The rehearsal's light, over the one chosen and never kept.
  private light = $state<"day" | "night" | null>(null);

  constructor(
    private d: Desk,
    first: Settings,
  ) {
    this.zoom = Math.min(300, Math.max(50, first.page_zoom || 100));
    this.rest = $state(pickLook(first));
  }

  /// The settings' look, as the appearance panel shows it.
  get settings(): Look {
    return { ...this.rest, page_zoom: this.zoom };
  }

  /// The look put on.
  apply = (slow = false) => applyLook({ ...this.settings, tone: this.tone }, slow);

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

  setZoom = (z: number) => {
    this.zoom = Math.round(Math.min(300, Math.max(50, z)) / 10) * 10;
    api.set("page_zoom", this.zoom);
    this.measure();
  };

  /// The look is a dark one now.
  get dark(): boolean {
    return lookSeed({ ...this.settings, tone: this.tone }).mode === "dark";
  }

  /// From day to night and back.
  turnTone = () => this.set("tone", this.dark ? "day" : "night");

  set = <K extends keyof Look>(key: K, value: Look[K]) => {
    if (key === "page_zoom") this.setZoom(value as number);
    else {
      this.rest[key] = value;
      this.apply();
      api.set(key, value).catch((e) => this.d.say(String(e), true));
      this.measure();
    }
  };
}
