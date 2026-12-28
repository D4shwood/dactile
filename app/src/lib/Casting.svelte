<script lang="ts">
  // F9: who plays whom (one of the play's lineups, "A", "B"), over the page as
  // the board is: a chart of the scenes and the roles, and each person's own
  // page. Kept beside the play, never printed; out of it come the table and
  // each actor's copy.
  import { takesFocus } from "./focusing";
  import { untrack } from "svelte";
  import { api, type CastingEdit, type CopyKind, type PersonPage, type Roles } from "./api";
  import { WHO } from "./color";
  import { ask } from "./asking.svelte";
  import Chart from "./Chart.svelte";
  import PersonSheet from "./PersonSheet.svelte";

  let {
    tr,
    text,
    readOnly,
    go,
    memorize,
    say,
    add,
    redo,
    asking,
  }: {
    tr: boolean;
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
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);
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
            <button>{naming === "new" ? l("Ekle", "Add") : l("Adlandır", "Rename")}</button>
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

<div class="casting">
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

<style>
  .casting {
    height: 100%;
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
  button {
    min-height: 28px;
    padding: 3px 11px;
    color: var(--chrome-fg);
    font-size: 13px;
    background: var(--raised);
    border: 1px solid var(--chrome-line);
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--hover);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  input {
    min-height: 28px;
    padding: 3px 8px;
    color: var(--chrome-fg);
    background: var(--chrome);
    border: 1px solid var(--chrome-line);
  }
  input:focus {
    border-color: var(--accent-ink);
    outline: none;
    box-shadow: 0 0 0 3px var(--on);
  }
  .muted {
    color: var(--chrome-muted);
    font-size: 13px;
  }
  .castings,
  .name {
    display: flex;
    gap: 14px;
  }
  .out {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 18px;
    align-items: center;
    padding: 10px 0;
    border-top: 1px solid var(--chrome-line);
  }
  /* Words for buttons. */
  .out button {
    padding: 0;
    font: 15px var(--sans);
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 4px;
    background: none;
    border: 0;
  }
  .out button:hover:not(:disabled) {
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
  }
  .out .chip.on {
    font-weight: 700;
    text-decoration-color: var(--mark);
    text-decoration-thickness: 3px;
  }
  .out .link {
    color: var(--accent-ink);
  }
  .wpm {
    margin: 0;
  }
  .wpm input {
    width: 70px;
  }
  .busy {
    position: sticky;
    bottom: 0;
    padding: 10px 0;
    font-size: 13px;
    background: var(--page);
  }
</style>
