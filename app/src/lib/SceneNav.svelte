<script lang="ts">
  // Under the only scene on show: the one before it and the one after.
  import type { Unit } from "./focus";

  let { tr, near, go }: { tr: boolean; near: { prev: Unit | null; next: Unit | null }; go: (u: Unit) => void } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const name = (u: Unit) => (u.card ? [u.card.label, u.card.title].filter(Boolean).join(" — ") : l("Kapak ve baş sayfalar", "Cover and front pages"));
</script>

<nav class="near" aria-label={l("Komşu sahneler", "Scenes on either side")}>
  {#if near.prev}
    {const u = $derived(near.prev)}
    <button onclick={() => go(u)}><small>{l("Önceki", "Before")}</small>{name(u)}</button>
  {/if}
  {#if near.next}
    {const u = $derived(near.next)}
    <button class="next" onclick={() => go(u)}><small>{l("Sonraki", "Next")}</small>{name(u)}</button>
  {/if}
</nav>

<style>
  .near {
    display: flex;
    flex-wrap: wrap;
    gap: 12px 28px;
    margin: 3em 0 0 8.5em;
    padding-top: 16px;
    border-top: 1px solid var(--chrome-line);
    user-select: none;
  }
  button {
    max-width: 45%;
    padding: 0;
    color: var(--chrome-fg);
    font: 15px var(--sans);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .next {
    margin-left: auto;
    text-align: right;
  }
  small {
    display: block;
    color: var(--chrome-muted);
    font-size: 13px;
  }
  button:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  @media (max-width: 720px) {
    .near {
      margin-left: 0;
    }
  }
</style>
