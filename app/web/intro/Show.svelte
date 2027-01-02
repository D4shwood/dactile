<script lang="ts">
  // The example play in five states of it, as Dactile has them: written, on
  // the corkboard, counted, shared, printed. It plays by itself, and its own
  // words fly from where they stand in one state to where they stand in the
  // next. A state chosen stays; so does everything where motion isn't wanted.
  import { onMount, tick } from "svelte";
  import cover from "../door/art/cover.webp";
  import "./show.css";

  type Name = "ADA" | "BARAN" | "CEM";
  const COLOR: Record<Name, string> = { ADA: "#4f6b00", BARAN: "#2f5bb0", CEM: "#a33f1b" };
  const PLAY: { name: string; when: string; lines: [Name, string][] }[] = [
    { name: "1. Değirmen", when: "Gece", lines: [["ADA", "Kapıyı kim açık bıraktı?"], ["BARAN", "Rüzgâr açtı, kar getirdi."]] },
    { name: "2. Köprü", when: "Aynı gece", lines: [["CEM", "Kimse yok mu? Bir ışık olsun yeter."], ["ADA", "Işık burada. Yolu ben de bilmiyorum."]] },
    {
      name: "3. Değirmen",
      when: "Sabaha karşı",
      lines: [["BARAN", "Bu sefer rüzgâr değil. Biri vurdu."], ["ADA", "Aç o zaman. Kar beklemez."], ["CEM", "Kapı zaten açıktı."]],
    },
    { name: "4. Meydan", when: "Sabah", lines: [["BARAN", "Gelen gitmiş, giden iz yok."], ["ADA", "İz var. Hepsi kâğıtta."]] },
  ];

  /// Every word of the play, in order: what it says, whose it is, its line.
  const WORDS: { text: string; who: Name; line: number; nth: number }[] = [];
  let count = 0;
  const SCENES = PLAY.map((s) => ({
    ...s,
    lines: s.lines.map(([who, said]) => {
      const line = count++;
      const words = said.split(" ").map((text, nth) => ({ at: WORDS.push({ text, who, line, nth }) - 1, text }));
      return { who, line, words };
    }),
  }));
  type Line = (typeof SCENES)[number]["lines"][number];
  const SHARES = (["ADA", "BARAN", "CEM"] as const).map((who) => {
    const lines = SCENES.flatMap((s) => s.lines).filter((l) => l.who === who);
    return { who, lines, part: Math.round((lines.reduce((n, l) => n + l.words.length, 0) / WORDS.length) * 100) };
  });

  const [WRITE, CARDS, SHARE, SHARED] = [0, 1, 2, 3];
  const STATES = [
    { name: "Yaz", ms: 7600, says: "Enter'a basınca sıra ötekine geçer; ad, hiza, sahne başı kendiliğinden gelir." },
    { name: "Diz", ms: 4600, says: "Her sahne bir kart. Yerini değiştir, metin arkasından gelsin." },
    { name: "Ölç", ms: 4200, says: "Kim çok konuşuyor, kimin rolü az kalmış, bir bakışta gör." },
    { name: "Paylaş", ms: 6200, says: "Bir bağlantı ver, aynı sayfada birlikte yazın." },
    { name: "Bas", ms: 5200, says: "Tek tuşla PDF. Prova için oyuncu kopyaları da hazır." },
  ];

  /// Where the cards hang, in hundredths of the board: first, and after the
  /// second and the third have changed places.
  const HUNG = [[0, 2], [53, 9], [2, 52], [54, 60]];
  const MOVED = [[0, 2], [2, 52], [53, 9], [54, 60]];

  let at = $state(0);
  let stopped = $state(false);
  /// How far through its time the state is, 0 to 1.
  let through = $state(0);
  let held = $state(-1);
  let moving = $state(false);
  let hung = $state(HUNG.map((p) => [...p]));
  let wires = $state<string[]>([]);

  let stage: HTMLElement;
  let flying: HTMLElement;
  const clamp = (x: number, a = 0, b = 1) => Math.max(a, Math.min(b, x));
  const ease = (k: number) => k * k * (3 - 2 * k);
  const panes = () => [...stage.querySelectorAll<HTMLElement>(".pane")];
  const cards = () => [...stage.querySelectorAll<HTMLElement>(".card")];

  let still = false;
  let seen = true;
  /// The run that is on: an older one that wakes finds itself over.
  let run = 0;

  /// That long while it is looked at; false once another run is on.
  const wait = async (ms: number, mine: number) => {
    let gone = 0;
    let last = performance.now();
    while (gone < ms) {
      await new Promise((r) => setTimeout(r, Math.min(40, ms - gone + 1)));
      if (mine !== run) return false;
      const now = performance.now();
      if (seen && !document.hidden) gone += Math.min(60, now - last);
      last = now;
    }
    return true;
  };

  // ------------------------------------------------- where the words stand
  let spots: [number, number, number][][] = [];
  function measure() {
    const o = stage.getBoundingClientRect();
    spots = panes().map((p) => {
      const m: [number, number, number][] = [];
      for (const e of p.querySelectorAll<HTMLElement>(".w")) {
        const r = e.getBoundingClientRect();
        const c = getComputedStyle(e);
        m[Number(e.dataset.at)] = [r.left - o.left, r.top - o.top + parseFloat(c.paddingTop), parseFloat(c.fontSize) / 40];
      }
      return m;
    });
  }

  /// The bars as large as the longest leaves room for.
  function fit() {
    const pane = panes()[SHARE];
    pane.style.setProperty("--bar", "10px");
    const wide = [...pane.querySelectorAll<HTMLElement>(".bar")].map((b) => b.lastElementChild!.getBoundingClientRect().right - b.getBoundingClientRect().left);
    pane.style.setProperty("--bar", `${Math.min(30, (10 * (pane.clientWidth - 50)) / Math.max(...wide))}px`);
  }

  /// The thread, from pin to pin.
  function thread() {
    const p = cards().map((c) => [c.offsetLeft + c.offsetWidth / 2, c.offsetTop]);
    wires = p.slice(1).map((b, i) => `M${p[i][0]} ${p[i][1]}Q${(p[i][0] + b[0]) / 2} ${Math.max(p[i][1], b[1]) + 26} ${b[0]} ${b[1]}`);
  }

  function hang(i: number, x: number, y: number) {
    const board = panes()[CARDS];
    const c = cards()[i];
    hung[i] = [(clamp(x, 0, board.clientWidth - c.offsetWidth) / board.clientWidth) * 100, (clamp(y, 0, board.clientHeight - c.offsetHeight) / board.clientHeight) * 100];
    void tick().then(thread);
  }

  function grab(e: PointerEvent, i: number) {
    stop();
    const c = e.currentTarget as HTMLElement;
    c.setPointerCapture(e.pointerId);
    held = i;
    moving = false;
    const [x, y] = [c.offsetLeft - e.clientX, c.offsetTop - e.clientY];
    const move = (m: PointerEvent) => hang(i, x + m.clientX, y + m.clientY);
    const done = () => {
      c.removeEventListener("pointermove", move);
      held = -1;
    };
    c.addEventListener("pointermove", move);
    c.addEventListener("pointerup", done, { once: true });
    c.addEventListener("pointercancel", done, { once: true });
  }

  function push(e: KeyboardEvent, i: number) {
    const by = { ArrowLeft: [-24, 0], ArrowRight: [24, 0], ArrowUp: [0, -24], ArrowDown: [0, 24] }[e.key];
    if (!by) return;
    e.preventDefault();
    stop();
    const c = e.currentTarget as HTMLElement;
    hang(i, c.offsetLeft + by[0], c.offsetTop + by[1]);
  }

  // ------------------------------------------------------ from one to next
  function show(i: number) {
    panes().forEach((p, n) => {
      p.style.opacity = n === i ? "1" : "0";
      p.classList.toggle("on", n === i);
      p.classList.toggle("settled", n === i);
      p.inert = n !== i;
    });
    flying.hidden = true;
  }

  const fly = (from: number, to: number, mine: number) =>
    new Promise<boolean>((done) => {
      whole();
      measure();
      flying.hidden = false;
      const all = panes();
      const began = performance.now();
      const high = stage.clientHeight;
      const frame = (now: number) => {
        if (mine !== run) return done(false);
        const q = clamp((now - began) / 1150);
        all.forEach((p, n) => {
          const o = n === from ? clamp(1 - q * 3) : n === to ? clamp(q * 3 - 2) : 0;
          p.style.opacity = String(o);
          p.classList.toggle("on", o > 0);
          p.classList.remove("settled");
        });
        WORDS.forEach((w, i) => {
          const a = spots[from][i];
          const b = spots[to][i];
          const e = flying.children[i] as HTMLElement;
          const z = ease(clamp(q * 1.45 - (w.line / 10 + w.nth * 0.02) * 0.45));
          // A word is a piece of a bar where they are counted.
          const bar = to === SHARE ? ease(clamp(z * 2 - 1)) : from === SHARE ? 1 - ease(clamp(z * 2)) : 0;
          const x = a[0] + (b[0] - a[0]) * z;
          const y = a[1] + (b[1] - a[1]) * z - Math.sin(z * Math.PI) * high * 0.03;
          e.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px) scale(${(a[2] + (b[2] - a[2]) * z).toFixed(4)})`;
          (e.firstElementChild as HTMLElement).style.opacity = String(bar);
          e.style.color = bar > 0.98 ? "transparent" : "";
        });
        if (q < 1) return requestAnimationFrame(frame);
        show(to);
        done(true);
      };
      requestAnimationFrame(frame);
    });

  // ------------------------------------------------- what goes on in each
  /// What was still being written is there whole, and nobody is writing.
  function whole() {
    for (const e of stage.querySelectorAll<HTMLElement>(".written .w")) {
      e.textContent = WORDS[Number(e.dataset.at)].text;
      e.style.display = "";
    }
    for (const e of stage.querySelectorAll(".cursor")) e.remove();
    for (const e of stage.querySelectorAll<HTMLElement>(".said > b")) e.style.visibility = "";
  }

  const wordsOf = (pane: number, line: number, from: number) => [...panes()[pane].querySelectorAll<HTMLElement>(`[data-line="${line}"] .w`)].slice(from);
  const hide = (pane: number, line: number, from: number) => wordsOf(pane, line, from).forEach((e) => (e.style.display = "none"));

  async function write(pane: number, line: number, from: number, mine: number, ms: number, who = "", color = "#e63e1e") {
    const words = wordsOf(pane, line, from);
    const cursor = document.createElement("i");
    cursor.className = "cursor";
    cursor.style.setProperty("--c", color);
    if (who) cursor.dataset.who = who;
    words[0].before(cursor);
    for (const e of words) {
      e.style.display = "";
      e.textContent = "";
      e.after(cursor);
      for (const c of WORDS[Number(e.dataset.at)].text) {
        e.textContent += c;
        if (!(await wait(ms * (0.6 + Math.random() * 0.8), mine))) return null;
      }
      if (!(await wait(ms * 0.7, mine))) return null;
    }
    return cursor;
  }

  async function act(i: number, mine: number) {
    if (still) return;
    if (i === WRITE) {
      const [one, next] = [7, 8];
      hide(WRITE, one, 0);
      hide(WRITE, next, 0);
      const name = panes()[WRITE].querySelector<HTMLElement>(`[data-line="${next}"] b`)!;
      name.style.visibility = "hidden";
      if (!(await wait(350, mine))) return;
      const cursor = await write(WRITE, one, 0, mine, 62);
      if (!cursor || !(await wait(420, mine))) return;
      cursor.remove();
      name.style.visibility = "";
      await write(WRITE, next, 0, mine, 62);
    } else if (i === CARDS) {
      if (!(await wait(900, mine))) return;
      moving = true;
      hung = MOVED.map((p) => [...p]);
      const began = performance.now();
      const follow = () => {
        if (mine !== run) return;
        thread();
        if (performance.now() - began < 1000) requestAnimationFrame(follow);
      };
      requestAnimationFrame(follow);
      if (await wait(1000, mine)) moving = false;
    } else if (i === SHARED) {
      hide(SHARED, 3, 2);
      hide(SHARED, 7, 1);
      await Promise.all([write(SHARED, 3, 2, mine, 95, "Ece", "#2f5bb0"), wait(600, mine).then((on) => (on ? write(SHARED, 7, 1, mine, 120, "Deniz", "#8a3d9a") : null))]);
    }
  }

  async function go(to: number) {
    const mine = ++run;
    whole();
    moving = false;
    if (to === CARDS && !stopped) hung = HUNG.map((p) => [...p]);
    const from = at;
    at = to;
    through = stopped ? 1 : 0;
    await tick();
    if (mine !== run) return;
    thread();
    if (from !== to && !still) {
      show(from);
      if (!(await fly(from, to, mine))) return;
    } else show(to);
    void act(to, mine);
    while (!stopped) {
      if (through >= 1) return void go((to + 1) % STATES.length);
      if (!(await wait(50, mine))) return;
      through = Math.min(1, through + 50 / STATES[to].ms);
    }
  }

  function stop() {
    if (stopped) return;
    stopped = true;
    run++;
    moving = false;
    whole();
    show(at);
    through = 1;
  }
  function choose(i: number) {
    stop();
    void go(i);
  }
  function play() {
    stopped = false;
    void go((at + 1) % STATES.length);
  }

  onMount(() => {
    still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    stopped = still;
    const watch = new IntersectionObserver(([e]) => (seen = e.isIntersecting), { threshold: 0.25 });
    watch.observe(stage);
    let soon: ReturnType<typeof setTimeout> | undefined;
    let wide = 0;
    const begin = () => {
      fit();
      void go(at);
    };
    // A phone's bar comes and goes as it is scrolled: only the width counts.
    const sized = new ResizeObserver(() => {
      if (stage.clientWidth === wide) return;
      const first = !wide;
      wide = stage.clientWidth;
      if (first) return;
      clearTimeout(soon);
      soon = setTimeout(begin, 120);
    });
    sized.observe(stage);
    show(0);
    void document.fonts.load('400 20px "Dactile Literata"').then(begin, begin);
    return () => {
      run++;
      stopped = true;
      clearTimeout(soon);
      watch.disconnect();
      sized.disconnect();
    };
  });
</script>

{#snippet words(l: Line)}{#each l.words as w (w.at)}<span class="w" data-at={w.at}>{w.text}</span>{" "}{/each}{/snippet}

{#snippet sheet()}
  {#each SCENES as s (s.name)}
    <p class="scene">{s.name}. <em>{s.when}</em></p>
    {#each s.lines as l (l.line)}
      <div class="said" data-line={l.line} style:--c={COLOR[l.who]}><b>{l.who}</b><p>{@render words(l)}</p></div>
    {/each}
  {/each}
{/snippet}

<div class="show" role="group" aria-label="Aynı oyunun Dactile'daki halleri">
  <div class="stage" bind:this={stage}>
    <div class="pane written">{@render sheet()}</div>
    <div class="pane board">
      <svg aria-hidden="true">{#each wires as d, i (i)}<path {d} />{/each}</svg>
      {#each SCENES as s, i (s.name)}
        <div
          class={["card", { moving, held: held === i }]}
          role="button"
          tabindex="0"
          aria-label="{s.name}, ok tuşlarıyla taşınır"
          style:left="min({hung[i][0]}%, 100% - var(--wide))"
          style:top="{hung[i][1]}%"
          onpointerdown={(e) => grab(e, i)}
          onkeydown={(e) => push(e, i)}
        >
          <h3>{s.name}</h3>
          {#each s.lines as l (l.line)}<p>{@render words(l)}</p>{/each}
        </div>
      {/each}
    </div>
    <div class="pane shares">
      {#each SHARES as s (s.who)}
        <div class="share" style:--c={COLOR[s.who]}>
          <b>{s.who}</b><span>%{s.part}</span>
          <div class="bar">{#each s.lines as l (l.line)}{#each l.words as w (w.at)}<span class="w" data-at={w.at}>{w.text}</span>{/each}{/each}</div>
        </div>
      {/each}
    </div>
    <div class="pane written">{@render sheet()}</div>
    <div class="pane printed">
      <div class="leaf"><img src={cover} alt="" /><h3>Kar Masalı</h3><p>Oyun, tek perde</p></div>
      <div class="leaf">
        <div class="text">
          {#each SCENES as s (s.name)}
            <h4>{s.name}</h4>
            {#each s.lines as l (l.line)}<p><b>{l.who}</b>{@render words(l)}</p>{/each}
          {/each}
        </div>
      </div>
    </div>
    <div class="flying" aria-hidden="true" bind:this={flying} hidden>
      {#each WORDS as w, i (i)}<span style:--c={COLOR[w.who]}><i></i>{w.text}</span>{/each}
    </div>
  </div>
  <div class="states">
    {#each STATES as s, i (s.name)}
      <button type="button" aria-pressed={at === i} onclick={() => choose(i)}>{s.name}<i style:scale="{at === i ? through : 0} 1"></i></button>
    {/each}
    <button type="button" class="stop" onclick={() => (stopped ? play() : stop())}>{stopped ? "Oynat" : "Durdur"}</button>
  </div>
  <p class="says">{STATES[at].says}</p>
</div>
