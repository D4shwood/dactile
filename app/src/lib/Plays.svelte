<script lang="ts">
  // The first screen: the play left off, large, with its last
  // lines; the others under it. Each is drawn as its scenes, a block a
  // scene, as wide as the scene is long and in its colour.
  import type { Snippet } from "svelte";
  import { api, type LeftOff, type PlayCard } from "./api";
  import { placeIn, sceneColor } from "./scenes";

  let {
    tr,
    last,
    plays,
    reads,
    shared,
    open,
    menu,
    word,
    shelves,
  }: {
    tr: boolean;
    last: PlayCard | null;
    plays: PlayCard[];
    /// Whether they only read this one.
    reads: (p: PlayCard) => boolean;
    /// Their own, and shared.
    shared: (p: PlayCard) => boolean;
    open: (path: string) => void;
    menu: (p: PlayCard, e: MouseEvent) => void;
    /// How it stands with the site this computer is linked to.
    word: (p: PlayCard) => { text: string; why?: string } | null;
    /// Which plays, between the first and the rest.
    shelves: Snippet;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let left = $state<LeftOff | null>(null);
  $effect(() => {
    const path = last?.path;
    left = null;
    if (path)
      api.leftOff(path, placeIn(path)).then(
        (got) => path === last?.path && (left = got),
        () => {},
      );
  });

  const secs = (p: PlayCard) => p.shape.reduce((n, [s]) => n + s, 0);
  const longest = $derived(Math.max(1, ...plays.map(secs)));
  /// "bugün", "dün", "3 gün önce", then the date.
  function when(s: number | null) {
    if (!s) return "";
    const d = new Date(s * 1000);
    const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const days = Math.round((day(new Date()) - day(d)) / 864e5);
    const lang = tr ? "tr" : "en";
    if (days >= 0 && days < 7) return new Intl.RelativeTimeFormat(lang, { numeric: "auto" }).format(-days, "day");
    return d.toLocaleDateString(tr ? "tr-TR" : "en-GB", { day: "numeric", month: "long", year: "numeric" });
  }
</script>

{#snippet shape(p: PlayCard, share: number)}
  <span class="shape" style:width="{share * 100}%" aria-hidden="true">
    {#each p.shape as [s, c], i (i)}<i style:flex-grow={Math.max(s, 1)} style:--c={sceneColor(c, i)}></i>{/each}
  </span>
{/snippet}

{#if last}
  {const p = $derived(last)}
  <section class="last" data-play={p.path}>
    <h1 data-title>{p.title}</h1>
    {@render shape(p, 1)}
    {#if left}
      {#each left.lines as [who, said], i (i)}
        <p class={{ dir: !who }} data-line><b>{who}</b><span>{who ? said : `(${said})`}</span></p>
      {/each}
    {/if}
    <div class="go">
      <button onclick={() => open(p.path)} oncontextmenu={(e) => menu(p, e)} aria-label="{p.title}: {reads(p) ? l('Oku', 'Read') : l('Yazmaya devam', 'Keep writing')}">
        {reads(p) ? l("Oku", "Read") : l("Yazmaya devam", "Keep writing")}
      </button>
      <span title={word(p)?.why}>{[left?.scene, when(p.modified), shared(p) ? l("paylaşılıyor", "shared") : "", word(p)?.text].filter(Boolean).join(", ")}</span>
    </div>
  </section>
{/if}

{@render shelves()}
{#each plays as p (p.path)}
  <button class="play" data-play={p.path} style:padding-left="{p.depth * 28}px" onclick={() => open(p.path)} oncontextmenu={(e) => menu(p, e)}>
    <b><span data-title>{p.title}</span>{#if p.draft}<em>{p.draft}</em>{/if}{#if p.book}<em>{l("kitap", "book")}</em>{/if}{#if shared(p)}<em>{l("paylaşılıyor", "shared")}</em>{/if}{#if word(p)}<em title={word(p)?.why} data-word>{word(p)?.text}</em>{/if}</b>
    <span class="t">{p.minutes} {l("dk", "min")}</span>
    {#if p.shape.length}{@render shape(p, Math.max(0.02, secs(p) / longest))}{/if}
    <span class="t">{when(p.modified)}</span>
  </button>
{/each}

<style>
  .shape {
    display: flex;
    gap: 2px;
    height: 14px;
  }
  .shape i {
    flex: 1 1 0;
    min-width: 1px;
    background: color-mix(in srgb, var(--c) 78%, var(--page));
  }
  .last {
    padding-bottom: 40px;
  }
  .last h1 {
    margin: 0;
    font: 700 clamp(32px, 5vw, 46px) / 1.1 var(--sans);
    overflow-wrap: anywhere;
  }
  .last .shape {
    height: 22px;
    margin: 18px 0 26px;
  }
  .last p,
  .go {
    display: grid;
    grid-template-columns: 130px minmax(0, 1fr);
    column-gap: 20px;
    margin: 0 0 8px;
    font-size: 19px;
    line-height: 1.5;
  }
  .last p b {
    font-size: 15px;
    line-height: 1.9;
    text-align: right;
    overflow-wrap: anywhere;
  }
  .last p span {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
  }
  .dir {
    color: var(--chrome-muted);
    font-style: italic;
  }
  .go {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 22px;
    align-items: center;
    margin: 26px 0 0 150px;
    color: var(--chrome-muted);
    font-size: 15px;
  }
  .go button {
    padding: 11px 20px;
    color: var(--page);
    font: 700 15px var(--sans);
    white-space: nowrap;
    background: var(--chrome-fg);
    border: 0;
    cursor: pointer;
  }
  .go button:hover {
    color: #161616;
    background: var(--mark);
  }
  .play {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 28px;
    align-items: center;
    width: 100%;
    padding: 16px 0 20px;
    color: var(--chrome-fg);
    text-align: left;
    background: none;
    border: 0;
    border-top: 1px solid var(--chrome-line);
    cursor: pointer;
  }
  .play b {
    font: 700 26px/1.2 var(--sans);
    overflow-wrap: anywhere;
  }
  .play [data-title] {
    display: inline-block;
  }
  .play:hover b {
    text-decoration: underline;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
    text-underline-offset: 5px;
  }
  em {
    margin-left: 12px;
    color: var(--chrome-muted);
    font: 400 15px var(--sans);
  }
  .t {
    grid-column: 2;
    color: var(--chrome-muted);
    font-size: 15px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .play .shape {
    grid-column: 1;
  }
  @media (max-width: 720px) {
    .last p {
      grid-template-columns: 76px minmax(0, 1fr);
      column-gap: 12px;
      font-size: 17px;
    }
    .last p b {
      font-size: 12px;
      line-height: 2.1;
    }
    .go {
      margin-left: 0;
    }
    .play b {
      font-size: 21px;
    }
  }
</style>
