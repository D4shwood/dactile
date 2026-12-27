<script lang="ts">
  // The new look's cards: each act a row of its scenes, read across as the
  // play runs. A card is dragged to another place, its pin wears the
  // scene's colour and opens what else there is to do, a click goes to the
  // scene.
  import type { Card, ScenePart } from "./api";
  import { sayTime, sceneColor } from "./scenes";
  import { Moving } from "./moving.svelte";
  import SceneMenu from "./SceneMenu.svelte";

  let {
    tr,
    cards,
    parts,
    summaries,
    locked,
    move,
    paint,
    sum,
    open,
  }: {
    tr: boolean;
    cards: Card[];
    parts: ScenePart[];
    /// Scene summaries by where their card starts.
    summaries: Record<number, string>;
    locked: boolean;
    move: (card: number, to: number) => void;
    paint: (at: number, color: string) => void;
    sum: (at: number) => void;
    open: (at: number) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const m = new Moving(
    () => cards,
    (card, to) => move(card, to),
  );
  const { zone, held, endOf, headTarget } = m;

  const partAt = $derived(new Map(parts.map((p, i) => [p.at, { ...p, i }])));
  const secsOf = (scenes: number[]) => scenes.reduce((n, i) => n + (partAt.get(cards[i].at)?.secs ?? 0), 0);
  /// "2. Bahçe", "Ön Sahne: Avlu".
  const named = (c: Card) => {
    const p = partAt.get(c.at);
    if (!p) return c.title || c.label;
    return p.label + (p.place ? `${/^\d/.test(p.label) ? "." : ":"} ${p.place}` : "");
  };

  let menu = $state<{ card: number; x: number; y: number } | null>(null);
  const chosen = $derived(menu && cards[menu.card]);
  /// A place the card can go to on its own, before or after where it is.
  const step = (to: number | undefined) => (to === undefined ? null : () => move(menu!.card, to));

  function pinned(e: MouseEvent, card: number) {
    e.stopPropagation();
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { card, x: r.left, y: r.bottom };
  }
</script>

<div class="board">
  <div class="all">
    {#each m.columns as col, ci (ci)}
      <section>
        {#if col.act !== null}
          {const a = $derived(cards[col.act])}
          <header
            class={{ over: m.over === headTarget(ci) && m.dragging !== null && cards[m.dragging].act, hidden: a.hidden }}
            draggable={!locked}
            {...held(col.act)}
            {...zone(() => headTarget(ci))}
          >
            <h2><button onclick={() => open(a.at)}>{a.label}</button></h2>
            {#if a.title}<span>{a.title}</span>{/if}
            {#if secsOf(col.scenes)}<i>{sayTime(secsOf(col.scenes), tr)}</i>{/if}
          </header>
        {/if}
        <div class="cards">
          {#each col.scenes as i, n (i)}
            {const c = $derived(cards[i])}
            {const p = $derived(partAt.get(c.at))}
            <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
            <article
              class={["card", { hidden: c.hidden, lifted: m.dragging === i, before: m.over === i }]}
              draggable={!locked}
              role="button"
              tabindex="0"
              aria-label={named(c)}
              {...held(i)}
              {...zone(m.onCard(ci, n, true))}
              style:--c={p && sceneColor(p.color, p.i)}
              onclick={() => open(c.at)}
              onkeydown={(e) => e.key === "Enter" && e.target === e.currentTarget && (e.preventDefault(), open(c.at))}
              oncontextmenu={(e) => {
                if (!p || locked) return;
                e.preventDefault();
                menu = { card: i, x: e.clientX, y: e.clientY };
              }}
            >
              {#if p}
                <button class="pin" disabled={locked} title={l("Rengi, özeti, yeri", "Its colour, summary, place")} aria-label={l(`${named(c)}: rengi, özeti, yeri`, `${named(c)}: its colour, summary, place`)} onclick={(e) => pinned(e, i)}></button>
              {/if}
              <b>{named(c)}</b>
              {#if summaries[c.at]}<p>{summaries[c.at]}</p>{:else if p?.first}<p class="first">{p.first}</p>{/if}
              {#if p}<i>{sayTime(p.secs, tr)}, {c.lines} {l("replik", c.lines === 1 ? "line" : "lines")}</i>{/if}
            </article>
          {:else}
            <p class="none">{l("Bu perdede sahne yok.", "No scenes in this act.")}</p>
          {/each}
          <div class={["end", { before: m.over === endOf(ci) && !(m.dragging !== null && cards[m.dragging].act && ci < m.columns.length - 1) }]} role="presentation" {...zone(() => endOf(ci))}></div>
        </div>
      </section>
    {:else}
      <p class="none">{l("Henüz sahne yok.", "No scenes yet.")}</p>
    {/each}
    {#if cards.length && !locked}
      <p class="key">
        {l(
          "Kartı sürükleyip başka yere bırak; perde sahneleriyle gider. Raptiyede rengi ve özeti var.",
          "Drag a card to another place; an act takes its scenes along. The pin has its colour and summary.",
        )}
      </p>
    {/if}
  </div>
</div>

{#if menu && chosen}
  <SceneMenu
    {tr}
    x={menu.x}
    y={menu.y}
    color={partAt.get(chosen.at)?.color ?? ""}
    paint={(c) => paint(chosen.at, c)}
    sum={() => sum(chosen.at)}
    earlier={step(chosen.places.filter((p) => p < menu!.card).at(-1))}
    later={step(chosen.places.find((p) => p > menu!.card))}
    close={() => (menu = null)}
  />
{/if}

<style>
  .board {
    --card: color-mix(in srgb, var(--page) 91%, var(--chrome-fg));
    height: 100%;
    overflow: auto;
    color: var(--chrome-fg);
    font: 15px/1.45 var(--sans);
    background: var(--page);
  }
  .all {
    max-width: 1500px;
    margin: 0 auto;
    padding: 36px clamp(16px, 4vw, 56px) 80px;
  }
  section {
    margin-bottom: 44px;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    align-items: baseline;
    padding: 4px 0 8px;
    border-top: 3px solid transparent;
    cursor: grab;
  }
  h2 {
    margin: 0;
    font-size: 19px;
    font-weight: 700;
  }
  h2 button {
    padding: 0;
    color: inherit;
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  header span,
  header i,
  .none,
  .key {
    color: var(--chrome-muted);
  }
  i {
    font-style: normal;
    font-variant-numeric: tabular-nums;
  }
  header.over {
    border-top-color: var(--mark);
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(220px, 100%), 1fr));
    gap: 26px 18px;
    padding-top: 12px;
  }
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 150px;
    padding: 26px 16px 12px;
    background: var(--card);
    cursor: pointer;
  }
  .card:hover {
    background: color-mix(in srgb, var(--card) 92%, var(--chrome-fg));
  }
  .card:focus-visible,
  .pin:focus-visible,
  h2 button:focus-visible {
    outline: 2px solid var(--mark);
    outline-offset: 2px;
  }
  .card b {
    line-height: 1.3;
    overflow-wrap: anywhere;
  }
  .card p {
    display: -webkit-box;
    margin: 6px 0 12px;
    overflow: hidden;
    font-size: 14px;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 4;
    line-clamp: 4;
  }
  .card .first,
  .card i {
    color: var(--chrome-muted);
  }
  .card i {
    margin-top: auto;
    font-size: 13px;
  }
  .card.lifted {
    opacity: 0.4;
  }
  .card.hidden,
  header.hidden {
    font-style: italic;
    opacity: 0.6;
  }
  /* Where it would go: a line between two cards. */
  .before::before {
    content: "";
    position: absolute;
    inset: 0 auto 0 -11px;
    width: 4px;
    background: var(--mark);
  }
  .end {
    position: relative;
    min-height: 24px;
  }
  /* The pin holds the card at its top edge; what it can be pressed by is
     wider than what shows. */
  .pin {
    position: absolute;
    top: -17px;
    left: calc(50% - 17px);
    width: 34px;
    height: 34px;
    padding: 0;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .pin::after {
    content: "";
    position: absolute;
    inset: 9px;
    background: var(--c);
    border-radius: 50%;
  }
  .pin:hover:not(:disabled)::after {
    inset: 7px;
  }
  .none {
    margin: 0;
  }
  .key {
    margin: 0;
    font-size: 13px;
  }
</style>
