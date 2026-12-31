<script lang="ts">
  // The site's text on privacy and use, at /gizlilik; as it was before, at
  // /gizlilik/2027-01-15. The text is the owner's (server/src/terms.rs), in
  // a few marks: # and ## for headings, - for a list, ** for bold.
  import { onMount } from "svelte";
  import Logo from "../../src/lib/Logo.svelte";

  type Text = { day: string; days: string[]; text: string };
  let got = $state<Text | null>(null);
  let none = $state(false);

  type Block = { kind: "h1" | "h2" | "p" | "li"; words: string[]; id?: string };
  /// The words of a line, bold at every second place.
  const words = (s: string) => s.split("**");
  const slug = (s: string) =>
    s.toLocaleLowerCase("tr").replace(/[ıİ]/g, "i").normalize("NFD").replace(/[^a-z0-9]+/g, (m) => (/\s/.test(m) ? "-" : ""));
  const blocks = $derived.by(() => {
    const all: Block[] = [];
    for (const part of (got?.text ?? "").split(/\n\s*\n/))
      for (const line of part.trim().split(/\n(?=[#-])|(?<=^#.*)\n/)) {
        const s = line.replace(/\s+/g, " ").trim();
        if (!s) continue;
        const m = /^(#{1,2}|-) (.*)$/.exec(s);
        if (!m) all.push({ kind: "p", words: words(s) });
        else if (m[1] === "-") all.push({ kind: "li", words: words(m[2]) });
        else all.push({ kind: m[1] === "#" ? "h1" : "h2", words: words(m[2]), id: slug(m[2]) });
      }
    return all;
  });
  const said = (day: string) =>
    new Date(`${day}T12:00:00`).toLocaleDateString("tr-TR", { day: "numeric", month: "long", year: "numeric" });

  onMount(async () => {
    const day = location.pathname.split("/")[2];
    const r = await fetch(day ? `/api/metin/${day}` : "/api/metin").catch(() => null);
    if (!r?.ok) return void (none = true);
    got = await r.json();
    // The place the address names is there only now.
    requestAnimationFrame(() => document.getElementById(location.hash.slice(1))?.scrollIntoView());
  });
</script>

<svelte:head><title>Gizlilik ve kullanım – Dactile</title></svelte:head>

{#snippet line(all: string[])}{#each all as w, i}{#if i % 2}<b>{w}</b>{:else}{w}{/if}{/each}{/snippet}

<main>
  <header><a href="/" aria-label="Dactile"><Logo height={40} /></a></header>
  {#if none}
    <h1>Böyle bir metin yok</h1>
    <p><a href="/">Dactile'a dön</a></p>
  {:else if got}
    {#if got.day !== got.days[0]}
      <p class="old">Bu eski bir metin. <a href="/gizlilik">Bugün geçerli olanı aç</a></p>
    {/if}
    {#each blocks as b}
      {#if b.kind === "h1"}<h1 id={b.id}>{@render line(b.words)}</h1>
      {:else if b.kind === "h2"}<h2 id={b.id}>{@render line(b.words)}</h2>
      {:else if b.kind === "li"}<p class="item">{@render line(b.words)}</p>
      {:else}<p>{@render line(b.words)}</p>{/if}
    {/each}
    <footer>
      <p>{said(got.day)} gününden beri geçerli.</p>
      {#if got.days.length > 1}
        <p>
          Bütün halleri:
          {#each got.days as d, i}{i ? ", " : ""}<a href="/gizlilik/{d}">{said(d)}</a>{/each}
        </p>
      {/if}
    </footer>
  {/if}
</main>

<style>
  :global(body) {
    min-height: 100vh;
    overflow: auto;
    user-select: auto;
    background: var(--page);
    color: var(--fg);
  }
  main {
    max-width: 640px;
    margin: 0 auto;
    padding: 8vh 20px 80px;
    font-size: 16px;
    line-height: 1.6;
  }
  header {
    margin-bottom: 40px;
  }
  h1 {
    margin: 0 0 20px;
    font-size: 26px;
    line-height: 1.25;
  }
  p + h1 {
    margin-top: 56px;
  }
  h2 {
    margin: 40px 0 12px;
    font-size: 19px;
  }
  p {
    margin: 0 0 14px;
  }
  .item {
    position: relative;
    padding-left: 20px;
    margin-bottom: 8px;
  }
  .item::before {
    content: "–";
    position: absolute;
    left: 0;
  }
  a {
    color: inherit;
  }
  .old {
    padding: 10px 14px;
    border: 1px solid var(--fg);
  }
  footer {
    margin-top: 40px;
    padding-top: 16px;
    border-top: 1px solid var(--chrome-line);
    font-size: 14px;
    color: var(--chrome-muted);
  }
  footer p {
    margin-bottom: 6px;
  }
</style>
