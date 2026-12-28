<script lang="ts">
  // The new look's characters: who is on in which scene, every scene as
  // wide as it is long. A full bar speaks, a thin one is on without a word;
  // where each comes on first is marked. A name pressed opens their page: the
  // others go, their line glides to the top, and the page unfolds under it.
  import { tick, type Snippet } from "svelte";
  import type { RoleRow, Roles, SceneRow } from "./api";
  import { sayTime } from "./scenes";

  let {
    tr,
    r,
    whoOf,
    readOnly,
    go,
    memorize,
    actor,
    ready,
    sheet,
    rest,
  }: {
    tr: boolean;
    r: Roles;
    /// Each role's colour, by alias.
    whoOf: Map<string, string>;
    readOnly: boolean;
    go: (at: number) => void;
    memorize: (alias: string) => void;
    actor: (alias: string, actor: string) => void;
    /// Reads a character's page, to be there when it opens; false if none.
    ready: (alias: string) => Promise<boolean>;
    sheet: Snippet;
    /// What stands under the chart while no page is open.
    rest: Snippet;
  } = $props();

  /// Whose page is open.
  let open = $state<string | null>(null);
  let root: HTMLElement;
  let frame: HTMLElement;
  let page = $state<HTMLElement>();
  let foot = $state<HTMLElement>();
  let moving = false;
  /// Where the chart was scrolled to, to come back to.
  let was = 0;
  const EASE = "cubic-bezier(0.22, 0.8, 0.24, 1)";

  const cells = (alias: string) => [...root.querySelectorAll<HTMLElement>(`[data-alias="${CSS.escape(alias)}"] > *`)];
  const topOf = (alias: string) => cells(alias)[0]?.getBoundingClientRect().top ?? 0;
  const still = () => document.documentElement.dataset.animations === "off" || matchMedia("(prefers-reduced-motion: reduce)").matches;
  const fade = (els: Element[], to: "in" | "out", delay = 0) =>
    els.map((e) => e.animate({ opacity: to === "in" ? [0, 1] : [1, 0] }, { duration: to === "in" ? 260 : 150, delay, fill: "both", easing: "ease-out" }));
  /// The line taken from where it stood to where it stands now.
  const glide = (alias: string, from: number) => {
    const by = from - topOf(alias);
    // From below the chart, which would cut it off.
    frame.style.overflow = "visible";
    const all = cells(alias).map((e) => e.animate({ transform: [`translateY(${by}px)`, "none"] }, { duration: 420, easing: EASE }));
    void done(all).then(() => (frame.style.overflow = ""));
  };
  /// The page's pieces come up one after another.
  const unfold = () =>
    [...(page?.querySelectorAll("[data-part]") ?? [])].map((e, i) =>
      e.animate(
        { opacity: [0, 1], transform: ["translateY(16px)", "none"] },
        { duration: 340, delay: 140 + i * 45, fill: "backwards", easing: EASE },
      ),
    );
  /// The other lines, the nearest first.
  const others = (alias: string, to: "in" | "out") => {
    const at = r.roles.findIndex((x) => x.alias === alias);
    return r.roles.flatMap((x, i) => (x.alias === alias ? [] : fade(cells(x.alias), to, Math.min(Math.abs(i - at) * 25, 150))));
  };
  const done = (all: Animation[]) => Promise.all(all.map((a) => a.finished.catch(() => {})));

  export async function show(alias: string | null) {
    if (moving || alias === open) return;
    moving = true;
    try {
      const scroller = root.closest<HTMLElement>("[data-scrolls]");
      const quiet = still();
      const old = open;
      if (alias !== null) {
        const read = ready(alias);
        if (old === null) {
          was = scroller?.scrollTop ?? 0;
          if (!quiet) await done([...others(alias, "out"), ...(foot ? fade([foot], "out") : [])]);
        } else if (!quiet) await done(fade([...cells(old), ...(page ? [page] : [])], "out"));
        if (!(await read)) {
          for (const a of root.getAnimations({ subtree: true })) a.cancel();
          return;
        }
        const from = topOf(alias);
        open = alias;
        await tick();
        page?.getAnimations().forEach((a) => a.cancel());
        if (scroller) scroller.scrollTop = 0;
        if (!quiet) {
          if (old === null) glide(alias, from);
          else fade(cells(alias), "in");
          unfold();
        }
        root.querySelector<HTMLElement>("button.back")?.focus({ preventScroll: true });
      } else if (old !== null) {
        if (!quiet && page) await done(fade([page], "out"));
        const from = topOf(old);
        open = null;
        await tick();
        if (scroller) scroller.scrollTop = was;
        if (!quiet) {
          glide(old, from);
          others(old, "in");
          if (foot) fade([foot], "in", 120);
        }
        root.querySelector<HTMLElement>(`[data-alias="${CSS.escape(old)}"] .name button`)?.focus({ preventScroll: true });
      }
    } finally {
      moving = false;
    }
  }
  /// Out of a page, if one is open.
  export function back(): boolean {
    if (open === null) return false;
    void show(null);
    return true;
  }
  // Renamed or gone while their page is open: the one now in their place, or
  // the chart.
  let place = 0;
  $effect(() => {
    const at = r.roles.findIndex((x) => x.alias === open);
    if (open === null) return;
    if (at >= 0) place = at;
    else open = r.roles[place]?.alias ?? null;
  });

  const l = (t: string, e: string) => (tr ? t : e);
  const said = (s: SceneRow) => s.name + (s.place ? `. ${s.place}` : "");
  /// Its number in its act, whose name stands over it: "II-3" is 3.
  const number = (s: SceneRow) => (acts.length ? s.name.replace(/^[IVXLC]+-/, "") : s.name);
  const first = $derived(r.roles.map((_, j) => r.scenes.findIndex((s) => s.here[j])));
  /// The acts over their scenes, when there is more than one.
  const acts = $derived.by(() => {
    const out: { name: string; n: number }[] = [];
    for (const s of r.scenes) {
      if (s.act || !out.length) out.push({ name: s.act ?? "", n: 0 });
      out[out.length - 1].n++;
    }
    return out.length > 1 ? out : [];
  });
  // A prologue has a name for a number: room for it, however short it is.
  const cols = $derived(r.scenes.map((s) => `minmax(${/^\d/.test(number(s)) ? 26 : 84}px, ${Math.max(s.secs, 1)}fr)`).join(" "));
  const tells = (role: RoleRow, s: SceneRow, j: number, i: number) =>
    `${role.name}, ${said(s)}: ` + (s.here[j] === 2 ? l("konuşur", "speaks") : l("sahnede, konuşmaz", "on stage, silent")) + (first[j] === i ? l(", ilk kez", ", for the first time") : "");
</script>

<div class="whole" bind:this={root}>
<div class="scroll" bind:this={frame}>
  <div class="chart" role="table" aria-label={l("Kim hangi sahnede", "Who is in which scene")} style:--cols={cols}>
    {#if acts.length}
      <div class="line acts" role="presentation">
        <div class="name"></div>
        {#each acts as a, i (i)}<div class="act" title={a.name} style:grid-column="span {a.n}">{a.name}</div>{/each}
        <div></div>
      </div>
    {/if}
    <div class="line" role="row">
      <div class="name head" role="columnheader">
        {#if open !== null}
          <button type="button" class="back" onclick={() => show(null)}>{l("Bütün karakterler", "All characters")}</button>
        {:else}
          <span class="unseen">{l("Karakter", "Character")}</span>
        {/if}
      </div>
      {#each r.scenes as s, i (i)}
        <div class="scene" role="columnheader">
          <button title={`${said(s)}, ${sayTime(s.secs, tr)}`} onclick={() => go(s.at)}>
            <b>{number(s)}<span>{s.place ? `. ${s.place}` : ""}</span></b>
            <small>{sayTime(s.secs, tr)}</small>
          </button>
        </div>
      {/each}
      <div class="sum" role="columnheader"><span class="unseen">{l("Toplam", "Total")}</span></div>
    </div>
    {#each r.roles as role, j (role.alias)}
      {#if open === null || open === role.alias}
      <div class="line" role="row" data-alias={role.alias} style:--who={whoOf.get(role.alias)}>
        <div class="name" role="rowheader">
          <button type="button" title={role.name} aria-expanded={open === role.alias} onclick={() => show(open === null ? role.alias : null)}><b>{role.name}</b></button>
          <input
            list="dactile-actors"
            value={role.actor ?? ""}
            placeholder={l("oyuncu yaz", "add an actor")}
            aria-label={l(`${role.name}: oyuncusu`, `${role.name}: played by`)}
            disabled={readOnly}
            onchange={(e) => actor(role.alias, e.currentTarget.value)}
            onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          />
        </div>
        {#each r.scenes as s, i (i)}
          <div class="cell" role="cell">
            {#if s.here[j]}
              <i class={{ silent: s.here[j] === 1 }} title={tells(role, s, j, i)}>
                {#if s.here[j] === 1}
                  <span class={{ again: first[j] !== i }} aria-hidden="true"><em>{first[j] === i ? l("ilk kez, ", "first, ") : l("sahnede, ", "on stage, ")}</em>{l("susuyor", "silent")}</span>
                {:else if first[j] === i}<span>{l("ilk kez", "first")}</span>{/if}
                <span class="unseen">{tells(role, s, j, i)}</span>
              </i>
            {/if}
          </div>
        {/each}
        <div class="sum" role="cell" title={l(`${role.words} kelime, ${role.scenes} sahne`, `${role.words} words, ${role.scenes} scenes`)}>
          <b>{role.lines} {l("replik", role.lines === 1 ? "line" : "lines")}</b>
          <small>{role.time}, {tr ? `%${role.share}` : `${role.share}%`}</small>
          <button onclick={() => memorize(role.alias)}>{l("Ezberle", "Memorize")}</button>
        </div>
      </div>
      {/if}
    {/each}
  </div>
</div>
{#if open !== null}
  <div class="page" bind:this={page}>{@render sheet()}</div>
{:else}
  <div bind:this={foot}>{@render rest()}</div>
{/if}
</div>

<style>
  .name.head {
    justify-content: flex-end;
    padding: 0 8px 8px 0;
  }
  .name .back {
    color: var(--chrome-muted);
    font-size: 14px;
  }
  .name .back:hover {
    color: var(--chrome-fg);
  }
  .name button {
    min-width: 0;
    padding: 0;
    color: inherit;
    font: inherit;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .name button:hover b {
    text-decoration: underline;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
    text-underline-offset: 4px;
  }
  .name button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .scroll {
    overflow-x: auto;
  }
  .chart {
    display: grid;
    grid-template-columns: 170px var(--cols) 116px;
  }
  .line {
    display: contents;
  }
  .line > * {
    min-width: 0;
    border-bottom: 1px solid var(--chrome-line);
  }
  /* The names stay while a long play goes by under them. */
  .name {
    position: sticky;
    left: 0;
    z-index: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 12px 14px 12px 0;
    background: var(--page);
  }
  .name b {
    display: block;
    overflow: hidden;
    font-size: 17px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name input {
    width: 100%;
    min-height: 0;
    padding: 2px 0;
    color: var(--chrome-fg);
    font: 14px var(--sans);
    text-overflow: ellipsis;
    background: none;
    border: 0;
    border-radius: 0;
  }
  .name input::placeholder {
    color: var(--chrome-muted);
    opacity: 1;
  }
  .name input:focus {
    outline: none;
    box-shadow: 0 2px 0 var(--mark);
  }
  .act {
    padding: 0 8px 8px 0;
    overflow: hidden;
    color: var(--chrome-muted);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-bottom: 0;
  }
  .acts > * {
    border-bottom: 0;
  }
  .scene {
    align-self: end;
    height: 100%;
    container-type: inline-size;
  }
  .scene button {
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    width: 100%;
    height: 100%;
    min-height: 48px;
    padding: 0 8px 8px 0;
    color: inherit;
    font: 15px/1.35 var(--sans);
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .scene b {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .scene button:hover b {
    text-decoration: underline;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
    text-underline-offset: 4px;
  }
  small {
    color: var(--chrome-muted);
    font-size: 13px;
    white-space: nowrap;
  }
  .cell {
    display: flex;
    align-items: center;
    padding-right: 2px;
    container-type: inline-size;
  }
  i {
    position: relative;
    display: flex;
    align-items: center;
    width: 100%;
    height: 34px;
    padding-left: 9px;
    color: var(--page);
    font: 13px/1 var(--sans);
    white-space: nowrap;
    background: var(--chrome-muted);
  }
  :global(:root[data-who="on"]) i {
    background: var(--who, var(--chrome-muted));
  }
  .silent {
    height: 4px;
    padding-left: 0;
  }
  .silent span:first-child {
    position: absolute;
    bottom: 9px;
    color: var(--chrome-fg);
  }
  .sum {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: flex-end;
    padding: 10px 0 10px 12px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .sum b {
    font-weight: 400;
    white-space: nowrap;
  }
  .sum button {
    padding: 0;
    color: var(--chrome-muted);
    font: 13px var(--sans);
    text-decoration: underline;
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .sum button:hover {
    color: var(--chrome-fg);
  }
  button:focus-visible {
    outline: 2px solid var(--mark);
    outline-offset: -2px;
  }
  .unseen {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .silent em {
    font-style: normal;
  }
  @container (max-width: 128px) {
    .silent em {
      display: none;
    }
  }
  /* Too narrow for words: the number alone, and a square for "first". */
  @container (max-width: 62px) {
    .scene span,
    .scene small {
      display: none;
    }
    i span:not(.unseen) {
      width: 8px;
      height: 8px;
      overflow: hidden;
      color: transparent;
      background: var(--page);
    }
    i {
      padding-left: 6px;
    }
    .silent {
      padding-left: 0;
    }
    .silent span:not(.unseen) {
      background: var(--chrome-fg);
    }
    .silent .again {
      display: none;
    }
  }
  @media (max-width: 720px) {
    .chart {
      grid-template-columns: 104px var(--cols) 92px;
    }
    .name b {
      font-size: 15px;
    }
  }
</style>
