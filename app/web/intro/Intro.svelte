<script lang="ts">
  // The site's first page. It opens outside the mill of the example play, in
  // the snow; scrolled, one walks in at its door and is in the play itself:
  // the scenes at the left, their lengths at the right, as in the app, and in
  // each scene a thing the app does, to try there. Turkish: the site is.
  import { onMount } from "svelte";
  import Logo from "../../src/lib/Logo.svelte";
  import Scene from "../door/Scene.svelte";
  import Board from "./Board.svelte";
  import Together from "./Together.svelte";
  import Try, { type Line } from "./Try.svelte";

  let { way }: { way: { joins: boolean; terms: string } } = $props();

  const SOURCE = "https://github.com/D4shwood/dactile";
  const COLORS: Record<string, string> = { ADA: "#4f6b00", BARAN: "#2f5bb0", CEM: "#a33f1b", DENİZ: "#00705f" };
  const STRIP = ["#7db2ea", "#f0a673", "#b9a2ee", "#86cf98"];

  let lines = $state<Line[]>([
    { id: 1, who: "ADA", text: "Kapıyı kim açık bıraktı?" },
    { id: 2, who: "BARAN", text: "Rüzgâr açtı, kar getirdi." },
    { id: 3, who: "ADA", text: "Rüzgâr kapı çalmayı bilmez. Sen açtın." },
    { id: 4, who: "BARAN", text: "" },
  ]);

  /// Who says how many words where: the first scene is the one written above.
  const words = (t: string) => t.split(/\s+/).filter(Boolean).length;
  const SPOKEN: Record<string, number>[] = [
    { CEM: 16, DENİZ: 7 },
    { ADA: 14, BARAN: 11, CEM: 6 },
    { ADA: 8, CEM: 9, DENİZ: 17 },
  ];
  const CAST = Object.keys(COLORS);
  const first = $derived(
    Object.fromEntries(CAST.map((c) => [c, lines.filter((l) => l.who === c).reduce((n, l) => n + words(l.text), 0)])),
  );
  const table = $derived([first, ...SPOKEN]);
  const all = $derived(table.map((s) => Math.max(1, Object.values(s).reduce((a, b) => a + b, 0))));
  const total = $derived(all.reduce((a, b) => a + b, 0));
  const share = (c: string) => Math.round((table.reduce((n, s) => n + (s[c] ?? 0), 0) / total) * 100);

  const cards = $derived([
    { name: "Değirmen — Akşam", says: lines.find((l) => l.text)?.text ?? "", color: "#3d84d6" },
    { name: "Köprü — Gece", says: "Kimse yok mu? Bir ışık olsun yeter.", color: "#d9702c" },
    { name: "Değirmen — Gece", says: "Bu sefer rüzgâr değil.", color: "#8463d8" },
    { name: "Meydan — Sabah", says: "Gelen gitmiş, giden iz yok.", color: "#2f9d4c" },
    { name: "Köprü — Akşam", says: "Bahar geliyor diyorlar.", color: "#d1477d" },
  ]);

  const SCENES = [
    ["yaz", "Sen sözü yaz"],
    ["pano", "Sahneleri panoya as"],
    ["kadro", "Kim ne kadar konuşuyor"],
    ["birlikte", "Birlikte yazın"],
  ];

  /// How far in at the door, how far the curtain is, and the scene read.
  let into = $state(0);
  let shut = $state(0);
  let here = $state(0);
  /// How far into it, 0 to 1.
  let read = $state(0);
  /// Where that is on the strip, whose parts are as long as the scenes.
  const place = $derived((all.slice(0, here).reduce((a, b) => a + b, 0) + all[here] * read) / total);
  let sheet: HTMLElement;
  let end: HTMLElement;

  onMount(() => {
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const clamp = (n: number) => Math.max(0, Math.min(1, n));
    const at = () => {
      const vh = innerHeight;
      into = still ? 0 : clamp(scrollY / (vh * 1.25));
      const e = end.getBoundingClientRect();
      shut = still ? 1 : clamp((vh * 0.75 - e.top) / (vh * 0.85));
      const spots = [...sheet.querySelectorAll("section")].map((x) => x.getBoundingClientRect());
      here = Math.max(0, spots.filter((s) => s.top < vh * 0.45).length - 1);
      read = clamp((vh * 0.45 - spots[here].top) / spots[here].height);
    };
    at();
    addEventListener("scroll", at, { passive: true });
    addEventListener("resize", at);
    return () => {
      removeEventListener("scroll", at);
      removeEventListener("resize", at);
    };
  });

  let wide = $state(1400);
  const lit = $derived(into > (wide < 860 ? 0.5 : 0.76));
  /// The curtain is as red as the logo: nothing is written over it.
  const over = $derived(shut > 0.7);
</script>

<svelte:window bind:innerWidth={wide} />

<div class="page">
  <header class={{ lit, over, in: into > 0.95 }} inert={over} data-mode={lit ? "light" : "dark"}>
    <a class="logo" href="/" aria-label="Dactile"><Logo height={wide < 860 ? 30 : 36} /></a>
    <a class="quiet" href="#yaz">Neler yapar</a>
    <a class="quiet" href="#indir">İndir</a>
    <a class="way" href="/giris">Giriş yap</a>
  </header>

  <main>
    <div class="outside">
      <div class="view">
        <Scene at={wide < 860 ? 0.5 : 0.74} near={wide < 860 ? 1.4 : 1} low={wide < 860 ? 0.66 : 0.585} {into} />
        <div class="first" style:opacity={1 - into * 3} style:translate="0 {-into * 160}px" inert={into > 0.3}>
          <h1>Tiyatro oyunu yazmak için</h1>
          <p>Sen sözü yazarsın. Adlar kenarda, sözler tek hizada, sahneler sırasında durur.</p>
          <div class="row">
            {#if way.joins}
              <a class="button" href="/kayit">Hesap aç</a>
            {:else}
              <a class="button" href="/giris">Tarayıcıda yaz</a>
            {/if}
            <a class="button ghost" href="#indir">Bilgisayarına indir</a>
          </div>
        </div>
        <div class="light" style:opacity={Math.max(0, (into - 0.8) * 5)}></div>
      </div>
    </div>

    <div class="sheet" bind:this={sheet}>
      <nav aria-label="Sahneler">
        <ol>
          {#each SCENES as [id, name], i (id)}
            <li><a href="#{id}" aria-current={here === i ? "true" : undefined} style:--c={STRIP[i]}>{name}</a></li>
          {/each}
        </ol>
      </nav>

      <div class="play">
        <section id="yaz">
          <p class="scene-no"><small>Sahne 1</small></p>
          <h2>Sen sözü yaz</h2>
          <p class="about"><span>Kimin konuştuğunu yazmazsın. Enter'a basınca sıra ötekine geçer, adı kendiliğinden gelir. Dene:</span></p>
          <Try bind:lines colors={COLORS} />
        </section>

        <section id="pano">
          <p class="scene-no"><small>Sahne 2</small></p>
          <h2>Sahneleri panoya as</h2>
          <p class="about"><span>Her sahne bir kart. Tut, istediğin yere koy; ipi de arkasından gelir.</span></p>
          <div class="wide"><Board {cards} /></div>
        </section>

        <section id="kadro">
          <p class="scene-no"><small>Sahne 3</small></p>
          <h2>Kim ne kadar konuşuyor</h2>
          <p class="about"><span>Yukarıda yazdıkların da burada. Birinin sözü uzadıkça payı da büyür.</span></p>
          <div class="wide cast" role="img" aria-label="Karakterlerin sahnelere göre konuşma payı">
            {#each CAST as c (c)}
              <b style:color={COLORS[c]}>{c}</b>
              <div class="bars">
                {#each table as s, i (i)}
                  <span style:flex-grow={all[i]}><i style:scale="{(s[c] ?? 0) / all[i]} 1" style:background={COLORS[c]}></i></span>
                {/each}
              </div>
              <span class="share">%{share(c)}</span>
            {/each}
          </div>
        </section>

        <section id="birlikte">
          <p class="scene-no"><small>Sahne 4</small></p>
          <h2>Birlikte yazın</h2>
          <p class="about"><span>Oyunu bir arkadaşına aç, aynı sayfada yazın. Kim okur, kim yazar, sen seçersin.</span></p>
          <Together colors={COLORS} />
        </section>
      </div>

      <div class="strip" aria-hidden="true">
        <div>
          {#each STRIP as c, i (c)}<span style:background={c} style:flex-grow={all[i]}></span>{/each}
          <i style:top="{place * 100}%"></i>
        </div>
      </div>
    </div>

    <div class="end" bind:this={end}>
      <div id="indir"></div>
      <div class="view">
        <div class="half" style:scale="{shut} 1"></div>
        <div class="half right" style:scale="{shut} 1"></div>
        <div class="last" style:opacity={(shut - 0.75) * 4} inert={shut < 0.8}>
          <h2>Perde senin</h2>
          <div class="row">
            <a class="button dark" href="{SOURCE}/releases/latest">Linux ve Windows için indir</a>
            <a class="button line" href="/giris">Tarayıcıda yaz</a>
          </div>
          <footer>
            {#if way.terms}<a href="/gizlilik">Gizlilik ve kullanım</a>{/if}
            <a href={SOURCE}>Kaynak kodu</a>
          </footer>
        </div>
      </div>
    </div>
  </main>
</div>

<style>
  :global(html) {
    scroll-behavior: smooth;
  }
  :global(html),
  :global(body) {
    height: auto;
  }
  :global(body) {
    overflow: visible;
    user-select: auto;
    background: var(--sheet);
  }
  :global(:root) {
    --sheet: #fbfbfb;
    --ink: #111;
    --soft: #555;
    --light: #f6efe0;
    --red: #e63e1e;
    --display: "Dactile Literata", Georgia, serif;
  }
  .page {
    color: var(--ink);
    font: 18px/1.55 var(--sans);
  }
  h1,
  h2,
  p,
  ol {
    margin: 0;
    padding: 0;
  }
  a {
    color: inherit;
  }
  a:focus-visible {
    outline: 3px solid var(--red);
    outline-offset: 3px;
  }

  header {
    position: fixed;
    inset: 0 0 auto;
    z-index: 30;
    display: flex;
    align-items: center;
    gap: 30px;
    padding: 20px clamp(20px, 4vw, 60px);
    color: #fff;
    font-size: 16px;
    transition:
      color 0.3s,
      background 0.3s,
      opacity 0.3s;
  }
  header.lit {
    color: var(--ink);
  }
  header.in {
    background: var(--sheet);
  }
  header.over {
    opacity: 0;
  }
  .logo {
    margin-right: auto;
  }
  .quiet {
    text-decoration: none;
  }
  .quiet:hover {
    text-decoration: underline;
    text-underline-offset: 5px;
  }
  .way {
    padding: 9px 18px;
    border: 1px solid currentColor;
    font-weight: 600;
    text-decoration: none;
  }
  .way:hover {
    background: var(--red);
    border-color: var(--red);
    color: #fff;
  }

  .outside {
    height: 235vh;
  }
  .view {
    position: sticky;
    top: 0;
    height: 100vh;
    height: 100svh;
    overflow: clip;
  }
  .outside .view {
    background: #111;
  }
  .light {
    position: absolute;
    inset: 0;
    background: var(--sheet);
    pointer-events: none;
  }
  .first {
    position: absolute;
    top: 50%;
    left: clamp(20px, 6vw, 110px);
    width: min(46%, 640px);
    margin-top: -190px;
    color: #fff;
  }
  h1 {
    font: 700 clamp(44px, 5.6vw, 88px) / 1.02 var(--display);
    letter-spacing: -0.02em;
    text-wrap: balance;
  }
  .first > * {
    animation: rise 0.9s cubic-bezier(0.2, 0.7, 0.2, 1) backwards;
  }
  .first .row {
    animation-delay: 0.3s;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(26px);
    }
  }
  .first p {
    max-width: 30em;
    margin: 24px 0 32px;
    animation-delay: 0.15s;
    color: #d6d6d6;
    font-size: 20px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }
  .button {
    padding: 14px 24px;
    border: 1px solid var(--light);
    background: var(--light);
    color: #111;
    font-weight: 600;
    text-decoration: none;
    transition:
      background 0.15s,
      color 0.15s;
  }
  .button:hover {
    border-color: #fff;
    background: #fff;
  }
  .ghost,
  .line {
    border-color: #fff;
    background: none;
    color: #fff;
  }
  .ghost:hover,
  .line:hover {
    color: #111;
  }
  .dark {
    border-color: #111;
    background: #111;
    color: #fff;
  }
  .dark:hover {
    border-color: #fff;
    color: #111;
  }

  .sheet {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr) 22px;
    gap: clamp(24px, 4vw, 70px);
    padding: 0 clamp(20px, 4vw, 60px);
    background: var(--sheet);
  }
  nav ol {
    position: sticky;
    top: 21vh;
    list-style: none;
    font-size: 16px;
  }
  nav a {
    display: block;
    padding: 9px 0 9px 16px;
    border-left: 5px solid var(--c);
    color: var(--soft);
    text-decoration: none;
    transition: border-width 0.2s;
  }
  nav li + li {
    margin-top: 3px;
  }
  nav a:hover {
    color: var(--ink);
  }
  nav a[aria-current] {
    border-left-width: 14px;
    color: var(--ink);
    font-weight: 700;
  }
  .play {
    --size: clamp(20px, 1.8vw, 32px);
    --names: calc(5.2 * var(--size));
    --gap: calc(1.1 * var(--size));
    max-width: 1280px;
    font-size: var(--size);
  }
  section {
    display: flow-root;
    min-height: 70vh;
    padding: 17vh 0 5vh;
    scroll-margin-top: -6vh;
  }
  .scene-no {
    float: left;
    width: var(--names);
    color: #6b6b6b;
    line-height: clamp(34px, 4vw, 72px);
    text-align: right;
  }
  .scene-no small {
    font-size: 15px;
  }
  section h2,
  .about,
  .wide {
    margin-left: calc(var(--names) + var(--gap));
  }
  h2 {
    font: 700 clamp(32px, 3.8vw, 68px) / 1.06 var(--display);
    letter-spacing: -0.015em;
    text-wrap: balance;
  }
  .about {
    margin-top: 16px;
    margin-bottom: 2em;
    color: var(--soft);
  }
  .about span {
    display: block;
    max-width: 34em;
    font-size: clamp(17px, 1.15vw, 21px);
  }
  .cast {
    display: grid;
    grid-template-columns: 74px minmax(0, 1fr) 60px;
    align-items: center;
    gap: 16px 18px;
  }
  .cast b {
    font-size: 16px;
  }
  .share {
    font-size: 24px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .bars {
    display: flex;
    gap: 4px;
    height: 46px;
  }
  .bars span {
    flex: 1 1 0;
    background: #ececec;
    transition: flex-grow 0.4s;
  }
  .bars i {
    display: block;
    height: 100%;
    transform-origin: 0 0;
    transition: scale 0.4s;
  }
  .strip > div {
    position: sticky;
    top: 14vh;
    display: flex;
    flex-direction: column;
    gap: 3px;
    height: 72vh;
  }
  .strip span {
    flex: 1 1 0;
    transition: flex-grow 0.4s;
  }
  .strip i {
    position: absolute;
    left: -7px;
    right: -7px;
    height: 4px;
    background: var(--ink);
  }

  .end {
    position: relative;
    height: 170vh;
  }
  #indir {
    position: absolute;
    top: 30vh;
  }
  .half {
    position: absolute;
    inset: 0 50% 0 0;
    background: repeating-linear-gradient(90deg, #e63e1e 0 5%, #d93718 5% 7.5%, #c22f12 7.5% 10%);
    transform-origin: 0 0;
  }
  .right {
    inset: 0 0 0 50%;
    transform-origin: 100% 0;
  }
  .last {
    position: absolute;
    inset: 0;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: 34px;
    padding: 0 20px;
    color: #fff;
    text-align: center;
  }
  .last h2 {
    font-size: clamp(56px, 10vw, 150px);
    line-height: 1;
  }
  .last .row {
    justify-content: center;
  }
  footer {
    position: absolute;
    bottom: 70px;
    display: flex;
    gap: 28px;
    font-size: 16px;
  }

  @media (max-width: 1080px) {
    .sheet {
      grid-template-columns: minmax(0, 1fr) 14px;
      gap: 18px;
    }
    nav {
      display: none;
    }
  }
  @media (max-width: 860px) {
    header {
      gap: 16px;
      padding: 14px 20px;
    }
    .quiet {
      display: none;
    }
    .first {
      top: 84px;
      right: 20px;
      width: auto;
      margin: 0;
    }
    .first p {
      margin: 14px 0 20px;
      font-size: 17px;
    }
    .button {
      padding: 12px 18px;
      font-size: 16px;
    }
    .play {
      --size: 18px;
      --names: 62px;
      --gap: 12px;
    }
    .scene-no {
      float: none;
      width: auto;
      text-align: left;
      line-height: 1.6;
    }
    section {
      min-height: 0;
      padding: 13vh 0 5vh;
    }
    section h2,
    .about,
    .wide {
      margin-left: 0;
    }
    .cast {
      grid-template-columns: 58px minmax(0, 1fr) 50px;
      gap: 14px 10px;
    }
    .cast b {
      font-size: 14px;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html) {
      scroll-behavior: auto;
    }
    .outside {
      height: 100vh;
    }
    .first > * {
      animation: none;
    }
    .bars span,
    .bars i,
    .strip span,
    nav a {
      transition: none;
    }
  }
</style>
