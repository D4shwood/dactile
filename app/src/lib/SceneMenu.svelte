<script lang="ts">
  // What a scene offers, from the list and from its card: its colour, its
  // summary, and on a card a step earlier or later.
  import { SCENE_COLORS, sceneColor } from "./scenes";
  import { onScreen } from "./pointer";

  let {
    tr,
    color,
    x,
    y,
    paint,
    sum,
    earlier,
    later,
    close,
  }: {
    tr: boolean;
    /// The one chosen, "" for its own.
    color: string;
    x: number;
    y: number;
    paint: (color: string) => void;
    sum: () => void;
    earlier?: (() => void) | null;
    later?: (() => void) | null;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  /// Done first: closing takes the menu, and what it was for, away.
  const act = (f: () => void) => () => {
    f();
    close();
  };
  function onkeydown(e: KeyboardEvent) {
    const all = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("button:not(:disabled)")];
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) all[(all.indexOf(document.activeElement as HTMLElement) + step + all.length) % all.length].focus();
    else if (e.key === "Escape") close();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
  const ready = (box: HTMLElement) => {
    onScreen(box);
    box.focus();
  };
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="scrim" onclick={close} oncontextmenu={(e) => (e.preventDefault(), close())}></div>
<div class="menu" role="menu" tabindex="-1" aria-label={l("Sahne", "Scene")} {@attach ready} style:left="{x}px" style:top="{y}px" {onkeydown}>
  <button role="menuitem" onclick={act(sum)}>{l("Özet yaz", "Write a summary")}</button>
  {#if earlier !== undefined}
    <button role="menuitem" disabled={!earlier} onclick={act(earlier ?? close)}>{l("Öne al", "Move earlier")}</button>
    <button role="menuitem" disabled={!later} onclick={act(later ?? close)}>{l("Sona doğru al", "Move later")}</button>
  {/if}
  <hr />
  {#each SCENE_COLORS as [c, t, e] (c)}
    <button class="paint" role="menuitemradio" aria-checked={color === c} style:--c={sceneColor(c, 0)} onclick={act(() => paint(c))}>{l(t, e)}</button>
  {/each}
  <button class="paint" role="menuitemradio" aria-checked={!color} onclick={act(() => paint(""))}>{l("Kendiliğinden", "Automatic")}</button>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 40;
  }
  .menu {
    position: fixed;
    z-index: 41;
    display: flex;
    flex-direction: column;
    width: 180px;
    padding: 6px 0;
    background: var(--page);
    border: 1px solid var(--chrome-fg);
  }
  .menu button {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 6px 14px;
    color: var(--chrome-fg);
    font: 14px var(--sans);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .menu .paint::before {
    content: "";
    width: 14px;
    height: 14px;
    background: var(--c, none);
  }
  .menu button:hover,
  .menu button:focus-visible {
    background: var(--chrome-2);
  }
  .menu [aria-checked="true"] {
    font-weight: 700;
  }
  .menu:focus {
    outline: none;
  }
  .menu button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  hr {
    width: 100%;
    margin: 6px 0;
    border: 0;
    border-top: 1px solid var(--chrome-line);
  }
</style>
