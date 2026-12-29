<script lang="ts">
  // Help > How it is written: a play's marks, or in the old format its
  // commands, beside the page.
  import { onMount } from "svelte";
  import { api, type GuideGroup } from "./api";
  import { marks } from "./marks";

  let { tr, dakt, close }: { tr: boolean; dakt: boolean; close: () => void } = $props();
  const l = (a: string, b: string) => (tr ? a : b);

  let groups = $state<GuideGroup[]>([]);
  let open = $state("");
  let query = $state("");
  onMount(() => {
    if (dakt) groups = marks(tr);
    else void api.guide().then((g) => (groups = g));
  });
  const q = $derived(query.trim().toLocaleLowerCase(tr ? "tr" : "en"));
  const shown = $derived(
    groups
      .map((g) => ({
        ...g,
        entries: g.entries.filter((e) => (e.name + " " + e.what).toLocaleLowerCase(tr ? "tr" : "en").includes(q)),
      }))
      .filter((g) => g.entries.length),
  );
</script>

<aside class="guide">
  <header>
    <h3>{dakt ? l("Nasıl yazılır", "How it is written") : l("Komutlar", "Commands")}</h3>
    <button title={l("Kapat", "Close")} onclick={close}>✕</button>
  </header>
  <input placeholder={l("Ara…", "Search…")} bind:value={query} />
  <div class="list">
    {#each shown as g}
      <h4>{g.name}</h4>
      {#each g.entries as e}
        {#if dakt}<b class="name">{e.name}</b>{:else}<button class={["name", { on: open === g.name + e.name }]} onclick={() => (open = open === g.name + e.name ? "" : g.name + e.name)}>{e.name}</button>{/if}
        {#if open === g.name + e.name || q || dakt}
          <div class="what">
            <p>{e.what}</p>
            {#if e.example}<code>{e.example}</code>{/if}
          </div>
        {/if}
      {/each}
    {/each}
  </div>
</aside>

<style>
  .guide {
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100%;
    padding: 10px 12px;
    color: var(--chrome-fg);
    background: var(--chrome);
    border-left: 1px solid var(--chrome-line);
    font: 13px var(--sans, system-ui);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h3 {
    margin: 0;
    font-size: 15px;
  }
  header button {
    color: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  input {
    margin: 8px 0;
    padding: 5px 7px;
    color: inherit;
    background: var(--chrome-2);
    border: 1px solid var(--chrome-line);
  }
  .list {
    flex: 1;
    overflow-y: auto;
  }
  h4 {
    margin: 22px 0 0;
    font: 700 15px var(--sans);
  }
  .name {
    display: block;
    width: 100%;
    padding: 3px 6px;
    font: 13px var(--mono, monospace);
    text-align: left;
    color: inherit;
    background: none;
    border: 0;
  }
  b.name {
    padding-top: 10px;
    font-weight: 700;
  }
  button.name {
    cursor: pointer;
  }
  button.name:hover,
  .name.on {
    background: var(--chrome-2);
  }
  .what {
    padding: 4px 6px 8px;
  }
  .what p {
    margin: 0 0 4px;
    line-height: 1.35;
  }
  code {
    display: block;
    padding: 3px 5px;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    font-size: 12px;
    background: var(--chrome-2);
  }
</style>
