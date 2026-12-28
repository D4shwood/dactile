<script lang="ts">
  // F9: who plays whom, over the page as the board is. Three views: the
  // casting (one of the play's lineups, "A", "B") with an actor for each
  // role, the scene/role table, and the numbers. Kept beside the play,
  // never printed; out of it come the table and each actor's copy.
  import { takesFocus } from "./focusing";
  import { untrack } from "svelte";
  import { api, type CastingEdit, type CopyKind, type PersonPage, type Roles } from "./api";
  import { WHO } from "./color";
  import { ask } from "./asking.svelte";
  import Chart from "./Chart.svelte";
  import PersonSheet from "./PersonSheet.svelte";

  let {
    tr,
    modern,
    text,
    readOnly,
    go,
    memorize,
    say,
    add,
    redo,
    asking,
    close,
  }: {
    tr: boolean;
    /// The new look: one chart in place of the three views.
    modern: boolean;
    /// The play as it is now.
    text: () => string;
    readOnly: boolean;
    /// To a scene's heading.
    go: (at: number) => void;
    memorize: (alias: string) => void;
    say: (text: string, warn?: boolean) => void;
    /// A new character's form, and one's own.
    add: () => void;
    redo: (alias: string) => void;
    /// One of them is open: what it did is read once it closes.
    asking: boolean;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
  let tab = $state<"casting" | "table" | "numbers">("casting");
  let r = $state<Roles | null>(null);
  /// A casting being named: new, or the one in use renamed.
  let naming = $state<"new" | "rename" | null>(null);
  let name = $state("");
  /// The PDF or the folder last made, to open.
  let out = $state<string | null>(null);
  let busy = $state("");

  let chart = $state<Chart>();
  /// The page that is open, or about to be.
  let person = $state.raw<PersonPage | null>(null);
  async function read(alias: string) {
    const p = await api.castingPerson(text(), alias).catch((e) => (say(String(e), true), null));
    if (p) person = p;
    return !!p;
  }
  /// Out of a character's page, if one is open.
  export const back = () => chart?.back() ?? false;

  async function load() {
    const before = r?.roles.findIndex((x) => x.alias === person?.alias) ?? -1;
    const now = await api.castingRoles(text());
    // Their own form may have given them another alias.
    if (person) await read(now.roles.some((x) => x.alias === person!.alias) ? person.alias : (now.roles[before]?.alias ?? ""));
    r = now;
  }

  async function deleteCasting(e: MouseEvent) {
    const name = r?.castings[r.casting] ?? "";
    const yes = await ask({
      title: l(`"${name}" dağıtımı silinsin mi?`, `Delete the casting "${name}"?`),
      yes: l("Sil", "Delete"),
      no: l("Vazgeç", "Cancel"),
      danger: true,
      at: e,
    });
    if (yes) void edit({ kind: "delete" });
  }

  async function edit(e: CastingEdit) {
    try {
      await api.castingEdit(e);
      await load();
      return true;
    } catch (err) {
      say(String(err), true);
      return false;
    }
  }

  async function nameIt() {
    const kind = naming!;
    if (await edit({ kind, name })) naming = null;
  }

  async function copies(kind: CopyKind) {
    busy = l("Oyuncu kopyaları derleniyor…", "Building the actors' copies…");
    try {
      const [dir, n] = await api.castingCopies(text(), kind);
      out = dir;
      say(l(`${n} PDF hazır: ${dir}`, `${n} PDFs ready: ${dir}`));
    } catch (e) {
      say(l(`Olmadı: ${e}`, `Failed: ${e}`), true);
    }
    busy = "";
  }

  async function tablePdf() {
    busy = l("Tablo derleniyor…", "Building the table…");
    try {
      out = await api.castingPdf(text());
      say(l(`Tablo PDF'i hazır: ${out}`, `The table's PDF is ready: ${out}`));
    } catch (e) {
      say(l(`Olmadı: ${e}`, `Failed: ${e}`), true);
    }
    busy = "";
  }

  async function csv() {
    try {
      const p = await api.castingCsv(text());
      say(l(`Tablo yazıldı: ${p}`, `The table is written: ${p}`));
    } catch (e) {
      say(String(e), true);
    }
  }

  /// Each role's colour, as the page shows its name: by its place in the cast.
  const whoOf = $derived(new Map((r?.roles ?? []).map((x, i) => [x.alias, `var(--who-${i % WHO})`])));
  const most = $derived(r ? Math.max(1, ...r.roles.map((x) => x.words)) : 1);
  const byWords = $derived(r ? [...r.roles].sort((a, b) => b.words - a.words) : []);
  $effect(() => {
    if (!asking) untrack(() => void load());
  });
</script>

{#snippet opened()}
  {#if out}<button class="link" onclick={() => api.launch(out!)}>{l("Aç", "Open")}</button>{/if}
{/snippet}

{#snippet castings()}
    {#if r}
      <span class="castings">
        {#if r.castings.length === 0}
          <span class="muted">{l("henüz dağıtım yok", "no casting yet")}</span>
        {/if}
        {#each r.castings as c, i (i)}
          <button class={["chip", { on: i === r.casting }]} onclick={() => edit({ kind: "pick", casting: i })}>{c || "?"}</button>
        {/each}
      </span>
      {#if !readOnly}
        {#if naming}
          <form class="name" onsubmit={(e) => (e.preventDefault(), void nameIt())}>
            <input bind:value={name} {@attach takesFocus} placeholder={l("A, B, prömiyer…", "A, B, premiere…")} />
            <button class="primary">{naming === "new" ? l("Ekle", "Add") : l("Adlandır", "Rename")}</button>
            <button type="button" onclick={() => (naming = null)}>{l("Vazgeç", "Cancel")}</button>
          </form>
        {:else}
          <button
            title={r.castings.length ? l("Şimdikinin kopyası olarak başlar", "Starts as a copy of this one") : ""}
            onclick={() => ((naming = "new"), (name = ""))}>+ {l("Yeni dağıtım", "New casting")}</button
          >
          <button onclick={() => ((naming = "rename"), (name = r?.castings[r.casting] ?? ""))}>{l("Adı", "Name")}</button>
          {#if r.castings.length}
            <button onclick={deleteCasting}>{l("Sil", "Delete")}</button>
          {/if}
        {/if}
      {/if}
    {/if}
{/snippet}

{#snippet copyRow()}
  {#if r}
      <datalist id="dactile-actors">
        {#each r.known as a (a)}<option value={a}></option>{/each}
      </datalist>
      <div class="out">
        <span>{l("Oyuncu kopyaları", "Actors' copies")}:</span>
        <button disabled={!!busy} onclick={() => copies("full")} title={l("Ötekilerin replikleri soluk", "The others' lines faint")}>{l("Tam", "Full")}</button>
        <button disabled={!!busy} onclick={() => copies("rehearsal")} title={l("Ötekilerin replikleri yerine not boşluğu", "Room for notes where the others' lines were")}>{l("Prova", "Rehearsal")}</button>
        <button disabled={!!busy} onclick={() => copies("light")} title={l("Ötekilerin ilk bir iki kelimesi", "The others' first word or two")}>{l("Prova, hafif", "Rehearsal, light")}</button>
        {@render opened()}
        <span class="muted">{l("Her oyuncuya bir PDF: kendi replikleri kalın, girişleri işaretli.", "A PDF for each actor: their lines bold, their entrances marked.")}</span>
      </div>
  {/if}
{/snippet}

{#snippet pace()}
  {#if r}
        <p class="wpm">
          {l("Dakikada kelime", "Words a minute")}:
          <input
            type="number"
            min="30"
            max="400"
            value={r.wpm}
            disabled={readOnly}
            onchange={(e) => edit({ kind: "wpm", wpm: Number(e.currentTarget.value) })}
          />
          <span class="muted">{l("süreler buna göre", "the times follow it")}</span>
        </p>
  {/if}
{/snippet}

{#if modern}
  <div class="casting plain">
    <div class="sheet" data-scrolls>
      {#if !r}
        <p class="muted">…</p>
      {:else if r.roles.length === 0}
        <p class="muted">{l("Henüz kimse yok.", "Nobody here yet.")}</p>
        {#if !readOnly}<button onclick={add}>{l("Yeni karakter", "New character")}</button>{/if}
      {:else}
        <Chart
          bind:this={chart}
          {tr}
          {r}
          {whoOf}
          {readOnly}
          {go}
          {memorize}
          actor={(alias, actor) => edit({ kind: "actor", alias, actor })}
          ready={read}
        >
          {#snippet sheet()}
            {#if person}
              {#key person}
                <PersonSheet {tr} p={person} roles={r!.roles} {whoOf} {readOnly} {go} {say} meet={(a) => void chart?.show(a)} redo={() => redo(person!.alias)} />
              {/key}
            {/if}
          {/snippet}
          {#snippet rest()}
        <p class="muted">
          {l(
            "Her sütun bir sahne, uzunluğu kadar geniş. Dolu çubuk o sahnede konuşur, ince çizgi sahnededir ama susar.",
            "Each column is a scene, as wide as it is long. A full bar speaks in it; a thin line is on stage, silent.",
          )}
          {r!.play}
        </p>
        {#if !readOnly}
          <div class="out"><button onclick={add}>{l("Yeni karakter", "New character")}</button></div>
        {/if}
        <div class="out">
          <span>{l("Dağıtım", "Casting")}:</span>
          {@render castings()}
        </div>
        {@render copyRow()}
        <div class="out">
          <span>{l("Bu tablo", "This table")}:</span>
          <button disabled={!!busy} onclick={tablePdf}>PDF</button>
          <button onclick={csv}>CSV</button>
        </div>
        <div class="out">{@render pace()}</div>
          {/snippet}
        </Chart>
        {#if busy}<div class="busy" role="status">{busy}</div>{/if}
      {/if}
    </div>
  </div>
{:else}
<div class="casting">
  <div class="head">
    <strong>{l("Dağıtım", "Casting")}</strong>
    {@render castings()}
    <span class="grow"></span>
    <span class="tabs">
      <button class={{ on: tab === "casting" }} onclick={() => (tab = "casting")}>{l("Roller", "Roles")}</button>
      <button class={{ on: tab === "table" }} onclick={() => (tab = "table")}>{l("Tablo", "Table")}</button>
      <button class={{ on: tab === "numbers" }} onclick={() => (tab = "numbers")}>{l("Sayılar", "Numbers")}</button>
    </span>
    <button onclick={close}>{l("Kapat", "Close")} · F9</button>
  </div>

  {#if busy}
    <div class="busy">{busy}</div>
  {/if}

  <div class="body">
    {#if !r}
      <p class="muted">…</p>
    {:else if r.roles.length === 0}
      <p class="muted">{l("Henüz karakter yok: Ctrl+O ile ekle.", "No characters yet: Ctrl+O adds one.")}</p>
    {:else if tab === "casting"}
      <table class="roles">
        <thead>
          <tr>
            <th>{l("Rol", "Role")}</th>
            <th>{l("Oyuncu", "Actor")} <span class="muted">{r.castings.length ? `(${r.castings[r.casting]})` : ""}</span></th>
            <th></th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each r.roles as role (role.alias)}
            <tr>
              <td class="role" style:--who={whoOf.get(role.alias)}>{role.name}</td>
              <td>
                <input
                  class="actor"
                  list="dactile-actors"
                  value={role.actor ?? ""}
                  placeholder="—"
                  disabled={readOnly}
                  onchange={(e) => edit({ kind: "actor", alias: role.alias, actor: e.currentTarget.value })}
                  onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                />
              </td>
              <td class="muted">
                {l(
                  `${role.lines} replik · ${role.words} kelime · ≈ ${role.time} · ${role.scenes} sahne`,
                  `${role.lines} lines · ${role.words} words · ≈ ${role.time} · ${role.scenes} scenes`,
                )}
              </td>
              <td><button class="small" onclick={() => memorize(role.alias)}>{l("Ezber", "Memorize")}</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
      {@render copyRow()}
    {:else if tab === "table"}
      <div class="scroll">
        <table class="grid">
          <thead>
            <tr>
              <th></th>
              {#each r.roles as role (role.alias)}
                <th class="col" style:--who={whoOf.get(role.alias)} title={role.actor ? `${role.name} · ${role.actor}` : role.name}><span>{role.name}</span>{#if role.actor}<small>{role.actor}</small>{/if}</th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each r.scenes as s, i (i)}
              <tr onclick={() => go(s.at)} title={`${s.name} ${s.place}`}>
                <td class="scene"><b>{s.name}</b> {s.place}</td>
                {#each s.here as h, j (j)}
                  <td class={["mark", { speaks: h === 2, on: h === 1 }]}>{h === 2 ? "●" : h === 1 ? "○" : "·"}</td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div class="out">
        <span class="muted">● {l("konuşur", "speaks")} · ○ {l("sahnede", "on stage")}</span>
        <span class="grow"></span>
        <button onclick={csv}>CSV</button>
        <button disabled={!!busy} onclick={tablePdf}>PDF</button>
        {@render opened()}
      </div>
    {:else}
      <div class="numbers">
        <h4>{l("Oyun", "The play")} <span class="muted">{r.play}</span></h4>
        <h4>{l("Roller", "Roles")}</h4>
        <table>
          <tbody>
            {#each byWords as role (role.alias)}
              <tr>
                <td class="role" style:--who={whoOf.get(role.alias)}>{role.name}</td>
                <td class="num">{role.lines} {l("replik", "lines")}</td>
                <td class="num">{role.words} {l("kelime", "words")}</td>
                <td class="num">{role.time}</td>
                <td class="num">{tr ? `%${role.share}` : `${role.share}%`}</td>
                <td class="bar" style:--who={whoOf.get(role.alias)}><span style:width="{(role.words / most) * 100}%"></span></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <h4>{l("Sahneler", "Scenes")}</h4>
        <table>
          <tbody>
            {#each r.scenes as s, i (i)}
              {#if s.act}<tr><td colspan="4" class="act">{s.act}</td></tr>{/if}
              <tr class="go" onclick={() => go(s.at)}>
                <td>{s.name}</td>
                <td>{s.place}</td>
                <td class="num">{s.time}</td>
                <td class="num">{s.lines} {l("replik", "lines")}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {@render pace()}
      </div>
    {/if}
  </div>
</div>
{/if}

<style>
  .casting {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--desk);
    color: var(--chrome-fg);
  }
  .head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 8px 14px;
    background: var(--chrome);
    border-bottom: 1px solid var(--chrome-line);
  }
  .head strong {
    font: 600 15px var(--serif);
    color: var(--accent-ink);
    margin-right: 6px;
  }
  button {
    min-height: 28px;
    padding: 3px 11px;
    color: var(--chrome-fg);
    font-size: 13px;
    background: var(--raised);
    border: 1px solid var(--chrome-line);
    border-radius: var(--r-md);
    cursor: pointer;
    transition: background 0.12s;
  }
  button:hover:not(:disabled) {
    background: var(--hover);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .primary,
  .chip.on {
    color: var(--on-claret);
    background: var(--claret);
    border-color: var(--claret);
  }
  .primary:hover:not(:disabled),
  .chip.on:hover:not(:disabled) {
    background: var(--claret-deep);
  }
  .chip {
    border-radius: 999px;
  }
  .castings {
    display: flex;
    gap: 4px;
  }
  /* A segmented control: the view on show is raised out of the track. */
  .tabs {
    display: flex;
    gap: 2px;
    padding: 2px;
    background: var(--chrome-2);
    border-radius: var(--r-md);
  }
  .tabs button {
    min-height: 24px;
    background: none;
    border-color: transparent;
    border-radius: 5px;
  }
  .tabs .on {
    color: var(--accent-ink);
    font-weight: 600;
    background: var(--chrome);
    box-shadow: var(--sh-1);
  }
  .name {
    display: flex;
    gap: 4px;
  }
  input {
    min-height: 28px;
    padding: 3px 8px;
    color: var(--chrome-fg);
    background: var(--chrome);
    border: 1px solid var(--chrome-line);
    border-radius: var(--r-md);
  }
  input:focus {
    border-color: var(--accent-ink);
    outline: none;
    box-shadow: 0 0 0 3px var(--on);
  }
  .muted {
    color: var(--chrome-muted);
    font-size: 12px;
  }
  .grow {
    flex: 1;
  }
  .busy {
    padding: 6px 14px;
    background: color-mix(in srgb, var(--claret) 15%, var(--chrome));
    font-size: 13px;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 14px 20px;
    overflow: auto;
    background: var(--chrome);
  }
  table {
    border-collapse: collapse;
  }
  td,
  th {
    padding: 4px 10px;
    text-align: left;
  }
  th {
    position: sticky;
    top: 0;
    z-index: 1;
    font-weight: 600;
    font-size: 12px;
    color: var(--chrome-muted);
    background: var(--chrome);
    border-bottom: 1px solid var(--chrome-line);
  }
  tbody tr {
    border-bottom: 1px solid color-mix(in srgb, var(--chrome-line) 60%, transparent);
  }
  .role {
    font-weight: 700;
    letter-spacing: 0.03em;
  }
  /* The characters' own colours, as on the page, when the settings say so. */
  :global(:root[data-who="on"]) .role,
  :global(:root[data-who="on"]) .grid .col span {
    color: var(--who, inherit);
  }
  .roles tbody tr:hover,
  .grid tbody tr:hover,
  .go:hover {
    background: color-mix(in srgb, var(--claret) 8%, transparent);
  }
  .actor {
    width: 220px;
  }
  .small {
    font-size: 12px;
    padding: 1px 8px;
  }
  .out {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 16px;
    padding-top: 12px;
    border-top: 1px solid var(--chrome-line);
  }
  .link {
    border-color: var(--claret);
    color: var(--accent-ink);
  }
  .scroll {
    overflow: auto;
    flex: 1;
    min-height: 0;
  }
  .grid {
    cursor: pointer;
  }
  .grid .col {
    text-align: center;
    font-size: 12px;
    color: var(--chrome-fg);
  }
  /* A long name or scene ends in "…": the table stays on the screen, the
     whole of it on hover. */
  .grid .col span,
  .grid .col small {
    display: block;
    max-width: 9em;
    margin: 0 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .grid .col small {
    font-weight: 400;
    color: var(--chrome-muted);
  }
  .grid .scene {
    max-width: 22em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mark {
    text-align: center;
    color: var(--chrome-muted);
    opacity: 0.5;
  }
  .mark.on {
    opacity: 1;
  }
  .mark.speaks {
    color: var(--accent-ink);
    opacity: 1;
  }
  .numbers h4 {
    margin: 14px 0 6px;
    font: 600 15px var(--serif);
    color: var(--accent-ink);
  }
  .numbers h4:first-child {
    margin-top: 0;
  }
  .numbers .muted {
    font: 13px var(--sans, inherit);
    margin-left: 8px;
  }
  .num {
    text-align: right;
    color: var(--chrome-muted);
    white-space: nowrap;
  }
  .bar {
    width: 220px;
  }
  /* A share is data, not something to press: not the accent. */
  .bar span {
    display: block;
    height: 10px;
    background: var(--chrome-muted);
    border-radius: 999px;
  }
  :global(:root[data-who="on"]) .bar span {
    background: var(--who, var(--chrome-muted));
  }
  .act {
    padding-top: 10px;
    font-weight: 700;
  }
  .go {
    cursor: pointer;
  }
  .wpm {
    margin-top: 16px;
  }
  .wpm input {
    width: 70px;
  }
  /* The new look: one sheet, words for buttons. */
  .plain {
    overflow: auto;
    color: var(--chrome-fg);
    font: 15px/1.45 var(--sans);
    background: var(--page);
  }
  .sheet {
    width: 100%;
    max-width: 1500px;
    margin: 0 auto;
    padding: 36px clamp(16px, 4vw, 56px) 80px;
  }
  .plain .muted {
    font-size: 13px;
  }
  .plain .out {
    gap: 6px 18px;
    margin-top: 0;
    padding: 10px 0;
  }
  .plain .out button {
    padding: 0;
    font: 15px var(--sans);
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 4px;
    background: none;
    border: 0;
  }
  .plain .out button:hover:not(:disabled) {
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
  }
  .plain .out .chip.on {
    color: var(--chrome-fg);
    font-weight: 700;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
  }
  .plain .castings,
  .plain .name {
    gap: 14px;
  }
  .plain .wpm {
    margin: 0;
  }
  .plain .busy {
    position: sticky;
    bottom: 0;
    padding: 10px 0;
    background: var(--page);
  }
</style>
