<script lang="ts">
  // The first screen for someone with no plays: three ways to
  // begin, instead of an empty list.
  let {
    tr,
    rehearse,
    begin,
    bring,
    learn,
  }: {
    tr: boolean;
    /// Not offered twice: null once it was played or left.
    rehearse: (() => void) | null;
    begin: () => void;
    bring: () => void;
    /// Bringing in tried on a sample.
    learn: (pdf: boolean) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
</script>

<section>
  <h1>{l("Burada oyun yazılır.", "Plays are written here.")}</h1>
  {#if rehearse}
    <button class="first" onclick={rehearse}>
      <b>{l("Üç dakikada öğren", "Learn it in three minutes")}</b>
      <span>{l("Kısa bir oyunun içinde, yazarak. İstediğin an bırakırsın.", "Inside a short play, by writing. Leave whenever you like.")}</span>
    </button>
  {/if}
  <button onclick={begin}>
    <b>{l("Yeni bir oyuna başla", "Start a new play")}</b>
    <span>{l("Boş bir sayfa ya da hazır bir iskelet.", "A blank page, or a skeleton to fill.")}</span>
  </button>
  <button onclick={bring}>
    <b>{l("Word ya da PDF'ten getir", "Bring in from Word or PDF")}</b>
    <span>{l("Elindeki oyun. Birkaç soru sorar, gerisini kendi yapar.", "A play you have. It asks a few questions and does the rest.")}</span>
  </button>
  <p>
    {l("Önce örnekle dene:", "Try it on a sample first:")}
    <button class="try" onclick={() => learn(false)}>{l("örnek Word", "a Word file")}</button>
    <button class="try" onclick={() => learn(true)}>{l("örnek PDF", "a PDF")}</button>
  </p>
</section>

<style>
  section {
    display: grid;
    max-width: 680px;
    padding-bottom: 32px;
  }
  h1 {
    margin: 0 0 28px;
    font: 700 clamp(30px, 5vw, 44px)/1.15 var(--sans);
  }
  button {
    display: grid;
    gap: 2px;
    justify-items: start;
    padding: 16px 0;
    color: inherit;
    font: 15px/1.45 var(--sans);
    text-align: left;
    background: none;
    border: 0;
    border-top: 1px solid var(--chrome-line);
    cursor: pointer;
  }
  p {
    margin: 0;
    padding: 12px 0;
    color: var(--chrome-muted);
    font: 15px/1.45 var(--sans);
    border-block: 1px solid var(--chrome-line);
  }
  button.try {
    display: inline;
    margin-left: 10px;
    padding: 0;
    color: var(--chrome-fg);
    text-decoration: underline;
    text-underline-offset: 3px;
    border: 0;
  }
  b {
    font-size: 20px;
  }
  .first b {
    background: linear-gradient(var(--marker), var(--marker));
  }
  span {
    color: var(--chrome-muted);
  }
  button:hover b {
    box-shadow: 0 3px var(--mark);
  }
  button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
</style>
