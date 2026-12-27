<script lang="ts">
  // The play's headings down the left of the writing, as in the terminal
  // app's margin: a click goes there, the cursor's one is marked. It folds
  // away to a strip, an act folds its scenes, its edge is dragged wider, and
  // a scene or act is dragged to another place, as on the board.
  import { drag } from "./pointer";
  import type { Card, Head } from "./api";

  let {
    tr,
    heads,
    cards,
    at,
    open,
    width,
    locked,
    go,
    move,
    toggle,
    resized,
  }: {
    tr: boolean;
    heads: Head[];
    /// The board's cards, for where a heading may go.
    cards: Card[];
    at: number;
    open: boolean;
    /// In pixels, dragged by hand; 0 is its own.
    width: number;
    locked: boolean;
    go: (from: number) => void;
    move: (card: number, to: number) => void;
    toggle: () => void;
    resized: (w: number) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const OWN = 220;
  const LEAST = 140;
  const MOST = 440;

  const here = $derived(heads.filter((h) => h.from <= at).length - 1);
  let list: HTMLElement | undefined = $state();
  $effect(() => {
    void here;
    list?.querySelector(".on")?.scrollIntoView({ block: "nearest" });
  });

  // Folded acts, by their place among the acts: it stays while typing moves
  // their text.
  let folded = $state<number[]>([]);
  // Both made in one pass each time the headings change (every keystroke
  // that moves text): the act each heading is in, and the card it is.
  const actOf = $derived.by(() => {
    let n = -1;
    return heads.map((h) => (h.depth === 0 ? ++n : n));
  });
  const shown = (i: number) => heads[i].depth === 0 || !folded.includes(actOf[i]);
  function fold(i: number) {
    const n = actOf[i];
    folded = folded.includes(n) ? folded.filter((f) => f !== n) : [...folded, n];
  }

  // ---------------------------------------------------------- dragging

  /// The card each heading is: the last one starting at or before it. Both
  /// lists run down the play, so one walk finds them all.
  const cardOf = $derived.by(() => {
    let c = -1;
    return heads.map((h) => {
      while (c + 1 < cards.length && cards[c + 1].at <= h.from) c++;
      return c;
    });
  });
  let dragging = $state<number | null>(null);
  /// Where it would go: before this heading, or past the last one (-1).
  let over = $state<number | null>(null);
  const placeOf = (i: number) => (i < 0 ? cards.length : cardOf[i]);
  const can = (to: number) => dragging !== null && dragging >= 0 && to !== dragging && !!cards[dragging]?.places.includes(to);

  /// The heading it would go before if let go on heading `i`. The heading
  /// right below is where it stands already: then past that one.
  function target(i: number): number | null {
    const to = placeOf(i);
    if (can(to)) return i;
    if (dragging === null || dragging < 0 || i < 0 || to <= dragging) return null;
    const next = cards.findIndex((c, n) => n > dragging! && (c.act || !cards[dragging!].act));
    if (to !== next) return null;
    const past = cards[dragging].places.find((p) => p > to);
    return past === undefined ? null : cardOf.indexOf(past);
  }

  const zone = (i: number) => ({
    ondragover: (e: DragEvent) => {
      const t = target(i);
      if (t === null) return;
      e.preventDefault();
      over = t;
    },
    ondragleave: () => (over = null),
    ondrop: (e: DragEvent) => {
      e.preventDefault();
      const t = target(i);
      if (dragging !== null && t !== null) move(dragging, placeOf(t));
      dragging = over = null;
    },
  });

  // ------------------------------------------------------------ width

  let dragged = $state(0);
  const shownWidth = $derived(dragged || width || OWN);
  function dragEdge(e: PointerEvent) {
    const startX = e.clientX;
    const from = shownWidth;
    drag(
      e,
      (m) => (dragged = Math.round(Math.min(MOST, Math.max(LEAST, from + m.clientX - startX)))),
      () => {
        if (dragged) resized(dragged);
        dragged = 0;
      },
    );
    e.preventDefault();
  }
</script>

{#if open}
  <nav class="scene-list" aria-label={l("Sahneler", "Scenes")} style:width="{shownWidth}px" style:--list-w="{shownWidth}px">
    <div class="bar">
      <span>{l("Sahneler", "Scenes")}</span>
      <button class="hide" title={l("Listeyi gizle", "Hide the list")} onclick={toggle}>‹</button>
    </div>
    <div class="rows" bind:this={list}>
      {#each heads as h, i (h.from)}
        {#if shown(i)}
          <div
            class={["row", { top: h.depth === 0, on: i === here, hidden: h.hidden, over: over === i, dragging: dragging !== null && dragging === cardOf[i] }]}
            draggable={!locked && cards.length > 0}
            ondragstart={(e) => {
              dragging = cardOf[i];
              e.dataTransfer?.setData("text/plain", h.label);
              if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
            }}
            ondragend={() => (dragging = over = null)}
            role="listitem"
            {...zone(i)}
          >
            {#if h.depth === 0}
              <button class="fold" title={folded.includes(actOf[i]) ? l("Sahneleri göster", "Show its scenes") : l("Sahneleri katla", "Fold its scenes")} onclick={() => fold(i)}>
                {folded.includes(actOf[i]) ? "▸" : "▾"}
              </button>
            {/if}
            <button class="go" title={h.label} onclick={() => go(h.from)}>{h.label}</button>
          </div>
        {/if}
      {/each}
      <div class={["end", { over: over === -1 }]} role="listitem" {...zone(-1)}></div>
    </div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="edge"
      title={l("Sürükle; çift tık: varsayılan", "Drag; double click: its own width")}
      onpointerdown={dragEdge}
      ondblclick={() => resized(0)}
    ></div>
  </nav>
{:else}
  <button class="rail" title={l("Sahneleri göster", "Show the scenes")} aria-label={l("Sahneleri göster", "Show the scenes")} onclick={toggle}>›</button>
{/if}

<style>
  .scene-list {
    position: absolute;
    inset: 0 auto 0 0;
    /* Over the page's edge: the handle reaches past it. */
    z-index: 2;
    display: flex;
    flex-direction: column;
    background: var(--desk);
    border-right: 1px solid var(--chrome-line);
    font: 12.5px var(--sans, system-ui);
  }
  .bar {
    display: flex;
    align-items: center;
    padding: 6px 4px 2px 14px;
    color: var(--chrome-muted);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }
  .bar span {
    flex: 1;
  }
  .hide,
  .fold,
  .rail {
    padding: 0;
    color: var(--chrome-muted);
    background: none;
    border: 0;
    cursor: pointer;
  }
  .hide {
    width: 24px;
    height: 22px;
    font-size: 16px;
    border-radius: 4px;
  }
  .hide:hover,
  .rail:hover {
    color: var(--accent-ink);
    background: var(--chrome-2);
  }
  .rows {
    flex: 1;
    min-height: 0;
    padding: 2px 6px 40px;
    overflow-y: auto;
  }
  .row {
    display: flex;
    align-items: center;
    border-top: 2px solid transparent;
    border-radius: 4px;
  }
  .row.over,
  .end.over {
    border-top-color: var(--accent-ink);
  }
  .row.dragging {
    opacity: 0.4;
  }
  .row:hover {
    background: var(--chrome-2);
  }
  .fold {
    flex: none;
    width: 16px;
    font-size: 10px;
  }
  .go {
    flex: 1;
    min-width: 0;
    padding: 3px 8px 3px 20px;
    overflow: hidden;
    color: var(--faint, var(--chrome-muted));
    font: inherit;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .row.top {
    margin-top: 6px;
  }
  .row.top .go {
    padding-left: 2px;
    color: var(--chrome-muted);
    font-weight: 600;
  }
  .row.hidden .go {
    font-style: italic;
  }
  .row.on .go {
    color: var(--accent-ink);
    font-weight: 600;
  }
  .row[draggable="true"] {
    cursor: grab;
  }
  .end {
    height: 24px;
    border-top: 2px solid transparent;
  }
  .edge {
    position: absolute;
    top: 0;
    right: -4px;
    bottom: 0;
    width: 7px;
    cursor: col-resize;
    touch-action: none;
  }
  .edge:hover {
    background: var(--chrome-line);
  }
  :global(:root[data-screen="new"]) .scene-list {
    font-size: 14px;
    background: var(--chrome);
    border-right: 0;
  }
  :global(:root[data-screen="new"]) .bar {
    font-size: 13px;
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
  }
  :global(:root[data-screen="new"]) .go {
    padding-block: 5px;
    color: var(--chrome-fg);
  }
  :global(:root[data-screen="new"]) .row.top .go {
    color: var(--chrome-muted);
    font-weight: 400;
  }
  :global(:root[data-screen="new"]) .row {
    border-radius: 0;
  }
  :global(:root[data-screen="new"]) .row.on {
    background: var(--chrome-2);
  }
  :global(:root[data-screen="new"]) .row.on .go {
    font-weight: 700;
  }
  .rail {
    position: absolute;
    inset: 0 auto 0 0;
    width: 18px;
    font-size: 14px;
    background: var(--desk);
    border-right: 1px solid var(--chrome-line);
    border-radius: 0;
  }
</style>
