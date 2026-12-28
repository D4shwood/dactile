<script lang="ts">
  // The search panel: as you type, over the whole PDF, with every hit marked.
  import { onDestroy } from "svelte";
  import type { PDFDocumentProxy } from "pdfjs-dist";
  import { Finder, findIn, rectsOf, stepHit, type Hit } from "./search";
  import type { Mark, Sheets } from "./sheets";

  let {
    tr,
    doc,
    page,
    sheets,
    say,
    close,
  }: {
    tr: boolean;
    close: () => void;
    doc: PDFDocumentProxy | null;
    page: number;
    sheets: Sheets;
    say: (text: string, warn?: boolean) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);

  let input: HTMLInputElement | undefined = $state();
  let query = $state("");
  let hits = $state.raw<Hit[]>([]);
  let at = $state(-1);
  let reading = $state(false);

  const finder = new Finder();
  let run = 0;
  let timer = 0;
  let asked = "";

  export function focus() {
    input?.focus();
    input?.select();
  }

  /// F3 and Shift+F3: the next hit, on or back.
  export function again(against = false) {
    const to = stepHit(at, hits.length, against, true);
    if (to < 0) return say(l("Sonuç yok.", "No results."));
    show(to);
  }

  function show(i: number) {
    at = i;
    paint();
    const h = hits[i];
    const t = finder.known(h.page);
    const r = t && rectsOf(t, h.from, h.to)[0];
    if (r) void sheets.reveal(h.page, r);
  }

  function paint() {
    const marks = new Map<number, Mark[]>();
    hits.forEach((h, i) => {
      const t = finder.known(h.page);
      if (!t) return;
      const list = marks.get(h.page) ?? [];
      for (const rect of rectsOf(t, h.from, h.to)) list.push({ rect, kind: i === at ? "now" : "hit" });
      marks.set(h.page, list);
    });
    sheets.mark(marks);
  }

  async function search(n: number, d: PDFDocumentProxy, typed: boolean) {
    const found: Hit[] = [];
    reading = true;
    try {
      for (let p = 1; p <= d.numPages; p++) {
        const t = await finder.text(d, p);
        if (n !== run) return;
        for (const [from, to] of findIn(t.text, query, { exact: false, words: false, tr })) found.push({ page: p, from, to });
        if (p % 20 === 0) hits = [...found];
      }
    } catch {
      return; // The document closed: a new one brings a new search.
    } finally {
      if (n === run) reading = false;
    }
    hits = found;
    const after = found.findIndex((h) => h.page >= page);
    at = !found.length ? -1 : after >= 0 ? after : 0;
    if (typed && at >= 0) show(at);
    else paint();
  }

  // Each change of the search starts it over, a moment after the last key.
  $effect(() => {
    const d = doc;
    clearTimeout(timer);
    const n = ++run;
    if (!d || !query) {
      hits = [];
      at = -1;
      reading = false;
      sheets.mark(new Map());
      return;
    }
    const typed = query !== asked;
    asked = query;
    timer = window.setTimeout(() => search(n, d, typed), 180);
  });

  onDestroy(() => {
    run++;
    clearTimeout(timer);
    sheets.mark(new Map());
  });
</script>

<div class="one" role="search">
  <input
    bind:this={input}
    bind:value={query}
    placeholder={l("PDF'te ara", "Search the PDF")}
    aria-label={l("PDF'te ara", "Search the PDF")}
    onkeydown={(e) => {
      if (e.key !== "Enter") return;
      e.preventDefault();
      e.stopPropagation();
      again(e.shiftKey);
    }}
  />
  <span aria-live="polite">{#if reading}{l("aranıyor…", "searching…")}{:else if query}{hits.length ? `${at + 1} / ${hits.length}` : l("yok", "none")}{/if}</span>
  <button title="Shift+F3" disabled={!hits.length} onclick={() => again(true)}>{l("Önceki", "Previous")}</button>
  <button title="F3" disabled={!hits.length} onclick={() => again()}>{l("Sonraki", "Next")}</button>
  <button title="Esc" onclick={close}>{l("Bitti", "Done")}</button>
</div>

<style>
  .one {
    display: flex;
    flex: none;
    gap: 16px;
    align-items: center;
    padding: 8px 16px;
    color: var(--chrome-muted);
    font: 14px var(--sans);
    white-space: nowrap;
    background: var(--page);
    border-bottom: 1px solid var(--chrome-line);
  }
  .one input {
    flex: 1;
    min-width: 0;
    padding: 4px 8px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
  }
  .one input:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  .one span {
    font-variant-numeric: tabular-nums;
  }
  .one button {
    padding: 0;
    color: inherit;
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .one button:hover:not(:disabled) {
    color: var(--chrome-fg);
  }
  .one button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
