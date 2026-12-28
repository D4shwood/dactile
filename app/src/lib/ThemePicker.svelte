<script lang="ts">
  // The new look's themes: one for the day, one for the night, each shown as
  // a piece of a real page. Pointing at one tries it on the whole app; it is
  // kept when it is pressed. One's own starts from the theme that is on, with
  // three choices, and is kept only when told to. How dark a colour is, is
  // color.ts's to say, so nothing made here is hard to read.
  import { onDestroy } from "svelte";
  import type { Look } from "./api";
  import { DEEPEST, MOST_WARMTH, PLAIN, PRESETS, depthIn, fit, hex, inked, parseSeed, seedText, type Mode, type Seed } from "./color";
  import { lookSeed, tryOn } from "./look";

  let { tr, look, set }: { tr: boolean; look: Look; set: <K extends keyof Look>(key: K, value: Look[K]) => void } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  type Theme = { id: string; name: string; seed: Seed; own: boolean };

  const slot = (mode: Mode) => (mode === "light" ? ("day_theme" as const) : ("night_theme" as const));
  const toneOf = (mode: Mode) => (mode === "light" ? ("day" as const) : ("night" as const));

  /// Hue, warmth and name of a ground; the first has no colour.
  const GROUNDS: [number, number, string, string][] = [
    [0, 0, "gri", "grey"],
    [80, 0.03, "krem", "cream"],
    [45, 0.035, "şeftali", "peach"],
    [5, 0.03, "pembe", "pink"],
    [300, 0.03, "mor", "purple"],
    [245, 0.03, "mavi", "blue"],
    [195, 0.03, "deniz", "teal"],
    [140, 0.03, "yeşil", "green"],
  ];
  const MARKS: [number, string, string][] = [
    [100, "sarı", "yellow"],
    [65, "turuncu", "orange"],
    [28, "kırmızı", "red"],
    [350, "pembe", "pink"],
    [305, "mor", "purple"],
    [250, "mavi", "blue"],
    [195, "deniz", "teal"],
    [145, "yeşil", "green"],
  ];

  /// One's own theme by its colours: "Mavi, sarı işaretli".
  function called(s: Seed): string {
    const near = <T extends readonly [number, ...unknown[]]>(list: T[], h: number) =>
      list.reduce((a, b) => (Math.abs(((b[0] - h + 540) % 360) - 180) < Math.abs(((a[0] - h + 540) % 360) - 180) ? b : a));
    const g = s.warmth <= 0.004 ? GROUNDS[0] : near(GROUNDS.slice(1), s.base);
    const m = near(MARKS, s.accent);
    const name = l(`${g[2]}, ${m[1]} işaretli`, `${g[3]}, ${m[2]} mark`);
    return name[0].toLocaleUpperCase(tr ? "tr" : "en") + name.slice(1);
  }

  const own = $derived.by((): Theme[] => {
    const kept = [...new Set([...(look.saved_surprises ?? []), look.day_theme, look.night_theme])];
    const seeds = kept.flatMap((id) => {
      const seed = parseSeed(id);
      return seed ? [{ id, seed }] : [];
    });
    return seeds.map(({ id, seed }) => ({ id, seed, own: true, name: called(seed) }));
  });
  const sides = $derived(
    (["light", "dark"] as const).map((mode) => ({
      mode,
      name: mode === "light" ? l("Gündüz", "Day") : l("Gece", "Night"),
      themes: [
        { id: "", name: l("Düz", "Plain"), seed: PLAIN[toneOf(mode)], own: false },
        // "Gece" is all but the plain night: only for whom wears it.
        ...PRESETS.filter(([id, , , s]) => s.mode === mode && (id !== "night" || look.night_theme === id)).map(([id, t, e, seed]) => ({ id, name: id.startsWith("contrast") ? l("Yüksek kontrast", "High contrast") : l(t, e), seed, own: false })),
        ...own.filter((t) => t.seed.mode === mode),
      ],
    })),
  );
  /// The side the device is on; the settings only say "auto".
  let now = $state<Mode>("light");
  $effect(() => {
    const dark = matchMedia("(prefers-color-scheme: dark)");
    const read = () => (now = dark.matches ? "dark" : "light");
    read();
    dark.addEventListener("change", read);
    return () => dark.removeEventListener("change", read);
  });
  const TONES: [Look["tone"], string, string][] = [
    ["auto", "Cihaza uy", "Follow the device"],
    ["day", "Hep gündüz", "Always day"],
    ["night", "Hep gece", "Always night"],
  ];

  // --------------------------------------------------------- trying, wearing

  /// Shown on the app without being chosen.
  let trying: Seed | null = null;
  function wear(seed: Seed | null) {
    if (!seed && !trying) return;
    trying = seed;
    tryOn(seed);
  }
  onDestroy(() => wear(null));
  /// Only a hand on the mouse tries a theme: one that comes under a still
  /// pointer, by scrolling or on leaving the maker, doesn't.
  function pointed(e: PointerEvent, seed: Seed) {
    if (e.pointerType === "mouse" && trying !== seed && (e.movementX || e.movementY)) wear(seed);
  }

  function pick(mode: Mode, id: string) {
    set(slot(mode), id);
    // Following the device, a theme for the night waits for the night.
    if (look.tone !== "auto" && look.tone !== toneOf(mode)) set("tone", toneOf(mode));
    if (trying) tryOn(trying);
  }

  /// The theme asked about before it is thrown away.
  let asked = $state("");
  function forget(id: string) {
    if (asked !== id) {
      asked = id;
      return;
    }
    asked = "";
    set("saved_surprises", (look.saved_surprises ?? []).filter((x) => x !== id));
    for (const key of ["day_theme", "night_theme"] as const) if (look[key] === id) set(key, "");
  }

  // ------------------------------------------------------------ one's own

  /// The theme being made, and the one it takes the place of.
  let draft = $state<Seed | null>(null);
  let instead = "";
  function make(from: Seed, id = "") {
    instead = id;
    draft = { ...from };
    wear(draft);
  }
  function change(part: Partial<Seed>) {
    const s = { ...draft!, ...part };
    draft = { ...s, depth: depthIn(s.mode, s.depth) };
    wear(draft);
  }
  function leave() {
    draft = null;
    wear(null);
  }
  function keep() {
    const seed = draft!;
    const id = seedText(seed);
    const kept = (look.saved_surprises ?? []).filter((x) => x !== id && x !== instead);
    set("saved_surprises", [...kept, id].slice(-24));
    for (const key of ["day_theme", "night_theme"] as const) if (instead && look[key] === instead) set(key, "");
    draft = null;
    wear(null);
    pick(seed.mode, id);
  }

  const ground = $derived(draft && GROUNDS.find(([h, w]) => (w ? h === draft!.base && draft!.warmth > 0.004 : draft!.warmth <= 0.004)));
  const mark = $derived(draft && MARKS.find(([h]) => h === draft!.accent));
  const FINE = $derived(
    draft
      ? ([
          ["base", l("Zeminin tonu", "The ground's hue"), 0, 359, 1],
          ["warmth", l("Zemin ne kadar renkli", "How tinted the ground is"), 0, MOST_WARMTH, 0.002],
          ["depth", draft.mode === "dark" ? l("Siyahtan griye", "From black to grey") : l("Beyazdan koyuya", "From white to deeper"), draft.mode === "dark" ? DEEPEST : 0, 0.1, 0.005],
          ["accent", l("İşaretin tonu", "The mark's hue"), 0, 359, 1],
          ["vivid", l("İşaret ne kadar canlı", "How vivid the mark is"), 0.04, 0.2, 0.005],
        ] as const)
      : [],
  );
</script>

{#snippet page(seed: Seed)}
  {const c = $derived(inked(seed))}
  {const who = $derived((i: number) => (look.character_colors === false ? c["--fg"] : c[`--who-${i}`]))}
  <span class="page" aria-hidden="true" style:background={c["--page"]} style:color={c["--fg"]} style:border-color={c["--chrome-line"]}>
    <b>{l("1. Sahne", "Scene 1")}</b>
    <em style:color={c["--muted"]}>{l("Kar yağıyor.", "It is snowing.")}</em>
    <span class="says"><b style:color={who(0)}>Ada</b><span>{l("Kim geldi?", "Who is it?")}</span></span>
    <span class="says"><b style:color={who(1)}>Baran</b><span><mark style:background={c["--marker"]}>{l("Kar geldi.", "The snow.")}</mark></span></span>
  </span>
{/snippet}

{#if draft}
  <section class="make" aria-label={l("Kendi teman", "Your own theme")}>
    <h3>{l("Kendi teman", "Your own theme")}</h3>
    {@render page(draft)}
    <div class="ui-seg" role="radiogroup" aria-label={l("Açık ya da koyu", "Light or dark")}>
      {#each [["light", l("Açık", "Light")], ["dark", l("Koyu", "Dark")]] as [m, name] (m)}
        <button type="button" class={{ on: draft.mode === m }} role="radio" aria-checked={draft.mode === m} onclick={() => change({ mode: m as Mode })}>{name}</button>
      {/each}
    </div>
    <div class="choice" role="radiogroup" aria-label={l("Zemin", "Ground")}>
      <span>{l("Zemin", "Ground")}{ground ? `: ${l(ground[2], ground[3])}` : ""}</span>
      <div class="swatches">
        {#each GROUNDS as g (g[2])}
          <button
            type="button"
            role="radio"
            aria-checked={ground === g}
            aria-label={l(g[2], g[3])}
            title={l(g[2], g[3])}
            style:background={hex(fit(draft.mode === "dark" ? 0.36 : 0.9, g[1] * 1.6, g[0]))}
            onclick={() => change({ base: g[0], warmth: g[1] })}
          ></button>
        {/each}
      </div>
    </div>
    <div class="choice" role="radiogroup" aria-label={l("Bulunduğun yerin işareti", "The mark for where you are")}>
      <span>{l("Bulunduğun yerin işareti", "The mark for where you are")}{mark ? `: ${l(mark[1], mark[2])}` : ""}</span>
      <div class="swatches">
        {#each MARKS as m (m[1])}
          <button
            type="button"
            role="radio"
            aria-checked={mark === m}
            aria-label={l(m[1], m[2])}
            title={l(m[1], m[2])}
            style:background={hex(fit(draft.mode === "dark" ? 0.85 : 0.8, 0.15, m[0]))}
            onclick={() => change({ accent: m[0], vivid: Math.max(0.12, draft!.vivid) })}
          ></button>
        {/each}
      </div>
    </div>
    <details>
      <summary>{l("İnce ayar", "Fine settings")}</summary>
      {#each FINE as [key, name, min, max, step] (key)}
        <label class="slider">
          <span>{name}</span>
          <input type="range" {min} {max} {step} value={draft[key]} oninput={(e) => change({ [key]: Number(e.currentTarget.value) })} />
        </label>
      {/each}
      <label class="ui-tick">
        <input type="checkbox" checked={draft.contrast === "high"} onchange={(e) => change({ contrast: e.currentTarget.checked ? "high" : "normal" })} />
        {l("Yüksek kontrast", "High contrast")}
      </label>
    </details>
    <div class="acts">
      <button type="button" class="ui-btn primary" onclick={keep}>{l("Bu temayı kullan", "Use this theme")}</button>
      <button type="button" class="ui-btn" onclick={leave}>{l("Vazgeç", "Cancel")}</button>
    </div>
  </section>
{:else}
  <section class="themes" aria-label={l("Tema", "Theme")}>
    <div class="ui-seg" role="radiogroup" aria-label={l("Gündüz ve gece", "Day and night")}>
      {#each TONES as [tone, t, e] (tone)}
        <button type="button" class={{ on: look.tone === tone }} role="radio" aria-checked={look.tone === tone} onclick={() => set("tone", tone)}>{l(t, e)}</button>
      {/each}
    </div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div onpointerleave={() => wear(null)} onfocusout={(e) => !e.currentTarget.contains(e.relatedTarget as Node | null) && wear(null)}>
      {#each sides as { mode, name, themes } (mode)}
        <h3>
          {name}
          {#if look.tone === "auto"}
            <small>{now === mode ? l("şu an bu", "on now") : mode === "dark" ? l("cihaz koyuya geçince", "when the device goes dark") : l("cihaz açığa geçince", "when the device goes light")}</small>
          {/if}
        </h3>
        <div class="cards" role="radiogroup" aria-label={l(`${name} teması`, `${name} theme`)}>
          {#each themes as t (t.id)}
            {const on = $derived(look.tone !== "own" && look[slot(mode)] === t.id)}
            <div class="card">
              <button
                type="button"
                class={["wear", { on }]}
                role="radio"
                aria-checked={on}
                aria-label={t.name}
                onpointermove={(e) => pointed(e, t.seed)}
                onfocus={(e) => e.currentTarget.matches(":focus-visible") && wear(t.seed)}
                onclick={() => pick(mode, t.id)}
              >
                {@render page(t.seed)}
                <span class="label">{t.name}</span>
              </button>
              {#if t.own}
                <span class="own">
                  <button type="button" onclick={() => make(t.seed, t.id)}>{l("Değiştir", "Change")}</button>
                  <button type="button" onclick={() => forget(t.id)} onblur={() => (asked = "")}>{asked === t.id ? l("Silinsin mi?", "Delete it?") : l("Sil", "Delete")}</button>
                </span>
              {/if}
            </div>
          {/each}
        </div>
      {/each}
    </div>
    <button type="button" class="ui-btn" onclick={() => make(lookSeed(look))}>{l("Kendi temanı yap", "Make your own")}</button>
  </section>
{/if}

<style>
  .themes,
  .make {
    display: grid;
    gap: 14px;
    min-width: 0;
  }
  h3 {
    margin: 0 0 8px;
    font: 700 15px var(--sans);
  }
  h3 small {
    margin-left: 6px;
    color: var(--chrome-muted);
    font: 13px var(--sans);
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
    gap: 14px 12px;
    margin-bottom: 18px;
  }
  .card {
    min-width: 0;
  }
  .wear {
    display: block;
    width: 100%;
    padding: 0;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .page {
    display: grid;
    gap: 3px;
    padding: 10px;
    overflow: hidden;
    font: 12px/1.4 var(--page-font);
    border: 1px solid;
  }
  .wear.on .page {
    outline: 2px solid var(--chrome-fg);
  }
  .says {
    display: grid;
    grid-template-columns: 3.4em minmax(0, 1fr);
  }
  mark {
    color: inherit;
  }
  .label {
    display: inline-block;
    padding: 5px 0 3px;
    font-size: 13px;
  }
  .wear.on .label {
    font-weight: 700;
    box-shadow: inset 0 -4px var(--mark);
  }
  .own {
    display: flex;
    gap: 12px;
  }
  .own button {
    padding: 2px 0;
    color: var(--chrome-muted);
    font-size: 13px;
    text-decoration: underline;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .own button:hover {
    color: var(--chrome-fg);
  }
  .make .page {
    padding: 16px;
    font-size: 15px;
  }
  .make h3 {
    margin: 0;
  }
  .choice {
    display: grid;
    gap: 6px;
    font-size: 13px;
  }
  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .swatches button {
    width: 32px;
    height: 32px;
    padding: 0;
    border: 1px solid var(--chrome-line);
    cursor: pointer;
  }
  .swatches [aria-checked="true"] {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  summary {
    font-size: 13px;
    cursor: pointer;
  }
  .slider {
    display: grid;
    gap: 2px;
    margin-top: 10px;
    font-size: 13px;
  }
  .slider input {
    width: 100%;
    accent-color: var(--accent-ink);
  }
  details .ui-tick {
    margin-top: 10px;
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
