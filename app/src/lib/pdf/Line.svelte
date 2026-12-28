<script lang="ts">
  // The new look's one line over the PDF, in plain words: the page, the
  // zoom, the search, and the rest under More. The old look has TopBar and
  // BottomBar.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let {
    tr,
    page,
    pages,
    label,
    zoom,
    disabled,
    building,
    finding,
    lens,
    magnify,
    menu = $bindable(),
    box = $bindable(),
    go,
    step,
    fit,
    find,
    rebuild,
    close,
    more,
  }: {
    tr: boolean;
    page: number;
    pages: number;
    /// The page's own label, when the PDF numbers its pages otherwise.
    label: string;
    zoom: number;
    disabled: boolean;
    building: boolean;
    finding: boolean;
    /// The magnifier is in hand: held down on the page, it opens.
    lens: boolean;
    magnify: () => void;
    menu: boolean;
    box?: HTMLInputElement;
    go: (to: string) => void;
    step: (up: boolean) => void;
    /// To the text's width, without the paper's margins.
    fit: () => void;
    find: () => void;
    rebuild: () => void;
    close: () => void;
    more: Snippet;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let typed = $state("");
  let typing = $state(false);
  let rest: HTMLElement | undefined = $state();
</script>

<svelte:window onpointerdown={(e) => menu && !rest?.contains(e.target as Node) && (menu = false)} />

<div class="line" role="toolbar" aria-label={l("PDF araçları", "PDF tools")}>
  <label title={l("Sayfaya git (Ctrl+J)", "Go to page (Ctrl+J)")}>
    <input
      bind:this={box}
      aria-label={l("Sayfa", "Page")}
      value={typing ? typed : label || page}
      {disabled}
      onfocus={(e) => {
        typing = true;
        typed = e.currentTarget.value;
        e.currentTarget.select();
      }}
      oninput={(e) => (typed = e.currentTarget.value)}
      onblur={() => (typing = false)}
      onkeydown={(e) => {
        if (e.key !== "Enter") return;
        e.stopPropagation();
        go(typed);
        e.currentTarget.blur();
      }}
    /> / {pages}
  </label>
  <span class="zoom">
    <button title="Ctrl+-" aria-label={l("Küçült", "Zoom out")} {disabled} onclick={() => step(false)}>−</button>
    <button class="percent" title={l("Metne sığdır (Ctrl+4)", "Fit the text (Ctrl+4)")} {disabled} onclick={fit}>{tr ? `%${Math.round(zoom)}` : `${Math.round(zoom)}%`}</button>
    <button title="Ctrl++" aria-label={l("Büyüt", "Zoom in")} {disabled} onclick={() => step(true)}>+</button>
  </span>
  <button class="lens" title={l("Büyüteç: sayfada basılı tut", "Magnifier: hold it down on the page")} aria-label={l("Büyüteç", "Magnifier")} aria-pressed={lens} {disabled} onclick={magnify}><Icon name="lens" /></button>
  <button class="build" title="F5" disabled={building} onclick={rebuild}>{building ? l("Hazırlanıyor…", "Making it…") : l("Yenile", "Refresh")}</button>
  <button title="Ctrl+F" aria-pressed={finding} {disabled} onclick={find}>{l("Ara", "Search")}</button>
  <span class="rest" bind:this={rest}>
    <button aria-expanded={menu} aria-haspopup="menu" onclick={() => (menu = !menu)}>{l("Daha", "More")}</button>
    {#if menu}{@render more()}{/if}
  </span>
  <button onclick={close}>{l("Kapat", "Close")}</button>
</div>

<style>
  .line {
    position: relative;
    z-index: 6;
    display: flex;
    flex: none;
    gap: 16px;
    align-items: stretch;
    height: 40px;
    padding: 0 16px;
    color: var(--chrome-muted);
    font: 14px var(--sans);
    white-space: nowrap;
    background: var(--page);
    border-bottom: 1px solid var(--chrome-line);
  }
  label {
    display: flex;
    gap: 5px;
    align-items: center;
    font-variant-numeric: tabular-nums;
  }
  input {
    width: 2.6em;
    padding: 2px 4px;
    color: var(--chrome-fg);
    font: inherit;
    text-align: right;
    background: none;
    border: 1px solid var(--chrome-line);
  }
  input:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  button {
    padding: 0;
    color: inherit;
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    color: var(--chrome-fg);
  }
  button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: -2px;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  [aria-pressed="true"],
  [aria-expanded="true"] {
    color: var(--chrome-fg);
    box-shadow: inset 0 -4px var(--chrome-fg);
  }
  .zoom {
    display: flex;
  }
  .zoom button {
    min-width: 24px;
  }
  .zoom .percent {
    min-width: 3.4em;
    font-variant-numeric: tabular-nums;
  }
  .lens {
    display: flex;
    align-items: center;
    padding: 0 4px;
  }
  .build {
    margin-left: auto;
  }
  .rest {
    display: flex;
  }
  @media (max-width: 900px) {
    .line {
      gap: 12px;
      padding: 0 14px;
    }
  }
  /* Two fingers do it there. */
  @media (max-width: 900px), (pointer: coarse) {
    .zoom {
      display: none;
    }
  }
</style>
