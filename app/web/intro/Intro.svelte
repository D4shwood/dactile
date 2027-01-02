<script lang="ts">
  // The site's first page: what Dactile is for and the way to it at the left,
  // the same play written, hung, counted, shared and printed at the right.
  // What one asks before starting is under it, as a talk. Turkish: the site is.
  import Logo from "../../src/lib/Logo.svelte";
  import Show from "./Show.svelte";

  let { way }: { way: { joins: boolean; terms: string } } = $props();

  const SOURCE = "https://github.com/D4shwood/dactile";

  /// The system there is an app for, where they are on it; "" on a phone, a
  /// tablet and a Mac, which write in the browser.
  const ua = navigator.userAgent;
  const system = /Android|iPhone|iPad/i.test(ua) ? "" : /Windows/.test(ua) ? "Windows" : /Linux/.test(ua) ? "Linux" : "";

  const load = { to: `${SOURCE}/releases/latest`, says: `${system} için indir` };
  const main = $derived(way.joins ? { to: "/kayit", says: "Hesap aç" } : system ? load : { to: "/giris", says: "Giriş yap" });
  const last = $derived(system ? load : main);
  const note = $derived(
    system ? `Ücretsiz. ${system === "Windows" ? "Linux" : "Windows"}'ta da çalışır.` : way.joins ? "Ücretsiz. Tarayıcıda çalışır." : "Ücretsiz. Tarayıcıda çalışır; hesaplar şimdilik davetle açılıyor.",
  );

  const TALK = $derived([
    ["Kaç para?", "Ücretsiz. Kaynak kodu da açık."],
    ["Word'de yarım duran oyunum ne olacak?", "Getir. Word, PDF, taranmış sayfa, düz metin: içeri alır, sahnelerine ayırır."],
    [
      "Yazdıklarımı kim görüyor?",
      "Bilgisayarındaki oyun tek bir dosya; bir siteye bağlamazsan dışarı çıkmaz. Sitede yazarsan oyun sunucuda durur, öteki hesaplar ancak sen paylaşırsan açar.",
    ],
    ["Ekiple birlikte yazabilir miyiz?", `Evet, tarayıcıda, aynı sayfada. ${way.joins ? "Herkesin bir hesabı olsun, yeter." : "Orası şimdilik davetle açılıyor."}`],
    ["Mac'im var.", `Mac uygulaması henüz yok. ${way.joins ? "Tarayıcıdan yazarsın." : "Davetin varsa tarayıcıdan yazarsın."}`],
  ]);
</script>

<div class="page">
  <header>
    <a class="logo" href="/" aria-label="Dactile"><Logo height={36} /></a>
    <a class="quiet" href="#sorular">Sorular</a>
    <a href="/giris">Giriş yap</a>
  </header>

  <main>
    <div class="first">
      <div>
        <h1>Tiyatro oyunu yazmak için.</h1>
        <p class="about">Word'de hizayla uğraşma. Sen sözü yaz; adları, sahneleri, rol dağılımını ve baskıyı Dactile toplasın.</p>
        <p class="row">
          <a class="button" href={main.to}>{main.says}</a>
          {#if way.joins && system}<a href={load.to}>{load.says}</a>{:else}<a href="#sorular">Önce sorum var</a>{/if}
        </p>
        <p class="note">{note}</p>
      </div>
      <Show />
    </div>

    <section class="talk" id="sorular" aria-label="Sorular">
      {#each TALK as [asked, said] (asked)}
        <div>
          <b>SEN</b>
          <p>{asked}</p>
          <b>DACTILE</b>
          <p>{said}</p>
        </div>
      {/each}
    </section>

    <section class="last">
      <h2>Perde senin.<i></i></h2>
      <p class="row">
        <a class="button" href={last.to}>{last.says}</a>
        <a href={SOURCE}>Kaynak kodu</a>
        {#if way.terms}<a href="/gizlilik">Gizlilik ve kullanım</a>{/if}
      </p>
    </section>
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
    overflow-x: clip;
    user-select: auto;
    background: #fff;
  }
  :global(:root) {
    --ink: #111;
    --soft: #666;
    --red: #e63e1e;
    --display: "Dactile Literata", Georgia, serif;
  }
  .page {
    --edge: clamp(20px, 4vw, 64px);
    color: var(--ink);
    font: 18px/1.5 var(--sans);
  }
  h1,
  h2,
  p {
    margin: 0;
  }
  a {
    color: inherit;
    text-decoration-thickness: 1px;
    text-underline-offset: 0.22em;
  }
  a:focus-visible {
    outline: 3px solid var(--red);
    outline-offset: 3px;
  }

  header {
    position: absolute;
    inset: 0 0 auto;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 28px;
    padding: 22px var(--edge);
    font-size: 16px;
    font-weight: 600;
  }
  header a {
    text-decoration: none;
  }
  header a:hover {
    text-decoration: underline;
  }
  .logo {
    margin-right: auto;
  }

  .first {
    display: grid;
    grid-template-columns: minmax(0, 40fr) minmax(0, 54fr);
    align-items: center;
    column-gap: 6%;
    box-sizing: border-box;
    min-height: min(93vh, 1000px);
    padding: 96px var(--edge) 30px;
  }
  h1 {
    font: 700 clamp(40px, 5.5vw, 104px) / 1.02 var(--display);
    letter-spacing: -0.025em;
    text-wrap: balance;
  }
  .about {
    max-width: 25em;
    margin-top: 1.3em;
    font-size: clamp(17px, 1.38vw, 23px);
    text-wrap: pretty;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px 26px;
    margin-top: 30px;
  }
  .row a:not(.button):hover {
    color: var(--red);
  }
  .button {
    padding: 15px 26px;
    background: var(--ink);
    color: #fff;
    font-weight: 700;
    text-decoration: none;
  }
  .button:hover {
    background: var(--red);
  }
  .note {
    margin-top: 14px;
    color: var(--soft);
    font-size: 15px;
  }

  .talk {
    max-width: 1180px;
    box-sizing: border-box;
    margin: 0 auto;
    padding: clamp(56px, 9vh, 110px) var(--edge) clamp(70px, 13vh, 150px);
  }
  .talk div {
    display: grid;
    grid-template-columns: 90px minmax(0, 1fr);
    gap: 4px 22px;
    padding: 22px 0;
  }
  .talk b {
    padding-top: 0.62em;
    color: var(--red);
    font-size: 13.5px;
    line-height: 1.5;
    text-align: right;
  }
  .talk p {
    font: 700 clamp(23px, 2.3vw, 36px) / 1.28 var(--display);
    letter-spacing: -0.01em;
  }
  .talk p + b {
    color: var(--ink);
  }
  .talk p + b + p {
    max-width: 30em;
    font-weight: 400;
  }

  .last {
    display: grid;
    align-content: center;
    box-sizing: border-box;
    min-height: 62vh;
    padding: 70px var(--edge);
    background: var(--red);
    color: #fff;
  }
  h2 {
    font: 700 min(11vw, 22vh) / 1.05 var(--display);
    letter-spacing: -0.025em;
  }
  h2 i {
    display: inline-block;
    width: 0.05em;
    height: 0.9em;
    margin-left: 0.06em;
    background: #fff;
    vertical-align: -0.12em;
    animation: blink 1.06s steps(1) infinite;
  }
  @keyframes blink {
    50% {
      opacity: 0;
    }
  }
  .last .button:hover {
    background: #fff;
    color: var(--ink);
  }
  .last .row a:not(.button):hover {
    color: #fff;
    text-decoration-thickness: 3px;
  }
  .last a:focus-visible {
    outline-color: #fff;
  }

  @media (max-width: 900px) {
    header {
      padding: 14px 20px;
    }
    .logo :global(svg) {
      width: 136px;
      height: auto;
    }
    .quiet {
      display: none;
    }
    .first {
      display: block;
      min-height: 0;
      padding: 76px 20px 20px;
    }
    h1 {
      font-size: clamp(37px, 10vw, 64px);
    }
    .about {
      margin-top: 12px;
      font-size: 16.5px;
      line-height: 1.42;
    }
    .row {
      gap: 10px 18px;
      margin-top: 16px;
      font-size: 16px;
    }
    .button {
      padding: 11px 16px;
    }
    .note {
      margin: 9px 0 18px;
    }
    .talk div {
      grid-template-columns: minmax(0, 1fr);
      gap: 0;
      padding: 16px 0;
    }
    .talk b {
      padding-top: 10px;
      text-align: left;
    }
    .last {
      min-height: 54vh;
    }
    h2 {
      font-size: 15vw;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html) {
      scroll-behavior: auto;
    }
    h2 i {
      animation: none;
    }
  }
</style>
