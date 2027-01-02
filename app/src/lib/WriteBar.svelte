<script lang="ts">
  // Who speaks, a direction, a scene, each a button. Over a screen's
  // keyboard, which has no Tab and keeps ( and # a page away, always; with a
  // mouse for who is new here, until they close it.
  import type { View } from "./api";
  import { WHO } from "./color";

  let {
    tr,
    cast,
    lately,
    now,
    asked = "",
    speaker,
    direction,
    scene,
    quit = null,
    close = null,
  }: {
    tr: boolean;
    cast: View["cast"];
    /// The scene's speakers, the last to speak first: they stand first.
    lately: string[];
    /// Who speaks where the cursor is.
    now: string | null;
    /// The one the rehearsal asks for: an alias, "direction" or "scene".
    asked?: string;
    speaker: (alias: string) => void;
    direction: () => void;
    scene: () => void;
    /// Out of the rehearsal, while in it.
    quit?: (() => void) | null;
    /// The bar closed: with a mouse.
    close?: (() => void) | null;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  /// In the cast's own order among the scene's, so that a name stays where
  /// the thumb left it while the talk goes round.
  const names = $derived(
    cast
      .map((c, i) => ({ ...c, i }))
      .sort((a, b) => Number(lately.includes(b.alias)) - Number(lately.includes(a.alias)) || a.i - b.i),
  );
  /// The keyboard stays up, and the cursor where it was.
  const keep = (e: Event) => e.preventDefault();
</script>

<div class="writebar" role="toolbar" tabindex="-1" aria-label={l("Yazı çubuğu", "Writing bar")} onmousedown={keep}>
  <div class="names">
    {#each names as c (c.alias)}
      <button type="button" style:--c="var(--who-{c.i % WHO})" class={{ asked: asked === c.alias && now !== c.alias }} aria-pressed={now === c.alias} title={l("Klavyede: ad ve iki nokta; sözün başında Tab", "On the keyboard: the name and a colon; Tab before the words")} onclick={() => speaker(c.alias)}>{c.name}</button>
    {/each}
  </div>
  <button type="button" class={{ asked: asked === "direction" }} title={l("Klavyede: (", "On the keyboard: (")} onclick={direction}>{l("Yönerge", "Direction")}</button>
  <button type="button" class={{ asked: asked === "scene" }} title={l("Klavyede: ## ve boşluk", "On the keyboard: ## and a space")} onclick={scene}>{l("Sahne", "Scene")}</button>
  {#if quit}
    <button type="button" class="out" aria-label={l("Eğitimi bırak", "Leave the rehearsal")} onclick={quit}><span class="long">{l("Eğitimi bırak", "Leave the rehearsal")}</span><span class="short">{l("Bırak", "Leave")}</span></button>
  {:else if close}
    <button type="button" class="out" title={l("Ayarlar'dan geri açılır", "The settings bring it back")} onclick={close}>{l("Kapat", "Close")}</button>
  {/if}
</div>

<style>
  .writebar {
    display: flex;
    flex: none;
    height: 48px;
    font: 15px var(--sans);
    white-space: nowrap;
    background: var(--page);
    border-top: 1px solid var(--chrome-line);
    outline: none;
  }
  .names {
    display: flex;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    border-right: 1px solid var(--chrome-line);
    scrollbar-width: none;
  }
  button {
    flex: none;
    min-width: 52px;
    padding: 0 14px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .names button {
    color: var(--c);
  }
  :global(:root[data-who="off"]) .names button {
    color: var(--chrome-fg);
  }
  button:hover {
    text-decoration: underline;
    text-underline-offset: 4px;
  }
  .out {
    color: var(--chrome-muted);
    border-left: 1px solid var(--chrome-line);
  }
  .short {
    display: none;
  }
  /* With a mouse they stand together; under a thumb at the two sides. */
  @media (pointer: fine) {
    .writebar {
      height: 40px;
      border-top: 0;
      border-bottom: 1px solid var(--chrome-line);
    }
    .names {
      flex: 0 1 auto;
    }
    .out {
      margin-left: auto;
    }
  }
  @media (max-width: 720px) {
    .long {
      display: none;
    }
    .short {
      display: inline;
    }
  }
  [aria-pressed="true"] {
    font-weight: 700;
    box-shadow: inset 0 4px currentcolor;
  }
  .names:empty {
    border: 0;
  }
  .asked {
    background: var(--marker);
  }
  button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: -2px;
  }
</style>
