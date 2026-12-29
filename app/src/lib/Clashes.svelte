<script lang="ts">
  // The play was written in two places, and in these spots differently: each
  // side's words next to the other's, to choose from. The play has something
  // there already (`now`); leaving it so is a choice too.
  import type { Clash } from "./bindings/Clash";

  let {
    tr,
    clashes,
    choose,
    leave,
  }: {
    tr: boolean;
    clashes: Clash[];
    choose: (c: Clash, words: string) => Promise<void>;
    /// As the play has it.
    leave: (c: Clash) => Promise<void>;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let open = $state(false);
  let busy = $state(false);

  async function run(what: Promise<void>) {
    busy = true;
    await what.finally(() => (busy = false));
  }

  function where({ place }: Clash) {
    if (place.kind === "text") return l("Metinde", "In the text");
    if (place.kind === "note") return l("Bir notta", "In a note");
    if (place.at[0] === "summaries") return l("Bir sahnenin özetinde", "In a scene's summary");
    if (place.at[0] === "cards") return l("Bir karakterin kartında", "On a character's card");
    if (place.at[0] === "corkboard") return l("Panoda", "On the corkboard");
    return l("Oyunun bilgilerinde", "In the play's details");
  }
  const both = (c: Clash) => [c.theirs, c.mine].filter(Boolean).join("\n");
</script>

{#snippet side(c: Clash, name: string, words: string)}
  <div class="side">
    <h3>{name}</h3>
    <p>{words || l("(silinmiş)", "(taken out)")}</p>
    {#if words === c.now}
      <button disabled={busy} onclick={() => run(leave(c))}>{l("Bu kalsın", "Keep this")}</button>
    {:else}
      <button disabled={busy} onclick={() => run(choose(c, words))}>{l("Bunu al", "Take this")}</button>
    {/if}
  </div>
{/snippet}

<section class="clashes" aria-label={l("İki yerde değişenler", "Changed in two places")}>
  <div class="line">
    <span>
      {l(
        `Oyun iki yerde yazılmış ve birleştirildi; ${clashes.length} yer ikisinde farklı.`,
        `The play was written in two places and put together; ${clashes.length} spots differ.`,
      )}
    </span>
    <button aria-expanded={open} onclick={() => (open = !open)}>{open ? l("Kapat", "Close") : l("Bak ve seç", "Look and choose")}</button>
  </div>
  {#if open}
    <ol>
      {#each clashes as c, i (JSON.stringify(c) + i)}
        <li>
          <h2>{where(c)}</h2>
          <div class="sides">
            {@render side(c, l("Burada yazılan", "Written here"), c.mine)}
            {@render side(c, l("Öbür yerde yazılan", "Written elsewhere"), c.theirs)}
          </div>
          {#if both(c) !== c.now && c.mine && c.theirs}
            <button disabled={busy} onclick={() => run(choose(c, both(c)))}>{l("İkisi de kalsın", "Keep both")}</button>
          {:else if c.now !== c.mine && c.now !== c.theirs}
            <button disabled={busy} onclick={() => run(leave(c))}>{l("İkisi de kalsın", "Keep both")}</button>
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .clashes {
    flex: none;
    padding: 10px 20px;
    color: var(--chrome-fg);
    font: 15px/1.5 var(--sans);
    background: var(--page);
    border-bottom: 1px solid var(--chrome-line);
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 20px;
    align-items: baseline;
  }
  ol {
    max-height: 45vh;
    margin: 10px 0 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }
  li {
    padding: 14px 0;
    border-top: 1px solid var(--chrome-line);
  }
  h2,
  h3 {
    margin: 0 0 6px;
    font-size: 15px;
  }
  h3 {
    color: var(--chrome-muted);
    font-weight: 400;
  }
  .sides {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(260px, 100%), 1fr));
    gap: 14px 32px;
    max-width: 1000px;
    margin-bottom: 10px;
  }
  p {
    margin: 0 0 8px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  button {
    padding: 4px 0;
    color: var(--chrome-fg);
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:disabled {
    color: var(--chrome-muted);
    cursor: default;
  }
</style>
