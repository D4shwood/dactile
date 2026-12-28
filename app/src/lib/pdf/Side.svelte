<script lang="ts">
  // The small pages beside the PDF; a click goes to one.
  import { onDestroy } from "svelte";
  import type { PDFDocumentProxy } from "./pdfjs";

  let {
    tr,
    doc,
    page,
    labels,
    go,
  }: {
    tr: boolean;
    doc: PDFDocumentProxy | null;
    page: number;
    labels: string[] | null;
    go: (n: number) => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  const THUMB = 130;

  // An empty box for each page; those in sight are drawn.
  let list: HTMLDivElement | undefined = $state();
  let drawnThumbs = new Map<number, HTMLCanvasElement>();
  let watcher: IntersectionObserver | null = null;

  async function thumb(box: HTMLElement, n: number, d: PDFDocumentProxy) {
    if (drawnThumbs.has(n)) return;
    const canvas = document.createElement("canvas");
    drawnThumbs.set(n, canvas);
    try {
      const p = await d.getPage(n);
      const base = p.getViewport({ scale: 1 });
      const view = p.getViewport({ scale: THUMB / base.width });
      canvas.width = view.width;
      canvas.height = view.height;
      await p.render({ canvas, viewport: view }).promise;
      if (drawnThumbs.get(n) === canvas) box.prepend(canvas);
    } catch {
      drawnThumbs.delete(n);
    }
  }

  function forget(n: number) {
    const c = drawnThumbs.get(n);
    if (!c) return;
    c.remove();
    c.width = 0;
    drawnThumbs.delete(n);
  }

  $effect(() => {
    const d = doc;
    if (!d || !list) return;
    watcher = new IntersectionObserver(
      (seen) => {
        for (const s of seen) {
          const n = Number((s.target as HTMLElement).dataset.n);
          if (s.isIntersecting) void thumb(s.target as HTMLElement, n, d);
          else forget(n);
        }
      },
      { root: list, rootMargin: "300px" },
    );
    for (const el of list.querySelectorAll("[data-n]")) watcher.observe(el);
    return () => {
      watcher?.disconnect();
      for (const n of [...drawnThumbs.keys()]) forget(n);
    };
  });

  // The page in view stays in sight in the list.
  $effect(() => {
    list?.querySelector(`[data-n="${page}"]`)?.scrollIntoView({ block: "nearest" });
  });

  onDestroy(() => {
    watcher?.disconnect();
  });
</script>

<div class="side" bind:this={list}>
  {#each Array.from({ length: doc?.numPages ?? 0 }, (_, i) => i + 1) as n (n)}
    <button data-n={n} class={{ on: n === page }} title={l(`Sayfa ${labels?.[n - 1] ?? n}`, `Page ${labels?.[n - 1] ?? n}`)} onclick={() => go(n)}>
      <span>{labels?.[n - 1] ?? n}</span>
    </button>
  {/each}
</div>

<style>
  .side {
    flex: 0 0 160px;
    min-width: 0;
    min-height: 0;
    padding: 8px;
    overflow: auto;
    font: 13px var(--sans);
    background: var(--page);
    border-right: 1px solid var(--chrome-line);
  }
  button {
    display: block;
    width: 122px;
    margin: 0 auto 12px;
    padding: 0;
    color: var(--chrome-muted);
    font: inherit;
    background: none;
    border: 0;
    cursor: pointer;
  }
  button:focus-visible {
    outline: 2px solid var(--accent-ink);
    outline-offset: -2px;
  }
  button:not(:has(:global(canvas))) {
    min-height: 172px;
  }
  button :global(canvas) {
    display: block;
    width: 100%;
    margin-bottom: 2px;
    background: white;
    outline: 1px solid var(--chrome-line);
  }
  .on {
    color: var(--chrome-fg);
    font-weight: 700;
  }
  .on :global(canvas) {
    outline: 2px solid var(--chrome-fg);
  }
  .on span {
    padding: 0 4px;
    background: var(--marker);
  }
</style>
