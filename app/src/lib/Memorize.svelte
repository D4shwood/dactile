<script lang="ts">
  // Learning a role by heart: the cues before the role's line, the line
  // itself hidden; Space shows its first letters, then all of it, then goes
  // on to the next.
  import { onMount, tick, untrack } from "svelte";
  import type { Memo } from "./api";

  let { tr, modern = false, memo: start, close }: { tr: boolean; modern?: boolean; memo: Memo; close: () => void } = $props();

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

<div class={["memo", { modern }]} tabindex="-1" bind:this={root}>
  <div class="head">
    {#if !modern}<strong>{l("Ezber", "Memorize")}</strong>{/if}
    <span class="whose">{memo.who}</span>
    {#if ours.length}<span class="muted">{modern ? l(`${ours.length} replikten ${k + 1}.`, `line ${k + 1} of ${ours.length}`) : `${k + 1}/${ours.length}`}</span>{/if}
    <span class="grow"></span>
    <button onclick={close}>{l("Kapat", "Close")}{modern ? "" : " · Esc"}</button>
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
    {#if modern}
      {#if ours.length}
        <!-- Pressed with the mouse, the keys stay with the play. -->
        <button class="next" title={l("Boşluk", "Space")} disabled={ended} onmousedown={(e) => e.preventDefault()} onclick={more}>
          {shown === 0 ? l("İlk harfleri göster", "Show the first letters") : shown === 1 ? l("Hepsini göster", "Show it all") : l("Sıradaki replik", "The next line")}
        </button>
        <button disabled={k === 0} onmousedown={(e) => e.preventDefault()} onclick={before}>{l("Önceki", "Back")}</button>
        <button disabled={k + 1 >= ours.length} onmousedown={(e) => e.preventDefault()} onclick={skip}>{l("Atla", "Skip")}</button>
        <span class={["muted", { hint: !ended }]}>{ended ? l("Rolün sonu.", "The end of the role.") : l("Boşluk tuşu da ilerletir.", "Space goes on too.")}</span>
      {/if}
    {:else if ended}
      {l("Rolün sonu. Esc kapatır.", "The end of the role. Esc closes.")}
    {:else if shown === 0}
      {l("Boşluk ilk harfler · ⌫ önceki · ↓ atla · Esc kapat", "Space first letters · ⌫ back · ↓ skip · Esc close")}
    {:else if shown === 1}
      {l("Boşluk hepsini göster · ⌫ önceki · ↓ atla · Esc kapat", "Space show it all · ⌫ back · ↓ skip · Esc close")}
    {:else}
      {l("Boşluk sıradaki · ⌫ önceki · Esc kapat", "Space next · ⌫ back · Esc close")}
    {/if}
  </div>
</div>

<style>
  .memo {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--chrome);
    color: var(--chrome-fg);
    outline: none;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 14px;
    border-bottom: 1px solid var(--chrome-line);
  }
  .head strong {
    font: 600 15px var(--serif);
    color: var(--accent-ink);
  }
  .muted {
    color: var(--chrome-muted);
    font-size: 12px;
  }
  .grow {
    flex: 1;
  }
  button {
    border: 1px solid var(--chrome-line);
    background: var(--chrome);
    color: var(--chrome-fg);
    border-radius: 4px;
    padding: 3px 10px;
    cursor: pointer;
  }
  .empty {
    padding: 20px;
    color: var(--chrome-muted);
  }
  .cues {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 20px;
  }
  .column {
    max-width: 44em;
    margin: 0 auto;
    font: 17px/1.5 var(--serif);
  }
  p {
    margin: 0 0 0.6em;
  }
  p b {
    margin-right: 0.5em;
    font-size: 0.85em;
    letter-spacing: 0.03em;
  }
  .heading {
    margin-top: 1em;
    font-weight: 700;
    color: var(--accent-ink);
  }
  .direction {
    font-style: italic;
    color: var(--chrome-muted);
  }
  .ours {
    color: var(--chrome-muted);
  }
  .asked {
    padding: 0.4em 0.6em;
    border-left: 3px solid var(--accent-ink);
    color: var(--chrome-fg);
    font-weight: 600;
  }
  .keys {
    padding: 6px 14px;
    border-top: 1px solid var(--chrome-line);
    font-size: 12px;
    color: var(--chrome-muted);
  }

  /* The new look: the play's own page, the line being asked marked on it. */
  .modern {
    font: 15px/1.45 var(--sans);
    background: var(--page);
  }
  .modern .head,
  .modern .keys {
    gap: 8px 20px;
    padding: 14px max(20px, calc((100% - 760px) / 2));
    border: 0;
  }
  .modern .whose {
    font-size: 20px;
    font-weight: 700;
  }
  .modern .muted {
    font-size: 14px;
  }
  .modern button {
    padding: 6px 0;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 0;
    border-radius: 0;
  }
  .modern button:disabled {
    color: var(--chrome-muted);
    opacity: 0.6;
    cursor: default;
  }
  .modern button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .modern .cues {
    padding: 8px max(20px, calc((100% - 760px) / 2)) 24px;
  }
  .modern .column {
    max-width: none;
    font: var(--page-size) / var(--line-spacing) var(--page-font);
  }
  .modern .column p {
    margin: 0 0 0.35em;
    padding-left: 6.5em;
  }
  .modern p b {
    float: left;
    width: 7em;
    margin: 0 0 0 -7.9em;
    padding-top: 0.12em;
    overflow: hidden;
    font-size: 0.82em;
    letter-spacing: 0;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .modern .column .heading {
    margin-top: 1.2em;
    color: var(--fg);
    font-size: 1.2em;
    /* Its own size, the same edge. */
    padding-left: calc(6.5em / 1.2);
  }
  .modern .direction {
    font-style: normal;
  }
  .modern .column .asked {
    padding-block: 0.3em;
    color: var(--fg);
    font-weight: 400;
    background: var(--marker);
    border: 0;
  }
  .modern .asked b {
    margin-left: -7.6em;
  }
  .modern .keys {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    padding-block: 14px 24px;
    font-size: 15px;
    border-top: 1px solid var(--chrome-line);
  }
  .modern .next {
    padding: 8px 18px;
    color: var(--on-claret);
    font-weight: 700;
    background: var(--claret);
  }
  .modern .next:disabled {
    color: var(--on-claret);
  }
  @media (max-width: 720px) {
    .modern .column p,
    .modern .column .heading {
      padding-left: 0;
    }
    .modern p b,
    .modern .asked b {
      display: block;
      float: none;
      width: auto;
      margin: 0;
    }
    .modern .column .asked {
      padding-inline: 8px;
    }
  }
  @media (pointer: coarse) {
    .modern .hint {
      display: none;
    }
  }
</style>
