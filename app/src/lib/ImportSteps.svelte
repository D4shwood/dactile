<script lang="ts">
  // A document brought in, a question at a time: who speaks in it, where the
  // play starts, and how it will look. All else is on the full screen
  // (Import.svelte), which changes the same draft.
  import { tick } from "svelte";
  import { headingOf, speechOf } from "./natural";
  import { doubtKey, doubts, type Doubt } from "./doubts";
  import type { ImportEdit, Shown } from "./api";

  let {
    tr,
    s,
    doc,
    sample,
    edit,
    write,
    own,
    again,
  }: {
    tr: boolean;
    s: Shown;
    doc: { text: string; page: string | null }[];
    /// It is the document to learn on.
    sample: boolean;
    edit: (e: ImportEdit) => Promise<void>;
    write: () => void;
    /// On to a file of their own.
    own: () => void;
    /// The pages read again from their images, where that can be.
    again: (() => void) | null;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let step = $state<"people" | "start" | "look">("people");

  const first = $derived(s.labels.indexOf("play"));
  /// Words before its first scene's heading, and nobody speaking: more of
  /// the foreword, most likely.
  const guess = $derived.by(() => {
    const i = doc.findIndex((p, i) => i >= first && headingOf(p.text));
    const names = s.people.map((p) => p.name);
    return i > first && !doc.slice(first, i).some((p) => names.includes(speechOf(p.text)?.name ?? "")) ? i : first;
  });
  /// Nothing but its title stands before the play: nothing to ask.
  const titled = $derived(guess === first && first < 4 && s.labels.slice(0, first).every((p) => p === "cover"));
  const steps = $derived(!titled || step === "start" ? (["people", "start", "look"] as const) : (["people", "look"] as const));
  const at = $derived(steps.findIndex((x) => x === step) + 1);

  let answered = $state<string[]>([]);
  const doubt = $derived(doubts(s.people).find((d) => !answered.includes(doubtKey(d, s.people))) ?? null);
  const asked = $derived(doubt && s.people[doubt.kind === "nobody" ? doubt.i : doubt.from]);
  const other = $derived(doubt?.kind === "same" ? s.people[doubt.into] : null);
  const settle = (d: Doubt) => (answered = [...answered, doubtKey(d, s.people)]);
  const fix = (d: Doubt) => edit(d.kind === "nobody" ? { kind: "not-character", i: d.i } : { kind: "merge", from: d.from, into: d.into });

  /// Where they say it starts, until it is put so.
  let sel = $state<number | null>(null);
  let pane = $state<HTMLElement>();
  const start = $derived(sel ?? guess);

  async function go(to: typeof step) {
    step = to;
    sel = null;
    await tick();
    if (to === "start") pane?.querySelector(`[data-i="${guess}"]`)?.scrollIntoView({ block: "center" });
  }
  async function starts() {
    if (start !== first) await edit({ kind: "start", i: start });
    await go("look");
  }
  const onward = () => go(steps[at] ?? "look");
  const text = (e: Event) => (e.currentTarget as HTMLInputElement).value;
</script>

<div class="steps">
  <div class="ask">
    <p class="count">{at} / {steps.length}</p>
    {#if step === "people"}
      {#if doubt?.kind === "nobody"}
        <h2>{l(`${asked!.name} bir kişi mi?`, `Is ${asked!.name} somebody?`)}</h2>
        <p>{l("Belgede konuşuyor gibi yazılmış:", "The document has it speaking:")} “{asked!.sample}”</p>
        <div class="does">
          <button class="primary" onclick={() => fix(doubt)}>{l("Kişi değil", "No, nobody")}</button>
          <button onclick={() => settle(doubt)}>{l("Evet, kişi", "Yes, somebody")}</button>
        </div>
      {:else if doubt}
        <h2>{l(`${asked!.name} ile ${other!.name} aynı kişi mi?`, `Are ${asked!.name} and ${other!.name} the same person?`)}</h2>
        <p>{l(`${asked!.name} ${asked!.lines} kez konuşuyor, ${other!.name} ${other!.lines} kez. Biri yanlış yazılmış olabilir.`, `${asked!.name} speaks ${asked!.lines} times, ${other!.name} ${other!.lines}. One may be a slip.`)}</p>
        <div class="does">
          <button class="primary" onclick={() => fix(doubt)}>{l("Aynı kişi", "The same")}</button>
          <button onclick={() => settle(doubt)}>{l("Ayrı kişiler", "Two people")}</button>
        </div>
      {:else if s.people.length}
        <h2>{l("Oyunda bunlar konuşuyor. Doğru mu?", "These speak in the play. Is that right?")}</h2>
        <p>{l("Aralarında kişi olmayan varsa yanındakine bas.", "If one of them is nobody, press what is beside it.")}</p>
        <div class="does"><button class="primary" onclick={onward}>{l("Evet, doğru", "Yes, they do")}</button></div>
      {:else}
        <h2>{l("Konuşan kimse bulunamadı.", "Nobody was found speaking.")}</h2>
        <p>
          {l(
            "Dactile konuşanı adından tanır: “Deniz: Uyumadın mı?” ya da ayrı satırda “DENİZ”. Yine de alabilirsin, yazı düz satırlar olarak gelir.",
            "Dactile knows who speaks by the name: “Deniz: Still awake?”, or “DENİZ” on a line of its own. You can still take it; it comes in as plain lines.",
          )}
        </p>
        <div class="does"><button class="primary" onclick={onward}>{l("Yine de devam et", "Go on all the same")}</button></div>
      {/if}
    {:else if step === "start"}
      <h2>{l("Oyun boyalı satırda mı başlıyor?", "Does the play start at the marked line?")}</h2>
      <p>{l("Kapak ve önsöz oyuna girmez. Yanlışsa oyunun ilk satırına tıkla.", "A cover or a foreword stays out of it. If it is wrong, click the play's first line.")}</p>
      <div class="does">
        <button class="primary" onclick={starts}>{start === guess ? l("Evet, burada", "Yes, here") : l("Burada başlıyor", "It starts here")}</button>
        <button onclick={() => go("people")}>{l("Geri", "Back")}</button>
      </div>
    {:else}
      <h2>{l("Oyunun böyle olacak.", "This is how your play will be.")}</h2>
      <p>{l("Belgen olduğu gibi kalır. Kalanı oyunu açınca da düzeltirsin.", "Your document stays as it is. What is left you can put right in the play too.")}</p>
      <div class="named">
        <label>{l("Oyunun adı", "The play's title")}<input value={s.title} onchange={(e) => edit({ kind: "info", title: text(e), author: s.author })} /></label>
        <label>{l("Yazan", "By")}<input value={s.author} onchange={(e) => edit({ kind: "info", title: s.title, author: text(e) })} /></label>
      </div>
      <div class="does">
        <button class="primary" onclick={write}>{l("Oyunu oluştur", "Make the play")}</button>
        {#if sample}<button onclick={own}>{l("Kendi dosyamı getir", "Bring in my own file")}</button>{/if}
        <button onclick={() => go(steps[at - 2])}>{l("Geri", "Back")}</button>
      </div>
      {#if again}<p class="small">{l("Harfler bozuk mu geldi?", "Are the letters wrong?")} <button class="link" onclick={again}>{l("Sayfaları baştan okut", "Read the pages again")}</button></p>{/if}
    {/if}
    {#if sample}
      <p class="small">{l("Bu, denemek için örnek bir dosya. Kendi dosyanda da aynı sorular sorulur.", "This is a sample to try it on. With your own file the questions are the same.")}</p>
    {/if}
  </div>

  <div class="shows" bind:this={pane}>
    {#if step === "people"}
      <ul>
        {#each s.people as p, i (i)}
          <li class={{ off: p.not_character || !!p.merged, on: doubt?.kind === "nobody" ? doubt.i === i : doubt ? doubt.from === i || doubt.into === i : false }}>
            <b>{p.name}</b>
            <span>{p.merged ? `= ${p.merged}` : p.sample}</span>
            {#if p.merged}
              <button class="link" onclick={() => edit({ kind: "unmerge", i })}>{l("ayır", "split")}</button>
            {:else}
              <button class="link" onclick={() => (p.not_character && settle({ kind: "nobody", i }), edit({ kind: "not-character", i }))}>{p.not_character ? l("kişi", "somebody") : l("kişi değil", "nobody")}</button>
            {/if}
          </li>
        {/each}
      </ul>
    {:else if step === "start"}
      {#each doc as p, i (i)}
        {#if p.page && p.page !== doc[i - 1]?.page}<div class="page">{l(`Sayfa ${p.page}`, `Page ${p.page}`)}</div>{/if}
        <button class={["para", { out: i < start, on: i === start }]} data-i={i} onclick={() => (sel = i)}>{p.text}</button>
      {/each}
    {:else}
      {#each s.play as line, i (i)}
        <p class={line.kind}>{#if line.who}<b>{line.who}:</b>{/if} {line.text}</p>
      {/each}
      {#if s.more}<p class="out">{l(`… ve ${s.more} satır daha`, `… and ${s.more} more`)}</p>{/if}
    {/if}
  </div>
</div>

<style>
  .steps {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(300px, 420px) minmax(0, 1fr);
    font: 16px/1.5 var(--sans);
  }
  .ask {
    padding: 48px 32px;
    overflow: auto;
  }
  .ask p {
    margin: 0 0 20px;
    color: var(--chrome-muted);
  }
  .ask .count {
    margin-bottom: 6px;
    font-size: 14px;
  }
  h2 {
    margin: 0 0 8px;
    font: 700 26px/1.25 var(--sans);
    text-wrap: balance;
  }
  .does {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-bottom: 28px;
  }
  button {
    font: inherit;
    color: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    border-radius: 0;
    cursor: pointer;
  }
  .does button {
    padding: 9px 18px;
  }
  button:hover {
    border-color: var(--chrome-fg);
  }
  .primary {
    font-weight: 700;
    color: var(--page);
    background: var(--chrome-fg);
    border-color: var(--chrome-fg);
  }
  button:focus-visible,
  input:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .ask .small {
    margin-bottom: 8px;
    font-size: 14px;
  }
  .link {
    padding: 0;
    text-decoration: underline;
    text-underline-offset: 3px;
    border: 0;
  }
  .named {
    display: grid;
    gap: 12px;
    margin-bottom: 24px;
  }
  .named label {
    display: grid;
    gap: 2px;
    color: var(--chrome-muted);
    font-size: 14px;
  }
  .named input {
    padding: 8px 10px;
    color: var(--chrome-fg);
    font: 16px var(--sans);
    background: none;
    border: 1px solid var(--chrome-line);
    border-radius: 0;
  }
  .shows {
    padding: 48px 32px;
    overflow: auto;
    color: var(--fg);
    font: 17px/1.55 var(--page-font);
    background: var(--page);
    border-left: 1px solid var(--chrome-line);
  }
  .shows > * {
    max-width: 62ch;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--sans);
  }
  li {
    display: grid;
    grid-template-columns: 9em minmax(0, 1fr) auto;
    gap: 16px;
    align-items: baseline;
    padding: 10px 8px;
    border-bottom: 1px solid var(--chrome-line);
  }
  li b {
    overflow-wrap: anywhere;
  }
  li span {
    overflow: hidden;
    color: var(--chrome-muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  li .link {
    color: var(--chrome-muted);
    font-size: 15px;
  }
  li .link:hover {
    color: var(--chrome-fg);
  }
  li.on,
  .para.on {
    background: var(--marker);
  }
  li.off b {
    color: var(--chrome-muted);
    font-weight: 400;
    text-decoration: line-through;
  }
  .para {
    display: block;
    width: 100%;
    padding: 4px 8px;
    text-align: left;
    white-space: pre-wrap;
    border: 0;
  }
  .para:hover {
    box-shadow: inset 0 -2px var(--mark);
  }
  .out {
    color: var(--muted);
  }
  .page {
    margin: 20px 0 6px;
    padding: 0 8px;
    color: var(--muted);
    font: 14px var(--sans);
    border-bottom: 1px solid var(--chrome-line);
  }
  .shows p {
    margin: 0 0 0.5em;
  }
  .shows b {
    font-weight: 700;
  }
  :is(.act, .scene, .section) {
    padding-top: 0.8em;
    font-weight: 700;
  }
  .direction {
    color: var(--muted);
  }
  @media (max-width: 860px) {
    .steps {
      display: block;
      overflow: auto;
    }
    .ask,
    .shows {
      padding: 24px 16px;
      overflow: visible;
    }
    .shows {
      border-top: 1px solid var(--chrome-line);
      border-left: 0;
    }
    li {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: 0 16px;
    }
    li span {
      grid-row: 2;
    }
  }
</style>
