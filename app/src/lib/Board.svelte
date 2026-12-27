<script lang="ts">
  // The board: each act a column of its scene cards. A card dragged to a
  // place moves its scene in the text (structure::relocate on the Rust
  // side); a dragged act takes its scenes along.
  import type { Card } from "./api";
  import { Moving } from "./moving.svelte";

  let {
    tr,
    cards,
    move,
    open,
    close,
    summaries = {},
  }: {
    tr: boolean;
    cards: Card[];
    /// Scene summaries by where their card starts.
    summaries?: Record<number, string>;
    move: (card: number, to: number) => void;
    open: (at: number) => void;
    close: () => void;
  } = $props();

  const m = new Moving(
    () => cards,
    (card, to) => move(card, to),
  );
  const { zone, held, endOf, headTarget } = m;
</script>

<div class="board">
  <div class="head">
    <strong>{tr ? "Pano" : "Board"}</strong>
    <span class="muted">
      {tr
        ? "Bir sahneyi sürükleyip başka yere bırak; perdeyi sürüklersen sahneleriyle gider. Çift tık: sahneye git."
        : "Drag a scene to another place; an act takes its scenes along. Double-click: go to the scene."}
    </span>
    <span class="grow"></span>
    <span class="ui-chip">{cards.filter((c) => !c.act).length} {tr ? "sahne" : "scenes"}</span>
    <button class="ui-btn small" onclick={close}>{tr ? "Sayfaya dön" : "Back to the page"} ✕</button>
  </div>
  <div class="cols">
    {#each m.columns as col, ci}
      <section class={["col", { target: col.act !== null && m.over === headTarget(ci) }]}>
        {#if col.act !== null}
          {const a = $derived(cards[col.act])}
          <div
            class={["act", { hidden: a.hidden }]}
            draggable="true"
            role="listitem"
            {...held(col.act)}
            ondblclick={() => open(a.at)}
            {...zone(() => headTarget(ci))}
          >
            <div class="label">{a.label}</div>
            {#if a.title}<div class="title">{a.title}</div>{/if}
            <div class="sum">
              {col.scenes.length} {tr ? "sahne" : "scenes"} · {col.scenes.reduce((n, i) => n + cards[i].lines, 0)} {tr ? "replik" : "lines"}
            </div>
          </div>
        {:else}
          <div class="act none">{tr ? "Perdesiz" : "No act"}</div>
        {/if}
        {#each col.scenes as i, n}
          {const c = $derived(cards[i])}
          <div class={["slot", { on: m.over === i }]} {...zone(() => i)}></div>
          <div
            class={["card", { hidden: c.hidden, lifted: m.dragging === i }]}
            draggable="true"
            role="listitem"
            {...held(i)}
            ondblclick={() => open(c.at)}
            {...zone(m.onCard(ci, n))}
          >
            <div class="label">{c.label}</div>
            <div class="title">{c.title || "—"}</div>
            {#if summaries[c.at]}<div class="summary">{summaries[c.at]}</div>{/if}
            <div class="lines">{c.lines} {tr ? "replik" : "lines"}</div>
          </div>
        {/each}
        <div class={["slot end", { on: m.over === endOf(ci) }]} {...zone(() => endOf(ci))}></div>
      </section>
    {/each}
  </div>
</div>

<style>
  .summary {
    margin: 4px 0 2px;
    font-family: var(--serif);
    font-style: italic;
    font-size: 12.5px;
    line-height: 1.35;
    color: var(--chrome-muted);
  }
  .board {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--desk);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 14px;
    background: var(--chrome);
    border-bottom: 1px solid var(--chrome-line);
  }
  .muted {
    color: var(--chrome-muted);
    font-size: 12px;
  }
  .grow {
    flex: 1;
  }
  .cols {
    flex: 1;
    display: flex;
    gap: 16px;
    padding: 18px;
    overflow: auto;
    align-items: flex-start;
  }
  .col {
    width: 240px;
    flex: none;
    background: color-mix(in srgb, var(--chrome) 70%, transparent);
    border-radius: var(--r-lg);
    padding: 10px;
    border: 2px solid transparent;
  }
  .col.target {
    border-color: var(--claret);
  }
  .act {
    padding: 9px 12px;
    border-radius: var(--r-md);
    background: var(--claret);
    color: var(--on-claret);
    cursor: grab;
    margin-bottom: 4px;
  }
  .act.none {
    background: var(--chrome-2);
    color: var(--chrome-muted);
    cursor: default;
  }
  .act .label {
    font-weight: 700;
    letter-spacing: 0.06em;
  }
  .act .title {
    font-size: 12px;
    opacity: 0.9;
  }
  .act .sum {
    margin-top: 4px;
    font-size: 11px;
    opacity: 0.75;
  }
  .card {
    background: var(--page);
    color: var(--fg);
    border: 1px solid color-mix(in srgb, var(--fg) 8%, transparent);
    border-left: 3px solid var(--heading);
    border-radius: var(--r-md);
    padding: 9px 12px;
    box-shadow: var(--sh-1);
    cursor: grab;
    font-family: var(--serif);
    transition:
      box-shadow 0.12s,
      transform 0.12s;
  }
  .card:hover {
    box-shadow: var(--sh-2);
    transform: translateY(-1px);
  }
  .card.lifted {
    opacity: 0.4;
  }
  .card.hidden,
  .act.hidden {
    opacity: 0.55;
    font-style: italic;
  }
  .card .label {
    font-family: var(--sans);
    font-size: 11px;
    font-weight: 700;
    color: var(--heading);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
  .card .title {
    font-size: 15px;
    line-height: 1.25;
    margin: 2px 0 4px;
  }
  .card .lines {
    font-family: var(--sans);
    font-size: 11px;
    color: var(--muted);
  }
  .slot {
    height: 8px;
    border-radius: 4px;
    margin: 2px 0;
  }
  .slot.end {
    height: 18px;
  }
  .slot.on {
    height: 22px;
    background: color-mix(in srgb, var(--claret) 18%, transparent);
    border: 2px dashed var(--claret);
  }
</style>
