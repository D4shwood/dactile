<script lang="ts">
  // The site's first page: a scene that writes itself, and what the app does,
  // with the guide's own pictures of it. Turkish: the site is.
  import { onMount } from "svelte";
  import Logo from "../../src/lib/Logo.svelte";
  import board from "../../../docs/board.png";
  import cast from "../../../docs/cast.png";
  import writer from "../../../docs/writer.png";

  let { way }: { way: { joins: boolean; terms: string } } = $props();

  const SOURCE = "https://github.com/D4shwood/dactile";
  const LINES: [string, string][] = [
    ["", "(Rüzgâr. Kapı aralık.)"],
    ["ADA", "Kapıyı kim açık bıraktı?"],
    ["BARAN", "Rüzgâr açtı, kar getirdi."],
    ["ADA", "Rüzgâr kapı çalmayı bilmez. Sen açtın."],
    ["BARAN", "Belki de biri gelsin istedim."],
  ];
  const COLORS: Record<string, string> = { ADA: "var(--who-0)", BARAN: "var(--who-1)" };

  /// How far the scene is written: whole lines, and letters of the next.
  let line = $state(LINES.length);
  let letters = $state(0);

  onMount(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let next: ReturnType<typeof setTimeout>;
    const write = () => {
      let wait = 40 + Math.random() * 45;
      if (line >= LINES.length) {
        line = letters = 0;
        wait = 600;
      } else if (letters < LINES[line][1].length) letters += 1;
      else {
        line += 1;
        letters = 0;
        wait = line < LINES.length ? 900 : 7000;
      }
      next = setTimeout(write, wait);
    };
    write();
    return () => clearTimeout(next);
  });
</script>

<div class="page">
  <div class="wrap">
    <header>
      <span class="logo"><Logo height={34} /></span>
      <a class="quiet" href="#neler-yapar">Neler yapar</a>
      <a class="quiet" href="#indir">İndir</a>
      <a class="button full" href="/giris">Giriş yap</a>
    </header>

    <main>
      <section class="first">
        <div>
          <h1>Tiyatro oyunu yazmak için</h1>
          <p>Sen sözü yazarsın. Adlar kenarda, sözler tek hizada, sahneler sırasında durur.</p>
          <div class="row">
            {#if way.joins}
              <a class="button full" href="/kayit">Hesap aç</a>
            {:else}
              <a class="button full" href="/giris">Tarayıcıda yaz</a>
            {/if}
            <a class="button" href="#indir">Bilgisayarına indir</a>
          </div>
        </div>
        <div class="play" role="img" aria-label="Örnek oyundan, yazılmakta olan bir sahne">
          <div class="name">Değirmen — Akşam</div>
          {#each LINES as [who, words], i (i)}
            {#if i <= line}
              <div class="line">
                <b style:color={COLORS[who]}>{who}</b>
                <span class={{ direction: !who }}
                  >{i < line ? words : words.slice(0, letters)}{#if i === Math.min(line, LINES.length - 1)}<i class="cursor"></i>{/if}</span
                >
              </div>
            {/if}
          {/each}
        </div>
      </section>

      <section id="neler-yapar">
        <div>
          <h2>Oyunun tamamı gözünün önünde</h2>
          <p>Her sahne, uzunluğu kadar yer tutar. Hangisi şişmiş, hangisi eksik, bakınca görürsün.</p>
        </div>
        <img src={writer} width="1400" height="860" alt="Yazı ekranı: solda sahneler, ortada metin, sağda sahnelerin uzunlukları" />
      </section>

      <section class="turned">
        <div>
          <h2>Sahneleri panoya as</h2>
          <p>Kartı istediğin yere koy, birbirine değen sahneleri iple bağla.</p>
        </div>
        <img src={board} width="1400" height="860" loading="lazy" alt="Pano: her sahne raptiyeli bir kart" />
      </section>

      <section>
        <div>
          <h2>Kim nerede, ne kadar konuşuyor</h2>
          <p>Her karakterin girdiği sahneler, replikleri ve payı tek tabloda. Oyuncu kopyaları da buradan çıkar.</p>
        </div>
        <img src={cast} width="1400" height="860" loading="lazy" alt="Karakterler: kimin hangi sahnede konuştuğu" />
      </section>

      <section class="turned">
        <div>
          <h2>Birlikte yazın</h2>
          <p>Oyunu bir arkadaşına aç. Aynı sayfada yazın, kenarına not düşün. Kim okur, kim yazar, sen seçersin.</p>
        </div>
        <div class="play two" role="img" aria-label="Örnek oyundan, iki kişinin birlikte yazdığı bir sahne">
          <div class="name">Köprü — Gece</div>
          <div class="line">
            <b style:color="var(--who-2)">CEM</b>
            <span>Kimse yok mu? Bir ışık olsun yeter.<i class="who" style:--c="#2f62ae">Ece</i></span>
          </div>
          <div class="line">
            <b style:color="var(--who-3)">DENİZ</b>
            <span>Işık değirmende. Ama değirmenci konuk sevmez.</span>
          </div>
          <div class="line">
            <b style:color="var(--who-2)">CEM</b>
            <span>Ben konuk sayılmam. Beş dakika<i class="who" style:--c="#b3230a">Baran</i></span>
          </div>
        </div>
      </section>
    </main>
  </div>

  <div class="end" id="indir">
    <div class="wrap">
      <h2>Perdeyi aç</h2>
      <a class="button full" href="{SOURCE}/releases/latest">Linux ve Windows için indir</a>
    </div>
  </div>

  <footer class="wrap">
    {#if way.terms}<a href="/gizlilik">Gizlilik ve kullanım</a>{/if}
    <a href={SOURCE}>Kaynak kodu</a>
  </footer>
</div>

<style>
  :global(html) {
    scroll-behavior: smooth;
  }
  :global(body) {
    overflow: auto;
    user-select: auto;
    background: var(--page);
    color: var(--fg);
  }
  .page {
    overflow-x: clip;
    font-size: 16px;
    line-height: 1.55;
  }
  .wrap {
    max-width: 1240px;
    margin: 0 auto;
    padding: 0 32px;
  }
  h1,
  h2,
  p {
    margin: 0;
  }
  h1,
  h2 {
    text-wrap: balance;
  }
  a {
    color: inherit;
  }
  a:focus-visible {
    outline: 3px solid #e63e1e;
    outline-offset: 2px;
  }
  .button {
    padding: 12px 20px;
    border: 1px solid var(--fg);
    font-weight: 600;
    text-align: center;
    text-decoration: none;
  }
  .button:hover {
    background: var(--chrome-2);
  }
  .full {
    background: var(--fg);
    color: var(--page);
  }
  .full:hover {
    background: color-mix(in srgb, var(--fg) 82%, var(--page));
  }
  header {
    display: flex;
    align-items: center;
    gap: 28px;
    padding: 22px 0;
  }
  .logo {
    margin-right: auto;
  }
  .quiet {
    color: var(--chrome-muted);
    text-decoration: none;
  }
  .quiet:hover {
    color: var(--fg);
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 4fr) minmax(0, 8fr);
    gap: 56px;
    align-items: start;
    padding: 84px 0;
    border-top: 1px solid var(--chrome-line);
  }
  .turned {
    grid-template-columns: minmax(0, 8fr) minmax(0, 4fr);
  }
  .turned > div:first-child {
    order: 1;
  }
  section h2 {
    font-size: clamp(28px, 3vw, 40px);
    line-height: 1.12;
    letter-spacing: -0.015em;
  }
  section p {
    max-width: 36ch;
    margin-top: 16px;
    font-size: 18px;
    color: var(--chrome-muted);
  }
  img {
    display: block;
    width: 100%;
    height: auto;
    border: 1px solid var(--chrome-line);
  }
  .first {
    grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
    align-items: center;
    padding: 52px 0 88px;
    border: 0;
  }
  h1 {
    font-size: clamp(40px, 5.2vw, 68px);
    line-height: 1.04;
    letter-spacing: -0.025em;
  }
  .first p {
    margin: 22px 0 30px;
    font-size: 19px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }
  .play {
    min-height: 430px;
    padding: 34px 34px 34px 20px;
    border: 1px solid var(--chrome-line);
    font-size: 19px;
  }
  .two {
    min-height: 0;
    padding-bottom: 44px;
  }
  .name {
    margin: 0 0 20px 118px;
    font-size: 25px;
    font-weight: 700;
  }
  .line {
    display: grid;
    grid-template-columns: 100px minmax(0, 1fr);
    gap: 18px;
    min-height: 30px;
    margin: 9px 0;
  }
  .line b {
    font-size: 15px;
    line-height: 30px;
    text-align: right;
  }
  .direction {
    font-style: italic;
    color: var(--muted);
  }
  .cursor {
    display: inline-block;
    width: 2px;
    height: 1.15em;
    background: var(--fg);
    vertical-align: -0.2em;
    animation: blink 1.06s steps(1) infinite;
  }
  @keyframes blink {
    50% {
      opacity: 0;
    }
  }
  .who {
    position: relative;
    display: inline-block;
    margin-left: 2px;
    padding: 4px 6px;
    background: var(--c);
    color: #fff;
    font: 600 12px/1 var(--sans);
    vertical-align: 0.35em;
  }
  .who::before {
    content: "";
    position: absolute;
    top: 0;
    left: -2px;
    width: 2px;
    height: 25px;
    background: var(--c);
  }
  .end {
    background: #e63e1e;
    color: #fff;
  }
  .end .wrap {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 40px;
    padding-top: 72px;
    padding-bottom: 72px;
  }
  .end h2 {
    flex: 1 1 420px;
    font-size: clamp(32px, 4.4vw, 56px);
    line-height: 1.05;
    letter-spacing: -0.02em;
  }
  .end .button {
    padding: 16px 28px;
    border-color: #111;
    background: #111;
    color: #fff;
    font-size: 18px;
  }
  .end .button:hover {
    background: #333;
  }
  .end .button:focus-visible {
    outline-color: #fff;
  }
  footer.wrap {
    display: flex;
    flex-wrap: wrap;
    gap: 26px;
    padding-top: 28px;
    padding-bottom: 48px;
    color: var(--chrome-muted);
  }
  @media (max-width: 860px) {
    .wrap {
      padding: 0 20px;
    }
    header {
      gap: 16px;
    }
    .quiet {
      display: none;
    }
    section,
    .first,
    .turned {
      grid-template-columns: minmax(0, 1fr);
      gap: 34px;
      padding: 56px 0;
    }
    .first {
      padding: 28px 0 60px;
    }
    .turned > div:first-child {
      order: 0;
    }
    .end h2 {
      flex-basis: 100%;
    }
    .play {
      min-height: 370px;
      padding: 22px 16px 22px 6px;
      font-size: 16px;
    }
    .two {
      min-height: 0;
    }
    .name {
      margin-left: 88px;
      font-size: 20px;
    }
    .line {
      grid-template-columns: 74px minmax(0, 1fr);
      gap: 14px;
    }
    .line b {
      font-size: 13px;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    :global(html) {
      scroll-behavior: auto;
    }
  }
</style>
