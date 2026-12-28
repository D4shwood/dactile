<script lang="ts">
  // The cover in the new look, beside the page that draws it: what it says,
  // and under the line being written, how that line looks. The rarer lines
  // are added when they are wanted. The old look has CoverPanel.svelte.
  import { untrack } from "svelte";
  import type { CoverForm, PartLook } from "./api";
  import { CLASS_LOOK, has, SIZES, stepSize, turnFace, type Face } from "./coverLooks";

  let {
    tr,
    form = $bindable(),
    part = $bindable(),
    last,
    readOnly,
    changed,
    pdf,
    source,
    close,
  }: {
    tr: boolean;
    form: CoverForm;
    /// The part picked: `coverstyle/title` and the like.
    part: string | null;
    last: Record<string, string>;
    readOnly: boolean;
    changed: () => void;
    pdf: () => void;
    source: () => void;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);

  /// Each line of the cover, the part it is, and whether it always shows.
  const FIELDS: [field: string, part: string, tr: string, en: string, always?: boolean][] = [
    ["title", "coverstyle/title", "Başlık", "Title", true],
    ["author", "coverstyle/author", "Yazar", "Author", true],
    ["draft", "coverstyle/draft", "Taslak no", "Draft number", true],
    ["editedby", "coverstyle/editedby", "Düzenleyen", "Edited by"],
    ["copyrightnotice", "coverstyle/copyright", "Telif", "Copyright"],
    ["address", "coverstyle/address", "Adres", "Address"],
    ["telephone", "coverstyle/telephone", "Telefon", "Telephone"],
    ["email", "coverstyle/email", "E-posta", "Email"],
  ];
  const CAST: [part: string, tr: string, en: string][] = [
    ["caststyle/title", "Başlık", "Title"],
    ["caststyle/names", "Adlar", "Names"],
    ["caststyle/stars", "Yıldızlı adlar", "Starred names"],
    ["caststyle/descriptions", "Açıklamalar", "Descriptions"],
    ["caststyle/others", "Diğer kişiler", "Others"],
    ["coverstyle/starred", "Kapaktaki yıldızlılar", "The stars on the cover"],
  ];
  const ALIGN: [string, string, string][] = [
    ["left", "Sol", "Left"],
    ["center", "Orta", "Center"],
    ["right", "Sağ", "Right"],
  ];
  const FACES: [Face, string, string][] = [
    ["bold", "Kalın", "Bold"],
    ["italic", "İtalik", "Italic"],
    ["smallcaps", "Küçük büyük harf", "Small capitals"],
  ];
  const SAID: [string, string][] = [
    ["Çok küçük", "Tiny"],
    ["Küçük", "Small"],
    ["Normal", "Normal"],
    ["Büyükçe", "Largish"],
    ["Büyük", "Large"],
    ["Çok büyük", "Very large"],
    ["En büyük", "Largest"],
  ];

  /// The lines asked for here, before they say anything.
  let added = $state<string[]>([]);
  const filled = (f: string) => !!form.fields[f]?.trim();
  const lines = $derived(FIELDS.filter(([f, , , , always]) => (f === "draft" ? !form.final_copy : always) || filled(f) || added.includes(f)));
  const others = $derived(FIELDS.filter((f) => f[0] !== "draft" && !lines.includes(f)));
  const boxes = new Map<string, HTMLInputElement>();
  const holds = (p: string) => (box: HTMLInputElement) => {
    boxes.set(p, box);
    // Added a moment ago: ready to be written in.
    if (untrack(() => added.at(-1) === FIELDS.find((f) => f[1] === p)?.[0] && part === p)) box.focus();
    return () => boxes.delete(p);
  };
  function add(field: string, p: string) {
    added = [...added, field];
    part = p;
  }

  /// A part pressed on the page: its line is ready to be written in, but
  /// where that would bring a phone's keyboard up.
  $effect(() => {
    const box = part && boxes.get(part);
    if (box && document.activeElement !== box && matchMedia("(pointer: fine)").matches) box.focus();
  });

  const look = (p: string) => form.parts.find((x) => `${x.command}/${x.part}` === p)?.look;
  const touched = (k: PartLook) => !!(k.align || k.size || k.style || k.before || k.after);
  /// A look's side, size or face; the class's own is written as nothing.
  function dress(p: string, what: "align" | "size" | "style", value: string) {
    const k = look(p);
    if (!k) return;
    k[what] = value === CLASS_LOOK[p][what] ? "" : value;
    changed();
  }
  function undress(p: string) {
    Object.assign(look(p)!, { align: "", size: "", style: "", before: "", after: "" });
    changed();
  }

  const fromLast = $derived(Object.entries(last).filter(([k, v]) => v.trim() && !filled(k)));
  function useLast() {
    for (const [k, v] of fromLast) form.fields[k] = v;
    changed();
  }
</script>

{#snippet dressing(p: string)}
  {const own = $derived(look(p))}
  {#if own}
    {const base = $derived(CLASS_LOOK[p])}
    {const align = $derived(own.align || base.align)}
    {const size = $derived(own.size || base.size)}
    {const style = $derived(own.style || base.style)}
    {const step = $derived(SIZES.indexOf(size === "huge" ? "Huge" : size))}
    <div class="dress" role="group" aria-label={l("Görünüşü", "Its look")}>
      <span class="set">
        {#each ALIGN as [v, t, e] (v)}
          <button type="button" aria-pressed={align === v} onclick={() => dress(p, "align", v)}>{l(t, e)}</button>
        {/each}
      </span>
      <span class="set size">
        <button type="button" aria-label={l("Küçült", "Smaller")} disabled={step === 0} onclick={() => dress(p, "size", stepSize(size, -1))}>−</button>
        <span>{l(...(SAID[step] ?? SAID[2]))}</span>
        <button type="button" aria-label={l("Büyüt", "Larger")} disabled={step === SIZES.length - 1} onclick={() => dress(p, "size", stepSize(size, 1))}>+</button>
      </span>
      <span class="set">
        {#each FACES as [v, t, e] (v)}
          <button type="button" aria-pressed={has(style, v)} onclick={() => dress(p, "style", turnFace(style, v))}>{l(t, e)}</button>
        {/each}
      </span>
      {#if p.startsWith("caststyle/")}
        <p>{l("Bunlar kâğıtta, PDF'te görünür.", "These show on paper, in the PDF.")}</p>
      {:else}
        <p>{l("Sol, orta, sağ kâğıtta, PDF'te görünür.", "Left, center and right show on paper, in the PDF.")}</p>
      {/if}
      {#if touched(own)}
        <button type="button" onclick={() => undress(p)}>{l("Eski hâline döndür", "Put it back")}</button>
      {/if}
    </div>
  {/if}
{/snippet}

<aside class="cover" aria-label={l("Kapak", "Cover")}>
  <header>
    <strong>{l("Kapak", "Cover")}</strong>
    <button type="button" title="Esc" onclick={close}>{l("Kapat", "Close")}</button>
  </header>
  <fieldset disabled={readOnly}>
    {#each lines as [f, p, t, e] (f)}
      <div class={["line", { on: part === p }]}>
        <label>
          <span>{l(t, e)}</span>
          <input bind:value={form.fields[f]} oninput={changed} onfocus={() => (part = p)} {@attach holds(p)} />
        </label>
        {#if part === p}{@render dressing(p)}{/if}
      </div>
    {/each}
    {#if others.length || fromLast.length}
      <div class="set adds">
        {#if others.length}<span>{l("Ekle:", "Add:")}</span>{/if}
        {#each others as [f, p, t, e] (f)}
          <button type="button" onclick={() => add(f, p)}>{l(t, e)}</button>
        {/each}
        {#if fromLast.length}<button type="button" onclick={useLast}>{l("Son girilenler", "The last ones")}</button>{/if}
      </div>
    {/if}
    <label class="tick"><input type="checkbox" bind:checked={form.final_copy} onchange={changed} /> {l("Son hâli, taslak yazmasın", "Final copy, no draft line")}</label>
    <label class="tick"><input type="checkbox" bind:checked={form.contents} onchange={changed} /> {l("Kapaktan sonra içindekiler", "Contents after the cover")}</label>

    <h2>{l("Kişiler sayfası", "The cast page")}</h2>
    <label class="tick"><input type="checkbox" bind:checked={form.own_page} onchange={changed} /> {l("Ayrı bir sayfada", "On a page of its own")}</label>
    <label class="tick"><input type="checkbox" bind:checked={form.latin} onchange={changed} /> {l("Başlığı “Dramatis Personae”", "Titled “Dramatis Personae”")}</label>
    {#each CAST as [p, t, e] (p)}
      {#if look(p)}
        <div class={["line", { on: part === p }]}>
          <button type="button" class="part" aria-expanded={part === p} onclick={() => (part = part === p ? null : p)}>{l(t, e)}</button>
          {#if part === p}{@render dressing(p)}{/if}
        </div>
      {/if}
    {/each}


    <h2>{l("Sahne başlıkları", "Scene headings")}</h2>
    <div class="set">
      {#each ALIGN as [v, t, e] (v)}
        <button type="button" aria-pressed={form.side === v} onclick={() => ((form.side = v), changed())}>{l(t, e)}</button>
      {/each}
    </div>
  </fieldset>
  <footer>
    <button type="button" onclick={pdf}>{l("PDF'te gör", "See it in the PDF")}</button>
    <button type="button" onclick={source}>{l("Kaynakta aç", "Open in the source")}</button>
  </footer>
</aside>

<style>
  .cover {
    display: flex;
    flex-direction: column;
    min-width: 0;
    color: var(--chrome-fg);
    font: 14px/1.45 var(--sans);
    background: var(--page);
  }
  header,
  footer {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    min-height: 40px;
    padding: 0 16px;
  }
  footer {
    border-top: 1px solid var(--chrome-line);
  }
  fieldset {
    flex: 1;
    min-width: 0;
    min-height: 0;
    margin: 0;
    padding: 0 16px 24px;
    overflow: hidden auto;
    border: 0;
  }
  button {
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    color: var(--chrome-fg);
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
  button:focus-visible,
  .tick input:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .line {
    margin-bottom: 12px;
  }
  .line label span {
    display: block;
    color: var(--chrome-muted);
  }
  .on label span,
  .on .part {
    width: max-content;
    margin-left: -3px;
    padding: 0 3px;
    color: var(--fg);
    background: var(--marker);
  }
  .line input {
    width: 100%;
    margin-top: 2px;
    padding: 6px 8px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    user-select: text;
  }
  .line input:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  .dress {
    display: grid;
    gap: 8px;
    justify-items: start;
    padding: 8px 0 4px;
  }
  .set {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
  }
  .set [aria-pressed="true"] {
    color: var(--chrome-fg);
    font-weight: 700;
    box-shadow: 0 2px var(--chrome-fg);
  }
  .size {
    gap: 4px;
    align-items: center;
  }
  .size button {
    min-width: 24px;
    margin-left: -8px;
    font-size: 17px;
    line-height: 1.2;
  }
  .size button:last-child {
    margin-left: 0;
  }
  .size span {
    min-width: 5.4em;
    text-align: center;
  }
  .adds {
    margin: 4px 0 20px;
  }
  .adds span {
    color: var(--chrome-muted);
  }
  .adds button {
    color: var(--chrome-fg);
    text-decoration: underline;
    text-decoration-color: var(--chrome-line);
    text-underline-offset: 3px;
  }
  .tick {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 4px 0;
    cursor: pointer;
  }
  .tick input {
    width: 15px;
    height: 15px;
    margin: 0;
    accent-color: var(--chrome-fg);
  }
  h2 {
    margin: 24px 0 6px;
    font: 700 15px var(--sans);
  }
  p {
    margin: 0;
    color: var(--chrome-muted);
    font-size: 13px;
  }
  .tick + .line {
    margin-top: 10px;
  }
  .part {
    display: block;
    text-align: left;
  }
  .line:has(> .part) {
    margin-bottom: 6px;
  }
  /* On a phone it comes up from below, and the cover stays in sight. */
  @media (max-width: 900px) {
    .cover {
      position: absolute;
      inset: auto 0 0;
      z-index: 8;
      height: 52%;
      border-top: 1px solid var(--chrome-fg);
    }
  }
</style>
