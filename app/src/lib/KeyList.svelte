<script lang="ts">
  // The new look's keys: the few worth knowing by heart. Every other one
  // stands beside its command under "Daha". The old look has Keys.svelte.
  let { tr, all }: { tr: boolean; /** Every command, where a play is open. */ all?: () => void } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const LISTS: [string, string, [string, string, string][]][] = [
    [
      "Yazarken",
      "While writing",
      [
        ["Enter", "Sırayı öteki konuşana verir", "Gives the turn to the other speaker"],
        ["Tab", "Söz başlamadan konuşanı değiştirir", "Changes who speaks, before the words"],
        ["\\", "Karakterler ve komutlar", "Characters and commands"],
        ["#", "Satır başında sahne ya da perde açar", "Opens a scene or an act at a line's start"],
        ["(", "Boş satırda yönerge açar", "Opens a direction on an empty line"],
        ["((", "Söz içinde yönerge açar", "Opens a direction inside a line"],
      ],
    ],
    [
      "Oyunda",
      "In the play",
      [
        ["Alt", "Bütün komutlar", "Every command"],
        ["Ctrl+F", "Bul ve değiştir", "Find and replace"],
        ["Alt+N", "Seçili yere not", "A note on the selection"],
        ["F4", "Tek sahne", "One scene"],
        ["F5", "PDF", "PDF"],
        ["F6", "Gündüz ve gece", "Day and night"],
        ["F1", "Bu liste", "This list"],
      ],
    ],
  ];
</script>

<div class="keylist">
  {#each LISTS as [t, e, keys] (e)}
    <h3>{l(t, e)}</h3>
    <dl>
      {#each keys as [cap, does, doesEn] (cap)}
        <div><dt><kbd>{cap}</kbd></dt><dd>{l(does, doesEn)}</dd></div>
      {/each}
    </dl>
  {/each}
  <p>{l("Öteki tuşlar Daha'da, komutların yanında yazar.", "The other keys stand beside their commands, under More.")}</p>
  {#if all}<button type="button" onclick={all}>{l("Daha'yı aç", "Open More")}</button>{/if}
</div>

<style>
  .keylist {
    max-width: 480px;
    color: var(--chrome-fg);
    font: 15px/1.45 var(--sans);
  }
  h3 {
    margin: 0 0 6px;
    font: 700 15px/1.4 var(--sans);
  }
  dl {
    margin: 0 0 24px;
  }
  dl div {
    display: grid;
    grid-template-columns: 5.5em minmax(0, 1fr);
    padding: 6px 0;
    border-top: 1px solid var(--chrome-line);
  }
  dd {
    margin: 0;
  }
  kbd {
    font: 700 15px var(--sans);
  }
  p {
    margin: 0 0 8px;
    color: var(--chrome-muted);
  }
  button {
    padding: 0;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:focus-visible {
    outline: 2px solid currentcolor;
    outline-offset: 2px;
  }
</style>
