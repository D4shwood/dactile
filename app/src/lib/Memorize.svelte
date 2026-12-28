<script lang="ts">
  // Learning a role by heart: the cues before the role's line, the line
  // itself hidden; Space shows its first letters, then all of it, then goes
  // on to the next.
  import { onMount, tick, untrack } from "svelte";
  import type { Memo } from "./api";

  let { tr, memo: start, close }: { tr: boolean; memo: Memo; close: () => void } = $props();

  // Read once: the role doesn't change under it, and the parent lets go
  // of it on closing.
  const memo = untrack(() => start);

  const l = (t: string, e: string) => (tr ? t : e);
  /// The line being asked, an index into the cues.
  let at = $state(memo.at);
  /// 0 hidden, 1 first letters, 2 all of it.
  let shown = $state(0);
  let root: HTMLElement;
  let list = $state<HTMLElement>();

  const ours = $derived(memo.cues.flatMap((c, i) => (c.ours ? [i] : [])));
  const k = $derived(ours.indexOf(at));
  /// Enough of what comes before it to find the way in.
  const from = $derived(Math.max(0, at - 40));
  let ended = $state(false);

  function to(i: number) {
    at = i;
    shown = 0;
    ended = false;
  }

  function more() {
    const next = ours[k + 1];
    if (shown < 2) shown++;
    else if (next !== undefined) to(next);
    else ended = true;
  }
  function skip() {
    if (ours[k + 1] !== undefined) to(ours[k + 1]);
  }
  function before() {
    if (k > 0) to(ours[k - 1]);
  }

  function onkey(e: KeyboardEvent) {
    // On a button, Space and Enter press it.
    if ((e.key === " " || e.key === "Enter") && e.target instanceof HTMLButtonElement) return;
    switch (e.key) {
      case " ":
      case "Enter":
        more();
        break;
      case "ArrowDown":
      case "ArrowRight":
        skip();
        break;
      case "Backspace":
      case "ArrowUp":
      case "ArrowLeft":
        before();
        break;
      default:
        return;
    }
    e.preventDefault();
  }

  // The asked line stays at the bottom, the cues above it.
  $effect(() => {
    void at;
    void shown;
    void tick().then(() => list?.scrollTo({ top: list.scrollHeight }));
  });

  onMount(() => root.focus());
</script>

<svelte:window onkeydown={onkey} />

<div class="memo" tabindex="-1" bind:this={root}>
  <div class="head">
    <span class="whose">{memo.who}</span>
    {#if ours.length}<span class="muted">{l(`${ours.length} replikten ${k + 1}.`, `line ${k + 1} of ${ours.length}`)}</span>{/if}
    <span class="grow"></span>
    <button onclick={close}>{l("Kapat", "Close")}</button>
  </div>
  {#if ours.length === 0}
    <p class="empty">{l("Bu rolün repliği yok.", "This role has no lines.")}</p>
  {:else}
    <div class="cues" bind:this={list}>
      <div class="column">
        {#each memo.cues.slice(from, at + 1) as c, i (from + i)}
          {const asked = $derived(from + i === at)}
          <p class={{ heading: c.heading, ours: c.ours, asked, direction: !c.who && !c.heading }}>
            {#if c.who}<b>{c.who}</b>{/if}
            {#if asked}{shown === 0 ? "…" : shown === 1 ? c.hint : c.text}{:else}{c.text}{/if}
          </p>
        {/each}
      </div>
    </div>
  {/if}
  <div class="keys">
    {#if ours.length}
      <!-- Pressed with the mouse, the keys stay with the play. -->
      <button class="next" title={l("Boşluk", "Space")} disabled={ended} onmousedown={(e) => e.preventDefault()} onclick={more}>
        {shown === 0 ? l("İlk harfleri göster", "Show the first letters") : shown === 1 ? l("Hepsini göster", "Show it all") : l("Sıradaki replik", "The next line")}
      </button>
      <button disabled={k === 0} onmousedown={(e) => e.preventDefault()} onclick={before}>{l("Önceki", "Back")}</button>
      <button disabled={k + 1 >= ours.length} onmousedown={(e) => e.preventDefault()} onclick={skip}>{l("Atla", "Skip")}</button>
      <span class={["muted", { hint: !ended }]}>{ended ? l("Rolün sonu.", "The end of the role.") : l("Boşluk tuşu da ilerletir.", "Space goes on too.")}</span>
    {/if}
  </div>
</div>

<style>
  /* The play's own page, the line being asked marked on it. */
  .memo {
    display: flex;
    flex-direction: column;
    height: 100%;
    color: var(--chrome-fg);
    font: 15px/1.45 var(--sans);
    background: var(--page);
    outline: none;
  }
  .head,
  .keys {
    display: flex;
    gap: 8px 20px;
    align-items: center;
    padding: 14px max(20px, calc((100% - 760px) / 2));
  }
  .whose {
    font-size: 20px;
    font-weight: 700;
  }
  .muted {
    color: var(--chrome-muted);
    font-size: 14px;
  }
  .grow {
    flex: 1;
  }
  button {
    padding: 6px 0;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:disabled {
    color: var(--chrome-muted);
    opacity: 0.6;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .empty {
    padding: 20px;
    color: var(--chrome-muted);
  }
  .cues {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px max(20px, calc((100% - 760px) / 2)) 24px;
  }
  .column {
    font: var(--page-size) / var(--line-spacing) var(--page-font);
  }
  .column p {
    margin: 0 0 0.35em;
    padding-left: 6.5em;
  }
  p b {
    float: left;
    width: 7em;
    margin: 0 0 0 -7.9em;
    padding-top: 0.12em;
    overflow: hidden;
    font-size: 0.82em;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .column .heading {
    margin-top: 1.2em;
    color: var(--fg);
    font-size: 1.2em;
    font-weight: 700;
    /* Its own size, the same edge. */
    padding-left: calc(6.5em / 1.2);
  }
  .direction,
  .ours {
    color: var(--chrome-muted);
  }
  .column .asked {
    padding: 0.3em 0.6em 0.3em 6.5em;
    color: var(--fg);
    background: var(--marker);
  }
  .asked b {
    margin-left: -7.6em;
  }
  .keys {
    flex-wrap: wrap;
    padding-block: 14px 24px;
    border-top: 1px solid var(--chrome-line);
  }
  .next {
    padding: 8px 18px;
    color: var(--on-claret);
    font-weight: 700;
    background: var(--claret);
  }
  .next:disabled {
    color: var(--on-claret);
  }
  @media (max-width: 720px) {
    .column p,
    .column .heading {
      padding-left: 0;
    }
    p b,
    .asked b {
      display: block;
      float: none;
      width: auto;
      margin: 0;
    }
    .column .asked {
      padding-inline: 8px;
    }
  }
  @media (pointer: coarse) {
    .hint {
      display: none;
    }
  }
</style>
