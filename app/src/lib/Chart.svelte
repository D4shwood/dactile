<script lang="ts">
  // The new look's characters: who is on in which scene, every scene as
  // wide as it is long. A full bar speaks, a thin one is on without a word;
  // where each comes on first is marked.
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
  }: {
    tr: boolean;
    r: Roles;
    /// Each role's colour, by alias.
    whoOf: Map<string, string>;
    readOnly: boolean;
    go: (at: number) => void;
    memorize: (alias: string) => void;
    actor: (alias: string, actor: string) => void;
  } = $props();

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
  const cols = $derived(r.scenes.map((s) => `minmax(26px, ${Math.max(s.secs, 1)}fr)`).join(" "));
  const tells = (role: RoleRow, s: SceneRow, j: number, i: number) =>
    `${role.name}, ${said(s)}: ` + (s.here[j] === 2 ? l("konuşur", "speaks") : l("sahnede, konuşmaz", "on stage, silent")) + (first[j] === i ? l(", ilk kez", ", for the first time") : "");
</script>

<div class="scroll">
  <div class="chart" role="table" aria-label={l("Kim hangi sahnede", "Who is in which scene")} style:--cols={cols}>
    {#if acts.length}
      <div class="line acts" role="presentation">
        <div class="name"></div>
        {#each acts as a, i (i)}<div class="act" title={a.name} style:grid-column="span {a.n}">{a.name}</div>{/each}
        <div></div>
      </div>
    {/if}
    <div class="line" role="row">
      <div class="name" role="columnheader"><span class="unseen">{l("Kişi", "Character")}</span></div>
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
      <div class="line" role="row" style:--who={whoOf.get(role.alias)}>
        <div class="name" role="rowheader">
          <b title={role.name}>{role.name}</b>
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
                {#if first[j] === i}<span>{l("ilk kez", "first")}</span>{/if}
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
    {/each}
  </div>
</div>

<style>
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
