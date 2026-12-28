<script lang="ts">
  // The new look's themes: a few for the day and a few for the night, each
  // shown as a piece of a real page. Pointing at one tries it on the whole
  // app; it is kept when it is pressed.
  import { onDestroy } from "svelte";
  import type { Look } from "./api";
  import { THEMES, inked, seedText, type Mode, type Seed } from "./color";
  import { tryOn } from "./look";

  let { tr, look, set }: { tr: boolean; look: Look; set: <K extends keyof Look>(key: K, value: Look[K]) => void } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const SIDES = [
    { mode: "light", tone: "day", slot: "day_theme", tr: "Gündüz", en: "Day" },
    { mode: "dark", tone: "night", slot: "night_theme", tr: "Gece", en: "Night" },
  ] as const;
  type Side = (typeof SIDES)[number];
  /// Each with its colours, which never change: made once.
  const themes = THEMES.map(([id, t, e, seed]) => ({ id, tr: t, en: e, seed, colours: inked(seed) }));
  const TONES: [Look["tone"], string, string][] = [
    ["auto", "Cihaza uy", "Follow the device"],
    ["day", "Hep gündüz", "Always day"],
    ["night", "Hep gece", "Always night"],
  ];
  /// Worn on its side, by its name or as the same seed.
  const worn = (side: Side, id: string, seed: Seed) => look.tone !== "own" && (look[side.slot] === id || look[side.slot] === seedText(seed));

  /// The side the device is on; the settings only say "auto".
  let now = $state<Mode>("light");
  $effect(() => {
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const read = () => (now = dark.matches ? "dark" : "light");
    read();
    dark.addEventListener("change", read);
    return () => dark.removeEventListener("change", read);
  });

  /// The one a hand rests on: passing over the others shows none of them.
  let resting: { seed: Seed; timer: ReturnType<typeof setTimeout> } | null = null;
  function rest(seed: Seed | null) {
    if (resting?.seed === seed) return;
    clearTimeout(resting?.timer);
    resting = seed && { seed, timer: setTimeout(() => ((resting = null), wear(seed)), 180) };
  }
  /// Shown on the app without being chosen.
  let trying: Seed | null = null;
  function wear(seed: Seed | null) {
    if (!seed && !trying) return;
    trying = seed;
    tryOn(seed);
  }
  function leave() {
    rest(null);
    wear(null);
  }
  onDestroy(leave);
  /// Only a hand on the mouse tries a theme: one that scrolls under a still
  /// pointer doesn't.
  function pointed(e: PointerEvent, seed: Seed) {
    if (e.pointerType === "mouse" && trying !== seed && (e.movementX || e.movementY)) rest(seed);
  }

  function pick(side: Side, id: string) {
    set(side.slot, id);
    // Following the device, a theme for the night waits for the night.
    if (look.tone !== "auto" && look.tone !== side.tone) set("tone", side.tone);
    if (trying) tryOn(trying);
  }
</script>

{#snippet page(c: Record<string, string>)}
  {const who = $derived((i: number) => (look.character_colors === false ? c["--fg"] : c[`--who-${i}`]))}
  <span class="page" aria-hidden="true" style:background={c["--page"]} style:color={c["--fg"]} style:border-color={c["--chrome-line"]}>
    <b>{l("1. Sahne", "Scene 1")}</b>
    <em style:color={c["--muted"]}>{l("Kar yağıyor.", "It is snowing.")}</em>
    <span class="says"><b style:color={who(0)}>Ada</b><span>{l("Kim geldi?", "Who is it?")}</span></span>
    <span class="says"><b style:color={who(1)}>Baran</b><span><mark style:background={c["--marker"]}>{l("Kar geldi.", "The snow.")}</mark></span></span>
  </span>
{/snippet}

<section class="themes" aria-label={l("Tema", "Theme")}>
  <div class="tones" role="radiogroup" aria-label={l("Gündüz ve gece", "Day and night")}>
    {#each TONES as [tone, t, e] (tone)}
      <button type="button" role="radio" aria-checked={look.tone === tone} onclick={() => set("tone", tone)}>{l(t, e)}</button>
    {/each}
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div onpointerleave={leave} onfocusout={(e) => !e.currentTarget.contains(e.relatedTarget as Node | null) && leave()}>
    {#each SIDES as side (side.mode)}
      <h3>
        {l(side.tr, side.en)}
        {#if look.tone === "auto"}
          <small>{now === side.mode ? l("şu an bu", "on now") : side.mode === "dark" ? l("cihaz koyuya geçince", "when the device goes dark") : l("cihaz açığa geçince", "when the device goes light")}</small>
        {/if}
      </h3>
      <div class="cards" role="radiogroup" aria-label={l(`${side.tr} teması`, `${side.en} theme`)}>
        {#each themes.filter((t) => t.seed.mode === side.mode) as t (t.id)}
          {const on = $derived(worn(side, t.id, t.seed))}
          <button
            type="button"
            class={{ on }}
            role="radio"
            aria-checked={on}
            aria-label={l(t.tr, t.en)}
            onpointermove={(e) => pointed(e, t.seed)}
            onfocus={(e) => e.currentTarget.matches(":focus-visible") && wear(t.seed)}
            onclick={() => pick(side, t.id)}
          >
            {@render page(t.colours)}
            <span class="label">{l(t.tr, t.en)}</span>
          </button>
        {/each}
      </div>
    {/each}
  </div>
</section>

<style>
  .themes {
    display: grid;
    gap: 14px;
    min-width: 0;
  }
  .tones {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
  }
  .tones button {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .tones button:hover {
    color: var(--chrome-fg);
  }
  .tones [aria-checked="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: 0 2px var(--chrome-fg);
  }
  h3 {
    margin: 0 0 8px;
    font: 700 15px var(--sans);
  }
  h3 small {
    margin-left: 6px;
    color: var(--chrome-muted);
    font: 13px var(--sans);
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
    gap: 14px 12px;
    margin-bottom: 14px;
  }
  .cards button {
    min-width: 0;
    padding: 0;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .page {
    display: grid;
    gap: 3px;
    padding: 10px;
    overflow: hidden;
    font: 12px/1.4 var(--page-font);
    border: 1px solid;
  }
  .on .page {
    outline: 2px solid var(--chrome-fg);
  }
  .says {
    display: grid;
    grid-template-columns: 3.4em minmax(0, 1fr);
  }
  mark {
    color: inherit;
  }
  .label {
    display: inline-block;
    padding: 5px 0 3px;
    font-size: 13px;
  }
  .on .label {
    font-weight: 700;
    box-shadow: inset 0 -4px var(--mark);
  }
</style>
