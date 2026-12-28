<script lang="ts">
  // File: the backstage over the window, with the play's details, its own
  // settings and saving it as a template.
  import { api, type Opened, type PlaySettings, type Preview } from "./api";
  import { BACKSTAGE } from "./ribbon";
  import { onMount } from "svelte";
  import SidePanel from "./SidePanel.svelte";

  let {
    tr,
    modern,
    readOnly,
    opened,
    page = $bindable(),
    text,
    say,
    recheck,
    key,
    close,
  }: {
    tr: boolean;
    /// The new look: the three pages as one, beside the play.
    modern: boolean;
    readOnly: boolean;
    opened: Opened;
    /// "info", "settings" or "template".
    page: string;
    text: () => string;
    say: (text: string, warn?: boolean) => void;
    /// The spelling looked at again, a word having left the dictionary.
    recheck: () => void;
    key: (id: string) => void;
    close: () => void;
  } = $props();

  const l = (t: string, e: string) => (tr ? t : e);

  let info = $state<Preview | null>(null);
  onMount(() => void api.preview(opened.path).then((i) => (info = i), () => {}));

  let typst = $state(false);
  onMount(() => void api.hasTypst().then((has) => (typst = has), () => {}));

  // The play's own settings, kept beside it.
  let playSettings = $state<PlaySettings | null>(null);
  let templateName = $state("");

  $effect(() => {
    if (modern || page === "settings") void api.playSettings().then((s) => (playSettings = s));
  });

  async function setWpm(wpm: number | null) {
    try {
      await api.playWpm(wpm);
    } catch (e) {
      say(String(e), true);
    }
    playSettings = await api.playSettings();
  }

  async function unlearn(word: string) {
    await api.playUnlearn(word);
    playSettings = await api.playSettings();
    recheck();
  }

  async function saveTemplate() {
    try {
      const path = await api.saveTemplate(text(), templateName);
      say(l(`Şablon kaydedildi: ${path}`, `Template saved: ${path}`));
      close();
    } catch (e) {
      say(String(e), true);
    }
  }
</script>

{#if modern}
  <SidePanel {tr} title={info?.title || opened.name} {close}>
    <div class="beside">
      {#if info?.author}<p>{info.author}</p>{/if}
      <h3>{l("Dosya", "File")}</h3>
      <p>{opened.path}</p>
      {#if playSettings?.parent}
        <h3>{l("Taslağı olduğu oyun", "A draft of")}</h3>
        <p>{playSettings.parent}</p>
      {/if}
      {#if playSettings}
        <h3>{l("Konuşma hızı", "Pace")}</h3>
        <p>
          <input
            type="number"
            min="30"
            max="400"
            aria-label={l("Dakikada kelime", "Words a minute")}
            disabled={readOnly}
            value={playSettings.wpm ?? playSettings.default_wpm}
            onchange={(e) => setWpm(Number(e.currentTarget.value))}
          />
          {l("kelime, dakikada", "words a minute")}
          {#if playSettings.wpm !== null && !readOnly}
            <button onclick={() => setWpm(null)}>{l(`${playSettings.default_wpm} olsun`, `Back to ${playSettings.default_wpm}`)}</button>
          {/if}
        </p>
        <small>{l("Süreler buna göre hesaplanır.", "The times follow it.")}</small>
        <h3>{l("Oyunun sözlüğü", "The play's dictionary")}</h3>
        {#if playSettings.words.length === 0}
          <small>{l("Henüz kelime yok. Yazım menüsünden eklenen kelimeler burada durur.", "No words yet. Those added from the spelling menu are kept here.")}</small>
        {/if}
        <ul>
          {#each playSettings.words as w (w)}
            <li><span>{w}</span>{#if !readOnly}<button aria-label={l(`${w}: sözlükten çıkar`, `${w}: take it out`)} onclick={() => unlearn(w)}>{l("Çıkar", "Remove")}</button>{/if}</li>
          {/each}
        </ul>
      {/if}
      <h3>{l("Şablon olarak kaydet", "Save as a template")}</h3>
      <form onsubmit={(e) => (e.preventDefault(), void saveTemplate())}>
        <input bind:value={templateName} aria-label={l("Şablon adı", "Template name")} placeholder={l("Şablon adı", "Template name")} {@attach (el) => { if (page === "template") el.focus(); }} />
        <button disabled={!templateName.trim()}>{l("Kaydet", "Save")}</button>
      </form>
      <small>{l("Kapağı, karakterleri, perdeleri ve sahneleri kalır; replikleri kalmaz. Yeni oyun açarken seçersin.", "Its cover, cast, acts and scenes stay; its lines don't. Choose it when starting a new play.")}</small>
    </div>
  </SidePanel>
{:else}
  <div class="backstage">
    <nav>
      <button class="back" onclick={close}>← {l("Geri", "Back")}</button>
      {#each BACKSTAGE.filter((e) => typst || !e.typst) as e}
        <button
          class={{ on: (e.act.do === "key" && e.act.id === "info" && page === "info") ||
            (e.act.do === "key" && e.act.id === "play-settings" && page === "settings") ||
            (e.act.do === "key" && e.act.id === "save-template" && page === "template") }}
          disabled={e.act.do === "soon"}
          onclick={() => {
            if (e.act.do !== "key") return;
            if (e.act.id === "info") page = "info";
            else if (e.act.id === "save-template") page = "template";
            else if (e.act.id === "play-settings") page = "settings";
            else {
              close();
              key(e.act.id);
            }
          }}
        >
          {tr ? e.tr : e.en}
          {#if e.key}<small>{e.key}</small>{/if}
        </button>
      {/each}
    </nav>
    <section>
      {#if page === "info"}
        <h1>{info?.title ?? opened.name}</h1>
        <p class="muted">{info?.author}</p>
        <dl>
          <dt>{l("Dosya", "File")}</dt>
          <dd>{opened.path}</dd>
          <dt>{l("Karakterler", "Cast")}</dt>
          <dd>{info?.cast.join(" · ")}</dd>
        </dl>
        {#each info?.acts ?? [] as [act, scenes]}
          <h3>{act}</h3>
          <ul>
            {#each scenes as s}<li>{s}</li>{/each}
          </ul>
        {/each}
      {:else if page === "settings"}
        <h1>{l("Oyun ayarları", "Play settings")}</h1>
        <p class="muted">{l("Yalnız bu oyuna ait; oyunun yanında saklanır, PDF'e girmez.", "This play's alone; kept beside it, never printed.")}</p>
        {#if playSettings}
          <h3>{l("Konuşma hızı", "Pace")}</h3>
          <p>
            <input
              type="number"
              min="30"
              max="400"
              value={playSettings.wpm ?? playSettings.default_wpm}
              onchange={(e) => setWpm(Number(e.currentTarget.value))}
            />
            {l("dakikada kelime; süreler buna göre", "words a minute; the times follow it")}
            {#if playSettings.wpm !== null}
              <button onclick={() => setWpm(null)}>{l(`Varsayılana dön (${playSettings?.default_wpm})`, `Back to the default (${playSettings?.default_wpm})`)}</button>
            {/if}
          </p>
          {#if playSettings.parent}
            <h3>{l("Taslağı olduğu oyun", "A draft of")}</h3>
            <p>{playSettings.parent}</p>
          {/if}
          <h3>{l("Oyunun sözlüğü", "The play's dictionary")}</h3>
          {#if playSettings.words.length === 0}
            <p class="muted">{l("Henüz kelime yok: yazım menüsünden eklenir.", "No words yet: the spelling menu adds them.")}</p>
          {/if}
          <p class="words">
            {#each playSettings.words as w (w)}
              <button title={l("Sözlükten çıkar", "Take it out")} onclick={() => unlearn(w)}>{w} ×</button>
            {/each}
          </p>
        {/if}
      {:else}
        <h1>{l("Şablon olarak kaydet", "Save as a template")}</h1>
        <p>
          {l(
            "Oyunun kapağı, karakterleri, perdeleri ve sahneleri kalır; replikleri kalmaz. Yeni oyun açarken şablonlar arasında görünür.",
            "The play's cover, cast, acts and scenes stay; its lines don't. It shows among the templates for a new play.",
          )}
        </p>
        <input bind:value={templateName} placeholder={l("Şablon adı", "Template name")} />
        <button class="primary" disabled={!templateName.trim()} onclick={saveTemplate}>{l("Kaydet", "Save")}</button>
      {/if}
    </section>
  </div>
{/if}

<style>
  .beside h3 {
    margin: 24px 0 4px;
    color: var(--chrome-muted);
    font: 14px/1.45 var(--sans);
  }
  .beside {
    font-size: 15px;
  }
  .beside p {
    margin: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .beside small {
    display: block;
    margin-top: 6px;
    color: var(--chrome-muted);
    font-size: 13px;
  }
  .beside form {
    display: flex;
    gap: 12px;
  }
  .beside input {
    flex: 1;
    min-width: 0;
    padding: 6px 8px;
    color: var(--chrome-fg);
    font: inherit;
    background: none;
    border: 1px solid var(--chrome-line);
    border-radius: 0;
  }
  .beside input[type="number"] {
    width: 5em;
    margin-right: 4px;
  }
  .beside input:focus {
    border-color: var(--chrome-fg);
    outline: none;
  }
  .beside button {
    padding: 0;
    color: inherit;
    font: inherit;
    text-decoration: underline;
    text-decoration-color: var(--chrome-muted);
    text-underline-offset: 3px;
    background: none;
    border: 0;
    cursor: pointer;
  }
  .beside button:disabled {
    color: var(--chrome-muted);
    text-decoration: none;
    cursor: default;
  }
  .beside button:focus-visible {
    outline: 2px solid var(--chrome-fg);
    outline-offset: 2px;
  }
  .beside ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .beside li {
    display: flex;
    justify-content: space-between;
    padding: 5px 0;
    border-bottom: 1px solid var(--chrome-line);
  }
  .words {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  /* ---- File: the backstage ---- */
  .backstage {
    position: fixed;
    inset: 0;
    z-index: 20;
    display: grid;
    grid-template-columns: 260px 1fr;
    background: var(--chrome);
  }
  .backstage nav {
    display: flex;
    flex-direction: column;
    background: var(--claret);
    padding: 16px 0;
  }
  .backstage nav button {
    display: flex;
    justify-content: space-between;
    text-align: left;
    background: none;
    border: 0;
    color: var(--on-claret);
    padding: 10px 22px;
    cursor: pointer;
    font-size: 15px;
  }
  .backstage nav button:hover:not(:disabled),
  .backstage nav button.on {
    background: var(--claret-deep);
  }
  .backstage nav button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .backstage nav small {
    opacity: 0.7;
  }
  .backstage nav .back {
    font-size: 18px;
    margin-bottom: 14px;
  }
  .backstage section {
    padding: 40px 56px;
    overflow: auto;
    user-select: text;
  }
  .backstage h1 {
    font-family: var(--serif);
    font-weight: 500;
    font-size: 30px;
    margin: 0 0 4px;
  }
  .backstage dl {
    display: grid;
    grid-template-columns: 110px 1fr;
    gap: 6px 12px;
  }
  .backstage dt {
    color: var(--chrome-muted);
  }
  .backstage dd {
    margin: 0;
  }
  .backstage h3 {
    margin: 18px 0 4px;
    color: var(--accent-ink);
    font-size: 14px;
  }
  .backstage ul {
    margin: 0;
    padding-left: 18px;
  }
  .backstage input {
    width: 320px;
    padding: 6px 10px;
    border: 1px solid var(--chrome-line);
    border-radius: 4px;
    margin-right: 8px;
  }
  .primary {
    background: var(--claret);
    color: var(--on-claret);
    border: 0;
    border-radius: 4px;
    padding: 7px 16px;
    cursor: pointer;
  }
  .primary:disabled {
    opacity: 0.5;
  }
  .muted {
    color: var(--chrome-muted);
  }
</style>
