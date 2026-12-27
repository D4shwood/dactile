<script lang="ts">
  // The whole play down the right edge: a block a scene, as tall as the
  // scene is long, in its colour; the one being written stands out. A click
  // goes there. A gap parts the acts.
  import type { Head, ScenePart } from "./api";
  import { sayTime, sceneColor } from "./scenes";

  let { tr, parts, heads, at, go }: { tr: boolean; parts: ScenePart[]; heads: Head[]; at: number; go: (from: number) => void } = $props();

  const here = $derived(parts.filter((p) => p.at <= at).length - 1);
  const acts = $derived(heads.filter((h) => h.depth === 0).map((h) => h.from));
  /// An act starts between this scene and the one before.
  const opens = (i: number) => i > 0 && acts.some((a) => a > parts[i - 1].at && a <= parts[i].at);
  const said = (p: ScenePart) => `${p.label}. ${p.place}`.replace(/\. $/, "") + ` · ${sayTime(p.secs, tr)}`;
</script>

<nav class="map" aria-label={tr ? "Oyunun haritası" : "Map of the play"}>
  {#each parts as p, i (i)}
    <button
      class={{ opens: opens(i) }}
      aria-current={i === here}
      aria-label={said(p)}
      title={said(p)}
      style:--c={sceneColor(p.color, i)}
      style:flex-grow={Math.max(p.secs, 1)}
      onclick={() => go(p.at)}
    ></button>
  {/each}
</nav>

<style>
  .map {
    position: absolute;
    top: 16px;
    right: 18px;
    bottom: 16px;
    z-index: 2;
    display: flex;
    flex-direction: column;
    gap: 3px;
    width: 14px;
  }
  button {
    flex: 1 1 0;
    min-height: 3px;
    padding: 0;
    background: color-mix(in srgb, var(--c) 42%, var(--page));
    border: 0;
    cursor: pointer;
  }
  .opens {
    margin-top: 12px;
  }
  button:hover {
    background: color-mix(in srgb, var(--c) 75%, var(--page));
  }
  button[aria-current="true"] {
    background: var(--c);
  }
  button:focus-visible {
    outline: 2px solid var(--mark);
    outline-offset: 2px;
  }
  @container (max-width: 620px) {
    .map {
      display: none;
    }
  }
</style>
