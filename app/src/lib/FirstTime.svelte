<script lang="ts">
  // The first screen for someone with no plays: their own
  // play, or one they have already, instead of an empty list.
  let {
    tr,
    begin,
    bring,
    learn,
  }: {
    tr: boolean;
    begin: () => void;
    bring: () => void;
    /// Bringing in tried on a sample.
    learn: (pdf: boolean) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
</script>

<section>
  <h1>{l("Kendi oyununu yaz.", "Write your own play.")}</h1>
  <p class="how">{l("Word'de nasıl yazıyorsan öyle yaz. Kutucuklar ne yapacağını gösterir, istediğin an atlarsın.", "Write as you do in Word. Boxes show you what to do; skip them whenever you like.")}</p>
  <button class="first" onclick={begin}>{l("Yazmaya başla", "Start writing")}</button>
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
    margin: 0 0 12px;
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
  p.how {
    max-width: 34em;
    padding: 0;
    font-size: 17px;
    border: 0;
  }
  button.first {
    justify-self: start;
    margin: 28px 0 56px;
    padding: 14px 32px;
    color: var(--page);
    font-size: 18px;
    font-weight: 700;
    background: var(--chrome-fg);
    border: 0;
  }
  button.first:hover {
    box-shadow: inset 0 -4px var(--mark);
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
