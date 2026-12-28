<script lang="ts">
  // The new look's own settings, few and in words: on the start screen, and
  // beside the page, where each shows as it is pressed. The page's zoom is in
  // the status line; the old look has LookForm.svelte.
  import type { Look } from "./api";
  import ThemePicker from "./ThemePicker.svelte";

  let { tr, look, set }: { tr: boolean; look: Look; set: <K extends keyof Look>(key: K, value: Look[K]) => void } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const FONTS: [Look["app_font"], string][] = [
    ["sans", "Noto Sans"],
    ["literata", "Literata"],
  ];
  const SPACINGS: [number, string, string][] = [
    [130, "Sık", "Tight"],
    [155, "Olağan", "Normal"],
    [180, "Geniş", "Loose"],
    [200, "Çift", "Double"],
  ];
  const WIDTHS: [number, string, string][] = [
    [36, "Dar", "Narrow"],
    [44, "Olağan", "Normal"],
    [52, "Geniş", "Wide"],
    [60, "Çok geniş", "Very wide"],
  ];
  const BANDS: [Look["band"], string, string][] = [
    ["ruler", "Daktilo cetveli", "Typewriter's ruler"],
    ["grey", "Düz gri", "Plain grey"],
    ["lines", "İki ince çizgi", "Two thin lines"],
  ];
  const [SMALLEST, LARGEST] = [13, 24];
  const size = (by: number) => set("page_size", Math.min(LARGEST, Math.max(SMALLEST, look.page_size + by)));
</script>

{#snippet words<T>(name: string, options: [T, string][], now: T, pick: (v: T) => void)}
  <div class="row">
    <span class="name">{name}</span>
    <span class="set" role="group" aria-label={name}>
      {#each options as [v, said] (v)}
        <button type="button" aria-pressed={now === v} onclick={() => pick(v)}>{said}</button>
      {/each}
    </span>
  </div>
{/snippet}

<div class="lines">
  <ThemePicker {tr} {look} {set} />
  {@render words(l("Yazı tipi", "Font"), FONTS, look.app_font, (v) => set("app_font", v))}
  {#if look.page_face}
    <div class="row">
      <span class="name">{l("Sayfada", "On the page")}</span>
      <span class="set">
        <span>{look.page_face}</span>
        <button type="button" onclick={() => set("page_face", "")}>{l("Bırak, yukarıdaki olsun", "Drop it, use the one above")}</button>
      </span>
    </div>
  {/if}
  <div class="row">
    <span class="name">{l("Yazı boyutu", "Text size")}</span>
    <span class="set size" role="group" aria-label={l("Yazı boyutu", "Text size")}>
      <button type="button" aria-label={l("Küçült", "Smaller")} disabled={look.page_size <= SMALLEST} onclick={() => size(-1)}>−</button>
      <output>{look.page_size}</output>
      <button type="button" aria-label={l("Büyüt", "Larger")} disabled={look.page_size >= LARGEST} onclick={() => size(1)}>+</button>
    </span>
  </div>
  {@render words(l("Satır aralığı", "Line spacing"), SPACINGS.map(([v, t, e]) => [v, l(t, e)]), look.line_spacing, (v) => set("line_spacing", v))}
  {@render words(l("Sayfa genişliği", "Page width"), WIDTHS.map(([v, t, e]) => [v, l(t, e)]), look.page_width, (v) => set("page_width", v))}
  {@render words(l("Daktilo (F3)", "Typewriter (F3)"), BANDS.map(([v, t, e]) => [v, l(t, e)]), look.band, (v) => set("band", v))}
  <label class="tick">
    <input type="checkbox" checked={look.character_colors !== false} onchange={(e) => set("character_colors", e.currentTarget.checked)} />
    {l("Her karakterin adı kendi renginde", "Each character's name in a colour of its own")}
  </label>
  <label class="tick">
    <input type="checkbox" checked={look.animations} onchange={(e) => set("animations", e.currentTarget.checked)} />
    {l("Hareketler", "Motion")}
  </label>
</div>

<style>
  .lines {
    display: grid;
    gap: 14px;
    min-width: 0;
    font: 14px/1.45 var(--sans);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 16px;
    align-items: baseline;
  }
  .name {
    flex: 0 0 8.5em;
    color: var(--chrome-muted);
  }
  .set {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
  }
  .set button {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .set button:hover:not(:disabled) {
    color: var(--chrome-fg);
  }
  .set button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .set button:focus-visible,
  .tick input:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .set [aria-pressed="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: 0 2px var(--chrome-fg);
  }
  .size {
    gap: 4px;
    align-items: baseline;
  }
  .size button {
    min-width: 24px;
    font-size: 17px;
    line-height: 1.2;
  }
  .size button:first-child {
    margin-left: -8px;
  }
  .size output {
    min-width: 2em;
    text-align: center;
  }
  .tick {
    display: flex;
    gap: 8px;
    align-items: center;
    cursor: pointer;
  }
  .tick input {
    width: 15px;
    height: 15px;
    margin: 0;
    accent-color: var(--chrome-fg);
  }
</style>
